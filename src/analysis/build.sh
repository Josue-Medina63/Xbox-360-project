#!/bin/bash

# Aurora 360 System Call Tracer Build Script
# This script builds the comprehensive C++ tracing system

set -e

echo "🚀 Building Aurora 360 System Call Tracer..."

# Check if we're in the right directory
if [ ! -f "CMakeLists.txt" ]; then
    echo "❌ Error: CMakeLists.txt not found. Please run this script from the analysis directory."
    exit 1
fi

# Create build directory
mkdir -p build
cd build

# Configure with CMake
echo "📋 Configuring with CMake..."
cmake .. \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_CXX_STANDARD=17 \
    -DCMAKE_CXX_STANDARD_REQUIRED=ON \
    -DCMAKE_EXPORT_COMPILE_COMMANDS=ON

# Build the project
echo "🔨 Building project..."
cmake --build . --config Release -j$(nproc)

# Run tests
echo "🧪 Running tests..."
if [ -f "tracer_test" ]; then
    ./tracer_test
    echo "✅ Tests completed successfully!"
else
    echo "⚠️  Test executable not found, skipping tests"
fi

# Install (optional)
if [ "$1" = "--install" ]; then
    echo "📦 Installing..."
    sudo cmake --install .
    echo "✅ Installation completed!"
fi

echo "🎉 Build completed successfully!"
echo ""
echo "📁 Build artifacts:"
echo "  - Library: build/libaurora360_tracer.a"
echo "  - Test executable: build/tracer_test"
echo "  - Example executable: build/tracer_example"
echo ""
echo "🔧 To use the tracer in your project:"
echo "  1. Link against libaurora360_tracer.a"
echo "  2. Include syscall_tracer.hpp"
echo "  3. Use the TRACE_* macros for automatic tracing"
echo ""
echo "📊 To run the example:"
echo "  ./build/tracer_example" 