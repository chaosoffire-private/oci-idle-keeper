use std::fs;
use std::io;
use std::time::Duration;

/// Reads the cumulative CPU time (microseconds) of a cgroup from cpu.stat.
pub fn read_usage_usec(path: &str) -> io::Result<u64> {
    let content = fs::read_to_string(path)?;
    for line in content.lines() {
        let mut fields = line.split_whitespace();
        if fields.next() == Some("usage_usec") {
            if let Some(raw) = fields.next() {
                return raw
                    .parse()
                    .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad usage_usec"));
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "usage_usec not found",
    ))
}

/// Converts a microsecond delta over `elapsed` into percent of one core.
pub fn percent_of_core(delta_usec: u64, elapsed: Duration) -> f64 {
    let secs = elapsed.as_secs_f64();
    if secs <= 0.0 {
        return 0.0;
    }
    (delta_usec as f64) / (secs * 1e6) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_with(contents: &str) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("keeper-cgroup-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cpu.stat");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(contents.as_bytes()).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn parses_usage() {
        let path = temp_with("usage_usec 123456\nuser_usec 1\n");
        assert_eq!(read_usage_usec(&path).unwrap(), 123456);
    }

    #[test]
    fn errors_without_usage() {
        let path = temp_with("user_usec 1\n");
        assert!(read_usage_usec(&path).is_err());
    }

    #[test]
    fn converts_to_percent() {
        assert_eq!(percent_of_core(500_000, Duration::from_secs(10)), 5.0);
        assert_eq!(percent_of_core(1, Duration::ZERO), 0.0);
    }
}
