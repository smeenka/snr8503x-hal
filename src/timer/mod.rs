mod config;
mod timer0;
mod timer1;

pub use config::Config;
pub use timer0::Timer0;
pub use timer1::Timer1;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub enum TimerClkDiv {
    Div1 = 0 << 20,
    Div2 = 1 << 20,
    Div4 = 2 << 20,
    Div8 = 3 << 20,
    Div16 = 4 << 20,
    Div32 = 5 << 20,
    Div64 = 6 << 20,
    Div128 = 7 << 20,
}

/// Interrupt event
///
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum TimerEvent {
    OverZero = 1 << 2,
    Channel1CC = 1 << 1,
    Channel0CC = 1 << 0,
}
