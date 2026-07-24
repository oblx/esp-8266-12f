//! ESP-12F reusable HAL, platform bindings, and services.
//! Zero crates.io deps: panic handler is local.

#![no_std]
#![feature(asm_experimental_arch)]

pub mod boot;
pub mod hal;
pub mod platform;
pub mod services;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
	loop {}
}
