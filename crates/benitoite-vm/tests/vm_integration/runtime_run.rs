use super::prelude::*;
use benitoite_vm::runtime::io::services::InterruptSource;
use std::path::Path;
fn run_vm(
    program: &benitoite_core::bytecode::program::CompiledProgram,
    config: benitoite_vm::vm::VmConfig,
    heap: benitoite_vm::runtime::heap::HeapConfig,
    rt: benitoite_vm::runtime::io::services::IoRuntime,
) -> benitoite_vm::runtime::run::RunEnd {
    benitoite_vm::runtime::run::run_vm_with_builtins(
        program,
        config,
        heap,
        rt,
        benitoite_std::builtins::funcs::PARTS,
    )
}

// 関門: 出力の最終転送が失敗した場合の終了状態と報告、開始時の失敗を公開の run_program で確かめる。
// VM と IO の単独のテストは、最後の転送で失敗した後の終わり方の分類を捕まえない（設計書 02-09）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。

use benitoite_core::bytecode::program::CompiledProgram;
use benitoite_core::modules::EntryForm;
use benitoite_core::modules::EntrySpec;
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::run::*;
use benitoite_vm::vm::VmConfig;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
mod interrupt;
mod registered_bases;
mod test_entry;

fn run_input_with_home(
    entry: &EntrySpec,
    arguments: Vec<String>,
    working_directory: PathBuf,
    home: Option<OsString>,
) -> std::io::Result<RunInput> {
    let bases = resolve_run_bases_with_home(working_directory, &PathRegistrations::default(), home)
        .map_err(unregistered_input_error)?;
    run_input_at(entry, arguments, &bases, None).map_err(unregistered_input_error)
}
// 関門: 公開の run_input で基準の決定と失敗を確かめる。環境の変更は子プロセスへ限る。
// 実行後の読み口も同じ値を返し、リンクの付け替えで契約の対象が変わらないことを守る
// （設計書 02-09「Fixing path bases and preparing execution」）。
#[test]
fn path_env_is_fixed_once_from_entry() {
    use benitoite_core::types::scope::expr::PathBase;
    use benitoite_vm::vm::builtin_iface::IoServices;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::symlink;

    const CASE: &str = "BENITOITE_TEST_PATH_ENV_CASE";
    if let Some(case) = std::env::var_os(CASE) {
        let entry = EntrySpec {
            path: "entry.bnt".into(),
            display_name: "entry.bnt".into(),
            // 単体指定の根は `.` だが、実行の Root はリンク先の親である
            // （設計書 02-09「Fixing path bases and preparing execution」）。
            root: ".".into(),
            requested: "entry.bnt".into(),
            form: EntryForm::SingleFile,
        };
        let result = run_input(&entry, vec!["argument".into()], "../cwd-link".into());
        if case != "valid" {
            assert_eq!(
                result.unwrap().path_env.lookup(PathBase::Home),
                None,
                "{case:?}"
            );
            return;
        }
        let input = result.unwrap();
        let base = std::env::current_dir()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let expected_path = |name: &str| {
            benitoite_core::types::scope::Path::parse(base.join(name).to_str().unwrap()).unwrap()
        };
        assert_eq!(
            input.path_env.lookup(PathBase::Root),
            Some(&expected_path("scripts"))
        );
        assert_eq!(
            input.path_env.lookup(PathBase::Cwd),
            Some(&expected_path("cwd"))
        );
        assert_eq!(
            input.path_env.lookup(PathBase::Home),
            Some(&expected_path("home"))
        );
        assert_eq!(input.arguments, ["argument"]);
        assert_eq!(input.script_directory, base.join("scripts"));
        let direct_entry = EntrySpec {
            path: base.join("scripts/main.bnt"),
            requested: base.join("scripts/main.bnt"),
            ..entry
        };
        let direct = run_input(&direct_entry, Vec::new(), base.join("cwd")).unwrap();
        assert_eq!(direct.path_env, input.path_env);
        let snapshot = input.path_env.clone();
        for link in ["cwd-link", "home-link"] {
            std::fs::remove_file(base.join(link)).unwrap();
            symlink(base.join("other"), base.join(link)).unwrap();
        }
        std::fs::remove_file("entry.bnt").unwrap();
        symlink(base.join("other/main.bnt"), "entry.bnt").unwrap();
        // 環境の読み口は新しいリンク先を観測するが、保存済みの σ は変わらない。
        assert_eq!(
            std::fs::canonicalize("entry.bnt").unwrap(),
            base.join("other/main.bnt")
        );
        assert_eq!(
            std::fs::canonicalize(std::env::var_os("HOME").unwrap()).unwrap(),
            base.join("other")
        );
        let fixed = benitoite_std::builtins::funcs::fixed_io::FixedIo::new(input.clone());
        assert_eq!(fixed.path_env(), &snapshot);
        let mut runtime = benitoite_vm::vm::dispatch::test_support::TestIo::new(input);
        let mut resources = benitoite_vm::runtime::io::resources::ResourceTable::default();
        let view = benitoite_vm::runtime::io::services::IoView {
            rt: &mut runtime.rt,
            resources: &mut resources,
        };
        assert_eq!(view.path_env(), &snapshot);
        return;
    }

    for case in [
        "valid",
        "unset",
        "missing-directory",
        "non-utf8",
        "dangling-link",
    ] {
        let fixture = PathEnvDirectory::new();
        let base = &fixture.0;
        for name in ["scripts", "cwd", "home", "other"] {
            std::fs::create_dir(base.join(name)).unwrap();
        }
        std::fs::write(base.join("scripts/main.bnt"), "").unwrap();
        std::fs::write(base.join("other/main.bnt"), "").unwrap();
        // 祖先のパッケージの設定を入口の root の決定へ使わない（設計書 02-09「Fixing path bases and preparing execution」）。
        std::fs::write(base.join("package.bnt"), "invalid package contents").unwrap();
        symlink(base.join("scripts/main.bnt"), base.join("cwd/entry.bnt")).unwrap();
        symlink(base.join("cwd"), base.join("cwd-link")).unwrap();
        symlink(base.join("home"), base.join("home-link")).unwrap();
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "runtime::run::tests::path_env_is_fixed_once_from_entry",
            ])
            .current_dir(base.join("cwd"))
            .env(CASE, case)
            .env("HOME", base.join("home-link"));
        match case {
            "unset" => {
                command.env_remove("HOME");
            }
            "missing-directory" => {
                command.env("HOME", base.join("absent"));
            }
            "non-utf8" => {
                command.env("HOME", OsString::from_vec(vec![b'/', b'h', 0xff]));
            }
            "dangling-link" => {
                std::fs::remove_file(base.join("home-link")).unwrap();
                symlink(base.join("absent"), base.join("home-link")).unwrap();
            }
            _ => {}
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{case}: {:?}\n{}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn missing_home_leaves_home_unbound() {
    use benitoite_core::types::scope::expr::PathBase;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::symlink;

    let fixture = PathEnvDirectory::new();
    let base = &fixture.0;
    let entry = EntrySpec {
        path: base.join("main.bnt"),
        display_name: "main.bnt".into(),
        root: base.clone(),
        requested: base.join("main.bnt"),
        form: EntryForm::SingleFile,
    };
    std::fs::write(&entry.path, "").unwrap();
    std::fs::create_dir(base.join("home")).unwrap();
    symlink(base.join("absent"), base.join("dangling")).unwrap();
    let non_utf8 = base.join(OsString::from_vec(vec![b'h', 0xff]));
    for (name, home, expected_home) in [
        ("unset", None, None),
        (
            "missing-directory",
            Some(base.join("absent").into_os_string()),
            None,
        ),
        (
            "dangling-link",
            Some(base.join("dangling").into_os_string()),
            None,
        ),
        ("non-utf8", Some(non_utf8.into_os_string()), None),
        (
            "valid",
            Some(base.join("home").into_os_string()),
            Some(
                benitoite_core::types::scope::Path::parse(base.join("home").to_str().unwrap())
                    .unwrap(),
            ),
        ),
    ] {
        let input = run_input_with_home(&entry, Vec::new(), base.clone(), home).unwrap();
        assert_eq!(
            input.path_env.lookup(PathBase::Home),
            expected_home.as_ref(),
            "{name}"
        );
        let expected_base =
            benitoite_core::types::scope::Path::parse(base.to_str().unwrap()).unwrap();
        assert_eq!(
            input.path_env.lookup(PathBase::Root),
            Some(&expected_base),
            "{name}"
        );
        assert_eq!(
            input.path_env.lookup(PathBase::Cwd),
            Some(&expected_base),
            "{name}"
        );
    }
    for (name, entry_path, cwd) in [
        ("missing-root", base.join("absent.bnt"), base.clone()),
        ("missing-cwd", entry.path.clone(), base.join("absent")),
    ] {
        let invalid_entry = EntrySpec {
            requested: entry_path.clone(),
            path: entry_path,
            ..entry.clone()
        };
        assert_eq!(
            run_input_with_home(&invalid_entry, Vec::new(), cwd, None)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::NotFound,
            "{name}"
        );
    }
}

#[test]
fn program_without_home_runs_without_home() {
    use benitoite_core::types::scope::expr::PathBase;

    let fixture = PathEnvDirectory::new();
    let source = "function main() -> Unit\n ()\nend function\n";
    let entry = EntrySpec {
        path: fixture.0.join("main.bnt"),
        display_name: "main.bnt".into(),
        root: fixture.0.clone(),
        requested: fixture.0.join("main.bnt"),
        form: EntryForm::SingleFile,
    };
    std::fs::write(&entry.path, source).unwrap();
    let input = run_input_with_home(&entry, Vec::new(), fixture.0.clone(), None).unwrap();
    assert_eq!(input.path_env.lookup(PathBase::Home), None);
    let program = compiled(source);
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut env = environment();
        env.input = input.clone();
        env.mode = mode;
        let end = run_program(&program, env);
        assert_eq!(end.end, EndKind::Returned, "{:?}", end.reports);
        assert_eq!(end.exit_code, EXIT_OK);
        assert!(end.reports.is_empty(), "{:?}", end.reports);
    }
}

