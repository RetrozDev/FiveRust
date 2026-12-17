//! RakNet-compatible UDP networking implementation
//!
//! Implements the RakNet protocol used by FiveM for reliable UDP communication.
//! Features: connection management, reliability, ordering, fragmentation, congestion control.

pub mod connection;
pub mod packet;
pub mod reliability;
pub mod fragmentation;
pub mod congestion;
pub mod nat;
pub mod bandwidth;

use std::sync::Arc;
use std::net::SocketAddr;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{info, debug, warn, error};
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, RwLock, Mutex};
use bytes::{Bytes, BytesMut, BufMut, Buf};
use rand;

use self::connection::{Connection, ConnectionState, ConnectionConfig};
use self::packet::{Packet, PacketType, PacketHeader};
use self::reliability::{ReliabilityLayer, ReliabilityConfig, AckTracker};
use self::fragmentation::{FragmentManager, FragmentConfig};
use self::congestion::{CongestionControl, CongestionConfig};
use self::bandwidth::{BandwidthTracker, BandwidthConfig};

use crate::{EncryptionManager, CompressionManager, BandwidthManager, RakNetConfig};

/// RakNet Manager - Main entry point for RakNet networking
pub struct RakNetManager {
    config: RakNetConfig,
    socket: Arc<Mutex<UdpSocket>>,
    encryption: Arc<EncryptionManager>,
    compression: Arc<CompressionManager>,
    bandwidth_mgr: Arc<BandwidthManager>,
    
    // Connections
    connections: Arc<RwLock<HashMap<SocketAddr, Arc<Connection>>>>,
    incoming_connections: Arc<Mutex<HashMap<SocketAddr, ConnectionState>>>,
    
    // Layers
    reliability: Arc<ReliabilityLayer>,
    fragmentation: Arc<FragmentManager>,
    congestion: Arc<CongestionControl>,
    bandwidth_tracker: Arc<BandwidthTracker>,
    
    // Channels
    packet_tx: mpsc::Sender<(SocketAddr, Bytes)>,
    packet_rx: Arc<Mutex<mpsc::Receiver<(SocketAddr, Bytes)>>>,
    event_tx: mpsc::Sender<RakNetEvent>,
    
    // State
    running: Arc<std::sync::atomic::AtomicBool>,
    server_addr: Option<SocketAddr>,
    guid: u64,
}

impl RakNetManager {
    pub async fn new(
        config: RakNetConfig,
        encryption: Arc<EncryptionManager>,
        compression: Arc<CompressionManager>,
        bandwidth_mgr: Arc<BandwidthManager>,
    ) -> Result<Self> {
        let guid = rand::random::<u64>() | 0x8000_0000_0000_0000; // High bit set for server
        
        let (packet_tx, packet_rx) = mpsc::channel(1024);
        let (event_tx, _event_rx) = mpsc::channel(256);
        
        let manager = Self {
            config,
            socket: Arc::new(Mutex::new(UdpSocket::bind("0.0.0.0:0").await?)),
            encryption,
            compression,
            bandwidth_mgr,
            connections: Arc::new(RwLock::new(HashMap::new())),
            incoming_connections: Arc::new(Mutex::new(HashMap::new())),
            reliability: Arc::new(ReliabilityLayer::new(ReliabilityConfig::default())),
            fragmentation: Arc::new(FragmentManager::new(FragmentConfig::default())),
            congestion: Arc::new(CongestionControl::new(CongestionConfig::default())),
            bandwidth_tracker: Arc::new(BandwidthTracker::new(BandwidthConfig::default())),
            packet_tx,
            packet_rx: Arc::new(Mutex::new(packet_rx)),
            event_tx,
            running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            server_addr: None,
            guid,
        };
        
        Ok(manager)
    }

    /// Start as server
    pub async fn start_server(&mut self, addr: SocketAddr) -> Result<()> {
        info!("Starting RakNet server on {}", addr);
        
        // Bind the socket
        self.socket.lock().await.bind(addr).await?;
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        
        // Start packet receive loop
        self.start_receive_loop().await;
        
        // Start connection management loop
        self.start_connection_loop().await;
        
        // Start keepalive loop
        self.start_keepalive_loop().await;
        
        let local_addr = self.socket.lock().await.local_addr()?;
        info!("RakNet server started on {}", local_addr);
        Ok(())
    }

