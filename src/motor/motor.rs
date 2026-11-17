#![allow(non_snake_case)]
#![allow(unsafe_code)]

use crate::motor::{Config, MotorEvent} ;
use snr8503_pac::{Gpio0, Mcpwm};


/// mcpwm abstraction
pub struct Motor {
    mcpwm: Mcpwm,
}


impl Motor {
    pub fn port0_pin10_15 (gpio: &Gpio0) {
        let mask = 0xFC_00; // bits 10..15
        // input/ouput
        gpio.gpio_pie().modify(|r, w| unsafe { w.bits(r.bits() & !mask) });
        gpio.gpio_poe().modify(|r, w| unsafe { w.bits(r.bits() | mask ) });
        // enable motor pwm outputs
        gpio.gpio_ffedc().modify(|r, w| unsafe { w.bits(r.bits() | 0x3333) });
        gpio.gpio_fba98().modify(|r, w| unsafe { w.bits(r.bits() | 0x3300) });
    }    
    // constructor. Only Timer 0 is configured and ready to use.
    pub fn motor(
        mcpwm: Mcpwm,
        config: Config,
    ) -> Self {
        // switch on 
        let mut reg = config.clk_div as u32;
        reg |= 1<<2; // switch on
        reg |= 1<<6; // base counter switch on
        mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        mcpwm.mcpwm_tclk().write(|w| unsafe{w.bits(reg)});
        
        // write the timer0 reload value
        mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        mcpwm.mcpwm_th0().write(|w| unsafe{w.bits(config.threshold0 as u32)});

        // write the dead zone 
        mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        mcpwm.mcpwm_dth0().write(|w| unsafe{w.bits(config.deadzone_n as u32)});
        mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        mcpwm.mcpwm_dth1().write(|w| unsafe{w.bits(config.deadzone_p as u32)});

        // write update configuration: timer0 auto update at t0, and with max speed
        let reg = 0x10; //timer 0 update at t0, with max speed
        mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        mcpwm.mcpwm_sdcfg().write(|w| unsafe{w.bits(reg)});

        // auto update for all registers
        mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        mcpwm.mcpwm_auen().write(|w| unsafe{w.bits(0xFFFF)});

        Motor {
            mcpwm
        }
    }
    /// Starts listening for an interrupt event
    pub fn listen0(&self, event: MotorEvent) {
        let mask = event as u32;
        self.mcpwm.mcpwm_ie0().modify(|r, w| unsafe { w.bits(r.bits() | mask) });  
    }

    /// Stop listening for an interrupt event
    pub fn unlisten0(&self, event: MotorEvent) {
        let mask = event as u32;
        self.mcpwm.mcpwm_ie0().modify(|r, w| unsafe { w.bits(r.bits() & !mask) });  
    }

    /// Check if interrupt event is pending
    pub fn is_pending0(&self, event: MotorEvent) -> bool {
        let mask = event as u32;
        self.mcpwm.mcpwm_if0().read().bits() & mask == mask
    }

    /// Clear pending interrupt
    pub fn unpend0(&self, event: MotorEvent) {
        let mask = event as u32;
        self.mcpwm.mcpwm_if0().write(|w| unsafe { w.bits(mask) });
    }
    /// Starts listening for an interrupt event
    pub fn listen1(&self, event: MotorEvent) {
        let mask = event as u32;
        self.mcpwm.mcpwm_ie1().modify(|r, w| unsafe { w.bits(r.bits() | mask) });  
    }

    /// Stop listening for an interrupt event
    pub fn unlisten1(&self, event: MotorEvent) {
        let mask = event as u32;
        self.mcpwm.mcpwm_ie1().modify(|r, w| unsafe { w.bits(r.bits() & !mask) });  
    }

    /// Check if interrupt event is pending
    pub fn is_pending1(&self, event: MotorEvent) -> bool {
        let mask = event as u32;
        self.mcpwm.mcpwm_if1().read().bits() & mask == mask
    }

    /// Clear pending interrupt
    pub fn unpend1(&self, event: MotorEvent) {
        let mask = event as u32;
        self.mcpwm.mcpwm_if1().write(|w| unsafe { w.bits(mask) });
    }

    pub fn timer0_reload(&self) -> u32 {
        self.mcpwm.mcpwm_th0().read().bits()
    }
    pub fn set_pwm(&mut self, phases: [u16; 3])  {
        let p0 = phases[0];
        let p1 = phases[1];
        let p2 = phases[2];
        self.mcpwm.mcpwm_th00().write(|w|unsafe{w.bits(0xFFFF - p0)});
        self.mcpwm.mcpwm_th01().write(|w|unsafe{w.bits(p0)});
        self.mcpwm.mcpwm_th10().write(|w|unsafe{w.bits(0xFFFF - p1)});
        self.mcpwm.mcpwm_th11().write(|w|unsafe{w.bits(p1)});
        self.mcpwm.mcpwm_th20().write(|w|unsafe{w.bits(0xFFFF - p2)});
        self.mcpwm.mcpwm_th21().write(|w|unsafe{w.bits(p2)});
    }
    pub fn motor_oe(&self, en: bool) {
        let mask = 1 <<6;
        self.mcpwm.mcpwm_prt().write(|w| unsafe{w.bits(0xDEAD)});
        if en {
            self.mcpwm.mcpwm_fail012().modify(|r, w| unsafe { w.bits(r.bits() |mask) });  
        } else {
            self.mcpwm.mcpwm_fail012().modify(|r, w| unsafe { w.bits(r.bits() & !mask) });  
        }

    }
}

