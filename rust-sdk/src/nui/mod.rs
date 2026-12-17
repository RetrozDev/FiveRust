//! NUI (New UI) system - CEF integration for web-based UI

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

/// NUI context for callbacks
#[derive(Debug, Clone)]
pub struct NuiContext {
    pub callback_id: String,
    pub source: u32,  // Player server ID
    pub ui_name: String,
}

/// NUI callback registration
pub struct NuiRegistration {
    name: String,
    ui: Option<String>,
    handler: Box<dyn Fn(NuiContext, serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send>> + Send + Sync>,
}

impl NuiRegistration {
    pub fn new(
        name: String,
        ui: Option<String>,
        handler: impl Fn(NuiContext, serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send>> + Send + Sync + 'static,
    ) -> Self {
        Self { name, ui, handler: Box::new(handler) }
    }
    
    pub fn name(&self) -> &str { &self.name }
    pub fn ui(&self) -> Option<&str> { self.ui.as_deref() }
    
    pub async fn execute(&self, ctx: NuiContext, data: serde_json::Value) -> Result<serde_json::Value> {
        (self.handler)(ctx, data).await
    }
}

/// NUI manager
pub struct NuiManager {
    callbacks: Arc<RwLock<HashMap<String, NuiCallback>>>,
    registrations: Arc<RwLock<Vec<NuiRegistration>>>,
    open_uis: Arc<RwLock<HashMap<u32, Vec<String>>>>,  // player -> UI names
    focus_state: Arc<RwLock<HashMap<u32, FocusState>>>,
}

#[derive(Debug, Clone)]
struct NuiCallback {
    name: String,
    handler: Arc<dyn Fn(NuiContext, serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send>> + Send + Sync>,
    ui: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct FocusState {
    has_focus: bool,
    keep_input: bool,
    cursor_visible: bool,
    ui_name: Option<String>,
}

impl NuiManager {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            callbacks: Arc::new(RwLock::new(HashMap::new())),
            registrations: Arc::new(RwLock::new(Vec::new())),
            open_uis: Arc::new(RwLock::new(HashMap::new())),
            focus_state: Arc::new(RwLock::new(HashMap::new())),
        })
    }
    
