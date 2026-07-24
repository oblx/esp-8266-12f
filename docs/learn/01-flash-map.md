# Flash map
Image header **byte3[7:4]** = `spi_size_map`.
| map | esptool | OTA2 | use |
|-|-|-|-|
| 4 | `4MB` | `0x81000` | reject if code wants map 6 |
| 6 | `4MB-c1` | `0x101000` | **this firmware** |
```bash
esptool elf2image --flash-size 4MB-c1 ...
esptool write-flash --flash-size 4MB-c1 ...   # rewrites header nibble
```
Fail signs: `mismatch map 6,spi_size_map 4` · partition bounds · `rf_cal[0] != 0x05` loop.
| offset | content |
|-|-|
| `0x00000` | IRAM image |
| `0x08000` | IROM image |
| `0x3FB000` | `vendor/sdk-bin/blank.bin` |
| `0x3FC000` | `vendor/sdk-bin/esp_init_data_default_v08.bin` |
