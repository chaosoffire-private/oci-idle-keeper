package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// cpuSample is a snapshot of the aggregate CPU counters in /proc/stat.
type cpuSample struct {
	idle  uint64
	total uint64
}

// readCPU reads the aggregate "cpu" line from /proc/stat.
func readCPU() (cpuSample, error) {
	f, err := os.Open("/proc/stat")
	if err != nil {
		return cpuSample{}, err
	}
	defer f.Close()

	sc := bufio.NewScanner(f)
	if !sc.Scan() {
		return cpuSample{}, fmt.Errorf("/proc/stat: empty")
	}

	fields := strings.Fields(sc.Text())
	if len(fields) < 5 || fields[0] != "cpu" {
		return cpuSample{}, fmt.Errorf("/proc/stat: unexpected format")
	}

	vals := make([]uint64, 0, len(fields)-1)
	var s cpuSample
	for _, raw := range fields[1:] {
		v, err := strconv.ParseUint(raw, 10, 64)
		if err != nil {
			return cpuSample{}, fmt.Errorf("/proc/stat: %w", err)
		}
		vals = append(vals, v)
		s.total += v
	}

	// idle + iowait
	s.idle = vals[3]
	if len(vals) > 4 {
		s.idle += vals[4]
	}
	return s, nil
}

// usedPercent returns CPU utilisation between prev and s, in percent.
func (s cpuSample) usedPercent(prev cpuSample) float64 {
	dt := float64(s.total - prev.total)
	di := float64(s.idle - prev.idle)
	if dt <= 0 {
		return 0
	}
	used := 100 * (1 - di/dt)
	if used < 0 {
		return 0
	}
	if used > 100 {
		return 100
	}
	return used
}
