#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Burn,
    Boinc,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Burn => "burn",
            Mode::Boinc => "boinc",
        }
    }
}

/// Debounces the BOINC health signal so a single slow sample (checkpoint, GC,
/// project hiccup) does not flip the mode. It starts in burn, which is safe.
pub struct Supervisor {
    threshold: u32,
    streak: u32,
    current: Mode,
}

impl Supervisor {
    pub fn new(threshold: u32) -> Self {
        Self {
            threshold: threshold.max(1),
            streak: 0,
            current: Mode::Burn,
        }
    }

    pub fn current(&self) -> Mode {
        self.current
    }

    pub fn observe(&mut self, healthy: bool) -> Mode {
        let want = if healthy { Mode::Boinc } else { Mode::Burn };
        if want == self.current {
            self.streak = 0;
            return self.current;
        }

        self.streak += 1;
        if self.streak >= self.threshold {
            self.current = want;
            self.streak = 0;
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_in_burn() {
        assert_eq!(Supervisor::new(3).current(), Mode::Burn);
    }

    #[test]
    fn needs_consecutive_samples() {
        let mut s = Supervisor::new(3);
        assert_eq!(s.observe(true), Mode::Burn);
        assert_eq!(s.observe(true), Mode::Burn);
        assert_eq!(s.observe(true), Mode::Boinc);
    }

    #[test]
    fn resets_on_flip_flop() {
        let mut s = Supervisor::new(2);
        s.observe(true);
        s.observe(false);
        assert_eq!(s.observe(true), Mode::Burn);
        assert_eq!(s.observe(true), Mode::Boinc);
    }

    #[test]
    fn falls_back_immediately_at_threshold_one() {
        let mut s = Supervisor::new(1);
        assert_eq!(s.observe(true), Mode::Boinc);
        assert_eq!(s.observe(false), Mode::Burn);
    }
}
