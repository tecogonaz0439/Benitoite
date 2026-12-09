//! 新しい公開 API を Lean の独立した期待値で確かめる。

use super::*;
use crate::types::scope::{Endpoint, HostPattern, HostTarget, Port};

const BASES: [PathBase; 5] = [
    PathBase::Root,
    PathBase::Cwd,
    PathBase::Home,
    PathBase::Work,
    PathBase::Tmp,
];

fn based(base: PathBase, pattern: &str) -> Result<RangeExpr, InvalidScope> {
    Ok(RangeExpr::Based(base, PathPattern::parse(pattern)?))
}

fn absolute(pattern: &str) -> Result<RangeExpr, InvalidScope> {
    Ok(RangeExpr::Absolute(Range::Path(PathPattern::parse(
        pattern,
    )?)))
}

fn env(bind_optional: bool, secrets: Option<Vec<PathPattern>>) -> Result<PathEnv, InvalidScope> {
    PathEnv::new(
        Path::parse("/sandbox")?,
        Path::parse("/sandbox/project")?,
        Some(Path::parse("/users/reader")?),
        bind_optional.then(|| Path::parse("/work")).transpose()?,
        bind_optional.then(|| Path::parse("/tmp")).transpose()?,
        secrets,
    )
}

#[test]
fn home_may_be_unbound() -> Result<(), InvalidScope> {
    use crate::types::scope::text::{parse_pattern_text, parse_target_text};

    let env = PathEnv::new(
        Path::parse("/sandbox")?,
        Path::parse("/sandbox/project")?,
        None,
        None,
        None,
        None,
    )?;
    assert_eq!(env.lookup(PathBase::Home), None);
    assert_eq!(env.lookup(PathBase::Root), Some(&Path::parse("/sandbox")?));
    assert_eq!(
        env.lookup(PathBase::Cwd),
        Some(&Path::parse("/sandbox/project")?)
    );
    for (text, base, expected) in [
        // RangeExpr.resolve.based / resolveSnapshot: home が未束縛なら解決できない。
        ("{home}", PathBase::Home, None),
        // RangeExpr.resolve.based / resolveSnapshot: 接尾辞でも未束縛を保つ。
        ("{home}/notes/**", PathBase::Home, None),
        // RangeExpr.resolve.based / resolveSnapshot: ~ も home を参照する。
        ("~", PathBase::Home, None),
        // RangeExpr.resolve.based / resolveSnapshot: ~ の接尾辞でも未束縛を保つ。
        ("~/notes/**", PathBase::Home, None),
        // RangeExpr.resolve.based / PathEnv.lookup.root: root は束縛を保つ。
        (
            "{root}/notes",
            PathBase::Root,
            Some(vec![Range::Path(PathPattern::parse("/sandbox/notes")?)]),
        ),
        // RangeExpr.resolve.based / PathEnv.lookup.cwd: cwd は束縛を保つ。
        (
            "{cwd}/notes",
            PathBase::Cwd,
            Some(vec![Range::Path(PathPattern::parse(
                "/sandbox/project/notes",
            )?)]),
        ),
    ] {
        let range = parse_pattern_text(Kind::Path, text).ok_or(InvalidScope::PathPattern)?;
        assert_eq!(range.base(), Some(base), "{text}");
        assert_eq!(range.resolve(&env), expected, "{text}");
        if expected.is_none() {
            // SnapshotMem.some / RangeExpr.Mem: 未束縛を空一覧や別の起点で受けない。
            for path in ["/notes/a", "/sandbox/project/notes/a"] {
                assert!(
                    !snapshot_member(
                        Some(&env),
                        Kind::Path,
                        &range,
                        &Target::Path(Path::parse(path)?)
                    ),
                    "{text}: {path}"
                );
            }
        }
    }
    for (text, expected) in [
        // resolveTargetSnapshot / TargetInput.resolve.homePath: home が未束縛なら絶対形の対象に変換しない。
        ("~", None),
        // resolveTargetSnapshot / TargetInput.resolve.homePath: 子の要素も代用しない。
        ("~/notes", None),
        // TargetInput.resolve.relativePath: cwd は束縛されたまま。
        (".", Some(Target::Path(Path::parse("/sandbox/project")?))),
        // TargetInput.resolve.relativePath: home 以外の相対形も解決する。
        (
            "notes",
            Some(Target::Path(Path::parse("/sandbox/project/notes")?)),
        ),
        // TargetInput.resolve.absolute: 絶対形は home に依存しない。
        ("/notes", Some(Target::Path(Path::parse("/notes")?))),
    ] {
        let input = parse_target_text(Kind::Path, text).ok_or(InvalidScope::Path)?;
        assert_eq!(input.resolve(&env), expected, "{text}");
    }
    Ok(())
}

