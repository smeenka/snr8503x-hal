#![deny(unsafe_code)]
#![allow(warnings)]
#![no_main]
#![no_std]

use defmt::info;
use defmt_rtt as _;
use panic_halt as _;

use core::fmt::Write;
use cortex_m_rt::exception;
use rtic::app;
use rtic_monotonics::systick::prelude::*;
use snr8503_pac;

systick_monotonic!(Mono, 1000);

#[app(device = snr8503_pac, peripherals = true, dispatchers =[SPI_IRQn])]
mod app {
    use super::*;
    use rtic_monotonics::fugit::{Rate, RateExtU32};
    use snr8503x_hal::gpio::{Pin, PinMode, gpioa, gpiob};
    use snr8503x_hal::serial::{Config, Serial, SerialTx};
    use snr8503x_hal::system::{System, SystemDev};
    use snr8503x_hal::watchdog::Watchdog;

    /* bring dependencies into scope */

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: Pin,
        //delay: Delay,
        serial: Serial,
        tx: SerialTx,
    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        // initialize clocks to 48 mhz
        let system = System::system(cx.device.misc);
        system.switch_on(SystemDev::Uart);

        // switch off watchdog
        let watchdog = Watchdog::watchdog(cx.device.aon);

        // Initialize Mono interrupt & clocks
        Mono::start(cx.core.SYST, 48_000_000);

        info!("rtic_serial");

        let pinsa = gpioa::split();
        let led = pinsa.pa0;
        led.pin_mode(PinMode::Output);
        let pinsb = gpiob::split();

        let config = Config::default().baudrate(114700); // clock frequency is 49 mhz 2% too fast
        let mut serial = Serial::serial0(cx.device.uart0, pinsb.pb7, pinsb.pb6, config);
        let mut tx = serial.split_tx();
        writeln!(&mut serial, "Starting serial Rx test\r").unwrap();
        writeln!(&mut tx, "Starting serial Rx test, now via tx \r").unwrap();

        // Schedule the blinking task
        task_blink::spawn().ok();
        task_serial::spawn().ok();
        (Shared {}, Local { led, serial, tx })
    }

    #[task(local = [led ])]
    async fn task_blink(mut cx: task_blink::Context) {
        let mut count = 0;
        let mut instant = Mono::now();
        loop {
            info!("blink!");
            cx.local.led.toggle();
            instant += 1.secs();
            Mono::delay_until(instant).await;
        }
    }

    #[task(local = [serial, tx], priority = 1 )]
    async fn task_serial(mut cx: task_serial::Context) {
        let mut count = 0;
        writeln!(
            &mut cx.local.tx,
            " Please send characters to the device. Count nr:{:02}\r\n",
            count
        )
        .unwrap();
        loop {
            Mono::delay(1.millis()).await;
            count += 1;
            let mut buffer = [0_u8; 64];
            match cx.local.serial.read_u8() {
                Ok(a) => {
                    cx.local.tx.write_u8(65);
                    cx.local.tx.write_u8(a);
                }
                Err(_) => (),
            }
        }
    }

    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }
}
