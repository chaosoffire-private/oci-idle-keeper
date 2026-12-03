package main

import (
	"math"
	"testing"
)

func TestControllerClampsToRange(t *testing.T) {
	c := newController(1, 0)
	if got := c.update(100, 0); got != 100 {
		t.Fatalf("upper clamp: want 100, got %v", got)
	}
	if got := c.update(0, 100); got != 0 {
		t.Fatalf("lower clamp: want 0, got %v", got)
	}
}

func TestControllerDeadband(t *testing.T) {
	c := newController(1, 5)
	c.duty = 10

	if got := c.update(20, 18); got != 10 {
		t.Fatalf("error inside deadband must not change duty, got %v", got)
	}
	if got := c.update(30, 10); got != 30 {
		t.Fatalf("error outside deadband must move duty, got %v", got)
	}
}

func TestControllerConverges(t *testing.T) {
	c := newController(0.5, 0)

	duty := 0.0
	for i := 0; i < 100; i++ {
		duty = c.update(30, duty) // pretend measured == requested
	}
	if math.Abs(duty-30) > 1 {
		t.Fatalf("want duty near 30, got %v", duty)
	}
}
