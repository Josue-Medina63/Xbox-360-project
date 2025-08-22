//! Trace system for emulator debugging and crash analysis

use std::collections::VecDeque;
use std::sync::Mutex;
use once_cell::sync::Lazy;

/// Trace record for instruction execution
#[derive(Debug, Clone)]
pub struct TraceRecord {
    /// Program counter
    pub pc: u64,
    
    /// Instruction opcode
    pub opcode: u32,
    
    /// General purpose registers (subset)
    pub gpr: [u64; 8], // r0, r1, r2, r3, r4, r5, r12, r13
}

/// Trace system for tracking instruction execution
pub struct TraceSystem {
    /// Ring buffer of trace records
    buffer: VecDeque<TraceRecord>,
    
    /// Maximum capacity
    capacity: usize,
    
    /// Current index
    index: usize,
    
    /// Enabled flag
    enabled: bool,
}

impl TraceSystem {
    /// Create a new trace system
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            index: 0,
            enabled: true,
        }
    }
    
    /// Initialize the trace system
    pub fn init(&mut self, capacity: usize) {
        self.buffer.clear();
        self.capacity = capacity;
        self.index = 0;
        self.enabled = true;
    }
    
    /// Push a trace record
    pub fn push(&mut self, pc: u64, opcode: u32, gpr: &[u64; 32]) {
        if !self.enabled {
            return;
        }
        
        // Extract subset of registers we care about
        let gpr_subset = [
            gpr[0], gpr[1], gpr[2], gpr[3], 
            gpr[4], gpr[5], gpr[12], gpr[13]
        ];
        
        let record = TraceRecord {
            pc,
            opcode,
            gpr: gpr_subset,
        };
        
        if self.buffer.len() >= self.capacity {
            self.buffer.pop_front();
        }
        
        self.buffer.push_back(record);
        self.index += 1;
    }
    
    /// Dump the last N trace records
    pub fn dump_last(&self, n: usize) {
        if !self.enabled {
            println!("Trace system disabled");
            return;
        }
        
        let start = if self.index > n { self.index - n } else { 0 };
        let records = self.buffer.range(start..);
        
        println!("=== Last {} trace records ===", records.len());
        for (i, record) in records.enumerate() {
            println!("[{:04}] pc=0x{:016X} op=0x{:08X} r0=0x{:016X} r1=0x{:016X} r3=0x{:016X}",
                start + i, record.pc, record.opcode, 
                record.gpr[0], record.gpr[1], record.gpr[3]);
        }
    }
    
    /// Get crash packet information
    pub fn get_crash_packet(&self, pc: u64, lr: u64, ctr: u64, xer: u32, cr: u32, gpr: &[u64; 32]) -> String {
        let mut packet = String::new();
        packet.push_str("CRASH:\n");
        packet.push_str(&format!(" PC=0x{:016X} LR=0x{:016X} CTR=0x{:016X} XER=0x{:08X} CR=0x{:08X}\n",
            pc, lr, ctr, xer, cr));
        
        // Add GPR values
        packet.push_str(" GPR0..13=");
        for i in 0..14 {
            packet.push_str(&format!("0x{:016X} ", gpr[i]));
        }
        packet.push_str("\n");
        
        // Add last trace records
        packet.push_str(" LAST_TRACE(64):\n");
        let records = self.buffer.iter().rev().take(64);
        for record in records {
            packet.push_str(&format!(" 0x{:016X}:0x{:08X}", record.pc, record.opcode));
        }
        packet.push_str("\n");
        
        packet
    }
    
    /// Enable/disable tracing
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    
    /// Check if tracing is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
    
    /// Get current trace count
    pub fn get_count(&self) -> usize {
        self.index
    }
    
    /// Clear trace buffer
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.index = 0;
    }
}

// Global trace system instance - SAFE thread-safe initialization
static TRACE_SYSTEM: Lazy<Mutex<Option<TraceSystem>>> = Lazy::new(|| Mutex::new(None));

/// Initialize the global trace system
pub fn trace_init(capacity: usize) {
    let mut trace_system = TRACE_SYSTEM.lock().unwrap();
    *trace_system = Some(TraceSystem::new(capacity));
}

/// Push a trace record to the global trace system
pub fn trace_push(pc: u64, opcode: u32, gpr: &[u64; 32]) {
    if let Ok(mut trace_system) = TRACE_SYSTEM.lock() {
        if let Some(trace) = trace_system.as_mut() {
            trace.push(pc, opcode, gpr);
        }
    }
}

/// Dump the last N trace records from the global trace system
pub fn trace_dump_last(n: usize) {
    if let Ok(trace_system) = TRACE_SYSTEM.lock() {
        if let Some(trace) = trace_system.as_ref() {
            trace.dump_last(n);
        }
    }
}

/// Get crash packet from the global trace system
pub fn trace_get_crash_packet(pc: u64, lr: u64, ctr: u64, xer: u32, cr: u32, gpr: &[u64; 32]) -> String {
    if let Ok(trace_system) = TRACE_SYSTEM.lock() {
        if let Some(trace) = trace_system.as_ref() {
            trace.get_crash_packet(pc, lr, ctr, xer, cr, gpr)
        } else {
            "Trace system not initialized".to_string()
        }
    } else {
        "Trace system lock error".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_trace_system_creation() {
        let trace = TraceSystem::new(100);
        assert_eq!(trace.capacity, 100);
        assert!(trace.is_enabled());
    }
    
    #[test]
    fn test_trace_record_push() {
        let mut trace = TraceSystem::new(5);
        let gpr = [0u64; 32];
        
        trace.push(0x1000, 0x12345678, &gpr);
        assert_eq!(trace.get_count(), 1);
    }
    
    #[test]
    fn test_trace_buffer_overflow() {
        let mut trace = TraceSystem::new(3);
        let gpr = [0u64; 32];
        
        // Push more than capacity
        for i in 0..5 {
            trace.push(i as u64, i as u32, &gpr);
        }
        
        // Should only keep last 3
        assert_eq!(trace.buffer.len(), 3);
    }
} 