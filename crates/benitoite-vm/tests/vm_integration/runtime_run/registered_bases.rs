//! 登録を解決した実行の入力と、固定した起点を使う実 IO の検査（設計書 02-09）。

use std::os::unix::fs::{PermissionsExt, symlink};

use super::*;
use benitoite_core::types::scope::expr::PathBase;

fn absolute(path: &Path, kind: PathKind) -> RegistrationPath {
    RegistrationPath::Absolute(PathPattern::new(kind, expected_path(path)).unwrap())
}

fn expected_path(path: &Path) -> ScopePath {
    ScopePath::parse(path.to_str().unwrap()).unwrap()
}

fn entry(path: PathBuf, root: PathBuf, form: EntryForm) -> EntrySpec {
    let requested = match form {
        EntryForm::SingleFile => path.clone(),
        EntryForm::Project => root.clone(),
    };
    EntrySpec {
        display_name: path.display().to_string(),
        path,
        root,
        requested,
        form,
    }
}

#[test]
fn registered_run_input_preserves_entry_root_and_script_directory_snapshot() {
    let fixture = PathEnvDirectory::new();
    let base = &fixture.0;
    for name in ["project", "scripts", "cwd", "home", "work", "tmp", "other"] {
        std::fs::create_dir(base.join(name)).unwrap();
    }
    let work_file = base.join("work/input");
    std::fs::write(&work_file, "fixed work").unwrap();
    std::fs::write(base.join("other/input"), "other work").unwrap();
    let source = r#"
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Scope
function main() -> Result[Unit, String] uses Process.Environment, File.Read["{work}/**"]
 bind bases <- Process.pathBases()
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{work}/**", path: "WORK_INPUT")
 return match checked with
 case Result.Ok(path) ->
  bind content <- File.readTextIn(path: path)
  match content with
  case Result.Ok(text) -> Result.Error(text)
  case Result.Error(_) -> Result.Error("read failed")
  end match
 case Result.Error(_) -> Result.Error("outside")
 end match
end function
"#
    .replace("WORK_INPUT", work_file.to_str().unwrap());
    std::fs::write(base.join("scripts/main.bnt"), &source).unwrap();
    symlink(base.join("scripts/main.bnt"), base.join("project/main.bnt")).unwrap();
    for (target, alias) in [
        ("project", "project-link"),
        ("cwd", "cwd-link"),
        ("home", "home-link"),
        ("work", "home/work-link"),
        ("tmp", "tmp-link"),
    ] {
        symlink(base.join(target), base.join(alias)).unwrap();
    }
    let project = entry(
        base.join("project-link/main.bnt"),
        base.join("project-link"),
        EntryForm::Project,
    );
    let single = entry(
        project.path.clone(),
        project.root.clone(),
        EntryForm::SingleFile,
    );
    let cwd = base.join("cwd-link");
    let home = Some(base.join("home-link").into_os_string());
    let mut secrets = vec![
        absolute(&base.join("home/work-link/input"), PathKind::Exact),
        absolute(&base.join("tmp-link/future/nested"), PathKind::Tree),
        absolute(&work_file, PathKind::Exact),
        absolute(&base.join("home/work-link/input"), PathKind::Tree),
    ];
    let registrations = |secrets| PathRegistrations {
        work: Some(RegistrationPath::HomeRelative {
            suffix: vec!["work-link".into()],
            kind: PathKind::Exact,
        }),
        tmp: Some(absolute(&base.join("tmp-link"), PathKind::Exact)),
        secrets: SecretsRegistration::Patterns(secrets),
    };
    let bases =
        resolve_run_bases_with_home(cwd.clone(), &registrations(secrets.clone()), home.clone())
            .unwrap();
    let input = run_input_at(&project, vec!["argument".into()], &bases, None).unwrap();
    assert_eq!(input.arguments, ["argument"]);
    assert_eq!(input.working_directory, cwd);
    assert_eq!(input.script_directory, base.join("scripts"));
    for (base_name, suffix) in [
        (PathBase::Root, "project"),
        (PathBase::Cwd, "cwd"),
        (PathBase::Home, "home"),
        (PathBase::Work, "work"),
        (PathBase::Tmp, "tmp"),
    ] {
        assert_eq!(
            input.path_env.lookup(base_name),
            Some(&expected_path(&base.join(suffix)))
        );
    }
    let pattern = |suffix, kind| PathPattern::new(kind, expected_path(&base.join(suffix))).unwrap();
    let mut expected_secrets = vec![
        pattern("tmp/future/nested", PathKind::Tree),
        pattern("work/input", PathKind::Exact),
        pattern("work/input", PathKind::Tree),
    ];
    expected_secrets.sort_unstable();
    assert_eq!(input.path_env.secrets(), Some(expected_secrets.as_slice()));
    secrets.reverse();
    let reordered =
        resolve_run_bases_with_home(cwd.clone(), &registrations(secrets), home).unwrap();
    assert_eq!(
        run_input_at(&project, Vec::new(), &reordered, None)
            .unwrap()
            .path_env,
        input.path_env
    );
    let single = run_input_at(&single, Vec::new(), &bases, None).unwrap();
    assert_eq!(
        single.path_env.lookup(PathBase::Root),
        Some(&expected_path(&base.join("scripts")))
    );
    assert_eq!(single.script_directory, input.script_directory);

    let future_work = absolute(&base.join("home/work-link/future/nested"), PathKind::Exact);
    let future_tmp = absolute(&base.join("tmp-link/future"), PathKind::Exact);
    for (work, tmp, option) in [
        (Some(future_work.clone()), None, "--work"),
        (None, Some(future_tmp.clone()), "--tmp"),
    ] {
        let result = run_input_registered(
            &project,
            Vec::new(),
            cwd.clone(),
            &PathRegistrations {
                work,
                tmp,
                ..PathRegistrations::default()
            },
        );
        assert!(
            matches!(
                (&result, option),
                (
                    Err(RunInputError::Registration(RegistrationError::Work(_))),
                    "--work"
                ) | (
                    Err(RunInputError::Registration(RegistrationError::Tmp(_))),
                    "--tmp"
                )
            ),
            "{option}: {result:?}"
        );
    }
    let future_secrets = run_input_registered(
        &project,
        Vec::new(),
        cwd,
        &PathRegistrations {
            secrets: SecretsRegistration::Patterns(vec![future_work, future_tmp]),
            ..PathRegistrations::default()
        },
    )
    .unwrap();
    assert_eq!(
        future_secrets.path_env.secrets(),
        Some(
            [
                pattern("tmp/future", PathKind::Exact),
                pattern("work/future/nested", PathKind::Exact),
            ]
            .as_slice()
        )
    );
    assert!(!base.join("work/future").exists());
    assert!(!base.join("tmp/future").exists());

    // 別の入口の準備と実 IO が登録のリンクを調べ直すと、固定した対象を読めなくなる。
    std::fs::remove_file(base.join("home/work-link")).unwrap();
    symlink(base.join("other"), base.join("home/work-link")).unwrap();
    let root = input.path_env.lookup(PathBase::Root).unwrap();
    let reused = run_input_at(&project, Vec::new(), &bases, Some(root)).unwrap();
    assert_eq!(reused.path_env, input.path_env);
    let program = compiled(&source);
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut env = environment();
        env.input = reused.clone();
        env.mode = mode;
        let end = run_program(&program, env);
        assert_eq!(end.end, EndKind::MainError, "{mode:?}: {end:?}");
        assert_eq!(end.main_error.as_deref(), Some("fixed work"));
        assert!(end.reports.is_empty(), "{end:?}");
    }
}

#[test]
fn registered_run_input_rejects_unresolvable_registrations() {
    let fixture = PathEnvDirectory::new();
    let base = &fixture.0;
    let main = base.join("main.bnt");
    std::fs::write(&main, "").unwrap();
    let entry = entry(main, base.clone(), EntryForm::SingleFile);
    symlink(base.join("absent"), base.join("dangling")).unwrap();

    let resolve_work = |suffix| {
        run_input_registered(
            &entry,
            Vec::new(),
            base.clone(),
            &PathRegistrations {
                work: Some(absolute(&base.join(suffix), PathKind::Exact)),
                ..PathRegistrations::default()
            },
        )
    };
    for suffix in ["dangling", "dangling/child", "main.bnt", "main.bnt/child"] {
        let err = resolve_work(suffix).unwrap_err();
        assert!(
            matches!(err, RunInputError::Registration(RegistrationError::Work(_))),
            "{suffix}: {err:?}"
        );
    }

    // macOS の作業領域では非 UTF-8 の名前を作成できないため、リンク先の変換は
    // Linux で検査する。非 UTF-8 の HOME と CLI 引数はファイルを作らずに検査する。
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStringExt;
        let non_utf8 = base.join(OsString::from_vec(vec![b'x', 0xff]));
        std::fs::create_dir(&non_utf8).unwrap();
        symlink(non_utf8, base.join("bad-encoding")).unwrap();
        assert!(matches!(
            resolve_work("bad-encoding"),
            Err(RunInputError::Registration(RegistrationError::Work(reason)))
                if reason == text::PATH_NOT_UTF8
        ));
    }

    let closed = base.join("closed");
    std::fs::create_dir(&closed).unwrap();
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o0)).unwrap();
    let child = closed.join("not-created");
    let observed = std::fs::symlink_metadata(&child).unwrap_err().kind();
    let result = run_input_registered(
        &entry,
        Vec::new(),
        base.clone(),
        &PathRegistrations {
            secrets: SecretsRegistration::Patterns(vec![absolute(&child, PathKind::Exact)]),
            ..PathRegistrations::default()
        },
    );
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
    // 秘密の範囲は未作成でも登録できるが、権限の拒否を未作成とみなさない。
    if observed == std::io::ErrorKind::PermissionDenied {
        assert!(
            matches!(
                result,
                Err(RunInputError::Registration(RegistrationError::Secrets(_)))
            ),
            "{result:?}"
        );
    } else {
        assert_eq!(observed, std::io::ErrorKind::NotFound);
        assert!(result.is_ok(), "{result:?}");
    }
}
