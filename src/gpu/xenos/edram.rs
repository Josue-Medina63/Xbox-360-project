//! EDRAM (Embedded DRAM) implementation for Xenos GPU
//! 
//! This module implements the 10MB EDRAM memory with tiling support
//! for the Xbox 360 GPU's rendering pipeline.

use anyhow::{Result, anyhow};
use log::{trace, debug};
use crate::gpu::xenos::regs::ColorFormat;

/// EDRAM size in bytes (10MB)
pub const EDRAM_SIZE: usize = 10 * 1024 * 1024;

/// Tile size in pixels (80x16)
pub const TILE_WIDTH: usize = 80;
pub const TILE_HEIGHT: usize = 16;

/// EDRAM memory with tiling support
#[derive(Debug)]
pub struct Edram {
    /// Raw EDRAM memory (10MB)
    memory: Vec<u8>,
    /// Current color target format
    color_format: ColorFormat,
    /// Color target width
    width: u32,
    /// Color target height
    height: u32,
    /// Color target pitch
    pitch: u32,
    /// Simple depth buffer (f32 per pixel)
    depth_buffer: Vec<f32>,
    /// Simple stencil buffer (u8 per pixel)
    stencil_buffer: Vec<u8>,
}

/// EDRAM usage statistics
#[derive(Debug, Clone)]
pub struct EdramUsage {
    /// Total memory size
    pub total_size: usize,
    /// Used memory
    pub used_size: usize,
    /// Free memory
    pub free_size: usize,
}

/// Tile coordinates
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileCoord {
    pub tile_x: usize,
    pub tile_y: usize,
    pub pixel_x: usize,
    pub pixel_y: usize,
}

impl Edram {
    /// Create new EDRAM instance
    pub fn new() -> Self {
        Self {
            memory: vec![0; EDRAM_SIZE],
            color_format: ColorFormat::A8R8G8B8,
            width: 640,
            height: 480,
            pitch: 640 * 4,
            depth_buffer: vec![1.0; 640 * 480],
            stencil_buffer: vec![0; 640 * 480],
        }
    }
    
    /// Set color target properties
    pub fn set_color_target(&mut self, width: u32, height: u32, format: ColorFormat, pitch: u32) {
        self.width = width;
        self.height = height;
        self.color_format = format;
        self.pitch = pitch;
        let pixels = (width as usize) * (height as usize);
        self.depth_buffer.resize(pixels, 1.0);
        self.stencil_buffer.resize(pixels, 0);
        
        debug!("🎨 EDRAM color target: {}x{} {:?}, pitch={}", width, height, format, pitch);
    }
    
    /// Convert linear pixel coordinates to tile coordinates
    pub fn linear_to_tile(&self, x: usize, y: usize) -> TileCoord {
        let tile_x = x / TILE_WIDTH;
        let tile_y = y / TILE_HEIGHT;
        let pixel_x = x % TILE_WIDTH;
        let pixel_y = y % TILE_HEIGHT;
        
        TileCoord {
            tile_x,
            tile_y,
            pixel_x,
            pixel_y,
        }
    }
    
    /// Convert tile coordinates to linear pixel coordinates
    pub fn tile_to_linear(&self, tile: &TileCoord) -> (usize, usize) {
        let x = tile.tile_x * TILE_WIDTH + tile.pixel_x;
        let y = tile.tile_y * TILE_HEIGHT + tile.pixel_y;
        (x, y)
    }
    
    /// Convert tile coordinates to EDRAM address
    pub fn tile_to_address(&self, tile: &TileCoord) -> usize {
        // ASSUMPTION: Simple tiling pattern for now
        // In a real implementation, this would use the Xenos tiling algorithm
        
        let tile_index = tile.tile_y * ((self.width as usize + TILE_WIDTH - 1) / TILE_WIDTH) + tile.tile_x;
        let tile_offset = tile_index * TILE_WIDTH * TILE_HEIGHT * self.color_format.bytes_per_pixel() as usize;
        let pixel_offset = (tile.pixel_y * TILE_WIDTH + tile.pixel_x) * self.color_format.bytes_per_pixel() as usize;
        
        tile_offset + pixel_offset
    }
    
