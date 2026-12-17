//! FiveRust Scripting Runtime - Multi-language scripting support
//!
//! Provides unified scripting interface for:
//! - Lua (Luau) via mlua
//! - JavaScript (ES2022) via Boa
//! - Rust (native SDK) via fiverust-sdk
//! - C# via .NET interop
//!
//! Features:
//! - Shared API across all languages
//! - Event system with cross-language support
//! - Callback system for async operations
//! - State management and isolation
//! - Hot reload for all languages

pub mod api;
pub mod callbacks;
pub mod csharp;
pub mod events;
pub mod javascript;
pub mod lua;
pub mod rust;
pub mod state;

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;

use self::lua::LuaRuntime;
use self::javascript::JavaScriptRuntime;
use self::rust::RustRuntime;
use self::csharp::CSharpRuntime;
use self::api::ApiRegistry;
use self::events::EventSystem;
use self::callbacks::CallbackSystem;
use self::state::StateManager;

/// Scripting configuration
#[derive(Debug, Clone)]
pub struct ScriptingConfig {
    pub lua: LuaConfig,
    pub javascript: JavaScriptConfig,
    pub rust: RustConfig,
    pub csharp: CSharpConfig,
    pub api: ApiConfig,
    pub events: EventsConfig,
    pub callbacks: CallbacksConfig,
    pub state: StateConfig,
}

impl Default for ScriptingConfig {
    fn default() -> Self {
        Self {
            lua: LuaConfig::default(),
            javascript: JavaScriptConfig::default(),
            rust: RustConfig::default(),
            csharp: CSharpConfig::default(),
            api: ApiConfig::default(),
            events: EventsConfig::default(),
            callbacks: CallbacksConfig::default(),
            state: StateConfig::default(),
        }
    }
}

/// Main Scripting Manager
pub struct ScriptingManager {
    config: ScriptingConfig,
    api_registry: Arc<ApiRegistry>,
    event_system: Arc<EventSystem>,
    callback_system: Arc<CallbackSystem>,
    state_manager: Arc<StateManager>,
    
    lua: Option<Arc<LuaRuntime>>,
    javascript: Option<Arc<JavaScriptRuntime>>,
    rust: Option<Arc<RustRuntime>>,
    csharp: Option<Arc<CSharpRuntime>>,
    
    initialized: bool,
}

impl ScriptingManager {
    pub async fn new(config: ScriptingConfig) -> Result<Self> {
        info!("Initializing Scripting Manager...");
        
        let api_registry = Arc::new(ApiRegistry::new(config.api.clone()).await?);
        let event_system = Arc::new(EventSystem::new(config.events.clone()).await?);
        let callback_system = Arc::new(CallbackSystem::new(config.callbacks.clone()).await?);
        let state_manager = Arc::new(StateManager::new(config.state.clone()).await?);
        
        let manager = Self {
            config,
            api_registry,
            event_system,
            callback_system,
            state_manager,
            lua: None,
            javascript: None,
            rust: None,
            csharp: None,
            initialized: false,
        };
        
        Ok(manager)
    }

    /// Initialize all enabled runtimes
    pub async fn initialize(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }
        
        // Initialize Lua runtime
        if self.config.lua.enabled {
            let lua = Arc::new(LuaRuntime::new(
                self.config.lua.clone(),
                self.api_registry.clone(),
                self.event_system.clone(),
                self.callback_system.clone(),
                self.state_manager.clone(),
            ).await?);
            lua.initialize().await?;
            self.lua = Some(lua);
            info!("Lua runtime initialized");
        }
        
        // Initialize JavaScript runtime
        if self.config.javascript.enabled {
            let js = Arc::new(JavaScriptRuntime::new(
                self.config.javascript.clone(),
                self.api_registry.clone(),
                self.event_system.clone(),
                self.callback_system.clone(),
                self.state_manager.clone(),
            ).await?);
            js.initialize().await?;
            self.javascript = Some(js);
            info!("JavaScript runtime initialized");
        }
        
        // Initialize Rust runtime
        if self.config.rust.enabled {
            let rust = Arc::new(RustRuntime::new(
                self.config.rust.clone(),
                self.api_registry.clone(),
                self.event_system.clone(),
                self.callback_system.clone(),
                self.state_manager.clone(),
            ).await?);
            rust.initialize().await?;
            self.rust = Some(rust);
            info!("Rust runtime initialized");
        }
        
