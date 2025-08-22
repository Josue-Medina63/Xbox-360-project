//! Audio system for Xbox 360 emulation
//! 
//! This module provides audio playback capabilities for Aurora Dashboard and games.

use log::{info, warn, error, debug};
use thiserror::Error;

use crate::Result;

/// Audio error types
#[derive(Error, Debug)]
pub enum AudioError {
    #[error("Audio initialization failed: {0}")]
    InitializationFailed(String),
    
    #[error("Audio device error: {0}")]
    DeviceError(String),
    
    #[error("Audio format error: {0}")]
    FormatError(String),
    
    #[error("Audio buffer error: {0}")]
    BufferError(String),
    
    #[error("Audio playback error: {0}")]
    PlaybackError(String),
}

/// Audio format
#[derive(Debug, Clone)]
pub struct AudioFormat {
    /// Sample rate in Hz
    pub sample_rate: u32,
    
    /// Number of channels
    pub channels: u8,
    
    /// Bits per sample
    pub bits_per_sample: u8,
    
    /// Sample format
    pub sample_format: SampleFormat,
}

/// Sample format
#[derive(Debug, Clone)]
pub enum SampleFormat {
    /// Signed 16-bit integer
    S16,
    
    /// Signed 24-bit integer
    S24,
    
    /// Signed 32-bit integer
    S32,
    
    /// 32-bit float
    F32,
}

/// Audio buffer
#[derive(Debug, Clone)]
pub struct AudioBuffer {
    /// Buffer ID
    pub id: u32,
    
    /// Buffer data
    pub data: Vec<u8>,
    
    /// Buffer format
    pub format: AudioFormat,
    
    /// Buffer size in samples
    pub sample_count: u32,
    
    /// Buffer duration in seconds
    pub duration: f32,
}

/// Audio source
#[derive(Debug, Clone)]
pub struct AudioSource {
    /// Source ID
    pub id: u32,
    
    /// Source buffer
    pub buffer_id: u32,
    
    /// Source position
    pub position: [f32; 3],
    
    /// Source velocity
    pub velocity: [f32; 3],
    
    /// Source gain
    pub gain: f32,
    
    /// Source pitch
    pub pitch: f32,
    
    /// Source looping
    pub looping: bool,
    
    /// Source playing
    pub playing: bool,
}

/// Audio listener
#[derive(Debug, Clone)]
pub struct AudioListener {
    /// Listener position
    pub position: [f32; 3],
    
    /// Listener orientation
    pub orientation: [f32; 6], // forward and up vectors
    
    /// Listener velocity
    pub velocity: [f32; 3],
}

/// Audio configuration
#[derive(Debug, Clone)]
pub struct AudioConfig {
    /// Audio sample rate in Hz
    pub sample_rate: u32,
    
    /// Audio buffer size in samples
    pub buffer_size: u32,
    
    /// Number of audio channels
    pub channel_count: u8,
    
    /// Enable audio effects
    pub enable_effects: bool,
    
    /// Master volume (0.0 - 1.0)
    pub master_volume: f32,
    
    /// Enable audio debugging
    pub enable_debugging: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48000, // 48 kHz
            buffer_size: 1024,
            channel_count: 2,   // Stereo
            enable_effects: true,
            master_volume: 1.0,
            enable_debugging: false,
        }
    }
}

/// Audio performance counters
#[derive(Debug, Clone)]
pub struct AudioPerformanceCounters {
    /// Audio buffers created
    pub buffers_created: u64,
    
    /// Audio sources created
    pub sources_created: u64,
    
    /// Audio samples processed
    pub samples_processed: u64,
    
    /// Audio underruns
    pub audio_underruns: u64,
    
    /// Audio overruns
    pub audio_overruns: u64,
}

impl Default for AudioPerformanceCounters {
    fn default() -> Self {
        Self {
            buffers_created: 0,
            sources_created: 0,
            samples_processed: 0,
            audio_underruns: 0,
            audio_overruns: 0,
        }
    }
}

/// Main audio system
pub struct AudioSystem {
    /// Audio configuration
    config: AudioConfig,
    
    /// Audio format
    format: AudioFormat,
    
    /// Audio buffers
    buffers: HashMap<u32, AudioBuffer>,
    
    /// Audio sources
    sources: HashMap<u32, AudioSource>,
    
    /// Audio listener
    listener: AudioListener,
    
    /// Performance counters
    performance_counters: AudioPerformanceCounters,
    
    /// Next available ID
    next_id: u32,
    
