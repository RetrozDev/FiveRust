//! Congestion control for RakNet (CUBIC-style)

use std::sync::Arc;
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{debug, trace};
use tokio::sync::{Mutex, RwLock};
use std::collections::VecDeque;

use crate::raknet::packet::Packet;

/// Congestion control configuration
#[derive(Debug, Clone)]
pub struct CongestionConfig {
    pub initial_window: u32,
    pub min_window: u32,
    pub max_window: u32,
    pub alpha: f64, // CUBIC parameter
    pub beta: f64,  // CUBIC parameter
    pub rtt_samples: usize,
}

impl Default for CongestionConfig {
    fn default() -> Self {
        Self {
            initial_window: 10,
            min_window: 2,
            max_window: 1000,
            alpha: 0.4,
            beta: 0.7,
            rtt_samples: 100,
        }
    }
}

/// Congestion control state
#[derive(Debug, Clone)]
struct CongestionState {
    // CUBIC parameters
    w_max: f64,
    w_last: f64,
    k: f64,
    epoch_start: Option<Instant>,
    
    // Current window
    cwnd: f64,
    ssthresh: f64,
    
    // RTT tracking
    rtt_samples: VecDeque<Duration>,
    srtt: Option<Duration>,
    rttvar: Option<Duration>,
    rto: Duration,
    
    // State
    in_recovery: bool,
    recovery_start: Option<Instant>,
    last_loss: Option<Instant>,
    
    // Statistics
    packets_acked: u64,
    packets_lost: u64,
    bytes_acked: u64,
    bytes_lost: u64,
}

impl CongestionState {
    fn new(config: &CongestionConfig) -> Self {
        Self {
            w_max: config.initial_window as f64,
            w_last: config.initial_window as f64,
            k: 0.0,
            epoch_start: None,
            cwnd: config.initial_window as f64,
            ssthresh: config.max_window as f64,
            rtt_samples: VecDeque::with_capacity(config.rtt_samples),
            srtt: None,
            rttvar: None,
            rto: Duration::from_millis(1000),
            in_recovery: false,
            recovery_start: None,
            last_loss: None,
            packets_acked: 0,
            packets_lost: 0,
            bytes_acked: 0,
            bytes_lost: 0,
        }
    }
}

/// Congestion control manager
pub struct CongestionControl {
    config: CongestionConfig,
    state: Arc<Mutex<CongestionState>>,
    remote_states: Arc<RwLock<HashMap<SocketAddr, Arc<Mutex<CongestionState>>>>>,
}

impl CongestionControl {
    pub fn new(config: CongestionConfig) -> Self {
        let config = config;
        Self {
            config,
            state: Arc::new(Mutex::new(CongestionState::new(&config))),
            remote_states: Arc::new(RwLock::new(HashMap::<SocketAddr, Arc<Mutex<CongestionState>>>::new())),
        }
    }

    pub fn default() -> Self {
        Self::new(CongestionConfig::default())
    }

    /// Get or create remote state
    async fn get_remote_state(&self, addr: SocketAddr) -> Arc<Mutex<CongestionState>> {
        let mut states = self.remote_states.write().await;
        states.entry(addr).or_insert_with(|| Arc::new(Mutex::new(CongestionState::new(&self.config)))).clone()
    }

    /// Update RTT sample
    pub async fn update_rtt(&self, addr: SocketAddr, rtt: Duration) {
        let remote = self.get_remote_state(addr).await;
        let mut state = remote.lock().await;
        
        // Update RTT samples
        state.rtt_samples.push_back(rtt);
        if state.rtt_samples.len() > self.config.rtt_samples {
            state.rtt_samples.pop_front();
        }
        
        // Update SRTT and RTTVAR (RFC 6298)
        if let Some(srtt) = state.srtt {
            let rttvar = state.rttvar.unwrap_or(Duration::from_millis(0));
            let new_rttvar = Duration::from_nanos(
                ((1.0 - 0.25) * rttvar.as_nanos() as f64 + 0.25 * (srtt.as_nanos() as f64 - rtt.as_nanos() as f64).abs()) as u64
            );
            let new_srtt = Duration::from_nanos(
                ((1.0 - 0.125) * srtt.as_nanos() as f64 + 0.125 * rtt.as_nanos() as f64) as u64
            );
            
            state.rttvar = Some(new_rttvar);
            state.srtt = Some(new_srtt);
            state.rto = new_srtt + Duration::from_nanos((4.0 * new_rttvar.as_nanos() as f64) as u64);
            state.rto = state.rto.max(Duration::from_millis(1)).min(Duration::from_secs(60));
        } else {
            state.srtt = Some(rtt);
            state.rttvar = Some(rtt / 2);
            state.rto = rtt + rtt;
        }
    }

