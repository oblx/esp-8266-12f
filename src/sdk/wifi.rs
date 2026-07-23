//! Wi-Fi station adapter.

pub use crate::ffi::{
	EVENT_STAMODE_DISCONNECTED, EVENT_STAMODE_GOT_IP, STATION_CONNECTING,
	STATION_CONNECT_FAIL, STATION_GOT_IP, STATION_IDLE, STATION_NO_AP_FOUND,
	STATION_WRONG_PASSWORD, STATION_IF, STATION_MODE,
};
pub use crate::ffi::station_config as Config;
pub use crate::ffi::wifi_event_handler_cb_t as EventHandler;
pub use crate::ffi::ip_info as IpInfo;
pub use crate::ffi::System_Event_t as Event;

/// Set Wi-Fi opmode.
pub fn set_opmode(mode: u8) {
	unsafe { crate::ffi::wifi_set_opmode(mode) };
}

/// Register SDK event handler.
pub fn set_event_handler(cb: EventHandler) {
	unsafe { crate::ffi::wifi_set_event_handler_cb(cb) };
}

/// Set station config.
pub unsafe fn station_set_config(cfg: *mut Config) -> bool {
	crate::ffi::wifi_station_set_config(cfg) != 0
}

/// Connect to AP.
pub unsafe fn station_connect() -> bool {
	crate::ffi::wifi_station_connect() != 0
}

/// Disconnect from AP.
pub unsafe fn station_disconnect() -> bool {
	crate::ffi::wifi_station_disconnect() != 0
}

/// Enable/disable auto-connect.
pub unsafe fn station_set_auto_connect(set: u8) -> bool {
	crate::ffi::wifi_station_set_auto_connect(set) != 0
}

/// Get station connection status.
pub fn station_get_connect_status() -> u8 {
	unsafe { crate::ffi::wifi_station_get_connect_status() }
}

/// Start DHCP client.
pub unsafe fn station_dhcpc_start() -> bool {
	crate::ffi::wifi_station_dhcpc_start() != 0
}

/// Get STA IP info.
pub fn get_sta_ip_info(info: *mut IpInfo) -> bool {
	unsafe { crate::ffi::wifi_get_ip_info(STATION_IF, info) != 0 }
}
