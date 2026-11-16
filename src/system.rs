#![allow(unsafe_code)]

use snr8503_pac::Misc;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum SystemDev {
    Spi = 1 << 10,
    Dsp = 1 << 8,
    Timer1 = 1 << 6,
    Timer0 = 1 << 5,
    McPwm = 1 << 4,
    Compare = 1 << 3,
    Uart = 1 << 2,
    Hall = 1 << 1,
    I2c = 1 << 0,
}


pub struct System {
    system: Misc
}

impl System {
    pub fn system(system:Misc) -> Self {
        // Initializes the system clock to 48 MHz
        // write password for changing sys registers
        system.sys_wr_protect().write(|w| unsafe { w.bits(0x7a83) });
        // Switch pll on (bit 15)
        system.sys_afe_reg0().modify(|r, w| unsafe { w.bits(r.bits() | (1 << 15)) });
        // wait a moment until the pll is locked
        cortex_m::asm::delay(100000);

        // switch system clock to pll (0x100) , with division factor = 1 
        system.sys_clk_cfg().modify(|r, w| unsafe { w.bits(r.bits() | 0x000001ff) });
        // soft reset all devices
        system.sys_sft_rst().write(|w| unsafe { w.bits(0xfff) });

        // pin p0.2 enabled as IO (for the onboard led) with reset disabled
        // pin 1.8 and 1.9 multiplexed for SWD, not available for IO
        system.sys_wr_protect().write(|w| unsafe { w.bits(0x7a83) });
        system.sys_io_cfg().write(|w|unsafe {w.bits(0x60)});
        system.sys_wr_protect().write(|w| unsafe { w.bits(0x0) });

        System {
            system
        }
    }
    pub fn switch_on(&self, dev: SystemDev) {
        self.system.sys_wr_protect().write(|w| unsafe { w.bits(0x7a83) });
        self.system.sys_clk_fen().modify(|r, w |unsafe {w.bits(r.bits() | (dev as u32))});
    }
    pub fn switch_off(&self, dev: SystemDev) {
        self.system.sys_wr_protect().write(|w| unsafe { w.bits(0x7a83) });
        self.system.sys_clk_fen().modify(|r, w |unsafe {w.bits(r.bits() & !(dev as u32))});
    }

}