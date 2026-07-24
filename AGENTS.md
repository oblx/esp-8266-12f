# Agent notes
## Verify
```bash
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
set -a; source .env; set +a
cargo +esp build --release --examples -Zbuild-std=core,compiler_builtins
ESP12F_ESPTOOL_PREFIX="sudo -S -E" scripts/flash.sh blinky|sta_gpio|sta_http
python3 scripts/monitor.py
```
## Invariants
- Flash flag always **`4MB-c1`** (map 6), never bare `4MB`
- `system_param_sector_start` = **sector index**
- `flashchip` = **pointer** @ `0x3fffc714`
- SDK globals via linker symbols (BSS moves)
- Patch vendor libs only via `build.rs` → `OUT_DIR`
- Tabs · no new crates · docs ≤100 lines · doctrine not prose
## Layout
lib `src/` · apps `examples/*/user_init` · learn `docs/learn/` · SDK `vendor/`
## Future (not blocking OSS)
Host mock of `espconn` recv · optional `no_wifi` size strip · dialout udev (drop sudo)
