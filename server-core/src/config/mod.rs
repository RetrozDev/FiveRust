//! Server configuration system

pub mod server;
pub mod database;
pub mod networking;
pub mod resources;
pub mod scripting;
pub mod console;
pub mod metrics;
pub mod shutdown;
pub mod security;
pub mod voice;

use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use figment::{Figment, providers::{Toml, Env, Format}};
use anyhow::Result;

pub use server::*;
pub use database::*;
pub use networking::*;
pub use resources::*;
pub use scripting::*;
pub use console::*;
pub use metrics::*;
pub use shutdown::*;
pub use security::*;
pub use voice::*;

/// Complete server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub server: ServerSettings,
    pub database: DatabaseConfig,
    pub networking: NetworkConfig,
    pub resources: ResourceConfig,
    pub scripting: ScriptingConfig,
    pub console: ConsoleConfig,
    pub metrics: MetricsConfig,
    pub shutdown: ShutdownConfig,
    pub security: SecurityConfig,
    pub voice: VoiceConfig,
}

impl ServerConfig {
    /// Load configuration from file and environment
    pub fn load<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        let figment = Figment::new()
            .merge(Toml::file(path.as_ref()))
            .merge(Env::prefixed("FIVERUST_").global())
            .merge(Env::prefixed("FIVERUST_").split("_"));
        
        Ok(figment.extract()?)
    }

    /// Load with defaults
    pub fn load_or_default<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        if path.as_ref().exists() {
            Self::load(path)
        } else {
            Ok(Self::default())
        }
    }

    /// Save configuration to file
    pub fn save<P: AsRef<std::path::Path>>(&self, path: P) -> Result<()> {
        let toml = toml::to_string_pretty(self)?;
        std::fs::write(path, toml)?;
        Ok(())
    }

    /// Generate default config file
    pub fn generate_default<P: AsRef<std::path::Path>>(path: P) -> Result<()> {
        Self::default().save(path)
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            server: ServerSettings::default(),
            database: DatabaseConfig::default(),
            networking: NetworkConfig::default(),
            resources: ResourceConfig::default(),
            scripting: ScriptingConfig::default(),
            console: ConsoleConfig::default(),
            metrics: MetricsConfig::default(),
            shutdown: ShutdownConfig::default(),
            security: SecurityConfig::default(),
            voice: VoiceConfig::default(),
        }
    }
}

/// Configuration file paths
pub struct ConfigPaths {
    pub main: PathBuf,
    pub resources: PathBuf,
    pub database: PathBuf,
    pub licenses: PathBuf,
}

impl ConfigPaths {
    pub fn new(base: PathBuf) -> Self {
        Self {
            main: base.join("server.toml"),
            resources: base.join("resources"),
            database: base.join("data"),
            licenses: base.join("licenses"),
        }
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        std::fs::create_dir_all(&self.resources)?;
        std::fs::create_dir_all(&self.database)?;
        std::fs::create_dir_all(&self.licenses)?;
        Ok(())
    }
}