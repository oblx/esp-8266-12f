# HTTP handlers
`espconn` is C-callback. No alloc → static fn pointer:
```rust
pub type RequestHandler = unsafe fn(*mut c_char, u16) -> &'static str;
http_server::start_with_handler(port, my_handler);
```
| module | duty |
|-|-|
| `http_server` | accept · recv · send · disconnect |
| `http_util` | path parse · status/JSON · static buffers |
| `http_routes` | stock full + GPIO-only |
| example | pick handler after `GOT_IP` |
Constraints: response `&'static` in static buf · one in-flight reply · small TCP backlog · new surface = new handler fn.
| example | handler |
|-|-|
| `blinky` | none |
| `sta_gpio` | `handle_gpio_request` |
| `sta_http` | `handle_request` |
