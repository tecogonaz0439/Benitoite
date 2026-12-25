//! プロファイラのオプションの解析と組み合わせの確かめ、プロファイルのファイルを開く段
//! （設計書 06-01「Profiler options」、02-11「Single CLI execution」）。
//!
//! 値の形・範囲は一つずつのオプションを読むときに確かめ、組み合わせはオプションを全て読んだ後に
//! 確かめる。ファイルは使い方の確かめが全て通った後に開く（使い方の誤りで既存のファイルを空にしない）。

use std::fs::File;
use std::path::{Path, PathBuf};

use benitoite_core::diag::render::escape_terminal_controls;
use benitoite_vm::vm::profile::{ProfilerConfig, SamplingMode};

use super::text;

/// `--profiler-output` の名前
pub const OUTPUT: &str = "--profiler-output";
/// `--profiler-sampling` の名前
pub const SAMPLING: &str = "--profiler-sampling";
/// `--profiler-format` の名前
pub const FORMAT: &str = "--profiler-format";
/// `--profiler-time-interval` の名前
pub const TIME_INTERVAL: &str = "--profiler-time-interval";
/// `--profiler-calls-interval` の名前
pub const CALLS_INTERVAL: &str = "--profiler-calls-interval";
/// `--profiler-alloc-interval` の名前
pub const ALLOC_INTERVAL: &str = "--profiler-alloc-interval";
/// `--profiler-max-frames` の名前
pub const MAX_FRAMES: &str = "--profiler-max-frames";

/// 七つのオプションの名前。誤りの文で先に名指す順でもある（設計書 06-01「Options」の表の順）。
pub const NAMES: [&str; 7] = [
    OUTPUT,
    SAMPLING,
    FORMAT,
    TIME_INTERVAL,
    CALLS_INTERVAL,
    ALLOC_INTERVAL,
    MAX_FRAMES,
];

/// プロファイラのオプションの名前か。
pub fn is_option(name: &str) -> bool {
    NAMES.contains(&name)
}

/// `check` が受け付けないプロファイラのオプションか。`--profiler-format=folded` は値で決まるので
/// 組み合わせの確かめで断る（設計書 06-01「Profiler options」）。
pub fn rejected_by_check(name: &str) -> bool {
    matches!(
        name,
        SAMPLING | TIME_INTERVAL | CALLS_INTERVAL | ALLOC_INTERVAL | MAX_FRAMES
    )
}

/// 書くプロファイルの形（`--profiler-format`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfileFormat {
    Json,
    Folded,
}

/// プロファイルを書くコマンドの種類。`run` と実行する `test` は実行のプロファイル、`check` は検査のプロファイルを書く。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfiledCommand {
    Run,
    Check,
}

/// 組み合わせまで確かめたプロファイラの指定。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Profiler {
    /// 書いたままのパス（相対なら作業ディレクトリから解く）
    pub output: PathBuf,
    pub format: ProfileFormat,
    /// 実行の設定。`check` では既定の値のまま使わない
    pub config: ProfilerConfig,
}

/// 読んだプロファイラのオプション。省いたオプションは `None` のまま持ち、既定の値の明示と区別する。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ProfilerArgs {
    output: Option<PathBuf>,
    sampling: Option<SamplingMode>,
    format: Option<ProfileFormat>,
    time_interval_us: Option<u32>,
    calls_interval: Option<u32>,
    alloc_interval_bytes: Option<u64>,
    max_frames: Option<u32>,
}

