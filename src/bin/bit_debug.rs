fn main() {
    let instruction = 0x4BFFFFF8;
    
    println!("Instruction: 0x{:08X}", instruction);
    println!("Binary: {:032b}", instruction);
    
    let opcode = (instruction >> 26) & 0x3F;
    let li = (instruction & 0x3FFFFFC) as i32;
    let aa = ((instruction >> 1) & 0x1) != 0;
    let lk = (instruction & 0x1) != 0;
    
    println!("Opcode: 0x{:02X} ({})", opcode, opcode);
    println!("LI (bits 2-25): {} ({})", li, li);
    println!("AA (bit 1): {} ({})", aa, aa);
    println!("LK (bit 0): {} ({})", lk, lk);
    
    // Show the bit positions
    println!("\nBit positions:");
    println!("Bits 26-31 (opcode): {:06b}", opcode);
    println!("Bits 2-25  (LI):     {:024b}", li as u32);
    println!("Bit 1      (AA):     {}", aa);
    println!("Bit 0      (LK):     {}", lk);
    
    // Check if this is a branch instruction
    if opcode == 0x12 {
        println!("\nThis is a branch instruction (opcode 0x12)");
        println!("Branch target: 0x{:08X}", li);
        println!("Absolute address: {}", aa);
        println!("Link: {}", lk);
        
        if aa {
            println!("Absolute branch to: 0x{:08X}", li);
        } else {
            println!("Relative branch to: PC + (0x{:08X} << 2) = PC + 0x{:08X}", li, li << 2);
        }
    }
} 