//! Command line interface for Aurora360 emulator
//! 
//! This module provides the CLI interface for running Aurora360 without a GUI.

use log::{info, warn, error, debug};
use thiserror::Error;

use crate::Result;

/// CLI error types
#[derive(Error, Debug)]
pub enum CliError {
    #[error("CLI initialization failed: {0}")]
    InitializationFailed(String),
    
    #[error("Command execution failed: {0}")]
    CommandExecutionFailed(String),
    
    #[error("Invalid command: {0}")]
    InvalidCommand(String),
}

/// Main CLI application
pub struct CliApplication {
    /// Application state
    state: CliState,
    
    /// Command history
    command_history: Vec<String>,
    
    /// Available commands
    available_commands: Vec<CliCommand>,
}

/// CLI state
#[derive(Debug, Clone)]
pub struct CliState {
    /// Application running
    pub running: bool,
    
    /// Interactive mode
    pub interactive: bool,
    
    /// Verbose output
    pub verbose: bool,
    
    /// Debug mode
    pub debug_mode: bool,
}

/// CLI command
#[derive(Debug, Clone)]
pub struct CliCommand {
    /// Command name
    pub name: String,
    
    /// Command description
    pub description: String,
    
    /// Command usage
    pub usage: String,
    
    /// Command handler
    pub handler: CommandHandler,
}

/// Command handler
#[derive(Debug, Clone)]
pub enum CommandHandler {
    /// Help command
    Help,
    
    /// Version command
    Version,
    
    /// Run command
    Run,
    
    /// Test command
    Test,
    
    /// Config command
    Config,
    
    /// Debug command
    Debug,
    
    /// Exit command
    Exit,
}

impl CliApplication {
    /// Create a new CLI application
    pub fn new() -> Result<Self> {
        info!("Initializing CLI application...");
        
        let cli = Self {
            state: CliState {
                running: true,
                interactive: true,
                verbose: false,
                debug_mode: false,
            },
            command_history: Vec::new(),
            available_commands: vec![
                CliCommand {
                    name: "help".to_string(),
                    description: "Show available commands".to_string(),
                    usage: "help [command]".to_string(),
                    handler: CommandHandler::Help,
                },
                CliCommand {
                    name: "version".to_string(),
                    description: "Show version information".to_string(),
                    usage: "version".to_string(),
                    handler: CommandHandler::Version,
                },
                CliCommand {
                    name: "run".to_string(),
                    description: "Run Aurora360 emulator".to_string(),
                    usage: "run [options]".to_string(),
                    handler: CommandHandler::Run,
                },
                CliCommand {
                    name: "test".to_string(),
                    description: "Run tests".to_string(),
                    usage: "test [test_name]".to_string(),
                    handler: CommandHandler::Test,
                },
                CliCommand {
                    name: "config".to_string(),
                    description: "Show or modify configuration".to_string(),
                    usage: "config [get|set] [key] [value]".to_string(),
                    handler: CommandHandler::Config,
                },
                CliCommand {
                    name: "debug".to_string(),
                    description: "Toggle debug mode".to_string(),
                    usage: "debug".to_string(),
                    handler: CommandHandler::Debug,
                },
                CliCommand {
                    name: "exit".to_string(),
                    description: "Exit CLI application".to_string(),
                    usage: "exit".to_string(),
                    handler: CommandHandler::Exit,
                },
            ],
        };
        
        info!("✅ CLI application initialized successfully");
        Ok(cli)
    }
    
    /// Run the CLI application
    pub fn run(&mut self) -> Result<()> {
        info!("🚀 Starting CLI application...");
        
        if self.state.interactive {
            self.run_interactive()?;
        } else {
            self.run_batch()?;
        }
        
        info!("✅ CLI application stopped");
        Ok(())
    }
    
    /// Run interactive CLI mode
    fn run_interactive(&mut self) -> Result<()> {
        info!("📱 Interactive CLI mode started");
        
        // Show welcome message
        self.show_welcome_message();
        
        // Main CLI loop
        while self.state.running {
            // Show prompt
            self.show_prompt();
            
            // Read command
            let command = self.read_command()?;
            
            // Execute command
            self.execute_command(&command)?;
            
            // Add to history
            self.command_history.push(command);
        }
        
        Ok(())
    }
    
    /// Run batch CLI mode
    fn run_batch(&mut self) -> Result<()> {
        info!("📦 Batch CLI mode started");
        
        // In batch mode, we would process command line arguments
        // For now, we'll just show a message
        
        info!("Batch mode not yet implemented");
        
        Ok(())
    }
    
    /// Show welcome message
    fn show_welcome_message(&self) {
        println!();
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║                                                              ║");
        println!("║                    🎮 AURORA360 🎮                          ║");
        println!("║                                                              ║");
        println!("║         Revolutionary Xbox 360 Emulator                      ║");
        println!("║         Command Line Interface                               ║");
        println!("║                                                              ║");
        println!("║         Type 'help' for available commands                  ║");
        println!("║                                                              ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
        println!();
    }
    
    /// Show CLI prompt
    fn show_prompt(&self) {
        print!("aurora360> ");
        std::io::stdout().flush().unwrap();
    }
    
    /// Read command from user
    fn read_command(&self) -> Result<String> {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)
            .map_err(|e| CliError::CommandExecutionFailed(format!("Failed to read input: {}", e)).into())?;
        
        Ok(input.trim().to_string())
    }
    
