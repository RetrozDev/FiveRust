//! Networking primitives for resources

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::{RwLock, mpsc};
use serde::{Deserialize, Serialize};
use bytes::Bytes;

/// Network manager for resources
pub struct NetworkManager {
    channels: Arc<RwLock<HashMap<String, NetworkChannel>>>,
    server_sender: Option<mpsc::UnboundedSender<NetworkPacket>>,
}

#[derive(Debug, Clone)]
struct NetworkChannel {
    name: String,
    reliable: bool,
    subscribers: Vec<u32>,  // Player server IDs
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkPacket {
    pub channel: String,
    pub data: Bytes,
    pub reliable: bool,
    pub target: PacketTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PacketTarget {
    All,
    Player(u32),
    Players(Vec<u32>),
    Except(u32),
    Server,
}

impl NetworkManager {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            channels: Arc::new(RwLock::new(HashMap::new())),
            server_sender: None,
        })
    }
    
    pub fn set_server_sender(&mut self, sender: mpsc::UnboundedSender<NetworkPacket>) {
        self.server_sender = Some(sender);
    }
    
    /// Create a network channel
    pub async fn create_channel(&self, name: &str, reliable: bool) -> Result<()> {
        let mut channels = self.channels.write().await;
        if channels.contains_key(name) {
            return Err(anyhow::anyhow!("Channel already exists: {}", name));
        }
        
        channels.insert(name.to_string(), NetworkChannel {
            name: name.to_string(),
            reliable,
            subscribers: Vec::new(),
        });
        
        info!("Created network channel: {} (reliable: {})", name, reliable);
        Ok(())
    }
    
    /// Subscribe player to channel
    pub async fn subscribe(&self, channel: &str, player: u32) -> Result<()> {
        let mut channels = self.channels.write().await;
        if let Some(ch) = channels.get_mut(channel) {
            if !ch.subscribers.contains(&player) {
                ch.subscribers.push(player);
            }
        }
        Ok(())
    }
    
    /// Unsubscribe player from channel
    pub async fn unsubscribe(&self, channel: &str, player: u32) -> Result<()> {
        let mut channels = self.channels.write().await;
        if let Some(ch) = channels.get_mut(channel) {
            ch.subscribers.retain(|p| *p != player);
        }
        Ok(())
    }
    
    /// Send packet on channel
    pub async fn send(&self, channel: &str, data: &[u8], target: PacketTarget) -> Result<()> {
        let reliable = {
            let channels = self.channels.read().await;
            channels.get(channel).map(|c| c.reliable).unwrap_or(false)
        };
        
        let packet = NetworkPacket {
            channel: channel.to_string(),
            data: Bytes::copy_from_slice(data),
            reliable,
            target,
        };
        
        if let Some(sender) = &self.server_sender {
            sender.send(packet)?;
        }
        
        Ok(())
    }
    
    /// Send to all players
    pub async fn broadcast(&self, channel: &str, data: &[u8]) -> Result<()> {
        self.send(channel, data, PacketTarget::All).await
    }
    
    /// Send to specific player
    pub async fn send_to(&self, channel: &str, data: &[u8], player: u32) -> Result<()> {
        self.send(channel, data, PacketTarget::Player(player)).await
    }
    
    /// Send to multiple players
    pub async fn send_to_players(&self, channel: &str, data: &[u8], players: &[u32]) -> Result<()> {
        self.send(channel, data, PacketTarget::Players(players.to_vec())).await
    }
    
    /// Send to all except one
    pub async fn send_except(&self, channel: &str, data: &[u8], except: u32) -> Result<()> {
        self.send(channel, data, PacketTarget::Except(except)).await
    }
    
    /// Send to server
    pub async fn send_to_server(&self, channel: &str, data: &[u8]) -> Result<()> {
        self.send(channel, data, PacketTarget::Server).await
    }
    
    /// Register channel handler
    pub async fn on_packet<F>(&self, channel: &str, handler: F) -> Result<()>
    where
        F: Fn(&[u8], u32) -> Result<()> + Send + Sync + 'static,
    {
        // This would register a handler for incoming packets
        // Implementation depends on server integration
        Ok(())
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.channels.write().await.clear();
        info!("NetworkManager shut down");
        Ok(())
    }
}

/// High-level networking for resources
pub mod resource {
    use super::*;
    
