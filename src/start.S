	.section .UserEnter.text
	.global call_user_start
	.type call_user_start, @function
	.align 4
	j	call_user_start
	.literal_position
.Lvecbase:
	.word	0x40100000
.Luart:
	.word	0x60000000
.Lspi0u:
	.word	0x6000021C
.Lspicsup:
	.word	(1 << 5)
.Lcache_enable:
	.word	Cache_Read_Enable_New
.Luser_pre_init:
	.word	user_pre_init
.Luser_init:
	.word	user_init
.Lwdt_init:
	.word	wdt_init
.Lets_run:
	.word	ets_run
.Lsoft_wdt_feed:
	.word	system_soft_wdt_feed
.Lbss_start:
	.word	_bss_start
.Lbss_end:
	.word	_bss_end
.Lcache_map:
	.word	_cache_map
.Lsystem_param:
	.word	system_param_sector_start
.Lrf_cal:
	.word	system_rf_cal_sector
.Lphy_init:
	.word	system_phy_init_sector
	.align 4
call_user_start:
	/* Set up stack (top of DRAM) */
	movi	a1, 0x3FFFC00
	slli	a1, a1, 4
	/* Set vecbase to IRAM exception vectors */
	l32r	a2, .Lvecbase
	wsr.vecbase	a2
	/* Set SPI0U SPI_CS_SETUP (bit 5) before cache enable (PUYA flash fix) */
	l32r	a5, .Lspi0u
	l32r	a7, .Lspicsup
	l32i	a4, a5, 0
	or	a4, a4, a7
	s32i	a4, a5, 0
	/* Debug: 'A' to UART0 */
	l32r	a6, .Luart
	movi	a3, 0x41
	s8i	a3, a6, 0
	/* Zero BSS so Cache_Read_Enable_New sees g_ic == 0 */
	l32r	a2, .Lbss_start
	l32r	a3, .Lbss_end
	movi	a4, 0
1:
	bgeu	a2, a3, 2f
	s8i	a4, a2, 0
	addi.n	a2, a2, 1
	j	1b
2:
	/* Set SDK flash map globals for 4MB map 6 before SDK runs */
	l32r	a2, .Lcache_map
	movi	a3, 0
	s8i	a3, a2, 0
	l32r	a2, .Lsystem_param
	movi	a3, 0x3fd
	s32i	a3, a2, 0
	l32r	a2, .Lrf_cal
	movi	a3, 0x3fb
	s32i	a3, a2, 0
	l32r	a2, .Lphy_init
	movi	a3, 0x3fc
	s32i	a3, a2, 0
	/* Enable flash cache via SDK helper */
	l32r	a0, .Lcache_enable
	callx0	a0
	/* Reload UART addr (may be clobbered) */
	l32r	a6, .Luart
	/* Debug: 'B' */
	movi	a3, 0x42
	s8i	a3, a6, 0
	/* Call user_pre_init then user_init (both in irom0) */
	l32r	a0, .Luser_pre_init
	callx0	a0
	l32r	a0, .Luser_init
	callx0	a0
	/* Initialize SDK WDT (a2=0: hardware + software) after user_init delays */
	movi	a2, 0
	l32r	a0, .Lwdt_init
	callx0	a0
	/* Enter SDK event loop; feed soft WDT if ets_run ever returns */
1:
	l32r	a0, .Lets_run
	callx0	a0
	l32r	a0, .Lsoft_wdt_feed
	callx0	a0
	j	1b
	.size call_user_start, . - call_user_start
