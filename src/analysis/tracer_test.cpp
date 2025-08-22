#include "syscall_tracer.hpp"
#include <iostream>
#include <thread>
#include <chrono>
#include <random>
#include <cassert>

using namespace Aurora360;

// Mock CPU and Memory classes for testing
class MockPowerPCCpu {
public:
    uint32_t gpr[32] = {0};
    uint32_t pc = 0x1000;
    uint32_t lr = 0x2000;
    uint32_t ctr = 0x3000;
    
    MockPowerPCCpu() {
        for (int i = 0; i < 32; ++i) {
            gpr[i] = 0x1000 + i * 0x100;
        }
    }
};

class MockMemoryManager {
public:
    uint64_t allocated = 0;
    uint64_t freed = 0;
    
    void allocate(size_t size) { allocated += size; }
    void free(size_t size) { freed += size; }
};

// Test callback functions
void test_monitoring_callback(const SyscallTraceEntry& entry) {
    std::cout << "🔍 Monitoring callback: " << entry.syscall_name 
              << " took " << entry.execution_time.count() << " ns" << std::endl;
}

void test_performance_callback(const PerformanceMetrics& metrics) {
    std::cout << "📊 Performance callback: " << metrics.total_syscalls 
              << " syscalls, " << metrics.total_function_calls << " functions" << std::endl;
}

// Test system call simulation
void simulate_system_calls(SyscallTracer& tracer, int count) {
    MockPowerPCCpu cpu;
    MockMemoryManager memory;
    
    std::random_device rd;
    std::mt19937 gen(rd());
    std::uniform_int_distribution<> syscall_dis(0, 100);
    std::uniform_int_distribution<> param_dis(0, 0xFFFFFFFF);
    
    for (int i = 0; i < count; ++i) {
        uint32_t syscall_num = syscall_dis(gen);
        std::string syscall_name = "test_syscall_" + std::to_string(syscall_num);
        
        // Simulate syscall enter
        tracer.trace_syscall_enter(syscall_num, syscall_name, &cpu, &memory);
        
        // Simulate some work
        std::this_thread::sleep_for(std::chrono::microseconds(100 + (i % 1000)));
        
        // Simulate memory allocation
        size_t alloc_size = 1024 + (i % 10240);
        memory.allocate(alloc_size);
        
        // Simulate syscall exit
        SyscallReturnValue ret_val;
        ret_val.success = (i % 10) != 0; // 90% success rate
        ret_val.value = param_dis(gen);
        ret_val.type = SyscallParamType::U32;
        
        if (!ret_val.success) {
            ret_val.error_message = "Test error " + std::to_string(i);
        }
        
        tracer.trace_syscall_exit(syscall_num, ret_val, &cpu, &memory);
        
        // Simulate memory deallocation
        memory.free(alloc_size / 2);
    }
}

// Test function call simulation
void simulate_function_calls(SyscallTracer& tracer, int count) {
    MockPowerPCCpu cpu;
    MockMemoryManager memory;
    
    std::random_device rd;
    std::mt19937 gen(rd());
    std::uniform_int_distribution<> addr_dis(0x1000, 0x10000);
    std::uniform_int_distribution<> param_dis(0, 0xFFFFFFFF);
    
    for (int i = 0; i < count; ++i) {
        uint32_t func_addr = addr_dis(gen);
        std::string func_name = "test_function_" + std::to_string(func_addr);
        
        // Simulate function enter
        tracer.trace_function_enter(func_addr, func_name, &cpu, &memory);
        
        // Simulate some work
        std::this_thread::sleep_for(std::chrono::microseconds(50 + (i % 500)));
        
        // Simulate function exit
        SyscallReturnValue ret_val;
        ret_val.success = true;
        ret_val.value = param_dis(gen);
        ret_val.type = SyscallParamType::U32;
        
        tracer.trace_function_exit(func_addr, ret_val, &cpu, &memory);
    }
}

// Test memory access simulation
void simulate_memory_accesses(SyscallTracer& tracer, int count) {
    MockPowerPCCpu cpu;
    MockMemoryManager memory;
    
    std::random_device rd;
    std::mt19937 gen(rd());
    std::uniform_int_distribution<> addr_dis(0x1000, 0x100000);
    std::uniform_int_distribution<> size_dis(1, 4096);
    
    for (int i = 0; i < count; ++i) {
        uint32_t addr = addr_dis(gen);
        uint32_t size = size_dis(gen);
        
        bool is_read = (i % 3) == 0;
        bool is_write = (i % 3) == 1;
        bool is_execute = (i % 3) == 2;
        
        tracer.trace_memory_access(addr, size, is_read, is_write, is_execute, &cpu, &memory);
        
        std::this_thread::sleep_for(std::chrono::microseconds(10));
    }
}

// Test stress testing
void test_stress_testing(SyscallTracer& tracer) {
    std::cout << "\n🔥 Starting stress testing..." << std::endl;
    
    tracer.start_stress_testing();
    
    // Let it run for a few seconds
    std::this_thread::sleep_for(std::chrono::seconds(5));
    
    tracer.stop_stress_testing();
    
    std::cout << "✅ Stress testing completed" << std::endl;
}

// Test fuzzing
void test_fuzzing(SyscallTracer& tracer) {
    std::cout << "\n🧪 Starting fuzzing..." << std::endl;
    
    tracer.start_fuzzing();
    
    // Let it run for a few seconds
    std::this_thread::sleep_for(std::chrono::seconds(3));
    
    tracer.stop_fuzzing();
    
    std::cout << "✅ Fuzzing completed" << std::endl;
}

