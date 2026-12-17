//! State management - Global, player, and entity state

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// State manager
pub struct StateManager {
    global: Arc<RwLock<HashMap<String, StateValue>>>,
    player: Arc<RwLock<HashMap<u32, HashMap<String, StateValue>>>>,
    entity: Arc<RwLock<HashMap<u64, HashMap<String, StateValue>>>>,
    resource: Arc<RwLock<HashMap<String, HashMap<String, StateValue>>>>,
    listeners: Arc<RwLock<HashMap<String, Vec<StateListener>>>>,
}

/// State value with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateValue {
    pub value: serde_json::Value,
    pub owner: StateOwner,
    pub persistent: bool,
    pub synced: bool,
    pub version: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum StateOwner {
    Server,
    Resource(String),
    Player(u32),
    Entity(u64),
    Global,
}

/// State change listener
struct StateListener {
    key: String,
    callback: Arc<dyn Fn(&str, &StateValue, &StateValue) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync>,
}

impl StateManager {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            global: Arc::new(RwLock::new(HashMap::new())),
            player: Arc::new(RwLock::new(HashMap::new())),
            entity: Arc::new(RwLock::new(HashMap::new())),
            resource: Arc::new(RwLock::new(HashMap::new())),
            listeners: Arc::new(RwLock::new(HashMap::new())),
        })
    }
    
    // Global state
    
    pub async fn set_global(&self, key: &str, value: serde_json::Value) -> Result<()> {
        self.set_global_with_options(key, value, false, false).await
    }
    
    pub async fn set_global_persistent(&self, key: &str, value: serde_json::Value) -> Result<()> {
        self.set_global_with_options(key, value, true, false).await
    }
    
    pub async fn set_global_synced(&self, key: &str, value: serde_json::Value) -> Result<()> {
        self.set_global_with_options(key, value, false, true).await
    }
    
    async fn set_global_with_options(&self, key: &str, value: serde_json::Value, persistent: bool, synced: bool) -> Result<()> {
        let mut global = self.global.write().await;
        
        let old = global.get(key).cloned();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        let new_value = StateValue {
            value,
            owner: StateOwner::Global,
            persistent,
            synced,
            version: old.as_ref().map(|v| v.version + 1).unwrap_or(1),
            updated_at: now,
        };
        
        global.insert(key.to_string(), new_value.clone());
        
        // Notify listeners
        if let Some(old) = old {
            self.notify_listeners(key, &old, &new_value).await;
        }
        
        Ok(())
    }
    
    pub async fn get_global(&self, key: &str) -> Option<serde_json::Value> {
        self.global.read().await.get(key).map(|v| v.value.clone())
    }
    
    pub async fn get_global_typed<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
        self.get_global(key).await.and_then(|v| serde_json::from_value(v).ok())
    }
    
    pub async fn delete_global(&self, key: &str) -> Result<()> {
        let mut global = self.global.write().await;
        if let Some(old) = global.remove(key) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64;
            let new = StateValue {
                value: serde_json::Value::Null,
                owner: StateOwner::Global,
                persistent: false,
                synced: false,
                version: old.version + 1,
                updated_at: now,
            };
            self.notify_listeners(key, &old, &new).await;
        }
        Ok(())
    }
    
    pub async fn has_global(&self, key: &str) -> bool {
        self.global.read().await.contains_key(key)
    }
    
    // Player state
    
    pub async fn set_player(&self, player: u32, key: &str, value: serde_json::Value) -> Result<()> {
        self.set_player_with_options(player, key, value, false, false).await
    }
    
    pub async fn set_player_persistent(&self, player: u32, key: &str, value: serde_json::Value) -> Result<()> {
        self.set_player_with_options(player, key, value, true, false).await
    }
    
    pub async fn set_player_synced(&self, player: u32, key: &str, value: serde_json::Value) -> Result<()> {
        self.set_player_with_options(player, key, value, false, true).await
    }
    
    async fn set_player_with_options(&self, player: u32, key: &str, value: serde_json::Value, persistent: bool, synced: bool) -> Result<()> {
        let mut player_state = self.player.write().await;
        let state = player_state.entry(player).or_default();
        
        let old = state.get(key).cloned();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        let new_value = StateValue {
            value,
            owner: StateOwner::Player(player),
            persistent,
            synced,
            version: old.as_ref().map(|v| v.version + 1).unwrap_or(1),
            updated_at: now,
        };
        
        state.insert(key.to_string(), new_value.clone());
        
        if let Some(old) = old {
            self.notify_listeners(&format!("player:{}:{}", player, key), &old, &new_value).await;
        }
        
        Ok(())
    }
    
    pub async fn get_player(&self, player: u32, key: &str) -> Option<serde_json::Value> {
        self.player.read().await
            .get(&player)
            .and_then(|s| s.get(key))
            .map(|v| v.value.clone())
    }
    
    pub async fn get_player_typed<T: for<'de> Deserialize<'de>>(&self, player: u32, key: &str) -> Option<T> {
        self.get_player(player, key).await.and_then(|v| serde_json::from_value(v).ok())
    }
    
    pub async fn delete_player(&self, player: u32, key: &str) -> Result<()> {
        let mut player_state = self.player.write().await;
        if let Some(state) = player_state.get_mut(&player) {
            if let Some(old) = state.remove(key) {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as u64;
                let new = StateValue {
                    value: serde_json::Value::Null,
                    owner: StateOwner::Player(player),
                    persistent: false,
                    synced: false,
                    version: old.version + 1,
                    updated_at: now,
                };
                self.notify_listeners(&format!("player:{}:{}", player, key), &old, &new).await;
            }
        }
        Ok(())
    }
    
    pub async fn get_all_player(&self, player: u32) -> HashMap<String, serde_json::Value> {
        self.player.read().await
            .get(&player)
            .map(|s| s.iter().map(|(k, v)| (k.clone(), v.value.clone())).collect())
            .unwrap_or_default()
    }
    
    pub async fn clear_player(&self, player: u32) -> Result<()> {
        self.player.write().await.remove(&player);
        Ok(())
    }
    
    // Entity state
    
    pub async fn set_entity(&self, entity: u64, key: &str, value: serde_json::Value) -> Result<()> {
        let mut entity_state = self.entity.write().await;
        let state = entity_state.entry(entity).or_default();
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        let new_value = StateValue {
            value,
            owner: StateOwner::Entity(entity),
            persistent: false,
            synced: false,
            version: 1,
            updated_at: now,
        };
        
        state.insert(key.to_string(), new_value);
        Ok(())
    }
    
    pub async fn get_entity(&self, entity: u64, key: &str) -> Option<serde_json::Value> {
        self.entity.read().await
            .get(&entity)
            .and_then(|s| s.get(key))
            .map(|v| v.value.clone())
    }
    
    pub async fn delete_entity(&self, entity: u64, key: &str) -> Result<()> {
        let mut entity_state = self.entity.write().await;
        if let Some(state) = entity_state.get_mut(&entity) {
            state.remove(key);
        }
        Ok(())
    }
    
    pub async fn clear_entity(&self, entity: u64) -> Result<()> {
        self.entity.write().await.remove(&entity);
        Ok(())
    }
    
    // Resource state
    
    pub async fn set_resource(&self, resource: &str, key: &str, value: serde_json::Value) -> Result<()> {
        let mut resource_state = self.resource.write().await;
        let state = resource_state.entry(resource.to_string()).or_default();
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        let new_value = StateValue {
            value,
            owner: StateOwner::Resource(resource.to_string()),
            persistent: true,
            synced: false,
            version: 1,
            updated_at: now,
        };
        
        state.insert(key.to_string(), new_value);
        Ok(())
    }
    
    pub async fn get_resource(&self, resource: &str, key: &str) -> Option<serde_json::Value> {
        self.resource.read().await
            .get(resource)
            .and_then(|s| s.get(key))
            .map(|v| v.value.clone())
    }
    
    pub async fn get_all_resource(&self, resource: &str) -> HashMap<String, serde_json::Value> {
        self.resource.read().await
            .get(resource)
            .map(|s| s.iter().map(|(k, v)| (k.clone(), v.value.clone())).collect())
            .unwrap_or_default()
    }
    
    pub async fn delete_resource(&self, resource: &str, key: &str) -> Result<()> {
        let mut resource_state = self.resource.write().await;
        if let Some(state) = resource_state.get_mut(resource) {
            state.remove(key);
        }
        Ok(())
    }
    
    pub async fn clear_resource(&self, resource: &str) -> Result<()> {
        self.resource.write().await.remove(resource);
        Ok(())
    }
    
    // Listeners
    
    pub async fn listen<F>(&self, key: &str, callback: F) -> Result<()>
    where
        F: Fn(&str, &StateValue, &StateValue) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync + 'static,
    {
        let listener = StateListener {
            key: key.to_string(),
            callback: Arc::new(callback),
        };
        
        self.listeners.write().await
            .entry(key.to_string())
            .or_default()
            .push(listener);
        
        Ok(())
    }
    
    async fn notify_listeners(&self, key: &str, old: &StateValue, new: &StateValue) {
        if let Some(listeners) = self.listeners.read().await.get(key) {
            for listener in listeners {
                if let Err(e) = listener.callback(key, old, new).await {
                    warn!("State listener error for {}: {}", key, e);
                }
            }
        }
    }
    
    // Utility
    
    pub async fn increment_global(&self, key: &str, by: i64) -> Result<i64> {
        let current = self.get_global_typed::<i64>(key).await.unwrap_or(0);
        let new = current + by;
        self.set_global(key, serde_json::json!(new)).await?;
        Ok(new)
    }
    
    pub async fn increment_player(&self, player: u32, key: &str, by: i64) -> Result<i64> {
        let current = self.get_player_typed::<i64>(player, key).await.unwrap_or(0);
        let new = current + by;
        self.set_player(player, key, serde_json::json!(new)).await?;
        Ok(new)
    }
    
    pub async fn append_global_array(&self, key: &str, value: serde_json::Value) -> Result<()> {
        let mut arr = self.get_global_typed::<Vec<serde_json::Value>>(key).await.unwrap_or_default();
        arr.push(value);
        self.set_global(key, serde_json::json!(arr)).await
    }
    
    pub async fn remove_global_array(&self, key: &str, value: &serde_json::Value) -> Result<()> {
        let mut arr = self.get_global_typed::<Vec<serde_json::Value>>(key).await.unwrap_or_default();
        arr.retain(|v| v != value);
        self.set_global(key, serde_json::json!(arr)).await
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.global.write().await.clear();
        self.player.write().await.clear();
        self.entity.write().await.clear();
        self.resource.write().await.clear();
        self.listeners.write().await.clear();
        info!("StateManager shut down");
        Ok(())
    }
}

