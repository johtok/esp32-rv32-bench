#!/usr/bin/env bash
set -euo pipefail
OPT="${1:--O2}"
BUILD=/tmp/esp32-rv32-bench
RV_BIN=/home/johtok/.espressif/tools/riscv32-esp-elf/esp-14.4.0_20261030/riscv32-esp-elf/bin
LIBGCC=$($RV_BIN/riscv32-esp-elf-gcc -march=rv32imc -mabi=ilp32 -print-libgcc-file-name)
RUST_LIB=/home/johtok/Projects/esp32-rv32-bench/rust_bench/target/riscv32imc-unknown-none-elf/release/librust_esp_bench.a

rm -rf /tmp/esp32-rv32-bench-blood-ir "$BUILD"
mkdir -p "$BUILD/objs"

cd /home/johtok/Projects/esp32-rv32-bench/blood_bench
BLOOD_STD_STORE=/tmp/blood-embedded-std-store \
  /tmp/blood-embedded build --target riscv32-unknown-none-elf --emit ir -o /tmp/esp32-rv32-bench-blood-ir >/dev/null

cd /home/johtok/Projects/esp32-rv32-bench
clang --target=riscv32-unknown-none-elf -march=rv32imc -mabi=ilp32 -c start_c3.S -o "$BUILD/objs/start_c3.o"
clang --target=riscv32-unknown-none-elf -march=rv32imc -mabi=ilp32 -ffreestanding -O2 -ffunction-sections -fdata-sections -c bench_harness.c -o "$BUILD/objs/bench_harness.o"

for f in /tmp/esp32-rv32-bench-blood-ir/*.ll; do
  b=$(basename "$f" .ll)
  [[ "$b" == "0000-entry" ]] && continue
  clang --target=riscv32-unknown-none-elf -march=rv32imc -mabi=ilp32 -ffreestanding "$OPT" -ffunction-sections -fdata-sections -Wno-override-module -c "$f" -o "$BUILD/objs/$b.o" 2>/dev/null
done

ld.lld -T memory_c3.ld --gc-sections -o "$BUILD/bench.elf" \
  "$BUILD/objs/start_c3.o" \
  "$BUILD/objs/bench_harness.o" \
  "$BUILD/objs"/0*.o \
  "$RUST_LIB" \
  "$LIBGCC"

$RV_BIN/riscv32-esp-elf-size "$BUILD/bench.elf" | tail -n 1
$RV_BIN/riscv32-esp-elf-nm -S --radix=d "$BUILD/bench.elf" | grep -E 'blood_crc32_bench\$|blood_dot_bench\$|blood_rtic_bench\$| (rust|blood)_(crc32|dot|rtic)_bench$' | sort -k4

scp -q "$BUILD/bench.elf" pi:/tmp/esp32-rv32-bench.elf
ssh -o ConnectTimeout=10 pi '
  set -e
  /home/pi/esp32-crnn-tools/bin/esptool --chip esp32c3 elf2image /tmp/esp32-rv32-bench.elf -o /tmp/esp32-rv32-bench.bin >/dev/null
  /home/pi/esp32-crnn-tools/bin/esptool --chip esp32c3 --port /dev/ttyACM1 load-ram /tmp/esp32-rv32-bench.bin >/dev/null
  /home/pi/esp32-crnn-tools/bin/python - << "PY"
import serial, time
s = serial.Serial("/dev/ttyACM1", 115200, timeout=0.5)
t_end = time.time() + 10.0
buf = b""
while time.time() < t_end:
    chunk = s.read(512)
    if chunk:
        buf += chunk
        print(chunk.decode("utf-8", "replace"), end="", flush=True)
        if b"BENCH_DONE" in buf:
            break
s.close()
PY
'
