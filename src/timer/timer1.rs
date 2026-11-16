#![allow(non_snake_case)]
#![allow(unsafe_code)]

use crate::timer::{Config, TimerEvent} ;
use crate::SYSTEM_FREQ;


/// timer abstraction
pub struct Timer1 {
    timer: snr8503_pac::Timer1,
}


impl Timer1 {
    // constructor    
    pub fn timer1(
        timer: snr8503_pac::Timer1,
        config: Config,
    ) -> Self {
     
        //let timer = &peripherals.timer;
        // baudrate
        let mut reg = config.clk_div as u32;
        reg |= 1 << 31; // enable timer   
        timer.utimer_cfg().write(|w| unsafe { w.bits(reg) });
        timer.utimer_th().write(|w| unsafe { w.bits(config.threshold) });

        Timer1 {
            timer
        }
    }

    /// Starts listening for an interrupt event
    pub fn listen(&self, event: TimerEvent) {
        let mask = event as u32;
        self.timer.utimer_ie().modify(|r, w| unsafe { w.bits(r.bits() | mask) });  
    }

    /// Stop listening for an interrupt event
    pub fn unlisten(&self, event: TimerEvent) {
        let mask = event as u32;
        self.timer.utimer_ie().modify(|r, w| unsafe { w.bits(r.bits() & !mask) });  
    }

    /// Check if interrupt event is pending
    pub fn is_pending(&self, event: TimerEvent) -> bool {
        let mask = event as u32;
        self.timer.utimer_if().read().bits() & mask == mask
    }

    /// Clear pending interrupt
    pub fn unpend(&self, event: TimerEvent) {
        let mask = event as u32;
        self.timer.utimer_if().write(|w| unsafe { w.bits(mask) });
    }
    /// Clear pending interrupt
    pub fn unpend_all(&self) {
        let mask = 7;
        self.timer.utimer_if().write(|w| unsafe { w.bits(mask) });
    }
}

