//! XEX file format parser - simplified and functional

use anyhow::{Result, anyhow};
use log::{info, error, debug};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use byteorder::{LittleEndian, BigEndian, ReadBytesExt};

/// XEX magic numbers
pub const XEX2_MAGIC: u32 = 0x58455832; // "XEX2"
pub const XEX1_MAGIC: u32 = 0x58455831; // "XEX1"

/// XEX header structure
#[derive(Debug, Clone)]
pub struct XexHeader {
    pub magic: u32,
    pub module_flags: u32,
    pub pe_data_address: u32,
    pub pe_data_size: u32,
    pub security_info_address: u32,
    pub security_info_size: u32,
    pub optional_header_count: u32,
    pub optional_header_size: u32,
    pub certificate_address: u32,
    pub certificate_size: u32,
    pub original_base_address: u32,
    pub original_size: u32,
    pub original_pe_data_address: u32,
    pub original_pe_data_size: u32,
    pub full_image_size: u32,
    pub import_table_count: u32,
    pub import_table_address: u32,
    pub import_table_size: u32,
    pub entry_point: u32,
    pub default_stack_size: u32,
    pub default_heap_size: u32,
    pub title_id: u64,
    pub media_id: u64,
    pub version: u32,
    pub base_version: u32,
    pub title_version: u32,
    pub disc_number: u8,
    pub disc_count: u8,
    pub save_game_id: u32,
    pub media_flags: u32,
    pub region: u32,
    pub access_control: u32,
    pub title_workspace_size: u32,
    pub game_ratings: u32,
    pub lan_key: u32,
    pub signature_key: u32,
    pub alternate_signature_keys: [u32; 16],
    pub export_table_address: u32,
    pub export_table_size: u32,
    pub executable_image_address: u32,
    pub executable_image_size: u32,
    pub image_flags: u32,
    pub loader_flags: u32,
    pub default_fp_state: u32,
    pub entry_point_thumb: u32,
    pub thumb_stack_size: u32,
    pub thumb_heap_size: u32,
    pub thumb_workspace_size: u32,
    pub pe_compat_address: u32,
    pub pe_compat_size: u32,
    pub pe_compat_entry_point: u32,
    pub pe_compat_stack_size: u32,
    pub pe_compat_heap_size: u32,
    pub pe_compat_base_address: u32,
    pub pe_compat_import_table_address: u32,
    pub pe_compat_import_table_size: u32,
    pub pe_compat_export_table_address: u32,
    pub pe_compat_export_table_size: u32,
}

/// XEX optional header
#[derive(Debug, Clone)]
pub struct XexOptionalHeader {
    pub header_type: u32,
    pub header_size: u32,
    pub data: Vec<u8>,
}

/// XEX section
#[derive(Debug, Clone)]
pub struct XexSection {
    pub virtual_address: u32,
    pub size: u32,
    pub data: Vec<u8>,
    pub permissions: SectionPermissions,
    pub file_offset: u32, // Offset in the XEX file
    pub name: String, // Section name
}

/// Section permissions
#[derive(Debug, Clone)]
pub struct SectionPermissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
    pub cacheable: bool,
}

/// XEX import table entry
#[derive(Debug, Clone)]
pub struct XexImportEntry {
    pub module_name: String,
    pub function_name: String,
    pub ordinal: u32,
    pub address: u32,
}

/// XEX export table entry
#[derive(Debug, Clone)]
pub struct XexExportEntry {
    pub function_name: String,
    pub ordinal: u32,
    pub address: u32,
}

/// XEX file representation
pub struct XexFile {
    pub header: XexHeader,
    pub optional_headers: Vec<XexOptionalHeader>,
    pub sections: Vec<XexSection>,
    pub import_table: Vec<XexImportEntry>,
    pub export_table: Vec<XexExportEntry>,
    pub raw_data: Vec<u8>,
    pub base_address: u32,
    pub entry_point: u32,
    pub stack_size: u32,
    pub heap_size: u32,
}

/// XEX-specific errors
#[derive(thiserror::Error, Debug)]
pub enum XexError {
    #[error("Invalid XEX magic: 0x{0:08X}")]
    InvalidMagic(u32),
    
    #[error("Unsupported XEX version: {0}")]
    UnsupportedVersion(u32),
    
    #[error("Invalid file size: expected {expected}, got {actual}")]
    InvalidFileSize { expected: u64, actual: u64 },
    
