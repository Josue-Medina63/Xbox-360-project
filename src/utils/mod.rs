//! Utility functions for Aurora360 emulator

use log::debug;

/// Convert bytes to human readable format
pub fn bytes_to_human_readable(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;
    
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    
    if unit_index == 0 {
        format!("{} {}", size as u64, UNITS[unit_index])
    } else {
        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

/// Convert human readable format to bytes
pub fn human_readable_to_bytes(human: &str) -> Option<u64> {
    let human = human.trim();
    let parts: Vec<&str> = human.split_whitespace().collect();
    
    if parts.len() != 2 {
        return None;
    }
    
    let value: f64 = parts[0].parse().ok()?;
    let unit = parts[1].to_uppercase();
    
    let multiplier = match unit.as_str() {
        "B" => 1u64,
        "KB" => 1024u64,
        "MB" => 1024u64 * 1024u64,
        "GB" => 1024u64 * 1024u64 * 1024u64,
        "TB" => 1024u64 * 1024u64 * 1024u64 * 1024u64,
        _ => return None,
    };
    
    Some((value * multiplier as f64) as u64)
}

/// Format address as hexadecimal
pub fn format_address(address: u32) -> String {
    format!("0x{:08X}", address)
}

/// Format address as hexadecimal with size
pub fn format_address_range(start: u32, end: u32) -> String {
    format!("0x{:08X}-0x{:08X} ({} bytes)", start, end, end - start)
}

/// Parse hexadecimal string to u32
pub fn parse_hex(hex: &str) -> Option<u32> {
    let hex = hex.trim_start_matches("0x");
    u32::from_str_radix(hex, 16).ok()
}

/// Parse hexadecimal string to u64
pub fn parse_hex64(hex: &str) -> Option<u64> {
    let hex = hex.trim_start_matches("0x");
    u64::from_str_radix(hex, 16).ok()
}

/// Calculate checksum of data
pub fn calculate_checksum(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |acc, &byte| acc.wrapping_add(byte as u32))
}

/// Calculate CRC32 of data
pub fn calculate_crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
        }
    }
    
    !crc
}

/// Get current timestamp as string
pub fn get_timestamp() -> String {
    use chrono::{DateTime, Utc};
    let now: DateTime<Utc> = Utc::now();
    now.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// Get system information
pub fn get_system_info() -> String {
    format!(
        "OS: {} {}\n\
         Architecture: {}\n\
         CPU Cores: {}\n\
         Memory: {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::env::consts::ARCH,
        num_cpus::get(),
        bytes_to_human_readable(get_available_memory())
    )
}

/// Get available memory (approximate)
fn get_available_memory() -> u64 {
    #[cfg(target_os = "windows")]
    {
        // Windows-specific memory query

        // This is a rough estimate - in practice you'd use Windows API
        8 * 1024 * 1024 * 1024 // Assume 8GB
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux-specific memory query
        if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if line.starts_with("MemTotal:") {
                    if let Some(kb_str) = line.split_whitespace().nth(1) {
                        if let Ok(kb) = kb_str.parse::<u64>() {
                            return kb * 1024;
                        }
                    }
                }
            }
        }
        8 * 1024 * 1024 * 1024 // Fallback: assume 8GB
    }
    
    #[cfg(target_os = "macos")]
    {
        // macOS-specific memory query
        // In practice you'd use sysctl
        8 * 1024 * 1024 * 1024 // Assume 8GB
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        8 * 1024 * 1024 * 1024 // Default: assume 8GB
    }
}

/// Performance timer
pub struct PerformanceTimer {
    start_time: std::time::Instant,
    name: String,
}

impl PerformanceTimer {
    /// Create a new performance timer
    pub fn new(name: &str) -> Self {
        Self {
            start_time: std::time::Instant::now(),
            name: name.to_string(),
        }
    }
    
    /// End the timer and log the duration
    pub fn end(self) {
        let duration = self.start_time.elapsed();
        debug!("⏱️  {} took {:?}", self.name, duration);
    }
    
    /// End the timer and return the duration
    pub fn end_get_duration(self) -> std::time::Duration {
        self.start_time.elapsed()
    }
}

/// Drop guard for performance timing
impl Drop for PerformanceTimer {
    fn drop(&mut self) {
        let duration = self.start_time.elapsed();
        debug!("⏱️  {} took {:?}", self.name, duration);
    }
}

/// Macro for easy performance timing
#[macro_export]
macro_rules! time {
    ($name:expr, $block:expr) => {{
        let _timer = crate::utils::PerformanceTimer::new($name);
        let result = $block;
        _timer.end();
        result
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bytes_to_human_readable() {
        assert_eq!(bytes_to_human_readable(1024), "1.00 KB");
        assert_eq!(bytes_to_human_readable(1024 * 1024), "1.00 MB");
        assert_eq!(bytes_to_human_readable(1024 * 1024 * 1024), "1.00 GB");
    }
    
    #[test]
    fn test_human_readable_to_bytes() {
        assert_eq!(human_readable_to_bytes("1.00 KB"), Some(1024));
        assert_eq!(human_readable_to_bytes("1.00 MB"), Some(1024 * 1024));
        assert_eq!(human_readable_to_bytes("1.00 GB"), Some(1024 * 1024 * 1024));
    }
    
    #[test]
    fn test_format_address() {
        assert_eq!(format_address(0x12345678), "0x12345678");
        assert_eq!(format_address(0x00000000), "0x00000000");
    }
    
    #[test]
    fn test_parse_hex() {
        assert_eq!(parse_hex("0x12345678"), Some(0x12345678));
        assert_eq!(parse_hex("12345678"), Some(0x12345678));
        assert_eq!(parse_hex("invalid"), None);
    }
    
    #[test]
    fn test_checksum() {
        let data = b"Hello, World!";
        let checksum = calculate_checksum(data);
        assert!(checksum > 0);
    }
    
    #[test]
    fn test_crc32() {
        let data = b"Hello, World!";
        let crc = calculate_crc32(data);
        assert!(crc > 0);
    }
    
    #[test]
    fn test_performance_timer() {
        let timer = PerformanceTimer::new("test");
        std::thread::sleep(std::time::Duration::from_millis(1));
        let duration = timer.end_get_duration();
        assert!(duration.as_millis() >= 1);
    }
} 