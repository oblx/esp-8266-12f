# Agent notes

## Verify
```bash
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
set -a; source .env; set +a
cargo +esp build --release --examples -Zbuild-std=core,compiler_builtins
scripts/flash.sh blinky|sta_gpio|sta_http
python3 scripts/monitor.py
```

## Invariants
- Flash size flag is always **`4MB-c1`** (map 6), never bare `4MB`.
- `system_param_sector_start` is a **sector index**.
- `flashchip` is a **pointer** at `0x3fffc714`.
- Prefer linker symbols for SDK globals; BSS addresses move.
- Do not edit `vendor/sdk-libs/*` in place — patch via `build.rs` into `OUT_DIR`.
- Tabs in Rust/shell; keep handlers free of new crates.

## Layout
- Library: `src/lib.rs` → boot/hal/platform/services
- Apps: `examples/*/user_init`
- Learn: `docs/learn/*.md`
