# Vendored SDK
Unmodified **Espressif ESP8266 Non-OS SDK** archives + flash seeds. Embedded for offline builds.
| path | content |
|-|-|
| `sdk-libs/*.a` | libc crypto driver gcc lwip main net80211 phy pp wpa |
| `sdk-bin/blank.bin` | 4K RF cal seed |
| `sdk-bin/esp_init_data_default_v08.bin` | PHY init |
**Derived (not binary copies):** `link/link.x` (from `eagle.app.v6.ld`, heavily edited) · `link/eagle.rom.addr.v6.ld` (ROM symbol list).
## Espressif MIT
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
ESP8266-only restriction applies to vendored binaries. Rust source is `MIT OR Apache-2.0`.
