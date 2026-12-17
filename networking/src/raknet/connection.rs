//! Connection management for RakNet

use std::sync::Arc;
use std::net::SocketAddr;
use std::time::{Duration, Instant, UNIX_EPOCH};
use anyhow::Result;
use tracing::{debug, info};
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, RwLock, Mutex};
use bytes::{Bytes, BytesMut, BufMut};
use uuid::Uuid;

use crate::{PeerState, RakNetConfig};
use rand;

/// Connection state machine
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
}

/// Connection configuration
#[derive(Debug, Clone)]
pub struct ConnectionConfig {
    pub mtu: u16,
    pub max_retries: u8,
    pub timeout: Duration,
    pub ping_interval: Duration,
}

/// Reliable packet for ordering/sequencing
#[derive(Debug, Clone)]
pub struct ReliablePacket {
    pub sequence: u32,
    pub data: Bytes,
    pub sent_at: Instant,
    pub retries: u8,
    pub acked: bool,
}

/// RakNet Connection
pub struct Connection {
    addr: SocketAddr,
    config: ConnectionConfig,
    socket: Arc<UdpSocket>,
    
    // State
    state: Arc<RwLock<ConnectionState>>,
    guid: u64,
    connected_at: Arc<RwLock<Option<Instant>>>,
    
    // Sequencing
    local_sequence: Arc<Mutex<u32>>,
    remote_sequence: Arc<Mutex<u32>>,
    ack_expected: Arc<Mutex<u32>>,
    
    // Reliability
    send_queue: Arc<Mutex<Vec<ReliablePacket>>>,
    resend_queue: Arc<Mutex<Vec<ReliablePacket>>>,
    received_sequences: Arc<RwLock<Vec<u32>>>,
    
    // Timing
    last_ping: Arc<Mutex<Instant>>,
    last_pong: Arc<Mutex<Instant>>,
    rtt: Arc<RwLock<Duration>>,
    ping_interval: Duration,
    
    // Stats
    packets_sent: Arc<std::sync::atomic::AtomicU64>,
    packets_received: Arc<std::sync::atomic::AtomicU64>,
    bytes_sent: Arc<std::sync::atomic::AtomicU64>,
    bytes_received: Arc<std::sync::atomic::AtomicU64>,
}

impl Connection {
    pub fn new(addr: SocketAddr, config: ConnectionConfig, socket: Arc<UdpSocket>) -> Self {
        let ping_interval = config.ping_interval;
        Self {
            addr,
            config,
            socket,
            state: Arc::new(RwLock::new(ConnectionState::Connecting)),
            guid: rand::random::<u64>() | 0x8000_0000_0000_0000,
            connected_at: Arc::new(RwLock::new(None)),
            local_sequence: Arc::new(Mutex::new(0)),
            remote_sequence: Arc::new(Mutex::new(0)),
            ack_expected: Arc::new(Mutex::new(0)),
            send_queue: Arc::new(Mutex::new(Vec::new())),
            resend_queue: Arc::new(Mutex::new(Vec::new())),
            received_sequences: Arc::new(RwLock::new(Vec::new())),
            last_ping: Arc::new(Mutex::new(Instant::now())),
            last_pong: Arc::new(Mutex::new(Instant::now())),
            rtt: Arc::new(RwLock::new(Duration::from_millis(50))),
            ping_interval,
            packets_sent: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            packets_received: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            bytes_sent: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            bytes_received: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        }
    }

    /// Get remote address
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Get GUID
    pub fn guid(&self) -> u64 {
        self.guid
    }

    /// Get current state
    pub async fn state(&self) -> ConnectionState {
        *self.state.read().await
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        matches!(*self.state.read().await, ConnectionState::Connected)
    }

    /// Check if timed out
    pub async fn is_timed_out(&self) -> bool {
        let state = self.state.read().await;
        if !matches!(*state, ConnectionState::Connected) {
            return false;
        }
        
        let last_pong = *self.last_pong.lock().await;
        last_pong.elapsed() > self.config.timeout
    }

    /// Get RTT
    pub async fn rtt(&self) -> Duration {
        *self.rtt.read().await
    }

