//! Legacy GPU emulation - simplified and functional
//! 
//! NOTE: This is the old GPU implementation. The new production-grade
//! Xenos GPU emulator is in src/gpu/xenos/mod.rs

pub mod xenos;

use anyhow::{Result, anyhow};
use log::{info, error, debug, warn};
use std::collections::HashMap;

/// GPU state
#[derive(Debug, Clone)]
pub struct GpuState {
    pub render_target: Option<RenderTarget>,
    pub viewport: Viewport,
    pub scissor: ScissorRect,
    pub blend_state: BlendState,
    pub depth_stencil_state: DepthStencilState,
    pub rasterizer_state: RasterizerState,
    pub vertex_shader: Option<Shader>,
    pub pixel_shader: Option<Shader>,
    pub textures: HashMap<u32, Texture>,
    pub vertex_buffers: HashMap<u32, VertexBuffer>,
    pub index_buffers: HashMap<u32, IndexBuffer>,
    pub constant_buffers: HashMap<u32, ConstantBuffer>,
}

/// Render target
#[derive(Debug, Clone)]
pub struct RenderTarget {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub color_buffer: Vec<u8>,
    pub depth_buffer: Vec<f32>,
    pub stencil_buffer: Vec<u8>,
}

/// Viewport
#[derive(Debug, Clone)]
pub struct Viewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub min_depth: f32,
    pub max_depth: f32,
}

/// Scissor rectangle
#[derive(Debug, Clone)]
pub struct ScissorRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Blend state
#[derive(Debug, Clone)]
pub struct BlendState {
    pub enabled: bool,
    pub src_blend: BlendFactor,
    pub dest_blend: BlendFactor,
    pub blend_op: BlendOperation,
}

/// Depth stencil state
#[derive(Debug, Clone)]
pub struct DepthStencilState {
    pub depth_test_enabled: bool,
    pub depth_write_enabled: bool,
    pub depth_func: ComparisonFunc,
    pub stencil_test_enabled: bool,
    pub stencil_read_mask: u8,
    pub stencil_write_mask: u8,
}

/// Rasterizer state
#[derive(Debug, Clone)]
pub struct RasterizerState {
    pub fill_mode: FillMode,
    pub cull_mode: CullMode,
    pub front_counter_clockwise: bool,
    pub depth_bias: f32,
    pub depth_bias_clamp: f32,
    pub slope_scaled_depth_bias: f32,
    pub depth_clip_enabled: bool,
    pub scissor_enabled: bool,
    pub multisample_enabled: bool,
    pub antialiased_line_enabled: bool,
}

/// Shader
#[derive(Debug, Clone)]
pub struct Shader {
    pub id: u32,
    pub shader_type: ShaderType,
    pub code: Vec<u8>,
    pub constants: HashMap<String, ShaderConstant>,
}

/// Texture
#[derive(Debug, Clone)]
pub struct Texture {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub mip_levels: u32,
    pub format: TextureFormat,
    pub data: Vec<u8>,
    pub filter_mode: TextureFilterMode,
    pub wrap_mode: TextureWrapMode,
}

/// Vertex buffer
#[derive(Debug, Clone)]
pub struct VertexBuffer {
    pub id: u32,
    pub data: Vec<u8>,
    pub stride: u32,
    pub offset: u32,
    pub vertex_count: u32,
}

/// Index buffer
#[derive(Debug, Clone)]
pub struct IndexBuffer {
    pub id: u32,
    pub data: Vec<u8>,
    pub format: IndexFormat,
    pub index_count: u32,
}

/// Constant buffer
#[derive(Debug, Clone)]
pub struct ConstantBuffer {
    pub id: u32,
    pub data: Vec<u8>,
    pub size: u32,
}

/// Shader constant
#[derive(Debug, Clone)]
pub struct ShaderConstant {
    pub name: String,
    pub value_type: ShaderConstantType,
    pub value: ShaderConstantValue,
}

