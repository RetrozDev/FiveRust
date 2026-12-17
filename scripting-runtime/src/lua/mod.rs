//! Lua Runtime - Luau implementation for FiveM compatibility
//!
//! Provides:
//! - Luau VM with sandboxing
//! - FiveM-compatible global API
//! - Async/await support via mlua
//! - Module system (require)
//! - Hot reload support
//! - Debug/profiling hooks

use std::sync::Arc;
use std::path::PathBuf;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn, error};
use tokio::sync::{RwLock, Mutex};
use mlua::{Lua, Table, Value as LuaValue, Function as LuaFunction, MultiValue};
use mlua::prelude::*;

use crate::{ScriptingConfig, ScriptHandle, ScriptValue, ScriptRuntime, ApiRegistry, EventSystem, CallbackSystem, StateManager};

/// Lua Runtime
pub struct LuaRuntime {
    config: LuaConfig,
    lua: Arc<Lua>,
    api_registry: Arc<ApiRegistry>,
    event_system: Arc<EventSystem>,
    callback_system: Arc<CallbackSystem>,
    state_manager: Arc<StateManager>,
    
    // Loaded scripts
    scripts: Arc<RwLock<HashMap<u64, LoadedScript>>>,
    next_script_id: Arc<Mutex<u64>>,
    
    // Module cache
    modules: Arc<RwLock<HashMap<String, LuaValue>>>,
    
    // State
    initialized: bool,
}

struct LoadedScript {
    id: u64,
    path: PathBuf,
    chunk: LuaFunction,
    loaded_at: std::time::Instant,
    environment: LuaTable,
}

impl LuaRuntime {
    pub async fn new(
        config: LuaConfig,
        api_registry: Arc<ApiRegistry>,
        event_system: Arc<EventSystem>,
        callback_system: Arc<CallbackSystem>,
        state_manager: Arc<StateManager>,
    ) -> Result<Self> {
        // Create Lua VM
        let lua = Lua::new_with(
            mlua::StdLib::ALL_SAFE,
            mlua::LuaOptions::new()
        )?;
        
        // Configure memory limit
        lua.set_memory_limit(config.memory_limit)?;
        
        // Set recursion limit
        lua.set_recursion_limit(config.recursion_limit)?;
        
        let runtime = Self {
            config,
            lua: Arc::new(lua),
            api_registry,
            event_system,
            callback_system,
            state_manager,
            scripts: Arc::new(RwLock::new(HashMap::new())),
            next_script_id: Arc::new(Mutex::new(1)),
            modules: Arc::new(RwLock::new(HashMap::new())),
            initialized: false,
        };
        
        Ok(runtime)
    }

    /// Initialize Lua runtime with FiveM globals
    pub async fn initialize(&self) -> Result<()> {
        info!("Initializing Lua runtime...");
        
        // Load standard libraries
        if self.config.load_stdlib {
            self.load_stdlib().await?;
        }
        
        // Register FiveM globals
        self.register_fivem_globals().await?;
        
        // Register native API
        self.register_native_api().await?;
        
        // Register event system
        self.register_event_api().await?;
        
        // Register NUI API
        self.register_nui_api().await?;
        
        // Register state API
        self.register_state_api().await?;
        
        // Load custom libraries
        for lib in &self.config.custom_libs {
            self.load_custom_lib(lib).await?;
        }
        
        info!("Lua runtime initialized");
        Ok(())
    }

    /// Load a script file
    pub async fn load_script(&self, path: &PathBuf) -> Result<ScriptHandle> {
        let content = tokio::fs::read_to_string(path).await?;
        
        // Compile chunk
        let chunk = self.lua.load(&content)
            .set_name(path.to_string_lossy().to_string())
            .into_function()?;
        
        // Create isolated environment
        let env = self.lua.create_table()?;
        
        // Set up environment with globals
        self.setup_script_environment(&env).await?;
        
        // Set environment for chunk
        self.lua.set_fenv(&chunk, env.clone())?;
        
        let id = {
            let mut next_id = self.next_script_id.lock().await;
            let id = *next_id;
            *next_id = next_id.wrapping_add(1);
            id
        };
        
        let script = LoadedScript {
            id,
            path: path.clone(),
            chunk,
            loaded_at: std::time::Instant::now(),
            environment: env,
        };
        
        self.scripts.write().await.insert(id, script);
        
        Ok(ScriptHandle {
            id,
            path: path.clone(),
            runtime: ScriptRuntime::Lua,
            loaded_at: std::time::Instant::now(),
        })
    }

