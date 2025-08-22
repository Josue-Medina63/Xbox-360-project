use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// PowerPC Opcode Information
#[derive(Debug, Clone)]
struct OpcodeInfo {
    opcode: u8,
    mnemonic: String,
    description: String,
    format: String,
    implemented: bool,
    file_location: String,
    line_number: usize,
}

/// PowerPC Opcode Scanner
struct PowerPCOpcodeScanner {
    opcodes: HashMap<u8, OpcodeInfo>,
    missing_opcodes: Vec<u8>,
    implemented_opcodes: Vec<u8>,
}

impl PowerPCOpcodeScanner {
    fn new() -> Self {
        let mut scanner = PowerPCOpcodeScanner {
            opcodes: HashMap::new(),
            missing_opcodes: Vec::new(),
            implemented_opcodes: Vec::new(),
        };
        
        // Initialize with comprehensive PowerPC opcode database
        scanner.initialize_opcodes();
        scanner
    }
    
    fn initialize_opcodes(&mut self) {
        // Integer Load/Store Instructions
        self.add_opcode(0x20, "lwz", "Load Word and Zero", "lwz rd, ra, immediate");
        self.add_opcode(0x21, "lwzu", "Load Word and Zero with Update", "lwzu rd, ra, immediate");
        self.add_opcode(0x22, "lbz", "Load Byte and Zero", "lbz rd, ra, immediate");
        self.add_opcode(0x23, "lbzu", "Load Byte and Zero with Update", "lbzu rd, ra, immediate");
        self.add_opcode(0x24, "stw", "Store Word", "stw rs, ra, immediate");
        self.add_opcode(0x25, "stwu", "Store Word with Update", "stwu rs, ra, immediate");
        self.add_opcode(0x26, "stb", "Store Byte", "stb rs, ra, immediate");
        self.add_opcode(0x27, "stbu", "Store Byte with Update", "stbu rs, ra, immediate");
        self.add_opcode(0x28, "lhz", "Load Half Word and Zero", "lhz rd, ra, immediate");
        self.add_opcode(0x29, "lhzu", "Load Half Word and Zero with Update", "lhzu rd, ra, immediate");
        self.add_opcode(0x2A, "lha", "Load Half Word Algebraic", "lha rd, ra, immediate");
        self.add_opcode(0x2B, "lhau", "Load Half Word Algebraic with Update", "lhau rd, ra, immediate");
        self.add_opcode(0x2C, "sth", "Store Half Word", "sth rs, ra, immediate");
        self.add_opcode(0x2D, "sthu", "Store Half Word with Update", "sthu rs, ra, immediate");
        self.add_opcode(0x2E, "lmw", "Load Multiple Word", "lmw rd, ra, immediate");
        self.add_opcode(0x2F, "stmw", "Store Multiple Word", "stmw rs, ra, immediate");
        
        // Integer Arithmetic Instructions
        self.add_opcode(0x0E, "addi", "Add Immediate", "addi rd, ra, immediate");
        self.add_opcode(0x0F, "addis", "Add Immediate Shifted", "addis rd, ra, immediate");
        self.add_opcode(0x10, "addic", "Add Immediate Carrying", "addic rd, ra, immediate");
        self.add_opcode(0x11, "addic.", "Add Immediate Carrying and Record", "addic. rd, ra, immediate");
        self.add_opcode(0x12, "addi.", "Add Immediate and Record", "addi. rd, ra, immediate");
        self.add_opcode(0x13, "addis.", "Add Immediate Shifted and Record", "addis. rd, ra, immediate");
        self.add_opcode(0x14, "bc", "Branch Conditional", "bc bo, bi, bd");
        self.add_opcode(0x15, "bcl", "Branch Conditional and Link", "bcl bo, bi, bd");
        self.add_opcode(0x16, "bca", "Branch Conditional Absolute", "bca bo, bi, bd");
        self.add_opcode(0x17, "bcla", "Branch Conditional Absolute and Link", "bcla bo, bi, bd");
        self.add_opcode(0x18, "sc", "System Call", "sc");
        self.add_opcode(0x19, "bclr", "Branch Conditional to Link Register", "bclr bo, bi");
        self.add_opcode(0x1A, "bcctr", "Branch Conditional to Count Register", "bcctr bo, bi");
        self.add_opcode(0x1B, "crand", "Condition Register AND", "crand bd, ba, bb");
        self.add_opcode(0x1C, "crxor", "Condition Register XOR", "crxor bd, ba, bb");
        self.add_opcode(0x1D, "crnand", "Condition Register NAND", "crnand bd, ba, bb");
        self.add_opcode(0x1E, "crandc", "Condition Register AND with Complement", "crandc bd, ba, bb");
        self.add_opcode(0x1F, "cror", "Condition Register OR", "cror bd, ba, bb");
        
        // Integer Compare Instructions
        self.add_opcode(0x0B, "cmpwi", "Compare Word Immediate", "cmpwi crfd, ra, immediate");
        self.add_opcode(0x0A, "andi", "AND Immediate", "andi rd, ra, immediate");
        self.add_opcode(0x0C, "ori", "OR Immediate", "ori rd, ra, immediate");
        self.add_opcode(0x0D, "oris", "OR Immediate Shifted", "oris rd, ra, immediate");
        
        // Integer Logical Instructions
        self.add_opcode(0x60, "ori", "OR Immediate (alternative)", "ori rd, ra, immediate");
        self.add_opcode(0x68, "xori", "XOR Immediate", "xori rd, ra, immediate");
        self.add_opcode(0x69, "xoris", "XOR Immediate Shifted", "xoris rd, ra, immediate");
        self.add_opcode(0x6A, "andi.", "AND Immediate and Record", "andi. rd, ra, immediate");
        self.add_opcode(0x6B, "andis.", "AND Immediate Shifted and Record", "andis. rd, ra, immediate");
        self.add_opcode(0x6C, "ori.", "OR Immediate and Record", "ori. rd, ra, immediate");
        self.add_opcode(0x6D, "oris.", "OR Immediate Shifted and Record", "oris. rd, ra, immediate");
        self.add_opcode(0x6E, "xori.", "XOR Immediate and Record", "xori. rd, ra, immediate");
        self.add_opcode(0x6F, "xoris.", "XOR Immediate Shifted and Record", "xoris. rd, ra, immediate");
        
        // Integer Shift and Rotate Instructions
        self.add_opcode(0x15, "rlwinm", "Rotate Left Word Immediate then AND with Mask", "rlwinm rd, ra, sh, mb, me");
        self.add_opcode(0x16, "rlwnm", "Rotate Left Word then AND with Mask", "rlwnm rd, ra, rb, mb, me");
        self.add_opcode(0x17, "rlwimi", "Rotate Left Word Immediate then Mask Insert", "rlwimi rd, ra, sh, mb, me");
        self.add_opcode(0x18, "rldicl", "Rotate Left Doubleword Immediate then Clear Left", "rldicl rd, ra, sh, mb");
        self.add_opcode(0x19, "rldicr", "Rotate Left Doubleword Immediate then Clear Right", "rldicr rd, ra, sh, me");
        self.add_opcode(0x1A, "rldic", "Rotate Left Doubleword Immediate then Clear", "rldic rd, ra, sh, mb");
        self.add_opcode(0x1B, "rldimi", "Rotate Left Doubleword Immediate then Mask Insert", "rldimi rd, ra, sh, mb, me");
        self.add_opcode(0x1C, "rldcl", "Rotate Left Doubleword then Clear Left", "rldcl rd, ra, rb, mb");
        self.add_opcode(0x1D, "rldcr", "Rotate Left Doubleword then Clear Right", "rldcr rd, ra, rb, me");
        
        // Floating Point Instructions
        self.add_opcode(0x30, "lfs", "Load Floating-Point Single", "lfs frd, ra, immediate");
        self.add_opcode(0x31, "lfsu", "Load Floating-Point Single with Update", "lfsu frd, ra, immediate");
        self.add_opcode(0x32, "lfd", "Load Floating-Point Double", "lfd frd, ra, immediate");
        self.add_opcode(0x33, "lfdu", "Load Floating-Point Double with Update", "lfdu frd, ra, immediate");
        self.add_opcode(0x34, "stfs", "Store Floating-Point Single", "stfs frs, ra, immediate");
        self.add_opcode(0x35, "stfsu", "Store Floating-Point Single with Update", "stfsu frs, ra, immediate");
        self.add_opcode(0x36, "stfd", "Store Floating-Point Double", "stfd frs, ra, immediate");
        self.add_opcode(0x37, "stfdu", "Store Floating-Point Double with Update", "stfdu frs, ra, immediate");
        
        // Vector Instructions
        self.add_opcode(0x40, "lvebx", "Load Vector Element Byte Indexed", "lvebx vrd, ra, rb");
        self.add_opcode(0x41, "lvehx", "Load Vector Element Halfword Indexed", "lvehx vrd, ra, rb");
        self.add_opcode(0x42, "lvewx", "Load Vector Element Word Indexed", "lvewx vrd, ra, rb");
        self.add_opcode(0x43, "lvewx", "Load Vector Element Word Indexed (alternative)", "lvewx vrd, ra, rb");
        self.add_opcode(0x44, "lvx", "Load Vector Indexed", "lvx vrd, ra, rb");
        self.add_opcode(0x45, "lvxl", "Load Vector Indexed Last", "lvxl vrd, ra, rb");
        self.add_opcode(0x46, "stvebx", "Store Vector Element Byte Indexed", "stvebx vrs, ra, rb");
        self.add_opcode(0x47, "stvehx", "Store Vector Element Halfword Indexed", "stvehx vrs, ra, rb");
        self.add_opcode(0x48, "stvewx", "Store Vector Element Word Indexed", "stvewx vrs, ra, rb");
        self.add_opcode(0x49, "stvewx", "Store Vector Element Word Indexed (alternative)", "stvewx vrs, ra, rb");
        self.add_opcode(0x4A, "stvx", "Store Vector Indexed", "stvx vrs, ra, rb");
        self.add_opcode(0x4B, "stvxl", "Store Vector Indexed Last", "stvxl vrs, ra, rb");
        
        // System Instructions
        self.add_opcode(0x50, "mfspr", "Move from Special Purpose Register", "mfspr rd, spr");
        self.add_opcode(0x51, "mtspr", "Move to Special Purpose Register", "mtspr spr, rs");
        self.add_opcode(0x52, "mfxer", "Move from XER", "mfxer rd");
        self.add_opcode(0x53, "mtxer", "Move to XER", "mtxer rs");
        self.add_opcode(0x54, "mflr", "Move from Link Register", "mflr rd");
        self.add_opcode(0x55, "mtlr", "Move to Link Register", "mtlr rs");
        self.add_opcode(0x56, "mfctr", "Move from Count Register", "mfctr rd");
        self.add_opcode(0x57, "mtctr", "Move to Count Register", "mtctr rs");
        self.add_opcode(0x58, "mftb", "Move from Time Base", "mftb rd, tbr");
        self.add_opcode(0x59, "mftbu", "Move from Time Base Upper", "mftbu rd");
        self.add_opcode(0x5A, "mfsr", "Move from Segment Register", "mfsr rd, sr");
        self.add_opcode(0x5B, "mtsr", "Move to Segment Register", "mtsr sr, rs");
        self.add_opcode(0x5C, "mfsrin", "Move from Segment Register Indirect", "mfsrin rd, rb");
        self.add_opcode(0x5D, "mtsrin", "Move to Segment Register Indirect", "mtsrin rs, rb");
        self.add_opcode(0x5E, "mfsdr1", "Move from SDR1", "mfsdr1 rd");
        self.add_opcode(0x5F, "mtsdr1", "Move to SDR1", "mtsdr1 rs");
        
        // Cache and Memory Management Instructions
        self.add_opcode(0x60, "dcbst", "Data Cache Block Store", "dcbst ra, rb");
        self.add_opcode(0x61, "dcbf", "Data Cache Block Flush", "dcbf ra, rb");
        self.add_opcode(0x62, "dcbi", "Data Cache Block Invalidate", "dcbi ra, rb");
        self.add_opcode(0x63, "dcbt", "Data Cache Block Touch", "dcbt ra, rb");
        self.add_opcode(0x64, "dcbtst", "Data Cache Block Touch for Store", "dcbtst ra, rb");
        self.add_opcode(0x65, "dcbz", "Data Cache Block Set to Zero", "dcbz ra, rb");
        self.add_opcode(0x66, "dcbzl", "Data Cache Block Set to Zero Long", "dcbzl ra, rb");
        self.add_opcode(0x67, "dcbzst", "Data Cache Block Set to Zero for Store", "dcbzst ra, rb");
        self.add_opcode(0x68, "icbi", "Instruction Cache Block Invalidate", "icbi ra, rb");
        self.add_opcode(0x69, "icbt", "Instruction Cache Block Touch", "icbt ra, rb");
        self.add_opcode(0x6A, "icbtst", "Instruction Cache Block Touch for Store", "icbtst ra, rb");
        self.add_opcode(0x6B, "icbi", "Instruction Cache Block Invalidate (alternative)", "icbi ra, rb");
        self.add_opcode(0x6C, "tlbie", "TLB Invalidate Entry", "tlbie rb");
        self.add_opcode(0x6D, "tlbia", "TLB Invalidate All", "tlbia");
        self.add_opcode(0x6E, "tlbsync", "TLB Synchronize", "tlbsync");
        self.add_opcode(0x6F, "ptesync", "Page Table Entry Synchronize", "ptesync");
        
        // Extended Instructions (opcode 0x1F)
        self.add_opcode(0x1F, "extended", "Extended Opcode Instructions", "Various extended instructions");
        
        // Special Instructions
        self.add_opcode(0x00, "nop", "No Operation", "nop");
        self.add_opcode(0x01, "illegal", "Illegal Instruction", "illegal");
        self.add_opcode(0x02, "illegal", "Illegal Instruction", "illegal");
        self.add_opcode(0x03, "illegal", "Illegal Instruction", "illegal");
    }
    
