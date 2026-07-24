# SDK overrides (`build.rs`)

Vendor archives stay byte-identical under `vendor/sdk-libs/`. At build time they are copied into `OUT_DIR` and surgically renamed with `objcopy`.

| library | rename | why |
|---|---|---|
| `libmain.a` | `system_partition_table_regist` → `__real_*` | Rust wrapper preconditions flashchip + sector globals |
| `libmain.a` | `system_get_flash_size_map` → `__real_*` | force map 6 for other readers |
| `libmain.a` | param load/save + wifi param protect | no-op flaky flash param writes |
| `libdriver.a` | `call_user_start1` → `__real_*` | our IRAM entry owns cache enable |
| `libphy.a` | `fix_cache_bug` | must not disable IROM cache while running from IROM |

Pattern:

```text
SDK calls FOO
  → our #[no_mangle] FOO
       optional pre-work
       __real_FOO(...)
       optional post-work
```

Never edit the vendored `.a` files in place.
