#include <stdint.h>

#define SYSTIMER_UNIT0_OP_REG     (*(volatile uint32_t *)0x60023004u)
#define SYSTIMER_UNIT0_VALUE_HI   (*(volatile uint32_t *)0x60023040u)
#define SYSTIMER_UNIT0_VALUE_LO   (*(volatile uint32_t *)0x60023044u)
#define SYSTIMER_CONF_REG         (*(volatile uint32_t *)0x60023000u)
#define USB_JTAG_EP1_REG          (*(volatile uint32_t *)0x60043000u)
#define USB_JTAG_EP1_CONF_REG     (*(volatile uint32_t *)0x60043004u)
#define TIMG0_WDTCONFIG0          (*(volatile uint32_t *)0x6001F048u)
#define TIMG0_WDTWPROTECT         (*(volatile uint32_t *)0x6001F064u)
#define TIMG1_WDTCONFIG0          (*(volatile uint32_t *)0x60020048u)
#define TIMG1_WDTWPROTECT         (*(volatile uint32_t *)0x60020064u)
#define RTC_WDTCONFIG0            (*(volatile uint32_t *)0x60008090u)
#define RTC_WDTWPROTECT           (*(volatile uint32_t *)0x600080A8u)
#define RTC_SWD_CONF              (*(volatile uint32_t *)0x600080ACu)
#define RTC_SWD_WPROTECT          (*(volatile uint32_t *)0x600080B0u)

void __atomic_store_8(volatile void *ptr, uint64_t val, int memorder) {
    (void)memorder; uint32_t m;
    __asm__ volatile("csrrci %0, mstatus, 8" : "=r"(m) :: "memory");
    *(volatile uint64_t *)ptr = val;
    if (m & 8u) __asm__ volatile("csrsi mstatus, 8" ::: "memory");
}
uint64_t __atomic_load_8(const volatile void *ptr, int memorder) {
    (void)memorder; uint32_t m;
    __asm__ volatile("csrrci %0, mstatus, 8" : "=r"(m) :: "memory");
    uint64_t v = *(const volatile uint64_t *)ptr;
    if (m & 8u) __asm__ volatile("csrsi mstatus, 8" ::: "memory");
    return v;
}
static void disable_watchdogs(void) {
    TIMG0_WDTWPROTECT = 0x50D83AA1u; TIMG0_WDTCONFIG0 = 0; TIMG0_WDTWPROTECT = 0;
    TIMG1_WDTWPROTECT = 0x50D83AA1u; TIMG1_WDTCONFIG0 = 0; TIMG1_WDTWPROTECT = 0;
    RTC_WDTWPROTECT = 0x50D83AA1u; RTC_WDTCONFIG0 = 0; RTC_WDTWPROTECT = 0;
    RTC_SWD_WPROTECT = 0x8F1D312Au; RTC_SWD_CONF |= (1u << 30); RTC_SWD_WPROTECT = 0;
}
static void delay_loops(volatile uint32_t n) { while (n--) __asm__ volatile("nop"); }
static void jtag_putc(char c) {
    uint32_t tries = 100000u;
    while (((USB_JTAG_EP1_CONF_REG & (1u << 1)) == 0u) && --tries) {}
    USB_JTAG_EP1_REG = (uint32_t)(uint8_t)c;
    if (c == '\n') USB_JTAG_EP1_CONF_REG = 1u;
}
static void jtag_puts(const char *s) { while (*s) jtag_putc(*s++); USB_JTAG_EP1_CONF_REG = 1u; }
static void jtag_put_u64(uint64_t v) {
    char b[24]; int i = 0; if (!v) { jtag_putc('0'); return; }
    while (v) { b[i++] = (char)('0' + (v % 10u)); v /= 10u; }
    while (i) jtag_putc(b[--i]);
}
static void jtag_put_hex32(uint32_t v) {
    static const char h[] = "0123456789abcdef";
    jtag_puts("0x"); for (int i = 28; i >= 0; i -= 4) jtag_putc(h[(v >> i) & 0xFu]);
}
static uint64_t systimer_now(void) {
    SYSTIMER_UNIT0_OP_REG = (1u << 30);
    uint32_t tries = 10000u;
    while (((SYSTIMER_UNIT0_OP_REG & (1u << 29)) == 0u) && --tries) {}
    uint32_t hi = SYSTIMER_UNIT0_VALUE_HI, lo = SYSTIMER_UNIT0_VALUE_LO;
    return ((uint64_t)hi << 32) | (uint64_t)lo;
}
extern uint32_t blood_rtic_naive(uint32_t iters);
extern uint32_t blood_rtic_v3(uint32_t iters);
extern uint32_t blood_rtic_v4(uint32_t iters);
extern uint32_t blood_rtic_v5(uint32_t iters);

static void report(const char *n, uint32_t c, uint64_t t) {
    jtag_puts(n); jtag_puts(" | ticks="); jtag_put_u64(t);
    jtag_puts(" | us="); jtag_put_u64(t / 16u);
    jtag_puts(" | csum="); jtag_put_hex32(c); jtag_puts("\n");
}
void bench_main(void) {
    disable_watchdogs();
    SYSTIMER_CONF_REG |= (1u << 31) | (1u << 30);
    delay_loops(8000000u);
    jtag_puts("\n=== ESP32-C3 REAL RTIC (NO CHEATING): NAIVE -> V3 -> V4 -> V5 ===\n");
    for (int r = 1; r <= 3; r++) {
        jtag_puts("--- round "); jtag_put_u64((uint64_t)r); jtag_puts(" ---\n");
        uint64_t t0, t1; uint32_t c;
        t0 = systimer_now(); c = blood_rtic_naive(1000u); t1 = systimer_now(); report("blood_rtic_naive", c, t1 - t0);
        t0 = systimer_now(); c = blood_rtic_v3(1000u);    t1 = systimer_now(); report("blood_rtic_v3   ", c, t1 - t0);
        t0 = systimer_now(); c = blood_rtic_v4(1000u);    t1 = systimer_now(); report("blood_rtic_v4   ", c, t1 - t0);
        t0 = systimer_now(); c = blood_rtic_v5(1000u);    t1 = systimer_now(); report("blood_rtic_v5   ", c, t1 - t0);
    }
    jtag_puts("=== BENCH_DONE ===\n");
    for (;;) { delay_loops(2000000u); jtag_puts("=== BENCH_DONE ===\n"); }
}
