
use snr8503_pac::{Gpio0, Gpio1, gpio0};

#[derive(Clone, PartialEq)]
#[repr(u32)]
pub enum AfMode {
    Analog = 0,
    CmpOut = 1,
    HallInput = 2,
    McPwm = 3,
    Uart = 4,
    Spi = 5,
    I2c = 6,
    Timer0 = 7,
    Timer1 = 8,
    AdcTrigger = 9,
}


#[derive(Clone, PartialEq)]
pub enum PinMode {
    Input,
    Output,
    Analog,
}

#[derive(Clone, PartialEq)]
pub enum PullMode {
    NoPull,
    PullUp
}


/// Extension trait to split a GPIO peripheral in independent pins and registers
pub trait GpioExt {
    /// The parts to split the GPIO into
    type Parts;

    /// Splits the GPIO block into independent pins and registers
    fn split(self) -> Self::Parts;
}

#[derive(Clone, PartialEq)]
pub struct Pin {
    i: u8,
    port_nr: u8
}

impl Pin {
    pub fn is_high(&self) -> bool {
        let (port, mask) = self.get_port_mask();
        unsafe { (*port).gpio_pdi().read().bits() & mask != 0 }
    }
    pub fn is_low(&self) -> bool {
        !self.is_high()
    }
    pub fn set_high(&self)  {
        let (port, mask) = self.get_port_mask();
        unsafe { (*port).gpio_bsrr().write(|w| w.bits(mask)) };
    }

    pub fn set_low(&self)  {
        let (port, mask) = self.get_port_mask();
        unsafe { (*port).gpio_brr().write(|w| w.bits(mask)) };
    }

    pub fn is_set_low(&self) -> bool {
        !self.is_set_high()
    }

    pub fn is_set_high(&self) -> bool {
        let (port, mask) = self.get_port_mask();
        unsafe { (*port).gpio_pdo().read().bits() & mask != 0 }
    }

    pub fn toggle(&self){
        if self.is_set_low() {
            self.set_high()
        } else {
            self.set_low()
        }
    }

    /* 
    pub fn read_input_data(&self) -> u32{
        unsafe { (*$GPIOX::ptr()).gpio_pdi().read().bits() }

    }

    pub fn read_output_data(&self) -> u32{
        unsafe { (*$GPIOX::ptr()).gpio_pdo().read().bits() }

    }  
    */ 

    pub fn pin_mode(&self, pin_mode: PinMode) {
        let (port, mask) = self.get_port_mask();
        match pin_mode {
            PinMode::Input => {
                unsafe { (*port).gpio_pie().modify(|r, w| w.bits(r.bits() | mask) ) };
                unsafe { (*port).gpio_poe().modify(|r, w| w.bits(r.bits() & !mask) ) };
            }
            PinMode::Output => {
                unsafe { (*port).gpio_pie().modify(|r, w|  w.bits(r.bits() & !mask)) };
                unsafe { (*port).gpio_poe().modify(|r, w|  w.bits(r.bits() | mask)) };
            }
            PinMode::Analog => {
                unsafe { (*port).gpio_poe().modify(|r, w|  w.bits(r.bits() & !mask) ) };
                unsafe { (*port).gpio_pie().modify(|r, w|  w.bits(r.bits() & !mask) )};
            }
        }                
    }
    pub fn pull_mode(&self, pull_mode: PullMode) {
        let (port, mask) = self.get_port_mask();
        match pull_mode {
            PullMode::PullUp => {
                unsafe { (*port).gpio_pue().modify(|r, w|  w.bits(r.bits() | mask) )};
            }
            PullMode::NoPull => {
                unsafe { (*port).gpio_pue().modify(|r, w|  w.bits(r.bits() & !mask) )};
            }
        }
    }
    fn opendrain(&self, open_drain: bool) {
        let (port, mask) = self.get_port_mask();
        if open_drain {
            unsafe { (*port).gpio_pode().modify(|r, w|  w.bits(r.bits() | mask) )};
        } else {
            unsafe { (*port).gpio_pode().modify(|r, w|  w.bits(r.bits() & !mask) )};
        }
    }
    pub fn af_function(&self, af: AfMode){
        let (port, _) = self.get_port_mask();
        let pin_nr = self.i;
        let shift = (pin_nr % 4) * 4;
        let mask = !(0xF << shift);
        let af_val = (af as u32) << shift;

        if pin_nr < 4 {
            unsafe { (*port).gpio_f3210().modify(|r, w|  w.bits((r.bits() & mask) | af_val) )};
        } else if pin_nr < 8 {
            unsafe { (*port).gpio_f7654().modify(|r, w|  w.bits((r.bits() & mask) | af_val) )};
        } else if pin_nr < 12 {
            unsafe { (*port).gpio_fba98().modify(|r, w|  w.bits((r.bits() & mask) | af_val) )};
        } else if pin_nr < 16 {
            unsafe { (*port).gpio_ffedc().modify(|r, w|  w.bits((r.bits() & mask) | af_val) )};
        }
    }

    fn get_port_mask(&self) -> (*const gpio0::RegisterBlock, u32) {
        let port = if self.port_nr == 1 {
            Gpio1::ptr()
        } else  {
            Gpio0::ptr()
        };
        let mask = 1 << self.i;
        (port, mask)
    }
}




macro_rules! gpio {
    ($GPIOX:ident, $gpiox:ident, $PXx:ident, $Pxn:expr, [
        $($PXi:ident: ($pxi:ident, $i:expr),)+
    ]) => {
        /// GPIO
        pub mod $gpiox {
            use super::*;

            /// GPIO parts
            pub struct Parts {
                $(
                    pub $pxi: Pin,
                )+
            }

            pub fn split() -> Parts {
                Parts {
                    $(
                        $pxi: Pin { i: $i, port_nr: $Pxn},
                    )+
                }
            }
        }

        //pub use $gpiox::{ $($PXi,)+ };
    }
}

gpio!(Gpio0, gpioa, PA, 0, [
    PA0: (pa0, 0),
    PA1: (pa1, 1),
    PA2: (pa2, 2),
    PA3: (pa3, 3),
    PA4: (pa4, 4),
    PA5: (pa5, 5),
    PA6: (pa6, 6),
    PA7: (pa7, 7),
    PA8: (pa8, 8),
    PA9: (pa9, 9),
    PA10: (pa10, 10),
    PA11: (pa11, 11),
    PA12: (pa12, 12),
    PA13: (pa13, 13),
    PA14: (pa14, 14),
    PA15: (pa15, 15), 
]);

gpio!(Gpio1, gpiob, PB, 1, [
    PB0: (pb0, 0),
    PB1: (pb1, 1),
    PB2: (pb2, 2),
    PB3: (pb3, 3),
    PB4: (pb4, 4),
    PB5: (pb5, 5),
    PB6: (pb6, 6),
    PB7: (pb7, 7),
    PB8: (pb8, 8),
    PB9: (pb9, 9),
]);

