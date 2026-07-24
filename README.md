# 02-esp-12f — ESP8266 ESP-12F Firmware

> Rust `no_std` firmware for ESP8266 ESP-12F: STA Wi-Fi, HTTP server, LED/GPIO control via FFI to the Non-OS SDK v3.0.6 binary layer.

Author: Oblx &lt;code@oblx.dev&gt; | License: MIT OR Apache-2.0

## Hardware

- **Board**: ESP8266EX ESP-12F, 160MHz, 26MHz crystal
- **Port**: `/dev/ttyUSB0` (CH340 UART bridge)
- **LED**: GPIO2 (active-low blue LED)
- **Button**: GPIO0 (BOOT, active-low pull-up)
- **Flash**: 4MB (0x400000)

## Status

| Component | State |
|---|---|
| Boot | Stable: SDK init → `user_init` → `ets_run`, no reset loop |
| SDK patching | `build.rs` patches `libmain.a`, `libdriver.a`, `libphy.a` at compile time |
| Linker | `.text` (IRAM) before `.irom0.text` (IROM); SDK libs in IRAM, Rust in IROM |
| Wi-Fi | STA mode connects to SSID from `.env` and receives an IP |
| HTTP | `espconn` TCP server on port 80; REST endpoints work |
| LED | Boot sequence + on/off/blink via HTTP |
| GPIO | Output set/read via HTTP |

## Prerequisites

- Rust with the `esp` toolchain and `xtensa-esp8266-none-elf` target.
- `xtensa-lx106-elf-gcc` and binutils (tested with the Espressif 8.4.0 toolchain).
- `esptool` for flashing.
- A copy of `~/export-esp.sh` or equivalent environment setup for the toolchain.

The repo is otherwise self-contained: the Non-OS SDK static libraries and the
required flash init data are vendored under `vendor/`.

## Build

```bash
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$PATH"
cargo +esp build --release -Zbuild-std=core,compiler_builtins
```

## Flash

```bash
esptool --chip esp8266 elf2image \
  target/xtensa-esp8266-none-elf/release/esp-12f -o target/
esptool --port /dev/ttyUSB0 --baud 115200 write-flash --flash-size 4MB \
  0x00000 target/0x00000.bin \
  0x08000 target/0x08000.bin \
  0x3FB000 vendor/sdk-bin/blank.bin \
  0x3FC000 vendor/sdk-bin/esp_init_data_default_v08.bin
```

Or: `scripts/flash.sh`

### Flash layout

| Offset | Content |
|---|---|
| `0x00000` | IRAM + data segment (`0x00000.bin`, ~24KB) |
| `0x08000` | IROM segment (`0x08000.bin`, ~216KB) |
| `0x3FB000` | `blank.bin` (RF cal sector, 4KB) |
| `0x3FC000` | `esp_init_data_default_v08.bin` (PHY data, 128B) |

> First flash must include `blank.bin` + `esp_init_data_default_v08.bin`.
> Subsequent flashes can skip them if those sectors are already written.

## Monitor

Boot ROM + SDK output at 74880 baud, application output at 115200 baud:

```bash
python3 - <<'PY'
import serial, time
s = serial.Serial('/dev/ttyUSB0', 115200, timeout=1)
while True:
    print(s.read(256).decode('utf-8', 'replace'), end='')
    time.sleep(0.05)
PY
```

## Directory layout

```
02-esp-12f/
├── .cargo/config.toml      # Rust target + linker flags
├── Cargo.toml              # no_std binary, panic-halt dep
├── build.rs                # SDK lib patching + link args
├── link/
│   ├── link.x              # Custom linker script (IRAM-first layout)
│   └── eagle.rom.addr.v6.ld # ROM function addresses
├── vendor/sdk-libs/        # Vendored Non-OS SDK v3.0.6 archives
├── scripts/flash.sh        # Build + flash helper
├── .env.example            # STA SSID/pass + config template
└── src/
    ├── main.rs             # Module root (no_std, no_main)
    ├── boot/
    │   ├── mod.rs
    │   ├── bringup.rs      # user_pre_init, partition table, SDK overrides
    │   └── cache_enable.rs # IRAM asm: cache enable + handler + patch_apply
    ├── app/
    │   ├── mod.rs
    │   ├── config.rs       # Compile-time .env constants
    │   └── init.rs         # user_init, Wi-Fi/LED/timer/HTTP setup
    ├── hal/
    │   ├── mod.rs
    │   ├── gpio.rs         # GPIO MMIO abstraction
    │   ├── timer.rs        # SDK os_timer wrapper
    │   └── uart.rs         # UART output + baud setting
    ├── platform/
    │   ├── mod.rs
    │   ├── system.rs       # CPU freq, heap, init-done callback
    │   ├── timer.rs        # SDK os_timer API
    │   ├── wifi.rs         # Wi-Fi FFI wrappers
    │   ├── net.rs          # espconn FFI wrappers
    │   ├── wdt.rs          # Watchdog feed
    │   └── ffi/
    │       ├── externs.rs  # extern "C" SDK declarations + constants
    │       └── types.rs     # C ABI type definitions
    └── services/
        ├── mod.rs
        ├── led.rs          # LED on/off/blink/boot sequence
        ├── state.rs        # AtomicBool/AtomicU32 state
        ├── wifi_sta.rs     # STA init + event handler
        ├── http_server.rs  # espconn TCP server
        └── http_routes.rs  # HTTP routing + response building
```