    #[error("Invalid header size: {0}")]
    InvalidHeaderSize(u32),
    
    #[error("Invalid section data: {0}")]
    InvalidSectionData(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error: {0}")]
    Parse(String),
}

impl XexFile {
    /// Load XEX file from path
    pub fn load(path: &str) -> Result<Self> {
        info!("📁 Opening XEX file: {}", path);
        let mut file = File::open(path)?;
        info!("📁 File opened successfully, reading data...");
        
        let mut data = Vec::new();
        let bytes_read = file.read_to_end(&mut data)?;
        info!("📁 Read {} bytes from file", bytes_read);
        
        info!("📁 Loading XEX file: {} ({} bytes)", path, data.len());
        
        let xex = Self::parse(&data)?;
        info!("✅ XEX file loaded successfully");
        
        Ok(xex)
    }
    

    
    /// Parse XEX data
    pub fn parse(data: &[u8]) -> Result<Self> {
        info!("📁 Parsing XEX data: {} bytes", data.len());
        
        if data.len() < 0x100 {
            return Err(anyhow!("File too small to be a valid XEX (need at least 256 bytes, got {})", data.len()));
        }
        
        info!("📁 File size check passed, creating cursor...");
        let mut reader = std::io::Cursor::new(data);
        info!("📁 Cursor created successfully");
        
        // Parse header
        info!("📋 Parsing XEX header...");
        let header = Self::parse_header(&mut reader)?;
        
        // Validate magic
        if header.magic != XEX2_MAGIC && header.magic != XEX1_MAGIC {
            return Err(XexError::InvalidMagic(header.magic).into());
        }
        
        info!("✅ XEX magic validated: 0x{:08X}", header.magic);
        info!("📍 Entry point: 0x{:08X}", header.entry_point);
        info!("🏗️  Base address: 0x{:08X}", header.original_base_address);
        
        // Parse optional headers
        info!("📋 Parsing optional headers...");
        let optional_headers = Self::parse_optional_headers(&mut reader, &header)?;
        
        // Parse sections
        info!("📋 Parsing sections...");
        let sections = Self::parse_sections(&mut reader, &header)?;
        
        // Parse import table
        info!("📋 Parsing import table...");
        let import_table = Self::parse_import_table(&mut reader, &header)?;
        
        // Parse export table
        info!("📋 Parsing export table...");
        let export_table = Self::parse_export_table(&mut reader, &header)?;
        
        // Calculate base address and entry point
        let base_address = header.original_base_address;
        let entry_point = if header.entry_point != 0 {
            header.entry_point
        } else {
            base_address + 0x1000 // Default entry point
        };
        
        info!("✅ XEX parsing completed successfully");
        
        Ok(XexFile {
            header: header.clone(),
            optional_headers,
            sections,
            import_table,
            export_table,
            raw_data: data.to_vec(),
            base_address,
            entry_point,
            stack_size: header.default_stack_size,
            heap_size: header.default_heap_size,
        })
    }
    
