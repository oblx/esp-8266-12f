//! espconn TCP adapter.

pub use crate::ffi::{
	esp_tcp as Tcp, espconn as Espconn, espconn_connect_callback as ConnectCb,
	espconn_proto as Proto, espconn_recv_callback as RecvCb,
	espconn_sent_callback as SentCb, ESPCONN_REUSEADDR, ESPCONN_TCP,
};

pub unsafe fn tcp_set_max_con_allow(conn: *mut Espconn, num: u8) -> i8 {
	crate::ffi::espconn_tcp_set_max_con_allow(conn, num) as i8
}

pub unsafe fn set_opt(conn: *mut Espconn, opt: u8) -> i8 {
	crate::ffi::espconn_set_opt(conn, opt) as i8
}

pub unsafe fn accept(conn: *mut Espconn) -> i8 {
	crate::ffi::espconn_accept(conn) as i8
}

pub unsafe fn send(conn: *mut Espconn, data: *mut u8, len: u16) -> i8 {
	crate::ffi::espconn_send(conn, data, len) as i8
}

pub unsafe fn disconnect(conn: *mut Espconn) -> i8 {
	crate::ffi::espconn_disconnect(conn) as i8
}

pub unsafe fn delete(conn: *mut Espconn) -> i8 {
	crate::ffi::espconn_delete(conn) as i8
}

pub unsafe fn regist_connectcb(conn: *mut Espconn, cb: ConnectCb) -> i8 {
	crate::ffi::espconn_regist_connectcb(conn, cb) as i8
}

pub unsafe fn regist_recvcb(conn: *mut Espconn, cb: RecvCb) -> i8 {
	crate::ffi::espconn_regist_recvcb(conn, cb) as i8
}

pub unsafe fn regist_sentcb(conn: *mut Espconn, cb: SentCb) -> i8 {
	crate::ffi::espconn_regist_sentcb(conn, cb) as i8
}

pub unsafe fn regist_disconcb(conn: *mut Espconn, cb: ConnectCb) -> i8 {
	crate::ffi::espconn_regist_disconcb(conn, cb) as i8
}
