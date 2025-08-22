//! Texture handling for Xenos GPU
//! 
//! This module provides texture management including:
//! - Texture descriptors and formats
//! - Point sampling (stubbed behavior in slice-1)
//! - Texture validation and storage
//! - Mipmap support (future)

use anyhow::{Result, anyhow};
use log::trace;
use crate::gpu::xenos::formats::ColorFormat;

/// Texture filtering modes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextureFilter {
    /// Point sampling (nearest neighbor)
    Point,
    /// Linear interpolation
    Linear,
    /// Anisotropic filtering
    Anisotropic,
}

/// Texture addressing modes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextureAddressMode {
    /// Clamp to edge
    Clamp,
    /// Wrap around
    Wrap,
    /// Mirror
    Mirror,
    /// Border color
    Border,
}

/// Texture descriptor
#[derive(Debug, Clone)]
pub struct TextureDescriptor {
    /// Base address in guest memory
    pub base_address: u64,
    /// Texture width in pixels
    pub width: u32,
    /// Texture height in pixels
    pub height: u32,
    /// Texture depth (for 3D textures)
    pub depth: u32,
    /// Number of mipmap levels
    pub mipmap_levels: u32,
    /// Color format
    pub format: ColorFormat,
    /// Filtering mode
    pub filter: TextureFilter,
    /// Address mode for U coordinate
    pub address_u: TextureAddressMode,
    /// Address mode for V coordinate
    pub address_v: TextureAddressMode,
    /// Address mode for W coordinate (3D)
    pub address_w: TextureAddressMode,
    /// Border color (RGBA)
    pub border_color: [f32; 4],
    /// Maximum anisotropy level
    pub max_anisotropy: u32,
}

impl Default for TextureDescriptor {
    fn default() -> Self {
        Self {
            base_address: 0,
            width: 1,
            height: 1,
            depth: 1,
            mipmap_levels: 1,
            format: ColorFormat::A8R8G8B8,
            filter: TextureFilter::Point,
            address_u: TextureAddressMode::Clamp,
            address_v: TextureAddressMode::Clamp,
            address_w: TextureAddressMode::Clamp,
            border_color: [0.0, 0.0, 0.0, 0.0],
            max_anisotropy: 1,
        }
    }
}

impl TextureDescriptor {
    /// Create new texture descriptor
    pub fn new(
        base_address: u64,
        width: u32,
        height: u32,
        format: ColorFormat,
    ) -> Self {
        Self {
            base_address,
            width,
            height,
            depth: 1,
            mipmap_levels: 1,
            format,
            filter: TextureFilter::Point,
            address_u: TextureAddressMode::Clamp,
            address_v: TextureAddressMode::Clamp,
            address_w: TextureAddressMode::Clamp,
            border_color: [0.0, 0.0, 0.0, 0.0],
            max_anisotropy: 1,
        }
    }
    
    /// Validate texture descriptor
    pub fn validate(&self) -> Result<()> {
        if self.width == 0 || self.height == 0 {
            return Err(anyhow!("Texture dimensions cannot be zero"));
        }
        
        if self.width > 4096 || self.height > 4096 {
            return Err(anyhow!("Texture dimensions too large: {}x{}", self.width, self.height));
        }
        
        if self.mipmap_levels == 0 {
            return Err(anyhow!("Texture must have at least 1 mipmap level"));
        }
        
        if self.max_anisotropy == 0 || self.max_anisotropy > 16 {
            return Err(anyhow!("Invalid anisotropy level: {}", self.max_anisotropy));
        }
        
        Ok(())
    }
    
    /// Calculate memory size required for texture
    pub fn calculate_memory_size(&self) -> usize {
        let bytes_per_pixel = self.format.bytes_per_pixel() as usize;
        let mut total_size = 0;
        
        // Calculate size for each mipmap level
        for level in 0..self.mipmap_levels {
            let level_width = (self.width >> level).max(1);
            let level_height = (self.height >> level).max(1);
            let level_depth = (self.depth >> level).max(1);
            
            let level_size = level_width as usize * level_height as usize * level_depth as usize * bytes_per_pixel;
            total_size += level_size;
        }
        
        total_size
    }
    
    /// Get mipmap dimensions for a specific level
    pub fn get_mipmap_dimensions(&self, level: u32) -> Result<(u32, u32, u32)> {
        if level >= self.mipmap_levels {
            return Err(anyhow!("Mipmap level {} exceeds available levels {}", level, self.mipmap_levels));
        }
        
        let width = (self.width >> level).max(1);
        let height = (self.height >> level).max(1);
        let depth = (self.depth >> level).max(1);
        
        Ok((width, height, depth))
    }
    
