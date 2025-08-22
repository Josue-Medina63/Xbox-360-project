#pragma once

#include <cstdint>
#include <string>
#include <vector>
#include <unordered_map>
#include <chrono>
#include <memory>
#include <fstream>
#include <mutex>
#include <atomic>
#include <thread>
#include <condition_variable>
#include <queue>
#include <functional>
#include <optional>

namespace Aurora360 {

// Forward declarations
class PowerPCCpu;
class MemoryManager;
class KernelRegistry;

/// System call parameter types
enum class SyscallParamType {
    U32,
    U64,
    Pointer,
    String,
    Buffer,
    Structure,
    Float,
    Double,
    Vector,
    Unknown
};

/// System call parameter information
struct SyscallParameter {
    std::string name;
    SyscallParamType type;
    std::string description;
    bool required;
    std::string value_str;
    uint64_t value_raw;
    std::vector<uint8_t> buffer_data;
    size_t buffer_size;
    
    SyscallParameter() = default;
    SyscallParameter(const std::string& n, SyscallParamType t, const std::string& desc, bool req)
        : name(n), type(t), description(desc), required(req), value_raw(0), buffer_size(0) {}
};

/// System call return value information
struct SyscallReturnValue {
    SyscallParamType type;
    std::string description;
    uint64_t value;
    std::string value_str;
    bool success;
    std::string error_message;
    
    SyscallReturnValue() : type(SyscallParamType::Unknown), value(0), success(false) {}
};

/// Call stack frame information
struct CallStackFrame {
    uint32_t address;
    std::string function_name;
    std::string module_name;
    uint32_t offset;
    std::vector<uint32_t> registers;
    
    CallStackFrame() : address(0), offset(0) {}
};

/// System call trace entry
struct SyscallTraceEntry {
    uint32_t syscall_number;
    std::string syscall_name;
    std::chrono::high_resolution_clock::time_point timestamp;
    std::vector<SyscallParameter> parameters;
    SyscallReturnValue return_value;
    std::vector<CallStackFrame> call_stack;
    std::chrono::nanoseconds execution_time;
    uint32_t thread_id;
    uint32_t cpu_cycles;
    uint64_t memory_allocated;
    uint64_t memory_freed;
    std::string context_info;
    bool was_interrupted;
    std::string error_details;
    
    SyscallTraceEntry() : syscall_number(0), thread_id(0), cpu_cycles(0), 
                          memory_allocated(0), memory_freed(0), was_interrupted(false) {}
};

/// Function call trace entry
struct FunctionTraceEntry {
    uint32_t function_address;
    std::string function_name;
    std::string module_name;
    std::chrono::high_resolution_clock::time_point timestamp;
    std::vector<SyscallParameter> parameters;
    SyscallReturnValue return_value;
    std::vector<CallStackFrame> call_stack;
    std::chrono::nanoseconds execution_time;
    uint32_t thread_id;
    uint32_t cpu_cycles;
    std::string context_info;
    
    FunctionTraceEntry() : function_address(0), thread_id(0), cpu_cycles(0) {}
};

/// Memory access trace entry
struct MemoryAccessTrace {
    uint32_t address;
    uint32_t size;
    bool is_read;
    bool is_write;
    bool is_execute;
    std::chrono::high_resolution_clock::time_point timestamp;
    uint32_t thread_id;
    std::vector<uint8_t> data;
    std::string context_info;
    
    MemoryAccessTrace() : address(0), size(0), is_read(false), is_write(false), is_execute(false), thread_id(0) {}
};

/// Performance metrics
struct PerformanceMetrics {
    uint64_t total_syscalls;
    uint64_t total_function_calls;
    uint64_t total_memory_accesses;
    std::chrono::nanoseconds total_execution_time;
    uint64_t peak_memory_usage;
    uint64_t current_memory_usage;
    double average_syscall_time_ns;
    double average_function_time_ns;
    std::unordered_map<std::string, uint64_t> syscall_frequency;
    std::unordered_map<std::string, uint64_t> function_frequency;
    
    PerformanceMetrics() : total_syscalls(0), total_function_calls(0), total_memory_accesses(0),
                           total_execution_time(0), peak_memory_usage(0), current_memory_usage(0),
                           average_syscall_time_ns(0.0), average_function_time_ns(0.0) {}
};

/// Tracing configuration
struct TracingConfig {
    bool enable_syscall_tracing;
    bool enable_function_tracing;
    bool enable_memory_tracing;
    bool enable_call_stack_tracing;
    bool enable_performance_tracing;
    bool enable_context_tracing;
    bool enable_buffer_capture;
    bool enable_register_capture;
    bool enable_timing;
    bool enable_memory_tracking;
    
    size_t max_trace_entries;
    size_t max_call_stack_depth;
    size_t max_buffer_size;
    std::string output_directory;
    std::string log_filename;
    bool compress_output;
    bool real_time_output;
    bool enable_stress_testing;
    bool enable_fuzzing;
    
    TracingConfig() : enable_syscall_tracing(true), enable_function_tracing(true), 
                      enable_memory_tracing(true), enable_call_stack_tracing(true),
                      enable_performance_tracing(true), enable_context_tracing(true),
                      enable_buffer_capture(true), enable_register_capture(true),
                      enable_timing(true), enable_memory_tracking(true),
                      max_trace_entries(1000000), max_call_stack_depth(100),
                      max_buffer_size(1024*1024), compress_output(false), 
                      real_time_output(false), enable_stress_testing(false), enable_fuzzing(false) {}
};

/// System call tracer main class
class SyscallTracer {
public:
    SyscallTracer();
    ~SyscallTracer();
    
    // Configuration
    void configure(const TracingConfig& config);
    void enable_tracing(bool enable);
    void set_output_directory(const std::string& directory);
    
