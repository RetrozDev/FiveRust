//! Voice chat (Opus/Silk)

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, debug};
use tokio::sync::RwLock;
use std::collections::HashMap;
use crate::raknet::RakNetManager;

#[cfg(feature = "opus")]
use opus;

#[derive(Debug, Clone, Copy)]
pub enum VoiceCodec {
    Opus,
    Silk,
}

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

struct VoicePlayer {
    player_id: u32,
    speaking: bool,
    volume: f32,
    encoder: Option<Box<dyn VoiceEncoder>>,
    decoder: Option<Box<dyn VoiceDecoder>>,
}

trait VoiceEncoder: Send + Sync {
    fn encode(&mut self, pcm: &[i16]) -> Result<Vec<u8>>;
    fn bitrate(&self) -> u32;
}

trait VoiceDecoder: Send + Sync {
    fn decode(&mut self, data: &[u8]) -> Result<Vec<i16>>;
}

#[cfg(feature = "opus")]
struct OpusEncoder {
    encoder: opus::Encoder,
    sample_rate: u32,
    channels: u8,
}

#[cfg(feature = "opus")]
impl VoiceEncoder for OpusEncoder {
    fn encode(&mut self, pcm: &[i16]) -> Result<Vec<u8>> {
        let mut output = vec![0u8; 4000];
        let len = self.encoder.encode(pcm, &mut output)?;
        output.truncate(len);
        Ok(output)
    }
    
    fn bitrate(&self) -> u32 {
        self.encoder.get_bitrate().unwrap_or(32000)
    }
}

#[cfg(feature = "opus")]
struct OpusDecoder {
    decoder: opus::Decoder,
}

#[cfg(feature = "opus")]
impl VoiceDecoder for OpusDecoder {
    fn decode(&mut self, data: &[u8]) -> Result<Vec<i16>> {
        let mut pcm = vec![0i16; 960 * 2];
        let len = self.decoder.decode(Some(data), &mut pcm, false)?;
        pcm.truncate(len);
        Ok(pcm)
    }
}

pub struct VoiceManager {
    config: VoiceConfig,
    raknet: Arc<RakNetManager>,
    players: Arc<RwLock<HashMap<u32, VoicePlayer>>>,
    channels: Arc<RwLock<HashMap<u32, Vec<u32>>>>, // channel -> players
}

impl VoiceManager {
    pub async fn new(config: VoiceConfig, raknet: Arc<RakNetManager>) -> Result<Self> {
        info!("Initializing Voice Manager ({:?})", config.codec);
        
        #[cfg(feature = "opus")]
        {
            opus::init().ok();
        }
        
        Ok(Self {
            config,
            raknet,
            players: Arc::new(RwLock::new(HashMap::new())),
            channels: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn add_player(&self, player_id: u32) -> Result<()> {
        let encoder = None;
        let decoder = None;
        
        #[cfg(feature = "opus")]
        if self.config.codec == VoiceCodec::Opus {
            let encoder = Some(Box::new(OpusEncoder {
                encoder: opus::Encoder::new(self.config.sample_rate, 
                    opus::Channels::Mono, opus::Application::Voip)?,
                sample_rate: self.config.sample_rate,
                channels: self.config.channels,
            }) as Box<dyn VoiceEncoder>);
            
            let decoder = Some(Box::new(OpusDecoder {
                decoder: opus::Decoder::new(self.config.sample_rate, 
                    opus::Channels::Mono)?,
            }) as Box<dyn VoiceDecoder>);
        }

        let player = VoicePlayer {
            player_id,
            speaking: false,
            volume: 1.0,
            encoder,
            decoder,
        };

        self.players.write().await.insert(player_id, player);
        debug!("Added voice player: {}", player_id);
        Ok(())
    }

    pub async fn remove_player(&self, player_id: u32) -> Result<()> {
        self.players.write().await.remove(&player_id);
        // Remove from all channels
        let mut channels = self.channels.write().await;
        for players in channels.values_mut() {
            players.retain(|&p| p != player_id);
        }
        debug!("Removed voice player: {}", player_id);
        Ok(())
    }

    pub async fn set_speaking(&self, player_id: u32, speaking: bool) -> Result<()> {
        if let Some(player) = self.players.write().await.get_mut(&player_id) {
            player.speaking = speaking;
        }
        Ok(())
    }

    pub async fn set_volume(&self, player_id: u32, volume: f32) -> Result<()> {
        if let Some(player) = self.players.write().await.get_mut(&player_id) {
            player.volume = volume.clamp(0.0, 2.0);
        }
        Ok(())
    }

    pub async fn join_channel(&self, player_id: u32, channel_id: u32) -> Result<()> {
        let mut channels = self.channels.write().await;
        channels.entry(channel_id).or_default().push(player_id);
        debug!("Player {} joined voice channel {}", player_id, channel_id);
        Ok(())
    }

    pub async fn leave_channel(&self, player_id: u32, channel_id: u32) -> Result<()> {
        if let Some(players) = self.channels.write().await.get_mut(&channel_id) {
            players.retain(|&p| p != player_id);
        }
        debug!("Player {} left voice channel {}", player_id, channel_id);
        Ok(())
    }

    pub async fn process_audio(&self, player_id: u32, pcm: &[i16]) -> Result<Vec<u8>> {
        if let Some(player) = self.players.write().await.get_mut(&player_id) {
            if let Some(encoder) = &mut player.encoder {
                return encoder.encode(pcm);
            }
        }
        Ok(Vec::new())
    }

    pub async fn decode_audio(&self, player_id: u32, data: &[u8]) -> Result<Vec<i16>> {
        if let Some(player) = self.players.write().await.get_mut(&player_id) {
            if let Some(decoder) = &mut player.decoder {
                return decoder.decode(data);
            }
        }
        Ok(Vec::new())
    }

    pub async fn broadcast_to_channel(&self, channel_id: u32, from: u32, _data: &[u8]) -> Result<()> {
        let channels = self.channels.read().await;
        if let Some(players) = channels.get(&channel_id) {
            for &player_id in players {
                if player_id != from {
                    // Send via raknet
                    debug!("Voice: {} -> {} (channel {})", from, player_id, channel_id);
                }
            }
        }
        Ok(())
    }

    pub async fn start(&self) -> Result<()> {
        info!("Voice Manager started");
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        info!("Voice Manager stopped");
        self.players.write().await.clear();
        self.channels.write().await.clear();
        Ok(())
    }
}