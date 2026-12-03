package main

import (
	"flag"
	"fmt"
	"time"
)

type config struct {
	targetBOINC float64
	targetBurn  float64
	interval    time.Duration
	probe       time.Duration
	gain        float64
	deadband    float64
	threshold   int
	boincUnit   string
	boincMinCPU float64
	procStat    string
	dryRun      bool
}

func parseFlags() config {
	var c config
	flag.Float64Var(&c.targetBOINC, "target-boinc", 25, "target CPU percent while BOINC is healthy")
	flag.Float64Var(&c.targetBurn, "target-burn", 40, "target CPU percent when falling back to burning")
	flag.DurationVar(&c.interval, "interval", 5*time.Second, "control loop interval")
	flag.DurationVar(&c.probe, "probe-interval", 15*time.Second, "BOINC health probe interval")
	flag.Float64Var(&c.gain, "gain", 0.8, "controller gain (duty change per percent of error)")
	flag.Float64Var(&c.deadband, "deadband", 3, "ignore utilisation errors below this many percent")
	flag.IntVar(&c.threshold, "switch-after", 3, "consecutive probes before switching mode")
	flag.StringVar(&c.boincUnit, "boinc-unit", "boinc-client.service", "systemd unit of the BOINC client")
	flag.Float64Var(&c.boincMinCPU, "boinc-min-cpu", 2, "BOINC cgroup CPU percent that counts as healthy")
	flag.StringVar(&c.procStat, "proc-stat", "/proc/stat", "path to /proc/stat")
	flag.BoolVar(&c.dryRun, "dry-run", false, "log decisions without burning CPU")
	flag.Parse()
	return c
}

func (c config) validate() error {
	for name, v := range map[string]float64{
		"target-boinc":  c.targetBOINC,
		"target-burn":   c.targetBurn,
		"boinc-min-cpu": c.boincMinCPU,
	} {
		if v < 0 || v > 100 {
			return fmt.Errorf("%s must be between 0 and 100", name)
		}
	}
	if c.interval < time.Second {
		return fmt.Errorf("interval must be at least 1s")
	}
	if c.probe < time.Second {
		return fmt.Errorf("probe-interval must be at least 1s")
	}
	if c.threshold < 1 {
		return fmt.Errorf("switch-after must be at least 1")
	}
	return nil
}
