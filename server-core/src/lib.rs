//! FiveRust Server Core - The heart of the multiplayer platform
//! 
//! This crate provides the FXServer-compatible game server implementation
//! with resource management, scripting runtime, networking, and administration.

pub mod bootstrap;
pub mod config;
pub mod console;
pub mod event_bus;
pub mod metrics;

use std::sync::Arc;
use std::time::Duration;
use anyhow::Result;
use tokio::signal;
use tracing::{info, error, warn};

use bootstrap::ServerBootstrap;
use config::ServerConfig;
use console::ConsoleServer;
use event_bus::EventBus;
use metrics::MetricsCollector;

/// Main server instance
pub struct FiveRustServer {
    config: Arc<ServerConfig>,
    bootstrap: ServerBootstrap,
    event_bus: Arc<EventBus>,
    console: ConsoleServer,
    metrics: Arc<MetricsCollector>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl FiveRustServer {
    /// Create a new server instance from configuration
    pub async fn new(config: ServerConfig) -> Result<Self> {
        let config = Arc::new(config);
        let event_bus = Arc::new(EventBus::new(config.event_bus_capacity));
        let metrics = Arc::new(MetricsCollector::new(config.metrics.clone()));
        
        let bootstrap = ServerBootstrap::new(config.clone(), event_bus.clone(), metrics.clone()).await?;
        let console = ConsoleServer::new(config.console.clone(), event_bus.clone());
        
        Ok(Self {
            config,
            bootstrap,
            event_bus,
            console,
            metrics,
            shutdown_tx: None,
        })
    }

    /// Run the server until shutdown signal
    pub async fn run(mut self) -> Result<()> {
        info!("Starting FiveRust Server v{}", env!("CARGO_PKG_VERSION"));
        info!("Server ID: {}", self.config.server.id);
        info!("Game: {}", self.config.server.game);
        info!("Max Players: {}", self.config.server.max_players);
        
        // Start subsystems
        self.bootstrap.start().await?;
        self.console.start().await?;
        self.metrics.start().await?;
        
        // Setup shutdown handling
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);
        
        tokio::spawn(async move {
            match signal::ctrl_c().await {
                Ok(()) => info!("Received Ctrl+C, initiating graceful shutdown..."),
                Err(e) => error!("Failed to listen for Ctrl+C: {}", e),
            }
            let _ = shutdown_tx.send(());
        });
        
        // Wait for shutdown signal
        shutdown_rx.await.ok();
        
        self.shutdown().await
    }

    /// Graceful shutdown
    pub async fn shutdown(&mut self) -> Result<()> {
        info!("Shutting down FiveRust Server...");
        
        // Stop accepting new connections
        self.bootstrap.stop_accepting().await?;
        
        // Give resources time to save state
        tokio::time::sleep(Duration::from_secs(self.config.shutdown.grace_period_secs)).await;
        
        // Stop all resources
        self.bootstrap.stop_all_resources().await?;
        
        // Shutdown subsystems
        self.console.stop().await?;
        self.metrics.stop().await?;
        self.bootstrap.shutdown().await?;
        
        info!("FiveRust Server stopped gracefully");
        Ok(())
    }

    /// Get server configuration
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    /// Get event bus for inter-component communication
    pub fn event_bus(&self) -> Arc<EventBus> {
        self.event_bus.clone()
    }

    /// Get metrics collector
    pub fn metrics(&self) -> Arc<MetricsCollector> {
        self.metrics.clone()
    }

    /// Trigger shutdown programmatically
    pub fn request_shutdown(&self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

/// Server build information
pub mod build_info {
    pub const VERSION: &str = env!("CARGO_PKG_VERSION");
    pub const GIT_HASH: &str = env!("VERGEN_GIT_SHA");
    pub const BUILD_TIMESTAMP: &str = env!("VERGEN_BUILD_TIMESTAMP");
    pub const RUSTC_VERSION: &str = env!("VERGEN_RUSTC_SEMVER");
}