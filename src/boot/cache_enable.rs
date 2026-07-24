//! IRAM cache-enable entry wrapper.
//! boot_v1.7 jumps here without IROM cache. Enable cache, install
//! LoadStoreError handler, then enter SDK call_user_start.
//!
//! Flash memory model (ESP8266 ROM):
//! - `flashchip` at 0x3fffc714 is a pointer to `SpiFlashChip`
//! - ROM places the struct body at 0x3fffc718
//! - image header byte3[7:4] = spi_size_map (6 = 4MB-c1)
//! - partition regist bounds-checks against flashchip->chip_size

use core::arch::global_asm;

global_asm!(
".section .init",
".align 4",
".global call_user_start1",
".type call_user_start1, @function",
"call_user_start1:",
"\taddi a1, a1, -16",
"\ts32i a14, a1, 12",
"\t.literal_position",
"\t.literal .Lpatch_apply, patch_apply",
"\t.literal .Lcall_user_start, call_user_start",
"\t.literal .LCache_Read_Enable, 0x40004678",
"\t.literal .L_xtos_set_exception_handler, 0x40000454",
"\t.literal .Lload_handler, load_non_32_wide_handler",
"\t.literal .Lflashchip_ptr, 0x3fffc714",
"\t.literal .Lflashchip_body, 0x3fffc718",
"\t.literal .Lcache_map, _cache_map",
// Ensure pointer + body are correct before SPI/cache bring-up.
"\tl32r a2, .Lflashchip_ptr",
"\tl32r a3, .Lflashchip_body",
"\ts32i a3, a2, 0",
"\tmov.n a2, a3",
// SpiFlashChip.deviceId leave alone (ROM filled it).
// SpiFlashChip.chip_size = 4MB
"\tmovi a3, 0x400000",
"\ts32i a3, a2, 4",
// SpiFlashChip.block_size = 64KB
"\tmovi a3, 0x10000",
"\ts32i a3, a2, 8",
// SpiFlashChip.sector_size = 4KB
"\tmovi a3, 0x1000",
"\ts32i a3, a2, 12",
// SpiFlashChip.page_size = 256B
"\tmovi a3, 0x100",
"\ts32i a3, a2, 16",
// SpiFlashChip.status_mask = 0xffff
"\tmovi a3, 0xffff",
"\ts32i a3, a2, 20",
// user1 active
"\tl32r a2, .Lcache_map",
"\tmovi.n a3, 0",
"\ts8i a3, a2, 0",
// Cache_Read_Enable(0, 0, 1)
"\tmovi.n a2, 0",
"\tmovi.n a3, 0",
"\tmovi.n a4, 1",
"\tl32r a0, .LCache_Read_Enable",
"\tcallx0 a0",
// LoadStoreError handler (cause 3)
"\tmovi.n a2, 3",
"\tl32r a3, .Lload_handler",
"\tl32r a0, .L_xtos_set_exception_handler",
"\tcallx0 a0",
// patch_apply may re-probe SPI and rewrite chip params — reassert size after.
"\tl32r a0, .Lpatch_apply",
"\tcallx0 a0",
"\tl32r a2, .Lflashchip_ptr",
"\tl32r a3, .Lflashchip_body",
"\ts32i a3, a2, 0",
"\tmov.n a2, a3",
"\tmovi a3, 0x400000",
"\ts32i a3, a2, 4",
"\tmovi a3, 0x10000",
"\ts32i a3, a2, 8",
"\tmovi a3, 0x1000",
"\ts32i a3, a2, 12",
"\tmovi a3, 0x100",
"\ts32i a3, a2, 16",
"\tmovi a3, 0xffff",
"\ts32i a3, a2, 20",
// SDK call_user_start
"\tl32i a14, a1, 12",
"\tl32r a0, .Lcall_user_start",
"\tcallx0 a0",
"2:",
"\tj 2b",
);
