//! Native System - GTA V native function registration and invocation
//!
//! Provides:
//! - Native hash mapping (name ↔ hash)
//! - Argument marshaling (Rust ↔ game)
//! - Return value handling
//! - Native registration for scripting runtimes
//! - Cross-reference with FiveM native DB

pub mod registry;
pub mod invocation;
pub mod marshaling;
pub mod hash;
pub mod database;
pub mod crossref;

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use self::registry::NativeRegistry;
use self::invocation::NativeInvoker;
use self::marshaling::Marshaler;
use self::hash::NativeHash;
use self::database::NativeDatabase;
use self::crossref::CrossReference;

/// Native configuration
#[derive(Debug, Clone)]
pub struct NativeConfig {
    pub database_path: Option<std::path::PathBuf>,
    pub enable_crossref: bool,
    pub validate_args: bool,
    pub cache_results: bool,
    pub log_invocations: bool,
}

impl Default for NativeConfig {
    fn default() -> Self {
        Self {
            database_path: None,
            enable_crossref: true,
            validate_args: true,
            cache_results: true,
            log_invocations: cfg!(debug_assertions),
        }
    }
}

/// Native function signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeSignature {
    pub hash: u64,
    pub name: String,
    pub namespace: String,
    pub params: Vec<NativeParam>,
    pub return_type: NativeType,
    pub description: Option<String>,
    pub examples: Vec<String>,
    pub deprecated: bool,
    pub game: GameVersion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeParam {
    pub name: String,
    pub native_type: NativeType,
    pub optional: bool,
    pub default: Option<serde_json::Value>,
    pub description: Option<String>,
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
    Camera,
    Blip,
    Texture,
    Model,
    Any,
    Array,
    Object, // JSON object
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GameVersion {
    Gta5,
    Rdr2,
    Common,
}

/// Native Manager - Main entry point
pub struct NativeManager {
    config: NativeConfig,
    registry: Arc<NativeRegistry>,
    invoker: Arc<NativeInvoker>,
    marshaler: Arc<Marshaler>,
    database: Arc<NativeDatabase>,
    crossref: Arc<CrossReference>,
}

impl NativeManager {
    pub async fn new(config: NativeConfig) -> Result<Self> {
        info!("Initializing Native Manager...");
        
        let database = Arc::new(NativeDatabase::new(config.database_path.clone()).await?);
        let registry = Arc::new(NativeRegistry::new());
        let marshaler = Arc::new(Marshaler::new());
        let invoker = Arc::new(NativeInvoker::new(registry.clone(), marshaler.clone()));
        let crossref = Arc::new(CrossReference::new(database.clone()));
        
        // Load native definitions
        Self::load_natives(&registry, &database, &crossref).await?;
        
        let manager = Self {
            config,
            registry,
            invoker,
            marshaler,
            database,
            crossref,
        };
        
        info!("Native Manager initialized with {} natives", manager.registry.count().await);
        Ok(manager)
    }

    /// Get native registry
    pub fn registry(&self) -> &Arc<NativeRegistry> {
        &self.registry
    }

    /// Get native invoker
    pub fn invoker(&self) -> &Arc<NativeInvoker> {
        &self.invoker
    }

    /// Get marshaler
    pub fn marshaler(&self) -> &Arc<Marshaler> {
        &self.marshaler
    }

    /// Get database
    pub fn database(&self) -> &Arc<NativeDatabase> {
        &self.database
    }

    /// Get cross-reference
    pub fn crossref(&self) -> &Arc<CrossReference> {
        &self.crossref
    }

    /// Invoke a native by hash
    pub async fn invoke(&self, hash: u64, args: &[NativeValue]) -> Result<NativeValue> {
        if self.config.log_invocations {
            debug!("Invoking native 0x{:X} with {} args", hash, args.len());
        }
        
        self.invoker.invoke(hash, args).await
    }

    /// Invoke a native by name
    pub async fn invoke_by_name(&self, name: &str, args: &[NativeValue]) -> Result<NativeValue> {
        if let Some(hash) = self.registry.get_hash(name).await {
            self.invoke(hash, args).await
        } else {
            Err(anyhow::anyhow!("Native not found: {}", name))
        }
    }

    /// Register a custom native (for scripting)
    pub async fn register_native(&self, signature: NativeSignature, handler: NativeHandler) -> Result<()> {
        self.registry.register(signature, handler).await
    }

    /// Load all native definitions
    async fn load_natives(
        registry: &Arc<NativeRegistry>,
        database: &Arc<NativeDatabase>,
        crossref: &Arc<CrossReference>,
    ) -> Result<()> {
        // Load from database
        let natives = database.get_all_natives().await?;
        
        for native in natives {
            registry.register_native(native).await?;
        }
        
        // Build cross-references
        if crossref.is_enabled() {
            crossref.build().await?;
        }
        
        Ok(())
    }

    /// Get native signature by hash
    pub async fn get_signature(&self, hash: u64) -> Option<NativeSignature> {
        self.registry.get_signature(hash).await
    }

    /// Get native signature by name
    pub async fn get_signature_by_name(&self, name: &str) -> Option<NativeSignature> {
        self.registry.get_signature_by_name(name).await
    }

    /// Search natives by name pattern
    pub async fn search_natives(&self, pattern: &str) -> Vec<NativeSignature> {
        self.registry.search(pattern).await
    }

    /// Get natives by namespace
    pub async fn get_natives_by_namespace(&self, namespace: &str) -> Vec<NativeSignature> {
        self.registry.get_by_namespace(namespace).await
    }
}

/// Native value for argument passing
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
    Camera(u32),
    Blip(u32),
    Texture(u32),
    Model(u32),
    Array(Vec<NativeValue>),
    Object(serde_json::Map<String, NativeValue>),
    Pointer(usize),
}

