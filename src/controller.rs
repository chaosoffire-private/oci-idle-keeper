/// Clamped integral controller: nudges the duty cycle by a fraction of the
/// utilisation error until measured CPU usage reaches the target. A dead band
/// stops it oscillating on sampling noise.
pub struct Controller {
    gain: f64,
    deadband: f64,
    duty: f64,
}

impl Controller {
    pub fn new(gain: f64, deadband: f64) -> Self {
        Self {
            gain,
            deadband,
            duty: 0.0,
        }
    }

    pub fn update(&mut self, target: f64, actual: f64) -> f64 {
        let error = target - actual;
        if error.abs() > self.deadband {
            self.duty += self.gain * error;
        }
        self.duty = self.duty.clamp(0.0, 100.0);
        self.duty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_to_range() {
        let mut c = Controller::new(1.0, 0.0);
        assert_eq!(c.update(100.0, 0.0), 100.0);
        assert_eq!(c.update(0.0, 100.0), 0.0);
    }

    #[test]
    fn respects_deadband() {
        let mut c = Controller::new(1.0, 5.0);
        c.update(10.0, 0.0); // duty = 10
        assert_eq!(c.update(20.0, 18.0), 10.0); // error 2 < 5, unchanged
        assert_eq!(c.update(30.0, 10.0), 30.0); // error 20, +20
    }

    #[test]
    fn converges() {
        let mut c = Controller::new(0.5, 0.0);
        let mut duty = 0.0;
        for _ in 0..100 {
            duty = c.update(30.0, duty);
        }
        assert!((duty - 30.0).abs() < 1.0, "duty = {duty}");
    }
}
