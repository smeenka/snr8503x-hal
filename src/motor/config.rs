use crate::gpio::{AfMode, Pin, PinMode, PullMode};
use crate::timer::TimerClkDiv;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, PartialEq)]
pub struct Config {
    pub(crate) clk_div: TimerClkDiv,
    pub(crate) threshold0: u16,
    pub(crate) threshold1: u16,
    pub(crate) deadzone_p: u16,
    pub(crate) deadzone_n: u16,
    pub(crate) stop: Option<Pin>,
}

impl Config {
    pub fn clk_div(mut self, div: TimerClkDiv) -> Self {
        self.clk_div = div;
        self
    }
    /// Set the threshold for timer0. Note that the hardware does add 1 to the value
    /// So the value given her is substracted with 1 
    pub fn threshold0(mut self, threshold: u16) -> Self {
        self.threshold0 = if threshold > 0 {threshold -1} else {0};
        self
    }
    /// Set the threshold for timer1. Note that the hardware does add 1 to the value
    /// So the value given her is substracted with 1 
    pub fn threshold1(mut self, threshold: u16) -> Self {
        self.threshold1 = if threshold > 0 {threshold -1} else {0};
        self
    }
    pub fn deadzone(mut self, dzn: u16, dzp: u16) -> Self {
        self.deadzone_n = dzn;
        self.deadzone_p = dzp;
        self
    }
    /// Prescaler to 2, reload value to 24_000. Reload value should fit in i16!
    pub fn khz_1(mut self) -> Self {
        self.clk_div = TimerClkDiv::Div2;
        self.threshold0 = 23_999;
        self
    }
    pub fn khz_24(mut self) -> Self {
        self.clk_div = TimerClkDiv::Div1;
        self.threshold0 = 1_999;
        self
    }
    pub fn pins6(self, ul: Pin, uh: Pin, vl: Pin, vh: Pin, wl: Pin, wh: Pin) -> Self {
        let pins = [ul, uh, vl, vh, wl, wh];
        for pin in pins {
            pin.pin_mode(PinMode::Output);
            pin.af_function(AfMode::McPwm);
        }
        self
    }
    pub fn stop_pin(mut self, stop: Pin) -> Self {
        stop.pin_mode(PinMode::Input);
        stop.pull_mode(PullMode::PullUp);
        stop.af_function(AfMode::McPwm);
        self.stop = Some(stop);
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
            deadzone_n: 50, // for a base clock of 48 Mhz (20 ns) this is about 1 us
            stop: None,
        }
    }
}
