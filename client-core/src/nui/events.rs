//! Event Manager - Event system for NUI communication

use std::sync::Arc;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use anyhow::Result;
use tracing::{debug, trace};
use serde_json::Value;
use tokio::sync::{broadcast, RwLock};

/// Event listener
type EventListener = Arc<dyn Fn(Vec<Value>) + Send + Sync>;

/// Event Manager
pub struct EventManager {
    listeners: Arc<RwLock<HashMap<String, Vec<EventListener>>>>,
    // For one-time listeners
    once_listeners: Arc<RwLock<HashMap<String, Vec<EventListener>>>>,
    // Broadcast channel for cross-component events
    broadcast_tx: broadcast::Sender<(String, Vec<Value>)>,
    event_counter: AtomicU64,
}

impl EventManager {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(1024);
        
        Self {
            listeners: Arc::new(RwLock::new(HashMap::new())),
            once_listeners: Arc::new(RwLock::new(HashMap::new())),
            broadcast_tx,
            event_counter: AtomicU64::new(0),
        }
    }

    /// Subscribe to an event
    pub fn on<F>(&self, name: &str, handler: F)
    where
        F: Fn(Vec<Value>) + Send + Sync + 'static
    {
        let listener = Arc::new(handler);
        self.listeners.write().blocking_write()
            .entry(name.to_string())
            .or_default()
            .push(listener);
        debug!("Registered event listener: {}", name);
    }

    /// Subscribe to an event once
    pub fn once<F>(&self, name: &str, handler: F)
    where
        F: Fn(Vec<Value>) + Send + Sync + 'static
    {
        let listener = Arc::new(handler);
        self.once_listeners.write().blocking_write()
            .entry(name.to_string())
            .or_default()
            .push(listener);
        debug!("Registered once event listener: {}", name);
    }

    /// Unsubscribe from an event
    pub fn off(&self, name: &str) {
        self.listeners.write().blocking_write().remove(name);
        self.once_listeners.write().blocking_write().remove(name);
        debug!("Unregistered event listeners: {}", name);
    }

    /// Emit an event
    pub async fn emit(&self, name: &str, args: Vec<Value>) -> Result<usize> {
        let event_id = self.event_counter.fetch_add(1, Ordering::Relaxed);
        trace!("Emitting event {} (id: {})", name, event_id);
        
        let mut count = 0;
        
        // Call regular listeners
        if let Some(listeners) = self.listeners.read().await.get(name) {
            for listener in listeners {
                listener(args.clone());
                count += 1;
            }
        }
        
        // Call and remove once listeners
        if let Some(listeners) = self.once_listeners.write().await.remove(name) {
            for listener in listeners {
                listener(args.clone());
                count += 1;
            }
        }
        
        // Broadcast to other components
        let _ = self.broadcast_tx.send((name.to_string(), args));
        
        Ok(count)
    }

    /// Emit an event asynchronously (non-blocking)
    pub fn emit_async(&self, name: &str, args: Vec<Value>) {
        let _ = self.broadcast_tx.send((name.to_string(), args));
    }

    /// Subscribe to broadcast events
    pub fn subscribe(&self) -> broadcast::Receiver<(String, Vec<Value>)> {
        self.broadcast_tx.subscribe()
    }

    /// Get listener count for an event
    pub async fn listener_count(&self, name: &str) -> usize {
        let regular = self.listeners.read().await.get(name).map(|v| v.len()).unwrap_or(0);
        let once = self.once_listeners.read().await.get(name).map(|v| v.len()).unwrap_or(0);
        regular + once
    }

    /// List all events with listeners
    pub async fn list_events(&self) -> Vec<String> {
        let mut events: Vec<String> = self.listeners.read().await.keys().cloned().collect();
        events.extend(self.once_listeners.read().await.keys().cloned());
        events.sort();
        events.dedup();
        events
    }
}

impl Default for EventManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Built-in NUI events
pub mod builtin_events {
    // Focus events
    pub const NUI_FOCUS_CHANGED: &str = "nui:focus_changed";
    pub const NUI_FOCUS_GAINED: &str = "nui:focus_gained";
    pub const NUI_FOCUS_LOST: &str = "nui:focus_lost";
    
    // Cursor events
    pub const NUI_CURSOR_CHANGED: &str = "nui:cursor_changed";
    pub const NUI_CURSOR_SHOW: &str = "nui:cursor_show";
    pub const NUI_CURSOR_HIDE: &str = "nui:cursor_hide";
    pub const NUI_CURSOR_MOVE: &str = "nui:cursor_move";
    
    // Browser events
    pub const NUI_BROWSER_CREATED: &str = "nui:browser_created";
    pub const NUI_BROWSER_DESTROYED: &str = "nui:browser_destroyed";
    pub const NUI_BROWSER_NAVIGATE: &str = "nui:browser_navigate";
    pub const NUI_BROWSER_LOAD_START: &str = "nui:browser_load_start";
    pub const NUI_BROWSER_LOAD_END: &str = "nui:browser_load_end";
    pub const NUI_BROWSER_LOAD_ERROR: &str = "nui:browser_load_error";
    pub const NUI_BROWSER_CONSOLE_MESSAGE: &str = "nui:browser_console";
    
    // Resource UI events
    pub const NUI_RESOURCE_UI_LOADED: &str = "nui:resource_ui_loaded";
    pub const NUI_RESOURCE_UI_UNLOADED: &str = "nui:resource_ui_unloaded";
    
    // Game events
    pub const NUI_GAME_EVENT: &str = "nui:game_event";
    
    // State events
    pub const NUI_STATE_CHANGED: &str = "nui:state_changed";
    
    // Message events
    pub const NUI_MESSAGE_RECEIVED: &str = "nui:message_received";
    pub const NUI_MESSAGE_SENT: &str = "nui:message_sent";
}