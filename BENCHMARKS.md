# Phase 1 Baselines (Windows Host)

| Mode | Avg / p50 | p99 | p999 | Max | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpinned | 104.55 ns (avg) | — | — | 45,600 ns | 200,000 samples |
| Pinned (core 0) | 100 ns (p50) | 200 ns | 400 ns | 1,002,300 ns | ~1.0 ms single-spike outlier |
