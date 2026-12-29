ENTRY(_start)

/* ESP32-C3 SRAM layout for `esptool load-ram` (never touches flash).
 * Internal SRAM is 0x4037C000..0x403E0000 (IRAM alias) / 0x3FC7C000..0x3FCE0000 (DRAM alias).
 * Using 0x40380000..0x403B0000 keeps us completely clear of ROM stack & data.
 */
MEMORY {
  IRAM (rwx) : ORIGIN = 0x40388000, LENGTH = 160K
}

SECTIONS {
  .text : ALIGN(4) {
    KEEP(*(.text._start))
    *(.text .text.*)
    *(.iram1 .iram1.*)
  } > IRAM

  .rodata : ALIGN(4) {
    *(.rodata .rodata.*)
    *(.srodata .srodata.*)
  } > IRAM

  .data : ALIGN(4) {
    *(.data .data.*)
    *(.sdata .sdata.*)
  } > IRAM

  .bss (NOLOAD) : ALIGN(4) {
    __bss_start = .;
    *(.bss .bss.*)
    *(.sbss .sbss.*)
    *(COMMON)
    __bss_end = .;
  } > IRAM

  .heap (NOLOAD) : ALIGN(16) {
    __blood_heap_start = .;
    . += 32K;
    __blood_heap_end = .;
  } > IRAM

  _stack_top = ORIGIN(IRAM) + LENGTH(IRAM);
}
