# Examples
Each exports `user_init` only.
| name | Wi-Fi | HTTP | proves |
|-|-|-|-|
| `blinky` | no | no | timer · GPIO · boot |
| `sta_gpio` | STA | GPIO | thin handler inject |
| `sta_http` | STA | full | end-to-end demo |
```bash
cp .env.example .env
scripts/flash.sh blinky|sta_gpio|sta_http
python3 scripts/monitor.py
```
STA needs `ESP12F_STA_SSID` / `ESP12F_STA_PASS`. App UART 115200; ROM 74880.