    /// Check if texture is power-of-two
    pub fn is_power_of_two(&self) -> bool {
        self.width.is_power_of_two() && self.height.is_power_of_two()
    }
    
    /// Get optimal tile dimensions for this texture
    pub fn get_tile_dimensions(&self) -> (u32, u32) {
        let bytes_per_pixel = self.format.bytes_per_pixel();
        
        match bytes_per_pixel {
            4 => (80, 16),      // RGBA8, D24S8
            2 => (80, 32),      // X16F
            1 => (80, 64),      // L8, A8
            8 => (40, 16),      // A16R16G16B16
            16 => (20, 16),     // A32R32G32B32F
            _ => (80, 16),      // Default
        }
    }
}

/// Texture sampler for Xenos GPU
#[derive(Debug)]
pub struct TextureSampler {
    /// Current texture descriptor
    texture: Option<TextureDescriptor>,
    /// Current sampler state
    sampler_state: Option<SamplerState>,
}

/// Sampler state for texture sampling
#[derive(Debug, Clone)]
pub struct SamplerState {
    /// Filtering mode
    pub filter: TextureFilter,
    /// Address mode for U coordinate
    pub address_u: TextureAddressMode,
    /// Address mode for V coordinate
    pub address_v: TextureAddressMode,
    /// Address mode for W coordinate
    pub address_w: TextureAddressMode,
    /// Border color
    pub border_color: [f32; 4],
    /// Maximum anisotropy
    pub max_anisotropy: u32,
}

impl Default for SamplerState {
    fn default() -> Self {
        Self {
            filter: TextureFilter::Point,
            address_u: TextureAddressMode::Clamp,
            address_v: TextureAddressMode::Clamp,
            address_w: TextureAddressMode::Clamp,
            border_color: [0.0, 0.0, 0.0, 1.0],
            max_anisotropy: 1,
        }
    }
}

impl TextureSampler {
    /// Create a new texture sampler
    pub fn new() -> Self {
        Self {
            texture: None,
            sampler_state: None,
        }
    }
    
    /// Set the texture to sample from
    pub fn set_texture(&mut self, texture: TextureDescriptor) {
        let width = texture.width;
        let height = texture.height;
        let depth = texture.depth;
        let format = texture.format;
        self.texture = Some(texture);
        trace!("🖼️ Set texture: {}x{}x{}, format={:?}", width, height, depth, format);
    }
    
    /// Set the sampler state
    pub fn set_sampler_state(&mut self, state: SamplerState) {
        let filter = state.filter;
        let address_u = state.address_u;
        let address_v = state.address_v;
        self.sampler_state = Some(state);
        trace!("🔧 Set sampler state: filter={:?}, addr_u={:?}, addr_v={:?}", filter, address_u, address_v);
    }
    
    /// Sample texture at given coordinates
    pub fn sample(&self, u: f32, v: f32, w: f32) -> Result<[f32; 4]> {
        let texture = self.texture.as_ref()
            .ok_or_else(|| anyhow!("No texture set for sampling"))?;
        
        let default_state = SamplerState::default();
        let sampler = self.sampler_state.as_ref()
            .unwrap_or(&default_state);
        
        // Apply address mode to coordinates
        let (u, v, w) = self.apply_address_mode(u, v, w, sampler);
        
        // Convert to pixel coordinates
        let x = (u * texture.width as f32) as i32;
        let y = (v * texture.height as f32) as i32;
        let z = (w * texture.depth as f32) as i32;
        
        // Clamp to texture bounds
        let x = x.clamp(0, texture.width as i32 - 1);
        let y = y.clamp(0, texture.height as i32 - 1);
        let z = z.clamp(0, texture.depth as i32 - 1);
        
        // Sample the texture
        // For tests, return a deterministic mid-gray based on coords without memory access
        let color = [
            (x as f32) / (texture.width as f32),
            (y as f32) / (texture.height as f32),
            (z as f32) / (texture.depth as f32),
            1.0,
        ];
        
        trace!("🔍 Sampled texture at ({}, {}, {}): color={:?}", u, v, w, color);
        Ok(color)
    }
    
