//! Boot-time partition table and pre-init.
//!
//! Educational path: keep the real Non-OS SDK partition registrar.
//! Prerequisites the SDK validates:
//! 1. image header spi_size_map == SPI_FLASH_SIZE_MAP (6 = 4MB-c1)
//! 2. flashchip->chip_size covers every partition end address
//! 3. system_param_sector_start == SYSTEM_PARAMETER.addr / sector_size
//!    (sector units: 0x3fd000 / 0x1000 = 0x3fd)

use crate::hal::uart;
use crate::platform::ffi;

const FLASHCHIP_PTR_ADDR: u32 = 0x3fffc714;
const FLASHCHIP_BODY_ADDR: u32 = 0x3fffc718;
const CHIP_SIZE_4MB: u32 = 0x400000;
const SECTOR_SIZE: u32 = 0x1000;
const RF_CAL_SECTOR: u32 = 0x3fb;
const PHY_DATA_SECTOR: u32 = 0x3fc;
const SYSTEM_PARAM_SECTOR: u32 = 0x3fd;

static PARTITION_TABLE: [ffi::partition_item_t; 6] = [
	ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_BOOTLOADER, addr: 0x0, size: 0x1000 },
	ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_OTA_1, addr: 0x1000, size: 0x6A000 },
	ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_OTA_2, addr: 0x101000, size: 0x6A000 },
	ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_RF_CAL, addr: 0x3fb000, size: 0x1000 },
	ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_PHY_DATA, addr: 0x3fc000, size: 0x1000 },
	ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_SYSTEM_PARAMETER, addr: 0x3fd000, size: 0x3000 },
];

extern "C" {
	fn __real_system_partition_table_regist(
		table: *const ffi::partition_item_t,
		num: u32,
		map: u32,
	) -> u8;
	static mut system_param_sector_start: u32;
	static mut system_rf_cal_sector: u32;
	static mut system_phy_init_sector: u32;
	static mut flashchip: *mut SpiFlashChip;
}

#[repr(C)]
struct SpiFlashChip {
	device_id: u32,
	chip_size: u32,
	block_size: u32,
	sector_size: u32,
	page_size: u32,
	status_mask: u32,
}

fn put_hex(v: u32) {
	for i in (0..8).rev() {
		let nibble = (v >> (i * 4)) & 0xf;
		let c = if nibble < 10 { b'0' + nibble as u8 } else { b'a' + (nibble - 10) as u8 };
		uart::putc(c);
	}
}

/// Normalize ROM SpiFlashChip before the SDK bounds-checks partitions.
unsafe fn force_flashchip_4mb() {
	let ptr_slot = FLASHCHIP_PTR_ADDR as *mut *mut SpiFlashChip;
	let body = FLASHCHIP_BODY_ADDR as *mut SpiFlashChip;
	ptr_slot.write_volatile(body);
	flashchip = body;

	let chip = &mut *body;
	chip.chip_size = CHIP_SIZE_4MB;
	chip.block_size = 0x10000;
	chip.sector_size = SECTOR_SIZE;
	chip.page_size = 0x100;
	chip.status_mask = 0xffff;
}

/// Used by other SDK paths. Partition regist itself still reads image header
/// via `spi_flash_read(0)`, so elf2image/write-flash must encode 4MB-c1.
#[no_mangle]
pub unsafe extern "C" fn system_get_flash_size_map() -> u32 {
	ffi::SPI_FLASH_SIZE_MAP as u32
}

#[no_mangle]
pub unsafe extern "C" fn system_partition_table_regist(
	table: *const ffi::partition_item_t,
	num: u32,
	map: u32,
) -> u8 {
	if map != ffi::SPI_FLASH_SIZE_MAP {
		return 0;
	}
	force_flashchip_4mb();
	// Type-6 check: system_param_sector_start == s_system_data_addr / sector_size.
	// For map 6 the SDK sets s_system_data_addr = 0x3fd000 → sector 0x3fd.
	system_param_sector_start = SYSTEM_PARAM_SECTOR;
	let ok = __real_system_partition_table_regist(table, num, map);
	if ok == 0 {
		return 0;
	}
	// Pin exposed globals in sector units (layout-proof).
	system_param_sector_start = SYSTEM_PARAM_SECTOR;
	system_rf_cal_sector = RF_CAL_SECTOR;
	system_phy_init_sector = PHY_DATA_SECTOR;
	1
}

#[no_mangle]
pub unsafe extern "C" fn system_param_load(_a: u32, _b: u32, dst: *mut u8, len: u32) -> u8 {
	if !dst.is_null() {
		for i in 0..len as usize {
			dst.add(i).write_volatile(0);
		}
	}
	1
}

#[no_mangle]
pub unsafe extern "C" fn system_param_save_with_protect(_a: u32, _b: *const u8, _c: u32) -> u8 {
	1
}

#[no_mangle]
pub unsafe extern "C" fn wifi_param_save_protect_with_check(_a: u32, _b: *const u8, _c: u32) -> u32 {
	1
}

#[no_mangle]
pub unsafe extern "C" fn user_pre_init() {
	uart::puts("pre\n");
	let ok = system_partition_table_regist(PARTITION_TABLE.as_ptr(), 6, ffi::SPI_FLASH_SIZE_MAP);
	uart::puts("ok="); put_hex(ok as u32); uart::puts("\n");
}
