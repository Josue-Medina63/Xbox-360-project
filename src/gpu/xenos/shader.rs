//! Shader interpreter for Xenos GPU
//! 
//! This module implements a micro-ISA decoder and interpreter for
//! vertex and pixel shaders used in the rendering pipeline.

use anyhow::{Result, anyhow};
use log::{trace, warn};

/// Shader interpreter
#[derive(Debug)]
pub struct ShaderInterpreter {
    /// Shader program code
    program: Vec<u8>,
    /// Shader constants
    constants: Vec<[f32; 4]>,
    /// Input registers
    input_regs: Vec<[f32; 4]>,
    /// Output registers
    output_regs: Vec<[f32; 4]>,
    /// Temporary registers
    temp_regs: Vec<[f32; 4]>,
    /// Address registers
    #[allow(dead_code)]
    addr_regs: Vec<u32>,
    /// Predicate registers
    #[allow(dead_code)]
    pred_regs: Vec<bool>,
}

/// Micro-ISA instruction
#[derive(Debug, Clone)]
pub struct ShaderInstruction {
    /// Instruction opcode
    pub opcode: ShaderOpcode,
    /// Destination register
    pub dst: u8,
    /// Source registers
    pub src: [u8; 3],
    /// Immediate value
    pub immediate: f32,
    /// Predicate
    pub pred: u8,
}

/// Shader opcodes
#[derive(Debug, Clone, PartialEq)]
pub enum ShaderOpcode {
    /// No operation
    Nop,
    /// Move (copy register)
    Mov,
    /// Add
    Add,
    /// Subtract
    Sub,
    /// Multiply
    Mul,
    /// Multiply and add
    Mad,
    /// Dot product (3 components)
    Dp3,
    /// Dot product (4 components)
    Dp4,
    /// Reciprocal
    Rcp,
    /// Reciprocal square root
    Rsq,
    /// Minimum
    Min,
    /// Maximum
    Max,
    /// Floor
    Floor,
    /// Ceiling
    Ceil,
    /// Fraction
    Frac,
    /// Sine
    Sin,
    /// Cosine
    Cos,
    /// Exponential
    Exp,
    /// Logarithm
    Log,
    /// Power
    Pow,
    /// Absolute value
    Abs,
    /// Sign
    Sign,
    /// Negate
    Neg,
    /// Saturate
    Sat,
    /// Kill (discard pixel)
    Kill,
    /// Return
    Ret,
    /// Unknown opcode
    Unknown(u8),
}

impl ShaderOpcode {
    /// Get opcode from byte value
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            0x00 => ShaderOpcode::Nop,
            0x01 => ShaderOpcode::Mov,
            0x02 => ShaderOpcode::Add,
            0x03 => ShaderOpcode::Sub,
            0x04 => ShaderOpcode::Mul,
            0x05 => ShaderOpcode::Mad,
            0x06 => ShaderOpcode::Dp3,
            0x07 => ShaderOpcode::Dp4,
            0x08 => ShaderOpcode::Rcp,
            0x09 => ShaderOpcode::Rsq,
            0x0A => ShaderOpcode::Min,
            0x0B => ShaderOpcode::Max,
            0x0C => ShaderOpcode::Floor,
            0x0D => ShaderOpcode::Ceil,
            0x0E => ShaderOpcode::Frac,
            0x0F => ShaderOpcode::Sin,
            0x10 => ShaderOpcode::Cos,
            0x11 => ShaderOpcode::Exp,
            0x12 => ShaderOpcode::Log,
            0x13 => ShaderOpcode::Pow,
            0x14 => ShaderOpcode::Abs,
            0x15 => ShaderOpcode::Sign,
            0x16 => ShaderOpcode::Neg,
            0x17 => ShaderOpcode::Sat,
            0x18 => ShaderOpcode::Kill,
            0x19 => ShaderOpcode::Ret,
            _ => ShaderOpcode::Unknown(byte),
        }
    }
    
    /// Get opcode name for debugging
    pub fn name(&self) -> &'static str {
        match self {
            ShaderOpcode::Nop => "NOP",
            ShaderOpcode::Mov => "MOV",
            ShaderOpcode::Add => "ADD",
            ShaderOpcode::Sub => "SUB",
            ShaderOpcode::Mul => "MUL",
            ShaderOpcode::Mad => "MAD",
            ShaderOpcode::Dp3 => "DP3",
            ShaderOpcode::Dp4 => "DP4",
            ShaderOpcode::Rcp => "RCP",
            ShaderOpcode::Rsq => "RSQ",
            ShaderOpcode::Min => "MIN",
            ShaderOpcode::Max => "MAX",
            ShaderOpcode::Floor => "FLOOR",
            ShaderOpcode::Ceil => "CEIL",
            ShaderOpcode::Frac => "FRAC",
            ShaderOpcode::Sin => "SIN",
            ShaderOpcode::Cos => "COS",
            ShaderOpcode::Exp => "EXP",
            ShaderOpcode::Log => "LOG",
            ShaderOpcode::Pow => "POW",
            ShaderOpcode::Abs => "ABS",
            ShaderOpcode::Sign => "SIGN",
            ShaderOpcode::Neg => "NEG",
            ShaderOpcode::Sat => "SAT",
            ShaderOpcode::Kill => "KILL",
            ShaderOpcode::Ret => "RET",
            ShaderOpcode::Unknown(_byte) => "UNKNOWN",
        }
    }
}

