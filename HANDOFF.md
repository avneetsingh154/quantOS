# quant-os Handoff

- **Environment:** NixOS on WSL2 (`nixos-wsl`), flake target `trader-desktop`, headless (Windows host handles browser/UI).
- **Service:** `quant-os-risk-replay.service` (oneshot, passing).
- **Storage rule:** Keep source in `/mnt/c/Users/SS/Desktop/quant-os`, but keep builds in `CARGO_TARGET_DIR=/tmp/quant-os-target` and benchmark CSVs in `/tmp/jitter-runs` to avoid DrvFs overhead.
- **Core-0 baseline (`jitter-bench --core 0`):** `p50=59ns`, `p99=64ns`, `p999=1220ns`, `max=49736ns` (WSL2 host preemption spikes ~50µs are expected).
- **Git state:** Snapshot committed on `master`; legacy `target/` and older `jitter_*.csv` files still sit on `/mnt/c`.
- **Missing / deferred:** `tradinggoose-studio` was not found in Git, disk, or `/nix/store` and needs a fresh Linux-native scaffold (e.g., `/home/nixos/tradinggoose-studio`, Bun, `127.0.0.1:8088`). Optional `systemd.timers` regression timer is not wired yet.