    /// Start as client
    pub async fn connect(&mut self, server_addr: SocketAddr) -> Result<()> {
        info!("Connecting to RakNet server at {}", server_addr);
        self.server_addr = Some(server_addr);
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        
        // Bind to random local port
        self.socket.lock().await.bind("0.0.0.0:0").await?;
        
        // Start receive loop
        self.start_receive_loop().await;
        
        // Send connection request
        self.send_connection_request(server_addr).await?;
        
        // Wait for connection
        self.wait_for_connection(server_addr).await?;
        
        info!("Connected to RakNet server");
        Ok(())
    }

    /// Stop RakNet
    pub async fn stop(&self) -> Result<()> {
        info!("Stopping RakNet...");
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
        
        // Disconnect all connections
        let connections = self.connections.read().await;
        for conn in connections.values() {
            conn.disconnect().await?;
        }
        
        Ok(())
    }

    /// Send packet to address
    pub async fn send(&self, addr: SocketAddr, data: &[u8], reliable: bool) -> Result<()> {
        // Check bandwidth
        if !self.bandwidth_mgr.check_outgoing(data.len()).await {
            return Err(anyhow::anyhow!("Bandwidth limit exceeded"));
        }
        
        // Compress if needed
        let data = self.compression.compress(data)?;
        
        // Encrypt
        let data = self.encryption.encrypt(data, &[]).await?;
        
        // Create packet
        let packet = if reliable {
            Packet::reliable(data.into(), self.reliability.next_sequence().await)
        } else {
            Packet::unreliable(data.into())
        };
        
        // Fragment if needed
        let fragments = self.fragmentation.fragment(packet).await?;
        
        // Send fragments
        for fragment in fragments {
            self.send_raw(addr, fragment).await?;
        }
        
        // Track bandwidth
        self.bandwidth_tracker.record_outgoing(data.len()).await;
        self.bandwidth_mgr.record_outgoing(addr, data.len()).await;
        
        Ok(())
    }

    /// Send raw bytes
    async fn send_raw(&self, addr: SocketAddr, data: Bytes) -> Result<()> {
        self.socket.send_to(&data, addr).await?;
        Ok(())
    }

    /// Get or create connection
    pub async fn get_or_create_connection(&self, addr: SocketAddr) -> Arc<Connection> {
        let mut connections = self.connections.write().await;
        
        if let Some(conn) = connections.get(&addr) {
            return conn.clone();
        }
        
        let config = ConnectionConfig {
            mtu: self.config.mtu,
            max_retries: self.config.max_retries,
            timeout: Duration::from_millis(self.config.timeout_ms as u64),
            ping_interval: Duration::from_millis(self.config.ping_interval_ms as u64),
        };
        
        let conn = Arc::new(Connection::new(addr, config, self.socket.clone()));
        connections.insert(addr, conn.clone());
        conn
    }

    /// Send connection request (client)
    async fn send_connection_request(&self, addr: SocketAddr) -> Result<()> {
        let packet = Packet::connection_request(self.guid);
        let data = packet.encode()?;
        self.send_raw(addr, data).await
    }

