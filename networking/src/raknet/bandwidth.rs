//! Bandwidth tracking and management

use std::sync::Arc;
use std::time::{Duration, Instant};
use anyhow::Result;
use tokio::sync::{Mutex, RwLock};
use std::collections::VecDeque;

/// Bandwidth tracker configuration
#[derive(Debug, Clone)]
pub struct BandwidthConfig {
    pub window_size: Duration,
    pub max_incoming_bps: u64,
    pub max_outgoing_bps: u64,
    pub burst_allowance: f32,
}

impl Default for BandwidthConfig {
    fn default() -> Self {
        Self {
            window_size: Duration::from_secs(1),
            max_incoming_bps: 10_000_000,  // 10 MB/s
            max_outgoing_bps: 50_000_000,  // 50 MB/s
            burst_allowance: 1.5,
        }
    }
}

/// Bandwidth sample
#[derive(Debug, Clone)]
struct BandwidthSample {
    timestamp: Instant,
    incoming: u64,
    outgoing: u64,
}

/// Bandwidth tracker for a single connection
pub struct BandwidthTracker {
    config: BandwidthConfig,
    samples: Arc<Mutex<VecDeque<BandwidthSample>>>,
    current_incoming: Arc<std::sync::atomic::AtomicU64>,
    current_outgoing: Arc<std::sync::atomic::AtomicU64>,
}

impl BandwidthTracker {
    pub fn new(config: BandwidthConfig) -> Self {
        Self {
            config,
            samples: Arc::new(Mutex::new(VecDeque::new())),
            current_incoming: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            current_outgoing: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        }
    }

    pub fn default() -> Self {
        Self::new(BandwidthConfig::default())
    }

    /// Record incoming bytes
    pub async fn record_incoming(&self, bytes: usize) {
        let now = Instant::now();
        
        self.current_incoming.fetch_add(bytes as u64, std::sync::atomic::Ordering::Relaxed);
        
        let mut samples = self.samples.lock().await;
        samples.push_back(BandwidthSample {
            timestamp: now,
            incoming: bytes as u64,
            outgoing: 0,
        });
        
        // Clean old samples
        let cutoff = now - self.config.window_size;
        while let Some(front) = samples.front() {
            if front.timestamp < cutoff {
                samples.pop_front();
            } else {
                break;
            }
        }
    }

    /// Record outgoing bytes
    pub async fn record_outgoing(&self, bytes: usize) {
        let now = Instant::now();
        
        self.current_outgoing.fetch_add(bytes as u64, std::sync::atomic::Ordering::Relaxed);
        
        let mut samples = self.samples.lock().await;
        samples.push_back(BandwidthSample {
            timestamp: now,
            incoming: 0,
            outgoing: bytes as u64,
        });
        
        // Clean old samples
        let cutoff = now - self.config.window_size;
        while let Some(front) = samples.front() {
            if front.timestamp < cutoff {
                samples.pop_front();
            } else {
                break;
            }
        }
    }

    /// Get current incoming bandwidth (B/s)
    pub async fn incoming_bps(&self) -> u64 {
        let samples = self.samples.lock().await;
        let now = Instant::now();
        let cutoff = now - self.config.window_size;
        
        let total: u64 = samples.iter()
            .filter(|s| s.timestamp >= cutoff)
            .map(|s| s.incoming)
            .sum();
        
        let elapsed = now.duration_since(
            samples.front().map(|s| s.timestamp).unwrap_or(now)
        ).as_secs_f64().max(1.0);
        
        (total as f64 / elapsed) as u64
    }

    /// Get current outgoing bandwidth (B/s)
    pub async fn outgoing_bps(&self) -> u64 {
        let samples = self.samples.lock().await;
        let now = Instant::now();
        let cutoff = now - self.config.window_size;
        
        let total: u64 = samples.iter()
            .filter(|s| s.timestamp >= cutoff)
            .map(|s| s.outgoing)
            .sum();
        
        let elapsed = now.duration_since(
            samples.front().map(|s| s.timestamp).unwrap_or(now)
        ).as_secs_f64().max(1.0);
        
        (total as f64 / elapsed) as u64
    }

    /// Check if incoming bandwidth allows more data
    pub async fn check_incoming(&self, bytes: usize) -> bool {
        let incoming = self.incoming_bps().await;
        let limit = (self.config.max_incoming_bps as f64 * self.config.burst_allowance as f64) as u64;
        incoming + bytes as u64 <= limit
    }

