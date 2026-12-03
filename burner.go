package main

import (
	"context"
	"sync/atomic"
	"time"
)

// burner runs a duty cycle on one CPU core: it spins for a fraction of every
// tick and sleeps for the rest. duty is stored in hundredths of a percent so
// the control loop can adjust it without a mutex.
type burner struct {
	duty atomic.Uint64
	sink uint64
}

func newBurner() *burner { return &burner{} }

func (b *burner) setDuty(percent float64) {
	if percent < 0 {
		percent = 0
	}
	if percent > 100 {
		percent = 100
	}
	b.duty.Store(uint64(percent * 100))
}

func (b *burner) dutyPercent() float64 {
	return float64(b.duty.Load()) / 100
}

func (b *burner) run(ctx context.Context) {
	const tick = 10 * time.Millisecond

	var x uint64
	for ctx.Err() == nil {
		busy := time.Duration(b.duty.Load()) * tick / 10000
		deadline := time.Now().Add(busy)
		for time.Now().Before(deadline) {
			// xorshift-ish LCG: cheap, never optimised away, no allocations.
			x = x*6364136223846793005 + 1442695040888963407
		}
		if busy < tick {
			time.Sleep(tick - busy)
		}
	}
	b.sink = x
}
