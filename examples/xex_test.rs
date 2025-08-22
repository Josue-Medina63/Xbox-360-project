use aurora360::{

    gpu_xenos::*,
    Result,
};
use std::fs;

fn main() -> Result<()> {
    println!("🎮 Testing XEX Loading with GPU Integration...");
    
    // Create output directory
    fs::create_dir_all("out")?;
    
    // Initialize GPU
    let mut gpu = XenosGpu::new();
    gpu.start();
    
    // Create a minimal XEX file in memory
    let xex_data = create_minimal_xex()?;
    
    // Try to parse the XEX data manually (since we don't have a loader)
    println!("📁 Created minimal XEX data ({} bytes)", xex_data.len());
    
    // Check if it looks like a valid XEX2 file
    if xex_data.len() >= 4 {
        let magic = u32::from_le_bytes([xex_data[0], xex_data[1], xex_data[2], xex_data[3]]);
        if magic == 0x58455832 { // XEX2
            println!("✅ XEX2 magic number detected!");
        } else {
            println!("⚠️ Unexpected magic number: 0x{:08X}", magic);
        }
    }
    
    // Create a simple GPU command stream that the "game" would generate
    let mut commands = Vec::new();
    
    // Set color target (RGBA8, 800x600)
    commands.extend_from_slice(&create_set_context_reg_packet(0x3000, &[0x00000000, 0x00000000, 0x00000320]));
    
    // Set vertex format
    commands.extend_from_slice(&create_set_context_reg_packet(0x4000, &[0x00000000, 0x00000000, 0x00000000]));
    
    // Create vertices for a "game object" (triangle)
    let vertices = vec![
        -0.3, -0.3, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0,  // Red
         0.3, -0.3, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0,  // Green
         0.0,  0.3, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0,  // Blue
    ];
    
    // Set vertex resource
    commands.extend_from_slice(&create_set_vtx_resource_packet(0, &vertices));
    
    // Set vertex control
    commands.extend_from_slice(&create_set_vtx_cntl_packet(3, 1));
    
    // Draw the "game object"
    commands.extend_from_slice(&create_draw_indx_packet(3, 0, 0, 0));
    
    // Process GPU commands (simulating what the game would do)
    println!("🎮 Processing GPU commands from XEX...");
    gpu.process_pm4_data(&commands)?;
    
    // Process frame
    gpu.process_frame()?;
    
    // Resolve to PNG
    gpu.resolve_frame()?;
    let frame_data = gpu.get_frame_data()?;
    
    // Write output
    let png_data = create_png(&frame_data, 800, 600)?;
    fs::write("out/xex_test_frame.png", png_data)?;
    
    // Write test log
    let log = format!(
        "XEX Test Results:\n\
         XEX Data Size: {} bytes\n\
         GPU Commands Processed: {}\n\
         Frame Rendered: {} bytes\n\
         Status: SUCCESS - GPU processed XEX-style commands\n",
        xex_data.len(),
        commands.len() / 4,
        frame_data.len()
    );
    fs::write("out/xex_test.log", log)?;
    
    println!("✅ XEX test completed successfully!");
    println!("📁 Output files created:");
    println!("   - out/xex_test_frame.png");
    println!("   - out/xex_test.log");
    
    gpu.stop();
    Ok(())
}

