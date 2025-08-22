//! Drawing system for Xenos GPU
//! 
//! This module handles vertex data structures and triangle setup
//! for the rendering pipeline.



/// Vertex with position and attributes
#[derive(Debug, Clone)]
pub struct Vertex {
    /// Position in clip space (x, y, z, w)
    pub position: [f32; 4],
    /// Vertex attributes (color, texture coordinates, etc.)
    pub attributes: [f32; 4],
}

impl Vertex {
    /// Create a new vertex
    pub fn new(position: [f32; 4], attributes: [f32; 4]) -> Self {
        Self {
            position,
            attributes,
        }
    }
    
    /// Create a vertex with just position (attributes default to 0)
    pub fn with_position(position: [f32; 4]) -> Self {
        Self {
            position,
            attributes: [0.0; 4],
        }
    }
    
    /// Create a vertex with position and color
    pub fn with_color(position: [f32; 4], color: [f32; 4]) -> Self {
        Self {
            position,
            attributes: color,
        }
    }
    
    /// Get X coordinate
    pub fn x(&self) -> f32 {
        self.position[0]
    }
    
    /// Get Y coordinate
    pub fn y(&self) -> f32 {
        self.position[1]
    }
    
    /// Get Z coordinate
    pub fn z(&self) -> f32 {
        self.position[2]
    }
    
    /// Get W coordinate
    pub fn w(&self) -> f32 {
        self.position[3]
    }
    
    /// Get color (assuming attributes[0..4] is RGBA)
    pub fn color(&self) -> [f32; 4] {
        self.attributes
    }
    
    /// Transform vertex by matrix (simple 4x4 matrix multiplication)
    pub fn transform(&self, matrix: &[[f32; 4]; 4]) -> Self {
        let mut new_position = [0.0; 4];
        
        for i in 0..4 {
            for j in 0..4 {
                new_position[i] += matrix[i][j] * self.position[j];
            }
        }
        
        Self {
            position: new_position,
            attributes: self.attributes,
        }
    }
    
    /// Perspective divide (divide x, y, z by w)
    pub fn perspective_divide(&self) -> Self {
        if self.w().abs() < 1e-6 {
            // Avoid division by zero
            return self.clone();
        }
        
        let w_inv = 1.0 / self.w();
        let new_position = [
            self.x() * w_inv,
            self.y() * w_inv,
            self.z() * w_inv,
            1.0,
        ];
        
        Self {
            position: new_position,
            attributes: self.attributes,
        }
    }
    
    /// Convert to screen coordinates (assuming viewport is -1 to 1)
    pub fn to_screen_coords(&self, viewport_width: u32, viewport_height: u32) -> ScreenVertex {
        let screen_x = ((self.x() + 1.0) * 0.5 * viewport_width as f32) as i32;
        let screen_y = ((1.0 - self.y()) * 0.5 * viewport_height as f32) as i32;
        
        ScreenVertex {
            x: screen_x,
            y: screen_y,
            attributes: self.attributes,
        }
    }
}

/// Screen-space vertex
#[derive(Debug, Clone)]
pub struct ScreenVertex {
    /// Screen X coordinate
    pub x: i32,
    /// Screen Y coordinate
    pub y: i32,
    /// Vertex attributes (interpolated)
    pub attributes: [f32; 4],
}

impl ScreenVertex {
    /// Create a new screen vertex
    pub fn new(x: i32, y: i32, attributes: [f32; 4]) -> Self {
        Self { x, y, attributes }
    }
    
    /// Get X coordinate
    pub fn x(&self) -> i32 {
        self.x
    }
    
    /// Get Y coordinate
    pub fn y(&self) -> i32 {
        self.y
    }
    
    /// Get color attributes
    pub fn color(&self) -> [f32; 4] {
        self.attributes
    }
    
    /// Convert color to RGBA8 bytes
    pub fn color_to_rgba8(&self) -> [u8; 4] {
        [
            (self.attributes[0] * 255.0 + 0.5).clamp(0.0, 255.0) as u8, // R
            (self.attributes[1] * 255.0 + 0.5).clamp(0.0, 255.0) as u8, // G
            (self.attributes[2] * 255.0 + 0.5).clamp(0.0, 255.0) as u8, // B
            (self.attributes[3] * 255.0 + 0.5).clamp(0.0, 255.0) as u8, // A
        ]
    }
}