    fn add_opcode(&mut self, opcode: u8, mnemonic: &str, description: &str, format: &str) {
        self.opcodes.insert(opcode, OpcodeInfo {
            opcode,
            mnemonic: mnemonic.to_string(),
            description: description.to_string(),
            format: format.to_string(),
            implemented: false,
            file_location: String::new(),
            line_number: 0,
        });
    }
    
    fn scan_codebase(&mut self) {
        println!("🔍 Scanning codebase for implemented opcodes...");
        
        // Scan CPU module for opcode implementations
        let cpu_file = Path::new("src/cpu/mod.rs");
        if cpu_file.exists() {
            self.scan_cpu_file(cpu_file);
        }
        
        // Categorize opcodes
        for (opcode, info) in &self.opcodes {
            if info.implemented {
                self.implemented_opcodes.push(*opcode);
            } else {
                self.missing_opcodes.push(*opcode);
            }
        }
        
        println!("✅ Found {} implemented opcodes", self.implemented_opcodes.len());
        println!("❌ Found {} missing opcodes", self.missing_opcodes.len());
    }
    
    fn scan_cpu_file(&mut self, file_path: &Path) {
        if let Ok(content) = fs::read_to_string(file_path) {
            // Look for opcode patterns like "0x0E =>" or "0x0F =>"
            for (line_num, line) in content.lines().enumerate() {
                if line.contains("=>") {
                    // Extract opcode from line
                    if let Some(opcode) = self.extract_opcode_from_line(line) {
                        if let Some(info) = self.opcodes.get_mut(&opcode) {
                            info.implemented = true;
                            info.file_location = file_path.to_string_lossy().to_string();
                            info.line_number = line_num + 1;
                        }
                    }
                }
            }
        }
    }
    
