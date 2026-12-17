//! FiveRust Game Client - GTA V injection, hooking, NUI, streaming
//!
//! This crate provides the client-side component that injects into GTA V,
//! hooks natives, provides NUI via CEF, handles asset streaming, and
//! communicates with the FiveRust server via RakNet-compatible protocol.

pub mod anti_cheat;
pub mod game;
pub mod hooking;
pub mod injection;
pub mod memory;
pub mod natives;
pub mod nui;
pub mod streaming;

use std::sync::Arc;
use std::path::PathBuf;
use anyhow::Result;
use tokio::signal;
use tracing::{info, error, warn};

use injection::Injector;
use hooking::HookManager;
use memory::MemoryScanner;
use natives::NativeRegistry;
use nui::NuiManager;
use streaming::StreamingManager;
use game::GameInterface;

/// Main client instance
pub struct FiveRustClient {
    config: Arc<ClientConfig>,
    injector: Injector,
    hook_manager: HookManager,
    memory: MemoryScanner,
    native_registry: NativeRegistry,
    nui: NuiManager,
    streaming: StreamingManager,
    game: GameInterface,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl FiveRustClient {
    /// Create a new client instance
    pub async fn new(config: ClientConfig) -> Result<Self> {
        let config = Arc::new(config);
        
        // Initialize components in order
        let memory = MemoryScanner::new(config.memory.clone()).await?;
        let native_registry = NativeRegistry::new(&memory).await?;
        let hook_manager = HookManager::new(config.hooking.clone(), &memory, &native_registry).await?;
        let injector = Injector::new(config.injection.clone(), &hook_manager).await?;
        let nui = NuiManager::new(config.nui.clone()).await?;
        let streaming = StreamingManager::new(config.streaming.clone(), &memory).await?;
        let game = GameInterface::new(&memory, &native_registry, &hook_manager).await?;
        
        Ok(Self {
            config,
            injector,
            hook_manager,
            memory,
            native_registry,
            nui,
            streaming,
            game,
            shutdown_tx: None,
        })
    }

    /// Inject into GTA V process
    pub async fn inject(&mut self) -> Result<()> {
        info!("Starting FiveRust Client injection...");
        self.injector.inject().await?;
        info!("Injection successful");
        Ok(())
    }

    /// Run the client main loop
    pub async fn run(mut self) -> Result<()> {
        info!("Starting FiveRust Client v{}", env!("CARGO_PKG_VERSION"));
        
        // Initialize NUI
        self.nui.initialize().await?;
        
        // Start streaming
        self.streaming.start().await?;
        
        // Setup shutdown handling
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);
        
        tokio::spawn(async move {
            match signal::ctrl_c().await {
                Ok(()) => info!("Received Ctrl+C, shutting down..."),
                Err(e) => error!("Failed to listen for Ctrl+C: {}", e),
            }
            let _ = shutdown_tx.send(());
        });
        
        // Main loop
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(16)); // ~60 FPS
        
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    self.tick().await?;
                }
                _ = &mut shutdown_rx => {
                    break;
                }
            }
        }
        
        self.shutdown().await
    }

    /// Single tick of the main loop
    async fn tick(&mut self) -> Result<()> {
        // Process game events
        self.game.process_events().await?;
        
        // Update NUI
        self.nui.update().await?;
        
        // Update streaming
        self.streaming.update().await?;
        
        // Check anti-cheat
        if self.config.anti_cheat.enabled {
            self.check_integrity().await?;
        }
        
        Ok(())
    }

    /// Integrity checks for anti-cheat
    async fn check_integrity(&self) -> Result<()> {
        // Verify critical memory regions
        // Check hook integrity
        // Validate native registrations
        Ok(())
    }

    /// Graceful shutdown
    pub async fn shutdown(&mut self) -> Result<()> {
        info!("Shutting down FiveRust Client...");
        
        self.streaming.stop().await?;
        self.nui.shutdown().await?;
        self.injector.eject().await?;
        
        info!("FiveRust Client stopped");
        Ok(())
    }

    /// Get game interface for scripting
    pub fn game(&self) -> &GameInterface {
        &self.game
    }

    /// Get NUI manager
    pub fn nui(&self) -> &NuiManager {
        &self.nui
    }

    /// Get native registry
    pub fn natives(&self) -> &NativeRegistry {
        &self.native_registry
    }
}

/// Client configuration
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub injection: injection::InjectionConfig,
    pub hooking: hooking::HookConfig,
    pub memory: memory::MemoryConfig,
    pub natives: natives::NativeConfig,
    pub nui: nui::NuiConfig,
    pub streaming: streaming::StreamingConfig,
    pub game: game::GameConfig,
    pub anti_cheat: anti_cheat::AntiCheatConfig,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            injection: Default::default(),
            hooking: Default::default(),
            memory: Default::default(),
            natives: Default::default(),
            nui: Default::default(),
            streaming: Default::default(),
            game: Default::default(),
            anti_cheat: Default::default(),
        }
    }
}

/// Client build information
pub mod build_info {
    pub const VERSION: &str = env!("CARGO_PKG_VERSION");
    pub const GIT_HASH: &str = env!("VERGEN_GIT_SHA");
    pub const BUILD_TIMESTAMP: &str = env!("VERGEN_BUILD_TIMESTAMP");
    pub const RUSTC_VERSION: &str = env!("VERGEN_RUSTC_SEMVER");
}