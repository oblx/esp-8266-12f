# SDK
`vendor/sdk-libs/*.a` stay byte-identical. `build.rs` copies → `OUT_DIR` → `objcopy` rename. Never edit vendor in place.
| lib | rename | why |
|-|-|-|
| `libmain.a` | `system_partition_table_regist` → `__real_*` | flashchip + sector preconditions |
| `libmain.a` | `system_get_flash_size_map` → `__real_*` | force map 6 |
| `libmain.a` | param load/save · wifi param protect | no-op flaky flash params |
| `libdriver.a` | `call_user_start1` → `__real_*` | IRAM entry |
| `libphy.a` | `fix_cache_bug` | must not disable IROM cache from IROM |
Pattern: `FOO` → our `#[no_mangle] FOO` → `__real_FOO`. Notice: `vendor/NOTICE.md` (Espressif MIT, ESP8266-only).
