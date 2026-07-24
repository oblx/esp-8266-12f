# HTTP
```rust
pub type RequestHandler = unsafe fn(*mut c_char, u16) -> &'static str;
http::start_with_handler(port, http::handle_request);
```
| module | path | duty |
|-|-|-|
| server | `src/services/http/server.rs` | accept · recv · send · disconnect |
| util | `src/services/http/util.rs` | path · JSON/text builders · static bufs |
| routes | `src/services/http/routes.rs` | stock full + GPIO-only |
Constraints: `&'static` response buffer · one in-flight reply · small TCP backlog · new product surface = new handler in the **example**, not forever growth in lib.
| example | handler |
|-|-|
| `blinky` | none |
| `sta_gpio` | `handle_gpio_request` |
| `sta_http` | `handle_request` |
