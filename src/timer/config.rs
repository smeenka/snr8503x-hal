use crate::timer::TimerClkDiv;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub(crate) clk_div: TimerClkDiv,
    pub(crate) threshold: u32,
}

impl Config {
    /// set the prescaler for the timer
    pub fn clk_div(mut self, div: TimerClkDiv) -> Self {
        self.clk_div = div;
        self
    }

    // set the threshold for the timer. 
    // The hardware does add 1 to the value, so internally one is substracted
    // to the value given here
    pub fn threshold(mut self, threshold: u32) -> Self {
        self.threshold = if threshold > 0 {threshold -1} else {0};
        self
    }
    /// With the presfcaler to one, threshold to 48_000 
    pub fn khz_1(mut self) -> Self {
        self.clk_div = TimerClkDiv::Div1;
        self.threshold = 47_999;
        self
    }
    /// With the presfcaler to 16, threshold to 30_000 
    pub fn hz_100(mut self) -> Self {
        self.clk_div = TimerClkDiv::Div16;
        self.threshold = 29_999; 
        self
    }
    /// With the presfcaler to 1, threshold to 9_600 
    pub fn khz_5(mut self) -> Self {
        self.clk_div = TimerClkDiv::Div1;
        self.threshold = 9_599;
        self
    }
}

impl Default for Config {
    fn default() -> Config {
        // default reload value of 1 khz
        Config {
            clk_div: TimerClkDiv::Div1,
            threshold: 48_000,
        }
    }
}
