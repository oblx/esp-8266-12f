#!/bin/bash
set -e
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
cargo +esp build --release -Zbuild-std=core,compiler_builtins
esptool --chip esp8266 elf2image --flash-size 4MB-c1 \
  target/xtensa-esp8266-none-elf/release/esp-12f \
  -o target/
esptool --port /dev/ttyUSB0 --baud 115200 write-flash \
  0x00000 target/0x00000.bin \
  0x08000 target/0x08000.bin
echo "Flash done. Monitor: stty -F /dev/ttyUSB0 115200 raw -echo && cat /dev/ttyUSB0"
