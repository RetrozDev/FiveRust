//! Bandwidth management

use anyhow::Result;
use tracing::info;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct BandwidthConfig {
    pub max_incoming_bps: u64,
    pub max_outgoing_bps: u64,
    pub burst_allowance: f32,
}

impl Default for BandwidthConfig {
    fn default() -> Self {
        Self {
            max_incoming_bps: 10_000_000,
            max_outgoing_bps: 50_000_000,
            burst_allowance: 1.5,
        }
    }
}

struct PeerBandwidth {
    incoming_bytes: u64,
    outgoing_bytes: u64,
    window_start: Instant,
    last_update: Instant,
}

pub struct BandwidthManager {
    config: BandwidthConfig,
    peers: Arc<RwLock<HashMap<std::net::SocketAddr, PeerBandwidth>>>,
    global_incoming: Arc<tokio::sync::RwLock<u64>>,
    global_outgoing: Arc<tokio::sync::RwLock<u64>>,
    window: Duration,
}

impl BandwidthManager {
    pub async fn new(config: BandwidthConfig) -> Result<Self> {
        info!("Initializing Bandwidth Manager");
        Ok(Self {
            config,
            peers: Arc::new(RwLock::new(HashMap::new())),
            global_incoming: Arc::new(tokio::sync::RwLock::new(0)),
            global_outgoing: Arc::new(tokio::sync::RwLock::new(0)),
            window: Duration::from_secs(1),
        })
    }

    pub async fn record_incoming(&self, addr: std::net::SocketAddr, bytes: u64) -> Result<bool> {
        let mut peers = self.peers.write().await;
        let now = Instant::now();
        
        let peer = peers.entry(addr).or_insert(PeerBandwidth {
            incoming_bytes: 0,
            outgoing_bytes: 0,
            window_start: now,
            last_update: now,
        });

        peer.incoming_bytes += bytes;
        peer.last_update = now;

        // Check limit
        let elapsed = now.duration_since(peer.window_start).as_secs_f64();
        if elapsed >= 1.0 {
            let bps = peer.incoming_bytes as f64 / elapsed;
            let limit = self.config.max_incoming_bps as f64 * self.config.burst_allowance as f64;
            if bps > limit {
                return Ok(false); // Rate limited
            }
        }

        *self.global_incoming.write().await += bytes;
        Ok(true)
    }

    pub async fn record_outgoing(&self, addr: std::net::SocketAddr, bytes: u64) -> Result<bool> {
        let mut peers = self.peers.write().await;
        let now = Instant::now();
        
        let peer = peers.entry(addr).or_insert(PeerBandwidth {
            incoming_bytes: 0,
            outgoing_bytes: 0,
            window_start: now,
            last_update: now,
        });

        peer.outgoing_bytes += bytes;
        peer.last_update = now;

        let elapsed = now.duration_since(peer.window_start).as_secs_f64();
        if elapsed >= 1.0 {
            let bps = peer.outgoing_bytes as f64 / elapsed;
            let limit = self.config.max_outgoing_bps as f64 * self.config.burst_allowance as f64;
            if bps > limit {
                return Ok(false);
            }
        }

        *self.global_outgoing.write().await += bytes;
        Ok(true)
    }

    pub async fn check_incoming(&self, bytes: usize) -> bool {
        let total_incoming = *self.global_incoming.read().await;
        let bps = total_incoming as f64;
        let limit = self.config.max_incoming_bps as f64 * self.config.burst_allowance as f64;
        
        if bps + bytes as f64 > limit {
            return false;
        }
        true
    }

    pub async fn check_outgoing(&self, bytes: usize) -> bool {
        let total_outgoing = *self.global_outgoing.read().await;
        let bps = total_outgoing as f64;
        let limit = self.config.max_outgoing_bps as f64 * self.config.burst_allowance as f64;
        
        if bps + bytes as f64 > limit {
            return false;
        }
        true
    }

    pub async fn get_stats(&self, addr: std::net::SocketAddr) -> Option<(u64, u64)> {
        let peers = self.peers.read().await;
        peers.get(&addr).map(|p| (p.incoming_bytes, p.outgoing_bytes))
    }

    pub async fn get_global_stats(&self) -> (u64, u64) {
        let incoming = *self.global_incoming.read().await;
        let outgoing = *self.global_outgoing.read().await;
        (incoming, outgoing)
    }

    pub async fn reset_window(&self) {
        let mut peers = self.peers.write().await;
        let now = Instant::now();
        for peer in peers.values_mut() {
            peer.incoming_bytes = 0;
            peer.outgoing_bytes = 0;
            peer.window_start = now;
        }
        *self.global_incoming.write().await = 0;
        *self.global_outgoing.write().await = 0;
    }
}