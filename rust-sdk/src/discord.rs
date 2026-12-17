//! Discord Rich Presence integration

use std::sync::Arc;
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};

/// Discord Rich Presence configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordConfig {
    pub client_id: String,
    pub enabled: bool,
    pub update_interval: Duration,
    pub large_image_key: Option<String>,
    pub large_image_text: Option<String>,
    pub small_image_key: Option<String>,
    pub small_image_text: Option<String>,
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            enabled: true,
            update_interval: Duration::from_secs(15),
            large_image_key: Some("fiverust_logo".to_string()),
            large_image_text: Some("FiveRust - Rust FiveM Alternative".to_string()),
            small_image_key: None,
            small_image_text: None,
        }
    }
}

/// Activity state for Discord
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiscordActivity {
    pub state: Option<String>,           // "Playing FiveRust"
    pub details: Option<String>,         // "On server: Redline RP"
    pub large_image_key: Option<String>,
    pub large_image_text: Option<String>,
    pub small_image_key: Option<String>,
    pub small_image_text: Option<String>,
    pub party_id: Option<String>,
    pub party_size: Option<(u32, u32)>,  // (current, max)
    pub match_secret: Option<String>,
    pub join_secret: Option<String>,
    pub spectate_secret: Option<String>,
    pub instance: bool,
    pub timestamps: Option<DiscordTimestamps>,
    pub buttons: Vec<DiscordButton>,
    pub assets: Option<DiscordAssets>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordTimestamps {
    pub start: Option<u64>,  // Unix timestamp
    pub end: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordButton {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordAssets {
    pub large_image: Option<String>,
    pub large_text: Option<String>,
    pub small_image: Option<String>,
    pub small_text: Option<String>,
}

/// Discord Rich Presence manager
pub struct DiscordPresence {
    config: DiscordConfig,
    current_activity: Arc<RwLock<Option<DiscordActivity>>>,
    client: Option<Arc<discord_rpc_client::Client>>,
    start_time: Instant,
    update_task: Option<tokio::task::JoinHandle<()>>,
}

impl DiscordPresence {
    pub async fn new(config: DiscordConfig) -> Result<Self> {
        info!("Initializing Discord Rich Presence...");
        
        let client = if config.enabled && !config.client_id.is_empty() {
            // Initialize Discord RPC client
            // This would use discord-rpc or similar crate
            None // Placeholder
        } else {
            None
        };
        
        let presence = Self {
            config,
            current_activity: Arc::new(RwLock::new(None)),
            client,
            start_time: Instant::now(),
            update_task: None,
        };
        
        // Start update loop
        if presence.config.enabled {
            presence.start_update_loop().await;
        }
        
        info!("Discord Rich Presence initialized");
        Ok(presence)
    }

    /// Set current activity
    pub async fn set_activity(&self, activity: DiscordActivity) {
        *self.current_activity.write().await = Some(activity);
    }

    /// Clear current activity
    pub async fn clear_activity(&self) {
        *self.current_activity.write().await = None;
    }

    /// Update server info
    pub async fn set_server(&self, server_name: &str, player_count: u32, max_players: u32) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        
        activity.details = Some(format!("On server: {}", server_name));
        activity.state = Some(format!("{} players online", player_count));
        activity.party_size = Some((player_count, max_players));
        
        if self.config.large_image_key.is_some() {
            activity.large_image_key = self.config.large_image_key.clone();
            activity.large_image_text = self.config.large_image_text.clone();
        }
    }

    /// Update resource info
    pub async fn set_resource(&self, resource_name: &str, description: Option<&str>) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        
        activity.details = Some(format!("Resource: {}", resource_name));
        if let Some(desc) = description {
            activity.state = Some(desc.to_string());
        }
    }

    /// Set playing state
    pub async fn set_playing(&self, state: &str) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        activity.state = Some(state.to_string());
    }

    /// Set idle state
    pub async fn set_idle(&self) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        activity.details = Some("In menus".to_string());
        activity.state = Some("Idle".to_string());
    }

    /// Set loading state
    pub async fn set_loading(&self, resource: &str) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        activity.details = Some("Loading...".to_string());
        activity.state = Some(format!("Loading {}", resource));
    }

    /// Set debugging state
    pub async fn set_debugging(&self, resource: &str) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        activity.details = Some("Debugging".to_string());
        activity.state = Some(format!("{} (dev)", resource));
        activity.buttons = vec![
            DiscordButton {
                label: "GitHub".to_string(),
                url: "https://github.com/RetrozDev/FiveRust".to_string(),
            }
        ];
    }

    /// Add join button
    pub async fn add_join_button(&self, label: &str, url: &str) {
        let mut activity = self.current_activity.write().await.get_or_insert_default();
        activity.buttons.push(DiscordButton {
            label: label.to_string(),
            url: url.to_string(),
        });
    }

    /// Start the update loop
    async fn start_update_loop(&mut self) {
        let interval = self.config.update_interval;
        let current_activity = self.current_activity.clone();
        let client = self.client.clone();
        
        let task = tokio::spawn(async move {
            let mut interval_timer = tokio::time::interval(interval);
            
            loop {
                interval_timer.tick().await;
                
                if let Some(activity) = current_activity.read().await.as_ref() {
                    // Send to Discord
                    if let Some(ref client) = client {
                        // client.set_activity(activity).await;
                        debug!("Updating Discord presence: {:?}", activity.state);
                    }
                }
            }
        });
        
        self.update_task = Some(task);
    }

    /// Shutdown
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down Discord Rich Presence...");
        
        if let Some(task) = &self.update_task {
            task.abort();
        }
        
        self.clear_activity().await;
        
        if let Some(ref client) = self.client {
            // client.close().await;
        }
        
        info!("Discord Rich Presence shut down");
        Ok(())
    }
}

