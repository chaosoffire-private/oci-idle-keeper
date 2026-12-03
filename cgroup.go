package main

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
)

const cgroupRoot = "/sys/fs/cgroup/system.slice"

// unitCPUStatPath returns the cgroup v2 cpu.stat path for a systemd service.
func unitCPUStatPath(unit string) string {
	if !strings.HasSuffix(unit, ".service") {
		unit += ".service"
	}
	return filepath.Join(cgroupRoot, unit, "cpu.stat")
}

// readUsageUsec returns the cumulative CPU time (microseconds) of a cgroup.
func readUsageUsec(path string) (uint64, error) {
	f, err := os.Open(path)
	if err != nil {
		return 0, err
	}
	defer f.Close()

	sc := bufio.NewScanner(f)
	for sc.Scan() {
		fields := strings.Fields(sc.Text())
		if len(fields) == 2 && fields[0] == "usage_usec" {
			v, err := strconv.ParseUint(fields[1], 10, 64)
			if err != nil {
				return 0, fmt.Errorf("%s: %w", path, err)
			}
			return v, nil
		}
	}
	if err := sc.Err(); err != nil {
		return 0, err
	}
	return 0, fmt.Errorf("%s: usage_usec not found", path)
}

// percentOfCore converts a microsecond delta over elapsed time into percent of
// one CPU core.
func percentOfCore(deltaUsec uint64, elapsed time.Duration) float64 {
	if elapsed <= 0 {
		return 0
	}
	return float64(deltaUsec) / (elapsed.Seconds() * 1e6) * 100
}
