//! ESP-12F reusable HAL, platform bindings, and services.

#![no_std]
#![feature(asm_experimental_arch)]

pub mod boot;
pub mod hal;
pub mod platform;
pub mod services;

use panic_halt as _;
