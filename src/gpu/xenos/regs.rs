//! Xenos GPU register definitions and management
//! 
//! This module provides a macro-based system for defining GPU registers with
//! proper getters, setters, and validation.

use anyhow::{Result, anyhow};
use log::trace;

// Re-export the macro for use in doctests
pub use crate::define_registers;

/// Macro for defining GPU registers with automatic getter/setter generation
/// 
/// Usage:
/// ```rust
/// use aurora360::define_registers;
/// use anyhow::Result;
/// use log::trace;
/// 
/// // This macro generates register constants and a struct for managing them
/// define_registers! {
///     // Context registers
///     PA_SC_VIEWPORT_OFFSET_X: u32 = 0x2000,
///     PA_SC_VIEWPORT_OFFSET_Y: u32 = 0x2001,
///     PA_SC_VIEWPORT_SCALE_X: u32 = 0x2002,
///     PA_SC_VIEWPORT_SCALE_Y: u32 = 0x2003,
///     
///     // Color target registers
///     CB_COLOR0_BASE: u64 = 0x3000,
///     CB_COLOR0_FORMAT: u32 = 0x3001,
///     CB_COLOR0_PITCH: u32 = 0x3002,
/// }
/// 
/// // The macro generates:
/// // - Constants: PA_SC_VIEWPORT_OFFSET_X, PA_SC_VIEWPORT_OFFSET_Y, etc.
/// // - Struct: RegisterValues with fields for each register
/// // - Methods: write(), read(), get_name() for register management
/// ```
#[macro_export]
macro_rules! define_registers {
    ($(
        $name:ident: $ty:ty = $id:expr,
    )*) => {
        $(
            pub const $name: u32 = $id;
        )*
        
        /// Register value storage
        #[derive(Debug, Clone)]
        #[allow(non_snake_case)]
        pub struct RegisterValues {
            $(
                pub $name: $ty,
            )*
        }
        
        impl RegisterValues {
            /// Create new register values with defaults
            pub fn new() -> Self {
                Self {
                    $(
                        $name: Default::default(),
                    )*
                }
            }
            
            /// Write a register value by ID
            pub fn write(&mut self, reg_id: u32, value: u64) -> Result<(), anyhow::Error> {
                match reg_id {
                    $(
                        $id => {
                            // ASSUMPTION: We cast u64 to the target type
                            // In a real implementation, we'd validate the value fits
                            self.$name = value as $ty;
                            trace!("📝 Wrote register {} = {:?}", stringify!($name), self.$name);
                        }
                    )*
                    _ => {
                        return Err(anyhow::anyhow!("Unknown register ID: 0x{:X}", reg_id));
                    }
                }
                Ok(())
            }
            
            /// Read a register value by ID
            pub fn read(&self, reg_id: u32) -> Result<u64, anyhow::Error> {
                match reg_id {
                    $(
                        $id => {
                            trace!("📖 Read register {} = {:?}", stringify!($name), self.$name);
                            Ok(self.$name as u64)
                        }
                    )*
                    _ => {
                        return Err(anyhow::anyhow!("Unknown register ID: 0x{:X}", reg_id));
                    }
                }
            }
            
            /// Get register name by ID
            pub fn get_name(&self, reg_id: u32) -> Option<&'static str> {
                match reg_id {
                    $(
                        $id => Some(stringify!($name)),
                    )*
                    _ => None,
                }
            }
        }
        
        impl Default for RegisterValues {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

// Define the actual Xenos GPU registers
define_registers! {
    // Context registers for viewport and scissor
    PA_SC_VIEWPORT_OFFSET_X: u32 = 0x2000,
    PA_SC_VIEWPORT_OFFSET_Y: u32 = 0x2001,
    PA_SC_VIEWPORT_SCALE_X: u32 = 0x2002,
    PA_SC_VIEWPORT_SCALE_Y: u32 = 0x2003,
    PA_SC_VIEWPORT_MIN_X: u32 = 0x2004,
    PA_SC_VIEWPORT_MIN_Y: u32 = 0x2005,
    PA_SC_VIEWPORT_MAX_X: u32 = 0x2006,
    PA_SC_VIEWPORT_MAX_Y: u32 = 0x2007,
    
    // Scissor registers
    PA_SC_SCISSOR_OFFSET: u32 = 0x2008,
    PA_SC_SCISSOR_LEFT: u32 = 0x2009,
    PA_SC_SCISSOR_TOP: u32 = 0x200A,
    PA_SC_SCISSOR_RIGHT: u32 = 0x200B,
    PA_SC_SCISSOR_BOTTOM: u32 = 0x200C,
    
    // Depth/stencil control
    PA_SC_MODE_CNTL: u32 = 0x200D,
    PA_SC_AA_MASK: u32 = 0x200E,
    
    // Color target control
    CB_COLOR0_BASE: u64 = 0x3000,
    CB_COLOR0_FORMAT: u32 = 0x3001,
    CB_COLOR0_PITCH: u32 = 0x3002,
    CB_COLOR0_SLICE: u32 = 0x3003,
    CB_COLOR0_INFO: u32 = 0x3004,
    
    // Vertex shader control
    SQ_VTX_BASE_VTX_LOC: u32 = 0x4000,
    SQ_VTX_START_INST_LOC: u32 = 0x4001,
    SQ_VTX_NUM_INSTANCES: u32 = 0x4002,
    
    // Pixel shader control
    SQ_PS_PROGRAM_CNTL: u32 = 0x5000,
    SQ_PS_PROGRAM_BASE: u64 = 0x5001,
    SQ_PS_PROGRAM_SIZE: u32 = 0x5002,
}

/// Register access validation
pub struct RegisterValidator;

impl RegisterValidator {
    /// Validate that a register write is within bounds
    pub fn validate_write(reg_id: u32, value: u64) -> Result<()> {
        // ASSUMPTION: Basic bounds checking for register values
        // In a real implementation, we'd have per-register validation rules
        
        match reg_id {
            // Viewport registers should be reasonable screen coordinates
            PA_SC_VIEWPORT_OFFSET_X | PA_SC_VIEWPORT_OFFSET_Y => {
                if value > 0xFFFF {
                    return Err(anyhow!("Viewport offset too large: 0x{:X}", value));
                }
            }
            
            // Scale registers should be reasonable
            PA_SC_VIEWPORT_SCALE_X | PA_SC_VIEWPORT_SCALE_Y => {
                if value > 0x7FFFFFFF {
                    return Err(anyhow!("Viewport scale too large: 0x{:X}", value));
                }
            }
            
            // Format registers should be valid enum values
            CB_COLOR0_FORMAT => {
                if value > 0xFF {
                    return Err(anyhow!("Invalid color format: 0x{:X}", value));
                }
            }
            
            // Base addresses should be aligned
            CB_COLOR0_BASE | SQ_PS_PROGRAM_BASE => {
                if value & 0xFFF != 0 {
                    return Err(anyhow!("Base address not 4K aligned: 0x{:X}", value));
                }
            }
            
            _ => {
                // ASSUMPTION: Unknown registers are allowed but logged
                trace!("⚠️ Writing to unknown register 0x{:X} = 0x{:X}", reg_id, value);
            }
        }
        
        Ok(())
    }
}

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
}

impl ColorFormat {
    /// Get bytes per pixel for this format
    pub fn bytes_per_pixel(&self) -> u32 {
        match self {
            ColorFormat::A8R8G8B8 => 4,
            ColorFormat::G16R16F => 4,
            ColorFormat::X16F => 2,
            ColorFormat::D24S8 => 4,
        }
    }
    
    /// Check if format supports alpha
    pub fn has_alpha(&self) -> bool {
        matches!(self, ColorFormat::A8R8G8B8)
    }
    
    /// Check if format is depth/stencil
    pub fn is_depth_stencil(&self) -> bool {
        matches!(self, ColorFormat::D24S8)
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
            _ => Err(anyhow!("Unknown color format: 0x{:X}", value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_register_creation() {
        let regs = RegisterValues::new();
        assert_eq!(regs.PA_SC_VIEWPORT_OFFSET_X, 0);
        assert_eq!(regs.CB_COLOR0_BASE, 0);
    }
    
    #[test]
    fn test_register_write_read() {
        let mut regs = RegisterValues::new();
        
        // Write a register
        regs.write(PA_SC_VIEWPORT_OFFSET_X, 100).unwrap();
        assert_eq!(regs.PA_SC_VIEWPORT_OFFSET_X, 100);
        
        // Read the register
        let value = regs.read(PA_SC_VIEWPORT_OFFSET_X).unwrap();
        assert_eq!(value, 100);
    }
    
    #[test]
    fn test_register_validation() {
        // Valid write
        RegisterValidator::validate_write(PA_SC_VIEWPORT_OFFSET_X, 100).unwrap();
        
        // Invalid write (too large)
        RegisterValidator::validate_write(PA_SC_VIEWPORT_OFFSET_X, 0x10000).unwrap_err();
    }
    
    #[test]
    fn test_color_format_conversion() {
        let format = ColorFormat::try_from(0x00).unwrap();
        assert_eq!(format, ColorFormat::A8R8G8B8);
        assert_eq!(format.bytes_per_pixel(), 4);
        assert!(format.has_alpha());
        assert!(!format.is_depth_stencil());
    }
    
    #[test]
    fn test_unknown_register() {
        let mut regs = RegisterValues::new();
        
        // Writing to unknown register should fail
        regs.write(0x9999, 123).unwrap_err();
        
        // Reading from unknown register should fail
        regs.read(0x9999).unwrap_err();
    }
} 