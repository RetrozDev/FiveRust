//! Cursor Manager - Mouse cursor handling for NUI

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, trace};
use tokio::sync::RwLock;
use windows::Win32::UI::WindowsAndMessaging::{SetCursor, LoadCursorW, IDC_ARROW, IDC_IBEAM, IDC_HAND, IDC_CROSS, IDC_WAIT, IDC_HELP, IDC_NO, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, IDC_UPARROW};
use windows::Win32::Foundation::HWND;

/// Cursor types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorType {
    Default,
    Text,
    Pointer,
    Crosshair,
    Wait,
    Help,
    NotAllowed,
    Move,
    NESWResize,
    NSResize,
    NWSEResize,
    EWResize,
    UpArrow,
    None,
}

/// Cursor Manager
pub struct CursorManager {
    visible: Arc<RwLock<bool>>,
    current_type: Arc<RwLock<CursorType>>,
    position: Arc<RwLock<(f32, f32)>>,
    game_window: Option<HWND>,
    override_cursor: Arc<RwLock<Option<CursorType>>>,
}

impl CursorManager {
    pub fn new() -> Self {
        Self {
            visible: Arc::new(RwLock::new(true)),
            current_type: Arc::new(RwLock::new(CursorType::Default)),
            position: Arc::new(RwLock::new((0.0, 0.0))),
            game_window: None,
            override_cursor: Arc::new(RwLock::new(None)),
        }
    }

    /// Set game window handle
    pub fn set_game_window(&mut self, hwnd: HWND) {
        self.game_window = Some(hwnd);
    }

    /// Set cursor visibility
    pub async fn set_visible(&self, visible: bool) -> Result<()> {
        *self.visible.write().await = visible;
        self.update_system_cursor().await?;
        debug!("Cursor visibility: {}", visible);
        Ok(())
    }

    /// Check if cursor is visible
    pub async fn is_visible(&self) -> bool {
        *self.visible.read().await
    }

    /// Set cursor type
    pub async fn set_cursor_type(&self, cursor_type: CursorType) -> Result<()> {
        *self.current_type.write().await = cursor_type;
        self.update_system_cursor().await?;
        debug!("Cursor type: {:?}", cursor_type);
        Ok(())
    }

    /// Get current cursor type
    pub async fn get_cursor_type(&self) -> CursorType {
        *self.current_type.read().await
    }

    /// Set cursor position (in screen coordinates)
    pub async fn set_position(&self, x: f32, y: f32) -> Result<()> {
        *self.position.write().await = (x, y);
        // Note: Actually setting OS cursor position requires different APIs
        Ok(())
    }

    /// Get cursor position
    pub async fn get_position(&self) -> (f32, f32) {
        *self.position.read().await
    }

    /// Override cursor temporarily (for dragging, etc.)
    pub async fn override_cursor(&self, cursor_type: Option<CursorType>) -> Result<()> {
        *self.override_cursor.write().await = cursor_type;
        self.update_system_cursor().await
    }

    /// Update system cursor based on state
    async fn update_system_cursor(&self) -> Result<()> {
        let visible = *self.visible.read().await;
        let override_cursor = *self.override_cursor.read().await;
        let current_type = *self.current_type.read().await;
        
        if !visible {
            // Hide cursor
            unsafe {
                SetCursor(std::ptr::null_mut());
            }
            return Ok(());
        }
        
        let cursor_type = override_cursor.unwrap_or(current_type);
        let cursor_handle = Self::cursor_type_to_handle(cursor_type);
        
        unsafe {
            SetCursor(cursor_handle);
        }
        
        Ok(())
    }

    fn cursor_type_to_handle(cursor_type: CursorType) -> *mut std::ffi::c_void {
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::PCWSTR;
        
        let cursor_id = match cursor_type {
            CursorType::Default => IDC_ARROW,
            CursorType::Text => IDC_IBEAM,
            CursorType::Pointer => IDC_HAND,
            CursorType::Crosshair => IDC_CROSS,
            CursorType::Wait => IDC_WAIT,
            CursorType::Help => IDC_HELP,
            CursorType::NotAllowed => IDC_NO,
            CursorType::Move => IDC_SIZEALL,
            CursorType::NESWResize => IDC_SIZENESW,
            CursorType::NSResize => IDC_SIZENS,
            CursorType::NWSEResize => IDC_SIZENWSE,
            CursorType::EWResize => IDC_SIZEWE,
            CursorType::UpArrow => IDC_UPARROW,
            CursorType::None => return std::ptr::null_mut(),
        };
        
        unsafe {
            LoadCursorW(None, PCWSTR(cursor_id.0 as *const u16)).0 as _
        }
    }

    /// Update cursor (call each frame)
    pub async fn update(&self) -> Result<()> {
        // Update cursor state if needed
        self.update_system_cursor().await
    }

    /// Lock cursor to game window (for gameplay)
    pub async fn lock_to_window(&self) -> Result<()> {
        if let Some(hwnd) = self.game_window {
            use windows::Win32::UI::WindowsAndMessaging::{ClipCursor, GetClientRect, ClientToScreen};
            use windows::Win32::Foundation::RECT;
            
            unsafe {
                let mut rect = RECT::default();
                GetClientRect(hwnd, &mut rect)?;
                
                let mut top_left = windows::Win32::Foundation::POINT { x: rect.left, y: rect.top };
                let mut bottom_right = windows::Win32::Foundation::POINT { x: rect.right, y: rect.bottom };
                
                ClientToScreen(hwnd, &mut top_left)?;
                ClientToScreen(hwnd, &mut bottom_right)?;
                
                let clip_rect = RECT {
                    left: top_left.x,
                    top: top_left.y,
                    right: bottom_right.x,
                    bottom: bottom_right.y,
                };
                
                ClipCursor(&clip_rect)?;
            }
        }
        Ok(())
    }

    /// Unlock cursor
    pub async fn unlock(&self) -> Result<()> {
        use windows::Win32::UI::WindowsAndMessaging::ClipCursor;
        unsafe {
            ClipCursor(std::ptr::null())?;
        }
        Ok(())
    }
}

impl Default for CursorManager {
    fn default() -> Self {
        Self::new()
    }
}