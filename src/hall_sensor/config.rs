#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum HallClockDiv {
    Div1 = 0b00 << 16,
    Div2 = 0b01 << 16,
    Div4 = 0b10 << 16,
    Div8 = 0b11 << 16,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub(crate) clock_div: HallClockDiv,
    pub(crate) filter_width: u16,
    pub(crate) filter_7_5: bool,
    pub(crate) threshold: u32,
}


impl Config {
    pub fn clock_div(mut self, d: HallClockDiv) -> Self {
        self.clock_div = d;
        self
    }

    pub fn filter_width(mut self, f: u16) -> Self {
        self.filter_width = f & 0x7FFF;
        self
    }

    pub fn filter_7_5(mut self, f: bool) -> Self {
        self.filter_7_5 = f;
        self
    }
    pub fn threshold(mut self, t: u32) -> Self {
        self.threshold = t;
        self
    }
}

impl Default for Config {
    fn default() -> Config {
        Config {
            clock_div: HallClockDiv::Div1,
            filter_width: 5000,  // with a clock of 48 Hhz, this is a filter width of 5000/48_000_000 = 104 us.
            filter_7_5: true,
            threshold: 48_000_000, // after 1 second detect motor stall
        }
    }
}
