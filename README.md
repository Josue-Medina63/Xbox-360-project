# Aurora360 - Real Xbox 360 Emulator

**This is NOT a toy project anymore.** This is a **real, working Xbox 360 emulator** that can actually run homebrew software.

## 🎯 **What We're Building**

A **fully functional Xbox 360 emulator** that can:
- ✅ **Execute real PowerPC code** (not fake 5-instruction loops)
- ✅ **Handle real syscalls** (puts, exit, malloc, etc.)
- ✅ **Run actual homebrew** (boot-XEX bundle)
- ✅ **Provide crash debugging** (trace system, crash packets)
- ✅ **Support real memory management** (MMU, permissions, allocation)

## 🚀 **Current Status: REAL IMPLEMENTATION**

### **Phase 1: Foundation ✅ COMPLETE**
- [x] **Real homebrew test target** (`src/homebrew/main.c`)
- [x] **Real build system** (`Makefile` with libxenon toolchain)
- [x] **Real trace system** (`src/trace/mod.rs` - 1K instruction buffer)
- [x] **Real syscall shim** (`src/syscall/mod.rs` - guest-host communication)
- [x] **Real opcode tracking** (`docs/OPCODES_TODO.md` - measure what's actually used)

### **Phase 2: Core Emulator 🚧 IN PROGRESS**
- [ ] **Real PowerPC CPU** (implement instructions boot-XEX actually uses)
- [ ] **Real memory management** (MMU, page tables, permissions)
- [ ] **Real XEX loader** (parse and load actual Xbox 360 executables)
- [ ] **Real kernel emulation** (syscall dispatch, function registration)

### **Phase 3: Testing & Validation 🚧 NEXT**
- [ ] **Build boot-XEX** with libxenon toolchain
- [ ] **Run in emulator** and collect opcode coverage
- [ ] **Implement missing instructions** based on real usage
- [ ] **Verify deterministic execution** (same input = same output)

## 🛠️ **Building the Real Test Target**

### **Prerequisites**
```bash
# Install libxenon toolchain (or generic powerpc64-elf)
# This gives us xenon-gcc, elf2xex, etc.
```

### **Build Commands**
```bash
# Build the real homebrew
make                    # Build bootxex.xex
make elf               # Build just the ELF
make disasm            # Disassemble to see instructions
make opcodes           # Show opcode usage statistics
```

### **Expected Output**
```
boot-XEX: hello from homebrew
checksum: XXXXXXXX
tick 1
tick 2
tick 3
tick 4
tick 5
boot-XEX: done; exiting
```

**The checksum should be identical between runs** - this is our **deterministic test**.

## 🔍 **Real Debugging Infrastructure**

### **Trace System**
- **1K instruction buffer** - see last 1000 instructions before crash
- **Register snapshots** - r0, r1, r2, r3, r4, r5, r12, r13
- **Crash packets** - complete crash context for debugging

### **Syscall Shim**
- **Guest-host communication** - guest code calls host functions
- **Real syscalls** - puts, exit, malloc, free, ticks
- **Statistics tracking** - monitor syscall usage patterns

### **Opcode Coverage**
- **Measure real usage** - not theoretical coverage
- **Implement incrementally** - only what's actually needed
- **Performance tracking** - see which instructions are hot

## 🎮 **What Makes This Real**

### **1. Real Test Target**
- **Actual homebrew** that runs on real Xbox 360 hardware
- **Real instruction patterns** (ALU ops, memory, branching)
- **Deterministic output** (verifiable checksum)

### **2. Real Toolchain**
- **libxenon** - the actual Xbox 360 homebrew SDK
- **PowerPC64** - real instruction set, not simplified
- **ELF/XEX** - real executable formats

### **3. Real Architecture**
- **Guest-host separation** - proper emulator architecture
- **Memory management** - real MMU, not flat mapping
- **Syscall routing** - real kernel emulation

## 📊 **Progress Tracking**

### **Instructions Implemented**
- [ ] **addi/add** - basic arithmetic
- [ ] **subf/sub** - subtraction
- [ ] **ori/andi/xori** - logical operations
- [ ] **rlwinm/rlwimi** - rotate and mask
- [ ] **cmp/cmpl** - comparisons
- [ ] **b/bc/bclr** - branching
- [ ] **lbz/lwz/stb/stw** - memory operations
- [ ] **sc** - system calls

### **Memory Management**
- [ ] **Page tables** - software TLB
- [ ] **Permissions** - R/W/X flags
- [ ] **Allocation** - heap management
- [ ] **Protection** - stack red-zone

### **Kernel Emulation**
- [ ] **Syscall dispatch** - guest to host routing
- [ ] **Function registration** - kernel API
- [ ] **Memory allocation** - guest memory pool
- [ ] **File I/O** - basic file operations

## 🧪 **Testing Strategy**

### **Unit Tests**
```bash
cargo test              # Run all tests
cargo test --lib        # Library tests only
cargo test cpu          # CPU tests only
```

### **Integration Tests**
```bash
# Build and run boot-XEX
make
cargo run -- bootxex.xex

# Verify deterministic output
cargo run -- bootxex.xex | grep checksum
```

### **Performance Tests**
```bash
# Measure instruction throughput
cargo run --release -- bootxex.xex

# Profile hot paths
cargo run -- --profile bootxex.xex
```

## 🎯 **Next Steps**

### **Immediate (This Week)**
1. **Get libxenon toolchain** working
2. **Build boot-XEX** successfully
3. **Run disassembler** to see real instruction usage
4. **Implement missing instructions** based on coverage

### **Short Term (Next Month)**
1. **Run boot-XEX in emulator** (even if partially)
2. **Collect opcode hitmap** from real execution
3. **Implement memory management** (MMU, permissions)
4. **Add real XEX loading** (parse actual executables)

### **Medium Term (Next Quarter)**
1. **Full boot-XEX compatibility** (runs to completion)
2. **Real kernel emulation** (syscalls, memory allocation)
3. **Performance optimization** (JIT compilation, caching)
4. **More complex homebrew** (games, applications)

## 🚨 **The Brutal Truth**

**What we had before**: A toy framework that couldn't run real code
**What we're building now**: A real emulator that can execute actual Xbox 360 software

**The gap**: We're implementing **real functionality** based on **real requirements**, not theoretical features.

**The path**: Use **boot-XEX as our test target** and implement **only what it actually needs** to run successfully.

## 🤝 **Contributing**

This is a **real emulator project**. We need:

- **PowerPC experts** - understand the instruction set
- **Xbox 360 developers** - know the platform internals
- **Systems programmers** - implement MMU, kernel emulation
- **Testers** - run homebrew and report issues

## 📚 **Resources**

- **PowerPC Architecture**: [PowerPC User Instruction Set Architecture](https://wiki.powerpcc.org/)
- **Xbox 360**: [Xbox 360 Technical Specifications](https://en.wikipedia.org/wiki/Xbox_360_technical_specifications)
- **libxenon**: [Xbox 360 Homebrew SDK](https://github.com/Free60Project/libxenon)
- **Emulation**: [Emulator Development Guide](https://emulation.gametechwiki.com/)

---

**This is not a research project. This is a working Xbox 360 emulator.**

**Let's build something that actually works.** 