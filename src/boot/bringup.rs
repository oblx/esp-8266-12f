//! Boot-time partition table and pre-init.

use crate::hal::uart;
use crate::platform::ffi;

static PARTITION_TABLE: [ffi::partition_item_t; 6] = [
ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_BOOTLOADER, addr: 0x0, size: 0x1000 },
ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_OTA_1, addr: 0x1000, size: 0x6A000 },
ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_OTA_2, addr: 0x101000, size: 0x6A000 },
ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_RF_CAL, addr: 0x3fb000, size: 0x1000 },
ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_PHY_DATA, addr: 0x3fc000, size: 0x1000 },
ffi::partition_item_t { type_: ffi::SYSTEM_PARTITION_SYSTEM_PARAMETER, addr: 0x3fd000, size: 0x3000 },
];

fn put_hex(v: u32) {
for i in (0..8).rev() {
let nibble = (v >> (i*4)) & 0xf;
let c = if nibble < 10 { b'0' + nibble as u8 } else { b'a' + (nibble - 10) as u8 };
uart::putc(c);
}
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
let chip_size_ptr: *mut u32 = 0x3fffc71c as *mut u32;
chip_size_ptr.write_volatile(0x400000);
let flash_size = chip_size_ptr.read_volatile();
for i in 0..num as usize {
let e = &*table.add(i);
if e.type_ == 0 {
continue;
}
let end = e.addr.wrapping_add(e.size);
if end > flash_size || end < e.addr {
return 0;
}
}
// SDK internal globals from libmain.a disassembly
(0x3ffea420 as *mut u32).write_volatile(0x101000); // s_ota_2_addr
(0x3ffea41c as *mut u32).write_volatile(0x3fd000); // s_system_data_addr
(0x3ffea428 as *mut u32).write_volatile(num);       // s_app_partition_num
(0x3ffea424 as *mut u32).write_volatile(table as u32); // s_app_partition_table
(0x3ffea42c as *mut u32).write_volatile(1);         // s_app_partition_check_flag
(0x3ffe8080 as *mut u32).write_volatile(0x3fd000);  // system_param_sector_start
(0x3ffedb2c as *mut u32).write_volatile(0x3fb);     // system_rf_cal_sector
(0x3ffedb10 as *mut u32).write_volatile(0x3fc);     // system_phy_init_sector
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
let chip_size_ptr: *mut u32 = 0x3fffc71c as *mut u32;
chip_size_ptr.write_volatile(0x400000);
let ok = system_partition_table_regist(PARTITION_TABLE.as_ptr(), 6, ffi::SPI_FLASH_SIZE_MAP);
uart::puts("ok="); put_hex(ok as u32); uart::puts("\n");
}
