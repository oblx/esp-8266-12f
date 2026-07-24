//! System info adapter.

use crate::platform::ffi;

/// Free heap size in bytes.
pub fn free_heap_size() -> u32 {
	unsafe { ffi::system_get_free_heap_size() }
}

/// Set CPU frequency (80 or 160 MHz).
pub unsafe fn set_cpu_freq(mhz: u8) {
	ffi::system_update_cpu_freq(mhz);
}

/// Register callback invoked after SDK initialization is complete.
pub unsafe fn init_done_cb(cb: unsafe extern "C" fn()) {
	ffi::system_init_done_cb(cb);
}
