
#![deny(unsafe_code)]
#![allow(warnings)]
#![no_main]
#![no_std]

use defmt::info;
//use defmt_rtt as _;
use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_default};

use core::fmt::Write;
use rtic::app;
use rtic_monotonics::systick::prelude::*;
use snr8503_pac;
use cortex_m_rt::exception;

systick_monotonic!(Mono, 1000);

#[app(device = snr8503_pac, peripherals = true, dispatchers =[SPI_IRQn])]
mod app {
  use nb::block;  
  use rtic_monotonics::fugit::{Rate, RateExtU32};
  use rtic_sync::{channel::*, make_channel};
  use super::*;
  use snr8503x_hal::gpio;
  use snr8503_pac::Gpio0;
  use snr8503x_hal::serial::{self, Serial, SerialTx};
  use snr8503x_hal::system::{System, SystemDev};
  use snr8503x_hal::serial::Event;
  use snr8503x_hal::motor::{self, Motor, Config, MotorEvent};
  use snr8503x_hal::watchdog::Watchdog;  
  use snr8503x_hal::timer::{self, Timer0, Timer1, TimerEvent};

  /* bring dependencies into scope */

  #[shared]
  struct Shared {
    motor: Motor
  }

  #[local]
  struct Local {
    gpio0: Gpio0,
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
    let system = System::system(cx.device.misc);
    system.switch_on(SystemDev::Uart);
    system.switch_on(SystemDev::Timer0);
    system.switch_on(SystemDev::Timer1);
    system.switch_on(SystemDev::McPwm);

    // switch off watchdog
    let watchdog = Watchdog::watchdog(cx.device.aon);

    // Initialize Mono interrupt & clocks
    Mono::start(cx.core.SYST, 48_000_000);

    let channels = rtt_init_default!();
    rtt_target::set_print_channel(channels.up.0);   

    rprintln!("rtic_serial");

    // Configure P0.0 as Output, reset is not available anymore
    let mut gpio_config = gpio::InitStruct::default();
    gpio_config.pin = 0b1; // P0.0
    gpio_config.mode = gpio::Mode::Output;
    gpio::init(&cx.device.gpio0, &gpio_config);

    let config = serial::Config::default().baudrate(114700); // clock frequency is 49 mhz 2% too fast
    let serial = Serial::serial0(cx.device.uart0, config);
    Serial::port1_pin67(&cx.device.gpio1);
    let mut tx0 = serial.split_tx();
    let mut tx1 = serial.split_tx();
    let mut tx2 = serial.split_tx();

    writeln!(&mut tx0, "Starting rtic_timer01\r").unwrap();    

    let config = timer::Config::default().khz_5();
    let timer0 = Timer0::timer0(cx.device.timer0, config);
    timer0.listen(TimerEvent::OverZero);

    let config = timer::Config::default().khz_5();
    let timer1 = Timer1::timer1(cx.device.timer1, config);
    timer1.listen(TimerEvent::OverZero);

    let config = motor::Config::default().khz_24();
    let motor = Motor::motor(cx.device.mcpwm, config);
    motor.listen0(MotorEvent::T0);
    Motor::port0_pin10_15(&cx.device.gpio0);


    // Schedule the blinking task
    task_blink::spawn().ok();
    (Shared {motor}, Local { gpio0: cx.device.gpio0, tx0, tx1, tx2, count0: 0, count1:0, count2:0, timer0, timer1 })
  }
 
  #[task(local = [gpio0 ], shared =[motor])]
  async fn task_blink(mut cx: task_blink::Context)  {
    let mut count = 0;
    let mut instant = Mono::now();
    let mut enabled = false;
    loop {
        rprintln!("blink!");
        count += 1;
        gpio::set_bits(cx.local.gpio0, 0x1);
        instant += 1.secs();
        Mono::delay_until(instant).await;

        gpio::reset_bits(cx.local.gpio0, 0x1);
        instant += 1.secs();
        Mono::delay_until(instant).await;
        if count %20 == 5 {
          enabled = true;

        }
        if count %20 == 19 {
          enabled = false;
        }
        cx.shared.motor.lock(|m| {
          m.motor_oe(enabled);
        });
    }
  }

  // interrupt driven receive task for serial
  #[task(binds=TIMER0_IRQn, local=[tx0, timer0, count0 ],  shared=[motor], priority = 2)]
  fn timer0_task(mut cx: timer0_task::Context) {
      *cx.local.count0 +=1;
      if *cx.local.count0 >= 600 {
        *cx.local.count0 = 0;
      } 
      let p1 = *cx.local.count0 as u16;
      let p2 = (p1 + 200) % 600;
      let p3 = (p1 + 400) % 600;
      
      cx.shared.motor.lock(|m| {
        m.set_pwm([p1,p2,p3]);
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
