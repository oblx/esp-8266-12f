# SDK override
Vendor `.a` stay byte-identical under `vendor/`. `build.rs` copies → `OUT_DIR` → `objcopy` rename.
| lib | rename | why |
|-|-|-|
| `libmain.a` | `system_partition_table_regist` → `__real_*` | precondition flashchip + sectors |
| `libmain.a` | `system_get_flash_size_map` → `__real_*` | force map 6 |
| `libmain.a` | param load/save · wifi param protect | no-op flaky flash params |
| `libdriver.a` | `call_user_start1` → `__real_*` | IRAM entry owns cache enable |
| `libphy.a` | `fix_cache_bug` | must not kill IROM cache from IROM |
Pattern: `FOO` → our `#[no_mangle] FOO` → optional pre → `__real_FOO` → optional post. Never edit vendored archives in place.
