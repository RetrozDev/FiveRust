//! NUI (Native UI) System - CEF-based web UI bridge
//!
//! Provides bidirectional communication between:
//! - JavaScript (CEF browser) ↔ Rust/Lua/JS scripting runtime
//! - Game natives ↔ Web UI
//! - Server ↔ Client UI (via networking)

pub mod cef_bridge;
pub mod message_bus;
pub mod callbacks;
pub mod events;
pub mod cursor;
pub mod focus;
pub mod resource_ui;
pub mod native_integration;

use std::sync::Arc;
use std::collections::HashMap;
use std::path::PathBuf;
use anyhow::Result;
use tracing::{info, debug, warn, error};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, RwLock, oneshot};
use uuid::Uuid;

use cef_bridge::CefBridge;
use message_bus::MessageBus;
use callbacks::CallbackManager;
use events::EventManager;
use cursor::CursorManager;
use focus::FocusManager;
use resource_ui::ResourceUiManager;
use native_integration::NativeIntegration;

/// NUI Configuration
#[derive(Debug, Clone)]
pub struct NuiConfig {
    pub cef: CefConfig,
    pub dev_tools: bool,
    pub dev_tools_port: u16,
    pub cache_path: PathBuf,
    pub log_path: PathBuf,
    pub locale: String,
    pub accept_language_list: String,
    pub user_agent: Option<String>,
    pub disable_gpu: bool,
    pub disable_gpu_compositing: bool,
    pub enable_gpu_rasterization: bool,
    pub remote_debugging_port: Option<u16>,
    pub off_screen_rendering: bool,
    pub transparency: bool,
    pub max_frame_rate: u32,
}

impl Default for NuiConfig {
    fn default() -> Self {
        Self {
            cef: CefConfig::default(),
            dev_tools: cfg!(debug_assertions),
            dev_tools_port: 9222,
            cache_path: PathBuf::from("cache/nui"),
            log_path: PathBuf::from("logs/nui"),
            locale: "fr-FR".to_string(),
            accept_language_list: "fr-FR,fr,en-US,en".to_string(),
            user_agent: None,
            disable_gpu: false,
            disable_gpu_compositing: false,
            enable_gpu_rasterization: true,
            remote_debugging_port: None,
            off_screen_rendering: true,
            transparency: true,
            max_frame_rate: 60,
        }
    }
}

/// CEF Configuration
#[derive(Debug, Clone)]
pub struct CefConfig {
    pub framework_dir: Option<PathBuf>,
    pub resources_dir: Option<PathBuf>,
    pub locales_dir: Option<PathBuf>,
    pub browser_subprocess_path: Option<PathBuf>,
    pub chrome_runtime: Option<PathBuf>,
    pub command_line_args: Vec<String>,
    pub multi_threaded_message_loop: bool,
    pub windowless_rendering_enabled: bool,
    pub shared_texture_enabled: bool,
    pub external_message_pump: bool,
}

impl Default for CefConfig {
    fn default() -> Self {
        Self {
            framework_dir: None,
            resources_dir: None,
            locales_dir: None,
            browser_subprocess_path: None,
            chrome_runtime: None,
            command_line_args: vec![
                "--disable-features=TranslateUI".to_string(),
                "--disable-extensions".to_string(),
                "--disable-plugins".to_string(),
                "--disable-background-networking".to_string(),
                "--disable-sync".to_string(),
                "--no-first-run".to_string(),
                "--no-default-browser-check".to_string(),
                "--disable-component-update".to_string(),
                "--disable-background-timer-throttling".to_string(),
                "--disable-renderer-backgrounding".to_string(),
                "--disable-ipc-flooding-protection".to_string(),
            ],
            multi_threaded_message_loop: true,
            windowless_rendering_enabled: true,
            shared_texture_enabled: true,
            external_message_pump: true,
        }
    }
}

