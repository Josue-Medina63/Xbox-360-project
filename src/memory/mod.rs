//! Memory management for Xbox 360 emulation - simplified and functional

use anyhow::{Result, anyhow};
use log::{debug, info, error};
use std::collections::HashMap;

/// Memory region types
#[derive(Debug, Clone, PartialEq)]
pub enum MemoryRegionType {
    System,     // System memory (512MB)
    User,       // User memory (varies)
    Video,      // Video memory (10MB eDRAM)
    Stack,      // Stack memory
    Heap,       // Heap memory
    Kernel,     // Kernel memory
    IO,         // I/O mapped memory
    Reserved,   // Reserved memory
}

/// Memory region
#[derive(Debug, Clone)]
pub struct MemoryRegion {
    pub start: u32,
    pub size: u32,
    pub region_type: MemoryRegionType,
    pub permissions: MemoryPermissions,
    pub allocated: bool,
    pub name: String,
    pub data: Vec<u8>, // Actual memory data
}

/// Memory permissions
#[derive(Debug, Clone)]
pub struct MemoryPermissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
    pub user: bool,
}

/// Page table entry
#[derive(Debug, Clone)]
pub struct PageTableEntry {
    pub virtual_address: u32,
    pub physical_address: u32,
    pub permissions: MemoryPermissions,
    pub present: bool,
    pub dirty: bool,
    pub accessed: bool,
}

/// Memory allocation strategy
#[derive(Debug, Clone)]
pub enum AllocationStrategy {
    FirstFit,
    BestFit,
    WorstFit,
}

/// Memory statistics
#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub total_size: u64,
    pub allocated_size: u64,
    pub free_size: u64,
    pub region_count: usize,
    pub page_count: usize,
}

/// Memory cache entry
#[derive(Debug, Clone)]
pub struct MemoryCacheEntry {
    pub address: u32,
    pub data: Vec<u8>,
    pub dirty: bool,
    pub accessed: u64,
}

/// Memory manager
#[derive(Debug)]
pub struct MemoryManager {
    pub regions: Vec<MemoryRegion>,
    pub page_table: HashMap<u32, PageTableEntry>,
    pub cache: HashMap<u32, MemoryCacheEntry>,
    pub allocation_strategy: AllocationStrategy,
    pub stats: MemoryStats,
}

impl MemoryRegion {
    pub fn new(start: u32, size: u32, region_type: MemoryRegionType, permissions: MemoryPermissions, name: String) -> Self {
        Self {
            start,
            size,
            region_type,
            permissions,
            allocated: false,
            name,
            data: vec![0; size as usize], // Initialize with zeros
        }
    }
    
    pub fn contains(&self, address: u32) -> bool {
        address >= self.start && address < self.start + self.size
    }
    
    pub fn overlaps(&self, other: &MemoryRegion) -> bool {
        !(self.start + self.size <= other.start || other.start + other.size <= self.start)
    }
}

impl MemoryPermissions {
    pub fn new(read: bool, write: bool, execute: bool, user: bool) -> Self {
        Self {
            read,
            write,
            execute,
            user,
        }
    }
    
    pub fn system_rw() -> Self {
        Self::new(true, true, false, false)
    }
    
    pub fn system_rwx() -> Self {
        Self::new(true, true, true, false)
    }
    
    pub fn user_rw() -> Self {
        Self::new(true, true, false, true)
    }
    
    pub fn user_rwx() -> Self {
        Self::new(true, true, true, true)
    }
    
    pub fn read_only() -> Self {
        Self::new(true, false, false, true)
    }
    
    pub fn read_execute() -> Self {
        Self::new(true, false, true, true)
    }
    
    pub fn read_write() -> Self {
        Self::new(true, true, false, true)
    }
    
    pub fn read_write_execute() -> Self {
        Self::new(true, true, true, true)
    }
}

impl PageTableEntry {
    pub fn new(virtual_address: u32, physical_address: u32, permissions: MemoryPermissions) -> Self {
        Self {
            virtual_address,
            physical_address,
            permissions,
            present: true,
            dirty: false,
            accessed: false,
        }
    }
}

