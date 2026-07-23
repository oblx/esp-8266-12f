#!/bin/bash
set -e
source ~/export-esp.sh
if [ -f .env ]; then set -a; source .env; set +a; fi
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
cargo +esp build --release -Zbuild-std=core,compiler_builtins
esptool --chip esp8266 elf2image --flash-size 4MB-c1 --flash-mode qio --version 2 \
  target/xtensa-esp8266-none-elf/release/esp-12f \
  -o target/user1.bin
esptool --port /dev/ttyUSB0 --baud 115200 write-flash --flash-size 4MB-c1 --flash-mode qio \
  0x0 "$HOME/esp/ESP8266_NONOS_SDK/bin/boot_v1.7.bin" \
  0x1000 target/user1.bin \
  0x3fc000 "$HOME/esp/ESP8266_NONOS_SDK/bin/esp_init_data_default_v08.bin" \
  0x3fe000 "$HOME/esp/ESP8266_NONOS_SDK/bin/blank.bin"
echo "Flash done. Monitor: stty -F /dev/ttyUSB0 115200 raw -echo && cat /dev/ttyUSB0"
