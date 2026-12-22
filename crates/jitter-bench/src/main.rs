use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Instant;

fn parse_core_arg() -> Option<usize> {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--core" {
            return args.next()?.parse().ok();
        }
    }
    None
}

fn main() {
    let target_core = parse_core_arg();
    if let Some(core_id) = target_core {
        let cores = core_affinity::get_core_ids().expect("failed to query CPU cores");
        let chosen = cores
            .into_iter()
            .find(|c| c.id == core_id)
            .expect("requested core ID not available");
        assert!(
            core_affinity::set_for_current(chosen),
            "failed to pin thread to core {core_id}"
        );
    }

    let samples = 200_000usize;
    let mut deltas_ns = Vec::with_capacity(samples);

    for _ in 0..10_000 {
        std::hint::spin_loop();
    }

    let mut prev = Instant::now();
    for _ in 0..samples {
        std::hint::spin_loop();
        let now = Instant::now();
        deltas_ns.push(now.duration_since(prev).as_nanos() as u64);
        prev = now;
    }

    let mode = target_core
        .map(|c| format!("pinned_core_{c}"))
        .unwrap_or_else(|| "unpinned".to_string());
    let csv_path = format!("jitter_{mode}.csv");
    let mut writer = BufWriter::new(File::create(&csv_path).expect("failed to create CSV"));
    writeln!(writer, "sample,delta_ns").unwrap();
    for (idx, d) in deltas_ns.iter().enumerate() {
        writeln!(writer, "{idx},{d}").unwrap();
    }
    writer.flush().unwrap();

    deltas_ns.sort_unstable();
    let p50 = deltas_ns[samples / 2];
    let p99 = deltas_ns[(samples * 99) / 100];
    let p999 = deltas_ns[(samples * 999) / 1000];
    let max = deltas_ns[samples - 1];

    println!("mode={mode} p50={p50}ns p99={p99}ns p999={p999}ns max={max}ns csv={csv_path}");
}
