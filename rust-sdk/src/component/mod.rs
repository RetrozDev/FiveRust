//! Component system - Common game components

use std::sync::Arc;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use crate::entity::{Component, EntityId, EntityManager};

/// Transform component (position, rotation, scale)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform {
    pub position: glam::Vec3,
    pub rotation: glam::Quat,
    pub scale: glam::Vec3,
}

impl Component for Transform {
    fn type_id() -> u64 {
        0x1A2B3C4D5E6F7A8B
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: glam::Vec3::ZERO,
            rotation: glam::Quat::IDENTITY,
            scale: glam::Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn new(position: glam::Vec3) -> Self {
        Self {
            position,
            rotation: glam::Quat::IDENTITY,
            scale: glam::Vec3::ONE,
        }
    }
    
    pub fn forward(&self) -> glam::Vec3 {
        self.rotation * glam::Vec3::Z
    }
    
    pub fn right(&self) -> glam::Vec3 {
        self.rotation * glam::Vec3::X
    }
    
    pub fn up(&self) -> glam::Vec3 {
        self.rotation * glam::Vec3::Y
    }
}

/// Velocity component for physics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Velocity {
    pub linear: glam::Vec3,
    pub angular: glam::Vec3,
}

impl Component for Velocity {
    fn type_id() -> u64 {
        0x2B3C4D5E6F7A8B9C
    }
}

impl Default for Velocity {
    fn default() -> Self {
        Self {
            linear: glam::Vec3::ZERO,
            angular: glam::Vec3::ZERO,
        }
    }
}

/// Player component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub server_id: u32,
    pub ping: u32,
    pub money: i64,
    pub job: Option<String>,
    pub job_grade: u32,
    pub identifier: String,  // Steam/license identifier
}

impl Component for Player {
    fn type_id() -> u64 {
        0x3C4D5E6F7A8B9C0D
    }
}

/// Ped component (AI-controlled character)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ped {
    pub model: String,
    pub health: f32,
    pub max_health: f32,
    pub armor: f32,
    pub is_player: bool,
    pub relationship_group: String,
}

impl Component for Ped {
    fn type_id() -> u64 {
        0x4D5E6F7A8B9C0D1E
    }
}

impl Default for Ped {
    fn default() -> Self {
        Self {
            model: "mp_m_freemode_01".to_string(),
            health: 200.0,
            max_health: 200.0,
            armor: 0.0,
            is_player: false,
            relationship_group: "CIVMALE".to_string(),
        }
    }
}

/// Vehicle component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vehicle {
    pub model: String,
    pub plate: String,
    pub fuel: f32,
    pub engine_health: f32,
    pub body_health: f32,
    pub locked: bool,
    pub engine_running: bool,
    pub color_primary: u32,
    pub color_secondary: u32,
    pub mods: Vec<VehicleMod>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleMod {
    pub mod_type: u8,
    pub index: i32,
}

impl Component for Vehicle {
    fn type_id() -> u64 {
        0x5E6F7A8B9C0D1E2F
    }
}

impl Default for Vehicle {
    fn default() -> Self {
        Self {
            model: "adder".to_string(),
            plate: "FIVERUST".to_string(),
            fuel: 100.0,
            engine_health: 1000.0,
            body_health: 1000.0,
            locked: false,
            engine_running: false,
            color_primary: 0,
            color_secondary: 0,
            mods: Vec::new(),
        }
    }
}

/// Network sync component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSync {
    pub network_id: Option<u32>,
    pub owner: Option<u32>,  // Player server ID
    pub sync_distance: f32,
    pub priority: SyncPriority,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum SyncPriority {
    Low,
    Normal,
    High,
    Critical,
}

impl Component for NetworkSync {
    fn type_id() -> u64 {
        0x6F7A8B9C0D1E2F3A
    }
}

impl Default for NetworkSync {
    fn default() -> Self {
        Self {
            network_id: None,
            owner: None,
            sync_distance: 500.0,
            priority: SyncPriority::Normal,
        }
    }
}

/// Interaction component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interaction {
    pub prompt: String,
    pub distance: f32,
    pub action: String,
    pub enabled: bool,
}

impl Component for Interaction {
    fn type_id() -> u64 {
        0x7A8B9C0D1E2F3A4B
    }
}

/// Inventory component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: u32,
    pub weight_limit: f32,
    pub items: Vec<InventoryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub name: String,
    pub label: String,
    pub count: u32,
    pub weight: f32,
    pub metadata: serde_json::Value,
    pub usable: bool,
}

impl Component for Inventory {
    fn type_id() -> u64 {
        0x8B9C0D1E2F3A4B5C
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: 40,
            weight_limit: 50.0,
            items: Vec::new(),
        }
    }
}

/// Health component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Health {
    pub current: f32,
    pub max: f32,
    pub armor: f32,
    pub last_damage_time: u64,
    pub is_dead: bool,
}

impl Component for Health {
    fn type_id() -> u64 {
        0x9C0D1E2F3A4B5C6D
    }
}

impl Default for Health {
    fn default() -> Self {
        Self {
            current: 200.0,
            max: 200.0,
            armor: 0.0,
            last_damage_time: 0,
            is_dead: false,
        }
    }
}

