#![allow(non_snake_case)]
#![allow(unsafe_code)]

use snr8503_pac::Aon;

/// HallSensor abstraction
pub struct Watchdog {
    aon: Aon,
}

impl Watchdog {
    pub fn init(aon: Aon) -> Self {
        // disable watch (enabled by default)
        aon.iwdg_cfg().write(|w| unsafe { w.bits(0x3C << 8) });
        Watchdog { aon }
    }

    pub fn enable(&self) {
        self.aon
            .iwdg_cfg()
            .modify(|r, w| unsafe { w.bits(r.bits() | 1) });
    }
    pub fn clear(&self) {
        self.aon.iwdg_psw().write(|w| unsafe { w.bits(0xA6B4) });
        self.aon
            .iwdg_psw()
            .write(|w| unsafe { w.bits(0b0111_1001_1000_1101) });
    }

    pub fn disable(&self) {
        self.aon.iwdg_cfg().write(|w| unsafe { w.bits(0x3C << 8) });
    }
    pub fn set_counter(&self, width: u32) {
        self.aon.iwdg_wth().write(|w| unsafe { w.bits(width) });
    }
}