/// NUI Message types for JS ↔ Rust communication
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum NuiMessage {
    /// From JS: Call a native/game function
    NativeCall {
        hash: u64,
        args: Vec<Value>,
        request_id: String,
    },
    /// From JS: Call a registered callback (Lua/JS/Rust)
    Callback {
        name: String,
        args: Vec<Value>,
        request_id: Option<String>,
    },
    /// From JS: Emit an event
    EventEmit {
        name: String,
        args: Vec<Value>,
    },
    /// From JS: NUI focus management
    SetFocus {
        focus: bool,
        cursor: bool,
    },
    /// From JS: Load a resource's NUI
    LoadResourceUi {
        resource: String,
        path: String,
    },
    /// From Rust: Response to NativeCall
    NativeResponse {
        request_id: String,
        result: Value,
        error: Option<String>,
    },
    /// From Rust: Response to Callback
    CallbackResponse {
        request_id: String,
        result: Value,
        error: Option<String>,
    },
    /// From Rust: Event to JS
    Event {
        name: String,
        args: Vec<Value>,
    },
    /// From Rust: Update NUI state
    UpdateState {
        key: String,
        value: Value,
    },
    /// From Rust: Close NUI
    Close,
    /// From Rust: Set cursor visibility
    SetCursor {
        visible: bool,
    },
    /// From Rust: Navigate to URL
    Navigate {
        url: String,
    },
    /// From Rust: Execute raw JS
    ExecuteJs {
        script: String,
        callback_id: Option<String>,
    },
    /// Internal: Ping/pong for connection health
    Ping {
        timestamp: u64,
    },
    Pong {
        timestamp: u64,
    },
}

/// NUI Manager - main entry point
pub struct NuiManager {
    config: NuiConfig,
    cef_bridge: Arc<CefBridge>,
    message_bus: Arc<MessageBus>,
    callbacks: Arc<CallbackManager>,
    events: Arc<EventManager>,
    cursor: Arc<CursorManager>,
    focus: Arc<FocusManager>,
    resource_ui: Arc<ResourceUiManager>,
    native_integration: Arc<NativeIntegration>,
    browsers: Arc<RwLock<HashMap<String, BrowserInstance>>>,
    next_browser_id: Arc<std::sync::atomic::AtomicU32>,
    shutdown_tx: Option<mpsc::Sender<()>>,
}

impl NuiManager {
    pub async fn new(config: NuiConfig) -> Result<Self> {
        info!("Initializing NUI Manager...");
        
        // Initialize CEF
        let cef_bridge = Arc::new(CefBridge::new(config.cef.clone()).await?);
        
        // Initialize subsystems
        let message_bus = Arc::new(MessageBus::new());
        let callbacks = Arc::new(CallbackManager::new());
        let events = Arc::new(EventManager::new());
        let cursor = Arc::new(CursorManager::new());
        let focus = Arc::new(FocusManager::new());
        let resource_ui = Arc::new(ResourceUiManager::new());
        let native_integration = Arc::new(NativeIntegration::new());
        
        // Register built-in callbacks
        Self::register_builtin_callbacks(&callbacks).await;
        
        let manager = Self {
            config,
            cef_bridge,
            message_bus,
            callbacks,
            events,
            cursor,
            focus,
            resource_ui,
            native_integration,
            browsers: Arc::new(RwLock::new(HashMap::new())),
            next_browser_id: Arc::new(std::sync::atomic::AtomicU32::new(1)),
            shutdown_tx: None,
        };
        
        // Start message processing
        manager.start_message_loop().await?;
        
        info!("NUI Manager initialized");
        Ok(manager)
    }

    /// Register a resource's NUI files
    pub async fn register_resource_ui(&self, resource: &str, root_path: PathBuf) -> Result<()> {
        self.resource_ui.register(resource, root_path).await
    }

