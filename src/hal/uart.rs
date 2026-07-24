//! UART0 raw debug output (no FIFO wait).

const UART0: *mut u8 = 0x60000000 as *mut u8;

/// Write one byte to UART0.
pub fn putc(b: u8) {
	unsafe { core::ptr::write_volatile(UART0, b) };
}

/// Write a string to UART0.
pub fn puts(s: &str) {
	for b in s.bytes() {
		putc(b);
	}
}

/// Set UART0 baud rate.
pub fn set_baud(baud: u32) {
	const UART_CLK_FREQ: u32 = 80_000_000;
	unsafe { crate::platform::ffi::uart_div_modify(0, UART_CLK_FREQ / baud) };
}