impl NativeValue {
    pub fn get_type(&self) -> NativeType {
        match self {
            NativeValue::Void => NativeType::Void,
            NativeValue::Bool(_) => NativeType::Bool,
            NativeValue::Int(_) => NativeType::Int,
            NativeValue::UInt(_) => NativeType::UInt,
            NativeValue::Int64(_) => NativeType::Int64,
            NativeValue::UInt64(_) => NativeType::UInt64,
            NativeValue::Float(_) => NativeType::Float,
            NativeValue::Double(_) => NativeType::Double,
            NativeValue::String(_) => NativeType::String,
            NativeValue::Vector3(_, _, _) => NativeType::Vector3,
            NativeValue::Vector4(_, _, _, _) => NativeType::Vector4,
            NativeValue::Entity(_) => NativeType::Entity,
            NativeValue::Player(_) => NativeType::Player,
            NativeValue::Ped(_) => NativeType::Ped,
            NativeValue::Vehicle(_) => NativeType::Vehicle,
            NativeValue::Object(_) => NativeType::Object,
            NativeValue::Camera(_) => NativeType::Camera,
            NativeValue::Blip(_) => NativeType::Blip,
            NativeValue::Texture(_) => NativeType::Texture,
            NativeValue::Model(_) => NativeType::Model,
            NativeValue::Array(_) => NativeType::Array,
            NativeValue::Object(_) => NativeType::Object,
            NativeValue::Pointer(_) => NativeType::Any,
        }
    }
}

/// Native handler trait for custom natives
pub type NativeHandler = Arc<dyn Fn(&[NativeValue]) -> Result<NativeValue> + Send + Sync>;

/// Native namespaces (FiveM compatible)
pub mod namespaces {
    pub const PLAYER: &str = "PLAYER";
    pub const PED: &str = "PED";
    pub const VEHICLE: &str = "VEHICLE";
    pub const ENTITY: &str = "ENTITY";
    pub const OBJECT: &str = "OBJECT";
    pub const CAM: &str = "CAM";
    pub const GRAPHICS: &str = "GRAPHICS";
    pub const UI: &str = "UI";
    pub const HUD: &str = "HUD";
    pub const AUDIO: &str = "AUDIO";
    pub const NETWORK: &str = "NETWORK";
    pub const WEAPON: &str = "WEAPON";
    pub const INTERIOR: &str = "INTERIOR";
    pub const PATHFIND: &str = "PATHFIND";
    pub const WATER: &str = "WATER";
    pub const FIRE: &str = "FIRE";
    pub const DECORATOR: &str = "DECORATOR";
    pub const DATAFILE: &str = "DATAFILE";
    pub const CUTSCENE: &str = "CUTSCENE";
    pub const RECORDING: &str = "RECORDING";
    pub const REPLAY: &str = "REPLAY";
    pub const SAVE: &str = "SAVE";
    pub const STATS: &str = "STATS";
    pub const STREAMING: &str = "STREAMING";
    pub const SCRIPT: &str = "SCRIPT";
    pub const SYSTEM: &str = "SYSTEM";
    pub const TIME: &str = "TIME";
    pub const MISC: &str = "MISC";
    pub const APP: &str = "APP";
    pub const SOCIALCLUB: &str = "SOCIALCLUB";
    pub const DLC: &str = "DLC";
    pub const NUI: &str = "NUI"; // Custom for FiveRust
}