// Test fault injection
void test_fault_injection(SyscallTracer& tracer) {
    std::cout << "\n💥 Testing fault injection..." << std::endl;
    
    for (int i = 0; i < 5; ++i) {
        tracer.inject_faults();
        std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }
    
    std::cout << "✅ Fault injection testing completed" << std::endl;
}

// Test edge cases
void test_edge_cases(SyscallTracer& tracer) {
    std::cout << "\n🔍 Testing edge cases..." << std::endl;
    
    MockPowerPCCpu cpu;
    MockMemoryManager memory;
    
    // Test zero-sized operations
    tracer.trace_memory_access(0x1000, 0, true, false, false, &cpu, &memory);
    
    // Test maximum address values
    tracer.trace_memory_access(0xFFFFFFFF, 1, false, true, false, &cpu, &memory);
    
    // Test invalid system call numbers
    tracer.trace_syscall_enter(0xFFFFFFFF, "edge_case_syscall", &cpu, &memory);
    
    SyscallReturnValue ret_val;
    ret_val.success = false;
    ret_val.error_message = "Edge case error";
    
    tracer.trace_syscall_exit(0xFFFFFFFF, ret_val, &cpu, &memory);
    
    std::cout << "✅ Edge case testing completed" << std::endl;
}

// Main test function
int main() {
    std::cout << "🚀 Aurora 360 System Call Tracer Test Suite" << std::endl;
    std::cout << "==========================================" << std::endl;
    
    try {
        // Create and configure tracer
        SyscallTracer tracer;
        
        TracingConfig config;
        config.enable_syscall_tracing = true;
        config.enable_function_tracing = true;
        config.enable_memory_tracing = true;
        config.enable_call_stack_tracing = true;
        config.enable_performance_tracing = true;
        config.enable_context_tracing = true;
        config.enable_buffer_capture = true;
        config.enable_register_capture = true;
        config.enable_timing = true;
        config.enable_memory_tracking = true;
        config.max_trace_entries = 10000;
        config.max_call_stack_depth = 50;
        config.max_buffer_size = 1024 * 1024;
        config.output_directory = "./test_traces";
        config.log_filename = "tracer_test.log";
        config.compress_output = false;
        config.real_time_output = true;
        config.enable_stress_testing = true;
        config.enable_fuzzing = true;
        
        tracer.configure(config);
        
        // Set callbacks
        tracer.set_monitoring_callback(test_monitoring_callback);
        tracer.set_performance_callback(test_performance_callback);
        
        // Start tracing
        std::cout << "\n📊 Starting system call tracing..." << std::endl;
        tracer.start_tracing();
        
        // Test 1: Basic system call tracing
        std::cout << "\n🧪 Test 1: Basic system call tracing" << std::endl;
        simulate_system_calls(tracer, 100);
        
        // Test 2: Function call tracing
        std::cout << "\n🧪 Test 2: Function call tracing" << std::endl;
        simulate_function_calls(tracer, 50);
        
        // Test 3: Memory access tracing
        std::cout << "\n🧪 Test 3: Memory access tracing" << std::endl;
        simulate_memory_accesses(tracer, 200);
        
        // Test 4: Edge cases
        test_edge_cases(tracer);
        
        // Test 5: Stress testing
        test_stress_testing(tracer);
        
        // Test 6: Fuzzing
        test_fuzzing(tracer);
        
        // Test 7: Fault injection
        test_fault_injection(tracer);
        
        // Let some time pass for background processing
        std::this_thread::sleep_for(std::chrono::seconds(2));
        
        // Generate reports
        std::cout << "\n📊 Generating analysis reports..." << std::endl;
        tracer.generate_report("./test_traces/comprehensive_test_report.txt");
        tracer.export_traces("./test_traces/test_traces.json");
        tracer.export_performance_metrics("./test_traces/test_performance.json");
        
        // Display statistics
        std::cout << "\n📈 Final Statistics:" << std::endl;
        std::cout << "  Total traces: " << tracer.get_trace_count() << std::endl;
        std::cout << "  System calls: " << tracer.get_syscall_count() << std::endl;
        std::cout << "  Functions: " << tracer.get_function_count() << std::endl;
        
        const auto& metrics = tracer.get_performance_metrics();
        std::cout << "  Total syscalls: " << metrics.total_syscalls << std::endl;
        std::cout << "  Total functions: " << metrics.total_function_calls << std::endl;
        std::cout << "  Total memory accesses: " << metrics.total_memory_accesses << std::endl;
        std::cout << "  Average syscall time: " << metrics.average_syscall_time_ns << " ns" << std::endl;
        std::cout << "  Average function time: " << metrics.average_function_time_ns << " ns" << std::endl;
        
        // Stop tracing
        std::cout << "\n🛑 Stopping system call tracing..." << std::endl;
        tracer.stop_tracing();
        
        std::cout << "\n✅ All tests completed successfully!" << std::endl;
        std::cout << "📁 Check the './test_traces' directory for output files" << std::endl;
        
    } catch (const std::exception& e) {
        std::cerr << "❌ Test failed with exception: " << e.what() << std::endl;
        return 1;
    } catch (...) {
        std::cerr << "❌ Test failed with unknown exception" << std::endl;
        return 1;
    }
    
    return 0;
} 