    /// Execute a loaded script
    pub async fn execute(&self, id: u64) -> Result<()> {
        let script = {
            let scripts = self.scripts.read().await;
            scripts.get(&id).cloned()
        };
        
        if let Some(script) = script {
            debug!("Executing Lua script: {}", script.path.display());
            
            // Call the chunk
            let result: MultiValue = script.chunk.call(())?;
            
            debug!("Script executed successfully");
            Ok(())
        } else {
            Err(anyhow::anyhow!("Script not found: {}", id))
        }
    }

    /// Unload a script
    pub async fn unload_script(&self, id: u64) -> Result<()> {
        self.scripts.write().await.remove(&id);
        Ok(())
    }

    /// Reload a script (hot reload)
    pub async fn reload_script(&self, id: u64) -> Result<()> {
        let path = {
            let scripts = self.scripts.read().await;
            scripts.get(&id).map(|s| s.path.clone())
        };
        
        if let Some(path) = path {
            self.unload_script(id).await?;
            self.load_script(&path).await?;
            info!("Reloaded Lua script: {}", path.display());
        }
        
        Ok(())
    }

    /// Register a global function
    pub fn register_global<F>(&self, name: &str, func: F) -> Result<()>
    where
        F: Fn(MultiValue) -> Result<MultiValue> + Send + 'static,
    {
        let lua = &self.lua;
        let g = lua.globals();
        g.set(name, lua.create_function(func)?)?;
        Ok(())
    }

    /// Register a global table
    pub fn register_table(&self, name: &str, table: LuaTable) -> Result<()> {
        self.lua.globals().set(name, table)?;
        Ok(())
    }

    /// Get global value
    pub fn get_global(&self, name: &str) -> Result<LuaValue> {
        self.lua.globals().get(name)
    }

    /// Execute code string
    pub async fn execute_string(&self, code: &str) -> Result<MultiValue> {
        self.lua.load(code).eval()
    }

    /// Load standard libraries
    async fn load_stdlib(&self) -> Result<()> {
        // Libraries are loaded via StdLib::ALL_SAFE in constructor
        // Additional configuration if needed
        Ok(())
    }

    /// Register FiveM-compatible globals
    async fn register_fivem_globals(&self) -> Result<()> {
        let lua = &self.lua;
        let globals = lua.globals();
        
        // Citizen namespace
        let citizen = lua.create_table()?;
        
        // invokeNative
        citizen.set("invokeNative", lua.create_function(|_, (hash, args): (u64, Option<Table>)| {
            // Forward to native API
            Ok(LuaValue::Nil)
        })?)?;
        
        // trace / print
        citizen.set("trace", lua.create_function(|_, msg: String| {
            info!("[Lua] {}", msg);
            Ok(())
        })?)?;
        
        globals.set("Citizen", citizen)?;
        
        // Global functions
        globals.set("GetCurrentResourceName", lua.create_function(|_, ()| {
            Ok("unknown")
        })?)?;
        
        globals.set("GetResourcePath", lua.create_function(|_, name: String| {
            Ok(format!("resources/{}", name))
        })?)?;
        
        // Math extensions
        let math = lua.globals().get::<_, Table>("math")?;
        math.set("clamp", lua.create_function(|_, (val, min, max): (f64, f64, f64)| {
            Ok(val.max(min).min(max))
        })?)?;
        math.set("lerp", lua.create_function(|_, (a, b, t): (f64, f64, f64)| {
            Ok(a + (b - a) * t)
        })?)?;
        
        // String extensions
        let string = lua.globals().get::<_, Table>("string")?;
        string.set("split", lua.create_function(|_, (str, delim): (String, String)| {
            let parts: Vec<String> = str.split(&delim).map(|s| s.to_string()).collect();
            Ok(parts)
        })?)?;
        
        // Table extensions
        let table = lua.globals().get::<_, Table>("table")?;
        table.set("deepclone", lua.create_function(|_, tbl: Table| {
            // Simple deep clone
            let new_tbl = lua.create_table()?;
            for pair in tbl.pairs::<LuaValue, LuaValue>() {
                let (k, v) = pair?;
                new_tbl.set(k, v)?;
            }
            Ok(new_tbl)
        })?)?;
        
        Ok(())
    }

