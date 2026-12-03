use std::fs;
use std::io;

/// A snapshot of the aggregate CPU counters from /proc/stat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuSample {
    pub idle: u64,
    pub total: u64,
}

pub fn read(path: &str) -> io::Result<CpuSample> {
    let content = fs::read_to_string(path)?;
    let line = content.lines().next().ok_or_else(|| bad("empty file"))?;

    let mut fields = line.split_whitespace();
    if fields.next() != Some("cpu") {
        return Err(bad("unexpected format"));
    }

    let mut values = Vec::new();
    for raw in fields {
        values.push(raw.parse::<u64>().map_err(|_| bad("non-numeric counter"))?);
    }
    if values.len() < 4 {
        return Err(bad("too few fields"));
    }

    let total = values.iter().copied().sum();
    let idle = values[3] + values.get(4).copied().unwrap_or(0);
    Ok(CpuSample { idle, total })
}

impl CpuSample {
    /// CPU utilisation between `prev` and `self`, in percent of the whole machine.
    pub fn used_percent(&self, prev: &CpuSample) -> f64 {
        let delta_total = self.total.saturating_sub(prev.total) as f64;
        if delta_total == 0.0 {
            return 0.0;
        }
        let delta_idle = self.idle.saturating_sub(prev.idle) as f64;
        (100.0 * (1.0 - delta_idle / delta_total)).clamp(0.0, 100.0)
    }
}

fn bad(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_with(contents: &str) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("keeper-cpu-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("stat");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(contents.as_bytes()).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn parses_aggregate_line() {
        let path = temp_with("cpu  10 20 30 100 40 0 0 0 0 0\nintr 1\n");
        let s = read(&path).unwrap();
        assert_eq!(
            s,
            CpuSample {
                idle: 140,
                total: 200
            }
        );
    }

    #[test]
    fn rejects_garbage() {
        let path = temp_with("not-cpu 1 2 3\n");
        assert!(read(&path).is_err());
    }

    #[test]
    fn computes_used_percent() {
        let prev = CpuSample {
            idle: 100,
            total: 200,
        };
        let busy = CpuSample {
            idle: 100,
            total: 300,
        };
        let half = CpuSample {
            idle: 150,
            total: 300,
        };
        assert_eq!(busy.used_percent(&prev), 100.0);
        assert_eq!(half.used_percent(&prev), 50.0);
        assert_eq!(prev.used_percent(&prev), 0.0);
    }
}
