// 固定値は外部の sha256sum、走査と上限は小さな入力で確かめる。
// 既存の読み込みのテストはパッケージのハッシュの規則を扱わない。
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use benitoite_cli::cli::filesystem::RealFs;
use benitoite_core::base::IdGen;
use benitoite_core::diag::DiagCode;
use benitoite_core::modules::ModuleFs;
use benitoite_core::modules::hash::{HashError, HashLimits, package_hash};
use benitoite_core::modules::{EntryForm, EntrySpec, load_program, memfs::MemFs};
use std::{
    io,
    path::{Path, PathBuf},
};

// 列挙順だけを変える。ハッシュの判定は本物の実装で行う。
struct ReversedListing<'a>(&'a MemFs);

impl ModuleFs for ReversedListing<'_> {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.0.read_file(path)
    }
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.0.canonicalize(path)
    }
    fn list_dir(&self, dir: &Path) -> io::Result<Vec<benitoite_core::modules::DirEntryName>> {
        let mut entries = self.0.list_dir(dir)?;
        entries.reverse();
        Ok(entries)
    }
}

const FIXED: &str = "sha256:31e6afad3a1e7447e7a7c63d1705f695a94936ca72041c567a6a201833c0d2ae";
const CONFIG: &str = "language \"0.0.15\"\npackage Textkit\nend package\n";

fn fixture() -> MemFs {
    let mut fs = MemFs::new(&[
        ("package.bnt", CONFIG),
        ("Z.bnt", "abc\r\n"),
        ("A/Sub.bnt", "abc\n"),
        ("License.md", "MIT\n"),
        ("readme.md", "example\n"),
        ("COPYING", "copy\n"),
    ]);
    fs.add_file("wasm/x.wasm", vec![0, 97, 115, 109, 255]);
    fs
}

#[test]
fn fixed_digest_and_inclusion_rules() {
    // 根で sha256sum A/Sub.bnt COPYING License.md Z.bnt package.bnt readme.md wasm/x.wasm
    // | sha256sum として固定値を求めた。CRLF と非 UTF-8 の中身をそのまま含める。
    let mut fs = fixture();
    for name in [
        ".Hidden.bnt",
        ".git/Module.bnt",
        "wit/x.wit",
        "rust/src/lib.rs",
        "rust/target/x.wasm",
        "target/x.wasm",
        "lower/x.bnt",
        "Z.BNT",
        "wasm/x.WASM",
        "A/lower/x.bnt",
        "A/wasm/x.wasm",
        "wasm/.hidden/x.wasm",
        "A/.Hidden/x.bnt",
        "Other/ignored.txt",
    ] {
        fs.add_file(name, b"excluded".to_vec());
    }
    let root = Path::new("/root");
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        fs.add_file(
            std::ffi::OsString::from_vec(vec![255, b'.', b'b', b'n', b't']),
            b"excluded".to_vec(),
        );
    }
    assert_eq!(
        package_hash(&fs, root, HashLimits::default()).unwrap(),
        FIXED
    );
    // 含める各種類の変更と、下位のモジュールの追加を取り逃がさないことも確かめる。
    for name in [
        "Z.bnt",
        "wasm/x.wasm",
        "License.md",
        "readme.md",
        "COPYING",
        "package.bnt",
        "A/Deep/New.bnt",
        "wasm/impl/x.wasm",
        "wasm/components/deep/x.wasm",
    ] {
        let mut changed = fixture();
        changed.add_file(name, b"changed".to_vec());
        assert_ne!(
            package_hash(&changed, root, HashLimits::default()).unwrap(),
            FIXED,
            "{name}"
        );
    }
}

