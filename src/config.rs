use std::time::Duration;

/// Runtime configuration, parsed from the command line without any external
/// crate so the release binary stays a single static musl executable.
#[derive(Debug, Clone)]
pub struct Config {
    pub target_boinc: f64,
    pub target_burn: f64,
    pub interval: Duration,
    pub probe: Duration,
    pub gain: f64,
    pub deadband: f64,
    pub switch_after: u32,
    pub boinc_cgroup: String,
    pub boinc_min_cpu: f64,
    pub proc_stat: String,
    pub dry_run: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            target_boinc: 25.0,
            target_burn: 40.0,
            interval: Duration::from_secs(5),
            probe: Duration::from_secs(15),
            gain: 0.8,
            deadband: 3.0,
            switch_after: 3,
            boinc_cgroup: "/sys/fs/cgroup/system.slice/boinc.service/cpu.stat".to_owned(),
            boinc_min_cpu: 2.0,
            proc_stat: "/proc/stat".to_owned(),
            dry_run: false,
        }
    }
}

impl Config {
    pub fn parse() -> Result<Self, String> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut cfg = Config::default();
        let mut i = 0usize;

        macro_rules! value {
            () => {{
                i += 1;
                args.get(i)
                    .ok_or_else(|| format!("{} requires a value", args[i - 1]))?
                    .as_str()
            }};
        }

        while i < args.len() {
            match args[i].as_str() {
                "-target-boinc" => cfg.target_boinc = number(value!())?,
                "-target-burn" => cfg.target_burn = number(value!())?,
                "-interval" => cfg.interval = duration(value!())?,
                "-probe-interval" => cfg.probe = duration(value!())?,
                "-gain" => cfg.gain = number(value!())?,
                "-deadband" => cfg.deadband = number(value!())?,
                "-switch-after" => cfg.switch_after = integer(value!())? as u32,
                "-boinc-cgroup" => cfg.boinc_cgroup = value!().to_owned(),
                "-boinc-min-cpu" => cfg.boinc_min_cpu = number(value!())?,
                "-proc-stat" => cfg.proc_stat = value!().to_owned(),
                "-dry-run" => cfg.dry_run = true,
                "-h" | "--help" => {
                    print_help();
                    std::process::exit(0);
                }
                other => return Err(format!("unknown flag: {other}")),
            }
            i += 1;
        }

        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&self) -> Result<(), String> {
        for (name, v) in [
            ("target-boinc", self.target_boinc),
            ("target-burn", self.target_burn),
            ("boinc-min-cpu", self.boinc_min_cpu),
        ] {
            if !(0.0..=100.0).contains(&v) {
                return Err(format!("{name} must be between 0 and 100"));
            }
        }
        if self.interval < Duration::from_secs(1) {
            return Err("interval must be at least 1s".to_owned());
        }
        if self.probe < Duration::from_secs(1) {
            return Err("probe-interval must be at least 1s".to_owned());
        }
        if self.switch_after < 1 {
            return Err("switch-after must be at least 1".to_owned());
        }
        Ok(())
    }
}

fn number(raw: &str) -> Result<f64, String> {
    raw.parse().map_err(|_| format!("not a number: {raw}"))
}

fn integer(raw: &str) -> Result<u64, String> {
    raw.parse().map_err(|_| format!("not an integer: {raw}"))
}

/// Accepts "15", "15s", "500ms" or "2m".
fn duration(raw: &str) -> Result<Duration, String> {
    let (number, millis_per_unit) = if let Some(v) = raw.strip_suffix("ms") {
        (v, 1.0_f64)
    } else if let Some(v) = raw.strip_suffix('s') {
        (v, 1_000.0)
    } else if let Some(v) = raw.strip_suffix('m') {
        (v, 60_000.0)
    } else {
        (raw, 1_000.0)
    };

    let value: f64 = number
        .parse()
        .map_err(|_| format!("not a duration: {raw}"))?;
    if !value.is_finite() || value < 0.0 {
        return Err(format!("invalid duration: {raw}"));
    }
    Ok(Duration::from_micros((value * millis_per_unit * 1_000.0) as u64))
}

fn print_help() {
    println!(
        "oci-idle-keeper {version}

Keeps CPU utilisation above Oracle Cloud's idle-reclamation threshold.
Falls back to burning only when BOINC is not doing real work.

USAGE:
    oci-idle-keeper [OPTIONS]

OPTIONS:
    -target-boinc <pct>       target CPU % while BOINC is healthy (default 25)
    -target-burn <pct>        target CPU % when burning (default 40)
    -interval <secs>          control loop interval (default 5)
    -probe-interval <secs>    BOINC health probe interval (default 15)
    -switch-after <n>         consecutive probes before switching (default 3)
    -boinc-cgroup <path>      BOINC cgroup cpu.stat path
    -boinc-min-cpu <pct>      cgroup CPU % that counts as healthy (default 2)
    -proc-stat <path>         path to /proc/stat (default /proc/stat)
    -dry-run                  log decisions without burning
    -h, --help                print this help",
        version = env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(Config::default().validate().is_ok());
    }

    #[test]
    fn rejects_out_of_range_target() {
        let mut c = Config::default();
        c.target_burn = 101.0;
        assert!(c.validate().is_err());
    }

    #[test]
    fn rejects_short_interval() {
        let mut c = Config::default();
        c.interval = Duration::from_millis(500);
        assert!(c.validate().is_err());
    }

    #[test]
    fn parses_durations() {
        assert_eq!(duration("15").unwrap(), Duration::from_secs(15));
        assert_eq!(duration("5s").unwrap(), Duration::from_secs(5));
        assert_eq!(duration("500ms").unwrap(), Duration::from_millis(500));
        assert_eq!(duration("2m").unwrap(), Duration::from_secs(120));
        assert!(duration("abc").is_err());
    }

    #[test]
    fn parses_numbers() {
        assert_eq!(number("25.5").unwrap(), 25.5);
        assert!(number("abc").is_err());
        assert_eq!(integer("42").unwrap(), 42);
    }
}
