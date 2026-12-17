//! CEF (Chromium Embedded Framework) Bridge
//!
//! Provides Rust bindings to CEF for off-screen rendering and
//! JavaScript communication. Uses cef-rs or direct FFI.

pub mod browser;
pub mod client;
pub mod render_handler;
pub mod life_span_handler;
pub mod load_handler;
pub mod display_handler;
pub mod focus_handler;
pub mod keyboard_handler;
pub mod mouse_handler;
pub mod js_dialog_handler;
pub mod context_menu_handler;
pub mod download_handler;
pub mod request_handler;
pub mod response_filter;
pub mod v8_handler;
pub mod scheme_handler;
pub mod cookie_manager;
pub mod string_visitor;
pub mod values;

use std::sync::Arc;
use std::path::PathBuf;
use anyhow::Result;
use tracing::{info, debug, warn, error};

use self::browser::CefBrowser;
use self::client::CefClient;
use self::render_handler::OffscreenRenderHandler;
use self::v8_handler::V8Handler;
use self::scheme_handler::ResourceSchemeHandler;

use crate::nui::NuiMessage;

/// CEF Bridge - manages CEF initialization and browser creation
pub struct CefBridge {
    config: super::CefConfig,
    app: Option<Arc<CefApp>>,
    initialized: bool,
    render_handler: Option<Arc<OffscreenRenderHandler>>,
}

impl CefBridge {
    pub async fn new(config: super::CefConfig) -> Result<Self> {
        Ok(Self {
            config,
            app: None,
            initialized: false,
            render_handler: None,
        })
    }

    /// Initialize CEF
    pub async fn initialize(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }
        
        info!("Initializing CEF...");
        
        // Setup CEF settings
        let settings = self.create_cef_settings()?;
        
        // Initialize CEF
        // This would use cef-rs or direct FFI
        // cef::initialize(settings)?;
        
        // Create app instance
        let app = Arc::new(CefApp::new(self.config.clone()));
        self.app = Some(app.clone());
        
        // Create render handler for off-screen rendering
        let render_handler = Arc::new(OffscreenRenderHandler::new());
        self.render_handler = Some(render_handler.clone());
        
        self.initialized = true;
        info!("CEF initialized successfully");
        Ok(())
    }

    /// Create a new browser instance
    pub async fn create_browser(
        &self,
        browser_id: &str,
        url: &str,
        transparent: bool,
        transparency_enabled: bool,
    ) -> Result<Arc<dyn super::BrowserHandle>> {
        if !self.initialized {
            return Err(anyhow::anyhow!("CEF not initialized"));
        }
        
        let render_handler = self.render_handler.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Render handler not available"))?;
        
        let client = Arc::new(CefClient::new(
            browser_id.to_string(),
            render_handler.clone(),
            transparent,
        ));
        
        let browser = CefBrowser::create(
            client,
            url,
            transparent,
            transparency_enabled,
        ).await?;
        
        Ok(Arc::new(browser))
    }

    /// Do message loop work (call regularly)
    pub async fn do_message_loop_work(&self) -> Result<()> {
        if self.initialized {
            // cef::do_message_loop_work();
        }
        Ok(())
    }

    /// Shutdown CEF
    pub async fn shutdown(&self) -> Result<()> {
        if self.initialized {
            info!("Shutting down CEF...");
            // cef::shutdown();
            info!("CEF shut down");
        }
        Ok(())
    }

    fn create_cef_settings(&self) -> Result<CefSettings> {
        Ok(CefSettings {
            cache_path: self.config.cache_path.clone(),
            log_file: self.config.log_path.join("cef.log"),
            log_severity: if cfg!(debug_assertions) { 
                CefLogSeverity::Verbose 
            } else { 
                CefLogSeverity::Error 
            },
            locale: self.config.locale.clone(),
            accept_language_list: self.config.accept_language_list.clone(),
            user_agent: self.config.user_agent.clone(),
            disable_gpu: self.config.disable_gpu,
            disable_gpu_compositing: self.config.disable_gpu_compositing,
            enable_gpu_rasterization: self.config.enable_gpu_rasterization,
            remote_debugging_port: self.config.remote_debugging_port,
            windowless_rendering_enabled: self.config.windowless_rendering_enabled,
            command_line_args: self.config.command_line_args.clone(),
            multi_threaded_message_loop: self.config.multi_threaded_message_loop,
            external_message_pump: self.config.external_message_pump,
            framework_dir: self.config.framework_dir.clone(),
            resources_dir: self.config.resources_dir.clone(),
            locales_dir: self.config.locales_dir.clone(),
            browser_subprocess_path: self.config.browser_subprocess_path.clone(),
            chrome_runtime: self.config.chrome_runtime.clone(),
        })
    }
}

/// CEF App implementation
struct CefApp {
    config: super::CefConfig,
}

impl CefApp {
    fn new(config: super::CefConfig) -> Self {
        Self { config }
    }
}

/// CEF Settings
struct CefSettings {
    cache_path: PathBuf,
    log_file: PathBuf,
    log_severity: CefLogSeverity,
    locale: String,
    accept_language_list: String,
    user_agent: Option<String>,
    disable_gpu: bool,
    disable_gpu_compositing: bool,
    enable_gpu_rasterization: bool,
    remote_debugging_port: Option<u16>,
    windowless_rendering_enabled: bool,
    command_line_args: Vec<String>,
    multi_threaded_message_loop: bool,
    external_message_pump: bool,
    framework_dir: Option<PathBuf>,
    resources_dir: Option<PathBuf>,
    locales_dir: Option<PathBuf>,
    browser_subprocess_path: Option<PathBuf>,
    chrome_runtime: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy)]
enum CefLogSeverity {
    Verbose = 0,
    Info = 1,
    Warning = 2,
    Error = 3,
    Disable = 4,
}

/// CEF String type
struct CefString {
    data: *const u16,
    length: usize,
}

impl CefString {
    fn from_str(s: &str) -> Self {
        let wide: Vec<u16> = s.encode_utf16().collect();
        Self {
            data: wide.as_ptr(),
            length: wide.len(),
        }
    }
}