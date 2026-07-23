# 02-esp-12f — ESP8266 ESP-12F Firmware

> Rust `no_std` firmware for ESP8266 ESP-12F: STA Wi-Fi, HTTP server, LED/GPIO control via FFI to the in-tree Non-OS SDK binary layer.
## Hardware

- **Board**: ESP8266EX ESP-12F, 160MHz, 26MHz crystal
- **Port**: `/dev/ttyUSB0` (CH340 UART bridge)
- **LED**: GPIO2 (active-low blue LED)
- **Button**: GPIO0 (BOOT, active-low pull-up)
## Ecosystem

| Component | Status |
|---|---|
| Non-OS SDK v3.0.6 | Vendored `lib/*.a` FFI layer |
| `xtensa-lx106-elf-gcc` 8.4.0 | Host toolchain at `~/esp/xtensa-lx106-elf/` |
| `esptool` 5.3.1 | Flashing via `elf2image` + `write-flash` |
| Boot + WDT | Stable: `user_init` completes, no reset loop |
| LED | Blinking under SDK `ets_run` / WDT timer |
| Wi-Fi | STA only; AP removed |
## Build

```bash
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$PATH"
cargo +esp build --release -Zbuild-std=core,compiler_builtins
```
## Flash

```bash
esptool --chip esp8266 elf2image --flash-size 4MB-c1 \
  target/xtensa-esp8266-none-elf/release/esp-12f -o target/
esptool --port /dev/ttyUSB0 --baud 115200 write-flash \
  0x00000 target/0x00000.bin \
  0x08000 target/0x08000.bin
```

Or: `scripts/flash.sh`
## Monitor

```bash
stty -F /dev/ttyUSB0 74880 raw -echo
cat /dev/ttyUSB0
```
## Directory layout

```
02-esp-12f/
├── .cargo/config.toml   # Rust target + linker flags
├── Cargo.toml          # STA-only no_std binary
├── build.rs            # SDK lib link + start.S compile
├── ld/                 # Linker scripts (was debug/ld)
│   ├── link.x
│   └── eagle.rom.addr.v6.ld
├── lib/                # Vendored Non-OS SDK archives
├── scripts/flash.sh    # Build + flash helper
├── .env                # STA SSID/pass + web/pin config
└── src/
    ├── start.S         # IRAM boot entry
    ├── main.rs         # user_init / app entry
    ├── sdk/            # Rust SDK spine (boot, gpio, net, system, timer, uart, wdt, wifi)
    ├── config.rs       # Compile-time .env constants
    ├── ffi/            # Non-OS C ABI types/externs
    ├── wifi.rs         # STA init
    ├── http.rs         # TCP server callbacks
    ├── http_util.rs    # HTTP routing
    ├── led.rs          # LED control
    ├── gpio.rs         # GPIO abstraction
    └── state.rs        # Atomic state
```
## SDK integration

`src/start.S` sets stack/vecbase, zeros BSS, sets flash map/partition sectors, enables cache, then calls `user_pre_init`, `user_init`, `wdt_init`, and enters `ets_run` with `system_soft_wdt_feed` fallback.
## HTTP endpoints

| Endpoint | Action |
|---|---|
| `GET /` | Status JSON |
| `GET /led/on` | LED on |
| `GET /led/off` | LED off |
| `GET /led/blink?ms=N` | Blink with `N` ms interval |
| `GET /gpio/N/high` | GPIO high |
| `GET /gpio/N/low` | GPIO low |
| `GET /gpio/N` | GPIO state |
## Configuration (`.env`)

| Variable | Default | Description |
|---|---|---|
| `ESP12F_STA_SSID` | (empty) | STA SSID |
| `ESP12F_STA_PASS` | (empty) | STA password |
| `ESP12F_WEB_PORT` | `80` | HTTP port |
| `ESP12F_LED_PIN` | `2` | LED pin |
| `ESP12F_BTN_PIN` | `0` | Button pin |
| `ESP12F_BAUD` | `115200` | UART baud |
## Gotchas

- `esptool`, not `espflash`.
- Two flash images: `0x00000.bin` + `0x08000.bin`.
- Flash map byte must be `6` (`4MB-c1`); irom0 at `0x40208000`.
- Partition table registration before `user_init`.
- Wi-Fi is STA only; AP removed.
