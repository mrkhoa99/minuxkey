//! Benchmark for `Engine::process_key` (SC-004, constitution principle VI: < 1 ms per key).
//!
//! Run with `cargo bench -p minuxkey-core`. Criterion runs the code many times and reports
//! a statistically robust time per iteration.

// `criterion_group!` expands to a `pub fn benches()` without a doc comment, which the
// workspace `missing_docs` lint would reject. We cannot document macro-generated code.
#![allow(
    missing_docs,
    reason = "criterion_group! generates an undocumented pub fn"
)]

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use minuxkey_core::{Config, Engine};

/// Words exercising letter marks (001), tones + placement (002), cancel + Backspace (003) and
/// restore (004: English words, checked against the spelling rules on every key) and free mark
/// placement (007: marks typed after the letters), each
/// followed by a space so it is committed.
const INPUT: &str = concat!(
    "dduowng nguowif chaan CHAAN book tieengs vieetj dduowcj ngoaif khuyur VIEETJ ",
    "classs adddress vieetj\u{8}\u{8} ",
    "text class fix address express keep before ",
    "xuaw dduongw nguoiwf thuowr tienes ",
);

fn bench_process_key(c: &mut Criterion) {
    let mut group = c.benchmark_group("engine");
    // Report throughput in keys, so the output reads as "N keys per second".
    group.throughput(Throughput::Elements(INPUT.chars().count() as u64));
    // Restore on (the default) and off, to see what the spelling checks cost.
    for (name, restore) in [("process_key", true), ("process_key_no_restore", false)] {
        group.bench_function(name, |b| {
            b.iter(|| {
                let mut engine = Engine::with_config(Config {
                    restore,
                    ..Config::default()
                });
                for key in INPUT.chars() {
                    // `black_box` stops the optimizer from deleting work whose result is unused.
                    black_box(engine.process_key(black_box(key)));
                }
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_process_key);
criterion_main!(benches);
