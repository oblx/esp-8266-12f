# Architecture
```
examples/*/user_init
        │
        ▼
src/services ──► src/hal (MMIO)
        │
        └──► src/platform (FFI) ──► vendor/sdk-libs/*.a
        │
src/boot ── IRAM entry + partition regist (before user_init)
```
| layer | path | owns |
|-|-|-|
| apps | `examples/*` | `user_init`, credentials, which handler |
| services | `src/services/` | LED, STA, `http/{server,routes,util}` |
| hal | `src/hal/` | GPIO · UART · busy-wait |
| platform | `src/platform/` | thin SDK C ABI |
| boot | `src/boot/` | cache enable · flashchip · partitions |
| vendor | `vendor/` | unmodified Non-OS archives + RF/PHY bins |
| link | `link/` | IRAM-first script + ROM symbols |
| build | `build.rs` | copy/rename `.a` → `OUT_DIR` |
| ci | `.gitea/workflows/` | validate · GitHub mirror · ship/kiosk |
**Law:** examples compose; lib does not embed Wi-Fi credentials or product routes beyond stock helpers.
