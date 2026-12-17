//! FiveRust Networking - RakNet-compatible protocol
//!
//! Provides:
//! - RakNet-compatible UDP networking
//! - Entity synchronization (OneSync compatible)
//! - RPC system for client-server communication
//! - Voice chat (Opus/Silk)
//! - Encryption (XChaCha20-Poly1305, AES-GCM)
//! - Compression (Zstd, LZ4)
//! - Bandwidth management

pub mod bandwidth;
pub mod compression;
pub mod encryption;
pub mod protocol;
pub mod raknet;
pub mod rpc;
pub mod sync;
pub mod voice;

use std::sync::Arc;
use std::net::SocketAddr;
use anyhow::Result;
use tracing::{info, debug};
use tokio::sync::RwLock;

use self::raknet::RakNetManager;
use self::protocol::ProtocolHandler;
use self::sync::SyncManager;
use self::rpc::RpcManager;
use self::voice::VoiceManager;
use self::encryption::EncryptionManager;
use self::compression::CompressionManager;
use self::bandwidth::BandwidthManager;

/// Network configuration
#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub raknet: RakNetConfig,
    pub protocol: ProtocolConfig,
    pub sync: SyncConfig,
    pub rpc: RpcConfig,
    pub voice: VoiceConfig,
    pub encryption: EncryptionConfig,
    pub compression: CompressionConfig,
    pub bandwidth: BandwidthConfig,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            raknet: RakNetConfig::default(),
            protocol: ProtocolConfig::default(),
            sync: SyncConfig::default(),
            rpc: RpcConfig::default(),
            voice: VoiceConfig::default(),
            encryption: EncryptionConfig::default(),
            compression: CompressionConfig::default(),
            bandwidth: BandwidthConfig::default(),
        }
    }
}

/// Main Network Manager
pub struct NetworkManager {
    config: NetworkConfig,
    raknet: Arc<RakNetManager>,
    protocol: Arc<ProtocolHandler>,
    sync: Arc<SyncManager>,
    rpc: Arc<RpcManager>,
    voice: Arc<VoiceManager>,
    encryption: Arc<EncryptionManager>,
    compression: Arc<CompressionManager>,
    bandwidth: Arc<BandwidthManager>,
    peers: Arc<RwLock<HashMap<SocketAddr, PeerInfo>>>,
    server_addr: Option<SocketAddr>,
    running: Arc<std::sync::atomic::AtomicBool>,
}

impl NetworkManager {
    pub async fn new(config: NetworkConfig) -> Result<Self> {
        info!("Initializing Network Manager...");
        
        let encryption = Arc::new(EncryptionManager::new(config.encryption.clone()).await?);
        let compression = Arc::new(CompressionManager::new(config.compression.clone()).await?);
        let bandwidth = Arc::new(BandwidthManager::new(config.bandwidth.clone()).await?);
        
        let raknet = Arc::new(RakNetManager::new(config.raknet.clone(), encryption.clone(), compression.clone(), bandwidth.clone()).await?);
        let protocol = Arc::new(ProtocolHandler::new(config.protocol.clone()).await?);
        let sync = Arc::new(SyncManager::new(config.sync.clone(), raknet.clone()).await?);
        let rpc = Arc::new(RpcManager::new(config.rpc.clone(), raknet.clone()).await?);
        let voice = Arc::new(VoiceManager::new(config.voice.clone(), raknet.clone()).await?);
        
        let manager = Self {
            config,
            raknet,
            protocol,
            sync,
            rpc,
            voice,
            encryption,
            compression,
            bandwidth,
            peers: Arc::new(RwLock::new(HashMap::new())),
            server_addr: None,
            running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        };
        
        info!("Network Manager initialized");
        Ok(manager)
    }

    /// Start as server
    pub async fn start_server(&mut self, addr: SocketAddr) -> Result<()> {
        info!("Starting network server on {}", addr);
        self.server_addr = Some(addr);
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        
        self.raknet.start_server(addr).await?;
        self.protocol.start().await?;
        self.sync.start().await?;
        self.rpc.start().await?;
        self.voice.start().await?;
        
        info!("Network server started");
        Ok(())
    }

    /// Start as client
    pub async fn start_client(&mut self, server_addr: SocketAddr) -> Result<()> {
        info!("Connecting to server at {}", server_addr);
        self.server_addr = Some(server_addr);
        self.running.store(true, std::sync::atomic::Ordering::SeqCst);
        
        self.raknet.connect(server_addr).await?;
        self.protocol.start().await?;
        self.sync.start().await?;
        self.rpc.start().await?;
        self.voice.start().await?;
        
        info!("Connected to server");
        Ok(())
    }

    /// Stop network
    pub async fn stop(&self) -> Result<()> {
        info!("Stopping network...");
        self.running.store(false, std::sync::atomic::Ordering::SeqCst);
        
        self.voice.stop().await?;
        self.rpc.stop().await?;
        self.sync.stop().await?;
        self.protocol.stop().await?;
        self.raknet.stop().await?;
        
        info!("Network stopped");
        Ok(())
    }

