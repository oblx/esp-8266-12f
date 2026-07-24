# TODO

## Done
- [x] Lib + examples (`blinky`, `sta_gpio`, `sta_http`)
- [x] Generic HTTP handler injection (`RequestHandler`)
- [x] Vendored Non-OS SDK libs + RF/PHY bins
- [x] Real partition regist path (map 6 / flashchip / sector units)
- [x] Dual license MIT OR Apache-2.0
- [x] `docs/learn/*` boot/flash/SDK notes

## Next
- [ ] Host-side integration tests that mock `espconn` recv path
- [ ] Optional `no_wifi` feature to strip STA symbols for blinky size
- [ ] Document CH340 udev rules if non-sudo flash is desired
- [ ] Publish crate once public repo URL is final

## Build / flash
```bash
cp .env.example .env   # STA examples need SSID/pass
scripts/flash.sh blinky
scripts/flash.sh sta_http
python3 scripts/monitor.py
```
