#![allow(non_snake_case)]
#![allow(unsafe_code)]

use crate::SYSTEM_FREQ;
use crate::gpio::{AfMode, Pin, PinMode};
use crate::serial::{Config, InvalidConfig};
use core::fmt;
use nb::block;
use snr8503_pac::Uart0;

/// Serial error
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Framing error
    Framing,
    /// Noise error
    Noise,
    /// RX buffer overrun
    Overrun,
    /// Parity check error
    Parity,
}

/// Interrupt event
///
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum Event {
    CheckError = 1 << 4,
    StopError = 1 << 3,
    TxBufEmpty = 1 << 2,
    RxDone = 1 << 1,
    TxDone = 1 << 0,
}

impl Event {
    fn val(self) -> u32 {
        self as u32
    }
}

/// Serial transmitter
pub struct SerialTx {
    //    uart: &'static uart0::RegisterBlock,
}

/// Serial abstraction
pub struct Serial {
    tx: SerialTx,
    uart: Uart0,
}

pub trait SerialExt: Sized {
    fn uart(self, config: Config) -> Result<Serial, InvalidConfig>;
}

impl Serial {
    // constructor
    pub fn init(uart0: Uart0, rxd: Pin, txd: Pin, config: Config) -> Self {
        //let uart = &peripherals.uart0;
        // baudrate
        let bdr = config.baudrate;
        let div = (SYSTEM_FREQ / bdr) - 1;
        uart0
            .uart_divh()
            .write(|w| unsafe { w.bits((div / 0x100) & 0xFF) });
        uart0.uart_divl().write(|w| unsafe { w.bits(div & 0xFF) });

        // configuration
        let mut creg = config.parity as u32;
        creg |= config.stopbits as u32;
        creg |= config.wordlength as u32;
        creg |= config.bitorder as u32;
        uart0.uart_ctrl().write(|w| unsafe { w.bits(creg) });
        rxd.af_function(AfMode::Uart);
        rxd.pin_mode(PinMode::Input);
        txd.af_function(AfMode::Uart);
        txd.pin_mode(PinMode::Output);
        Serial {
            tx: SerialTx {},
            uart: uart0, //:  unsafe {&(*Uart0::ptr())}
        }
    }

    /// Starts listening for an interrupt event
    pub fn listen(&self, event: Event) {
        self.uart
            .uart_ie()
            .modify(|r, w| unsafe { w.bits(r.bits() | event as u32) });
    }

    /// Stop listening for an interrupt event
    pub fn unlisten(&self, event: Event) {
        self.uart
            .uart_ie()
            .modify(|r, w| unsafe { w.bits(r.bits() & !(event as u32)) });
    }

    /// Check if interrupt event is pending
    pub fn is_pending(&self, event: Event) -> bool {
        (self.uart.uart_if().read().bits() & event.val()) != 0
    }

    /// Clear pending interrupt
    pub fn unpend(&self, event: Event) {
        self.uart
            .uart_if()
            .write(|w| unsafe { w.bits(event.val()) });
    }
    pub fn read_u8(&self) -> nb::Result<u8, nb::Error<Error>> {
        let mask = Event::RxDone as u32;
        if self.uart.uart_if().read().bits() & mask == mask {
            self.uart.uart_if().write(|w| unsafe { w.bits(mask) });
            Ok((self.uart.uart_buff().read().bits() & 0xFF) as u8)
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
    pub fn write_u8(&self, byte: u8) -> nb::Result<(), nb::Error<Error>> {
        // write unconditional a byte
        self.uart
            .uart_buff()
            .write(|w| unsafe { w.bits(byte as u32) });
        let mask = Event::TxDone as u32;
        // wait until txdone interrupt flag is set
        while self.uart.uart_if().read().bits() & mask != mask {}
        self.uart.uart_if().write(|w| unsafe { w.bits(mask) });
        // wait 1 us  (10% of  bit time on 115200 baud), to compensate for the clock error of the chip
        cortex_m::asm::delay(48);
        Ok(())
    }

    pub fn split_tx(&self) -> SerialTx {
        SerialTx {}
    }
}

impl fmt::Write for Serial {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let _ = s
            .as_bytes()
            .iter()
            .map(|c| block!(self.tx.write_u8(*c)))
            .last();
        Ok(())
    }
}

impl fmt::Write for SerialTx {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let _ = s
            .as_bytes()
            .iter()
            .map(|c| block!(self.write_u8(*c)))
            .last();
        Ok(())
    }
}

impl SerialTx {
    /// write a byte, always block until byte is send
    pub fn write_u8(&self, byte: u8) -> nb::Result<(), nb::Error<Error>> {
        let uart = unsafe { &(*Uart0::ptr()) };
        // write unconditional a byte
        uart.uart_buff().write(|w| unsafe { w.bits(byte as u32) });
        let mask = Event::TxDone as u32;
        // wait until txdone interrupt flag is set
        while uart.uart_if().read().bits() & mask != mask {}
        uart.uart_if().write(|w| unsafe { w.bits(mask) });
        // wait half a bit time on 115200 baud, to compensate for the baudrate variations
        cortex_m::asm::delay(24);
        Ok(())
    }
}
