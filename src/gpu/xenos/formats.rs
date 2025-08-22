//! Color and depth format handling for Xenos GPU
//! 
//! This module provides comprehensive format support including:
//! - Color formats (RGBA8, RGBA16F, etc.)
//! - Depth/stencil formats (D24S8, D32F, etc.)
//! - Format conversion and swizzling
//! - Bytes per pixel calculations

use anyhow::{Result, anyhow};

/// Color format definitions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorFormat {
    /// 8-bit RGBA (most common)
    A8R8G8B8 = 0x00,
    /// 16-bit floating point RG
    G16R16F = 0x01,
    /// 16-bit floating point X
    X16F = 0x02,
    /// Depth 24-bit + Stencil 8-bit
    D24S8 = 0x03,
    /// 32-bit floating point RGBA
    A32R32G32B32F = 0x04,
    /// 16-bit integer RGBA
    A16R16G16B16 = 0x05,
    /// 8-bit luminance
    L8 = 0x06,
    /// 8-bit alpha
    A8 = 0x07,
}

impl ColorFormat {
    /// Get bytes per pixel for this format
    pub fn bytes_per_pixel(&self) -> u32 {
        match self {
            ColorFormat::A8R8G8B8 => 4,
            ColorFormat::G16R16F => 4,
            ColorFormat::X16F => 2,
            ColorFormat::D24S8 => 4,
            ColorFormat::A32R32G32B32F => 16,
            ColorFormat::A16R16G16B16 => 8,
            ColorFormat::L8 => 1,
            ColorFormat::A8 => 1,
        }
    }
    
    /// Check if format supports alpha
    pub fn has_alpha(&self) -> bool {
        matches!(self, 
            ColorFormat::A8R8G8B8 | 
            ColorFormat::A32R32G32B32F | 
            ColorFormat::A16R16G16B16 | 
            ColorFormat::A8
        )
    }
    
    /// Check if format is depth/stencil
    pub fn is_depth_stencil(&self) -> bool {
        matches!(self, ColorFormat::D24S8)
    }
    
    /// Check if format is floating point
    pub fn is_floating_point(&self) -> bool {
        matches!(self, 
            ColorFormat::G16R16F | 
            ColorFormat::X16F | 
            ColorFormat::A32R32G32B32F
        )
    }
    
    /// Get format name as string
    pub fn name(&self) -> &'static str {
        match self {
            ColorFormat::A8R8G8B8 => "A8R8G8B8",
            ColorFormat::G16R16F => "G16R16F",
            ColorFormat::X16F => "X16F",
            ColorFormat::D24S8 => "D24S8",
            ColorFormat::A32R32G32B32F => "A32R32G32B32F",
            ColorFormat::A16R16G16B16 => "A16R16G16B16",
            ColorFormat::L8 => "L8",
            ColorFormat::A8 => "A8",
        }
    }
}

impl TryFrom<u32> for ColorFormat {
    type Error = anyhow::Error;
    
    fn try_from(value: u32) -> Result<Self> {
        match value {
            0x00 => Ok(ColorFormat::A8R8G8B8),
            0x01 => Ok(ColorFormat::G16R16F),
            0x02 => Ok(ColorFormat::X16F),
            0x03 => Ok(ColorFormat::D24S8),
            0x04 => Ok(ColorFormat::A32R32G32B32F),
            0x05 => Ok(ColorFormat::A16R16G16B16),
            0x06 => Ok(ColorFormat::L8),
            0x07 => Ok(ColorFormat::A8),
            _ => Err(anyhow!("Unknown color format: 0x{:X}", value)),
        }
    }
}

/// Depth format definitions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DepthFormat {
    /// 24-bit depth + 8-bit stencil
    D24S8 = 0x00,
    /// 32-bit floating point depth
    D32F = 0x01,
    /// 16-bit depth
    D16 = 0x02,
    /// 32-bit depth
    D32 = 0x03,
}

impl DepthFormat {
    /// Get bytes per pixel for this format
    pub fn bytes_per_pixel(&self) -> u32 {
        match self {
            DepthFormat::D24S8 => 4,
            DepthFormat::D32F => 4,
            DepthFormat::D16 => 2,
            DepthFormat::D32 => 4,
        }
    }
    
    /// Check if format has stencil
    pub fn has_stencil(&self) -> bool {
        matches!(self, DepthFormat::D24S8)
    }
    
    /// Check if format is floating point
    pub fn is_floating_point(&self) -> bool {
        matches!(self, DepthFormat::D32F)
    }
}

/// Swizzle component
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SwizzleComponent {
    /// Red component
    Red = 0,
    /// Green component
    Green = 1,
    /// Blue component
    Blue = 2,
    /// Alpha component
    Alpha = 3,
    /// Zero (black)
    Zero = 4,
    /// One (white)
    One = 5,
}

impl TryFrom<u32> for SwizzleComponent {
    type Error = anyhow::Error;
    
