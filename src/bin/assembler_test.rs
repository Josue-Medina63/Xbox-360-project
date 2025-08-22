use aurora360::assembler::PowerPCAssembler;
use aurora360::cpu::PowerPCCpu;
use aurora360::memory::MemoryManager;
use aurora360::kernel::KernelRegistry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 POWERPC ASSEMBLER + EMULATOR TEST");
    println!("=====================================");
    
    // Create assembler
    let mut assembler = PowerPCAssembler::new(0x80000000);
    
    // Define a simple program in PowerPC assembly
    let program = vec![
        "addi r3, r0, 10",      // r3 = 0 + 10 = 10
        "addi r4, r0, 5",       // r4 = 0 + 5 = 5
        "add r5, r3, r4",       // r5 = r3 + r4 = 15
        "ori r6, r0, 0x1234",   // r6 = 0 | 0x1234 = 0x1234
        "subi r7, r5, 3",       // r7 = r5 - 3 = 12
        "cmpwi cr0, r5, 15",    // Compare r5 with 15 (should be equal)
        "beq +8",               // Branch if equal, skip next instruction
        "addi r8, r0, 1",       // r8 = 1 (should be skipped if branch taken)
        "addi r9, r0, 2",       // r9 = 2 (target of branch)
        "b -8",                 // Branch back to create loop
    ];
    
    println!("\n1️⃣ Assembling PowerPC program:");
    for (i, mnemonic) in program.iter().enumerate() {
        println!("   {:2}: {}", i, mnemonic);
    }
    
    // Assemble the program
    let instructions = assembler.assemble_program(&program)?;
    
    println!("\n2️⃣ Assembled machine code:");
    for (i, instruction) in instructions.iter().enumerate() {
        println!("   {:2}: 0x{:08X}", i, instruction);
    }
    
    // Create CPU and memory
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new()?;
    
    // Set up memory permissions
    memory.set_permissions(0x80000000, 4096, 
        aurora360::memory::MemoryPermissions::read_write_execute())?;
    
    // Load the assembled program into memory
    println!("\n3️⃣ Loading program into memory:");
    for (i, instruction) in instructions.iter().enumerate() {
        let address = 0x80000000 + (i * 4) as u32;
        memory.write32(address, *instruction)?;
        println!("   Loaded 0x{:08X} at 0x{:016X}", instruction, address);
    }
    
    // Execute the program step by step
    println!("\n4️⃣ Executing program:");
    let mut step_count = 0;
    let max_steps = 20; // Prevent infinite loops
    
    while step_count < max_steps {
        step_count += 1;
        
        println!("\n   Step {}: PC = 0x{:016X}", step_count, cpu.state.pc);
        
        // Fetch and decode instruction
        let instruction = cpu.fetch_instruction(&mut memory)?;
        let decoded = cpu.decode_instruction(instruction)?;
        
        println!("     Fetched: 0x{:08X} -> {:?}", instruction, decoded.instruction_type);
        
        // Show register state before execution
        println!("     Registers: r3={}, r4={}, r5={}, r6={}, r7={}, r8={}, r9={}", 
            cpu.state.gpr[3], cpu.state.gpr[4], cpu.state.gpr[5], 
            cpu.state.gpr[6], cpu.state.gpr[7], cpu.state.gpr[8], cpu.state.gpr[9]);
        
        // Execute instruction
        cpu.execute_instruction(&decoded, &mut memory, &mut kernel)?;
        
        // Check if we've reached the end of our program
        if cpu.state.pc >= 0x80000000 + (instructions.len() * 4) as u64 {
            println!("     Reached end of program");
            break;
        }
        
        // Check for infinite loops (PC going backwards)
        if cpu.state.pc < 0x80000000 {
            println!("     PC went backwards, likely infinite loop - stopping");
            break;
        }
    }
    
    println!("\n5️⃣ Final register state:");
    println!("   r3: {} (0x{:X})", cpu.state.gpr[3], cpu.state.gpr[3]);
    println!("   r4: {} (0x{:X})", cpu.state.gpr[4], cpu.state.gpr[4]);
    println!("   r5: {} (0x{:X})", cpu.state.gpr[5], cpu.state.gpr[5]);
    println!("   r6: {} (0x{:X})", cpu.state.gpr[6], cpu.state.gpr[6]);
    println!("   r7: {} (0x{:X})", cpu.state.gpr[7], cpu.state.gpr[7]);
    println!("   r8: {} (0x{:X})", cpu.state.gpr[8], cpu.state.gpr[8]);
    println!("   r9: {} (0x{:X})", cpu.state.gpr[9], cpu.state.gpr[9]);
    
    // Verify expected results
    println!("\n6️⃣ Verification:");
    assert_eq!(cpu.state.gpr[3], 10, "r3 should be 10");
    assert_eq!(cpu.state.gpr[4], 5, "r4 should be 5");
    assert_eq!(cpu.state.gpr[5], 15, "r5 should be 15");
    assert_eq!(cpu.state.gpr[6], 0x1234, "r6 should be 0x1234");
    assert_eq!(cpu.state.gpr[7], 12, "r7 should be 12");
    println!("   ✅ All register values correct!");
    
    println!("\n🎉 PowerPC assembler + emulator test completed successfully!");
    println!("   - Assembled {} instructions", instructions.len());
    println!("   - Executed {} steps", step_count);
    println!("   - All register values verified");
    
    Ok(())
} 