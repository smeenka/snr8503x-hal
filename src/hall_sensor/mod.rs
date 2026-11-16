pub mod config;
pub mod hall_sensor;

pub use config::*;
pub use hall_sensor::HallSensor;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum HallEvent {
    Software = 1 << 18,
    Overflow = 1 << 17,
    Change   = 1 << 16,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum HallConfigBit {
    TriggerSw = 1 << 30,
    OverflowIe = 1 << 29,
    ChangeIe = 1 << 28,
    OverflowRe = 1 << 26,
    ChangeRe = 1 << 25,
    Enable = 1 << 24,
    Filter75 = 1 << 20,
}

