# Map
Rust `no_std` over **embedded** Non-OS SDK archives. No SDK download at build.
| Path | Role |
|-|-|
| `src/boot/` | IRAM entry · partition/RF glue |
| `src/hal/` | MMIO GPIO · UART · delay |
| `src/platform/` | thin C ABI FFI |
| `src/services/` | LED · STA · HTTP |
| `examples/*` | `user_init` composition roots |
| `vendor/sdk-libs/` | unmodified `.a` (embedded) |
| `vendor/sdk-bin/` | RF blank + PHY image (embedded) |
| `build.rs` | symbol rename → Rust override |
| `link/link.x` | IRAM-first boot layout |
**Law:** drive old Wi-Fi binaries from modern Rust; do not rewrite the radio.
