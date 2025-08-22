//! GPU state management for Xenos GPU
//! 
//! This module manages the GPU state including registers, vertex resources,
//! and other configuration that affects rendering.

use anyhow::Result;
use log::{info, trace, warn};
use crate::gpu::xenos::{
    regs::{RegisterValues, RegisterValidator, ColorFormat},
    pm4::{SetContextRegPacket, SetAluConstPacket, SetVtxResourcePacket, SetVtxCntlPacket},
};

/// GPU state and configuration
#[derive(Debug)]
pub struct GpuState {
    /// Register values
    pub registers: RegisterValues,
    /// ALU constants
    pub alu_constants: Vec<[f32; 4]>,
    /// Boolean constants
    pub bool_constants: Vec<bool>,
    /// Vertex resources
    pub vertex_resources: Vec<Option<VtxResource>>,
    /// Vertex control settings
    pub vertex_control: VertexControl,
    /// Viewport settings
    pub viewport: Viewport,
    /// Scissor settings
    pub scissor: Scissor,
    /// Color target settings
    pub color_target: ColorTarget,
    /// Depth/stencil settings
    pub depth_stencil: DepthStencil,
    /// Texture resources by ID
    pub textures: Vec<Option<crate::gpu::xenos::pm4::TextureResourceDescriptor>>,
    /// Sampler states by ID
    pub samplers: Vec<Option<SamplerStateDesc>>,
    /// Current blend state
    pub blend_state: Option<BlendStateDesc>,
    /// Current depth/stencil state
    pub depth_stencil_state: Option<DepthStencilStateDesc>,
    /// Shader programs [VS, PS]
    pub shader_programs: [Option<ShaderProgramDesc>; 2],
}

/// Vertex resource descriptor
#[derive(Debug, Clone)]
pub struct VtxResource {
    /// Base address in guest memory
    pub base_address: u64,
    /// Resource size in bytes
    pub size: u32,
    /// Vertex stride in bytes
    pub stride: u32,
    /// Format information
    pub format: u32,
    /// Resource ID
    pub id: u32,
}

/// Vertex control settings
#[derive(Debug, Clone)]
pub struct VertexControl {
    /// Control flags
    pub flags: u32,
    /// Vertex count
    pub vertex_count: u32,
    /// Instance count
    pub instance_count: u32,
}

/// Viewport settings
#[derive(Debug, Clone)]
pub struct Viewport {
    /// Offset X
    pub offset_x: f32,
    /// Offset Y
    pub offset_y: f32,
    /// Scale X
    pub scale_x: f32,
    /// Scale Y
    pub scale_y: f32,
    /// Min X
    pub min_x: f32,
    /// Min Y
    pub min_y: f32,
    /// Max X
    pub max_x: f32,
    /// Max Y
    pub max_y: f32,
}

/// Scissor settings
#[derive(Debug, Clone)]
pub struct Scissor {
    /// Offset
    pub offset: u32,
    /// Left edge
    pub left: u32,
    /// Top edge
    pub top: u32,
    /// Right edge
    pub right: u32,
    /// Bottom edge
    pub bottom: u32,
}

/// Color target settings
#[derive(Debug, Clone)]
pub struct ColorTarget {
    /// Base address
    pub base_address: u64,
    /// Format
    pub format: ColorFormat,
    /// Pitch in bytes
    pub pitch: u32,
    /// Slice information
    pub slice: u32,
    /// Additional info
    pub info: u32,
}

/// Depth/stencil settings
#[derive(Debug, Clone)]
pub struct DepthStencil {
    /// Mode control
    pub mode_control: u32,
    /// Anti-aliasing mask
    pub aa_mask: u32,
    /// Depth test enabled
    pub depth_test_enabled: bool,
    /// Stencil test enabled
    pub stencil_test_enabled: bool,
}

