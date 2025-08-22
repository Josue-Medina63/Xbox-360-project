#include <stdint.h>
#include <stdbool.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdio.h>

// If available in your libxenon build:
// #include <console/console.h>
// #include <xenon_uart/xenon_uart.h>

static volatile uint32_t g_counter = 0;

static void busy_wait(uint32_t iters) {
    for (volatile uint32_t i = 0; i < iters; ++i) {
        __asm__ volatile("");
    }
}

// Minimal stand-in for printing if console_init() isn't present in your libxenon.
// You can swap this to uart_putc() or console printf once linked.
static void hb_puts(const char *s) {
    // Many libxenon builds wire printf to UART after console_init().
    // Default to stdio; if it doesn't show, switch to uart or framebuffer console.
    printf("%s\n", s);
}

int main(void) {
    // If your libxenon provides it, uncomment:
    // console_init();
    // xenon_make_it_faster(1);

    hb_puts("boot-XEX: hello from homebrew");

    // Touch stack and simple data to exercise loads/stores/branches
    uint8_t buf[64];
    for (int i = 0; i < 64; ++i) buf[i] = (uint8_t)i;

    // Simple integer math to drive ALU ops
    uint32_t acc = 0;
    for (int i = 0; i < 10000; ++i) {
        acc += (i * 3u) ^ 0x5a5a5a5a;
        acc = (acc << 1) | (acc >> 31); // rlwinm pattern
    }

    // Trivial mem copy to trigger inline memcpy pattern
    uint8_t dst[64];
    for (int i = 0; i < 64; ++i) dst[i] = buf[i] ^ (uint8_t)(acc & 0xFF);

    // Print a checksum so you can determinism-check in the emulator
    printf("checksum: %08x\n", acc);

    // A tiny heartbeat loop so you can see forward progress
    for (int t = 0; t < 5; ++t) {
        ++g_counter;            // global write (watchpoint candidate)
        busy_wait(1000000);     // crude delay; do not rely on cycle accuracy
        printf("tick %u\n", g_counter);
    }

    hb_puts("boot-XEX: done; exiting");
    return 0;
} 