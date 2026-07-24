//! IRAM cache-enable entry wrapper.
//! boot_v1.7 jumps here without IROM cache. Enable cache, install
//! LoadStoreError handler, then enter SDK call_user_start.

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
"\t.literal .Lflashchip, 0x3fffc718",
"\t.literal .Lflash_size, 0x3fffc71c",
"\t.literal .Lflash_map, 0x3fffc720",
"\t.literal .Lcache_map, _cache_map",
// Force SpiFlashChip.chip_size = 4MB before any SDK flash math.
"\tl32r a2, .Lflashchip",
"\tmovi a3, 0x400000",
"\ts32i a3, a2, 4",
// Set flash size and map for SDK
"\tl32r a2, .Lflash_size",
"\tmovi a3, 0x400000",
"\ts32i a3, a2, 0",
"\tl32r a2, .Lflash_map",
"\tmovi a3, 6",
"\ts32i a3, a2, 0",
// user1 active
"\tl32r a2, .Lcache_map",
"\tmovi.n a3, 0",
"\ts8i a3, a2, 0",
// Cache_Read_Enable(0, 0, 1) — enable IROM cache
"\tmovi.n a2, 0",
"\tmovi.n a3, 0",
"\tmovi.n a4, 1",
"\tl32r a0, .LCache_Read_Enable",
"\tcallx0 a0",
// LoadStoreError handler (cause 3) — install before any IROM code
"\tmovi.n a2, 3",
"\tl32r a3, .Lload_handler",
"\tl32r a0, .L_xtos_set_exception_handler",
"\tcallx0 a0",
// patch_apply — initializes SPI flash registers
"\tl32r a0, .Lpatch_apply",
"\tcallx0 a0",
// SDK call_user_start
"\tl32i a14, a1, 12",
"\tl32r a0, .Lcall_user_start",
"\tcallx0 a0",
"2:",
"\tj 2b",
);
