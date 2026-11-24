mod config;
mod adc;

pub use config::Config;
pub use adc::Adc;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum AnalogSrc {
    Opa = 0, 
    Ch1 = 1, 
    Ch2 = 2, 
    Ch3 = 3, 
    Ch4 = 4, 
    Ch5 = 5, 
    Ch6 = 6, 
    Ch7 = 7, 
    Ch8 = 8, 
    Ch9 = 9, 
    Ch10 = 10, 
    Temp = 11, 
    Gnd = 12, 
    Ref24 = 13, 
} 
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum TriggerMode {
    OneRound = 0,
    TwoRounds = 1,
    FourRounds = 3 
} 

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub enum RegisterBits {
    Bits0123 = 0, 
    Bits4567 = 4, 
    Bits89AB = 8, 
    BitsCDEF = 12, 
} 

/// Interrupt event
/// 
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum AnalogEvent {
    S1 = 1 << 0,
    S2 = 1 << 1,
    S3 = 1 << 2,
    S4 = 1 << 3,
    Serr = 1 <<5,
    Herr = 1 << 6,
    Awd = 1 <<7
}
