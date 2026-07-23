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

/// Register SDK partition table.
pub unsafe fn partition_table_regist(
	table: *const ffi::partition_item_t,
	num: u32,
	map: u32,
) -> bool {
	ffi::system_partition_table_regist(table, num, map) != 0
}