/// Sampler state description (stored from packets)
#[derive(Debug, Clone, PartialEq)]
pub struct SamplerStateDesc {
    pub sampler_id: u32,
    pub filter_mode: u32,
    pub address_u: u32,
    pub address_v: u32,
    pub address_w: u32,
    pub border_color: [f32; 4],
}

/// Blend state description (stored from packets)
#[derive(Debug, Clone, PartialEq)]
pub struct BlendStateDesc {
    pub state_id: u32,
    pub src_blend: u32,
    pub dst_blend: u32,
    pub blend_op: u32,
    pub alpha_blend_op: u32,
    pub blend_enable: u32,
}

/// Depth/stencil state description (stored from packets)
#[derive(Debug, Clone, PartialEq)]
pub struct DepthStencilStateDesc {
    pub state_id: u32,
    pub depth_func: u32,
    pub depth_write_enable: u32,
    pub stencil_func: u32,
    pub stencil_ref: u32,
    pub stencil_mask: u32,
}

/// Shader program description (stored from packets)
#[derive(Debug, Clone, PartialEq)]
pub struct ShaderProgramDesc {
    pub shader_type: u32, // 0=VS, 1=PS
    pub program_base: u64,
    pub program_size: u32,
    pub constants_base: u64,
}

impl GpuState {
    /// Create new GPU state
    pub fn new() -> Self {
        Self {
            registers: RegisterValues::new(),
            alu_constants: vec![[0.0; 4]; 256], // 256 ALU constants
            bool_constants: vec![false; 32],     // 32 boolean constants
            vertex_resources: vec![None; 16],    // 16 vertex resources
            vertex_control: VertexControl::default(),
            viewport: Viewport::default(),
            scissor: Scissor::default(),
            color_target: ColorTarget::default(),
            depth_stencil: DepthStencil::default(),
            textures: Vec::new(),
            samplers: Vec::new(),
            blend_state: None,
            depth_stencil_state: None,
            shader_programs: [None, None],
        }
    }
    
    /// Write context register
    pub fn write_context_register(&mut self, packet: SetContextRegPacket) -> Result<()> {
        info!("📝 Writing {} context registers starting at 0x{:X}", 
              packet.count, packet.first_reg);
        
        for (i, &value) in packet.values.iter().enumerate() {
            let reg_id = packet.first_reg + i as u32;
            
            // Validate the write
            RegisterValidator::validate_write(reg_id, value as u64)?;
            
            // Write to register storage
            self.registers.write(reg_id, value as u64)?;
            
            // Update derived state
            self.update_derived_state(reg_id, value)?;
        }
        
        Ok(())
    }
    
    /// Write ALU constant
    pub fn write_alu_constant(&mut self, packet: SetAluConstPacket) -> Result<()> {
        info!("📝 Writing {} ALU constants starting at {}", 
              packet.count, packet.first_const);
        
        for (i, &value) in packet.values.iter().enumerate() {
            let const_id = packet.first_const + i as u32;
            
            if const_id < self.alu_constants.len() as u32 {
                self.alu_constants[const_id as usize] = value;
                trace!("📝 ALU constant {} = {:?}", const_id, value);
            } else {
                warn!("⚠️ ALU constant ID {} out of range", const_id);
            }
        }
        
        Ok(())
    }
    
    /// Set vertex resource
    pub fn set_vertex_resource(&mut self, packet: SetVtxResourcePacket) -> Result<()> {
        let resource_id = packet.resource_id as usize;
        
        if resource_id < self.vertex_resources.len() {
            let resource = VtxResource {
                base_address: packet.descriptor.base_address,
                size: packet.descriptor.size,
                stride: packet.descriptor.stride,
                format: packet.descriptor.format,
                id: packet.resource_id,
            };
            
            self.vertex_resources[resource_id] = Some(resource);
            
            info!("📝 Set vertex resource {}: base=0x{:X}, size={}, stride={}", 
                  resource_id, packet.descriptor.base_address, 
                  packet.descriptor.size, packet.descriptor.stride);
        } else {
            warn!("⚠️ Vertex resource ID {} out of range", resource_id);
        }
        
        Ok(())
    }
    
