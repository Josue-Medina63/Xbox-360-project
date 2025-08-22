#include "trace.h"
#include <vector>
#include <stdio.h>

static std::vector<TraceRec> ring;
static uint32_t idx = 0;

void trace_init(uint32_t capacity) {
    ring.clear();
    ring.resize(capacity);
    idx = 0;
}

void trace_push(uint64_t pc, uint32_t opcode, const uint64_t* gpr) {
    TraceRec &r = ring[idx % ring.size()];
    r.pc = pc; r.opcode = opcode;
    for (int i = 0; i < 8; ++i) r.gpr[i] = gpr[i];
    idx++;
}

void trace_dump_last(uint32_t n) {
    uint32_t size = ring.size();
    uint32_t start = (idx > n) ? (idx - n) : 0;
    for (uint32_t i = start; i < idx; ++i) {
        const TraceRec &r = ring[i % size];
        printf("pc=%016llx op=%08x r0=%016llx r1=%016llx r3=%016llx\n",
               (unsigned long long)r.pc,(unsigned)r.opcode,
               (unsigned long long)r.gpr[0],(unsigned long long)r.gpr[1],
               (unsigned long long)r.gpr[3]);
    }
} 