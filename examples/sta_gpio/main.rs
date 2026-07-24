//! STA + HTTP GPIO surface (no LED routes).
//!
//! ```text
//! GET /              status JSON
//! GET /gpio/N        read
//! GET /gpio/N/high   drive high
//! GET /gpio/N/low    drive low
//! scripts/flash.sh sta_gpio
//! ```

#![no_std]
#![no_main]

mod config;

use esp_12f::hal::{gpio, uart};
use esp_12f::platform::{system, wifi};
use esp_12f::services::{http_routes, http_server, wifi_sta};

unsafe extern "C" fn wifi_event_cb(event: *mut wifi::Event) {
	if event.is_null() {
		return;
	}
	let ev = &*event;
	if ev.event == wifi::EVENT_STAMODE_GOT_IP {
		put_ip(ev.event_info.got_ip.ip);
		http_server::start_with_handler(config::WEB_PORT, http_routes::handle_gpio_request);
	}
}

unsafe fn put_u8(mut v: u8, buf: *mut u8) -> usize {
	let mut t = [0u8; 3];
	let mut n = 0;
	if v == 0 {
		t[0] = b'0';
		n = 1;
	} else {
		while v > 0 {
			t[n] = b'0' + (v % 10);
			n += 1;
			v /= 10;
		}
	}
	for i in 0..n {
		*buf.add(i) = t[n - 1 - i];
	}
	n
}

unsafe fn put_ip(ip: u32) {
	let mut s = [0u8; 24];
	let mut p = 0;
	for b in [b'I', b'P', b' '] {
		s[p] = b;
		p += 1;
	}
	for i in 0..4 {
		if i > 0 {
			s[p] = b'.';
			p += 1;
		}
		let octet = ((ip >> (i * 8)) & 0xff) as u8;
		p += put_u8(octet, s.as_mut_ptr().add(p));
	}
	s[p] = b'\n';
	p += 1;
	uart::puts(core::str::from_utf8_unchecked(&s[..p]));
}

#[no_mangle]
pub unsafe extern "C" fn user_init() {
	uart::set_baud(config::BAUD);
	uart::puts("sta_gpio\n");
	system::set_cpu_freq(160);
	gpio::init();
	system::init_done_cb(init_done);
}

unsafe extern "C" fn init_done() {
	uart::puts("done_cb\n");
	wifi_sta::set_event_handler(wifi_event_cb);
	wifi_sta::init_sta(config::STA_SSID, config::STA_PASS);
}