    /// Write pixel to EDRAM using tile coordinates
    pub fn write_pixel_tiled(&mut self, tile: &TileCoord, color: [u8; 4]) -> Result<()> {
        let address = self.tile_to_address(tile);
        
        if address + 4 > EDRAM_SIZE {
            return Err(anyhow!("Pixel write beyond EDRAM bounds: address={}, size={}", 
                              address, EDRAM_SIZE));
        }
        
        // Write RGBA values
        self.memory[address..address + 4].copy_from_slice(&color);
        
        trace!("🎨 Wrote pixel at tile ({}, {}) pixel ({}, {}) = {:?}", 
               tile.tile_x, tile.tile_y, tile.pixel_x, tile.pixel_y, color);
        
        Ok(())
    }
    
    /// Read pixel from EDRAM using tile coordinates
    pub fn read_pixel_tiled(&self, tile: &TileCoord) -> Result<[u8; 4]> {
        let address = self.tile_to_address(tile);
        
        if address + 4 > EDRAM_SIZE {
            return Err(anyhow!("Pixel read beyond EDRAM bounds: address={}, size={}", 
                              address, EDRAM_SIZE));
        }
        
        let mut color = [0u8; 4];
        color.copy_from_slice(&self.memory[address..address + 4]);
        
        Ok(color)
    }
    
    /// Write pixel to EDRAM using linear coordinates
    pub fn write_pixel_linear(&mut self, x: usize, y: usize, color: [u8; 4]) -> Result<()> {
        let tile = self.linear_to_tile(x, y);
        self.write_pixel_tiled(&tile, color)
    }
    
    /// Read pixel from EDRAM using linear coordinates
    pub fn read_pixel_linear(&self, x: usize, y: usize) -> Result<[u8; 4]> {
        let tile = self.linear_to_tile(x, y);
        self.read_pixel_tiled(&tile)
    }
    
    /// Clear EDRAM with a color
    pub fn clear(&mut self, color: [u8; 4]) -> Result<()> {
        let _bytes_per_pixel = self.color_format.bytes_per_pixel() as usize;
        let _total_pixels = self.width as usize * self.height as usize;
        
        // Clear using tiled access for efficiency
        for tile_y in 0..(self.height as usize + TILE_HEIGHT - 1) / TILE_HEIGHT {
            for tile_x in 0..(self.width as usize + TILE_WIDTH - 1) / TILE_WIDTH {
                for pixel_y in 0..TILE_HEIGHT {
                    for pixel_x in 0..TILE_WIDTH {
                        let tile = TileCoord {
                            tile_x,
                            tile_y,
                            pixel_x,
                            pixel_y,
                        };
                        
                        // Check if pixel is within bounds
                        let (linear_x, linear_y) = self.tile_to_linear(&tile);
                        if linear_x < self.width as usize && linear_y < self.height as usize {
                            self.write_pixel_tiled(&tile, color)?;
                        }
                    }
                }
            }
        }
        
        debug!("🧹 Cleared EDRAM with color {:?}", color);
        Ok(())
    }
    
    /// Resolve EDRAM to linear RGBA8 format
    pub fn resolve_to_rgba8(&self) -> Result<Vec<u8>> {
        let width = self.width as usize;
        let height = self.height as usize;
        let bytes_per_pixel = 4; // RGBA8
        
        let mut output = Vec::with_capacity(width * height * bytes_per_pixel);
        
        // Resolve from tiled EDRAM to linear output
        for y in 0..height {
            for x in 0..width {
                let color = self.read_pixel_linear(x, y)?;
                output.extend_from_slice(&color);
            }
        }
        
        debug!("🖼️ Resolved EDRAM to RGBA8: {}x{} = {} bytes", width, height, output.len());
        Ok(output)
    }
    
    /// Get EDRAM usage statistics
    pub fn get_usage(&self) -> EdramUsage {
        let total_size = EDRAM_SIZE;
        let used_size = self.width as usize * self.height as usize * self.color_format.bytes_per_pixel() as usize;
        let free_size = total_size.saturating_sub(used_size);
        
        EdramUsage {
            total_size,
            used_size,
            free_size,
        }
    }
    
    /// Get color target dimensions
    pub fn get_dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    
    /// Get color format
    pub fn get_color_format(&self) -> ColorFormat {
        self.color_format
    }
    
    /// Get pitch
    pub fn get_pitch(&self) -> u32 {
        self.pitch
    }
    
    /// Clear color buffer - NEW
    pub fn clear_color(&mut self, color: [u8; 4]) -> Result<()> {
        trace!("🧹 Clearing color buffer with color {:?}", color);
        
        for y in 0..self.height as usize {
            for x in 0..self.width as usize {
                self.write_pixel_linear(x, y, color)?;
            }
        }
        
        Ok(())
    }
    
