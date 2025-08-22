//! Ring buffer implementation for PM4 command processing
//! 
//! This module implements the ring buffer system used by the Xenos GPU
//! to receive and process PM4 command packets from the CPU.

use anyhow::Result;
use log::{trace, warn};
use crate::gpu::xenos::pm4::{Pm4Decoder, Pm4Packet};

/// Ring buffer for PM4 command processing
#[derive(Debug)]
pub struct RingBuffer {
    /// Command buffer data
    buffer: Vec<u8>,
    /// Read position
    read_pos: usize,
    /// Write position
    write_pos: usize,
    /// Buffer size in bytes
    size: usize,
    /// Number of bytes available to read
    available: usize,
}

impl RingBuffer {
    /// Create a new ring buffer with specified size
    pub fn new() -> Self {
        const DEFAULT_SIZE: usize = 1024 * 1024; // 1MB default
        
        Self {
            buffer: vec![0; DEFAULT_SIZE],
            read_pos: 0,
            write_pos: 0,
            size: DEFAULT_SIZE,
            available: 0,
        }
    }
    
    /// Create a ring buffer with custom size
    pub fn with_size(size: usize) -> Self {
        Self {
            buffer: vec![0; size],
            read_pos: 0,
            write_pos: 0,
            size,
            available: 0,
        }
    }
    
    /// Write data to the ring buffer
    pub fn write(&mut self, data: &[u8]) -> Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        
        let mut written = 0;
        let mut data_pos = 0;
        
        while written < data.len() {
            // Check if we have space
            let free_space = self.size - self.available;
            if free_space == 0 {
                warn!("⚠️ Ring buffer full, cannot write more data");
                break;
            }
            
            // Calculate how much we can write in this iteration
            let write_size = if self.write_pos >= self.read_pos {
                // Write position is ahead of read position
                let to_end = self.size - self.write_pos;
                let available = if self.read_pos > 0 {
                    to_end + self.read_pos - 1
                } else {
                    to_end - 1
                };
                available.min(data.len() - written)
            } else {
                // Write position is behind read position
                (self.read_pos - self.write_pos - 1).min(data.len() - written)
            };
            
            if write_size == 0 {
                break;
            }
            
            // Copy data to buffer
            let end_pos = (self.write_pos + write_size) % self.size;
            if end_pos > self.write_pos {
                // Single copy
                self.buffer[self.write_pos..end_pos].copy_from_slice(
                    &data[data_pos..data_pos + write_size]
                );
            } else {
                // Wrapped copy
                let first_part = self.size - self.write_pos;
                self.buffer[self.write_pos..].copy_from_slice(
                    &data[data_pos..data_pos + first_part]
                );
                self.buffer[..write_size - first_part].copy_from_slice(
                    &data[data_pos + first_part..data_pos + write_size]
                );
            }
            
            // Update positions
            self.write_pos = (self.write_pos + write_size) % self.size;
            self.available += write_size;
            written += write_size;
            data_pos += write_size;
        }
        
        trace!("📝 Ring buffer write: {} bytes, available: {}", written, self.available);
        Ok(written)
    }
    
    /// Read a PM4 packet from the ring buffer
    pub fn read_packet(&mut self) -> Result<Option<Pm4Packet>> {
        if self.available < 4 {
            return Ok(None); // Not enough data for header
        }
        
        // Peek at the header to determine packet size
        let header_data = self.peek_bytes(4)?;
        if header_data.len() < 4 {
            return Ok(None);
        }
        
        // Parse header to get packet size
        let header_value = u32::from_be_bytes([
            header_data[0], header_data[1], header_data[2], header_data[3]
        ]);
        
        // Extract packet size from header
        let packet_size = ((header_value >> 16) & 0x3FFF) as usize;
        let total_size = (packet_size + 1) * 4; // +1 for header, *4 for DWORDs
        
        if self.available < total_size {
            return Ok(None); // Not enough data for complete packet
        }
        
        // Read the complete packet
        let packet_data = self.read_bytes(total_size)?;
        
        // Create decoder and decode packet
        let mut decoder = Pm4Decoder::new(packet_data);
        let packet = decoder.decode_next()?;
        
        trace!("📖 Ring buffer read packet: size={}, available={}", total_size, self.available);
        
        Ok(packet)
    }
    
    /// Peek at bytes without advancing read position
    fn peek_bytes(&self, count: usize) -> Result<Vec<u8>> {
        if count > self.available {
            return Ok(Vec::new());
        }
        
        let mut result = Vec::with_capacity(count);
        let mut remaining = count;
        let mut pos = self.read_pos;
        
        while remaining > 0 {
            let to_end = self.size - pos;
            let copy_size = to_end.min(remaining);
            
            result.extend_from_slice(&self.buffer[pos..pos + copy_size]);
            
            remaining -= copy_size;
            pos = (pos + copy_size) % self.size;
        }
        
        Ok(result)
    }
    
    /// Read bytes and advance read position
    fn read_bytes(&mut self, count: usize) -> Result<Vec<u8>> {
        if count > self.available {
            return Err(anyhow::anyhow!("Not enough data available: requested {}, available {}", 
                                      count, self.available));
        }
        
        let mut result = Vec::with_capacity(count);
        let mut remaining = count;
        
        while remaining > 0 {
            let to_end = self.size - self.read_pos;
            let copy_size = to_end.min(remaining);
            
            result.extend_from_slice(&self.buffer[self.read_pos..self.read_pos + copy_size]);
            
            remaining -= copy_size;
            self.read_pos = (self.read_pos + copy_size) % self.size;
        }
        
        self.available -= count;
        
        Ok(result)
    }
    
    /// Get the current size of the ring buffer
    pub fn get_size(&self) -> usize {
        self.size
    }
    
    /// Get the number of bytes available to read
    pub fn get_available(&self) -> usize {
        self.available
    }
    
    /// Get the number of bytes free for writing
    pub fn get_free(&self) -> usize {
        self.size - self.available
    }
    
    /// Check if the ring buffer is empty
    pub fn is_empty(&self) -> bool {
        self.available == 0
    }
    
    /// Check if the ring buffer is full
    pub fn is_full(&self) -> bool {
        self.available == self.size
    }
    
    /// Clear the ring buffer
    pub fn clear(&mut self) {
        self.read_pos = 0;
        self.write_pos = 0;
        self.available = 0;
        trace!("🧹 Ring buffer cleared");
    }
    
    /// Reset the ring buffer to initial state
    pub fn reset(&mut self) {
        self.clear();
        self.buffer.fill(0);
    }
}

