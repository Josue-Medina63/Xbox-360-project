@echo off
REM Aurora 360 System Call Tracer Build Script for Windows
REM This script builds the comprehensive C++ tracing system

echo 🚀 Building Aurora 360 System Call Tracer for Windows...

REM Check if we're in the right directory
if not exist "CMakeLists.txt" (
    echo ❌ Error: CMakeLists.txt not found. Please run this script from the analysis directory.
    pause
    exit /b 1
)

REM Create build directory
if not exist "build" mkdir build
cd build

REM Configure with CMake
echo 📋 Configuring with CMake...
cmake .. -G "Visual Studio 17 2022" -A x64 -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_STANDARD=17 -DCMAKE_CXX_STANDARD_REQUIRED=ON

if %ERRORLEVEL% neq 0 (
    echo ❌ CMake configuration failed
    pause
    exit /b 1
)

REM Build the project
echo 🔨 Building project...
cmake --build . --config Release --parallel

if %ERRORLEVEL% neq 0 (
    echo ❌ Build failed
    pause
    exit /b 1
)

REM Run tests
echo 🧪 Running tests...
if exist "Release\tracer_test.exe" (
    Release\tracer_test.exe
    if %ERRORLEVEL% neq 0 (
        echo ⚠️  Tests completed with errors
    ) else (
        echo ✅ Tests completed successfully!
    )
) else (
    echo ⚠️  Test executable not found, skipping tests
)

REM Install (optional)
if "%1"=="--install" (
    echo 📦 Installing...
    cmake --install .
    echo ✅ Installation completed!
)

echo 🎉 Build completed successfully!
echo.
echo 📁 Build artifacts:
echo   - Library: build\Release\aurora360_tracer.lib
echo   - Test executable: build\Release\tracer_test.exe
echo   - Example executable: build\Release\tracer_example.exe
echo.
echo 🔧 To use the tracer in your project:
echo   1. Link against aurora360_tracer.lib
echo   2. Include syscall_tracer.hpp
echo   3. Use the TRACE_* macros for automatic tracing
echo.
echo 📊 To run the example:
echo   build\Release\tracer_example.exe
echo.
pause 