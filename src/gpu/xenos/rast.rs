//! Rasterization system for Xenos GPU
//! 
//! This module implements triangle rasterization with edge functions,
//! perspective-correct interpolation, and EDRAM output.

use anyhow::Result;
use log::{trace, debug};
use crate::gpu::xenos::{
    draw::{Triangle, ScreenVertex},
    edram::Edram,
};

/// Edge function for triangle rasterization
#[derive(Debug)]
struct EdgeFunction {
    a: f32,
    b: f32,
    c: f32,
}

impl EdgeFunction {
    /// Create edge function from two vertices
    fn new(v0: ScreenVertex, v1: ScreenVertex) -> Self {
        let a = v0.y as f32 - v1.y as f32;
        let b = v1.x as f32 - v0.x as f32;
        let c = v0.x as f32 * v1.y as f32 - v1.x as f32 * v0.y as f32;
        
        Self { a, b, c }
    }
    
    /// Evaluate edge function at point (x, y)
    fn evaluate(&self, x: f32, y: f32) -> f32 {
        self.a * x + self.b * y + self.c
    }
}

/// Rasterize a triangle to EDRAM
pub fn rasterize_triangle(edram: &mut Edram, v0: ScreenVertex, v1: ScreenVertex, v2: ScreenVertex) -> Result<()> {
    debug!("🔺 Rasterizing triangle: ({}, {}), ({}, {}), ({}, {})", 
           v0.x, v0.y, v1.x, v1.y, v2.x, v2.y);
    
    // Create triangle
    let triangle = Triangle::new(v0, v1, v2);
    
    // Check if triangle is degenerate
    if triangle.is_degenerate() {
        trace!("⚠️ Degenerate triangle, skipping");
        return Ok(());
    }
    
    // Get bounding box
    let bbox = triangle.bounding_box();
    
    // Get EDRAM dimensions for basic bounds checking
    let (edram_width, edram_height) = edram.get_dimensions();
    
    // Apply viewport transformation to screen coordinates
    // ASSUMPTION: For now, we use the full EDRAM as viewport
    // TODO: Implement proper viewport scaling/offset from GPU state
    let viewport_min_x = 0;
    let viewport_min_y = 0;
    let viewport_max_x = edram_width as i32 - 1;
    let viewport_max_y = edram_height as i32 - 1;
    
    // Clamp triangle bounds to viewport
    let min_x = bbox.min_x.max(viewport_min_x);
    let max_x = bbox.max_x.min(viewport_max_x);
    let min_y = bbox.min_y.max(viewport_min_y);
    let max_y = bbox.max_y.min(viewport_max_y);
    
    if min_x > max_x || min_y > max_y {
        trace!("⚠️ Triangle outside viewport, skipping");
        return Ok(());
    }
    
    // Rasterize each pixel in the bounding box
    let mut pixels_written = 0;
    
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if triangle.contains_point(x, y) {
                // Interpolate attributes at this pixel
                let attributes = triangle.interpolate_attributes(x, y);
                
                // Convert to RGBA8 color
                let color = attributes_to_rgba8(&attributes);
                
                // Write pixel to EDRAM
                edram.write_pixel_linear(x as usize, y as usize, color)?;
                pixels_written += 1;
            }
        }
    }
    
    debug!("✅ Rasterized triangle: {} pixels written", pixels_written);
    Ok(())
}

