//! Pure-Rust GPIO via ESP8266 register MMIO.

pub type Pin = u8;

pub const PIN_LED: Pin = 2;

const GPIO_BASE: *mut u32 = 0x60000300 as *mut u32;
const OUT_W1TS: isize = 1;   // 0x04
const OUT_W1TC: isize = 2;   // 0x08
const ENABLE_W1TS: isize = 4; // 0x10
const ENABLE_W1TC: isize = 5; // 0x14
const IN: isize = 6;          // 0x18

/// GPIO subsystem init: no-op for basic output mode.
/// Pin-function setup is left at chip defaults; set/clear/enable registers do the work.
pub fn init() {}

/// Set `pin` as output and drive high.
pub fn output_high(pin: Pin) {
	let bit = 1u32 << pin;
	gpio_out_set(bit, 0, bit, 0);
}

/// Set `pin` as output and drive low.
pub fn output_low(pin: Pin) {
	let bit = 1u32 << pin;
	gpio_out_set(0, bit, bit, 0);
}

/// Raw GPIO input register value.
pub fn input_get() -> u32 {
	unsafe { core::ptr::read_volatile(GPIO_BASE.offset(IN)) }
}

/// Read `pin` input level (true = high).
pub fn input_high(pin: Pin) -> bool {
	(input_get() >> pin) & 1 == 1
}

/// Toggle `pin` output.
pub fn toggle(pin: Pin) {
	if input_high(pin) {
		output_low(pin);
	} else {
		output_high(pin);
	}
}

#[inline]
fn gpio_out_set(set_mask: u32, clear_mask: u32, enable_mask: u32, disable_mask: u32) {
	unsafe {
		core::ptr::write_volatile(GPIO_BASE.offset(OUT_W1TS), set_mask);
		core::ptr::write_volatile(GPIO_BASE.offset(OUT_W1TC), clear_mask);
		core::ptr::write_volatile(GPIO_BASE.offset(ENABLE_W1TS), enable_mask);
		core::ptr::write_volatile(GPIO_BASE.offset(ENABLE_W1TC), disable_mask);
	}
}