/// Enums
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextureFormat {
    R8G8B8A8,
    R8G8B8,
    R5G6B5,
    D24S8,
    D32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextureFilterMode {
    Point,
    Linear,
    Anisotropic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextureWrapMode {
    Clamp,
    Wrap,
    Mirror,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlendFactor {
    Zero,
    One,
    SrcColor,
    InvSrcColor,
    SrcAlpha,
    InvSrcAlpha,
    DestColor,
    InvDestColor,
    DestAlpha,
    InvDestAlpha,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlendOperation {
    Add,
    Subtract,
    RevSubtract,
    Min,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ComparisonFunc {
    Never,
    Less,
    Equal,
    LessEqual,
    Greater,
    NotEqual,
    GreaterEqual,
    Always,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FillMode {
    Wireframe,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CullMode {
    None,
    Front,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShaderType {
    Vertex,
    Pixel,
    Geometry,
    Compute,
}

#[derive(Debug, Clone)]
pub enum ShaderConstantValue {
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Float4([f32; 4]),
    Int(i32),
    Int2([i32; 2]),
    Int3([i32; 3]),
    Int4([i32; 4]),
    Matrix4x4([[f32; 4]; 4]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShaderConstantType {
    Float,
    Float2,
    Float3,
    Float4,
    Int,
    Int2,
    Int3,
    Int4,
    Matrix4x4,
}

/// Primitive types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PrimitiveType {
    PointList,
    LineList,
    LineStrip,
    TriangleList,
    TriangleStrip,
    TriangleFan,
}

/// Xenos GPU implementation
pub struct XenosGpu {
    pub state: GpuState,
    pub running: bool,
    pub frame_count: u64,
    pub command_buffer: Vec<GpuCommand>,
    pub next_id: u32,
}

/// GPU commands
#[derive(Debug, Clone)]
pub enum GpuCommand {
    Clear(ClearCommand),
    Draw(DrawCommand),
    SetRenderTarget(SetRenderTargetCommand),
    SetViewport(SetViewportCommand),
    SetScissor(SetScissorCommand),
    SetBlendState(SetBlendStateCommand),
    SetDepthStencilState(SetDepthStencilStateCommand),
    SetRasterizerState(SetRasterizerStateCommand),
    SetVertexShader(SetShaderCommand),
    SetPixelShader(SetShaderCommand),
    SetTexture(SetTextureCommand),
    SetVertexBuffer(SetVertexBufferCommand),
    SetIndexBuffer(SetIndexBufferCommand),
    SetConstantBuffer(SetConstantBufferCommand),
}

/// Command data structures
#[derive(Debug, Clone)]
pub struct ClearCommand {
    pub flags: ClearFlags,
    pub color: [f32; 4],
    pub depth: f32,
    pub stencil: u8,
}

#[derive(Debug, Clone)]
pub struct DrawCommand {
    pub primitive_type: PrimitiveType,
    pub vertex_count: u32,
    pub start_vertex: u32,
    pub index_count: u32,
    pub start_index: u32,
    pub base_vertex: u32,
}

#[derive(Debug, Clone)]
pub struct SetRenderTargetCommand {
    pub render_target_id: u32,
}

#[derive(Debug, Clone)]
pub struct SetViewportCommand {
    pub viewport: Viewport,
}

#[derive(Debug, Clone)]
pub struct SetScissorCommand {
    pub scissor: ScissorRect,
}

#[derive(Debug, Clone)]
pub struct SetBlendStateCommand {
    pub blend_state: BlendState,
}

#[derive(Debug, Clone)]
pub struct SetDepthStencilStateCommand {
    pub depth_stencil_state: DepthStencilState,
}

#[derive(Debug, Clone)]
pub struct SetRasterizerStateCommand {
    pub rasterizer_state: RasterizerState,
}

#[derive(Debug, Clone)]
pub struct SetShaderCommand {
    pub shader_id: u32,
}

#[derive(Debug, Clone)]
pub struct SetTextureCommand {
    pub slot: u32,
    pub texture_id: u32,
}

#[derive(Debug, Clone)]
pub struct SetVertexBufferCommand {
    pub slot: u32,
    pub vertex_buffer_id: u32,
}

#[derive(Debug, Clone)]
pub struct SetIndexBufferCommand {
    pub index_buffer_id: u32,
}

#[derive(Debug, Clone)]
pub struct SetConstantBufferCommand {
    pub slot: u32,
    pub constant_buffer_id: u32,
}

/// Clear flags
#[derive(Debug, Clone, Copy)]
pub struct ClearFlags {
    pub color: bool,
    pub depth: bool,
    pub stencil: bool,
}

impl Default for ClearFlags {
    fn default() -> Self {
        Self {
            color: true,
            depth: true,
            stencil: false,
        }
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 1280.0,
            height: 720.0,
            min_depth: 0.0,
            max_depth: 1.0,
        }
    }
}

impl Default for ScissorRect {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 1280,
            height: 720,
        }
    }
}

impl Default for BlendState {
    fn default() -> Self {
        Self {
            enabled: false,
            src_blend: BlendFactor::One,
            dest_blend: BlendFactor::Zero,
            blend_op: BlendOperation::Add,
        }
    }
}

impl Default for DepthStencilState {
    fn default() -> Self {
        Self {
            depth_test_enabled: true,
            depth_write_enabled: true,
            depth_func: ComparisonFunc::Less,
            stencil_test_enabled: false,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
        }
    }
}

impl Default for RasterizerState {
    fn default() -> Self {
        Self {
            fill_mode: FillMode::Solid,
            cull_mode: CullMode::Back,
            front_counter_clockwise: false,
            depth_bias: 0.0,
            depth_bias_clamp: 0.0,
            slope_scaled_depth_bias: 0.0,
            depth_clip_enabled: true,
            scissor_enabled: false,
            multisample_enabled: false,
            antialiased_line_enabled: false,
        }
    }
}

impl XenosGpu {
    pub fn new() -> Self {
        Self {
            state: GpuState {
                render_target: None,
                viewport: Viewport::default(),
                scissor: ScissorRect::default(),
                blend_state: BlendState::default(),
                depth_stencil_state: DepthStencilState::default(),
                rasterizer_state: RasterizerState::default(),
                vertex_shader: None,
                pixel_shader: None,
                textures: HashMap::new(),
                vertex_buffers: HashMap::new(),
                index_buffers: HashMap::new(),
                constant_buffers: HashMap::new(),
            },
            running: false,
            frame_count: 0,
            command_buffer: Vec::new(),
            next_id: 1,
        }
    }
    
    pub fn start(&mut self) {
        self.running = true;
        info!("🚀 Xenos GPU started");
    }
    
    pub fn stop(&mut self) {
        self.running = false;
        info!("⏹️ Xenos GPU stopped");
    }
    
    pub fn update(&mut self) -> Result<()> {
        if !self.running {
            return Ok(());
        }
        
        // Process command buffer
        self.process_command_buffer()?;
        
        // Update frame count
        self.frame_count += 1;
        
        Ok(())
    }
    
    pub fn process_command_buffer(&mut self) -> Result<()> {
        let commands: Vec<_> = self.command_buffer.drain(..).collect();
        for command in commands {
            self.execute_command(command)?;
        }
        Ok(())
    }
    
    fn execute_command(&mut self, command: GpuCommand) -> Result<()> {
        match command {
            GpuCommand::Clear(cmd) => self.execute_clear(cmd),
            GpuCommand::Draw(cmd) => self.execute_draw(cmd),
            GpuCommand::SetRenderTarget(cmd) => self.execute_set_render_target(cmd),
            GpuCommand::SetViewport(cmd) => self.execute_set_viewport(cmd),
            GpuCommand::SetScissor(cmd) => self.execute_set_scissor(cmd),
            GpuCommand::SetBlendState(cmd) => self.execute_set_blend_state(cmd),
            GpuCommand::SetDepthStencilState(cmd) => self.execute_set_depth_stencil_state(cmd),
            GpuCommand::SetRasterizerState(cmd) => self.execute_set_rasterizer_state(cmd),
            GpuCommand::SetVertexShader(cmd) => self.execute_set_vertex_shader(cmd),
            GpuCommand::SetPixelShader(cmd) => self.execute_set_pixel_shader(cmd),
            GpuCommand::SetTexture(cmd) => self.execute_set_texture(cmd),
            GpuCommand::SetVertexBuffer(cmd) => self.execute_set_vertex_buffer(cmd),
            GpuCommand::SetIndexBuffer(cmd) => self.execute_set_index_buffer(cmd),
            GpuCommand::SetConstantBuffer(cmd) => self.execute_set_constant_buffer(cmd),
        }
    }
    
    fn execute_clear(&mut self, cmd: ClearCommand) -> Result<()> {
        // Extract the target to avoid borrow checker issues
        let target_opt = self.state.render_target.take();
        if let Some(mut target) = target_opt {
            if cmd.flags.color {
                let color = cmd.color.clone();
                self.clear_color_buffer_direct(&mut target, &color)?;
            }
            if cmd.flags.depth {
                let depth = cmd.depth;
                self.clear_depth_buffer_direct(&mut target, depth)?;
            }
            if cmd.flags.stencil {
                let stencil = cmd.stencil;
                self.clear_stencil_buffer_direct(&mut target, stencil)?;
            }
            // Put the target back
            self.state.render_target = Some(target);
        }
        Ok(())
    }


    
    fn execute_draw(&mut self, cmd: DrawCommand) -> Result<()> {
        debug!("🎨 Drawing {} vertices with {:?}", cmd.vertex_count, cmd.primitive_type);
        
        // Extract target info to avoid borrowing conflicts
        let target_info = if let Some(target) = &self.state.render_target {
            Some((target.width, target.height))
        } else {
            None
        };
        
        if let Some((width, height)) = target_info {
            match cmd.primitive_type {
                PrimitiveType::TriangleList => {
                    // Basic triangle rendering (simplified)
                    let vertex_count = cmd.vertex_count as usize;
                    if vertex_count >= 3 && vertex_count % 3 == 0 {
                        let triangles = vertex_count / 3;
                        info!("🔺 Rendering {} triangles", triangles);
                        
                        // Basic triangle rasterization
                        for triangle in 0..triangles {
                            let base_vertex = triangle * 3;
                            
                            // Get triangle vertices (simplified - assume they're in screen space)
                            let v1_x = (base_vertex * 10) % width as usize;
                            let v1_y = (base_vertex * 10) % height as usize;
                            let v2_x = ((base_vertex + 1) * 10) % width as usize;
                            let v2_y = ((base_vertex + 1) * 10) % height as usize;
                            let v3_x = ((base_vertex + 2) * 10) % width as usize;
                            let v3_y = ((base_vertex + 2) * 10) % height as usize;
                            
                            // Simple triangle fill (very basic)
                            self.rasterize_triangle_internal(v1_x, v1_y, v2_x, v2_y, v3_x, v3_y)?;
                        }
                    }
                },
                PrimitiveType::LineList => {
                    info!("📏 Rendering {} line segments", cmd.vertex_count / 2);
                },
                PrimitiveType::PointList => {
                    info!("💠 Rendering {} points", cmd.vertex_count);
                },
                _ => {
                    warn!("⚠️ Unsupported primitive type: {:?}", cmd.primitive_type);
                }
            }
        }
        
        Ok(())
    }
    
    #[allow(dead_code)]
    fn get_render_target(&self, _id: u32) -> Option<&RenderTarget> {
        // For now, return None as we don't have render targets implemented
        None
    }
    
    fn execute_set_render_target(&mut self, cmd: SetRenderTargetCommand) -> Result<()> {
        if let Some(target) = self.state.textures.get(&cmd.render_target_id) {
            // Create render target from texture
            let render_target = RenderTarget {
                id: cmd.render_target_id,
                width: target.width,
                height: target.height,
                format: target.format.clone(),
                color_buffer: target.data.clone(),
                depth_buffer: vec![1.0; (target.width * target.height) as usize],
                stencil_buffer: vec![0; (target.width * target.height) as usize],
            };
            self.state.render_target = Some(render_target);
        }
        Ok(())
    }
    
    fn execute_set_viewport(&mut self, cmd: SetViewportCommand) -> Result<()> {
        self.state.viewport = cmd.viewport.clone();
        Ok(())
    }
    
    fn execute_set_scissor(&mut self, cmd: SetScissorCommand) -> Result<()> {
        self.state.scissor = cmd.scissor.clone();
        Ok(())
    }
    
    fn execute_set_blend_state(&mut self, cmd: SetBlendStateCommand) -> Result<()> {
        self.state.blend_state = cmd.blend_state;
        Ok(())
    }
    
    fn execute_set_depth_stencil_state(&mut self, cmd: SetDepthStencilStateCommand) -> Result<()> {
        self.state.depth_stencil_state = cmd.depth_stencil_state;
        Ok(())
    }
    
    fn execute_set_rasterizer_state(&mut self, cmd: SetRasterizerStateCommand) -> Result<()> {
        self.state.rasterizer_state = cmd.rasterizer_state;
        Ok(())
    }
    
    fn execute_set_vertex_shader(&mut self, cmd: SetShaderCommand) -> Result<()> {
        // In a real implementation, you'd look up the shader by ID
        debug!("🔧 Setting vertex shader {}", cmd.shader_id);
        Ok(())
    }
    
    fn execute_set_pixel_shader(&mut self, cmd: SetShaderCommand) -> Result<()> {
        // In a real implementation, you'd look up the shader by ID
        debug!("🔧 Setting pixel shader {}", cmd.shader_id);
        Ok(())
    }
    
    fn execute_set_texture(&mut self, cmd: SetTextureCommand) -> Result<()> {
        // In a real implementation, you'd bind the texture to the specified slot
        debug!("🔧 Setting texture {} to slot {}", cmd.texture_id, cmd.slot);
        Ok(())
    }
    
    fn execute_set_vertex_buffer(&mut self, cmd: SetVertexBufferCommand) -> Result<()> {
        // In a real implementation, you'd bind the vertex buffer to the specified slot
        debug!("🔧 Setting vertex buffer {} to slot {}", cmd.vertex_buffer_id, cmd.slot);
        Ok(())
    }
    
    fn execute_set_index_buffer(&mut self, cmd: SetIndexBufferCommand) -> Result<()> {
        // In a real implementation, you'd bind the index buffer
        debug!("🔧 Setting index buffer {}", cmd.index_buffer_id);
        Ok(())
    }
    
    fn execute_set_constant_buffer(&mut self, cmd: SetConstantBufferCommand) -> Result<()> {
        // In a real implementation, you'd bind the constant buffer to the specified slot
        debug!("🔧 Setting constant buffer {} to slot {}", cmd.constant_buffer_id, cmd.slot);
        Ok(())
    }
    
    #[allow(dead_code)]
    fn clear_color_buffer(&mut self, target: &mut RenderTarget, color: &[f32; 4]) -> Result<()> {
        let color_bytes = self.float_color_to_bytes(color);
        
        for i in (0..target.color_buffer.len()).step_by(4) {
            if i + 3 < target.color_buffer.len() {
                target.color_buffer[i] = color_bytes[0];
                target.color_buffer[i + 1] = color_bytes[1];
                target.color_buffer[i + 2] = color_bytes[2];
                target.color_buffer[i + 3] = color_bytes[3];
            }
        }
        
        debug!("🎨 Cleared color buffer with color {:?}", color);
        Ok(())
    }
    
    #[allow(dead_code)]
    fn clear_depth_buffer(&mut self, target: &mut RenderTarget, depth: f32) -> Result<()> {
        target.depth_buffer.fill(depth);
        debug!("🎨 Cleared depth buffer with value {}", depth);
        Ok(())
    }
    
    #[allow(dead_code)]
    fn clear_stencil_buffer(&mut self, target: &mut RenderTarget, stencil: u8) -> Result<()> {
        target.stencil_buffer.fill(stencil);
        debug!("🎨 Cleared stencil buffer with value {}", stencil);
        Ok(())
    }
    
    fn clear_color_buffer_direct(&self, target: &mut RenderTarget, color: &[f32; 4]) -> Result<()> {
        let color_bytes = self.float_color_to_bytes(color);
        let buffer_size = target.color_buffer.len();
        let color_size = color_bytes.len();
        
        for i in (0..buffer_size).step_by(color_size) {
            if i + color_size <= buffer_size {
                target.color_buffer[i..i + color_size].copy_from_slice(&color_bytes);
            }
        }
        debug!("🎨 Cleared color buffer with color {:?}", color);
        Ok(())
    }
    
    fn clear_depth_buffer_direct(&self, target: &mut RenderTarget, depth: f32) -> Result<()> {
        target.depth_buffer.fill(depth);
        debug!("🎨 Cleared depth buffer with value {}", depth);
        Ok(())
    }
    
    fn clear_stencil_buffer_direct(&self, target: &mut RenderTarget, stencil: u8) -> Result<()> {
        target.stencil_buffer.fill(stencil);
        debug!("🎨 Cleared stencil buffer with value {}", stencil);
        Ok(())
    }
    
    /// Basic triangle rasterization (very simplified)
    #[allow(dead_code)]
    fn rasterize_triangle(&mut self, target: &mut RenderTarget, x1: usize, y1: usize, x2: usize, y2: usize, x3: usize, y3: usize) -> Result<()> {
        // Simple bounding box rasterization
        let min_x = x1.min(x2).min(x3);
        let max_x = x1.max(x2).max(x3);
        let min_y = y1.min(y2).min(y3);
        let max_y = y1.max(y2).max(y3);
        
        // For each pixel in the bounding box
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if x < target.width as usize && y < target.height as usize {
                    // Very basic point-in-triangle test (simplified)
                    if self.point_in_triangle(x, y, x1, y1, x2, y2, x3, y3) {
                        let pixel_index = y * target.width as usize + x;
                        if pixel_index < target.color_buffer.len() {
                            // Set pixel color (simple solid color for now)
                            let color_offset = pixel_index * 4; // RGBA
                            if color_offset + 3 < target.color_buffer.len() {
                                target.color_buffer[color_offset] = 0xFF;     // R
                                target.color_buffer[color_offset + 1] = 0x00; // G
                                target.color_buffer[color_offset + 2] = 0x00; // B
                                target.color_buffer[color_offset + 3] = 0xFF; // A
                            }
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Internal triangle rasterization that works with the current render target
    fn rasterize_triangle_internal(&mut self, x1: usize, y1: usize, x2: usize, y2: usize, x3: usize, y3: usize) -> Result<()> {
        // Extract the target temporarily to avoid borrowing conflicts
        let target_opt = self.state.render_target.take();
        if let Some(mut target) = target_opt {
            // Do the rasterization work
            self.rasterize_triangle_work(&mut target, x1, y1, x2, y2, x3, y3)?;
            // Put the target back
            self.state.render_target = Some(target);
        }
        Ok(())
    }
    
    /// Work method that doesn't require borrowing self
    fn rasterize_triangle_work(&self, target: &mut RenderTarget, x1: usize, y1: usize, x2: usize, y2: usize, x3: usize, y3: usize) -> Result<()> {
        // Simple bounding box rasterization
        let min_x = x1.min(x2).min(x3);
        let max_x = x1.max(x2).max(x3);
        let min_y = y1.min(y2).min(y3);
        let max_y = y1.max(y2).max(y3);
        
        // Rasterize each pixel in the bounding box
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if x < target.width as usize && y < target.height as usize {
                    if self.point_in_triangle(x, y, x1, y1, x2, y2, x3, y3) {
                        let pixel_index = y * target.width as usize + x;
                        
                        // Set pixel color (simple solid color for now)
                        let color_offset = pixel_index * 4; // RGBA
                        if color_offset + 3 < target.color_buffer.len() {
                            target.color_buffer[color_offset] = 0xFF;     // R
                            target.color_buffer[color_offset + 1] = 0x00; // G
                            target.color_buffer[color_offset + 2] = 0x00; // B
                            target.color_buffer[color_offset + 3] = 0xFF; // A
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Simple point-in-triangle test using barycentric coordinates
    fn point_in_triangle(&self, px: usize, py: usize, x1: usize, y1: usize, x2: usize, y2: usize, x3: usize, y3: usize) -> bool {
        // Convert to f32 for calculations
        let px = px as f32;
        let py = py as f32;
        let x1 = x1 as f32;
        let y1 = y1 as f32;
        let x2 = x2 as f32;
        let y2 = y2 as f32;
        let x3 = x3 as f32;
        let y3 = y3 as f32;
        
        // Calculate barycentric coordinates
        let denominator = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3);
        if denominator.abs() < 0.0001 {
            return false; // Degenerate triangle
        }
        
        let w1 = ((y2 - y3) * (px - x3) + (x3 - x2) * (py - y3)) / denominator;
        let w2 = ((y3 - y1) * (px - x3) + (x1 - x3) * (py - y3)) / denominator;
        let w3 = 1.0 - w1 - w2;
        
        // Point is inside if all barycentric coordinates are >= 0
        w1 >= 0.0 && w2 >= 0.0 && w3 >= 0.0
    }
    
    pub fn create_render_target(&mut self, width: u32, height: u32, format: TextureFormat) -> Result<u32> {
        let id = self.generate_target_id();
        
        let color_buffer_size = match format {
            TextureFormat::R8G8B8A8 => width * height * 4,
            TextureFormat::R8G8B8 => width * height * 3,
            TextureFormat::R5G6B5 => width * height * 2,
            _ => return Err(anyhow!("Unsupported format for render target")),
        };
        
        let render_target = RenderTarget {
            id,
            width,
            height,
            format: format.clone(),
            color_buffer: vec![0; color_buffer_size as usize],
            depth_buffer: vec![1.0; (width * height) as usize],
            stencil_buffer: vec![0; (width * height) as usize],
        };
        
        self.state.render_target = Some(render_target);
        
        info!("🎨 Created render target {}: {}x{} {:?}", id, width, height, format);
        Ok(id)
    }
    
    pub fn set_render_target(&mut self, id: u32) -> Result<()> {
        // In a real implementation, you'd look up the render target by ID
        debug!("🎨 Setting render target {}", id);
        Ok(())
    }
    
    pub fn clear_screen(&mut self, color: [f32; 4]) -> Result<()> {
        // Extract the target to avoid borrow checker issues
        let target_opt = self.state.render_target.take();
        if let Some(mut target) = target_opt {
            let color_clone = color.clone();
            self.clear_color_buffer_direct(&mut target, &color_clone)?;
            // Put the target back
            self.state.render_target = Some(target);
        }
        Ok(())
    }
    
    pub fn create_texture(&mut self, width: u32, height: u32, format: TextureFormat, data: Option<Vec<u8>>) -> Result<u32> {
        let id = self.generate_target_id();
        
        let data_size = match format {
            TextureFormat::R8G8B8A8 => width * height * 4,
            TextureFormat::R8G8B8 => width * height * 3,
            TextureFormat::R5G6B5 => width * height * 2,
            _ => return Err(anyhow!("Unsupported texture format")),
        };
        
        let texture_data = data.unwrap_or_else(|| vec![0; data_size as usize]);
        
        let texture = Texture {
            id,
            width,
            height,
            depth: 1,
            mip_levels: 1,
            format,
            data: texture_data,
            filter_mode: TextureFilterMode::Linear,
            wrap_mode: TextureWrapMode::Clamp,
        };
        
        self.state.textures.insert(id, texture);
        
        info!("🖼️ Created texture {}: {}x{} {:?}", id, width, height, format);
        Ok(id)
    }
    
    pub fn create_vertex_buffer(&mut self, data: Vec<u8>, stride: u32, vertex_count: u32) -> Result<u32> {
        let id = self.generate_target_id();
        
        let data_len = data.len();
        let vertex_buffer = VertexBuffer {
            id,
            data,
            stride,
            offset: 0,
            vertex_count,
        };
        
        self.state.vertex_buffers.insert(id, vertex_buffer);
        
        info!("📊 Created vertex buffer {}: {} vertices, {} bytes", id, vertex_count, data_len);
        Ok(id)
    }
    
    pub fn create_index_buffer(&mut self, data: Vec<u8>, format: IndexFormat, index_count: u32) -> Result<u32> {
        let id = self.generate_target_id();
        
        let index_buffer = IndexBuffer {
            id,
            data,
            format,
            index_count,
        };
        
        self.state.index_buffers.insert(id, index_buffer);
        
        info!("📊 Created index buffer {}: {} indices", id, index_count);
        Ok(id)
    }
    
    pub fn create_shader(&mut self, shader_type: ShaderType, code: Vec<u8>) -> Result<u32> {
        let id = self.generate_target_id();
        
        let shader = Shader {
            id,
            shader_type,
            code,
            constants: HashMap::new(),
        };
        
        match shader_type {
            ShaderType::Vertex => self.state.vertex_shader = Some(shader),
            ShaderType::Pixel => self.state.pixel_shader = Some(shader),
            _ => return Err(anyhow!("Unsupported shader type")),
        }
        
        info!("🔧 Created {} shader {}", shader_type.to_string(), id);
        Ok(id)
    }
    
    pub fn submit_command(&mut self, command: GpuCommand) {
        self.command_buffer.push(command);
    }
    
    fn float_color_to_bytes(&self, color: &[f32; 4]) -> [u8; 4] {
        [
            (color[0] * 255.0).clamp(0.0, 255.0) as u8,
            (color[1] * 255.0).clamp(0.0, 255.0) as u8,
            (color[2] * 255.0).clamp(0.0, 255.0) as u8,
            (color[3] * 255.0).clamp(0.0, 255.0) as u8,
        ]
    }
    
    fn generate_target_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    
    pub fn get_stats(&self) -> GpuStats {
        GpuStats {
            frame_count: self.frame_count,
            render_target_count: self.state.textures.len(),
            texture_count: self.state.textures.len(),
            vertex_buffer_count: self.state.vertex_buffers.len(),
            index_buffer_count: self.state.index_buffers.len(),
            shader_count: if self.state.vertex_shader.is_some() { 1 } else { 0 } + if self.state.pixel_shader.is_some() { 1 } else { 0 },
            command_buffer_size: self.command_buffer.len(),
        }
    }
}

/// GPU statistics
#[derive(Debug, Clone)]
pub struct GpuStats {
    pub frame_count: u64,
    pub render_target_count: usize,
    pub texture_count: usize,
    pub vertex_buffer_count: usize,
    pub index_buffer_count: usize,
    pub shader_count: usize,
    pub command_buffer_size: usize,
}

/// Index format
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IndexFormat {
    U16,
    U32,
}

impl std::fmt::Display for ShaderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShaderType::Vertex => write!(f, "Vertex"),
            ShaderType::Pixel => write!(f, "Pixel"),
            ShaderType::Geometry => write!(f, "Geometry"),
            ShaderType::Compute => write!(f, "Compute"),
        }
    }
}

/// GPU-specific errors
#[derive(thiserror::Error, Debug)]
pub enum GpuError {
    #[error("Invalid render target: {0}")]
    InvalidRenderTarget(u32),
    
    #[error("Invalid texture: {0}")]
    InvalidTexture(u32),
    
    #[error("Invalid shader: {0}")]
    InvalidShader(u32),
    
    #[error("Unsupported format: {0:?}")]
    UnsupportedFormat(TextureFormat),
    
    #[error("Invalid dimensions: {}x{}", width, height)]
    InvalidDimensions { width: u32, height: u32 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpu_creation() {
        let gpu = XenosGpu::new();
        assert!(!gpu.running);
        assert_eq!(gpu.frame_count, 0);
        assert!(gpu.command_buffer.is_empty());
    }
    
    #[test]
    fn test_render_target_creation() {
        let mut gpu = XenosGpu::new();
        
        let id = gpu.create_render_target(1280, 720, TextureFormat::R8G8B8A8).unwrap();
        assert_eq!(id, 1);
        assert!(gpu.state.render_target.is_some());
        
        let target = gpu.state.render_target.as_ref().unwrap();
        assert_eq!(target.width, 1280);
        assert_eq!(target.height, 720);
        assert_eq!(target.color_buffer.len(), 1280 * 720 * 4);
    }
    
    #[test]
    fn test_texture_creation() {
        let mut gpu = XenosGpu::new();
        
        let id = gpu.create_texture(256, 256, TextureFormat::R8G8B8, None).unwrap();
        assert_eq!(id, 1);
        assert!(gpu.state.textures.contains_key(&id));
        
        let texture = gpu.state.textures.get(&id).unwrap();
        assert_eq!(texture.width, 256);
        assert_eq!(texture.height, 256);
        assert_eq!(texture.data.len(), 256 * 256 * 3);
    }
    
    #[test]
    fn test_clear_screen() {
        let mut gpu = XenosGpu::new();
        
        // Create render target
        gpu.create_render_target(640, 480, TextureFormat::R8G8B8A8).unwrap();
        
        // Clear with red color
        let color = [1.0, 0.0, 0.0, 1.0];
        gpu.clear_screen(color).unwrap();
        
        let target = gpu.state.render_target.as_ref().unwrap();
        assert_eq!(target.color_buffer[0], 255); // Red
        assert_eq!(target.color_buffer[1], 0);   // Green
        assert_eq!(target.color_buffer[2], 0);   // Blue
        assert_eq!(target.color_buffer[3], 255); // Alpha
    }
} 