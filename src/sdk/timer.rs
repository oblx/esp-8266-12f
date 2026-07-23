//! ETS timer and delay wrappers.

use core::ffi::c_void;

/// CPU frequency in MHz (matches set_cpu_freq(160) in user_init).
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

/// Set timer callback.
pub unsafe fn set_callback(
	timer: *mut c_void,
	cb: unsafe extern "C" fn(*mut c_void),
	arg: *mut c_void,
) {
	crate::ffi::ets_timer_setfn(timer, cb as *const c_void, arg);
}

/// Arm timer in milliseconds. `repeat` true for periodic.
pub unsafe fn arm_ms(timer: *mut c_void, ms: u32, repeat: bool) {
	crate::ffi::ets_timer_arm_new(timer, ms, repeat as u8, 1);
}
