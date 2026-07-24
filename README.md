# esp-12f
Rust `no_std` lib + examples for ESP8266 ESP-12F over **embedded** Non-OS SDK binaries. Revive old Wi-Fi stacks; don't rewrite the radio.
Author: Oblx \<code@oblx.dev\> · License: **MIT OR Apache-2.0** (Rust) · Espressif MIT (vendored SDK, ESP8266-only)
## Hardware
**SoC:** ESP8266EX @160MHz · **flash:** 4MB map `4MB-c1`/6 · **LED:** GPIO2 active-low · **UART:** ROM 74880 · app 115200
## Layout
```
src/{boot,hal,platform,services}   lib
examples/{blinky,sta_gpio,sta_http}
vendor/{sdk-libs,sdk-bin}          embedded .a + RF/PHY (no download)
docs/learn/                        doctrine
scripts/{flash.sh,monitor.py}
```
## Run
```bash
cp .env.example .env    # STA: ESP12F_STA_SSID/PASS
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
scripts/flash.sh blinky|sta_gpio|sta_http
python3 scripts/monitor.py
```
`write-flash` **must** use `--flash-size 4MB-c1` (map 6). Plain `4MB` breaks partition regist.
## Examples
| name | Wi-Fi | surface |
|-|-|-|
| `blinky` | no | GPIO2 blink |
| `sta_gpio` | yes | `/` · `/gpio/N[/high\|/low]` |
| `sta_http` | yes | + `/led/on\|off` · `/led/blink?ms=N` |
```bash
curl http://$IP/ ; curl http://$IP/led/on
```
## HTTP injection
```rust
pub type RequestHandler = unsafe fn(*mut c_char, u16) -> &'static str;
http_server::start_with_handler(port, http_routes::handle_request);
```
## Boot
`ROM → call_user_start1(cache+flashchip) → SDK → user_pre_init(real partition regist) → user_init → ets_run`
Flash nibble · flashchip pointer · sector units: `docs/learn/01-flash-map.md` · `02-boot.md`. SDK renames: `03-sdk-override.md`.
## Flash map
| offset | content |
|-|-|
| `0x00000` | IRAM+data |
| `0x08000` | IROM |
| `0x3FB000` | RF cal blank (first flash) |
| `0x3FC000` | PHY init |
## Status
Boot + real SDK partition regist · STA/DHCP · injectable HTTP · LED/GPIO · **0 crates.io deps** · SDK embedded under `vendor/`
## License split
| tree | license |
|-|-|
| Rust source | MIT OR Apache-2.0 |
| `vendor/sdk-*` | Espressif MIT (ESP8266-only) — `vendor/NOTICE.md` |
Dual Rust license: ecosystem default (patent grant via Apache, simple reuse via MIT).
## Learn
`docs/learn/00-map.md` · `01-flash-map.md` · `02-boot.md` · `03-sdk-override.md` · `04-http-handlers.md` · `05-examples.md` · `06-license-vendor.md`
