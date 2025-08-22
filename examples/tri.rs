use aurora360::gpu_xenos::*;
use std::fs;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create output directory
    fs::create_dir_all("out")?;
    
    // Initialize GPU
    let mut gpu = XenosGpu::new();
    gpu.start();
    
    // Create a simple command stream to render a triangle
    let mut commands = Vec::new();
    
    // Set viewport (640x480)
    commands.extend_from_slice(&create_set_context_reg_packet(0x2000, &[0x00000280, 0x000001E0])); // PA_SC_VIEWPORT_SCALE_X, Y
    
    // Set color target 0 (RGBA8, 640x480)
    commands.extend_from_slice(&create_set_context_reg_packet(0x3000, &[0x00000000, 0x00000000, 0x00000280])); // CB_COLOR0_BASE, PITCH, FORMAT
    
    // Set vertex format (position + color)
    commands.extend_from_slice(&create_set_context_reg_packet(0x4000, &[0x00000000, 0x00000000, 0x00000000])); // SQ_VTX_ATTRIBUTE_0
    
    // Upload vertex data (3 vertices: red, green, blue)
    let vertices = vec![
        -0.5, -0.5, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0,  // Red vertex
         0.5, -0.5, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0,  // Green vertex
         0.0,  0.5, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0,  // Blue vertex
    ];
    // Upload to guest memory (kernel region), big-endian floats
    let vtx_base: u32 = 0x80001000;
    gpu.upload_f32_be(vtx_base, &vertices)?;
    
    // Upload indices
    let _indices = vec![0u32, 1, 2];
    
    // Set vertex resource
    commands.extend_from_slice(&create_set_vtx_resource_packet(0, vtx_base, (vertices.len()*4) as u32, 32, 0x1));
    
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
    let png_data = create_png(&frame_data, 640, 480)?;
    fs::write("out/frame_0000.png", png_data)?;
    
    // Write log
    let log = format!("GPU processed {} commands\n", commands.len() / 4);
    fs::write("out/tri.log", log)?;
    
    println!("✅ Triangle rendered successfully!");
    println!("📁 Output files created:");
    println!("   - out/frame_0000.png");
    println!("   - out/tri.log");
    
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
    
    // Format (RGBA32F)
    data.extend_from_slice(&format.to_be_bytes());
    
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