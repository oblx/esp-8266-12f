# Agents
```bash
source ~/export-esp.sh
export PATH="$HOME/esp/xtensa-lx106-elf/bin:$HOME/.local/bin:$PATH"
set -a; source .env; set +a
cargo +esp build --release --examples -Zbuild-std=core,compiler_builtins
ESP12F_ESPTOOL_PREFIX="sudo -S -E" scripts/flash.sh sta_http
python3 scripts/monitor.py
```
| invariant | |
|-|-|
| flash flag | `4MB-c1` only |
| `system_param_sector_start` | sector index |
| `flashchip` | pointer `@0x3fffc714` |
| SDK globals | linker symbols |
| vendor `.a` | patch via `build.rs` only |
| layout | folder = domain · docs named by domain · no numbered dump folders |
| deps | no crates.io |
| ci yaml | vars+secrets only · no hostnames |
| mirror | `GH_DEPLOY_KEY` · strip `.gitea` before github push |
Future: host `espconn` mock · `no_wifi` size feature · dialout udev · xtensa compile on T3.
