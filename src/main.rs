mod boinc;
mod burner;
mod cgroup;
mod config;
mod controller;
mod cpu;
mod supervisor;

use std::thread;
use std::time::{Duration, Instant};

use config::Config;
use supervisor::Mode;

fn main() {
    let cfg = match Config::parse() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("oci-idle-keeper: {err}");
            std::process::exit(2);
        }
    };

    let mut previous = match cpu::read(&cfg.proc_stat) {
        Ok(sample) => sample,
        Err(err) => {
            eprintln!("oci-idle-keeper: read {}: {err}", cfg.proc_stat);
            std::process::exit(1);
        }
    };

    let mut controller = controller::Controller::new(cfg.gain, cfg.deadband);
    let mut supervisor = supervisor::Supervisor::new(cfg.switch_after);
    let mut probe = boinc::BoincProbe::new(cfg.boinc_cgroup.clone(), cfg.boinc_min_cpu);

    let burner = burner::Burner::new();
    if !cfg.dry_run {
        burner.spawn();
    }

    println!(
        "oci-idle-keeper {}: target-boinc={:.0}% target-burn={:.0}% interval={:?} probe={:?} boinc-cgroup={}",
        env!("CARGO_PKG_VERSION"),
        cfg.target_boinc,
        cfg.target_burn,
        cfg.interval,
        cfg.probe,
        cfg.boinc_cgroup
    );

    let mut next_control = Instant::now();
    let mut next_probe = Instant::now() + cfg.probe;
    let mut last_probe = Instant::now();

    loop {
        let now = Instant::now();

        if now >= next_probe {
            let elapsed = now.duration_since(last_probe);
            last_probe = now;

            match probe.sample(elapsed) {
                Ok(healthy) => {
                    let before = supervisor.current();
                    let after = supervisor.observe(healthy);
                    if before != after {
                        println!(
                            "mode switch: {} -> {} (boinc healthy={healthy})",
                            before.as_str(),
                            after.as_str()
                        );
                    }
                }
                Err(err) => eprintln!("probe {}: {err}", probe.stat_path()),
            }
            next_probe = now + cfg.probe;
        }

        if now >= next_control {
            if let Ok(sample) = cpu::read(&cfg.proc_stat) {
                let used = sample.used_percent(&previous);
                previous = sample;

                let target = match supervisor.current() {
                    Mode::Boinc => cfg.target_boinc,
                    Mode::Burn => cfg.target_burn,
                };
                let duty = controller.update(target, used);
                if !cfg.dry_run {
                    burner.set_duty(duty);
                }

                println!(
                    "mode={} cpu={used:.1}% target={target:.0}% duty={duty:.1}%",
                    supervisor.current().as_str()
                );
            }
            next_control = now + cfg.interval;
        }

        let sleep_for = next_probe
            .min(next_control)
            .saturating_duration_since(Instant::now());
        thread::sleep(sleep_for.max(Duration::from_millis(20)));
    }
}