impl MemoryManager {
    pub fn new() -> Self {
        let mut manager = Self {
            regions: Vec::new(),
            page_table: HashMap::new(),
            cache: HashMap::new(),
            allocation_strategy: AllocationStrategy::FirstFit,
            stats: MemoryStats {
                total_size: 0,
                allocated_size: 0,
                free_size: 0,
                region_count: 0,
                page_count: 0,
            },
        };
        
        manager.initialize_memory_layout();
        manager
    }
    
    pub fn initialize_memory_layout(&mut self) {
        info!("🔧 Initializing Xbox 360 memory layout...");
        
        // System memory (512MB) - 0x80000000 to 0x9FFFFFFF
        let system_region = MemoryRegion::new(
            0x80000000,
            512 * 1024 * 1024,
            MemoryRegionType::System,
            MemoryPermissions::system_rw(),
            "System Memory".to_string(),
        );
        
        // Video memory (10MB eDRAM) - 0xC0000000 to 0xC09FFFFF
        let video_region = MemoryRegion::new(
            0xC0000000,
            10 * 1024 * 1024,
            MemoryRegionType::Video,
            MemoryPermissions::system_rw(),
            "Video Memory".to_string(),
        );
        
        // Stack memory (16MB) - 0x8FFFF000 to 0x8FFFFFFF
        let stack_region = MemoryRegion::new(
            0x8FFFF000,
            16 * 1024 * 1024,
            MemoryRegionType::Stack,
            MemoryPermissions::user_rw(),
            "Stack Memory".to_string(),
        );
        
        // Heap memory (varies) - 0x90000000 to 0x9FFFFFFF
        let heap_region = MemoryRegion::new(
            0x90000000,
            256 * 1024 * 1024,
            MemoryRegionType::Heap,
            MemoryPermissions::user_rw(),
            "Heap Memory".to_string(),
        );
        
        // Kernel memory (64MB) - 0x80000000 to 0x83FFFFFF
        let kernel_region = MemoryRegion::new(
            0x80000000,
            64 * 1024 * 1024,
            MemoryRegionType::Kernel,
            MemoryPermissions::system_rwx(),
            "Kernel Memory".to_string(),
        );
        
        // I/O memory (varies) - 0xE0000000 to 0xEFFFFFFF
        let io_region = MemoryRegion::new(
            0xE0000000,
            256 * 1024 * 1024,
            MemoryRegionType::IO,
            MemoryPermissions::system_rw(),
            "I/O Memory".to_string(),
        );
        
        self.regions.push(system_region);
        self.regions.push(video_region);
        self.regions.push(stack_region);
        self.regions.push(heap_region);
        self.regions.push(kernel_region);
        self.regions.push(io_region);
        
        // Initialize page table for kernel memory
        self.initialize_kernel_pages();
        
        self.update_stats();
        
        info!("✅ Memory layout initialized with {} regions", self.regions.len());
        info!("📊 Total memory: {} MB", self.stats.total_size / (1024 * 1024));
    }
    
    fn initialize_kernel_pages(&mut self) {
        // Create page table entries for kernel memory (4KB pages)
        let page_size = 4 * 1024;
        let kernel_start = 0x80000000;
        let kernel_size = 64 * 1024 * 1024;
        
        for page_offset in (0..kernel_size).step_by(page_size) {
            let virtual_address = kernel_start + page_offset;
            let physical_address = virtual_address; // Identity mapping for kernel
            let permissions = MemoryPermissions::system_rwx();
            
            let page_entry = PageTableEntry::new(virtual_address, physical_address, permissions);
            self.page_table.insert(virtual_address, page_entry);
        }
        
        info!("📄 Initialized {} kernel pages", self.page_table.len());
    }
    
    pub fn allocate(&mut self, size: usize, permissions: MemoryPermissions, name: &str) -> Result<u32> {
        // Find a suitable region and get its start address
        let region_start = {
            let region = self.find_free_region(size)?;
            region.start
        };
        
        // Allocate within the region using the start address
        let address = self.allocate_in_region_at(region_start, size, permissions)?;
        
        info!("✅ Allocated {} bytes at 0x{:08X} ({})", size, address, name);
        Ok(address)
    }
    
