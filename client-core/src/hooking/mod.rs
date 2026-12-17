//! Hooking System - Function hooking and detours for GTA V
//!
//! Provides:
//! - Inline hooking (jmp/call redirection)
//! - VTable hooking
//! - IAT/EAT hooking
//! - VEH-based hooking for anti-debug
//! - Hook management and cleanup

pub mod inline;
pub mod vtable;
pub mod iat;
pub mod veh;
pub mod manager;
pub mod trampoline;
pub mod disasm;

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;

use self::manager::HookManager;
use self::inline::InlineHook;
use self::vtable::VTableHook;
use self::iat::IatHook;
use self::veh::VeHHook;
use self::trampoline::Trampoline;

/// Hook configuration
#[derive(Debug, Clone)]
pub struct HookConfig {
    pub enable_inline: bool,
    pub enable_vtable: bool,
    pub enable_iat: bool,
    pub enable_veh: bool,
    pub max_hooks: usize,
    pub verify_integrity: bool,
    pub log_hooks: bool,
}

impl Default for HookConfig {
    fn default() -> Self {
        Self {
            enable_inline: true,
            enable_vtable: true,
            enable_iat: true,
            enable_veh: true,
            max_hooks: 1024,
            verify_integrity: true,
            log_hooks: cfg!(debug_assertions),
        }
    }
}

/// Hook type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookType {
    Inline,
    VTable,
    IAT,
    VEH,
}

/// Hook entry
#[derive(Debug, Clone)]
pub struct HookEntry {
    pub id: String,
    pub name: String,
    pub hook_type: HookType,
    pub target_address: usize,
    pub detour_address: usize,
    pub original_bytes: Vec<u8>,
    pub trampoline: Option<Arc<Trampoline>>,
    pub enabled: bool,
    pub created_at: std::time::Instant,
}

/// Main Hook Manager
pub struct HookManager {
    config: HookConfig,
    hooks: Arc<RwLock<HashMap<String, HookEntry>>>,
    inline_hooks: Arc<RwLock<HashMap<usize, Arc<InlineHook>>>>,
    vtable_hooks: Arc<RwLock<HashMap<usize, Arc<VTableHook>>>>,
    iat_hooks: Arc<RwLock<HashMap<usize, Arc<IatHook>>>>,
    veh_hooks: Arc<RwLock<HashMap<usize, Arc<VeHHook>>>>,
    initialized: bool,
}

impl HookManager {
    pub async fn new(config: HookConfig, _memory: &Arc<crate::memory::MemoryScanner>, _natives: &Arc<crate::natives::NativeRegistry>) -> Result<Self> {
        info!("Initializing Hook Manager...");
        
        let manager = Self {
            config,
            hooks: Arc::new(RwLock::new(HashMap::new())),
            inline_hooks: Arc::new(RwLock::new(HashMap::new())),
            vtable_hooks: Arc::new(RwLock::new(HashMap::new())),
            iat_hooks: Arc::new(RwLock::new(HashMap::new())),
            veh_hooks: Arc::new(RwLock::new(HashMap::new())),
            initialized: false,
        };
        
        Ok(manager)
    }

    /// Initialize hooking subsystem
    pub async fn initialize(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }
        
        // Initialize trampoline allocator
        Trampoline::initialize().await?;
        
        // Install VEH handler if enabled
        if self.config.enable_veh {
            VeHHook::install_handler().await?;
        }
        
