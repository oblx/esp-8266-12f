//! Blink GPIO2 with an ETS timer. No Wi-Fi, no HTTP.
//!
//! ```text
//! scripts/flash.sh blinky
//! ```

#![no_std]
#![no_main]

use core::ffi::c_void;
use core::ptr::addr_of_mut;
use esp_12f::hal::{gpio, uart};
use esp_12f::platform::{system, timer as sdk_timer};
use esp_12f::services::led;

static mut BLINK_TIMER: [u32; 8] = [0; 8];

unsafe extern "C" fn blink_cb(_arg: *mut c_void) {
	led::timer_tick();
}

#[no_mangle]
pub unsafe extern "C" fn user_init() {
	uart::set_baud(115_200);
	uart::puts("blinky\n");
	system::set_cpu_freq(160);
	gpio::init();
	led::boot_sequence();
	led::blink(500);
	sdk_timer::set_callback(addr_of_mut!(BLINK_TIMER) as *mut c_void, blink_cb, core::ptr::null_mut());
	sdk_timer::arm_ms(addr_of_mut!(BLINK_TIMER) as *mut c_void, 500, true);
	uart::puts("blinking\n");
}
