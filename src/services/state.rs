//! Global state for LED and GPIO control.
//!
//! Simple static mutable state accessible from callbacks.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static LED_ON: AtomicBool = AtomicBool::new(false);
static LED_BLINK: AtomicBool = AtomicBool::new(false);
static LED_INTERVAL: AtomicU32 = AtomicU32::new(500);

pub fn set_led_on(v: bool) {
	LED_ON.store(v, Ordering::Relaxed);
}

pub fn led_on() -> bool {
	LED_ON.load(Ordering::Relaxed)
}

pub fn set_led_blink(v: bool) {
	LED_BLINK.store(v, Ordering::Relaxed);
}

pub fn led_blink() -> bool {
	LED_BLINK.load(Ordering::Relaxed)
}

pub fn set_led_interval(ms: u32) {
	LED_INTERVAL.store(ms, Ordering::Relaxed);
}

pub fn led_interval() -> u32 {
	LED_INTERVAL.load(Ordering::Relaxed)
}
