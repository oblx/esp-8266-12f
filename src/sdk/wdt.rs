//! Watchdog feed wrapper.

/// Feed the SDK soft watchdog.
pub fn feed() {
	unsafe { crate::ffi::system_soft_wdt_feed() };
}