#[test]
fn path_env_leaves_work_tmp_secrets_unbound() {
    use benitoite_core::types::scope::expr::PathBase;
    let fixture = PathEnvDirectory::new();
    let path = fixture.0.join("main.bnt");
    std::fs::write(&path, "").unwrap();
    let entry = EntrySpec {
        requested: path.clone(),
        path,
        display_name: "main.bnt".into(),
        root: fixture.0.clone(),
        form: EntryForm::SingleFile,
    };
    let input = run_input(&entry, Vec::new(), fixture.0.clone()).unwrap();
    assert_eq!(input.path_env.lookup(PathBase::Work), None);
    assert_eq!(input.path_env.lookup(PathBase::Tmp), None);
    assert_eq!(input.path_env.secrets(), None);
}

struct PathEnvDirectory(PathBuf);
impl PathEnvDirectory {
    fn new() -> Self {
        for attempt in 0..1000 {
            let path = std::env::temp_dir().join(format!(
                "benitoite-path-env-{}-{attempt}",
                std::process::id()
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(std::fs::canonicalize(path).unwrap()),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("cannot create path environment fixture: {error}"),
            }
        }
        panic!("no unused path environment fixture directory")
    }
}
impl Drop for PathEnvDirectory {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(&self.0);
    }
}
fn compiled(source: &str) -> CompiledProgram {
    benitoite_core::pipeline::on_large_stack(|| {
        let checked = benitoite_core::pipeline::check_text(
            "main.bnt",
            source.as_bytes(),
            benitoite_core::pipeline::CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert!(checked.program.is_some(), "{:?}", checked.diagnostics);
        let checked_program = checked.program.as_ref().unwrap();
        let core = benitoite_core::pipeline::desugar_checked(checked_program).unwrap();
        benitoite_core::pipeline::compile(&core, checked.sources, &checked_program.types.narrowed)
            .unwrap()
    })
    .unwrap()
}
fn contract_source(base: Option<&str>) -> String {
    let uses = base.map_or_else(String::new, |base| format!(", File.Read[\"{{{base}}}\"]"));
    format!(
        "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.File\nfunction main() -> Unit uses Console.Write{uses}\n Console.write(\"started\")\nend function\n"
    )
}

fn assert_prepared_run(program: &CompiledProgram, env: RunEnv, missing: Option<&str>) {
    let OutputTarget::Capture(out) = &env.stdout else {
        panic!("capture missing")
    };
    let out = Arc::clone(out);
    let end = run_program(program, env);
    if let Some(name) = missing {
        assert_eq!(end.end, EndKind::Stopped);
        assert_eq!(end.exit_code, EXIT_FAILURE);
        assert_eq!(end.reports.len(), 1);
        assert_eq!(
            end.reports[0].code,
            Some(benitoite_core::diag::DiagCode::R0302)
        );
        assert!(end.reports[0].message.contains(name), "{:?}", end.reports);
        assert!(out.lock().unwrap().is_empty());
    } else {
        assert_eq!(end.end, EndKind::Returned, "{:?}", end.reports);
        assert_eq!(end.exit_code, EXIT_OK);
        assert!(end.reports.is_empty());
        assert_eq!(out.lock().unwrap().as_slice(), b"started");
    }
}

#[test]
fn unbound_required_base_stops_before_main() {
    use benitoite_core::types::scope::Path;
    use benitoite_core::types::scope::expr::{PathBase, PathEnv};
    let mut rows: Vec<_> = ["work", "tmp", "secrets"]
        .into_iter()
        .map(|base| (base, contract_source(Some(base))))
        .collect();
    // Lean: Required.base / Child.ty.data → constructor。使わない欄も実行前に必要とする。
    rows.push((
        "work",
        r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.Scope
data Choice
 Empty
 Hidden(Scope.PathIn["{work}/x"])
end data
function main() -> Unit uses Console.Write
 bind _ <- Choice.Empty
 Console.write("started")
end function
"#
        .into(),
    ));
    // Lean: Required.secrets / Child.ty.dict → typeclass → 呼ばないメソッドの契約。
    rows.push((
        "secrets",
        r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
trait Readable[T]
 function unused(value: T) -> Unit uses File.Read["{secrets}"]
end trait
implement Readable[Integer]
 function unused(value: Integer) -> Unit uses File.Read["{secrets}"]
  ()
 end function
end implement
function needs[T: Readable](value: T) -> Unit
 ()
end function
function main() -> Unit uses Console.Write
 needs(1)
 Console.write("started")
end function
"#
        .into(),
    ));
    for (base, source) in rows {
        let program = compiled(&source);
        let required = &program.entry_bases[&program.main.unwrap()];
        assert_eq!(required.secrets, base == "secrets");
        assert_eq!(required.bases.contains(&PathBase::Work), base == "work");
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let mut env = environment();
            env.mode = mode;
            assert_prepared_run(&program, env, Some(base));
            let mut env = environment();
            env.mode = mode;
            let path = Path::parse("/bound").unwrap();
            env.input.path_env = PathEnv::new(
                path.clone(),
                path.clone(),
                None,
                Some(path.clone()),
                Some(path),
                Some(vec![]),
            )
            .unwrap();
            // secrets の明示の空一覧は「束縛済み」である（PathEnv.Ready）。
            assert_prepared_run(&program, env, None);
        }
    }
    // TestTarget の原型ごとに別の契約を使い、main の契約を代用しない。
    let prepared = super::runtime_assert::prepare(
        r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
@test
function blocked() -> Unit uses Console.Write, File.Read["{work}"]
 Console.write("started")
end function
@test
function available() -> Unit uses Console.Write
 Console.write("started")
end function
"#,
    );
    for name in ["blocked", "available"] {
        let env = environment();
        let OutputTarget::Capture(out) = &env.stdout else {
            panic!("capture missing")
        };
        let out = Arc::clone(out);
        let end = run_test(
            &prepared.program,
            prepared.target(name, MainKind::Unit),
            env,
        )
        .run;
        if name == "blocked" {
            assert_eq!(
                end.reports[0].code,
                Some(benitoite_core::diag::DiagCode::R0302)
            );
            assert_eq!(end.exit_code, EXIT_FAILURE);
            assert!(out.lock().unwrap().is_empty());
        } else {
            assert_eq!(end.exit_code, EXIT_OK, "{:?}", end.reports);
            assert_eq!(out.lock().unwrap().as_slice(), b"started");
        }
    }
    let mut program = compiled(&contract_source(None));
    program.entry_bases.clear();
    let env = environment();
    let OutputTarget::Capture(out) = &env.stdout else {
        panic!("capture missing")
    };
    let out = Arc::clone(out);
    let end = run_program(&program, env);
    assert_eq!(end.end, EndKind::Internal);
    assert_eq!(end.exit_code, EXIT_INTERNAL);
    assert!(out.lock().unwrap().is_empty());
}

