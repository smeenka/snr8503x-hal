#![deny(unsafe_code)]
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
    use nb::block;
    use rtic_monotonics::fugit::{Rate, RateExtU32};
    use rtic_sync::{channel::*, make_channel};
    use snr8503x_hal::adc::{self, Adc, AnalogSrc, RegisterBits, TriggerMode};
    use snr8503x_hal::gpio;
    use snr8503x_hal::gpio::{GpioA, GpioB, Pin, PinMode};
    use snr8503x_hal::serial::Event;
    use snr8503x_hal::serial::{self, Serial, SerialTx};
    use snr8503x_hal::system::{System, SystemDev};
    use snr8503x_hal::timer::{self, Timer0, TimerEvent};
    use snr8503x_hal::watchdog::Watchdog;

    /* bring dependencies into scope */

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: Pin,
        tx0: SerialTx,
        tx1: SerialTx,
        count0: u32,
        timer0: Timer0,
        adc: Adc,
    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        // initialize clocks to 48 mhz
        let system = System::init(cx.device.misc);
        system.switch_on(SystemDev::Uart);
        system.switch_on(SystemDev::Timer0);
        system.switch_on_adc();

        // switch off watchdog
        let watchdog = Watchdog::init(cx.device.aon);

        // Initialize Mono interrupt & clocks
        Mono::start(cx.core.SYST, 48_000_000);

        info!("rtic_analog");
        let gpioa = GpioA::init(cx.device.gpio0);
        let gpiob = GpioB::init(cx.device.gpio1);

        let led = gpioa.pa0;
        led.pin_mode(PinMode::Output);

        let config = serial::Config::default().baudrate(114700); // clock frequency is 49 mhz 2% too fast
        let serial = Serial::init(cx.device.uart0, gpiob.pb7, gpiob.pb6, config);
        let mut tx0 = serial.split_tx();
        let mut tx1 = serial.split_tx();

        writeln!(&mut tx0, "Testing ADC channels \r").unwrap();

        let config = timer::Config::default().khz_1();
        let timer0 = Timer0::init(cx.device.timer0, config);
        timer0.listen(TimerEvent::OverZero);

        let adc = Adc::init(cx.device.adc, adc::Config::default());
        adc.set_trigger_utimer(true); // select utimer as trimmger src
        adc.set_trigger_mode(TriggerMode::OneRound);
        adc.set_trigger_enable(true, false, false, false); // trigger on utimer0 channel 0
        adc.set_sampling_times(RegisterBits::Bits0123, 5);
        adc.set_sampling_source(0, AnalogSrc::Ref24);
        adc.set_sampling_source(1, AnalogSrc::Gnd);
        adc.set_sampling_source(2, AnalogSrc::Temp);
        adc.set_sampling_source(3, AnalogSrc::Ch4); // voltage supply
        adc.set_sampling_source(4, AnalogSrc::Ch5); // potmeter

        // Schedule the blinking task
        blink_task::spawn().ok();
        adc_task::spawn().ok();
        (
            Shared {},
            Local {
                led,
                tx0,
                tx1,
                count0: 0,
                timer0,
                adc,
            },
        )
    }
    #[task(local = [led ])]
    async fn blink_task(mut cx: blink_task::Context) {
        let mut count = 0;
        let mut instant = Mono::now();
        loop {
            info!("blink!");
            cx.local.led.toggle();
            instant += 1.secs();
            Mono::delay_until(instant).await;
        }
    }
    #[task(local = [adc, tx0 ])]
    async fn adc_task(mut cx: adc_task::Context) {
        let mut count = 0;
        let mut instant = Mono::now();
        loop {
            instant += 1.secs();
            let ref24 = cx.local.adc.read(0);
            let gnd = cx.local.adc.read(1);
            let temp = cx.local.adc.read(2) as f32;
            let temp = -0.595 * temp + 358.1;
            let volt = cx.local.adc.read(3) as f32;
            let volt = (2.4 * volt / 2048.0) * 34.0;
            let potm = (cx.local.adc.read(4) as f32) / 2048.0;

            writeln!(
                &mut cx.local.tx0,
                "ref: {} \t gnd: {} \t temp:{:.1}\t volt:{:.2} \t potm:{:.2} \r",
                ref24, gnd, temp, volt, potm
            )
            .unwrap();
            Mono::delay_until(instant).await;
        }
    }

    // interrupt driven receive task for serial
    #[task(binds=TIMER0_IRQn, local=[tx1, timer0, count0],  priority = 2)]
    fn timer0_task(mut cx: timer0_task::Context) {
        *cx.local.count0 += 1;
        if *cx.local.count0 == 1000 {
            *cx.local.count0 = 0;
            // writeln!(&mut cx.local.tx1, "Timer 0 tick\r").unwrap();
        }
        cx.local.timer0.unpend_all();
    }

    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }
}
