//! HTTP server using sdk::net TCP callbacks.

use crate::platform::net as n;
use crate::services::http_routes;
use core::ffi::{c_char, c_int, c_void};
use core::ptr;

unsafe extern "C" fn noop_cb(_arg: *mut c_void) {}
unsafe extern "C" fn noop_recon(_a: *mut c_void, _e: i8) {}
unsafe extern "C" fn noop_recv(_a: *mut c_void, _b: *mut c_char, _c: u16) {}

static mut S_ESPCONN: n::Espconn = n::Espconn {
	type_: n::ESPCONN_TCP as c_int,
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
		let tcp = ptr::addr_of_mut!(S_TCP);
		(*tcp).local_port = port as i32;

		let conn = ptr::addr_of_mut!(S_ESPCONN);
		(*conn).proto.tcp = tcp;
		(*conn).recv_callback = on_recv;
		(*conn).sent_callback = on_sent;
		(*conn).reverse = ptr::null_mut();

		n::accept(conn);
		n::set_opt(conn, n::ESPCONN_REUSEADDR);
		n::tcp_set_max_con_allow(conn, 4);
	}
}

unsafe extern "C" fn on_sent(arg: *mut c_void) {
	n::disconnect(arg as *mut n::Espconn);
}

unsafe extern "C" fn on_recv(arg: *mut c_void, pdata: *mut c_char, len: u16) {
	if len == 0 || pdata.is_null() {
		n::disconnect(arg as *mut n::Espconn);
		return;
	}
	let resp = http_routes::handle_request(pdata, len);
	let _ = n::send(arg as *mut n::Espconn, resp.as_ptr() as *mut u8, resp.len() as u16);
	n::disconnect(arg as *mut n::Espconn);
}