/// Triangle for rendering
#[derive(Debug, Clone)]
pub struct Triangle {
    /// Triangle vertices
    pub vertices: [ScreenVertex; 3],
    /// Edge functions for rasterization
    pub edge_functions: EdgeFunctions,
}

impl Triangle {
    /// Create a new triangle from three vertices
    pub fn new(v0: ScreenVertex, v1: ScreenVertex, v2: ScreenVertex) -> Self {
        let edge_functions = EdgeFunctions::new(&v0, &v1, &v2);
        
        Self {
            vertices: [v0, v1, v2],
            edge_functions,
        }
    }
    
    /// Check if a point is inside the triangle
    pub fn contains_point(&self, x: i32, y: i32) -> bool {
        self.edge_functions.point_inside(x, y)
    }
    
    /// Interpolate attributes at a point
    pub fn interpolate_attributes(&self, x: i32, y: i32) -> [f32; 4] {
        self.edge_functions.interpolate_attributes(x, y, &self.vertices)
    }
    
    /// Get bounding box of the triangle
    pub fn bounding_box(&self) -> BoundingBox {
        let min_x = self.vertices.iter().map(|v| v.x).min().unwrap();
        let max_x = self.vertices.iter().map(|v| v.x).max().unwrap();
        let min_y = self.vertices.iter().map(|v| v.y).min().unwrap();
        let max_y = self.vertices.iter().map(|v| v.y).max().unwrap();
        
        BoundingBox {
            min_x,
            max_x,
            min_y,
            max_y,
        }
    }
    
    /// Check if triangle is degenerate (zero area)
    pub fn is_degenerate(&self) -> bool {
        self.edge_functions.area.abs() < 1e-6
    }
    
    /// Check if triangle is back-facing (for culling)
    pub fn is_back_facing(&self) -> bool {
        self.edge_functions.area < 0.0
    }
}

/// Edge functions for triangle rasterization
#[derive(Debug, Clone)]
pub struct EdgeFunctions {
    /// Edge function coefficients
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub c: [f32; 3],
    /// Triangle area (2x for efficiency)
    pub area: f32,
}

impl EdgeFunctions {
    /// Create edge functions for a triangle
    pub fn new(v0: &ScreenVertex, v1: &ScreenVertex, v2: &ScreenVertex) -> Self {
        // Edge function coefficients for each edge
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
        
        // Calculate area (2x for efficiency)
        let area = (a[0] * b[1] - a[1] * b[0]) * 0.5;
        
        Self { a, b, c, area }
    }
    
    /// Check if a point is inside the triangle
    pub fn point_inside(&self, x: i32, y: i32) -> bool {
        let x = x as f32;
        let y = y as f32;
        
        // Evaluate all edge functions
        let e0 = self.a[0] * x + self.b[0] * y + self.c[0];
        let e1 = self.a[1] * x + self.b[1] * y + self.c[1];
        let e2 = self.a[2] * x + self.b[2] * y + self.c[2];
        
        // Point is inside if all edge functions have the same sign as the area
        let area_sign = self.area.signum();
        e0 * area_sign >= 0.0 && e1 * area_sign >= 0.0 && e2 * area_sign >= 0.0
    }
    
    /// Interpolate attributes at a point using barycentric coordinates
    pub fn interpolate_attributes(&self, x: i32, y: i32, vertices: &[ScreenVertex; 3]) -> [f32; 4] {
        let x = x as f32;
        let y = y as f32;
        
        // Calculate barycentric coordinates
        let e0 = self.a[0] * x + self.b[0] * y + self.c[0];
        let e1 = self.a[1] * x + self.b[1] * y + self.c[1];
        let e2 = self.a[2] * x + self.b[2] * y + self.c[2];
        
        let area_inv = 1.0 / (self.area * 2.0);
        let w0 = e0 * area_inv;
        let w1 = e1 * area_inv;
        let w2 = e2 * area_inv;
        
        // Interpolate each attribute
        let mut result = [0.0; 4];
        for i in 0..4 {
            result[i] = w0 * vertices[0].attributes[i] + 
                       w1 * vertices[1].attributes[i] + 
                       w2 * vertices[2].attributes[i];
        }
        
        result
    }
}

/// Bounding box for a triangle
#[derive(Debug, Clone)]
pub struct BoundingBox {
    /// Minimum X coordinate
    pub min_x: i32,
    /// Maximum X coordinate
    pub max_x: i32,
    /// Minimum Y coordinate
    pub min_y: i32,
    /// Maximum Y coordinate
    pub max_y: i32,
}

