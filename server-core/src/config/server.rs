//! Server settings configuration

use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerSettings {
    pub id: String,
    pub name: String,
    pub game: GameType,
    pub max_players: u32,
    pub bind_address: IpAddr,
    pub port: u16,
    pub onesync: OneSyncMode,
    pub tags: Vec<String>,
    pub gametype: String,
    pub gamename: String,
    pub language: String,
    pub region: String,
    pub owner: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub banner_connecting: Option<String>,
    pub banner_detail: Option<String>,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "FiveRust Server".to_string(),
            game: GameType::Gta5,
            max_players: 32,
            bind_address: "0.0.0.0".parse().unwrap(),
            port: 30120,
            onesync: OneSyncMode::On,
            tags: vec!["fiverust".to_string(), "rust".to_string()],
            gametype: "freeroam".to_string(),
            gamename: "Grand Theft Auto V".to_string(),
            language: "fr".to_string(),
            region: "EU".to_string(),
            owner: None,
            url: None,
            description: Some("A FiveM-compatible server written in Rust".to_string()),
            banner_connecting: None,
            banner_detail: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GameType {
    Gta5,
    Rdr2,
}

impl Default for GameType {
    fn default() -> Self {
        GameType::Gta5
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OneSyncMode {
    Off,
    On,
    Legacy,
}

impl Default for OneSyncMode {
    fn default() -> Self {
        OneSyncMode::On
    }
}

impl ServerSettings {
    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.bind_address, self.port)
    }

    pub fn endpoint(&self) -> String {
        format!("{}:{}", self.bind_address, self.port)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerPaths {
    pub root: PathBuf,
    pub resources: PathBuf,
    pub data: PathBuf,
    pub logs: PathBuf,
    pub cache: PathBuf,
    pub temp: PathBuf,
}

impl ServerPaths {
    pub fn new(root: PathBuf) -> Self {
        Self {
            resources: root.join("resources"),
            data: root.join("data"),
            logs: root.join("logs"),
            cache: root.join("cache"),
            temp: root.join("temp"),
            root,
        }
    }

    pub fn ensure_dirs(&self) -> anyhow::Result<()> {
        std::fs::create_dir_all(&self.resources)?;
        std::fs::create_dir_all(&self.data)?;
        std::fs::create_dir_all(&self.logs)?;
        std::fs::create_dir_all(&self.cache)?;
        std::fs::create_dir_all(&self.temp)?;
        Ok(())
    }
}