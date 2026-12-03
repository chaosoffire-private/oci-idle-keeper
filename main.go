package main

import (
	"context"
	"flag"
	"log"
	"os/signal"
	"syscall"
	"time"
)

func main() {
	target := flag.Float64("target", 25, "target CPU utilisation in percent of the whole machine")
	interval := flag.Duration("interval", 5*time.Second, "control loop interval")
	gain := flag.Float64("gain", 0.8, "controller gain (duty change per percent of error)")
	deadband := flag.Float64("deadband", 3, "ignore utilisation errors below this many percent")
	flag.Parse()

	if *target < 1 || *target > 100 {
		log.Fatal("target must be between 1 and 100")
	}
	if *interval < time.Second {
		log.Fatal("interval must be at least 1s")
	}

	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	b := newBurner()
	go b.run(ctx)

	prev, err := readCPU()
	if err != nil {
		log.Fatalf("read /proc/stat: %v", err)
	}

	ctrl := newController(*gain, *deadband)
	log.Printf("oci-idle-keeper: target=%.0f%% interval=%s", *target, *interval)

	tick := time.NewTicker(*interval)
	defer tick.Stop()

	for {
		select {
		case <-ctx.Done():
			log.Printf("stopping")
			return
		case <-tick.C:
			cur, err := readCPU()
			if err != nil {
				log.Printf("read /proc/stat: %v", err)
				continue
			}
			used := cur.usedPercent(prev)
			prev = cur

			duty := ctrl.update(*target, used)
			b.setDuty(duty)
			log.Printf("cpu=%.1f%% target=%.0f%% duty=%.1f%%", used, *target, duty)
		}
	}
}
