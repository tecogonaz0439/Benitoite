//! 名前解決の出力を束縛の番号から逆に引く表（設計書 02-04「Storing standard library source」）。
//!
//! 名前解決の出力は、完全名から束縛への表（`stdlib_names`）と、束縛から種類への表（`bindings`）を持つ。
//! 型検査は、直接の呼び出しや構築子のたびに、束縛から標準の完全名を、構築子から判定子を引く。
//! 表の全件を値で走査すると、標準ライブラリの全本体の検査で呼び出しの数と表の大きさの積に比例するので、
//! 型検査の入口で一度だけ逆の表を作る。表は読み取り専用であり、作った後の名前解決の出力の変更を映さない。

use std::collections::BTreeMap;

use crate::base::{BindingId, BindingMap};
use crate::resolve::{BindingKind, ResolveOutput};

/// 名前解決の出力と、その逆引きの表の組。
pub(super) struct ResolvedIndex<'a> {
    /// 逆に引く元の名前解決の出力。
    pub output: &'a ResolveOutput,
    /// 束縛 → その束縛を指す標準の完全名の列。`stdlib_names` の反復の順（完全名の昇順）に並べる。
    standard_names: BTreeMap<BindingId, Vec<&'a str>>,
    /// 構築子 → 判定子。同じ構築子の判定子が複数あれば、束縛の番号の最も小さいものを残す。
    testers: BindingMap<BindingId>,
    /// 標準の `raise` の束縛。式ごとに有無を確かめるので、完全名で一度だけ引く。
    failure_raise: Option<BindingId>,
}

impl<'a> ResolvedIndex<'a> {
    /// 名前解決の出力から逆引きの表を作る。
    pub(super) fn new(output: &'a ResolveOutput) -> Self {
        let mut standard_names: BTreeMap<BindingId, Vec<&'a str>> = BTreeMap::new();
        // 列は完全名の昇順に積む。`standard_name` は列の先頭（昇順で最初の名前）を使い、
        // `measure_of` は昇順で最初の measure の名前を使うので、この順が要る。
        for (name, id) in &output.stdlib_names {
            standard_names.entry(*id).or_default().push(name.as_str());
        }
        let mut testers = BindingMap::default();
        // 一つの構築子に判定子が複数あれば、番号の最も小さい判定子を使う。
        for (id, binding) in output.bindings.iter() {
            if let BindingKind::Tester { constructor } = binding.kind
                && testers.get(constructor).is_none()
            {
                testers.insert(constructor, id);
            }
        }
        Self {
            output,
            standard_names,
            testers,
            failure_raise: output.stdlib("Benitoite.Failure.raise"),
        }
    }

    /// 束縛を指す標準の完全名のうち、昇順で最初のもの。標準の宣言でなければ `None`。
    pub(super) fn standard_name(&self, binding: BindingId) -> Option<&'a str> {
        self.standard_names(binding).first().copied()
    }

    /// 束縛を指す標準の完全名のすべて（昇順）。標準の宣言でなければ空。
    pub(super) fn standard_names(&self, binding: BindingId) -> &[&'a str] {
        self.standard_names.get(&binding).map_or(&[], Vec::as_slice)
    }

    /// 標準の `raise` の束縛。標準ライブラリを読んでいなければ `None`。
    pub(super) fn failure_raise(&self) -> Option<BindingId> {
        self.failure_raise
    }

    /// 構築子の判定子。判定子を持たない構築子は `None`。
    pub(super) fn tester(&self, constructor: BindingId) -> Option<BindingId> {
        self.testers.get(constructor).copied()
    }
}
