//! Simple PowerPC assembler for test programs

use anyhow::{Result, anyhow};
use std::collections::HashMap;

/// PowerPC instruction assembler
pub struct PowerPCAssembler {
	/// Current assembly address
	pub address: u32,
}

impl PowerPCAssembler {
	pub fn new(start_address: u32) -> Self {
		Self {
			address: start_address,
		}
	}
	
	/// Assemble a single instruction
	pub fn assemble(&mut self, mnemonic: &str) -> Result<u32> {
		// Split by whitespace and remove commas
		let parts: Vec<&str> = mnemonic
			.split_whitespace()
			.map(|s| s.trim_end_matches(','))
			.collect();
		if parts.is_empty() {
			return Err(anyhow!("Empty mnemonic"));
		}
		
		let opcode = parts[0].to_lowercase();
		match opcode.as_str() {
			"addi" => self.assemble_addi(&parts),
			"add" => self.assemble_add(&parts),
			"ori" => self.assemble_ori(&parts),
			"oris" => self.assemble_oris(&parts),
			"andi" => self.assemble_andi(&parts),
			"andis" => self.assemble_andis(&parts),
			"xori" => self.assemble_xori(&parts),
			"xoris" => self.assemble_xoris(&parts),
			"subi" => self.assemble_subi(&parts),
			"cmpwi" => self.assemble_cmpwi(&parts),
			"b" => self.assemble_b(&parts),
			"beq" => self.assemble_beq(&parts),
			"bne" => self.assemble_bne(&parts),
			"bgt" => self.assemble_bgt(&parts),
			"blt" => self.assemble_blt(&parts),
			"bc" => self.assemble_bc(&parts),
			"blr" => self.assemble_blr(&parts),
			"bctr" => self.assemble_bctr(&parts),
			"stw" => self.assemble_stw(&parts),
			"lwz" => self.assemble_lwz(&parts),
			"rlwinm" => self.assemble_rlwinm(&parts),
			"nop" => Ok(0x60000000), // ori r0, r0, 0
			_ => Err(anyhow!("Unknown opcode: {}", opcode)),
		}
	}
	
	/// Assemble multiple instructions
	pub fn assemble_program(&mut self, mnemonics: &[&str]) -> Result<Vec<u32>> {
		let mut instructions = Vec::new();
		for mnemonic in mnemonics {
			let instruction = self.assemble(mnemonic)?;
			instructions.push(instruction);
			self.address += 4;
		}
		Ok(instructions)
	}
	
	/// Assemble with labels: supports lines ending with ':' and branch targets as labels
	pub fn assemble_program_with_labels(&mut self, mnemonics: &[&str]) -> Result<Vec<u32>> {
		let start_address = self.address;
		// First pass: collect labels
		let mut labels: HashMap<String, u32> = HashMap::new();
		let mut address_cursor = start_address;
		for line in mnemonics.iter() {
			let t = line.trim();
			if t.is_empty() { continue; }
			if t.ends_with(':') {
				let name = t.trim_end_matches(':').to_string();
				labels.insert(name, address_cursor);
			} else {
				address_cursor = address_cursor.wrapping_add(4);
			}
		}
		
		// Second pass: assemble, resolving labels
		self.address = start_address;
		let mut output: Vec<u32> = Vec::new();
		for line in mnemonics.iter() {
			let t = line.trim();
			if t.is_empty() || t.ends_with(':') { continue; }
			let parts: Vec<&str> = t.split_whitespace().map(|s| s.trim_end_matches(',')).collect();
			if parts.is_empty() { continue; }
			let op = parts[0].to_lowercase();
			let ins = match op.as_str() {
				"b" => self.assemble_b_label(&parts, &labels)?,
				"beq" => self.assemble_beq_label(&parts, &labels)?,
				"bne" => self.assemble_bne_label(&parts, &labels)?,
				"bgt" => self.assemble_bgt_label(&parts, &labels)?,
				"blt" => self.assemble_blt_label(&parts, &labels)?,
				"bc" => self.assemble_bc_label(&parts, &labels)?,
				_ => self.assemble(t)?,
			};
			output.push(ins);
			self.address = self.address.wrapping_add(4);
		}
		Ok(output)
	}
	