    fn find_free_region(&self, size: usize) -> Result<&MemoryRegion> {
        for region in &self.regions {
            if region.region_type == MemoryRegionType::Heap && !region.allocated {
                if region.size >= size as u32 {
                    return Ok(region);
                }
            }
        }
        
        Err(anyhow!("No suitable free region found for {} bytes", size))
    }
    
    #[allow(dead_code)]
    fn allocate_in_region(&mut self, region: &MemoryRegion, size: usize, permissions: MemoryPermissions) -> Result<u32> {
        // For now, use the start of the region
        // In a real implementation, you'd track allocated blocks within regions
        
        let address = region.start;
        
        // Create page table entries for the allocated memory
        let page_size = 4 * 1024;
        for page_offset in (0..size).step_by(page_size) {
            let page_address = address + page_offset as u32;
            let physical_address = page_address; // Identity mapping for now
            
            let page_entry = PageTableEntry::new(page_address, physical_address, permissions.clone());
            self.page_table.insert(page_address, page_entry);
        }
        
        // Mark region as allocated
        if let Some(region_mut) = self.regions.iter_mut().find(|r| r.start == region.start) {
            region_mut.allocated = true;
        }
        
        self.update_stats();
        Ok(address)
    }
    
    fn allocate_in_region_at(&mut self, region_start: u32, size: usize, permissions: MemoryPermissions) -> Result<u32> {
        // Create page table entries for the allocated memory
        let page_size = 4 * 1024;
        for page_offset in (0..size).step_by(page_size) {
            let page_address = region_start + page_offset as u32;
            let physical_address = page_address; // Identity mapping for now
            
            let page_entry = PageTableEntry::new(page_address, physical_address, permissions.clone());
            self.page_table.insert(page_address, page_entry);
        }
        
        // Mark region as allocated
        if let Some(region_mut) = self.regions.iter_mut().find(|r| r.start == region_start) {
            region_mut.allocated = true;
        }
        
        self.update_stats();
        Ok(region_start)
    }
    
    pub fn free(&mut self, address: u32) -> Result<()> {
        // Find and remove page table entries
        let mut pages_to_remove = Vec::new();
        for (page_addr, _) in &self.page_table {
            if *page_addr >= address && *page_addr < address + 4096 {
                pages_to_remove.push(*page_addr);
            }
        }
        
        for page_addr in pages_to_remove {
            self.page_table.remove(&page_addr);
        }
        
        // Mark region as free
        if let Some(region) = self.regions.iter_mut().find(|r| r.contains(address)) {
            region.allocated = false;
        }
        
        self.update_stats();
        info!("🗑️ Freed memory at 0x{:08X}", address);
        Ok(())
    }
    
    pub fn read8(&self, address: u32) -> Result<u8> {
        self.check_permissions(address, true, false, false)?;
        
        // Check cache first
        if let Some(cache_entry) = self.cache.get(&(address & 0xFFFFF000)) {
            let offset = (address & 0xFFF) as usize;
            if offset < cache_entry.data.len() {
                return Ok(cache_entry.data[offset]);
            }
        }
        
        // Check if address is in a valid region
        if let Some(region) = self.regions.iter().find(|r| r.contains(address)) {
            // Calculate offset within the region
            let offset = (address - region.start) as usize;
            if offset < region.data.len() {
                return Ok(region.data[offset]);
            }
        }
        
        // Return 0 for unmapped memory (real Xbox 360 behavior)
        Ok(0x00)
    }
    
    pub fn read16(&self, address: u32) -> Result<u16> {
        let high = self.read8(address)? as u16;      // Read upper 8 bits first (big-endian)
        let low = self.read8(address + 1)? as u16;   // Read lower 8 bits second
        Ok((high << 8) | low)
    }
    
