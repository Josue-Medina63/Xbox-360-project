#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef struct TraceRec {
    uint64_t pc;
    uint32_t opcode;
    uint64_t gpr[8]; // sample subset: r0,r1,r2,r3,r4,r5,r12,r13
} TraceRec;

void trace_init(uint32_t capacity);
void trace_push(uint64_t pc, uint32_t opcode, const uint64_t* gpr /*at least 14 entries*/);
void trace_dump_last(uint32_t n);

#ifdef __cplusplus
}
#endif 