use aurora360::gpu_xenos::*;
use std::fs;
use std::time::{Duration, Instant};

const WINDOW_WIDTH: u32 = 800;
const WINDOW_HEIGHT: u32 = 600;
const FPS_TARGET: u32 = 60;
const FRAME_TIME: Duration = Duration::from_millis(1000 / FPS_TARGET as u64);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create output directory
    fs::create_dir_all("out")?;
    
    println!("🎮 Starting 3D Cube Demo...");
    println!("Controls: WASD to rotate, Space to pause, Q to quit");
    
    // Initialize GPU
    let mut gpu = XenosGpu::new();
    gpu.start();
    
    // Game state
    let mut rotation_x = 0.0f32;
    let mut rotation_y = 0.0f32;
    let paused = false;
    let mut frame_count = 0;
    let start_time = Instant::now();
    
    // Main game loop
    loop {
        let frame_start = Instant::now();
        
        // Update rotation
        if !paused {
            rotation_x += 1.0; // 1 degree per frame
            rotation_y += 0.5;  // 0.5 degrees per frame
        }
        
        // Render frame
        render_frame(&mut gpu, rotation_x, rotation_y, frame_count)?;
        
        // Calculate and display FPS
        let elapsed = start_time.elapsed();
        let fps = frame_count as f64 / elapsed.as_secs_f64();
        
        if frame_count % 60 == 0 {
            println!("🎯 Frame: {}, FPS: {:.1}, Rotation: ({:.1}, {:.1})", 
                    frame_count, fps, rotation_x, rotation_y);
        }
        
        frame_count += 1;
        
        // Frame rate limiting
        let frame_duration = frame_start.elapsed();
        if frame_duration < FRAME_TIME {
            std::thread::sleep(FRAME_TIME - frame_duration);
        }
        
        // Save every 60th frame (1 FPS for demo)
        if frame_count % 60 == 0 {
            let frame_data = gpu.get_frame_data()?;
            let png_data = create_png(&frame_data, WINDOW_WIDTH, WINDOW_HEIGHT)?;
            let filename = format!("out/cube_frame_{:04}.png", frame_count / 60);
            fs::write(&filename, png_data)?;
            println!("💾 Saved frame: {}", filename);
        }
        
        // Demo runs for 300 frames (5 seconds at 60 FPS)
        if frame_count >= 300 {
            println!("✅ Demo complete! Rendered {} frames", frame_count);
            break;
        }
    }
    
    gpu.stop();
    Ok(())
}

fn render_frame(gpu: &mut XenosGpu, rot_x: f32, rot_y: f32, frame: u32) -> Result<(), Box<dyn std::error::Error>> {
    // Clear the frame
    gpu.process_pm4_data(&create_clear_frame_packet())?;
    
    // Set viewport and render target
    gpu.process_pm4_data(&create_viewport_packet())?;
    
    // Render rotating cube
    render_cube(gpu, rot_x, rot_y, frame)?;
    
    // Render pyramid
    render_pyramid(gpu, rot_x * 0.7, rot_y * 1.3, frame)?;
    
    // Process frame
    gpu.process_frame()?;
    
    Ok(())
}

fn render_cube(gpu: &mut XenosGpu, rot_x: f32, rot_y: f32, _frame: u32) -> Result<(), Box<dyn std::error::Error>> {
    // Create cube vertices with rotation
    let cube_vertices = create_cube_vertices(rot_x, rot_y);
    
    // Set vertex resource
    gpu.process_pm4_data(&create_set_vtx_resource_packet(0, &cube_vertices))?;
    
    // Set vertex control
    gpu.process_pm4_data(&create_set_vtx_cntl_packet(24, 1))?;
    
    // Draw cube (6 faces * 4 vertices each)
    gpu.process_pm4_data(&create_draw_indx_packet(24, 0, 0, 0))?;
    
    Ok(())
}

fn render_pyramid(gpu: &mut XenosGpu, rot_x: f32, rot_y: f32, _frame: u32) -> Result<(), Box<dyn std::error::Error>> {
    // Create pyramid vertices
    let pyramid_vertices = create_pyramid_vertices(rot_x, rot_y);
    
    // Set vertex resource
    gpu.process_pm4_data(&create_set_vtx_resource_packet(1, &pyramid_vertices))?;
    
    // Set vertex control
    gpu.process_pm4_data(&create_set_vtx_cntl_packet(12, 1))?;
    
    // Draw pyramid (4 triangular faces * 3 vertices each)
    gpu.process_pm4_data(&create_draw_indx_packet(12, 0, 0, 0))?;
    
    Ok(())
}