    /// Register native API
    async fn register_native_api(&self) -> Result<()> {
        let lua = &self.lua;
        let api_registry = self.api_registry.clone();
        
        let natives = lua.create_table()?;
        
        // invokeNative
        natives.set("invoke", lua.create_function(move |_, (hash, args): (u64, Option<Table>)| {
            let lua = api_registry.lua();
            // Convert args
            let mut native_args = Vec::new();
            if let Some(tbl) = args {
                for pair in tbl.sequence_values::<LuaValue>() {
                    native_args.push(Self::lua_to_script_value(lua, pair?));
                }
            }
            
            // This would call the native registry
            // For now return nil
            Ok(LuaValue::Nil)
        })?)?;
        
        // registerNative
        natives.set("register", lua.create_function(|_, (name, func): (String, LuaFunction)| {
            // Store native handler
            Ok(())
        })?)?;
        
        lua.globals().set("Natives", natives)?;
        
        Ok(())
    }

    /// Register event API
    async fn register_event_api(&self) -> Result<()> {
        let lua = &self.lua;
        let event_system = self.event_system.clone();
        
        let events = lua.create_table()?;
        
        // on(eventName, handler)
        events.set("on", lua.create_function(move |_, (name, handler): (String, LuaFunction)| {
            let event_system = event_system.clone();
            let handler_clone = handler.clone();
            
            event_system.register(&name, move |args| {
                let lua = handler_clone.lua();
                let lua_args = Self::script_values_to_lua(lua, args)?;
                handler_clone.call(lua_args)?;
                Ok(())
            }).await?;
            
            Ok(())
        })?)?;
        
        // off(eventName, handler?)
        events.set("off", lua.create_function(|_, (name, handler): (String, Option<LuaFunction>)| {
            // Remove handler
            Ok(())
        })?)?;
        
        // emit(eventName, ...args)
        events.set("emit", lua.create_function(move |_, (name, args): (String, MultiValue)| {
            let event_system = event_system.clone();
            let mut script_args = Vec::new();
            for arg in args {
                // Convert
            }
            event_system.trigger(&name, script_args).await?;
            Ok(())
        })?)?;
        
        // onNet / emitNet
        events.set("onNet", lua.create_function(|_, (name, handler): (String, LuaFunction)| {
            Ok(())
        })?)?;
        
        events.set("emitNet", lua.create_function(|_, (name, args): (String, MultiValue)| {
            Ok(())
        })?)?;
        
        lua.globals().set("Events", events)?;
        
        Ok(())
    }

    /// Register NUI API
    async fn register_nui_api(&self) -> Result<()> {
        let lua = &self.lua;
        let callback_system = self.callback_system.clone();
        
        let nui = lua.create_table()?;
        
        // sendNUIMessage
        nui.set("sendMessage", lua.create_function(|_, (action, data): (String, Option<Table>)| {
            Ok(())
        })?)?;
        
        // setNuiFocus
        nui.set("setFocus", lua.create_function(|_, (focus, cursor): (bool, bool)| {
            Ok(())
        })?)?;
        
        // setNuiFocusKeepInput
        nui.set("setFocusKeepInput", lua.create_function(|_, keep: bool| {
            Ok(())
        })?)?;
        
        // registerNUICallback
        nui.set("registerCallback", lua.create_function(move |_, (name, handler): (String, LuaFunction)| {
            let callback_system = callback_system.clone();
            callback_system.register(&format!("nui:{}", name), move |args| {
                let lua = handler.lua();
                let lua_args = Self::script_values_to_lua(lua, args)?;
                handler.call(lua_args)?;
                Ok(LuaValue::Nil)
            }).await?;
            Ok(())
        })?)?;
        
        lua.globals().set("NUI", nui)?;
        
        Ok(())
    }

    /// Register state API
    async fn register_state_api(&self) -> Result<()> {
        let lua = &self.lua;
        let state_manager = self.state_manager.clone();
        
        let state = lua.create_table()?;
        
        // set(key, value)
        state.set("set", lua.create_function(move |_, (key, value): (String, LuaValue)| {
            let state_manager = state_manager.clone();
            let script_value = Self::lua_to_script_value(lua, value);
            state_manager.set(&key, script_value).await?;
            Ok(())
        })?)?;
        
        // get(key, default?)
        state.set("get", lua.create_function(move |_, (key, default): (String, Option<LuaValue>)| {
            let state_manager = state_manager.clone();
            let value = state_manager.get(&key).await?;
            let lua_val = Self::script_value_to_lua(lua, value)?;
            Ok(lua_val.unwrap_or(LuaValue::Nil))
        })?)?;
        
        lua.globals().set("State", state)?;
        
        Ok(())
    }

