#![allow(unsafe_code)]
#![allow(warnings)]
#![no_main]
#![no_std]

use defmt::info;
use defmt_rtt as _;
use panic_rtt_target as _;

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
    use snr8503_pac::hall;
    use snr8503x_hal::gpio::{GpioA, GpioB, Pin, PinMode};
    use snr8503x_hal::hall_sensor::HallEvent;
    use snr8503x_hal::hall_sensor::{self, HallConfigBit, HallSensor};
    use snr8503x_hal::serial::{self, Serial, SerialTx};
    use snr8503x_hal::system::{System, SystemDev};
    use snr8503x_hal::watchdog::Watchdog;
    /* bring dependencies into scope */

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: Pin,
        tx: SerialTx,
        tx1: SerialTx,
        hall: HallSensor,
    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        // initialize clocks to 48 mhz
        let system = System::init(cx.device.misc);
        system.switch_on(SystemDev::Uart);
        system.switch_on(SystemDev::Hall);

        // switch off watchdog
        let watchdog = Watchdog::init(cx.device.aon);

        // Initialize Mono interrupt & clocks
        Mono::start(cx.core.SYST, 48_000_000);

        info!("rtic_hall test");
        let gpioa = GpioA::init(cx.device.gpio0);
        let gpiob = GpioB::init(cx.device.gpio1);

        let led = gpioa.pa0;
        led.pin_mode(PinMode::Output);

        let config = serial::Config::default().baudrate(114700); // clock frequency is 49 mhz 2% too fast
        let serial = Serial::init(cx.device.uart0, gpiob.pb7, gpiob.pb6, config);

        let mut tx = serial.split_tx();
        let mut tx1 = serial.split_tx();

        writeln!(&mut tx, "Starting rtic_hall for testing hall sensor\r").unwrap();

        let config = hall_sensor::Config::default()
            .filter_width(1000)
            .filter_7_5(true);
        let mut hall = HallSensor::init(cx.device.hall, gpioa.pa4, gpioa.pa5, gpioa.pa6, config);
        hall.set_config_bit(HallConfigBit::ChangeIe);
        hall.set_config_bit(HallConfigBit::OverflowIe);

        // Schedule the blinking task
        task_blink::spawn().ok();
        (Shared {}, Local { led, tx, tx1, hall })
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

    // interrupt driven hall change
    #[task(binds=HALL_IRQn, local=[tx, hall],  priority = 2)]
    fn hall_task(mut cx: hall_task::Context) {
        let (change, overflow, sw) = cx.local.hall.is_all_event();
        if change {
            writeln!(
                &mut cx.local.tx,
                "C:{} t:{}",
                cx.local.hall.read_value(),
                cx.local.hall.read_width()
            );
            cx.local.hall.clear_event(HallEvent::Change);
        }
        if overflow {
            writeln!(&mut cx.local.tx, "Overlow");
            cx.local.hall.clear_event(HallEvent::Overflow);
        }
        if sw {
            writeln!(
                &mut cx.local.tx,
                "C:{} t:{}",
                cx.local.hall.read_value(),
                cx.local.hall.read_width()
            );
            cx.local.hall.clear_event(HallEvent::Software);
        }
    }

    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }
}
