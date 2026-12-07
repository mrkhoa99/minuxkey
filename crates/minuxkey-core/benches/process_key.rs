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
use minuxkey_core::{Config, Engine, InputMethod, MarkPlacement, SplitToneTarget};

/// Telex words exercising letter marks (001), tones + placement (002), cancel + Backspace (003) and
/// restore (004: English words, checked against the spelling rules on every key) and free mark
/// placement (007: marks typed after the letters), each
/// followed by a space so it is committed.
const INPUT: &str = concat!(
    "dduowng nguowif chaan CHAAN book tieengs vieetj dduowcj ngoaif khuyur VIEETJ ",
    "classs adddress vieetj\u{8}\u{8} ",
    "text class fix address express keep before ",
    "xuaw dduongw nguoiwf thuowr tienes ",
);

/// The same kinds of words in VNI (feature 008): marks after their letter, marks at the end,
/// numbers and codes.
const INPUT_VNI: &str = concat!(
    "d9u7o7ng ngu7o7i2 cha6n CHA6N tie6ng1 vie65t d9u7o7c5 ngoai2 VIE65T ",
    "tieng61 vie65t nguoi72 d9uong7 thuo73 xua7 cua73 ",
    "2024 mp3 covid19 h2o2 a11 vie65t\u{8}\u{8} ",
);

/// Feature 016: words whose vowels split, so a plain-letter word is replayed once (research R5),
/// with strict placement and restore off: the most work per key the options can cause.
const INPUT_SPLIT: &str = concat!(
    "minus hotels bansi minusf ddinus banana express keep before ",
    "dduowng nguowif tieengs vieetj text class fix ",
);

fn bench_process_key(c: &mut Criterion) {
    let mut group = c.benchmark_group("engine");
    // Throughput is set per input below, in keys, so the output reads as "N keys per second".
    // Restore on (the default) and off, to see what the spelling checks cost.
    let options = Config {
        restore: false,
        placement: MarkPlacement::Strict,
        split_tone: SplitToneTarget::PlainLetter,
        ..Config::DEFAULT
    };
    let cases = [
        ("process_key", Config::DEFAULT, INPUT),
        (
            "process_key_no_restore",
            Config {
                restore: false,
                ..Config::DEFAULT
            },
            INPUT,
        ),
        (
            "process_key_vni",
            Config {
                method: InputMethod::Vni,
                ..Config::DEFAULT
            },
            INPUT_VNI,
        ),
        ("process_key_016_options", options, INPUT_SPLIT),
    ];
    for (name, config, input) in cases {
        group.throughput(Throughput::Elements(input.chars().count() as u64));
        group.bench_function(name, |b| {
            b.iter(|| {
                let mut engine = Engine::with_config(config);
                for key in input.chars() {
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
