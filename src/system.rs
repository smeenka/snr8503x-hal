use snr8503_pac::Peripherals;

pub struct System;

impl System {
    pub fn init_system(peripherals:&Peripherals) {
        // Initializes the system clock to 48 MHz

        // write password for changing sys registers
        peripherals.misc.sys_wr_protect().write(|w| unsafe { w.bits(0x7a83) });
        // SYS_AFE_REG0 |= BIT15;     /* BIT15:PLLPDN */
        // BIT15 = 1 << 15
        peripherals.misc.sys_afe_reg0().modify(|r, w| unsafe { w.bits(r.bits() | (1 << 15)) });
        // wait a moment until the pll is locked
        cortex_m::asm::delay(100000);

        // SYS_CLK_CFG |= 0x000001ff; /* BIT8:0: CLK_HS,1:PLL  | BIT[7:0]CLK_DIV  | 1ff对应96M时钟 */
        peripherals.misc.sys_clk_cfg().modify(|r, w| unsafe { w.bits(r.bits() | 0x000001ff) });
        // SYS_SoftResetModule(0xfff)
        peripherals.misc.sys_sft_rst().write(|w| unsafe { w.bits(0xfff) });


        // pin p0.2 enabled as IO (for the onboard led) with reset disabled
        // pin 1.8 and 1.9 multiplexed for SWD, not available for IO
        peripherals.misc.sys_wr_protect().write(|w| unsafe { w.bits(0x7a83) });
        peripherals.misc.sys_io_cfg().write(|w|unsafe {w.bits(0x60)});
        peripherals.misc.sys_wr_protect().write(|w| unsafe { w.bits(0x0) });
    }
}