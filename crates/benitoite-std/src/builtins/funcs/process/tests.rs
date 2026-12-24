//! Process.exit の引数の範囲と応答（設計書 03-07「Process」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used)]
use super::super::runtime_test_support::runtime;
use super::*;
use benitoite_vm::runtime::heap::{Heap, HeapConfig};
use benitoite_vm::runtime::sched::testing::ScheduleHandle;
use benitoite_vm::vm::builtin_iface::CallCtx;
// 関門: 終了状態の範囲の境界を本体で確かめる。プログラムの停止テストは正常な一値だけを使う。
#[test]
fn exit_validates_both_endpoints_and_rejects_out_of_domain_codes() {
    let script = ScheduleHandle::new([], false);
    let (mut rt, _) = runtime(
        std::path::Path::new("/"),
        benitoite_vm::vm::ExecMode::Direct,
        &script,
    );
    let mut resources = benitoite_vm::runtime::io::resources::ResourceTable::default();
    let mut services = benitoite_vm::runtime::io::services::IoView {
        rt: &mut rt,
        resources: &mut resources,
    };
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        for code in [0, 255] {
            assert!(matches!(exit(CallCtx::new(ctx, Some(&mut services), None, None).io_ctx().unwrap(), code).unwrap(), IoReply::Exit(benitoite_vm::vm::builtin_iface::ExitStatus(n)) if i64::from(n) == code));
        }
        for code in [-1, 256, i64::MIN, i64::MAX] {
            assert!(matches!(exit(CallCtx::new(ctx, Some(&mut services), None, None).io_ctx().unwrap(), code), Err(Stop::Runtime(benitoite_vm::runtime::RuntimeError::ArgumentOutOfDomain { function: "Benitoite.IO.Process.exit", argument: 0 }))));
        }
    });
}

use super::super::fixed_io::FixedIo;
use super::super::runtime_test_support::{error_kind, line, payload};
use benitoite_vm::runtime::heap::ResourceId;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::runtime::{ResourceKind, Stream};
use benitoite_vm::vm::InstrRef;
use benitoite_vm::vm::builtin_iface::{IoServices, IoWait, OsResource};
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

// 環境変数名は OS に渡す前に検査する契約も確かめる。戻り値だけでは
// 検査の位置の退行を検出できないので、外部の環境の口で不正な名を拒む。
struct Environment(FixedIo);
impl IoServices for Environment {
    fn environment_variable(&self, name: &str) -> Option<OsString> {
        assert!(
            !name.is_empty() && !name.contains(['\0', '=']),
            "invalid name reached services"
        );
        self.0.environment_variable(name)
    }
    fn path_env(&self) -> &benitoite_core::types::scope::expr::PathEnv {
        self.0.path_env()
    }
    fn arguments(&self) -> &[String] {
        self.0.arguments()
    }
    fn script_directory(&self) -> &Path {
        self.0.script_directory()
    }
    fn working_directory(&self) -> &Path {
        self.0.working_directory()
    }
    fn now_millis(&self) -> i64 {
        self.0.now_millis()
    }
    fn local_offset_minutes(&self) -> i32 {
        self.0.local_offset_minutes()
    }
    fn monotonic_millis(&self) -> i64 {
        self.0.monotonic_millis()
    }
    fn random_u64(&mut self) -> u64 {
        self.0.random_u64()
    }
    fn write_output(&mut self, stream: Stream, text: &str) -> Result<Option<IoWait>, Stop> {
        self.0.write_output(stream, text)
    }
    fn register_resource(
        &mut self,
        kind: ResourceKind,
        handle: Box<dyn OsResource>,
        opened_at: Option<InstrRef>,
    ) -> ResourceId {
        self.0.register_resource(kind, handle, opened_at)
    }
}