    /// Wait for connection to be established
    async fn wait_for_connection(&self, addr: SocketAddr) -> Result<()> {
        let mut incoming = self.incoming_connections.lock().await;
        
        let start = Instant::now();
        let timeout = Duration::from_secs(10);
        
        loop {
            if let Some(state) = incoming.get(&addr) {
                if *state == ConnectionState::Connected {
                    incoming.remove(&addr);
                    return Ok(());
                }
            }
            
            if start.elapsed() > timeout {
                return Err(anyhow::anyhow!("Connection timeout"));
            }
            
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Start packet receive loop
    async fn start_receive_loop(&self) {
        let socket = self.socket.clone();
        let connections = self.connections.clone();
        let reliability = self.reliability.clone();
        let fragmentation = self.fragmentation.clone();
        let encryption = self.encryption.clone();
        let compression = self.compression.clone();
        let bandwidth_tracker = self.bandwidth_tracker.clone();
        let bandwidth_mgr = self.bandwidth_mgr.clone();
        let event_tx = self.event_tx.clone();
        let running = self.running.clone();
        
        tokio::spawn(async move {
            let mut buf = vec![0u8; 65536];
            
            while running.load(std::sync::atomic::Ordering::SeqCst) {
                match socket.recv_from(&mut buf).await {
                    Ok((len, addr)) => {
                        let data = Bytes::copy_from_slice(&buf[..len]);
                        
                        // Track bandwidth
                        bandwidth_tracker.record_incoming(len).await;
                        if !bandwidth_mgr.check_incoming(len).await {
                            continue; // Drop packet if bandwidth exceeded
                        }
                        
                        // Decrypt
                        let data = match encryption.decrypt(&data, &[]).await {
                            Ok(d) => d,
                            Err(e) => {
                                debug!("Failed to decrypt packet from {}: {}", addr, e);
                                continue;
                            }
                        };
                        
                        // Decompress
                        let data = match compression.decompress(&data) {
                            Ok(d) => d,
                            Err(e) => {
                                debug!("Failed to decompress packet from {}: {}", addr, e);
                                continue;
                            }
                        };
                        
                        // Reassemble fragments
                        let packets = match fragmentation.reassemble(addr, data).await {
                            Ok(p) => p,
                            Err(e) => {
                                debug!("Failed to reassemble packet from {}: {}", addr, e);
                                continue;
                            }
                        };
                        
                        // Process packets
                        for packet in packets {
                            // Handle reliability
                            let processed = reliability.process_packet(addr, packet).await;
                            
                            for packet in processed {
                                // Route to connection
                                let conns = connections.read().await;
                                if let Some(conn) = conns.get(&addr) {
                                    if let Err(e) = conn.handle_packet(packet).await {
                                        debug!("Connection error for {}: {}", addr, e);
                                    }
                                } else {
                                    // New connection attempt
                                    let _ = event_tx.send(RakNetEvent::NewConnection(addr)).await;
                                }
                            }
                        }
                    }
                    Err(e) => {
                        if running.load(std::sync::atomic::Ordering::SeqCst) {
                            error!("Socket receive error: {}", e);
                        }
                    }
                }
            }
        });
    }

    /// Start connection management loop
    async fn start_connection_loop(&self) {
        let connections = self.connections.clone();
        let running = self.running.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(1));
            
            while running.load(std::sync::atomic::Ordering::SeqCst) {
                interval.tick().await;
                
                let mut to_remove = Vec::new();
                
                let conns = connections.read().await;
                for (addr, conn) in conns.iter() {
                    if conn.is_timed_out().await {
                        to_remove.push(*addr);
                    }
                }
                drop(conns);
                
                if !to_remove.is_empty() {
                    let mut conns = connections.write().await;
                    for addr in to_remove {
                        if let Some(conn) = conns.remove(&addr) {
                            let _ = conn.disconnect().await;
                            debug!("Removed timed out connection: {}", addr);
                        }
                    }
                }
            }
        });
    }

    /// Start keepalive/ping loop
    async fn start_keepalive_loop(&self) {
        let connections = self.connections.clone();
        let running = self.running.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            
            while running.load(std::sync::atomic::Ordering::SeqCst) {
                interval.tick().await;
                
                let conns = connections.read().await;
                for conn in conns.values() {
                    let _ = conn.send_ping().await;
                }
            }
        });
    }

    /// Get connection count
    pub async fn connection_count(&self) -> usize {
        self.connections.read().await.len()
    }

    /// Get connection
    pub async fn get_connection(&self, addr: SocketAddr) -> Option<Arc<Connection>> {
        self.connections.read().await.get(&addr).cloned()
    }

    /// Get GUID
    pub fn guid(&self) -> u64 {
        self.guid
    }
}

/// RakNet events
#[derive(Debug, Clone)]
pub enum RakNetEvent {
    NewConnection(SocketAddr),
    ConnectionEstablished(SocketAddr),
    ConnectionLost(SocketAddr, String),
    PacketReceived(SocketAddr, Packet),
}