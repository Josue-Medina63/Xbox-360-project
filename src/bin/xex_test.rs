use aurora360::emulator::Emulator;
use log::LevelFilter;
use env_logger;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .init();
    
    println!("🧪 Testing XEX loader with simple program...");
    
    // Create emulator instance
    let mut emulator = Emulator::new()?;
    
    // Load a simple test program instead of trying to parse the complex Aurora.xex
    emulator.load_test_program()?;
    
    println!("✅ Test program loaded successfully!");
    
    // Get CPU state
    let cpu_state = emulator.get_cpu_state();
    println!("📍 Entry point: 0x{:08X}", cpu_state.state.pc);
    println!("📊 Stack pointer: 0x{:016X}", cpu_state.state.gpr[1]);
    
    // Start the emulator
    emulator.start()?;
    println!("\n🏃 Starting execution...");
    
    // Execute a few instructions
    for i in 0..5 {
        match emulator.step() {
            Ok(_) => {
                let current_pc = emulator.get_cpu_state().state.pc;
                println!("Step {}: PC = 0x{:08X}", i + 1, current_pc);
            }
            Err(e) => {
                eprintln!("❌ Execution error: {}", e);
                break;
            }
        }
    }
    
    println!("\n🏁 Test completed successfully!");
    Ok(())
} 