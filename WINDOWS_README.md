# Aurora360 - Windows Quick Start Guide

**No PowerPC toolchain required!** This guide shows you how to run the Aurora360 emulator on Windows without installing complex development tools.

## 🚀 **Quick Start (No Toolchain)**

### **Option 1: Run Built-in Test Program**
```powershell
# Run the emulator with its built-in test program
cargo run -- --headless

# This will:
# 1. Load a pre-generated PowerPC test program
# 2. Execute basic instructions (addi, add, ori, xori, etc.)
# 3. Show instruction disassembly
# 4. Run until completion or infinite loop
```

### **Option 2: Run with GUI (if available)**
```powershell
# Run with GUI (may not be fully implemented yet)
cargo run
```

## 🔧 **What the Built-in Test Program Does**

The emulator includes a **pre-generated PowerPC test program** that exercises:

- **Basic Arithmetic**: `addi`, `add` instructions
- **Logical Operations**: `ori`, `xori` instructions  
- **Bit Manipulation**: `rlwinm` (rotate and mask)
- **Comparisons**: `cmpwi` instruction
- **Branching**: `beq`, `b` instructions
- **System Calls**: `sc` instruction

## 📁 **File Structure**

```
Aurora360/
├── src/
│   ├── test_program.rs     # Test program generator
│   ├── cpu/mod.rs          # PowerPC CPU emulation
│   ├── memory/mod.rs       # Memory management
│   ├── kernel/mod.rs       # Kernel emulation
│   └── ...
├── build.bat               # Windows batch build script
├── build.ps1               # PowerShell build script
└── Makefile                # Unix/Linux build (requires toolchain)
```

## 🛠️ **Advanced: Building Real Homebrew**

If you want to build **real Xbox 360 homebrew**, you'll need:

### **Option 1: Install MinGW-w64**
```powershell
# Install via Chocolatey
choco install mingw

# Or download from: https://www.mingw-w64.org/
```

### **Option 2: Install Visual Studio Build Tools**
```powershell
# Download from: https://visualstudio.microsoft.com/downloads/
# Install "C++ build tools" workload
```

### **Option 3: Use WSL (Windows Subsystem for Linux)**
```bash
# Install WSL2, then use the Makefile
sudo apt update
sudo apt install build-essential
make
```

## 🎯 **Current Status**

✅ **What Works:**
- PowerPC CPU emulation (basic instructions)
- Memory management and permissions
- Test program execution
- Instruction tracing and debugging
- System call infrastructure

🚧 **What's Next:**
- Real XEX file loading
- More PowerPC instructions
- Graphics and audio emulation
- Performance optimization

## 🧪 **Testing the Emulator**

### **Run All Tests**
```powershell
cargo test
```

### **Run Specific Tests**
```powershell
# CPU tests only
cargo test cpu

# Memory tests only  
cargo test memory

# Kernel tests only
cargo test kernel
```

### **Run with Debug Logging**
```powershell
# Enable debug output
cargo run -- --debug --headless

# Enable verbose output
cargo run -- --verbose --headless
```

## 🔍 **Debugging Features**

The emulator includes several debugging features:

- **Instruction Tracing**: See every instruction executed
- **Register Dumps**: View CPU state at any time
- **Memory Inspection**: Check memory contents and permissions
- **Crash Analysis**: Detailed crash information with trace history

## 📚 **Understanding the Output**

When you run the emulator, you'll see:

```
🧪 Loading test program...
✅ Test program loaded at 0x80000000
📋 Program size: 12 instructions

=== Aurora360 Test Program Disassembly ===
Address    Instruction  Description
--------   -----------  -----------
0x80000000  0x38600005  addis r3, r0, 5
0x80000004  0x38800003  addis r4, r0, 3
0x80000008  0x7CA32014  add r5, r3, r4
...
```

## 🚨 **Troubleshooting**

### **"cc command not found"**
- This is expected on Windows without a C compiler
- Use the built-in test program instead: `cargo run -- --headless`

### **"Permission denied"**
- Run PowerShell as Administrator
- Or use the built-in test program

### **"Build failed"**
- Make sure you have Rust installed: `rustup install stable`
- Update Rust: `rustup update`
- Clean and rebuild: `cargo clean && cargo build`

## 🎮 **What's Next?**

1. **Run the built-in test program** to see the emulator in action
2. **Explore the code** to understand how it works
3. **Add more PowerPC instructions** as needed
4. **Implement real XEX loading** when you have the toolchain
5. **Contribute improvements** to make it better

## 🤝 **Getting Help**

- **Check the logs**: Use `--debug` or `--verbose` flags
- **Run tests**: `cargo test` to verify everything works
- **Read the code**: The source is well-documented
- **Ask questions**: This is a learning project!

---

**Remember**: You don't need the full Xbox 360 development toolchain to get started. The built-in test program gives you everything you need to see the emulator working! 🚀 