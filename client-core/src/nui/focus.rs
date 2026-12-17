//! Focus Manager - NUI focus handling (keyboard/mouse capture)

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, info};
use tokio::sync::RwLock;
use std::collections::HashMap;

/// Focus state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusState {
    /// No NUI has focus
    None,
    /// NUI has focus, keyboard captured
    Keyboard,
    /// NUI has focus, mouse captured
    Mouse,
    /// NUI has focus, both keyboard and mouse captured
    Both,
}

/// Focus Manager
pub struct FocusManager {
    current_focus: Arc<RwLock<Option<String>>>,
    focus_states: Arc<RwLock<HashMap<String, FocusState>>>,
    // Game input state
    game_input_enabled: Arc<RwLock<bool>>,
    // Input suppression
    suppress_game_input: Arc<RwLock<bool>>,
}

impl FocusManager {
    pub fn new() -> Self {
        Self {
            current_focus: Arc::new(RwLock::new(None)),
            focus_states: Arc::new(RwLock::new(HashMap::new())),
            game_input_enabled: Arc::new(RwLock::new(true)),
            suppress_game_input: Arc::new(RwLock::new(false)),
        }
    }

    /// Set focus for a browser
    pub async fn set_focus(&self, browser_id: &str, focus: bool, cursor: bool) -> Result<()> {
        let mut current = self.current_focus.write().await;
        let mut states = self.focus_states.write().await;
        
        if focus {
            // Set new focus
            *current = Some(browser_id.to_string());
            states.insert(browser_id.to_string(), if cursor { FocusState::Both } else { FocusState::Keyboard });
            
            // Disable game input
            *self.game_input_enabled.write().await = false;
            *self.suppress_game_input.write().await = true;
            
            info!("NUI focus gained: {} (cursor: {})", browser_id, cursor);
        } else {
            // Release focus
            if *current == Some(browser_id.to_string()) {
                *current = None;
            }
            states.remove(browser_id);
            
            // Re-enable game input if no other focused NUI
            if states.is_empty() {
                *self.game_input_enabled.write().await = true;
                *self.suppress_game_input.write().await = false;
                info!("NUI focus released, game input restored");
            }
        }
        
        Ok(())
    }

    /// Release focus for a browser
    pub async fn release_focus(&self, browser_id: &str) -> Result<()> {
        self.set_focus(browser_id, false, false).await
    }

    /// Check if a browser has focus
    pub async fn has_focus(&self, browser_id: &str) -> bool {
        *self.current_focus.read().await == Some(browser_id.to_string())
    }

    /// Get currently focused browser
    pub async fn get_focused(&self) -> Option<String> {
        self.current_focus.read().await.clone()
    }

    /// Get focus state for a browser
    pub async fn get_focus_state(&self, browser_id: &str) -> FocusState {
        self.focus_states.read().await.get(browser_id).copied().unwrap_or(FocusState::None)
    }

    /// Check if game input is enabled
    pub async fn is_game_input_enabled(&self) -> bool {
        *self.game_input_enabled.read().await
    }

    /// Check if game input should be suppressed
    pub async fn should_suppress_game_input(&self) -> bool {
        *self.suppress_game_input.read().await
    }

    /// Enable/disable game input (for special cases)
    pub async fn set_game_input_enabled(&self, enabled: bool) {
        *self.game_input_enabled.write().await = enabled;
    }

    /// Get all focused browsers
    pub async fn get_all_focused(&self) -> Vec<(String, FocusState)> {
        self.focus_states.read().await.iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }

    /// Update focus (call each frame)
    pub async fn update(&self) -> Result<()> {
        // Check if focused browser still exists
        let current = self.current_focus.read().await.clone();
        if let Some(browser_id) = current {
            let states = self.focus_states.read().await;
            if !states.contains_key(&browser_id) {
                // Browser was removed, clear focus
                drop(states);
                *self.current_focus.write().await = None;
                *self.game_input_enabled.write().await = true;
                *self.suppress_game_input.write().await = false;
            }
        }
        Ok(())
    }
}

impl Default for FocusManager {
    fn default() -> Self {
        Self::new()
    }
}