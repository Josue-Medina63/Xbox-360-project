# Opcode Coverage (from boot-XEX)

Record first sighting (PC) and counts.

## Basic ALU Operations
- addi: first=0x..., count=...
- add: first=0x..., count=...
- subf/sub: first=0x..., count=...
- ori/andi/xori: first=0x..., count=...
- rlwinm/rlwimi: first=0x..., count=...

## Comparison & Control
- cmp/cmpl: first=0x..., count=...
- mfcr/mtcrf: first=0x..., count=...
- mtlr/mflr, mtctr/mfctr: first=0x..., count=...

## Branching
- b, bl, bc, bclr, bcctr: first=0x..., count=...

## Memory Operations
- lbz/lhz/lwz/stb/sth/stw (+ update forms actually seen): first=0x..., count=...

## System Calls
- sc (trap to host): first=0x..., count=...

## Instructions Actually Seen
*This will be populated by running the disassembler on bootxex.elf*

## Implementation Priority
1. **High Priority**: Instructions used in main() function
2. **Medium Priority**: Instructions used in helper functions
3. **Low Priority**: Instructions only used in startup/shutdown

## Notes
- Focus on implementing only what's actually used
- Measure real usage patterns, not theoretical coverage
- Use trace system to verify instruction execution 