//! Network configuration

use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub bind: BindConfig,
    pub raknet: RakNetConfig,
    pub http: HttpConfig,
    pub voice: VoiceNetworkConfig,
    pub encryption: EncryptionConfig,
    pub compression: CompressionConfig,
    pub limits: NetworkLimits,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            bind: BindConfig::default(),
            raknet: RakNetConfig::default(),
            http: HttpConfig::default(),
            voice: VoiceNetworkConfig::default(),
            encryption: EncryptionConfig::default(),
            compression: CompressionConfig::default(),
            limits: NetworkLimits::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BindConfig {
    pub game_udp: SocketAddr,
    pub game_tcp: SocketAddr,
    pub http: SocketAddr,
    pub voice_udp: Option<SocketAddr>,
    pub rcon: Option<SocketAddr>,
}

impl Default for BindConfig {
    fn default() -> Self {
        Self {
            game_udp: "0.0.0.0:30120".parse().unwrap(),
            game_tcp: "0.0.0.0:30120".parse().unwrap(),
            http: "0.0.0.0:30121".parse().unwrap(),
            voice_udp: Some("0.0.0.0:30130".parse().unwrap()),
            rcon: Some("127.0.0.1:30122".parse().unwrap()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RakNetConfig {
    pub max_connections: u32,
    pub mtu: u16,
    pub timeout_ms: u32,
    pub ping_interval_ms: u32,
    pub reliability: ReliabilityConfig,
    pub fragmentation: FragmentationConfig,
    pub bandwidth: BandwidthConfig,
}

impl Default for RakNetConfig {
    fn default() -> Self {
        Self {
            max_connections: 1024,
            mtu: 1400,
            timeout_ms: 10000,
            ping_interval_ms: 500,
            reliability: ReliabilityConfig::default(),
            fragmentation: FragmentationConfig::default(),
            bandwidth: BandwidthConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReliabilityConfig {
    pub max_retries: u8,
    pub retry_interval_ms: u32,
    pub ack_delay_ms: u32,
    pub window_size: u32,
}

impl Default for ReliabilityConfig {
    fn default() -> Self {
        Self {
            max_retries: 10,
            retry_interval_ms: 100,
            ack_delay_ms: 50,
            window_size: 32,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FragmentationConfig {
    pub enabled: bool,
    pub max_fragment_size: u16,
}

impl Default for FragmentationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_fragment_size: 1200,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpConfig {
    pub enabled: bool,
    pub workers: usize,
    pub max_body_size: usize,
    pub request_timeout: Duration,
    pub cors: CorsConfig,
    pub rate_limit: RateLimitConfig,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            workers: 4,
            max_body_size: 10 * 1024 * 1024,
            request_timeout: Duration::from_secs(30),
            cors: CorsConfig::default(),
            rate_limit: RateLimitConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorsConfig {
    pub enabled: bool,
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<String>,
    pub allowed_headers: Vec<String>,
    pub max_age: u32,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            allowed_origins: vec!["*".to_string()],
            allowed_methods: vec!["GET".to_string(), "POST".to_string(), "OPTIONS".to_string()],
            allowed_headers: vec!["Content-Type".to_string(), "Authorization".to_string()],
            max_age: 3600,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    pub enabled: bool,
    pub requests_per_minute: u32,
    pub burst: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            requests_per_minute: 120,
            burst: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceNetworkConfig {
    pub enabled: bool,
    pub codec: VoiceCodec,
    pub sample_rate: u32,
    pub channels: u8,
    pub bitrate: u32,
    pub jitter_buffer_ms: u32,
    pub encryption: bool,
}

impl Default for VoiceNetworkConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            codec: VoiceCodec::Opus,
            sample_rate: 48000,
            channels: 1,
            bitrate: 32000,
            jitter_buffer_ms: 40,
            encryption: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VoiceCodec {
    Opus,
    Silk,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionConfig {
    pub enabled: bool,
    pub algorithm: EncryptionAlgorithm,
    pub key_rotation_interval: Duration,
    pub handshake_timeout: Duration,
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            algorithm: EncryptionAlgorithm::XChaCha20Poly1305,
            key_rotation_interval: Duration::from_secs(3600),
            handshake_timeout: Duration::from_secs(10),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EncryptionAlgorithm {
    XChaCha20Poly1305,
    Aes256Gcm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CompressionAlgorithm {
    Zstd,
    Lz4,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkLimits {
    pub max_packet_size: usize,
    pub max_queued_packets: usize,
    pub max_fragments_per_packet: u8,
    pub max_rpc_per_tick: u32,
    pub max_events_per_tick: u32,
    pub max_entities_per_player: u32,
    pub player_timeout: Duration,
}

impl Default for NetworkLimits {
    fn default() -> Self {
        Self {
            max_packet_size: 1400,
            max_queued_packets: 1000,
            max_fragments_per_packet: 16,
            max_rpc_per_tick: 100,
            max_events_per_tick: 500,
            max_entities_per_player: 2000,
            player_timeout: Duration::from_secs(30),
        }
    }
}