    /// Check if outgoing bandwidth allows more data
    pub async fn check_outgoing(&self, bytes: usize) -> bool {
        let outgoing = self.outgoing_bps().await;
        let limit = (self.config.max_outgoing_bps as f64 * self.config.burst_allowance as f64) as u64;
        outgoing + bytes as u64 <= limit
    }

    /// Get statistics
    pub async fn stats(&self) -> BandwidthStats {
        BandwidthStats {
            incoming_bps: self.incoming_bps().await,
            outgoing_bps: self.outgoing_bps().await,
            max_incoming_bps: self.config.max_incoming_bps,
            max_outgoing_bps: self.config.max_outgoing_bps,
            current_incoming: self.current_incoming.load(std::sync::atomic::Ordering::Relaxed),
            current_outgoing: self.current_outgoing.load(std::sync::atomic::Ordering::Relaxed),
        }
    }

    /// Reset counters
    pub async fn reset(&self) {
        self.current_incoming.store(0, std::sync::atomic::Ordering::Relaxed);
        self.current_outgoing.store(0, std::sync::atomic::Ordering::Relaxed);
        self.samples.lock().await.clear();
    }
}

/// Bandwidth statistics
#[derive(Debug, Clone)]
pub struct BandwidthStats {
    pub incoming_bps: u64,
    pub outgoing_bps: u64,
    pub max_incoming_bps: u64,
    pub max_outgoing_bps: u64,
    pub current_incoming: u64,
    pub current_outgoing: u64,
}

/// Bandwidth manager for multiple connections
pub struct BandwidthManager {
    config: BandwidthConfig,
    trackers: Arc<RwLock<HashMap<SocketAddr, Arc<BandwidthTracker>>>>,
    global_incoming: Arc<std::sync::atomic::AtomicU64>,
    global_outgoing: Arc<std::sync::atomic::AtomicU64>,
}

impl BandwidthManager {
    pub async fn new(config: BandwidthConfig) -> Result<Self> {
        Ok(Self {
            config,
            trackers: Arc::new(RwLock::new(HashMap::new())),
            global_incoming: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            global_outgoing: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        })
    }

    /// Get or create tracker for address
    pub async fn get_tracker(&self, addr: SocketAddr) -> Arc<BandwidthTracker> {
        let mut trackers = self.trackers.write().await;
        
        trackers.entry(addr).or_insert_with(|| {
            Arc::new(BandwidthTracker::new(self.config.clone()))
        }).clone()
    }

    /// Record incoming bytes
    pub async fn record_incoming(&self, addr: SocketAddr, bytes: usize) -> Result<()> {
        let tracker = self.get_tracker(addr).await;
        tracker.record_incoming(bytes).await;
        self.global_incoming.fetch_add(bytes as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    /// Record outgoing bytes
    pub async fn record_outgoing(&self, addr: SocketAddr, bytes: usize) -> Result<()> {
        let tracker = self.get_tracker(addr).await;
        tracker.record_outgoing(bytes).await;
        self.global_outgoing.fetch_add(bytes as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    /// Check incoming bandwidth
    pub async fn check_incoming(&self, addr: SocketAddr, bytes: usize) -> bool {
        let tracker = self.get_tracker(addr).await;
        tracker.check_incoming(bytes).await
    }

    /// Check outgoing bandwidth
    pub async fn check_outgoing(&self, addr: SocketAddr, bytes: usize) -> bool {
        let tracker = self.get_tracker(addr).await;
        tracker.check_outgoing(bytes).await
    }

    /// Get global statistics
    pub async fn global_stats(&self) -> GlobalBandwidthStats {
        GlobalBandwidthStats {
            total_incoming: self.global_incoming.load(std::sync::atomic::Ordering::Relaxed),
            total_outgoing: self.global_outgoing.load(std::sync::atomic::Ordering::Relaxed),
            active_connections: self.trackers.read().await.len(),
        }
    }

    /// Remove tracker
    pub async fn remove_tracker(&self, addr: SocketAddr) {
        self.trackers.write().await.remove(&addr);
    }
}

/// Global bandwidth statistics
#[derive(Debug, Clone)]
pub struct GlobalBandwidthStats {
    pub total_incoming: u64,
    pub total_outgoing: u64,
    pub active_connections: usize,
}

use std::net::SocketAddr;
use std::collections::HashMap;