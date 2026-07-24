//! Composition root: `user_init` and SDK callbacks for the STA+HTTP example.

use crate::config;
use core::ffi::c_void;
use core::ptr::addr_of_mut;
use esp_12f::hal::{gpio, uart};
use esp_12f::platform::{system, timer as sdk_timer, wifi};
use esp_12f::services::{http_routes, http_server, led, wifi_sta};

// ETS timer backing for LED blink.
static mut BLINK_TIMER: [u32; 8] = [0; 8];

/// LED blink timer callback.
unsafe extern "C" fn blink_cb(_arg: *mut c_void) {
	led::timer_tick();
}

/// Wi-Fi event callback: start HTTP once we have an IP.
unsafe extern "C" fn wifi_event_cb(event: *mut wifi::Event) {
	if event.is_null() { return; }
	let ev = &*event;
	put_u32(ev.event, b'E');
	if ev.event == wifi::EVENT_STAMODE_DISCONNECTED {
		put_u32(ev.event_info.disconnected.reason as u32, b'R');
	}
	match ev.event {
		wifi::EVENT_STAMODE_GOT_IP => {
			put_ip(ev.event_info.got_ip.ip);
			http_server::start_with_handler(config::WEB_PORT, http_routes::handle_request);
		}
		_ => {}
	}
}

unsafe fn put_u32(val: u32, prefix: u8) {
	let mut s = [0u8; 16];
	let mut p = 0;
	s[p] = prefix; p += 1;
	if val == 0 {
		s[p] = b'0'; p += 1;
	} else {
		let mut t = [0u8; 10];
		let mut n = 0;
		let mut v = val;
		while v > 0 { t[n] = b'0' + (v % 10) as u8; n += 1; v /= 10; }
		for i in 0..n { s[p + i] = t[n - 1 - i]; }
		p += n;
	}
	s[p] = b'\n'; p += 1;
	uart::puts(core::str::from_utf8_unchecked(&s[..p]));
}

unsafe fn put_u8(mut v: u8, buf: *mut u8) -> usize {
	let mut t = [0u8; 3];
	let mut n = 0;
	if v == 0 { t[0] = b'0'; n = 1; }
	else { while v > 0 { t[n] = b'0' + (v % 10); n += 1; v /= 10; } }
	for i in 0..n { *buf.add(i) = t[n - 1 - i]; }
	n
}

unsafe fn put_ip(ip: u32) {
	let mut s = [0u8; 24];
	let mut p = 0;
	for b in [b'I', b'P', b' '] { s[p] = b; p += 1; }
	for i in 0..4 {
		if i > 0 { s[p] = b'.'; p += 1; }
		let octet = ((ip >> (i * 8)) & 0xff) as u8;
		p += put_u8(octet, s.as_mut_ptr().add(p));
	}
	s[p] = b'\n'; p += 1;
	uart::puts(core::str::from_utf8_unchecked(&s[..p]));
}

/// Main application entry called by boot.S after system init.
#[no_mangle]
pub unsafe extern "C" fn user_init() {
	uart::set_baud(config::BAUD);
	uart::puts("user_init\n");
	system::set_cpu_freq(160);
	gpio::init();
	led::boot_sequence();
	led::blink(500);
	start_blink_timer();
	system::init_done_cb(init_done);
	uart::puts("init done\n");
}

unsafe extern "C" fn init_done() {
	uart::puts("done_cb\n");
	wifi_sta::set_event_handler(wifi_event_cb);
	wifi_sta::init_sta(config::STA_SSID, config::STA_PASS);
}

unsafe fn start_blink_timer() {
	sdk_timer::set_callback(
		addr_of_mut!(BLINK_TIMER) as *mut c_void,
		blink_cb,
		core::ptr::null_mut(),
	);
	sdk_timer::arm_ms(
		addr_of_mut!(BLINK_TIMER) as *mut c_void,
		esp_12f::services::state::led_interval(),
		true,
	);
}
