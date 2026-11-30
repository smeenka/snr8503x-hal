//! examples/smallest.rs

#![no_main]
#![no_std]

use panic_halt as _;
use rtic::app;
use rtic_monotonics::systick::prelude::*;

systick_monotonic!(Mono, 1000);

#[app(device = snr8503_pac)]
mod app {
    use super::*;
    use cortex_m_rt::exception;
    use defmt::info;
    use snr8503x_hal::gpio::{GpioA, Pin, PinMode};
    use snr8503x_hal::system::System;
    use snr8503x_hal::watchdog::Watchdog;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: Pin,
    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        // initialize clocks to 48 mhz
        let system = System::init(cx.device.misc);

        // Initialize Mono interrupt & clocks
        Mono::start(cx.core.SYST, 48_000_000);

        // switch off watchdog
        let watchdog = Watchdog::init(cx.device.aon);

        let gpioa = GpioA::init(cx.device.gpio0);
        let led = gpioa.pa0;
        led.pin_mode(PinMode::Output);

        info!("rtic_blinky");
        blink_task::spawn().ok();
        (Shared {}, Local { led })
    }

    #[task(local=[led])]
    async fn blink_task(cx: blink_task::Context) -> ! {
        let mut instant = Mono::now();
        loop {
            info!("i)");
            cx.local.led.toggle();
            instant += 1.secs();
            Mono::delay_until(instant).await;
        }
    }

    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }
}