// 関門: 未定義、空の値、無効な UTF-8、不正な名前を、新しい本体の応答で区別する。
// fixed_io のテストは外部の部品自体のテストであり、この本体の検査と変換には届かない。
#[test]
fn environment_variable_validates_names_and_preserves_values() {
    let mut io = Environment(FixedIo::new(RunInput {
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
        working_directory: "/work".into(),
        script_directory: "/scripts".into(),
    }));
    for (name, value) in [
        ("DEFINED", OsString::from("値")),
        ("EMPTY", OsString::new()),
        ("INVALID", OsString::from_vec(vec![0xff])),
    ] {
        io.0.environment.insert(name.into(), value);
    }
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        for (name, expected) in [
            ("DEFINED", Some("値")),
            ("EMPTY", Some("")),
            ("MISSING", None),
        ] {
            let arg = ctx.alloc_str(name, "test").unwrap();
            let reply = environment_variable(
                CallCtx::new(ctx, Some(&mut io), None, None)
                    .io_ctx()
                    .unwrap(),
                arg,
            )
            .unwrap();
            let IoReply::Done(value) = reply else {
                unreachable!()
            };
            assert_eq!(line(ctx, value).as_deref(), expected);
        }
        for (name, kind) in [
            ("", tags::IO_ERROR_KIND_INVALID_INPUT),
            ("a=b", tags::IO_ERROR_KIND_INVALID_INPUT),
            ("a\0b", tags::IO_ERROR_KIND_INVALID_INPUT),
            ("INVALID", tags::IO_ERROR_KIND_INVALID_UTF8),
        ] {
            let arg = ctx.alloc_str(name, "test").unwrap();
            let IoReply::Done(value) = environment_variable(
                CallCtx::new(ctx, Some(&mut io), None, None)
                    .io_ctx()
                    .unwrap(),
                arg,
            )
            .unwrap() else {
                unreachable!()
            };
            assert_eq!(error_kind(ctx, value), kind, "{name:?}");
        }
    });
}

// 関門: プロセスの cwd ではなく、別々に与えた二つのディレクトリを読む。
// 無効な UTF-8 は scriptDirectory では不具合、workingDirectory では IOError になる。
#[test]
fn directories_use_run_input_and_reject_invalid_utf8() {
    let mut io = FixedIo::new(RunInput {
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
        working_directory: "/work/資料".into(),
        script_directory: "/scripts".into(),
    });
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let IoReply::Done(value) = script_directory(
            CallCtx::new(ctx, Some(&mut io), None, None)
                .io_ctx()
                .unwrap(),
        )
        .unwrap() else {
            unreachable!()
        };
        assert_eq!(ctx.str(value), Some("/scripts"));
        let IoReply::Done(value) = working_directory(
            CallCtx::new(ctx, Some(&mut io), None, None)
                .io_ctx()
                .unwrap(),
        )
        .unwrap() else {
            unreachable!()
        };
        assert_eq!(
            ctx.str(payload(ctx, value, tags::RESULT_OK)),
            Some("/work/資料")
        );
        let bad = std::path::PathBuf::from(OsString::from_vec(b"/bad\xff".to_vec()));
        let mut io = FixedIo::new(RunInput {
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
            working_directory: bad.clone(),
            script_directory: bad,
        });
        assert!(matches!(
            script_directory(
                CallCtx::new(ctx, Some(&mut io), None, None)
                    .io_ctx()
                    .unwrap()
            ),
            Err(Stop::Internal(_))
        ));
        let IoReply::Done(value) = working_directory(
            CallCtx::new(ctx, Some(&mut io), None, None)
                .io_ctx()
                .unwrap(),
        )
        .unwrap() else {
            unreachable!()
        };
        assert_eq!(error_kind(ctx, value), tags::IO_ERROR_KIND_INVALID_UTF8);
    });
}

