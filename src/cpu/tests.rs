use super::*;
use crate::memory::MemoryManager;
use crate::kernel::KernelRegistry;

#[test]
fn test_subi_instruction() {
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new().unwrap();
    
    // Test subi: r3 = r5 - 3
    // subi r3, r5, 3 (opcode 0x0F, rd=3, ra=5, immediate=3)
    let instruction = 0x0F650003;
    let decoded = cpu.decode_instruction(instruction).unwrap();
    
    assert_eq!(decoded.instruction_type, InstructionType::Subi);
    assert_eq!(decoded.rd, 3);
    assert_eq!(decoded.ra, 5);
    assert_eq!(decoded.immediate, 3);
    
    // Set up initial state
    cpu.state.gpr[5] = 10;
    
    // Execute
    cpu.execute_instruction(&decoded, &mut memory, &mut kernel).unwrap();
    
    // Verify result: r3 = 10 - 3 = 7
    assert_eq!(cpu.state.gpr[3], 7);
    assert_eq!(cpu.state.pc, 0x80000004);
}

#[test]
fn test_rlwinm_instruction() {
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new().unwrap();
    
    // Test rlwinm: r6 = rotate_left(r5, 4) & mask(8, 15)
    // rlwinm r6, r5, 4, 8, 15 (opcode 0x15, ra=6, rs=5, sh=4, mb=8, me=15)
    let instruction = 0x54A6203E; // 0x15 << 26 | 6 << 16 | 5 << 21 | 4 << 11 | 8 << 6 | 15
    let decoded = cpu.decode_instruction(instruction).unwrap();
    
    assert_eq!(decoded.instruction_type, InstructionType::Rlwinm);
    assert_eq!(decoded.rd, 6);
    assert_eq!(decoded.rs, 5);
    assert_eq!(decoded.immediate, 4); // shift amount
    assert_eq!(decoded.bo, 8);  // mb
    assert_eq!(decoded.bi, 15); // me
    
    // Set up initial state
    cpu.state.gpr[5] = 0x12345678;
    
    // Execute
    cpu.execute_instruction(&decoded, &mut memory, &mut kernel).unwrap();
    
    // Verify result: rotate left by 4, then mask bits 8-15
    // 0x12345678 << 4 = 0x23456780
    // mask(8,15) = 0x0000FF00
    // result = 0x23456780 & 0x0000FF00 = 0x00006700
    assert_eq!(cpu.state.gpr[6], 0x00006700);
    assert_eq!(cpu.state.pc, 0x80000004);
}

#[test]
fn test_load_store_instructions() {
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new().unwrap();
    
    // Set up memory permissions
    memory.set_permissions(0x80000000, 4096, 
        crate::memory::MemoryPermissions::read_write_execute()).unwrap();
    
    // Test stw (store word): store r5 to [r3 + 16]
    // stw r5, 16(r3) (opcode 0x24, rs=5, ra=3, immediate=16)
    let stw_instruction = 0x90A30010;
    let stw_decoded = cpu.decode_instruction(stw_instruction).unwrap();
    
    assert_eq!(stw_decoded.instruction_type, InstructionType::Stw);
    assert_eq!(stw_decoded.rs, 5);
    assert_eq!(stw_decoded.ra, 3);
    assert_eq!(stw_decoded.immediate, 16);
    
    // Set up initial state
    cpu.state.gpr[3] = 0x80000000; // base address
    cpu.state.gpr[5] = 0xDEADBEEF; // value to store
    
    // Execute store
    cpu.execute_instruction(&stw_decoded, &mut memory, &mut kernel).unwrap();
    
    // Verify value was stored
    let stored_value = memory.read32(0x80000010).unwrap();
    assert_eq!(stored_value, 0xDEADBEEF);
    
    // Test lwz (load word zero): load from [r3 + 16] to r7
    // lwz r7, 16(r3) (opcode 0x20, rd=7, ra=3, immediate=16)
    let lwz_instruction = 0x80E30010;
    let lwz_decoded = cpu.decode_instruction(lwz_instruction).unwrap();
    
    assert_eq!(lwz_decoded.instruction_type, InstructionType::Lwz);
    assert_eq!(lwz_decoded.rd, 7);
    assert_eq!(lwz_decoded.ra, 3);
    assert_eq!(lwz_decoded.immediate, 16);
    
    // Execute load
    cpu.execute_instruction(&lwz_decoded, &mut memory, &mut kernel).unwrap();
    
    // Verify value was loaded
    assert_eq!(cpu.state.gpr[7], 0xDEADBEEF);
    assert_eq!(cpu.state.pc, 0x80000008);
}

