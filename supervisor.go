package main

type mode string

const (
	modeBurn  mode = "burn"
	modeBOINC mode = "boinc"
)

// supervisor debounces the BOINC health signal so a single slow sample (GC,
// checkpoint, project hiccup) does not flip the mode. It starts in burn mode,
// which is always safe.
type supervisor struct {
	threshold int
	streak    int
	current   mode
}

func newSupervisor(threshold int) *supervisor {
	if threshold < 1 {
		threshold = 1
	}
	return &supervisor{threshold: threshold, current: modeBurn}
}

// observe feeds one health sample and returns the mode to use.
func (s *supervisor) observe(healthy bool) mode {
	want := modeBurn
	if healthy {
		want = modeBOINC
	}
	if want == s.current {
		s.streak = 0
		return s.current
	}

	s.streak++
	if s.streak >= s.threshold {
		s.current = want
		s.streak = 0
	}
	return s.current
}
