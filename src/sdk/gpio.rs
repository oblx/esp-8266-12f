//! GPIO adapter for ESP8266.

pub type Pin = u8;

pub const PIN_LED: Pin = 2;
pub const PIN_BTN: Pin = 0;

/// Initialize GPIO subsystem.
pub fn init() {
	unsafe { crate::ffi::gpio_init() };
}

/// Set pin as output and drive high.
pub fn output_high(pin: Pin) {
	unsafe { crate::ffi::gpio_output_set(1 << pin, 0, 1 << pin, 0) };
}

/// Set pin as output and drive low.
pub fn output_low(pin: Pin) {
	unsafe { crate::ffi::gpio_output_set(0, 1 << pin, 1 << pin, 0) };
}

/// Disable output on pin (input mode).
pub fn disable_output(pin: Pin) {
	unsafe { crate::ffi::gpio_output_set(0, 0, 0, 1 << pin) };
}

/// Raw GPIO input register value.
pub fn input_get() -> u32 {
	unsafe { crate::ffi::gpio_input_get() }
}

/// Read pin input level (true = high).
pub fn input_high(pin: Pin) -> bool {
	(input_get() >> pin) & 1 == 1
}

/// Toggle pin output.
pub fn toggle(pin: Pin) {
	if input_high(pin) {
		output_low(pin);
	} else {
		output_high(pin);
	}
}
