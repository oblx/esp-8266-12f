# Flash map (4MB-c1)

ESP8266 image header **byte3[7:4]** = `spi_size_map`.

| map | esptool name | partition OTA2 | RF/PHY/sys @ |
|---|---|---|---|
| 4 | `4MB` | `0x81000` | `0x3fb/c/d000` still, but **regist rejects** if code expects map 6 |
| 6 | `4MB-c1` | `0x101000` | `0x3fb000` / `0x3fc000` / `0x3fd000` |

This firmware uses **map 6**:

```bash
esptool elf2image --flash-size 4MB-c1 ...
esptool write-flash --flash-size 4MB-c1 ...
```

`write-flash` rewrites the header nibble. Mismatch symptoms:

- `mismatch map 6,spi_size_map 4`
- partition bounds fail → RF cal loop `rf_cal[0] != 0x05`

First image must also program:

| offset | file |
|---|---|
| `0x00000` | IRAM image |
| `0x08000` | IROM image |
| `0x3FB000` | `vendor/sdk-bin/blank.bin` |
| `0x3FC000` | `vendor/sdk-bin/esp_init_data_default_v08.bin` |
