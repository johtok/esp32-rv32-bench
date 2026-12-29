.section .text._start, "ax"
.global _start
_start:
    /* Set stack pointer to top of SRAM region */
    la sp, _stack_top
    /* Zero .bss */
    la a0, __bss_start
    la a1, __bss_end
1:  bgeu a0, a1, 2f
    sw zero, 0(a0)
    addi a0, a0, 4
    j 1b
2:  /* Initialize RISC-V thread pointer (tp) to zeroed TLS area for Blood runtime exports */
    la tp, _blood_tls_area
    call bench_main
3:  wfi
    j 3b

.section .bss._blood_tls, "aw", @nobits
.align 4
_blood_tls_area:
    .space 512
