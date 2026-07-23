//! System info adapter.

/// Free heap size in bytes.
pub fn free_heap_size() -> u32 {
	unsafe { crate::ffi::system_get_free_heap_size() }
}

/// SDK version string pointer.
pub fn sdk_version() -> *const core::ffi::c_char {
	unsafe { crate::ffi::system_get_sdk_version() }
}