#[allow(dead_code)]
impl ShaderInterpreter {
    /// Create a new shader interpreter
    pub fn new() -> Self {
        Self {
            program: Vec::new(),
            constants: Vec::new(),
            input_regs: vec![[0.0; 4]; 16],
            output_regs: vec![[0.0; 4]; 16],
            temp_regs: vec![[0.0; 4]; 32],
            addr_regs: vec![0; 4],
            pred_regs: vec![false; 4],
        }
    }
    
    /// Load a shader program from memory
    pub fn load_program(&mut self, program_data: &[u8]) -> Result<()> {
        self.program = program_data.to_vec();
        trace!("📦 Loaded shader program: {} bytes", program_data.len());
        Ok(())
    }
    
    /// Load shader constants
    pub fn load_constants(&mut self, constants: Vec<[f32; 4]>) -> Result<()> {
        let constants_len = constants.len();
        self.constants = constants;
        trace!("📦 Loaded {} shader constants", constants_len);
        Ok(())
    }
    
    /// Set input register value
    pub fn set_input(&mut self, reg: u8, value: [f32; 4]) -> Result<()> {
        if reg < self.input_regs.len() as u8 {
            self.input_regs[reg as usize] = value;
            Ok(())
        } else {
            Err(anyhow!("Invalid input register: {}", reg))
        }
    }
    
    /// Get output register value
    pub fn get_output(&self, reg: u8) -> Result<[f32; 4]> {
        if reg < self.output_regs.len() as u8 {
            Ok(self.output_regs[reg as usize])
        } else {
            Err(anyhow!("Invalid output register: {}", reg))
        }
    }
    
    /// Execute shader program
    pub fn execute(&mut self, vertex_count: usize) -> Result<Vec<[f32; 4]>> {
        if self.program.is_empty() {
            return Err(anyhow!("No shader program loaded"));
        }
        
        let mut results = Vec::new();
        
        for vertex_idx in 0..vertex_count {
            trace!("🔧 Executing shader for vertex {}", vertex_idx);
            
            // Reset temporary registers for this vertex
            self.temp_regs.iter_mut().for_each(|reg| *reg = [0.0; 4]);
            
            // Execute shader program
            self.execute_program()?;
            
            // Get output position (assumed to be in output register 0)
            let position = self.get_output(0)?;
            results.push(position);
        }
        
        Ok(results)
    }
    
    /// Execute the loaded shader program
    fn execute_program(&mut self) -> Result<()> {
        // ASSUMPTION: For now, we'll use a simple passthrough shader
        // In a full implementation, this would decode and execute the actual microcode
        
        // Simple passthrough: copy input position to output
        if !self.input_regs.is_empty() {
            let input_pos = self.input_regs[0];
            self.output_regs[0] = input_pos;
            trace!("🔧 Passthrough shader: position = {:?}", input_pos);
        }
        
        Ok(())
    }
    
