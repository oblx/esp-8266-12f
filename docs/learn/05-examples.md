# Examples
Each exports `user_init`.
| name | Wi-Fi | HTTP | proves |
|-|-|-|-|
| `blinky` | no | no | timer · GPIO · boot |
| `sta_gpio` | STA | GPIO | Wi-Fi · thin handler |
| `sta_http` | STA | full | end-to-end demo |
```bash
cp .env.example .env   # STA need SSID/pass
scripts/flash.sh blinky|sta_gpio|sta_http
python3 scripts/monitor.py
cargo +esp build --release --example blinky -Zbuild-std=core,compiler_builtins
```
Serial: ROM 74880 · app 115200. STA prints `IP a.b.c.d` then serves `ESP12F_WEB_PORT`.