    /// Set vertex control
    pub fn set_vertex_control(&mut self, packet: SetVtxCntlPacket) -> Result<()> {
        self.vertex_control = VertexControl {
            flags: packet.flags,
            vertex_count: packet.vertex_count,
            instance_count: packet.instance_count,
        };
        
        info!("📝 Set vertex control: flags=0x{:X}, vertices={}, instances={}", 
              packet.flags, packet.vertex_count, packet.instance_count);
        
        Ok(())
    }
    
    /// Update derived state based on register write
    fn update_derived_state(&mut self, reg_id: u32, value: u32) -> Result<()> {
        use crate::gpu::xenos::regs::*;
        
        match reg_id {
            // Viewport registers
            PA_SC_VIEWPORT_OFFSET_X => {
                self.viewport.offset_x = value as f32;
            }
            PA_SC_VIEWPORT_OFFSET_Y => {
                self.viewport.offset_y = value as f32;
            }
            PA_SC_VIEWPORT_SCALE_X => {
                self.viewport.scale_x = f32::from_bits(value);
            }
            PA_SC_VIEWPORT_SCALE_Y => {
                self.viewport.scale_y = f32::from_bits(value);
            }
            PA_SC_VIEWPORT_MIN_X => {
                self.viewport.min_x = f32::from_bits(value);
            }
            PA_SC_VIEWPORT_MIN_Y => {
                self.viewport.min_y = f32::from_bits(value);
            }
            PA_SC_VIEWPORT_MAX_X => {
                self.viewport.max_x = f32::from_bits(value);
            }
            PA_SC_VIEWPORT_MAX_Y => {
                self.viewport.max_y = f32::from_bits(value);
            }
            
            // Scissor registers
            PA_SC_SCISSOR_OFFSET => {
                self.scissor.offset = value;
            }
            PA_SC_SCISSOR_LEFT => {
                self.scissor.left = value;
            }
            PA_SC_SCISSOR_TOP => {
                self.scissor.top = value;
            }
            PA_SC_SCISSOR_RIGHT => {
                self.scissor.right = value;
            }
            PA_SC_SCISSOR_BOTTOM => {
                self.scissor.bottom = value;
            }
            
            // Color target registers
            CB_COLOR0_BASE => {
                // ASSUMPTION: We only handle the lower 32 bits for now
                // In a real implementation, this would be a 64-bit register
                self.color_target.base_address = value as u64;
            }
            CB_COLOR0_FORMAT => {
                self.color_target.format = ColorFormat::try_from(value)?;
            }
            CB_COLOR0_PITCH => {
                self.color_target.pitch = value;
            }
            CB_COLOR0_SLICE => {
                self.color_target.slice = value;
            }
            CB_COLOR0_INFO => {
                self.color_target.info = value;
            }
            
            // Depth/stencil registers
            PA_SC_MODE_CNTL => {
                self.depth_stencil.mode_control = value;
                self.depth_stencil.depth_test_enabled = (value & 0x1) != 0;
                self.depth_stencil.stencil_test_enabled = (value & 0x2) != 0;
            }
            PA_SC_AA_MASK => {
                self.depth_stencil.aa_mask = value;
            }
            
            _ => {
                // Unknown register - this is fine
                trace!("📝 Unknown register 0x{:X} = 0x{:X}", reg_id, value);
            }
        }
        
        Ok(())
    }
    
    /// Get viewport dimensions
    pub fn get_viewport_dimensions(&self) -> (u32, u32) {
        let width = ((self.viewport.max_x - self.viewport.min_x) * self.viewport.scale_x) as u32;
        let height = ((self.viewport.max_y - self.viewport.min_y) * self.viewport.scale_y) as u32;
        (width, height)
    }
    
