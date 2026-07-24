//! STA + HTTP full surface: status, LED, GPIO.
//!
//! ```text
//! GET  /                 status JSON
//! GET  /led/on|/led/off
//! GET  /led/blink?ms=N
//! GET  /gpio/N[/high|/low]
//! scripts/flash.sh sta_http
//! ```

#![no_std]
#![no_main]

mod config;
mod init;