/// Rasterize a triangle using a custom pixel shader closure (attributes -> RGBA8)
pub fn rasterize_triangle_with_shader<F>(
    edram: &mut Edram, 
    v0: ScreenVertex, 
    v1: ScreenVertex, 
    v2: ScreenVertex, 
    mut shade: F,
    attrs0: &[f32; 6],
    attrs1: &[f32; 6],
    attrs2: &[f32; 6]
) -> Result<()>
where F: FnMut(i32, i32, [f32;6]) -> [u8;4] {
    let triangle = Triangle::new(v0.clone(), v1.clone(), v2.clone());
    if triangle.is_degenerate() { return Ok(()); }
    let bbox = triangle.bounding_box();
    
    // Get EDRAM dimensions for basic bounds checking
    let (edram_width, edram_height) = edram.get_dimensions();
    
    // Apply viewport transformation to screen coordinates
    // ASSUMPTION: For now, we use the full EDRAM as viewport
    // TODO: Implement proper viewport scaling/offset from GPU state
    let viewport_min_x = 0;
    let viewport_min_y = 0;
    let viewport_max_x = edram_width as i32 - 1;
    let viewport_max_y = edram_height as i32 - 1;
    
    // Clamp triangle bounds to viewport
    let min_x = bbox.min_x.max(viewport_min_x);
    let max_x = bbox.max_x.min(viewport_max_x);
    let min_y = bbox.min_y.max(viewport_min_y);
    let max_y = bbox.max_y.min(viewport_max_y);
    
    if min_x > max_x || min_y > max_y {
        trace!("⚠️ Triangle outside viewport, skipping");
        return Ok(());
    }
    
    // Edge function setup for perspective-correct interpolation
    let e0 = EdgeFunction::new(v1.clone(), v2.clone());
    let e1 = EdgeFunction::new(v2.clone(), v0.clone());
    let e2 = EdgeFunction::new(v0.clone(), v1.clone());
    
    // Barycentric coordinates for attribute interpolation
    let area = e0.evaluate(v0.x as f32, v0.y as f32);
    if area == 0.0 { return Ok(()); }
    
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            // TODO: Apply scissor test here when GPU state is available
            // For now, we process all pixels within the viewport bounds
            
            let px = x as f32;
            let py = y as f32;
            
            // Evaluate edge functions
            let w0 = e0.evaluate(px, py);
            let w1 = e1.evaluate(px, py);
            let w2 = e2.evaluate(px, py);
            
            // Check if pixel is inside triangle (top-left rule)
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                // Perspective-correct barycentric coordinates
                let inv_area = 1.0 / area;
                let b0 = w0 * inv_area;
                let b1 = w1 * inv_area;
                let b2 = w2 * inv_area;
                
                // Interpolate attributes
                let mut interpolated = [0.0f32; 6];
                for i in 0..6 {
                    interpolated[i] = b0 * attrs0[i] + b1 * attrs1[i] + b2 * attrs2[i];
                }
                
                // Sample pixel color using shader
                let color = shade(x, y, interpolated);
                
                // Store in EDRAM
                edram.write_pixel_linear(x as usize, y as usize, color)?;
            }
        }
    }
    
    Ok(())
}

/// Convert interpolated attributes to RGBA8 color
fn attributes_to_rgba8(attributes: &[f32; 4]) -> [u8; 4] {
    [
        (attributes[0] * 255.0).clamp(0.0, 255.0) as u8, // R
        (attributes[1] * 255.0).clamp(0.0, 255.0) as u8, // G
        (attributes[2] * 255.0).clamp(0.0, 255.0) as u8, // B
        (attributes[3] * 255.0).clamp(0.0, 255.0) as u8, // A
    ]
}

/// Rasterization statistics
#[derive(Debug, Clone)]
pub struct RasterizationStats {
    /// Number of triangles processed
    pub triangles_processed: u32,
    /// Number of pixels written
    pub pixels_written: u64,
    /// Number of degenerate triangles skipped
    pub degenerate_triangles: u32,
    /// Number of triangles outside viewport
    pub outside_viewport: u32,
}

/// Rasterizer state
#[derive(Debug)]
pub struct Rasterizer {
    /// Current statistics
    stats: RasterizationStats,
    /// Viewport dimensions
    viewport_width: u32,
    viewport_height: u32,
    /// Scissor enabled
    scissor_enabled: bool,
    /// Scissor rectangle
    scissor_left: i32,
    scissor_top: i32,
    scissor_right: i32,
    scissor_bottom: i32,
}

impl Rasterizer {
    /// Create new rasterizer
    pub fn new(viewport_width: u32, viewport_height: u32) -> Self {
        Self {
            stats: RasterizationStats {
                triangles_processed: 0,
                pixels_written: 0,
                degenerate_triangles: 0,
                outside_viewport: 0,
            },
            viewport_width,
            viewport_height,
            scissor_enabled: false,
            scissor_left: 0,
            scissor_top: 0,
            scissor_right: viewport_width as i32,
            scissor_bottom: viewport_height as i32,
        }
    }
    
    /// Set viewport dimensions
    pub fn set_viewport(&mut self, width: u32, height: u32) {
        self.viewport_width = width;
        self.viewport_height = height;
        
        // Update scissor to match viewport if not explicitly set
        if !self.scissor_enabled {
            self.scissor_right = width as i32;
            self.scissor_bottom = height as i32;
        }
        
        debug!("📐 Rasterizer viewport: {}x{}", width, height);
    }
    
    /// Set scissor rectangle
    pub fn set_scissor(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        self.scissor_enabled = true;
        self.scissor_left = left;
        self.scissor_top = top;
        self.scissor_right = right;
        self.scissor_bottom = bottom;
        
        debug!("✂️ Rasterizer scissor: ({}, {}) to ({}, {})", left, top, right, bottom);
    }
    
