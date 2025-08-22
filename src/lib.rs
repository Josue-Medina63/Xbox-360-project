//! Aurora360 - Xbox 360 emulator focused on Aurora Dashboard compatibility
//! 
//! This is a practical emulator implementation, not a research project.

pub mod assembler;
pub mod cpu;
pub mod gpu;
pub mod gpu_xenos;
pub mod memory;
pub mod kernel;
pub mod xex;
pub mod emulator;
pub mod utils;
pub mod trace;
pub mod syscall;
pub mod test_program;

// Re-export main types
pub use crate::emulator::Emulator;
pub use crate::cpu::PowerPCCpu;
pub use crate::gpu::XenosGpu;
pub use crate::memory::MemoryManager;
pub use crate::kernel::KernelRegistry;
pub use crate::xex::XexFile;

// Main result type
pub type Result<T> = anyhow::Result<T>;

// Main error type - simplified and practical
#[derive(thiserror::Error, Debug)]
pub enum Aurora360Error {
    #[error("CPU error: {0}")]
    Cpu(#[from] crate::cpu::CpuError),
    
    #[error("GPU error: {0}")]
    Gpu(#[from] crate::gpu::GpuError),
    
    #[error("Memory error: {0}")]
    Memory(#[from] crate::memory::MemoryError),
    
    #[error("Kernel error: {0}")]
    Kernel(#[from] crate::kernel::KernelError),
    
    #[error("XEX error: {0}")]
    Xex(#[from] crate::xex::XexError),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Other error: {0}")]
    Other(String),
}

// Removed conflicting From implementation - anyhow::Error already implements From for all Error types

// Version info
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHORS: &str = env!("CARGO_PKG_AUTHORS");

// Xbox 360 constants - realistic values
pub mod xbox360 {
    /// System memory base address
    pub const SYSTEM_BASE: u32 = 0x8000_0000;
    
    /// System memory size (512MB)
    pub const SYSTEM_SIZE: u32 = 512 * 1024 * 1024;
    
    /// Video memory base
    pub const VIDEO_BASE: u32 = 0xC000_0000;
    
    /// Video memory size (10MB eDRAM)
    pub const VIDEO_SIZE: u32 = 10 * 1024 * 1024;
    
    /// Stack base address
    pub const STACK_BASE: u32 = 0x8FFF_F000;
    
    /// Stack size (16MB)
    pub const STACK_SIZE: u32 = 16 * 1024 * 1024;
    
    /// CPU frequency (3.2 GHz)
    pub const CPU_FREQUENCY: u32 = 3_200_000_000;
    
    /// GPU frequency (500 MHz)
    pub const GPU_FREQUENCY: u32 = 500_000_000;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_info() {
        assert!(!VERSION.is_empty());
        assert!(!AUTHORS.is_empty());
    }
} 