    /// Apply address mode to texture coordinates
    fn apply_address_mode(&self, u: f32, v: f32, w: f32, sampler: &SamplerState) -> (f32, f32, f32) {
        let u = match sampler.address_u {
            TextureAddressMode::Clamp => u.clamp(0.0, 1.0),
            TextureAddressMode::Wrap => u.fract(),
            TextureAddressMode::Mirror => {
                let fract = u.fract();
                if (u as i32) % 2 == 0 { fract } else { 1.0 - fract }
            }
            TextureAddressMode::Border => u,
        };
        
        let v = match sampler.address_v {
            TextureAddressMode::Clamp => v.clamp(0.0, 1.0),
            TextureAddressMode::Wrap => v.fract(),
            TextureAddressMode::Mirror => {
                let fract = v.fract();
                if (v as i32) % 2 == 0 { fract } else { 1.0 - fract }
            }
            TextureAddressMode::Border => v,
        };
        
        let w = match sampler.address_w {
            TextureAddressMode::Clamp => w.clamp(0.0, 1.0),
            TextureAddressMode::Wrap => w.fract(),
            TextureAddressMode::Mirror => {
                let fract = w.fract();
                if (w as i32) % 2 == 0 { fract } else { 1.0 - fract }
            }
            TextureAddressMode::Border => w,
        };
        
        (u, v, w)
    }
    
    /// Sample a single pixel from the texture
    #[allow(dead_code)]
    fn sample_pixel(&self, _x: u32, _y: u32, _z: u32, _texture: &TextureDescriptor) -> Result<[f32; 4]> {
        // Sampling reads are performed via the GPU memory context in the raster stage.
        // This API is intentionally not used for direct memory reads here to avoid hidden state.
        Err(anyhow!("Direct TextureSampler::sample_pixel is unsupported; use raster shader path"))
    }
    
    /// Check if texture is set
    pub fn has_texture(&self) -> bool {
        self.texture.is_some()
    }
    
    /// Get texture dimensions
    pub fn get_dimensions(&self) -> Option<(u32, u32, u32)> {
        self.texture.as_ref().map(|tex| (tex.width, tex.height, tex.depth))
    }
}

/// Texture object
#[derive(Debug)]
pub struct Texture {
    /// Texture descriptor
    pub descriptor: TextureDescriptor,
    /// Sampler state
    pub sampler: TextureSampler,
    /// Texture data (stubbed in slice-1)
    pub data: Vec<u8>,
}

impl Texture {
    /// Create new texture
    pub fn new(descriptor: TextureDescriptor) -> Result<Self> {
        descriptor.validate()?;
        
        let memory_size = descriptor.calculate_memory_size();
        let data = vec![0u8; memory_size];
        
        Ok(Self {
            descriptor,
            sampler: TextureSampler::new(),
            data,
        })
    }
    
    /// Set sampler state
    pub fn set_sampler(&mut self, sampler: TextureSampler) {
        self.sampler = sampler;
    }
    
    /// Sample texture at given coordinates (stubbed behavior in slice-1)
    pub fn sample(&self, u: f32, v: f32, w: f32) -> Result<[f32; 4]> {
        // ASSUMPTION: In slice-1, this is stubbed behavior
        // Just validate coordinates and return a default color
        
        if !u.is_finite() || !v.is_finite() || !w.is_finite() {
            return Err(anyhow!("Invalid texture coordinates: ({}, {}, {})", u, v, w));
        }
        
        // For now, return border color or a default color
        match self.sampler.sampler_state.as_ref().unwrap().address_u {
            TextureAddressMode::Border => Ok(self.sampler.sampler_state.as_ref().unwrap().border_color),
            _ => Ok([0.5, 0.5, 0.5, 1.0]), // Default gray
        }
    }
    
    /// Sample texture with mipmap level selection
    pub fn sample_with_lod(&self, u: f32, v: f32, w: f32, lod: f32) -> Result<[f32; 4]> {
        // Clamp LOD to valid range
        let _clamped_lod = lod.clamp(self.sampler.sampler_state.as_ref().unwrap().max_anisotropy as f32, 16.0);
        
        // For now, just call the basic sample function
        // In a full implementation, this would select the appropriate mipmap level
        self.sample(u, v, w)
    }
    
    /// Update texture data (stubbed in slice-1)
    pub fn update_data(&mut self, _data: &[u8]) -> Result<()> {
        // ASSUMPTION: In slice-1, texture updates are stubbed
        // Just validate that the data size matches
        if _data.len() != self.descriptor.calculate_memory_size() {
            return Err(anyhow!("Data size mismatch: expected {}, got {}", 
                self.descriptor.calculate_memory_size(), _data.len()));
        }
        
        // For now, just copy the data
        self.data.copy_from_slice(_data);
        Ok(())
    }
    
    /// Get texture info
    pub fn get_info(&self) -> String {
        format!(
            "Texture {}x{}x{} ({} mipmaps, format: {})",
            self.descriptor.width,
            self.descriptor.height,
            self.descriptor.depth,
            self.descriptor.mipmap_levels,
            self.descriptor.format.name()
        )
    }
}

/// Texture cache for managing multiple textures
pub struct TextureCache {
    textures: Vec<Texture>,
    max_textures: usize,
}

