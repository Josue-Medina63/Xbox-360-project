//! PM4 command packet decoder for Xenos GPU
//! 
//! This module implements the PM4 (Packet Manager 4) command packet system
//! used by the Xbox 360 GPU for command processing.

use anyhow::{Result, anyhow};
use log::{info, trace, warn};
use byteorder::{BigEndian, ReadBytesExt};
use std::io::Cursor;

/// PM4 packet types
#[derive(Debug, Clone, PartialEq)]
pub enum Pm4Packet {
    /// Set context register (Type 3)
    SetContextReg(SetContextRegPacket),
    /// Set ALU constant (Type 3)
    SetAluConst(SetAluConstPacket),
    /// Set boolean constant (Type 3) - ignored in this slice
    SetBoolConst(SetBoolConstPacket),
    /// Set vertex resource (Type 3)
    SetVtxResource(SetVtxResourcePacket),
    /// Set vertex control (Type 3)
    SetVtxCntl(SetVtxCntlPacket),
    /// Draw indexed (Type 3)
    DrawIndx(DrawIndxPacket),
    /// Set texture resource (Type 3) - NEW
    SetTextureResource(SetTextureResourcePacket),
    /// Set blend state (Type 3) - NEW
    SetBlendState(SetBlendStatePacket),
    /// Set depth stencil state (Type 3) - NEW
    SetDepthStencilState(SetDepthStencilStatePacket),
    /// Set sampler state (Type 3) - NEW
    SetSamplerState(SetSamplerStatePacket),
    /// Set shader program (Type 3) - NEW
    SetShaderProgram(SetShaderProgramPacket),
    /// Clear render target (Type 3) - NEW
    ClearRenderTarget(ClearRenderTargetPacket),
    /// Set viewport (Type 3) - NEW
    SetViewport(SetViewportPacket),
    /// Set scissor rect (Type 3) - NEW
    SetScissorRect(SetScissorRectPacket),
    /// Draw indexed instanced (Type 3) - NEW
    DrawIndxInstanced(DrawIndxInstancedPacket),
    /// Draw auto (Type 3) - NEW
    DrawAuto(DrawAutoPacket),
    /// Wait for idle (Type 3) - NEW
    WaitForIdle(WaitForIdlePacket),
    /// Unknown packet type
    Unknown { packet_type: u8, data: Vec<u8> },
}

/// PM4 packet header
#[derive(Debug, Clone)]
pub struct Pm4Header {
    /// Packet type (0-3)
    pub packet_type: u8,
    /// Packet size in DWORDs (32-bit words)
    pub size: u16,
    /// Packet opcode
    pub opcode: u8,
    /// Reserved field
    pub reserved: u8,
}

impl Pm4Header {
    /// Parse header from 32-bit value
    pub fn from_u32(value: u32) -> Self {
        Self {
            packet_type: ((value >> 30) & 0x3) as u8,
            size: ((value >> 16) & 0x3FFF) as u16,
            opcode: ((value >> 8) & 0xFF) as u8,
            reserved: (value & 0xFF) as u8,
        }
    }
    
    /// Get total packet size in bytes
    pub fn total_size_bytes(&self) -> usize {
        (self.size as usize + 1) * 4 // +1 for header, *4 for DWORDs
    }
}

/// Set context register packet
#[derive(Debug, Clone, PartialEq)]
pub struct SetContextRegPacket {
    /// First register ID
    pub first_reg: u32,
    /// Number of registers to set
    pub count: u32,
    /// Register values
    pub values: Vec<u32>,
}

/// Set ALU constant packet
#[derive(Debug, Clone, PartialEq)]
pub struct SetAluConstPacket {
    /// First constant ID
    pub first_const: u32,
    /// Number of constants to set
    pub count: u32,
    /// Constant values (4 floats each)
    pub values: Vec<[f32; 4]>,
}

/// Set boolean constant packet
#[derive(Debug, Clone, PartialEq)]
pub struct SetBoolConstPacket {
    /// First boolean constant ID
    pub first_const: u32,
    /// Number of constants to set
    pub count: u32,
    /// Boolean values
    pub values: Vec<bool>,
}

/// Set vertex resource packet
#[derive(Debug, Clone, PartialEq)]
pub struct SetVtxResourcePacket {
    /// Resource ID
    pub resource_id: u32,
    /// Resource descriptor
    pub descriptor: VtxResourceDescriptor,
}

/// Vertex resource descriptor
#[derive(Debug, Clone, PartialEq)]
pub struct VtxResourceDescriptor {
    /// Base address in guest memory
    pub base_address: u64,
    /// Resource size in bytes
    pub size: u32,
    /// Vertex stride in bytes
    pub stride: u32,
    /// Format information
    pub format: u32,
}

/// Set vertex control packet
#[derive(Debug, Clone, PartialEq)]
pub struct SetVtxCntlPacket {
    /// Vertex control flags
    pub flags: u32,
    /// Vertex count
    pub vertex_count: u32,
    /// Instance count
    pub instance_count: u32,
}

