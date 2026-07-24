//! TCP HTTP over Non-OS `espconn`.
//!
//! `server` binds · `util` parses/builds · `routes` stock handlers.
//! Examples inject a `RequestHandler` after `GOT_IP`.

pub mod routes;
pub mod server;
pub mod util;

pub use routes::{handle_gpio_request, handle_request};
pub use server::{start, start_with_handler, RequestHandler};