    /// Client-side network API
    pub struct ClientNetwork {
        manager: Arc<NetworkManager>,
    }
    
    impl ClientNetwork {
        pub fn new(manager: Arc<NetworkManager>) -> Self {
            Self { manager }
        }
        
        /// Trigger server event
        pub async fn trigger_server(&self, event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
            }))?;
            self.manager.send_to_server("events", &data).await
        }
        
        /// Trigger server event (fire and forget)
        pub async fn trigger_server_latent(&self, event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
                "latent": true,
            }))?;
            self.manager.send_to_server("events_latent", &data).await
        }
    }
    
    /// Server-side network API
    pub struct ServerNetwork {
        manager: Arc<NetworkManager>,
    }
    
    impl ServerNetwork {
        pub fn new(manager: Arc<NetworkManager>) -> Self {
            Self { manager }
        }
        
        /// Trigger client event for specific player
        pub async fn trigger_client(&self, player: u32, event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
            }))?;
            self.manager.send_to("events", &data, player).await
        }
        
        /// Trigger client event for multiple players
        pub async fn trigger_clients(&self, players: &[u32], event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
            }))?;
            self.manager.send_to_players("events", &data, players).await
        }
        
        /// Trigger client event for all players
        pub async fn trigger_all_clients(&self, event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
            }))?;
            self.manager.broadcast("events", &data).await
        }
        
        /// Trigger client event for all except one
        pub async fn trigger_all_except(&self, except: u32, event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
            }))?;
            self.manager.send_except("events", &data, except).await
        }
        
        /// Trigger latent client event (large payloads)
        pub async fn trigger_client_latent(&self, player: u32, event: &str, args: &[serde_json::Value]) -> Result<()> {
            let data = serde_json::to_vec(&serde_json::json!({
                "event": event,
                "args": args,
                "latent": true,
            }))?;
            self.manager.send_to("events_latent", &data, player).await
        }
    }
    
    /// Network entity synchronization
    pub mod sync {
        use super::*;
        use crate::entity::{EntityId, EntityManager};
        use crate::component::{Transform, NetworkSync as NetworkSyncComponent};
        
        pub struct NetworkSyncSystem {
            network: Arc<ServerNetwork>,
            entity_manager: Arc<EntityManager>,
        }
        
        impl NetworkSyncSystem {
            pub fn new(network: Arc<ServerNetwork>, entity_manager: Arc<EntityManager>) -> Self {
                Self { network, entity_manager }
            }
            
            pub async fn sync_entity(&self, entity: EntityId) -> Result<()> {
                // Get network sync component
                let sync = self.entity_manager.get_component::<NetworkSyncComponent>(entity).await;
                let transform = self.entity_manager.get_component::<Transform>(entity).await;
                
                if let (Some(sync), Some(transform)) = (sync, transform) {
                    if let Some(net_id) = sync.network_id {
                        // Broadcast position update
                        self.network.trigger_all_clients("entitySync", &[
                            serde_json::to_value(net_id)?,
                            serde_json::json!({
                                "position": [transform.position.x, transform.position.y, transform.position.z],
                                "rotation": [transform.rotation.x, transform.rotation.y, transform.rotation.z, transform.rotation.w],
                            }),
                        ]).await?;
                    }
                }
                
                Ok(())
            }
            
            pub async fn sync_all(&self) -> Result<()> {
                // Sync all networked entities
                Ok(())
            }
        }
    }
}

/// Serialization helpers
pub mod serde {
    use super::*;
    use serde::{Serialize, Deserialize};
    use bytes::{BytesMut, BufMut};
    
    pub trait NetworkSerializable: Serialize + for<'de> Deserialize<'de> {
        fn to_bytes(&self) -> Result<Bytes> {
            let mut buf = BytesMut::new();
            rmp_serde::encode::write(&mut buf, self)?;
            Ok(buf.freeze())
        }
        
        fn from_bytes(bytes: &[u8]) -> Result<Self> {
            rmp_serde::from_read_ref(bytes).map_err(Into::into)
        }
    }
    
    impl<T: Serialize + for<'de> Deserialize<'de>> NetworkSerializable for T {}
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_network_manager() {
        let manager = NetworkManager::new().await.unwrap();
        
        manager.create_channel("test", true).await.unwrap();
        manager.subscribe("test", 1).await.unwrap();
        
        let data = b"hello";
        manager.broadcast("test", data).await.unwrap();
    }
}