/// Draw indexed packet
#[derive(Debug, Clone, PartialEq)]
pub struct DrawIndxPacket {
    /// Index count
    pub index_count: u32,
    /// Start index
    pub start_index: u32,
    /// Base vertex
    pub base_vertex: u32,
    /// Draw flags
    pub flags: u32,
    /// Index buffer base address
    pub index_base: u64,
    /// Index format (0x1=16-bit, 0x2=32-bit)
    pub index_format: u32,
}

/// Set texture resource packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetTextureResourcePacket {
    /// Texture resource ID
    pub resource_id: u32,
    /// Texture descriptor
    pub descriptor: TextureResourceDescriptor,
}

/// Texture resource descriptor - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct TextureResourceDescriptor {
    /// Base address in guest memory
    pub base_address: u64,
    /// Texture width
    pub width: u32,
    /// Texture height
    pub height: u32,
    /// Texture depth (for 3D textures)
    pub depth: u32,
    /// Mipmap count
    pub mip_count: u32,
    /// Format information
    pub format: u32,
    /// Pitch/stride
    pub pitch: u32,
    /// Tiling mode
    pub tiling: u32,
}

/// Set blend state packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetBlendStatePacket {
    /// Blend state ID
    pub state_id: u32,
    /// Source blend factor
    pub src_blend: u32,
    /// Destination blend factor
    pub dst_blend: u32,
    /// Blend operation
    pub blend_op: u32,
    /// Alpha blend operation
    pub alpha_blend_op: u32,
    /// Blend enable flags
    pub blend_enable: u32,
}

/// Set depth stencil state packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetDepthStencilStatePacket {
    /// Depth stencil state ID
    pub state_id: u32,
    /// Depth test function
    pub depth_func: u32,
    /// Depth write enable
    pub depth_write_enable: u32,
    /// Stencil test function
    pub stencil_func: u32,
    /// Stencil reference value
    pub stencil_ref: u32,
    /// Stencil mask
    pub stencil_mask: u32,
}

/// Set sampler state packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetSamplerStatePacket {
    /// Sampler ID
    pub sampler_id: u32,
    /// Texture filter mode
    pub filter_mode: u32,
    /// Address mode U
    pub address_u: u32,
    /// Address mode V
    pub address_v: u32,
    /// Address mode W
    pub address_w: u32,
    /// Border color
    pub border_color: [f32; 4],
}

/// Set shader program packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetShaderProgramPacket {
    /// Shader type (0=VS, 1=PS)
    pub shader_type: u32,
    /// Shader program base address
    pub program_base: u64,
    /// Shader program size
    pub program_size: u32,
    /// Shader constants base address
    pub constants_base: u64,
}

/// Clear render target packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct ClearRenderTargetPacket {
    /// Clear flags (color, depth, stencil)
    pub clear_flags: u32,
    /// Clear color (RGBA)
    pub clear_color: [f32; 4],
    /// Clear depth value
    pub clear_depth: f32,
    /// Clear stencil value
    pub clear_stencil: u32,
}

/// Set viewport packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetViewportPacket {
    /// Viewport X offset
    pub x_offset: f32,
    /// Viewport Y offset
    pub y_offset: f32,
    /// Viewport width
    pub width: f32,
    /// Viewport height
    pub height: f32,
    /// Minimum depth
    pub min_depth: f32,
    /// Maximum depth
    pub max_depth: f32,
}

/// Set scissor rect packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct SetScissorRectPacket {
    /// Scissor X offset
    pub x_offset: u32,
    /// Scissor Y offset
    pub y_offset: u32,
    /// Scissor width
    pub width: u32,
    /// Scissor height
    pub height: u32,
}

/// Draw indexed instanced packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct DrawIndxInstancedPacket {
    /// Index count
    pub index_count: u32,
    /// Start index
    pub start_index: u32,
    /// Base vertex
    pub base_vertex: u32,
    /// Instance count
    pub instance_count: u32,
    /// Base instance
    pub base_instance: u32,
    /// Draw flags
    pub flags: u32,
}

/// Draw auto packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct DrawAutoPacket {
    /// Draw flags
    pub flags: u32,
    /// Reserved
    pub reserved: u32,
}

/// Wait for idle packet - NEW
#[derive(Debug, Clone, PartialEq)]
pub struct WaitForIdlePacket {
    /// Wait flags
    pub flags: u32,
    /// Reserved
    pub reserved: u32,
}

/// PM4 packet decoder
pub struct Pm4Decoder {
    /// Current position in the command stream
    position: usize,
    /// Command stream data
    data: Vec<u8>,
}

