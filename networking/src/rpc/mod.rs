//! RPC (Remote Procedure Call) system

use std::sync::Arc;
use std::collections::HashMap;
use std::time::Duration;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::{RwLock, mpsc, oneshot};
use serde::{Serialize, Deserialize};
use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct RpcConfig {
    pub max_pending: usize,
    pub timeout_ms: u32,
    pub max_args_size: usize,
}

impl Default for RpcConfig {
    fn default() -> Self {
        Self {
            max_pending: 1024,
            timeout_ms: 5000,
            max_args_size: 65536,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcRequest {
    pub id: u64,
    pub method: String,
    pub args: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcResponse {
    pub id: u64,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

type RpcHandler = Arc<dyn Fn(serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send>> + Send + Sync>;

pub struct RpcManager {
    config: RpcConfig,
    handlers: Arc<RwLock<HashMap<String, RpcHandler>>>,
    pending: Arc<RwLock<HashMap<u64, oneshot::Sender<RpcResponse>>>>,
    next_id: Arc<tokio::sync::Mutex<u64>>,
    sender: Option<mpsc::UnboundedSender<(std::net::SocketAddr, RpcRequest)>>,
}

impl RpcManager {
    pub async fn new(config: RpcConfig, _raknet: Arc<crate::raknet::RakNetManager>) -> Result<Self> {
        info!("Initializing RPC Manager");
        Ok(Self {
            config,
            handlers: Arc::new(RwLock::new(HashMap::new())),
            pending: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(tokio::sync::Mutex::new(1)),
            sender: None,
        })
    }

    pub fn set_sender(&mut self, sender: mpsc::UnboundedSender<(std::net::SocketAddr, RpcRequest)>) {
        self.sender = Some(sender);
    }

    pub async fn register<F, Fut>(&self, method: &str, handler: F) -> Result<()>
    where
        F: Fn(serde_json::Value) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<serde_json::Value>> + Send + 'static,
    {
        let handler = Arc::new(move |args| Box::pin(handler(args)) as std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send + 'static>>);
        self.handlers.write().await.insert(method.to_string(), handler);
        debug!("Registered RPC method: {}", method);
        Ok(())
    }

    pub async fn call(&self, addr: std::net::SocketAddr, method: &str, args: serde_json::Value) -> Result<serde_json::Value> {
        let id = {
            let mut next = self.next_id.lock().await;
            let id = *next;
            *next = next.wrapping_add(1);
            id
        };

        let request = RpcRequest { id, method: method.to_string(), args };

        let (tx, rx) = oneshot::channel();
        self.pending.write().await.insert(id, tx);

        if let Some(sender) = &self.sender {
            sender.send((addr, request))?;
        } else {
            return Err(anyhow::anyhow!("RPC sender not set"));
        }

        let timeout = Duration::from_millis(self.config.timeout_ms as u64);
        let response = tokio::time::timeout(timeout, rx).await
            .map_err(|_| anyhow::anyhow!("RPC timeout"))?
            .map_err(|_| anyhow::anyhow!("RPC channel closed"))?;

        if let Some(error) = response.error {
            Err(anyhow::anyhow!("RPC error: {}", error))
        } else {
            Ok(response.result.unwrap_or(serde_json::Value::Null))
        }
    }

    pub async fn handle_request(&self, addr: std::net::SocketAddr, request: RpcRequest) {
        let handlers = self.handlers.read().await;
        if let Some(handler) = handlers.get(&request.method) {
            let result = handler(request.args).await;
            let response = match result {
                Ok(value) => RpcResponse { id: request.id, result: Some(value), error: None },
                Err(e) => RpcResponse { id: request.id, result: None, error: Some(e.to_string()) },
            };
            
            // Send response back (would need network sender)
            debug!("RPC response for {}: {:?}", request.method, response);
        } else {
            warn!("Unknown RPC method: {}", request.method);
        }
    }

    pub async fn handle_response(&self, response: RpcResponse) {
        if let Some(tx) = self.pending.write().await.remove(&response.id) {
            let _ = tx.send(response);
        }
    }

    pub async fn start(&self) -> Result<()> {
        info!("RPC Manager started");
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        info!("RPC Manager stopped");
        Ok(())
    }
}