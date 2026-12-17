//! Callback Manager - Register and invoke callbacks from JavaScript

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{debug, warn};
use serde_json::Value;
use tokio::sync::RwLock;

/// Callback handler type
type SyncCallback = Arc<dyn Fn(Vec<Value>) -> Result<Value> + Send + Sync>;
type AsyncCallback = Arc<dyn Fn(Vec<Value>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value>> + Send>> + Send + Sync>;

/// Callback entry
enum CallbackEntry {
    Sync(SyncCallback),
    Async(AsyncCallback),
}

/// Callback Manager
pub struct CallbackManager {
    callbacks: Arc<RwLock<HashMap<String, CallbackEntry>>>,
    // For async callbacks with request/response
    pending: Arc<RwLock<HashMap<String, tokio::sync::oneshot::Sender<Result<Value>>>>>,
}

impl CallbackManager {
    pub fn new() -> Self {
        Self {
            callbacks: Arc::new(RwLock::new(HashMap::new())),
            pending: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a synchronous callback
    pub fn register<F>(&self, name: &str, handler: F)
    where
        F: Fn(Vec<Value>) -> Result<Value> + Send + Sync + 'static
    {
        let entry = CallbackEntry::Sync(Arc::new(handler));
        self.callbacks.write().blocking_write().insert(name.to_string(), entry);
        debug!("Registered sync callback: {}", name);
    }

    /// Register an asynchronous callback
    pub fn register_async<F, Fut>(&self, name: &str, handler: F)
    where
        F: Fn(Vec<Value>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<Value>> + Send + 'static
    {
        let entry = CallbackEntry::Async(Arc::new(move |args| {
            Box::pin(handler(args))
        }));
        self.callbacks.write().blocking_write().insert(name.to_string(), entry);
        debug!("Registered async callback: {}", name);
    }

    /// Unregister a callback
    pub fn unregister(&self, name: &str) {
        self.callbacks.write().blocking_write().remove(name);
        debug!("Unregistered callback: {}", name);
    }

    /// Call a callback by name
    pub async fn call(&self, name: &str, args: Vec<Value>) -> Result<Value> {
        let callbacks = self.callbacks.read().await;
        
        if let Some(entry) = callbacks.get(name) {
            match entry {
                CallbackEntry::Sync(handler) => {
                    handler(args)
                }
                CallbackEntry::Async(handler) => {
                    handler(args).await
                }
            }
        } else {
            warn!("Callback not found: {}", name);
            Err(anyhow::anyhow!("Callback not found: {}", name))
        }
    }

    /// Call a callback with request/response pattern
    pub async fn call_with_response(&self, name: &str, args: Vec<Value>, request_id: String) -> Result<Value> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        
        self.pending.write().await.insert(request_id.clone(), tx);
        
        // Call the callback
        let result = self.call(name, args).await;
        
        // Wait for response (with timeout)
        match tokio::time::timeout(std::time::Duration::from_secs(30), rx).await {
            Ok(Ok(response)) => response,
            Ok(Err(_)) => Err(anyhow::anyhow!("Callback channel closed")),
            Err(_) => Err(anyhow::anyhow!("Callback timeout")),
        }
    }

    /// Resolve a pending response
    pub async fn resolve_response(&self, request_id: &str, result: Result<Value>) {
        if let Some(tx) = self.pending.write().await.remove(request_id) {
            let _ = tx.send(result);
        }
    }

    /// Check if callback exists
    pub async fn has_callback(&self, name: &str) -> bool {
        self.callbacks.read().await.contains_key(name)
    }

    /// List all registered callbacks
    pub async fn list_callbacks(&self) -> Vec<String> {
        self.callbacks.read().await.keys().cloned().collect()
    }
}

impl Default for CallbackManager {
    fn default() -> Self {
        Self::new()
    }
}