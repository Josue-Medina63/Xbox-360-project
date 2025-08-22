//! Emulator core - simplified and functional

use log::info;

use crate::{
    cpu::PowerPCCpu,
    gpu::XenosGpu,
    memory::MemoryManager,
    kernel::KernelRegistry,
    xex::XexFile,
    Result,
};

/// Emulator state - simplified and practical
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmulatorState {
    /// Emulator is being initialized
    Initializing,
    
    /// Emulator is ready to start
    Initialized,
    
    /// Emulator is starting up
    Starting,
    
    /// Emulator is running normally
    Running,
    
    /// Emulator is paused
    Paused,
    
    /// Emulator is stopping
    Stopping,
    
    /// Emulator has stopped
    Stopped,
    
    /// Emulator encountered an error
    Error,
}

impl std::fmt::Display for EmulatorState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmulatorState::Initializing => write!(f, "Initializing"),
            EmulatorState::Initialized => write!(f, "Initialized"),
            EmulatorState::Starting => write!(f, "Starting"),
            EmulatorState::Running => write!(f, "Running"),
            EmulatorState::Paused => write!(f, "Paused"),
            EmulatorState::Stopping => write!(f, "Stopping"),
            EmulatorState::Stopped => write!(f, "Stopped"),
            EmulatorState::Error => write!(f, "Error"),
        }
    }
}

/// Main emulator instance - simplified and focused
pub struct Emulator {
    /// Current emulator state
    state: EmulatorState,
    
    /// CPU subsystem
    cpu: PowerPCCpu,
    
    /// GPU subsystem
    gpu: XenosGpu,
    
    /// Memory management
    memory: MemoryManager,
    
    /// Kernel function registry
    kernel: KernelRegistry,
    
    /// Currently loaded XEX (if any)
    loaded_xex: Option<XexFile>,
    
    /// Execution state
    running: bool,
    
    /// Performance counters
    instruction_count: u64,
    frame_count: u64,
}

impl Emulator {
    /// Create a new emulator instance
    pub fn new() -> Result<Self> {
        info!("🔧 Initializing Aurora360 emulator...");
        
        // Initialize memory manager
        let memory = MemoryManager::new();
        
        // Initialize CPU
        let cpu = PowerPCCpu::new();
        
        // Initialize GPU
        let gpu = XenosGpu::new();
        
        // Initialize kernel registry
        let kernel = KernelRegistry::new()?;
        
        let mut emulator = Self {
            state: EmulatorState::Initializing,
            cpu,
            gpu,
            memory,
            kernel,
            loaded_xex: None,
            running: false,
            instruction_count: 0,
            frame_count: 0,
        };
        
        // Complete initialization
        emulator.complete_initialization()?;
        
        info!("✅ Aurora360 emulator initialized successfully");
        Ok(emulator)
    }
    
    /// Complete the initialization process
    fn complete_initialization(&mut self) -> Result<()> {
        // Perform any additional initialization steps
        self.state = EmulatorState::Initialized;
        Ok(())
    }
    
    /// Start the emulator
    pub fn start(&mut self) -> Result<()> {
        info!("🚀 Starting Aurora360 emulator...");
        
        if self.state != EmulatorState::Initialized {
            return Err(anyhow::anyhow!("Emulator must be in Initialized state to start"));
        }
        
        self.state = EmulatorState::Starting;
        
        // Start all subsystems
        self.start_subsystems()?;
        
        self.state = EmulatorState::Running;
        self.running = true;
        
        info!("✅ Aurora360 emulator is now running");
        Ok(())
    }
    
    /// Stop the emulator
    pub fn stop(&mut self) -> Result<()> {
        info!("🛑 Stopping Aurora360 emulator...");
        
        if self.state != EmulatorState::Running {
            return Err(anyhow::anyhow!("Emulator must be running to stop"));
        }
        
        self.state = EmulatorState::Stopping;
        
        // Stop all subsystems
        self.stop_subsystems()?;
        
        self.state = EmulatorState::Stopped;
        self.running = false;
        
        info!("✅ Aurora360 emulator stopped");
        Ok(())
    }
    
    /// Pause the emulator
    pub fn pause(&mut self) -> Result<()> {
        if self.state != EmulatorState::Running {
            return Err(anyhow::anyhow!("Emulator must be running to pause"));
        }
        
        self.state = EmulatorState::Paused;
        info!("⏸️  Aurora360 emulator paused");
        Ok(())
    }
    
    /// Resume the emulator
    pub fn resume(&mut self) -> Result<()> {
        if self.state != EmulatorState::Paused {
            return Err(anyhow::anyhow!("Emulator must be paused to resume"));
        }
        
        self.state = EmulatorState::Running;
        info!("▶️  Aurora360 emulator resumed");
        Ok(())
    }
    
    /// Execute one frame/cycle
    pub fn step(&mut self) -> Result<()> {
        println!("🔍 Emulator step called, state={:?}", self.state);
        if self.state != EmulatorState::Running && self.state != EmulatorState::Paused {
            println!("❌ Emulator state check failed: {:?}", self.state);
            return Err(anyhow::anyhow!("Emulator must be running or paused to step"));
        }
        
        println!("✅ Emulator state check passed, calling CPU step");
        // Execute CPU instruction
        self.cpu.step(&mut self.memory, &mut self.kernel)?;
        println!("✅ CPU step completed");
        self.instruction_count += 1;
        
        // Update GPU
        self.gpu.update()?;
        
        // Update frame counter
        self.frame_count += 1;
        
        Ok(())
    }
    