    /// Get statistics
    pub async fn stats(&self) -> ConnectionStats {
        ConnectionStats {
            packets_sent: self.packets_sent.load(std::sync::atomic::Ordering::Relaxed),
            packets_received: self.packets_received.load(std::sync::atomic::Ordering::Relaxed),
            bytes_sent: self.bytes_sent.load(std::sync::atomic::Ordering::Relaxed),
            bytes_received: self.bytes_received.load(std::sync::atomic::Ordering::Relaxed),
            rtt: *self.rtt.read().await,
        }
    }

    /// Send ping
    pub async fn send_ping(&self) -> Result<()> {
        let mut last_ping = self.last_ping.lock().await;
        *last_ping = Instant::now();
        
        let packet = super::packet::Packet::ping(*last_ping);
        let data = packet.encode()?;
        
        self.socket.send_to(&data, self.addr).await?;
        
        self.packets_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.bytes_sent.fetch_add(data.len() as u64, std::sync::atomic::Ordering::Relaxed);
        
        Ok(())
    }

    /// Handle incoming packet
    pub async fn handle_packet(&self, packet: super::packet::Packet) -> Result<()> {
        self.packets_received.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.bytes_received.fetch_add(packet.data.len() as u64, std::sync::atomic::Ordering::Relaxed);
        
        match packet.header.packet_type {
            super::packet::PacketType::Ping => {
                self.handle_ping(packet).await
            }
            super::packet::PacketType::Pong => {
                self.handle_pong(packet).await
            }
            super::packet::PacketType::ConnectedPing => {
                self.handle_connected_ping(packet).await
            }
            super::packet::PacketType::ConnectedPong => {
                self.handle_connected_pong(packet).await
            }
            super::packet::PacketType::ConnectionRequest => {
                self.handle_connection_request(packet).await
            }
            super::packet::PacketType::ConnectionRequestAccepted => {
                self.handle_connection_accepted(packet).await
            }
            super::packet::PacketType::NewIncomingConnection => {
                self.handle_new_incoming_connection(packet).await
            }
            super::packet::PacketType::DisconnectNotification => {
                self.handle_disconnect(packet).await
            }
            super::packet::PacketType::Acknowledge => {
                self.handle_ack(packet).await
            }
            super::packet::PacketType::Reliable | 
            super::packet::PacketType::ReliableSequenced |
            super::packet::PacketType::ReliableOrdered => {
                self.handle_reliable(packet).await
            }
            super::packet::PacketType::Unreliable |
            super::packet::PacketType::UnreliableSequenced => {
                self.handle_unreliable(packet).await
            }
            _ => {
                debug!("Unhandled packet type: {:?}", packet.header.packet_type);
                Ok(())
            }
        }
    }

    async fn handle_ping(&self, packet: super::packet::Packet) -> Result<()> {
        let pong = super::packet::Packet::pong(packet.header.timestamp);
        let data = pong.encode()?;
        self.socket.send_to(&data, self.addr).await?;
        Ok(())
    }

    async fn handle_pong(&self, packet: super::packet::Packet) -> Result<()> {
        let sent_at = packet.header.timestamp;
        let sent_instant = UNIX_EPOCH + Duration::from_micros(sent_at);
        let rtt = Instant::now().duration_since(sent_instant);
        
        *self.rtt.write().await = rtt;
        *self.last_pong.lock().await = Instant::now();
        
        Ok(())
    }

    async fn handle_connected_ping(&self, packet: super::packet::Packet) -> Result<()> {
        let pong = super::packet::Packet::connected_pong(packet.header.timestamp);
        let data = pong.encode()?;
        self.socket.send_to(&data, self.addr).await?;
        Ok(())
    }

    async fn handle_connected_pong(&self, packet: super::packet::Packet) -> Result<()> {
        let sent_at = packet.header.timestamp;
        let sent_instant = UNIX_EPOCH + Duration::from_micros(sent_at);
        let rtt = Instant::now().duration_since(sent_instant);
        *self.rtt.write().await = rtt;
        Ok(())
    }

    async fn handle_connection_request(&self, _packet: super::packet::Packet) -> Result<()> {
        // Server side: accept connection
        let accepted = super::packet::Packet::connection_accepted(self.guid);
        let data = accepted.encode()?;
        self.socket.send_to(&data, self.addr).await?;
        Ok(())
    }

