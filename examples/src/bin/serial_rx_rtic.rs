
#![deny(unsafe_code)]
#![allow(warnings)]
#![no_main]
#![no_std]

use defmt::info;
use defmt_rtt as _;
use panic_halt as _;

use core::fmt::Write;
use rtic::app;
use rtic_monotonics::systick::prelude::*;
use snr8503_pac;


//systick_monotonic!(Mono, 1000);

#[app(device = snr8503_pac, peripherals = true, dispatchers = [I2C_IRQn])]
mod app {
  use rtic_monotonics::fugit::{Rate, RateExtU32};
  use super::*;
  use snr8503x_hal::gpio;
  use snr8503_pac::Gpio0;
  use snr8503x_hal::serial::{Serial, Config, SerialTx};
  use snr8503x_hal::system::System;
  use snr8503x_hal::delay;


  /* bring dependencies into scope */

  #[shared]
  struct Shared {}

  #[local]
  struct Local {
    gpio0: Gpio0,
    tx: SerialTx,
    serial: Serial,
  }

  #[init]
  fn init(mut cx: init::Context) -> (Shared, Local) {
    let peripherals = snr8503_pac::Peripherals::take().unwrap();
    let core_peripherals = cortex_m::Peripherals::take().unwrap();

    System::init_system(&peripherals);

    //info!("Starting blinky");
    // Initialize Delay (48 MHz system clock)
    //let mut delay = delay::Delay::new(core_peripherals.SYST, 48_000_000);
    // be sure to wait a second before the reset pin is configured as gpio output
    //delay.delay_ms(1000); 

    // Configure P0.0 as Output
    let mut gpio_config = gpio::InitStruct::default();
    gpio_config.pin = 0b1; // P0.0
    gpio_config.mode = gpio::Mode::Output;
    gpio::init(&peripherals.gpio0, &gpio_config);


    let config = Config::default();
    let mut serial = Serial::serial0(&peripherals, config);
    let tx = serial.split_tx();

    writeln!(&mut serial, "Starting serial Rx test\r").unwrap();    


    // Schedule the blinking task
    blink::spawn().ok();
    serial::spawn().ok();
    (Shared {}, Local { gpio0: peripherals.gpio0, serial, tx })
  }

  #[task(local = [gpio0])]
  async fn blink(cx: blink::Context) {
    loop {
        gpio::set_bits(cx.local.gpio0, 0x1);
        //Mono::delay(1000.millis()).await;
  cortex_m::asm::delay(10000_000);

        gpio::reset_bits(cx.local.gpio0, 0x1);
        //Mono::delay(1000.millis()).await;
  cortex_m::asm::delay(10000_000);
    }
  }

  #[task(local = [tx, serial])]
  async fn serial(cx: serial::Context) {
    let mut count = 0;
    loop {
      core::writeln!(
        cx.local.tx,
        " Please send characters to the device. Count nr:{:02}\r\n",
        count
      )
      .unwrap();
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
    //Mono::delay(1000.millis()).await;
  cortex_m::asm::delay(10000_000);
}

}