/// Animation component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Animation {
    pub dict: String,
    pub name: String,
    pub flag: u32,
    pub speed: f32,
    pub looped: bool,
    pub playing: bool,
}

impl Component for Animation {
    fn type_id() -> u64 {
        0x0D1E2F3A4B5C6D7E
    }
}

/// Audio component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Audio {
    pub sound_id: Option<u32>,
    pub sound_name: String,
    pub sound_set: String,
    pub volume: f32,
    pub pitch: f32,
    pub looped: bool,
    pub playing: bool,
}

impl Component for Audio {
    fn type_id() -> u64 {
        0x1E2F3A4B5C6D7E8F
    }
}

/// Camera component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Camera {
    pub active: bool,
    pub fov: f32,
    pub near_clip: f32,
    pub far_clip: f32,
    pub shake: f32,
}

impl Component for Camera {
    fn type_id() -> u64 {
        0x2F3A4B5C6D7E8F9A
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            active: false,
            fov: 60.0,
            near_clip: 0.1,
            far_clip: 10000.0,
            shake: 0.0,
        }
    }
}

/// UI component (for NUI)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIComponent {
    pub visible: bool,
    pub focus: bool,
    pub url: String,
    pub cursor: bool,
}

impl Component for UIComponent {
    fn type_id() -> u64 {
        0x3A4B5C6D7E8F9A0B
    }
}

impl Default for UIComponent {
    fn default() -> Self {
        Self {
            visible: false,
            focus: false,
            url: String::new(),
            cursor: false,
        }
    }
}

/// Component factory for common entity types
pub struct ComponentFactory;

impl ComponentFactory {
    /// Create a player entity with all standard components
    pub async fn create_player(
        manager: &EntityManager,
        name: &str,
        identifier: &str,
        position: glam::Vec3,
    ) -> Result<EntityId> {
        let entity = manager.create().await?;
        
        manager.add_component(entity, Transform::new(position)).await?;
        manager.add_component(entity, Velocity::default()).await?;
        manager.add_component(entity, Player {
            name: name.to_string(),
            server_id: 0,
            ping: 0,
            money: 5000,
            job: None,
            job_grade: 0,
            identifier: identifier.to_string(),
        }).await?;
        manager.add_component(entity, Ped::default()).await?;
        manager.add_component(entity, Health::default()).await?;
        manager.add_component(entity, Inventory::default()).await?;
        manager.add_component(entity, NetworkSync::default()).await?;
        
        Ok(entity)
    }
    
    /// Create a vehicle entity
    pub async fn create_vehicle(
        manager: &EntityManager,
        model: &str,
        position: glam::Vec3,
        heading: f32,
    ) -> Result<EntityId> {
        let entity = manager.create().await?;
        
        let mut transform = Transform::new(position);
        transform.rotation = glam::Quat::from_rotation_y(heading.to_radians());
        
        manager.add_component(entity, transform).await?;
        manager.add_component(entity, Velocity::default()).await?;
        manager.add_component(entity, Vehicle {
            model: model.to_string(),
            ..Default::default()
        }).await?;
        manager.add_component(entity, Health {
            current: 1000.0,
            max: 1000.0,
            ..Default::default()
        }).await?;
        manager.add_component(entity, NetworkSync::default()).await?;
        
        Ok(entity)
    }
    
    /// Create a ped entity
    pub async fn create_ped(
        manager: &EntityManager,
        model: &str,
        position: glam::Vec3,
        heading: f32,
    ) -> Result<EntityId> {
        let entity = manager.create().await?;
        
        let mut transform = Transform::new(position);
        transform.rotation = glam::Quat::from_rotation_y(heading.to_radians());
        
        manager.add_component(entity, transform).await?;
        manager.add_component(entity, Ped {
            model: model.to_string(),
            ..Default::default()
        }).await?;
        manager.add_component(entity, Health::default()).await?;
        manager.add_component(entity, NetworkSync::default()).await?;
        
        Ok(entity)
    }
    
    /// Create a prop/entity
    pub async fn create_prop(
        manager: &EntityManager,
        model: &str,
        position: glam::Vec3,
        heading: f32,
    ) -> Result<EntityId> {
        let entity = manager.create().await?;
        
        let mut transform = Transform::new(position);
        transform.rotation = glam::Quat::from_rotation_y(heading.to_radians());
        
        manager.add_component(entity, transform).await?;
        manager.add_component(entity, NetworkSync::default()).await?;
        
        Ok(entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::EntityManager;
    
    #[tokio::test]
    async fn test_component_factory() {
        let manager = EntityManager::new().await.unwrap();
        
        let player = ComponentFactory::create_player(
            &manager,
            "TestPlayer",
            "steam:110000123456789",
            glam::Vec3::new(0.0, 0.0, 72.0),
        ).await.unwrap();
        
        assert!(manager.get_component::<Player>(player).await.is_some());
        assert!(manager.get_component::<Transform>(player).await.is_some());
        assert!(manager.get_component::<Inventory>(player).await.is_some());
    }
}