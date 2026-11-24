use crate::timer::TimerClkDiv;


#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
}


impl Config {
}

impl Default for Config {
    fn default() -> Config {
        // default reload value of 1 khz
        Config {
        }
    }
}
