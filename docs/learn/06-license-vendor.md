# License · vendor
**Rust source** (`src/`, `examples/`, `scripts/`, `docs/`, `build.rs`): **MIT OR Apache-2.0**. Dual license = standard Rust ecosystem choice: consumers pick either. Files: `LICENSE-MIT`, `LICENSE-APACHE`.
**Why not MIT-only:** Apache-2.0 adds explicit patent grant; dual keeps MIT-only freer while satisfying patent-sensitive downstream.
**Vendored SDK** (`vendor/sdk-libs/*`, `vendor/sdk-bin/*`, ROM ld bits): Espressif Non-OS SDK, Espressif MIT (**ESP8266-only**). Embedded in-repo — **no network fetch at build**. See `vendor/NOTICE.md`.
**Derived:** `link/link.x` from SDK linker script (heavily modified).
**Deps:** none on crates.io. `#[panic_handler]` is local in `src/lib.rs`.