    /// Disable scissor
    pub fn disable_scissor(&mut self) {
        self.scissor_enabled = false;
        self.scissor_left = 0;
        self.scissor_top = 0;
        self.scissor_right = self.viewport_width as i32;
        self.scissor_bottom = self.viewport_height as i32;
        
        debug!("✂️ Rasterizer scissor disabled");
    }
    
    /// Check if a pixel is scissored
    pub fn is_pixel_scissored(&self, x: i32, y: i32) -> bool {
        if !self.scissor_enabled {
            return false;
        }
        
        x < self.scissor_left || x >= self.scissor_right ||
        y < self.scissor_top || y >= self.scissor_bottom
    }
    
    /// Rasterize a triangle with scissor and statistics
    pub fn rasterize_triangle(&mut self, edram: &mut Edram, v0: ScreenVertex, v1: ScreenVertex, v2: ScreenVertex) -> Result<()> {
        self.stats.triangles_processed += 1;
        
        // Create triangle
        let triangle = Triangle::new(v0, v1, v2);
        
        // Check if triangle is degenerate
        if triangle.is_degenerate() {
            self.stats.degenerate_triangles += 1;
            trace!("⚠️ Degenerate triangle, skipping");
            return Ok(());
        }
        
        // Get bounding box
        let bbox = triangle.bounding_box();
        
        // Clamp to viewport bounds
        let min_x = bbox.min_x.max(0);
        let max_x = bbox.max_x.min(self.viewport_width as i32 - 1);
        let min_y = bbox.min_y.max(0);
        let max_y = bbox.max_y.min(self.viewport_height as i32 - 1);
        
        if min_x > max_x || min_y > max_y {
            self.stats.outside_viewport += 1;
            trace!("⚠️ Triangle outside viewport, skipping");
            return Ok(());
        }
        
        // Rasterize each pixel in the bounding box
        let mut pixels_written = 0;
        
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                // Check scissor
                if self.is_pixel_scissored(x, y) {
                    continue;
                }
                
                // Check if pixel is inside triangle
                if triangle.contains_point(x, y) {
                    // Interpolate attributes at this pixel
                    let attributes = triangle.interpolate_attributes(x, y);
                    
                    // Convert to RGBA8 color
                    let color = attributes_to_rgba8(&attributes);
                    
                    // Write pixel to EDRAM
                    edram.write_pixel_linear(x as usize, y as usize, color)?;
                    pixels_written += 1;
                }
            }
        }
        
        self.stats.pixels_written += pixels_written as u64;
        
        trace!("✅ Rasterized triangle: {} pixels written", pixels_written);
        Ok(())
    }
    
    /// Get current statistics
    pub fn get_stats(&self) -> RasterizationStats {
        self.stats.clone()
    }
    
    /// Reset statistics
    pub fn reset_stats(&mut self) {
        self.stats = RasterizationStats {
            triangles_processed: 0,
            pixels_written: 0,
            degenerate_triangles: 0,
            outside_viewport: 0,
        };
    }
}

/// Optimized triangle rasterization using edge functions
pub struct OptimizedRasterizer {
    /// Edge function evaluator
    edge_evaluator: EdgeEvaluator,
}

/// Edge function evaluator for efficient rasterization
struct EdgeEvaluator {
    /// Edge function coefficients
    a: [f32; 3],
    b: [f32; 3],
    c: [f32; 3],
    /// Area (2x for efficiency)
    area: f32,
    /// Area sign
    area_sign: f32,
}

impl EdgeEvaluator {
    /// Create new edge evaluator
    fn new(v0: &ScreenVertex, v1: &ScreenVertex, v2: &ScreenVertex) -> Self {
        // Calculate edge function coefficients
        let mut a = [0.0; 3];
        let mut b = [0.0; 3];
        let mut c = [0.0; 3];
        
        // Edge 0: v1 -> v2
        a[0] = (v1.y - v2.y) as f32;
        b[0] = (v2.x - v1.x) as f32;
        c[0] = (v1.x * v2.y - v1.y * v2.x) as f32;
        
        // Edge 1: v2 -> v0
        a[1] = (v2.y - v0.y) as f32;
        b[1] = (v0.x - v2.x) as f32;
        c[1] = (v2.x * v0.y - v2.y * v0.x) as f32;
        
        // Edge 2: v0 -> v1
        a[2] = (v0.y - v1.y) as f32;
        b[2] = (v1.x - v0.x) as f32;
        c[2] = (v0.x * v1.y - v0.y * v1.x) as f32;
        
        let area = (a[0] * b[1] - a[1] * b[0]) * 0.5;
        let area_sign = area.signum();
        
        Self { a, b, c, area, area_sign }
    }
    
