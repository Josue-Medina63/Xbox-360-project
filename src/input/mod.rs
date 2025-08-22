//! Xbox 360 input handling - simplified and functional

use anyhow::Result;
use log::{debug, info, warn};

/// Xbox 360 controller state
#[derive(Debug, Clone)]
pub struct ControllerState {
    pub connected: bool,
    pub buttons: ButtonState,
    pub left_stick: StickState,
    pub right_stick: StickState,
    pub triggers: TriggerState,
    pub vibration: VibrationState,
}

/// Button state
#[derive(Debug, Clone)]
pub struct ButtonState {
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub start: bool,
    pub back: bool,
    pub left_shoulder: bool,
    pub right_shoulder: bool,
    pub left_stick: bool,
    pub right_stick: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
}

/// Analog stick state
#[derive(Debug, Clone)]
pub struct StickState {
    pub x: f32, // -1.0 to 1.0
    pub y: f32, // -1.0 to 1.0
}

/// Trigger state
#[derive(Debug, Clone)]
pub struct TriggerState {
    pub left: f32,  // 0.0 to 1.0
    pub right: f32, // 0.0 to 1.0
}

/// Vibration state
#[derive(Debug, Clone)]
pub struct VibrationState {
    pub left_motor: f32,  // 0.0 to 1.0
    pub right_motor: f32, // 0.0 to 1.0
}

/// Input manager
pub struct InputManager {
    pub controllers: Vec<ControllerState>,
    pub keyboard_state: KeyboardState,
    pub mouse_state: MouseState,
}

/// Keyboard state
#[derive(Debug, Clone)]
pub struct KeyboardState {
    pub keys: [bool; 256], // Simple key array
}

/// Mouse state
#[derive(Debug, Clone)]
pub struct MouseState {
    pub x: i32,
    pub y: i32,
    pub left_button: bool,
    pub right_button: bool,
    pub middle_button: bool,
    pub wheel: i32,
}

impl Default for ButtonState {
    fn default() -> Self {
        Self {
            a: false,
            b: false,
            x: false,
            y: false,
            start: false,
            back: false,
            left_shoulder: false,
            right_shoulder: false,
            left_stick: false,
            right_stick: false,
            dpad_up: false,
            dpad_down: false,
            dpad_left: false,
            dpad_right: false,
        }
    }
}

impl Default for StickState {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

impl Default for TriggerState {
    fn default() -> Self {
        Self {
            left: 0.0,
            right: 0.0,
        }
    }
}

impl Default for VibrationState {
    fn default() -> Self {
        Self {
            left_motor: 0.0,
            right_motor: 0.0,
        }
    }
}

impl Default for ControllerState {
    fn default() -> Self {
        Self {
            connected: false,
            buttons: ButtonState::default(),
            left_stick: StickState::default(),
            right_stick: StickState::default(),
            triggers: TriggerState::default(),
            vibration: VibrationState::default(),
        }
    }
}

impl Default for KeyboardState {
    fn default() -> Self {
        Self {
            keys: [false; 256],
        }
    }
}

impl Default for MouseState {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            left_button: false,
            right_button: false,
            middle_button: false,
            wheel: 0,
        }
    }
}

impl InputManager {
    /// Create a new input manager
    pub fn new() -> Self {
        info!("🎮 Initializing input manager...");
        
        let mut manager = Self {
            controllers: Vec::new(),
            keyboard_state: KeyboardState::default(),
            mouse_state: MouseState::default(),
        };
        
        // Initialize with 4 controller slots
        for i in 0..4 {
            let mut controller = ControllerState::default();
            controller.connected = i == 0; // Only first controller connected by default
            manager.controllers.push(controller);
        }
        
        info!("✅ Input manager initialized with {} controller slots", manager.controllers.len());
        manager
    }
    
