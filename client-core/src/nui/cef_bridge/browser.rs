//! CEF Browser Implementation

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, trace};
use serde_json::Value;
use tokio::sync::{mpsc, RwLock};

use crate::nui::{NuiMessage, BrowserHandle};

/// CEF Browser wrapper
pub struct CefBrowser {
    id: String,
    client: Arc<crate::nui::cef_bridge::client::CefClient>,
    url: String,
    transparent: bool,
    message_tx: mpsc::Sender<NuiMessage>,
    message_handler: Arc<RwLock<Option<Box<dyn Fn(NuiMessage) + Send + Sync>>>>,
    loading: Arc<RwLock<bool>>,
    can_go_back: Arc<RwLock<bool>>,
    can_go_forward: Arc<RwLock<bool>>,
    title: Arc<RwLock<String>>,
}

impl CefBrowser {
    pub async fn create(
        client: Arc<crate::nui::cef_bridge::client::CefClient>,
        url: &str,
        transparent: bool,
        transparency_enabled: bool,
    ) -> Result<Self> {
        let (message_tx, mut message_rx) = mpsc::channel(256);
        
        let browser = Self {
            id: uuid::Uuid::new_v4().to_string(),
            client,
            url: url.to_string(),
            transparent,
            message_tx,
            message_handler: Arc::new(RwLock::new(None)),
            loading: Arc::new(RwLock::new(true)),
            can_go_back: Arc::new(RwLock::new(false)),
            can_go_forward: Arc::new(RwLock::new(false)),
            title: Arc::new(RwLock::new(String::new())),
        };
        
        // Start message processing
        let handler = browser.message_handler.clone();
        tokio::spawn(async move {
            while let Some(msg) = message_rx.recv().await {
                if let Some(h) = handler.read().await.as_ref() {
                    h(msg);
                }
            }
        });
        
        debug!("Created CEF browser for URL: {}", url);
        Ok(browser)
    }
}

#[async_trait::async_trait]
impl BrowserHandle for CefBrowser {
    async fn send_message(&self, message: NuiMessage) -> Result<()> {
        self.message_tx.send(message).await?;
        Ok(())
    }

    async fn execute_js(&self, script: &str) -> Result<Option<Value>> {
        // Execute JavaScript in browser context
        // This would use CEF's V8 execution
        trace!("Executing JS: {}", script);
        
        // Placeholder - actual implementation uses CEF V8
        Ok(None)
    }

    async fn close(&self) -> Result<()> {
        debug!("Closing CEF browser: {}", self.id);
        // Close browser via CEF
        Ok(())
    }

    async fn set_message_handler(&self, handler: Box<dyn Fn(NuiMessage) + Send + Sync>) -> Result<()> {
        *self.message_handler.write().await = Some(handler);
        Ok(())
    }

    async fn navigate(&self, url: &str) -> Result<()> {
        self.url = url.to_string();
        *self.loading.write().await = true;
        debug!("Navigating to: {}", url);
        // Navigate via CEF
        Ok(())
    }

    async fn reload(&self) -> Result<()> {
        debug!("Reloading browser: {}", self.id);
        // Reload via CEF
        Ok(())
    }

    async fn get_url(&self) -> Result<String> {
        Ok(self.url.clone())
    }

    async fn get_title(&self) -> Result<String> {
        Ok(self.title.read().await.clone())
    }

    async fn is_loading(&self) -> Result<bool> {
        Ok(*self.loading.read().await)
    }

    async fn can_go_back(&self) -> Result<bool> {
        Ok(*self.can_go_back.read().await)
    }

    async fn can_go_forward(&self) -> Result<bool> {
        Ok(*self.can_go_forward.read().await)
    }

    async fn go_back(&self) -> Result<()> {
        debug!("Going back");
        Ok(())
    }

    async fn go_forward(&self) -> Result<()> {
        debug!("Going forward");
        Ok(())
    }
}