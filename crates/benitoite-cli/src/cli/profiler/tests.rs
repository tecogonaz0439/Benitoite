//! プロファイラのオプションの値の正規化と組み合わせのテスト（設計書 06-01「Profiler options」）。
//! 誤りの文と終了状態は、別プロセスの CLI の試験（`tests/cli_process/profiler_options.rs`）が確かめる。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::*;

fn parsed(options: &[(&str, &str)]) -> ProfilerArgs {
    let mut args = ProfilerArgs::default();
    for (name, value) in options {
        args.parse(name, Some(value)).unwrap();
    }
    args
}

fn config(options: &[(&str, &str)]) -> ProfilerConfig {
    let mut all = vec![(OUTPUT, "p.json")];
    all.extend_from_slice(options);
    parsed(&all)
        .finish(ProfiledCommand::Run)
        .unwrap()
        .unwrap()
        .config
}

// 値は単位をそろえて持ち、書いた字面（`250ms` と `250000us`）で違いを残さない。
#[test]
fn values_are_normalized_to_one_unit() {
    for (value, micros) in [
        ("100us", 100),
        ("250ms", 250_000),
        ("250000us", 250_000),
        ("1s", 1_000_000),
        ("1000ms", 1_000_000),
        ("0100us", 100),
    ] {
        assert_eq!(
            config(&[(TIME_INTERVAL, value)]).time_interval_us,
            micros,
            "{value}"
        );
    }
    for (value, bytes) in [
        ("1", 1),
        ("64KiB", 65_536),
        ("512KiB", 524_288),
        ("3MiB", 3_145_728),
        ("1GiB", 1_073_741_824),
        ("1024MiB", 1_073_741_824),
        ("1048576KiB", 1_073_741_824),
    ] {
        assert_eq!(
            config(&[(ALLOC_INTERVAL, value)]).alloc_interval_bytes,
            bytes,
            "{value}"
        );
    }
    let calls = config(&[(SAMPLING, "calls"), (CALLS_INTERVAL, "4294967295")]);
    assert_eq!(calls.sampling, SamplingMode::Calls);
    assert_eq!(calls.calls_interval, u32::MAX);
    assert_eq!(config(&[(MAX_FRAMES, "8")]).max_frames, 8);
    assert_eq!(config(&[(MAX_FRAMES, "4096")]).max_frames, 4_096);
}

// 省いたオプションは既定の値になり、既定の値を明示した場合と同じ設定になる。
#[test]
fn omitted_options_take_the_defaults() {
    let omitted = config(&[]);
    assert_eq!(omitted, ProfilerConfig::default());
    assert_eq!(omitted.sampling, SamplingMode::Time);
    assert_eq!(omitted.time_interval_us, 1_000);
    assert_eq!(omitted.calls_interval, 10_000);
    assert_eq!(omitted.alloc_interval_bytes, 524_288);
    assert_eq!(omitted.max_frames, 256);
    let explicit = config(&[
        (SAMPLING, "time"),
        (TIME_INTERVAL, "1ms"),
        (ALLOC_INTERVAL, "512KiB"),
        (MAX_FRAMES, "256"),
    ]);
    assert_eq!(explicit, omitted);
    let profiler = parsed(&[(OUTPUT, "out/p.json")])
        .finish(ProfiledCommand::Check)
        .unwrap()
        .unwrap();
    assert_eq!(profiler.output, PathBuf::from("out/p.json"));
    assert_eq!(profiler.format, ProfileFormat::Json);
}

// 何も指定しなければ測らない。`--profiler-output` 以外だけを指定したら、既定の値でも誤り。
#[test]
fn every_option_needs_the_output() {
    assert_eq!(
        ProfilerArgs::default().finish(ProfiledCommand::Run),
        Ok(None)
    );
    for (name, value) in [
        (SAMPLING, "time"),
        (FORMAT, "json"),
        (TIME_INTERVAL, "1ms"),
        (CALLS_INTERVAL, "10000"),
        (ALLOC_INTERVAL, "512KiB"),
        (MAX_FRAMES, "256"),
    ] {
        for command in [ProfiledCommand::Run, ProfiledCommand::Check] {
            assert_eq!(
                parsed(&[(name, value)]).finish(command),
                Err(text::PROFILER_REQUIRES_OUTPUT.replace("{name}", name)),
                "{name}"
            );
        }
    }
}

// 指定したオプションの名前は、書いた順でなく表の順に並ぶ。
#[test]
fn given_options_follow_the_table_order() {
    let args = parsed(&[(MAX_FRAMES, "64"), (OUTPUT, "p"), (SAMPLING, "calls")]);
    assert_eq!(
        args.given().collect::<Vec<_>>(),
        [OUTPUT, SAMPLING, MAX_FRAMES]
    );
}

// 範囲の境の外は丸めず、詰めず、誤りにする。
#[test]
fn values_outside_the_ranges_are_not_clamped() {
    for (name, value) in [
        (TIME_INTERVAL, "99us"),
        (TIME_INTERVAL, "1000001us"),
        (CALLS_INTERVAL, "0"),
        (CALLS_INTERVAL, "4294967296"),
        (ALLOC_INTERVAL, "0"),
        (ALLOC_INTERVAL, "1073741825"),
        (ALLOC_INTERVAL, "1048577KiB"),
        (MAX_FRAMES, "7"),
        (MAX_FRAMES, "4097"),
    ] {
        let mut args = ProfilerArgs::default();
        let error = args.parse(name, Some(value)).unwrap_err();
        assert!(
            error.starts_with("invalid value"),
            "{name}={value}: {error}"
        );
        assert_eq!(args, ProfilerArgs::default(), "{name}={value}");
    }
}

// 検査のプロファイルは JSON だけ。組み合わせの誤りは、出力の欠けを先に名指す。
#[test]
fn check_rejects_folded_and_modes_are_checked_after_the_output() {
    assert_eq!(
        parsed(&[(OUTPUT, "c"), (FORMAT, "folded")]).finish(ProfiledCommand::Check),
        Err(text::PROFILER_FOLDED_FOR_CHECK.to_owned())
    );
    assert!(
        parsed(&[(OUTPUT, "c"), (FORMAT, "folded")])
            .finish(ProfiledCommand::Run)
            .is_ok()
    );
    assert_eq!(
        parsed(&[(SAMPLING, "calls"), (TIME_INTERVAL, "1ms")]).finish(ProfiledCommand::Run),
        Err(text::PROFILER_REQUIRES_OUTPUT.replace("{name}", SAMPLING))
    );
    for name in NAMES {
        assert!(is_option(name));
    }
    assert!(!is_option("--profiler"));
    assert!(!is_option("--profile"));
    assert!(!rejected_by_check(OUTPUT));
    assert!(!rejected_by_check(FORMAT));
}
