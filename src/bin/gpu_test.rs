//! Comprehensive GPU Test Program
//! Tests all major GPU functionality including rendering, textures, and shaders

use aurora360::gpu::*;
use anyhow::Result;

fn main() -> Result<()> {
    println!("=== Aurora360 GPU Test Program ===");
    
    // Create GPU
    let mut gpu = XenosGpu::new();
    println!("✅ GPU created");
    
    // Start GPU
    gpu.start();
    println!("✅ GPU started");
    
    // Test 1: Create render target
    println!("\n🎨 Test 1: Creating render target");
    let render_target_id = gpu.create_render_target(1280, 720, TextureFormat::R8G8B8A8)?;
    println!("✅ Created render target {}: 1280x720 RGBA8", render_target_id);
    
    // Test 2: Clear screen with different colors
    println!("\n🎨 Test 2: Clearing screen with colors");
    
    // Clear with red
    gpu.clear_screen([1.0, 0.0, 0.0, 1.0])?;
    println!("✅ Cleared screen with red");
    
    // Clear with blue
    gpu.clear_screen([0.0, 0.0, 1.0, 1.0])?;
    println!("✅ Cleared screen with blue");
    
    // Clear with green
    gpu.clear_screen([0.0, 1.0, 0.0, 1.0])?;
    println!("✅ Cleared screen with green");
    
    // Test 3: Create textures
    println!("\n🖼️ Test 3: Creating textures");
    
    let texture1_id = gpu.create_texture(256, 256, TextureFormat::R8G8B8, None)?;
    println!("✅ Created texture {}: 256x256 RGB", texture1_id);
    
    let texture2_id = gpu.create_texture(512, 512, TextureFormat::R8G8B8A8, None)?;
    println!("✅ Created texture {}: 512x512 RGBA", texture2_id);
    
    // Test 4: Create vertex and index buffers
    println!("\n📊 Test 4: Creating buffers");
    
    // Create vertex data for a simple triangle
    let vertex_data = vec![
        // Position (x, y, z) - 3 floats per vertex
        0.0, 0.5, 0.0,   // Top vertex
        -0.5, -0.5, 0.0, // Bottom left
        0.5, -0.5, 0.0,  // Bottom right
    ];
    
    // Convert f32 to bytes
    let vertex_bytes: Vec<u8> = vertex_data.iter()
        .flat_map(|&f: &f32| f.to_le_bytes().to_vec())
        .collect();
    
    let vertex_buffer_id = gpu.create_vertex_buffer(vertex_bytes, 12, 3)?; // 12 bytes per vertex (3 floats * 4 bytes)
    println!("✅ Created vertex buffer {}: 3 vertices", vertex_buffer_id);
    
    // Create index data
    let index_data = vec![0, 1, 2]; // Triangle indices
    let index_buffer_id = gpu.create_index_buffer(index_data, IndexFormat::U16, 3)?;
    println!("✅ Created index buffer {}: 3 indices", index_buffer_id);
    
    // Test 5: Create shaders
    println!("\n🔧 Test 5: Creating shaders");
    
    let vertex_shader_code = b"// Simple vertex shader\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }".to_vec();
    let vertex_shader_id = gpu.create_shader(ShaderType::Vertex, vertex_shader_code)?;
    println!("✅ Created vertex shader {}", vertex_shader_id);
    
    let pixel_shader_code = b"// Simple pixel shader\nvoid main() { gl_FragColor = vec4(1.0, 0.0, 0.0, 1.0); }".to_vec();
    let pixel_shader_id = gpu.create_shader(ShaderType::Pixel, pixel_shader_code)?;
    println!("✅ Created pixel shader {}", pixel_shader_id);
    
    // Test 6: Submit and execute commands
    println!("\n🚀 Test 6: Submitting and executing commands");
    
    // Submit clear command
    let clear_cmd = GpuCommand::Clear(ClearCommand {
        flags: ClearFlags {
            color: true,
            depth: true,
            stencil: false,
        },
        color: [0.5, 0.5, 0.5, 1.0], // Gray
        depth: 0.0,
        stencil: 0,
    });
    gpu.submit_command(clear_cmd);
    println!("✅ Submitted clear command");
    
    // Submit draw command
    let draw_cmd = GpuCommand::Draw(DrawCommand {
        primitive_type: PrimitiveType::TriangleList,
        vertex_count: 3,
        start_vertex: 0,
        index_count: 3,
        start_index: 0,
        base_vertex: 0,
    });
    gpu.submit_command(draw_cmd);
    println!("✅ Submitted draw command");
    
    // Submit viewport command
    let viewport_cmd = GpuCommand::SetViewport(SetViewportCommand {
        viewport: Viewport {
            x: 0.0,
            y: 0.0,
            width: 1280.0,
            height: 720.0,
            min_depth: 0.0,
            max_depth: 1.0,
        },
    });
    gpu.submit_command(viewport_cmd);
    println!("✅ Submitted viewport command");
    
    // Execute commands
    gpu.update()?;
    println!("✅ Executed all commands");
    
    // Test 7: Get GPU stats
    println!("\n📊 Test 7: GPU Statistics");
    let stats = gpu.get_stats();
    println!("✅ Frame count: {}", stats.frame_count);
    println!("✅ Render target count: {}", stats.render_target_count);
    println!("✅ Texture count: {}", stats.texture_count);
    println!("✅ Vertex buffer count: {}", stats.vertex_buffer_count);
    println!("✅ Index buffer count: {}", stats.index_buffer_count);
    println!("✅ Shader count: {}", stats.shader_count);
    println!("✅ Command buffer size: {}", stats.command_buffer_size);
    
    // Test 8: Test different primitive types
    println!("\n🔺 Test 8: Testing different primitive types");
    
    // Test line list
    let line_cmd = GpuCommand::Draw(DrawCommand {
        primitive_type: PrimitiveType::LineList,
        vertex_count: 4,
        start_vertex: 0,
        index_count: 0,
        start_index: 0,
        base_vertex: 0,
    });
    gpu.submit_command(line_cmd);
    println!("✅ Submitted line list command");
    
    // Test point list
    let point_cmd = GpuCommand::Draw(DrawCommand {
        primitive_type: PrimitiveType::PointList,
        vertex_count: 5,
        start_vertex: 0,
        index_count: 0,
        start_index: 0,
        base_vertex: 0,
    });
    gpu.submit_command(point_cmd);
    println!("✅ Submitted point list command");
    
    // Execute new commands
    gpu.update()?;
    println!("✅ Executed primitive type commands");
    
    // Test 9: Test state changes
    println!("\n⚙️ Test 9: Testing state changes");
    
    // Change blend state
    let blend_cmd = GpuCommand::SetBlendState(SetBlendStateCommand {
        blend_state: BlendState {
            enabled: true,
            src_blend: BlendFactor::SrcAlpha,
            dest_blend: BlendFactor::InvSrcAlpha,
            blend_op: BlendOperation::Add,
        },
    });
    gpu.submit_command(blend_cmd);
    println!("✅ Submitted blend state command");
    
    // Change depth stencil state
    let depth_cmd = GpuCommand::SetDepthStencilState(SetDepthStencilStateCommand {
        depth_stencil_state: DepthStencilState {
            depth_test_enabled: true,
            depth_write_enabled: true,
            depth_func: ComparisonFunc::LessEqual,
            stencil_test_enabled: true,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
        },
    });
    gpu.submit_command(depth_cmd);
    println!("✅ Submitted depth stencil state command");
    
    // Execute state change commands
    gpu.update()?;
    println!("✅ Executed state change commands");
    
    // Test 10: Test texture binding
    println!("\n🖼️ Test 10: Testing texture binding");
    
    let texture_cmd = GpuCommand::SetTexture(SetTextureCommand {
        slot: 0,
        texture_id: texture1_id,
    });
    gpu.submit_command(texture_cmd);
    println!("✅ Submitted texture binding command");
    
    // Test buffer binding
    let vb_cmd = GpuCommand::SetVertexBuffer(SetVertexBufferCommand {
        slot: 0,
        vertex_buffer_id: vertex_buffer_id,
    });
    gpu.submit_command(vb_cmd);
    println!("✅ Submitted vertex buffer binding command");
    
    let ib_cmd = GpuCommand::SetIndexBuffer(SetIndexBufferCommand {
        index_buffer_id: index_buffer_id,
    });
    gpu.submit_command(ib_cmd);
    println!("✅ Submitted index buffer binding command");
    
    // Execute binding commands
    gpu.update()?;
    println!("✅ Executed binding commands");
    
    // Final stats
    println!("\n📊 Final GPU Statistics:");
    let final_stats = gpu.get_stats();
    println!("✅ Frame count: {}", final_stats.frame_count);
    println!("✅ Command buffer size: {}", final_stats.command_buffer_size);
    
    // Stop GPU
    gpu.stop();
    println!("✅ GPU stopped");
    
    println!("\n🎉 All GPU tests completed successfully!");
    Ok(())
} 