## Boot flow

```
ROM boot loader
  → loads 0x00000.bin (IRAM segment) to 0x40100000
  → loads 0x08000.bin (IROM segment) to 0x40208000
  → jumps to call_user_start1 (0x401000xx, IRAM)

call_user_start1 (cache_enable.rs, IRAM asm):
  1. Set SpiFlashChip.chip_size = 4MB
  2. Set flash_size = 4MB, flash_map = 6
  3. Cache_Read_Enable(0, 0, 1)
  4. Install LoadStoreError handler (exception 3)
  5. Call patch_apply (SDK, IRAM)
  6. Call SDK call_user_start (IRAM)
     → sets vecbase
     → calls call_user_start_local (IRAM)
       → prints flash_id, system param
       → calls user_pre_init (our Rust, IROM)
         → registers partition table
       → RF cal init, PHY init
       → calls user_init (our Rust, IROM)
         → CPU 160MHz, GPIO, LED boot, blink timer
         → registers init_done_cb
       → enters ets_run (SDK event loop)

init_done callback (IROM):
  → register Wi-Fi event handler
  → set STA mode + config + connect + DHCP

wifi_event_cb (IROM):
  → on EVENT_STAMODE_GOT_IP, print IP and start HTTP server
```

## SDK integration

`build.rs` patches SDK static libs at compile time:
- **libmain.a**: Renames `system_partition_table_regist`, `system_param_load`, `system_param_save_with_protect`, `wifi_param_save_protect_with_check` to `__real_*` so our Rust overrides take effect. No-ops `system_param_load`, `system_param_save_with_protect`, `wifi_param_save_protect_with_check`, `Cache_Read_Enable_New`.
- **libdriver.a**: Renames `call_user_start1` to `__real_call_user_start1` so our asm wrapper takes entry.
- **libphy.a**: No-ops `fix_cache_bug` (disables IROM cache while running from IROM — breaks our flow).

Patched libs are placed in `OUT_DIR`; unpatched vendor libs are copied so the linker only finds our versions.

## Third-party assets

- `vendor/sdk-libs/*.a` and `vendor/sdk-bin/*.bin` are unmodified artifacts
  from the **Espressif ESP8266 Non-OS SDK v3.0.6**, redistributed under the
  Espressif MIT License. See `vendor/NOTICE.md`.
- `link/eagle.rom.addr.v6.ld` is the SDK ROM symbol address list.
- `link/link.x` is derived from the SDK `eagle.app.v6.ld` linker script and
  heavily modified for this Rust firmware layout.
- `panic-halt` is a crates.io dependency (MIT OR Apache-2.0).

All Rust source in `src/`, `build.rs`, and `scripts/flash.sh` are original
work licensed `MIT OR Apache-2.0`.

## Linker script (`link/link.x`)

- **MEMORY**: `iram1_0_seg` at `0x40100000` (32KB), `irom0_0_seg` at `0x40208000` (896KB)
- **SECTIONS order**: `.text` (IRAM) → `.irom0.text` (IROM, includes rodata) → `.data` → `.bss`
- `.text` captures: exception vectors, `.init`, `libmain.a`/`libdriver.a`/`libpp.a`/`libphy.a` `.text.*`/`.literal.*`, bare `.text`/`.literal`
- `.irom0.text` captures: IROM SDK libs (lwip, wpa, crypto, etc.), Rust `.text.*`/`.literal.*`, `.rodata` (merged to avoid dual IROM segments)
- IROM base at `0x40208000` (not `0x40201010`) to fit the 24KB IRAM segment without flash overlap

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

Copy `.env.example` to `.env` and edit before building.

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
- Two flash images: `0x00000.bin` (IRAM) + `0x08000.bin` (IROM).
- IROM base is `0x40208000`, not the SDK default `0x40201010` — needed for the 24KB IRAM segment.
- Flash map must be `6` (4MB, map 6). Set in `cache_enable.rs` asm and `bringup.rs`.
- First flash must include `blank.bin` at `0x3FB000` + `esp_init_data_default_v08.bin` at `0x3FC000`.
- `system_rf_cal_sector` is at `0x3ffedb2c` (BSS), `system_phy_init_sector` at `0x3ffedb10` — verify with `xtensa-lx106-elf-nm` if SDK version changes.
- `.rodata` merged into `.irom0.text` to avoid esptool "2 IROM segments" error.
- `build.rs` patches SDK libs in `OUT_DIR` — never modify `vendor/sdk-libs/` directly.
- Wi-Fi is STA only; AP removed.
- Boot ROM UART is 74880 baud; SDK switches to `ESP12F_BAUD` after `user_init`.
- `load_non_32_wide_handler` must be in IRAM (exception handler for unaligned IROM access).
- `patch_apply` must run from IRAM before SDK `call_user_start`.