	fn resolve_target(&self, token: &str, labels: &HashMap<String, u32>) -> Result<i32> {
		// numeric +/- forms
		if token.starts_with('+') || token.starts_with('-') || token.starts_with('0') || token.chars().next().unwrap_or(' ').is_ascii_digit() {
			let off = self.parse_immediate(token)? as i32;
			return Ok(off);
		}
		// label lookup
		if let Some(&addr) = labels.get(token) {
			let current = self.address;
			let delta = (addr as i32).wrapping_sub(current as i32);
			return Ok(delta);
		}
		Err(anyhow!("Unknown branch target: {}", token))
	}
	
	fn assemble_b_label(&self, parts: &[&str], labels: &HashMap<String, u32>) -> Result<u32> {
		if parts.len() != 2 { return Err(anyhow!("b requires 1 operand: target")); }
		let target = self.resolve_target(parts[1], labels)?;
		let instruction = (0x12 << 26) | (((target as i32) as u32) & 0x0000_FFFC);
		Ok(instruction)
	}
	fn assemble_beq_label(&self, parts: &[&str], labels: &HashMap<String, u32>) -> Result<u32> {
		if parts.len() != 2 { return Err(anyhow!("beq requires 1 operand: target")); }
		let target = self.resolve_target(parts[1], labels)?;
		let instruction = (0x12 << 26) | (12 << 21) | (0 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	fn assemble_bne_label(&self, parts: &[&str], labels: &HashMap<String, u32>) -> Result<u32> {
		if parts.len() != 2 { return Err(anyhow!("bne requires 1 operand: target")); }
		let target = self.resolve_target(parts[1], labels)?;
		let instruction = (0x12 << 26) | (4 << 21) | (0 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	fn assemble_bgt_label(&self, parts: &[&str], labels: &HashMap<String, u32>) -> Result<u32> {
		if parts.len() != 2 { return Err(anyhow!("bgt requires 1 operand: target")); }
		let target = self.resolve_target(parts[1], labels)?;
		let instruction = (0x12 << 26) | (12 << 21) | (1 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	fn assemble_blt_label(&self, parts: &[&str], labels: &HashMap<String, u32>) -> Result<u32> {
		if parts.len() != 2 { return Err(anyhow!("blt requires 1 operand: target")); }
		let target = self.resolve_target(parts[1], labels)?;
		let instruction = (0x12 << 26) | (12 << 21) | (0 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	fn assemble_bc_label(&self, parts: &[&str], labels: &HashMap<String, u32>) -> Result<u32> {
		if parts.len() != 4 { return Err(anyhow!("bc requires 3 operands: bo, bi, target")); }
		let bo: u8 = parts[1].parse()?;
		let bi: u8 = parts[2].parse()?;
		let target = self.resolve_target(parts[3], labels)?;
		let instruction = (0x12 << 26) | ((bo as u32) << 21) | ((bi as u32) << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	
	/// Parse register number from string (e.g., "r3" -> 3)
	fn parse_register(&self, reg: &str) -> Result<u8> {
		if reg.starts_with('r') {
			reg[1..].parse::<u8>().map_err(|_| anyhow!("Invalid register: {}", reg))
		} else {
			reg.parse::<u8>().map_err(|_| anyhow!("Invalid register: {}", reg))
		}
	}
	
	/// Parse immediate value (supports hex with 0x prefix)
	fn parse_immediate(&self, imm: &str) -> Result<i16> {
		if imm.starts_with("0x") {
			let value = u16::from_str_radix(&imm[2..], 16)
				.map_err(|_| anyhow!("Invalid hex immediate: {}", imm))?;
			Ok(value as i16)
		} else {
			imm.parse::<i16>().map_err(|_| anyhow!("Invalid immediate: {}", imm))
		}
	}
	
	/// Parse unsigned immediate value
	fn parse_uimmediate(&self, imm: &str) -> Result<u16> {
		if imm.starts_with("0x") {
			u16::from_str_radix(&imm[2..], 16)
				.map_err(|_| anyhow!("Invalid hex immediate: {}", imm))
		} else {
			imm.parse::<u16>().map_err(|_| anyhow!("Invalid immediate: {}", imm))
		}
	}
	
	/// Assemble addi instruction: addi rd, ra, immediate
	fn assemble_addi(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("addi requires 3 operands: rd, ra, immediate"));
		}
		
		let rd = self.parse_register(parts[1])?;
		let ra = self.parse_register(parts[2])?;
		let immediate = self.parse_immediate(parts[3])?;
		
		// addi: opcode 0x0E, rd, ra, immediate
		let instruction = (0x0E << 26) | ((rd as u32) << 21) | ((ra as u32) << 16) | (immediate as u32 & 0xFFFF);
		Ok(instruction)
	}
	
	/// Assemble add instruction: add rd, ra, rb
	fn assemble_add(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("add requires 3 operands: rd, ra, rb"));
		}
		
		let rd = self.parse_register(parts[1])?;
		let ra = self.parse_register(parts[2])?;
		let rb = self.parse_register(parts[3])?;
		
		// add: opcode 0x1F, rd, ra, rb
		let instruction = (0x1F << 26) | ((rd as u32) << 21) | ((ra as u32) << 16) | ((rb as u32) << 11);
		Ok(instruction)
	}
	
	/// Assemble ori instruction: ori ra, rs, immediate
	fn assemble_ori(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("ori requires 3 operands: ra, rs, immediate"));
		}
		
		let ra = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let immediate = self.parse_uimmediate(parts[3])?;
		
		// ori: opcode 0x18, rs, ra, immediate
		let instruction = (0x18 << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | immediate as u32;
		Ok(instruction)
	}
	
	/// Assemble oris instruction: oris ra, rs, immediate
	fn assemble_oris(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("oris requires 3 operands: ra, rs, immediate"));
		}
		
		let ra = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let immediate = self.parse_uimmediate(parts[3])?;
		
		// oris: opcode 0x0D, rs, ra, immediate
		let instruction = (0x0D << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | immediate as u32;
		Ok(instruction)
	}
	
	/// Assemble andi instruction: andi ra, rs, immediate
	fn assemble_andi(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("andi requires 3 operands: ra, rs, immediate"));
		}
		
		let ra = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let immediate = self.parse_uimmediate(parts[3])?;
		
		// andi: opcode 0x0A, rs, ra, immediate (AA=0)
		let instruction = (0x0A << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | immediate as u32;
		Ok(instruction)
	}
	
	/// Assemble andis instruction: andis ra, rs, immediate
	fn assemble_andis(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("andis requires 3 operands: ra, rs, immediate"));
		}
		
		let ra = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let immediate = self.parse_uimmediate(parts[3])?;
		
		// andis: opcode 0x0A, rs, ra, immediate (AA=1)
		let instruction = (0x0A << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | immediate as u32 | (1 << 29);
		Ok(instruction)
	}
	
	/// Assemble xori instruction: xori ra, rs, immediate
	fn assemble_xori(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("xori requires 3 operands: ra, rs, immediate"));
		}
		
		let ra = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let immediate = self.parse_uimmediate(parts[3])?;
		
		// xori: opcode 0x1A, rs, ra, immediate (AA=0)
		let instruction = (0x1A << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | immediate as u32;
		Ok(instruction)
	}
	
	/// Assemble xoris instruction: xoris ra, rs, immediate
	fn assemble_xoris(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("xoris requires 3 operands: ra, rs, immediate"));
		}
		