impl Pm4Decoder {
    /// Create a new PM4 decoder
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            position: 0,
            data,
        }
    }
    
    /// Decode the next PM4 packet
    pub fn decode_next(&mut self) -> Result<Option<Pm4Packet>> {
        if self.position >= self.data.len() {
            return Ok(None);
        }
        
        // Ensure we have at least 4 bytes for header
        if self.position + 4 > self.data.len() {
            return Err(anyhow!("Incomplete packet header at position {}", self.position));
        }
        
        // Read header
        let header_data = &self.data[self.position..self.position + 4];
        let header_value = Cursor::new(header_data).read_u32::<BigEndian>()?;
        let header = Pm4Header::from_u32(header_value);
        
        trace!("📦 Decoding PM4 packet: type={}, size={}, opcode=0x{:X}", 
               header.packet_type, header.size, header.opcode);
        
        // Validate packet size
        let total_size = header.total_size_bytes();
        if self.position + total_size > self.data.len() {
            return Err(anyhow!("Packet extends beyond data bounds: position={}, size={}, data_len={}", 
                              self.position, total_size, self.data.len()));
        }
        
        // Parse packet based on type
        let packet = match header.packet_type {
            0 => self.decode_type0_packet(&header)?,
            1 => self.decode_type1_packet(&header)?,
            2 => self.decode_type2_packet(&header)?,
            3 => self.decode_type3_packet(&header)?,
            _ => {
                warn!("❓ Unknown packet type: {}", header.packet_type);
                Pm4Packet::Unknown { 
                    packet_type: header.packet_type, 
                    data: self.data[self.position..self.position + total_size].to_vec() 
                }
            }
        };
        
        // Advance position
        self.position += total_size;
        
        Ok(Some(packet))
    }
    
    /// Decode Type 0 packet (NOP, etc.)
    fn decode_type0_packet(&self, header: &Pm4Header) -> Result<Pm4Packet> {
        // ASSUMPTION: Type 0 packets are mostly NOPs and simple commands
        // In a real implementation, we'd decode specific opcodes
        
        match header.opcode {
            0x00 => {
                trace!("🔄 Type 0: NOP packet");
                Ok(Pm4Packet::Unknown { 
                    packet_type: 0, 
                    data: vec![0; header.total_size_bytes()] 
                })
            }
            _ => {
                trace!("⚠️ Type 0: Unknown opcode 0x{:X}", header.opcode);
                Ok(Pm4Packet::Unknown { 
                    packet_type: 0, 
                    data: vec![0; header.total_size_bytes()] 
                })
            }
        }
    }
    
    /// Decode Type 1 packet (simple commands)
    fn decode_type1_packet(&self, header: &Pm4Header) -> Result<Pm4Packet> {
        // ASSUMPTION: Type 1 packets are simple commands with immediate data
        trace!("⚠️ Type 1: Simple command packet (opcode 0x{:X})", header.opcode);
        
        Ok(Pm4Packet::Unknown { 
            packet_type: 1, 
            data: vec![0; header.total_size_bytes()] 
        })
    }
    
    /// Decode Type 2 packet (complex commands)
    fn decode_type2_packet(&self, header: &Pm4Header) -> Result<Pm4Packet> {
        // ASSUMPTION: Type 2 packets are complex commands
        trace!("⚠️ Type 2: Complex command packet (opcode 0x{:X})", header.opcode);
        
        Ok(Pm4Packet::Unknown { 
            packet_type: 2, 
            data: vec![0; header.total_size_bytes()] 
        })
    }
    
    /// Decode Type 3 packet (register writes and draw commands)
    fn decode_type3_packet(&self, header: &Pm4Header) -> Result<Pm4Packet> {
        let packet_data = &self.data[self.position + 4..self.position + 4 + (header.size as usize * 4)];
        
        match header.opcode {
            0x69 => Ok(self.decode_set_context_reg(packet_data)?),
            0x6A => Ok(self.decode_set_alu_const(packet_data)?),
            0x6B => Ok(self.decode_set_bool_const(packet_data)?),
            0x6C => Ok(self.decode_set_vtx_resource(packet_data)?),
            0x6D => Ok(self.decode_set_vtx_cntl(packet_data)?),
            0x6E => Ok(self.decode_draw_indx(packet_data)?),
            // NEW: Additional packet types for advanced rendering
            0x6F => Ok(self.decode_set_texture_resource(packet_data)?),
            0x70 => Ok(self.decode_set_blend_state(packet_data)?),
            0x71 => Ok(self.decode_set_depth_stencil_state(packet_data)?),
            0x72 => Ok(self.decode_set_sampler_state(packet_data)?),
            0x73 => Ok(self.decode_set_shader_program(packet_data)?),
            0x74 => Ok(self.decode_clear_render_target(packet_data)?),
            0x75 => Ok(self.decode_set_viewport(packet_data)?),
            0x76 => Ok(self.decode_set_scissor_rect(packet_data)?),
            0x77 => Ok(self.decode_draw_indx_instanced(packet_data)?),
            0x78 => Ok(self.decode_draw_auto(packet_data)?),
            0x79 => Ok(self.decode_wait_for_idle(packet_data)?),
            _ => {
                warn!("❓ Type 3: Unknown opcode 0x{:X}", header.opcode);
                Ok(Pm4Packet::Unknown { 
                    packet_type: 3, 
                    data: packet_data.to_vec() 
                })
            }
        }
    }
    
    /// Decode SET_CONTEXT_REG packet
    fn decode_set_context_reg(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 4 {
            return Err(anyhow!("SET_CONTEXT_REG packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let first_reg = cursor.read_u32::<BigEndian>()?;
        
        let mut values = Vec::new();
        while cursor.position() as usize + 4 <= data.len() {
            values.push(cursor.read_u32::<BigEndian>()?);
        }
        
        info!("📝 SET_CONTEXT_REG: first=0x{:X}, values={:?}", first_reg, values);
        
        Ok(Pm4Packet::SetContextReg(SetContextRegPacket {
            first_reg,
            count: values.len() as u32,
            values,
        }))
    }
    
    /// Decode SET_ALU_CONST packet
    fn decode_set_alu_const(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 8 {
            return Err(anyhow!("SET_ALU_CONST packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let first_const = cursor.read_u32::<BigEndian>()?;
        let count = cursor.read_u32::<BigEndian>()?;
        
        let mut values = Vec::new();
        for _ in 0..count {
            if cursor.position() as usize + 16 <= data.len() {
                let mut floats = [0.0f32; 4];
                for i in 0..4 {
                    floats[i] = cursor.read_f32::<BigEndian>()?;
                }
                values.push(floats);
            }
        }
        
        info!("📝 SET_ALU_CONST: first={}, count={}, values={:?}", first_const, count, values);
        
        Ok(Pm4Packet::SetAluConst(SetAluConstPacket {
            first_const,
            count,
            values,
        }))
    }
    
    /// Decode SET_BOOL_CONST packet
    fn decode_set_bool_const(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 8 {
            return Err(anyhow!("SET_BOOL_CONST packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let first_const = cursor.read_u32::<BigEndian>()?;
        let count = cursor.read_u32::<BigEndian>()?;
        
        let mut values = Vec::new();
        for _ in 0..count {
            if cursor.position() as usize + 4 <= data.len() {
                let value = cursor.read_u32::<BigEndian>()?;
                values.push(value != 0);
            }
        }
        
        info!("📝 SET_BOOL_CONST: first={}, count={}, values={:?}", first_const, count, values);
        
        Ok(Pm4Packet::SetBoolConst(SetBoolConstPacket {
            first_const,
            count,
            values,
        }))
    }
    
    /// Decode SET_VTX_RESOURCE packet
    fn decode_set_vtx_resource(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 20 {
            return Err(anyhow!("SET_VTX_RESOURCE packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let resource_id = cursor.read_u32::<BigEndian>()?;
        let base_address = cursor.read_u64::<BigEndian>()?;
        let size = cursor.read_u32::<BigEndian>()?;
        let stride = cursor.read_u32::<BigEndian>()?;
        let format = cursor.read_u32::<BigEndian>()?;
        
        info!("📝 SET_VTX_RESOURCE: id={}, base=0x{:X}, size={}, stride={}, format=0x{:X}", 
              resource_id, base_address, size, stride, format);
        
        Ok(Pm4Packet::SetVtxResource(SetVtxResourcePacket {
            resource_id,
            descriptor: VtxResourceDescriptor {
                base_address,
                size,
                stride,
                format,
            },
        }))
    }
    
    /// Decode SET_VTX_CNTL packet
    fn decode_set_vtx_cntl(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 12 {
            return Err(anyhow!("SET_VTX_CNTL packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let flags = cursor.read_u32::<BigEndian>()?;
        let vertex_count = cursor.read_u32::<BigEndian>()?;
        let instance_count = cursor.read_u32::<BigEndian>()?;
        
        info!("📝 SET_VTX_CNTL: flags=0x{:X}, vertices={}, instances={}", 
              flags, vertex_count, instance_count);
        
        Ok(Pm4Packet::SetVtxCntl(SetVtxCntlPacket {
            flags,
            vertex_count,
            instance_count,
        }))
    }
    
    /// Decode DRAW_INDX packet
    fn decode_draw_indx(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 20 {
            return Err(anyhow!("DRAW_INDX packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let index_count = cursor.read_u32::<BigEndian>()?;
        let start_index = cursor.read_u32::<BigEndian>()?;
        let base_vertex = cursor.read_u32::<BigEndian>()?;
        let flags = cursor.read_u32::<BigEndian>()?;
        
        // Handle both simple (20 bytes) and extended (24 bytes) formats
        let (index_base, index_format) = if data.len() >= 24 {
            let index_base = cursor.read_u64::<BigEndian>()?;
            let index_format = cursor.read_u32::<BigEndian>()?;
            (index_base, index_format)
        } else {
            (0u64, 0x2u32) // Default values for simple format
        };
        
        info!("🎨 DRAW_INDX: indices={}, start={}, base_vertex={}, flags=0x{:X}, base=0x{:X}, format=0x{:X}", 
              index_count, start_index, base_vertex, flags, index_base, index_format);
        
        Ok(Pm4Packet::DrawIndx(DrawIndxPacket {
            index_count,
            start_index,
            base_vertex,
            flags,
            index_base,
            index_format,
        }))
    }
    
    /// Decode SET_TEXTURE_RESOURCE packet - NEW
    fn decode_set_texture_resource(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 40 {
            return Err(anyhow!("SET_TEXTURE_RESOURCE packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let resource_id = cursor.read_u32::<BigEndian>()?;
        let base_address = cursor.read_u64::<BigEndian>()?;
        let width = cursor.read_u32::<BigEndian>()?;
        let height = cursor.read_u32::<BigEndian>()?;
        let depth = cursor.read_u32::<BigEndian>()?;
        let mip_count = cursor.read_u32::<BigEndian>()?;
        let format = cursor.read_u32::<BigEndian>()?;
        let pitch = cursor.read_u32::<BigEndian>()?;
        let tiling = cursor.read_u32::<BigEndian>()?;
        
        info!("🖼️ SET_TEXTURE_RESOURCE: id={}, base=0x{:X}, {}x{}x{}, mips={}, format=0x{:X}, pitch={}, tiling={}", 
              resource_id, base_address, width, height, depth, mip_count, format, pitch, tiling);
        
        Ok(Pm4Packet::SetTextureResource(SetTextureResourcePacket {
            resource_id,
            descriptor: TextureResourceDescriptor {
                base_address,
                width,
                height,
                depth,
                mip_count,
                format,
                pitch,
                tiling,
            },
        }))
    }
    
    /// Decode SET_BLEND_STATE packet - NEW
    fn decode_set_blend_state(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 24 {
            return Err(anyhow!("SET_BLEND_STATE packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let state_id = cursor.read_u32::<BigEndian>()?;
        let src_blend = cursor.read_u32::<BigEndian>()?;
        let dst_blend = cursor.read_u32::<BigEndian>()?;
        let blend_op = cursor.read_u32::<BigEndian>()?;
        let alpha_blend_op = cursor.read_u32::<BigEndian>()?;
        let blend_enable = cursor.read_u32::<BigEndian>()?;
        
        info!("🎨 SET_BLEND_STATE: id={}, src={}, dst={}, op={}, alpha_op={}, enable={}", 
              state_id, src_blend, dst_blend, blend_op, alpha_blend_op, blend_enable);
        
        Ok(Pm4Packet::SetBlendState(SetBlendStatePacket {
            state_id,
            src_blend,
            dst_blend,
            blend_op,
            alpha_blend_op,
            blend_enable,
        }))
    }
    
    /// Decode SET_DEPTH_STENCIL_STATE packet - NEW
    fn decode_set_depth_stencil_state(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 24 {
            return Err(anyhow!("SET_DEPTH_STENCIL_STATE packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let state_id = cursor.read_u32::<BigEndian>()?;
        let depth_func = cursor.read_u32::<BigEndian>()?;
        let depth_write_enable = cursor.read_u32::<BigEndian>()?;
        let stencil_func = cursor.read_u32::<BigEndian>()?;
        let stencil_ref = cursor.read_u32::<BigEndian>()?;
        let stencil_mask = cursor.read_u32::<BigEndian>()?;
        
        info!("🔍 SET_DEPTH_STENCIL_STATE: id={}, depth_func={}, depth_write={}, stencil_func={}, ref={}, mask={}", 
              state_id, depth_func, depth_write_enable, stencil_func, stencil_ref, stencil_mask);
        
        Ok(Pm4Packet::SetDepthStencilState(SetDepthStencilStatePacket {
            state_id,
            depth_func,
            depth_write_enable,
            stencil_func,
            stencil_ref,
            stencil_mask,
        }))
    }
    
    /// Decode SET_SAMPLER_STATE packet - NEW
    fn decode_set_sampler_state(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 40 {
            return Err(anyhow!("SET_SAMPLER_STATE packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let sampler_id = cursor.read_u32::<BigEndian>()?;
        let filter_mode = cursor.read_u32::<BigEndian>()?;
        let address_u = cursor.read_u32::<BigEndian>()?;
        let address_v = cursor.read_u32::<BigEndian>()?;
        let address_w = cursor.read_u32::<BigEndian>()?;
        
        let mut border_color = [0.0f32; 4];
        for i in 0..4 {
            border_color[i] = cursor.read_f32::<BigEndian>()?;
        }
        
        info!("🔧 SET_SAMPLER_STATE: id={}, filter={}, addr_u={}, addr_v={}, addr_w={}, border={:?}", 
              sampler_id, filter_mode, address_u, address_v, address_w, border_color);
        
        Ok(Pm4Packet::SetSamplerState(SetSamplerStatePacket {
            sampler_id,
            filter_mode,
            address_u,
            address_v,
            address_w,
            border_color,
        }))
    }
    
    /// Decode SET_SHADER_PROGRAM packet - NEW
    fn decode_set_shader_program(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 32 {
            return Err(anyhow!("SET_SHADER_PROGRAM packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let shader_type = cursor.read_u32::<BigEndian>()?;
        let program_base = cursor.read_u64::<BigEndian>()?;
        let program_size = cursor.read_u32::<BigEndian>()?;
        let constants_base = cursor.read_u64::<BigEndian>()?;
        
        info!("⚡ SET_SHADER_PROGRAM: type={}, base=0x{:X}, size={}, constants=0x{:X}", 
              shader_type, program_base, program_size, constants_base);
        
        Ok(Pm4Packet::SetShaderProgram(SetShaderProgramPacket {
            shader_type,
            program_base,
            program_size,
            constants_base,
        }))
    }
    
    /// Decode CLEAR_RENDER_TARGET packet - NEW
    fn decode_clear_render_target(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 28 {
            return Err(anyhow!("CLEAR_RENDER_TARGET packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let clear_flags = cursor.read_u32::<BigEndian>()?;
        
        let mut clear_color = [0.0f32; 4];
        for i in 0..4 {
            clear_color[i] = cursor.read_f32::<BigEndian>()?;
        }
        
        let clear_depth = cursor.read_f32::<BigEndian>()?;
        let clear_stencil = cursor.read_u32::<BigEndian>()?;
        
        info!("🧹 CLEAR_RENDER_TARGET: flags={}, color={:?}, depth={}, stencil={}", 
              clear_flags, clear_color, clear_depth, clear_stencil);
        
        Ok(Pm4Packet::ClearRenderTarget(ClearRenderTargetPacket {
            clear_flags,
            clear_color,
            clear_depth,
            clear_stencil,
        }))
    }
    
    /// Decode SET_VIEWPORT packet - NEW
    fn decode_set_viewport(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 24 {
            return Err(anyhow!("SET_VIEWPORT packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let x_offset = cursor.read_f32::<BigEndian>()?;
        let y_offset = cursor.read_f32::<BigEndian>()?;
        let width = cursor.read_f32::<BigEndian>()?;
        let height = cursor.read_f32::<BigEndian>()?;
        let min_depth = cursor.read_f32::<BigEndian>()?;
        let max_depth = cursor.read_f32::<BigEndian>()?;
        
        info!("📐 SET_VIEWPORT: offset=({}, {}), size=({}, {}), depth=[{}, {}]", 
              x_offset, y_offset, width, height, min_depth, max_depth);
        
        Ok(Pm4Packet::SetViewport(SetViewportPacket {
            x_offset,
            y_offset,
            width,
            height,
            min_depth,
            max_depth,
        }))
    }
    
    /// Decode SET_SCISSOR_RECT packet - NEW
    fn decode_set_scissor_rect(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 16 {
            return Err(anyhow!("SET_SCISSOR_RECT packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let x_offset = cursor.read_u32::<BigEndian>()?;
        let y_offset = cursor.read_u32::<BigEndian>()?;
        let width = cursor.read_u32::<BigEndian>()?;
        let height = cursor.read_u32::<BigEndian>()?;
        
        info!("✂️ SET_SCISSOR_RECT: offset=({}, {}), size=({}, {})", 
              x_offset, y_offset, width, height);
        
        Ok(Pm4Packet::SetScissorRect(SetScissorRectPacket {
            x_offset,
            y_offset,
            width,
            height,
        }))
    }
    
    /// Decode DRAW_INDX_INSTANCED packet - NEW
    fn decode_draw_indx_instanced(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 24 {
            return Err(anyhow!("DRAW_INDX_INSTANCED packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let index_count = cursor.read_u32::<BigEndian>()?;
        let start_index = cursor.read_u32::<BigEndian>()?;
        let base_vertex = cursor.read_u32::<BigEndian>()?;
        let instance_count = cursor.read_u32::<BigEndian>()?;
        let base_instance = cursor.read_u32::<BigEndian>()?;
        let flags = cursor.read_u32::<BigEndian>()?;
        
        info!("🎨 DRAW_INDX_INSTANCED: indices={}, start={}, base_vertex={}, instances={}, base_instance={}, flags=0x{:X}", 
              index_count, start_index, base_vertex, instance_count, base_instance, flags);
        
        Ok(Pm4Packet::DrawIndxInstanced(DrawIndxInstancedPacket {
            index_count,
            start_index,
            base_vertex,
            instance_count,
            base_instance,
            flags,
        }))
    }
    
    /// Decode DRAW_AUTO packet - NEW
    fn decode_draw_auto(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 8 {
            return Err(anyhow!("DRAW_AUTO packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let flags = cursor.read_u32::<BigEndian>()?;
        let reserved = cursor.read_u32::<BigEndian>()?;
        
        info!("🎨 DRAW_AUTO: flags=0x{:X}, reserved=0x{:X}", flags, reserved);
        
        Ok(Pm4Packet::DrawAuto(DrawAutoPacket {
            flags,
            reserved,
        }))
    }
    
    /// Decode WAIT_FOR_IDLE packet - NEW
    fn decode_wait_for_idle(&self, data: &[u8]) -> Result<Pm4Packet> {
        if data.len() < 8 {
            return Err(anyhow!("WAIT_FOR_IDLE packet too short: {} bytes", data.len()));
        }
        
        let mut cursor = Cursor::new(data);
        let flags = cursor.read_u32::<BigEndian>()?;
        let reserved = cursor.read_u32::<BigEndian>()?;
        
        info!("⏳ WAIT_FOR_IDLE: flags=0x{:X}, reserved=0x{:X}", flags, reserved);
        
        Ok(Pm4Packet::WaitForIdle(WaitForIdlePacket {
            flags,
            reserved,
        }))
    }
    
    /// Get current position in the stream
    pub fn position(&self) -> usize {
        self.position
    }
    
    /// Check if we've reached the end
    pub fn is_eof(&self) -> bool {
        self.position >= self.data.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_pm4_header_parsing() {
        // Test header: type=3, size=2, opcode=0x69, reserved=0
        let header_value = (3 << 30) | (2 << 16) | (0x69 << 8) | 0;
        let header = Pm4Header::from_u32(header_value);
        
        assert_eq!(header.packet_type, 3);
        assert_eq!(header.size, 2);
        assert_eq!(header.opcode, 0x69);
        assert_eq!(header.reserved, 0);
        assert_eq!(header.total_size_bytes(), 12); // (2+1)*4
    }
    
    #[test]
    fn test_set_context_reg_decoding() {
        // Create a SET_CONTEXT_REG packet: header + first_reg + 2 values
        let mut data = Vec::new();
        
        // Header: type=3, size=3, opcode=0x69, reserved=0
        data.extend_from_slice(&((3u32 << 30) | (3u32 << 16) | (0x69u32 << 8) | 0u32).to_be_bytes());
        
        // First register: 0x2000
        data.extend_from_slice(&0x2000u32.to_be_bytes());
        
        // Values: 0x12345678, 0x87654321
        data.extend_from_slice(&0x12345678u32.to_be_bytes());
        data.extend_from_slice(&0x87654321u32.to_be_bytes());
        
        let mut decoder = Pm4Decoder::new(data);
        let packet = decoder.decode_next().unwrap().unwrap();
        
        match packet {
            Pm4Packet::SetContextReg(reg_packet) => {
                assert_eq!(reg_packet.first_reg, 0x2000);
                assert_eq!(reg_packet.count, 2);
                assert_eq!(reg_packet.values, vec![0x12345678, 0x87654321]);
            }
            _ => panic!("Expected SetContextReg packet"),
        }
    }
    
    #[test]
    fn test_draw_indx_decoding() {
        // Create a DRAW_INDX packet
        let mut data = Vec::new();
        
        // Header: type=3, size=7, opcode=0x6E, reserved=0
        data.extend_from_slice(&((3u32 << 30) | (7u32 << 16) | (0x6Eu32 << 8) | 0u32).to_be_bytes());
        
        // Index count: 3
        data.extend_from_slice(&3u32.to_be_bytes());
        
        // Start index: 0
        data.extend_from_slice(&0u32.to_be_bytes());
        
        // Base vertex: 0
        data.extend_from_slice(&0u32.to_be_bytes());
        
        // Flags: 0
        data.extend_from_slice(&0u32.to_be_bytes());
        
        // Index buffer base address: 0x1000
        data.extend_from_slice(&0x1000u64.to_be_bytes());
        
        // Index format: 32-bit (0x2)
        data.extend_from_slice(&0x2u32.to_be_bytes());
        
        let mut decoder = Pm4Decoder::new(data);
        let packet = decoder.decode_next().unwrap().unwrap();
        
        match packet {
            Pm4Packet::DrawIndx(draw_packet) => {
                assert_eq!(draw_packet.index_count, 3);
                assert_eq!(draw_packet.start_index, 0);
                assert_eq!(draw_packet.base_vertex, 0);
                assert_eq!(draw_packet.flags, 0);
                assert_eq!(draw_packet.index_base, 0x1000);
                assert_eq!(draw_packet.index_format, 0x2);
            }
            _ => panic!("Expected DrawIndx packet"),
        }
    }
    
    #[test]
    fn test_set_texture_resource_decoding() {
        // Create a SET_TEXTURE_RESOURCE packet
        let mut data = Vec::new();
        
        // Header: type=3, size=10, opcode=0x6F, reserved=0
        data.extend_from_slice(&((3u32 << 30) | (10u32 << 16) | (0x6Fu32 << 8) | 0u32).to_be_bytes());
        
        // Resource ID: 1
        data.extend_from_slice(&1u32.to_be_bytes());
        
        // Base address: 0x1000
        data.extend_from_slice(&0x1000u64.to_be_bytes());
        
        // Width: 256
        data.extend_from_slice(&256u32.to_be_bytes());
        
        // Height: 256
        data.extend_from_slice(&256u32.to_be_bytes());
        
        // Depth: 1
        data.extend_from_slice(&1u32.to_be_bytes());
        
        // Mip count: 1
        data.extend_from_slice(&1u32.to_be_bytes());
        
        // Format: RGBA8
        data.extend_from_slice(&0x1234u32.to_be_bytes());
        
        // Pitch: 1024
        data.extend_from_slice(&1024u32.to_be_bytes());
        
        // Tiling: 0
        data.extend_from_slice(&0u32.to_be_bytes());
        
        let mut decoder = Pm4Decoder::new(data);
        let packet = decoder.decode_next().unwrap().unwrap();
        
        match packet {
            Pm4Packet::SetTextureResource(tex_packet) => {
                assert_eq!(tex_packet.resource_id, 1);
                assert_eq!(tex_packet.descriptor.base_address, 0x1000);
                assert_eq!(tex_packet.descriptor.width, 256);
                assert_eq!(tex_packet.descriptor.height, 256);
                assert_eq!(tex_packet.descriptor.depth, 1);
                assert_eq!(tex_packet.descriptor.mip_count, 1);
                assert_eq!(tex_packet.descriptor.format, 0x1234);
                assert_eq!(tex_packet.descriptor.pitch, 1024);
                assert_eq!(tex_packet.descriptor.tiling, 0);
            }
            _ => panic!("Expected SetTextureResource packet"),
        }
    }
    
    #[test]
    fn test_set_viewport_decoding() {
        // Create a SET_VIEWPORT packet
        let mut data = Vec::new();
        
        // Header: type=3, size=6, opcode=0x75, reserved=0
        // 6 DWORDs: 6 f32 values
        data.extend_from_slice(&((3u32 << 30) | (6u32 << 16) | (0x75u32 << 8) | 0u32).to_be_bytes());
        
        // X offset: 0.0
        data.extend_from_slice(&0.0f32.to_be_bytes());
        
        // Y offset: 0.0
        data.extend_from_slice(&0.0f32.to_be_bytes());
        
        // Width: 640.0
        data.extend_from_slice(&640.0f32.to_be_bytes());
        
        // Height: 480.0
        data.extend_from_slice(&480.0f32.to_be_bytes());
        
        // Min depth: 0.0
        data.extend_from_slice(&0.0f32.to_be_bytes());
        
        // Max depth: 1.0
        data.extend_from_slice(&1.0f32.to_be_bytes());
        
        let mut decoder = Pm4Decoder::new(data);
        let packet = decoder.decode_next().unwrap().unwrap();
        
        match packet {
            Pm4Packet::SetViewport(viewport_packet) => {
                assert_eq!(viewport_packet.x_offset, 0.0);
                assert_eq!(viewport_packet.y_offset, 0.0);
                assert_eq!(viewport_packet.width, 640.0);
                assert_eq!(viewport_packet.height, 480.0);
                assert_eq!(viewport_packet.min_depth, 0.0);
                assert_eq!(viewport_packet.max_depth, 1.0);
            }
            _ => panic!("Expected SetViewport packet"),
        }
    }
    
    #[test]
    fn test_clear_render_target_decoding() {
        // Create a CLEAR_RENDER_TARGET packet
        let mut data = Vec::new();
        
        // Header: type=3, size=7, opcode=0x74, reserved=0
        // 7 DWORDs: 1 u32 (flags) + 4 f32 (color) + 1 f32 (depth) + 1 u32 (stencil)
        data.extend_from_slice(&((3u32 << 30) | (7u32 << 16) | (0x74u32 << 8) | 0u32).to_be_bytes());
        
        // Clear flags: color + depth
        data.extend_from_slice(&0x3u32.to_be_bytes());
        
        // Clear color: RGBA(1.0, 0.0, 0.0, 1.0)
        data.extend_from_slice(&1.0f32.to_be_bytes());
        data.extend_from_slice(&0.0f32.to_be_bytes());
        data.extend_from_slice(&0.0f32.to_be_bytes());
        data.extend_from_slice(&1.0f32.to_be_bytes());
        
        // Clear depth: 1.0
        data.extend_from_slice(&1.0f32.to_be_bytes());
        
        // Clear stencil: 0
        data.extend_from_slice(&0u32.to_be_bytes());
        
        let mut decoder = Pm4Decoder::new(data);
        let packet = decoder.decode_next().unwrap().unwrap();
        
        match packet {
            Pm4Packet::ClearRenderTarget(clear_packet) => {
                assert_eq!(clear_packet.clear_flags, 0x3);
                assert_eq!(clear_packet.clear_color, [1.0, 0.0, 0.0, 1.0]);
                assert_eq!(clear_packet.clear_depth, 1.0);
                assert_eq!(clear_packet.clear_stencil, 0);
            }
            _ => panic!("Expected ClearRenderTarget packet"),
        }
    }
} 