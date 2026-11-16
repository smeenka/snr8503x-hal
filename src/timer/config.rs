use crate::timer::TimerClkDiv;


#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub(crate) clk_div: TimerClkDiv,
    pub(crate) threshold: u32,

}


impl Config {
    pub fn clk_div(mut self, div: TimerClkDiv) -> Self {
        self.clk_div = div;
        self
    }
    pub fn threshold(mut self, threshold: u32) -> Self {
        self.threshold = threshold;
        self
    }
    pub fn khz_1(mut self) -> Self {
        self.clk_div =  TimerClkDiv::Div1;
        self.threshold =  47_999;
        self
    }
    pub fn hz_100(mut self) -> Self {
        self.clk_div =  TimerClkDiv::Div2;
        self.threshold =  59_999;
        self
    }
    pub fn khz_5(mut self) -> Self {
        self.clk_div =  TimerClkDiv::Div1;
        self.threshold =  9_599;
        self
    }
}

impl Default for Config {
    fn default() -> Config {
        // default reload value of 1 khz
        Config {
            clk_div: TimerClkDiv::Div1,
            threshold: 48_000
        }
    }
}
