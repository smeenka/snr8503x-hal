#![allow(non_snake_case)]
#![allow(unsafe_code)]

use snr8503_pac::{Hall};
use crate::hall_sensor::{Config, HallEvent};
use crate::gpio::{PinMode, AfMode, PullMode, Pin};
use super::*;

/// HallSensor abstraction
pub struct HallSensor {
    hall: Hall
}


impl HallSensor {
    // constructor    
    pub fn hall_sensor(
        hall: Hall,
        pin_a: Pin,
        pin_b:Pin,
        pin_c: Pin,
        config: Config,
    ) -> Self {
        // configuration
        let mut creg = config.filter_width as u32;
        creg |= config.clock_div as u32;
        hall.hall_cfg().write(|w| unsafe { w.bits(creg) });

        let sensor = HallSensor {
            hall
        };
        if config.filter_7_5 {
            sensor.set_config_bit(HallConfigBit::Filter75);
        }
        sensor.set_config_bit(HallConfigBit::Enable);
        pin_a.pin_mode(PinMode::Input);
        pin_b.pin_mode(PinMode::Input);
        pin_c.pin_mode(PinMode::Input);
        pin_a.pull_mode(PullMode::PullUp);
        pin_b.pull_mode(PullMode::PullUp);
        pin_c.pull_mode(PullMode::PullUp);
        pin_a.af_function(AfMode::HallInput);
        pin_b.af_function(AfMode::HallInput);
        pin_c.af_function(AfMode::HallInput);
        sensor
    }

    pub fn set_config_bit(&self, bit: HallConfigBit) {
        self.hall.hall_cfg().modify(|r, w| unsafe { w.bits(r.bits() | (bit as u32)) });  
    }
    pub fn reset_config_bit(&self, bit: HallConfigBit) {
        self.hall.hall_cfg().modify(|r, w| unsafe { w.bits(r.bits() & !(bit as u32)) });  
    }

    pub fn is_event(&self, event: HallEvent) -> bool {
        let mask = event as u32;
        self.hall.hall_info().read().bits() & mask == mask
    }
    pub fn is_all_event(&self) -> (bool, bool, bool) {
        let reg = self.hall.hall_info().read().bits();

        let mask = HallEvent::Change as u32;
        let change = reg & mask  ==  mask;

        let mask = HallEvent::Overflow as u32;
        let overflow = reg & mask  ==  mask;

        let mask = HallEvent::Software as u32;
        let sw = reg & mask  ==  mask;
        (change, overflow, sw)
    }

    pub fn clear_event(&self, event:HallEvent) {
        let mask = event as u32;
        self.hall.hall_info().write(|w| unsafe { w.bits(mask) });
    }

    pub fn clear_all_event(&self) {
        let mask = (HallEvent::Software as u32) | (HallEvent::Overflow as u32)|(HallEvent::Change as u32);
        self.hall.hall_info().write(|w| unsafe { w.bits(mask) });
    }

    pub fn read_value(&self) -> u8 {
        (self.hall.hall_info().read().bits() & 0x7) as u8
    }            
    pub fn read_raw_value(&self) -> u8 {
        ((self.hall.hall_info().read().bits() >> 8) & 0x7) as u8
    }            
    pub fn read_width(&self) -> u32 {
        self.hall.hall_width().read().bits()
    }            
}