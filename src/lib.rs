#![no_std]
pub mod adc;
pub mod delay;
pub mod gpio;
pub mod hall_sensor;
pub mod motor;
pub mod serial;
pub mod system;
pub mod timer;
pub mod watchdog;

pub const SYSTEM_FREQ: u32 = 48_000_000;