#[test]
fn rejects_colliding_paths_and_newlines() {
    for names in [
        ["A/File.bnt", "A/file.bnt"],
        ["A/File.bnt", "a.bnt"],
        ["Ä.bnt", "ä.bnt"],
    ] {
        let fs = MemFs::new(&[(names[0], ""), (names[1], "")]);
        let result = package_hash(&fs, Path::new("/root"), HashLimits::default());
        if names[1] == "a.bnt" {
            assert!(result.is_ok());
        } else {
            assert!(matches!(result, Err(HashError::Case { .. })));
        }
    }
    // 衝突とリンクが同時にある場合も、報告する原因とパスは列挙順に依存しない。
    let mut fs = MemFs::new(&[("A.bnt", ""), ("a.bnt", "")]);
    fs.add_link("z.bnt", "A.bnt");
    for fs in [&fs as &dyn ModuleFs, &ReversedListing(&fs)] {
        assert!(
            matches!(package_hash(fs, Path::new("/root"), HashLimits::default()),
                Err(HashError::Case { path, other }) if path == "a.bnt" && other == "A.bnt")
        );
    }
    assert!(
        matches!(package_hash(&fs, Path::new("/root/A.bnt"), HashLimits::default()),
            Err(HashError::Read { path, .. }) if path == ".")
    );
    for path in ["bad\n.bnt", "Bad\n/Sub.bnt"] {
        let fs = MemFs::new(&[(path, "")]);
        assert!(matches!(
            package_hash(&fs, Path::new("/root"), HashLimits::default()),
            Err(HashError::Name { .. })
        ));
    }
}

#[test]
fn count_and_total_size_limits_include_the_boundary() {
    let fs = MemFs::new(&[("A.bnt", "ab"), ("B.bnt", "c")]);
    let root = Path::new("/root");
    assert!(
        package_hash(
            &fs,
            root,
            HashLimits {
                files: 2,
                bytes: 3,
                entries: 2
            }
        )
        .is_ok()
    );
    assert!(matches!(
        package_hash(
            &fs,
            root,
            HashLimits {
                files: 1,
                bytes: 3,
                entries: 2
            }
        ),
        Err(HashError::TooMany { limit: 1 })
    ));
    assert!(matches!(
        package_hash(
            &fs,
            root,
            HashLimits {
                files: 2,
                bytes: 2,
                entries: 2
            }
        ),
        Err(HashError::TooLarge { limit: 2 })
    ));
    assert!(matches!(
        package_hash(
            &fs,
            root,
            HashLimits {
                files: 2,
                bytes: 0,
                entries: 2
            }
        ),
        Err(HashError::TooLarge { limit: 0 })
    ));
    // 含めないファイルと隠れた項目も走査の上限に数える。
    let fs = MemFs::new(&[("ignored.txt", ""), (".hidden", "")]);
    assert!(
        package_hash(
            &fs,
            root,
            HashLimits {
                files: 0,
                bytes: 0,
                entries: 2
            }
        )
        .is_ok()
    );
    assert!(matches!(
        package_hash(
            &fs,
            root,
            HashLimits {
                files: 0,
                bytes: 0,
                entries: 1
            }
        ),
        Err(HashError::TooManyEntries { limit: 1 })
    ));
}

#[test]
fn loading_reports_hash_errors_without_reading_package_modules() {
    // 照合の呼ぶ時点と省略の契約は、公開の読み込みから確かめる。
    for with_hash in [false, true] {
        let field = if with_hash {
            format!("hash \"{}\"\n", "sha256:".to_owned() + &"0".repeat(64))
        } else {
            String::new()
        };
        let main = format!(
            "dependency Words\npath \"deps/textkit\"\n{field}end dependency\nimport Words.Z\n"
        );
        let mut fs = MemFs::new(&[
            ("main.bnt", &main),
            ("deps/textkit/package.bnt", CONFIG),
            ("deps/textkit/Z.bnt", ""),
        ]);
        fs.add_link("deps/textkit/ignored.txt", "Z.bnt");
        let entry = EntrySpec {
            path: "/root/main.bnt".into(),
            display_name: "main.bnt".into(),
            root: "/root".into(),
            requested: "/root".into(),
            form: EntryForm::Project,
        };
        let output = load_program(&entry, &[], &fs, &mut IdGen::new());
        if with_hash {
            let codes: Vec<_> = output.diagnostics.iter().map(|diag| diag.code).collect();
            assert_eq!(codes, [Some(DiagCode::E0920)]);
            assert!(
                output
                    .diagnostics
                    .iter()
                    .any(|diag| diag.notes.iter().any(|note| note.contains("symbolic link")))
            );
            assert!(
                !output
                    .modules
                    .iter()
                    .any(|module| module.kind == benitoite_core::modules::ModuleKind::Package)
            );
        } else {
            assert!(output.diagnostics.is_empty());
            assert!(
                output
                    .modules
                    .iter()
                    .any(|module| module.kind == benitoite_core::modules::ModuleKind::Package)
            );
        }
    }
}

