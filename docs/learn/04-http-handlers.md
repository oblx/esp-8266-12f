# HTTP handlers

`espconn` is callback C. The portable shape without alloc:

```rust
pub type RequestHandler = unsafe fn(*mut c_char, u16) -> &'static str;
http_server::start_with_handler(port, my_handler);
```

Layers:

| module | duty |
|---|---|
| `http_server` | accept, recv, send, disconnect |
| `http_util` | path parse, status/JSON builders, static buffers |
| `http_routes` | stock full + GPIO-only handlers |
| example | pick handler, start after `GOT_IP` |

Constraints:

- response `&'static str` lives in a static buffer → one in-flight response
- keep `tcp_set_max_con_allow` small
- add new surfaces by **new handler fn**, not by growing a global match forever

Examples:

- `blinky` — no HTTP
- `sta_gpio` — `handle_gpio_request`
- `sta_http` — `handle_request` (LED + GPIO + status)