    // Tracing control
    void start_tracing();
    void stop_tracing();
    void pause_tracing();
    void resume_tracing();
    void clear_traces();
    
    // System call tracing
    void trace_syscall_enter(uint32_t syscall_number, const std::string& name, 
                            const PowerPCCpu* cpu, const MemoryManager* memory);
    void trace_syscall_exit(uint32_t syscall_number, const SyscallReturnValue& return_value,
                           const PowerPCCpu* cpu, const MemoryManager* memory);
    
    // Function tracing
    void trace_function_enter(uint32_t address, const std::string& name,
                             const PowerPCCpu* cpu, const MemoryManager* memory);
    void trace_function_exit(uint32_t address, const SyscallReturnValue& return_value,
                            const PowerPCCpu* cpu, const MemoryManager* memory);
    
    // Memory access tracing
    void trace_memory_access(uint32_t address, uint32_t size, bool is_read, bool is_write,
                            bool is_execute, const PowerPCCpu* cpu, const MemoryManager* memory);
    
    // Analysis and reporting
    void generate_report(const std::string& filename);
    void export_traces(const std::string& filename);
    void export_performance_metrics(const std::string& filename);
    void analyze_syscall_patterns();
    void identify_critical_paths();
    void generate_dependency_graph();
    
    // Stress testing and fuzzing
    void start_stress_testing();
    void stop_stress_testing();
    void start_fuzzing();
    void stop_fuzzing();
    void inject_faults();
    
    // Statistics and metrics
    const PerformanceMetrics& get_performance_metrics() const;
    size_t get_trace_count() const;
    size_t get_syscall_count() const;
    size_t get_function_count() const;
    
    // Real-time monitoring
    void set_monitoring_callback(std::function<void(const SyscallTraceEntry&)> callback);
    void set_performance_callback(std::function<void(const PerformanceMetrics&)> callback);
    
    // Thread safety
    std::mutex& get_trace_mutex() { return trace_mutex_; }
    
private:
    // Core tracing data
    std::vector<SyscallTraceEntry> syscall_traces_;
    std::vector<FunctionTraceEntry> function_traces_;
    std::vector<MemoryAccessTrace> memory_traces_;
    std::unordered_map<uint32_t, SyscallTraceEntry*> active_syscalls_;
    std::unordered_map<uint32_t, FunctionTraceEntry*> active_functions_;
    
    // Configuration and state
    TracingConfig config_;
    std::atomic<bool> tracing_enabled_;
    std::atomic<bool> tracing_paused_;
    std::atomic<bool> stress_testing_active_;
    std::atomic<bool> fuzzing_active_;
    
    // Performance tracking
    PerformanceMetrics metrics_;
    std::chrono::high_resolution_clock::time_point start_time_;
    std::chrono::high_resolution_clock::time_point last_metrics_update_;
    
    // Output and logging
    std::ofstream log_file_;
    std::string output_directory_;
    std::string current_log_filename_;
    
    // Threading and synchronization
    std::mutex trace_mutex_;
    std::mutex output_mutex_;
    std::thread output_thread_;
    std::condition_variable output_cv_;
    std::queue<std::string> output_queue_;
    std::atomic<bool> output_thread_running_;
    
    // Callbacks
    std::function<void(const SyscallTraceEntry&)> monitoring_callback_;
    std::function<void(const PerformanceMetrics&)> performance_callback_;
    
    // Internal methods
    void initialize_output_thread();
    void shutdown_output_thread();
    void process_output_queue();
    void write_trace_entry(const SyscallTraceEntry& entry);
    void write_function_entry(const FunctionTraceEntry& entry);
    void write_memory_entry(const MemoryAccessTrace& entry);
    void update_performance_metrics();
    void cleanup_old_traces();
    void capture_call_stack(std::vector<CallStackFrame>& call_stack, const PowerPCCpu* cpu);
    void capture_registers(std::vector<uint32_t>& registers, const PowerPCCpu* cpu);
    void capture_memory_context(std::string& context, const PowerPCCpu* cpu, const MemoryManager* memory);
    
    // Stress testing and fuzzing
    void stress_test_worker();
    void fuzzing_worker();
    void inject_random_faults();
    void simulate_edge_cases();
    
    // Utility methods
    std::string format_timestamp(const std::chrono::high_resolution_clock::time_point& time);
    std::string format_duration(const std::chrono::nanoseconds& duration);
    std::string format_hex(uint64_t value);
    std::string sanitize_filename(const std::string& filename);
    void compress_file(const std::string& input_file, const std::string& output_file);
};

/// Global tracer instance
extern std::unique_ptr<SyscallTracer> g_syscall_tracer;

/// Convenience macros for tracing
#define TRACE_SYSCALL_ENTER(num, name, cpu, memory) \
    if (g_syscall_tracer) g_syscall_tracer->trace_syscall_enter(num, name, cpu, memory)

#define TRACE_SYSCALL_EXIT(num, ret_val, cpu, memory) \
    if (g_syscall_tracer) g_syscall_tracer->trace_syscall_exit(num, ret_val, cpu, memory)

#define TRACE_FUNCTION_ENTER(addr, name, cpu, memory) \
    if (g_syscall_tracer) g_syscall_tracer->trace_function_enter(addr, name, cpu, memory)

#define TRACE_FUNCTION_EXIT(addr, ret_val, cpu, memory) \
    if (g_syscall_tracer) g_syscall_tracer->trace_function_exit(addr, ret_val, cpu, memory)

#define TRACE_MEMORY_ACCESS(addr, size, read, write, exec, cpu, memory) \
    if (g_syscall_tracer) g_syscall_tracer->trace_memory_access(addr, size, read, write, exec, cpu, memory)

} // namespace Aurora360 