    fn parse_header(reader: &mut std::io::Cursor<&[u8]>) -> Result<XexHeader> {
        reader.seek(SeekFrom::Start(0))?;
        
        // Read magic first and validate
        let magic = reader.read_u32::<BigEndian>()?;
        debug!("📋 XEX magic: 0x{:08X}", magic);
        
        info!("📋 Reading module_flags...");
        let module_flags = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_data_address...");
        let pe_data_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_data_size...");
        let pe_data_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading security_info_address...");
        let security_info_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading security_info_size...");
        let security_info_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading optional_header_count...");
        let optional_header_count = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading optional_header_size...");
        let optional_header_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading certificate_address...");
        let certificate_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading certificate_size...");
        let certificate_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading original_base_address...");
        let original_base_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading original_size...");
        let original_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading original_pe_data_address...");
        let original_pe_data_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading original_pe_data_size...");
        let original_pe_data_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading full_image_size...");
        let full_image_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading import_table_count...");
        let import_table_count = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading import_table_address...");
        let import_table_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading import_table_size...");
        let import_table_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading entry_point...");
        let entry_point = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading default_stack_size...");
        let default_stack_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading default_heap_size...");
        let default_heap_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading title_id...");
        let title_id = reader.read_u64::<LittleEndian>()?;
        info!("📋 Reading media_id...");
        let media_id = reader.read_u64::<LittleEndian>()?;
        info!("📋 Reading version...");
        let version = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading base_version...");
        let base_version = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading title_version...");
        let title_version = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading disc_number...");
        let disc_number = reader.read_u8()?;
        info!("📋 Reading disc_count...");
        let disc_count = reader.read_u8()?;
        info!("📋 Reading save_game_id...");
        let save_game_id = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading media_flags...");
        let media_flags = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading region...");
        let region = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading access_control...");
        let access_control = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading title_workspace_size...");
        let title_workspace_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading game_ratings...");
        let game_ratings = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading lan_key...");
        let lan_key = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading signature_key...");
        let signature_key = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading alternate_signature_keys...");
        let alternate_signature_keys = {
            let mut keys = [0u32; 16];
            for (i, key) in keys.iter_mut().enumerate() {
                info!("📋 Reading alternate_signature_key[{}]...", i);
                *key = reader.read_u32::<LittleEndian>()?;
            }
            keys
        };
        info!("📋 Reading export_table_address...");
        let export_table_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading export_table_size...");
        let export_table_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading executable_image_address...");
        let executable_image_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading executable_image_size...");
        let executable_image_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading image_flags...");
        let image_flags = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading loader_flags...");
        let loader_flags = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading default_fp_state...");
        let default_fp_state = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading entry_point_thumb...");
        let entry_point_thumb = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading thumb_stack_size...");
        let thumb_stack_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading thumb_heap_size...");
        let thumb_heap_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading thumb_workspace_size...");
        let thumb_workspace_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_address...");
        let pe_compat_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_size...");
        let pe_compat_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_entry_point...");
        let pe_compat_entry_point = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_stack_size...");
        let pe_compat_stack_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_heap_size...");
        let pe_compat_heap_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_base_address...");
        let pe_compat_base_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_import_table_address...");
        let pe_compat_import_table_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_import_table_size...");
        let pe_compat_import_table_size = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_export_table_address...");
        let pe_compat_export_table_address = reader.read_u32::<LittleEndian>()?;
        info!("📋 Reading pe_compat_export_table_size...");
        let pe_compat_export_table_size = reader.read_u32::<LittleEndian>()?;
        
        let header = XexHeader {
            magic,
            module_flags,
            pe_data_address,
            pe_data_size,
            security_info_address,
            security_info_size,
            optional_header_count,
            optional_header_size,
            certificate_address,
            certificate_size,
            original_base_address,
            original_size,
            original_pe_data_address,
            original_pe_data_size,
            full_image_size,
            import_table_count,
            import_table_address,
            import_table_size,
            entry_point,
            default_stack_size,
            default_heap_size,
            title_id,
            media_id,
            version,
            base_version,
            title_version,
            disc_number,
            disc_count,
            save_game_id,
            media_flags,
            region,
            access_control,
            title_workspace_size,
            game_ratings,
            lan_key,
            signature_key,
            alternate_signature_keys,
            export_table_address,
            export_table_size,
            executable_image_address,
            executable_image_size,
            image_flags,
            loader_flags,
            default_fp_state,
            entry_point_thumb,
            thumb_stack_size,
            thumb_heap_size,
            thumb_workspace_size,
            pe_compat_address,
            pe_compat_size,
            pe_compat_entry_point,
            pe_compat_stack_size,
            pe_compat_heap_size,
            pe_compat_base_address,
            pe_compat_import_table_address,
            pe_compat_import_table_size,
            pe_compat_export_table_address,
            pe_compat_export_table_size,
        };
        
        debug!("📋 Parsed XEX header: magic=0x{:08X}, entry_point=0x{:08X}", header.magic, header.entry_point);
        Ok(header)
    }
    
