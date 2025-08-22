use aurora360::gpu_xenos::*;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create output directory
    fs::create_dir_all("out")?;
    
    println!("🎮 Starting Simple 3D Demo...");
    
    // Initialize GPU
    let mut gpu = XenosGpu::new();
    gpu.start();
    
    // Create a simple command stream to render a triangle
    let mut commands = Vec::new();
    
    // Note: Using default viewport (no explicit viewport setup needed)
    
    // Set color target 0 (RGBA8, 800x600)
    commands.extend_from_slice(&create_set_context_reg_packet(0x3000, &[0x00000000, 0x00000000, 0x00000320])); // CB_COLOR0_BASE, PITCH, FORMAT
    
    // Set vertex format (position + color)
    commands.extend_from_slice(&create_set_context_reg_packet(0x4000, &[0x00000000, 0x00000000, 0x00000000])); // SQ_VTX_ATTRIBUTE_0
    
    // Upload vertex data (3 vertices: red, green, blue)
    let vertices = vec![
        -0.5, -0.5, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0,  // Red vertex
         0.5, -0.5, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0,  // Green vertex
         0.0,  0.5, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0,  // Blue vertex
    ];
    
    // Set vertex resource
    commands.extend_from_slice(&create_set_vtx_resource_packet(0, &vertices));
    
    // Set vertex control
    commands.extend_from_slice(&create_set_vtx_cntl_packet(3, 1));
    
    // Draw indexed triangle
    commands.extend_from_slice(&create_draw_indx_packet(3, 0, 0, 0));
    
    // Process commands
    gpu.process_pm4_data(&commands)?;
    
    // Process frame
    gpu.process_frame()?;
    
    // Resolve to PNG
    gpu.resolve_frame()?;
    let frame_data = gpu.get_frame_data()?;
    
    // Write PNG file
    let png_data = create_png(&frame_data, 800, 600)?;
    fs::write("out/simple_frame.png", png_data)?;
    
    // Write log
    let log = format!("GPU processed {} commands\n", commands.len() / 4);
    fs::write("out/simple.log", log)?;
    
    println!("✅ Triangle rendered successfully!");
    println!("📁 Output files created:");
    println!("   - out/simple_frame.png");
    println!("   - out/simple.log");
    
    gpu.stop();
    Ok(())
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
    
    // Header: type=3, size=4, opcode=0x6E, reserved=0
    data.extend_from_slice(&((3u32 << 30) | (4u32 << 16) | (0x6Eu32 << 8) | 0u32).to_be_bytes());
    
    // Draw parameters
    data.extend_from_slice(&index_count.to_be_bytes());
    data.extend_from_slice(&start_index.to_be_bytes());
    data.extend_from_slice(&base_vertex.to_be_bytes());
    data.extend_from_slice(&flags.to_be_bytes());
    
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