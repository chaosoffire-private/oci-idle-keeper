package main

import (
	"context"
	"log"
	"os/signal"
	"syscall"
	"time"
)

func main() {
	cfg := parseFlags()
	if err := cfg.validate(); err != nil {
		log.Fatalf("config: %v", err)
	}

	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	b := newBurner()
	if !cfg.dryRun {
		go b.run(ctx)
	}

	prev, err := readCPU(cfg.procStat)
	if err != nil {
		log.Fatalf("read %s: %v", cfg.procStat, err)
	}

	ctl := newController(cfg.gain, cfg.deadband)
	sup := newSupervisor(cfg.threshold)
	boinc := newBOINCProbe(cfg.boincUnit, cfg.boincMinCPU)

	log.Printf("oci-idle-keeper: boinc-target=%.0f%% burn-target=%.0f%% interval=%s probe=%s unit=%s",
		cfg.targetBOINC, cfg.targetBurn, cfg.interval, cfg.probe, cfg.boincUnit)

	control := time.NewTicker(cfg.interval)
	defer control.Stop()
	probe := time.NewTicker(cfg.probe)
	defer probe.Stop()

	lastProbe := time.Now()
	for {
		select {
		case <-ctx.Done():
			log.Printf("stopping")
			return

		case <-probe.C:
			elapsed := time.Since(lastProbe)
			lastProbe = time.Now()

			healthy, err := boinc.healthy(elapsed)
			if err != nil {
				log.Printf("probe %s: %v", cfg.boincUnit, err)
			}
			before := sup.current
			if now := sup.observe(healthy); now != before {
				log.Printf("mode switch: %s -> %s (boinc healthy=%v)", before, now, healthy)
			}

		case <-control.C:
			cur, err := readCPU(cfg.procStat)
			if err != nil {
				log.Printf("read %s: %v", cfg.procStat, err)
				continue
			}
			used := cur.usedPercent(prev)
			prev = cur

			target := cfg.targetBurn
			if sup.current == modeBOINC {
				target = cfg.targetBOINC
			}

			duty := ctl.update(target, used)
			if !cfg.dryRun {
				b.setDuty(duty)
			}
			log.Printf("mode=%s cpu=%.1f%% target=%.0f%% duty=%.1f%%", sup.current, used, target, duty)
		}
	}
}