/// State bags for entity components
pub mod bag {
    use super::*;
    use crate::entity::{EntityId, EntityManager};
    
    pub struct StateBag {
        entity: EntityId,
        manager: Arc<StateManager>,
    }
    
    impl StateBag {
        pub fn new(entity: EntityId, manager: Arc<StateManager>) -> Self {
            Self { entity, manager }
        }
        
        pub async fn set(&self, key: &str, value: serde_json::Value) -> Result<()> {
            self.manager.set_entity(self.entity.0, key, value).await
        }
        
        pub async fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
            self.manager.get_entity(self.entity.0, key).await
                .and_then(|v| serde_json::from_value(v).ok())
        }
        
        pub async fn delete(&self, key: &str) -> Result<()> {
            self.manager.delete_entity(self.entity.0, key).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_state_manager() {
        let manager = StateManager::new().await.unwrap();
        
        manager.set_global("test", serde_json::json!("value")).await.unwrap();
        assert_eq!(manager.get_global("test").await, Some(serde_json::json!("value")));
        
        manager.set_player(1, "money", serde_json::json!(5000)).await.unwrap();
        assert_eq!(manager.get_player(1, "money").await, Some(serde_json::json!(5000)));
        
        let new_money = manager.increment_player(1, "money", 100).await.unwrap();
        assert_eq!(new_money, 5100);
    }
}