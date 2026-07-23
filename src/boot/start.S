	.section .UserEnter.text
	.global _call_user_start
	.type _call_user_start, @function
	.align 4
	j	_call_user_start
	.literal_position
.Lvecbase:
	.word	0x40100000
.Luart:
	.word	0x60000000
.Lspi0u:
	.word	0x6000021C
.Lspicsup:
	.word	(1 << 5)
.Lcall_user_start1:
	.word	call_user_start1
.Lets_run:
	.word	ets_run
.Lsoft_wdt_feed:
	.word	system_soft_wdt_feed
	.align 4
_call_user_start:
	/* Set up stack (top of DRAM) */
	movi	a1, 0x3FFFC00
	slli	a1, a1, 4
	/* Set vecbase to IRAM exception vectors */
	l32r	a2, .Lvecbase
	wsr.vecbase	a2
	/* Set SPI0U SPI_CS_SETUP (bit 5) before SDK init (PUYA flash fix) */
	l32r	a5, .Lspi0u
	l32r	a7, .Lspicsup
	l32i	a4, a5, 0
	or	a4, a4, a7
	s32i	a4, a5, 0
	/* Debug 'A' */
	l32r	a6, .Luart
	movi	a3, 0x41
	s8i	a3, a6, 0
	/* Continue into SDK reset path: patch_apply, vecbase, user_start, ets_run */
	l32r	a0, .Lcall_user_start1
	callx0	a0
	/* Debug 'B' after SDK path returns */
	l32r	a6, .Luart
	movi	a3, 0x42
	s8i	a3, a6, 0
	/* Fallback: feed soft WDT if SDK event loop ever returns */
1:
	l32r	a0, .Lets_run
	callx0	a0
	l32r	a0, .Lsoft_wdt_feed
	callx0	a0
	j	1b
	.size _call_user_start, . - _call_user_start
