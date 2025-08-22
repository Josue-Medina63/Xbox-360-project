//! Test program generator for Aurora360 emulator
//! 
//! This creates a simple PowerPC instruction sequence for testing
//! without requiring external toolchains or files.

use std::fs;
use std::path::Path;
use log::info;

/// Simple PowerPC test program generator
pub struct TestProgramGenerator;

impl TestProgramGenerator {
    /// Generate a simple test program with basic PowerPC instructions
    pub fn generate_test_program() -> Vec<u32> {
        // This creates a simple program that:
        // 1. Sets up some registers
        // 2. Performs basic arithmetic
        // 3. Makes a system call
        // 4. Loops forever
        
        vec![
            // addi r3, r0, 5      (r3 = 0 + 5)
            0x38600005,
            
            // addi r4, r0, 3      (r4 = 0 + 3)
            0x38800003,
            
            // add r5, r3, r4      (r5 = r3 + r4)
            0x7CA32000, // Correct instruction for add r5, r3, r4
            
            // ori r6, r0, 0x1234  (r6 = 0 | 0x1234)
            0x60C01234, // This should be 0x60C01234 for ori r6, r0, 0x1234
            
            // xori r7, r6, 0xFFFF (r7 = r6 ^ 0xFFFF)
            0x68E7FFFF,
            
            // rlwinm r8, r5, 2, 0, 29  (r8 = r5 << 2)
            0x55080002,
            
            // cmpwi r5, 8         (compare r5 with 8)
            0x2C050008,
            
            // beq .+8             (branch if equal)
            0x41820008,
            
            // addi r9, r0, 1      (r9 = 1)
            0x39200001,
            
            // b .-8                (branch back)
            0x4BFFFFF8,
            
            // sc                   (system call)
            0x44000002,
            
            // b .                  (infinite loop)
            0x48000000,
        ]
    }
    
    /// Save test program to a file (for debugging)
    pub fn save_test_program(path: &Path) -> std::io::Result<()> {
        let instructions = Self::generate_test_program();
        let mut output = String::new();
        
        output.push_str("# Aurora360 Test Program\n");
        output.push_str("# Generated PowerPC instructions\n\n");
        
        for (i, instruction) in instructions.iter().enumerate() {
            output.push_str(&format!("0x{:08X}  # Instruction {}\n", instruction, i));
        }
        
        fs::write(path, output)?;
        info!("💾 Test program saved to: {:?}", path);
        Ok(())
    }
    
    /// Print test program disassembly
    pub fn print_disassembly() {
        let instructions = Self::generate_test_program();
        
        println!("=== Aurora360 Test Program Disassembly ===");
        println!("Address    Instruction  Description");
        println!("--------   -----------  -----------");
        
        for (i, instruction) in instructions.iter().enumerate() {
            let address = 0x80000000 + (i * 4);
            let description = Self::disassemble_instruction(*instruction);
            
            println!("0x{:08X}  0x{:08X}  {}", address, instruction, description);
        }
        println!();
    }
    
    /// Simple instruction disassembler
    fn disassemble_instruction(instruction: u32) -> String {
        let opcode = (instruction >> 26) & 0x3F;
        
        match opcode {
            0x0E => { // addi (treating all opcode 0x0E as addi for now)
                let rd = ((instruction >> 21) & 0x1F) as u8;
                let ra = ((instruction >> 16) & 0x1F) as u8;
                let immediate = (instruction & 0xFFFF) as i16;
                
                format!("addi r{}, r{}, {}", rd, ra, immediate)
            },
            0x1F => { // add
                let rd = ((instruction >> 21) & 0x1F) as u8;
                let ra = ((instruction >> 16) & 0x1F) as u8;
                let rb = ((instruction >> 11) & 0x1F) as u8;
                format!("add r{}, r{}, r{}", rd, ra, rb)
            },
            0x0C => { // ori
                let rs = ((instruction >> 21) & 0x1F) as u8;
                let ra = ((instruction >> 16) & 0x1F) as u8;
                let immediate = (instruction & 0xFFFF) as u16;
                format!("ori r{}, r{}, 0x{:04X}", ra, rs, immediate)
            },
            0x68 => { // xori
                let rs = ((instruction >> 21) & 0x1F) as u8;
                let ra = ((instruction >> 16) & 0x1F) as u8;
                let immediate = (instruction & 0xFFFF) as u16;
                format!("xori r{}, r{}, 0x{:04X}", ra, rs, immediate)
            },
            0x55 => { // rlwinm
                let ra = ((instruction >> 16) & 0x1F) as u8;
                let rs = ((instruction >> 21) & 0x1F) as u8;
                let sh = ((instruction >> 11) & 0x1F) as u8;
                let mb = ((instruction >> 6) & 0x1F) as u8;
                let me = (instruction & 0x1F) as u8;
                format!("rlwinm r{}, r{}, {}, {}, {}", ra, rs, sh, mb, me)
            },
            0x2C => { // cmpwi
                let ra = ((instruction >> 16) & 0x1F) as u8;
                let immediate = (instruction & 0xFFFF) as i16;
                format!("cmpwi r{}, {}", ra, immediate)
            },
            0x41 => { // beq
                let bd = ((instruction >> 2) & 0x3FFF) as i16;
                format!("beq {}", bd * 4)
            },
            0x4B => { // b
                let bd = ((instruction >> 2) & 0x3FFFFFF) as i32;
                format!("b {}", bd * 4)
            },
            0x44 => { // sc
                format!("sc")
            },
            _ => format!("unknown opcode 0x{:02X}", opcode)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_program_generation() {
        let program = TestProgramGenerator::generate_test_program();
        assert!(!program.is_empty());
        assert_eq!(program.len(), 12); // Should have 12 instructions
    }
    
    #[test]
    fn test_instruction_disassembly() {
        let addi = 0x38600005; // addi r3, r0, 5
        let disasm = TestProgramGenerator::disassemble_instruction(addi);
        assert!(disasm.contains("addi"));
        assert!(disasm.contains("r3"));
        assert!(disasm.contains("5"));
    }
} 