    fn parse_optional_headers(reader: &mut std::io::Cursor<&[u8]>, header: &XexHeader) -> Result<Vec<XexOptionalHeader>> {
        let mut optional_headers = Vec::new();
        
        info!("📋 Optional headers: count={}, size={}", header.optional_header_count, header.optional_header_size);
        
        if header.optional_header_count > 0 && header.optional_header_size > 0 {
            // Check if we have enough data for optional headers
            let current_pos = reader.position();
            let data_len = reader.get_ref().len() as u64;
            
            if current_pos >= data_len {
                info!("⚠️  Already at end of file, no optional headers to parse");
                return Ok(optional_headers);
            }
            
            let remaining_bytes = data_len - current_pos;
            info!("📋 Remaining bytes: {}, seeking to 0x100", remaining_bytes);
            
            reader.seek(SeekFrom::Start(0x100))?;
            
            for i in 0..header.optional_header_count {
                let current_pos = reader.position();
                let data_len = reader.get_ref().len() as u64;
                
                if current_pos >= data_len {
                    info!("⚠️  Reached end of file after {} optional headers", i);
                    break;
                }
                
                let remaining_bytes = data_len - current_pos;
                info!("📋 Optional header {}: remaining bytes={}", i, remaining_bytes);
                
                if remaining_bytes < 8 {
                    info!("⚠️  Not enough bytes for optional header {} (need 8, have {})", i, remaining_bytes);
                    break;
                }
                
                let header_type = reader.read_u32::<LittleEndian>()?;
                let header_size = reader.read_u32::<LittleEndian>()?;
                
                info!("📋 Optional header {}: type=0x{:08X}, size={}", i, header_type, header_size);
                
                // Sanity check on header size
                if header_size > 1024 * 1024 { // 1MB limit
                    info!("⚠️  Optional header {} size too large ({}), skipping", i, header_size);
                    continue;
                }
                
                if header_size as u64 > remaining_bytes - 8 {
                    info!("⚠️  Optional header {} size ({}) exceeds remaining bytes ({}), truncating", 
                          i, header_size, remaining_bytes - 8);
                    // Read what we can
                    let actual_size = (remaining_bytes - 8) as usize;
                    let mut data = vec![0u8; actual_size];
                    reader.read_exact(&mut data)?;
                    
                    let optional_header = XexOptionalHeader {
                        header_type,
                        header_size: actual_size as u32,
                        data,
                    };
                    
                    optional_headers.push(optional_header);
                    break;
                } else {
                    let mut data = vec![0u8; header_size as usize];
                    reader.read_exact(&mut data)?;
                    
                    let optional_header = XexOptionalHeader {
                        header_type,
                        header_size,
                        data,
                    };
                    
                    optional_headers.push(optional_header);
                    info!("📋 Optional header {} parsed successfully", i);
                }
            }
        }
        
        info!("📋 Parsed {} optional headers", optional_headers.len());
        Ok(optional_headers)
    }
    
    fn parse_sections(reader: &mut std::io::Cursor<&[u8]>, header: &XexHeader) -> Result<Vec<XexSection>> {
        let mut sections = Vec::new();
        
        // For now, create a basic section from the PE data
        if header.pe_data_address > 0 && header.pe_data_size > 0 {
            info!("📋 Creating section from PE data: address=0x{:08X}, size={}", header.pe_data_address, header.pe_data_size);
            
            reader.seek(SeekFrom::Start(header.pe_data_address as u64))?;
            
            let mut section_data = vec![0u8; header.pe_data_size as usize];
            reader.read_exact(&mut section_data)?;
            
            let section = XexSection {
                virtual_address: header.original_base_address,
                size: header.pe_data_size,
                data: section_data,
                permissions: SectionPermissions {
                    read: true,
                    write: false,
                    execute: true,
                    cacheable: true,
                },
                file_offset: 0x100, // Assume header size
                name: "main".to_string(),
            };
            
            sections.push(section.clone());
            info!("📋 Created section: VA=0x{:08X}, size={}", section.virtual_address, section.size);
        } else {
            info!("⚠️  No PE data found in XEX header");
        }
        
        Ok(sections)
    }
    
    fn parse_import_table(reader: &mut std::io::Cursor<&[u8]>, header: &XexHeader) -> Result<Vec<XexImportEntry>> {
        let import_table = Vec::new();
        
        if header.import_table_address > 0 && header.import_table_size > 0 {
            reader.seek(SeekFrom::Start(header.import_table_address as u64))?;
            
            // This is a simplified import table parser
            // In a real implementation, you'd parse the actual import table structure
            
            debug!("📋 Import table: {} entries at 0x{:08X}", header.import_table_count, header.import_table_address);
        }
        
        Ok(import_table)
    }
    
