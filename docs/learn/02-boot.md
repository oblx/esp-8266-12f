# Boot
```
ROM → IRAM@0x40100000 + IROM@0x40208000
   → call_user_start1          # src/boot/cache_enable.rs
        flashchip normalize · Cache_Read_Enable · LSE handler · patch_apply
   → SDK call_user_start
        user_pre_init          # src/boot/bringup.rs
        RF + PHY
        user_init              # examples/*
        ets_run
```
**flashchip:** pointer `@0x3fffc714` → body usually `@0x3fffc718` · fields `deviceId,chip_size,block_size,sector_size,page_size,status_mask` · force `chip_size=0x400000` before regist if probe undersized.
**partition regist** (real SDK via `__real_*`):
1. image map == `SPI_FLASH_SIZE_MAP` (6)
2. every partition end ≤ `flashchip->chip_size`
3. type-6 addr / sector_size == `system_param_sector_start` (**sector units**, e.g. `0x3fd`)
Post-success pins: `rf_cal=0x3fb` · `phy=0x3fc` · `sys_param=0x3fd` (linker symbols, not hardcoded BSS).
**baud:** ROM 74880 · app `ESP12F_BAUD` (115200 default).
