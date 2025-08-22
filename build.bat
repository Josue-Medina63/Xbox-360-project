@echo off
REM Windows build script for Aurora360 homebrew
REM This creates a simple test program without requiring the full libxenon toolchain

echo Building Aurora360 homebrew test program...

REM Check if we have a C compiler
where gcc >nul 2>&1
if %errorlevel% neq 0 (
    echo ERROR: gcc not found. Please install MinGW-w64 or Visual Studio Build Tools.
    echo.
    echo For now, we'll create a simple test program using our emulator's built-in test.
    echo.
    goto :create_test
)

REM Try to build with gcc (if available)
echo Found gcc, attempting to build...
gcc -Os -ffreestanding -fno-builtin -fno-exceptions -fno-asynchronous-unwind-tables -fno-unwind-tables -Wall -Wextra -Wno-unused-parameter -m64 -mcpu=powerpc64 -mstrict-align -c src/homebrew/main.c -o src/homebrew/main.o
if %errorlevel% neq 0 (
    echo gcc build failed, falling back to emulator test program...
    goto :create_test
)

echo Build successful! Created src/homebrew/main.o
echo.
echo Note: This is just an object file. For a real XEX, you need the full libxenon toolchain.
echo.

:create_test
echo Creating simple test program for emulator...
echo.
echo The emulator will now run with its built-in test program.
echo This tests basic CPU functionality without requiring external files.
echo.
echo To run the emulator with this test:
echo   cargo run -- --headless
echo.
echo To run with a real XEX file (when you have one):
echo   cargo run -- --xex path/to/your.xex
echo.

pause 