    fn parse_export_table(reader: &mut std::io::Cursor<&[u8]>, header: &XexHeader) -> Result<Vec<XexExportEntry>> {
        let export_table = Vec::new();
        
        if header.export_table_address > 0 && header.export_table_size > 0 {
            reader.seek(SeekFrom::Start(header.export_table_address as u64))?;
            
            // This is a simplified export table parser
            // In a real implementation, you'd parse the actual export table structure
            
            debug!("📋 Export table: {} entries at 0x{:08X}", header.import_table_count, header.export_table_address);
        }
        
        Ok(export_table)
    }
    
    /// Get basic file information
    pub fn get_info(&self) -> XexInfo {
        XexInfo {
            title_id: self.header.title_id,
            media_id: self.header.media_id,
            version: self.header.version,
            title_version: self.header.title_version,
            region: self.header.region,
            entry_point: self.entry_point,
            base_address: self.base_address,
            stack_size: self.stack_size,
            heap_size: self.heap_size,
            total_size: self.header.full_image_size,
            section_count: self.sections.len(),
            import_count: self.import_table.len(),
            export_count: self.export_table.len(),
        }
    }
    
    /// Check if this is a valid XEX file
    pub fn is_valid(&self) -> bool {
        self.header.magic == XEX2_MAGIC || self.header.magic == XEX1_MAGIC
    }
    
    /// Get magic string
    pub fn get_magic_string(&self) -> String {
        match self.header.magic {
            XEX2_MAGIC => "XEX2".to_string(),
            XEX1_MAGIC => "XEX1".to_string(),
            _ => format!("0x{:08X}", self.header.magic),
        }
    }
    
    /// Load executable into memory
    pub fn load_into_memory(&self, memory: &mut crate::memory::MemoryManager) -> Result<()> {
        info!("💾 Loading XEX into memory at base address 0x{:08X}", self.base_address);
        
        // Load sections
        for section in &self.sections {
            let address = section.virtual_address;
            let data = &section.data;
            
            // Write section data to memory
            memory.write_bytes(address, data)?;
            
            debug!("💾 Loaded section: 0x{:08X}-0x{:08X} ({} bytes)", 
                   address, address + data.len() as u32, data.len());
        }
        
        // Set up stack
        if self.stack_size > 0 {
            let stack_base = self.base_address + 0x1000000; // 16MB offset
            let stack_end = stack_base + self.stack_size;
            
            // Initialize stack with sentinel values
            for addr in (stack_base..stack_end).step_by(4) {
                memory.write32(addr, 0xDEADBEEF)?;
            }
            
            debug!("💾 Initialized stack: 0x{:08X}-0x{:08X} ({} bytes)", 
                   stack_base, stack_end, self.stack_size);
        }
        
        // Set up heap
        if self.heap_size > 0 {
            let heap_base = self.base_address + 0x2000000; // 32MB offset
            
            debug!("💾 Heap available: 0x{:08X} ({} bytes)", heap_base, self.heap_size);
        }
        
        info!("✅ XEX loaded into memory successfully");
        Ok(())
    }
    
    /// Get entry point address
    pub fn get_entry_point(&self) -> u32 {
        self.entry_point
    }
    
    /// Get base address
    pub fn get_base_address(&self) -> u32 {
        self.base_address
    }
    
    /// Get stack size
    pub fn get_stack_size(&self) -> u32 {
        self.stack_size
    }
    
    /// Get heap size
    pub fn get_heap_size(&self) -> u32 {
        self.heap_size
    }
    
    /// Get section by virtual address
    pub fn get_section_by_address(&self, address: u32) -> Option<&XexSection> {
        for section in &self.sections {
            if address >= section.virtual_address && 
               address < section.virtual_address + section.size {
                return Some(section);
            }
        }
        None
    }
    
    /// Get section data by virtual address
    pub fn get_section_data(&self, address: u32) -> Option<&[u8]> {
        if let Some(section) = self.get_section_by_address(address) {
            let offset = address - section.virtual_address;
            if offset < section.data.len() as u32 {
                return Some(&section.data[offset as usize..]);
            }
        }
        None
    }
    