    /// Get scissor dimensions
    pub fn get_scissor_dimensions(&self) -> (u32, u32) {
        let width = self.scissor.right - self.scissor.left;
        let height = self.scissor.bottom - self.scissor.top;
        (width, height)
    }
    
    /// Check if a pixel is within scissor bounds
    pub fn is_pixel_scissored(&self, x: i32, y: i32) -> bool {
        let x = x as u32;
        let y = y as u32;
        
        x < self.scissor.left || x >= self.scissor.right ||
        y < self.scissor.top || y >= self.scissor.bottom
    }
    
    /// Get color target format
    pub fn get_color_format(&self) -> ColorFormat {
        self.color_target.format
    }
    
    /// Get color target pitch
    pub fn get_color_pitch(&self) -> u32 {
        self.color_target.pitch
    }
    
    /// Set texture resource - NEW
    pub fn set_texture_resource(&mut self, packet: crate::gpu::xenos::pm4::SetTextureResourcePacket) -> Result<()> {
        let id = packet.resource_id as usize;
        if id >= self.textures.len() {
            self.textures.resize(id + 1, None);
        }
        self.textures[id] = Some(packet.descriptor.clone());
        info!(
            "🖼️ Set texture resource {}: base=0x{:X}, size={}x{}x{}, format=0x{:X}, pitch={}, tiling={}",
            packet.resource_id,
            packet.descriptor.base_address,
            packet.descriptor.width,
            packet.descriptor.height,
            packet.descriptor.depth,
            packet.descriptor.format,
            packet.descriptor.pitch,
            packet.descriptor.tiling
        );
        Ok(())
    }
    
    /// Set blend state - NEW
    pub fn set_blend_state(&mut self, packet: crate::gpu::xenos::pm4::SetBlendStatePacket) -> Result<()> {
        self.blend_state = Some(BlendStateDesc {
            state_id: packet.state_id,
            src_blend: packet.src_blend,
            dst_blend: packet.dst_blend,
            blend_op: packet.blend_op,
            alpha_blend_op: packet.alpha_blend_op,
            blend_enable: packet.blend_enable,
        });
        info!(
            "🎨 Set blend state {}: src={}, dst={}, op={}, alpha_op={}, enable={}",
            packet.state_id,
            packet.src_blend,
            packet.dst_blend,
            packet.blend_op,
            packet.alpha_blend_op,
            packet.blend_enable
        );
        Ok(())
    }
    
    /// Set depth stencil state - NEW
    pub fn set_depth_stencil_state(&mut self, packet: crate::gpu::xenos::pm4::SetDepthStencilStatePacket) -> Result<()> {
        self.depth_stencil_state = Some(DepthStencilStateDesc {
            state_id: packet.state_id,
            depth_func: packet.depth_func,
            depth_write_enable: packet.depth_write_enable,
            stencil_func: packet.stencil_func,
            stencil_ref: packet.stencil_ref,
            stencil_mask: packet.stencil_mask,
        });
        info!(
            "🔍 Set depth stencil state {}: depth_func={}, depth_write={}, stencil_func={}, ref={}, mask={}",
            packet.state_id,
            packet.depth_func,
            packet.depth_write_enable,
            packet.stencil_func,
            packet.stencil_ref,
            packet.stencil_mask
        );
        Ok(())
    }
    
    /// Set sampler state - NEW
    pub fn set_sampler_state(&mut self, packet: crate::gpu::xenos::pm4::SetSamplerStatePacket) -> Result<()> {
        let id = packet.sampler_id as usize;
        if id >= self.samplers.len() {
            self.samplers.resize(id + 1, None);
        }
        self.samplers[id] = Some(SamplerStateDesc {
            sampler_id: packet.sampler_id,
            filter_mode: packet.filter_mode,
            address_u: packet.address_u,
            address_v: packet.address_v,
            address_w: packet.address_w,
            border_color: packet.border_color,
        });
        info!(
            "🔧 Set sampler state {}: filter={}, addr_u={}, addr_v={}, addr_w={}",
            packet.sampler_id,
            packet.filter_mode,
            packet.address_u,
            packet.address_v,
            packet.address_w
        );
        Ok(())
    }
    