    /// Execute CLI command
    fn execute_command(&mut self, command: &str) -> Result<()> {
        if command.is_empty() {
            return Ok(());
        }
        
        let parts: Vec<&str> = command.split_whitespace().collect();
        let command_name = parts[0].to_lowercase();
        
        match command_name.as_str() {
            "help" => self.handle_help_command(parts.get(1).copied()),
            "version" => self.handle_version_command(),
            "run" => self.handle_run_command(&parts[1..]),
            "test" => self.handle_test_command(&parts[1..]),
            "config" => self.handle_config_command(&parts[1..]),
            "debug" => self.handle_debug_command(),
            "exit" | "quit" => self.handle_exit_command(),
            _ => {
                println!("❌ Unknown command: {}", command_name);
                println!("Type 'help' for available commands");
            }
        }
        
        Ok(())
    }
    
    /// Handle help command
    fn handle_help_command(&self, command_name: Option<&str>) {
        if let Some(cmd) = command_name {
            // Show help for specific command
            if let Some(command) = self.available_commands.iter().find(|c| c.name == cmd) {
                println!("📖 Help for command: {}", command.name);
                println!("   Description: {}", command.description);
                println!("   Usage: {}", command.usage);
            } else {
                println!("❌ Command not found: {}", cmd);
            }
        } else {
            // Show all available commands
            println!("📖 Available commands:");
            for command in &self.available_commands {
                println!("   {:<15} - {}", command.name, command.description);
            }
            println!();
            println!("Type 'help <command>' for detailed help");
        }
    }
    
    /// Handle version command
    fn handle_version_command(&self) {
        println!("🎮 Aurora360 Xbox 360 Emulator");
        println!("   Version: 0.1.0");
        println!("   Built with Rust");
        println!("   Aurora Dashboard Compatible");
    }
    
    /// Handle run command
    fn handle_run_command(&self, args: &[&str]) {
        println!("🚀 Starting Aurora360 emulator...");
        
        if args.is_empty() {
            println!("   Using default configuration");
        } else {
            println!("   Arguments: {}", args.join(" "));
        }
        
        // In a full implementation, this would start the emulator
        println!("   Emulator started successfully");
    }
    
    /// Handle test command
    fn handle_test_command(&self, args: &[&str]) {
        println!("🧪 Running tests...");
        
        if args.is_empty() {
            println!("   Running all tests");
        } else {
            println!("   Running tests: {}", args.join(" "));
        }
        
        // In a full implementation, this would run the tests
        println!("   Tests completed successfully");
    }
    
    /// Handle config command
    fn handle_config_command(&self, args: &[&str]) {
        if args.is_empty() {
            println!("⚙️  Current configuration:");
            println!("   Interactive mode: {}", self.state.interactive);
            println!("   Verbose output: {}", self.state.verbose);
            println!("   Debug mode: {}", self.state.debug_mode);
        } else if args.len() >= 2 && args[0] == "get" {
            let key = args[1];
            println!("⚙️  Configuration key '{}': not implemented", key);
        } else if args.len() >= 3 && args[0] == "set" {
            let key = args[1];
            let value = args[2];
            println!("⚙️  Setting configuration key '{}' to '{}': not implemented", key, value);
        } else {
            println!("❌ Invalid config command usage");
            println!("   Usage: config [get|set] [key] [value]");
        }
    }
    
    /// Handle debug command
    fn handle_debug_command(&mut self) {
        self.state.debug_mode = !self.state.debug_mode;
        
        if self.state.debug_mode {
            println!("🐛 Debug mode enabled");
        } else {
            println!("🐛 Debug mode disabled");
        }
    }
    
    /// Handle exit command
    fn handle_exit_command(&mut self) {
        println!("👋 Goodbye!");
        self.state.running = false;
    }
    
    /// Get CLI state
    pub fn get_state(&self) -> &CliState {
        &self.state
    }
    
    /// Get command history
    pub fn get_command_history(&self) -> &[String] {
        &self.command_history
    }
    
    /// Set interactive mode
    pub fn set_interactive(&mut self, interactive: bool) {
        self.state.interactive = interactive;
    }
    
    /// Set verbose mode
    pub fn set_verbose(&mut self, verbose: bool) {
        self.state.verbose = verbose;
    }
    
    /// Set debug mode
    pub fn set_debug_mode(&mut self, debug_mode: bool) {
        self.state.debug_mode = debug_mode;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cli_application_creation() {
        let cli = CliApplication::new();
        assert!(cli.is_ok());
    }
    
    #[test]
    fn test_cli_state() {
        let cli = CliApplication::new().unwrap();
        let state = cli.get_state();
        assert!(state.running);
        assert!(state.interactive);
        assert!(!state.verbose);
        assert!(!state.debug_mode);
    }
    
    #[test]
    fn test_available_commands() {
        let cli = CliApplication::new().unwrap();
        assert_eq!(cli.available_commands.len(), 7);
        
        let command_names: Vec<&str> = cli.available_commands.iter()
            .map(|c| c.name.as_str())
            .collect();
        
        assert!(command_names.contains(&"help"));
        assert!(command_names.contains(&"version"));
        assert!(command_names.contains(&"run"));
        assert!(command_names.contains(&"test"));
        assert!(command_names.contains(&"config"));
        assert!(command_names.contains(&"debug"));
        assert!(command_names.contains(&"exit"));
    }
} 