#[test]
fn missing_home_rejects_only_home_contracts() {
    let fixture = PathEnvDirectory::new();
    for needs_home in [false, true] {
        let source = contract_source(needs_home.then_some("home"));
        let entry = EntrySpec {
            path: fixture.0.join("main.bnt"),
            display_name: "main.bnt".into(),
            root: fixture.0.clone(),
            requested: fixture.0.join("main.bnt"),
            form: EntryForm::SingleFile,
        };
        std::fs::write(&entry.path, &source).unwrap();
        let input = run_input_with_home(&entry, vec![], fixture.0.clone(), None).unwrap();
        let program = compiled(&source);
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let mut env = environment();
            env.mode = mode;
            env.input = input.clone();
            assert_prepared_run(&program, env, needs_home.then_some("home"));
        }
    }
}

#[test]
fn unset_home_child_process_follows_required_bases() {
    const CHILD: &str = "BENITOITE_TEST_REQUIRED_BASES_CHILD";
    if std::env::var_os(CHILD).is_some() {
        assert!(std::env::var_os("HOME").is_none());
        let fixture = PathEnvDirectory::new();
        for needs_home in [false, true] {
            let source = contract_source(needs_home.then_some("home"));
            let entry = EntrySpec {
                path: fixture.0.join("main.bnt"),
                display_name: "main.bnt".into(),
                root: fixture.0.clone(),
                requested: fixture.0.join("main.bnt"),
                form: EntryForm::SingleFile,
            };
            std::fs::write(&entry.path, &source).unwrap();
            let input = run_input(&entry, vec![], fixture.0.clone()).unwrap();
            assert!(
                input
                    .path_env
                    .lookup(benitoite_core::types::scope::expr::PathBase::Home)
                    .is_none()
            );
            if !needs_home {
                let registration = PathRegistrations {
                    work: Some(RegistrationPath::HomeRelative {
                        suffix: Vec::new(),
                        kind: PathKind::Exact,
                    }),
                    ..PathRegistrations::default()
                };
                assert!(matches!(
                    run_input_registered(&entry, vec![], fixture.0.clone(), &registration),
                    Err(RunInputError::Registration(RegistrationError::Work(reason)))
                        if reason == text::HOME_NOT_BOUND
                ));
            }
            let program = compiled(&source);
            let mut env = environment();
            env.input = input;
            assert_prepared_run(&program, env, needs_home.then_some("home"));
        }
        return;
    }
    let home_before = std::env::var_os("HOME");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "runtime::run::tests::unset_home_child_process_follows_required_bases",
        ])
        .env(CHILD, "1")
        .env_remove("HOME")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(std::env::var_os("HOME"), home_before);
}

