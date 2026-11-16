//! examples/smallest.rs

#![no_main]
#![no_std]

use cortex_m_rt::exception;
use panic_rtt_target as _;
use defmt::info;
use rtt_target::{rprintln, rtt_init, ChannelMode};
use rtic::app;
use snr8503_pac;

#[app(device = snr8503_pac)]
mod app {
    use super::*;
    use snr8503x_hal::system::{System, SystemDev};
    use snr8503x_hal::gpio;
    use snr8503x_hal::delay::Delay;
    use snr8503_pac::Gpio0;
    use snr8503x_hal::watchdog::Watchdog;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        gpio0: Gpio0, delay: Delay
    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        // initialize clocks to 48 mhz
        let system = System::system(cx.device.misc);
        system.switch_on(SystemDev::Uart);

        // switch off watchdog
        let watchdog = Watchdog::watchdog(cx.device.aon);        

        let channels = rtt_init! { 
        up: {
            0: { size: 256, mode: ChannelMode::NoBlockSkip, name: "terminal", section: ".rtt_data" }
            1: { size: 256, mode: ChannelMode::NoBlockSkip, name: "defmt", section: ".rtt_data" }
        }
        down: {
            0: { size: 16, name: "terminal", section: ".rtt_data" }
        }
        section_cb: ".rtt_data"
        };    
        rtt_target::set_print_channel(channels.up.0);
        rtt_target::set_defmt_channel(channels.up.1);    
        
        // Initialize Delay (48 MHz system clock)
        let mut delay = Delay::new(cx.core.SYST, 48_000_000);
        // be sure to wait a second before the reset pin is configured as gpio output
        delay.delay_ms(1000); 

        let mut gpio_config = gpio::InitStruct::default();
        gpio_config.pin = 0b1; // P0.0
        gpio_config.mode = gpio::Mode::Output;
        gpio::init(&cx.device.gpio0, &gpio_config);

        rprintln!("rtic_blinky");        
        (Shared {}, Local {
            gpio0: cx.device.gpio0,
            delay
        })
    }

    #[idle(local=[gpio0, delay])]
    fn idle(cx: idle::Context) -> ! {
        let gpio = cx.local.gpio0;
        loop {
            rprintln!("X!");        
            info!("i)");
            gpio::reset_bits(&gpio, 0x1);
            cx.local.delay.delay_ms(1000);

            gpio::set_bits(&gpio, 0x1);
            cx.local.delay.delay_ms(1000);
        }
    }
        
    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }    
}