    /// Register a NUI callback
    pub async fn register_callback(
        &self,
        name: &str,
        ui: Option<String>,
        handler: impl Fn(NuiContext, serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send>> + Send + Sync + 'static,
    ) -> Result<()> {
        let callback = NuiCallback {
            name: name.to_string(),
            handler: Arc::new(handler),
            ui,
        };
        
        self.callbacks.write().await.insert(name.to_string(), callback);
        info!("Registered NUI callback: {}", name);
        Ok(())
    }
    
    /// Register macro-generated callback
    pub async fn register_macro(&self, reg: NuiRegistration) -> Result<()> {
        self.registrations.write().await.push(reg);
        Ok(())
    }
    
    /// Open a UI for a player
    pub async fn open_ui(&self, player: u32, ui_name: &str, url: &str, focus: bool, cursor: bool) -> Result<()> {
        // Send to client to open UI
        self.send_nui_message(player, "open", serde_json::json!({
            "ui": ui_name,
            "url": url,
            "focus": focus,
            "cursor": cursor,
        })).await?;
        
        // Track open UI
        self.open_uis.write().await
            .entry(player)
            .or_default()
            .push(ui_name.to_string());
        
        // Update focus state
        if focus {
            let mut state = self.focus_state.write().await
                .entry(player)
                .or_default();
            state.has_focus = true;
            state.keep_input = false;
            state.cursor_visible = cursor;
            state.ui_name = Some(ui_name.to_string());
        }
        
        info!("Opened UI {} for player {}", ui_name, player);
        Ok(())
    }
    
    /// Close a UI for a player
    pub async fn close_ui(&self, player: u32, ui_name: &str) -> Result<()> {
        self.send_nui_message(player, "close", serde_json::json!({
            "ui": ui_name,
        })).await?;
        
        // Remove from tracking
        if let Some(uis) = self.open_uis.write().await.get_mut(&player) {
            uis.retain(|u| u != ui_name);
        }
        
        // Update focus state
        let mut state = self.focus_state.write().await
            .entry(player)
            .or_default();
        
        if state.ui_name.as_deref() == Some(ui_name) {
            state.has_focus = false;
            state.keep_input = false;
            state.cursor_visible = false;
            state.ui_name = None;
        }
        
        info!("Closed UI {} for player {}", ui_name, player);
        Ok(())
    }
    
    /// Close all UIs for a player
    pub async fn close_all_uis(&self, player: u32) -> Result<()> {
        let uis = self.open_uis.write().await.remove(&player).unwrap_or_default();
        
        for ui in uis {
            self.send_nui_message(player, "close", serde_json::json!({ "ui": ui })).await?;
        }
        
        self.focus_state.write().await.remove(&player);
        
        info!("Closed all UIs for player {}", player);
        Ok(())
    }
    
    /// Set focus for a player
    pub async fn set_focus(&self, player: u32, focus: bool, cursor: bool, keep_input: bool) -> Result<()> {
        self.send_nui_message(player, "setFocus", serde_json::json!({
            "focus": focus,
            "cursor": cursor,
            "keepInput": keep_input,
        })).await?;
        
        let mut state = self.focus_state.write().await
            .entry(player)
            .or_default();
        state.has_focus = focus;
        state.keep_input = keep_input;
        state.cursor_visible = cursor;
        
        Ok(())
    }
    
    /// Send message to UI
    pub async fn send_message(&self, player: u32, ui_name: &str, action: &str, data: serde_json::Value) -> Result<()> {
        self.send_nui_message(player, "message", serde_json::json!({
            "ui": ui_name,
            "action": action,
            "data": data,
        })).await?;
        Ok(())
    }
    
    /// Send raw NUI message
    async fn send_nui_message(&self, player: u32, msg_type: &str, payload: serde_json::Value) -> Result<()> {
        // This would send to the client via networking
        debug!("NUI -> Player {}: {} {}", player, msg_type, payload);
        Ok(())
    }
    
    /// Handle incoming NUI callback from client
    pub async fn handle_callback(
        &self,
        player: u32,
        callback_id: String,
        name: String,
        data: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let ctx = NuiContext {
            callback_id,
            source: player,
            ui_name: String::new(),
        };
        
        // Check registrations first
        let registrations = self.registrations.read().await;
        for reg in registrations.iter() {
            if reg.name() == name {
                return reg.execute(ctx, data).await;
            }
        }
        
        // Check callbacks
        let callbacks = self.callbacks.read().await;
        if let Some(callback) = callbacks.get(&name) {
            return callback.handler(ctx, data).await;
        }
        
        warn!("No handler for NUI callback: {}", name);
        Ok(serde_json::json!({ "error": "Callback not found" }))
    }
    
    /// Get open UIs for player
    pub async fn get_open_uis(&self, player: u32) -> Vec<String> {
        self.open_uis.read().await
            .get(&player)
            .cloned()
            .unwrap_or_default()
    }
    
    /// Check if player has focus
    pub async fn has_focus(&self, player: u32) -> bool {
        self.focus_state.read().await
            .get(&player)
            .map(|s| s.has_focus)
            .unwrap_or(false)
    }
    
    /// Get focus state
    pub async fn get_focus_state(&self, player: u32) -> Option<FocusState> {
        self.focus_state.read().await.get(&player).cloned()
    }
    
    /// Send notification to UI
    pub async fn notify(&self, player: u32, title: &str, message: &str, r#type: NotificationType) -> Result<()> {
        self.send_message(player, "*", "notification", serde_json::json!({
            "title": title,
            "message": message,
            "type": r#type.to_string(),
        })).await
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.callbacks.write().await.clear();
        self.registrations.write().await.clear();
        self.open_uis.write().await.clear();
        self.focus_state.write().await.clear();
        info!("NuiManager shut down");
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationType {
    Info,
    Success,
    Warning,
    Error,
}

/// Helper functions for common UI patterns
impl NuiManager {
    /// Open a React/Vue/Svelte app UI
    pub async fn open_app(&self, player: u32, app_name: &str, focus: bool) -> Result<()> {
        let url = format!("nui://{}/index.html", app_name);
        self.open_ui(player, app_name, &url, focus, focus).await
    }
    
    /// Open a simple HTML page
    pub async fn open_page(&self, player: u32, page_name: &str, html: &str, focus: bool) -> Result<()> {
        // This would serve the HTML via the resource's web server
        let url = format!("nui://{}/{}.html", page_name, page_name);
        self.open_ui(player, page_name, &url, focus, focus).await
    }
    
    /// Show a modal dialog
    pub async fn show_modal(&self, player: u32, title: &str, message: &str, buttons: Vec<ModalButton>) -> Result<String> {
        let callback_id = Uuid::new_v4().to_string();
        
        self.send_message(player, "modal", "show", serde_json::json!({
            "callbackId": callback_id,
            "title": title,
            "message": message,
            "buttons": buttons,
        })).await?;
        
        // Wait for response (would need a oneshot channel)
        Ok(callback_id)
    }
    
    /// Show a confirmation dialog
    pub async fn confirm(&self, player: u32, title: &str, message: &str) -> Result<bool> {
        let buttons = vec![
            ModalButton { label: "Yes".to_string(), value: true, primary: true },
            ModalButton { label: "No".to_string(), value: false, primary: false },
        ];
        
        let callback_id = self.show_modal(player, title, message, buttons).await?;
        
        // In real implementation, wait for callback
        Ok(false)
    }
    
    /// Show an input dialog
    pub async fn input(&self, player: u32, title: &str, placeholder: &str, default: &str) -> Result<Option<String>> {
        let callback_id = Uuid::new_v4().to_string();
        
        self.send_message(player, "modal", "input", serde_json::json!({
            "callbackId": callback_id,
            "title": title,
            "placeholder": placeholder,
            "default": default,
        })).await?;
        
        Ok(None)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalButton {
    pub label: String,
    pub value: serde_json::Value,
    pub primary: bool,
}

/// NUI callback helpers
pub mod callback {
    use super::*;
    
    /// Simple callback handler
    pub async fn simple<F, Fut>(manager: &NuiManager, name: &str, handler: F) -> Result<()>
    where
        F: Fn(serde_json::Value) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<serde_json::Value>> + Send,
    {
        manager.register_callback(name, None, move |ctx, data| {
            Box::pin(handler(data))
        }).await
    }
    
    /// Typed callback handler
    pub async fn typed<T: DeserializeOwned, R: Serialize, F, Fut>(
        manager: &NuiManager,
        name: &str,
        handler: F,
    ) -> Result<()>
    where
        F: Fn(NuiContext, T) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<R>> + Send,
    {
        manager.register_callback(name, None, move |ctx, data| {
            let input: T = match serde_json::from_value(data) {
                Ok(v) => v,
                Err(e) => {
                    return Box::pin(async move {
                        Ok(serde_json::json!({ "error": format!("Invalid input: {}", e) }))
                    });
                }
            };
            Box::pin(async move {
                match handler(ctx, input).await {
                    Ok(result) => Ok(serde_json::to_value(result)?),
                    Err(e) => Ok(serde_json::json!({ "error": e.to_string() })),
                }
            })
        }).await
    }
}

/// Built-in NUI callbacks
pub mod builtin {
    use super::*;
    
    pub async fn register_builtin(manager: &NuiManager) -> Result<()> {
        // Ready callback - UI loaded
        callback::simple(manager, "nui:ready", |data| async move {
            debug!("UI ready: {:?}", data);
            Ok(serde_json::json!({ "success": true }))
        }).await?;
        
        // Focus change
        callback::simple(manager, "nui:focusChange", |data| async move {
            debug!("Focus change: {:?}", data);
            Ok(serde_json::json!({ "success": true }))
        }).await?;
        
        // Close UI
        callback::simple(manager, "nui:close", |data| async move {
            debug!("Close UI: {:?}", data);
            Ok(serde_json::json!({ "success": true }))
        }).await?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_nui_manager() {
        let manager = NuiManager::new().await.unwrap();
        
        manager.open_ui(1, "test_ui", "nui://test/index.html", true, true).await.unwrap();
        assert!(manager.has_focus(1).await);
        
        manager.close_ui(1, "test_ui").await.unwrap();
        assert!(!manager.has_focus(1).await);
    }
}