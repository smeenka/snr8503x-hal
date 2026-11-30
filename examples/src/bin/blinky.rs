#![no_main]
#![no_std]

// Some panic handler needs to be included. This one halts the processor on panic.
use cortex_m_rt::entry;
use defmt::info;
use defmt_rtt as _; // wires up RTT as the transport for defmt
use panic_halt as _;
use snr8503_pac as pac;
use snr8503x_hal::delay;
use snr8503x_hal::gpio::{GpioA, PinMode};
use snr8503x_hal::system::System;

// Use `main` as the entry point of this application, which may not return.
#[entry]
fn main() -> ! {
    // initialization
    let peripherals = pac::Peripherals::take().unwrap();
    let core_peripherals = cortex_m::Peripherals::take().unwrap();
    let _system = System::init(peripherals.misc);

    info!("blinky");

    // Initialize Delay (48MHz system clock)
    let mut delay = delay::Delay::new(core_peripherals.SYST, 48_000_000);
    // be sure to wait a few  seconds before the reset pin is configured as gpio output
    delay.delay_ms(1000);

    let gpio_a = GpioA::init(peripherals.gpio0);
    let pa0 = gpio_a.pa0;
    pa0.pin_mode(PinMode::Output);

    info!("Ready for takeoff");
    let mut count = 0;

    loop {
        info!("Set led:{}", count);
        count += 1;
        for _i in 0..4 {
            // application logic
            pa0.set_low();
            //gpio::set_bits(&peripherals.gpio0,0x201);
            delay.delay_ms(100); // 1s

            //gpio::reset_bits(&peripherals.gpio0, 0x201);
            pa0.set_high();
            delay.delay_ms(200);
        } // 1s
        //gpio::reset_bits(&peripherals.gpio0, 0x201);
        delay.delay_ms(1000);
    }
}