        self.initialized = true;
        info!("Hook Manager initialized");
        Ok(())
    }

    /// Create inline hook
    pub async fn hook_inline(
        &self,
        name: &str,
        target: usize,
        detour: usize,
    ) -> Result<String> {
        if !self.config.enable_inline {
            return Err(anyhow::anyhow!("Inline hooking disabled"));
        }
        
        let hook = InlineHook::new(target, detour).await?;
        let hook_id = format!("inline_{}", uuid::Uuid::new_v4());
        
        let entry = HookEntry {
            id: hook_id.clone(),
            name: name.to_string(),
            hook_type: HookType::Inline,
            target_address: target,
            detour_address: detour,
            original_bytes: hook.original_bytes().to_vec(),
            trampoline: Some(hook.trampoline()),
            enabled: true,
            created_at: std::time::Instant::now(),
        };
        
        self.hooks.write().await.insert(hook_id.clone(), entry);
        self.inline_hooks.write().await.insert(target, hook);
        
        if self.config.log_hooks {
            info!("Created inline hook '{}' at 0x{:X} -> 0x{:X}", name, target, detour);
        }
        
        Ok(hook_id)
    }

    /// Create VTable hook
    pub async fn hook_vtable(
        &self,
        name: &str,
        vtable: usize,
        index: usize,
        detour: usize,
    ) -> Result<String> {
        if !self.config.enable_vtable {
            return Err(anyhow::anyhow!("VTable hooking disabled"));
        }
        
        let hook = VTableHook::new(vtable, index, detour).await?;
        let hook_id = format!("vtable_{}", uuid::Uuid::new_v4());
        
        let entry = HookEntry {
            id: hook_id.clone(),
            name: name.to_string(),
            hook_type: HookType::VTable,
            target_address: vtable + index * 8,
            detour_address: detour,
            original_bytes: vec![],
            trampoline: None,
            enabled: true,
            created_at: std::time::Instant::now(),
        };
        
        self.hooks.write().await.insert(hook_id.clone(), entry);
        self.vtable_hooks.write().await.insert(vtable + index * 8, hook);
        
        if self.config.log_hooks {
            info!("Created VTable hook '{}' at index {} -> 0x{:X}", name, index, detour);
        }
        
        Ok(hook_id)
    }

    /// Create IAT hook
    pub async fn hook_iat(
        &self,
        name: &str,
        module: &str,
        function: &str,
        detour: usize,
    ) -> Result<String> {
        if !self.config.enable_iat {
            return Err(anyhow::anyhow!("IAT hooking disabled"));
        }
        
        let hook = IatHook::new(module, function, detour).await?;
        let hook_id = format!("iat_{}", uuid::Uuid::new_v4());
        
        let entry = HookEntry {
            id: hook_id.clone(),
            name: name.to_string(),
            hook_type: HookType::IAT,
            target_address: hook.target_address(),
            detour_address: detour,
            original_bytes: vec![],
            trampoline: None,
            enabled: true,
            created_at: std::time::Instant::now(),
        };
        
        self.hooks.write().await.insert(hook_id.clone(), entry);
        self.iat_hooks.write().await.insert(hook.target_address(), hook);
        
        if self.config.log_hooks {
            info!("Created IAT hook '{}' for {}!{} -> 0x{:X}", name, module, function, detour);
        }
        
        Ok(hook_id)
    }

    /// Enable/disable a hook
    pub async fn set_hook_enabled(&self, hook_id: &str, enabled: bool) -> Result<()> {
        let mut hooks = self.hooks.write().await;
        
        if let Some(entry) = hooks.get_mut(hook_id) {
            if entry.enabled != enabled {
                match entry.hook_type {
                    HookType::Inline => {
                        if let Some(hook) = self.inline_hooks.read().await.get(&entry.target_address) {
                            if enabled {
                                hook.enable().await?;
                            } else {
                                hook.disable().await?;
                            }
                        }
                    }
                    HookType::VTable => {
                        if let Some(hook) = self.vtable_hooks.read().await.get(&entry.target_address) {
                            if enabled {
                                hook.enable().await?;
                            } else {
                                hook.disable().await?;
                            }
                        }
                    }
                    HookType::IAT => {
                        if let Some(hook) = self.iat_hooks.read().await.get(&entry.target_address) {
                            if enabled {
                                hook.enable().await?;
                            } else {
                                hook.disable().await?;
                            }
                        }
                    }
                    HookType::VEH => {
                        // VEH hooks are global
                    }
                }
                
                entry.enabled = enabled;
                
                if self.config.log_hooks {
                    info!("Hook '{}' {}", entry.name, if enabled { "enabled" } else { "disabled" });
                }
            }
        }
        
        Ok(())
    }

    /// Remove a hook
    pub async fn remove_hook(&self, hook_id: &str) -> Result<()> {
        let mut hooks = self.hooks.write().await;
        
        if let Some(entry) = hooks.remove(hook_id) {
            match entry.hook_type {
                HookType::Inline => {
                    self.inline_hooks.write().await.remove(&entry.target_address);
                }
                HookType::VTable => {
                    self.vtable_hooks.write().await.remove(&entry.target_address);
                }
                HookType::IAT => {
                    self.iat_hooks.write().await.remove(&entry.target_address);
                }
                HookType::VEH => {
                    self.veh_hooks.write().await.remove(&entry.target_address);
                }
            }
            
            if self.config.log_hooks {
                info!("Removed hook '{}'", entry.name);
            }
        }
        
        Ok(())
    }

    /// Remove all hooks
    pub async fn unhook_all(&self) -> Result<()> {
        let hook_ids: Vec<String> = self.hooks.read().await.keys().cloned().collect();
        
        for id in hook_ids {
            self.remove_hook(&id).await?;
        }
        
        info!("All hooks removed");
        Ok(())
    }

    /// Get hook info
    pub async fn get_hook(&self, hook_id: &str) -> Option<HookEntry> {
        self.hooks.read().await.get(hook_id).cloned()
    }

    /// List all hooks
    pub async fn list_hooks(&self) -> Vec<HookEntry> {
        self.hooks.read().await.values().cloned().collect()
    }

    /// Verify hook integrity
    pub async fn verify_integrity(&self) -> Result<Vec<String>> {
        if !self.config.verify_integrity {
            return Ok(Vec::new());
        }
        
        let mut issues = Vec::new();
        let hooks = self.hooks.read().await;
        
        for entry in hooks.values() {
            if entry.enabled {
                match entry.hook_type {
                    HookType::Inline => {
                        if let Some(hook) = self.inline_hooks.read().await.get(&entry.target_address) {
                            if !hook.verify().await? {
                                issues.push(format!("Inline hook '{}' integrity check failed", entry.name));
                            }
                        }
                    }
                    HookType::VTable => {
                        if let Some(hook) = self.vtable_hooks.read().await.get(&entry.target_address) {
                            if !hook.verify().await? {
                                issues.push(format!("VTable hook '{}' integrity check failed", entry.name));
                            }
                        }
                    }
                    HookType::IAT => {
                        if let Some(hook) = self.iat_hooks.read().await.get(&entry.target_address) {
                            if !hook.verify().await? {
                                issues.push(format!("IAT hook '{}' integrity check failed", entry.name));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        
        Ok(issues)
    }

    /// Get hook count
    pub async fn hook_count(&self) -> usize {
        self.hooks.read().await.len()
    }
}

/// Calling convention for hooks
#[derive(Debug, Clone, Copy)]
pub enum CallingConvention {
    Stdcall,
    Cdecl,
    Fastcall,
    Thiscall,
    Vectorcall,
    SystemV,
    Win64,
}

/// Register state for hook handlers
#[derive(Debug, Clone, Default)]
#[repr(C)]
pub struct RegisterState {
    pub rax: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rbx: u64,
    pub rsp: u64,
    pub rbp: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub rflags: u64,
}

impl RegisterState {
    /// Get argument register (Windows x64: RCX, RDX, R8, R9)
    pub fn get_arg(&self, index: usize) -> u64 {
        match index {
            0 => self.rcx,
            1 => self.rdx,
            2 => self.r8,
            3 => self.r9,
            _ => 0, // Stack arguments would need frame walking
        }
    }

    /// Set return value
    pub fn set_return(&mut self, value: u64) {
        self.rax = value;
    }
}

/// Hook handler function type
pub type HookHandler = Arc<dyn Fn(&mut RegisterState) -> HookResult + Send + Sync>;

#[derive(Debug, Clone, Copy)]
pub enum HookResult {
    Continue,      // Call original
    SkipOriginal,  // Don't call original
    ModifyReturn,  // Return value modified in rax
}

use uuid;