#[test]
fn root_cwd_are_always_ready() {
    use benitoite_core::types::scope::expr::{PathBase, RequiredBases};
    let fixture = PathEnvDirectory::new();
    for base in ["root", "cwd"] {
        let source = contract_source(Some(base));
        let entry = EntrySpec {
            path: fixture.0.join("main.bnt"),
            display_name: "main.bnt".into(),
            root: fixture.0.clone(),
            requested: fixture.0.join("main.bnt"),
            form: EntryForm::SingleFile,
        };
        std::fs::write(&entry.path, &source).unwrap();
        let input = run_input_with_home(&entry, vec![], fixture.0.clone(), None).unwrap();
        let required = RequiredBases {
            bases: [PathBase::Root, PathBase::Cwd].into_iter().collect(),
            secrets: false,
        };
        assert_eq!(required.ready(&input.path_env), Ok(()));
        let program = compiled(&source);
        let mut env = environment();
        env.input = input;
        assert_prepared_run(&program, env, None);
    }
}

fn environment() -> RunEnv {
    RunEnv {
        builtins: benitoite_std::builtins::funcs::PARTS,
        externals: None,
        input: RunInput {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            arguments: vec![],
            working_directory: "/".into(),
            script_directory: "/".into(),
        },
        stdout: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
        stderr: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
        stdin: StdinSource::Empty,
        interrupt: Box::new(NoInterrupt),
        parts: None,
        http_proxy: None,
        mode: ExecMode::Direct,
        vm: VmConfig::default(),
        heap: HeapConfig::default(),
        dev_panic_after_first_write: false,
        profiler: None,
    }
}
// 関門: VM で捕えた仕事の panic を VM のスレッドと報告する退行を、実行の結果で捕まえる。
#[test]
fn panicked_external_work_is_reported_as_worker_failure() {
    use benitoite_vm::runtime::io::ops::{Completion, JobWork, WorkerJob};
    use benitoite_vm::runtime::sched::parts::{IdleWake, WorkerExec};
    #[derive(Debug, Default)]
    struct PanickingWork(std::collections::VecDeque<Completion>);
    impl WorkerExec for PanickingWork {
        fn submit(&mut self, mut job: WorkerJob) {
            job.work = JobWork::Builtin(benitoite_vm::vm::builtin_iface::WorkerWait::new(
                benitoite_vm::vm::builtin_iface::Lend::Nothing,
                |_| panic!("external work panic"),
                |_, _: (), _| Ok(benitoite_vm::runtime::heap::Value::Unit),
            ));
            self.0
                .push_back(benitoite_vm::runtime::io::ops::execute_job(job));
        }
        fn try_recv(&mut self) -> Option<Completion> {
            self.0.pop_front()
        }
        fn idle(&mut self, _: Option<u64>) -> IdleWake {
            IdleWake::Progress
        }
    }
    benitoite_core::diag::panic::install_hook();
    let program = compiled(
        "import Benitoite.Unofficial.IO.File\nfunction main() -> Unit uses File.Read\n bind _ <- File.readText(\"unused\")\n return ()\nend function\n",
    );
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut env = environment();
        env.mode = mode;
        let script = benitoite_vm::runtime::sched::testing::ScheduleHandle::new([], false);
        let mut parts = script.parts();
        parts.workers = Box::<PanickingWork>::default();
        env.parts = Some(parts);
        let end = run_program(&program, env);
        assert_eq!(end.end, EndKind::Internal);
        assert!(end.die_failure.is_none());
        assert_eq!(end.exit_code, EXIT_INTERNAL);
        assert_eq!(end.reports.len(), 1);
        assert!(
            end.reports[0]
                .notes
                .iter()
                .any(|note| note.contains("worker")),
            "{:?}",
            end.reports
        );
    }
}
// 起動の失敗は書き込みを待たず終了状態 3 になる（設計書 02-09「Program execution flow」）。
#[test]
fn output_thread_start_failure_stops_before_execution() {
    use benitoite_vm::runtime::io::output::{OutputPort, WriterShared};
    for stream in [Stream::Stdout, Stream::Stderr] {
        let failed = OutputPort::with_thread(
            stream,
            false,
            Arc::new(WriterShared::default()),
            Err(std::io::Error::other("injected")),
        );
        let started = OutputPort::start(
            stream,
            Box::new(std::io::sink()),
            false,
            benitoite_vm::runtime::io::event::wakeup_without_poll(),
        );
        let outputs = if stream == Stream::Stdout {
            (failed, started)
        } else {
            (started, failed)
        };
        let end = output_start_failure(&outputs).unwrap();
        assert_eq!(end.end, EndKind::Internal);
        assert!(end.die_failure.is_none());
        assert_eq!(end.exit_code, EXIT_INTERNAL);
        assert!(
            end.reports[0]
                .notes
                .iter()
                .any(|note| note.contains("cannot start output thread"))
        );
    }
}

