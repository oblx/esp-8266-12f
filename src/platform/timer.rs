//! ETS timer adapter for SDK callbacks.

use core::ffi::c_void;

/// Set `timer` callback.
pub unsafe fn set_callback(
	timer: *mut c_void,
	cb: unsafe extern "C" fn(*mut c_void),
	arg: *mut c_void,
) {
	crate::platform::ffi::ets_timer_setfn(timer, cb as *const c_void, arg);
}

/// Arm `timer` for `ms` milliseconds. `repeat` for periodic.
pub unsafe fn arm_ms(timer: *mut c_void, ms: u32, repeat: bool) {
	crate::platform::ffi::ets_timer_arm_new(timer, ms, repeat as u8, true as u8);
}
