//! Offscreen Render Handler - Handles CEF off-screen rendering
//!
//! This is critical for FiveM-style NUI where the browser renders
//! to a texture that gets composited into the game.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use anyhow::Result;
use tracing::{debug, trace};
use parking_lot::RwLock;

/// Offscreen render handler
pub struct OffscreenRenderHandler {
    width: u32,
    height: u32,
    // Texture data (BGRA)
    texture_data: Arc<RwLock<Vec<u8>>>,
    // Dirty rects for partial updates
    dirty_rects: Arc<RwLock<Vec<Rect>>>,
    // Callbacks
    on_paint: Arc<RwLock<Option<Box<dyn Fn(&[u8], u32, u32, &[Rect]) + Send + Sync>>>>,
    on_cursor_change: Arc<RwLock<Option<Box<dyn Fn(&CursorInfo) + Send + Sync>>>>,
    // State
    is_rendering: AtomicBool,
    transparent: bool,
    popup_rects: Arc<RwLock<Vec<Rect>>>,
}

impl OffscreenRenderHandler {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            texture_data: Arc::new(RwLock::new(Vec::new())),
            dirty_rects: Arc::new(RwLock::new(Vec::new())),
            on_paint: Arc::new(RwLock::new(None)),
            on_cursor_change: Arc::new(RwLock::new(None)),
            is_rendering: AtomicBool::new(false),
            transparent: true,
            popup_rects: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Set paint callback (called when browser renders)
    pub fn set_paint_callback<F>(&self, callback: F)
    where
        F: Fn(&[u8], u32, u32, &[Rect]) + Send + Sync + 'static
    {
        *self.on_paint.write() = Some(Box::new(callback));
    }

    /// Set cursor change callback
    pub fn set_cursor_change_callback<F>(&self, callback: F)
    where
        F: Fn(&CursorInfo) + Send + Sync + 'static
    {
        *self.on_cursor_change.write() = Some(Box::new(callback));
    }

    /// Set view size
    pub fn set_size(&self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        
        let size = (width * height * 4) as usize;
        let mut data = self.texture_data.write();
        data.resize(size, 0);
        
        debug!("Render handler size set: {}x{}", width, height);
    }

    /// Get current texture data
    pub fn get_texture_data(&self) -> Vec<u8> {
        self.texture_data.read().clone()
    }

    /// Get texture dimensions
    pub fn get_size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Called by CEF when browser needs to render
    pub fn on_paint_internal(&self, buffer: &[u8], width: u32, height: u32, dirty_rects: &[Rect]) {
        if self.is_rendering.load(Ordering::Acquire) {
            return;
        }
        self.is_rendering.store(true, Ordering::Release);
        
        // Update texture data
        {
            let mut data = self.texture_data.write();
            if data.len() != buffer.len() {
                data.resize(buffer.len(), 0);
            }
            data.copy_from_slice(buffer);
        }
        
        // Update dirty rects
        *self.dirty_rects.write() = dirty_rects.to_vec();
        
        // Call callback
        if let Some(cb) = self.on_paint.read().as_ref() {
            cb(buffer, width, height, dirty_rects);
        }
        
        self.is_rendering.store(false, Ordering::Release);
    }

    /// Called by CEF for popup rendering
    pub fn on_popup_paint_internal(&self, buffer: &[u8], width: u32, height: u32, dirty_rects: &[Rect]) {
        *self.popup_rects.write() = dirty_rects.to_vec();
        // Handle popup rendering (tooltips, dropdowns, etc.)
    }

    /// Called by CEF when cursor changes
    pub fn on_cursor_change_internal(&self, cursor_info: &CursorInfo) {
        if let Some(cb) = self.on_cursor_change.read().as_ref() {
            cb(cursor_info);
        }
    }

    /// Get dirty rects since last frame
    pub fn take_dirty_rects(&self) -> Vec<Rect> {
        std::mem::take(&mut *self.dirty_rects.write())
    }

    /// Get popup rects
    pub fn get_popup_rects(&self) -> Vec<Rect> {
        self.popup_rects.read().clone()
    }

    /// Check if rendering
    pub fn is_rendering(&self) -> bool {
        self.is_rendering.load(Ordering::Acquire)
    }

    /// Set transparency
    pub fn set_transparent(&mut self, transparent: bool) {
        self.transparent = transparent;
    }
}

impl Default for OffscreenRenderHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Rectangle for dirty regions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self { x, y, width, height }
    }

    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.width &&
        self.x + self.width > other.x &&
        self.y < other.y + other.height &&
        self.y + self.height > other.y
    }
}

/// Cursor information
#[derive(Debug, Clone)]
pub struct CursorInfo {
    pub cursor_type: CursorType,
    pub hotspot_x: i32,
    pub hotspot_y: i32,
    pub image_data: Option<Vec<u8>>,
    pub image_width: u32,
    pub image_height: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum CursorType {
    Pointer = 0,
    Cross = 1,
    Hand = 2,
    IBeam = 3,
    Wait = 4,
    Help = 5,
    EastResize = 6,
    NorthResize = 7,
    NorthEastResize = 8,
    NorthWestResize = 9,
    SouthResize = 10,
    SouthEastResize = 11,
    SouthWestResize = 12,
    WestResize = 13,
    NorthSouthResize = 14,
    EastWestResize = 15,
    NorthEastSouthWestResize = 16,
    NorthWestSouthEastResize = 17,
    ColumnResize = 18,
    RowResize = 19,
    MiddlePanning = 20,
    EastPanning = 21,
    NorthPanning = 22,
    NorthEastPanning = 23,
    NorthWestPanning = 24,
    SouthPanning = 25,
    SouthEastPanning = 26,
    SouthWestPanning = 27,
    WestPanning = 28,
    Move = 29,
    VerticalText = 30,
    Cell = 31,
    ContextMenu = 32,
    Alias = 33,
    Progress = 34,
    NoDrop = 35,
    Copy = 36,
    None = 37,
    NotAllowed = 38,
    ZoomIn = 39,
    ZoomOut = 40,
    Grab = 41,
    Grabbing = 42,
    Custom = 43,
}