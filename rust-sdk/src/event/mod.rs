//! Event system - Event bus and handlers

use std::sync::Arc;
use std::collections::HashMap;
use std::any::TypeId;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::{RwLock, mpsc};
use serde::{Deserialize, Serialize};
use async_trait::async_trait;

/// Event trait
pub trait Event: Send + Sync + 'static {
    fn name() -> &'static str where Self: Sized {
        std::any::type_name::<Self>()
    }
}

/// Event data wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventData {
    pub name: String,
    pub data: serde_json::Value,
    pub source: EventSource,
    pub timestamp: u64,
    pub cancelled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EventSource {
    Server,
    Client(u32),  // Player server ID
    Resource(String),
    Network,
    Internal,
    Console,
    Rcon(String),
}

/// Event handler trait
#[async_trait]
pub trait EventHandler<E: Event>: Send + Sync {
    async fn handle(&self, event: &E, data: &EventData) -> Result<EventResult>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResult {
    Continue,
    StopPropagation,
    Cancel,
}

/// Event registration for macro-generated handlers
pub struct EventRegistration {
    name: String,
    net: bool,
    priority: i32,
    handler: Box<dyn Fn(EventData) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync>,
}

impl EventRegistration {
    pub fn new(
        name: String,
        net: bool,
        priority: i32,
        handler: impl Fn(EventData) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync + 'static,
    ) -> Self {
        Self { name, net, priority, handler: Box::new(handler) }
    }
    
    pub fn name(&self) -> &str { &self.name }
    pub fn net(&self) -> bool { self.net }
    pub fn priority(&self) -> i32 { self.priority }
    
    pub async fn execute(&self, data: EventData) -> Result<()> {
        (self.handler)(data).await
    }
}

/// Event bus
pub struct EventBus {
    handlers: Arc<RwLock<HashMap<String, Vec<Arc<dyn ErasedHandler>>>>>,
    registrations: Arc<RwLock<Vec<EventRegistration>>>,
    sender: mpsc::UnboundedSender<EventData>,
    receiver: Arc<RwLock<Option<mpsc::UnboundedReceiver<EventData>>>>,
}

struct ErasedHandler {
    handler: Arc<dyn Fn(&EventData) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<EventResult>> + Send>> + Send + Sync>,
    priority: i32,
}

impl EventBus {
    pub async fn new() -> Result<Self> {
        let (sender, receiver) = mpsc::unbounded_channel();
        
        Ok(Self {
            handlers: Arc::new(RwLock::new(HashMap::new())),
            registrations: Arc::new(RwLock::new(Vec::new())),
            sender,
            receiver: Arc::new(RwLock::new(Some(receiver))),
        })
    }
    
    pub fn sender(&self) -> mpsc::UnboundedSender<EventData> {
        self.sender.clone()
    }
    
    pub async fn register<E: Event, H: EventHandler<E> + 'static>(&self, handler: H) -> Result<()> {
        let name = E::name().to_string();
        let handler = Arc::new(handler);
        
        let erased = Arc::new(move |data: &EventData| {
            let handler = handler.clone();
            let data = data.clone();
            Box::pin(async move {
                // Deserialize event
                let event: E = serde_json::from_value(data.data.clone())?;
                handler.handle(&event, &data).await
            })
        });
        
        self.handlers.write().await
            .entry(name)
            .or_default()
            .push(ErasedHandler { handler: erased, priority: 0 });
        
        info!("Registered event handler for: {}", E::name());
        Ok(())
    }
    
    pub async fn register_macro(&self, reg: EventRegistration) -> Result<()> {
        self.registrations.write().await.push(reg);
        Ok(())
    }
    
    pub async fn emit(&self, name: &str, data: serde_json::Value, source: EventSource) -> Result<()> {
        let event_data = EventData {
            name: name.to_string(),
            data,
            source,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            cancelled: false,
        };
        
        self.sender.send(event_data.clone())?;
        
        // Call registrations
        let registrations = self.registrations.read().await;
        for reg in registrations.iter() {
            if reg.name() == name || (reg.net() && name.starts_with("net:")) {
                reg.execute(event_data.clone()).await?;
            }
        }
        
        // Call typed handlers
        let handlers = self.handlers.read().await;
        if let Some(handlers_list) = handlers.get(name) {
            let mut sorted = handlers_list.clone();
            sorted.sort_by_key(|h| -h.priority);
            
            for handler in sorted {
                let result = handler.handler(&event_data).await?;
                match result {
                    EventResult::StopPropagation => break,
                    EventResult::Cancel => {
                        // Event cancelled
                        break;
                    }
                    EventResult::Continue => {}
                }
            }
        }
        
        Ok(())
    }
    
