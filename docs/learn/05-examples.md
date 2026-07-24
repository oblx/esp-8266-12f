# Examples

Each example is a `no_std` composition root exporting `user_init`.

| name | Wi-Fi | HTTP | proves |
|---|---|---|---|
| `blinky` | no | no | timer + GPIO + boot path only |
| `sta_gpio` | STA | GPIO routes | Wi-Fi + thin handler injection |
| `sta_http` | STA | full demo | end-to-end product shape |

```bash
cp .env.example .env   # fill SSID/pass for STA examples
scripts/flash.sh blinky
scripts/flash.sh sta_gpio
scripts/flash.sh sta_http
```

Build only:

```bash
source ~/export-esp.sh
cargo +esp build --release --example blinky -Zbuild-std=core,compiler_builtins
```

Serial: ROM 74880, app 115200. STA examples print `IP a.b.c.d` then serve port `ESP12F_WEB_PORT` (80).
