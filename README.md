# oci-idle-keeper

Keeps an Oracle Cloud Always Free instance above the **idle reclamation
threshold** — with a closed control loop, and preferring _useful_ work over
burning cycles.

Written in Rust with **zero dependencies**, built as a static musl binary and
shipped as a `FROM scratch` container image (~460 KB).

Oracle reclaims Always Free instances that are idle for 7 days:

> CPU utilisation for the 95th percentile is less than 20%,
> network utilisation is less than 20%,
> memory utilisation is less than 20% (A1 shapes only)

All three must be true at once, so **keeping any single metric above ~20% is
enough**. This tool targets CPU.

## Two modes, one process

```
        probe every 15s
BOINC cgroup ──────────────┐
  (host or container)      │  cpu.stat usage delta
                           ▼
                   ┌───────────────┐
   /proc/stat ────▶│  supervisor   │  burn ⇄ boinc
   (whole machine) │  (debounced)  │
                   └───────┬───────┘
                           │ target = 40% (burn)
                           │          25% (boinc)
                           ▼
                   ┌───────────────┐
                   │  controller   │──▶ duty cycle
                   └───────────────┘
```

- **`mode=boinc`** — BOINC is doing real work. Target is only 25%, so the
  keeper burns **nothing** while BOINC covers the threshold.
- **`mode=burn`** — BOINC is gone, suspended, or has no tasks. Target rises to
  40% and the keeper fills the gap.

Switching is debounced (`-switch-after` consecutive probes), so a checkpoint or
a project hiccup does not cause flapping.

### Why not "two services"?

Two systemd units would fight over the same CPU and you would have to write the
arbitration anyway — just in shell. One process with a health signal is smaller
and testable.

### Why watch a cgroup instead of parsing `boinccmd`?

```
/sys/fs/cgroup/.../cpu.stat
usage_usec 123456
```

Two samples and a delta give you exactly how much CPU BOINC used. No output
format to break, no project-specific task names, and it works whether BOINC runs
on the host or inside a Podman container — just point `-boinc-cgroup` at the
container's `cpu.stat`.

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

The shipped unit therefore runs a **12-minute burst every 2 hours** (10% of the
time), which stays inside the burst-credit budget of a 1/8 OCPU instance.

## Usage

```
oci-idle-keeper [OPTIONS]
```

| Flag              | Default                                              | Description                               |
| ----------------- | ---------------------------------------------------- | ----------------------------------------- |
| `-target-boinc`   | `25`                                                 | Target CPU % while BOINC is healthy       |
| `-target-burn`    | `40`                                                 | Target CPU % when falling back to burning |
| `-interval`       | `5`                                                  | Control loop interval (seconds)           |
| `-probe-interval` | `15`                                                 | BOINC health probe interval (seconds)     |
| `-switch-after`   | `3`                                                  | Consecutive probes before switching mode  |
| `-boinc-cgroup`   | `/sys/fs/cgroup/system.slice/boinc.service/cpu.stat` | BOINC cgroup `cpu.stat`                   |
| `-boinc-min-cpu`  | `2`                                                  | cgroup CPU % that counts as healthy       |
| `-proc-stat`      | `/proc/stat`                                         | Path to `/proc/stat`                      |
| `-dry-run`        | `false`                                              | Log decisions without burning             |

```console
$ oci-idle-keeper -dry-run -interval 1 -probe-interval 1
oci-idle-keeper 0.3.0: target-boinc=25% target-burn=40% interval=1s probe=1s ...
mode=burn cpu=0.0% target=40% duty=32.0%
mode=burn cpu=3.7% target=40% duty=61.0%
```

## Build

```bash
cargo test --locked
cargo build --release --target x86_64-unknown-linux-musl   # 461 KB static
```

Container image (multi-arch, `FROM scratch`):

```bash
docker buildx build --platform linux/amd64,linux/arm64 -t ghcr.io/chaosoffire-private/oci-idle-keeper:latest .
```

CI builds and pushes `ghcr.io/chaosoffire-private/oci-idle-keeper:latest` on
every push to `main`, for both `linux/amd64` and `linux/arm64`.

## Deploy

```bash
sudo install -m 644 deploy/oci-idle-keeper.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now oci-idle-keeper.service
```

The unit pulls the image and runs it with `--network=host`, so the container
sees the host's `/proc/stat` and the closed loop measures the whole machine.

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

## License

MIT
