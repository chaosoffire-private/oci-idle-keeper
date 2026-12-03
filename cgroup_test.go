package main

import (
	"testing"
	"time"
)

func TestReadUsageUsec(t *testing.T) {
	path := writeTemp(t, "usage_usec 123456\nuser_usec 1\n")

	got, err := readUsageUsec(path)
	if err != nil {
		t.Fatalf("readUsageUsec: %v", err)
	}
	if got != 123456 {
		t.Fatalf("want 123456, got %d", got)
	}
}

func TestReadUsageUsecMissing(t *testing.T) {
	path := writeTemp(t, "user_usec 1\n")
	if _, err := readUsageUsec(path); err == nil {
		t.Fatal("want error when usage_usec is absent")
	}
}

func TestPercentOfCore(t *testing.T) {
	// 500ms of CPU time over 10s is 5% of one core.
	if got := percentOfCore(500_000, 10*time.Second); got != 5 {
		t.Fatalf("want 5, got %v", got)
	}
	if got := percentOfCore(1, 0); got != 0 {
		t.Fatalf("want 0 for zero elapsed, got %v", got)
	}
}