        // Initialize C# runtime
        if self.config.csharp.enabled {
            let csharp = Arc::new(CSharpRuntime::new(
                self.config.csharp.clone(),
                self.api_registry.clone(),
                self.event_system.clone(),
                self.callback_system.clone(),
                self.state_manager.clone(),
            ).await?);
            csharp.initialize().await?;
            self.csharp = Some(csharp);
            info!("C# runtime initialized");
        }
        
        self.initialized = true;
        info!("Scripting Manager fully initialized");
        Ok(())
    }

    /// Load a script file
    pub async fn load_script(&self, path: &std::path::Path, runtime: ScriptRuntime) -> Result<ScriptHandle> {
        match runtime {
            ScriptRuntime::Lua => {
                let lua = self.lua.as_ref().ok_or_else(|| anyhow::anyhow!("Lua runtime not initialized"))?;
                lua.load_script(path).await
            }
            ScriptRuntime::JavaScript => {
                let js = self.javascript.as_ref().ok_or_else(|| anyhow::anyhow!("JavaScript runtime not initialized"))?;
                js.load_script(path).await
            }
            ScriptRuntime::Rust => {
                let rust = self.rust.as_ref().ok_or_else(|| anyhow::anyhow!("Rust runtime not initialized"))?;
                rust.load_script(path).await
            }
            ScriptRuntime::CSharp => {
                let cs = self.csharp.as_ref().ok_or_else(|| anyhow::anyhow!("C# runtime not initialized"))?;
                cs.load_script(path).await
            }
        }
    }

    /// Execute a script
    pub async fn execute_script(&self, handle: ScriptHandle) -> Result<()> {
        match handle.runtime {
            ScriptRuntime::Lua => {
                let lua = self.lua.as_ref().ok_or_else(|| anyhow::anyhow!("Lua runtime not initialized"))?;
                lua.execute(handle.id).await
            }
            ScriptRuntime::JavaScript => {
                let js = self.javascript.as_ref().ok_or_else(|| anyhow::anyhow!("JavaScript runtime not initialized"))?;
                js.execute(handle.id).await
            }
            ScriptRuntime::Rust => {
                let rust = self.rust.as_ref().ok_or_else(|| anyhow::anyhow!("Rust runtime not initialized"))?;
                rust.execute(handle.id).await
            }
            ScriptRuntime::CSharp => {
                let cs = self.csharp.as_ref().ok_or_else(|| anyhow::anyhow!("C# runtime not initialized"))?;
                cs.execute(handle.id).await
            }
        }
    }

    /// Register a native function accessible from all languages
    pub async fn register_native<F>(&self, name: &str, handler: F) -> Result<()>
    where
        F: Fn(Vec<ScriptValue>) -> Result<ScriptValue> + Send + Sync + 'static,
    {
        self.api_registry.register_native(name, handler).await
    }

    /// Trigger an event across all languages
    pub async fn trigger_event(&self, name: &str, args: Vec<ScriptValue>) -> Result<()> {
        self.event_system.trigger(name, args).await
    }

    /// Register event handler
    pub async fn on_event<F>(&self, name: &str, handler: F) -> Result<()>
    where
        F: Fn(Vec<ScriptValue>) -> Result<()> + Send + Sync + 'static,
    {
        self.event_system.register(name, handler).await
    }

    /// Get runtime instance
    pub fn lua(&self) -> Option<&Arc<LuaRuntime>> {
        self.lua.as_ref()
    }

    pub fn javascript(&self) -> Option<&Arc<JavaScriptRuntime>> {
        self.javascript.as_ref()
    }

    pub fn rust(&self) -> Option<&Arc<RustRuntime>> {
        self.rust.as_ref()
    }

    pub fn csharp(&self) -> Option<&Arc<CSharpRuntime>> {
        self.csharp.as_ref()
    }

    /// Get API registry
    pub fn api_registry(&self) -> &Arc<ApiRegistry> {
        &self.api_registry
    }

    /// Get event system
    pub fn event_system(&self) -> &Arc<EventSystem> {
        &self.event_system
    }

    /// Get callback system
    pub fn callback_system(&self) -> &Arc<CallbackSystem> {
        &self.callback_system
    }

    /// Get state manager
    pub fn state_manager(&self) -> &Arc<StateManager> {
        &self.state_manager
    }

    /// Shutdown all runtimes
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Scripting Manager...");
        
        if let Some(lua) = &self.lua {
            lua.shutdown().await?;
        }
        if let Some(js) = &self.javascript {
            js.shutdown().await?;
        }
        if let Some(rust) = &self.rust {
            rust.shutdown().await?;
        }
        if let Some(cs) = &self.csharp {
            cs.shutdown().await?;
        }
        
        info!("Scripting Manager shut down");
        Ok(())
    }
}

