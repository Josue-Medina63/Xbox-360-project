use aurora360::gpu_xenos::*;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create output directory
    fs::create_dir_all("out")?;
    
    // Initialize GPU
    let mut gpu = XenosGpu::new();
    gpu.start();
    
    // Create a command stream that demonstrates advanced features
    let mut commands = Vec::new();
    
    // Set viewport (640x480)
    commands.extend_from_slice(&create_set_viewport_packet(-1.0, -1.0, 2.0, 2.0, 0.0, 1.0));
    
    // Set scissor rect (640x480)
    commands.extend_from_slice(&create_set_scissor_rect_packet(0, 0, 640, 480));
    
    // Set color target 0 (RGBA8, 640x480)
    commands.extend_from_slice(&create_set_context_reg_packet(0x3000, &[0x00000000, 0x00000000, 0x00000280]));
    
    // Set texture resource (64x64 checkerboard pattern)
    // Upload checkerboard RGBA8 into guest memory
    let tex_base: u32 = 0x80020000;
    let (tw, th) = (64u32, 64u32);
    let mut tex_bytes = Vec::with_capacity((tw*th*4) as usize);
    for y in 0..th {
        for x in 0..tw {
            let c = if ((x/8)+(y/8)) % 2 == 0 { 255 } else { 32 };
            tex_bytes.extend_from_slice(&[c, c, c, 255]);
        }
    }
    gpu.upload_texture_rgba8(tex_base, &tex_bytes)?;
    commands.extend_from_slice(&create_set_texture_resource_packet(0, tex_base as u64, tw, th, 1, 0x1));
    
    // Set sampler state (point filtering, clamp addressing)
    commands.extend_from_slice(&create_set_sampler_state_packet(0, 0, 0, 0, [0.0, 0.0, 0.0, 1.0], 1));
    
    // Set blend state (alpha blending enabled)
    commands.extend_from_slice(&create_set_blend_state_packet(0, 1, 2, 0, 0, true));
    
    // Set depth-stencil state (depth test enabled, depth write enabled)
    commands.extend_from_slice(&create_set_depth_stencil_state_packet(0, 1, true, 1, 0, 0xFF));
    
    // Set shader program (vertex shader)
    commands.extend_from_slice(&create_set_shader_program_packet(0, 0x2000, 1024, 0x3000));
    
    // Set shader program (pixel shader)
    commands.extend_from_slice(&create_set_shader_program_packet(1, 0x4000, 1024, 0x5000));
    
    // Set ALU constants for shaders
    commands.extend_from_slice(&create_set_alu_const_packet(0, &[[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]]));
    
    // Clear render target (blue background)
    commands.extend_from_slice(&create_clear_render_target_packet(0x1, [0.0, 0.0, 1.0, 1.0], 1.0, 0));
    
    // Set vertex format (position + color + texture coordinates)
    commands.extend_from_slice(&create_set_context_reg_packet(0x4000, &[0x00000000, 0x00000000, 0x00000000]));
    
    // Upload vertex data (3 vertices with UV in attributes[0..2])
    // Layout: pos4, uv2, pad2 (total 8 floats) used as attributes: [u,v,1,1]
    let vertices = vec![
        -0.7, -0.7, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, // UV(0,0)
         0.7, -0.7, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, // UV(1,0)
         0.0,  0.7, 0.0, 1.0, 0.5, 1.0, 1.0, 1.0, // UV(0.5,1)
    ];
    let vtx_base: u32 = 0x80001000;
    gpu.upload_f32_be(vtx_base, &vertices)?;
    
    // Set vertex resource (3 vertices: position + color + UV)
    commands.extend_from_slice(&create_set_vtx_resource_packet(0, vtx_base, (vertices.len()*4) as u32, 32, 0x1));
    
    // Upload index buffer (3 indices: 0, 1, 2)
    let index_base: u32 = 0x80003000;
    let indices = vec![0u32, 1, 2];
    gpu.upload_u32_be(index_base, &indices)?;
    
    // Draw indexed
    commands.extend_from_slice(&create_draw_indx_packet(3, 0, 0, 0, index_base as u64, 0x2));
    
    // Wait for idle
    commands.extend_from_slice(&create_wait_for_idle_packet(0, 0));
    
    // Process commands
    gpu.process_pm4_data(&commands)?;
    
    // Process frame
    gpu.process_frame()?;
    
    // Resolve to PNG
    gpu.resolve_frame()?;
    let frame_data = gpu.get_frame_data()?;
    
    // Write PNG file
    let png_data = create_png(&frame_data, 640, 480)?;
    fs::write("out/texture_demo.png", png_data)?;
    
    // Write log
    let log = format!("GPU processed {} commands\nTexture demo completed successfully!", commands.len() / 4);
    fs::write("out/texture_demo.log", log)?;
    
    println!("✅ Texture demo completed successfully!");
    println!("📁 Output files created:");
    println!("   - out/texture_demo.png");
    println!("   - out/texture_demo.log");
    
    gpu.stop();
    Ok(())
}

