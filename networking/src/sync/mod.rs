//! Entity synchronization (OneSync compatible)

use crate::{SyncConfig};
use std::sync::Arc;
use std::collections::HashMap;
use std::time::Duration;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use crate::raknet::RakNetManager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub network_id: u32,
    pub entity_type: EntityType,
    pub position: [f32; 3],
    pub rotation: [f32; 4], // quaternion
    pub velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub model_hash: u32,
    pub owner: Option<u32>,
    pub state_bag: serde_json::Value,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EntityType {
    Ped,
    Vehicle,
    Object,
    Pickup,
    Blip,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncPacket {
    pub entities: Vec<EntitySnapshot>,
    pub timestamp: u64,
    pub frame: u64,
}

pub struct SyncManager {
    config: SyncConfig,
    raknet: Arc<RakNetManager>,
    entities: Arc<RwLock<HashMap<u32, EntitySnapshot>>>,
    player_radius: Arc<RwLock<HashMap<u32, f32>>>,
    frame_counter: Arc<tokio::sync::Mutex<u64>>,
}

impl SyncManager {
    pub async fn new(config: SyncConfig, raknet: Arc<RakNetManager>) -> Result<Self> {
        info!("Initializing Sync Manager");
        Ok(Self {
            config,
            raknet,
            entities: Arc::new(RwLock::new(HashMap::new())),
            player_radius: Arc::new(RwLock::new(HashMap::new())),
            frame_counter: Arc::new(tokio::sync::Mutex::new(0)),
        })
    }

    pub async fn register_entity(&self, entity: EntitySnapshot) -> Result<()> {
        self.entities.write().await.insert(entity.network_id, entity);
        Ok(())
    }

    pub async fn unregister_entity(&self, network_id: u32) -> Result<()> {
        self.entities.write().await.remove(&network_id);
        Ok(())
    }

    pub async fn update_entity(&self, network_id: u32, update: EntitySnapshot) -> Result<()> {
        self.entities.write().await.insert(network_id, update);
        Ok(())
    }

    pub async fn set_player_radius(&self, player: u32, radius: f32) -> Result<()> {
        self.player_radius.write().await.insert(player, radius);
        Ok(())
    }

    pub async fn get_entities_for_player(&self, player: u32, player_pos: [f32; 3]) -> Vec<EntitySnapshot> {
        let radius = self.player_radius.read().await.get(&player).copied().unwrap_or(500.0);
        let entities = self.entities.read().await;
        
        entities.values()
            .filter(|e| {
                if let Some(owner) = e.owner {
                    owner == player
                } else {
                    let dx = e.position[0] - player_pos[0];
                    let dy = e.position[1] - player_pos[1];
                    let dz = e.position[2] - player_pos[2];
                    (dx*dx + dy*dy + dz*dz) <= radius * radius
                }
            })
            .cloned()
            .collect()
    }

    pub async fn broadcast_snapshot(&self) -> Result<()> {
        let frame = {
            let mut fc = self.frame_counter.lock().await;
            *fc += 1;
            *fc
        };

        let entities = self.entities.read().await;
        let snapshot = SyncPacket {
            entities: entities.values().cloned().collect(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            frame,
        };

        // Broadcast to all players (would use raknet)
        debug!("Broadcasting sync snapshot: {} entities, frame {}", snapshot.entities.len(), frame);
        Ok(())
    }

    pub async fn start(&self) -> Result<()> {
        info!("Sync Manager started");
        
        let config = self.config.clone();
        let manager = self.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(config.sync_rate_ms as u64));
            loop {
                interval.tick().await;
                if let Err(e) = manager.broadcast_snapshot().await {
                    warn!("Sync broadcast error: {}", e);
                }
            }
        });
        
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        info!("Sync Manager stopped");
        Ok(())
    }
}

impl Clone for SyncManager {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            raknet: self.raknet.clone(),
            entities: self.entities.clone(),
            player_radius: self.player_radius.clone(),
            frame_counter: self.frame_counter.clone(),
        }
    }
}