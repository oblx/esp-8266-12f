# Boot
```
ROM → IRAM@0x40100000 + IROM@0x40208000
   → call_user_start1     src/boot/cache_enable.rs
        flashchip · Cache_Read_Enable · LSE · patch_apply
   → SDK call_user_start
        user_pre_init     src/boot/bringup.rs
        RF + PHY
        user_init         examples/*
        ets_run
```
**flashchip** pointer `@0x3fffc714` → body `@0x3fffc718` · force `chip_size=0x400000` before regist.
**partition regist** (real SDK `__real_*`):
1. image map == 6 (`4MB-c1`)
2. partition ends ≤ `chip_size`
3. `system_param_sector_start` = type-6 addr / 0x1000 (**sector**, e.g. `0x3fd`)
Pins after OK: `rf_cal=0x3fb` · `phy=0x3fc` · `sys=0x3fd` (linker symbols).
Baud: ROM 74880 · app `ESP12F_BAUD`.
