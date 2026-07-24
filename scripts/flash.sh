#!/bin/bash
set -e
source ~/export-esp.sh
if [ -f .env ]; then set -a; source .env; set +a; fi
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
cargo +esp build --release -Zbuild-std=core,compiler_builtins
esptool --chip esp8266 elf2image \
  target/xtensa-esp8266-none-elf/release/esp-12f \
  -o target/
esptool --port /dev/ttyUSB0 --baud 115200 write-flash --flash-size 4MB \
  0x00000 target/0x00000.bin \
  0x08000 target/0x08000.bin \
  0x3FB000 vendor/sdk-bin/blank.bin \
  0x3FC000 vendor/sdk-bin/esp_init_data_default_v08.bin
echo "Flash done. Monitor: python3 -c \"import serial,time; s=serial.Serial('/dev/ttyUSB0',115200,timeout=1); [print(s.read(256).decode('utf-8','replace'),end='') or time.sleep(0.05) for _ in iter(int,1)]\""
