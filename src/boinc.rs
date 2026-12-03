use std::io;
use std::time::Duration;

use crate::cgroup;

/// Decides whether BOINC is doing real work by watching how much CPU its
/// cgroup consumed since the previous probe. No output parsing, no
/// project-specific task names — works whether BOINC runs on the host or in a
/// Podman container (point `-boinc-cgroup` at the container's cpu.stat).
pub struct BoincProbe {
    stat_path: String,
    min_cpu: f64,
    prev: u64,
    primed: bool,
}

impl BoincProbe {
    pub fn new(stat_path: String, min_cpu: f64) -> Self {
        Self {
            stat_path,
            min_cpu,
            prev: 0,
            primed: false,
        }
    }

    pub fn stat_path(&self) -> &str {
        &self.stat_path
    }

    pub fn sample(&mut self, elapsed: Duration) -> io::Result<bool> {
        let current = cgroup::read_usage_usec(&self.stat_path)?;

        if !self.primed || current < self.prev {
            self.prev = current;
            self.primed = true;
            return Ok(false);
        }

        let delta = current - self.prev;
        self.prev = current;
        Ok(cgroup::percent_of_core(delta, elapsed) >= self.min_cpu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture(usec: u64) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("keeper-boinc-{}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cpu.stat");
        fs::write(&path, format!("usage_usec {usec}\nuser_usec 0\n")).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn needs_two_samples() {
        let path = fixture(1_000_000);
        let mut probe = BoincProbe::new(path.clone(), 2.0);

        assert!(!probe.sample(Duration::from_secs(10)).unwrap());

        fs::write(&path, "usage_usec 1500000\n").unwrap(); // +500ms over 10s = 5%
        assert!(probe.sample(Duration::from_secs(10)).unwrap());

        fs::write(&path, "usage_usec 1600000\n").unwrap(); // +100ms over 10s = 1%
        assert!(!probe.sample(Duration::from_secs(10)).unwrap());
    }

    #[test]
    fn handles_counter_reset() {
        let path = fixture(5_000_000);
        let mut probe = BoincProbe::new(path.clone(), 2.0);
        probe.sample(Duration::from_secs(10)).unwrap();

        fs::write(&path, "usage_usec 10\n").unwrap();
        assert!(!probe.sample(Duration::from_secs(10)).unwrap());
    }
}
