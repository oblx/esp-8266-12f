//! Minimal HTTP parse + response helpers for no_std handlers.
//!
//! Handlers return a full response living in a static buffer. Concurrent
//! requests share that buffer — keep the TCP accept backlog low (see server).

use core::ffi::c_char;
use core::ptr::addr_of_mut;

const RESP_LEN: usize = 512;
const RECV_LEN: usize = 256;
static mut RESP_BUF: [u8; RESP_LEN] = [0; RESP_LEN];
static mut RECV_BUF: [u8; RECV_LEN] = [0; RECV_LEN];

/// Copy raw TCP bytes into a NUL-terminated scratch buffer and return UTF-8.
pub unsafe fn request_str(pdata: *mut c_char, len: u16) -> &'static str {
	let n = (len as usize).min(RECV_LEN - 1);
	let dst = addr_of_mut!(RECV_BUF) as *mut u8;
	core::ptr::copy_nonoverlapping(pdata as *const u8, dst, n);
	*dst.add(n) = 0;
	let bytes = core::slice::from_raw_parts(addr_of_mut!(RECV_BUF) as *const u8, n);
	core::str::from_utf8_unchecked(bytes)
}

/// First request-target from a request line (`GET /path?q=1 HTTP/1.1`).
pub fn path(req: &str) -> &str {
	let line = req.split('\n').next().unwrap_or("");
	let mut parts = line.split(' ');
	parts.next();
	parts.next().unwrap_or("/")
}

/// Query `ms=` with default 500.
pub fn query_ms(path: &str) -> u32 {
	if let Some(q) = path.find('?') {
		for pair in path[q + 1..].split('&') {
			if let Some(v) = pair.strip_prefix("ms=") {
				return v.parse().unwrap_or(500);
			}
		}
	}
	500
}

/// Parse `/gpio/<n>/...` → pin number when n ≤ 15.
pub fn gpio_pin(path: &str) -> Option<u8> {
	let mut parts = path.split('/');
	parts.next()?; // ""
	if parts.next()? != "gpio" {
		return None;
	}
	let pin: u8 = parts.next()?.parse().ok()?;
	if pin > 15 {
		return None;
	}
	Some(pin)
}

/// Path segment after `/gpio/<n>/`.
pub fn gpio_action(path: &str) -> Option<&str> {
	let mut parts = path.split('/');
	parts.next()?;
	parts.next()?; // gpio
	parts.next()?; // pin
	parts.next()
}

pub fn ok(body: &str) -> &'static str {
	unsafe { resp("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ", body) }
}

pub fn json(body: &str) -> &'static str {
	unsafe {
		resp(
			"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ",
			body,
		)
	}
}

pub fn not_found() -> &'static str {
	unsafe {
		resp(
			"HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: ",
			"404 Not Found",
		)
	}
}

/// Format a small status JSON into `out`, return length.
pub unsafe fn fmt_status_json(
	out: *mut u8,
	cap: usize,
	led: &str,
	blink: &str,
	interval: u32,
	heap: u32,
	wifi: &str,
) -> usize {
	let mut p = 0;
	copy(out, &mut p, cap, "{\"led\":\"");
	copy(out, &mut p, cap, led);
	copy(out, &mut p, cap, "\",\"blink\":");
	copy(out, &mut p, cap, blink);
	copy(out, &mut p, cap, ",\"interval\":");
	p += u32_digits(out, p, cap, interval);
	copy(out, &mut p, cap, ",\"heap\":");
	p += u32_digits(out, p, cap, heap);
	copy(out, &mut p, cap, ",\"wifi\":\"");
	copy(out, &mut p, cap, wifi);
	copy(out, &mut p, cap, "\"}");
	p
}

unsafe fn resp(header: &str, body: &str) -> &'static str {
	let mut p = 0;
	let base = addr_of_mut!(RESP_BUF) as *mut u8;
	copy(base, &mut p, RESP_LEN, header);
	p += u32_digits(base, p, RESP_LEN, body.len() as u32);
	copy(base, &mut p, RESP_LEN, "\r\n\r\n");
	copy(base, &mut p, RESP_LEN, body);
	let bytes = core::slice::from_raw_parts(addr_of_mut!(RESP_BUF) as *const u8, p);
	core::str::from_utf8_unchecked(bytes)
}

unsafe fn copy(out: *mut u8, pos: &mut usize, cap: usize, s: &str) {
	let n = s.len().min(cap.saturating_sub(*pos));
	core::ptr::copy_nonoverlapping(s.as_ptr(), out.add(*pos), n);
	*pos += n;
}

unsafe fn u32_digits(out: *mut u8, pos: usize, cap: usize, val: u32) -> usize {
	let mut t = [0u8; 10];
	let mut len = 0;
	let mut v = val;
	if v == 0 {
		t[0] = b'0';
		len = 1;
	} else {
		while v > 0 {
			t[len] = b'0' + (v % 10) as u8;
			len += 1;
			v /= 10;
		}
	}
	for i in 0..len / 2 {
		t.swap(i, len - 1 - i);
	}
	let n = len.min(cap.saturating_sub(pos));
	core::ptr::copy_nonoverlapping(t.as_ptr(), out.add(pos), n);
	n
}
