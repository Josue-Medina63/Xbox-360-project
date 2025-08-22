use aurora360::cpu::{PowerPCCpu, CpuMode};
use aurora360::memory::MemoryManager;
use aurora360::kernel::KernelRegistry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 SIMPLE AURORA360 EMULATOR TEST");
    println!("===================================");
    
    // Create CPU and memory
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new()?;
    
    println!("\n1️⃣ Testing CPU State:");
    assert_eq!(cpu.state.pc, 0x80000000);
    assert_eq!(cpu.state.mode, CpuMode::User);
    println!("✅ CPU state initialization correct");
    
    println!("\n2️⃣ Loading Test Instructions into Memory:");
    
    // Load some simple PowerPC instructions into memory
    let test_instructions = vec![
        0x38600005, // addi r3, r0, 5 (r3 = 0 + 5)
        0x38800003, // addi r4, r0, 3 (r4 = 0 + 3)
        0x7CA32000, // add r5, r3, r4 (r5 = r3 + r4)
        0x60061234, // ori r6, r0, 0x1234 (r6 = 0 | 0x1234)
        0x4BFFFFF8, // b .-8 (branch back 8 bytes - infinite loop)
    ];
    
    // Write instructions to memory starting at 0x80000000
    for (i, instruction) in test_instructions.iter().enumerate() {
        let address = 0x80000000 + (i * 4) as u32;
        memory.write32(address, *instruction)?;
        println!("   Wrote 0x{:08X} to address 0x{:08X}", instruction, address);
    }
    
    // Mark memory as executable
    memory.set_permissions(0x80000000, test_instructions.len() as u32 * 4, 
        aurora360::memory::MemoryPermissions::read_execute())?;
    println!("✅ Test instructions loaded into memory");
    
    println!("\n3️⃣ Testing Instruction Execution:");
    cpu.start();
    
    // Execute the first few instructions
    for i in 0..4 {
        println!("   Step {}: PC = 0x{:016X}", i, cpu.state.pc);
        
        // Fetch and decode instruction
        let instruction = cpu.fetch_instruction(&mut memory)?;
        let decoded = cpu.decode_instruction(instruction)?;
        
        println!("     Fetched: 0x{:08X} -> {:?}", instruction, decoded.instruction_type);
        
        // Debug: Show decoded instruction details
        if decoded.instruction_type == aurora360::cpu::InstructionType::Ori {
            println!("     DEBUG: ori instruction - rs={}, ra={}, immediate_unsigned=0x{:04X}", 
                decoded.rs, decoded.ra, decoded.immediate_unsigned);
        }
        
        // Debug: Show opcode extraction
        let opcode = (instruction >> 26) & 0x3F;
        println!("     DEBUG: Instruction 0x{:08X} -> opcode 0x{:02X} (decimal: {})", 
            instruction, opcode, opcode);
        
        // Execute instruction
        cpu.execute_instruction(&decoded, &mut memory, &mut kernel)?;
        
        println!("     Executed: PC now = 0x{:016X}", cpu.state.pc);
        
        // Show register state
        if i == 2 { // After the add instruction
            println!("     Registers: r3={}, r4={}, r5={}", 
                cpu.state.gpr[3], cpu.state.gpr[4], cpu.state.gpr[5]);
        }
        if i == 3 { // After the ori instruction
            println!("     Registers after ori: r6={} (should be 0x1234)", cpu.state.gpr[6]);
        }
    }
    
    println!("\n4️⃣ Verifying Results:");
    
    // Check that our instructions worked
    assert_eq!(cpu.state.gpr[3], 5, "r3 should be 5");
    assert_eq!(cpu.state.gpr[4], 3, "r4 should be 3");
    assert_eq!(cpu.state.gpr[5], 8, "r5 should be 8 (5+3)");
    assert_eq!(cpu.state.gpr[6], 0x1234, "r6 should be 0x1234");
    
    println!("✅ All register values correct!");
    println!("✅ Instruction execution working!");
    
    println!("\n5️⃣ Testing Memory Access:");
    
    // Test reading back the instructions we wrote
    for (i, expected_instruction) in test_instructions.iter().enumerate() {
        let address = 0x80000000 + (i * 4) as u32;
        let read_instruction = memory.read32(address)?;
        assert_eq!(read_instruction, *expected_instruction, 
            "Instruction at 0x{:08X} should be 0x{:08X}", address, expected_instruction);
    }
    
    println!("✅ Memory read/write working!");
    
    println!("\n6️⃣ Testing Branch Instruction:");
    
    // Execute the branch instruction (this will create an infinite loop)
    let instruction = cpu.fetch_instruction(&mut memory)?;
    let decoded = cpu.decode_instruction(instruction)?;
    println!("   Branch instruction: {:?}", decoded.instruction_type);
    
    let old_pc = cpu.state.pc;
    cpu.execute_instruction(&decoded, &mut memory, &mut kernel)?;
    let new_pc = cpu.state.pc;
    
    println!("   PC changed from 0x{:016X} to 0x{:016X}", old_pc, new_pc);
    println!("   Branch target: 0x{:016X}", new_pc);
    
    // The branch should have jumped back
    assert!(new_pc < old_pc, "Branch should have jumped backwards");
    println!("✅ Branch instruction working!");

    println!("\n7️⃣ Testing Conditional Branch + Compare:");

    // Reset PC to a new region and load a new test program that covers cmpwi + bc taken/not-taken
    	let base2: u32 = 0x80001000;
    cpu.state.pc = base2 as u64;

    let test_instructions2 = vec![
        0x38600005, // addi r3, r0, 5
        0x2C030005, // cmpwi cr0, r3, 5  (sets EQ)
        		0x41820008, // beq +8 (skip next)
        0x38E01111, // addi r7, r0, 0x1111 (should be skipped if branch taken)
        0x39002222, // addi r8, r0, 0x2222 (branch target)
        0x2C030004, // cmpwi cr0, r3, 4  (GT, so EQ not set)
        		0x41820008, // beq +8 (should NOT be taken)
        0x39200001, // addi r9, r0, 1      (should execute)
        0x340AABCD, // oris r10, r0, 0xABCD => r10 = 0xABCD0000
        		0x294B00F0, // andis r11, r10, 0x00F0 => r11 = r10 & (0x00F0 << 16) = 0x00C00000
        0x694D00F0, // xori r13, r10, 0x00F0 => r13 = 0xABCD00F0
    ];

    for (i, instruction) in test_instructions2.iter().enumerate() {
        let address = base2 + (i * 4) as u32;
        memory.write32(address, *instruction)?;
    }
    memory.set_permissions(base2, test_instructions2.len() as u32 * 4,
        aurora360::memory::MemoryPermissions::read_execute())?;

    // Execute all instructions in the second program
    for _ in 0..test_instructions2.len() {
        let instruction = cpu.fetch_instruction(&mut memory)?;
        let decoded = cpu.decode_instruction(instruction)?;
        cpu.execute_instruction(&decoded, &mut memory, &mut kernel)?;
    }

    // Assertions for the second program
    assert_eq!(cpu.state.gpr[7], 0, "r7 should be 0 (branch taken skipped it)");
    assert_eq!(cpu.state.gpr[8], 0x2222, "r8 should be 0x2222 (branch target executed)");
    assert_eq!(cpu.state.gpr[9], 1, "r9 should be 1 (branch not taken executed)");
    assert_eq!(cpu.state.gpr[10], 0xABCD0000, "r10 should be 0xABCD0000 (oris)");
    	assert_eq!(cpu.state.gpr[11], 0x00C00000, "r11 should be 0x00C00000 (andis)");
    assert_eq!(cpu.state.gpr[13], 0xABCD00F0, "r13 should be 0xABCD00F0 (xori)");

    println!("✅ cmpwi + bc (taken/not-taken) working!");
    println!("✅ oris/andi/xori working!");

    println!("\n🎉 ALL TESTS PASSED! AURORA360 EMULATOR IS WORKING!");
    println!("🚀 Your Xbox 360 emulator can execute real PowerPC instructions!");
    
    Ok(())
} 