fn create_set_viewport_packet(x_offset: f32, y_offset: f32, width: f32, height: f32, min_depth: f32, max_depth: f32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=6, opcode=0x75, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (6u32 << 16) | (0x75u32 << 8) | 0u32).to_be_bytes());
    
    // Viewport parameters
    data.extend_from_slice(&x_offset.to_be_bytes());
    data.extend_from_slice(&y_offset.to_be_bytes());
    data.extend_from_slice(&width.to_be_bytes());
    data.extend_from_slice(&height.to_be_bytes());
    data.extend_from_slice(&min_depth.to_be_bytes());
    data.extend_from_slice(&max_depth.to_be_bytes());
    
    data
}

fn create_set_scissor_rect_packet(x_offset: u32, y_offset: u32, width: u32, height: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=4, opcode=0x76, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (4u32 << 16) | (0x76u32 << 8) | 0u32).to_be_bytes());
    
    // Scissor parameters
    data.extend_from_slice(&x_offset.to_be_bytes());
    data.extend_from_slice(&y_offset.to_be_bytes());
    data.extend_from_slice(&width.to_be_bytes());
    data.extend_from_slice(&height.to_be_bytes());
    
    data
}

fn create_set_texture_resource_packet(resource_id: u32, base_address: u64, width: u32, height: u32, depth: u32, format: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=10, opcode=0x6F, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (10u32 << 16) | (0x6Fu32 << 8) | 0u32).to_be_bytes());
    
    // Resource ID
    data.extend_from_slice(&resource_id.to_be_bytes());
    
    // Base address
    data.extend_from_slice(&base_address.to_be_bytes());
    
    // Dimensions
    data.extend_from_slice(&width.to_be_bytes());
    data.extend_from_slice(&height.to_be_bytes());
    data.extend_from_slice(&depth.to_be_bytes());
    
    // Mip count, format, pitch, and tiling
    data.extend_from_slice(&1u32.to_be_bytes()); // mip_count = 1
    data.extend_from_slice(&format.to_be_bytes());
    data.extend_from_slice(&(width * 4).to_be_bytes()); // Pitch = width * 4 bytes
    data.extend_from_slice(&0u32.to_be_bytes()); // tiling = 0 (linear)
    
    data
}

fn create_set_sampler_state_packet(sampler_id: u32, filter_mode: u32, address_u: u32, address_v: u32, border_color: [f32; 4], max_anisotropy: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=10, opcode=0x72, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (10u32 << 16) | (0x72u32 << 8) | 0u32).to_be_bytes());
    
    // Sampler ID
    data.extend_from_slice(&sampler_id.to_be_bytes());
    
    // Filter mode
    data.extend_from_slice(&filter_mode.to_be_bytes());
    
    // Address modes
    data.extend_from_slice(&address_u.to_be_bytes());
    data.extend_from_slice(&address_v.to_be_bytes());
    data.extend_from_slice(&0u32.to_be_bytes()); // address_w (set to 0 for now)
    
    // Border color
    for &color in &border_color {
        data.extend_from_slice(&color.to_be_bytes());
    }
    
    // Max anisotropy (not used in current decoder but included for future use)
    data.extend_from_slice(&max_anisotropy.to_be_bytes());
    
    data
}

fn create_set_blend_state_packet(state_id: u32, src_blend: u32, dst_blend: u32, blend_op: u32, alpha_blend_op: u32, blend_enable: bool) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=6, opcode=0x70, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (6u32 << 16) | (0x70u32 << 8) | 0u32).to_be_bytes());
    
    // State ID
    data.extend_from_slice(&state_id.to_be_bytes());
    
    // Blend parameters
    data.extend_from_slice(&src_blend.to_be_bytes());
    data.extend_from_slice(&dst_blend.to_be_bytes());
    data.extend_from_slice(&blend_op.to_be_bytes());
    data.extend_from_slice(&alpha_blend_op.to_be_bytes());
    
    // Blend enable
    data.extend_from_slice(&(if blend_enable { 1u32 } else { 0u32 }).to_be_bytes());
    
    data
}

fn create_set_depth_stencil_state_packet(state_id: u32, depth_func: u32, depth_write_enable: bool, stencil_func: u32, stencil_ref: u32, stencil_mask: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=6, opcode=0x71, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (6u32 << 16) | (0x71u32 << 8) | 0u32).to_be_bytes());
    
    // State ID
    data.extend_from_slice(&state_id.to_be_bytes());
    
    // Depth parameters
    data.extend_from_slice(&depth_func.to_be_bytes());
    data.extend_from_slice(&(if depth_write_enable { 1u32 } else { 0u32 }).to_be_bytes());
    
    // Stencil parameters
    data.extend_from_slice(&stencil_func.to_be_bytes());
    data.extend_from_slice(&stencil_ref.to_be_bytes());
    data.extend_from_slice(&stencil_mask.to_be_bytes());
    
    data
}