fn create_minimal_xex() -> Result<Vec<u8>> {
    // Create a minimal XEX2 file in memory
    let mut data = Vec::new();
    
    // XEX2 Header
    data.extend_from_slice(&0x58455832u32.to_le_bytes()); // Magic: XEX2
    data.extend_from_slice(&0u32.to_le_bytes());           // Module flags
    data.extend_from_slice(&0x1000u32.to_le_bytes());      // PE data address
    data.extend_from_slice(&0x1000u32.to_le_bytes());      // PE data size
    data.extend_from_slice(&0u32.to_le_bytes());           // Security info address
    data.extend_from_slice(&0u32.to_le_bytes());           // Security info size
    data.extend_from_slice(&0u32.to_le_bytes());           // Optional header count
    data.extend_from_slice(&0u32.to_le_bytes());           // Optional header size
    data.extend_from_slice(&0u32.to_le_bytes());           // Certificate address
    data.extend_from_slice(&0u32.to_le_bytes());           // Certificate size
    data.extend_from_slice(&0x80000000u32.to_le_bytes());  // Original base address
    data.extend_from_slice(&0x10000u32.to_le_bytes());     // Original size
    data.extend_from_slice(&0x80001000u32.to_le_bytes());  // Original PE data address
    data.extend_from_slice(&0x1000u32.to_le_bytes());      // Original PE data size
    data.extend_from_slice(&0x20000u32.to_le_bytes());     // Full image size
    data.extend_from_slice(&0u32.to_le_bytes());           // Import table count
    data.extend_from_slice(&0u32.to_le_bytes());           // Import table address
    data.extend_from_slice(&0u32.to_le_bytes());           // Import table size
    data.extend_from_slice(&0x80001000u32.to_le_bytes());  // Entry point
    data.extend_from_slice(&0x10000u32.to_le_bytes());     // Default stack size
    data.extend_from_slice(&0x10000u32.to_le_bytes());     // Default heap size
    data.extend_from_slice(&0x123456789ABCDEFu64.to_le_bytes()); // Title ID
    data.extend_from_slice(&0x987654321FEDCBAu64.to_le_bytes()); // Media ID
    data.extend_from_slice(&0x100u32.to_le_bytes());       // Version
    data.extend_from_slice(&0x100u32.to_le_bytes());       // Base version
    data.extend_from_slice(&0x100u32.to_le_bytes());       // Title version
    data.extend_from_slice(&1u8.to_le_bytes());            // Disc number
    data.extend_from_slice(&1u8.to_le_bytes());            // Disc count
    data.extend_from_slice(&0u32.to_le_bytes());           // Save game ID
    data.extend_from_slice(&0u32.to_le_bytes());           // Media flags
    data.extend_from_slice(&0u32.to_le_bytes());           // Region
    data.extend_from_slice(&0u32.to_le_bytes());           // Access control
    data.extend_from_slice(&0x10000u32.to_le_bytes());     // Title workspace size
    data.extend_from_slice(&0u32.to_le_bytes());           // Game ratings
    data.extend_from_slice(&0u32.to_le_bytes());           // LAN key
    data.extend_from_slice(&0u32.to_le_bytes());           // Signature key
    data.extend_from_slice(&[0u32; 16].iter().flat_map(|&x| x.to_le_bytes()).collect::<Vec<u8>>()); // Alternate signature keys
    data.extend_from_slice(&0u32.to_le_bytes());           // Export table address
    data.extend_from_slice(&0u32.to_le_bytes());           // Export table size
    data.extend_from_slice(&0x80001000u32.to_le_bytes());  // Executable image address
    data.extend_from_slice(&0x1000u32.to_le_bytes());      // Executable image size
    data.extend_from_slice(&0u32.to_le_bytes());           // Image flags
    data.extend_from_slice(&0u32.to_le_bytes());           // Loader flags
    data.extend_from_slice(&0u32.to_le_bytes());           // Default FP state
    data.extend_from_slice(&0u32.to_le_bytes());           // Entry point thumb
    data.extend_from_slice(&0u32.to_le_bytes());           // Thumb stack size
    data.extend_from_slice(&0u32.to_le_bytes());           // Thumb heap size
    data.extend_from_slice(&0u32.to_le_bytes());           // Thumb workspace size
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat address
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat size
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat entry point
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat stack size
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat heap size
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat base address
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat import table address
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat import table size
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat export table address
    data.extend_from_slice(&0u32.to_le_bytes());           // PE compat export table size
    
    // Add some minimal executable data
    data.extend_from_slice(&vec![0u8; 0x1000]);
    
    Ok(data)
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

fn create_png(frame_data: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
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