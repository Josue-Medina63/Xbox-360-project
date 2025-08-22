use aurora360::assembler::PowerPCAssembler;
use aurora360::cpu::PowerPCCpu;
use aurora360::memory::MemoryManager;
use aurora360::kernel::KernelRegistry;
use std::env;
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        println!("Usage: {} <file.ppc>", args[0]);
        println!("  Assembles and runs a PowerPC assembly file");
        println!("  Example: {} examples/test.ppc", args[0]);
        std::process::exit(1);
    }
    
    let file_path = &args[1];
    if !Path::new(file_path).exists() {
        eprintln!("Error: File '{}' not found", file_path);
        std::process::exit(1);
    }
    
    println!("🧪 POWERPC ASSEMBLER + EMULATOR CLI");
    println!("=====================================");
    println!("Loading: {}", file_path);
    
    // Read and parse the .ppc file
    let content = fs::read_to_string(file_path)?;
    let lines: Vec<&str> = content
        .lines()
        .map(|line| {
            // Remove comments (everything after #)
            if let Some(comment_pos) = line.find('#') {
                &line[..comment_pos]
            } else {
                line
            }
        })
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .filter(|line| !line.ends_with(':')) // Skip label lines
        .collect();
    
    if lines.is_empty() {
        eprintln!("Error: No valid instructions found in {}", file_path);
        std::process::exit(1);
    }
    
    println!("Found {} instructions", lines.len());
    println!("Instructions to assemble:");
    for (i, line) in lines.iter().enumerate() {
        println!("  {}: {}", i, line);
    }
    
    // Assemble the program
    let mut assembler = PowerPCAssembler::new(0x80000000);
    let instructions = match assembler.assemble_program_with_labels(&lines) {
        Ok(ins) => ins,
        Err(e) => {
            eprintln!("Assembly error: {}", e);
            std::process::exit(1);
        }
    };
    
    println!("✅ Assembly successful: {} instructions", instructions.len());
    
    // Create emulator components
    let mut cpu = PowerPCCpu::new();
    let mut memory = MemoryManager::new();
    let mut kernel = KernelRegistry::new()?;
    
    // Load instructions into memory
    for (i, instruction) in instructions.iter().enumerate() {
        let address = 0x80000000 + (i * 4) as u32;
        memory.write32(address, *instruction)?;
    }
    
    println!("✅ Instructions loaded into memory at 0x80000000");
    println!("\n🚀 Starting execution...");
    println!("Initial PC: 0x{:08X}", cpu.state.pc);
    println!("Initial mode: {:?}", cpu.state.mode);
    
    // Execute the program
    let max_instructions = 1000; // Prevent infinite loops
    let mut instruction_count = 0;
    
    while cpu.state.pc < 0x80000000 + (instructions.len() * 4) as u64 && instruction_count < max_instructions {
        let current_pc = cpu.state.pc;
        let instruction = memory.read32(current_pc as u32)?;
        
        println!("0x{:08X}: 0x{:08X}", current_pc, instruction);
        
        // Decode and execute
        match cpu.decode_instruction(instruction) {
            Ok(decoded) => {
                match cpu.execute_instruction(&decoded, &mut memory, &mut kernel) {
                    Ok(_) => {
                        instruction_count += 1;
                        println!("  → Executed: {:?}", decoded.instruction_type);
                        
                        // Show register changes for key instructions
                        match decoded.instruction_type {
                            aurora360::cpu::InstructionType::Addi => {
                                println!("    r{} = 0x{:016X}", decoded.rd, cpu.state.gpr[decoded.rd as usize]);
                            }
                            aurora360::cpu::InstructionType::Ori => {
                                println!("    r{} = 0x{:016X}", decoded.ra, cpu.state.gpr[decoded.ra as usize]);
                            }
                            aurora360::cpu::InstructionType::Add => {
                                println!("    r{} = 0x{:016X}", decoded.rd, cpu.state.gpr[decoded.rd as usize]);
                            }
                            aurora360::cpu::InstructionType::Subi => {
                                println!("    r{} = 0x{:016X}", decoded.rd, cpu.state.gpr[decoded.rd as usize]);
                            }
                            aurora360::cpu::InstructionType::Bc | aurora360::cpu::InstructionType::B => {
                                println!("    PC → 0x{:08X}", cpu.state.pc);
                            }
                            _ => {}
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Execution error: {}", e);
                        break;
                    }
                }
            }
            Err(e) => {
                eprintln!("❌ Decode error: {}", e);
                break;
            }
        }
        
        println!();
    }
    
    if instruction_count >= max_instructions {
        println!("⚠️  Reached maximum instruction limit ({})", max_instructions);
    }
    
    println!("\n🏁 Execution complete!");
    println!("Final PC: 0x{:08X}", cpu.state.pc);
    println!("Instructions executed: {}", instruction_count);
    println!("Final register state:");
    
    // Show final register values
    for i in 0..32 {
        if cpu.state.gpr[i] != 0 {
            println!("  r{}: 0x{:016X} ({})", i, cpu.state.gpr[i], cpu.state.gpr[i]);
        }
    }
    
    println!("Condition Register: 0x{:08X}", cpu.state.cr);
    println!("Link Register: 0x{:016X}", cpu.state.lr);
    println!("Count Register: 0x{:016X}", cpu.state.ctr);
    
    Ok(())
} 