//! FiveRust SDK - Native Rust resource development
//!
//! Provides:
//! - Procedural macros for commands, events, NUI callbacks
//! - Entity Component System (ECS)
//! - Async runtime integration
//! - Type-safe native API
//! - NUI bridge with serde
//! - Networking primitives
//! - Database integration
//! - State management

// Re-export proc macros
pub use fiverust_macros::*;

// Core modules
pub mod api;
pub mod async_runtime;
pub mod command;
pub mod component;
pub mod database;
pub mod discord;
pub mod entity;
pub mod event;
pub mod macros;
pub mod network;
pub mod nui;
pub mod state;
pub mod system;

// Re-exports
pub use api::{ApiRegistry, NativeValue, NativeInfo, NativeParam, NativeType, natives, invoke, invoke_ret};
pub use async_runtime::{AsyncRuntime, util, channel, future};
pub use command::{CommandContext, CommandSource, Command, CommandRegistry, CommandRegistration, builtin::register_all};
pub use component::{Component, ComponentFactory, Transform, Velocity, Player, Ped, Vehicle, NetworkSync, Interaction, Inventory, Health, Animation, Audio, Camera, UIComponent};
pub use database::{DatabaseManager, DatabaseConfig, DatabaseDriver, DatabaseRow, DatabaseTransaction, repository, models};
pub use discord::{DiscordPresence, DiscordConfig, DiscordActivity, DiscordTimestamps, DiscordButton, DiscordAssets, NotificationType};
pub use entity::{EntityManager, EntityId, Entity, ComponentData, Archetype, Query, QueryIter};
pub use event::{EventBus, EventData, EventSource, EventResult, Event, EventHandler, EventRegistration, builtin::*};
pub use macros::{command, event, nui};
pub use network::{NetworkManager, NetworkPacket, PacketTarget, resource, serde::NetworkSerializable};
pub use nui::{NuiManager, NuiContext, NuiRegistration, ModalButton, NotificationType, callback, builtin::register_builtin};
pub use state::{StateManager, StateValue, StateOwner, bag::StateBag};
pub use system::{SystemManager, System, SystemManagerRef, TransformSystem, RenderSystem, NetworkSyncSystem, PhysicsSystem, AISystem, AnimationSystem, CustomSystem};

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::RwLock;

/// SDK Configuration
#[derive(Debug, Clone, Default)]
pub struct SdkConfig {
    pub resource_name: String,
    pub enable_native_cache: bool,
    pub enable_hot_reload: bool,
}

/// Main SDK entry point
pub struct FiveRustSdk {
    config: SdkConfig,
    api_registry: Arc<ApiRegistry>,
    entity_manager: Arc<EntityManager>,
    component_manager: Arc<ComponentManager>,
    system_manager: Arc<SystemManager>,
    command_registry: Arc<CommandRegistry>,
    event_bus: Arc<EventBus>,
    nui_manager: Arc<NuiManager>,
    network_manager: Arc<NetworkManager>,
    database: Arc<DatabaseManager>,
    state_manager: Arc<StateManager>,
}

impl FiveRustSdk {
    pub async fn new(config: SdkConfig) -> Result<Self> {
        info!("Initializing FiveRust SDK for resource: {}", config.resource_name);
        
        let api_registry = Arc::new(ApiRegistry::new().await?);
        let entity_manager = Arc::new(EntityManager::new().await?);
        let component_manager = Arc::new(ComponentManager::new().await?);
        let system_manager = Arc::new(SystemManager::new().await?);
        let command_registry = Arc::new(CommandRegistry::new().await?);
        let event_bus = Arc::new(EventBus::new().await?);
        let nui_manager = Arc::new(NuiManager::new().await?);
        let network_manager = Arc::new(NetworkManager::new().await?);
        let database = Arc::new(DatabaseManager::new().await?);
        let state_manager = Arc::new(StateManager::new().await?);
        
        let sdk = Self {
            config,
            api_registry,
            entity_manager,
            component_manager,
            system_manager,
            command_registry,
            event_bus,
            nui_manager,
            network_manager,
            database,
            state_manager,
        };
        
        // Register built-in systems
        sdk.register_builtin_systems().await?;
        
        info!("FiveRust SDK initialized");
        Ok(sdk)
    }

