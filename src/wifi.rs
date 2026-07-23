//! WiFi STA domain logic.

use crate::sdk::wifi as w;

/// Initialize station with SSID/password.
pub fn init_sta(ssid: &[u8], password: &[u8]) {
	unsafe {
		w::set_opmode(w::STATION_MODE);

		let mut cfg: w::Config = core::mem::zeroed();
		let ssid_len = ssid.len().min(31);
		let pass_len = password.len().min(63);
		core::ptr::copy_nonoverlapping(ssid.as_ptr(), cfg.ssid.as_mut_ptr(), ssid_len);
		core::ptr::copy_nonoverlapping(password.as_ptr(), cfg.password.as_mut_ptr(), pass_len);
		cfg.bssid_set = 0;
		cfg.open_and_wep_mode_disable = 0;
		cfg.all_channel_scan = 0;

		w::station_set_config(&mut cfg);
		w::station_set_auto_connect(1);
		w::station_connect();
		w::station_dhcpc_start();
	}
}

/// Get station IP info as (ip, mask, gw) u32 LE.
pub fn get_sta_ip() -> (u32, u32, u32) {
	unsafe {
		let mut info: w::IpInfo = core::mem::zeroed();
		w::get_sta_ip_info(&mut info);
		(info.ip, info.netmask, info.gw)
	}
}

/// Get station connect status.
pub fn sta_status() -> u8 {
	w::station_get_connect_status()
}

/// Human-readable status string.
pub fn status_str() -> &'static str {
	match sta_status() {
		w::STATION_IDLE => "idle",
		w::STATION_CONNECTING => "connecting",
		w::STATION_GOT_IP => "connected",
		w::STATION_WRONG_PASSWORD => "wrong_password",
		w::STATION_NO_AP_FOUND => "no_ap",
		w::STATION_CONNECT_FAIL => "connect_fail",
		_ => "unknown",
	}
}

/// Set SDK WiFi event handler callback.
pub fn set_event_handler(cb: w::EventHandler) {
	w::set_event_handler(cb);
}
