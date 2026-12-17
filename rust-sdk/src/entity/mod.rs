//! Entity Component System - Entity management

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use parking_lot::Mutex;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

/// Unique entity identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub u64);

impl EntityId {
    pub fn new() -> Self {
        // Use a thread-local counter for fast ID generation
        thread_local! {
            static COUNTER: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
        }
        COUNTER.with(|c| {
            let id = c.get();
            c.set(id + 1);
            Self(id)
        })
    }
    
    pub fn from_raw(id: u64) -> Self {
        Self(id)
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

/// Entity archetype for fast component queries
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Archetype(pub u64);

impl Archetype {
    pub fn new() -> Self {
        Self(rand::random())
    }
    
    pub fn with_component(mut self, component_type: u64) -> Self {
        self.0 ^= component_type;
        self
    }
    
    pub fn has_component(&self, component_type: u64) -> bool {
        (self.0 & component_type) != 0
    }
}

impl Default for Archetype {
    fn default() -> Self {
        Self::new()
    }
}

/// Entity with component storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub archetype: Archetype,
    pub components: HashMap<u64, ComponentData>,
    pub tags: Vec<String>,
    pub alive: bool,
}

/// Component data wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentData {
    pub type_id: u64,
    pub data: Vec<u8>,
    pub version: u64,
}

impl Entity {
    pub fn new() -> Self {
        Self {
            id: EntityId::new(),
            archetype: Archetype::new(),
            components: HashMap::new(),
            tags: Vec::new(),
            alive: true,
        }
    }
    
    pub fn with_id(id: EntityId) -> Self {
        let mut entity = Self::new();
        entity.id = id;
        entity
    }
    
    pub fn add_component<T: Component>(&mut self, component: T) -> Result<()> {
        let type_id = T::type_id();
        let data = bincode::serialize(&component)?;
        let version = 1;
        
        self.components.insert(type_id, ComponentData {
            type_id,
            data,
            version,
        });
        
        self.archetype = self.archetype.with_component(type_id);
        Ok(())
    }
    
    pub fn get_component<T: Component>(&self) -> Option<T> {
        let type_id = T::type_id();
        self.components.get(&type_id).and_then(|cd| {
            bincode::deserialize(&cd.data).ok()
        })
    }
    
    pub fn get_component_mut<T: Component>(&mut self) -> Option<&mut T> {
        // This would need a different approach with raw pointers
        None
    }
    
    pub fn remove_component<T: Component>(&mut self) -> Option<T> {
        let type_id = T::type_id();
        self.components.remove(&type_id).and_then(|cd| {
            bincode::deserialize(&cd.data).ok()
        })
    }
    
    pub fn has_component<T: Component>(&self) -> bool {
        let type_id = T::type_id();
        self.components.contains_key(&type_id)
    }
    
    pub fn add_tag(&mut self, tag: &str) {
        if !self.tags.contains(&tag.to_string()) {
            self.tags.push(tag.to_string());
        }
    }
    
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
    }
    
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag.to_string())
    }
    
    pub fn kill(&mut self) {
        self.alive = false;
    }
    
    pub fn is_alive(&self) -> bool {
        self.alive
    }
}

/// Entity Manager - handles entity lifecycle
pub struct EntityManager {
    entities: Arc<RwLock<HashMap<EntityId, Entity>>>,
    archetypes: Arc<RwLock<HashMap<Archetype, Vec<EntityId>>>>,
    tag_index: Arc<RwLock<HashMap<String, Vec<EntityId>>>>,
    component_index: Arc<RwLock<HashMap<u64, Vec<EntityId>>>>,
    next_id: Arc<Mutex<u64>>,
}