// 関門: 発行の境界で固定した σ の全欄を保ち、OS の現在値から読み直さないことを守る。
#[test]
fn path_bases_returns_the_fixed_env() {
    use crate::builtins::funcs::scope::bases::{alloc_path_bases, read_path_bases};
    use benitoite_core::types::scope::expr::PathEnv;
    use benitoite_core::types::scope::{Path as ScopePath, PathPattern};
    // Val.pathBases / Comp.issuePathBases: 未束縛、明示の空一覧、全欄ありを区別する。
    for (home, work, tmp, secrets) in [
        // Val.pathBases / Comp.issuePathBases: 任意の基準を未束縛のまま保つ。
        (None, None, None, None),
        // Val.pathBases / Comp.issuePathBases: 束縛した空の secrets を None と区別する。
        (Some("/home/利用者"), None, None, Some(vec![])),
        // Val.pathBases / Comp.issuePathBases: 全ての基準とパターンを同じ σ から読む。
        (
            Some("/home"),
            Some("/work"),
            Some("/tmp"),
            Some(vec!["/**", "/secret/**", "/exact"]),
        ),
    ] {
        let env = PathEnv::new(
            ScopePath::parse("/entry").unwrap(),
            ScopePath::parse("/").unwrap(),
            home.map(|s| ScopePath::parse(s).unwrap()),
            work.map(|s| ScopePath::parse(s).unwrap()),
            tmp.map(|s| ScopePath::parse(s).unwrap()),
            secrets.map(|ss| {
                ss.into_iter()
                    .map(|s| PathPattern::parse(s).unwrap())
                    .collect()
            }),
        )
        .unwrap();
        let mut io = FixedIo::new(RunInput {
            path_env: env.clone(),
            arguments: vec![],
            working_directory: "/different/cwd".into(),
            script_directory: "/different/root".into(),
        });
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            for _ in 0..2 {
                let IoReply::Done(value) = path_bases(
                    CallCtx::new(ctx, Some(&mut io), None, None)
                        .io_ctx()
                        .unwrap(),
                )
                .unwrap() else {
                    unreachable!()
                };
                assert_eq!(read_path_bases(ctx, value).unwrap(), env);
            }
            assert_eq!(
                {
                    let held = alloc_path_bases(ctx, &env).unwrap();
                    read_path_bases(ctx, held)
                }
                .unwrap(),
                env
            );
            // Val.pathBases の外形と PathEnv.Valid を満たさない値は内部の誤り。
            let root = ctx.alloc_str("/entry", "test").unwrap();
            let none = Value::Tag(benitoite_vm::runtime::heap::CtorTag(tags::OPTION_NONE));
            let malformed_option = ctx
                .alloc_fields(FieldsKind::Ctor, tags::OPTION_SOME, &[root, root])
                .unwrap();
            let some_bad_list = super::super::option(ctx, Some(Value::Int(1))).unwrap();
            let bad_path = ctx.alloc_str("relative", "test").unwrap();
            let bad_pattern = ctx.alloc_str("/a/../b", "test").unwrap();
            let list =
                benitoite_vm::runtime::list::from_values(ctx, &[bad_pattern], "test").unwrap();
            let bad_secrets = super::super::option(ctx, Some(list)).unwrap();
            for value in [
                Value::Int(1),
                ctx.alloc_fields(FieldsKind::Ctor, tags::RECORD, &[root])
                    .unwrap(),
                ctx.alloc_fields(FieldsKind::Ctor, 99, &[root, root, none, none, none, none])
                    .unwrap(),
                ctx.alloc_fields(
                    FieldsKind::Ctor,
                    tags::RECORD,
                    &[bad_path, root, none, none, none, none],
                )
                .unwrap(),
                ctx.alloc_fields(
                    FieldsKind::Ctor,
                    tags::RECORD,
                    &[root, root, malformed_option, none, none, none],
                )
                .unwrap(),
                ctx.alloc_fields(
                    FieldsKind::Ctor,
                    tags::RECORD,
                    &[root, root, none, none, none, some_bad_list],
                )
                .unwrap(),
                ctx.alloc_fields(
                    FieldsKind::Ctor,
                    tags::RECORD,
                    &[root, root, none, none, none, bad_secrets],
                )
                .unwrap(),
            ] {
                assert!(matches!(
                    read_path_bases(ctx, value),
                    Err(Stop::Internal(_))
                ));
            }
        });
    }
}