    fn try_from(value: u32) -> Result<Self> {
        match value {
            0 => Ok(SwizzleComponent::Red),
            1 => Ok(SwizzleComponent::Green),
            2 => Ok(SwizzleComponent::Blue),
            3 => Ok(SwizzleComponent::Alpha),
            4 => Ok(SwizzleComponent::Zero),
            5 => Ok(SwizzleComponent::One),
            _ => Err(anyhow!("Invalid swizzle component: {}", value)),
        }
    }
}

/// Color swizzle configuration
#[derive(Debug, Clone)]
pub struct ColorSwizzle {
    pub red: SwizzleComponent,
    pub green: SwizzleComponent,
    pub blue: SwizzleComponent,
    pub alpha: SwizzleComponent,
}

impl Default for ColorSwizzle {
    fn default() -> Self {
        Self {
            red: SwizzleComponent::Red,
            green: SwizzleComponent::Green,
            blue: SwizzleComponent::Blue,
            alpha: SwizzleComponent::Alpha,
        }
    }
}

impl ColorSwizzle {
    /// Create identity swizzle (no change)
    pub fn identity() -> Self {
        Self::default()
    }
    
    /// Create swizzle from register value
    pub fn from_register(reg_value: u32) -> Result<Self> {
        let red = SwizzleComponent::try_from((reg_value >> 0) & 0x7)?;
        let green = SwizzleComponent::try_from((reg_value >> 3) & 0x7)?;
        let blue = SwizzleComponent::try_from((reg_value >> 6) & 0x7)?;
        let alpha = SwizzleComponent::try_from((reg_value >> 9) & 0x7)?;
        
        Ok(Self { red, green, blue, alpha })
    }
    
    /// Convert to register value
    pub fn to_register(&self) -> u32 {
        (self.red as u32) << 0 |
        (self.green as u32) << 3 |
        (self.blue as u32) << 6 |
        (self.alpha as u32) << 9
    }
}

/// Format utilities
pub struct FormatUtils;

impl FormatUtils {
    /// Check if format is supported by Xenos
    pub fn is_supported(format: &ColorFormat) -> bool {
        matches!(format,
            ColorFormat::A8R8G8B8 |
            ColorFormat::G16R16F |
            ColorFormat::X16F |
            ColorFormat::D24S8
        )
    }
    
    /// Get optimal tile size for format
    pub fn get_tile_size(format: &ColorFormat) -> (u32, u32) {
        match format {
            ColorFormat::A8R8G8B8 => (80, 16),      // 4 bytes per pixel
            ColorFormat::G16R16F => (80, 16),       // 4 bytes per pixel
            ColorFormat::X16F => (80, 32),          // 2 bytes per pixel
            ColorFormat::D24S8 => (80, 16),         // 4 bytes per pixel
            ColorFormat::A32R32G32B32F => (40, 16), // 16 bytes per pixel
            ColorFormat::A16R16G16B16 => (80, 8),   // 8 bytes per pixel
            ColorFormat::L8 => (80, 64),            // 1 byte per pixel
            ColorFormat::A8 => (80, 64),            // 1 byte per pixel
        }
    }
    
    /// Calculate memory requirements for format
    pub fn calculate_memory_size(width: u32, height: u32, format: &ColorFormat) -> usize {
        let bytes_per_pixel = format.bytes_per_pixel() as usize;
        let total_pixels = (width * height) as usize;
        total_pixels * bytes_per_pixel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_color_format_properties() {
        let format = ColorFormat::A8R8G8B8;
        assert_eq!(format.bytes_per_pixel(), 4);
        assert!(format.has_alpha());
        assert!(!format.is_depth_stencil());
        assert!(!format.is_floating_point());
        assert_eq!(format.name(), "A8R8G8B8");
    }
    
    #[test]
    fn test_depth_format_properties() {
        let format = DepthFormat::D24S8;
        assert_eq!(format.bytes_per_pixel(), 4);
        assert!(format.has_stencil());
        assert!(!format.is_floating_point());
    }
    
    #[test]
    fn test_swizzle_creation() {
        let swizzle = ColorSwizzle::identity();
        assert_eq!(swizzle.red, SwizzleComponent::Red);
        assert_eq!(swizzle.green, SwizzleComponent::Green);
        assert_eq!(swizzle.blue, SwizzleComponent::Blue);
        assert_eq!(swizzle.alpha, SwizzleComponent::Alpha);
    }
    
    #[test]
    fn test_swizzle_register_conversion() {
        let swizzle = ColorSwizzle::identity();
        let reg_value = swizzle.to_register();
        let reconstructed = ColorSwizzle::from_register(reg_value).unwrap();
        assert_eq!(swizzle.red, reconstructed.red);
        assert_eq!(swizzle.green, reconstructed.green);
        assert_eq!(swizzle.blue, reconstructed.blue);
        assert_eq!(swizzle.alpha, reconstructed.alpha);
    }
    
    #[test]
    fn test_format_utils() {
        let format = ColorFormat::A8R8G8B8;
        assert!(FormatUtils::is_supported(&format));
        
        let (tile_width, tile_height) = FormatUtils::get_tile_size(&format);
        assert_eq!(tile_width, 80);
        assert_eq!(tile_height, 16);
        
        let memory_size = FormatUtils::calculate_memory_size(640, 480, &format);
        assert_eq!(memory_size, 640 * 480 * 4);
    }
} 