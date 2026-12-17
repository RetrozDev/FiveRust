//! Trampoline Allocator - Executable memory for hook trampolines

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use anyhow::Result;
use tracing::{debug, info};
use windows::Win32::System::Memory::{
    VirtualAlloc, VirtualFree, VirtualProtect, MEM_COMMIT, MEM_RESERVE, MEM_RELEASE, 
    PAGE_EXECUTE_READWRITE, PAGE_READWRITE,
};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::GetCurrentProcess;

/// Trampoline for hook redirection
pub struct Trampoline {
    address: usize,
    size: usize,
    original_instructions: Vec<u8>,
    jump_back_address: usize,
}

impl Trampoline {
    static ALLOCATOR: TrampolineAllocator = TrampolineAllocator::new();
    
    /// Initialize trampoline allocator
    pub async fn initialize() -> Result<()> {
        Self::ALLOCATOR.init().await
    }

    /// Create trampoline with original instructions
    pub async fn create_with_original(target: usize, original: &[u8]) -> Result<Arc<Self>> {
        // Calculate size needed: original instructions + jump back (14 bytes)
        let size = original.len() + 14;
        
        // Allocate executable memory near target (within 2GB for RIP-relative)
        let address = Self::ALLOCATOR.allocate_near(target, size).await?;
        
        // Copy original instructions
        let mut code = Vec::with_capacity(size);
        code.extend_from_slice(original);
        
        // Add jump back to after original instructions
        let jump_back = target + original.len();
        let mut jmp_back = vec![0xFF, 0x25, 0x00, 0x00, 0x00, 0x00];
        jmp_back.extend_from_slice(&(jump_back as u64).to_le_bytes());
        code.extend_from_slice(&jmp_back);
        
        // Write to allocated memory
        Self::write_executable(address, &code).await?;
        
        let trampoline = Arc::new(Self {
            address,
            size,
            original_instructions: original.to_vec(),
            jump_back_address: jump_back,
        });
        
        debug!("Created trampoline at 0x{:X} for target 0x{:X}", address, target);
        Ok(trampoline)
    }

    /// Allocate detour stub for custom handler
    pub async fn allocate_detour_stub(handler: crate::hooking::HookHandler) -> Result<usize> {
        // Generate stub code that:
        // 1. Saves registers
        // 2. Calls handler
        // 3. Restores registers
        // 4. Jumps to trampoline or original
        
        let stub_code = Self::generate_detour_stub();
        let address = Self::ALLOCATOR.allocate_any(stub_code.len()).await?;
        Self::write_executable(address, &stub_code).await?;
        
        Ok(address)
    }

    /// Generate detour stub assembly
    fn generate_detour_stub() -> Vec<u8> {
        // This is a simplified version
        // Real implementation would generate proper assembly
        vec![
            // Save volatile registers
            0x50, // push rax
            0x51, // push rcx
            0x52, // push rdx
            0x41, 0x50, // push r8
            0x41, 0x51, // push r9
            0x41, 0x52, // push r10
            0x41, 0x53, // push r11
            // Call handler (would need actual address)
            0x48, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // mov rax, handler_addr
            0xFF, 0xD0, // call rax
            // Restore registers
            0x41, 0x5B, // pop r11
            0x41, 0x5A, // pop r10
            0x41, 0x59, // pop r9
            0x41, 0x58, // pop r8
            0x5A, // pop rdx
            0x59, // pop rcx
            0x58, // pop rax
            // Jump to trampoline
            0xFF, 0x25, 0x00, 0x00, 0x00, 0x00, // jmp [rip+0]
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // trampoline address
        ]
    }

    /// Write executable memory
    async fn write_executable(address: usize, data: &[u8]) -> Result<()> {
        let mut old_protect = 0;
        
        unsafe {
            VirtualProtect(
                address as *mut _,
                data.len(),
                PAGE_READWRITE,
                &mut old_protect,
            )?;
        }
        
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), address as *mut u8, data.len());
        }
        
        unsafe {
            VirtualProtect(
                address as *mut _,
                data.len(),
                PAGE_EXECUTE_READWRITE,
                &mut old_protect,
            )?;
        }
        
        Ok(())
    }

    /// Get trampoline address
    pub fn address(&self) -> usize {
        self.address
    }

    /// Get trampoline size
    pub fn size(&self) -> usize {
        self.size
    }

    /// Call original function via trampoline
    pub unsafe fn call_original(&self, args: &[u64]) -> u64 {
        // This would call the trampoline which executes original instructions
        // and jumps back
        type FnType = unsafe extern "system" fn(*const u64) -> u64;
        let func: FnType = std::mem::transmute(self.address);
        func(args.as_ptr())
    }
}

