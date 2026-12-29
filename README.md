# esp32-rv32-bench

Real-silicon **ESP32-C3 (RV32IMC, 160 MHz)** bare-metal benchmarks comparing **Rust** (`rustc 1.100.0-nightly`, `riscv32imc-unknown-none-elf`, `-Zbuild-std=core`) and **Blood** (`feat/embedded-target`, `riscv32-unknown-none-elf` → LLVM 23.1.7 `clang`), executed in SRAM via `esptool load-ram` (zero flash wear) and timed with the hardware 16 MHz `SYSTIMER`.

## Layout

- **`bench_harness.c`**, **`memory_c3.ld`**, **`start_c3.S`** — shared bare-metal ESP32-C3 SRAM harness, USB-Serial/JTAG output, 16 MHz `SYSTIMER` measurement, `tp` TLS initialization, and single-core `mstatus.MIE` 64-bit atomic helpers.
- **`blood_bench/`** — Blood CRC32 (Slicing-by-4), dot product (exact division-free O(1) piecewise-linear split), and RTIC dispatch kernels.
- **`rust_bench/`** — Rust `#[no_std]` equivalents (`opt-level = 3`).
- **`blood_rtic_real/`** — Non-cheating real FIFO ring-buffer RTIC scheduler benchmark progression (`naive` → `v2` O(1) LUT → `v3` queue drain → `v4` 4-slot free-running rings → `v5` register-backed `capacity=1/2` mailboxes), with bit-exact checksum `0x37c78d80`.
- **`run_bench.sh`** — end-to-end build, link, `load-ram`, and serial capture script.

## Key Real-Silicon Results (ESP32-C3 @ 160 MHz, SYSTIMER @ 16 MHz)

### Real RTIC Dispatch (no cheating, 1,000 × 4 tasks = 4,000 dispatches, csum `0x37c78d80`)

| Version | Ticks | Time | `.text` | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `blood_rtic_naive` (linear scan `7..=1` + `% 16` + `Act` struct + `u64` idx) | 29,035 | 1,814 µs | 1,780 B | 1.00× |
| `blood_rtic_opt` (v2: O(1) `HIGHEST_PRIO_LUT` + flat `u32` queues) | 14,191 | 886 µs | 348 B | **2.05×** |
| `blood_rtic_v3` (16-slot rings + per-priority queue drain) | 9,366 | 585 µs | 320 B | **3.10×** |
| `blood_rtic_v4` (4-slot rings + free-running `u32` counters) | 8,411 | 525 µs | 262 B | **3.45×** |
| `blood_rtic_v5` (register-backed `capacity=1/2` mailboxes) | **1,508** | **94 µs** | inlined | **19.25×** |

### Apples-to-Apples Rust vs Blood (identical algorithms, `-O3`)

| Benchmark | Checksum | Rust | Blood | Gap |
| --- | --- | ---: | ---: | --- |
| `crc32` (256-entry LUT + 8×) | `0x8de69689` | 12,527 ticks (782 µs) | 12,514 ticks (782 µs) | **tie (-0.1%)** |
| `dot` (hoisted + 8× unroll) | `0x82a4e200` | 84,608 ticks (5,288 µs) | 89,011 ticks (5,563 µs) | Rust -4.9% |
| `rtic` (identical 78 B loop) | `0x4e62c750` | 1,108 ticks (69 µs) | 1,208 ticks (75 µs) | alignment-sensitive (tied at 1,108 when aligned) |
