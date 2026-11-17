mod config;
mod motor;

pub use config::Config;
pub use motor::Motor;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum TimerClkDiv {
    Div1 = 1 << 0, 
    Div2 = 1 << 1, 
    Div4 = 1 << 2, 
    Div8 = 1 << 3, 
} 

/// Interrupt event
/// 
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum MotorEvent {
    T0 = 1 << 0, 
    T1 = 1 << 1, 
    TH00 = 1 << 2, 
    TH01 = 1 << 3, 
    TH101 = 1 << 4, 
    TH111 = 1 << 5, 
    TH120 = 1 << 6, 
    TH121 = 1 << 7, 
    TH130 = 1 << 8, 
    TH131 = 1 << 9, 
    TH1R0 = 1 << 10, 
    TH1R1 = 1 << 11, 
    TH1R2 = 1 << 12, 
    TH1R3 = 1 << 13, 
    UP = 1 << 14,
    ALL = 0xEFFF
}