#[test]
fn test_condition_register_operations() {
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new().unwrap();
    
    // Test multiple cmpwi instructions to different CR fields
    // cmpwi cr1, r3, 5 (opcode 0x0B, rd=1, ra=3, immediate=5)
    let cmpwi_cr1 = 0x2C230005;
    let decoded_cr1 = cpu.decode_instruction(cmpwi_cr1).unwrap();
    
    assert_eq!(decoded_cr1.instruction_type, InstructionType::Cmpwi);
    assert_eq!(decoded_cr1.rd, 1); // CR1
    assert_eq!(decoded_cr1.ra, 3);
    assert_eq!(decoded_cr1.immediate, 5);
    
    // Set up initial state
    cpu.state.gpr[3] = 5; // equal to immediate
    
    // Execute
    cpu.execute_instruction(&decoded_cr1, &mut memory, &mut kernel).unwrap();
    
    // Verify CR1 EQ bit is set (bit 2 in CR1 field)
    let cr1_eq = (cpu.state.cr >> 28) & 0x2;
    assert_eq!(cr1_eq, 0x2);
    
    // Test cmpwi cr2, r4, 10 (r4 < 10, so LT bit should be set)
    let cmpwi_cr2 = 0x2C44000A;
    let decoded_cr2 = cpu.decode_instruction(cmpwi_cr2).unwrap();
    
    cpu.state.gpr[4] = 7; // less than immediate
    
    cpu.execute_instruction(&decoded_cr2, &mut memory, &mut kernel).unwrap();
    
    // Verify CR2 LT bit is set (bit 0 in CR2 field)
    let cr2_lt = (cpu.state.cr >> 24) & 0x8;
    assert_eq!(cr2_lt, 0x8);
}

#[test]
fn test_branch_conditional_variants() {
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new().unwrap();
    
    // Set up memory permissions
    memory.set_permissions(0x80000000, 4096, 
        crate::memory::MemoryPermissions::read_write_execute()).unwrap();
    
    // Test bc with different BO/BI combinations
    // bc bo=4, bi=0, bd=2 (branch if CR0 EQ is NOT set)
    let bc_not_eq = 0x40800008;
    let decoded_bc = cpu.decode_instruction(bc_not_eq).unwrap();
    
    assert_eq!(decoded_bc.instruction_type, InstructionType::Bc);
    assert_eq!(decoded_bc.bo, 4);
    assert_eq!(decoded_bc.bi, 0);
    assert_eq!(decoded_bc.bd, 2);
    
    // Set up CR0 EQ bit (so branch should NOT be taken)
    cpu.state.cr = 0x2; // CR0 EQ bit set
    
    let old_pc = cpu.state.pc;
    cpu.execute_instruction(&decoded_bc, &mut memory, &mut kernel).unwrap();
    
    // Branch should not be taken, PC should advance normally
    assert_eq!(cpu.state.pc, old_pc + 4);
    
    // Now clear CR0 EQ bit and test again
    cpu.state.cr = 0x0;
    cpu.state.pc = old_pc;
    
    cpu.execute_instruction(&decoded_bc, &mut memory, &mut kernel).unwrap();
    
    // Branch should be taken, PC should jump
    assert_eq!(cpu.state.pc, old_pc + 8);
}

#[test]
fn test_logical_operations_extended() {
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new().unwrap();
    
    // Test xori with non-zero source
    // xori r8, r6, 0x00FF (opcode 0x1A, rs=6, ra=8, immediate=0x00FF)
    let xori_instruction = 0x68C800FF;
    let decoded_xori = cpu.decode_instruction(xori_instruction).unwrap();
    
    assert_eq!(decoded_xori.instruction_type, InstructionType::Xori);
    assert_eq!(decoded_xori.rs, 6);
    assert_eq!(decoded_xori.ra, 8);
    assert_eq!(decoded_xori.immediate_unsigned, 0x00FF);
    
    // Set up initial state
    cpu.state.gpr[6] = 0x12345678;
    
    // Execute
    cpu.execute_instruction(&decoded_xori, &mut memory, &mut kernel).unwrap();
    
    // Verify result: r8 = 0x12345678 ^ 0x000000FF = 0x12345687
    assert_eq!(cpu.state.gpr[8], 0x12345687);
    
    // Test andis with different mask
    // andis r9, r6, 0xFF00 (opcode 0x0A with AA=1, rs=6, ra=9, immediate=0xFF00)
    let andis_instruction = 0x74C9FF00;
    let decoded_andis = cpu.decode_instruction(andis_instruction).unwrap();
    
    assert_eq!(decoded_andis.instruction_type, InstructionType::Andis);
    assert_eq!(decoded_andis.rs, 6);
    assert_eq!(decoded_andis.ra, 9);
    assert_eq!(decoded_andis.immediate_unsigned, 0xFF00);
    
    // Execute
    cpu.execute_instruction(&decoded_andis, &mut memory, &mut kernel).unwrap();
    
    // Verify result: r9 = 0x12345678 & (0xFF00 << 16) = 0x12345678 & 0xFF000000 = 0x12000000
    assert_eq!(cpu.state.gpr[9], 0x12000000);
} 