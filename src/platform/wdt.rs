//! Watchdog feed wrapper.

/// Feed the SDK soft watchdog.
pub fn feed() {
	unsafe { crate::platform::ffi::system_soft_wdt_feed() };
}