/// Trampoline allocator - manages executable memory pools
struct TrampolineAllocator {
    pools: parking_lot::RwLock<Vec<MemoryPool>>,
    initialized: AtomicUsize,
}

impl TrampolineAllocator {
    const POOL_SIZE: usize = 64 * 1024; // 64KB per pool
    const MAX_DISTANCE: usize = 2 * 1024 * 1024 * 1024; // 2GB for RIP-relative
    
    const fn new() -> Self {
        Self {
            pools: parking_lot::RwLock::new(Vec::new()),
            initialized: AtomicUsize::new(0),
        }
    }

    async fn init(&self) -> Result<()> {
        if self.initialized.swap(1, Ordering::AcqRel) == 0 {
            info!("Initialized trampoline allocator");
        }
        Ok(())
    }

    async fn allocate_near(&self, target: usize, size: usize) -> Result<usize> {
        // Try to find existing pool near target
        {
            let pools = self.pools.read();
            for pool in pools.iter() {
                if pool.can_allocate(size) && Self::is_near(pool.base, target) {
                    if let Some(addr) = pool.allocate(size) {
                        return Ok(addr);
                    }
                }
            }
        }
        
        // Allocate new pool near target
        let pool_addr = Self::allocate_pool_near(target).await?;
        let mut pools = self.pools.write();
        let pool = MemoryPool::new(pool_addr, Self::POOL_SIZE);
        let addr = pool.allocate(size).unwrap();
        pools.push(pool);
        
        Ok(addr)
    }

    async fn allocate_any(&self, size: usize) -> Result<usize> {
        // Try existing pools
        {
            let pools = self.pools.read();
            for pool in pools.iter() {
                if pool.can_allocate(size) {
                    if let Some(addr) = pool.allocate(size) {
                        return Ok(addr);
                    }
                }
            }
        }
        
        // Allocate new pool anywhere
        let pool_addr = Self::allocate_pool_any().await?;
        let mut pools = self.pools.write();
        let pool = MemoryPool::new(pool_addr, Self::POOL_SIZE);
        let addr = pool.allocate(size).unwrap();
        pools.push(pool);
        
        Ok(addr)
    }

    async fn allocate_pool_near(target: usize) -> Result<usize> {
        // Try to allocate near target (within 2GB)
        let min_addr = target.saturating_sub(Self::MAX_DISTANCE);
        let max_addr = target.saturating_add(Self::MAX_DISTANCE);
        
        // This would use VirtualAlloc with preferred address
        // Simplified for now
        Self::allocate_pool_any().await
    }

    async fn allocate_pool_any() -> Result<usize> {
        unsafe {
            let addr = VirtualAlloc(
                None,
                Self::POOL_SIZE,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            );
            
            if addr.is_null() {
                return Err(anyhow::anyhow!("Failed to allocate trampoline pool"));
            }
            
            Ok(addr as usize)
        }
    }

    fn is_near(a: usize, b: usize) -> bool {
        let diff = if a > b { a - b } else { b - a };
        diff < Self::MAX_DISTANCE
    }
}

/// Memory pool for trampoline allocation
struct MemoryPool {
    base: usize,
    size: usize,
    used: AtomicUsize,
}

impl MemoryPool {
    fn new(base: usize, size: usize) -> Self {
        Self {
            base,
            size,
            used: AtomicUsize::new(0),
        }
    }

    fn can_allocate(&self, size: usize) -> bool {
        self.used.load(Ordering::Relaxed) + size <= self.size
    }

    fn allocate(&self, size: usize) -> Option<usize> {
        let current = self.used.fetch_add(size, Ordering::AcqRel);
        if current + size <= self.size {
            Some(self.base + current)
        } else {
            self.used.fetch_sub(size, Ordering::AcqRel);
            None
        }
    }
}