    fn extract_opcode_from_line(&self, line: &str) -> Option<u8> {
        // Look for patterns like "0x0E =>" or "0x0F =>"
        let trimmed = line.trim();
        if let Some(start) = trimmed.find("0x") {
            if let Some(end) = trimmed[start..].find(" ") {
                let hex_str = &trimmed[start + 2..start + end];
                if let Ok(opcode) = u8::from_str_radix(hex_str, 16) {
                    return Some(opcode);
                }
            }
        }
        None
    }
    
    fn generate_missing_implementations(&self) -> String {
        println!("🔧 Generating missing opcode implementations...");
        
        let mut output = String::new();
        output.push_str("// Generated missing PowerPC opcode implementations\n");
        output.push_str("// Add these to src/cpu/mod.rs in the appropriate match statement\n\n");
        
        for opcode in &self.missing_opcodes {
            if let Some(info) = self.opcodes.get(opcode) {
                output.push_str(&self.generate_opcode_implementation(info));
                output.push_str("\n");
            }
        }
        
        // Write to file
        fs::write("missing_opcodes.rs", &output).expect("Failed to write missing_opcodes.rs");
        println!("📝 Generated missing opcode implementations in missing_opcodes.rs");
        
        output
    }
    
    fn generate_opcode_implementation(&self, info: &OpcodeInfo) -> String {
        let mut impl_code = String::new();
        
        impl_code.push_str(&format!("// Opcode 0x{:02X}: {} - {}\n", info.opcode, info.mnemonic, info.description));
        impl_code.push_str(&format!("// Format: {}\n", info.format));
        impl_code.push_str(&format!("0x{:02X} => {{\n", info.opcode));
        
        // Generate field extraction based on instruction format
        if info.format.contains("immediate") {
            impl_code.push_str("    let rd = ((instruction >> 21) & 0x1F) as u8;\n");
            impl_code.push_str("    let ra = ((instruction >> 16) & 0x1F) as u8;\n");
            impl_code.push_str("    let immediate = (instruction & 0xFFFF) as i16;\n");
            impl_code.push_str("    \n");
            impl_code.push_str("    DecodedInstruction {\n");
            impl_code.push_str("        opcode,\n");
            impl_code.push_str(&format!("        instruction_type: InstructionType::{},\n", 
                info.mnemonic.chars().next().unwrap().to_uppercase().chain(info.mnemonic.chars().skip(1)).collect::<String>()));
            impl_code.push_str("        rd,\n");
            impl_code.push_str("        ra,\n");
            impl_code.push_str("        rb: 0,\n");
            impl_code.push_str("        rs: 0,\n");
            impl_code.push_str("        immediate,\n");
            impl_code.push_str("        immediate_unsigned: 0,\n");
            impl_code.push_str("        bo: 0,\n");
            impl_code.push_str("        bi: 0,\n");
            impl_code.push_str("        bd: 0,\n");
            impl_code.push_str("        aa: false,\n");
            impl_code.push_str("        lk: false,\n");
            impl_code.push_str("        oe: false,\n");
            impl_code.push_str("        rc: 0,\n");
            impl_code.push_str("    }\n");
        } else if info.description.to_lowercase().contains("branch") {
            impl_code.push_str("    let aa = (instruction >> 1) & 0x1 != 0;\n");
            impl_code.push_str("    let lk = instruction & 0x1 != 0;\n");
            impl_code.push_str("    let li = (instruction & 0x3FFFFFC) >> 2;\n");
            impl_code.push_str("    \n");
            impl_code.push_str("    // Sign-extend the LI field\n");
            impl_code.push_str("    let li_signed = if (li & 0x200000) != 0 {\n");
            impl_code.push_str("        li | 0xFFC00000\n");
            impl_code.push_str("    } else {\n");
            impl_code.push_str("        li\n");
            impl_code.push_str("    };\n");
            impl_code.push_str("    \n");
            impl_code.push_str("    DecodedInstruction {\n");
            impl_code.push_str("        opcode,\n");
            impl_code.push_str(&format!("        instruction_type: InstructionType::{},\n", 
                info.mnemonic.chars().next().unwrap().to_uppercase().chain(info.mnemonic.chars().skip(1)).collect::<String>()));
            impl_code.push_str("        rd: 0,\n");
            impl_code.push_str("        ra: 0,\n");
            impl_code.push_str("        rb: 0,\n");
            impl_code.push_str("        rs: 0,\n");
            impl_code.push_str("        immediate: li_signed as i16,\n");
            impl_code.push_str("        immediate_unsigned: 0,\n");
            impl_code.push_str("        bo: 0,\n");
            impl_code.push_str("        bi: 0,\n");
            impl_code.push_str("        bd: 0,\n");
            impl_code.push_str("        aa,\n");
            impl_code.push_str("        lk,\n");
            impl_code.push_str("        oe: false,\n");
            impl_code.push_str("        rc: 0,\n");
            impl_code.push_str("    }\n");
        } else {
            impl_code.push_str(&format!("    // TODO: Implement {} instruction decoding\n", info.mnemonic));
            impl_code.push_str("    DecodedInstruction {\n");
            impl_code.push_str("        opcode,\n");
            impl_code.push_str("        instruction_type: InstructionType::Unknown(instruction),\n");
            impl_code.push_str("        rd: 0,\n");
            impl_code.push_str("        ra: 0,\n");
            impl_code.push_str("        rb: 0,\n");
            impl_code.push_str("        rs: 0,\n");
            impl_code.push_str("        immediate: 0,\n");
            impl_code.push_str("        immediate_unsigned: 0,\n");
            impl_code.push_str("        bo: 0,\n");
            impl_code.push_str("        bi: 0,\n");
            impl_code.push_str("        bd: 0,\n");
            impl_code.push_str("        aa: false,\n");
            impl_code.push_str("        lk: false,\n");
            impl_code.push_str("        oe: false,\n");
            impl_code.push_str("        rc: 0,\n");
            impl_code.push_str("    }\n");
        }
        
        impl_code.push_str("},\n");
        impl_code
    }
    
