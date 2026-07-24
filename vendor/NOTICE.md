# Third-party vendored assets

This directory contains unmodified binary artifacts from the **Espressif
ESP8266 Non-OS SDK v3.0.6**. They are redistributed under the terms of the
Espressif MIT License reproduced below.

## What is vendored

- `sdk-libs/*.a` — precompiled SDK libraries required at link time:
  `libc.a`, `libcrypto.a`, `libdriver.a`, `libgcc.a`, `liblwip.a`,
  `libmain.a`, `libnet80211.a`, `libphy.a`, `libpp.a`, `libwpa.a`.
- `sdk-bin/blank.bin` — blank 4 KB sector used for RF calibration.
- `sdk-bin/esp_init_data_default_v08.bin` — default PHY initialization data.

## What is derived from the SDK

- `link/link.x` is derived from the Espressif `eagle.app.v6.ld` linker script
  and heavily modified for this Rust firmware layout.
- `link/eagle.rom.addr.v6.ld` is a list of ROM symbol addresses from the SDK
  linker scripts.

## Espressif MIT License

```
ESPRESSIF MIT License

Copyright (c) 2015 <ESPRESSIF SYSTEMS (SHANGHAI) PTE LTD>

Permission is hereby granted for use on ESPRESSIF SYSTEMS ESP8266 only, in
which case, it is free of charge, to any person obtaining a copy of this
software and associated documentation files (the "Software"), to deal in the
Software without restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
IN THE SOFTWARE.
```

The "ESP8266 only" usage restriction above applies to the vendored SDK
binaries; the Rust source code in this repository is licensed separately as
`MIT OR Apache-2.0` (see `LICENSE-MIT` and `LICENSE-APACHE`).
