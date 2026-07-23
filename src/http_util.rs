//! HTTP request routing and response building.

use crate::sdk::system;
use core::ffi::c_char;

static mut RESP_BUF: [u8; 512] = [0; 512];
static mut RECV_BUF: [u8; 256] = [0; 256];

/// Handle raw TCP request data, return response slice.
pub unsafe fn handle_request(pdata: *mut c_char, len: u16) -> &'static str {
	let n = (len as usize).min(RECV_BUF.len() - 1);
	core::ptr::copy_nonoverlapping(pdata as *const u8, RECV_BUF.as_mut_ptr(), n);
	RECV_BUF[n] = 0;
	route(core::str::from_utf8_unchecked(&RECV_BUF[..n]))
}

fn route(req: &str) -> &'static str {
	let p = get_path(req);
	match p {
		"/" => resp_status(),
		"/led/on" => { crate::led::on(); resp_ok("LED on") }
		"/led/off" => { crate::led::off(); resp_ok("LED off") }
		p if p.starts_with("/led/blink") => {
			crate::led::blink(parse_ms(p));
			resp_ok("LED blinking")
		}
		p if p.starts_with("/gpio/") => handle_gpio(p),
		_ => resp_404(),
	}
}

fn get_path(req: &str) -> &str {
	let line = req.split('\n').next().unwrap_or("");
	let mut parts = line.split(' ');
	parts.next();
	parts.next().unwrap_or("/")
}

fn parse_ms(path: &str) -> u32 {
	if let Some(q) = path.find('?') {
		for pair in path[q + 1..].split('&') {
			if pair.starts_with("ms=") { return pair[3..].parse().unwrap_or(500); }
		}
	}
	500
}

fn handle_gpio(path: &str) -> &'static str {
	let mut parts = path.split('/');
	parts.next();
	parts.next();
	let pin: u8 = match parts.next().and_then(|s| s.parse().ok()) {
		Some(n) if n <= 15 => n,
		_ => return resp_404(),
	};
	match parts.next() {
		Some("high") => { crate::gpio::output_high(pin); resp_ok("GPIO high") }
		Some("low") => { crate::gpio::output_low(pin); resp_ok("GPIO low") }
		_ => resp_ok(if crate::gpio::input_high(pin) { "GPIO high" } else { "GPIO low" }),
	}
}

fn wifi_status() -> &'static str {
	crate::wifi::status_str()
}

// ── Response builders ─────────────────────────────────────────────

fn resp_ok(msg: &str) -> &'static str {
	unsafe { resp("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ", msg) }
}

fn resp_404() -> &'static str {
	unsafe { resp("HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: ", "404 Not Found") }
}

fn resp_status() -> &'static str {
	unsafe {
		let led = if crate::state::led_on() { "on" } else { "off" };
		let blink = if crate::state::led_blink() { "true" } else { "false" };
		let body = fmt_json(
			RESP_BUF.as_mut(), led, blink,
			crate::state::led_interval(),
			system::free_heap_size(),
			wifi_status(),
		);
		resp("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ", body)
	}
}

unsafe fn resp(h: &str, body: &str) -> &'static str {
	let mut p = 0;
	copy(RESP_BUF.as_mut(), &mut p, h);
	p += u32_to_buf(RESP_BUF.as_mut(), p, body.len() as u32);
	copy(RESP_BUF.as_mut(), &mut p, "\r\n\r\n");
	copy(RESP_BUF.as_mut(), &mut p, body);
	core::str::from_utf8_unchecked(&RESP_BUF[..p])
}

unsafe fn copy(buf: &mut [u8], pos: &mut usize, s: &str) {
	let n = s.as_bytes().len().min(buf.len() - *pos);
	core::ptr::copy_nonoverlapping(s.as_ptr(), buf.as_mut_ptr().add(*pos), n);
	*pos += n;
}

unsafe fn u32_to_buf(buf: &mut [u8], pos: usize, val: u32) -> usize {
	let mut t = [0u8; 10];
	let mut len = 0;
	let mut v = val;
	if v == 0 { t[0] = b'0'; len = 1; }
	else { while v > 0 { t[len] = b'0' + (v % 10) as u8; len += 1; v /= 10; } }
	for i in 0..len / 2 { let x = t[i]; t[i] = t[len - 1 - i]; t[len - 1 - i] = x; }
	let n = len.min(buf.len() - pos);
	core::ptr::copy_nonoverlapping(t.as_ptr(), buf.as_mut_ptr().add(pos), n);
	n
}

unsafe fn fmt_json<'a>(buf: &'a mut [u8], led: &str, blink: &str, itv: u32, heap: u32, wifi: &str) -> &'a str {
	let mut p = 0;
	copy(buf, &mut p, "{\"led\":\"");
	copy(buf, &mut p, led);
	copy(buf, &mut p, "\",\"blink\":");
	copy(buf, &mut p, blink);
	copy(buf, &mut p, ",\"interval\":");
	p += u32_to_buf(buf, p, itv);
	copy(buf, &mut p, ",\"heap\":");
	p += u32_to_buf(buf, p, heap);
	copy(buf, &mut p, ",\"wifi\":\"");
	copy(buf, &mut p, wifi);
	copy(buf, &mut p, "\"}");
	core::str::from_utf8_unchecked(&buf[..p])
}
