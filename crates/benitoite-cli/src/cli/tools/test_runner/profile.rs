//! `test` の実行のプロファイル（設計書 06-01「Run profile」、02-11「Test execution」）。
//!
//! 試験ごとの実行は、それぞれのプロファイラの状態で測る。実行の後、入口のコンパイル済みのプログラムを持っている
//! 間に名前と行へ写し、試験の `<test …>` の枠を根に置いた中間の形にして溜める。プロファイルは最後の試験の後に
//! 一度だけ書き、中断の要求や処理系の不具合で `test` が終わったときも書く。

use std::collections::HashMap;

use benitoite_core::base::SourceTable;
use benitoite_vm::runtime::run::{EXIT_INTERNAL, EXIT_INTERRUPTED};
use benitoite_vm::vm::profile::RunProfile;

use crate::cli::CliEnv;
use crate::cli::profile::{self, EndKind, ProfilePart, TestFrame, TestOutcome};
use crate::cli::profiler::{ProfileFile, Profiler};

/// 一つの `test` の起動の間に集めるプロファイルの材料。
pub(super) struct TestProfile {
    file: ProfileFile,
    profiler: Profiler,
    sources: Vec<serde_json::Value>,
    // `sources` の識別子の接頭辞（`t<入口>`、doc の例は `t<入口>:d<例>`）から、その表の前に並んだソースの数へ
    offsets: HashMap<String, usize>,
    execute_nanos: Option<u64>,
    // 入口ごとの準備の段の時間を、同じ段の名前で足したもの（段の順）
    stages: Vec<(&'static str, u64)>,
    parts: Vec<ProfilePart>,
    tests: Vec<(usize, TestOutcome)>,
    // 実行の前に全体を断った（06-01「Run profile」の `end.kind` の `checkError`）
    rejected: bool,
}

impl TestProfile {
    pub(super) fn new(file: ProfileFile, profiler: &Profiler) -> Self {
        Self {
            file,
            profiler: profiler.clone(),
            sources: Vec::new(),
            offsets: HashMap::new(),
            execute_nanos: None,
            stages: Vec::new(),
            parts: Vec::new(),
            tests: Vec::new(),
            rejected: false,
        }
    }

    /// 読み込んだソースの表を `sources` に足す。同じ接頭辞の表は一度だけ足す。
    pub(super) fn add_sources(&mut self, sources: &SourceTable, target_id: &str) {
        if self.offsets.contains_key(target_id) {
            return;
        }
        self.offsets
            .insert(target_id.to_owned(), self.sources.len());
        self.sources
            .extend(profile::sources_value(sources, target_id));
    }

    /// 入口の準備の段の時間を、同じ段の名前で足す（設計書 02-11「Test execution」）。
    pub(super) fn add_stages(&mut self, stages: &[(&'static str, u64)]) {
        profile::add_stages(&mut self.stages, stages);
    }

    /// 始まった一つの試験を記録する。`nanos` は実行の時間（`stages` の `execute` に足す）。
    pub(super) fn record(
        &mut self,
        measured: Option<&RunProfile>,
        sources: &SourceTable,
        target_id: &str,
        frame: &TestFrame,
        outcome: TestOutcome,
        nanos: Option<u64>,
    ) {
        if let Some(nanos) = nanos {
            self.execute_nanos = Some(self.execute_nanos.unwrap_or(0).saturating_add(nanos));
        }
        let offset = self.offsets.get(target_id).copied().unwrap_or(0);
        self.tests.push((self.parts.len(), outcome));
        self.parts.push(profile::test_part(
            measured, sources, target_id, offset, frame,
        ));
    }

    /// 実行の前に全体を断ったことを記録する。
    pub(super) fn reject(&mut self) {
        self.rejected = true;
    }

    /// プロファイルを書く。終わり方は終了状態と、全体を断ったかで決める（06-01「Run profile」の `end`）。
    pub(super) fn write(self, exit_code: u8, env: &CliEnv) {
        let end = match exit_code {
            EXIT_INTERRUPTED => EndKind::Interrupted,
            EXIT_INTERNAL => EndKind::InternalError,
            _ if self.rejected => EndKind::CheckError,
            _ => EndKind::Completed,
        };
        let input = profile::RunProfileInput {
            end,
            exit_status: exit_code,
            config: self.profiler.config,
            sources: self.sources,
            stages: {
                let mut stages = self.stages;
                if let Some(nanos) = self.execute_nanos {
                    profile::add_stages(&mut stages, &[("execute", nanos)]);
                }
                stages
            },
            parts: self.parts,
            tests: Some(self.tests),
        };
        profile::write(self.file, self.profiler.format, &input, &env.stderr);
    }
}

/// 入口の探索が読めないディレクトリで終わったときのプロファイルを書く（`checkError`。試験もソースも無い）。
pub(super) fn write_discovery_failure(
    file: Option<ProfileFile>,
    profiler: Option<&Profiler>,
    exit_code: u8,
    env: &CliEnv,
) {
    if let (Some(file), Some(profiler)) = (file, profiler) {
        let mut profile = TestProfile::new(file, profiler);
        profile.reject();
        profile.write(exit_code, env);
    }
}
