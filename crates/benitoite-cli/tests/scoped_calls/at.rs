// At の本番入口から、snapshot・失敗の種別・保存した絶対パスを観測する。
// 判定の順は組込みの表が担い、ここでは型・脱糖・範囲の受け渡し・射影の接続を守る。
#[path = "retained_support.rs"]
mod retained_support;

// 別々の R と PathBases を捕えた閉包を逆順に呼び、動的な At の StaticIndex で
// 隠れた範囲の値も観測する。単なる PathIn の返却では範囲の取り違えを検出できない。
#[test]
fn range_value_survives_gc_in_closure() {
    retained_support::run(
        r#"function capture[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases) -> (function(pattern: String, path: String) -> String)
 return lambda(pattern: String, path: String) -> String
  bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
  return match checked with
  case Result.Ok(value) -> Scope.pathInValue(path: value)
  case Result.Error(Scope.ScopeError.At(detail)) -> match Scope.AtDetail.failure(detail) with
   case Scope.AtFailure.StaticIndex -> "static-index"
   case _ -> "other At error"
   end match
  case Result.Error(_) -> "legacy error"
  end match
 end lambda
end function"#,
        r#"bind paths <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: "a")
 bind logs <- Scope.checkPathInAt(bases: bases, pattern: "{root}/logs/**", path: "/project/logs/b")
 return match Pair(paths, logs) with
 case Pair(Result.Ok(a), Result.Ok(b)) ->
  bind first <- capture(witness: a, bases: bases)
  bind second <- capture(witness: b, bases: bases)
  if allocate(rounds) <> rounds * 80 then return Result.Error("allocation") end if
  bind logPath <- second(pattern: "{root}/**", path: "/project/logs/b")
  bind dataPath <- first(pattern: "{root}/**", path: "a")
  if allocate(rounds) <> rounds * 80 then return Result.Error("allocation") end if
  bind wrongData <- second(pattern: "{root}/**", path: "a")
  bind wrongLog <- first(pattern: "{root}/**", path: "/project/logs/b")
  Result.Error(String.join(xs: [logPath, dataPath, wrongData, wrongLog], separator: "|"))
 case _ -> Result.Error("At failed")
 end match"#,
        "/project/logs/b|/project/data/a|static-index|static-index",
        "",
    );
}