impl EntityManager {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            entities: Arc::new(RwLock::new(HashMap::new())),
            archetypes: Arc::new(RwLock::new(HashMap::new())),
            tag_index: Arc::new(RwLock::new(HashMap::new())),
            component_index: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(Mutex::new(1)),
        })
    }
    
    pub async fn create(&self) -> Result<EntityId> {
        let entity = Entity::new();
        let id = entity.id;
        
        self.entities.write().await.insert(id, entity);
        
        debug!("Created entity: {:?}", id);
        Ok(id)
    }
    
    pub async fn create_with_id(&self, id: EntityId) -> Result<()> {
        let entity = Entity::with_id(id);
        self.entities.write().await.insert(id, entity);
        Ok(())
    }
    
    pub async fn get(&self, id: EntityId) -> Option<Entity> {
        self.entities.read().await.get(&id).cloned()
    }
    
    pub async fn get_mut(&self, id: EntityId) -> Option<Entity> {
        self.entities.write().await.get_mut(&id).cloned()
    }
    
    pub async fn remove(&self, id: EntityId) -> Option<Entity> {
        let entity = self.entities.write().await.remove(&id);
        
        if let Some(ref e) = entity {
            // Update indices
            self.update_indices_remove(e).await;
        }
        
        entity
    }
    
    pub async fn kill(&self, id: EntityId) -> Result<()> {
        if let Some(mut entity) = self.get_mut(id).await {
            entity.kill();
            self.update_indices_remove(&entity).await;
        }
        Ok(())
    }
    
    pub async fn query<Q: Query>(&self) -> Vec<EntityId> {
        Q::fetch(self).await
    }
    
    pub async fn query_iter<Q: Query>(&self) -> QueryIter<Q> {
        let ids = Q::fetch(self).await;
        QueryIter { ids, index: 0, manager: self.clone() }
    }
    
    pub async fn count(&self) -> usize {
        self.entities.read().await.len()
    }
    
    pub async fn alive_count(&self) -> usize {
        self.entities.read().await.values().filter(|e| e.alive).count()
    }
    
    async fn update_indices_remove(&self, entity: &Entity) {
        // Remove from archetype index
        if let Some(list) = self.archetypes.write().await.get_mut(&entity.archetype) {
            list.retain(|id| *id != entity.id);
        }
        
        // Remove from tag index
        for tag in &entity.tags {
            if let Some(list) = self.tag_index.write().await.get_mut(tag) {
                list.retain(|id| *id != entity.id);
            }
        }
        
        // Remove from component index
        for type_id in entity.components.keys() {
            if let Some(list) = self.component_index.write().await.get_mut(type_id) {
                list.retain(|id| *id != entity.id);
            }
        }
    }
    
    pub async fn add_component<T: Component>(&self, id: EntityId, component: T) -> Result<()> {
        if let Some(mut entity) = self.get_mut(id).await {
            entity.add_component(component)?;
            
            // Update component index
            let type_id = T::type_id();
            self.component_index
                .write()
                .await
                .entry(type_id)
                .or_default()
                .push(id);
            
            // Update archetype index
            let archetype = entity.archetype;
            self.archetypes
                .write()
                .await
                .entry(archetype)
                .or_default()
                .push(id);
            
            Ok(())
        } else {
            Err(anyhow::anyhow!("Entity not found: {:?}", id))
        }
    }
    
    pub async fn remove_component<T: Component>(&self, id: EntityId) -> Result<()> {
        if let Some(mut entity) = self.get_mut(id).await {
            entity.remove_component::<T>();
            
            // Update component index
            let type_id = T::type_id();
            if let Some(list) = self.component_index.write().await.get_mut(&type_id) {
                list.retain(|eid| *eid != id);
            }
            
            Ok(())
        } else {
            Err(anyhow::anyhow!("Entity not found: {:?}", id))
        }
    }
    
    pub async fn get_component<T: Component>(&self, id: EntityId) -> Option<T> {
        self.entities.read().await.get(&id)?.get_component::<T>()
    }
    
    pub async fn add_tag(&self, id: EntityId, tag: &str) -> Result<()> {
        if let Some(mut entity) = self.get_mut(id).await {
            entity.add_tag(tag);
            self.tag_index.write().await
                .entry(tag.to_string())
                .or_default()
                .push(id);
            Ok(())
        } else {
            Err(anyhow::anyhow!("Entity not found: {:?}", id))
        }
    }
    
    pub async fn remove_tag(&self, id: EntityId, tag: &str) -> Result<()> {
        if let Some(mut entity) = self.get_mut(id).await {
            entity.remove_tag(tag);
            if let Some(list) = self.tag_index.write().await.get_mut(tag) {
                list.retain(|eid| *eid != id);
            }
            Ok(())
        } else {
            Err(anyhow::anyhow!("Entity not found: {:?}", id))
        }
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.entities.write().await.clear();
        self.archetypes.write().await.clear();
        self.tag_index.write().await.clear();
        self.component_index.write().await.clear();
        info!("EntityManager shut down");
        Ok(())
    }
}

/// Query trait for entity queries
pub trait Query {
    fn fetch(manager: &EntityManager) -> impl std::future::Future<Output = Vec<EntityId>> + Send;
}

/// Query iterator
pub struct QueryIter<Q> {
    ids: Vec<EntityId>,
    index: usize,
    manager: EntityManager,
}

impl<Q> Iterator for QueryIter<Q> {
    type Item = EntityId;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.ids.len() {
            let id = self.ids[self.index];
            self.index += 1;
            Some(id)
        } else {
            None
        }
    }
}

/// Component trait
pub trait Component: Send + Sync + 'static + serde::Serialize + for<'de> serde::Deserialize<'de> {
    fn type_id() -> u64;
    
    fn name() -> &'static str {
        std::any::type_name::<Self>()
    }
}

/// Component macro
#[macro_export]
macro_rules! component {
    ($name:ident { $($field:ident: $type:ty),* $(,)? }) => {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct $name {
            $(pub $field: $type),*
        }
        
        impl $crate::entity::Component for $name {
            fn type_id() -> u64 {
                // Use type name hash for component ID
                use std::collections::hash_map::DefaultHasher;
                use std::hash::{Hash, Hasher};
                let mut hasher = DefaultHasher::new();
                stringify!($name).hash(&mut hasher);
                hasher.finish()
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    component! {
        Position {
            x: f32,
            y: f32,
            z: f32,
        }
    }
    
    component! {
        Velocity {
            x: f32,
            y: f32,
            z: f32,
        }
    }
    
    #[tokio::test]
    async fn test_entity_lifecycle() {
        let manager = EntityManager::new().await.unwrap();
        
        let id = manager.create().await.unwrap();
        assert!(manager.get(id).await.is_some());
        
        manager.add_component(id, Position { x: 0.0, y: 0.0, z: 0.0 }).await.unwrap();
        assert!(manager.get_component::<Position>(id).await.is_some());
        
        manager.remove_component::<Position>(id).await.unwrap();
        assert!(manager.get_component::<Position>(id).await.is_none());
        
        manager.kill(id).await.unwrap();
        assert!(!manager.get(id).await.unwrap().is_alive());
    }
}