		let ra = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let immediate = self.parse_uimmediate(parts[3])?;
		
		// xoris: opcode 0x1B, rs, ra, immediate
		let instruction = (0x1B << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | immediate as u32;
		Ok(instruction)
	}
	
	/// Assemble subi instruction: subi rd, ra, immediate
	fn assemble_subi(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("subi requires 3 operands: rd, ra, immediate"));
		}
		
		let rd = self.parse_register(parts[1])?;
		let ra = self.parse_register(parts[2])?;
		let immediate = self.parse_immediate(parts[3])?;
		
		// subi: opcode 0x0F, rd, ra, immediate
		let instruction = (0x0F << 26) | ((rd as u32) << 21) | ((ra as u32) << 16) | (immediate as u32 & 0xFFFF);
		Ok(instruction)
	}
	
	/// Assemble cmpwi instruction: cmpwi cr, ra, immediate
	fn assemble_cmpwi(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("cmpwi requires 3 operands: cr, ra, immediate"));
		}
		
		let cr = if parts[1].starts_with("cr") {
			parts[1][2..].parse::<u8>().unwrap_or(0)
		} else {
			0
		};
		let ra = self.parse_register(parts[2])?;
		let immediate = self.parse_immediate(parts[3])?;
		
		// cmpwi: opcode 0x0B, cr, ra, immediate
		let instruction = (0x0B << 26) | ((cr as u32) << 21) | ((ra as u32) << 16) | (immediate as u32 & 0xFFFF);
		Ok(instruction)
	}
	
	/// Assemble unconditional branch: b target
	fn assemble_b(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 2 {
			return Err(anyhow!("b requires 1 operand: target"));
		}
		
		let target = self.parse_immediate(parts[1])?;
		
		// b: opcode 0x12, target (relative, stored in low 16 bits, 4-byte aligned)
		let instruction = (0x12 << 26) | (((target as i32) as u32) & 0x0000_FFFC);
		Ok(instruction)
	}
	
	/// Assemble branch if equal: beq target
	fn assemble_beq(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 2 {
			return Err(anyhow!("beq requires 1 operand: target"));
		}
		
		let target = self.parse_immediate(parts[1])?;
		
		// beq: opcode 0x12, bo=12, bi=0, target (branch if CR0 EQ)
		let instruction = (0x12 << 26) | (12 << 21) | (0 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	
	/// Assemble branch if not equal: bne target
	fn assemble_bne(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 2 {
			return Err(anyhow!("bne requires 1 operand: target"));
		}
		
		let target = self.parse_immediate(parts[1])?;
		
		// bne: opcode 0x12, bo=4, bi=0, target (branch if CR0 EQ not set)
		let instruction = (0x12 << 26) | (4 << 21) | (0 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	
	/// Assemble branch if greater than: bgt target
	fn assemble_bgt(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 2 {
			return Err(anyhow!("bgt requires 1 operand: target"));
		}
		
		let target = self.parse_immediate(parts[1])?;
		
		// bgt: opcode 0x12, bo=12, bi=1, target (branch if CR0 GT)
		let instruction = (0x12 << 26) | (12 << 21) | (1 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	
	/// Assemble branch if less than: blt target
	fn assemble_blt(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 2 {
			return Err(anyhow!("blt requires 1 operand: target"));
		}
		
		let target = self.parse_immediate(parts[1])?;
		
		// blt: opcode 0x12, bo=12, bi=0, target (branch if CR0 LT)
		let instruction = (0x12 << 26) | (12 << 21) | (0 << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	
	/// Assemble generic conditional branch: bc bo, bi, target
	fn assemble_bc(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 4 {
			return Err(anyhow!("bc requires 3 operands: bo, bi, target"));
		}
		let bo: u8 = parts[1].parse()?;
		let bi: u8 = parts[2].parse()?;
		let target = self.parse_immediate(parts[3])?;
		let instruction = (0x12 << 26) | ((bo as u32) << 21) | ((bi as u32) << 16) | (((target as i32 >> 2) as u32) & 0x03FF_FFFC);
		Ok(instruction)
	}
	
	/// Assemble branch to link register: blr
	fn assemble_blr(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 1 { return Err(anyhow!("blr takes no operands")); }
		let bo: u8 = 0x14;
		let bi: u8 = 0x14;
		let instruction = (0x19 << 26) | ((bo as u32) << 21) | ((bi as u32) << 16);
		Ok(instruction)
	}
	
	/// Assemble branch to count register: bctr
	fn assemble_bctr(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 1 { return Err(anyhow!("bctr takes no operands")); }
		let bo: u8 = 0x14;
		let bi: u8 = 0x16;
		let instruction = (0x19 << 26) | ((bo as u32) << 21) | ((bi as u32) << 16);
		Ok(instruction)
	}
	
	/// Assemble store word: stw rs, offset(ra)
	fn assemble_stw(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 3 {
			return Err(anyhow!("stw requires 2 operands: rs, offset(ra)"));
		}
		
		let rs = self.parse_register(parts[1])?;
		
		// Parse offset(ra) format
		let offset_ra = parts[2];
		let paren_pos = offset_ra.find('(').ok_or_else(|| anyhow!("Invalid offset(ra) format: {}", offset_ra))?;
		let offset = self.parse_immediate(&offset_ra[..paren_pos])?;
		let ra = self.parse_register(&offset_ra[paren_pos + 1..offset_ra.len() - 1])?;
		
		// stw: opcode 0x24, rs, ra, offset
		let instruction = (0x24 << 26) | ((rs as u32) << 21) | ((ra as u32) << 16) | (offset as u32 & 0xFFFF);
		Ok(instruction)
	}
	
	/// Assemble load word zero: lwz rd, offset(ra)
	fn assemble_lwz(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 3 {
			return Err(anyhow!("lwz requires 2 operands: rd, offset(ra)"));
		}
		
		let rd = self.parse_register(parts[1])?;
		
		// Parse offset(ra) format
		let offset_ra = parts[2];
		let paren_pos = offset_ra.find('(').ok_or_else(|| anyhow!("Invalid offset(ra) format: {}", offset_ra))?;
		let offset = self.parse_immediate(&offset_ra[..paren_pos])?;
		let ra = self.parse_register(&offset_ra[paren_pos + 1..offset_ra.len() - 1])?;
		
		// lwz: opcode 0x20, rd, ra, offset
		let instruction = (0x20 << 26) | ((rd as u32) << 21) | ((ra as u32) << 16) | (offset as u32 & 0xFFFF);
		Ok(instruction)
	}
	
	/// Assemble rotate left word immediate and mask: rlwinm rd, rs, sh, mb, me
	fn assemble_rlwinm(&self, parts: &[&str]) -> Result<u32> {
		if parts.len() != 6 {
			return Err(anyhow!("rlwinm requires 5 operands: rd, rs, sh, mb, me"));
		}
		
		let rd = self.parse_register(parts[1])?;
		let rs = self.parse_register(parts[2])?;
		let sh = parts[3].parse::<u8>()?;
		let mb = parts[4].parse::<u8>()?;
		let me = parts[5].parse::<u8>()?;
		
		// rlwinm: opcode 0x15, rd, rs, sh, mb, me
		let instruction = (0x15 << 26) | ((rd as u32) << 16) | ((rs as u32) << 21) | ((sh as u32) << 11) | ((mb as u32) << 6) | (me as u32);
		Ok(instruction)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	
	#[test]
	fn test_assemble_addi() {
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let instruction = assembler.assemble("addi r3, r0, 5").unwrap();
		assert_eq!(instruction, 0x38600005);
	}
	
	#[test]
	fn test_assemble_ori() {
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let instruction = assembler.assemble("ori r6, r0, 0x1234").unwrap();
		assert_eq!(instruction, 0x60061234);
	}
	
	#[test]
	fn test_assemble_program() {
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let program = vec![
			"addi r3, r0, 5",
			"addi r4, r0, 3",
			"add r5, r3, r4",
		];
		
		let instructions = assembler.assemble_program(&program).unwrap();
		assert_eq!(instructions.len(), 3);
		assert_eq!(instructions[0], 0x38600005); // addi r3, r0, 5
		assert_eq!(instructions[1], 0x38800003); // addi r4, r0, 3
		assert_eq!(instructions[2], 0x7CA32000); // add r5, r3, r4
	}
	
	#[test]
	fn test_assemble_program_with_labels() {
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let program = vec![
			"start:",
			"addi r3, r0, 1",
			"beq end",
			"addi r3, r3, 1",
			"end:",
			"addi r4, r0, 2",
		];
		let instructions = assembler.assemble_program_with_labels(&program).unwrap();
		assert_eq!(instructions.len(), 4);
	}
	
	// Minimal disassembler for roundtrip tests (covers mnemonics used below)
	fn mini_disasm(instruction: u32) -> String {
		let op = (instruction >> 26) & 0x3F;
		match op {
			0x0E => {
				let rd = ((instruction >> 21) & 0x1F) as u8;
				let ra = ((instruction >> 16) & 0x1F) as u8;
				let imm = (instruction & 0xFFFF) as i16;
				format!("addi r{}, r{}, {}", rd, ra, imm)
			}
			0x1F => {
				let rd = ((instruction >> 21) & 0x1F) as u8;
				let ra = ((instruction >> 16) & 0x1F) as u8;
				let rb = ((instruction >> 11) & 0x1F) as u8;
				format!("add r{}, r{}, r{}", rd, ra, rb)
			}
			0x18 => {
				let rs = ((instruction >> 21) & 0x1F) as u8;
				let ra = ((instruction >> 16) & 0x1F) as u8;
				let imm = (instruction & 0xFFFF) as u16;
				format!("ori r{}, r{}, 0x{:04X}", ra, rs, imm)
			}
			0x0F => {
				let rd = ((instruction >> 21) & 0x1F) as u8;
				let ra = ((instruction >> 16) & 0x1F) as u8;
				let imm = (instruction & 0xFFFF) as i16;
				format!("subi r{}, r{}, {}", rd, ra, imm)
			}
			0x0B => {
				let cr = ((instruction >> 21) & 0x1F) as u8;
				let ra = ((instruction >> 16) & 0x1F) as u8;
				let imm = (instruction & 0xFFFF) as i16;
				format!("cmpwi cr{}, r{}, {}", cr, ra, imm)
			}
			0x12 => {
				let bo = ((instruction >> 21) & 0x1F) as u8;
				let bi = ((instruction >> 16) & 0x1F) as u8;
				let bd = (instruction & 0xFFFC) as i32;
				let offset = (bd as i16) as i32;
				if bo == 12 && bi == 0 {
					format!("beq {}", offset)
				} else if bo == 4 && bi == 0 {
					format!("bne {}", offset)
				} else if bo == 12 && bi == 1 {
					format!("bgt {}", offset)
				} else if bo == 0 {
					format!("b {}", offset)
				} else {
					format!("bc {}, {}, {}", bo, bi, offset)
				}
			}
			0x19 => {
				let bo = ((instruction >> 21) & 0x1F) as u8;
				let bi = ((instruction >> 16) & 0x1F) as u8;
				if bo == 0x14 && bi == 0x14 { "blr".to_string() } else if bo == 0x14 && bi == 0x16 { "bctr".to_string() } else { format!("bcx {},{}", bo, bi) }
			}
			_ => format!("unknown 0x{:08X}", instruction),
		}
	}
	
	#[test]
	fn test_roundtrip_minimal() {
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let mnems = vec![
			"addi r3, r0, 10",
			"add r5, r3, r3",
			"ori r6, r0, 0xBEEF",
			"subi r7, r5, 3",
			"cmpwi cr0, r7, 12",
			"beq +8",
			"b -4",
			"blr",
			"bctr",
		];
		let ins = assembler.assemble_program(&mnems).unwrap();
		let round: Vec<String> = ins.into_iter().map(mini_disasm).collect();
		assert!(round[0].starts_with("addi"));
		assert!(round[1].starts_with("add"));
		assert!(round[2].starts_with("ori"));
		assert!(round[3].starts_with("subi"));
		assert!(round[4].starts_with("cmpwi"));
		assert!(round[5].starts_with("beq"));
		assert!(round[6].starts_with("b "));
		assert_eq!(round[7], "blr");
		assert_eq!(round[8], "bctr");
	}

	#[test]
	fn test_decode_parity_logical_immediates() {
		use crate::cpu::{PowerPCCpu, InstructionType};
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let program = vec![
			"xori r10, r6, 0x00AA",
			"xoris r11, r6, 0x55AA",
		];
		let bytes = assembler.assemble_program(&program).unwrap();
		println!("Assembled bytes: {:08X}, {:08X}", bytes[0], bytes[1]);
		let cpu = PowerPCCpu::new();
		let d2 = cpu.decode_instruction(bytes[0]).unwrap();
		println!("Decoded instruction: {:?}", d2);
		assert_eq!(d2.instruction_type, InstructionType::Xori);
		assert_eq!(d2.ra, 10);
		assert_eq!(d2.rs, 6);
		assert_eq!(d2.immediate_unsigned, 0x00AA);
		let d3 = cpu.decode_instruction(bytes[1]).unwrap();
		println!("Decoded instruction: {:?}", d3);
		assert_eq!(d3.instruction_type, InstructionType::Xoris);
		assert_eq!(d3.ra, 11);
		assert_eq!(d3.rs, 6);
		assert_eq!(d3.immediate_unsigned, 0x55AA);
	}

	#[test]
	fn test_decode_parity_load_store_and_rlwinm() {
		use crate::cpu::{PowerPCCpu, InstructionType};
		let mut assembler = PowerPCAssembler::new(0x80000000);
		let program = vec![
			"stw r5, -4(r3)",
			"lwz r6, 8(r4)",
			"rlwinm r7, r8, 5, 10, 20",
		];
		let bytes = assembler.assemble_program(&program).unwrap();
		        let cpu = PowerPCCpu::new();
		let stw_d = cpu.decode_instruction(bytes[0]).unwrap();
		assert_eq!(stw_d.instruction_type, InstructionType::Stw);
		assert_eq!(stw_d.rs, 5);
		assert_eq!(stw_d.ra, 3);
		assert_eq!(stw_d.immediate as i16, -4);
		let lwz_d = cpu.decode_instruction(bytes[1]).unwrap();
		assert_eq!(lwz_d.instruction_type, InstructionType::Lwz);
		assert_eq!(lwz_d.rd, 6);
		assert_eq!(lwz_d.ra, 4);
		assert_eq!(lwz_d.immediate as i16, 8);
		let rlw_d = cpu.decode_instruction(bytes[2]).unwrap();
		assert_eq!(rlw_d.instruction_type, InstructionType::Rlwinm);
		assert_eq!(rlw_d.rd, 7);
		assert_eq!(rlw_d.rs, 8);
		assert_eq!(rlw_d.immediate as u8, 5);
		assert_eq!(rlw_d.bo, 10);
		assert_eq!(rlw_d.bi, 20);
	}
} 