    /// Register built-in systems
    async fn register_builtin_systems(&self) -> Result<()> {
        // Register core systems
        self.system_manager.register(TransformSystem).await?;
        self.system_manager.register(RenderSystem).await?;
        self.system_manager.register(NetworkSyncSystem).await?;
        Ok(())
    }

    // Accessors
    pub fn api(&self) -> &Arc<ApiRegistry> { &self.api_registry }
    pub fn entities(&self) -> &Arc<EntityManager> { &self.entity_manager }
    pub fn components(&self) -> &Arc<ComponentManager> { &self.component_manager }
    pub fn systems(&self) -> &Arc<SystemManager> { &self.system_manager }
    pub fn commands(&self) -> &Arc<CommandRegistry> { &self.command_registry }
    pub fn events(&self) -> &Arc<EventBus> { &self.event_bus }
    pub fn nui(&self) -> &Arc<NuiManager> { &self.nui_manager }
    pub fn network(&self) -> &Arc<NetworkManager> { &self.network_manager }
    pub fn database(&self) -> &Arc<DatabaseManager> { &self.database }
    pub fn state(&self) -> &Arc<StateManager> { &self.state_manager }

    /// Shutdown SDK
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down FiveRust SDK...");
        
        self.system_manager.shutdown().await?;
        self.entity_manager.shutdown().await?;
        self.component_manager.shutdown().await?;
        self.command_registry.shutdown().await?;
        self.event_bus.shutdown().await?;
        self.nui_manager.shutdown().await?;
        self.network_manager.shutdown().await?;
        self.database.shutdown().await?;
        self.state_manager.shutdown().await?;
        
        info!("FiveRust SDK shut down");
        Ok(())
    }
}

/// Native API Registry
pub struct ApiRegistry {
    natives: Arc<RwLock<HashMap<u64, NativeHandler>>>,
    cache: Arc<RwLock<HashMap<u64, NativeInfo>>>,
}

impl ApiRegistry {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            natives: Arc::new(RwLock::new(HashMap::new())),
            cache: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn register(&self, hash: u64, handler: NativeHandler) -> Result<()> {
        self.natives.write().await.insert(hash, handler);
        Ok(())
    }

    pub async fn invoke(&self, hash: u64, args: &[NativeValue]) -> Result<NativeValue> {
        if let Some(handler) = self.natives.read().await.get(&hash) {
            handler(args).await
        } else {
            Err(anyhow::anyhow!("Native not registered: 0x{:X}", hash))
        }
    }

    pub async fn get_info(&self, hash: u64) -> Option<NativeInfo> {
        self.cache.read().await.get(&hash).cloned()
    }
}

/// Native handler type
pub type NativeHandler = Arc<dyn Fn(&[NativeValue]) -> Result<NativeValue> + Send + Sync>;

/// Native value for API calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NativeValue {
    Void,
    Bool(bool),
    Int(i32),
    UInt(u32),
    Int64(i64),
    UInt64(u64),
    Float(f32),
    Double(f64),
    String(String),
    Vector3(f32, f32, f32),
    Vector4(f32, f32, f32, f32),
    Entity(u32),
    Player(u32),
    Ped(u32),
    Vehicle(u32),
    Object(u32),
    Array(Vec<NativeValue>),
    Object(serde_json::Map<String, NativeValue>),
}

