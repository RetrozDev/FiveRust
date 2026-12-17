//! Native Integration - Bridge between NUI and game natives
//!
//! Provides the FiveM-compatible native API for NUI:
//! - SET_NUI_FOCUS
//! - SET_NUI_FOCUS_KEEP_INPUT
//! - GET_NUI_CURSOR_POSITION
//! - SET_CURSOR_LOCATION
//! - SET_CURSOR_SPRITE
//! - LOAD_RESOURCE_UI
//! - etc.

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, info};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::natives::NativeRegistry;

/// Native Integration
pub struct NativeIntegration {
    native_registry: Arc<NativeRegistry>,
    nui_focus: Arc<RwLock<bool>>,
    nui_focus_keep_input: Arc<RwLock<bool>>,
    cursor_position: Arc<RwLock<(f32, f32)>>,
    cursor_sprite: Arc<RwLock<i32>>,
    cursor_visible: Arc<RwLock<bool>>,
    registered_uis: Arc<RwLock<HashMap<String, RegisteredUi>>>,
}

impl NativeIntegration {
    pub fn new() -> Self {
        Self {
            native_registry: Arc::new(NativeRegistry::new()),
            nui_focus: Arc::new(RwLock::new(false)),
            nui_focus_keep_input: Arc::new(RwLock::new(false)),
            cursor_position: Arc::new(RwLock::new((0.0, 0.0))),
            cursor_sprite: Arc::new(RwLock::new(0)),
            cursor_visible: Arc::new(RwLock::new(true)),
            registered_uis: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Initialize native integration
    pub async fn initialize(&self) -> Result<()> {
        // Register FiveM-compatible NUI natives
        self.register_nui_natives().await;
        info!("Native integration initialized");
        Ok(())
    }

    /// Shutdown
    pub async fn shutdown(&self) -> Result<()> {
        self.set_nui_focus(false, false).await?;
        info!("Native integration shut down");
        Ok(())
    }

    /// Register FiveM-compatible NUI natives
    async fn register_nui_natives(&self) {
        // These would be registered with the native registry
        // For now, we document them
        
        // SET_NUI_FOCUS(hasFocus, hasCursor)
        // SET_NUI_FOCUS_KEEP_INPUT(keepInput)
        // GET_NUI_CURSOR_POSITION() -> x, y
        // SET_CURSOR_LOCATION(x, y)
        // SET_CURSOR_SPRITE(spriteId)
        // SET_CURSOR_VISIBLE(visible)
        // LOAD_RESOURCE_UI(resourceName, path)
        // GET_RESOURCE_UI_URL(resourceName, path) -> url
        // HAS_NUI_FOCUS() -> bool
        // IS_NUI_FOCUS_KEEPING_INPUT() -> bool
    }

    /// SET_NUI_FOCUS native
    pub async fn set_nui_focus(&self, focus: bool, cursor: bool) -> Result<()> {
        *self.nui_focus.write().await = focus;
        *self.nui_focus_keep_input.write().await = false; // Reset unless explicitly set
        
        if focus {
            debug!("NUI focus enabled (cursor: {})", cursor);
        } else {
            debug!("NUI focus disabled");
        }
        
        Ok(())
    }

    /// SET_NUI_FOCUS_KEEP_INPUT native
    pub async fn set_nui_focus_keep_input(&self, keep: bool) -> Result<()> {
        *self.nui_focus_keep_input.write().await = keep;
        debug!("NUI focus keep input: {}", keep);
        Ok(())
    }

    /// HAS_NUI_FOCUS native
    pub async fn has_nui_focus(&self) -> bool {
        *self.nui_focus.read().await
    }

    /// IS_NUI_FOCUS_KEEPING_INPUT native
    pub async fn is_nui_focus_keeping_input(&self) -> bool {
        *self.nui_focus_keep_input.read().await
    }

    /// GET_NUI_CURSOR_POSITION native
    pub async fn get_nui_cursor_position(&self) -> (f32, f32) {
        *self.cursor_position.read().await
    }

    /// SET_CURSOR_LOCATION native
    pub async fn set_cursor_location(&self, x: f32, y: f32) -> Result<()> {
        *self.cursor_position.write().await = (x, y);
        debug!("Cursor location set: {}, {}", x, y);
        Ok(())
    }

    /// SET_CURSOR_SPRITE native
    pub async fn set_cursor_sprite(&self, sprite: i32) -> Result<()> {
        *self.cursor_sprite.write().await = sprite;
        debug!("Cursor sprite set: {}", sprite);
        Ok(())
    }

    /// SET_CURSOR_VISIBLE native
    pub async fn set_cursor_visible(&self, visible: bool) -> Result<()> {
        *self.cursor_visible.write().await = visible;
        debug!("Cursor visible: {}", visible);
        Ok(())
    }

    /// LOAD_RESOURCE_UI native
    pub async fn load_resource_ui(&self, resource: &str, path: &str) -> Result<()> {
        let mut registered = self.registered_uis.write().await;
        
        let ui = RegisteredUi {
            resource: resource.to_string(),
            path: path.to_string(),
            loaded: true,
            url: format!("nui://{}/{}", resource, path),
        };
        
        registered.insert(format!("{}:{}", resource, path), ui);
        
        info!("Resource UI loaded: {}:{}", resource, path);
        Ok(())
    }

    /// GET_RESOURCE_UI_URL native
    pub async fn get_resource_ui_url(&self, resource: &str, path: &str) -> Result<String> {
        let registered = self.registered_uis.read().await;
        
        if let Some(ui) = registered.get(&format!("{}:{}", resource, path)) {
            Ok(ui.url.clone())
        } else {
            Ok(format!("nui://{}/{}", resource, path))
        }
    }

    /// Register a UI callback for FiveM compatibility
    pub fn register_ui_callback(&self, name: &str, handler: impl Fn(Vec<Value>) -> Result<Value> + Send + Sync + 'static) {
        // Register with native registry
    }

    /// Get registered UIs
    pub async fn get_registered_uis(&self) -> Vec<RegisteredUi> {
        self.registered_uis.read().await.values().cloned().collect()
    }
}

impl Default for NativeIntegration {
    fn default() -> Self {
        Self::new()
    }
}

/// Registered UI info
#[derive(Debug, Clone)]
pub struct RegisteredUi {
    pub resource: String,
    pub path: String,
    pub loaded: bool,
    pub url: String,
}

use std::collections::HashMap;