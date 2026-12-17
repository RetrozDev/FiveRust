//! Message Bus - Async message passing for NUI communication

use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use anyhow::Result;
use tracing::{debug, trace};
use serde_json::Value;

use crate::nui::NuiMessage;

/// High-performance message bus for NUI
pub struct MessageBus {
    // Broadcast channel for system-wide messages
    broadcast_tx: broadcast::Sender<NuiMessage>,
    // Direct channels for browser-specific messages
    browser_channels: Arc<RwLock<HashMap<String, mpsc::Sender<NuiMessage>>>>,
}

impl MessageBus {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(1024);
        
        Self {
            broadcast_tx,
            browser_channels: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Subscribe to broadcast messages
    pub fn subscribe(&self) -> broadcast::Receiver<NuiMessage> {
        self.broadcast_tx.subscribe()
    }

    /// Register a browser channel
    pub async fn register_browser(&self, browser_id: String, tx: mpsc::Sender<NuiMessage>) {
        self.browser_channels.write().await.insert(browser_id, tx);
    }

    /// Unregister a browser channel
    pub async fn unregister_browser(&self, browser_id: &str) {
        self.browser_channels.write().await.remove(browser_id);
    }

    /// Send to specific browser
    pub async fn send_to_browser(&self, browser_id: &str, message: NuiMessage) -> Result<()> {
        if let Some(tx) = self.browser_channels.read().await.get(browser_id) {
            tx.send(message).await?;
        }
        Ok(())
    }

    /// Broadcast to all browsers
    pub fn broadcast(&self, message: NuiMessage) -> Result<()> {
        self.broadcast_tx.send(message)?;
        Ok(())
    }

    /// Try send to browser (non-blocking)
    pub async fn try_send_to_browser(&self, browser_id: &str, message: NuiMessage) -> Result<()> {
        if let Some(tx) = self.browser_channels.read().await.get(browser_id) {
            tx.try_send(message)?;
        }
        Ok(())
    }

    /// Try broadcast (non-blocking)
    pub fn try_broadcast(&self, message: NuiMessage) -> Result<()> {
        self.broadcast_tx.try_send(message)?;
        Ok(())
    }

    /// Get active browser count
    pub async fn browser_count(&self) -> usize {
        self.browser_channels.read().await.len()
    }
}

use std::collections::HashMap;