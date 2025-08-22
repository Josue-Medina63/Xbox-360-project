//! EDRAM tiling utilities for Xenos GPU
//! 
//! This module provides tile addressing helpers for the 10MB EDRAM buffer:
//! - 80x16 pixel tiles for RGBA8 format
//! - Tile coordinate calculations
//! - Memory address computations
//! - Tile boundary handling

use anyhow::{Result, anyhow};

/// EDRAM tile dimensions
pub const TILE_WIDTH: u32 = 80;
pub const TILE_HEIGHT: u32 = 16;

/// EDRAM buffer size (10MB)
pub const EDRAM_SIZE: usize = 10 * 1024 * 1024;

/// Tile addressing information
#[derive(Debug, Clone)]
pub struct TileAddress {
    /// Tile index within EDRAM
    pub tile_index: u32,
    /// Offset within the tile
    pub tile_offset: u32,
    /// Absolute memory address
    pub memory_address: usize,
}

/// Tile coordinate information
#[derive(Debug, Clone)]
pub struct TileCoordinate {
    /// Tile X coordinate
    pub tile_x: u32,
    /// Tile Y coordinate
    pub tile_y: u32,
    /// Pixel X within tile
    pub pixel_x: u32,
    /// Pixel Y within tile
    pub pixel_y: u32,
}

/// Tiling utilities for EDRAM
pub struct TilingUtils;

impl TilingUtils {
    /// Convert screen coordinates to tile coordinates
    pub fn screen_to_tile(screen_x: u32, screen_y: u32) -> TileCoordinate {
        let tile_x = screen_x / TILE_WIDTH;
        let tile_y = screen_y / TILE_HEIGHT;
        let pixel_x = screen_x % TILE_WIDTH;
        let pixel_y = screen_y % TILE_HEIGHT;
        
        TileCoordinate {
            tile_x,
            tile_y,
            pixel_x,
            pixel_y,
        }
    }
    
    /// Convert tile coordinates to screen coordinates
    pub fn tile_to_screen(tile_coord: &TileCoordinate) -> (u32, u32) {
        let screen_x = tile_coord.tile_x * TILE_WIDTH + tile_coord.pixel_x;
        let screen_y = tile_coord.tile_y * TILE_HEIGHT + tile_coord.pixel_y;
        (screen_x, screen_y)
    }
    
    /// Calculate tile index from tile coordinates
    pub fn tile_coords_to_index(tile_x: u32, tile_y: u32, tiles_per_row: u32) -> u32 {
        tile_y * tiles_per_row + tile_x
    }
    
    /// Calculate tile coordinates from tile index
    pub fn tile_index_to_coords(tile_index: u32, tiles_per_row: u32) -> (u32, u32) {
        let tile_y = tile_index / tiles_per_row;
        let tile_x = tile_index % tiles_per_row;
        (tile_x, tile_y)
    }
    
    /// Calculate memory address for a pixel in EDRAM
    pub fn calculate_memory_address(
        screen_x: u32, 
        screen_y: u32, 
        width: u32, 
        height: u32,
        bytes_per_pixel: u32
    ) -> Result<TileAddress> {
        // Validate coordinates
        if screen_x >= width || screen_y >= height {
            return Err(anyhow!("Screen coordinates ({}, {}) out of bounds ({}, {})", 
                screen_x, screen_y, width, height));
        }
        
        // Calculate tile coordinates
        let tile_coord = Self::screen_to_tile(screen_x, screen_y);
        
        // Calculate tiles per row
        let tiles_per_row = (width + TILE_WIDTH - 1) / TILE_WIDTH;
        let _tiles_per_col = (height + TILE_HEIGHT - 1) / TILE_HEIGHT;
        
        // Calculate tile index
        let tile_index = Self::tile_coords_to_index(tile_coord.tile_x, tile_coord.tile_y, tiles_per_row);
        
        // Calculate tile offset
        let tile_offset = tile_coord.pixel_y * TILE_WIDTH + tile_coord.pixel_x;
        
        // Calculate memory address
        let tile_size = (TILE_WIDTH * TILE_HEIGHT * bytes_per_pixel) as usize;
        let memory_address = (tile_index * tile_size as u32 + tile_offset * bytes_per_pixel) as usize;
        
        // Validate memory address
        if memory_address >= EDRAM_SIZE {
            return Err(anyhow!("Memory address 0x{:X} exceeds EDRAM size 0x{:X}", 
                memory_address, EDRAM_SIZE));
        }
        
        Ok(TileAddress {
            tile_index,
            tile_offset,
            memory_address,
        })
    }
    