    pub async fn emit_typed<E: Event>(&self, event: &E, source: EventSource) -> Result<()> {
        let data = serde_json::to_value(event)?;
        self.emit(E::name(), data, source).await
    }
    
    pub async fn start_processing(&self) -> Result<()> {
        let mut receiver = self.receiver.write().await.take()
            .ok_or_else(|| anyhow::anyhow!("Already processing"))?;
        
        let handlers = self.handlers.clone();
        let registrations = self.registrations.clone();
        
        tokio::spawn(async move {
            while let Some(event_data) = receiver.recv().await {
                // Process event
                let name = &event_data.name;
                
                // Call registrations
                let regs = registrations.read().await;
                for reg in regs.iter() {
                    if reg.name() == name || (reg.net() && name.starts_with("net:")) {
                        if let Err(e) = reg.execute(event_data.clone()).await {
                            warn!("Event registration error: {}", e);
                        }
                    }
                }
                
                // Call typed handlers
                let handler_map = handlers.read().await;
                if let Some(handlers_list) = handler_map.get(name) {
                    let mut sorted = handlers_list.clone();
                    sorted.sort_by_key(|h| -h.priority);
                    
                    for handler in sorted {
                        if let Err(e) = handler.handler(&event_data).await {
                            warn!("Event handler error: {}", e);
                        }
                    }
                }
            }
        });
        
        Ok(())
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.handlers.write().await.clear();
        self.registrations.write().await.clear();
        info!("EventBus shut down");
        Ok(())
    }
}

/// Built-in events
pub mod builtin {
    use super::*;
    use serde::{Deserialize, Serialize};
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerConnecting {
        pub name: String,
        pub identifiers: Vec<String>,
        pub ip: String,
        pub ping: u32,
    }
    
    impl Event for PlayerConnecting {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerConnected {
        pub server_id: u32,
        pub name: String,
        pub identifiers: Vec<String>,
    }
    
    impl Event for PlayerConnected {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerDropped {
        pub server_id: u32,
        pub reason: String,
    }
    
    impl Event for PlayerDropped {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerSpawned {
        pub server_id: u32,
        pub position: [f32; 3],
        pub model: String,
    }
    
    impl Event for PlayerSpawned {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerDeath {
        pub server_id: u32,
        pub killer: Option<u32>,
        pub weapon: String,
        pub position: [f32; 3],
    }
    
    impl Event for PlayerDeath {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerChat {
        pub server_id: u32,
        pub message: String,
        pub channel: String,
    }
    
    impl Event for PlayerChat {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ResourceStart {
        pub name: String,
        pub path: String,
    }
    
    impl Event for ResourceStart {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ResourceStop {
        pub name: String,
    }
    
    impl Event for ResourceStop {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ResourceError {
        pub name: String,
        pub error: String,
    }
    
    impl Event for ResourceError {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ServerStart;
    
    impl Event for ServerStart {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ServerStop;
    
    impl Event for ServerStop {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Tick {
        pub delta_time: f32,
        pub frame_count: u64,
    }
    
    impl Event for Tick {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct NetEvent {
        pub name: String,
        pub payload: serde_json::Value,
        pub source: u32,
    }
    
    impl Event for NetEvent {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct NuiCallback {
        pub name: String,
        pub data: serde_json::Value,
        pub source: u32,
        pub callback_id: String,
    }
    
    impl Event for NuiCallback {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ConsoleCommand {
        pub command: String,
        pub args: Vec<String>,
    }
    
    impl Event for ConsoleCommand {}
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RconCommand {
        pub command: String,
        pub args: Vec<String>,
        pub source: String,
    }
    
    impl Event for RconCommand {}
}

/// Event macros for common patterns
#[macro_export]
macro_rules! emit_event {
    ($bus:expr, $event:expr) => {
        $bus.emit_typed($event, EventSource::Server).await
    };
    ($bus:expr, $event:expr, $source:expr) => {
        $bus.emit_typed($event, $source).await
    };
}

#[macro_export]
macro_rules! on_event {
    ($bus:expr, $event_type:ty, $handler:expr) => {
        $bus.register::<$event_type, _>($handler).await
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::builtin::*;
    
    #[tokio::test]
    async fn test_event_bus() {
        let bus = EventBus::new().await.unwrap();
        
        let handler = |event: &PlayerConnected, _data: &EventData| {
            info!("Player connected: {}", event.name);
            Ok(EventResult::Continue)
        };
        
        bus.register(handler).await.unwrap();
        
        let event = PlayerConnected {
            server_id: 1,
            name: "TestPlayer".to_string(),
            identifiers: vec!["steam:110000123456789".to_string()],
        };
        
        bus.emit_typed(&event, EventSource::Server).await.unwrap();
    }
}