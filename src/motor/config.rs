use crate::timer::TimerClkDiv;


#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub(crate) clk_div: TimerClkDiv,
    pub(crate) threshold0: u16,
    pub(crate) threshold1: u16,
    pub(crate) deadzone_p: u16,
    pub(crate) deadzone_n: u16,
}


impl Config {
    pub fn clk_div(mut self, div: TimerClkDiv) -> Self {
        self.clk_div = div;
        self
    }
    pub fn threshold0(mut self, threshold: u16) -> Self {
        self.threshold0 = threshold;
        self
    }
    pub fn threshold1(mut self, threshold: u16) -> Self {
        self.threshold1 = threshold;
        self
    }
    pub fn deadzone(mut self, dzn: u16, dzp: u16) -> Self {
        self.deadzone_n = dzn;
        self.deadzone_p = dzp;
        self
    }
    pub fn khz_1(mut self) -> Self {
        self.clk_div =  TimerClkDiv::Div1;
        self.threshold0 =  47_999;
        self
    }
    pub fn khz_24(mut self) -> Self {
        self.clk_div =  TimerClkDiv::Div1;
        self.threshold0 =  1_999;
        self
    }
}

impl Default for Config {
    fn default() -> Config {
        // default reload value of 24 khz
        Config {
            clk_div: TimerClkDiv::Div1,
            threshold0: 1_999,
            threshold1: 1_999,
            deadzone_p: 50,
            deadzone_n: 50,  // for a base clock of 48 Mhz (20 ns) this is about 1 us
         }
    }
}
