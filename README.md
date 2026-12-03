# oci-idle-keeper

Keeps an Oracle Cloud Always Free compute instance above the **idle reclamation
threshold** — without pinning a core at 100% and without wasting cycles when
real work shows up.

Oracle reclaims Always Free instances that are idle for 7 days:

> CPU utilisation for the 95th percentile is less than 20%,
> network utilisation is less than 20%,
> memory utilisation is less than 20% (A1 shapes only)

All three must be true at once, so **keeping any single metric above ~20% is
enough**. This tool targets CPU.

## Why a closed loop

The naive approach — `stress-ng --cpu 1 --cpu-load 30` — has two problems:

1. It burns a fixed amount regardless of what else is running.
2. On a burstable shape (`VM.Standard.E2.1.Micro` is 1/8 OCPU) it drains burst
   credits and gets throttled, so the reported utilisation drifts below target.

`oci-idle-keeper` reads `/proc/stat`, measures the **whole machine**, and only
burns the deficit. If a build, a proxy or a BOINC task is already using CPU, the
keeper backs off automatically. If the box goes quiet, it fills the gap.

```
cpu = 4%   → duty grows  → burns ~26% more
cpu = 30%  → duty drops  → burns nothing
```

## The 95th percentile trick

`95th percentile < 20%` means _95% of samples are below 20%_. To defeat it you
do **not** need sustained load — you need **more than 5% of samples above 20%**
(a bit over 8 hours per week).

So the recommended deployment is a burst: **12 minutes every 2 hours** at a high
duty. That is 10% of the time, well clear of the 5% threshold, and it stays
inside the burst-credit budget of a 1/8 OCPU instance.

## Usage

```
oci-idle-keeper -target 25
```

| Flag        | Default | Description                                          |
| ----------- | ------- | ---------------------------------------------------- |
| `-target`   | `25`    | Target CPU utilisation, percent of the whole machine |
| `-interval` | `5s`    | Control loop interval                                |
| `-gain`     | `0.8`   | Controller gain                                      |
| `-deadband` | `3`     | Ignore errors below this many percent                |

Logs one line per interval:

```
cpu=18.4% target=25% duty=8.3%
```

## Install

```bash
make build
sudo install -m 755 oci-idle-keeper /usr/local/bin/

# burst mode (recommended)
sudo install -m 644 deploy/oci-idle-keeper.service /etc/systemd/system/
sudo install -m 644 deploy/oci-idle-keeper.timer   /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now oci-idle-keeper.timer

# or run continuously
sudo systemctl enable --now oci-idle-keeper.service
```

Check it:

```bash
systemctl status oci-idle-keeper.timer
journalctl -u oci-idle-keeper -n 20
```

## "Can I do something useful instead of burning cycles?"

Short answer: **yes, but not mining.**

### Mining is explicitly prohibited

Oracle Cloud Services Agreement, Acceptable Use Policy, §1.3:

> (d) use the Services to perform cyber currency or crypto currency mining

Accounts doing it get terminated, and a free tenancy is one account per person
with no appeal path.

### What actually works

| Option                                                               | Verdict                                                                                                            |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| **BOINC / Folding@home / Rosetta@home**                              | Best option. Real science, and this tool's closed loop automatically reduces its own burn so the two share the CPU |
| **Self-hosted services** (proxy, CI runner, monitoring, game server) | Real usage, no extra tooling needed                                                                                |
| **Computing π digits / SHA-256 chains**                              | Allowed, but identical to burning — same electricity, no output anyone uses                                        |
| **Crypto mining**                                                    | Prohibited, account termination                                                                                    |

The point of the closed loop is exactly this: pair it with something real, and
it becomes a _floor_ rather than a _waste_.

## Build

```bash
make test          # unit tests
make build         # linux/amd64 (current arch)
make cross         # amd64 + arm64
```

No dependencies outside the Go standard library.

## License

MIT