    /// Get RakNet manager
    pub fn raknet(&self) -> &Arc<RakNetManager> {
        &self.raknet
    }

    /// Get sync manager
    pub fn sync(&self) -> &Arc<SyncManager> {
        &self.sync
    }

    /// Get RPC manager
    pub fn rpc(&self) -> &Arc<RpcManager> {
        &self.rpc
    }

    /// Get voice manager
    pub fn voice(&self) -> &Arc<VoiceManager> {
        &self.voice
    }

    /// Get encryption manager
    pub fn encryption(&self) -> &Arc<EncryptionManager> {
        &self.encryption
    }

    /// Get compression manager
    pub fn compression(&self) -> &Arc<CompressionManager> {
        &self.compression
    }

    /// Get bandwidth manager
    pub fn bandwidth(&self) -> &Arc<BandwidthManager> {
        &self.bandwidth
    }

    /// Get connected peers
    pub async fn peers(&self) -> Vec<PeerInfo> {
        self.peers.read().await.values().cloned().collect()
    }

    /// Get peer info
    pub async fn get_peer(&self, addr: SocketAddr) -> Option<PeerInfo> {
        self.peers.read().await.get(&addr).cloned()
    }

    /// Send raw packet
    pub async fn send_packet(&self, addr: SocketAddr, data: &[u8], reliable: bool) -> Result<()> {
        self.raknet.send(addr, data, reliable).await
    }

    /// Broadcast to all peers
    pub async fn broadcast(&self, data: &[u8], reliable: bool) -> Result<()> {
        let peers = self.peers.read().await;
        for addr in peers.keys() {
            self.raknet.send(*addr, data, reliable).await?;
        }
        Ok(())
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// Peer information
#[derive(Debug, Clone)]
pub struct PeerInfo {
    pub addr: SocketAddr,
    pub connected_at: std::time::Instant,
    pub last_packet: std::time::Instant,
    pub ping: u32,
    pub state: PeerState,
    pub player_id: Option<u32>,
    pub encryption_key: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeerState {
    Connecting,
    Connected,
    Disconnecting,
    Disconnected,
}

/// RakNet configuration
#[derive(Debug, Clone)]
pub struct RakNetConfig {
    pub max_connections: u32,
    pub mtu: u16,
    pub timeout_ms: u32,
    pub ping_interval_ms: u32,
    pub max_retries: u8,
    pub window_size: u32,
}

impl Default for RakNetConfig {
    fn default() -> Self {
        Self {
            max_connections: 1024,
            mtu: 1400,
            timeout_ms: 10000,
            ping_interval_ms: 500,
            max_retries: 10,
            window_size: 32,
        }
    }
}

/// Protocol configuration
#[derive(Debug, Clone)]
pub struct ProtocolConfig {
    pub version: u32,
    pub magic: [u8; 16],
}

impl Default for ProtocolConfig {
    fn default() -> Self {
        Self {
            version: 1,
            magic: *b"FIVERUST_NETWORK",
        }
    }
}

/// Sync configuration
#[derive(Debug, Clone)]
pub struct SyncConfig {
    pub max_entities_per_player: u32,
    pub sync_rate_ms: u32,
    pub interpolation_ms: u32,
    pub prediction_enabled: bool,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            max_entities_per_player: 2000,
            sync_rate_ms: 50,
            interpolation_ms: 100,
            prediction_enabled: true,
        }
    }
}

/// RPC configuration
#[derive(Debug, Clone)]
pub struct RpcConfig {
    pub max_pending: usize,
    pub timeout_ms: u32,
    pub max_args_size: usize,
}

impl Default for RpcConfig {
    fn default() -> Self {
        Self {
            max_pending: 1024,
            timeout_ms: 5000,
            max_args_size: 65536,
        }
    }
}

/// Voice configuration
#[derive(Debug, Clone)]
pub struct VoiceConfig {
    pub enabled: bool,
    pub codec: VoiceCodec,
    pub sample_rate: u32,
    pub channels: u8,
    pub bitrate: u32,
    pub jitter_buffer_ms: u32,
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            codec: VoiceCodec::Opus,
            sample_rate: 48000,
            channels: 1,
            bitrate: 32000,
            jitter_buffer_ms: 40,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum VoiceCodec {
    Opus,
    Silk,
}

/// Encryption configuration
#[derive(Debug, Clone)]
pub struct EncryptionConfig {
    pub enabled: bool,
    pub algorithm: EncryptionAlgorithm,
    pub key_rotation_interval: std::time::Duration,
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            algorithm: EncryptionAlgorithm::XChaCha20Poly1305,
            key_rotation_interval: std::time::Duration::from_secs(3600),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum EncryptionAlgorithm {
    XChaCha20Poly1305,
    Aes256Gcm,
}

/// Compression configuration
#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub enabled: bool,
    pub algorithm: CompressionAlgorithm,
    pub level: i32,
    pub min_size: usize,
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            algorithm: CompressionAlgorithm::Zstd,
            level: 3,
            min_size: 64,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CompressionAlgorithm {
    Zstd,
    Lz4,
    None,
}

/// Bandwidth configuration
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

use std::collections::HashMap;