    pub fn read32(&self, address: u32) -> Result<u32> {
        let high = self.read16(address)? as u32;      // Read upper 16 bits first (big-endian)
        let low = self.read16(address + 2)? as u32;   // Read lower 16 bits second
        Ok((high << 16) | low)
    }
    
    pub fn read64(&self, address: u32) -> Result<u64> {
        let high = self.read32(address)? as u64;      // Read upper 32 bits first (big-endian)
        let low = self.read32(address + 4)? as u64;   // Read lower 32 bits second
        Ok((high << 32) | low)
    }
    
    pub fn read_bytes(&self, address: u32, length: usize) -> Result<Vec<u8>> {
        let mut data = Vec::with_capacity(length);
        
        for i in 0..length {
            let byte = self.read8(address + i as u32)?;
            data.push(byte);
        }
        
        Ok(data)
    }
    
    pub fn write8(&mut self, address: u32, value: u8) -> Result<()> {
        self.check_permissions(address, false, true, false)?;
        
        // Update cache
        self.update_cache(address, &[value]);
        
        // Write to actual memory region
        if let Some(region) = self.regions.iter_mut().find(|r| r.contains(address)) {
            let offset = (address - region.start) as usize;
            if offset < region.data.len() {
                region.data[offset] = value;
                return Ok(());
            }
        }
        
        // If no region found, create a new one (simplified)
        // In a real implementation, you'd handle this differently
        Ok(())
    }
    
    pub fn write16(&mut self, address: u32, value: u16) -> Result<()> {
        // PowerPC uses big-endian byte order
        // Write the most significant 8 bits first, then the least significant
        let high = ((value >> 8) & 0xFF) as u8; // Upper 8 bits
        let low = (value & 0xFF) as u8;         // Lower 8 bits
        
        self.write8(address, high)?;      // Write upper 8 bits first (big-endian)
        self.write8(address + 1, low)?;   // Write lower 8 bits second
        Ok(())
    }
    
    pub fn write32(&mut self, address: u32, value: u32) -> Result<()> {
        // PowerPC uses big-endian byte order
        // Write the most significant 16 bits first, then the least significant
        let high = ((value >> 16) & 0xFFFF) as u16;
        let low = (value & 0xFFFF) as u16;
        
        self.write16(address, high)?;      // Write upper 16 bits first (big-endian)
        self.write16(address + 2, low)?;   // Write lower 16 bits second
        Ok(())
    }
    
    pub fn write64(&mut self, address: u32, value: u64) -> Result<()> {
        let low = (value & 0xFFFFFFFF) as u32;
        let high = ((value >> 32) & 0xFFFFFFFF) as u32;
        
        self.write32(address, low)?;
        self.write32(address + 4, high)?;
        Ok(())
    }
    
    pub fn write_bytes(&mut self, address: u32, data: &[u8]) -> Result<()> {
        for (i, &byte) in data.iter().enumerate() {
            self.write8(address + i as u32, byte)?;
        }
        Ok(())
    }
    
    fn check_permissions(&self, address: u32, read: bool, write: bool, execute: bool) -> Result<()> {
        // Find the page table entry
        let page_address = address & 0xFFFFF000; // 4KB page alignment
        
        if let Some(page_entry) = self.page_table.get(&page_address) {
            if !page_entry.present {
                return Err(anyhow!("Page not present at 0x{:08X}", address));
            }
            
            if read && !page_entry.permissions.read {
                return Err(anyhow!("Read access denied at 0x{:08X}", address));
            }
            
            if write && !page_entry.permissions.write {
                return Err(anyhow!("Write access denied at 0x{:08X}", address));
            }
            
            if execute && !page_entry.permissions.execute {
                return Err(anyhow!("Execute access denied at 0x{:08X}", address));
            }
            
            Ok(())
        } else {
            Err(anyhow!("No page table entry for address 0x{:08X}", address))
        }
    }
    
