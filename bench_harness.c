#include <stdint.h>

/* ESP32-C3 hardware registers */
#define SYSTIMER_UNIT0_OP_REG     (*(volatile uint32_t *)0x60023004u)
#define SYSTIMER_UNIT0_VALUE_HI   (*(volatile uint32_t *)0x60023040u)
#define SYSTIMER_UNIT0_VALUE_LO   (*(volatile uint32_t *)0x60023044u)
#define SYSTIMER_CONF_REG         (*(volatile uint32_t *)0x60023000u)

#define USB_JTAG_EP1_REG          (*(volatile uint32_t *)0x60043000u)
#define USB_JTAG_EP1_CONF_REG     (*(volatile uint32_t *)0x60043004u)

/* Watchdogs */
#define TIMG0_WDTCONFIG0          (*(volatile uint32_t *)0x6001F048u)
#define TIMG0_WDTWPROTECT         (*(volatile uint32_t *)0x6001F064u)
#define TIMG1_WDTCONFIG0          (*(volatile uint32_t *)0x60020048u)
#define TIMG1_WDTWPROTECT         (*(volatile uint32_t *)0x60020064u)
#define RTC_WDTCONFIG0            (*(volatile uint32_t *)0x60008090u)
#define RTC_WDTWPROTECT           (*(volatile uint32_t *)0x600080A8u)
#define RTC_SWD_CONF              (*(volatile uint32_t *)0x600080ACu)
#define RTC_SWD_WPROTECT          (*(volatile uint32_t *)0x600080B0u)

/* Single-core RV32 atomic 64-bit helpers (for Blood runtime symbols) */
void __atomic_store_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder;
    uint32_t mstatus;
    __asm__ volatile("csrrci %0, mstatus, 8" : "=r"(mstatus) :: "memory");
    *(volatile uint64_t *)ptr = val;
    if (mstatus & 8u) __asm__ volatile("csrsi mstatus, 8" ::: "memory");
}

uint64_t __atomic_load_8(const volatile void *ptr, int memorder) {
    (void)memorder;
    uint32_t mstatus;
    __asm__ volatile("csrrci %0, mstatus, 8" : "=r"(mstatus) :: "memory");
    uint64_t v = *(const volatile uint64_t *)ptr;
    if (mstatus & 8u) __asm__ volatile("csrsi mstatus, 8" ::: "memory");
    return v;
}

static void disable_watchdogs(void) {
    TIMG0_WDTWPROTECT = 0x50D83AA1u;
    TIMG0_WDTCONFIG0 = 0;
    TIMG0_WDTWPROTECT = 0;
    TIMG1_WDTWPROTECT = 0x50D83AA1u;
    TIMG1_WDTCONFIG0 = 0;
    TIMG1_WDTWPROTECT = 0;
    RTC_WDTWPROTECT = 0x50D83AA1u;
    RTC_WDTCONFIG0 = 0;
    RTC_WDTWPROTECT = 0;
    RTC_SWD_WPROTECT = 0x8F1D312Au;
    RTC_SWD_CONF |= (1u << 30);
    RTC_SWD_WPROTECT = 0;
}

static void delay_loops(volatile uint32_t n) {
    while (n--) { __asm__ volatile("nop"); }
}

static void jtag_putc(char c) {
    /* Wait for TX FIFO writable (bit 1: SERIAL_JTAG_WR_FREE), bounded so we never hang if detached */
    uint32_t tries = 100000u;
    while (((USB_JTAG_EP1_CONF_REG & (1u << 1)) == 0u) && --tries) {}
    USB_JTAG_EP1_REG = (uint32_t)(uint8_t)c;
    if (c == '\n') {
        USB_JTAG_EP1_CONF_REG = 1u; /* WR_DONE: flush packet */
    }
}

static void jtag_puts(const char *s) {
    while (*s) jtag_putc(*s++);
    USB_JTAG_EP1_CONF_REG = 1u;
}

static void jtag_put_u64(uint64_t v) {
    char buf[24];
    int i = 0;
    if (v == 0) { jtag_putc('0'); return; }
    while (v > 0) {
        buf[i++] = (char)('0' + (v % 10u));
        v /= 10u;
    }
    while (i > 0) jtag_putc(buf[--i]);
}

static void jtag_put_hex32(uint32_t v) {
    static const char hex[] = "0123456789abcdef";
    jtag_puts("0x");
    for (int i = 28; i >= 0; i -= 4) {
        jtag_putc(hex[(v >> i) & 0xFu]);
    }
}

static uint64_t systimer_now(void) {
    SYSTIMER_UNIT0_OP_REG = (1u << 30); /* TIMER_UNIT0_UPDATE */
    uint32_t tries = 10000u;
    while (((SYSTIMER_UNIT0_OP_REG & (1u << 29)) == 0u) && --tries) {}
    uint32_t hi = SYSTIMER_UNIT0_VALUE_HI;
    uint32_t lo = SYSTIMER_UNIT0_VALUE_LO;
    return ((uint64_t)hi << 32) | (uint64_t)lo;
}

/* External benchmark kernels (Rust and Blood) */
extern uint32_t rust_crc32_bench(uint32_t iters);
extern uint32_t rust_dot_bench(uint32_t iters);
extern uint32_t rust_rtic_bench(uint32_t iters);

extern uint32_t blood_crc32_bench(uint32_t iters);
extern uint32_t blood_dot_bench(uint32_t iters);
extern uint32_t blood_rtic_bench(uint32_t iters);

static void report(const char *name, uint32_t checksum, uint64_t ticks) {
    jtag_puts(name);
    jtag_puts(" | ticks=");
    jtag_put_u64(ticks);
    jtag_puts(" | us=");
    jtag_put_u64(ticks / 16u);
    jtag_puts(" | csum=");
    jtag_put_hex32(checksum);
    jtag_puts("\n");
}

void bench_main(void) {
    disable_watchdogs();
    /* Ensure SYSTIMER unit0 clock is enabled */
    SYSTIMER_CONF_REG |= (1u << 31) | (1u << 30);
    /* Give host serial reader time to attach after load-ram */
    delay_loops(8000000u);

    jtag_puts("\n=== ESP32-C3 (RV32IMC) REAL SILICON: RUST vs BLOOD ===\n");
    jtag_puts("SYSTIMER=16MHz (16 ticks = 1 us)\n");

    for (int round = 1; round <= 3; round++) {
        jtag_puts("--- round ");
        jtag_put_u64((uint64_t)round);
        jtag_puts(" ---\n");

        uint64_t t0, t1;
        uint32_t c;

        t0 = systimer_now(); c = rust_crc32_bench(200u);  t1 = systimer_now(); report("rust_crc32 ", c, t1 - t0);
        t0 = systimer_now(); c = blood_crc32_bench(200u); t1 = systimer_now(); report("blood_crc32", c, t1 - t0);

        t0 = systimer_now(); c = rust_dot_bench(2000u);   t1 = systimer_now(); report("rust_dot   ", c, t1 - t0);
        t0 = systimer_now(); c = blood_dot_bench(2000u);  t1 = systimer_now(); report("blood_dot  ", c, t1 - t0);

        t0 = systimer_now(); c = rust_rtic_bench(1000u);  t1 = systimer_now(); report("rust_rtic  ", c, t1 - t0);
        t0 = systimer_now(); c = blood_rtic_bench(1000u); t1 = systimer_now(); report("blood_rtic ", c, t1 - t0);
    }

    jtag_puts("=== BENCH_DONE ===\n");
    for (;;) {
        delay_loops(2000000u);
        jtag_puts("=== BENCH_DONE ===\n");
    }
}
