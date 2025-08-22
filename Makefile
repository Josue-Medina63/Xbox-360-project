# Adjust these to your environment
PREFIX ?= xenon-
CC     ?= $(PREFIX)gcc
LD     ?= $(PREFIX)gcc
OBJCOPY?= $(PREFIX)objcopy
OBJDUMP?= $(PREFIX)objdump
STRIP  ?= $(PREFIX)strip

CFLAGS := -Os -ffreestanding -fno-builtin -fno-exceptions -fno-asynchronous-unwind-tables \
          -fno-unwind-tables -Wall -Wextra -Wno-unused-parameter -m64 -mcpu=powerpc64 \
          -mstrict-align
LDFLAGS := -nostdlib -Wl,--gc-sections
LIBS   := -lc

SRC := $(wildcard src/homebrew/*.c)
OBJ := $(SRC:.c=.o)

all: bootxex.xex

src/homebrew/%.o: src/homebrew/%.c
	$(CC) $(CFLAGS) -c $< -o $@

bootxex.elf: $(OBJ)
	$(LD) $(CFLAGS) $(LDFLAGS) -o $@ $(OBJ) $(LIBS)

# If your toolchain has elf2xex, use it. Otherwise, keep the ELF for your emulator.
bootxex.xex: bootxex.elf
	@which elf2xex >/dev/null 2>&1 || { \
	  echo "elf2xex not found; producing ELF only."; \
	  cp bootxex.elf bootxex.xex; \
	  exit 0; \
	}
	elf2xex bootxex.elf bootxex.xex

clean:
	rm -f src/homebrew/*.o bootxex.elf bootxex.xex

# For development - build just the ELF
elf: bootxex.elf

# Disassemble to see what instructions we're actually generating
disasm: bootxex.elf
	$(OBJDUMP) -d bootxex.elf

# Show what opcodes are actually used
opcodes: bootxex.elf
	$(OBJDUMP) -d bootxex.elf | grep -E "^[[:space:]]*[0-9a-f]+:" | cut -d: -f2 | cut -d' ' -f1 | sort | uniq -c | sort -nr 