/// Script runtime type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptRuntime {
    Lua,
    JavaScript,
    Rust,
    CSharp,
}

/// Handle to a loaded script
#[derive(Debug, Clone)]
pub struct ScriptHandle {
    pub id: u64,
    pub path: std::path::PathBuf,
    pub runtime: ScriptRuntime,
    pub loaded_at: std::time::Instant,
}

/// Script value for cross-language interop
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum ScriptValue {
    Null,
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Array(Vec<ScriptValue>),
    Object(std::collections::HashMap<String, ScriptValue>),
    // Native handles
    Entity(u32),
    Player(u32),
    Vehicle(u32),
    Function(u64), // Function reference
}

/// Lua configuration
#[derive(Debug, Clone)]
pub struct LuaConfig {
    pub enabled: bool,
    pub memory_limit: usize,
    pub recursion_limit: usize,
    pub sandbox: bool,
    pub load_stdlib: bool,
    pub custom_libs: Vec<String>,
}

impl Default for LuaConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            memory_limit: 64 * 1024 * 1024, // 64MB
            recursion_limit: 1000,
            sandbox: true,
            load_stdlib: true,
            custom_libs: Vec::new(),
        }
    }
}

/// JavaScript configuration
#[derive(Debug, Clone)]
pub struct JavaScriptConfig {
    pub enabled: bool,
    pub memory_limit: usize,
    pub stack_size: usize,
    pub modules: bool,
    pub experimental_features: bool,
}

impl Default for JavaScriptConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            memory_limit: 128 * 1024 * 1024, // 128MB
            stack_size: 1024 * 1024, // 1MB
            modules: true,
            experimental_features: false,
        }
    }
}

/// Rust configuration
#[derive(Debug, Clone)]
pub struct RustConfig {
    pub enabled: bool,
    pub hot_reload: bool,
    pub crate_type: RustCrateType,
}

impl Default for RustConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            hot_reload: true,
            crate_type: RustCrateType::Cdylib,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum RustCrateType {
    Cdylib,
    Dylib,
    Staticlib,
}

/// C# configuration
#[derive(Debug, Clone)]
pub struct CSharpConfig {
    pub enabled: bool,
    pub runtime: CSharpRuntimeType,
    pub assembly_path: Option<std::path::PathBuf>,
    pub enable_hot_reload: bool,
}

impl Default for CSharpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            runtime: CSharpRuntimeType::NetCore,
            assembly_path: None,
            enable_hot_reload: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CSharpRuntimeType {
    NetCore,
    NetFramework,
    Mono,
}

/// API configuration
#[derive(Debug, Clone)]
pub struct ApiConfig {
    pub enable_native_registry: bool,
    pub max_natives: usize,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            enable_native_registry: true,
            max_natives: 10000,
        }
    }
}

/// Events configuration
#[derive(Debug, Clone)]
pub struct EventsConfig {
    pub max_listeners_per_event: usize,
    pub event_queue_size: usize,
    pub async_dispatch: bool,
}

impl Default for EventsConfig {
    fn default() -> Self {
        Self {
            max_listeners_per_event: 100,
            event_queue_size: 10000,
            async_dispatch: true,
        }
    }
}

/// Callbacks configuration
#[derive(Debug, Clone)]
pub struct CallbacksConfig {
    pub max_pending: usize,
    pub timeout_ms: u64,
}

impl Default for CallbacksConfig {
    fn default() -> Self {
        Self {
            max_pending: 10000,
            timeout_ms: 30000,
        }
    }
}

/// State configuration
#[derive(Debug, Clone)]
pub struct StateConfig {
    pub max_state_size: usize,
    pub persistence: bool,
    pub persistence_path: Option<std::path::PathBuf>,
}

impl Default for StateConfig {
    fn default() -> Self {
        Self {
            max_state_size: 10 * 1024 * 1024, // 10MB
            persistence: false,
            persistence_path: None,
        }
    }
}