    /// Update input state (called each frame)
    pub fn update(&mut self) -> Result<()> {
        // In a real implementation, this would:
        // 1. Poll connected controllers
        // 2. Update keyboard state
        // 3. Update mouse state
        // 4. Handle input events
        
        // For now, just simulate some basic input
        self.simulate_input();
        
        Ok(())
    }
    
    /// Get controller state by index
    pub fn get_controller(&self, index: usize) -> Option<&ControllerState> {
        self.controllers.get(index)
    }
    
    /// Get controller state by index (mutable)
    pub fn get_controller_mut(&mut self, index: usize) -> Option<&mut ControllerState> {
        self.controllers.get_mut(index)
    }
    
    /// Check if a key is pressed
    pub fn is_key_pressed(&self, key_code: u8) -> bool {
        self.keyboard_state.keys[key_code as usize]
    }
    
    /// Check if a mouse button is pressed
    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        match button {
            MouseButton::Left => self.mouse_state.left_button,
            MouseButton::Right => self.mouse_state.right_button,
            MouseButton::Middle => self.mouse_state.middle_button,
        }
    }
    
    /// Get mouse position
    pub fn get_mouse_position(&self) -> (i32, i32) {
        (self.mouse_state.x, self.mouse_state.y)
    }
    
    /// Set vibration for a controller
    pub fn set_vibration(&mut self, controller_index: usize, left_motor: f32, right_motor: f32) -> Result<()> {
        if let Some(controller) = self.get_controller_mut(controller_index) {
            controller.vibration.left_motor = left_motor.clamp(0.0, 1.0);
            controller.vibration.right_motor = right_motor.clamp(0.0, 1.0);
            debug!("🎮 Controller {} vibration: L={:.2}, R={:.2}", controller_index, left_motor, right_motor);
        }
        Ok(())
    }
    
    /// Simulate basic input for testing
    fn simulate_input(&mut self) {
        // Simulate some basic controller input
        if let Some(controller) = self.get_controller_mut(0) {
            if controller.connected {
                // Simulate some button presses
                controller.buttons.a = true; // A button always pressed for testing
                
                // Simulate some stick movement
                controller.left_stick.x = 0.5;
                controller.left_stick.y = -0.3;
                
                // Simulate some trigger input
                controller.triggers.right = 0.7;
            }
        }
        
        // Simulate some keyboard input
        self.keyboard_state.keys[b'W' as usize] = true; // W key always pressed for testing
        
        // Simulate some mouse input
        self.mouse_state.x += 1;
        self.mouse_state.y += 1;
    }
}

/// Mouse button types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Key codes (simplified)
pub mod key_codes {
    pub const W: u8 = b'W';
    pub const A: u8 = b'A';
    pub const S: u8 = b'S';
    pub const D: u8 = b'D';
    pub const SPACE: u8 = b' ';
    pub const ENTER: u8 = 13;
    pub const ESCAPE: u8 = 27;
    pub const SHIFT: u8 = 16;
    pub const CTRL: u8 = 17;
    pub const ALT: u8 = 18;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_manager_creation() {
        let manager = InputManager::new();
        assert_eq!(manager.controllers.len(), 4);
        assert!(manager.controllers[0].connected);
        assert!(!manager.controllers[1].connected);
    }
    
    #[test]
    fn test_controller_access() {
        let mut manager = InputManager::new();
        
        // Test getting controller
        let controller = manager.get_controller(0);
        assert!(controller.is_some());
        assert!(controller.unwrap().connected);
        
        // Test getting non-existent controller
        let controller = manager.get_controller(10);
        assert!(controller.is_none());
    }
    
    #[test]
    fn test_vibration_setting() {
        let mut manager = InputManager::new();
        
        // Set vibration
        let result = manager.set_vibration(0, 0.5, 0.8);
        assert!(result.is_ok());
        
        // Check vibration was set
        let controller = manager.get_controller(0).unwrap();
        assert_eq!(controller.vibration.left_motor, 0.5);
        assert_eq!(controller.vibration.right_motor, 0.8);
    }
} 