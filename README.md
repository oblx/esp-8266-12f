# esp-12f

Rust `no_std` library + examples for **ESP8266 ESP-12F**, driving the **Non-OS SDK v3.0.6** binary stack through FFI.

Goal: revive an old Wi-Fi SDK with modern tooling — not reimplement the radio.

Author: Oblx \<code@oblx.dev\> · License: **MIT OR Apache-2.0**

## Hardware

| | |
|---|---|
| SoC | ESP8266EX @ 160 MHz, 26 MHz crystal |
| Module | ESP-12F, 4 MB flash (map **4MB-c1** / 6) |
| LED | GPIO2 active-low |
| UART | `/dev/ttyUSB0` (CH340): ROM 74880 · app 115200 |

## Tree

```
src/boot/          IRAM entry, partition + RF glue
src/hal/           GPIO / UART / delay (MMIO)
src/platform/      FFI wrappers + C types
src/services/      LED, STA, HTTP (injectable handler)
examples/blinky    timer blink, no Wi-Fi
examples/sta_gpio  STA + GPIO HTTP
examples/sta_http  STA + LED/GPIO HTTP
vendor/sdk-libs    Non-OS .a (unmodified)
vendor/sdk-bin     blank.bin + PHY init
docs/learn/        dense path notes
scripts/flash.sh   build+flash one example
```

## Quick start

```bash
cp .env.example .env          # set ESP12F_STA_SSID / ESP12F_STA_PASS
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"

scripts/flash.sh blinky       # LED only
scripts/flash.sh sta_http     # full demo
python3 scripts/monitor.py
```

Manual image path (map must stay **4MB-c1**):

```bash
cargo +esp build --release --example sta_http -Zbuild-std=core,compiler_builtins
esptool --chip esp8266 elf2image --flash-size 4MB-c1 \
  target/xtensa-esp8266-none-elf/release/examples/sta_http -o target/
esptool --port /dev/ttyUSB0 --baud 115200 write-flash --flash-size 4MB-c1 \
  0x00000 target/0x00000.bin \
  0x08000 target/0x08000.bin \
  0x3FB000 vendor/sdk-bin/blank.bin \
  0x3FC000 vendor/sdk-bin/esp_init_data_default_v08.bin
```

## Examples

| example | needs `.env` Wi-Fi | surface |
|---|---|---|
| `blinky` | no | GPIO2 blink via ETS timer |
| `sta_gpio` | yes | `GET /`, `/gpio/N[/high\|/low]` |
| `sta_http` | yes | + `/led/on\|off`, `/led/blink?ms=N` |

`sta_http` sample:

```bash
curl http://$IP/
curl http://$IP/led/on
curl http://$IP/gpio/2/low
```

## HTTP injection

```rust
pub type RequestHandler = unsafe fn(*mut c_char, u16) -> &'static str;
http_server::start_with_handler(port, http_routes::handle_request);
// or http_routes::handle_gpio_request / your own fn
```

See `docs/learn/04-http-handlers.md`.

## Boot (short)

```
ROM → call_user_start1 (cache + flashchip)
    → SDK call_user_start
         user_pre_init   # real partition regist, sector pins
         user_init       # example
         ets_run
```

Details: `docs/learn/02-boot.md`, flash nibble rules: `docs/learn/01-flash-map.md`, symbol renames: `docs/learn/03-sdk-override.md`.

## Flash layout

| offset | content |
|---|---|
| `0x00000` | IRAM + data |
| `0x08000` | IROM |
| `0x3FB000` | RF cal (`blank.bin` first flash) |
| `0x3FC000` | PHY init data |

## Status

| | |
|---|---|
| Boot | stable, real SDK partition regist |
| STA | associates, DHCP, `GOT_IP` |
| HTTP | `espconn` + injectable handler |
| LED/GPIO | service + routes |
| Deps | only `panic-halt` |

## Third-party

- `vendor/sdk-libs/*`, `vendor/sdk-bin/*`, `link/eagle.rom.addr.v6.ld`: Espressif Non-OS SDK v3.0.6 (Espressif MIT) — see `vendor/NOTICE.md`
- `link/link.x`: derived from SDK linker script, heavily modified
- All `src/`, `examples/`, `scripts/`, `docs/`, `build.rs`: MIT OR Apache-2.0

## Learn more

- `docs/learn/00-map.md` — orientation
- `docs/learn/01-flash-map.md` — why `4MB-c1`
- `docs/learn/02-boot.md` — flashchip + sectors
- `docs/learn/03-sdk-override.md` — `build.rs` renames
- `docs/learn/04-http-handlers.md` — request injection
- `docs/learn/05-examples.md` — what each binary proves
