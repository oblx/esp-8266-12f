# TODO — ESP8266 ESP-12F Firmware

## Status

All tracked issues are resolved. The firmware boots, connects to Wi-Fi, and serves the REST endpoints.

## Build + flash quick reference

```bash
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
cargo +esp build --release -Zbuild-std=core,compiler_builtins
esptool --chip esp8266 elf2image target/xtensa-esp8266-none-elf/release/esp-12f -o target/
esptool --port /dev/ttyUSB0 --baud 115200 write-flash --flash-size 4MB \
  0x00000 target/0x00000.bin \
  0x08000 target/0x08000.bin \
  0x3FB000 "$HOME/esp/ESP8266_NONOS_SDK/bin/blank.bin" \
  0x3FC000 "$HOME/esp/ESP8266_NONOS_SDK/bin/esp_init_data_default_v08.bin"
```

## Open source checklist

- [x] Fix `usconn fail` / `espconn` TCP server setup
- [x] Verify Wi-Fi STA association and `EVENT_STAMODE_GOT_IP`
- [x] Verify UART baud transition (74880 ROM → 115200 app)
- [x] Verify LED and GPIO REST endpoints
- [x] Remove backup / unused files
- [x] Replace tracked `.env` with `.env.example`
- [x] Add `LICENSE-APACHE` for `MIT OR Apache-2.0` license
- [x] Update `README.md` and `TODO.md`