    /// Create a new NUI browser for a resource
    pub async fn create_browser(&self, resource: &str, path: &str, transparent: bool) -> Result<String> {
        let browser_id = format!("browser_{}", self.next_browser_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
        
        let url = self.resource_ui.resolve_url(resource, path).await?;
        
        let browser = self.cef_bridge.create_browser(
            &browser_id,
            &url,
            transparent,
            self.config.transparency,
        ).await?;
        
        let instance = BrowserInstance {
            id: browser_id.clone(),
            resource: resource.to_string(),
            url,
            browser,
            transparent,
            focused: false,
            visible: true,
            created_at: std::time::Instant::now(),
        };
        
        self.browsers.write().await.insert(browser_id.clone(), instance);
        
        // Setup message handlers for this browser
        self.setup_browser_handlers(&browser_id).await?;
        
        info!("Created NUI browser {} for resource {} at {}", browser_id, resource, path);
        Ok(browser_id)
    }

    /// Send message to JavaScript
    pub async fn send_message(&self, browser_id: &str, message: NuiMessage) -> Result<()> {
        if let Some(browser) = self.browsers.read().await.get(browser_id) {
            browser.browser.send_message(message).await
        } else {
            Err(anyhow::anyhow!("Browser not found: {}", browser_id))
        }
    }

    /// Send message to all browsers
    pub async fn broadcast_message(&self, message: NuiMessage) -> Result<()> {
        let browsers = self.browsers.read().await;
        for browser in browsers.values() {
            let _ = browser.browser.send_message(message.clone()).await;
        }
        Ok(())
    }

    /// Execute JavaScript in browser
    pub async fn execute_js(&self, browser_id: &str, script: &str) -> Result<Option<Value>> {
        if let Some(browser) = self.browsers.read().await.get(browser_id) {
            browser.browser.execute_js(script).await
        } else {
            Err(anyhow::anyhow!("Browser not found: {}", browser_id))
        }
    }

    /// Set NUI focus (keyboard/mouse capture)
    pub async fn set_focus(&self, browser_id: &str, focus: bool, cursor: bool) -> Result<()> {
        self.focus.set_focus(browser_id, focus, cursor).await?;
        
        // Notify JS
        self.send_message(browser_id, NuiMessage::SetFocus { focus, cursor }).await?;
        
        // Notify game
        self.native_integration.set_nui_focus(focus, cursor).await?;
        
        Ok(())
    }

    /// Show/hide cursor
    pub async fn set_cursor_visible(&self, visible: bool) -> Result<()> {
        self.cursor.set_visible(visible).await?;
        self.broadcast_message(NuiMessage::SetCursor { visible }).await?;
        Ok(())
    }

    /// Close a browser
    pub async fn close_browser(&self, browser_id: &str) -> Result<()> {
        if let Some(browser) = self.browsers.write().await.remove(browser_id) {
            browser.browser.close().await?;
            self.focus.release_focus(browser_id).await?;
            info!("Closed NUI browser {}", browser_id);
        }
        Ok(())
    }

    /// Close all browsers for a resource
    pub async fn close_resource_browsers(&self, resource: &str) -> Result<()> {
        let ids: Vec<String> = self.browsers.read().await
            .values()
            .filter(|b| b.resource == resource)
            .map(|b| b.id.clone())
            .collect();
        
        for id in ids {
            self.close_browser(&id).await?;
        }
        Ok(())
    }

    /// Register a callback callable from JavaScript
    pub fn register_callback<F>(&self, name: &str, handler: F) 
    where 
        F: Fn(Vec<Value>) -> Result<Value> + Send + Sync + 'static 
    {
        self.callbacks.register(name, handler);
    }

    /// Register an async callback
    pub fn register_async_callback<F, Fut>(&self, name: &str, handler: F) 
    where 
        F: Fn(Vec<Value>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<Value>> + Send + 'static
    {
        self.callbacks.register_async(name, handler);
    }

    /// Emit event to JavaScript
    pub async fn emit_event(&self, name: &str, args: Vec<Value>) -> Result<()> {
        self.events.emit(name, args.clone()).await?;
        self.broadcast_message(NuiMessage::Event { name: name.to_string(), args }).await
    }

    /// Get focus manager
    pub fn focus(&self) -> &Arc<FocusManager> {
        &self.focus
    }

    /// Get cursor manager
    pub fn cursor(&self) -> &Arc<CursorManager> {
        &self.cursor
    }

    /// Get event manager
    pub fn events(&self) -> &Arc<EventManager> {
        &self.events
    }

    /// Update NUI state (reactive data binding)
    pub async fn update_state(&self, key: &str, value: Value) -> Result<()> {
        self.broadcast_message(NuiMessage::UpdateState { key: key.to_string(), value }).await
    }

    /// Initialize NUI system
    pub async fn initialize(&self) -> Result<()> {
        self.cef_bridge.initialize().await?;
        self.native_integration.initialize().await?;
        Ok(())
    }

    /// Update loop (call each frame)
    pub async fn update(&self) -> Result<()> {
        self.cef_bridge.do_message_loop_work().await?;
        self.cursor.update().await?;
        self.focus.update().await?;
        Ok(())
    }

    /// Shutdown NUI
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down NUI Manager...");
        
        // Close all browsers
        let ids: Vec<String> = self.browsers.read().await.keys().cloned().collect();
        for id in ids {
            self.close_browser(&id).await?;
        }
        
        self.cef_bridge.shutdown().await?;
        self.native_integration.shutdown().await?;
        
        info!("NUI Manager shut down");
        Ok(())
    }

    async fn start_message_loop(&self) -> Result<()> {
        let message_bus = self.message_bus.clone();
        let callbacks = self.callbacks.clone();
        let events = self.events.clone();
        let browsers = self.browsers.clone();
        
        tokio::spawn(async move {
            let mut rx = message_bus.subscribe();
            
            while let Some(msg) = rx.recv().await {
                Self::process_message(&browsers, &callbacks, &events, msg).await;
            }
        });
        
        Ok(())
    }

    async fn process_message(
        browsers: &Arc<RwLock<HashMap<String, BrowserInstance>>>,
        callbacks: &Arc<CallbackManager>,
        events: &Arc<EventManager>,
        message: NuiMessage,
    ) {
        match message {
            NuiMessage::NativeCall { hash, args, request_id } => {
                // Forward to native integration
                // Response will be sent via NativeResponse
            }
            NuiMessage::Callback { name, args, request_id } => {
                if let Some(request_id) = request_id {
                    if let Ok(result) = callbacks.call(&name, args).await {
                        // Send response back to browser
                        // Need browser context - for now broadcast
                    }
                } else {
                    let _ = callbacks.call(&name, args).await;
                }
            }
            NuiMessage::EventEmit { name, args } => {
                let _ = events.emit(&name, args).await;
            }
            NuiMessage::SetFocus { focus, cursor } => {
                // Handled by focus manager
            }
            NuiMessage::LoadResourceUi { resource, path } => {
                // Handled by resource UI manager
            }
            _ => {}
        }
    }

    async fn setup_browser_handlers(&self, browser_id: &str) -> Result<()> {
        // Setup message routing for this browser
        let message_bus = self.message_bus.clone();
        
        if let Some(browser) = self.browsers.read().await.get(browser_id) {
            browser.browser.set_message_handler(move |msg| {
                let _ = message_bus.try_send(msg);
            }).await?;
        }
        
        Ok(())
    }

    async fn register_builtin_callbacks(callbacks: &Arc<CallbackManager>) {
        // NUI focus callbacks
        callbacks.register("SET_NUI_FOCUS", |args| {
            // Handled by focus manager
            Ok(Value::Null)
        });
        
        callbacks.register("SET_NUI_FOCUS_KEEP_INPUT", |args| {
            Ok(Value::Null)
        });
        
        // Cursor callbacks
        callbacks.register("SET_CURSOR_LOCATION", |args| {
            if args.len() >= 2 {
                let x = args[0].as_f64().unwrap_or(0.0) as f32;
                let y = args[1].as_f64().unwrap_or(0.0) as f32;
                // Handled by cursor manager
            }
            Ok(Value::Null)
        });
        
        // Resource UI callbacks
        callbacks.register("LOAD_RESOURCE_UI", |args| {
            Ok(Value::Null)
        });
        
        callbacks.register("GET_RESOURCE_UI_URL", |args| {
            if let Some(resource) = args.first().and_then(|v| v.as_str()) {
                // Return URL
            }
            Ok(Value::Null)
        });
    }
}

/// Browser instance
struct BrowserInstance {
    id: String,
    resource: String,
    url: String,
    browser: Arc<dyn BrowserHandle>,
    transparent: bool,
    focused: bool,
    visible: bool,
    created_at: std::time::Instant,
}

/// Browser handle trait for CEF abstraction
#[async_trait::async_trait]
pub trait BrowserHandle: Send + Sync {
    async fn send_message(&self, message: NuiMessage) -> Result<()>;
    async fn execute_js(&self, script: &str) -> Result<Option<Value>>;
    async fn close(&self) -> Result<()>;
    async fn set_message_handler(&self, handler: Box<dyn Fn(NuiMessage) + Send + Sync>) -> Result<()>;
    async fn navigate(&self, url: &str) -> Result<()>;
    async fn reload(&self) -> Result<()>;
    async fn get_url(&self) -> Result<String>;
    async fn get_title(&self) -> Result<String>;
    async fn is_loading(&self) -> Result<bool>;
    async fn can_go_back(&self) -> Result<bool>;
    async fn can_go_forward(&self) -> Result<bool>;
    async fn go_back(&self) -> Result<()>;
    async fn go_forward(&self) -> Result<()>;
}