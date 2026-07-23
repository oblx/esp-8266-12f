//! Wi-Fi station adapter.

pub use crate::platform::ffi::{
	EVENT_STAMODE_DISCONNECTED, EVENT_STAMODE_GOT_IP, STATION_CONNECTING,
	STATION_CONNECT_FAIL, STATION_GOT_IP, STATION_IDLE, STATION_NO_AP_FOUND,
	STATION_WRONG_PASSWORD, STATION_MODE,
};
pub use crate::platform::ffi::station_config as Config;
pub use crate::platform::ffi::wifi_event_handler_cb_t as EventHandler;
pub use crate::platform::ffi::System_Event_t as Event;

/// Set Wi-Fi opmode (saved to flash).
pub fn set_opmode(mode: u8) {
	unsafe { crate::platform::ffi::wifi_set_opmode(mode) };
}

/// Set current Wi-Fi opmode immediately (no flash wait).
pub fn set_opmode_current(mode: u8) {
	unsafe { crate::platform::ffi::wifi_set_opmode_current(mode) };
}

/// Set station config (saved to flash).
pub unsafe fn station_set_config(cfg: *mut Config) -> bool {
	crate::platform::ffi::wifi_station_set_config(cfg) != 0
}

/// Set current station config immediately.
pub unsafe fn station_set_config_current(cfg: *mut Config) -> bool {
	crate::platform::ffi::wifi_station_set_config_current(cfg) != 0
}

/// Register SDK event handler.
pub fn set_event_handler(cb: EventHandler) {
	unsafe { crate::platform::ffi::wifi_set_event_handler_cb(cb) };
}

/// Connect to AP.
pub unsafe fn station_connect() -> bool {
	crate::platform::ffi::wifi_station_connect() != 0
}

/// Enable/disable auto-connect.
pub unsafe fn station_set_auto_connect(set: u8) -> bool {
	crate::platform::ffi::wifi_station_set_auto_connect(set) != 0
}

/// Get station connection status.
pub fn station_get_connect_status() -> u8 {
	unsafe { crate::platform::ffi::wifi_station_get_connect_status() }
}

/// Start DHCP client.
pub unsafe fn station_dhcpc_start() -> bool {
	crate::platform::ffi::wifi_station_dhcpc_start() != 0
}