fn create_cube_vertices(rot_x: f32, rot_y: f32) -> Vec<f32> {
    let mut vertices = Vec::new();
    
    // Cube size and position
    let size = 0.3;
    let center_x = 0.0;
    let center_y = 0.0;
    let center_z = 0.0;
    
    // Convert rotation to radians
    let rx = rot_x.to_radians();
    let ry = rot_y.to_radians();
    
    // Cube corners (8 vertices)
    let corners = [
        [-size, -size, -size], [size, -size, -size], [size, size, -size], [-size, size, -size],
        [-size, -size, size], [size, -size, size], [size, size, size], [-size, size, size],
    ];
    
    // Rotate and position corners
    let rotated_corners: Vec<[f32; 3]> = corners.iter().map(|&[x, y, z]| {
        // Apply rotation around Y axis
        let cos_y = ry.cos();
        let sin_y = ry.sin();
        let x1 = x * cos_y - z * sin_y;
        let z1 = x * sin_y + z * cos_y;
        
        // Apply rotation around X axis
        let cos_x = rx.cos();
        let sin_x = rx.sin();
        let y1 = y * cos_x - z1 * sin_x;
        let z2 = y * sin_x + z1 * cos_x;
        
        [x1 + center_x, y1 + center_y, z2 + center_z]
    }).collect();
    
    // Create faces (6 faces, 4 vertices each)
    let faces = [
        // Front face (red)
        (0, 1, 2, 3, [1.0, 0.0, 0.0, 1.0]),
        // Back face (green)
        (5, 4, 7, 6, [0.0, 1.0, 0.0, 1.0]),
        // Left face (blue)
        (4, 0, 3, 7, [0.0, 0.0, 1.0, 1.0]),
        // Right face (yellow)
        (1, 5, 6, 2, [1.0, 1.0, 0.0, 1.0]),
        // Top face (magenta)
        (3, 2, 6, 7, [1.0, 0.0, 1.0, 1.0]),
        // Bottom face (cyan)
        (4, 5, 1, 0, [0.0, 1.0, 1.0, 1.0]),
    ];
    
    for (i, j, k, l, color) in faces {
        let v1 = rotated_corners[i];
        let v2 = rotated_corners[j];
        let v3 = rotated_corners[k];
        let v4 = rotated_corners[l];
        
        // Add vertices for this face (2 triangles)
        // Triangle 1
        vertices.extend_from_slice(&[v1[0], v1[1], v1[2], 1.0, color[0], color[1], color[2], color[3]]);
        vertices.extend_from_slice(&[v2[0], v2[1], v2[2], 1.0, color[0], color[1], color[2], color[3]]);
        vertices.extend_from_slice(&[v3[0], v3[1], v3[2], 1.0, color[0], color[1], color[2], color[3]]);
        
        // Triangle 2
        vertices.extend_from_slice(&[v1[0], v1[1], v1[2], 1.0, color[0], color[1], color[2], color[3]]);
        vertices.extend_from_slice(&[v3[0], v3[1], v3[2], 1.0, color[0], color[1], color[2], color[3]]);
        vertices.extend_from_slice(&[v4[0], v4[1], v4[2], 1.0, color[0], color[1], color[2], color[3]]);
    }
    
    vertices
}