mod at_support {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource};
    use benitoite_core::types::scope::{Path, PathPattern, expr::PathEnv};
    use benitoite_vm::vm::{ExecMode, VmConfig};

    pub(super) fn env(home: Option<&str>, secrets: Option<&[&str]>) -> PathEnv {
        PathEnv::new(
            Path::parse("/project").unwrap(),
            Path::parse("/project/data").unwrap(),
            home.map(|path| Path::parse(path).unwrap()), None, None,
            secrets.map(|patterns| patterns.iter().map(|text| PathPattern::parse(text).unwrap()).collect()),
        ).unwrap()
    }

    fn compiled(extra: &str, body: &str) -> benitoite_core::bytecode::program::CompiledProgram {
        let source = format!(r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
function failure(error: Scope.ScopeError) -> String
 return match error with
 case Scope.ScopeError.At(detail) -> match Scope.AtDetail.failure(detail) with
  case Scope.AtFailure.Unbound(Scope.PathBase.Root) -> "unbound-root"
  case Scope.AtFailure.Unbound(Scope.PathBase.Cwd) -> "unbound-cwd"
  case Scope.AtFailure.Unbound(Scope.PathBase.Home) -> "unbound-home"
  case Scope.AtFailure.Unbound(Scope.PathBase.Work) -> "unbound-work"
  case Scope.AtFailure.Unbound(Scope.PathBase.Tmp) -> "unbound-tmp"
  case Scope.AtFailure.SecretsUnbound -> "secrets-unbound"
  case Scope.AtFailure.InvalidPattern -> "invalid-pattern"
  case Scope.AtFailure.InvalidTarget -> "invalid-target"
  case Scope.AtFailure.DynamicCondition -> "dynamic-condition"
  case Scope.AtFailure.StaticIndex -> "static-index"
 end match
 case _ -> "legacy-error"
 end match
end function
{extra}
function main() -> Result[Unit, String] uses Process.Environment
 bind bases <- Process.pathBases()
 {body}
end function
"#);
        let checked = pipeline::check_text("at.bnt", source.as_bytes(), CheckOptions { require_main: true, deny_warnings: false });
        assert_eq!(checked.error_count(), 0, "{source}\n{:?}", checked.diagnostics);
        let program = checked.program.unwrap();
        let core = pipeline::desugar_checked(&program).unwrap();
        assert!(benitoite_core::ir::check::check_program(&core).is_empty());
        let compiled = pipeline::compile(&core, checked.sources, &program.types.narrowed).unwrap();
        benitoite_core::bytecode::verify::verify(&compiled).unwrap();
        compiled
    }

    fn ends(extra: &str, body: &str, env: &PathEnv) -> Vec<(ExecMode, run::RunEnd)> {
        let compiled = compiled(extra, body);
        [ExecMode::Direct, ExecMode::Request].into_iter().map(|mode| {
            let end = run::run_program(&compiled, RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: None,
                input: RunInput {
                    path_env: env.clone(), arguments: vec![],
                    working_directory: "/decoy-cwd".into(), script_directory: "/decoy-root".into(),
                },
                stdin: StdinSource::Empty, stdout: OutputTarget::Capture(Default::default()), stderr: OutputTarget::Capture(Default::default()),
                interrupt: Box::new(NoInterrupt), parts: None, http_proxy: None, mode,
                vm: VmConfig::default(), heap: HeapConfig::default(), dev_panic_after_first_write: false,
                profiler: None,
            });
            (mode, end)
        }).collect()
    }

    pub(super) fn run(extra: &str, body: &str, env: PathEnv, expected: &str) {
        for (mode, end) in ends(extra, body, &env) {
            assert_eq!(end.end, EndKind::MainError, "{mode:?}: {end:?}");
            assert_eq!(end.main_error.as_deref(), Some(expected), "{mode:?}: {end:?}");
            assert!(end.reports.is_empty(), "{mode:?}: {end:?}");
        }
    }

    // PathEnv.Required / Ready: 静的な契約が要る未束縛の起点は main の前に R0302 で断る（設計書 02-09「Fixing path bases and preparing execution」）。
    pub(super) fn rejected_before_main(call: &str, env: PathEnv, base: &str) {
        let body = format!("bind checked <- {call}\n return Result.Error(\"unreachable\")");
        for (mode, end) in ends("", &body, &env) {
            assert_eq!(end.end, EndKind::Stopped, "{mode:?}: {end:?}");
            assert_eq!(end.exit_code, 1, "{mode:?}: {end:?}");
            assert_eq!(end.main_error, None, "{mode:?}: {end:?}");
            assert!(end.reports.iter().any(|report| report.code == Some(benitoite_core::diag::DiagCode::R0302)
                && report.message.contains(base)), "{mode:?}: {end:?}");
        }
    }

    pub(super) fn checked(extra: &str, statement: &str, env: PathEnv, expected: &str) {
        // 局所解析が由来を認定する文の右辺で射影し、実行時の At の結果まで到達させる。
        run(extra, &format!(r#"{statement}
 bind rendered <- match checked with
 case Result.Ok(value) ->
  bind projected <- Scope.pathInValue(path: value)
  projected
 case Result.Error(error) -> failure(error: error)
 end match
 return Result.Error(rendered)"#), env, expected);
    }

    pub(super) fn check(extra: &str, call: &str, env: PathEnv, expected: &str) {
        checked(extra, &format!("bind checked <- {call}"), env, expected);
    }

}

#[test]
fn at_resolves_pattern_from_root_and_target_from_cwd() {
    // ScopeLegacyContracts: 裸の pattern は root、裸の対象は cwd。
    at_support::check("", r#"Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "a")"#, at_support::env(None, None), "/project/data/a");
}

#[test]
fn at_expression_projection_returns_resolved_absolute_path() {
    // Lean: AtCallAdmissible / checkAt、式内の射影でも保存した絶対パスを読む。
    // 組込み単体と型検査では、脱糖・コード生成・VM の接続は観測できない。
    for (pattern, annotation) in [
        ("\"{root}/data/**\"", ""),
        ("pattern", ": Result[Scope.PathIn[\"{root}/data/**\"], Scope.ScopeError]"),
    ] {
        for (body, expected) in [
            (r#"return match checked with
 case Result.Ok(value) -> Result.Error(Scope.pathInValue(path: value))
 case Result.Error(error) -> Result.Error(failure(error: error))
 end match"#, "/project/data/a"),
            // 構成子の引数に match を直接置いても、束縛した場合と同じ保持値を読む。
            (r#"return Result.Error(match checked with
 case Result.Ok(value) -> Scope.pathInValue(path: value)
 case Result.Error(error) -> failure(error: error)
 end match)"#, "/project/data/a"),
            // リスト要素に射影を直接置き、各拡大が同じ絶対パスを保つことを比べる。
            (r#"return match checked with
 case Result.Ok(value) ->
  bind wide: Scope.PathIn["{root}/**"] <- Scope.widenPathIn(path: value)
  bind top: Scope.PathIn <- Scope.widenPathIn(path: wide)
  Result.Error(String.join(xs: [Scope.pathInValue(path: value), Scope.pathInValue(path: wide), Scope.pathInValue(path: top)], separator: "|"))
 case Result.Error(error) -> Result.Error(failure(error: error))
 end match"#, "/project/data/a|/project/data/a|/project/data/a"),
        ] {
            at_support::run("", &format!(r#"bind pattern <- "{{root}}/data/**"
 bind checked{annotation} <- Scope.checkPathInAt(bases: bases, pattern: {pattern}, path: "a")
 {body}"#), at_support::env(None, None), expected);
        }
    }
}

#[test]
fn at_pipe_projection_returns_resolved_absolute_path() {
    // Lean: E_PipeCallDirect / checkAt、パイプの引数の範囲を両方の VM へ渡す。
    // 型検査だけでは、パイプの脱糖と実行時の範囲の受け渡しは確かめられない。
    at_support::run("", r#"bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: "a")
 return match checked with
 case Result.Ok(value) -> Result.Error(value |> Scope.pathInValue())
 case Result.Error(error) -> Result.Error(failure(error: error))
 end match"#, at_support::env(None, None), "/project/data/a");
}

#[test]
fn at_home_target_uses_fixed_home() {
    // TargetInput.resolve / checkAt: home は RunInput の固定値からだけ読む。
    at_support::check("", r#"Scope.checkPathInAt(bases: bases, pattern: "{home}/**", path: "~/x")"#, at_support::env(Some("/fixed-home"), None), "/fixed-home/x");
}

#[test]
fn at_projection_returns_resolved_absolute_path() {
    // checkAt / checkedAt: 保存した対象は入力の相対形と異なる絶対パス。
    for path in ["a", "./a", "/project/data/a"] {
        at_support::check("", &format!(r#"Scope.checkPathInAt(bases: bases, pattern: "{{root}}/data/**", path: "{path}")"#), at_support::env(None, None), "/project/data/a");
    }
}

#[test]
fn at_unbound_work_is_error() {
    // PathEnv.Required: リテラルの pattern の `{work}` は静的な添字に現れるので、main の前に R0302（設計書 02-09「Fixing path bases and preparing execution」）。
    at_support::rejected_before_main(r#"Scope.checkPathInAt(bases: bases, pattern: "{work}/**", path: "a")"#, at_support::env(None, None), "{work}");
    // checkAt_based_unbound: 動的な pattern だけに現れる `{work}` は、実行時の At で Unbound(Work)。root や cwd で代用しない。
    let extra = r#"function probe(bases: Scope.PathBases, pattern: String, path: String) -> Result[Scope.PathIn, Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
end function"#;
    at_support::check(extra, r#"probe(bases: bases, pattern: "{work}/**", path: "a")"#, at_support::env(None, None), "unbound-work");
}

#[test]
fn at_unbound_home_is_error() {
    let extra = r#"function probe(bases: Scope.PathBases, pattern: String, path: String) -> Result[Scope.PathIn, Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
end function"#;
    for (pattern, path) in [
        // checkAt / TargetInput.base?: 動的な home の対象。
        ("/**", "~/x"),
        // checkAt_based_unbound: 動的な home の pattern。
        ("{home}/x", "/project/data/x"),
    ] {
        at_support::check(extra, &format!(r#"probe(bases: bases, pattern: "{pattern}", path: "{path}")"#), at_support::env(None, None), "unbound-home");
    }
}

#[test]
fn at_secrets_unbound_and_bound() {
    // PathEnv.Required: リテラルの `{secrets}` は静的な添字に現れるので、未指定なら main の前に R0302（設計書 02-09「Fixing path bases and preparing execution」）。
    at_support::rejected_before_main(r#"Scope.checkPathInAt(bases: bases, pattern: "{secrets}", path: "a")"#, at_support::env(None, None), "{secrets}");
    // checkAt / missingRange: 動的な pattern だけに現れる未指定の secrets は、実行時の At で SecretsUnbound。
    let extra = r#"function probe(bases: Scope.PathBases, pattern: String, path: String) -> Result[Scope.PathIn, Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
end function"#;
    at_support::check(extra, r#"probe(bases: bases, pattern: "{secrets}", path: "a")"#, at_support::env(None, None), "secrets-unbound");
    for (secrets, path, expected) in [
        // checkAt: 明示の空一覧。
        (Some(vec![]), "a", "dynamic-condition"),
        // checkAt: 一覧の二番目の原子に所属。
        (Some(vec!["/other/**", "/project/data/**"]), "a", "/project/data/a"),
        // checkAt: 束縛済みでも一覧の外は拒否。
        (Some(vec!["/other/**"]), "a", "dynamic-condition"),
    ] {
        at_support::check("", &format!(r#"Scope.checkPathInAt(bases: bases, pattern: "{{secrets}}", path: "{path}")"#), at_support::env(None, secrets.as_deref()), expected);
    }
}

#[test]
fn at_expected_index_checks_static_and_dynamic_ranges() {
    // AtCallAdmissible.mk / checkAt: 期待型の添字を選び、実行時は動的なパターンと
    // 静的な添字の両方を検査する。型検査と組込み単体では VM への受け渡しを観測できない。
    for (annotation, pattern, path, expected) in [
        // checkAt.ok: 両方の内側。保存した絶対パスを返す。
        ("{root}/**", "{root}/data/**", "/project/data/a", "/project/data/a"),
        // checkAt.dynamicCondition: 期待型の上限には入るが、パターンの外。
        ("{root}/**", "{root}/data/**", "/project/other", "dynamic-condition"),
        // checkAt.staticIndex: パターンの内側だが、期待型の上限の外。
        ("{root}/data/a/**", "{root}/data/**", "/project/data/b", "static-index"),
    ] {
        at_support::checked(
            "",
            &format!(r#"bind checked: Result[Scope.PathIn["{annotation}"], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: "{pattern}", path: "{path}")"#),
            at_support::env(None, None),
            expected,
        );
    }
}

#[test]
fn at_static_index_failure() {
    // AtCallAdmissible.text / checkAt: 動的条件を満たしても注釈の上限を検査する。
    for (pattern, path, expected) in [
        // checkAt.staticIndex。
        ("/**", "/project/data/a", "static-index"),
        // checkAt.ok: 同じ上限の内側は受ける。
        ("/**", "/project/allowed/a", "/project/allowed/a"),
        // AtPrepare.text_invalid。
        ("bad//pattern", "/project/allowed/a", "invalid-pattern"),
        // AtPrepare.prepareCore: 対象の解析失敗。
        ("/**", "bad//target", "invalid-target"),
    ] {
        // AtCallAdmissible.text: 動的な二つの入力と、束縛の注釈から選ぶ静的上限を保つ。
        at_support::checked("", &format!(r#"bind pattern <- "{pattern}"
 bind target <- "{path}"
 bind checked: Result[Scope.PathIn["{{root}}/allowed/**"], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: target)"#), at_support::env(None, None), expected);
    }
}

#[test]
fn at_dynamic_failure_details_equal_source_constructors() {
    // 関門: 動的失敗の詳細を、ソースの構成子と同じ値として外から比べる。
    // 引数なしの構成子を空の Ctor 対象で作ると、単純な値と Some の内側の両方で等号が偽になる
    // （設計書 02-08「Value representation」、01-06「Equality types」）。
    let extra = r#"function probe(bases: Scope.PathBases, pattern: String, path: String) -> Result[Scope.PathIn, Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
end function"#;
    at_support::run(
        extra,
        r#"bind checked <- probe(bases: bases, pattern: "{root}/data/**", path: "/other/a")
 return match checked with
 case Result.Error(Scope.ScopeError.At(detail)) ->
  bind wrongFailure <- Scope.AtDetail.failure(detail) = Scope.AtFailure.StaticIndex
  bind wrongPatternBase <- Scope.AtDetail.patternBase(detail) = Option.Some(Scope.PathBase.Cwd)
  if wrongFailure then return Result.Error("wrong-failure-equal") end if
  if wrongPatternBase then return Result.Error("wrong-pattern-base-equal") end if
  bind originalPattern <- Scope.AtDetail.originalPattern(detail) = Scope.AtInput.Text("{root}/data/**")
  bind originalTarget <- Scope.AtDetail.originalTarget(detail) = Scope.AtInput.Text("/other/a")
  bind resolvedPatterns <- match Scope.AtDetail.resolvedPatterns(detail) with
   case Option.Some(patterns) -> List.length(patterns) = 1
   case _ -> false
  end match
  bind resolvedTarget <- match Scope.AtDetail.resolvedTarget(detail) with
   case Option.Some(Scope.Target.Path(_)) -> true
   case _ -> false
  end match
  if not originalPattern then return Result.Error("original-pattern") end if
  if not originalTarget then return Result.Error("original-target") end if
  if not resolvedPatterns then return Result.Error("resolved-patterns") end if
  if not resolvedTarget then return Result.Error("resolved-target") end if
  bind failureEqual <- Scope.AtDetail.failure(detail) = Scope.AtFailure.DynamicCondition
  bind patternBaseEqual <- Scope.AtDetail.patternBase(detail) = Option.Some(Scope.PathBase.Root)
  if not failureEqual and not patternBaseEqual then return Result.Error("both-details-not-equal") end if
  if not failureEqual then return Result.Error("failure-not-equal") end if
  if not patternBaseEqual then return Result.Error("pattern-base-not-equal") end if
  Result.Error("equal")
 case _ -> Result.Error("missing-at-detail")
 end match"#,
        at_support::env(None, None),
        "equal",
    );
}

#[test]
fn at_value_widens_within_same_base_and_to_top() {
    // AtCallAdmissible / Widen: At の値の起点を保って拡大し、三つの射影を観測する。
    at_support::run("", r#"bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/a", path: "a")
 return match checked with
 case Result.Ok(value) ->
  bind wide: Scope.PathIn["{root}/data/**"] <- Scope.widenPathIn(path: value)
  bind top: Scope.PathIn <- Scope.widenPathIn(path: wide)
  bind initial <- Scope.pathInValue(path: value)
  bind widened <- Scope.pathInValue(path: wide)
  bind unscoped <- Scope.pathInValue(path: top)
  Result.Error(String.join(xs: [initial, widened, unscoped], separator: "|"))
 case Result.Error(error) -> Result.Error(failure(error: error))
 end match"#, at_support::env(None, None), "/project/data/a|/project/data/a|/project/data/a");
}

#[path = "at_instantiation_vm.rs"]
mod at_instantiation_vm;

// 関門: 組込みを差し替える観測では届かない、通常のソースから At までの範囲の接続を守る。
#[test]
fn at_static_index_follows_caller_instantiation() {
    at_instantiation_vm::check("caller");
    at_instantiation_vm::check("expected-result");
}

#[test]
fn at_static_index_follows_each_range_parameter() {
    at_instantiation_vm::check("parameters");
}

#[test]
fn at_static_index_in_reversed_closures() {
    at_instantiation_vm::check("closures");
}

#[test]
fn at_range_parameter_projection_runs_in_both_vm_modes() {
    // Lean: AtCallAdmissibleR.instR / checkAt、関数の具体化を実行の静的添字へ渡す。
    let extra = r#"function checkUnder[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases, pattern: String, path: String) -> String
 bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
 bind rendered <- match checked with
 case Result.Ok(value) ->
  bind projected <- Scope.pathInValue(path: value)
  projected
 case Result.Error(error) -> failure(error: error)
 end match
 return rendered
end function"#;
    for (path, expected) in [
        // Lean: checkAt、同じ起点の範囲の内側。
        ("a", "/project/data/a"),
        // Lean: checkAt / AtFailure.staticIndex、動的条件を満たしても R の外。
        ("/other/a", "static-index"),
    ] {
        at_support::run(extra, &format!(r#"bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/data/**", path: "a")
 bind rendered <- match checked with
 case Result.Ok(witness) -> checkUnder(witness: witness, bases: bases, pattern: "/**", path: "{path}")
 case Result.Error(error) -> failure(error: error)
 end match
 return Result.Error(rendered)"#), at_support::env(None, None), expected);
    }
}

// 関門: 検査は通る R→Top が脱糖で失敗した退行を、実行結果まで観測する。
// 同じ R の拡大も両 IO 方式と参照インタプリタで照合する。
#[test]
fn at_open_range_widening_matches_reference() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_refinterp::refinterp::RefOutcome;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::vm::MainOutcome;

    for destination in ["Scope.PathIn[R]", "Scope.PathIn"] {
        // Lean: OpenScopeAccept.covers / AtScopeState.widen_models。
        let extra = format!(r#"function widen[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases, pattern: String, path: String) -> String
 bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
 return match checked with
 case Result.Ok(value) ->
  bind wide: {destination} <- Scope.widenPathIn(path: value)
  bind projected <- Scope.pathInValue(path: wide)
  projected
 case Result.Error(_) -> "static-index"
 end match
end function"#);
        for (path, expected) in [
            // Lean: checkAt.ok。
            ("a", "/project/data/a"),
            // Lean: checkAt.staticIndex。
            ("/other/a", "static-index"),
        ] {
            let body = format!(r#"bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/data/**", path: "a")
 return match checked with
 case Result.Ok(witness) -> Result.Error(widen(witness: witness, bases: bases, pattern: "/**", path: "{path}"))
 case Result.Error(_) -> Result.Error("initial failure")
 end match"#);
            at_support::run(&extra, &body, at_support::env(None, None), expected);
            let source = format!(r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
{extra}
function main() -> Result[Unit, String] uses Process.Environment
 bind bases <- Process.pathBases()
 {body}
end function"#);
            let checked = pipeline::check_text("widen.bnt", source.as_bytes(), CheckOptions { require_main: true, deny_warnings: false });
            assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
            let core = pipeline::desugar_checked(&checked.program.unwrap()).unwrap();
            let (outcome, stdout, stderr) = at_reference::run_reference(&core, RunInput { path_env: at_support::env(None, None), arguments: vec![], working_directory: "/decoy-cwd".into(), script_directory: "/decoy-root".into() });
            assert_eq!(outcome, RefOutcome::Finished(MainOutcome::Error(expected.into())), "{destination}, {path}");
            assert!(stdout.is_empty() && stderr.is_empty());
        }
    }
}

// 既存の外部 IO の準備だけを共有し、範囲の判定と評価は本番の入口で行う。
#[allow(dead_code)]
#[path = "../golden/differential.rs"]
mod at_reference;
