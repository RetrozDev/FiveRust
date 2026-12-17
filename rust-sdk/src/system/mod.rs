//! System management - ECS systems

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use crate::entity::{EntityManager, EntityId, Component, Query};

/// System trait
#[async_trait::async_trait]
pub trait System: Send + Sync {
    fn name(&self) -> &'static str;
    fn priority(&self) -> i32 { 0 }
    
    async fn init(&self, _manager: &SystemManager) -> Result<()> { Ok(()) }
    async fn update(&self, manager: &SystemManager, dt: f32) -> Result<()>;
    async fn shutdown(&self) -> Result<()> { Ok(()) }
}

/// System manager
pub struct SystemManager {
    systems: Arc<RwLock<Vec<Box<dyn System>>>>,
    entity_manager: Option<Arc<EntityManager>>,
    running: Arc<RwLock<bool>>,
}

impl SystemManager {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            systems: Arc::new(RwLock::new(Vec::new())),
            entity_manager: None,
            running: Arc::new(RwLock::new(false)),
        })
    }
    
    pub async fn set_entity_manager(&mut self, manager: Arc<EntityManager>) {
        self.entity_manager = Some(manager);
    }
    
    pub async fn register<S: System + 'static>(&self, system: S) -> Result<()> {
        let mut systems = self.systems.write().await;
        systems.push(Box::new(system));
        // Sort by priority (higher priority runs first)
        systems.sort_by_key(|s| -s.priority());
        Ok(())
    }
    
    pub async fn update(&self, dt: f32) -> Result<()> {
        if !*self.running.read().await {
            return Ok(());
        }
        
        let entity_manager = self.entity_manager.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Entity manager not set"))?;
        
        let systems = self.systems.read().await;
        for system in systems.iter() {
            if let Err(e) = system.update(&SystemManagerRef { entity_manager }, dt).await {
                warn!("System {} error: {}", system.name(), e);
            }
        }
        
        Ok(())
    }
    
    pub async fn start(&self) -> Result<()> {
        *self.running.write().await = true;
        
        let entity_manager = self.entity_manager.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Entity manager not set"))?;
        
        let systems = self.systems.read().await;
        for system in systems.iter() {
            system.init(&SystemManagerRef { entity_manager }).await?;
        }
        
        Ok(())
    }
    
    pub async fn stop(&self) -> Result<()> {
        *self.running.write().await = false;
        Ok(())
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.stop().await?;
        
        let systems = self.systems.read().await;
        for system in systems.iter() {
            system.shutdown().await?;
        }
        
        info!("SystemManager shut down");
        Ok(())
    }
}

/// Reference to system manager for systems
pub struct SystemManagerRef<'a> {
    pub entity_manager: &'a Arc<EntityManager>,
}

/// Built-in systems

/// Transform system - updates world transforms
pub struct TransformSystem;

#[async_trait::async_trait]
impl System for TransformSystem {
    fn name(&self) -> &'static str { "TransformSystem" }
    fn priority(&self) -> i32 { 100 }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        // Update transforms based on velocity
        // This would query entities with Transform + Velocity
        Ok(())
    }
}

/// Render system - prepares render data
pub struct RenderSystem;

#[async_trait::async_trait]
impl System for RenderSystem {
    fn name(&self) -> &'static str { "RenderSystem" }
    fn priority(&self) -> i32 { 50 }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        // Collect renderable entities
        Ok(())
    }
}

/// Network sync system
pub struct NetworkSyncSystem;

#[async_trait::async_trait]
impl System for NetworkSyncSystem {
    fn name(&self) -> &'static str { "NetworkSyncSystem" }
    fn priority(&self) -> i32 { 80 }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        // Sync networked entities
        Ok(())
    }
}

/// Physics system
pub struct PhysicsSystem;

#[async_trait::async_trait]
impl System for PhysicsSystem {
    fn name(&self) -> &'static str { "PhysicsSystem" }
    fn priority(&self) -> i32 { 90 }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        // Apply physics
        Ok(())
    }
}

/// AI system
pub struct AISystem;

#[async_trait::async_trait]
impl System for AISystem {
    fn name(&self) -> &'static str { "AISystem" }
    fn priority(&self) -> i32 { 60 }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        // Update AI
        Ok(())
    }
}

/// Animation system
pub struct AnimationSystem;

#[async_trait::async_trait]
impl System for AnimationSystem {
    fn name(&self) -> &'static str { "AnimationSystem" }
    fn priority(&self) -> i32 { 70 }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        // Update animations
        Ok(())
    }
}

/// Custom system builder
pub struct CustomSystem<F> {
    name: String,
    update_fn: F,
    priority: i32,
}

impl<F> CustomSystem<F>
where
    F: Fn(&SystemManagerRef, f32) -> Result<()> + Send + Sync + 'static,
{
    pub fn new(name: impl Into<String>, priority: i32, update_fn: F) -> Self {
        Self {
            name: name.into(),
            priority,
            update_fn,
        }
    }
}

#[async_trait::async_trait]
impl<F> System for CustomSystem<F>
where
    F: Fn(&SystemManagerRef, f32) -> Result<()> + Send + Sync + 'static,
{
    fn name(&self) -> &'static str {
        Box::leak(self.name.clone().into_boxed_str())
    }
    
    fn priority(&self) -> i32 {
        self.priority
    }
    
    async fn update(&self, manager: &SystemManagerRef, dt: f32) -> Result<()> {
        (self.update_fn)(manager, dt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::EntityManager;
    
    #[tokio::test]
    async fn test_system_manager() {
        let mut manager = SystemManager::new().await.unwrap();
        let entity_manager = Arc::new(EntityManager::new().await.unwrap());
        manager.set_entity_manager(entity_manager).await;
        
        manager.register(TransformSystem).await.unwrap();
        manager.register(RenderSystem).await.unwrap();
        
        manager.start().await.unwrap();
        manager.update(0.016).await.unwrap();
        manager.shutdown().await.unwrap();
    }
}