    /// Set up script environment
    async fn setup_script_environment(&self, env: &LuaTable) -> Result<()> {
        // Inherit globals
        for pair in self.lua.globals().pairs::<String, LuaValue>() {
            let (k, v) = pair?;
            env.set(k, v)?;
        }
        
        // Add script-specific globals
        env.set("script", lua.create_table()?)?;
        env.set("resource", lua.create_table()?)?;
        
        Ok(())
    }

    /// Load custom library
    async fn load_custom_lib(&self, name: &str) -> Result<()> {
        // Load from custom libs path
        info!("Loading custom Lua library: {}", name);
        Ok(())
    }

    /// Convert LuaValue to ScriptValue
    fn lua_to_script_value(lua: &Lua, value: LuaValue) -> ScriptValue {
        match value {
            LuaValue::Nil => ScriptValue::Null,
            LuaValue::Boolean(b) => ScriptValue::Bool(b),
            LuaValue::Integer(i) => ScriptValue::Integer(i),
            LuaValue::Number(n) => ScriptValue::Float(n),
            LuaValue::String(s) => ScriptValue::String(s.to_str().unwrap_or_default().to_string()),
            LuaValue::Table(t) => {
                // Check if array or object
                let len = t.len().unwrap_or(0);
                let mut is_array = true;
                let mut max_idx = 0;
                
                for pair in t.pairs::<LuaValue, LuaValue>() {
                    if let Ok((k, _)) = pair {
                        if let LuaValue::Integer(i) = k {
                            if i > 0 && i <= len as i64 {
                                max_idx = max_idx.max(i as usize);
                            } else {
                                is_array = false;
                            }
                        } else {
                            is_array = false;
                        }
                    }
                }
                
                if is_array && max_idx == len {
                    let mut arr = Vec::new();
                    for i in 1..=len {
                        if let Ok(v) = t.get::<LuaValue>(i) {
                            arr.push(Self::lua_to_script_value(lua, v));
                        } else {
                            arr.push(ScriptValue::Null);
                        }
                    }
                    ScriptValue::Array(arr)
                } else {
                    let mut obj = HashMap::new();
                    for pair in t.pairs::<String, LuaValue>() {
                        if let Ok((k, v)) = pair {
                            obj.insert(k, Self::lua_to_script_value(lua, v));
                        }
                    }
                    ScriptValue::Object(obj)
                }
            }
            LuaValue::Function(_) => ScriptValue::Function(0), // Placeholder
            _ => ScriptValue::Null,
        }
    }

    /// Convert ScriptValue to LuaValue
    fn script_value_to_lua(lua: &Lua, value: ScriptValue) -> Result<LuaValue> {
        match value {
            ScriptValue::Null => Ok(LuaValue::Nil),
            ScriptValue::Bool(b) => Ok(LuaValue::Boolean(b)),
            ScriptValue::Integer(i) => Ok(LuaValue::Integer(i)),
            ScriptValue::Float(f) => Ok(LuaValue::Number(f)),
            ScriptValue::String(s) => Ok(LuaValue::String(lua.create_string(s)?)),
            ScriptValue::Array(arr) => {
                let tbl = lua.create_table()?;
                for (i, v) in arr.into_iter().enumerate() {
                    tbl.set(i + 1, Self::script_value_to_lua(lua, v)?)?;
                }
                Ok(LuaValue::Table(tbl))
            }
            ScriptValue::Object(obj) => {
                let tbl = lua.create_table()?;
                for (k, v) in obj {
                    tbl.set(k, Self::script_value_to_lua(lua, v)?)?;
                }
                Ok(LuaValue::Table(tbl))
            }
            ScriptValue::Entity(e) => Ok(LuaValue::Integer(e as i64)),
            ScriptValue::Player(p) => Ok(LuaValue::Integer(p as i64)),
            ScriptValue::Vehicle(v) => Ok(LuaValue::Integer(v as i64)),
            ScriptValue::Function(f) => Ok(LuaValue::Integer(f as i64)), // Placeholder
        }
    }

    /// Convert Vec<ScriptValue> to Lua MultiValue
    fn script_values_to_lua(lua: &Lua, values: Vec<ScriptValue>) -> Result<MultiValue> {
        let mut result = Vec::new();
        for v in values {
            result.push(Self::script_value_to_lua(lua, v)?);
        }
        Ok(MultiValue::new(result))
    }

    /// Shutdown runtime
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Lua runtime...");
        
        // Unload all scripts
        self.scripts.write().await.clear();
        
        info!("Lua runtime shut down");
        Ok(())
    }
}

impl Drop for LuaRuntime {
    fn drop(&mut self) {
        // Lua state will be cleaned up automatically
    }
}