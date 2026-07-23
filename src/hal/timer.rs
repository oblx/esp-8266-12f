//! Pure-Rust timing: CCOUNT busy-wait.

/// CPU frequency in MHz (matches `system::set_cpu_freq(160)`).
const CPU_FREQ_MHZ: u32 = 160;

/// Read the Xtensa CCOUNT special register.
#[inline]
fn ccount() -> u32 {
	let x: u32;
	unsafe { core::arch::asm!("rsr.ccount {0}", out(reg) x) };
	x
}

/// Busy-wait for `us` microseconds using CCOUNT.
pub fn delay_us(us: u32) {
	let cycles = us.saturating_mul(CPU_FREQ_MHZ);
	let start = ccount();
	while ccount().wrapping_sub(start) < cycles {
		core::hint::black_box(());
	}
}