#[test]
fn covers_follows_lean_range_expr_covers() -> Result<(), InvalidScope> {
    let root_tree = based(PathBase::Root, "/data/**")?;
    let root_exact = based(PathBase::Root, "/data/a")?;
    let cwd_tree = based(PathBase::Cwd, "/data/**")?;
    let cwd_exact = based(PathBase::Cwd, "/data/a")?;
    let home_tree = based(PathBase::Home, "/data/**")?;
    let abs_tree = absolute("/data/**")?;
    let abs_exact = absolute("/data/a")?;
    let host = RangeExpr::Absolute(Range::Host(HostPattern::parse("example.com")?));
    for (name, outer, inner, expected) in [
        // RangeExpr.top_covers: 起点付き。
        ("top_based", &RangeExpr::TOP, &root_tree, true),
        // RangeExpr.top_covers: secrets。
        ("top_secrets", &RangeExpr::TOP, &RangeExpr::Secrets, true),
        // RangeExpr.top_covers: 絶対形。
        ("top_absolute", &RangeExpr::TOP, &abs_tree, true),
        // RangeExpr.covers_absolute: 木が exact を覆う。
        ("absolute_tree_exact", &abs_tree, &abs_exact, true),
        // RangeExpr.covers_absolute: exact は木を覆わない。
        ("absolute_exact_tree", &abs_exact, &abs_tree, false),
        // RangeExpr.Covers の absolute/absolute: 種類をまたがない。
        ("absolute_path_host", &abs_tree, &host, false),
        // RangeExpr.Covers の based/based: 同じ起点の木が exact を覆う。
        ("same_base_tree_exact", &root_tree, &root_exact, true),
        // RangeExpr.Covers の based/based: 同じ起点でも exact は木を覆わない。
        ("same_base_exact_tree", &root_exact, &root_tree, false),
        // RangeExpr.Covers の based/based: root と cwd は同じ幹でも異なる。
        ("root_cwd_tree", &root_tree, &cwd_tree, false),
        // RangeExpr.Covers の based/based: 木と exact でも起点の一致を要求する。
        ("root_cwd_exact", &root_tree, &cwd_exact, false),
        // RangeExpr.Covers の based/based: home と root。
        ("home_root", &home_tree, &root_tree, false),
        // RangeExpr.Covers の based/based: root と home。
        ("root_home", &root_tree, &home_tree, false),
        // RangeExpr.Covers の secrets/secrets。
        (
            "secrets_secrets",
            &RangeExpr::Secrets,
            &RangeExpr::Secrets,
            true,
        ),
        // RangeExpr.Covers の残りの腕: secrets と起点付き。
        ("secrets_based", &RangeExpr::Secrets, &root_tree, false),
        // RangeExpr.Covers の残りの腕: 起点付きと secrets。
        ("based_secrets", &root_tree, &RangeExpr::Secrets, false),
        // RangeExpr.Covers の残りの腕: 絶対形と起点付き。
        ("absolute_based", &abs_tree, &root_tree, false),
        // RangeExpr.Covers の残りの腕: 起点付きと絶対形。
        ("based_absolute", &root_tree, &abs_exact, false),
        // RangeExpr.covers_top_iff: 起点付きは Top を覆わない。
        ("based_top", &root_tree, &RangeExpr::TOP, false),
        // RangeExpr.covers_top_iff: secrets は Top を覆わない。
        ("secrets_top", &RangeExpr::Secrets, &RangeExpr::TOP, false),
        // RangeExpr.covers_top_iff: 絶対形の木も Top を覆わない。
        ("absolute_top", &abs_tree, &RangeExpr::TOP, false),
    ] {
        assert_eq!(outer.covers(inner), expected, "{name}");
    }
    Ok(())
}