    /// Set shader program - NEW
    pub fn set_shader_program(&mut self, packet: crate::gpu::xenos::pm4::SetShaderProgramPacket) -> Result<()> {
        let desc = ShaderProgramDesc {
            shader_type: packet.shader_type,
            program_base: packet.program_base,
            program_size: packet.program_size,
            constants_base: packet.constants_base,
        };
        let slot = match packet.shader_type { 0 => 0, 1 => 1, _ => 0 };
        self.shader_programs[slot] = Some(desc);
        info!(
            "⚡ Set shader program {}: base=0x{:X}, size={}, constants=0x{:X}",
            packet.shader_type,
            packet.program_base,
            packet.program_size,
            packet.constants_base
        );
        Ok(())
    }
    
    /// Set viewport - NEW
    pub fn set_viewport(&mut self, packet: crate::gpu::xenos::pm4::SetViewportPacket) -> Result<()> {
        self.viewport = Viewport {
            offset_x: packet.x_offset,
            offset_y: packet.y_offset,
            scale_x: packet.width,
            scale_y: packet.height,
            min_x: packet.x_offset,
            min_y: packet.y_offset,
            max_x: packet.x_offset + packet.width,
            max_y: packet.y_offset + packet.height,
        };
        
        info!("📐 Set viewport: offset=({}, {}), size=({}, {}), depth=[{}, {}]", 
              packet.x_offset, packet.y_offset, packet.width, packet.height, 
              packet.min_depth, packet.max_depth);
        
        Ok(())
    }
    
    /// Set scissor rect - NEW
    pub fn set_scissor_rect(&mut self, packet: crate::gpu::xenos::pm4::SetScissorRectPacket) -> Result<()> {
        self.scissor = Scissor {
            offset: 0,
            left: packet.x_offset,
            top: packet.y_offset,
            right: packet.x_offset + packet.width,
            bottom: packet.y_offset + packet.height,
        };
        
        info!("✂️ Set scissor rect: offset=({}, {}), size=({}, {})", 
              packet.x_offset, packet.y_offset, packet.width, packet.height);
        
        Ok(())
    }
    
    /// Create a vertex shader interpreter from stored program
    pub fn create_vertex_shader(&self) -> Result<Option<crate::gpu::xenos::shader::ShaderInterpreter>> {
        if let Some(_program) = &self.shader_programs[0] {
            let mut interpreter = crate::gpu::xenos::shader::ShaderInterpreter::new();
            
            // TODO: Load actual shader program from memory at program.program_base
            // For now, create a functional vertex shader that transforms positions and colors
            let vertex_shader_code = vec![
                // Instruction 1: MOV position (input 0 -> output 0)
                0x01, // MOV instruction
                0x00, // Destination: output register 0 (position)
                0x00, // Source: input register 0 (position)
                0x00, // Unused
                0x00, // Unused
                0x00, 0x00, 0x00, // Immediate (unused)
                
                // Instruction 2: MOV color (input 1 -> output 1)  
                0x01, // MOV instruction
                0x01, // Destination: output register 1 (color)
                0x01, // Source: input register 1 (color)
                0x00, // Unused
                0x00, // Unused
                0x00, 0x00, 0x00, // Immediate (unused)
                
                // Instruction 3: ADD position.w + 1.0 (for perspective divide)
                0x02, // ADD instruction
                0x02, // Destination: output register 2 (w component)
                0x00, // Source 0: input register 0 (position)
                0x03, // Source 1: constant register 3 (1.0)
                0x00, // Unused
                0x00, 0x80, 0x3F, // Immediate: 1.0f32 in little-endian
            ];
            interpreter.load_program(&vertex_shader_code)?;
            
            // Load constants if available
            if !self.alu_constants.is_empty() {
                interpreter.load_constants(self.alu_constants.clone())?;
            } else {
                // Add default constants for our enhanced shaders
                let default_constants = vec![
                    [0.0, 0.0, 0.0, 0.0], // Constant 0: Zero
                    [1.0, 1.0, 1.0, 1.0], // Constant 1: One
                    [0.5, 0.5, 0.5, 0.5], // Constant 2: Half
                    [1.2, 1.2, 1.2, 1.2], // Constant 3: Brightness multiplier
                ];
                interpreter.load_constants(default_constants)?;
            }
            
            Ok(Some(interpreter))
        } else {
            Ok(None)
        }
    }
    