    fn generate_execution_implementations(&self) -> String {
        println!("🚀 Generating execution logic for missing opcodes...");
        
        let mut output = String::new();
        output.push_str("// Generated missing PowerPC opcode execution logic\n");
        output.push_str("// Add these to src/cpu/mod.rs in the execute_instruction match statement\n\n");
        
        for opcode in &self.missing_opcodes {
            if let Some(info) = self.opcodes.get(opcode) {
                output.push_str(&self.generate_execution_implementation(info));
                output.push_str("\n");
            }
        }
        
        // Write to file
        fs::write("missing_executions.rs", &output).expect("Failed to write missing_executions.rs");
        println!("📝 Generated missing execution implementations in missing_executions.rs");
        
        output
    }
    
    fn generate_execution_implementation(&self, info: &OpcodeInfo) -> String {
        let mut impl_code = String::new();
        
        impl_code.push_str(&format!("// Execution logic for {} (opcode 0x{:02X})\n", info.mnemonic, info.opcode));
        impl_code.push_str(&format!("InstructionType::{} => {{\n", 
            info.mnemonic.chars().next().unwrap().to_uppercase().chain(info.mnemonic.chars().skip(1)).collect::<String>()));
        
        if info.description.to_lowercase().contains("load") {
            impl_code.push_str(&format!("    // Load instruction: {}\n", info.description));
            impl_code.push_str("    let ra_val = if decoded.ra == 0 { 0 } else { self.state.gpr[decoded.ra as usize] };\n");
            impl_code.push_str("    let address = ra_val.wrapping_add(decoded.immediate as u64);\n");
            impl_code.push_str("    \n");
            impl_code.push_str(&format!("    // TODO: Implement proper load logic for {}\n", info.mnemonic));
            impl_code.push_str("    let value = memory.read32(address as u32)? as u64;\n");
            impl_code.push_str("    self.state.gpr[decoded.rd as usize] = value;\n");
            impl_code.push_str("    \n");
            impl_code.push_str(&format!("    trace!(\"📥 {}: r{{}} = 0x{{:016X}} from 0x{{:016X}}\", decoded.rd, value, address);\n", 
                info.mnemonic.to_uppercase()));
            impl_code.push_str("    self.state.pc += 4;\n");
        } else if info.description.to_lowercase().contains("store") {
            impl_code.push_str(&format!("    // Store instruction: {}\n", info.description));
            impl_code.push_str("    let ra_val = if decoded.ra == 0 { 0 } else { self.state.gpr[decoded.ra as usize] };\n");
            impl_code.push_str("    let address = ra_val.wrapping_add(decoded.immediate as u64);\n");
            impl_code.push_str("    let value = self.state.gpr[decoded.rs as usize] as u32;\n");
            impl_code.push_str("    \n");
            impl_code.push_str(&format!("    // TODO: Implement proper store logic for {}\n", info.mnemonic));
            impl_code.push_str("    memory.write32(address as u32, value)?;\n");
            impl_code.push_str("    \n");
            impl_code.push_str(&format!("    trace!(\"📤 {}: 0x{{:016X}} to 0x{{:016X}}\", value, address);\n", 
                info.mnemonic.to_uppercase()));
            impl_code.push_str("    self.state.pc += 4;\n");
        } else if info.description.to_lowercase().contains("arithmetic") || info.mnemonic.to_lowercase().contains("add") {
            impl_code.push_str(&format!("    // Arithmetic instruction: {}\n", info.description));
            impl_code.push_str("    let ra_val = if decoded.ra == 0 { 0 } else { self.state.gpr[decoded.ra as usize] };\n");
            impl_code.push_str("    let immediate = decoded.immediate as u64;\n");
            impl_code.push_str("    \n");
            impl_code.push_str(&format!("    // TODO: Implement proper arithmetic logic for {}\n", info.mnemonic));
            impl_code.push_str("    let result = ra_val.wrapping_add(immediate);\n");
            impl_code.push_str("    self.state.gpr[decoded.rd as usize] = result;\n");
            impl_code.push_str("    \n");
            impl_code.push_str(&format!("    trace!(\"🔢 {}: r{{}} = r{{}} + 0x{{:016X}} = 0x{{:016X}}\", decoded.rd, decoded.ra, immediate, result);\n", 
                info.mnemonic.to_uppercase()));
            impl_code.push_str("    self.state.pc += 4;\n");
        } else {
            impl_code.push_str(&format!("    // TODO: Implement execution logic for {}\n", info.mnemonic));
            impl_code.push_str(&format!("    warn!(\"❌ {} instruction not yet implemented\");\n", info.mnemonic.to_uppercase()));
            impl_code.push_str("    self.state.pc += 4;\n");
        }
        
        impl_code.push_str("},\n");
        impl_code
    }
    
