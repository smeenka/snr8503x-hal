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
    use snr8503x_hal::gpio::{GpioA, GpioB, Pin, PinMode};
    use snr8503x_hal::motor::{self, Config, Motor, MotorEvent};
    use snr8503x_hal::serial::Event;
    use snr8503x_hal::serial::{self, Serial, SerialTx};
    use snr8503x_hal::system::{System, SystemDev};
    use snr8503x_hal::timer::{self, Timer0, Timer1, TimerEvent};
    use snr8503x_hal::watchdog::Watchdog;

    /* bring dependencies into scope */

    #[shared]
    struct Shared {
        motor: Motor,
    }

    #[local]
    struct Local {
        led: Pin,
        tx0: SerialTx,
        tx1: SerialTx,
        tx2: SerialTx,
        count0: u32,
        count1: u32,
        count2: u32,
        timer0: Timer0,
        timer1: Timer1,
    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        // initialize clocks to 48 mhz
        let system = System::init(cx.device.misc);
        system.switch_on(SystemDev::Uart);
        system.switch_on(SystemDev::Timer0);
        system.switch_on(SystemDev::Timer1);
        system.switch_on(SystemDev::McPwm);

        // switch off watchdog
        let watchdog = Watchdog::init(cx.device.aon);

        // Initialize Mono interrupt & clocks
        Mono::start(cx.core.SYST, 48_000_000);

        info!("rtic_motor_basic");

        let gpioa = GpioA::init(cx.device.gpio0);
        let led = gpioa.pa0;
        led.pin_mode(PinMode::Output);
        let gpiob = GpioB::init(cx.device.gpio1);

        let config = serial::Config::default().baudrate(114700); // clock frequency is 49 mhz 2% too fast
        let serial = Serial::init(cx.device.uart0, gpiob.pb7, gpiob.pb6, config);

        // Configure P0.0 as Output, reset is not available anymore
        let mut tx0 = serial.split_tx();
        let mut tx1 = serial.split_tx();
        let mut tx2 = serial.split_tx();

        writeln!(&mut tx0, "Starting rtic_motor_basic test\r").unwrap();

        let config = timer::Config::default().khz_5();
        let timer0 = Timer0::init(cx.device.timer0, config);
        timer0.listen(TimerEvent::OverZero);

        let config = timer::Config::default().khz_5();
        let timer1 = Timer1::init(cx.device.timer1, config);
        timer1.listen(TimerEvent::OverZero);

        let config = motor::Config::default().khz_24().pins6(
            gpioa.pa10, gpioa.pa11, gpioa.pa12, gpioa.pa13, gpioa.pa14, gpioa.pa15,
        );

        let motor = Motor::init(cx.device.mcpwm, config);
        motor.listen0(MotorEvent::T0);

        // Schedule the blinking task
        task_blink::spawn().ok();
        (
            Shared { motor },
            Local {
                led,
                tx0,
                tx1,
                tx2,
                count0: 0,
                count1: 0,
                count2: 0,
                timer0,
                timer1,
            },
        )
    }

    #[task(local = [led ], shared =[motor])]
    async fn task_blink(mut cx: task_blink::Context) {
        let mut count = 0;
        let mut instant = Mono::now();
        let mut enabled = false;
        loop {
            info!("blink!");
            count += 1;
            cx.local.led.toggle();
            if count % 20 == 5 {
                enabled = true;
            }
            if count % 20 == 19 {
                enabled = false;
            }
            cx.shared.motor.lock(|m| {
                m.motor_oe(enabled);
            });
            instant += 1.secs();
            Mono::delay_until(instant).await;
        }
    }

    // interrupt driven receive task for serial
    // control is very basic, the motor will not run smooth. It cannot be compared to a foc controlled motor!
    #[task(binds=TIMER0_IRQn, local=[tx0, timer0, count0 ],  shared=[motor], priority = 2)]
    fn timer0_task(mut cx: timer0_task::Context) {
        *cx.local.count0 += 1;
        if *cx.local.count0 >= 600 {
            *cx.local.count0 = 0;
        }
        let p1 = *cx.local.count0 as u16;
        let p2 = (p1 + 200) % 600;
        let p3 = (p1 + 400) % 600;

        cx.shared.motor.lock(|m| {
            m.set_pwm([p1, p2, p3]);
            m.unpend0(MotorEvent::T0);
        });
        cx.local.timer0.unpend_all();
    }
    // interrupt driven receive task for timer1
    #[task(binds=TIMER1_IRQn, local=[tx1, timer1, count1],  priority = 2)]
    fn timer1_task(mut cx: timer1_task::Context) {
        *cx.local.count1 += 1;
        if *cx.local.count1 == 5000 {
            *cx.local.count1 = 0;
            writeln!(&mut cx.local.tx1, "Timer 1 tick\r").unwrap();
        }
        cx.local.timer1.unpend_all();
    }

    #[task(binds=MCPWM0_IRQn, local=[tx2, count2], shared=[motor],  priority = 3)]
    fn mcpwm0_task(mut cx: mcpwm0_task::Context) {
        *cx.local.count2 += 1;
        if *cx.local.count2 >= 24000 {
            *cx.local.count2 = 0;
            writeln!(&mut cx.local.tx2, "motor T0 tick\r").unwrap();
        }
        cx.shared.motor.lock(|m| {
            m.unpend0(MotorEvent::T0);
        });
    }

    #[exception]
    #[allow(unsafe_code)]
    unsafe fn DefaultHandler(irqn: i16) {
        panic!("Unhandled exception (IRQn = {})", irqn);
    }
}