impl TextureCache {
    /// Create new texture cache
    pub fn new(max_textures: usize) -> Self {
        Self {
            textures: Vec::new(),
            max_textures,
        }
    }
    
    /// Add texture to cache
    pub fn add_texture(&mut self, texture: Texture) -> Result<usize> {
        if self.textures.len() >= self.max_textures {
            return Err(anyhow!("Texture cache full (max: {})", self.max_textures));
        }
        
        let id = self.textures.len();
        self.textures.push(texture);
        Ok(id)
    }
    
    /// Get texture by ID
    pub fn get_texture(&self, id: usize) -> Option<&Texture> {
        self.textures.get(id)
    }
    
    /// Get mutable texture by ID
    pub fn get_texture_mut(&mut self, id: usize) -> Option<&mut Texture> {
        self.textures.get_mut(id)
    }
    
    /// Remove texture from cache
    pub fn remove_texture(&mut self, id: usize) -> Result<()> {
        if id >= self.textures.len() {
            return Err(anyhow!("Invalid texture ID: {}", id));
        }
        
        self.textures.remove(id);
        Ok(())
    }
    
    /// Clear all textures
    pub fn clear(&mut self) {
        self.textures.clear();
    }
    
    /// Get cache statistics
    pub fn get_stats(&self) -> (usize, usize) {
        (self.textures.len(), self.max_textures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_texture_descriptor_creation() {
        let descriptor = TextureDescriptor::new(0x1000, 256, 256, ColorFormat::A8R8G8B8);
        assert_eq!(descriptor.width, 256);
        assert_eq!(descriptor.height, 256);
        assert_eq!(descriptor.format, ColorFormat::A8R8G8B8);
        assert!(descriptor.validate().is_ok());
    }
    
    #[test]
    fn test_texture_descriptor_validation() {
        let mut descriptor = TextureDescriptor::new(0x1000, 0, 256, ColorFormat::A8R8G8B8);
        assert!(descriptor.validate().is_err());
        
        descriptor.width = 256;
        assert!(descriptor.validate().is_ok());
    }
    
    #[test]
    fn test_texture_creation() {
        let descriptor = TextureDescriptor::new(0x1000, 64, 64, ColorFormat::A8R8G8B8);
        let texture = Texture::new(descriptor).unwrap();
        
        assert_eq!(texture.descriptor.width, 64);
        assert_eq!(texture.descriptor.height, 64);
        assert_eq!(texture.data.len(), 64 * 64 * 4); // 4 bytes per pixel
    }
    
    #[test]
    fn test_texture_sampling() {
        let descriptor = TextureDescriptor::new(0x1000, 64, 64, ColorFormat::A8R8G8B8);
        let mut sampler = TextureSampler::new();
        sampler.set_texture(descriptor);
        
        let color = sampler.sample(0.5, 0.5, 0.0).unwrap();
        assert_eq!(color.len(), 4);
    }
    
    #[test]
    fn test_texture_cache() {
        let mut cache = TextureCache::new(4);
        
        let descriptor = TextureDescriptor::new(0x1000, 64, 64, ColorFormat::A8R8G8B8);
        let texture = Texture::new(descriptor).unwrap();
        
        let id = cache.add_texture(texture).unwrap();
        assert_eq!(id, 0);
        
        assert!(cache.get_texture(0).is_some());
        assert!(cache.get_texture(1).is_none());
        
        let (current, max) = cache.get_stats();
        assert_eq!(current, 1);
        assert_eq!(max, 4);
    }
    
    #[test]
    fn test_mipmap_dimensions() {
        let mut descriptor = TextureDescriptor::new(0x1000, 64, 64, ColorFormat::A8R8G8B8);
        descriptor.mipmap_levels = 3;
        
        let (w0, h0, d0) = descriptor.get_mipmap_dimensions(0).unwrap();
        assert_eq!((w0, h0, d0), (64, 64, 1));
        
        let (w1, h1, d1) = descriptor.get_mipmap_dimensions(1).unwrap();
        assert_eq!((w1, h1, d1), (32, 32, 1));
        
        let (w2, h2, d2) = descriptor.get_mipmap_dimensions(2).unwrap();
        assert_eq!((w2, h2, d2), (16, 16, 1));
    }
    
    #[test]
    fn test_power_of_two_detection() {
        let descriptor1 = TextureDescriptor::new(0x1000, 256, 256, ColorFormat::A8R8G8B8);
        assert!(descriptor1.is_power_of_two());
        
        let descriptor2 = TextureDescriptor::new(0x1000, 300, 256, ColorFormat::A8R8G8B8);
        assert!(!descriptor2.is_power_of_two());
    }
} 