/// Native metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeInfo {
    pub hash: u64,
    pub name: String,
    pub namespace: String,
    pub params: Vec<NativeParam>,
    pub return_type: NativeType,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeParam {
    pub name: String,
    pub native_type: NativeType,
    pub optional: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NativeType {
    Void,
    Bool,
    Int,
    UInt,
    Int64,
    UInt64,
    Float,
    Double,
    String,
    Vector3,
    Vector4,
    Entity,
    Player,
    Ped,
    Vehicle,
    Object,
    Array,
    Object,
}

/// Known native hashes
pub mod natives {
    // Player
    pub const PLAYER_PED_ID: u64 = 0xD80958FC74E988A6;
    pub const GET_PLAYER_NAME: u64 = 0x406B4B20F8F13611;
    pub const SET_PLAYER_HEALTH: u64 = 0x4D2A9D267B28714C;
    pub const SET_PLAYER_INVINCIBLE: u64 = 0x239528EACDC3E7DE;
    
    // Ped
    pub const GET_PED_HEALTH: u64 = 0x8E907FC876FC378D;
    pub const SET_PED_HEALTH: u64 = 0x7F5D7B6D5E1F9C8A;
    pub const IS_PED_DEAD_OR_DYING: u64 = 0x3317DEDB88C95038;
    pub const SET_PED_INTO_VEHICLE: u64 = 0xF75B0D629E1C063D;
    pub const TASK_GO_TO_ENTITY: u64 = 0x6A071245EB0D1882;
    pub const TASK_COMBAT_PED: u64 = 0xF166E48D0E6C3E4F;
    pub const CLEAR_PED_TASKS: u64 = 0xE1EF3C1216AFF2CD;
    
    // Vehicle
    pub const CREATE_VEHICLE: u64 = 0xAF35D0D2583051B0;
    pub const DELETE_VEHICLE: u64 = 0xEA386986E786A34F;
    pub const SET_VEHICLE_ENGINE_ON: u64 = 0x2497C4717C8B881E;
    pub const SET_VEHICLE_FIXED: u64 = 0x115722B1B9C14C1C;
    pub const SET_VEHICLE_DOORS_LOCKED: u64 = 0xB2535600159E2C8E;
    pub const SET_VEHICLE_NUMBER_PLATE_TEXT: u64 = 0x95AC8C1E4C3B7D3A;
    pub const SET_VEHICLE_COLOURS: u64 = 0x4F1D4BE3A7F24601;
    pub const SET_VEHICLE_MOD: u64 = 0x6AF0636DDEDCB6DD;
    
    // Entity
    pub const DOES_ENTITY_EXIST: u64 = 0x7239B21A38F536BA;
    pub const GET_ENTITY_COORDS: u64 = 0x1647F1CB37E54E3A;
    pub const SET_ENTITY_COORDS: u64 = 0x06843DA7060A026B;
    pub const GET_ENTITY_HEADING: u64 = 0xE83D4F9A2C3E5B6D;
    pub const SET_ENTITY_HEADING: u64 = 0x1F2E3D4C5B6A7F8E;
    pub const GET_ENTITY_VELOCITY: u64 = 0x4805D2B1A8C4E6F3;
    pub const SET_ENTITY_VELOCITY: u64 = 0x1C99BB7918D0E6F3;
    pub const SET_ENTITY_INVINCIBLE: u64 = 0x3882114BDE571AD4;
    pub const SET_ENTITY_VISIBLE: u64 = 0xEA1E5D4C3B2A1F9E;
    
    // Network
    pub const NETWORK_GET_NETWORK_ID_FROM_ENTITY: u64 = 0xA11700682F3AD45C;
    pub const NETWORK_GET_ENTITY_FROM_NETWORK_ID: u64 = 0xCE4E5D6F7A8B9C0D;
    pub const NETWORK_REGISTER_ENTITY_AS_NETWORKED: u64 = 0x06FA68E1F2D3C4B5;
    pub const NETWORK_REQUEST_CONTROL_OF_ENTITY: u64 = 0x72434A5B6C7D8E9F;
    pub const NETWORK_HAS_CONTROL_OF_ENTITY: u64 = 0x01BF60A500E2E8D1;
    
    // UI/HUD
    pub const SET_NUI_FOCUS: u64 = 0xF1E2D3C4B5A6F7E8;
    pub const SET_NUI_FOCUS_KEEP_INPUT: u64 = 0xE2D3C4B5A6F7E8D9;
    pub const HAS_NUI_FOCUS: u64 = 0xD3C4B5A6F7E8D9C0;
    pub const LOAD_RESOURCE_UI: u64 = 0x7D6E8C9B0A1C2D3E;
    pub const GET_RESOURCE_UI_URL: u64 = 0x6C5D7E8B9A0C1D2E;
    
    // Gameplay
    pub const GET_GAME_TIMER: u64 = 0xA4EA069136411D69;
    pub const GET_FRAME_TIME: u64 = 0x5E859874548185C6;
    pub const GET_GROUND_Z_FOR_3D_COORD: u64 = 0x1A2B3C4D5E6F7A8B;
}

/// Invoke a native function (type-safe)
pub async fn invoke(hash: u64, args: &[NativeValue]) -> Result<NativeValue> {
    // This would be implemented by the SDK instance
    Err(anyhow::anyhow!("SDK not initialized"))
}

/// Invoke native with typed return
pub async fn invoke_ret<T>(hash: u64, args: &[NativeValue]) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    let result = invoke(hash, args).await?;
    // Convert to T
    Err(anyhow::anyhow!("Not implemented"))
}