#[test]
fn covers_never_crosses_bases() -> Result<(), InvalidScope> {
    // RangeExpr.Covers の based/based。比較する起点の全25順序対。同じ起点の組でだけ被覆が成り立つ。
    for outer in BASES {
        for inner in BASES {
            assert_eq!(
                based(outer, "/data/**")?.covers(&based(inner, "/data/**")?),
                outer == inner,
                "{outer:?} -> {inner:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn covers_is_reflexive_and_transitive() -> Result<(), InvalidScope> {
    let mut ranges = vec![
        RangeExpr::TOP,
        RangeExpr::Secrets,
        RangeExpr::Absolute(Range::Host(HostPattern::parse("**.example.com")?)),
        RangeExpr::Absolute(Range::Host(HostPattern::parse("a.example.com")?)),
    ];
    for pattern in ["/**", "/data/**", "/data/a", "/other"] {
        ranges.push(absolute(pattern)?);
        for base in BASES {
            ranges.push(based(base, pattern)?);
        }
    }
    for a in &ranges {
        // RangeExpr.Covers.refl。
        assert!(a.covers(a), "{a:?}");
        // RangeExpr.covers_top_iff。
        assert_eq!(a.covers(&RangeExpr::TOP), a == &RangeExpr::TOP);
        for b in &ranges {
            for c in &ranges {
                // RangeExpr.Covers.trans。受理する前提と拒否する前提の全組を含む。
                if a.covers(b) && b.covers(c) {
                    assert!(a.covers(c), "{a:?} -> {b:?} -> {c:?}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn resolve_follows_lean() -> Result<(), InvalidScope> {
    let bound = env(
        true,
        Some(vec![
            PathPattern::parse("/private/**")?,
            PathPattern::parse("/key")?,
        ]),
    )?;
    let missing = env(false, None)?;
    let empty = env(false, Some(vec![]))?;
    for (name, range, env, expected) in [
        // RangeExpr.resolve の absolute: 環境に依存しない。
        (
            "absolute",
            absolute("/data/a")?,
            &missing,
            Some(vec![Range::Path(PathPattern::parse("/data/a")?)]),
        ),
        // RangeExpr.resolve の absolute: Top も単一原子のまま。
        ("top", RangeExpr::TOP, &missing, Some(vec![Range::Top])),
        // RangeExpr.resolve の based / PathEnv.lookup.root / PathPattern.atBase.tree。
        (
            "root_tree",
            based(PathBase::Root, "/data/**")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse("/sandbox/data/**")?)]),
        ),
        // RangeExpr.resolve の based / PathEnv.lookup.cwd / PathPattern.atBase.exact。
        (
            "cwd_exact",
            based(PathBase::Cwd, "/data/a")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse(
                "/sandbox/project/data/a",
            )?)]),
        ),
        // RangeExpr.resolve の based / PathEnv.lookup.home。
        (
            "home",
            based(PathBase::Home, "/notes/**")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse(
                "/users/reader/notes/**",
            )?)]),
        ),
        // RangeExpr.resolve の based / PathEnv.lookup.work の some。
        (
            "work",
            based(PathBase::Work, "/out")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse("/work/out")?)]),
        ),
        // RangeExpr.resolve の based / PathEnv.lookup.tmp の some。
        (
            "tmp",
            based(PathBase::Tmp, "/cache/**")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse("/tmp/cache/**")?)]),
        ),
        // PathPattern.atBase.exact: 空の幹でも起点を保つ。
        (
            "empty_stem_exact",
            based(PathBase::Cwd, "/")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse("/sandbox/project")?)]),
        ),
        // PathPattern.atBase.tree: 空の幹でも木の種類を保つ。
        (
            "empty_stem_tree",
            based(PathBase::Cwd, "/**")?,
            &bound,
            Some(vec![Range::Path(PathPattern::parse(
                "/sandbox/project/**",
            )?)]),
        ),
        // RangeExpr.resolve の based / PathEnv.lookup.work の none。
        (
            "work_unbound",
            based(PathBase::Work, "/out")?,
            &missing,
            None,
        ),
        // RangeExpr.resolve の based / PathEnv.lookup.tmp の none。
        (
            "tmp_unbound",
            based(PathBase::Tmp, "/cache/**")?,
            &missing,
            None,
        ),
        // RangeExpr.resolve の secrets: 未指定。
        ("secrets_unbound", RangeExpr::Secrets, &missing, None),
        // RangeExpr.resolve の secrets: 明示の空一覧。
        ("secrets_empty", RangeExpr::Secrets, &empty, Some(vec![])),
        // RangeExpr.resolve の secrets: 一覧の全条件を絶対形にする。
        (
            "secrets_bound",
            RangeExpr::Secrets,
            &bound,
            Some(vec![
                Range::Path(PathPattern::parse("/private/**")?),
                Range::Path(PathPattern::parse("/key")?),
            ]),
        ),
    ] {
        assert_eq!(range.resolve(env), expected, "{name}");
    }
    for (input, expected) in [
        // TargetInput.resolve.absolute。
        (
            TargetInput::Absolute(Target::Path(Path::parse("/absolute")?)),
            Target::Path(Path::parse("/absolute")?),
        ),
        // TargetInput.resolve.relativePath: 空列は cwd。
        (
            TargetInput::RelativePath(vec![]),
            Target::Path(Path::parse("/sandbox/project")?),
        ),
        // TargetInput.resolve.relativePath: 要素の順を保つ。
        (
            TargetInput::RelativePath(vec!["data".into(), "a".into()]),
            Target::Path(Path::parse("/sandbox/project/data/a")?),
        ),
        // TargetInput.resolve.homePath: 空列は home。
        (
            TargetInput::HomePath(vec![]),
            Target::Path(Path::parse("/users/reader")?),
        ),
        // TargetInput.resolve.homePath。
        (
            TargetInput::HomePath(vec!["notes".into()]),
            Target::Path(Path::parse("/users/reader/notes")?),
        ),
        // TargetInput.resolve.absolute: パス以外もそのまま。
        (
            TargetInput::Absolute(Target::Host(HostTarget::parse("example.com")?)),
            Target::Host(HostTarget::parse("example.com")?),
        ),
    ] {
        assert_eq!(input.resolve(&bound), Some(expected), "{input:?}");
    }
    Ok(())
}