// 関門: 書式の誤った hash には、計算の失敗や不一致を重ねない。
// リンクの拒否が働く入力も使い、計算を省く契約を読み込みの結果で確かめる。
#[test]
fn malformed_hashes_do_not_trigger_hash_calculation() {
    for linked in [false, true] {
        let mut fs = MemFs::new(&[
            (
                "main.bnt",
                "dependency Words\npath \"deps/textkit\"\nhash \"\"\nend dependency\n",
            ),
            ("deps/textkit/package.bnt", CONFIG),
            ("deps/textkit/Z.bnt", ""),
        ]);
        if linked {
            fs.add_link("deps/textkit/ignored.txt", "Z.bnt");
        }
        let output = load_program(
            &EntrySpec {
                path: "/root/main.bnt".into(),
                display_name: "main.bnt".into(),
                root: "/root".into(),
                requested: "/root".into(),
                form: EntryForm::Project,
            },
            &[],
            &fs,
            &mut IdGen::new(),
        );
        assert_eq!(
            output
                .diagnostics
                .iter()
                .map(|diag| diag.code)
                .collect::<Vec<_>>(),
            [Some(DiagCode::E0906)]
        );
    }
}

// 関門: 編集中のロックの壊れたリンクがあっても、根と依存の import とハッシュ照合が通る。
// ハッシュ単体では届かない、RealFs の列挙からモジュールの探索への接続を確かめる。
#[cfg(unix)]
#[test]
fn editor_lock_links_do_not_block_imports_or_hashes() {
    use std::os::unix::fs::symlink;
    let temporary = benitoite_core::modules::test_support::Temporary::new();
    let dir = &temporary.0;
    std::fs::write(dir.join("A.bnt"), b"").unwrap();
    std::fs::create_dir(dir.join("Sub")).unwrap();
    symlink("missing", dir.join(".#A.bnt")).unwrap();
    // 編集中のロックが根と依存の双方にあっても、import とハッシュの照合は続けられる。
    std::fs::write(dir.join("Sub/package.bnt"), CONFIG).unwrap();
    std::fs::write(dir.join("Sub/Value.bnt"), b"").unwrap();
    symlink("missing", dir.join("Sub/.#Value.bnt")).unwrap();
    let hash = package_hash(&RealFs, &dir.join("Sub"), HashLimits::default()).unwrap();
    let main = format!(
        "dependency Library\npath \"Sub\"\nhash \"{hash}\"\nend dependency\nimport A\nimport Library.Value\n"
    );
    std::fs::write(dir.join("main.bnt"), main).unwrap();
    let output = load_program(
        &EntrySpec {
            path: dir.join("main.bnt"),
            display_name: "main.bnt".into(),
            root: dir.clone(),
            requested: dir.clone(),
            form: EntryForm::Project,
        },
        &[],
        &RealFs,
        &mut IdGen::new(),
    );
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    assert_eq!(
        output.modules.modules[0]
            .imports
            .iter()
            .filter(|link| link.target.is_some())
            .count(),
        2
    );
}

#[cfg(unix)]
#[test]
fn real_files_reject_links_and_non_regular_files() {
    use std::os::unix::fs::symlink;
    let temporary = benitoite_core::modules::test_support::Temporary::new();
    let dir = &temporary.0;
    std::fs::write(dir.join("A.bnt"), b"").unwrap();
    std::fs::create_dir(dir.join("Sub")).unwrap();
    let original = package_hash(&RealFs, dir, HashLimits::default()).unwrap();
    for (name, target) in [
        ("Link.bnt", "A.bnt"),
        ("ignored.txt", "A.bnt"),
        ("Directory", "Sub"),
        ("Broken.bnt", "missing"),
    ] {
        symlink(target, dir.join(name)).unwrap();
        assert!(matches!(
            package_hash(&RealFs, dir, HashLimits::default()),
            Err(HashError::Symlink { .. })
        ));
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    symlink("missing", dir.join(".#A.bnt")).unwrap();
    assert_eq!(
        package_hash(&RealFs, dir, HashLimits::default()).unwrap(),
        original
    );
    assert!(
        std::process::Command::new("mkfifo")
            .arg(dir.join("Pipe.bnt"))
            .status()
            .unwrap()
            .success()
    );
    assert!(matches!(
        package_hash(&RealFs, dir, HashLimits::default()),
        Err(HashError::Read { .. })
    ));
}