    /// Validate memory access
    pub fn validate_memory_access(&self, address: u32, size: usize, write: bool) -> Result<()> {
        if let Some(section) = self.get_section_by_address(address) {
            if write && !section.permissions.write {
                return Err(anyhow!("Write access denied to section at 0x{:08X}", address));
            }
            
            let end_address = address + size as u32;
            if end_address > section.virtual_address + section.size {
                return Err(anyhow!("Memory access out of bounds: 0x{:08X}-0x{:08X}", address, end_address));
            }
            
            Ok(())
        } else {
            Err(anyhow!("No section found for address 0x{:08X}", address))
        }
    }
}

/// XEX file information
#[derive(Debug, Clone)]
pub struct XexInfo {
    pub title_id: u64,
    pub media_id: u64,
    pub version: u32,
    pub title_version: u32,
    pub region: u32,
    pub entry_point: u32,
    pub base_address: u32,
    pub stack_size: u32,
    pub heap_size: u32,
    pub total_size: u32,
    pub section_count: usize,
    pub import_count: usize,
    pub export_count: usize,
}

impl std::fmt::Display for XexInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "XEX Info:\n")?;
        write!(f, "  Title ID: 0x{:016X}\n", self.title_id)?;
        write!(f, "  Media ID: 0x{:016X}\n", self.media_id)?;
        write!(f, "  Version: {}\n", self.version)?;
        write!(f, "  Title Version: {}\n", self.title_version)?;
        write!(f, "  Region: 0x{:08X}\n", self.region)?;
        write!(f, "  Entry Point: 0x{:08X}\n", self.entry_point)?;
        write!(f, "  Base Address: 0x{:08X}\n", self.base_address)?;
        write!(f, "  Stack Size: {} bytes\n", self.stack_size)?;
        write!(f, "  Heap Size: {} bytes\n", self.heap_size)?;
        write!(f, "  Total Size: {} bytes\n", self.total_size)?;
        write!(f, "  Sections: {}\n", self.section_count)?;
        write!(f, "  Imports: {}\n", self.import_count)?;
        write!(f, "  Exports: {}\n", self.export_count)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xex_creation() {
        // Create a minimal XEX header for testing
        let header = XexHeader {
            magic: XEX2_MAGIC,
            module_flags: 0,
            pe_data_address: 0x1000,
            pe_data_size: 0x1000,
            security_info_address: 0,
            security_info_size: 0,
            optional_header_count: 0,
            optional_header_size: 0,
            certificate_address: 0,
            certificate_size: 0,
            original_base_address: 0x80000000,
            original_size: 0x1000,
            original_pe_data_address: 0x80000000,
            original_pe_data_size: 0x1000,
            full_image_size: 0x1000,
            import_table_count: 0,
            import_table_address: 0,
            import_table_size: 0,
            entry_point: 0x80001000,
            default_stack_size: 0x10000,
            default_heap_size: 0x10000,
            title_id: 0x123456789ABCDEF0,
            media_id: 0xFEDCBA9876543210,
            version: 1,
            base_version: 1,
            title_version: 1,
            disc_number: 1,
            disc_count: 1,
            save_game_id: 0,
            media_flags: 0,
            region: 0xFFFFFFFF,
            access_control: 0,
            title_workspace_size: 0,
            game_ratings: 0,
            lan_key: 0,
            signature_key: 0,
            alternate_signature_keys: [0; 16],
            export_table_address: 0,
            export_table_size: 0,
            executable_image_address: 0x80000000,
            executable_image_size: 0x1000,
            image_flags: 0,
            loader_flags: 0,
            default_fp_state: 0,
            entry_point_thumb: 0,
            thumb_stack_size: 0,
            thumb_heap_size: 0,
            thumb_workspace_size: 0,
            pe_compat_address: 0,
            pe_compat_size: 0,
            pe_compat_entry_point: 0,
            pe_compat_stack_size: 0,
            pe_compat_heap_size: 0,
            pe_compat_base_address: 0,
            pe_compat_import_table_address: 0,
            pe_compat_import_table_size: 0,
            pe_compat_export_table_address: 0,
            pe_compat_export_table_size: 0,
        };
        
        let xex = XexFile {
            header,
            optional_headers: Vec::new(),
            sections: Vec::new(),
            import_table: Vec::new(),
            export_table: Vec::new(),
            raw_data: Vec::new(),
            base_address: 0x80000000,
            entry_point: 0x80001000,
            stack_size: 0x10000,
            heap_size: 0x10000,
        };
        
        assert!(xex.is_valid());
        assert_eq!(xex.get_magic_string(), "XEX2");
        assert_eq!(xex.get_entry_point(), 0x80001000);
        assert_eq!(xex.get_base_address(), 0x80000000);
    }
} 