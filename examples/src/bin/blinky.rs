#![no_main]
#![no_std]

// Some panic handler needs to be included. This one halts the processor on panic.
use panic_halt as _;
use core::default::Default;
use defmt::info;
//use defmt_rtt as _; // wires up RTT as the transport for defmt
use rtt_target::{rprintln, rtt_init_default};
use snr8503x_hal::gpio;
use snr8503x_hal::delay;
use snr8503x_hal::system::System;
use cortex_m_rt::entry;
use snr8503_pac as pac;

// Use `main` as the entry point of this application, which may not return.
#[entry]
fn main() -> ! {
    // initialization
    let peripherals = pac::Peripherals::take().unwrap();
    let core_peripherals = cortex_m::Peripherals::take().unwrap();
    System::init_system(&peripherals);

    let channels = rtt_init_default!();
    rtt_target::set_print_channel(channels.up.0);
    rprintln!("blinky");

    // Initialize Delay (48MHz system clock)
    let mut delay = delay::Delay::new(core_peripherals.SYST, 48_000_000);
    // be sure to wait a few  seconds before the reset pin is configured as gpio output
    delay.delay_ms(1000); 

    // Configure P0.0 as Output
    let mut gpio_config = gpio::InitStruct::default();
    gpio_config.pin = 0x201; // P0.0
    gpio_config.mode = gpio::Mode::Output;
    gpio::init(&peripherals.gpio0, &gpio_config);

    rprintln!("Ready for takeoff");
    let mut count = 0;

    loop {
        rprintln!("Set led:{}", count);
        count +=1;
        for _i in 0..4 { 
        // application logic
            gpio::set_bits(&peripherals.gpio0,0x201);
            delay.delay_ms(100); // 1s

            gpio::reset_bits(&peripherals.gpio0, 0x201);
            delay.delay_ms(200); 
        }// 1s
        gpio::reset_bits(&peripherals.gpio0, 0x201);
        delay.delay_ms(1000); 
    }
}