    /// Clear depth buffer - NEW
    pub fn clear_depth(&mut self, depth: f32) -> Result<()> {
        trace!("🧹 Clearing depth buffer with depth {}", depth);
        let pixels = (self.width as usize) * (self.height as usize);
        if self.depth_buffer.len() != pixels { self.depth_buffer.resize(pixels, 1.0); }
        for d in &mut self.depth_buffer { *d = depth; }
        Ok(())
    }
    
    /// Clear stencil buffer - NEW
    pub fn clear_stencil(&mut self, stencil: u8) -> Result<()> {
        trace!("🧹 Clearing stencil buffer with stencil {}", stencil);
        let pixels = (self.width as usize) * (self.height as usize);
        if self.stencil_buffer.len() != pixels { self.stencil_buffer.resize(pixels, 0); }
        for s in &mut self.stencil_buffer { *s = stencil; }
        Ok(())
    }
}

impl Default for Edram {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_edram_creation() {
        let edram = Edram::new();
        assert_eq!(edram.memory.len(), EDRAM_SIZE);
        assert_eq!(edram.width, 640);
        assert_eq!(edram.height, 480);
        assert_eq!(edram.color_format, ColorFormat::A8R8G8B8);
    }
    
    #[test]
    fn test_tile_coordinate_conversion() {
        let edram = Edram::new();
        
        // Test linear to tile conversion
        let tile = edram.linear_to_tile(100, 50);
        assert_eq!(tile.tile_x, 1);  // 100 / 80 = 1
        assert_eq!(tile.tile_y, 3);  // 50 / 16 = 3
        assert_eq!(tile.pixel_x, 20); // 100 % 80 = 20
        assert_eq!(tile.pixel_y, 2);  // 50 % 16 = 2
        
        // Test tile to linear conversion
        let (x, y) = edram.tile_to_linear(&tile);
        assert_eq!(x, 100);
        assert_eq!(y, 50);
    }
    
    #[test]
    fn test_pixel_write_read() {
        let mut edram = Edram::new();
        
        // Write a pixel
        let color = [255, 128, 64, 255]; // Red-orange
        edram.write_pixel_linear(100, 50, color).unwrap();
        
        // Read it back
        let read_color = edram.read_pixel_linear(100, 50).unwrap();
        assert_eq!(read_color, color);
    }
    
    #[test]
    fn test_edram_clear() {
        let mut edram = Edram::new();
        
        // Clear with blue
        let blue = [0, 0, 255, 255];
        edram.clear(blue).unwrap();
        
        // Check a few pixels
        for y in 0..16 {
            for x in 0..80 {
                let color = edram.read_pixel_linear(x, y).unwrap();
                assert_eq!(color, blue);
            }
        }
    }
    
    #[test]
    fn test_edram_resolve() {
        let mut edram = Edram::new();
        
        // Set a test pattern
        for y in 0..16 {
            for x in 0..16 {
                let color = [(x * 16) as u8, (y * 16) as u8, 128, 255];
                edram.write_pixel_linear(x, y, color).unwrap();
            }
        }
        
        // Resolve to linear format
        let output = edram.resolve_to_rgba8().unwrap();
        
        // Check output size
        assert_eq!(output.len(), 640 * 480 * 4);
        
        // Check first few pixels
        assert_eq!(output[0..4], [0, 0, 128, 255]);     // (0,0)
        assert_eq!(output[4..8], [16, 0, 128, 255]);    // (1,0)
        assert_eq!(output[2560..2564], [0, 16, 128, 255]); // (0,1)
    }
    
    #[test]
    fn test_edram_usage() {
        let edram = Edram::new();
        let usage = edram.get_usage();
        
        assert_eq!(usage.total_size, EDRAM_SIZE);
        assert_eq!(usage.used_size, 640 * 480 * 4); // RGBA8
        assert_eq!(usage.free_size, EDRAM_SIZE - (640 * 480 * 4));
    }
    
    #[test]
    fn test_color_target_setting() {
        let mut edram = Edram::new();
        
        edram.set_color_target(1280, 720, ColorFormat::A8R8G8B8, 1280 * 4);
        
        assert_eq!(edram.width, 1280);
        assert_eq!(edram.height, 720);
        assert_eq!(edram.color_format, ColorFormat::A8R8G8B8);
        assert_eq!(edram.pitch, 1280 * 4);
    }
} 