//! espconn TCP adapter.

pub use crate::platform::ffi::{
	esp_tcp as Tcp, espconn as Espconn, espconn_proto as Proto,
	ESPCONN_REUSEADDR, ESPCONN_TCP,
};

pub unsafe fn tcp_set_max_con_allow(conn: *mut Espconn, num: u8) -> i8 {
	crate::platform::ffi::espconn_tcp_set_max_con_allow(conn, num) as i8
}

pub unsafe fn set_opt(conn: *mut Espconn, opt: u8) -> i8 {
	crate::platform::ffi::espconn_set_opt(conn, opt) as i8
}

pub unsafe fn accept(conn: *mut Espconn) -> i8 {
	crate::platform::ffi::espconn_accept(conn) as i8
}

pub unsafe fn send(conn: *mut Espconn, data: *mut u8, len: u16) -> i8 {
	crate::platform::ffi::espconn_send(conn, data, len) as i8
}

pub unsafe fn disconnect(conn: *mut Espconn) -> i8 {
	crate::platform::ffi::espconn_disconnect(conn) as i8
}