    /// Create a pixel shader interpreter from stored program
    pub fn create_pixel_shader(&self) -> Result<Option<crate::gpu::xenos::shader::ShaderInterpreter>> {
        if let Some(_program) = &self.shader_programs[1] {
            let mut interpreter = crate::gpu::xenos::shader::ShaderInterpreter::new();
            
            // TODO: Load actual shader program from memory at program.program_base
            // For now, create a functional pixel shader that processes colors and textures
            let pixel_shader_code = vec![
                // Instruction 1: MOV interpolated color (input 1 -> temp 0)
                0x01, // MOV instruction
                0x10, // Destination: temp register 0
                0x01, // Source: input register 1 (interpolated color)
                0x00, // Unused
                0x00, // Unused
                0x00, 0x00, 0x00, // Immediate (unused)
                
                // Instruction 2: MUL color * 1.2 (brighten the color)
                0x04, // MUL instruction
                0x11, // Destination: temp register 1
                0x10, // Source 0: temp register 0 (color)
                0x03, // Source 1: constant register 3 (1.2)
                0x00, // Unused
                0x9A, 0x99, 0x99, // Immediate: 1.2f32 in little-endian
                
                // Instruction 3: SAT (saturate to 0.0-1.0 range)
                0x1F, // SAT instruction
                0x11, // Destination: temp register 1
                0x11, // Source: temp register 1
                0x00, // Unused
                0x00, // Unused
                0x00, 0x00, 0x00, // Immediate (unused)
                
                // Instruction 4: MOV final color (temp 1 -> output 1)
                0x01, // MOV instruction
                0x01, // Destination: output register 1 (color)
                0x11, // Source: temp register 1 (processed color)
                0x00, // Unused
                0x00, // Unused
                0x00, 0x00, 0x00, // Immediate (unused)
            ];
            interpreter.load_program(&pixel_shader_code)?;
            
            Ok(Some(interpreter))
        } else {
            Ok(None)
        }
    }
    
    /// Get texture resource by ID
    pub fn get_texture(&self, texture_id: u32) -> Option<&crate::gpu::xenos::pm4::TextureResourceDescriptor> {
        let id = texture_id as usize;
        if id < self.textures.len() {
            self.textures[id].as_ref()
        } else {
            None
        }
    }

    /// Get vertex resource by stream ID
    pub fn get_vtx_resource(&self, stream_id: u32) -> Option<&VtxResource> {
        self.vertex_resources.get(stream_id as usize).and_then(|v| v.as_ref())
    }

    /// Get sampler state by ID
    pub fn get_sampler(&self, sampler_id: u32) -> Option<&SamplerStateDesc> {
        let id = sampler_id as usize;
        if id < self.samplers.len() {
            self.samplers[id].as_ref()
        } else {
            None
        }
    }
    
    /// Get current blend state
    pub fn get_blend_state(&self) -> Option<&BlendStateDesc> {
        self.blend_state.as_ref()
    }
    
    /// Get current depth-stencil state
    pub fn get_depth_stencil_state(&self) -> Option<&DepthStencilStateDesc> {
        self.depth_stencil_state.as_ref()
    }
}

impl Default for VertexControl {
    fn default() -> Self {
        Self {
            flags: 0,
            vertex_count: 0,
            instance_count: 1,
        }
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            min_x: -1.0,
            min_y: -1.0,
            max_x: 1.0,
            max_y: 1.0,
        }
    }
}

