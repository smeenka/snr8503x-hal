use core::pin::Pin;


#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum WordLength {
    Bits8 = 0b0,
    Bits9 = 0b1
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum Parity {
    ParityNone  = 0b00000,
    ParityEven  = 0b10000,
    ParityOdd   = 0b11000,
}
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum BitOrder {
    LsbFirst  = 0b000,
    MsbFirst  = 0b100,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum PinSelect {
    P1_67,
    P0_78
}


#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum StopBits {
    #[doc = "2 stop bits"]
    Stop1 = 0b00,
    #[doc = "2 stop bits"]
    Stop2 = 0b10,
}

#[derive(Debug)]
pub struct InvalidConfig;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub(crate) baudrate: u32,
    pub(crate) wordlength: WordLength,
    pub(crate) parity: Parity,
    pub(crate) bitorder: BitOrder,
    pub(crate) stopbits: StopBits,
    pub(crate) pinselect: PinSelect,
}


impl Config {
    pub fn baudrate(mut self, b: u32) -> Self {
        self.baudrate = b;
        self
    }

    pub fn parity_(mut self, p: Parity) -> Self {
        self.parity = p;
        self
    }

    pub fn wordlength(mut self, w: WordLength) -> Self {
        self.wordlength = w;
        self
    }
    pub fn bitorder(mut self, b: BitOrder) -> Self {
        self.bitorder = b;
        self
    }
    pub fn stopbits(mut self, s: StopBits) -> Self {
        self.stopbits = s;
        self
    }
    pub fn pinselect(mut self, p: PinSelect) -> Self {
        self.pinselect = p;
        self
    }
}

impl Default for Config {
    fn default() -> Config {
        Config {
            baudrate: 115200,
            wordlength: WordLength::Bits8,
            parity: Parity::ParityNone,
            stopbits: StopBits::Stop1,
            bitorder:BitOrder::LsbFirst,
            pinselect: PinSelect::P1_67
        }
    }
}
