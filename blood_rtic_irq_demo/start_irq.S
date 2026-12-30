.section .text._start, "ax"
.global _start
_start:
    la sp, _stack_top
    la a0, __bss_start
    la a1, __bss_end
1:  bgeu a0, a1, 2f
    sw zero, 0(a0)
    addi a0, a0, 4
    j 1b
2:  la tp, _blood_tls_area
    /* ESP32-C3 requires vectored mtvec (base aligned to 256 B, mode = 1) */
    la t0, _vector_table
    ori t0, t0, 1
    csrw mtvec, t0
    call irq_demo_main
3:  wfi
    j 3b

.balign 256
.global _vector_table
_vector_table:
    .rept 32
    j _trap_handler
    .endr

.align 4
.global _trap_handler
_trap_handler:
    addi sp, sp, -64
    sw ra,  0(sp)
    sw t0,  4(sp)
    sw t1,  8(sp)
    sw t2, 12(sp)
    sw a0, 16(sp)
    sw a1, 20(sp)
    sw a2, 24(sp)
    sw a3, 28(sp)
    sw a4, 32(sp)
    sw a5, 36(sp)
    sw a6, 40(sp)
    sw a7, 44(sp)
    sw t3, 48(sp)
    sw t4, 52(sp)
    sw t5, 56(sp)
    sw t6, 60(sp)

    call systimer_isr

    lw ra,  0(sp)
    lw t0,  4(sp)
    lw t1,  8(sp)
    lw t2, 12(sp)
    lw a0, 16(sp)
    lw a1, 20(sp)
    lw a2, 24(sp)
    lw a3, 28(sp)
    lw a4, 32(sp)
    lw a5, 36(sp)
    lw a6, 40(sp)
    lw a7, 44(sp)
    lw t3, 48(sp)
    lw t4, 52(sp)
    lw t5, 56(sp)
    lw t6, 60(sp)
    addi sp, sp, 64
    mret

.section .bss._blood_tls, "aw", @nobits
.align 4
_blood_tls_area:
    .space 512
