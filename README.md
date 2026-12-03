# oci-idle-keeper

Keeps an Oracle Cloud Always Free compute instance above the **idle reclamation
threshold** — with a closed control loop, and with a preference for _useful_
work over burning cycles.

Oracle reclaims Always Free instances that are idle for 7 days:

> CPU utilisation for the 95th percentile is less than 20%,
> network utilisation is less than 20%,
> memory utilisation is less than 20% (A1 shapes only)

All three must be true at once, so **keeping any single metric above ~20% is
enough**. This tool targets CPU.

## Two modes, one process

```
        ┌──────────────┐   probe every 15s
        │ BOINC client │──────────────┐
        └──────────────┘              │  cgroup CPU > 2%
                                      ▼
                            ┌───────────────────┐
      /proc/stat ──────────▶│   supervisor      │
      (whole machine)       │ burn ⇄ boinc      │
                            └─────────┬─────────┘
                                      │ target = 40% (burn)
                                      │          25% (boinc)
                                      ▼
                            ┌───────────────────┐
                            │ integral controller│──▶ duty cycle
                            └───────────────────┘
```

- **`mode=boinc`** — BOINC is doing real work. Target is only 25%, so the
  keeper burns **nothing** while BOINC covers the threshold.
- **`mode=burn`** — BOINC is gone, suspended, or has no tasks. Target rises to
  40% and the keeper fills the gap.

Switching is debounced (`-switch-after` consecutive probes), so a checkpoint or
a project hiccup does not cause flapping.

### Why not "two services"?

Because two systemd units would fight over the same CPU and you would have to
write the arbitration logic anyway — just in shell. One process with a health
signal is smaller and testable.

### Why not start/stop BOINC for me?

The keeper only _observes_ BOINC's cgroup. It never manages the daemon, so
`systemctl stop boinc-client` stays a valid, safe operation. If BOINC dies, the
keeper notices within a few probes and falls back to burning.

## Why a closed loop

`stress-ng --cpu 1 --cpu-load 30` burns a fixed amount no matter what else is
running, and on a burstable shape (`VM.Standard.E2.1.Micro` is 1/8 OCPU) it
drains burst credits and gets throttled below target.

`oci-idle-keeper` measures the **whole machine** and only burns the deficit:

```
cpu = 4%   → duty grows  → burns ~26% more
cpu = 30%  → duty drops  → burns nothing
```

## The 95th percentile trick

`95th percentile < 20%` means _95% of samples are below 20%_. To defeat it you
do **not** need sustained load — you need **more than 5% of samples above 20%**
(a bit over 8 hours per week).

The shipped units therefore run a **12-minute burst every 2 hours** (10% of the
time), which stays inside the burst-credit budget of a 1/8 OCPU instance.

## Usage

```
oci-idle-keeper [-flags]
```

| Flag              | Default                | Description                               |
| ----------------- | ---------------------- | ----------------------------------------- |
| `-target-boinc`   | `25`                   | Target CPU % while BOINC is healthy       |
| `-target-burn`    | `40`                   | Target CPU % when falling back to burning |
| `-interval`       | `5s`                   | Control loop interval                     |
| `-probe-interval` | `15s`                  | BOINC health probe interval               |
| `-switch-after`   | `3`                    | Consecutive probes before switching mode  |
| `-boinc-unit`     | `boinc-client.service` | systemd unit to watch                     |
| `-boinc-min-cpu`  | `2`                    | cgroup CPU % that counts as healthy       |
| `-gain`           | `0.8`                  | Controller gain                           |
| `-deadband`       | `3`                    | Ignore errors below this many percent     |
| `-dry-run`        | `false`                | Log decisions without burning             |

Example log:

```
mode=boinc cpu=24.1% target=25% duty=0.0%
mode=burn  cpu=6.2%  target=40% duty=67.5%
mode switch: burn -> boinc (boinc healthy=true)
```

## Install

```bash
make build
sudo install -m 755 oci-idle-keeper /usr/local/bin/

sudo install -m 644 deploy/oci-idle-keeper.service /etc/systemd/system/
sudo install -m 644 deploy/oci-idle-keeper.timer   /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now oci-idle-keeper.timer
```

Check it:

```bash
systemctl status oci-idle-keeper.timer
journalctl -u oci-idle-keeper -n 20
```

## Adding BOINC (optional)

```bash
sudo apt install boinc-client
sudo systemctl enable --now boinc-client

# join a project (example: PrimeGrid)
boinccmd --project_attach https://www.primegrid.com/ <account-key>
```

Cap BOINC at 25% so it never starves the box:

```xml
<!-- /etc/boinc-client/global_prefs_override.xml -->
<global_prefs>
  <cpu_usage_limit>0.25</cpu_usage_limit>
  <vm_max_used_frac>0.5</vm_max_used_frac>
</global_prefs>
```

On a 1 GB instance prefer light projects (PrimeGrid, Milkyway@home). Rosetta and
Einstein can exceed 600 MB per task; add swap first.

## "Can I do something useful instead of burning cycles?"

Short answer: **yes, but not mining.**

### Mining is explicitly prohibited

Oracle Cloud Services Agreement, Acceptable Use Policy, §1.3:

> (d) use the Services to perform cyber currency or crypto currency mining

Accounts doing it get terminated, and a free tenancy is one account per person
with no appeal path.

### What actually works

| Option                                                               | Verdict                                                                           |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| **BOINC / Folding@home / Rosetta@home**                              | Best option. Real science, and the closed loop backs off so the two share the CPU |
| **Self-hosted services** (proxy, CI runner, monitoring, game server) | Real usage, no extra tooling                                                      |
| **Computing π digits / SHA-256 chains**                              | Allowed, but identical to burning — same electricity, no output anyone uses       |
| **Crypto mining**                                                    | Prohibited, account termination                                                   |

## Build

```bash
make test          # unit tests
make build         # current arch
make cross         # linux/amd64 + linux/arm64
```

No dependencies outside the Go standard library.

## License

MIT