impl ProfilerArgs {
    /// 一つのオプションの値を読む。重複は呼ぶ側が先に確かめる。
    /// 誤りは `cli::text::USAGE_ERROR` の `{detail}` に埋める 1 行を返す。
    pub fn parse(&mut self, name: &str, setting: Option<&str>) -> Result<(), String> {
        let missing = |range: Option<&str>| with_range(text::MISSING_OPTION_VALUE, name, "", range);
        let value = match setting {
            Some(value) if !value.is_empty() => value,
            _ => return Err(missing(range_of(name))),
        };
        let bad = || with_range(text::BAD_VALUE, name, value, range_of(name));
        match name {
            OUTPUT => self.output = Some(PathBuf::from(value)),
            SAMPLING => {
                self.sampling = Some(match value {
                    "time" => SamplingMode::Time,
                    "calls" => SamplingMode::Calls,
                    _ => return Err(bad()),
                });
            }
            FORMAT => {
                self.format = Some(match value {
                    "json" => ProfileFormat::Json,
                    "folded" => ProfileFormat::Folded,
                    _ => return Err(bad()),
                });
            }
            TIME_INTERVAL => self.time_interval_us = Some(parse_time(value)?),
            CALLS_INTERVAL => {
                let count = positive(value).ok_or_else(bad)?;
                self.calls_interval = Some(u32::try_from(count).map_err(|_| bad())?);
            }
            ALLOC_INTERVAL => {
                let bytes = parse_bytes(value).ok_or_else(bad)?;
                self.alloc_interval_bytes = Some(bytes);
            }
            MAX_FRAMES => {
                let frames = positive(value)
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|n| (MIN_FRAMES..=MAX_FRAMES_LIMIT).contains(n))
                    .ok_or_else(bad)?;
                self.max_frames = Some(frames);
            }
            _ => return Err(text::UNKNOWN_OPTION.replace("{name}", name)),
        }
        Ok(())
    }

    /// 指定したオプションの名前を、`NAMES` の順に返す。
    pub fn given(&self) -> impl Iterator<Item = &'static str> + '_ {
        NAMES.into_iter().filter(|name| match *name {
            OUTPUT => self.output.is_some(),
            SAMPLING => self.sampling.is_some(),
            FORMAT => self.format.is_some(),
            TIME_INTERVAL => self.time_interval_us.is_some(),
            CALLS_INTERVAL => self.calls_interval.is_some(),
            ALLOC_INTERVAL => self.alloc_interval_bytes.is_some(),
            MAX_FRAMES => self.max_frames.is_some(),
            _ => false,
        })
    }

    /// オプションを全て読んだ後の組み合わせの確かめ（設計書 06-01「Profiler options」）。
    /// `--profiler-output` が無く、ほかのオプションも無ければ `None`（測らない）を返す。
    pub fn finish(&self, command: ProfiledCommand) -> Result<Option<Profiler>, String> {
        let Some(output) = self.output.clone() else {
            // 既定の値を明示しても、効かない旗として断る。
            return match self.given().next() {
                Some(name) => Err(text::PROFILER_REQUIRES_OUTPUT.replace("{name}", name)),
                None => Ok(None),
            };
        };
        let format = self.format.unwrap_or(ProfileFormat::Json);
        if command == ProfiledCommand::Check && format == ProfileFormat::Folded {
            return Err(text::PROFILER_FOLDED_FOR_CHECK.to_owned());
        }
        let sampling = self.sampling.unwrap_or(SamplingMode::Time);
        // `--profiler-sampling` を省いた既定の `time` にも当てはめる。
        if sampling == SamplingMode::Calls && self.time_interval_us.is_some() {
            return Err(text::PROFILER_NEEDS_MODE
                .replace("{name}", TIME_INTERVAL)
                .replace("{mode}", "time"));
        }
        if sampling == SamplingMode::Time && self.calls_interval.is_some() {
            return Err(text::PROFILER_NEEDS_MODE
                .replace("{name}", CALLS_INTERVAL)
                .replace("{mode}", "calls"));
        }
        let defaults = ProfilerConfig::default();
        Ok(Some(Profiler {
            output,
            format,
            config: ProfilerConfig {
                sampling,
                time_interval_us: self.time_interval_us.unwrap_or(defaults.time_interval_us),
                calls_interval: self.calls_interval.unwrap_or(defaults.calls_interval),
                alloc_interval_bytes: self
                    .alloc_interval_bytes
                    .unwrap_or(defaults.alloc_interval_bytes),
                max_frames: self.max_frames.unwrap_or(defaults.max_frames),
            },
        }))
    }
}

