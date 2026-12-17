//! FiveRust Resource System - Manifest, lifecycle, dependencies, hot-reload
//!
//! Provides:
//! - Resource manifest parsing (fxmanifest.lua / resource.toml)
//! - Resource loading and lifecycle management
//! - Dependency resolution
//! - Hot-reload support
//! - Asset streaming
//! - Permission system

pub mod assets;
pub mod dependencies;
pub mod hotreload;
pub mod lifecycle;
pub mod loader;
pub mod manifest;
pub mod permissions;

use std::sync::Arc;
use std::path::PathBuf;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;

use self::manifest::Manifest;
use self::loader::ResourceLoader;
use self::lifecycle::ResourceLifecycle;
use self::hotreload::HotReloadManager;
use self::dependencies::DependencyResolver;
use self::assets::AssetManager;
use self::permissions::PermissionManager;

/// Resource system configuration
#[derive(Debug, Clone)]
pub struct ResourceConfig {
    pub resources_dir: PathBuf,
    pub max_resources: usize,
    pub enable_hot_reload: bool,
    pub hot_reload_debounce_ms: u64,
    pub load_timeout: std::time::Duration,
    pub enable_asset_streaming: bool,
    pub asset_cache_size: usize,
    pub strict_manifest: bool,
}

impl Default for ResourceConfig {
    fn default() -> Self {
        Self {
            resources_dir: PathBuf::from("resources"),
            max_resources: 512,
            enable_hot_reload: true,
            hot_reload_debounce_ms: 500,
            load_timeout: std::time::Duration::from_secs(30),
            enable_asset_streaming: true,
            asset_cache_size: 1024 * 1024 * 100, // 100MB
            strict_manifest: true,
        }
    }
}