impl Default for Scissor {
    fn default() -> Self {
        Self {
            offset: 0,
            left: 0,
            top: 0,
            right: 640,  // Default 640x480
            bottom: 480,
        }
    }
}

impl Default for ColorTarget {
    fn default() -> Self {
        Self {
            base_address: 0,
            format: ColorFormat::A8R8G8B8,
            pitch: 640 * 4, // Default 640x480 RGBA8
            slice: 0,
            info: 0,
        }
    }
}

impl Default for DepthStencil {
    fn default() -> Self {
        Self {
            mode_control: 0,
            aa_mask: 0,
            depth_test_enabled: true,
            stencil_test_enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::xenos::pm4::{SetContextRegPacket, SetAluConstPacket, SetVtxResourcePacket};
    
    #[test]
    fn test_gpu_state_creation() {
        let state = GpuState::new();
        assert_eq!(state.alu_constants.len(), 256);
        assert_eq!(state.bool_constants.len(), 32);
        assert_eq!(state.vertex_resources.len(), 16);
    }
    
    #[test]
    fn test_write_context_register() {
        let mut state = GpuState::new();
        
        let packet = SetContextRegPacket {
            first_reg: 0x2000, // PA_SC_VIEWPORT_OFFSET_X
            count: 2,
            values: vec![100, 200],
        };
        
        state.write_context_register(packet).unwrap();
        
        assert_eq!(state.viewport.offset_x, 100.0);
        assert_eq!(state.viewport.offset_y, 200.0);
    }
    
    #[test]
    fn test_write_alu_constant() {
        let mut state = GpuState::new();
        
        let packet = SetAluConstPacket {
            first_const: 0,
            count: 1,
            values: vec![[1.0, 2.0, 3.0, 4.0]],
        };
        
        state.write_alu_constant(packet).unwrap();
        
        assert_eq!(state.alu_constants[0], [1.0, 2.0, 3.0, 4.0]);
    }
    
    #[test]
    fn test_set_vertex_resource() {
        let mut state = GpuState::new();
        
        let packet = SetVtxResourcePacket {
            resource_id: 0,
            descriptor: crate::gpu::xenos::pm4::VtxResourceDescriptor {
                base_address: 0x1000,
                size: 1024,
                stride: 16,
                format: 0,
            },
        };
        
        state.set_vertex_resource(packet).unwrap();
        
        let resource = state.vertex_resources[0].as_ref().unwrap();
        assert_eq!(resource.base_address, 0x1000);
        assert_eq!(resource.size, 1024);
        assert_eq!(resource.stride, 16);
    }
    
    #[test]
    fn test_viewport_dimensions() {
        let mut state = GpuState::new();
        
        // Set viewport to 640x480
        state.viewport.min_x = 0.0;
        state.viewport.max_x = 640.0;
        state.viewport.min_y = 0.0;
        state.viewport.max_y = 480.0;
        state.viewport.scale_x = 1.0;
        state.viewport.scale_y = 1.0;
        
        let (width, height) = state.get_viewport_dimensions();
        assert_eq!(width, 640);
        assert_eq!(height, 480);
    }
    
    #[test]
    fn test_scissor_bounds() {
        let mut state = GpuState::new();
        
        // Set scissor to 100x100 at (50, 50)
        state.scissor.left = 50;
        state.scissor.top = 50;
        state.scissor.right = 150;
        state.scissor.bottom = 150;
        
        // Test pixels inside scissor
        assert!(!state.is_pixel_scissored(75, 75));
        
        // Test pixels outside scissor
        assert!(state.is_pixel_scissored(25, 75));  // Left
        assert!(state.is_pixel_scissored(175, 75)); // Right
        assert!(state.is_pixel_scissored(75, 25));  // Top
        assert!(state.is_pixel_scissored(75, 175)); // Bottom
    }
} 