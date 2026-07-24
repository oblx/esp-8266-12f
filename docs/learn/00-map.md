# Map

Self-contained Rust `no_std` port over **ESP8266 Non-OS SDK v3.0.6** binaries.

| Path | Role |
|---|---|
| `src/boot/` | IRAM entry + partition / RF-cal glue |
| `src/hal/` | MMIO GPIO, UART, busy-wait |
| `src/platform/` | thin FFI over SDK C ABI |
| `src/services/` | LED, STA, HTTP |
| `examples/*` | composition roots (`user_init`) |
| `vendor/sdk-libs/` | unmodified `.a` |
| `vendor/sdk-bin/` | RF blank + PHY init image |
| `build.rs` | rename symbols so Rust can override |
| `link/link.x` | IRAM-first layout for v1.x bootloader |

**Invariant:** prove old SDK archives can be driven from modern Rust without rewriting the Wi-Fi stack.
