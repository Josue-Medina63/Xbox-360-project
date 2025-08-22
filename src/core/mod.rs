//! Core emulator functionality and coordination

use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use log::{info, warn, error, debug};

use crate::{
    cpu::PowerPCCpu,
    gpu::XenosGpu,
    memory::MemoryManager,
    kernel::KernelRegistry,
    audio::AudioSystem,
    input::InputManager,
    aurora::AuroraEmulator,
    emulator::{EmulatorConfig, EmulatorState},
    Result,
};

/// Main emulator coordinator that manages all subsystems
pub struct Emulator {
    /// Current emulator state
    state: EmulatorState,
    
    /// Emulator configuration
    config: EmulatorConfig,
    
    /// CPU subsystem
    cpu: Arc<Mutex<PowerPCCpu>>,
    
    /// GPU subsystem
    gpu: Arc<Mutex<XenosGpu>>,
    
    /// Memory management
    memory: Arc<Mutex<MemoryManager>>,
    
    /// Kernel function registry
    kernel: Arc<Mutex<KernelRegistry>>,
    
    /// Audio system
    audio: Arc<Mutex<AudioSystem>>,
    
    /// Input management
    input: Arc<Mutex<InputManager>>,
    
    /// Aurora-specific emulator
    aurora: Arc<Mutex<AuroraEmulator>>,
    
    /// Communication channels
    cpu_tx: mpsc::Sender<CpuCommand>,
    gpu_tx: mpsc::Sender<GpuCommand>,
    audio_tx: mpsc::Sender<AudioCommand>,
}

/// Commands that can be sent to the CPU
#[derive(Debug, Clone)]
pub enum CpuCommand {
    ExecuteInstruction,
    SetRegister(u32, u32),
    GetRegister(u32),
    Step,
    Continue,
    Pause,
    Reset,
}

/// Commands that can be sent to the GPU
#[derive(Debug, Clone)]
pub enum GpuCommand {
    RenderFrame,
    UpdateTexture(u32, Vec<u8>),
    SetRenderTarget(u32),
    ClearScreen,
}

/// Commands that can be sent to the audio system
#[derive(Debug, Clone)]
pub enum AudioCommand {
    PlaySound(u32),
    StopSound(u32),
    SetVolume(f32),
    SetMute(bool),
}

impl Emulator {
    /// Create a new emulator instance
    pub fn new(config: EmulatorConfig) -> Result<Self> {
        info!("Initializing Aurora360 emulator...");
        
        // Initialize memory manager
        let memory = Arc::new(Mutex::new(MemoryManager::new(&config)?));
        
        // Initialize CPU
        let cpu = Arc::new(Mutex::new(PowerPCCpu::new(&config)?));
        
        // Initialize GPU
        let gpu = Arc::new(Mutex::new(XenosGpu::new(&config)?));
        
        // Initialize kernel registry
        let kernel = Arc::new(Mutex::new(KernelRegistry::new()?));
        
        // Initialize audio system
        let audio = Arc::new(Mutex::new(AudioSystem::new(&config)?));
        
        // Initialize input manager
        let input = Arc::new(Mutex::new(InputManager::new(&config)?));
        
        // Initialize Aurora emulator
        let aurora = Arc::new(Mutex::new(AuroraEmulator::new(
            cpu.clone(),
            memory.clone(),
            kernel.clone(),
        )?));
        
        // Create communication channels
        let (cpu_tx, _cpu_rx) = mpsc::channel(100);
        let (gpu_tx, _gpu_rx) = mpsc::channel(100);
        let (audio_tx, _audio_rx) = mpsc::channel(100);
        
        let emulator = Self {
            state: EmulatorState::Initialized,
            config,
            cpu,
            gpu,
            memory,
            kernel,
            audio,
            input,
            aurora,
            cpu_tx,
            gpu_tx,
            audio_tx,
        };
        
        info!("✅ Aurora360 emulator initialized successfully");
        Ok(emulator)
    }
    