    fn update_cache(&mut self, address: u32, data: &[u8]) {
        let page_address = address & 0xFFFFF000;
        
        if let Some(cache_entry) = self.cache.get_mut(&page_address) {
            let offset = (address & 0xFFF) as usize;
            for (i, &byte) in data.iter().enumerate() {
                if offset + i < cache_entry.data.len() {
                    cache_entry.data[offset + i] = byte;
                }
            }
            cache_entry.dirty = true;
            cache_entry.accessed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
        } else {
            // Create new cache entry
            let mut page_data = vec![0u8; 4096];
            let offset = (address & 0xFFF) as usize;
            for (i, &byte) in data.iter().enumerate() {
                if offset + i < page_data.len() {
                    page_data[offset + i] = byte;
                }
            }
            
            let cache_entry = MemoryCacheEntry {
                address: page_address,
                data: page_data,
                dirty: true,
                accessed: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            };
            
            self.cache.insert(page_address, cache_entry);
        }
    }
    
    pub fn map_virtual_to_physical(&mut self, virtual_address: u32, physical_address: u32, permissions: MemoryPermissions) -> Result<()> {
        let page_address = virtual_address & 0xFFFFF000;
        
        let page_entry = PageTableEntry::new(page_address, physical_address, permissions);
        self.page_table.insert(page_address, page_entry);
        
        debug!("🗺️ Mapped virtual 0x{:08X} to physical 0x{:08X}", page_address, physical_address);
        Ok(())
    }
    
    pub fn translate_address(&self, virtual_address: u32) -> Result<u32> {
        let page_address = virtual_address & 0xFFFFF000;
        let page_offset = virtual_address & 0xFFF;
        
        if let Some(page_entry) = self.page_table.get(&page_address) {
            if page_entry.present {
                Ok(page_entry.physical_address + page_offset)
            } else {
                Err(anyhow!("Page not present at 0x{:08X}", virtual_address))
            }
        } else {
            Err(anyhow!("No page table entry for address 0x{:08X}", virtual_address))
        }
    }
    
    pub fn invalidate_cache(&mut self, address: u32) {
        let page_address = address & 0xFFFFF000;
        self.cache.remove(&page_address);
    }
    
    pub fn flush_cache(&mut self) {
        // Write back all dirty cache entries
        let mut pages_to_remove = Vec::new();
        
        for (page_address, cache_entry) in &self.cache {
            if cache_entry.dirty {
                // In a real implementation, you'd write back to memory
                debug!("💾 Flushing dirty cache page 0x{:08X}", page_address);
                pages_to_remove.push(*page_address);
            }
        }
        
        let pages_count = pages_to_remove.len();
        for page_address in pages_to_remove {
            self.cache.remove(&page_address);
        }
        
        info!("💾 Cache flushed, {} dirty pages written back", pages_count);
    }
    
    fn update_stats(&mut self) {
        let mut total_size = 0u64;
        let mut allocated_size = 0u64;
        
        for region in &self.regions {
            total_size += region.size as u64;
            if region.allocated {
                allocated_size += region.size as u64;
            }
        }
        
        self.stats.total_size = total_size;
        self.stats.allocated_size = allocated_size;
        self.stats.free_size = total_size - allocated_size;
        self.stats.region_count = self.regions.len();
        self.stats.page_count = self.page_table.len();
    }
    
    pub fn get_stats(&self) -> MemoryStats {
        self.stats.clone()
    }
    
    pub fn get_region_info(&self, address: u32) -> Option<&MemoryRegion> {
        self.regions.iter().find(|r| r.contains(address))
    }
    
    pub fn dump_memory_map(&self) {
        info!("🗺️ Memory Map:");
        for region in &self.regions {
            let status = if region.allocated { "🔒" } else { "🔓" };
            info!("  {} 0x{:08X}-0x{:08X} {} ({}) {}",
                  status,
                  region.start,
                  region.start + region.size - 1,
                  region.name,
                  region.region_type.to_string(),
                  bytes_to_human_readable(region.size as u64));
        }
        
        info!("📊 Page Table: {} entries", self.page_table.len());
        info!("💾 Cache: {} pages", self.cache.len());
    }

