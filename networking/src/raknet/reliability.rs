//! Reliability layer for RakNet - handles acknowledgments, retransmissions, ordering

use std::sync::Arc;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{debug, trace};
use tokio::sync::{Mutex, RwLock};
use bytes::Bytes;

use crate::raknet::packet::{Packet, PacketType};

/// Reliability layer configuration
#[derive(Debug, Clone)]
pub struct ReliabilityConfig {
    pub max_retries: u8,
    pub retry_interval: Duration,
    pub ack_delay: Duration,
    pub window_size: u32,
    pub max_pending_acks: usize,
}

impl Default for ReliabilityConfig {
    fn default() -> Self {
        Self {
            max_retries: 10,
            retry_interval: Duration::from_millis(100),
            ack_delay: Duration::from_millis(50),
            window_size: 32,
            max_pending_acks: 1024,
        }
    }
}

/// Pending acknowledgment
#[derive(Debug, Clone)]
struct PendingAck {
    sequence: u32,
    packet: Packet,
    addr: SocketAddr,
    sent_at: Instant,
    retries: u8,
}

/// Reliability layer
pub struct ReliabilityLayer {
    config: ReliabilityConfig,
    
    // Outgoing
    pending_acks: Arc<Mutex<HashMap<u32, PendingAck>>>,
    next_sequence: Arc<Mutex<u32>>,
    
    // Incoming
    received_sequences: Arc<RwLock<HashMap<SocketAddr, VecDeque<u32>>>>,
    ack_queue: Arc<Mutex<VecDeque<(SocketAddr, u32)>>>,
    
    // Statistics
    packets_sent: Arc<std::sync::atomic::AtomicU64>,
    packets_retransmitted: Arc<std::sync::atomic::AtomicU64>,
    acks_sent: Arc<std::sync::atomic::AtomicU64>,
    acks_received: Arc<std::sync::atomic::AtomicU64>,
}

impl ReliabilityLayer {
    pub fn new(config: ReliabilityConfig) -> Self {
        Self {
            config,
            pending_acks: Arc::new(Mutex::new(HashMap::new())),
            next_sequence: Arc::new(Mutex::new(0)),
            received_sequences: Arc::new(RwLock::new(HashMap::new())),
            ack_queue: Arc::new(Mutex::new(VecDeque::new())),
            packets_sent: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            packets_retransmitted: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            acks_sent: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            acks_received: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        }
    }

    pub fn default() -> Self {
        Self::new(ReliabilityConfig::default())
    }

    /// Get next sequence number
    pub async fn next_sequence(&self) -> u32 {
        let mut seq = self.next_sequence.lock().await;
        let current = *seq;
        *seq = seq.wrapping_add(1);
        current
    }