    fn generate_summary_report(&self) {
        println!("📊 Generating comprehensive summary report...");
        
        let mut report = String::new();
        report.push_str("PowerPC Opcode Implementation Report\n");
        report.push_str("===================================\n\n");
        report.push_str(&format!("Total Opcodes: {}\n", self.opcodes.len()));
        report.push_str(&format!("Implemented: {}\n", self.implemented_opcodes.len()));
        report.push_str(&format!("Missing: {}\n", self.missing_opcodes.len()));
                report.push_str(&format!("Implementation Rate: {:.1}%\n\n",
            (self.implemented_opcodes.len() as f64 / self.opcodes.len() as f64) * 100.0));
        
        report.push_str("IMPLEMENTED OPCODES:\n");
        report.push_str("===================\n");
        for opcode in &self.implemented_opcodes {
            if let Some(info) = self.opcodes.get(opcode) {
                report.push_str(&format!("0x{:02X}: {} - {}\n", opcode, info.mnemonic, info.description));
                report.push_str(&format!("  Location: {}:{}\n\n", info.file_location, info.line_number));
            }
        }
        
        report.push_str("MISSING OPCODES:\n");
        report.push_str("================\n");
        for opcode in &self.missing_opcodes {
            if let Some(info) = self.opcodes.get(opcode) {
                let priority = self.get_priority(info);
                report.push_str(&format!("0x{:02X}: {} - {}\n", opcode, info.mnemonic, info.description));
                report.push_str(&format!("  Priority: {}\n\n", priority));
            }
        }
        
        report.push_str("RECOMMENDATIONS:\n");
        report.push_str("================\n");
        report.push_str("• Start with HIGH priority opcodes for core functionality\n");
        report.push_str("• Implement load/store instructions for basic memory operations\n");
        report.push_str("• Add arithmetic and logical instructions for computation\n");
        report.push_str("• Implement branch instructions for control flow\n");
        report.push_str("• Add comparison instructions for conditional logic\n");
        report.push_str("• Consider implementing vector instructions for performance\n");
        report.push_str("• Add comprehensive error handling for invalid instructions\n");
        report.push_str("• Create extensive test coverage for all implemented opcodes\n");
        report.push_str("• Document instruction behavior and edge cases\n");
        report.push_str("• Optimize frequently used instruction paths\n");
        
        // Write to file
        fs::write("opcode_implementation_report.txt", &report).expect("Failed to write report");
        println!("📊 Generated comprehensive report in opcode_implementation_report.txt");
    }
    
