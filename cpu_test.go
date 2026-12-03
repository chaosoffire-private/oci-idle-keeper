package main

import (
	"os"
	"path/filepath"
	"testing"
)

func writeTemp(t *testing.T, content string) string {
	t.Helper()
	dir := t.TempDir()
	path := filepath.Join(dir, "stat")
	if err := os.WriteFile(path, []byte(content), 0o644); err != nil {
		t.Fatalf("write: %v", err)
	}
	return path
}

func TestReadCPU(t *testing.T) {
	path := writeTemp(t, "cpu  10 20 30 100 40 0 0 0 0 0\nintr 1\n")

	got, err := readCPU(path)
	if err != nil {
		t.Fatalf("readCPU: %v", err)
	}
	want := cpuSample{idle: 140, total: 200} // idle + iowait = 100+40
	if got != want {
		t.Fatalf("want %+v, got %+v", want, got)
	}
}

func TestReadCPURejectsGarbage(t *testing.T) {
	path := writeTemp(t, "not-cpu 1 2 3\n")
	if _, err := readCPU(path); err == nil {
		t.Fatal("want error for malformed input")
	}
}

func TestUsedPercent(t *testing.T) {
	prev := cpuSample{idle: 100, total: 200}

	if got := (cpuSample{idle: 100, total: 300}).usedPercent(prev); got != 100 {
		t.Fatalf("want 100, got %v", got)
	}
	if got := (cpuSample{idle: 150, total: 300}).usedPercent(prev); got != 50 {
		t.Fatalf("want 50, got %v", got)
	}
	if got := prev.usedPercent(prev); got != 0 {
		t.Fatalf("want 0 for zero delta, got %v", got)
	}
}
