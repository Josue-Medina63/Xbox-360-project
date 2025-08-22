//! Aurora360 - Xbox 360 emulator main entry point
//! 
//! Simple, focused emulator that actually works.

use clap::Parser;
use log::{info, error, warn, LevelFilter};
use env_logger::Env;

use aurora360::{
    emulator::Emulator,
    Result,
};

/// Command line arguments - simplified and practical
#[derive(Parser, Debug)]
#[command(
    name = "aurora360",
    about = "Xbox 360 emulator for Aurora Dashboard",
    version,
    long_about = "Aurora360 is a practical Xbox 360 emulator focused on running Aurora Dashboard."
)]
struct Args {
    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
    
    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,
    
    /// XEX file to load and run
    #[arg(short, long)]
    xex: Option<String>,
    
    /// Run in headless mode (no GUI)
    #[arg(long)]
    headless: bool,
    
    /// Enable performance monitoring
    #[arg(long)]
    performance: bool,
}

fn main() -> Result<()> {
    // Parse command line arguments
    let args = Args::parse();
    
    // Setup logging
    setup_logging(args.debug, args.verbose)?;
    
    // Display startup banner
    display_startup_banner();
    
    info!("🚀 Starting Aurora360 emulator...");
    
    // Create emulator instance
    let mut emulator = Emulator::new()?;
    
    // Load XEX if specified, otherwise load test program
    if let Some(xex_path) = args.xex {
        info!("📁 Loading XEX file: {}", xex_path);
        emulator.load_xex(&xex_path)?;
    } else {
        info!("🧪 No XEX specified, loading test program");
        emulator.load_test_program()?;
    }
    
    // Start the emulator
    emulator.start()?;
    
    info!("✅ Aurora360 emulator started successfully");
    
    // Main emulator loop
    if args.headless {
        run_headless_mode(&mut emulator)?;
    } else {
        run_gui_mode(&mut emulator)?;
    }
    
    // Stop the emulator
    emulator.stop()?;
    
    info!("✅ Aurora360 emulator stopped successfully");
    
    Ok(())
}

/// Setup logging based on command line arguments
fn setup_logging(debug: bool, verbose: bool) -> Result<()> {
    let log_level = if verbose {
        LevelFilter::Trace
    } else if debug {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    
    env_logger::Builder::from_env(Env::default().default_filter_or(log_level.to_string()))
        .format_timestamp_millis()
        .init();
    
    Ok(())
}

/// Display the Aurora360 startup banner
fn display_startup_banner() {
    println!();
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                                                              ║");
    println!("║                    🎮 AURORA360 🎮                          ║");
    println!("║                                                              ║");
    println!("║         Xbox 360 Emulator for Aurora Dashboard              ║");
    println!("║                                                              ║");
    println!("║         Built with Rust - Focused on Functionality          ║");
    println!("║                                                              ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
}

/// Run emulator in headless mode
fn run_headless_mode(emulator: &mut Emulator) -> Result<()> {
    info!("🖥️  Running in headless mode");
    
    let mut running = true;
    let mut step_count = 0;
    
    while running {
        // Execute one step
        emulator.step()?;
        step_count += 1;
        
        // Log progress every 1000 steps
        if step_count % 1000 == 0 {
            info!("📊 Executed {} steps", step_count);
        }
        
        // Check if we should continue
        match emulator.state() {
            aurora360::emulator::EmulatorState::Running => {
                // Continue running
            },
            aurora360::emulator::EmulatorState::Paused => {
                // Emulator is paused, wait a bit
                std::thread::sleep(std::time::Duration::from_millis(100));
            },
            aurora360::emulator::EmulatorState::Stopped => {
                info!("🛑 Emulator stopped");
                running = false;
            },
            aurora360::emulator::EmulatorState::Error => {
                error!("❌ Emulator encountered an error");
                running = false;
            },
            _ => {
                // Other states, continue
            }
        }
        
        // Small delay to prevent overwhelming the system
        std::thread::sleep(std::time::Duration::from_millis(16)); // ~60 FPS
    }
    
    info!("✅ Headless mode completed after {} steps", step_count);
    Ok(())
}

/// Run emulator in GUI mode
fn run_gui_mode(emulator: &mut Emulator) -> Result<()> {
    info!("🖥️  Running in GUI mode");
    
    // For now, we'll just run in headless mode
    // GUI implementation will come later
    warn!("⚠️  GUI mode not yet implemented, falling back to headless mode");
    run_headless_mode(emulator)?;
    
    Ok(())
} 