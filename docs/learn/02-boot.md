# Boot path

```
ROM → load IRAM@0x40100000 + IROM@0x40208000
    → call_user_start1          # src/boot/cache_enable.rs (IRAM asm)
         normalize flashchip
         Cache_Read_Enable
         LoadStoreError handler
         patch_apply
         call_user_start        # SDK
              user_pre_init     # src/boot/bringup.rs
              RF + PHY
              user_init         # examples/*/user_init
              ets_run
```

## `flashchip`

- `flashchip` **pointer** lives at `0x3fffc714` (ROM symbol).
- Body is usually `0x3fffc718`.
- Fields: `deviceId, chip_size, block_size, sector_size, page_size, status_mask`.
- Partition regist bounds-checks against `chip_size`. Force `0x400000` before regist if ROM probe left a smaller value (`flash_id=0x0` is cosmetic ROM print).

## Partition regist

Call the **real** SDK function (`__real_system_partition_table_regist` via `build.rs` rename):

1. image map == `SPI_FLASH_SIZE_MAP` (6)
2. every partition end ≤ `flashchip->chip_size`
3. type-6 (`SYSTEM_PARAMETER`) address / `sector_size` == `system_param_sector_start`

`system_param_sector_start` is in **sector units** (`0x3fd`), not a byte address.

After success pin:

- `system_rf_cal_sector = 0x3fb`
- `system_phy_init_sector = 0x3fc`
- `system_param_sector_start = 0x3fd`

Use **linker symbols**, not hardcoded BSS addresses — layout shifts with code size.

## Baud

ROM logs @ **74880**. App may switch UART0 to `ESP12F_BAUD` (default 115200) in `user_init`.
