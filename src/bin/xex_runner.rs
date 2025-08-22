use aurora360::emulator::Emulator;
use std::env;
use std::path::Path;
use log::LevelFilter;
use env_logger;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .init();
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        println!("Usage: {} <file.xex>", args[0]);
        println!("  Loads and runs a XEX file in the PowerPC emulator");
        println!("  Example: {} test_simple.xex", args[0]);
        std::process::exit(1);
    }
    
    let xex_path = &args[1];
    if !Path::new(xex_path).exists() {
        eprintln!("Error: XEX file '{}' not found", xex_path);
        std::process::exit(1);
    }
    
    println!("🚀 POWERPC XEX RUNNER");
    println!("======================");
    println!("Loading XEX: {}", xex_path);
    
    // Create emulator instance
    let mut emulator = Emulator::new()?;
    
    // Load the XEX file
    match emulator.load_xex(xex_path) {
        Ok(_) => {
            println!("✅ XEX file loaded successfully");
            
            // Get entry point
            let cpu_state = emulator.get_cpu_state();
            let entry_point = cpu_state.state.pc;
            println!("📍 Entry point: 0x{:08X}", entry_point);
            println!("📊 Stack pointer: 0x{:016X}", cpu_state.state.gpr[1]);
            
            // Start the emulator
            emulator.start()?;
            println!("\n🏃 Starting execution...");
            
            // Execute for a limited number of instructions to prevent infinite loops
            let max_instructions = 1000;
            let mut instruction_count = 0;
            
            while instruction_count < max_instructions {
                let current_pc = emulator.get_cpu_state().state.pc;
                
                // Try to read the next instruction
                match emulator.get_memory().read32(current_pc as u32) {
                    Ok(instruction) => {
                        println!("0x{:08X}: 0x{:08X}", current_pc, instruction);
                        
                        // Execute one step (instruction)
                        match emulator.step() {
                            Ok(_) => {
                                instruction_count += 1;
                                let new_pc = emulator.get_cpu_state().state.pc;
                                println!("  → PC: 0x{:08X} → 0x{:08X}", current_pc, new_pc);
                            }
                            Err(e) => {
                                eprintln!("❌ Execution error: {}", e);
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Memory read error at 0x{:08X}: {}", current_pc, e);
                        break;
                    }
                }
                
                println!();
                
                // Check if we've hit a system call or exit condition
                let current_pc = emulator.get_cpu_state().state.pc;
                if current_pc == 0 || current_pc as u32 == 0xFFFFFFFF {
                    println!("🛑 Execution ended (PC reached terminal address)");
                    break;
                }
            }
            
            if instruction_count >= max_instructions {
                println!("⚠️  Reached maximum instruction limit ({})", max_instructions);
            }
            
            println!("\n🏁 Execution complete!");
            let final_cpu_state = emulator.get_cpu_state();
            println!("Final PC: 0x{:08X}", final_cpu_state.state.pc);
            println!("Instructions executed: {}", instruction_count);
            println!("\nFinal register state:");
            
            // Show final register values
            for i in 0..32 {
                if final_cpu_state.state.gpr[i] != 0 {
                    println!("  r{}: 0x{:016X} ({})", i, final_cpu_state.state.gpr[i], final_cpu_state.state.gpr[i]);
                }
            }
            
            println!("Condition Register: 0x{:08X}", final_cpu_state.state.cr);
            println!("Link Register: 0x{:016X}", final_cpu_state.state.lr);
            println!("Count Register: 0x{:016X}", final_cpu_state.state.ctr);
        }
        Err(e) => {
            eprintln!("❌ Failed to load XEX file: {}", e);
            eprintln!("❌ Error type: {:?}", e);
            std::process::exit(1);
        }
    }
    
    Ok(())
} 