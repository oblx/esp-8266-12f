//! FFI types matching ESP8266 Non-OS SDK headers.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use core::ffi::{c_char, c_int, c_void};

pub type sint8 = i8;
pub type uint8 = u8;
pub type sint16 = i16;
pub type uint16 = u16;
pub type sint32 = i32;
pub type uint32 = u32;
pub type uint64 = u64;
pub type size_t = usize;
pub type bool_t = u8;

// ── espconn.h types ───────────────────────────────────────────────

pub type espconn_connect_callback = unsafe extern "C" fn(arg: *mut c_void);
pub type espconn_reconnect_callback = unsafe extern "C" fn(arg: *mut c_void, err: sint8);
pub type espconn_recv_callback = unsafe extern "C" fn(arg: *mut c_void, pdata: *mut c_char, len: u16);
pub type espconn_sent_callback = unsafe extern "C" fn(arg: *mut c_void);

#[repr(C)]
pub struct esp_tcp {
	pub remote_port: c_int,
	pub local_port: c_int,
	pub local_ip: [uint8; 4],
	pub remote_ip: [uint8; 4],
	pub connect_callback: espconn_connect_callback,
	pub reconnect_callback: espconn_reconnect_callback,
	pub disconnect_callback: espconn_connect_callback,
	pub write_finish_fn: espconn_connect_callback,
}

#[repr(C)]
pub struct espconn {
	pub type_: uint8,
	pub state: uint8,
	pub proto: espconn_proto,
	pub recv_callback: espconn_recv_callback,
	pub sent_callback: espconn_sent_callback,
	pub link_cnt: uint8,
	pub reverse: *mut c_void,
}

#[repr(C)]
pub union espconn_proto {
	pub tcp: *mut esp_tcp,
	pub udp: *mut c_void,
}

// ── user_interface.h types ────────────────────────────────────────

#[repr(C)]
pub struct station_config {
	pub ssid: [uint8; 32],
	pub password: [uint8; 64],
	pub channel: uint8,
	pub bssid_set: uint8,
	pub bssid: [uint8; 6],
	pub threshold: wifi_fast_scan_threshold_t,
	pub open_and_wep_mode_disable: bool_t,
	pub all_channel_scan: bool_t,
}

#[repr(C)]
pub struct wifi_fast_scan_threshold_t {
	pub rssi: sint8,
	pub authmode: uint8,
}

#[repr(C)]
pub struct ip_info {
	pub ip: u32,
	pub netmask: u32,
	pub gw: u32,
}

#[repr(C)]
pub struct partition_item_t {
	pub type_: uint32,
	pub addr: uint32,
	pub size: uint32,
}

// ── WiFi event types ──────────────────────────────────────────────

#[repr(C)]
pub struct System_Event_t {
	pub event: uint32,
	pub event_info: Event_Info_u,
}

#[repr(C)]
pub union Event_Info_u {
	pub connected: Event_StaMode_Connected_t,
	pub disconnected: Event_StaMode_Disconnected_t,
	pub got_ip: Event_StaMode_Got_IP_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Event_StaMode_Connected_t {
	pub ssid: [uint8; 32],
	pub ssid_len: uint8,
	pub bssid: [uint8; 6],
	pub channel: uint8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Event_StaMode_Disconnected_t {
	pub ssid: [uint8; 32],
	pub ssid_len: uint8,
	pub bssid: [uint8; 6],
	pub reason: uint8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Event_StaMode_Got_IP_t {
	pub ip: u32,
	pub mask: u32,
	pub gw: u32,
}

pub type wifi_event_handler_cb_t = unsafe extern "C" fn(event: *mut System_Event_t);
