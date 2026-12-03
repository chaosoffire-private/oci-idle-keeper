package main

import "math"

// controller is a clamped integral controller: it nudges the duty cycle by a
// fraction of the utilisation error until measured CPU usage reaches target.
// A dead band stops it oscillating on sampling noise.
type controller struct {
	gain     float64
	deadband float64
	duty     float64
}

func newController(gain, deadband float64) *controller {
	return &controller{gain: gain, deadband: deadband}
}

func (c *controller) update(target, actual float64) float64 {
	err := target - actual
	if math.Abs(err) > c.deadband {
		c.duty += c.gain * err
	}
	c.duty = math.Max(0, math.Min(100, c.duty))
	return c.duty
}
