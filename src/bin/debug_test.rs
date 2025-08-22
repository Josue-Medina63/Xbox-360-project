use aurora360::{Emulator, Result};

fn main() -> Result<()> {
    println!("=== Aurora360 Debug Test ===");
    
    // Create emulator
    let mut emulator = Emulator::new()?;
    println!("✅ Emulator created");
    
    // Load test program
    emulator.load_test_program()?;
    println!("✅ Test program loaded");
    
    // Check CPU state
    println!("CPU PC: 0x{:016X}", emulator.get_cpu_state().state.pc);
    println!("CPU r1: 0x{:016X}", emulator.get_cpu_state().state.gpr[1]);
    println!("CPU r3: 0x{:016X}", emulator.get_cpu_state().state.gpr[3]);
    
    // Check memory at program start
    let program_start = 0x80000000;
    let first_instruction = emulator.get_memory().read32(program_start)?;
    let second_instruction = emulator.get_memory().read32(program_start + 4)?;
    let third_instruction = emulator.get_memory().read32(program_start + 8)?;
    
    println!("Memory at 0x{:08X}: 0x{:08X}", program_start, first_instruction);
    println!("Memory at 0x{:08X}: 0x{:08X}", program_start + 4, second_instruction);
    println!("Memory at 0x{:08X}: 0x{:08X}", program_start + 8, third_instruction);
    
    // Start emulator
    emulator.start()?;
    println!("✅ Emulator started");
    
    // Execute a few steps
    for i in 0..10 {
        emulator.step()?;
        println!("Step {}: PC = 0x{:016X}, r3 = 0x{:016X}", 
                i, emulator.get_cpu_state().state.pc, emulator.get_cpu_state().state.gpr[3]);
    }
    
    println!("=== Debug test completed ===");
    Ok(())
} 