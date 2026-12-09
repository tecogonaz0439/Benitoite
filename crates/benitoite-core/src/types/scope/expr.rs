//! 起点を保持した一原子の被覆と、実行ごとに固定した環境による解決。
//!
//! BenitoiteFormal の `Benitoite/Release/Refinement/{ScopeSyntax,PathResolution,Atoms}.lean`
//! の定義に従う。静的な被覆に実行環境を渡さず、異なる起点の契約を同一視しない。

use super::{InvalidScope, Kind, Path, PathKind, PathPattern, Range, Target};

/// 相対形の起点。Lean の `PathBase` に対応する。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PathBase {
    Root,
    Cwd,
    Home,
    Work,
    Tmp,
}

/// 絶対形の原子・起点からのパスの条件・secrets の一覧。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RangeExpr {
    Absolute(Range),
    Based(PathBase, PathPattern),
    Secrets,
}

/// 実行ごとに一度解決して固定した基準。全ての語は根からの要素列である。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathEnv {
    root: Path,
    cwd: Path,
    home: Option<Path>,
    work: Option<Path>,
    tmp: Option<Path>,
    /// Lean の `PathEnv.secrets` と同じく、未指定と明示の空一覧を区別する。
    secrets: Option<Vec<PathPattern>>,
}

/// 入口から到達する既知の契約が要求する基準（Lean の `PathEnv.Required`）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RequiredBases {
    pub bases: std::collections::BTreeSet<PathBase>,
    pub secrets: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingBase {
    Base(PathBase),
    Secrets,
}

impl RequiredBases {
    /// 有効な σ が必要な基準を全て束縛しているか（Lean の `PathEnv.Ready`）。
    pub fn ready(&self, env: &PathEnv) -> Result<(), MissingBase> {
        for base in &self.bases {
            if env.lookup(*base).is_none() {
                return Err(MissingBase::Base(*base));
            }
        }
        if self.secrets && env.secrets().is_none() {
            return Err(MissingBase::Secrets);
        }
        Ok(())
    }
}

/// At の対象の入力。Lean の `TargetInput` に対応する。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetInput {
    Absolute(Target),
    /// cwd からの要素列。`.` は空列である。
    RelativePath(Vec<String>),
    /// home からの要素列。`~` は空列である。
    HomePath(Vec<String>),
}

impl RangeExpr {
    /// 全ての範囲の式を覆う Top。
    pub const TOP: RangeExpr = RangeExpr::Absolute(Range::Top);

    /// Lean の `RangeExpr.FitsKind`。起点付きと secrets はパスだけを表す。
    pub fn fits_kind(&self, kind: Kind) -> bool {
        match self {
            Self::Absolute(range) => range.fits_kind(kind),
            Self::Based(..) | Self::Secrets => kind == Kind::Path,
        }
    }

    /// Lean の `RangeExpr.base?`。
    pub fn base(&self) -> Option<PathBase> {
        match self {
            Self::Based(base, _) => Some(*base),
            Self::Absolute(_) | Self::Secrets => None,
        }
    }

    /// Lean の `RangeExpr.Covers`。外側を self とし、起点は名前で比較する。
    pub fn covers(&self, inner: &RangeExpr) -> bool {
        match (self, inner) {
            (Self::Absolute(Range::Top), _) => true,
            (Self::Absolute(outer), Self::Absolute(inner)) => outer.covers(inner),
            (Self::Based(base, outer), Self::Based(other, inner)) => {
                base == other && outer.covers(inner)
            }
            (Self::Secrets, Self::Secrets) => true,
            _ => false,
        }
    }

    /// Lean の `RangeExpr.resolve`。未束縛は空一覧に変換せず None のまま返す。
    pub fn resolve(&self, env: &PathEnv) -> Option<Vec<Range>> {
        match self {
            Self::Absolute(range) => Some(vec![range.clone()]),
            Self::Based(base, pattern) => env
                .lookup(*base)
                .map(|path| vec![Range::Path(pattern.at_base(path))]),
            Self::Secrets => env
                .secrets()
                .map(|patterns| patterns.iter().cloned().map(Range::Path).collect()),
        }
    }