/// Pre-built activity templates
impl DiscordActivity {
    /// Default FiveRust activity
    pub fn fiverust_default() -> Self {
        Self {
            details: Some("FiveRust - Rust FiveM Alternative".to_string()),
            state: Some("In main menu".to_string()),
            large_image_key: Some("fiverust_logo".to_string()),
            large_image_text: Some("FiveRust".to_string()),
            instance: true,
            ..Default::default()
        }
    }

    /// Connected to server
    pub fn connected(server: &str, players: u32, max: u32) -> Self {
        Self {
            details: Some(format!("Connected to {}", server)),
            state: Some(format!("{} / {} players", players, max)),
            large_image_key: Some("fiverust_logo".to_string()),
            large_image_text: Some("FiveRust".to_string()),
            party_size: Some((players, max)),
            instance: true,
            timestamps: Some(DiscordTimestamps {
                start: Some(std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs()),
                end: None,
            }),
            ..Default::default()
        }
    }

    /// Playing on server
    pub fn playing(server: &str, resource: &str) -> Self {
        Self {
            details: Some(format!("Playing on {}", server)),
            state: Some(format!("Resource: {}", resource)),
            large_image_key: Some("fiverust_logo".to_string()),
            large_image_text: Some("FiveRust".to_string()),
            instance: true,
            ..Default::default()
        }
    }

    /// Developing resource
    pub fn developing(resource: &str) -> Self {
        Self {
            details: Some("Developing resource".to_string()),
            state: Some(resource.to_string()),
            large_image_key: Some("fiverust_dev".to_string()),
            large_image_text: Some("FiveRust Development".to_string()),
            small_image_key: Some("rust".to_string()),
            small_image_text: Some("Rust".to_string()),
            instance: true,
            buttons: vec![
                DiscordButton {
                    label: "GitHub".to_string(),
                    url: "https://github.com/RetrozDev/FiveRust".to_string(),
                },
                DiscordButton {
                    label: "Docs".to_string(),
                    url: "https://fiverust.dev/docs".to_string(),
                },
            ],
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_discord_presence() {
        let config = DiscordConfig::default();
        let presence = DiscordPresence::new(config).await.unwrap();
        
        presence.set_playing("Testing").await;
        presence.set_server("Test Server", 10, 32).await;
        
        presence.shutdown().await.unwrap();
    }
}