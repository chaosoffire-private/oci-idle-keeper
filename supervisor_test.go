package main

import "testing"

func TestSupervisorStartsInBurn(t *testing.T) {
	s := newSupervisor(3)
	if s.current != modeBurn {
		t.Fatalf("want burn, got %s", s.current)
	}
}

func TestSupervisorNeedsConsecutiveSamples(t *testing.T) {
	s := newSupervisor(3)

	// Two healthy samples are not enough.
	for i := 0; i < 2; i++ {
		if got := s.observe(true); got != modeBurn {
			t.Fatalf("sample %d: want burn, got %s", i, got)
		}
	}
	// The third flips it.
	if got := s.observe(true); got != modeBOINC {
		t.Fatalf("want boinc, got %s", got)
	}
}

func TestSupervisorResetsStreakOnFlipFlop(t *testing.T) {
	s := newSupervisor(2)

	s.observe(true)  // streak 1
	s.observe(false) // reset
	if got := s.observe(true); got != modeBurn {
		t.Fatalf("single sample after reset must not switch, got %s", got)
	}
	if got := s.observe(true); got != modeBOINC {
		t.Fatalf("two consecutive samples must switch, got %s", got)
	}
}

func TestSupervisorFallsBackToBurn(t *testing.T) {
	s := newSupervisor(1)

	if got := s.observe(true); got != modeBOINC {
		t.Fatalf("want boinc, got %s", got)
	}
	if got := s.observe(false); got != modeBurn {
		t.Fatalf("want burn, got %s", got)
	}
}
