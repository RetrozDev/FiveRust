//! Memory Scanner - Pattern scanning and memory manipulation

pub mod scanner;
pub mod pattern;
pub mod regions;
pub mod allocation;
pub mod protection;

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, debug};
use tokio::sync::RwLock;

use self::scanner::MemoryScanner;
use self::regions::RegionManager;
use self::allocation::MemoryAllocator;
use self::protection::ProtectionManager;

/// Memory configuration
#[derive(Debug, Clone)]
pub struct MemoryConfig {
    pub scan_modules: Vec<String>,
    pub enable_pattern_cache: bool,
    pub cache_size: usize,
    pub read_chunk_size: usize,
    pub write_verify: bool,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            scan_modules: vec!["GTA5.exe".to_string(), "FiveRust.dll".to_string()],
            enable_pattern_cache: true,
            cache_size: 1024,
            read_chunk_size: 4096,
            write_verify: true,
        }
    }
}

/// Memory Manager
pub struct MemoryManager {
    config: MemoryConfig,
    scanner: Arc<MemoryScanner>,
    regions: Arc<RegionManager>,
    allocator: Arc<MemoryAllocator>,
    protection: Arc<ProtectionManager>,
    initialized: bool,
}

impl MemoryManager {
    pub async fn new(config: MemoryConfig) -> Result<Self> {
        info!("Initializing Memory Manager...");
        
        let scanner = Arc::new(MemoryScanner::new(config.clone()).await?);
        let regions = Arc::new(RegionManager::new().await?);
        let allocator = Arc::new(MemoryAllocator::new().await?);
        let protection = Arc::new(ProtectionManager::new().await?);
        
        let manager = Self {
            config,
            scanner,
            regions,
            allocator,
            protection,
            initialized: false,
        };
        
        Ok(manager)
    }

    /// Initialize memory subsystem
    pub async fn initialize(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }
        
        // Scan initial modules
        for module in &self.config.scan_modules {
            self.scanner.add_module(module).await?;
        }
        
        // Build region map
        self.regions.refresh().await?;
        
        self.initialized = true;
        info!("Memory Manager initialized");
        Ok(())
    }

    /// Get scanner
    pub fn scanner(&self) -> &Arc<MemoryScanner> {
        &self.scanner
    }

    /// Get region manager
    pub fn regions(&self) -> &Arc<RegionManager> {
        &self.regions
    }

    /// Get allocator
    pub fn allocator(&self) -> &Arc<MemoryAllocator> {
        &self.allocator
    }

    /// Get protection manager
    pub fn protection(&self) -> &Arc<ProtectionManager> {
        &self.protection
    }

    /// Read memory
    pub async fn read(&self, address: usize, size: usize) -> Result<Vec<u8>> {
        self.scanner.read(address, size).await
    }

    /// Write memory
    pub async fn write(&self, address: usize, data: &[u8]) -> Result<()> {
        self.scanner.write(address, data).await
    }

    /// Find pattern
    pub async fn find_pattern(&self, module: &str, pattern: &str) -> Result<Option<usize>> {
        self.scanner.find_pattern(module, pattern).await
    }

    /// Find all pattern matches
    pub async fn find_all_patterns(&self, module: &str, pattern: &str) -> Result<Vec<usize>> {
        self.scanner.find_all_patterns(module, pattern).await
    }

    /// Allocate memory
    pub async fn allocate(&self, size: usize, executable: bool) -> Result<usize> {
        self.allocator.allocate(size, executable).await
    }

    /// Free memory
    pub async fn free(&self, address: usize, size: usize) -> Result<()> {
        self.allocator.free(address, size).await
    }

    /// Protect memory
    pub async fn protect(&self, address: usize, size: usize, protection: MemoryProtection) -> Result<()> {
        self.protection.protect(address, size, protection).await
    }
}

/// Memory protection flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryProtection {
    NoAccess,
    ReadOnly,
    ReadWrite,
    ExecuteRead,
    ExecuteReadWrite,
    ExecuteWriteCopy,
}

/// Pattern definition
#[derive(Debug, Clone)]
pub struct Pattern {
    pub bytes: Vec<Option<u8>>,
    pub mask: String,
}

impl Pattern {
    /// Create pattern from IDA-style string
    pub fn from_ida(pattern: &str) -> Result<Self> {
        let mut bytes = Vec::new();
        let mut mask = String::new();
        
        for part in pattern.split_whitespace() {
            if part == "?" || part == "??" {
                bytes.push(None);
                mask.push('?');
            } else if let Ok(byte) = u8::from_str_radix(part, 16) {
                bytes.push(Some(byte));
                mask.push('x');
            } else {
                return Err(anyhow::anyhow!("Invalid pattern byte: {}", part));
            }
        }
        
        Ok(Self { bytes, mask })
    }

    /// Create pattern from raw bytes with mask
    pub fn new(bytes: Vec<u8>, mask: &str) -> Self {
        let bytes = bytes.into_iter().map(Some).collect();
        Self {
            bytes,
            mask: mask.to_string(),
        }
    }

    /// Check if pattern matches at address
    pub fn matches(&self, data: &[u8]) -> bool {
        if data.len() < self.bytes.len() {
            return false;
        }
        
        for (i, (pattern_byte, mask_char)) in self.bytes.iter().zip(self.mask.chars()).enumerate() {
            if mask_char == 'x' {
                if pattern_byte != Some(data[i]) {
                    return false;
                }
            }
        }
        
        true
    }

    /// Get pattern length
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}