#[test]
fn snapshot_member_without_env_accepts_only_absolute() -> Result<(), InvalidScope> {
    let path = Target::Path(Path::parse("/data/a")?);
    let host = Target::Host(HostTarget::parse("example.com")?);
    for (name, kind, range, target, expected) in [
        // SnapshotMem.none / absolute / Range.MemK: パスの所属。
        (
            "absolute_path",
            Kind::Path,
            absolute("/data/**")?,
            &path,
            true,
        ),
        // SnapshotMem.none / absolute / Range.MemK: 幹の外。
        ("outside", Kind::Path, absolute("/other/**")?, &path, false),
        // SnapshotMem.none / absolute / Range.MemK: ホストの所属。
        (
            "absolute_host",
            Kind::Host,
            RangeExpr::Absolute(Range::Host(HostPattern::parse("example.com")?)),
            &host,
            true,
        ),
        // SnapshotMem.none / absolute / Range.MemK: Top。
        ("top", Kind::Path, RangeExpr::TOP, &path, true),
        // SnapshotMem.none / absolute / Range.MemK: Top でも種類を検査する。
        ("top_wrong_kind", Kind::Host, RangeExpr::TOP, &path, false),
        // SnapshotMem.none の残りの腕: 起点付きは所属を持たない。
        (
            "based",
            Kind::Path,
            based(PathBase::Root, "/data/**")?,
            &path,
            false,
        ),
        // SnapshotMem.none の残りの腕: secrets は所属を持たない。
        ("secrets", Kind::Path, RangeExpr::Secrets, &path, false),
    ] {
        assert_eq!(
            snapshot_member(None, kind, &range, target),
            expected,
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn snapshot_member_with_env_follows_lean() -> Result<(), InvalidScope> {
    let bound = env(
        true,
        Some(vec![
            PathPattern::parse("/private/**")?,
            PathPattern::parse("/key")?,
        ]),
    )?;
    let missing = env(false, None)?;
    let empty = env(false, Some(vec![]))?;
    for (name, env, kind, range, path, expected) in [
        // SnapshotMem.some / RangeExpr.Mem: 解決後の所属。
        (
            "based_member",
            &bound,
            Kind::Path,
            based(PathBase::Cwd, "/data/**")?,
            "/sandbox/project/data/a",
            true,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 解決前の幹では受けない。
        (
            "unresolved_stem",
            &bound,
            Kind::Path,
            based(PathBase::Cwd, "/data/**")?,
            "/data/a",
            false,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 対象の種類を要求する。
        (
            "wrong_kind",
            &bound,
            Kind::Host,
            based(PathBase::Cwd, "/data/**")?,
            "/sandbox/project/data/a",
            false,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 未束縛は偽。
        (
            "unbound",
            &missing,
            Kind::Path,
            based(PathBase::Work, "/**")?,
            "/work/a",
            false,
        ),
        // SnapshotMem.some / RangeExpr.Mem: secrets の未指定は偽。
        (
            "secrets_unbound",
            &missing,
            Kind::Path,
            RangeExpr::Secrets,
            "/key",
            false,
        ),
        // SnapshotMem.some / RangeExpr.Mem: secrets の空一覧は偽。
        (
            "secrets_empty",
            &empty,
            Kind::Path,
            RangeExpr::Secrets,
            "/key",
            false,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 一覧の先頭の条件。
        (
            "secrets_tree",
            &bound,
            Kind::Path,
            RangeExpr::Secrets,
            "/private/a",
            true,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 一覧の二番目の条件。
        (
            "secrets_exact",
            &bound,
            Kind::Path,
            RangeExpr::Secrets,
            "/key",
            true,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 一覧の全条件の外。
        (
            "secrets_outside",
            &bound,
            Kind::Path,
            RangeExpr::Secrets,
            "/other",
            false,
        ),
        // SnapshotMem.some / RangeExpr.Mem: 絶対形もそのまま検査する。
        (
            "absolute",
            &bound,
            Kind::Path,
            absolute("/data/**")?,
            "/data/a",
            true,
        ),
        // SnapshotMem.some / RangeExpr.Mem: Top でも種類を検査する。
        (
            "top_wrong_kind",
            &bound,
            Kind::Host,
            RangeExpr::TOP,
            "/data/a",
            false,
        ),
    ] {
        let target = Target::Path(Path::parse(path)?);
        assert_eq!(
            snapshot_member(Some(env), kind, &range, &target),
            expected,
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn path_env_rejects_invalid_words() -> Result<(), InvalidScope> {
    // PathEnv.Valid / PathWordWF: 根と通常の要素、対象の * は受ける。
    assert_eq!(Path::from_parts(vec![])?, Path::parse("/")?);
    assert_eq!(
        Path::from_parts(vec!["日本語".into(), "*".into()])?,
        Path::parse("/日本語/*")?
    );
    assert!(
        PathEnv::new(
            Path::parse("/*")?,
            Path::parse("/")?,
            Some(Path::parse("/home")?),
            None,
            None,
            Some(vec![PathPattern::parse("/**")?])
        )
        .is_ok()
    );
    for word in ["", ".", "..", "a/b", "a\\b", "a\0b"] {
        // PathWordWF / PathPartWF: 空・点・区切り・逆斜線・NUL を全て拒否する。
        assert_eq!(
            Path::from_parts(vec![word.to_owned()]),
            Err(InvalidScope::Path),
            "{word:?}"
        );
        // PathEnv.Valid: root・cwd・home・work・tmp の各条件を独立に検査する。
        for base in BASES {
            let path = |slot| {
                if slot == base {
                    Path(vec![word.to_owned()])
                } else {
                    Path(vec![])
                }
            };
            assert_eq!(
                PathEnv::new(
                    path(PathBase::Root),
                    path(PathBase::Cwd),
                    Some(path(PathBase::Home)),
                    Some(path(PathBase::Work)),
                    Some(path(PathBase::Tmp)),
                    None
                ),
                Err(InvalidScope::Path),
                "{base:?}: {word:?}"
            );
        }
    }
    for word in ["", ".", "..", "a/b", "a\\b", "a\0b", "a*b"] {
        for kind in [PathKind::Exact, PathKind::Tree] {
            // PathEnv.Valid / PathPattern.WF: secrets の両種類で不正な幹を拒否する。
            let invalid = PathPattern {
                kind,
                stem: Path(vec![word.to_owned()]),
            };
            assert_eq!(
                env(false, Some(vec![PathPattern::parse("/valid")?, invalid])),
                Err(InvalidScope::PathPattern),
                "{kind:?}: {word:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn expression_kinds_and_bases_follow_lean() -> Result<(), InvalidScope> {
    for (range, base, accepted) in [
        // RangeExpr.FitsKind.absolute / base? の残りの腕。
        (absolute("/data/**")?, None, vec![Kind::Path]),
        // RangeExpr.FitsKind.absolute: Top は全種類。
        (
            RangeExpr::TOP,
            None,
            vec![Kind::Path, Kind::Host, Kind::Endpoint],
        ),
        // RangeExpr.FitsKind.absolute: ホスト。
        (
            RangeExpr::Absolute(Range::Host(HostPattern::parse("example.com")?)),
            None,
            vec![Kind::Host],
        ),
        // RangeExpr.FitsKind.based / base?.based。
        (
            based(PathBase::Root, "/data/**")?,
            Some(PathBase::Root),
            vec![Kind::Path],
        ),
        // RangeExpr.FitsKind.secrets / base? の残りの腕。
        (RangeExpr::Secrets, None, vec![Kind::Path]),
    ] {
        assert_eq!(range.base(), base);
        for kind in [Kind::Path, Kind::Host, Kind::Endpoint] {
            assert_eq!(
                range.fits_kind(kind),
                accepted.contains(&kind),
                "{range:?}: {kind:?}"
            );
        }
    }
    for (input, expected) in [
        // TargetInput.base?.absolute。
        (
            TargetInput::Absolute(Target::Endpoint(Endpoint {
                host: HostTarget::parse("example.com")?,
                port: Port::new(443),
            })),
            None,
        ),
        // TargetInput.base?.relativePath。
        (TargetInput::RelativePath(vec![]), Some(PathBase::Cwd)),
        // TargetInput.base?.homePath。
        (TargetInput::HomePath(vec![]), Some(PathBase::Home)),
    ] {
        assert_eq!(input.base(), expected);
    }
    Ok(())
}

#[test]
fn suffix_keeps_bases_and_quotes_language_literals() -> Result<(), InvalidScope> {
    for (range, expected) in [
        (RangeExpr::TOP, ""),
        (absolute("/data/**")?, r#"["/data/**"]"#),
        (based(PathBase::Root, "/data/**")?, r#"["{root}/data/**"]"#),
        (based(PathBase::Cwd, "/data/a")?, r#"["{cwd}/data/a"]"#),
        (based(PathBase::Home, "/")?, r#"["{home}"]"#),
        (based(PathBase::Work, "/**")?, r#"["{work}/**"]"#),
        (based(PathBase::Tmp, "/cache")?, r#"["{tmp}/cache"]"#),
        (RangeExpr::Secrets, r#"["{secrets}"]"#),
        (
            based(PathBase::Cwd, "/${name}/\"quoted\"/\n")?,
            r#"["{cwd}/\${name}/\"quoted\"/\n"]"#,
        ),
    ] {
        assert_eq!(range.suffix(), expected, "{range:?}");
    }
    assert_ne!(
        based(PathBase::Root, "/data/**")?.suffix(),
        absolute("/data/**")?.suffix()
    );
    Ok(())
}