fn create_set_shader_program_packet(shader_type: u32, program_base: u64, program_size: u32, constants_base: u64) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=8, opcode=0x73, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (8u32 << 16) | (0x73u32 << 8) | 0u32).to_be_bytes());
    
    // Shader type
    data.extend_from_slice(&shader_type.to_be_bytes());
    
    // Program base address
    data.extend_from_slice(&program_base.to_be_bytes());
    
    // Program size
    data.extend_from_slice(&program_size.to_be_bytes());
    
    // Constants base address
    data.extend_from_slice(&constants_base.to_be_bytes());
    
    data
}

fn create_set_alu_const_packet(first_const: u32, constants: &[[f32; 4]]) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=2+4*N, opcode=0x6A, reserved=0
    let size = 2 + constants.len() * 4;
    data.extend_from_slice(&((3u32 << 30) | ((size as u32) << 16) | (0x6Au32 << 8) | 0u32).to_be_bytes());
    
    // First constant
    data.extend_from_slice(&first_const.to_be_bytes());
    
    // Count
    data.extend_from_slice(&(constants.len() as u32).to_be_bytes());
    
    // Constants (4 floats each)
    for constant in constants {
        for &value in constant {
            data.extend_from_slice(&value.to_be_bytes());
        }
    }
    
    data
}

fn create_clear_render_target_packet(clear_flags: u32, clear_color: [f32; 4], clear_depth: f32, clear_stencil: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=7, opcode=0x74, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (7u32 << 16) | (0x74u32 << 8) | 0u32).to_be_bytes());
    
    // Clear flags
    data.extend_from_slice(&clear_flags.to_be_bytes());
    
    // Clear color
    for &color in &clear_color {
        data.extend_from_slice(&color.to_be_bytes());
    }
    
    // Clear depth
    data.extend_from_slice(&clear_depth.to_be_bytes());
    
    // Clear stencil
    data.extend_from_slice(&clear_stencil.to_be_bytes());
    
    data
}

fn create_wait_for_idle_packet(flags: u32, reserved: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=2, opcode=0x79, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (2u32 << 16) | (0x79u32 << 8) | 0u32).to_be_bytes());
    
    // Flags and reserved
    data.extend_from_slice(&flags.to_be_bytes());
    data.extend_from_slice(&reserved.to_be_bytes());
    
    data
}

fn create_set_context_reg_packet(first_reg: u32, values: &[u32]) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=N+1, opcode=0x69, reserved=0
    let size = values.len() as u32 + 1;
    data.extend_from_slice(&((3u32 << 30) | (size << 16) | (0x69u32 << 8) | 0u32).to_be_bytes());
    
    // First register
    data.extend_from_slice(&first_reg.to_be_bytes());
    
    // Values
    for &value in values {
        data.extend_from_slice(&value.to_be_bytes());
    }
    
    data
}

fn create_set_vtx_resource_packet(stream: u32, base: u32, size_bytes: u32, stride: u32, format: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=8, opcode=0x6C, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (8u32 << 16) | (0x6Cu32 << 8) | 0u32).to_be_bytes());
    
    // Resource ID (stream)
    data.extend_from_slice(&stream.to_be_bytes());
    
    // Base address (0 for now)
    data.extend_from_slice(&(base as u64).to_be_bytes());
    
    // Size (in bytes)
    data.extend_from_slice(&size_bytes.to_be_bytes());
    
    // Stride (bytes per vertex)
    data.extend_from_slice(&stride.to_be_bytes());
    
    // Format (RGBA32F + UV)
    data.extend_from_slice(&format.to_be_bytes());
    
    data
}

fn create_draw_indx_packet(index_count: u32, start_index: u32, base_vertex: u32, flags: u32, index_buffer_base: u64, index_format: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=6, opcode=0x6E, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (6u32 << 16) | (0x6Eu32 << 8) | 0u32).to_be_bytes());
    
    // Draw parameters
    data.extend_from_slice(&index_count.to_be_bytes());
    data.extend_from_slice(&start_index.to_be_bytes());
    data.extend_from_slice(&base_vertex.to_be_bytes());
    data.extend_from_slice(&flags.to_be_bytes());
    data.extend_from_slice(&index_buffer_base.to_be_bytes());
    data.extend_from_slice(&index_format.to_be_bytes());
    
    data
}

fn create_png(frame_data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Simple PNG creation using image crate
    use image::{Rgba, RgbaImage};
    
    let mut img = RgbaImage::new(width, height);
    
    for (i, pixel) in frame_data.chunks(4).enumerate() {
        if i < (width * height) as usize {
            let x = (i as u32) % width;
            let y = (i as u32) / width;
            
            let rgba = Rgba([
                pixel.get(0).copied().unwrap_or(0),
                pixel.get(1).copied().unwrap_or(0),
                pixel.get(2).copied().unwrap_or(0),
                pixel.get(3).copied().unwrap_or(255),
            ]);
            
            img.put_pixel(x, y, rgba);
        }
    }
    
    let mut png_data = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png_data), image::ImageFormat::Png)?;
    
    Ok(png_data)
} 