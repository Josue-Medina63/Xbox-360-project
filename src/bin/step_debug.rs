use aurora360::{Emulator, Result};

fn main() -> Result<()> {
    println!("=== Aurora360 Step Debug ===\n");
    
    // Create emulator
    let mut emulator = Emulator::new()?;
    println!("✅ Emulator created");
    
    // Load test program
    emulator.load_test_program()?;
    println!("✅ Test program loaded");
    
    // Start the emulator
    emulator.start()?;
    println!("✅ Emulator started");
    
    // Check initial state
    println!("\n=== Initial State ===");
    println!("CPU PC: 0x{:016X}", emulator.get_cpu_state().state.pc);
    println!("CPU r3: 0x{:016X}", emulator.get_cpu_state().state.gpr[3]);
    
    // Check first instruction
    let first_instruction = emulator.get_memory().read32(0x80000000)?;
    println!("First instruction: 0x{:08X}", first_instruction);
    
    // Step through first few instructions
    println!("\n=== Stepping Through Instructions ===");
    for step in 0..5 {
        let pc_before = emulator.get_cpu_state().state.pc;
        let r3_before = emulator.get_cpu_state().state.gpr[3];
        
        println!("Step {}: PC = 0x{:016X}, r3 = 0x{:016X}", step, pc_before, r3_before);
        
        // Execute one step
        emulator.step()?;
        
        let pc_after = emulator.get_cpu_state().state.pc;
        let r3_after = emulator.get_cpu_state().state.gpr[3];
        
        println!("  After: PC = 0x{:016X}, r3 = 0x{:016X}", pc_after, r3_after);
        println!("  PC change: 0x{:016X} -> 0x{:016X} (diff: {:+})", pc_before, pc_after, pc_after as i64 - pc_before as i64);
        
        if step == 0 {
            // Check what instruction was executed
            let instruction = emulator.get_memory().read32(pc_before as u32)?;
            println!("  Executed instruction: 0x{:08X}", instruction);
            
            // Decode it manually
            let opcode = (instruction >> 26) & 0x3F;
            let rd = ((instruction >> 21) & 0x1F) as u8;
            let ra = ((instruction >> 16) & 0x1F) as u8;
            let immediate = (instruction & 0xFFFF) as i16;
            
            println!("  Decoded: opcode=0x{:02X}, rd=r{}, ra=r{}, immediate={}", opcode, rd, ra, immediate);
        }
        
        println!();
    }
    
    println!("=== Step debug completed ===");
    Ok(())
} 