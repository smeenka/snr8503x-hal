
#![allow(unsafe_code)]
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
  use snr8503_pac::{Gpio0, hall};
  use snr8503x_hal::serial::{self, Serial, SerialTx};
  use snr8503x_hal::hall_sensor::{self, HallSensor, HallConfigBit};
  use snr8503x_hal::system::{System, SystemDev};
  use snr8503x_hal::hall_sensor::HallEvent;
  use snr8503x_hal::watchdog::Watchdog;
  /* bring dependencies into scope */

  #[shared]
  struct Shared {}

  #[local]
  struct Local {
    gpio0: Gpio0,
    tx: SerialTx,
    tx1: SerialTx,
    hall: HallSensor
  }

  #[init]
  fn init(mut cx: init::Context) -> (Shared, Local) {
    // initialize clocks to 48 mhz
    let system = System::system(cx.device.misc);
    system.switch_on(SystemDev::Uart);
    system.switch_on(SystemDev::Hall);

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


    let config = serial::Config::default();
    let mut serial = Serial::serial0(cx.device.uart0, config);
    Serial::port1_pin67(&cx.device.gpio1);
    let mut tx = serial.split_tx();
    let mut tx1 = serial.split_tx();

    writeln!(&mut tx, "Starting rtic_hall for testing hall sensor\r").unwrap();    
    
    let config = hall_sensor::Config::default().filter_width(1000).filter_7_5(true);
    let mut hall = HallSensor::hall_sensor(cx.device.hall, config);
    hall.set_config_bit(HallConfigBit::ChangeIe);
    hall.set_config_bit(HallConfigBit::OverflowIe);
    HallSensor::port0_pin456(&cx.device.gpio0);

    // Schedule the blinking task
    task_blink::spawn().ok();
    (Shared {}, Local { gpio0: cx.device.gpio0, tx, tx1, hall  })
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
 
  // interrupt driven hall change
  #[task(binds=HALL_IRQn, local=[tx, hall],  priority = 2)]
  fn hall_task(mut cx: hall_task::Context) {
    let (change, overflow, sw) = cx.local.hall.is_all_event();
    if change {
        writeln!(&mut cx.local.tx, "C:{} t:{}", cx.local.hall.read_value(), cx.local.hall.read_width());
        cx.local.hall.clear_event(HallEvent::Change);
    }
    if overflow {
        writeln!(&mut cx.local.tx, "Overlow");
        cx.local.hall.clear_event(HallEvent::Overflow);
    }
    if sw {
        writeln!(&mut cx.local.tx, "C:{} t:{}", cx.local.hall.read_value(), cx.local.hall.read_width());
        cx.local.hall.clear_event(HallEvent::Software);
    }
  }  
 

  #[exception]
  #[allow(unsafe_code)]
  unsafe fn DefaultHandler(irqn: i16) {
      panic!("Unhandled exception (IRQn = {})", irqn);
  } 
}