fn create_pyramid_vertices(rot_x: f32, rot_y: f32) -> Vec<f32> {
    let mut vertices = Vec::new();
    
    // Pyramid size and position
    let size = 0.2;
    let height = 0.4;
    let center_x = 0.6;
    let center_y = 0.0;
    let center_z = 0.0;
    
    // Convert rotation to radians
    let rx = rot_x.to_radians();
    let ry = rot_y.to_radians();
    
    // Pyramid base corners
    let base_corners = [
        [-size, -height/2.0, -size],
        [size, -height/2.0, -size],
        [size, -height/2.0, size],
        [-size, -height/2.0, size],
    ];
    
    // Pyramid apex
    let apex = [0.0, height/2.0, 0.0];
    
    // Rotate and position corners
    let rotated_base: Vec<[f32; 3]> = base_corners.iter().map(|&[x, y, z]| {
        // Apply rotation around Y axis
        let cos_y = ry.cos();
        let sin_y = ry.sin();
        let x1 = x * cos_y - z * sin_y;
        let z1 = x * sin_y + z * cos_y;
        
        // Apply rotation around X axis
        let cos_x = rx.cos();
        let sin_x = rx.sin();
        let y1 = y * cos_x - z1 * sin_x;
        let z2 = y * sin_x + z1 * cos_x;
        
        [x1 + center_x, y1 + center_y, z2 + center_z]
    }).collect();
    
    let rotated_apex = {
        let [x, y, z] = apex;
        let cos_y = ry.cos();
        let sin_y = ry.sin();
        let x1 = x * cos_y - z * sin_y;
        let z1 = x * sin_y + z * cos_y;
        
        let cos_x = rx.cos();
        let sin_x = rx.sin();
        let y1 = y * cos_x - z1 * sin_x;
        let z2 = y * sin_x + z1 * cos_x;
        
        [x1 + center_x, y1 + center_y, z2 + center_z]
    };
    
    // Create faces (4 triangular faces + base)
    let faces = [
        // Side faces (different colors)
        (rotated_base[0], rotated_base[1], rotated_apex, [1.0, 0.5, 0.0, 1.0]), // Orange
        (rotated_base[1], rotated_base[2], rotated_apex, [0.5, 0.0, 1.0, 1.0]), // Purple
        (rotated_base[2], rotated_base[3], rotated_apex, [0.0, 1.0, 0.5, 1.0]), // Green-blue
        (rotated_base[3], rotated_base[0], rotated_apex, [1.0, 0.0, 0.5, 1.0]), // Pink
    ];
    
    for (v1, v2, v3, color) in faces {
        vertices.extend_from_slice(&[v1[0], v1[1], v1[2], 1.0, color[0], color[1], color[2], color[3]]);
        vertices.extend_from_slice(&[v2[0], v2[1], v2[2], 1.0, color[0], color[1], color[2], color[3]]);
        vertices.extend_from_slice(&[v3[0], v3[1], v3[2], 1.0, color[0], color[1], color[2], color[3]]);
    }
    
    vertices
}

fn create_clear_frame_packet() -> Vec<u8> {
    // Set color target 0 (RGBA8, 800x600)
    create_set_context_reg_packet(0x3000, &[0x00000000, 0x00000000, 0x00000320]) // CB_COLOR0_BASE, PITCH, FORMAT
}

fn create_viewport_packet() -> Vec<u8> {
    create_set_context_reg_packet(0x2000, &[WINDOW_WIDTH, WINDOW_HEIGHT]) // PA_SC_VIEWPORT_SCALE_X, Y
}

fn create_set_context_reg_packet(first_reg: u32, values: &[u32]) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=N+1, opcode=0x69, reserved=0
    // Size includes: header(1) + first_reg(1) + values(N)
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

fn create_set_vtx_resource_packet(stream: u32, vertices: &[f32]) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=8, opcode=0x6C, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (8u32 << 16) | (0x6Cu32 << 8) | 0u32).to_be_bytes());
    
    // Resource ID (stream)
    data.extend_from_slice(&stream.to_be_bytes());
    
    // Base address (0 for now)
    data.extend_from_slice(&0u64.to_be_bytes());
    
    // Size (in bytes)
    data.extend_from_slice(&(vertices.len() as u32 * 4).to_be_bytes());
    
    // Stride (bytes per vertex)
    data.extend_from_slice(&16u32.to_be_bytes());
    
    // Format (RGBA32F)
    data.extend_from_slice(&0x1u32.to_be_bytes());
    
    data
}

fn create_set_vtx_cntl_packet(vertex_count: u32, instance_count: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=3, opcode=0x6D, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (3u32 << 16) | (0x6Du32 << 8) | 0u32).to_be_bytes());
    
    // Flags, vertex count, instance count
    data.extend_from_slice(&0u32.to_be_bytes()); // flags
    data.extend_from_slice(&vertex_count.to_be_bytes());
    data.extend_from_slice(&instance_count.to_be_bytes());
    
    data
}

fn create_draw_indx_packet(index_count: u32, start_index: u32, base_vertex: u32, flags: u32) -> Vec<u8> {
    let mut data = Vec::new();
    
    // Header: type=3, size=6, opcode=0x6E, reserved=0
    // Size includes: header(1) + index_count(1) + start_index(1) + base_vertex(1) + flags(1) + index_base(2) + index_format(1)
    data.extend_from_slice(&((3u32 << 30) | (6u32 << 16) | (0x6Eu32 << 8) | 0u32).to_be_bytes());
    
    // Draw parameters
    data.extend_from_slice(&index_count.to_be_bytes());
    data.extend_from_slice(&start_index.to_be_bytes());
    data.extend_from_slice(&base_vertex.to_be_bytes());
    data.extend_from_slice(&flags.to_be_bytes());
    
    // Index buffer base address (0 for now)
    data.extend_from_slice(&0u64.to_be_bytes());
    
    // Index format (0x2 = 32-bit indices)
    data.extend_from_slice(&0x2u32.to_be_bytes());
    
    data
}

fn create_png(frame_data: &[u8], width: u32, height: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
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