impl BoundingBox {
    /// Create a new bounding box
    pub fn new(min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> Self {
        Self {
            min_x,
            max_x,
            min_y,
            max_y,
        }
    }
    
    /// Check if a point is inside the bounding box
    pub fn contains_point(&self, x: i32, y: i32) -> bool {
        x >= self.min_x && x <= self.max_x && y >= self.min_y && y <= self.max_y
    }
    
    /// Get width of the bounding box
    pub fn width(&self) -> i32 {
        self.max_x - self.min_x + 1
    }
    
    /// Get height of the bounding box
    pub fn height(&self) -> i32 {
        self.max_y - self.min_y + 1
    }
    
    /// Get area of the bounding box
    pub fn area(&self) -> i32 {
        self.width() * self.height()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_vertex_creation() {
        let vertex = Vertex::new([1.0, 2.0, 3.0, 1.0], [0.5, 0.5, 0.5, 1.0]);
        
        assert_eq!(vertex.x(), 1.0);
        assert_eq!(vertex.y(), 2.0);
        assert_eq!(vertex.z(), 3.0);
        assert_eq!(vertex.w(), 1.0);
        assert_eq!(vertex.color(), [0.5, 0.5, 0.5, 1.0]);
    }
    
    #[test]
    fn test_vertex_perspective_divide() {
        let vertex = Vertex::new([2.0, 4.0, 6.0, 2.0], [1.0, 0.5, 0.25, 1.0]);
        let divided = vertex.perspective_divide();
        
        assert_eq!(divided.x(), 1.0);
        assert_eq!(divided.y(), 2.0);
        assert_eq!(divided.z(), 3.0);
        assert_eq!(divided.w(), 1.0);
    }
    
    #[test]
    fn test_screen_vertex_creation() {
        let vertex = ScreenVertex::new(100, 200, [1.0, 0.5, 0.25, 1.0]);
        
        assert_eq!(vertex.x(), 100);
        assert_eq!(vertex.y(), 200);
        assert_eq!(vertex.color_to_rgba8(), [255, 128, 64, 255]);
    }
    
    #[test]
    fn test_triangle_creation() {
        let v0 = ScreenVertex::new(0, 0, [1.0, 0.0, 0.0, 1.0]);
        let v1 = ScreenVertex::new(100, 0, [0.0, 1.0, 0.0, 1.0]);
        let v2 = ScreenVertex::new(50, 100, [0.0, 0.0, 1.0, 1.0]);
        
        let triangle = Triangle::new(v0, v1, v2);
        
        assert!(!triangle.is_degenerate());
        assert!(!triangle.is_back_facing());
        
        let bbox = triangle.bounding_box();
        assert_eq!(bbox.min_x, 0);
        assert_eq!(bbox.max_x, 100);
        assert_eq!(bbox.min_y, 0);
        assert_eq!(bbox.max_y, 100);
    }
    
    #[test]
    fn test_edge_functions() {
        let v0 = ScreenVertex::new(0, 0, [1.0, 0.0, 0.0, 1.0]);
        let v1 = ScreenVertex::new(100, 0, [0.0, 1.0, 0.0, 1.0]);
        let v2 = ScreenVertex::new(50, 100, [0.0, 0.0, 1.0, 1.0]);
        
        let edge_functions = EdgeFunctions::new(&v0, &v1, &v2);
        
        // Test point inside triangle
        assert!(edge_functions.point_inside(50, 50));
        
        // Test point outside triangle
        assert!(!edge_functions.point_inside(200, 200));
    }
    
    #[test]
    fn test_attribute_interpolation() {
        let v0 = ScreenVertex::new(0, 0, [1.0, 0.0, 0.0, 1.0]);
        let v1 = ScreenVertex::new(100, 0, [0.0, 1.0, 0.0, 1.0]);
        let v2 = ScreenVertex::new(50, 100, [0.0, 0.0, 1.0, 1.0]);
        
        let edge_functions = EdgeFunctions::new(&v0, &v1, &v2);
        let vertices = [v0, v1, v2];
        
        // Interpolate at center of triangle
        let attributes = edge_functions.interpolate_attributes(50, 50, &vertices);
        
        // Should be roughly the average of the three colors
        assert!((attributes[0] - 0.33).abs() < 0.2); // R
        assert!((attributes[1] - 0.33).abs() < 0.2); // G
        assert!((attributes[2] - 0.33).abs() < 0.2); // B
        assert_eq!(attributes[3], 1.0); // A
    }
} 