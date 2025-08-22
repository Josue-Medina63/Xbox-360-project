#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef uint64_t (*ScHandler)(uint64_t r3, uint64_t r4, uint64_t r5);

void sc_register(uint32_t id, ScHandler h);
uint64_t sc_dispatch(uint32_t id, uint64_t r3, uint64_t r4, uint64_t r5);

// Predefined ids for homebrew
#define SC_PUTS   1
#define SC_EXIT   2
#define SC_TICKS  3

#ifdef __cplusplus
}
#endif 