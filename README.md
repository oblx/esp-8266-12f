# esp-8266-12f
ESP8266 ESP-12F · Rust `no_std` lib + examples over **embedded** Non-OS SDK binaries.
**MIT OR Apache-2.0** (Rust) · Espressif MIT ESP8266-only (`vendor/`) · Oblx \<code@oblx.dev\>
## Tree
```
src/
  boot/          IRAM entry, partitions
  hal/           GPIO UART delay
  platform/      SDK FFI
  services/
    http/        server · routes · util
    led|state|wifi_sta
examples/        blinky · sta_gpio · sta_http
vendor/          sdk-libs · sdk-bin (offline)
docs/            architecture · boot · flash · sdk · http · examples
scripts/         flash.sh · monitor.py
link/            linker + ROM symbols
```
Folder = domain. Open the folder; stop reading filenames as a bag.
## Run
```bash
cp .env.example .env
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
scripts/flash.sh blinky|sta_gpio|sta_http   # enforces 4MB-c1
python3 scripts/monitor.py
```
## Surface
| example | needs Wi-Fi | routes |
|-|-|-|
| `blinky` | no | LED blink only |
| `sta_gpio` | yes | `/` · `/gpio/N[/high\|low]` |
| `sta_http` | yes | + `/led/on\|off` · `/led/blink?ms=N` |
```rust
http::start_with_handler(port, http::handle_request);
```
## Facts
- Flash size flag: **`4MB-c1` only** (map 6) — see `docs/flash.md`
- Boot path: `docs/boot.md` · SDK renames: `docs/sdk.md`
- crates.io deps: **0** (`#[panic_handler]` in `src/lib.rs`)
- Dual Rust license = ecosystem default (Apache patent grant **or** MIT)
## Docs map
| file | SSOT for |
|-|-|
| `docs/architecture.md` | layers + dependency direction |
| `docs/boot.md` | ROM → user_init · flashchip · sectors |
| `docs/flash.md` | image header · offsets · esptool |
| `docs/sdk.md` | vendor + `build.rs` overrides |
| `docs/http.md` | handler injection |
| `docs/examples.md` | what each binary proves |
| `docs/ci.md` | Gitea Actions · GitHub mirror · key slots |
| `vendor/NOTICE.md` | Espressif terms |
| `AGENTS.md` | agent verify invariants |
## CI
Gitea source of truth · mirror to public GitHub on `main` · ship tags `ship/esp8266-12f-*` + kiosk poke. Zero hardcode in YAML — see `docs/ci.md`.