    /// Start the emulator
    pub async fn start(&mut self) -> Result<()> {
        info!("🚀 Starting Aurora360 emulator...");
        
        if self.state != EmulatorState::Initialized {
            return Err(anyhow::anyhow!("Emulator must be in Initialized state to start"));
        }
        
        self.state = EmulatorState::Starting;
        
        // Initialize Aurora dashboard
        {
            let mut aurora = self.aurora.lock().unwrap();
            aurora.initialize()?;
        }
        
        // Start all subsystems
        self.start_subsystems().await?;
        
        self.state = EmulatorState::Running;
        info!("✅ Aurora360 emulator is now running");
        
        Ok(())
    }
    
    /// Stop the emulator
    pub async fn stop(&mut self) -> Result<()> {
        info!("🛑 Stopping Aurora360 emulator...");
        
        if self.state != EmulatorState::Running {
            return Err(anyhow::anyhow!("Emulator must be running to stop"));
        }
        
        self.state = EmulatorState::Stopping;
        
        // Stop all subsystems
        self.stop_subsystems().await?;
        
        self.state = EmulatorState::Stopped;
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
    pub async fn step(&mut self) -> Result<()> {
        if self.state != EmulatorState::Running && self.state != EmulatorState::Paused {
            return Err(anyhow::anyhow!("Emulator must be running or paused to step"));
        }
        
        // Execute CPU instruction
        {
            let mut cpu = self.cpu.lock().unwrap();
            let mut memory = self.memory.lock().unwrap();
            let mut kernel = self.kernel.lock().unwrap();
            
            cpu.execute_instruction(&mut memory, &mut kernel)?;
        }
        
        // Update GPU
        {
            let mut gpu = self.gpu.lock().unwrap();
            gpu.update()?;
        }
        
        // Update audio
        {
            let mut audio = self.audio.lock().unwrap();
            audio.update()?;
        }
        
        // Update Aurora
        {
            let mut aurora = self.aurora.lock().unwrap();
            aurora.update()?;
        }
        
        Ok(())
    }
    
    /// Get current emulator state
    pub fn state(&self) -> EmulatorState {
        self.state
    }
    
    /// Get emulator configuration
    pub fn config(&self) -> &EmulatorConfig {
        &self.config
    }
    
    /// Start all subsystems
    async fn start_subsystems(&self) -> Result<()> {
        info!("Starting emulator subsystems...");
        
        // Start CPU
        {
            let mut cpu = self.cpu.lock().unwrap();
            cpu.start()?;
        }
        
        // Start GPU
        {
            let mut gpu = self.gpu.lock().unwrap();
            gpu.start()?;
        }
        
        // Start audio
        {
            let mut audio = self.audio.lock().unwrap();
            audio.start()?;
        }
        
        // Start input
        {
            let mut input = self.input.lock().unwrap();
            input.start()?;
        }
        
        info!("✅ All subsystems started");
        Ok(())
    }
    
    /// Stop all subsystems
    async fn stop_subsystems(&self) -> Result<()> {
        info!("Stopping emulator subsystems...");
        
        // Stop CPU
        {
            let mut cpu = self.cpu.lock().unwrap();
            cpu.stop()?;
        }
        
        // Stop GPU
        {
            let mut gpu = self.gpu.lock().unwrap();
            gpu.stop()?;
        }
        
        // Stop audio
        {
            let mut audio = self.audio.lock().unwrap();
            audio.stop()?;
        }
        
        // Stop input
        {
            let mut input = self.input.lock().unwrap();
            input.stop()?;
        }
        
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
    use crate::emulator::EmulatorConfig;

    #[tokio::test]
    async fn test_emulator_creation() {
        let config = EmulatorConfig::default();
        let emulator = Emulator::new(config).await;
        assert!(emulator.is_ok());
    }
} 