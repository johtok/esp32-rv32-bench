#include <stdint.h>

#define SYSTIMER_CONF_REG               (*(volatile uint32_t *)0x60023000u)
#define SYSTIMER_TARGET0_CONF_REG       (*(volatile uint32_t *)0x60023034u)
#define SYSTIMER_COMP0_LOAD_REG         (*(volatile uint32_t *)0x60023050u)
#define SYSTIMER_INT_ENA_REG            (*(volatile uint32_t *)0x60023064u)
#define SYSTIMER_INT_RAW_REG            (*(volatile uint32_t *)0x60023068u)
#define SYSTIMER_INT_CLR_REG            (*(volatile uint32_t *)0x6002306Cu)

/* Interrupt matrix: source 37 = SYSTIMER_TARGET0_EDGE_INTR */
#define INTMTX_SYSTIMER_T0_MAP_REG      (*(volatile uint32_t *)0x600C2094u)
#define INTMTX_CPU_INT_ENABLE_REG       (*(volatile uint32_t *)0x600C2104u)
#define INTMTX_CPU_INT_TYPE_REG         (*(volatile uint32_t *)0x600C2108u)
#define INTMTX_CPU_INT_CLEAR_REG        (*(volatile uint32_t *)0x600C210Cu)
#define INTMTX_CPU_INT_PRI_1_REG        (*(volatile uint32_t *)0x600C2118u)
#define INTMTX_CPU_INT_THRESH_REG       (*(volatile uint32_t *)0x600C2194u)

#define USB_JTAG_EP1_REG                (*(volatile uint32_t *)0x60043000u)
#define USB_JTAG_EP1_CONF_REG           (*(volatile uint32_t *)0x60043004u)
#define TIMG0_WDTCONFIG0                (*(volatile uint32_t *)0x6001F048u)
#define TIMG0_WDTWPROTECT               (*(volatile uint32_t *)0x6001F064u)
#define TIMG1_WDTCONFIG0                (*(volatile uint32_t *)0x60020048u)
#define TIMG1_WDTWPROTECT               (*(volatile uint32_t *)0x60020064u)
#define RTC_WDTCONFIG0                  (*(volatile uint32_t *)0x60008090u)
#define RTC_WDTWPROTECT                 (*(volatile uint32_t *)0x600080A8u)
#define RTC_SWD_CONF                    (*(volatile uint32_t *)0x600080ACu)
#define RTC_SWD_WPROTECT                (*(volatile uint32_t *)0x600080B0u)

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

extern uint32_t blood_rtic_on_tick(uint32_t tick, uint32_t prev_acc);

static volatile uint32_t g_irq_count = 0;
static volatile uint32_t g_acc = 0;

static void delay_loops(volatile uint32_t n) { while (n--) __asm__ volatile("nop"); }
static void jtag_putc(char c) {
    uint32_t tries = 100000u;
    while (((USB_JTAG_EP1_CONF_REG & (1u << 1)) == 0u) && --tries) {}
    USB_JTAG_EP1_REG = (uint32_t)(uint8_t)c;
    if (c == '\n') USB_JTAG_EP1_CONF_REG = 1u;
}
static void jtag_puts(const char *s) { while (*s) jtag_putc(*s++); USB_JTAG_EP1_CONF_REG = 1u; }
static void jtag_put_u32(uint32_t v) {
    char b[16]; int i = 0; if (!v) { jtag_putc('0'); return; }
    while (v) { b[i++] = (char)('0' + (v % 10u)); v /= 10u; }
    while (i) jtag_putc(b[--i]);
}
static void jtag_put_hex32(uint32_t v) {
    static const char h[] = "0123456789abcdef";
    jtag_puts("0x"); for (int i = 28; i >= 0; i -= 4) jtag_putc(h[(v >> i) & 0xFu]);
}

void systimer_isr(void) {
    SYSTIMER_INT_CLR_REG = 1u;
    INTMTX_CPU_INT_CLEAR_REG = (1u << 1);
    INTMTX_CPU_INT_CLEAR_REG = 0u;
    uint32_t t = g_irq_count + 1u;
    g_irq_count = t;
    g_acc = blood_rtic_on_tick(t, g_acc);
}

void irq_demo_main(void) {
    TIMG0_WDTWPROTECT = 0x50D83AA1u; TIMG0_WDTCONFIG0 = 0; TIMG0_WDTWPROTECT = 0;
    TIMG1_WDTWPROTECT = 0x50D83AA1u; TIMG1_WDTCONFIG0 = 0; TIMG1_WDTWPROTECT = 0;
    RTC_WDTWPROTECT = 0x50D83AA1u; RTC_WDTCONFIG0 = 0; RTC_WDTWPROTECT = 0;
    RTC_SWD_WPROTECT = 0x8F1D312Au; RTC_SWD_CONF |= (1u << 30); RTC_SWD_WPROTECT = 0;

    /* Enable SYSTIMER clock + UNIT0, configure TARGET0 period = 100ms (1,600,000 ticks @ 16 MHz) */
    SYSTIMER_CONF_REG |= (1u << 31) | (1u << 30);
    SYSTIMER_TARGET0_CONF_REG = (1u << 30) | 1600000u; /* PERIOD_MODE | period */
    SYSTIMER_COMP0_LOAD_REG = 1u;
    SYSTIMER_CONF_REG |= (1u << 24); /* TARGET0_WORK_EN */
    SYSTIMER_INT_CLR_REG = 1u;
    SYSTIMER_INT_ENA_REG = 1u;

    /* Map SYSTIMER_TARGET0 -> CPU IRQ #1 (level=0, prio=5, thresh=0) */
    INTMTX_SYSTIMER_T0_MAP_REG = 1u;
    INTMTX_CPU_INT_TYPE_REG &= ~(1u << 1);
    INTMTX_CPU_INT_PRI_1_REG = 5u;
    INTMTX_CPU_INT_THRESH_REG = 0u;
    INTMTX_CPU_INT_ENABLE_REG |= (1u << 1);

    delay_loops(8000000u);
    jtag_puts("\n=== ESP32-C3 REAL HARDWARE SYSTIMER ISR -> BLOOD RTIC ===\n");

    __asm__ volatile("csrsi mstatus, 8" ::: "memory");

    uint32_t last = 0;
    while (g_irq_count < 5u) {
        uint32_t cur = g_irq_count;
        if (cur != last) {
            last = cur;
            jtag_puts("HW IRQ #"); jtag_put_u32(cur);
            jtag_puts(" -> Blood RTIC dispatched 3 tasks | csum=");
            jtag_put_hex32(g_acc);
            jtag_puts("\n");
        }
        delay_loops(50000u);
    }
    jtag_puts("FINAL HW IRQs="); jtag_put_u32(g_irq_count);
    jtag_puts(" -> Blood RTIC dispatched "); jtag_put_u32(g_irq_count * 3u);
    jtag_puts(" tasks | csum="); jtag_put_hex32(g_acc);
    jtag_puts("\n=== IRQ_DEMO_DONE ===\n");
    for (;;) { delay_loops(2000000u); jtag_puts("=== IRQ_DEMO_DONE ===\n"); }
}
