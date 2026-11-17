use rtt_target::rprintln;
use snr8503_hal::motor::Motor;

pub struct PwmDriverImpl {
    motor: Motor
}

impl PwmDriverImpl {
    pub fn new(
        motor: Motor,
    ) -> Self {

        let mut channels1 = pwm.split();
        channels1.ch1.enable();
        channels1.ch2.enable();
        channels1.ch3.enable();

        rprintln!("Max duty: {:?}", channels1.ch1.max_duty_cycle());

        PwmDriverImpl {
            motor
        }
    }
    pub fn get_max_duty(&self) -> u16 {
      return self.motor.max.timer0_reload() as u16
    }

    pub fn enable(&mut self) {
    }
    pub fn disable(&mut self) {
    }

    fn set_pwm(&mut self, phases: [u16; 3]) -> Result<()> {
                for i in 0..3 {
            let phase = phases[i];
            //if phase == 0 {
            //    phase = 1;
            //}
            //if phase > self.max_duty {
            //    phase = self.max_duty
            // }
            match i {
                0 => self.pwm_a.set_duty_cycle(phase),
                1 => self.pwm_b.set_duty_cycle(phase),
                2 => self.pwm_c.set_duty_cycle(phase),
                _ => (),
            }
        }
        Ok(())
    }
}