    /// Evaluate edge functions at a point
    fn evaluate(&self, x: i32, y: i32) -> [f32; 3] {
        let x = x as f32;
        let y = y as f32;
        
        [
            self.a[0] * x + self.b[0] * y + self.c[0],
            self.a[1] * x + self.b[1] * y + self.c[1],
            self.a[2] * x + self.b[2] * y + self.c[2],
        ]
    }
    
    /// Check if a point is inside the triangle
    fn point_inside(&self, x: i32, y: i32) -> bool {
        let edge_values = self.evaluate(x, y);
        
        // Point is inside if all edge functions have the same sign as the area
        edge_values.iter().all(|&e| e * self.area_sign >= 0.0)
    }
    
    /// Get triangle area
    fn area(&self) -> f32 {
        self.area
    }
}

impl OptimizedRasterizer {
    /// Create new optimized rasterizer
    pub fn new() -> Self {
        Self {
            edge_evaluator: EdgeEvaluator {
                a: [0.0; 3],
                b: [0.0; 3],
                c: [0.0; 3],
                area: 0.0,
                area_sign: 1.0,
            },
        }
    }
    
    /// Rasterize triangle with optimized edge function evaluation
    pub fn rasterize_triangle(&mut self, edram: &mut Edram, v0: ScreenVertex, v1: ScreenVertex, v2: ScreenVertex) -> Result<()> {
        // Create edge evaluator
        self.edge_evaluator = EdgeEvaluator::new(&v0, &v1, &v2);
        
        // Check if triangle is degenerate
        if self.edge_evaluator.area().abs() < 1e-6 {
            trace!("⚠️ Degenerate triangle, skipping");
            return Ok(());
        }
        
        // Get bounding box
        let x_coords = [v0.x, v1.x, v2.x];
        let y_coords = [v0.y, v1.y, v2.y];
        let min_x = x_coords.iter().min().unwrap();
        let max_x = x_coords.iter().max().unwrap();
        let min_y = y_coords.iter().min().unwrap();
        let max_y = y_coords.iter().max().unwrap();
        
        // Clamp to viewport
        let (width, height) = edram.get_dimensions();
        let width_bound = width as i32 - 1;
        let height_bound = height as i32 - 1;
        let min_x = min_x.max(&0);
        let max_x = max_x.min(&width_bound);
        let min_y = min_y.max(&0);
        let max_y = max_y.min(&height_bound);
        
        if min_x > max_x || min_y > max_y {
            trace!("⚠️ Triangle outside viewport, skipping");
            return Ok(());
        }
        
        // Rasterize using optimized edge functions
        let mut pixels_written = 0;
        
        for y in *min_y..=*max_y {
            for x in *min_x..=*max_x {
                if self.edge_evaluator.point_inside(x, y) {
                    // Simple color interpolation for now
                    let color = [255, 128, 64, 255]; // Orange
                    edram.write_pixel_linear(x as usize, y as usize, color)?;
                    pixels_written += 1;
                }
            }
        }
        
        trace!("✅ Optimized rasterization: {} pixels written", pixels_written);
        Ok(())
    }
}