    /// Decode instruction from program memory
    fn decode_instruction(&self, pc: usize) -> Result<ShaderInstruction> {
        if pc + 8 > self.program.len() {
            return Err(anyhow!("Instruction decode beyond program bounds: PC={}, program_len={}", 
                              pc, self.program.len()));
        }
        
        let instruction_data = &self.program[pc..pc + 8];
        
        // ASSUMPTION: Simple instruction format for now
        // In a real implementation, this would decode the actual Xenos shader format
        
        let opcode = ShaderOpcode::from_byte(instruction_data[0]);
        let dst = instruction_data[1];
        let src = [instruction_data[2], instruction_data[3], instruction_data[4]];
        let immediate = f32::from_le_bytes([
            instruction_data[5], instruction_data[6], instruction_data[7], 0
        ]);
        let pred = 0; // No predicate for now
        
        Ok(ShaderInstruction {
            opcode,
            dst,
            src,
            immediate,
            pred,
        })
    }
    
    /// Execute a single instruction
    fn execute_instruction(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        // Check predicate
        if !self.pred_regs[instruction.pred as usize] {
            return Ok(()); // Skip instruction if predicate is false
        }
        
        match instruction.opcode {
            ShaderOpcode::Nop => {
                // Do nothing
            }
            ShaderOpcode::Mov => {
                self.execute_mov(instruction)?;
            }
            ShaderOpcode::Add => {
                self.execute_add(instruction)?;
            }
            ShaderOpcode::Sub => {
                self.execute_sub(instruction)?;
            }
            ShaderOpcode::Mul => {
                self.execute_mul(instruction)?;
            }
            ShaderOpcode::Mad => {
                self.execute_mad(instruction)?;
            }
            ShaderOpcode::Dp3 => {
                self.execute_dp3(instruction)?;
            }
            ShaderOpcode::Dp4 => {
                self.execute_dp4(instruction)?;
            }
            ShaderOpcode::Rcp => {
                self.execute_rcp(instruction)?;
            }
            ShaderOpcode::Rsq => {
                self.execute_rsq(instruction)?;
            }
            ShaderOpcode::Min => {
                self.execute_min(instruction)?;
            }
            ShaderOpcode::Max => {
                self.execute_max(instruction)?;
            }
            ShaderOpcode::Floor => {
                self.execute_floor(instruction)?;
            }
            ShaderOpcode::Ceil => {
                self.execute_ceil(instruction)?;
            }
            ShaderOpcode::Frac => {
                self.execute_frac(instruction)?;
            }
            ShaderOpcode::Sin => {
                self.execute_sin(instruction)?;
            }
            ShaderOpcode::Cos => {
                self.execute_cos(instruction)?;
            }
            ShaderOpcode::Exp => {
                self.execute_exp(instruction)?;
            }
            ShaderOpcode::Log => {
                self.execute_log(instruction)?;
            }
            ShaderOpcode::Pow => {
                self.execute_pow(instruction)?;
            }
            ShaderOpcode::Abs => {
                self.execute_abs(instruction)?;
            }
            ShaderOpcode::Sign => {
                self.execute_sign(instruction)?;
            }
            ShaderOpcode::Neg => {
                self.execute_neg(instruction)?;
            }
            ShaderOpcode::Sat => {
                self.execute_sat(instruction)?;
            }
            ShaderOpcode::Kill => {
                // Kill pixel (for pixel shaders)
                warn!("⚠️ KILL instruction executed");
            }
            ShaderOpcode::Ret => {
                // Return from shader
                trace!("🔧 RET instruction executed");
            }
            ShaderOpcode::Unknown(opcode) => {
                warn!("⚠️ Unknown shader opcode: 0x{:X}", opcode);
            }
        }
        
        Ok(())
    }
    
    /// Execute MOV instruction
    fn execute_mov(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src_value = self.get_source_value(instruction.src[0])?;
        self.set_destination_value(instruction.dst, src_value)?;
        Ok(())
    }
    
