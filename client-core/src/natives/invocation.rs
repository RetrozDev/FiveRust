//! Native Invocation - Call native functions in GTA V

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, trace};
use tokio::sync::RwLock;

use crate::natives::{NativeRegistry, NativeValue, NativeType, Marshaler};

/// Native Invoker - executes native calls
pub struct NativeInvoker {
    registry: Arc<NativeRegistry>,
    marshaler: Arc<Marshaler>,
    // Native call table (address -> function)
    call_table: Arc<RwLock<HashMap<u64, NativeFunction>>>,
    // Invocation stats
    stats: Arc<RwLock<InvocationStats>>,
}

impl NativeInvoker {
    pub fn new(registry: Arc<NativeRegistry>, marshaler: Arc<Marshaler>) -> Self {
        Self {
            registry,
            marshaler,
            call_table: Arc::new(RwLock::new(HashMap::new())),
            stats: Arc::new(RwLock::new(InvocationStats::default())),
        }
    }

    /// Invoke a native by hash
    pub async fn invoke(&self, hash: u64, args: &[NativeValue]) -> Result<NativeValue> {
        trace!("Invoking native 0x{:X} with {} args", hash, args.len());
        
        // Update stats
        self.stats.write().await.total_calls += 1;
        
        // Get signature for validation
        let signature = self.registry.get_signature(hash).await;
        
        if let Some(sig) = &signature {
            // Validate argument count
            if args.len() != sig.params.len() {
                return Err(anyhow::anyhow!(
                    "Argument count mismatch for native 0x{:X}: expected {}, got {}",
                    hash, sig.params.len(), args.len()
                ));
            }
            
            // Validate argument types
            for (i, (arg, param)) in args.iter().zip(sig.params.iter()).enumerate() {
                if !self.types_compatible(&arg.get_type(), &param.native_type) {
                    return Err(anyhow::anyhow!(
                        "Argument type mismatch at index {}: expected {:?}, got {:?}",
                        i, param.native_type, arg.get_type()
                    ));
                }
            }
        }
        
        // Check if we have a registered handler (custom native)
        if let Some(handler) = self.registry.get_handler(hash).await {
            return handler(args);
        }
        
        // Get native function address
        let func = self.get_native_function(hash).await?;
        
        // Marshal arguments
        let marshaled = self.marshaler.marshal_args(args).await?;
        
        // Call native function
        let result = unsafe {
            func.call(&marshaled)
        };
        
        // Unmarshal result
        let return_type = signature.as_ref().map(|s| s.return_type).unwrap_or(NativeType::Any);
        let unmarshaled = self.marshaler.unmarshal_result(result, return_type).await?;
        
        // Update stats
        let mut stats = self.stats.write().await;
        stats.successful_calls += 1;
        stats.last_call_hash = Some(hash);
        stats.last_call_time = Some(std::time::Instant::now());
        
        Ok(unmarshaled)
    }

    /// Register a native function address
    pub async fn register_function(&self, hash: u64, address: usize) {
        let func = NativeFunction { address };
        self.call_table.write().await.insert(hash, func);
        debug!("Registered native function 0x{:X} at 0x{:X}", hash, address);
    }

    /// Get native function from table or resolve
    async fn get_native_function(&self, hash: u64) -> Result<NativeFunction> {
        // Check table first
        if let Some(func) = self.call_table.read().await.get(&hash) {
            return Ok(*func);
        }
        
        // Resolve via game memory (would use memory scanner)
        // For now, return a stub
        Err(anyhow::anyhow!("Native function not registered: 0x{:X}", hash))
    }

    /// Check type compatibility
    fn types_compatible(&self, actual: &NativeType, expected: &NativeType) -> bool {
        match (actual, expected) {
            (a, b) if a == b => true,
            // Allow some implicit conversions
            (NativeType::Int, NativeType::UInt) | (NativeType::UInt, NativeType::Int) => true,
            (NativeType::Float, NativeType::Double) | (NativeType::Double, NativeType::Float) => true,
            (NativeType::Int, NativeType::Float) | (NativeType::Float, NativeType::Int) => true,
            (NativeType::Entity, NativeType::Ped) | (NativeType::Ped, NativeType::Entity) => true,
            (NativeType::Entity, NativeType::Vehicle) | (NativeType::Vehicle, NativeType::Entity) => true,
            (NativeType::Entity, NativeType::Object) | (NativeType::Object, NativeType::Entity) => true,
            (NativeType::Player, NativeType::Entity) => true,
            (NativeType::Any, _) | (_, NativeType::Any) => true,
            _ => false,
        }
    }

    /// Get invocation statistics
    pub async fn get_stats(&self) -> InvocationStats {
        self.stats.read().await.clone()
    }

    /// Reset statistics
    pub async fn reset_stats(&self) {
        *self.stats.write().await = InvocationStats::default();
    }
}

/// Native function pointer
#[derive(Debug, Clone, Copy)]
pub struct NativeFunction {
    pub address: usize,
}

impl NativeFunction {
    /// Call the native function (unsafe)
    pub unsafe fn call(&self, args: &[u64]) -> u64 {
        // This would use assembly or a JIT to call the native
        // For now, return 0
        0
    }
}

/// Invocation statistics
#[derive(Debug, Clone, Default)]
pub struct InvocationStats {
    pub total_calls: u64,
    pub successful_calls: u64,
    pub failed_calls: u64,
    pub last_call_hash: Option<u64>,
    pub last_call_time: Option<std::time::Instant>,
}

use std::collections::HashMap;