    /// Get tile boundaries for a given screen rectangle
    pub fn get_tile_bounds(
        left: u32, 
        top: u32, 
        right: u32, 
        bottom: u32
    ) -> (u32, u32, u32, u32) {
        let tile_left = left / TILE_WIDTH;
        let tile_top = top / TILE_HEIGHT;
        let tile_right = (right + TILE_WIDTH - 1) / TILE_WIDTH;
        let tile_bottom = (bottom + TILE_HEIGHT - 1) / TILE_HEIGHT;
        
        (tile_left, tile_top, tile_right, tile_bottom)
    }
    
    /// Check if a pixel is on a tile boundary
    pub fn is_on_tile_boundary(screen_x: u32, screen_y: u32) -> bool {
        screen_x % TILE_WIDTH == 0 || screen_y % TILE_HEIGHT == 0
    }
    
    /// Get tile dimensions for a given format
    pub fn get_tile_dimensions(bytes_per_pixel: u32) -> (u32, u32) {
        // For RGBA8 (4 bytes per pixel), tiles are 80x16
        // For other formats, adjust tile dimensions accordingly
        match bytes_per_pixel {
            4 => (TILE_WIDTH, TILE_HEIGHT),      // RGBA8, D24S8
            2 => (TILE_WIDTH, TILE_HEIGHT * 2),  // X16F
            1 => (TILE_WIDTH, TILE_HEIGHT * 4),  // L8, A8
            8 => (TILE_WIDTH / 2, TILE_HEIGHT),  // A16R16G16B16
            16 => (TILE_WIDTH / 4, TILE_HEIGHT), // A32R32G32B32F
            _ => (TILE_WIDTH, TILE_HEIGHT),      // Default
        }
    }
    
    /// Calculate optimal tile layout for a given resolution and format
    pub fn calculate_tile_layout(
        width: u32, 
        height: u32, 
        bytes_per_pixel: u32
    ) -> (u32, u32, usize) {
        let (tile_width, tile_height) = Self::get_tile_dimensions(bytes_per_pixel);
        
        let tiles_per_row = (width + tile_width - 1) / tile_width;
        let tiles_per_col = (height + tile_height - 1) / tile_height;
        let total_tiles = tiles_per_row * tiles_per_col;
        
        let tile_size = (tile_width * tile_height * bytes_per_pixel) as usize;
        let total_memory = (total_tiles as usize) * tile_size;
        
        (tiles_per_row, tiles_per_col, total_memory)
    }
    
    /// Validate tile coordinates
    pub fn validate_tile_coords(tile_x: u32, tile_y: u32, tiles_per_row: u32, tiles_per_col: u32) -> Result<()> {
        if tile_x >= tiles_per_row {
            return Err(anyhow!("Tile X coordinate {} exceeds tiles per row {}", tile_x, tiles_per_row));
        }
        
        if tile_y >= tiles_per_col {
            return Err(anyhow!("Tile Y coordinate {} exceeds tiles per column {}", tile_y, tiles_per_col));
        }
        
        Ok(())
    }
    
    /// Get tile memory range
    pub fn get_tile_memory_range(
        tile_index: u32, 
        _tiles_per_row: u32, 
        bytes_per_pixel: u32
    ) -> Result<(usize, usize)> {
        let (tile_width, tile_height) = Self::get_tile_dimensions(bytes_per_pixel);
        let tile_size = (tile_width * tile_height * bytes_per_pixel) as usize;
        
        let start_address = (tile_index as usize) * tile_size;
        let end_address = start_address + tile_size;
        
        if end_address > EDRAM_SIZE {
            return Err(anyhow!("Tile {} extends beyond EDRAM boundary", tile_index));
        }
        
        Ok((start_address, end_address))
    }
}

/// Tile iterator for processing multiple tiles
pub struct TileIterator {
    current_tile: u32,
    total_tiles: u32,
    tiles_per_row: u32,
}