    /// Audio device
    device: Option<AudioDevice>,
}

/// Audio device abstraction
#[derive(Debug)]
pub struct AudioDevice {
    /// Device name
    pub name: String,
    
    /// Device format
    pub format: AudioFormat,
    
    /// Device buffer size
    pub buffer_size: u32,
    
    /// Device latency
    pub latency: std::time::Duration,
}

impl AudioSystem {
    /// Create a new audio system
    pub fn new(config: &AudioConfig) -> Result<Self> {
        info!("Initializing audio system...");
        
        let format = AudioFormat {
            sample_rate: config.sample_rate,
            channels: config.channel_count,
            bits_per_sample: 16,
            sample_format: SampleFormat::S16,
        };
        
        let audio_system = Self {
            config: config.clone(),
            format,
            buffers: HashMap::new(),
            sources: HashMap::new(),
            listener: AudioListener {
                position: [0.0, 0.0, 0.0],
                orientation: [0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
                velocity: [0.0, 0.0, 0.0],
            },
            performance_counters: AudioPerformanceCounters::default(),
            next_id: 1,
            device: None,
        };
        
        info!("✅ Audio system initialized successfully");
        Ok(audio_system)
    }
    
    /// Start the audio system
    pub fn start(&mut self) -> Result<()> {
        info!("🚀 Starting audio system...");
        
        // Initialize audio device
        self.initialize_audio_device()?;
        
        info!("✅ Audio system started successfully");
        Ok(())
    }
    
    /// Stop the audio system
    pub fn stop(&mut self) -> Result<()> {
        info!("🛑 Stopping audio system...");
        
        // Stop all audio sources
        for source in self.sources.values_mut() {
            source.playing = false;
        }
        
        // Close audio device
        self.device = None;
        
        info!("✅ Audio system stopped successfully");
        Ok(())
    }
    
    /// Update the audio system
    pub fn update(&mut self) -> Result<()> {
        // Process audio sources
        for source in self.sources.values_mut() {
            if source.playing {
                // Update source state
                // In a full implementation, this would process audio data
                self.performance_counters.samples_processed += 1024; // Dummy value
            }
        }
        
        Ok(())
    }
    
    /// Initialize audio device
    fn initialize_audio_device(&mut self) -> Result<()> {
        // In a full implementation, this would initialize the actual audio device
        // For now, we'll create a dummy device
        
        let device = AudioDevice {
            name: "Dummy Audio Device".to_string(),
            format: self.format.clone(),
            buffer_size: self.config.buffer_size,
            latency: std::time::Duration::from_millis(50),
        };
        
        self.device = Some(device);
        
        info!("🔊 Audio device initialized: {}", self.device.as_ref().unwrap().name);
        
        Ok(())
    }
    
    /// Create audio buffer
    pub fn create_buffer(&mut self, data: &[u8], format: AudioFormat) -> Result<u32> {
        let buffer_id = self.next_id;
        self.next_id += 1;
        
        let sample_count = data.len() as u32 / (format.channels as u32 * format.bits_per_sample as u32 / 8);
        let duration = sample_count as f32 / format.sample_rate as f32;
        
        let buffer = AudioBuffer {
            id: buffer_id,
            data: data.to_vec(),
            format,
            sample_count,
            duration,
        };
        
        self.buffers.insert(buffer_id, buffer);
        self.performance_counters.buffers_created += 1;
        
        info!("🎵 Created audio buffer {}: {} samples, {:.2}s duration", 
            buffer_id, sample_count, duration);
        
        Ok(buffer_id)
    }
    
    /// Create audio source
    pub fn create_source(&mut self, buffer_id: u32) -> Result<u32> {
        // Verify buffer exists
        if !self.buffers.contains_key(&buffer_id) {
            return Err(AudioError::BufferError(format!("Buffer {} not found", buffer_id)).into());
        }
        
        let source_id = self.next_id;
        self.next_id += 1;
        
        let source = AudioSource {
            id: source_id,
            buffer_id,
            position: [0.0, 0.0, 0.0],
            velocity: [0.0, 0.0, 0.0],
            gain: 1.0,
            pitch: 1.0,
            looping: false,
            playing: false,
        };
        
        self.sources.insert(source_id, source);
        self.performance_counters.sources_created += 1;
        
        info!("🎵 Created audio source {} with buffer {}", source_id, buffer_id);
        
        Ok(source_id)
    }
    
    /// Play audio source
    pub fn play_source(&mut self, source_id: u32) -> Result<()> {
        if let Some(source) = self.sources.get_mut(&source_id) {
            source.playing = true;
            info!("▶️  Playing audio source {}", source_id);
        } else {
            return Err(AudioError::PlaybackError(format!("Source {} not found", source_id)).into());
        }
        
        Ok(())
    }
    
    /// Stop audio source
    pub fn stop_source(&mut self, source_id: u32) -> Result<()> {
        if let Some(source) = self.sources.get_mut(&source_id) {
            source.playing = false;
            info!("⏸️  Stopped audio source {}", source_id);
        } else {
            return Err(AudioError::PlaybackError(format!("Source {} not found", source_id)).into());
        }
        
        Ok(())
    }
    
    /// Set source gain
    pub fn set_source_gain(&mut self, source_id: u32, gain: f32) -> Result<()> {
        if let Some(source) = self.sources.get_mut(&source_id) {
            source.gain = gain.max(0.0).min(1.0);
            info!("🔊 Set source {} gain to {:.2}", source_id, gain);
        } else {
            return Err(AudioError::PlaybackError(format!("Source {} not found", source_id)).into());
        }
        
        Ok(())
    }
    
    /// Set source pitch
    pub fn set_source_pitch(&mut self, source_id: u32, pitch: f32) -> Result<()> {
        if let Some(source) = self.sources.get_mut(&source_id) {
            source.pitch = pitch.max(0.1).min(10.0);
            info!("🎵 Set source {} pitch to {:.2}", source_id, pitch);
        } else {
            return Err(AudioError::PlaybackError(format!("Source {} not found", source_id)).into());
        }
        
        Ok(())
    }
    
    /// Set source looping
    pub fn set_source_looping(&mut self, source_id: u32, looping: bool) -> Result<()> {
        if let Some(source) = self.sources.get_mut(&source_id) {
            source.looping = looping;
            info!("🔄 Set source {} looping to {}", source_id, looping);
        } else {
            return Err(AudioError::PlaybackError(format!("Source {} not found", source_id)).into());
        }
        
        Ok(())
    }
    
    /// Set listener position
    pub fn set_listener_position(&mut self, position: [f32; 3]) -> Result<()> {
        self.listener.position = position;
        info!("👂 Set listener position to [{:.2}, {:.2}, {:.2}]", 
            position[0], position[1], position[2]);
        
        Ok(())
    }
    
    /// Set master volume
    pub fn set_master_volume(&mut self, volume: f32) -> Result<()> {
        self.config.master_volume = volume.max(0.0).min(1.0);
        info!("🔊 Set master volume to {:.2}", volume);
        
        Ok(())
    }
    
    /// Get audio buffer
    pub fn get_buffer(&self, buffer_id: u32) -> Option<&AudioBuffer> {
        self.buffers.get(&buffer_id)
    }
    
    /// Get audio source
    pub fn get_source(&self, source_id: u32) -> Option<&AudioSource> {
        self.sources.get(&source_id)
    }
    
    /// Get performance counters
    pub fn get_performance_counters(&self) -> &AudioPerformanceCounters {
        &self.performance_counters
    }
    
    /// Get audio format
    pub fn get_format(&self) -> &AudioFormat {
        &self.format
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_audio_system_creation() {
        let config = AudioConfig::default();
        let audio = AudioSystem::new(&config);
        assert!(audio.is_ok());
    }
    
    #[test]
    fn test_audio_buffer_creation() {
        let config = AudioConfig::default();
        let mut audio = AudioSystem::new(&config).unwrap();
        
        let data = vec![0u8; 1024];
        let format = AudioFormat {
            sample_rate: 48000,
            channels: 2,
            bits_per_sample: 16,
            sample_format: SampleFormat::S16,
        };
        
        let buffer_id = audio.create_buffer(&data, format).unwrap();
        assert!(buffer_id.is_ok());
    }
    
    #[test]
    fn test_audio_source_creation() {
        let config = AudioConfig::default();
        let mut audio = AudioSystem::new(&config).unwrap();
        
        // Create a buffer first
        let data = vec![0u8; 1024];
        let format = AudioFormat {
            sample_rate: 48000,
            channels: 2,
            bits_per_sample: 16,
            sample_format: SampleFormat::S16,
        };
        
        let buffer_id = audio.create_buffer(&data, format).unwrap();
        
        // Create source
        let source_id = audio.create_source(buffer_id);
        assert!(source_id.is_ok());
    }
} 