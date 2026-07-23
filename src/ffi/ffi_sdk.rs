//! FFI extern declarations and constants for ESP8266 Non-OS SDK.

#![allow(non_camel_case_types)]
#![allow(dead_code)]

use super::ffi_types::*;
use core::ffi::{c_char, c_void};

extern "C" {
	// System
	pub fn system_partition_table_regist(table: *const partition_item_t, num: uint32, map: uint32) -> bool_t;
	pub fn system_get_free_heap_size() -> uint32;
	pub fn system_get_sdk_version() -> *const c_char;
	pub fn system_update_cpu_freq(freq: uint8) -> bool_t;
	pub fn system_soft_wdt_feed();

	// WiFi STA
	pub fn wifi_set_opmode(opmode: uint8) -> bool_t;
	pub fn wifi_get_ip_info(if_index: uint8, info: *mut ip_info) -> bool_t;
	pub fn wifi_set_event_handler_cb(cb: wifi_event_handler_cb_t);
	pub fn wifi_station_set_config(config: *mut station_config) -> bool_t;
	pub fn wifi_station_connect() -> bool_t;
	pub fn wifi_station_disconnect() -> bool_t;
	pub fn wifi_station_set_auto_connect(set: uint8) -> bool_t;
	pub fn wifi_station_get_connect_status() -> uint8;
	pub fn wifi_station_dhcpc_start() -> bool_t;
	pub fn wifi_station_dhcpc_stop() -> bool_t;

	// GPIO
	pub fn gpio_init();
	pub fn gpio_output_set(set_mask: uint32, clear_mask: uint32, enable_mask: uint32, disable_mask: uint32);
	pub fn gpio_input_get() -> uint32;

	// espconn TCP
	pub fn espconn_accept(espconn: *mut espconn) -> sint8;
	pub fn espconn_regist_connectcb(espconn: *mut espconn, cb: espconn_connect_callback) -> sint8;
	pub fn espconn_regist_recvcb(espconn: *mut espconn, cb: espconn_recv_callback) -> sint8;
	pub fn espconn_regist_sentcb(espconn: *mut espconn, cb: espconn_sent_callback) -> sint8;
	pub fn espconn_regist_disconcb(espconn: *mut espconn, cb: espconn_connect_callback) -> sint8;
	pub fn espconn_send(espconn: *mut espconn, psent: *mut uint8, length: u16) -> sint8;
	pub fn espconn_disconnect(espconn: *mut espconn) -> sint8;
	pub fn espconn_delete(espconn: *mut espconn) -> sint8;
	pub fn espconn_tcp_set_max_con_allow(espconn: *mut espconn, num: uint8) -> sint8;
	pub fn espconn_set_opt(espconn: *mut espconn, opt: uint8) -> sint8;

	// Timers
	pub fn ets_timer_setfn(ptimer: *mut c_void, pfunction: *const c_void, parg: *mut c_void);
	pub fn ets_timer_arm_new(ptimer: *mut c_void, time: uint32, repeat: bool_t, ms_flag: bool_t);
	pub fn ets_timer_disarm(ptimer: *mut c_void);
}

// ── Constants ─────────────────────────────────────────────────────

pub const STATION_MODE: uint8 = 0x01;
pub const STATION_IF: uint8 = 0x00;
pub const EVENT_STAMODE_DISCONNECTED: uint32 = 1;
pub const EVENT_STAMODE_GOT_IP: uint32 = 3;
pub const STATION_IDLE: uint8 = 0;
pub const STATION_CONNECTING: uint8 = 1;
pub const STATION_WRONG_PASSWORD: uint8 = 2;
pub const STATION_NO_AP_FOUND: uint8 = 3;
pub const STATION_CONNECT_FAIL: uint8 = 4;
pub const STATION_GOT_IP: uint8 = 5;
pub const ESPCONN_TCP: uint8 = 0x10;
pub const ESPCONN_REUSEADDR: uint8 = 0x01;
pub const SYSTEM_PARTITION_BOOTLOADER: uint32 = 1;
pub const SYSTEM_PARTITION_OTA_1: uint32 = 2;
pub const SYSTEM_PARTITION_OTA_2: uint32 = 3;
pub const SYSTEM_PARTITION_RF_CAL: uint32 = 4;
pub const SYSTEM_PARTITION_PHY_DATA: uint32 = 5;
pub const SYSTEM_PARTITION_SYSTEM_PARAMETER: uint32 = 6;
pub const SPI_FLASH_SIZE_MAP: uint32 = 6;