    /// Load a XEX file and prepare it for execution
    pub fn load_xex(&mut self, xex_path: &str) -> Result<()> {
        info!("📁 Loading XEX file: {}", xex_path);
        
        // Load the XEX file
        let xex = crate::xex::XexFile::load(xex_path)?;
        
        // Load sections into memory
        for section in &xex.sections {
            if section.permissions.execute {
                info!("📋 Loading executable section '{}' at 0x{:08X} ({} bytes)", 
                      section.name, section.virtual_address, section.size);
                
                // Write section data to memory
                self.memory.write_bytes(section.virtual_address, &section.data)?;
                
                // Mark memory as executable
                self.memory.set_permissions(section.virtual_address, section.size, 
                    crate::memory::MemoryPermissions::read_execute())?;
            } else if section.permissions.read {
                info!("📋 Loading data section '{}' at 0x{:08X} ({} bytes)", 
                      section.name, section.virtual_address, section.size);
                
                // Write section data to memory
                self.memory.write_bytes(section.virtual_address, &section.data)?;
                
                // Mark memory as readable
                let perms = if section.permissions.write {
                    crate::memory::MemoryPermissions::read_write()
                } else {
                    crate::memory::MemoryPermissions::read_only()
                };
                self.memory.set_permissions(section.virtual_address, section.size, perms)?;
            }
        }
        
        // Set up CPU state for execution
        self.cpu.state.pc = xex.entry_point as u64;
        self.cpu.state.lr = 0; // Will be set by function calls
        self.cpu.state.ctr = 0;
        
        info!("📊 XEX stack_size: 0x{:08X} ({})", xex.stack_size, xex.stack_size);
        info!("📊 XEX heap_size: 0x{:08X} ({})", xex.heap_size, xex.heap_size);
        
        // Set up stack
        let stack_base = 0x80000000 + xex.stack_size;
        self.cpu.state.gpr[1] = stack_base as u64; // r1 is stack pointer
        
        // Set up heap
        let heap_base = stack_base + xex.heap_size;
        self.cpu.state.gpr[13] = heap_base as u64; // r13 is small data pointer
        
        info!("✅ XEX loaded successfully");
        info!("🎯 Entry point: 0x{:08X}", xex.entry_point);
        info!("📊 Stack: 0x{:08X} ({} bytes)", stack_base, xex.stack_size);
        info!("📊 Heap: 0x{:08X} ({} bytes)", heap_base, xex.heap_size);
        
        // Store XEX info
        self.loaded_xex = Some(xex);
        
        Ok(())
    }
    
    /// Load a simple test program for testing
    pub fn load_test_program(&mut self) -> Result<()> {
        info!("🧪 Loading test program...");
        
        // Use the test program generator
        let test_program = crate::test_program::TestProgramGenerator::generate_test_program();
        
        // Load program at 0x80000000
        let program_address = 0x80000000;
        for (i, instruction) in test_program.iter().enumerate() {
            let address = program_address + (i * 4) as u32;
            self.memory.write32(address, *instruction)?;
        }
        
        // Set up CPU state
        self.cpu.state.pc = program_address as u64;
        self.cpu.state.gpr[1] = 0x8FFFF000; // Stack pointer
        self.cpu.state.gpr[3] = 0; // Initialize r3
        self.cpu.state.gpr[4] = 0; // Initialize r4
        self.cpu.state.gpr[5] = 0; // Initialize r5
        
        // Mark memory as executable
        self.memory.set_permissions(program_address, test_program.len() as u32 * 4, 
            crate::memory::MemoryPermissions::read_execute())?;
        
        info!("✅ Test program loaded at 0x{:08X}", program_address);
        info!("📋 Program size: {} instructions", test_program.len());
        
        // Print disassembly for debugging
        crate::test_program::TestProgramGenerator::print_disassembly();
        
        Ok(())
    }
    
    /// Get current emulator state
    pub fn state(&self) -> EmulatorState {
        self.state
    }
    
    /// Get CPU state for debugging
    pub fn get_cpu_state(&self) -> &PowerPCCpu {
        &self.cpu
    }
    
    /// Get memory manager for debugging
    pub fn get_memory(&self) -> &MemoryManager {
        &self.memory
    }
    
    /// Get mutable memory manager for debugging
    pub fn get_memory_mut(&mut self) -> &mut MemoryManager {
        &mut self.memory
    }
    
    /// Get performance statistics
    pub fn get_stats(&self) -> String {
        format!(
            "Instructions: {}, Frames: {}, State: {:?}", 
            self.instruction_count, 
            self.frame_count, 
            self.state
        )
    }
    
    /// Start all subsystems
    fn start_subsystems(&mut self) -> Result<()> {
        info!("Starting emulator subsystems...");
        
        // Start CPU
        self.cpu.start();
        
        // Start GPU
        self.gpu.start();
        
        info!("✅ All subsystems started");
        Ok(())
    }
    
    /// Stop all subsystems
    fn stop_subsystems(&mut self) -> Result<()> {
        info!("Stopping emulator subsystems...");
        
        // Stop CPU
        self.cpu.stop();
        
        // Stop GPU
        self.gpu.stop();
        
        info!("✅ All subsystems stopped");
        Ok(())
    }
}

impl Drop for Emulator {
    fn drop(&mut self) {
        if self.state == EmulatorState::Running {
            let _ = self.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emulator_creation() {
        let emulator = Emulator::new();
        assert!(emulator.is_ok());
    }
    
    #[test]
    fn test_emulator_states() {
        let mut emulator = Emulator::new().unwrap();
        assert_eq!(emulator.state(), EmulatorState::Initialized);
        
        // Test state transitions
        emulator.state = EmulatorState::Running;
        assert_eq!(emulator.state(), EmulatorState::Running);
    }
} 