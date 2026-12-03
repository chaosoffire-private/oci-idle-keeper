use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(10);

/// Burns a configurable fraction of one core. Duty is stored in hundredths of a
/// percent so the control loop can update it without a lock.
pub struct Burner {
    duty_bps: AtomicU64,
}

impl Burner {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            duty_bps: AtomicU64::new(0),
        })
    }

    pub fn set_duty(&self, percent: f64) {
        let clamped = percent.clamp(0.0, 100.0);
        self.duty_bps
            .store((clamped * 100.0) as u64, Ordering::Relaxed);
    }

    pub fn spawn(self: &Arc<Self>) -> thread::JoinHandle<()> {
        let this = Arc::clone(self);
        thread::Builder::new()
            .name("burner".to_owned())
            .spawn(move || this.run())
            .expect("spawn burner thread")
    }

    fn run(&self) {
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        loop {
            let bps = self.duty_bps.load(Ordering::Relaxed);
            // TICK is 10ms = 10_000us, so busy = bps/10_000 * 10_000us = bps us.
            let busy = Duration::from_micros(bps);
            let start = Instant::now();
            while start.elapsed() < busy {
                x = x
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
            }
            black_box(x);

            let rest = TICK.saturating_sub(busy);
            if !rest.is_zero() {
                thread::sleep(rest);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duty(b: &Burner) -> f64 {
        b.duty_bps.load(Ordering::Relaxed) as f64 / 100.0
    }

    #[test]
    fn clamps_duty() {
        let b = Burner::new();
        b.set_duty(-5.0);
        assert_eq!(duty(&b), 0.0);
        b.set_duty(150.0);
        assert_eq!(duty(&b), 100.0);
        b.set_duty(12.34);
        assert!((duty(&b) - 12.34).abs() < 0.01);
    }
}