    /// Process outgoing reliable packet
    pub async fn track_packet(&self, addr: SocketAddr, packet: Packet) -> Result<()> {
        if let Some(sequence) = packet.header.sequence {
            let pending = PendingAck {
                sequence,
                packet,
                addr,
                sent_at: Instant::now(),
                retries: 0,
            };
            
            self.pending_acks.lock().await.insert(sequence, pending);
            self.packets_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(())
    }

    /// Process incoming packet
    pub async fn process_packet(&self, addr: SocketAddr, packet: Packet) -> Vec<Packet> {
        let mut output = Vec::new();
        
        // Handle ACK packets
        if packet.header.packet_type == PacketType::Acknowledge {
            if let Some(sequence) = packet.header.sequence {
                self.handle_ack(addr, sequence).await;
            }
            return output;
        }
        
        // Handle NAK packets
        if packet.header.packet_type == PacketType::NegativeAcknowledge {
            if let Some(sequence) = packet.header.sequence {
                self.handle_nak(addr, sequence).await;
            }
            return output;
        }
        
        // Handle reliable packets
        if packet.header.packet_type.is_reliable() {
            if let Some(sequence) = packet.header.sequence {
                let is_new = self.handle_reliable_sequence(addr, sequence).await;
                
                if is_new {
                    // Queue ACK
                    self.queue_ack(addr, sequence).await;
                    output.push(packet);
                } else {
                    // Duplicate, still ACK
                    self.queue_ack(addr, sequence).await;
                }
            }
        } else {
            // Unreliable, pass through
            output.push(packet);
        }
        
        output
    }

    /// Handle incoming ACK
    async fn handle_ack(&self, _addr: SocketAddr, sequence: u32) {
        let mut pending = self.pending_acks.lock().await;
        if pending.remove(&sequence).is_some() {
            self.acks_received.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            trace!("Received ACK for sequence {}", sequence);
        }
    }

    /// Handle incoming NAK
    async fn handle_nak(&self, addr: SocketAddr, sequence: u32) {
        let mut pending = self.pending_acks.lock().await;
        if let Some(pending_ack) = pending.get_mut(&sequence) {
            pending_ack.retries = 0; // Force immediate retransmit
            pending_ack.sent_at = Instant::now();
            trace!("Received NAK for sequence {}, scheduling retransmit", sequence);
        }
    }

    /// Handle reliable sequence number
    async fn handle_reliable_sequence(&self, addr: SocketAddr, sequence: u32) -> bool {
        let mut received = self.received_sequences.write().await;
        
        let seq_list = received.entry(addr).or_default();
        
        // Check if already received
        if seq_list.contains(&sequence) {
            return false;
        }
        
        // Add to received
        seq_list.push_back(sequence);
        
        // Keep only recent (window size)
        while seq_list.len() > self.config.window_size as usize {
            seq_list.pop_front();
        }
        
        true
    }

    /// Queue ACK for sending
    async fn queue_ack(&self, addr: SocketAddr, sequence: u32) {
        let mut ack_queue = self.ack_queue.lock().await;
        ack_queue.push_back((addr, sequence));
        
        // Limit queue size
        if ack_queue.len() > self.config.max_pending_acks {
            ack_queue.pop_front();
        }
    }

    /// Get pending ACKs to send
    pub async fn take_pending_acks(&self) -> Vec<(SocketAddr, Packet)> {
        let mut ack_queue = self.ack_queue.lock().await;
        let mut output = Vec::new();
        
        while let Some((addr, sequence)) = ack_queue.pop_front() {
            let ack = Packet::ack(sequence);
            output.push((addr, ack));
            self.acks_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        
        output
    }

    /// Check for retransmissions
    pub async fn check_retransmissions(&self) -> Vec<(SocketAddr, Packet)> {
        let mut pending = self.pending_acks.lock().await;
        let mut output = Vec::new();
        let now = Instant::now();
        
        let mut to_remove = Vec::new();
        
        for (sequence, pending_ack) in pending.iter_mut() {
            if now.duration_since(pending_ack.sent_at) >= self.config.retry_interval {
                if pending_ack.retries >= self.config.max_retries {
                    // Max retries exceeded, drop
                    to_remove.push(*sequence);
                    debug!("Max retries exceeded for sequence {}", sequence);
                } else {
                    // Retransmit
                    pending_ack.retries += 1;
                    pending_ack.sent_at = now;
                    output.push((pending_ack.addr, pending_ack.packet.clone()));
                    self.packets_retransmitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    trace!("Retransmitting sequence {} (attempt {})", sequence, pending_ack.retries);
                }
            }
        }
        
        for seq in to_remove {
            pending.remove(&seq);
        }
        
        output
    }

    /// Get statistics
    pub async fn stats(&self) -> ReliabilityStats {
        ReliabilityStats {
            pending_acks: self.pending_acks.lock().await.len(),
            packets_sent: self.packets_sent.load(std::sync::atomic::Ordering::Relaxed),
            packets_retransmitted: self.packets_retransmitted.load(std::sync::atomic::Ordering::Relaxed),
            acks_sent: self.acks_sent.load(std::sync::atomic::Ordering::Relaxed),
            acks_received: self.acks_received.load(std::sync::atomic::Ordering::Relaxed),
        }
    }
}

/// Reliability statistics
#[derive(Debug, Clone)]
pub struct ReliabilityStats {
    pub pending_acks: usize,
    pub packets_sent: u64,
    pub packets_retransmitted: u64,
    pub acks_sent: u64,
    pub acks_received: u64,
}

/// AckTracker for external use
#[derive(Debug, Default)]
pub struct AckTracker {
    sequences: std::collections::VecDeque<u32>,
}

impl AckTracker {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn add(&mut self, sequence: u32) {
        self.sequences.push_back(sequence);
        if self.sequences.len() > 4096 {
            self.sequences.pop_front();
        }
    }
    
    pub fn has(&self, sequence: u32) -> bool {
        self.sequences.contains(&sequence)
    }
}

use std::net::SocketAddr;