    /// Handle ACK
    pub async fn on_ack(&self, addr: SocketAddr, bytes: u64) {
        let remote = self.get_remote_state(addr).await;
        let mut state = remote.lock().await;
        
        state.packets_acked += 1;
        state.bytes_acked += bytes;
        
        if state.in_recovery {
            // Fast recovery
            state.cwnd += 1.0;
        } else if state.cwnd < state.ssthresh {
            // Slow start
            state.cwnd += 1.0;
        } else {
            // Congestion avoidance (CUBIC)
            state.cwnd = self.cubic_update(&state).await;
        }
        
        state.cwnd = state.cwnd.min(self.config.max_window as f64).max(self.config.min_window as f64);
    }

    /// Handle loss
    pub async fn on_loss(&self, addr: SocketAddr, bytes: u64) {
        let remote = self.get_remote_state(addr).await;
        let mut state = remote.lock().await;
        
        state.packets_lost += 1;
        state.bytes_lost += bytes;
        state.last_loss = Some(Instant::now());
        
        // Multiplicative decrease
        state.w_max = state.cwnd;
        state.w_last = state.cwnd;
        state.cwnd = (state.cwnd as f64 * self.config.beta) as u32 as f64;
        state.cwnd = state.cwnd.max(self.config.min_window as f64);
        state.ssthresh = state.cwnd;
        
        state.in_recovery = true;
        state.recovery_start = Some(Instant::now());
        state.epoch_start = None;
        
        // Calculate K for CUBIC
        state.k = ((state.w_max * (1.0 - self.config.beta)) / self.config.alpha).cbrt();
    }

    /// CUBIC window update
    async fn cubic_update(&self, state: &CongestionState) -> f64 {
        let epoch_start = match state.epoch_start {
            Some(t) => t,
            None => return state.cwnd + 1.0, // Slow start fallback
        };
        
        let t = epoch_start.elapsed().as_secs_f64();
        let cubic = self.config.alpha * (t - state.k).powi(3) + state.w_max;
        
        // TCP-friendly fallback
        let tcp_friendly = state.w_last * (1.0 + 3.0 * (1.0 - self.config.beta) / (1.0 + self.config.beta)) * t;
        
        cubic.max(tcp_friendly).min(self.config.max_window as f64)
    }

    /// Get current congestion window
    pub async fn cwnd(&self, addr: SocketAddr) -> u32 {
        let remote = self.get_remote_state(addr).await;
        let state = remote.lock().await;
        state.cwnd as u32
    }

    /// Get RTO
    pub async fn rto(&self, addr: SocketAddr) -> Duration {
        let remote = self.get_remote_state(addr).await;
        let state = remote.lock().await;
        state.rto
    }

    /// Check if can send (window not full)
    pub async fn can_send(&self, addr: SocketAddr, bytes_in_flight: u64) -> bool {
        let cwnd = self.cwnd(addr).await as u64 * 1400; // MTU
        bytes_in_flight < cwnd
    }

    /// Get statistics
    pub async fn stats(&self, addr: SocketAddr) -> CongestionStats {
        let remote = self.get_remote_state(addr).await;
        let state = remote.lock().await;
        
        CongestionStats {
            cwnd: state.cwnd as u32,
            ssthresh: state.ssthresh as u32,
            rto: state.rto,
            srtt: state.srtt,
            rttvar: state.rttvar,
            packets_acked: state.packets_acked,
            packets_lost: state.packets_lost,
            bytes_acked: state.bytes_acked,
            bytes_lost: state.bytes_lost,
            in_recovery: state.in_recovery,
        }
    }
}

/// Congestion statistics
#[derive(Debug, Clone)]
pub struct CongestionStats {
    pub cwnd: u32,
    pub ssthresh: u32,
    pub rto: Duration,
    pub srtt: Option<Duration>,
    pub rttvar: Option<Duration>,
    pub packets_acked: u64,
    pub packets_lost: u64,
    pub bytes_acked: u64,
    pub bytes_lost: u64,
    pub in_recovery: bool,
}

use std::net::SocketAddr;
use std::collections::HashMap;