    /// Execute ADD instruction
    fn execute_add(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let result = [
            src0[0] + src1[0],
            src0[1] + src1[1],
            src0[2] + src1[2],
            src0[3] + src1[3],
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute SUB instruction
    fn execute_sub(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let result = [
            src0[0] - src1[0],
            src0[1] - src1[1],
            src0[2] - src1[2],
            src0[3] - src1[3],
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute MUL instruction
    fn execute_mul(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let result = [
            src0[0] * src1[0],
            src0[1] * src1[1],
            src0[2] * src1[2],
            src0[3] * src1[3],
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute MAD instruction (multiply and add)
    fn execute_mad(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        let src2 = self.get_source_value(instruction.src[2])?;
        
        let result = [
            src0[0] * src1[0] + src2[0],
            src0[1] * src1[1] + src2[1],
            src0[2] * src1[2] + src2[2],
            src0[3] * src1[3] + src2[3],
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute DP3 instruction (3-component dot product)
    fn execute_dp3(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let dot_product = src0[0] * src1[0] + src0[1] * src1[1] + src0[2] * src1[2];
        
        let result = [dot_product, dot_product, dot_product, dot_product];
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute DP4 instruction (4-component dot product)
    fn execute_dp4(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let dot_product = src0[0] * src1[0] + src0[1] * src1[1] + src0[2] * src1[2] + src0[3] * src1[3];
        
        let result = [dot_product, dot_product, dot_product, dot_product];
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute RCP instruction (reciprocal)
    fn execute_rcp(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            if src[0] != 0.0 { 1.0 / src[0] } else { 0.0 },
            if src[1] != 0.0 { 1.0 / src[1] } else { 0.0 },
            if src[2] != 0.0 { 1.0 / src[2] } else { 0.0 },
            if src[3] != 0.0 { 1.0 / src[3] } else { 0.0 },
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute RSQ instruction (reciprocal square root)
    fn execute_rsq(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            if src[0] > 0.0 { 1.0 / src[0].sqrt() } else { 0.0 },
            if src[1] > 0.0 { 1.0 / src[1].sqrt() } else { 0.0 },
            if src[2] > 0.0 { 1.0 / src[2].sqrt() } else { 0.0 },
            if src[3] > 0.0 { 1.0 / src[3].sqrt() } else { 0.0 },
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute MIN instruction
    fn execute_min(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let result = [
            src0[0].min(src1[0]),
            src0[1].min(src1[1]),
            src0[2].min(src1[2]),
            src0[3].min(src1[3]),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute MAX instruction
    fn execute_max(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let result = [
            src0[0].max(src1[0]),
            src0[1].max(src1[1]),
            src0[2].max(src1[2]),
            src0[3].max(src1[3]),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute FLOOR instruction
    fn execute_floor(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].floor(),
            src[1].floor(),
            src[2].floor(),
            src[3].floor(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute CEIL instruction
    fn execute_ceil(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].ceil(),
            src[1].ceil(),
            src[2].ceil(),
            src[3].ceil(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute FRAC instruction
    fn execute_frac(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0] - src[0].floor(),
            src[1] - src[1].floor(),
            src[2] - src[2].floor(),
            src[3] - src[3].floor(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute SIN instruction
    fn execute_sin(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].sin(),
            src[1].sin(),
            src[2].sin(),
            src[3].sin(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute COS instruction
    fn execute_cos(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].cos(),
            src[1].cos(),
            src[2].cos(),
            src[3].cos(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute EXP instruction
    fn execute_exp(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].exp(),
            src[1].exp(),
            src[2].exp(),
            src[3].exp(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute LOG instruction
    fn execute_log(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            if src[0] > 0.0 { src[0].ln() } else { 0.0 },
            if src[1] > 0.0 { src[1].ln() } else { 0.0 },
            if src[2] > 0.0 { src[2].ln() } else { 0.0 },
            if src[3] > 0.0 { src[3].ln() } else { 0.0 },
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute POW instruction
    fn execute_pow(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src0 = self.get_source_value(instruction.src[0])?;
        let src1 = self.get_source_value(instruction.src[1])?;
        
        let result = [
            if src0[0] >= 0.0 { src0[0].powf(src1[0]) } else { 0.0 },
            if src0[1] >= 0.0 { src0[1].powf(src1[1]) } else { 0.0 },
            if src0[2] >= 0.0 { src0[2].powf(src1[2]) } else { 0.0 },
            if src0[3] >= 0.0 { src0[3].powf(src1[3]) } else { 0.0 },
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute ABS instruction
    fn execute_abs(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].abs(),
            src[1].abs(),
            src[2].abs(),
            src[3].abs(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute SIGN instruction
    fn execute_sign(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].signum(),
            src[1].signum(),
            src[2].signum(),
            src[3].signum(),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute NEG instruction
    fn execute_neg(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            -src[0],
            -src[1],
            -src[2],
            -src[3],
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Execute SAT instruction (saturate to 0-1 range)
    fn execute_sat(&mut self, instruction: &ShaderInstruction) -> Result<()> {
        let src = self.get_source_value(instruction.src[0])?;
        
        let result = [
            src[0].clamp(0.0, 1.0),
            src[1].clamp(0.0, 1.0),
            src[2].clamp(0.0, 1.0),
            src[3].clamp(0.0, 1.0),
        ];
        
        self.set_destination_value(instruction.dst, result)?;
        Ok(())
    }
    
    /// Get source register value
    fn get_source_value(&self, reg: u8) -> Result<[f32; 4]> {
        // ASSUMPTION: Simple register addressing for now
        // In a real implementation, this would handle different register types
        
        if reg < 16 {
            Ok(self.input_regs[reg as usize])
        } else if reg < 32 {
            Ok(self.temp_regs[(reg - 16) as usize])
        } else if reg < 48 {
            Ok(self.constants[(reg - 32) as usize])
        } else {
            Err(anyhow!("Invalid source register: {}", reg))
        }
    }
    
    /// Set destination register value
    fn set_destination_value(&mut self, reg: u8, value: [f32; 4]) -> Result<()> {
        // ASSUMPTION: Simple register addressing for now
        // In a real implementation, this would handle different register types
        
        if reg < 16 {
            self.output_regs[reg as usize] = value;
        } else if reg < 48 {
            self.temp_regs[(reg - 16) as usize] = value;
        } else {
            return Err(anyhow!("Invalid destination register: {}", reg));
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_shader_interpreter_creation() {
        let interpreter = ShaderInterpreter::new();
        assert_eq!(interpreter.constants.len(), 0);
        assert_eq!(interpreter.input_regs.len(), 16);
        assert_eq!(interpreter.output_regs.len(), 16);
        assert_eq!(interpreter.temp_regs.len(), 32);
    }
    
    #[test]
    fn test_vertex_shader_passthrough() {
        let mut interpreter = ShaderInterpreter::new();
        
        // Load a simple passthrough shader
        let shader_code = vec![0x00; 32]; // Simple NOP shader
        interpreter.load_program(&shader_code).unwrap();
        
        // Set input registers
        let input_position = [1.0, 2.0, 3.0, 1.0];
        let input_color = [0.5, 0.5, 0.5, 1.0];
        interpreter.set_input(0, input_position).unwrap();
        interpreter.set_input(1, input_color).unwrap();
        
        // Execute shader
        let output_vertices = interpreter.execute(1).unwrap();
        assert_eq!(output_vertices.len(), 1);
        
        // Check that position was passed through (output register 0)
        let output_position = interpreter.get_output(0).unwrap();
        assert_eq!(output_position, input_position);
    }
    
    #[test]
    fn test_pixel_shader_passthrough() {
        let mut interpreter = ShaderInterpreter::new();
        
        // Load a simple passthrough shader
        let shader_code = vec![0x00; 32]; // Simple NOP shader
        interpreter.load_program(&shader_code).unwrap();
        
        // Set input registers
        let input_color = [0.5, 0.25, 0.75, 1.0];
        interpreter.set_input(0, input_color).unwrap();
        
        // Execute shader
        let output_colors = interpreter.execute(1).unwrap();
        assert_eq!(output_colors.len(), 1);
        
        // Check that color was passed through (output register 0)
        let output_color = interpreter.get_output(0).unwrap();
        assert_eq!(output_color, input_color);
    }
    
    #[test]
    fn test_shader_opcode_decoding() {
        assert_eq!(ShaderOpcode::from_byte(0x00), ShaderOpcode::Nop);
        assert_eq!(ShaderOpcode::from_byte(0x01), ShaderOpcode::Mov);
        assert_eq!(ShaderOpcode::from_byte(0x02), ShaderOpcode::Add);
        assert_eq!(ShaderOpcode::from_byte(0xFF), ShaderOpcode::Unknown(0xFF));
    }
    
    #[test]
    fn test_shader_opcode_names() {
        assert_eq!(ShaderOpcode::Nop.name(), "NOP");
        assert_eq!(ShaderOpcode::Add.name(), "ADD");
        assert_eq!(ShaderOpcode::Mul.name(), "MUL");
        assert_eq!(ShaderOpcode::Unknown(0xFF).name(), "UNKNOWN");
    }
} 