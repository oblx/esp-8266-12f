//! HTTP server using sdk::net TCP callbacks.

use crate::http_util;
use crate::sdk::net as n;
use core::ffi::{c_char, c_void};
use core::ptr;

unsafe extern "C" fn noop_cb(_arg: *mut c_void) {}
unsafe extern "C" fn noop_recon(_a: *mut c_void, _e: i8) {}
unsafe extern "C" fn noop_recv(_a: *mut c_void, _b: *mut c_char, _c: u16) {}

static mut S_ESPCONN: n::Espconn = n::Espconn {
	type_: n::ESPCONN_TCP,
	state: 0,
	proto: n::Proto { tcp: ptr::null_mut() },
	recv_callback: noop_recv,
	sent_callback: noop_cb,
	link_cnt: 0,
	reverse: ptr::null_mut(),
};

static mut S_TCP: n::Tcp = n::Tcp {
	remote_port: 0,
	local_port: 80,
	local_ip: [0; 4],
	remote_ip: [0; 4],
	connect_callback: noop_cb,
	reconnect_callback: noop_recon,
	disconnect_callback: noop_cb,
	write_finish_fn: noop_cb,
};

/// Start HTTP server on given port.
pub fn start(port: u16) {
	unsafe {
		S_TCP.local_port = port as i32;
		S_ESPCONN.proto.tcp = &mut S_TCP as *mut n::Tcp;
		S_ESPCONN.recv_callback = on_recv;
		S_ESPCONN.sent_callback = on_sent;
		S_ESPCONN.reverse = ptr::null_mut();
		n::tcp_set_max_con_allow(&mut S_ESPCONN, 4);
		n::set_opt(&mut S_ESPCONN, n::ESPCONN_REUSEADDR);
		n::accept(&mut S_ESPCONN);
	}
}

unsafe extern "C" fn on_sent(_arg: *mut c_void) {}

unsafe extern "C" fn on_recv(arg: *mut c_void, pdata: *mut c_char, len: u16) {
	if len == 0 || pdata.is_null() { return; }
	let resp = http_util::handle_request(pdata, len);
	n::send(arg as *mut n::Espconn, resp.as_ptr() as *mut u8, resp.len() as u16);
	n::disconnect(arg as *mut n::Espconn);
}
