//! Stock HTTP handlers built from `http_util` + services.
//!
//! Examples may inject these via `http_server::start_with_handler`, or ship
//! their own `unsafe fn(*mut c_char, u16) -> &'static str`.

use crate::hal::gpio;
use crate::platform::system;
use crate::services::http_util as http;
use crate::services::{led, state, wifi_sta};
use core::ffi::c_char;

/// Full demo handler: status + LED + GPIO.
pub unsafe fn handle_request(pdata: *mut c_char, len: u16) -> &'static str {
	route(http::request_str(pdata, len))
}

/// GPIO-only handler (status includes LED state if services still drive it).
pub unsafe fn handle_gpio_request(pdata: *mut c_char, len: u16) -> &'static str {
	route_gpio(http::request_str(pdata, len))
}

fn route(req: &str) -> &'static str {
	let p = http::path(req);
	match p {
		"/" => status(),
		"/led/on" => {
			led::on();
			http::ok("LED on")
		}
		"/led/off" => {
			led::off();
			http::ok("LED off")
		}
		p if p.starts_with("/led/blink") => {
			led::blink(http::query_ms(p));
			http::ok("LED blinking")
		}
		p if p.starts_with("/gpio/") => gpio_route(p),
		_ => http::not_found(),
	}
}

fn route_gpio(req: &str) -> &'static str {
	let p = http::path(req);
	match p {
		"/" => status(),
		p if p.starts_with("/gpio/") => gpio_route(p),
		_ => http::not_found(),
	}
}

fn gpio_route(path: &str) -> &'static str {
	let pin = match http::gpio_pin(path) {
		Some(n) => n,
		None => return http::not_found(),
	};
	match http::gpio_action(path) {
		Some("high") => {
			gpio::output_high(pin);
			http::ok("GPIO high")
		}
		Some("low") => {
			gpio::output_low(pin);
			http::ok("GPIO low")
		}
		_ => http::ok(if gpio::input_high(pin) {
			"GPIO high"
		} else {
			"GPIO low"
		}),
	}
}

fn status() -> &'static str {
	unsafe {
		let led_s = if state::led_on() { "on" } else { "off" };
		let blink_s = if state::led_blink() { "true" } else { "false" };
		let mut body = [0u8; 128];
		let n = http::fmt_status_json(
			body.as_mut_ptr(),
			body.len(),
			led_s,
			blink_s,
			state::led_interval(),
			system::free_heap_size(),
			wifi_sta::status_str(),
		);
		let body = core::str::from_utf8_unchecked(core::slice::from_raw_parts(body.as_ptr(), n));
		http::json(body)
	}
}
