//! HTTP request routing and response building.

use crate::hal::gpio;
use crate::platform::system;
use crate::services::{led, state, wifi_sta};
use core::ffi::c_char;
use core::ptr::addr_of_mut;

const RESP_LEN: usize = 512;
const RECV_LEN: usize = 256;
static mut RESP_BUF: [u8; RESP_LEN] = [0; RESP_LEN];
static mut RECV_BUF: [u8; RECV_LEN] = [0; RECV_LEN];

/// Handle raw TCP request data, return response slice.
pub unsafe fn handle_request(pdata: *mut c_char, len: u16) -> &'static str {
let n = (len as usize).min(RECV_LEN - 1);
let dst = addr_of_mut!(RECV_BUF) as *mut u8;
core::ptr::copy_nonoverlapping(pdata as *const u8, dst, n);
*dst.add(n) = 0;
let bytes = core::slice::from_raw_parts(addr_of_mut!(RECV_BUF) as *const u8, n);
route(core::str::from_utf8_unchecked(bytes))
}

fn route(req: &str) -> &'static str {
let p = get_path(req);
match p {
"/" => resp_status(),
"/led/on" => { led::on(); resp_ok("LED on") }
"/led/off" => { led::off(); resp_ok("LED off") }
p if p.starts_with("/led/blink") => {
led::blink(parse_ms(p));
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
Some("high") => { gpio::output_high(pin); resp_ok("GPIO high") }
Some("low") => { gpio::output_low(pin); resp_ok("GPIO low") }
_ => resp_ok(if gpio::input_high(pin) { "GPIO high" } else { "GPIO low" }),
}
}

fn wifi_status() -> &'static str {
wifi_sta::status_str()
}

// -- Response builders ------------------------------------------------

fn resp_ok(msg: &str) -> &'static str {
unsafe { resp("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ", msg) }
}

fn resp_404() -> &'static str {
unsafe { resp("HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: ", "404 Not Found") }
}

fn resp_status() -> &'static str {
unsafe {
let led = if state::led_on() { "on" } else { "off" };
let blink = if state::led_blink() { "true" } else { "false" };
let mut body = [0u8; 128];
let body_len = fmt_json(
body.as_mut_ptr(), body.len(),
led, blink, state::led_interval(),
system::free_heap_size(), wifi_status(),
);
let body = core::str::from_utf8_unchecked(core::slice::from_raw_parts(body.as_ptr(), body_len));
resp("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ", body)
}
}

unsafe fn resp(h: &str, body: &str) -> &'static str {
let mut p = 0;
let base = addr_of_mut!(RESP_BUF) as *mut u8;
copy_ptr(base, &mut p, RESP_LEN, h);
p += u32_to_buf_ptr(base, p, RESP_LEN, body.len() as u32);
copy_ptr(base, &mut p, RESP_LEN, "\r\n\r\n");
copy_ptr(base, &mut p, RESP_LEN, body);
let bytes = core::slice::from_raw_parts(addr_of_mut!(RESP_BUF) as *const u8, p);
core::str::from_utf8_unchecked(bytes)
}

unsafe fn copy_ptr(out: *mut u8, pos: &mut usize, cap: usize, s: &str) {
let n = s.len().min(cap - *pos);
core::ptr::copy_nonoverlapping(s.as_ptr(), out.add(*pos), n);
*pos += n;
}

unsafe fn u32_to_buf_ptr(out: *mut u8, pos: usize, cap: usize, val: u32) -> usize {
let mut t = [0u8; 10];
let mut len = 0;
let mut v = val;
if v == 0 { t[0] = b'0'; len = 1; }
else { while v > 0 { t[len] = b'0' + (v % 10) as u8; len += 1; v /= 10; } }
for i in 0..len / 2 { let x = t[i]; t[i] = t[len - 1 - i]; t[len - 1 - i] = x; }
let n = len.min(cap - pos);
core::ptr::copy_nonoverlapping(t.as_ptr(), out.add(pos), n);
n
}

unsafe fn fmt_json(
out: *mut u8, cap: usize,
led: &str, blink: &str, itv: u32, heap: u32, wifi: &str,
) -> usize {
let mut p = 0;
copy_ptr(out, &mut p, cap, "{\"led\":\"");
copy_ptr(out, &mut p, cap, led);
copy_ptr(out, &mut p, cap, "\",\"blink\":");
copy_ptr(out, &mut p, cap, blink);
copy_ptr(out, &mut p, cap, ",\"interval\":");
p += u32_to_buf_ptr(out, p, cap, itv);
copy_ptr(out, &mut p, cap, ",\"heap\":");
p += u32_to_buf_ptr(out, p, cap, heap);
copy_ptr(out, &mut p, cap, ",\"wifi\":\"");
copy_ptr(out, &mut p, cap, wifi);
copy_ptr(out, &mut p, cap, "\"}");
p
}
