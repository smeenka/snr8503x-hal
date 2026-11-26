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
    use nb::block;
    use rtic_monotonics::fugit::{Rate, RateExtU32};
    use rtic_sync::{channel::*, make_channel};
    use snr8503x_hal::gpio::{Pin, PinMode, gpioa, gpiob};

    use snr8503x_hal::serial::Event;
    use snr8503x_hal::serial::{Config, Serial, SerialTx};
    use snr8503x_hal::system::{System, SystemDev};
    use snr8503x_hal::watchdog::Watchdog;
    /* bring dependencies into scope */

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: Pin,
        serial: Serial,
        tx: SerialTx,
        serial_recv: Receiver<'static, u8, 25>,
        serial_send: Sender<'static, u8, 25>,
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
        let serial = Serial::serial0(cx.device.uart0, pinsb.pb7, pinsb.pb6, config);
        serial.listen(Event::RxDone);
        let mut tx = serial.split_tx();

        writeln!(
            &mut tx,
            "Starting rtic_serial_int with receive in interrupt\r"
        )
        .unwrap();

        // Schedule the blinking task
        task_blink::spawn().ok();
        task_serial::spawn().ok();
        let (serial_send, serial_recv) = make_channel!(u8, 25);
        (
            Shared {},
            Local {
                led,
                serial,
                tx,
                serial_send,
                serial_recv,
            },
        )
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

    #[task(local = [serial_recv, tx], priority = 1 )]
    async fn task_serial(mut cx: task_serial::Context) {
        let mut count = 0;
        writeln!(
            &mut cx.local.tx,
            " Listening to characters with an interrupt and a channel queue\r\n"
        )
        .unwrap();
        loop {
            if let Ok(c) = cx.local.serial_recv.recv().await {
                block!(cx.local.tx.write_u8(c));
                if count % 10 == 0 {
                    Mono::delay(1.millis()).await
                }
            }
            count += 1;
        }
    }

    // interrupt driven receive task for serial
    #[task(binds=UART_IRQn, local=[serial, serial_send],  priority = 2)]
    fn timer_task(mut cx: timer_task::Context) {
        match cx.local.serial.read_u8() {
            Ok(a) => {
                cx.local.serial_send.try_send(a);
            }
            Err(_) => (),
        }
    }

    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }
}