    async fn handle_connection_accepted(&self, _packet: super::packet::Packet) -> Result<()> {
        // Client side: connection accepted
        *self.state.write().await = ConnectionState::Connected;
        *self.connected_at.write().await = Some(Instant::now());
        info!("Connection established to {}", self.addr);
        Ok(())
    }

    async fn handle_new_incoming_connection(&self, _packet: super::packet::Packet) -> Result<()> {
        *self.state.write().await = ConnectionState::Connected;
        *self.connected_at.write().await = Some(Instant::now());
        info!("New incoming connection from {}", self.addr);
        Ok(())
    }

    async fn handle_disconnect(&self, _packet: super::packet::Packet) -> Result<()> {
        *self.state.write().await = ConnectionState::Disconnected;
        info!("Disconnected from {}", self.addr);
        Ok(())
    }

    async fn handle_ack(&self, packet: super::packet::Packet) -> Result<()> {
        let sequence = packet.header.sequence.unwrap_or(0);
        
        // Remove from resend queue
        let mut resend = self.resend_queue.lock().await;
        resend.retain(|p| p.sequence != sequence);
        
        // Update ack expected
        let mut ack_expected = self.ack_expected.lock().await;
        if sequence >= *ack_expected {
            *ack_expected = sequence + 1;
        }
        
        Ok(())
    }

    async fn handle_reliable(&self, packet: super::packet::Packet) -> Result<()> {
        let sequence = packet.header.sequence.unwrap_or(0);
        
        // Check if already received
        let mut received = self.received_sequences.write().await;
        if received.contains(&sequence) {
            // Duplicate, send ACK
            let ack = super::packet::Packet::ack(sequence);
            let data = ack.encode()?;
            self.socket.send_to(&data, self.addr).await?;
            return Ok(());
        }
        
        received.push(sequence);
        // Keep only recent sequences
        if received.len() > 1024 {
            received.drain(0..512);
        }
        
        // Send ACK
        let ack = super::packet::Packet::ack(sequence);
        let data = ack.encode()?;
        self.socket.send_to(&data, self.addr).await?;
        
        // Process payload (would be handled by upper layer)
        Ok(())
    }

    async fn handle_unreliable(&self, _packet: super::packet::Packet) -> Result<()> {
        // Process immediately, no ACK needed
        Ok(())
    }

    /// Send reliable packet
    pub async fn send_reliable(&self, data: Bytes) -> Result<u32> {
        let mut seq = self.local_sequence.lock().await;
        let sequence = *seq;
        *seq = seq.wrapping_add(1);
        
        let packet = super::packet::Packet::reliable(data, sequence);
        let encoded = packet.encode()?;
        
        // Add to resend queue
        let reliable_packet = ReliablePacket {
            sequence,
            data: encoded.clone(),
            sent_at: Instant::now(),
            retries: 0,
            acked: false,
        };
        
        self.resend_queue.lock().await.push(reliable_packet);
        
        // Send
        self.socket.send_to(&encoded, self.addr).await?;
        
        self.packets_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.bytes_sent.fetch_add(encoded.len() as u64, std::sync::atomic::Ordering::Relaxed);
        
        Ok(sequence)
    }

    /// Send unreliable packet
    pub async fn send_unreliable(&self, data: Bytes) -> Result<()> {
        let packet = super::packet::Packet::unreliable(data);
        let encoded = packet.encode()?;
        
        self.socket.send_to(&encoded, self.addr).await?;
        
        self.packets_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.bytes_sent.fetch_add(encoded.len() as u64, std::sync::atomic::Ordering::Relaxed);
        
        Ok(())
    }

    /// Disconnect
    pub async fn disconnect(&self) -> Result<()> {
        *self.state.write().await = ConnectionState::Disconnecting;
        
        let packet = super::packet::Packet::disconnect();
        let data = packet.encode()?;
        self.socket.send_to(&data, self.addr).await?;
        
        *self.state.write().await = ConnectionState::Disconnected;
        Ok(())
    }
}

/// Connection statistics
#[derive(Debug, Clone)]
pub struct ConnectionStats {
    pub packets_sent: u64,
    pub packets_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub rtt: Duration,
}