fn poisoned() -> OutputTarget {
    let out = Arc::new(Mutex::new(Vec::new()));
    assert!(
        std::panic::catch_unwind(|| {
            let _guard = out.lock().unwrap();
            panic!("external capture failed");
        })
        .is_err()
    );
    // 別の失敗を模擬するための panic の記録を、本体の panic 境界へ持ち越さない。
    drop(benitoite_core::diag::panic::take_report());
    OutputTarget::Capture(out)
}
// 関門: writer の失敗と panic の分類を、run_program と同じ実行・最後の転送の経路で確かめる。
// 出力先だけを置き換える。RunEnv の OutputTarget にテスト専用の種類を加えない。
// 短い出力を非端末のバッファに残し、write の中で初めて印を立てるので、転送前に印を
// 読む退行と、転送の失敗の報告を失う退行、既に止まった理由を中断で置き換える退行を
// 捕まえる。既存の中断のテストは最初から印を立てるので、転送前後の順序は確かめない
// （設計書 02-09「Interrupt requests」「Program execution flow」）。
#[test]
fn writer_failure_and_panic_finish_with_the_required_reports() {
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Debug)]
    struct Flag(Arc<AtomicBool>);
    impl InterruptSource for Flag {
        fn requested(&self) -> bool {
            self.0.load(Ordering::Relaxed)
        }
        fn shared_flag(&self) -> Option<Arc<AtomicBool>> {
            Some(Arc::clone(&self.0))
        }
        fn flag(&self) -> Option<&AtomicBool> {
            Some(&self.0)
        }
    }
    struct FaultyWriter {
        panic: bool,
        interrupt: Option<Arc<AtomicBool>>,
    }
    impl std::io::Write for FaultyWriter {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            if let Some(flag) = &self.interrupt {
                flag.store(true, Ordering::Relaxed);
            }
            assert!(!self.panic, "writer test panic");
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    for (kind, body) in [
        (EndKind::Returned, "return ()"),
        (EndKind::MainError, "return Result.Error(\"bad\")"),
        (EndKind::Stopped, "bind _ <- 1 div 0\n return ()"),
        (EndKind::Exited(7), "Process.exit(7)"),
        (
            EndKind::Exited(1),
            "bind missing: Option[Unit] <- Option.None\n try missing or die(\"context\")",
        ),
    ] {
        let ty = if kind == EndKind::MainError {
            "Result[Unit,String]"
        } else {
            "Unit"
        };
        let uses = if matches!(kind, EndKind::Exited(_)) {
            "Console.Write, Process.Exit"
        } else {
            "Console.Write"
        };
        let program = compiled(&format!(
            "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Process\nfunction main() -> {ty} uses {uses}\n Console.write(\"last\")\n {body}\nend function\n"
        ));
        for mode in [ExecMode::Direct, ExecMode::Request] {
            for (panic, interrupt) in [(false, false), (true, false), (false, true), (true, true)] {
                let env = environment();
                let flag = Arc::new(AtomicBool::new(false));
                let wakeup = benitoite_vm::runtime::io::event::wakeup_with_poll().unwrap();
                let outputs = (
                    benitoite_vm::runtime::io::output::OutputPort::start(
                        Stream::Stdout,
                        Box::new(FaultyWriter {
                            panic,
                            interrupt: interrupt.then(|| Arc::clone(&flag)),
                        }),
                        false,
                        wakeup.clone(),
                    ),
                    benitoite_vm::runtime::io::output::OutputPort::start(
                        Stream::Stderr,
                        Box::new(std::io::sink()),
                        false,
                        wakeup.clone(),
                    ),
                );
                let rt = benitoite_vm::runtime::io::services::IoRuntime::new(
                    env.input,
                    mode,
                    outputs,
                    Box::new(std::io::Cursor::new(Vec::<u8>::new())),
                    RuntimeParts::real(wakeup.clone()),
                    Box::new(Flag(Arc::clone(&flag))),
                    wakeup,
                );
                let end = run_vm(&program, env.vm, env.heap, rt);
                assert_eq!(flag.load(Ordering::Relaxed), interrupt);
                let interrupted =
                    interrupt && matches!(kind, EndKind::Returned | EndKind::MainError) && !panic;
                assert_eq!(
                    end.exit_code,
                    if panic {
                        EXIT_INTERNAL
                    } else if interrupted {
                        EXIT_INTERRUPTED
                    } else if let EndKind::Exited(code) = kind {
                        code
                    } else {
                        EXIT_FAILURE
                    }
                );
                if kind == EndKind::Exited(1) && !panic {
                    let failure = end.die_failure.as_ref().unwrap();
                    assert_eq!(failure.cause, "expected a value, got Option.None");
                    assert_eq!(failure.message.as_deref(), Some("context"));
                    let source = program.sources.get(failure.at.file).unwrap();
                    assert_eq!(
                        source
                            .text()
                            .get(failure.at.start.0 as usize..failure.at.end.0 as usize)
                            .unwrap(),
                        b"try missing or die(\"context\")"
                    );
                } else {
                    assert_eq!(end.die_failure, None);
                }
                assert_eq!(
                    end.main_error.as_deref(),
                    if kind == EndKind::MainError && !panic && !interrupted {
                        Some("bad")
                    } else {
                        None
                    }
                );
                assert_eq!(end.reports.len(), 1);
                if panic {
                    assert_eq!(end.end, EndKind::Internal);
                    assert!(
                        end.reports[0]
                            .notes
                            .iter()
                            .any(|n| n.contains("output writer"))
                    );
                } else {
                    assert_eq!(
                        end.end,
                        if interrupted {
                            EndKind::Interrupted
                        } else {
                            kind.clone()
                        }
                    );
                    assert_eq!(
                        end.reports[0].code,
                        Some(if kind == EndKind::Stopped {
                            benitoite_core::diag::DiagCode::R0101
                        } else {
                            benitoite_core::diag::DiagCode::R0201
                        })
                    );
                    if kind == EndKind::Stopped {
                        assert!(
                            end.reports[0]
                                .notes
                                .iter()
                                .any(|n| n.contains("standard output"))
                        );
                    }
                }
            }
        }
    }
}
// 関門: 別々の不具合は発生順に残し、VM が写した同じ説明だけを置き換える。
#[test]
fn internal_panic_reports_preserve_distinct_faults_and_replace_copies() {
    use benitoite_core::diag::panic::PanicReport;
    let panic = |message: &str| PanicReport {
        message: message.into(),
        location: None,
        backtrace: None,
    };
    let vm = panic("vm panic");
    let worker = panic("worker panic");
    let writer = panic("writer panic");
    let vm_report = internal_diagnostic("run", &vm.message, Some(&vm), FaultThread::Vm);
    let worker_report =
        internal_diagnostic("run", &worker.message, Some(&worker), FaultThread::Worker);
    let writer_report =
        internal_diagnostic("run", &writer.message, Some(&writer), FaultThread::Writer);
    for (first, expected_worker, expected_writer) in [
        (
            internal_end("worker panic"),
            vec![worker_report.clone()],
            vec![worker_report.clone(), writer_report.clone()],
        ),
        (
            RunEnd {
                reports: vec![vm_report.clone()],
                ..internal_end_fields()
            },
            vec![worker_report.clone(), vm_report.clone()],
            vec![
                worker_report.clone(),
                vm_report.clone(),
                writer_report.clone(),
            ],
        ),
    ] {
        let mut end = plain(first);
        record_internal_panic(&mut end, &worker, FaultThread::Worker);
        assert_eq!(end.run.reports, expected_worker);
        record_internal_panic(&mut end, &writer, FaultThread::Writer);
        assert_eq!(end.run.reports, expected_writer);
    }
    let writer_copy = internal_diagnostic("run", &writer.message, None, FaultThread::Vm);
    for (reports, expected) in [
        (vec![writer_copy.clone()], vec![writer_report.clone()]),
        (
            vec![worker_report.clone(), writer_copy.clone()],
            vec![worker_report.clone(), writer_report.clone()],
        ),
        (
            vec![worker_report.clone(), writer_copy, vm_report.clone()],
            vec![worker_report, writer_report, vm_report],
        ),
    ] {
        let mut end = plain(RunEnd {
            reports,
            ..internal_end_fields()
        });
        record_internal_panic(&mut end, &writer, FaultThread::Writer);
        assert_eq!(end.run.reports, expected);
    }
}

