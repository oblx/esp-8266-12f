//! ESP-12F firmware: Wi-Fi STA + HTTP server + LED/GPIO control.
//!
//! Entry points: user_pre_init (partition table), user_init (main).
//! SDK libmain provides call_user_start1 reset vector.

#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

mod config;
mod ffi;
mod gpio;
mod http;
mod http_util;
mod led;
mod sdk;
mod state;
mod wifi;

use core::ffi::c_void;
use panic_halt as _;

// Timer for LED blink (ETSTimer = 5 fields, 8 u32s is safe)
static mut BLINK_TIMER: [u32; 8] = [0; 8];

/// LED blink timer callback.
unsafe extern "C" fn blink_cb(_arg: *mut c_void) {
	led::timer_tick();
}

/// WiFi event handler for STA mode.
unsafe extern "C" fn wifi_event_cb(event: *mut sdk::wifi::Event) {
	if event.is_null() { return; }
	let ev = &*event;
	match ev.event {
		sdk::wifi::EVENT_STAMODE_GOT_IP => {
			http::start(config::WEB_PORT);
		}
		sdk::wifi::EVENT_STAMODE_DISCONNECTED => {}
		_ => {}
	}
}

/// Called by SDK after system init. Our main entry point.
#[no_mangle]
pub unsafe extern "C" fn user_init() {
	sdk::uart::puts("user_init\n");
	sdk::boot::set_cpu_freq(160);
	gpio::init();
	led::boot_sequence();
	// init_wifi(); // enable once WDT/ets_run is stable
	led::blink(500);
	start_blink_timer();
	sdk::uart::puts("init done\n");
}

/// Initialize WiFi as station.
unsafe fn init_wifi() {
	wifi::set_event_handler(wifi_event_cb);
	wifi::init_sta(config::STA_SSID, config::STA_PASS);
}

/// Set up repeating blink timer with current interval.
unsafe fn start_blink_timer() {
	sdk::timer::set_callback(
		BLINK_TIMER.as_mut_ptr() as *mut c_void,
		blink_cb,
		core::ptr::null_mut(),
	);
	sdk::timer::arm_ms(
		BLINK_TIMER.as_mut_ptr() as *mut c_void,
		state::led_interval(),
		true,
	);
}