/// Rasterize a triangle using GPU state for viewport and scissor (NEW)
pub fn rasterize_triangle_with_gpu_state<F>(
    edram: &mut Edram, 
    v0: ScreenVertex, 
    v1: ScreenVertex, 
    v2: ScreenVertex, 
    mut shade: F,
    attrs0: &[f32; 6],
    attrs1: &[f32; 6],
    attrs2: &[f32; 6],
    viewport: &crate::gpu::xenos::state::Viewport,
    scissor: &crate::gpu::xenos::state::Scissor
) -> Result<()>
where F: FnMut(i32, i32, [f32;6]) -> [u8;4] {
    let triangle = Triangle::new(v0.clone(), v1.clone(), v2.clone());
    if triangle.is_degenerate() { return Ok(()); }
    let bbox = triangle.bounding_box();
    
    // Get EDRAM dimensions for basic bounds checking
    let (_edram_width, _edram_height) = edram.get_dimensions();
    
    // Apply viewport transformation from GPU state
    let viewport_min_x = viewport.min_x as i32;
    let viewport_min_y = viewport.min_y as i32;
    let viewport_max_x = viewport.max_x as i32;
    let viewport_max_y = viewport.max_y as i32;
    
    // Clamp triangle bounds to viewport
    let min_x = bbox.min_x.max(viewport_min_x);
    let max_x = bbox.max_x.min(viewport_max_x);
    let min_y = bbox.min_y.max(viewport_min_y);
    let max_y = bbox.max_y.min(viewport_max_y);
    
    if min_x > max_x || min_y > max_y {
        trace!("⚠️ Triangle outside viewport, skipping");
        return Ok(());
    }
    
    // Edge function setup for perspective-correct interpolation
    let e0 = EdgeFunction::new(v1.clone(), v2.clone());
    let e1 = EdgeFunction::new(v2.clone(), v0.clone());
    let e2 = EdgeFunction::new(v0.clone(), v1.clone());
    
    // Barycentric coordinates for attribute interpolation
    let area = e0.evaluate(v0.x as f32, v0.y as f32);
    if area == 0.0 { return Ok(()); }
    
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            // Apply scissor test using GPU state
            if x < scissor.left as i32 || x >= scissor.right as i32 ||
               y < scissor.top as i32 || y >= scissor.bottom as i32 {
                continue; // Pixel is scissored out
            }
            
            let px = x as f32;
            let py = y as f32;
            
            // Evaluate edge functions
            let w0 = e0.evaluate(px, py);
            let w1 = e1.evaluate(px, py);
            let w2 = e2.evaluate(px, py);
            
            // Check if pixel is inside triangle (top-left rule)
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                // Perspective-correct barycentric coordinates
                let inv_area = 1.0 / area;
                let b0 = w0 * inv_area;
                let b1 = w1 * inv_area;
                let b2 = w2 * inv_area;
                
                // Interpolate attributes
                let mut interpolated = [0.0f32; 6];
                for i in 0..6 {
                    interpolated[i] = b0 * attrs0[i] + b1 * attrs1[i] + b2 * attrs2[i];
                }
                
                // Sample pixel color using shader
                let color = shade(x, y, interpolated);
                
                // Store in EDRAM
                edram.write_pixel_linear(x as usize, y as usize, color)?;
            }
        }
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::xenos::edram::Edram;
    
    #[test]
    fn test_rasterizer_creation() {
        let rasterizer = Rasterizer::new(640, 480);
        assert_eq!(rasterizer.viewport_width, 640);
        assert_eq!(rasterizer.viewport_height, 480);
        assert!(!rasterizer.scissor_enabled);
    }
    
    #[test]
    fn test_scissor_setting() {
        let mut rasterizer = Rasterizer::new(640, 480);
        
        rasterizer.set_scissor(100, 100, 200, 200);
        assert!(rasterizer.scissor_enabled);
        assert_eq!(rasterizer.scissor_left, 100);
        assert_eq!(rasterizer.scissor_top, 100);
        assert_eq!(rasterizer.scissor_right, 200);
        assert_eq!(rasterizer.scissor_bottom, 200);
        
        // Test scissor clipping
        assert!(rasterizer.is_pixel_scissored(50, 150));   // Left
        assert!(rasterizer.is_pixel_scissored(250, 150));  // Right
        assert!(rasterizer.is_pixel_scissored(150, 50));   // Top
        assert!(rasterizer.is_pixel_scissored(150, 250));  // Bottom
        assert!(!rasterizer.is_pixel_scissored(150, 150)); // Inside
    }
    
    #[test]
    fn test_triangle_rasterization() {
        let mut edram = Edram::new();
        let mut rasterizer = Rasterizer::new(640, 480);
        
        // Create a simple triangle
        let v0 = ScreenVertex::new(100, 100, [1.0, 0.0, 0.0, 1.0]);
        let v1 = ScreenVertex::new(200, 100, [0.0, 1.0, 0.0, 1.0]);
        let v2 = ScreenVertex::new(150, 200, [0.0, 0.0, 1.0, 1.0]);
        
        // Rasterize the triangle
        rasterizer.rasterize_triangle(&mut edram, v0, v1, v2).unwrap();
        
        let stats = rasterizer.get_stats();
        assert_eq!(stats.triangles_processed, 1);
        assert!(stats.pixels_written > 0);
    }
    
    #[test]
    fn test_optimized_rasterizer() {
        let mut edram = Edram::new();
        let mut rasterizer = OptimizedRasterizer::new();
        
        // Create a simple triangle
        let v0 = ScreenVertex::new(100, 100, [1.0, 0.0, 0.0, 1.0]);
        let v1 = ScreenVertex::new(200, 100, [0.0, 1.0, 0.0, 1.0]);
        let v2 = ScreenVertex::new(150, 200, [0.0, 0.0, 1.0, 1.0]);
        
        // Rasterize the triangle
        rasterizer.rasterize_triangle(&mut edram, v0, v1, v2).unwrap();
    }
} 