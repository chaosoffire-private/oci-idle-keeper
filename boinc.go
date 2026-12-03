package main

import "time"

// boincProbe decides whether the BOINC client is doing real work by watching
// how much CPU its systemd cgroup consumed since the previous probe. No output
// parsing, no project-specific task names — just the cgroup counter.
type boincProbe struct {
	statPath string
	minCPU   float64

	prev   uint64
	primed bool
}

func newBOINCProbe(unit string, minCPU float64) *boincProbe {
	return &boincProbe{statPath: unitCPUStatPath(unit), minCPU: minCPU}
}

// healthy reports whether BOINC used at least minCPU percent of a core since
// the last call. The first call only primes the baseline.
func (b *boincProbe) healthy(elapsed time.Duration) (bool, error) {
	cur, err := readUsageUsec(b.statPath)
	if err != nil {
		b.primed = false
		return false, err
	}

	if !b.primed || cur < b.prev {
		b.prev = cur
		b.primed = true
		return false, nil
	}

	delta := cur - b.prev
	b.prev = cur
	return percentOfCore(delta, elapsed) >= b.minCPU, nil
}
