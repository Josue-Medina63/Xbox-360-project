#include "syscall_shim.h"
#include <unordered_map>
#include <stdio.h>
#include <stdint.h>
#include <time.h>

static std::unordered_map<uint32_t, ScHandler> table;

void sc_register(uint32_t id, ScHandler h) { table[id] = h; }

uint64_t sc_dispatch(uint32_t id, uint64_t r3, uint64_t r4, uint64_t r5) {
    auto it = table.find(id);
    if (it == table.end()) { fprintf(stderr, "SC %u unimplemented\n", id); return (uint64_t)-1; }
    return it->second(r3, r4, r5);
}

// Example host handlers
static uint64_t sc_puts(uint64_t ptr, uint64_t len, uint64_t _unused) {
    const char* s = (const char*)ptr; // assuming direct-mapped for now
    fwrite(s, 1, (size_t)len, stdout); fputc('\n', stdout); return 0;
}
static uint64_t sc_exit(uint64_t code, uint64_t, uint64_t) { exit((int)code); }
static uint64_t sc_ticks(uint64_t, uint64_t, uint64_t) {
    struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000ull + (uint64_t)ts.tv_nsec / 1000ull; // us
}

void sc_install_defaults() {
    sc_register(SC_PUTS,  sc_puts);
    sc_register(SC_EXIT,  sc_exit);
    sc_register(SC_TICKS, sc_ticks);
} 