/// Resource metadata
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceMetadata {
    pub name: String,
    pub version: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub repository: Option<String>,
    pub license: Option<String>,
    pub game: GameType,
    pub api_version: String,
    pub dependencies: Vec<Dependency>,
    pub provides: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GameType {
    Gta5,
    Rdr2,
    Common,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Dependency {
    pub name: String,
    pub version: Option<String>,
    pub optional: bool,
    pub repository: Option<String>,
}

/// Resource state
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceState {
    Unloaded,
    Loading,
    Loaded,
    Starting,
    Running,
    Stopping,
    Stopped,
    Error,
    Unloading,
}

/// Resource instance
pub struct Resource {
    pub metadata: ResourceMetadata,
    pub manifest: Manifest,
    pub path: PathBuf,
    pub state: Arc<RwLock<ResourceState>>,
    pub started_at: Option<std::time::Instant>,
    pub error: Arc<RwLock<Option<String>>>,
    pub scripts: Vec<ScriptInfo>,
    pub files: Vec<FileInfo>,
    pub exports: Vec<ExportInfo>,
    pub events: Vec<EventInfo>,
}

#[derive(Debug, Clone)]
pub struct ScriptInfo {
    pub path: PathBuf,
    pub script_type: ScriptType,
    pub client: bool,
    pub server: bool,
    pub entry_point: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptType {
    Lua,
    JavaScript,
    Rust,
    CSharp,
    Wasm,
}

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub size: u64,
    pub hash: String,
    pub file_type: FileType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Script,
    Asset,
    Config,
    Data,
    Ui,
    Other,
}

#[derive(Debug, Clone)]
pub struct ExportInfo {
    pub name: String,
    pub resource: String,
    pub script_type: ScriptType,
}

#[derive(Debug, Clone)]
pub struct EventInfo {
    pub name: String,
    pub resource: String,
    pub script_type: ScriptType,
    pub net: bool,
}

/// Resource Manager - Main entry point
pub struct ResourceManager {
    config: ResourceConfig,
    loader: Arc<ResourceLoader>,
    lifecycle: Arc<ResourceLifecycle>,
    hot_reload: Arc<HotReloadManager>,
    dependencies: Arc<DependencyResolver>,
    assets: Arc<AssetManager>,
    permissions: Arc<PermissionManager>,
    resources: Arc<RwLock<HashMap<String, Arc<Resource>>>>,
    load_order: Arc<RwLock<Vec<String>>>,
}

impl ResourceManager {
    pub async fn new(config: ResourceConfig) -> Result<Self> {
        info!("Initializing Resource Manager...");
        
        let loader = Arc::new(ResourceLoader::new(config.clone()).await?);
        let lifecycle = Arc::new(ResourceLifecycle::new(config.clone()).await?);
        let hot_reload = Arc::new(HotReloadManager::new(config.clone()).await?);
        let dependencies = Arc::new(DependencyResolver::new(config.clone()).await?);
        let assets = Arc::new(AssetManager::new(config.clone()).await?);
        let permissions = Arc::new(PermissionManager::new(config.clone()).await?);
        
        let manager = Self {
            config,
            loader,
            lifecycle,
            hot_reload,
            dependencies,
            assets,
            permissions,
            resources: Arc::new(RwLock::new(HashMap::new())),
            load_order: Arc::new(RwLock::new(Vec::new())),
        };
        
        // Start hot-reload watcher
        if manager.config.enable_hot_reload {
            manager.hot_reload.start_watcher(&manager).await?;
        }
        
        info!("Resource Manager initialized");
        Ok(manager)
    }

    /// Load a resource from directory
    pub async fn load_resource(&self, path: &PathBuf) -> Result<Arc<Resource>> {
        info!("Loading resource from: {}", path.display());
        
        // Load manifest
        let manifest = self.loader.load_manifest(path).await?;
        
        // Validate metadata
        self.validate_metadata(&manifest.metadata).await?;
        
        // Resolve dependencies
        let load_order = self.dependencies.resolve(&manifest).await?;
        
        // Load dependencies first
        for dep in &load_order {
            if !self.resources.read().await.contains_key(dep) {
                let dep_path = self.config.resources_dir.join(dep);
                if dep_path.exists() {
                    self.load_resource(&dep_path).await?;
                }
            }
        }
        
        // Load resource files
        let files = self.loader.scan_files(path).await?;
        
        // Parse scripts
        let scripts = self.loader.parse_scripts(&files).await?;
        
        // Extract exports/events
        let exports = self.loader.extract_exports(&scripts).await?;
        let events = self.loader.extract_events(&scripts).await?;
        
        // Create resource instance
        let resource = Arc::new(Resource {
            metadata: manifest.metadata.clone(),
            manifest,
            path: path.clone(),
            state: Arc::new(RwLock::new(ResourceState::Unloaded)),
            started_at: None,
            error: Arc::new(RwLock::new(None)),
            scripts,
            files,
            exports,
            events,
        });
        
        // Register resource
        self.resources.write().await.insert(resource.metadata.name.clone(), resource.clone());
        
        // Update load order
        let mut order = self.load_order.write().await;
        if !order.contains(&resource.metadata.name) {
            order.push(resource.metadata.name.clone());
        }
        
        info!("Loaded resource: {}", resource.metadata.name);
        Ok(resource)
    }

    /// Start a resource
    pub async fn start_resource(&self, name: &str) -> Result<()> {
        let resource = self.get_resource(name).await
            .ok_or_else(|| anyhow::anyhow!("Resource not found: {}", name))?;
        
        self.lifecycle.start(resource).await
    }

    /// Stop a resource
    pub async fn stop_resource(&self, name: &str) -> Result<()> {
        let resource = self.get_resource(name).await
            .ok_or_else(|| anyhow::anyhow!("Resource not found: {}", name))?;
        
        self.lifecycle.stop(resource).await
    }

    /// Restart a resource
    pub async fn restart_resource(&self, name: &str) -> Result<()> {
        self.stop_resource(name).await?;
        self.start_resource(name).await
    }

    /// Unload a resource
    pub async fn unload_resource(&self, name: &str) -> Result<()> {
        let resource = self.get_resource(name).await
            .ok_or_else(|| anyhow::anyhow!("Resource not found: {}", name))?;
        
        self.lifecycle.unload(resource).await?;
        self.resources.write().await.remove(name);
        self.load_order.write().await.retain(|n| n != name);
        
        info!("Unloaded resource: {}", name);
        Ok(())
    }

    /// Get resource by name
    pub async fn get_resource(&self, name: &str) -> Option<Arc<Resource>> {
        self.resources.read().await.get(name).cloned()
    }

    /// Get all resources
    pub async fn get_all_resources(&self) -> Vec<Arc<Resource>> {
        self.resources.read().await.values().cloned().collect()
    }

    /// Get resource state
    pub async fn get_state(&self, name: &str) -> Option<ResourceState> {
        self.get_resource(name).await.map(|r| *r.state.read().await)
    }

    /// Get load order
    pub async fn get_load_order(&self) -> Vec<String> {
        self.load_order.read().await.clone()
    }

    /// Validate resource metadata
    async fn validate_metadata(&self, metadata: &ResourceMetadata) -> Result<()> {
        if metadata.name.is_empty() {
            return Err(anyhow::anyhow!("Resource name cannot be empty"));
        }
        
        if self.config.strict_manifest {
            // Additional validation
        }
        
        Ok(())
    }

    /// Get hot reload manager
    pub fn hot_reload(&self) -> &Arc<HotReloadManager> {
        &self.hot_reload
    }

    /// Get asset manager
    pub fn assets(&self) -> &Arc<AssetManager> {
        &self.assets
    }

    /// Get permission manager
    pub fn permissions(&self) -> &Arc<PermissionManager> {
        &self.permissions
    }

    /// Shutdown resource manager
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Resource Manager...");
        
        // Stop all resources in reverse order
        let order = self.load_order.read().await.clone();
        for name in order.iter().rev() {
            let _ = self.stop_resource(name).await;
        }
        
        // Unload all
        for name in order {
            let _ = self.unload_resource(&name).await;
        }
        
        self.hot_reload.stop().await?;
        
        info!("Resource Manager shut down");
        Ok(())
    }
}

impl Default for ResourceManager {
    fn default() -> Self {
        // This won't work without config, but needed for trait bounds
        unimplemented!("Use ResourceManager::new()")
    }
}

use std::collections::HashMap;