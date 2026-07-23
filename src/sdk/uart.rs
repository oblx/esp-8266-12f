//! UART0 raw debug output (no FIFO wait).

const UART0: *mut u8 = 0x60000000 as *mut u8;

/// Write one byte to UART0.
pub unsafe fn putc(b: u8) {
	core::ptr::write_volatile(UART0, b);
}

/// Write a string to UART0.
pub unsafe fn puts(s: &str) {
	for b in s.bytes() {
		putc(b);
	}
}