/// 書くために開いたプロファイルのファイル。中身は実行（又は検査）が終わった後に一度だけ書く
/// （設計書 06-01「Profiler options」）。
#[derive(Debug)]
pub struct ProfileFile {
    /// 書いたままのパス（誤りの文に使う）
    pub path: PathBuf,
    pub file: File,
}

/// 使い方の確かめが全て通った後に、プロファイルのファイルを作るか空にして開く。
/// 開けなければ、使い方の誤りの 1 行を返す（設計書 06-01「Profiler options」）。
pub fn open(profiler: &Profiler, working_directory: &Path) -> Result<ProfileFile, String> {
    let resolved = working_directory.join(&profiler.output);
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&resolved)
        .map(|file| ProfileFile {
            path: profiler.output.clone(),
            file,
        })
        .map_err(|error| {
            text::PROFILE_OPEN_FAILED
                .replace(
                    "{path}",
                    &escape_terminal_controls(&profiler.output.display().to_string()),
                )
                .replace("{reason}", &error.to_string())
        })
}

const MIN_TIME_US: u64 = 100;
const MAX_TIME_US: u64 = 1_000_000;
const MIN_FRAMES: u32 = 8;
const MAX_FRAMES_LIMIT: u32 = 4_096;
const MAX_ALLOC_BYTES: u64 = 1_073_741_824;

fn range_of(name: &str) -> Option<&'static str> {
    match name {
        TIME_INTERVAL => Some(text::PROFILER_TIME_RANGE),
        CALLS_INTERVAL => Some(text::PROFILER_CALLS_RANGE),
        ALLOC_INTERVAL => Some(text::PROFILER_ALLOC_RANGE),
        MAX_FRAMES => Some(text::PROFILER_FRAMES_RANGE),
        _ => None,
    }
}

fn with_range(template: &str, name: &str, value: &str, range: Option<&str>) -> String {
    let error = template.replace("{name}", name).replace("{value}", value);
    match range {
        Some(range) => format!("{error}; {range}"),
        None => error,
    }
}

// 符号・空白・小数点を整数の変換に任せると受け付ける字面が変わるので、数字だけを許す。
// 0 は使い方の誤り（設計書 06-01「Profiler options」）。
fn positive(digits: &str) -> Option<u64> {
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok().filter(|n| *n > 0)
}

fn parse_time(value: &str) -> Result<u32, String> {
    let bad = || {
        with_range(
            text::BAD_VALUE,
            TIME_INTERVAL,
            value,
            Some(text::PROFILER_TIME_RANGE),
        )
    };
    // `ms` と `us` は `s` で終わるので、二字の単位を先に見る。
    let units: [(&str, u64); 3] = [("us", 1), ("ms", 1_000), ("s", 1_000_000)];
    let Some((digits, factor)) = units
        .into_iter()
        .find_map(|(unit, factor)| value.strip_suffix(unit).map(|digits| (digits, factor)))
    else {
        if value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(text::PROFILER_TIME_UNIT.to_owned());
        }
        return Err(bad());
    };
    let micros = positive(digits)
        .and_then(|n| n.checked_mul(factor))
        .filter(|n| (MIN_TIME_US..=MAX_TIME_US).contains(n))
        .ok_or_else(bad)?;
    u32::try_from(micros).map_err(|_| bad())
}

// バイト数か、二進の接尾辞の付いた整数。`k`・`KB`・`kib` などは受け付けない。
fn parse_bytes(value: &str) -> Option<u64> {
    let units: [(&str, u64); 3] = [("KiB", 1_024), ("MiB", 1_048_576), ("GiB", 1_073_741_824)];
    let (digits, factor) = units
        .into_iter()
        .find_map(|(unit, factor)| value.strip_suffix(unit).map(|digits| (digits, factor)))
        .unwrap_or((value, 1));
    positive(digits)
        .and_then(|n| n.checked_mul(factor))
        .filter(|n| *n <= MAX_ALLOC_BYTES)
}

#[cfg(test)]
mod tests;
