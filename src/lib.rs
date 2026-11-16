#![no_std]
pub mod gpio;
pub mod delay;
pub mod serial;
pub mod system;
pub mod hall_sensor;
pub mod watchdog;


pub const SYSTEM_FREQ:u32 = 48_000_000;