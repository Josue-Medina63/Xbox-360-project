//! System call shim for guest-host communication

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use log::{info, warn, debug};

/// System call handler function type
pub type SyscallHandler = fn(u64, u64, u64) -> u64;

/// System call registry
pub struct SyscallRegistry {
    /// Registered syscall handlers
    handlers: HashMap<u32, SyscallHandler>,
    
    /// Syscall statistics
    stats: SyscallStats,
}

/// System call statistics
#[derive(Debug, Default)]
pub struct SyscallStats {
    /// Total syscalls executed
    pub total_calls: u64,
    
    /// Syscalls by type
    pub calls_by_type: HashMap<u32, u64>,
    
    /// Failed syscalls
    pub failed_calls: u64,
}

impl SyscallRegistry {
    /// Create a new syscall registry
    pub fn new() -> Self {
        let mut registry = Self {
            handlers: HashMap::new(),
            stats: SyscallStats::default(),
        };
        
        // Install default handlers
        registry.install_defaults();
        
        registry
    }
    
    /// Register a syscall handler
    pub fn register(&mut self, id: u32, handler: SyscallHandler) {
        self.handlers.insert(id, handler);
        info!("🔧 Registered syscall handler for ID 0x{:02X}", id);
    }
    
    /// Dispatch a syscall
    pub fn dispatch(&mut self, id: u32, r3: u64, r4: u64, r5: u64) -> u64 {
        debug!("📞 Syscall 0x{:02X}: r3=0x{:016X}, r4=0x{:016X}, r5=0x{:016X}", id, r3, r4, r5);
        
        // Update statistics
        self.stats.total_calls += 1;
        *self.stats.calls_by_type.entry(id).or_insert(0) += 1;
        
        // Look up handler
        match self.handlers.get(&id) {
            Some(handler) => {
                let result = handler(r3, r4, r5);
                debug!("✅ Syscall 0x{:02X} completed with result 0x{:016X}", id, result);
                result
            }
            None => {
                warn!("❌ Unknown syscall 0x{:02X}", id);
                self.stats.failed_calls += 1;
                0xFFFFFFFFFFFFFFFF // Return -1 for unknown syscalls
            }
        }
    }
    
    /// Install default syscall handlers
    fn install_defaults(&mut self) {
        // SC_PUTS = 1: Print string
        self.register(0x01, syscall_puts);
        
        // SC_EXIT = 2: Exit program
        self.register(0x02, syscall_exit);
        
        // SC_TICKS = 3: Get system ticks
        self.register(0x03, syscall_ticks);
        
        // SC_MALLOC = 4: Allocate memory
        self.register(0x04, syscall_malloc);
        
        // SC_FREE = 5: Free memory
        self.register(0x05, syscall_free);
        
        info!("🔧 Installed {} default syscall handlers", self.handlers.len());
    }
    
    /// Get syscall statistics
    pub fn get_stats(&self) -> &SyscallStats {
        &self.stats
    }
    
    /// Print syscall statistics
    pub fn print_stats(&self) {
        println!("=== Syscall Statistics ===");
        println!("Total calls: {}", self.stats.total_calls);
        println!("Failed calls: {}", self.stats.failed_calls);
        println!("Calls by type:");
        for (id, count) in &self.stats.calls_by_type {
            println!("  0x{:02X}: {}", id, count);
        }
    }
}

// Default syscall handlers

/// Print string syscall (SC_PUTS)
fn syscall_puts(ptr: u64, _len: u64, _unused: u64) -> u64 {
    // For now, just print the pointer value
    // In a real implementation, we'd need to map guest memory to host memory
    info!("📝 Guest wants to print string at 0x{:016X}", ptr);
    
    // Return success
    0
}

/// Exit program syscall (SC_EXIT)
fn syscall_exit(code: u64, _unused1: u64, _unused2: u64) -> u64 {
    info!("🚪 Guest wants to exit with code {}", code);
    
    // In a real implementation, we'd signal the emulator to stop
    // For now, just return the exit code
    code
}

/// Get system ticks syscall (SC_TICKS)
fn syscall_ticks(_unused1: u64, _unused2: u64, _unused3: u64) -> u64 {
    // Get current time in microseconds
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    
    let ticks = now.as_micros() as u64;
    debug!("⏰ Guest requested system ticks: {}", ticks);
    
    ticks
}

/// Allocate memory syscall (SC_MALLOC)
fn syscall_malloc(size: u64, _alignment: u64, _unused: u64) -> u64 {
    info!("💾 Guest wants to allocate {} bytes", size);
    
    // In a real implementation, we'd allocate from guest memory pool
    // For now, return a dummy address
    0x80010000
}

/// Free memory syscall (SC_FREE)
fn syscall_free(ptr: u64, _unused1: u64, _unused2: u64) -> u64 {
    info!("🗑️  Guest wants to free memory at 0x{:016X}", ptr);
    
    // In a real implementation, we'd free from guest memory pool
    // For now, return success
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_syscall_registry_creation() {
        let registry = SyscallRegistry::new();
        assert!(!registry.handlers.is_empty());
    }
    
    #[test]
    fn test_syscall_dispatch() {
        let mut registry = SyscallRegistry::new();
        
        // Test known syscall
        let result = registry.dispatch(0x01, 0x1000, 0, 0);
        assert_eq!(result, 0); // Should return success
        
        // Test unknown syscall
        let result = registry.dispatch(0xFF, 0, 0, 0);
        assert_eq!(result, 0xFFFFFFFFFFFFFFFF); // Should return -1
    }
    
    #[test]
    fn test_syscall_statistics() {
        let mut registry = SyscallRegistry::new();
        
        registry.dispatch(0x01, 0, 0, 0);
        registry.dispatch(0x02, 0, 0, 0);
        registry.dispatch(0xFF, 0, 0, 0); // Unknown
        
        let stats = registry.get_stats();
        assert_eq!(stats.total_calls, 3);
        assert_eq!(stats.failed_calls, 1);
        assert_eq!(stats.calls_by_type.get(&0x01), Some(&1));
        assert_eq!(stats.calls_by_type.get(&0x02), Some(&1));
    }
} 