#[test]
fn development_panic_returns_only_after_accepted_output_is_transferred() {
    let program = compiled(
        "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n Console.write(\"before panic\")\nend function\n",
    );
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut env = environment();
        let OutputTarget::Capture(bytes) = &env.stdout else {
            panic!("capture missing")
        };
        let bytes = Arc::clone(bytes);
        env.dev_panic_after_first_write = true;
        env.mode = mode;
        let end = run_program(&program, env);
        assert_eq!(end.end, EndKind::Internal);
        assert!(end.die_failure.is_none());
        assert_eq!(end.exit_code, EXIT_INTERNAL);
        assert_eq!(end.reports.len(), 1);
        assert_eq!(bytes.lock().unwrap().as_slice(), b"before panic");
    }
}
#[test]
fn final_output_failure_preserves_the_reason_for_ending_and_reports_once() {
    for (body, end_kind, code, report_code, note) in [
        (
            "()",
            EndKind::Returned,
            EXIT_FAILURE,
            benitoite_core::diag::DiagCode::R0201,
            false,
        ),
        (
            "return Result.Error(\"bad\")",
            EndKind::MainError,
            EXIT_FAILURE,
            benitoite_core::diag::DiagCode::R0201,
            false,
        ),
        (
            "bind _ <- 1 div 0",
            EndKind::Stopped,
            EXIT_FAILURE,
            benitoite_core::diag::DiagCode::R0101,
            true,
        ),
    ] {
        let result_type = if end_kind == EndKind::MainError {
            "Result[Unit, String]"
        } else {
            "Unit"
        };
        let source = format!(
            "import Benitoite.Unofficial.IO.Console\nfunction main() -> {result_type} uses Console.Write\n Console.writeLine(\"first\")\n Console.writeLine(\"second\")\n {body}\nend function\n"
        );
        let program = compiled(&source);
        let mut env = environment();
        env.stdout = poisoned();
        let end = run_program(&program, env);
        assert_eq!(end.end, end_kind);
        assert_eq!(end.exit_code, code);
        assert_eq!(end.reports.len(), 1);
        assert_eq!(end.reports[0].code, Some(report_code));
        if note {
            assert!(
                end.reports[0]
                    .notes
                    .iter()
                    .any(|n| n.contains("standard output"))
            );
        }
        if end_kind == EndKind::MainError {
            assert_eq!(end.main_error.as_deref(), Some("bad"));
        }
    }
}
#[test]
fn start_main_failure_invalid_targets_and_panic_are_internal() {
    let source = "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n Console.writeLine(\"before panic\")\nend function\n";
    let mut program = compiled(source);
    let mut env = environment();
    env.stdout = poisoned();
    env.dev_panic_after_first_write = true;
    let end = run_program(&program, env);
    assert_eq!(end.end, EndKind::Internal);
    assert_eq!(end.exit_code, EXIT_INTERNAL);
    assert_eq!(end.reports.len(), 1);
    assert_eq!(
        end.reports[0].kind,
        benitoite_core::diag::ReportKind::Internal
    );
    let mut env = environment();
    env.stdout = OutputTarget::Stdout;
    assert_eq!(run_program(&program, env).end, EndKind::Returned);
    program.main = None;
    let end = run_program(&program, environment());
    assert_eq!(end.end, EndKind::Internal);
    assert_eq!(end.exit_code, EXIT_INTERNAL);
    assert_eq!(
        end.reports[0].kind,
        benitoite_core::diag::ReportKind::Internal
    );
}
