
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
  use rtic_monotonics::fugit::{Rate, RateExtU32};
  use super::*;
  use snr8503x_hal::gpio;
  use snr8503_pac::Gpio0;
  use snr8503x_hal::serial::{Serial, Config, SerialTx};
  use snr8503x_hal::system::System;


  /* bring dependencies into scope */

  #[shared]
  struct Shared {}

  #[local]
  struct Local {
    gpio0: Gpio0,
    //delay: Delay,
    serial: Serial,
    tx: SerialTx
  }

  #[init]
  fn init(mut cx: init::Context) -> (Shared, Local) {
    System::init_system(&cx.device);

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

    let config = Config::default();
    Serial::init(&cx.device, &config);

    let mut serial = Serial::serial0(cx.device.uart0, config);
    let mut tx = serial.split_tx();

    writeln!(&mut serial, "Starting serial Rx test\r").unwrap();    
    writeln!(&mut tx, "Starting serial Rx test, now via tx \r").unwrap();    


    // Schedule the blinking task
    task_blink::spawn().ok();
    task_serial::spawn().ok();
    (Shared {}, Local { gpio0: cx.device.gpio0, serial, tx })
  }
 
  #[task(local = [gpio0 ])]
  async fn task_blink(mut cx: task_blink::Context)  {
    let mut count = 0;
    let mut instant = Mono::now();
    loop {
        rprintln!("blink!");
        gpio::set_bits(cx.local.gpio0, 0x1);
        instant += 1.secs();
        Mono::delay_until(instant).await;

        gpio::reset_bits(cx.local.gpio0, 0x1);
        instant += 1.secs();
        Mono::delay_until(instant).await;
    }
  }

  #[task(local = [serial, tx], priority = 1 )]
  async fn task_serial(mut cx: task_serial::Context)  {
    let mut count = 0;
    writeln!(
      &mut cx.local.tx,
      " Please send characters to the device. Count nr:{:02}\r\n",
      count
    ).unwrap();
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