    /// 原子の名前に続ける表示。root を含め、起点を明示して契約の区別を保つ。
    pub fn suffix(&self) -> String {
        let text = match self {
            Self::Absolute(range) => return range.suffix(),
            Self::Based(base, pattern) => {
                let base = match base {
                    PathBase::Root => "root",
                    PathBase::Cwd => "cwd",
                    PathBase::Home => "home",
                    PathBase::Work => "work",
                    PathBase::Tmp => "tmp",
                };
                let mut text = format!("{{{base}}}");
                for part in pattern.stem().parts() {
                    text.push('/');
                    text.push_str(part);
                }
                if pattern.kind() == PathKind::Tree {
                    text.push_str("/**");
                }
                text
            }
            Self::Secrets => "{secrets}".to_owned(),
        };
        format!("[{}]", crate::base::literal::quoted(text.chars(), '"'))
    }
}

impl PathEnv {
    /// Lean の `PathEnv.Valid` の全ての語と secrets の条件を検査する。
    pub fn new(
        root: Path,
        cwd: Path,
        home: Option<Path>,
        work: Option<Path>,
        tmp: Option<Path>,
        secrets: Option<Vec<PathPattern>>,
    ) -> Result<PathEnv, InvalidScope> {
        for path in [&root, &cwd]
            .into_iter()
            .chain(&home)
            .chain(&work)
            .chain(&tmp)
        {
            Path::from_parts(path.parts().to_vec())?;
        }
        if let Some(patterns) = &secrets {
            for pattern in patterns {
                let stem = Path::from_parts(pattern.stem().parts().to_vec())
                    .map_err(|_| InvalidScope::PathPattern)?;
                PathPattern::new(pattern.kind(), stem)?;
            }
        }
        Ok(Self {
            root,
            cwd,
            home,
            work,
            tmp,
            secrets,
        })
    }

    /// Lean の `PathEnv.lookup`。
    pub fn lookup(&self, base: PathBase) -> Option<&Path> {
        match base {
            PathBase::Root => Some(&self.root),
            PathBase::Cwd => Some(&self.cwd),
            PathBase::Home => self.home.as_ref(),
            PathBase::Work => self.work.as_ref(),
            PathBase::Tmp => self.tmp.as_ref(),
        }
    }

    /// 未指定と明示の空一覧を区別した secrets の絶対形の条件。
    pub fn secrets(&self) -> Option<&[PathPattern]> {
        self.secrets.as_deref()
    }
}

impl TargetInput {
    /// Lean の `TargetInput.resolve`。home の未束縛は None として保持する
    /// （設計書 02-09「Fixing path bases and preparing execution」）。
    pub fn resolve(&self, env: &PathEnv) -> Option<Target> {
        match self {
            Self::Absolute(target) => Some(target.clone()),
            Self::RelativePath(parts) => Some(Target::Path(env.cwd.join(parts))),
            Self::HomePath(parts) => env.home.as_ref().map(|home| Target::Path(home.join(parts))),
        }
    }

    /// Lean の `TargetInput.base?`。
    pub fn base(&self) -> Option<PathBase> {
        match self {
            Self::Absolute(_) => None,
            Self::RelativePath(_) => Some(PathBase::Cwd),
            Self::HomePath(_) => Some(PathBase::Home),
        }
    }
}

/// Lean の `SnapshotMem`。PathEnv の整形式性は非公開の欄と構築時の検査で保つ。
pub fn snapshot_member(
    env: Option<&PathEnv>,
    kind: Kind,
    range: &RangeExpr,
    target: &Target,
) -> bool {
    match env {
        None => match range {
            RangeExpr::Absolute(range) => range.matches_kind(kind, target),
            RangeExpr::Based(..) | RangeExpr::Secrets => false,
        },
        Some(env) => {
            target.kind() == kind
                && range
                    .resolve(env)
                    .is_some_and(|ranges| ranges.iter().any(|range| range.matches(target)))
        }
    }
}

#[cfg(test)]
mod tests;
