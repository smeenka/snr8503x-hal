#![allow(non_snake_case)]
#![allow(unsafe_code)]

use crate::adc::{AnalogEvent, AnalogSrc, Config, RegisterBits, TriggerMode};

/// analog abstraction
pub struct Adc {
    adc: snr8503_pac::Adc,
}

impl Adc {
    // constructor
    pub fn init(adc: snr8503_pac::Adc, _config: Config) -> Self {
        //let analog = &peripherals.analog;
        // for all round do one channel
        adc.adc_chnt().write(|w| unsafe { w.bits(0x1111) });
        // set data align to the right and reset the state machine
        adc.adc_cfg().write(|w| unsafe { w.bits(3 << 10) });

        Adc { adc }
    }

    /// Starts listening for an interrupt event
    pub fn listen(&self, event: AnalogEvent) {
        let mask = event as u32;
        self.adc
            .adc_ie()
            .modify(|r, w| unsafe { w.bits(r.bits() | mask) });
    }
    pub fn trigger(&self) {
        self.adc.adc_swt().write(|w| unsafe { w.bits(0x5AA5) });
    }
    pub fn set_sampling_times(&self, bitpos: RegisterBits, value: u8) {
        let (mask, value) = self.to_mask_value(bitpos, value);
        self.adc
            .adc_chnt()
            .modify(|r, w| unsafe { w.bits((r.bits() & mask) | value) });
    }
    pub fn set_sampling_source(&self, channel: u8, source: AnalogSrc) {
        if channel > 9 {
            return;
        }
        let bitpos = match channel % 4 {
            0 => RegisterBits::Bits0123,
            1 => RegisterBits::Bits4567,
            2 => RegisterBits::Bits89AB,
            _ => RegisterBits::BitsCDEF,
        };
        let (mask, value) = self.to_mask_value(bitpos, source as u8);
        match channel / 4 {
            0 => {
                _ = self
                    .adc
                    .adc_chn0()
                    .modify(|r, w| unsafe { w.bits((r.bits() & mask) | value) })
            }
            1 => {
                _ = self
                    .adc
                    .adc_chn1()
                    .modify(|r, w| unsafe { w.bits((r.bits() & mask) | value) })
            }
            2 => {
                _ = self
                    .adc
                    .adc_chn2()
                    .modify(|r, w| unsafe { w.bits((r.bits() & mask) | value) })
            }
            _ => (),
        }
    }
    pub fn set_trigger_utimer(&self, utimer: bool) {
        let mask = 1 << 12;
        self.adc.adc_cfg().modify(|r, w| unsafe {
            w.bits(if utimer {
                r.bits() | mask
            } else {
                r.bits() & !mask
            })
        });
    }
    pub fn set_trigger_mode(&self, mode: TriggerMode) {
        let mask = 3 << 8;
        self.adc
            .adc_cfg()
            .modify(|r, w| unsafe { w.bits((r.bits() & !mask) | mode as u32) });
    }
    pub fn set_trigger_enable(&self, tadc0: bool, tadc1: bool, tadc2: bool, tadc3: bool) {
        let mut value = 0;

        if tadc0 {
            value = 1
        }
        if tadc1 {
            value |= 2
        }
        if tadc2 {
            value |= 4
        }
        if tadc3 {
            value |= 8
        }
        let mask = 0xF;
        self.adc
            .adc_cfg()
            .modify(|r, w| unsafe { w.bits((r.bits() & !mask) | value) });
    }

    fn to_mask_value(&self, bitpos: RegisterBits, value: u8) -> (u32, u32) {
        let value = (value & 0xF) as u32;
        match bitpos {
            RegisterBits::Bits0123 => (0xFFF0, value),
            RegisterBits::Bits4567 => (0xFF0F, value << 4),
            RegisterBits::Bits89AB => (0xF0FF, value << 8),
            RegisterBits::BitsCDEF => (0x0FFF, value << 12),
        }
    }
    pub fn read(&self, channel: u8) -> i16 {
        if channel <= 9 {
            let value_u16 = self.adc.adc_dat(channel as usize).read().bits() as u32;
            if value_u16 < 0x7FFF {
                value_u16 as i16
            } else {
                let value_i16 = (0x10000 - value_u16) as i16;
                value_i16 * -1
            }
        } else {
            0
        }
    }
    /// Stop listening for an interrupt event
    pub fn unlisten(&self, event: AnalogEvent) {
        let mask = event as u32;
        self.adc
            .adc_ie()
            .modify(|r, w| unsafe { w.bits(r.bits() & !mask) });
    }

    /// Check if interrupt event is pending
    pub fn is_pending(&self, event: AnalogEvent) -> bool {
        let mask = event as u32;
        self.adc.adc_if().read().bits() & mask == mask
    }

    /// Clear pending interrupt
    pub fn unpend(&self, event: AnalogEvent) {
        let mask = event as u32;
        self.adc.adc_if().write(|w| unsafe { w.bits(mask) });
    }
    /// Clear pending interrupt
    pub fn unpend_all(&self) {
        let mask = 0xFFFF;
        self.adc.adc_if().write(|w| unsafe { w.bits(mask) });
    }
}