impl TileIterator {
    /// Create new tile iterator
    pub fn new(width: u32, height: u32, bytes_per_pixel: u32) -> Self {
        let (tiles_per_row, tiles_per_col, _) = TilingUtils::calculate_tile_layout(width, height, bytes_per_pixel);
        let total_tiles = tiles_per_row * tiles_per_col;
        
        Self {
            current_tile: 0,
            total_tiles,
            tiles_per_row,
        }
    }
    
    /// Get next tile coordinates
    pub fn next(&mut self) -> Option<(u32, u32)> {
        if self.current_tile >= self.total_tiles {
            return None;
        }
        
        let (tile_x, tile_y) = TilingUtils::tile_index_to_coords(self.current_tile, self.tiles_per_row);
        self.current_tile += 1;
        
        Some((tile_x, tile_y))
    }
    
    /// Reset iterator
    pub fn reset(&mut self) {
        self.current_tile = 0;
    }
    
    /// Get current tile index
    pub fn current_tile(&self) -> u32 {
        self.current_tile
    }
    
    /// Get total tiles
    pub fn total_tiles(&self) -> u32 {
        self.total_tiles
    }
}

impl Iterator for TileIterator {
    type Item = (u32, u32);
    
    fn next(&mut self) -> Option<Self::Item> {
        self.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_screen_to_tile_conversion() {
        let coord = TilingUtils::screen_to_tile(100, 50);
        assert_eq!(coord.tile_x, 1);  // 100 / 80 = 1
        assert_eq!(coord.tile_y, 3);  // 50 / 16 = 3
        assert_eq!(coord.pixel_x, 20); // 100 % 80 = 20
        assert_eq!(coord.pixel_y, 2);  // 50 % 16 = 2
    }
    
    #[test]
    fn test_tile_to_screen_conversion() {
        let coord = TileCoordinate {
            tile_x: 2,
            tile_y: 1,
            pixel_x: 40,
            pixel_y: 8,
        };
        
        let (screen_x, screen_y) = TilingUtils::tile_to_screen(&coord);
        assert_eq!(screen_x, 200); // 2 * 80 + 40
        assert_eq!(screen_y, 24);  // 1 * 16 + 8
    }
    
    #[test]
    fn test_tile_index_calculation() {
        let tiles_per_row = 8;
        let tile_index = TilingUtils::tile_coords_to_index(3, 2, tiles_per_row);
        assert_eq!(tile_index, 19); // 2 * 8 + 3
        
        let (tile_x, tile_y) = TilingUtils::tile_index_to_coords(19, tiles_per_row);
        assert_eq!(tile_x, 3);
        assert_eq!(tile_y, 2);
    }
    
    #[test]
    fn test_memory_address_calculation() {
        let result = TilingUtils::calculate_memory_address(100, 50, 640, 480, 4);
        assert!(result.is_ok());
        
        let tile_addr = result.unwrap();
        assert!(tile_addr.memory_address < EDRAM_SIZE);
    }
    
    #[test]
    fn test_tile_boundary_detection() {
        assert!(TilingUtils::is_on_tile_boundary(0, 0));
        assert!(TilingUtils::is_on_tile_boundary(80, 0));
        assert!(TilingUtils::is_on_tile_boundary(0, 16));
        assert!(!TilingUtils::is_on_tile_boundary(40, 8));
    }
    
    #[test]
    fn test_tile_layout_calculation() {
        let (tiles_per_row, tiles_per_col, total_memory) = 
            TilingUtils::calculate_tile_layout(640, 480, 4);
        
        assert_eq!(tiles_per_row, 8);  // 640 / 80 = 8
        assert_eq!(tiles_per_col, 30); // 480 / 16 = 30
        assert!(total_memory <= EDRAM_SIZE);
    }
    
    #[test]
    fn test_tile_iterator() {
        let mut iterator = TileIterator::new(320, 240, 4);
        let mut tile_count = 0;
        
        while let Some((tile_x, tile_y)) = iterator.next() {
            assert!(tile_x < 4);  // 320 / 80 = 4
            assert!(tile_y < 15); // 240 / 16 = 15
            tile_count += 1;
        }
        
        assert_eq!(tile_count, 4 * 15); // 60 tiles total
    }
} 