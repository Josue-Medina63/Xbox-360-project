# Windows PowerShell build script for Aurora360 homebrew
# This creates a simple test program without requiring the full libxenon toolchain

Write-Host "Building Aurora360 homebrew test program..." -ForegroundColor Green

# Check if we have a C compiler
try {
    $gccPath = Get-Command gcc -ErrorAction Stop
    Write-Host "Found gcc at: $($gccPath.Source)" -ForegroundColor Yellow
    
    # Try to build with gcc
    Write-Host "Attempting to build with gcc..." -ForegroundColor Yellow
    $buildArgs = @(
        "-Os", "-ffreestanding", "-fno-builtin", "-fno-exceptions", 
        "-fno-asynchronous-unwind-tables", "-fno-unwind-tables", 
        "-Wall", "-Wextra", "-Wno-unused-parameter", 
        "-m64", "-mcpu=powerpc64", "-mstrict-align",
        "-c", "src/homebrew/main.c", "-o", "src/homebrew/main.o"
    )
    
    & gcc @buildArgs
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Build successful! Created src/homebrew/main.o" -ForegroundColor Green
        Write-Host ""
        Write-Host "Note: This is just an object file. For a real XEX, you need the full libxenon toolchain." -ForegroundColor Yellow
        Write-Host ""
    } else {
        Write-Host "gcc build failed, falling back to emulator test program..." -ForegroundColor Red
    }
} catch {
    Write-Host "ERROR: gcc not found. Please install MinGW-w64 or Visual Studio Build Tools." -ForegroundColor Red
    Write-Host ""
    Write-Host "For now, we'll use the emulator's built-in test program." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Creating simple test program for emulator..." -ForegroundColor Green
Write-Host ""
Write-Host "The emulator will now run with its built-in test program." -ForegroundColor Cyan
Write-Host "This tests basic CPU functionality without requiring external files." -ForegroundColor Cyan
Write-Host ""
Write-Host "To run the emulator with this test:" -ForegroundColor White
Write-Host "  cargo run -- --headless" -ForegroundColor Yellow
Write-Host ""
Write-Host "To run with a real XEX file (when you have one):" -ForegroundColor White
Write-Host "  cargo run -- --xex path/to/your.xex" -ForegroundColor Yellow
Write-Host ""

Read-Host "Press Enter to continue" 