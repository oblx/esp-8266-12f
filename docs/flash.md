# Flash
Header **byte3[7:4]** = `spi_size_map`. This tree requires **map 6**.
| map | esptool | meaning |
|-|-|-|
| 4 | `4MB` | wrong for this partition table |
| 6 | `4MB-c1` | OTA2 `@0x101000` · RF/PHY/sys `@0x3fb/c/d000` |
```bash
esptool elf2image --flash-size 4MB-c1 ...
esptool write-flash --flash-size 4MB-c1 ...   # rewrites nibble
scripts/flash.sh blinky|sta_gpio|sta_http
```
Fail: `mismatch map 6,spi_size_map 4` · partition bounds · `rf_cal[0] != 0x05` loop.
| offset | image |
|-|-|
| `0x00000` | IRAM |
| `0x08000` | IROM |
| `0x3FB000` | `vendor/sdk-bin/blank.bin` |
| `0x3FC000` | `vendor/sdk-bin/esp_init_data_default_v08.bin` |