/// Ring buffer statistics
#[derive(Debug, Clone)]
pub struct RingBufferStats {
    /// Total bytes written
    pub total_written: u64,
    /// Total bytes read
    pub total_read: u64,
    /// Current available bytes
    pub available: usize,
    /// Current free bytes
    pub free: usize,
    /// Buffer size
    pub size: usize,
}

impl RingBuffer {
    /// Get ring buffer statistics
    pub fn get_stats(&self) -> RingBufferStats {
        RingBufferStats {
            total_written: 0, // TODO: Track these
            total_read: 0,     // TODO: Track these
            available: self.available,
            free: self.get_free(),
            size: self.size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ring_buffer_creation() {
        let rb = RingBuffer::new();
        assert_eq!(rb.get_size(), 1024 * 1024);
        assert_eq!(rb.get_available(), 0);
        assert!(rb.is_empty());
        assert!(!rb.is_full());
    }
    
    #[test]
    fn test_ring_buffer_write_read() {
        let mut rb = RingBuffer::with_size(1024);
        
        // Write some data
        let data = b"Hello, World!";
        let written = rb.write(data).unwrap();
        assert_eq!(written, data.len());
        assert_eq!(rb.get_available(), data.len());
        
        // Read the data back
        let read_data = rb.read_bytes(data.len()).unwrap();
        assert_eq!(read_data, data);
        assert_eq!(rb.get_available(), 0);
        assert!(rb.is_empty());
    }
    
    #[test]
    fn test_ring_buffer_wrapping() {
        let mut rb = RingBuffer::with_size(16);
        
        // Write data that will wrap around
        let data1 = b"Hello";
        let data2 = b"World";
        
        rb.write(data1).unwrap();
        rb.write(data2).unwrap();
        
        assert_eq!(rb.get_available(), data1.len() + data2.len());
        
        // Read first part
        let read1 = rb.read_bytes(data1.len()).unwrap();
        assert_eq!(read1, data1);
        
        // Read second part
        let read2 = rb.read_bytes(data2.len()).unwrap();
        assert_eq!(read2, data2);
        
        assert!(rb.is_empty());
    }
    
    #[test]
    fn test_ring_buffer_full() {
        let mut rb = RingBuffer::with_size(8);
        
        // Fill the buffer (leaving 1 byte free for empty/full distinction)
        let data = b"12345678";
        let written = rb.write(data).unwrap();
        assert_eq!(written, 7); // Only 7 bytes can be written to 8-byte buffer
        assert!(rb.get_free() == 1); // 1 byte free
        
        // Try to write more (should fail gracefully)
        let more_data = b"extra";
        let written = rb.write(more_data).unwrap();
        assert_eq!(written, 0); // No space available
    }
    
    #[test]
    fn test_ring_buffer_clear() {
        let mut rb = RingBuffer::with_size(1024);
        
        // Write some data
        rb.write(b"test data").unwrap();
        assert!(!rb.is_empty());
        
        // Clear the buffer
        rb.clear();
        assert!(rb.is_empty());
        assert_eq!(rb.get_available(), 0);
    }
} 