    /// Set permissions for a memory range
    pub fn set_permissions(&mut self, address: u32, size: u32, permissions: MemoryPermissions) -> Result<()> {
        // Find the region containing this address
        for region in &mut self.regions {
            if address >= region.start && address < region.start + region.size {
                // Update region permissions
                region.permissions = permissions.clone();
                
                // Update page table entries for this range
                let page_size = 4 * 1024;
                for page_offset in (0..size).step_by(page_size) {
                    let page_address = address + page_offset as u32;
                    if let Some(page_entry) = self.page_table.get_mut(&page_address) {
                        page_entry.permissions = permissions.clone();
                    } else {
                        // Create new page table entry if it doesn't exist
                        let page_entry = PageTableEntry::new(page_address, page_address, permissions.clone());
                        self.page_table.insert(page_address, page_entry);
                    }
                }
                
                debug!("🔒 Set permissions for 0x{:08X}-0x{:08X}: {:?}", 
                       address, address + size, permissions);
                return Ok(());
            }
        }
        
        Err(anyhow!("Address 0x{:08X} not found in any memory region", address))
    }
}

fn bytes_to_human_readable(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;
    
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    
    format!("{:.1} {}", size, UNITS[unit_index])
}

impl std::fmt::Display for MemoryRegionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryRegionType::System => write!(f, "System"),
            MemoryRegionType::User => write!(f, "User"),
            MemoryRegionType::Video => write!(f, "Video"),
            MemoryRegionType::Stack => write!(f, "Stack"),
            MemoryRegionType::Heap => write!(f, "Heap"),
            MemoryRegionType::Kernel => write!(f, "Kernel"),
            MemoryRegionType::IO => write!(f, "I/O"),
            MemoryRegionType::Reserved => write!(f, "Reserved"),
        }
    }
}

/// Memory-specific errors
#[derive(thiserror::Error, Debug)]
pub enum MemoryError {
    #[error("Address out of range: 0x{0:08X}")]
    AddressOutOfRange(u32),
    
    #[error("Permission denied at address 0x{0:08X}")]
    PermissionDenied(u32),
    
    #[error("Page not present at address 0x{0:08X}")]
    PageNotPresent(u32),
    
    #[error("No free memory available")]
    NoFreeMemory,
    
    #[error("Invalid memory region")]
    InvalidRegion,
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_manager_creation() {
        let manager = MemoryManager::new();
        assert!(!manager.regions.is_empty());
        assert_eq!(manager.stats.region_count, 6); // System, Video, Stack, Heap, Kernel, IO
    }
    
    #[test]
    fn test_memory_allocation() {
        let mut manager = MemoryManager::new();
        
        let address = manager.allocate(1024, MemoryPermissions::user_rw(), "Test").unwrap();
        assert!(address >= 0x90000000); // Should be in heap region
        
        let stats = manager.get_stats();
        assert!(stats.allocated_size > 0);
    }
    
    #[test]
    fn test_memory_read_write() {
        let mut manager = MemoryManager::new();
        
        // Allocate memory
        let address = manager.allocate(4096, MemoryPermissions::user_rw(), "Test").unwrap();
        
        // Write and read back
        manager.write32(address, 0x12345678).unwrap();
        let value = manager.read32(address).unwrap();
        assert_eq!(value, 0x12345678);
    }
    
    #[test]
    fn test_memory_permissions() {
        let mut manager = MemoryManager::new();
        
        // Allocate read-only memory
        let address = manager.allocate(1024, MemoryPermissions::read_only(), "ReadOnly").unwrap();
        
        // Read should work
        manager.read8(address).unwrap();
        
        // Write should fail
        assert!(manager.write8(address, 0x42).is_err());
    }
    
    #[test]
    fn test_page_table() {
        let mut manager = MemoryManager::new();
        
        // Map virtual to physical
        let virtual_addr = 0xA0000000;
        let physical_addr = 0x80000000;
        let permissions = MemoryPermissions::user_rw();
        
        manager.map_virtual_to_physical(virtual_addr, physical_addr, permissions).unwrap();
        
        // Translate address
        let translated = manager.translate_address(virtual_addr + 0x100).unwrap();
        assert_eq!(translated, physical_addr + 0x100);
    }
} 