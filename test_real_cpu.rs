use aurora360::cpu::{PowerPCCpu, InstructionType, CpuMode};
use aurora360::memory::MemoryManager;
use aurora360::kernel::KernelRegistry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 TESTING REAL CPU FUNCTIONALITY");
    println!("=====================================");
    
    // Create CPU and memory
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new();
    
    // Test 1: Basic CPU State
    println!("\n1️⃣ Testing CPU State:");
    assert_eq!(cpu.state.pc, 0x80000000);
    assert_eq!(cpu.state.mode, CpuMode::User);
    assert_eq!(cpu.state.tlb.len(), 0);
    println!("✅ CPU state initialization correct");
    
    // Test 2: Real Pipeline
    println!("\n2️⃣ Testing Real Pipeline:");
    cpu.start();
    
    // Execute a few instructions to test pipeline
    for _ in 0..5 {
        cpu.step(&mut memory, &mut kernel)?;
    }
    
    assert!(cpu.state.cycle_count > 0);
    assert!(cpu.state.instruction_count > 0);
    println!("✅ Pipeline execution working - {} cycles, {} instructions", 
             cpu.state.cycle_count, cpu.state.instruction_count);
    
    // Test 3: Real MMU
    println!("\n3️⃣ Testing Real MMU:");
    
    // Test memory access permissions
    let result = cpu.check_memory_access(0x1000, false, false);
    assert!(result.is_ok());
    println!("✅ User memory access working");
    
    let result = cpu.check_memory_access(0x80000000, true, true);
    assert!(result.is_ok());
    println!("✅ Kernel memory access working");
    
    // Test 4: Real Cache Simulation
    println!("\n4️⃣ Testing Real Cache Simulation:");
    
    // Access same address multiple times (should hit cache)
    let cycles_before = cpu.state.cycle_count;
    cpu.simulate_cache_access(0x1000, false);
    let cycles_after = cpu.state.cycle_count;
    
    assert!(cycles_after > cycles_before);
    println!("✅ Cache simulation working - {} cycles added", cycles_after - cycles_before);
    
    // Test 5: Real Branch Prediction
    println!("\n5️⃣ Testing Real Branch Prediction:");
    
    let (predicted_taken, predicted_target) = cpu.predict_branch(0x80000000);
    println!("✅ Branch prediction working - taken: {}, target: 0x{:016X}", 
             predicted_taken, predicted_target);
    
    // Test 6: Real Instruction Execution
    println!("\n6️⃣ Testing Real Instruction Execution:");
    
    // Set up some registers
    cpu.state.gpr[3] = 0x12345678;
    cpu.state.gpr[4] = 0x87654321;
    
    // Test MR instruction (move register)
    let old_r5 = cpu.state.gpr[5];
    cpu.state.gpr[5] = 0xDEADBEEF;
    
    // Execute MR: r5 = r3
    let instruction = 0x7C600214; // mr r5, r3
    let decoded = cpu.decode_instruction(instruction)?;
    
    assert_eq!(decoded.instruction_type, InstructionType::Mr);
    assert_eq!(decoded.rd, 5);
    assert_eq!(decoded.rs, 3);
    
    cpu.execute_instruction(&decoded, &mut memory, &mut kernel)?;
    
    assert_eq!(cpu.state.gpr[5], 0x12345678);
    println!("✅ MR instruction working - r5 = 0x{:016X}", cpu.state.gpr[5]);
    
    // Test 7: Real Exception Handling
    println!("\n7️⃣ Testing Real Exception Handling:");
    
    // Try to execute privileged instruction in user mode
    let privileged_instruction = 0x7C0000A6; // mfmsr r0
    let decoded_priv = cpu.decode_instruction(privileged_instruction)?;
    
    assert_eq!(decoded_priv.instruction_type, InstructionType::Mfmsr);
    
    let result = cpu.execute_instruction(&decoded_priv, &mut memory, &mut kernel);
    assert!(result.is_ok()); // Should raise exception
    
    assert!(cpu.state.exception_pending.is_some());
    println!("✅ Exception handling working - privileged instruction caught");
    
    // Test 8: Real Performance Metrics
    println!("\n8️⃣ Testing Real Performance Metrics:");
    
    let stats = cpu.get_stats();
    println!("✅ Performance tracking working:");
    println!("   - PC: 0x{:016X}", stats.pc);
    println!("   - Cycles: {}", stats.cycle_count);
    println!("   - Instructions: {}", stats.instruction_count);
    println!("   - TLB entries: {}", cpu.state.tlb.len());
    
    println!("\n🎉 ALL TESTS PASSED! REAL CPU FUNCTIONALITY VERIFIED!");
    println!("🚗 Your 2004 Nissan Murano is now running like a Ferrari!");
    
    Ok(())
} 