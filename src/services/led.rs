//! LED control module.
//!
//! Active-low blue LED on GPIO2. Boot sequence: on, then off.
//! Supports on/off/blink with configurable interval via HTTP.

use crate::hal::{gpio, timer as hal_timer};
use crate::platform::wdt;
use crate::services::state;

/// Initialize LED: turn on during boot, then off after delay.
pub fn boot_sequence() {
	gpio::output_high(gpio::PIN_LED);
	for _ in 0..2 {
		wdt::feed();
		hal_timer::delay_us(10_000);
	}
	gpio::output_low(gpio::PIN_LED);
}

/// Set LED on (active-low: drive high to turn on).
pub fn on() {
	state::set_led_blink(false);
	state::set_led_on(true);
	gpio::output_high(gpio::PIN_LED);
}

/// Set LED off (active-low: drive low to turn off).
pub fn off() {
	state::set_led_blink(false);
	state::set_led_on(false);
	gpio::output_low(gpio::PIN_LED);
}

/// Start blinking with given interval in ms.
pub fn blink(interval_ms: u32) {
	state::set_led_blink(true);
	state::set_led_interval(interval_ms);
}

/// Called from timer callback to toggle LED if in blink mode.
pub fn timer_tick() {
	if state::led_blink() {
		gpio::toggle(gpio::PIN_LED);
	}
}