    fn get_priority(&self, info: &OpcodeInfo) -> String {
        let mnemonic = info.mnemonic.to_lowercase();
        
        if mnemonic.contains("add") || mnemonic.contains("sub") || mnemonic.contains("mul") || 
           mnemonic.contains("div") || mnemonic.contains("and") || mnemonic.contains("or") || 
           mnemonic.contains("xor") {
            "HIGH - Core arithmetic/logical operations".to_string()
        } else if mnemonic.contains("load") || mnemonic.contains("store") || mnemonic.contains("lwz") || 
                  mnemonic.contains("stw") {
            "HIGH - Core memory operations".to_string()
        } else if mnemonic.contains("branch") || mnemonic.contains("jump") || mnemonic.contains("call") {
            "HIGH - Core control flow operations".to_string()
        } else if mnemonic.contains("cmp") || mnemonic.contains("test") {
            "MEDIUM - Comparison operations".to_string()
        } else if mnemonic.contains("shift") || mnemonic.contains("rotate") {
            "MEDIUM - Bit manipulation operations".to_string()
        } else if mnemonic.contains("float") || mnemonic.contains("vector") {
            "LOW - Advanced features".to_string()
        } else {
            "MEDIUM - General purpose operations".to_string()
        }
    }
    
    fn run_full_analysis(&mut self) {
        println!("🚀 PowerPC Opcode Implementation Analysis");
        println!("{}", "=".repeat(50));
        
        // Scan codebase
        self.scan_codebase();
        
        // Generate missing implementations
        self.generate_missing_implementations();
        
        // Generate execution logic
        self.generate_execution_implementations();
        
        // Generate summary report
        self.generate_summary_report();
        
        println!("\n🎉 Analysis Complete!");
        println!("📊 Implementation Rate: {:.1}%", 
            (self.implemented_opcodes.len() as f64 / self.opcodes.len() as f64) * 100.0);
        println!("📝 Generated files:");
        println!("  • missing_opcodes.rs - Instruction decoding templates");
        println!("  • missing_executions.rs - Execution logic templates");
        println!("  • opcode_implementation_report.txt - Human-readable report");
    }
}

fn main() {
    let mut scanner = PowerPCOpcodeScanner::new();
    scanner.run_full_analysis();
    
        // Print summary to console
    println!("\n📋 SUMMARY:");
    println!("Total PowerPC opcodes: {}", scanner.opcodes.len());
    println!("Currently implemented: {}", scanner.implemented_opcodes.len());
    println!("Missing implementations: {}", scanner.missing_opcodes.len());
    println!("Implementation rate: {:.1}%",
        (scanner.implemented_opcodes.len() as f64 / scanner.opcodes.len() as f64) * 100.0);
    
    if !scanner.missing_opcodes.is_empty() {
        println!("\n🔧 Next steps:");
        println!("1. Review missing_opcodes.rs for instruction decoding templates");
        println!("2. Review missing_executions.rs for execution logic templates");
        println!("3. Review opcode_implementation_report.txt for priority recommendations");
        println!("4. Start implementing HIGH priority opcodes first");
        println!("5. Add comprehensive tests for each implemented opcode");
    }
} 