//! Boot-time partition table and CPU setup.

use crate::ffi;
use crate::sdk::uart;

// Partition table for 4MB flash (map 6 = 32M_MAP_1024_1024)
static PARTITION_TABLE: [ffi::partition_item_t; 6] = [
	ffi::partition_item_t {
		type_: ffi::SYSTEM_PARTITION_BOOTLOADER,
		addr: 0x0,
		size: 0x1000,
	},
	ffi::partition_item_t {
		type_: ffi::SYSTEM_PARTITION_OTA_1,
		addr: 0x1000,
		size: 0x6A000,
	},
	ffi::partition_item_t {
		type_: ffi::SYSTEM_PARTITION_OTA_2,
		addr: 0x101000,
		size: 0x6A000,
	},
	ffi::partition_item_t {
		type_: ffi::SYSTEM_PARTITION_RF_CAL,
		addr: 0x3fb000,
		size: 0x1000,
	},
	ffi::partition_item_t {
		type_: ffi::SYSTEM_PARTITION_PHY_DATA,
		addr: 0x3fc000,
		size: 0x1000,
	},
	ffi::partition_item_t {
		type_: ffi::SYSTEM_PARTITION_SYSTEM_PARAMETER,
		addr: 0x3fd000,
		size: 0x3000,
	},
];

/// SDK pre-init: register partition table.
#[no_mangle]
pub unsafe extern "C" fn user_pre_init() {
	uart::putc(b'P');
	uart::putc(b'\n');
	uart::puts("pre_init\n");
	let ok = ffi::system_partition_table_regist(
		PARTITION_TABLE.as_ptr(),
		PARTITION_TABLE.len() as u32,
		ffi::SPI_FLASH_SIZE_MAP,
	);
	if ok == 0 {
		uart::puts("PART FAIL\n");
		loop {}
	}
	uart::puts("PART OK\n");
}

/// Set CPU frequency (80 or 160 MHz).
pub unsafe fn set_cpu_freq(mhz: u8) {
	ffi::system_update_cpu_freq(mhz);
}
