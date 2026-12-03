# 静的な被覆の呼び出し元

2026-11-17。基準 B_WORK は `49c7138d165228674279e7217fa77e7bb2283825`。R30.12 の変更後のソースを [R10b の固定署名の第14節](../../r10b/signatures.md) の表と照合した。下表のパスは `<repo>/crates/benitoite/src/` からの相対パスである。

## 一致を確かめる集合

```sh
git grep -n '\.covers(\|open_effects_covered' -- crates/benitoite/src
rg -n '\.covers\(|open_effects_covered' crates/benitoite/src
```

いずれも56行である。表の `C01`〜`C56` は一入力行に一行ずつ対応する。元の式に一致した宣言・コメント・試験も省かない。これらは実際の呼び出しとは区別して記す。境界専用の `covers_at_clause_boundary` はこの正規表現には入らないため、境界の三箇所を後の表で別に照合する。

通常の被覆では、固定添字どうしを `RangeExpr::covers` へ渡す。起点付きは同じ起点名でパスの条件を覆う場合だけ通す。絶対形と起点付き、異なる起点、secrets と他の具体的な範囲は互いに覆わない。Top は閉じた式を覆い、通常の比較では宣言した範囲変数と節の剛な範囲変数を覆わない。secrets 同士は覆う。これらの比較に σ を渡す経路はない。

## 全56行の照合

| ID | 場所 | 一致したコード・文 | R10b の分類と起点付きの意味 |
|---|---|---|---|
| C01 | [builtins/funcs/http_client/checked_request.rs:334](../../../../../crates/benitoite/src/builtins/funcs/http_client/checked_request.rs#L334) | `&#124;&#124; !destination.covers(source)` | 通常（endpoint の実行）。Absolute 限定と種類・被覆の検査を保つ。起点付きは既存の Stop::Internal。 |
| C02 | [builtins/funcs/scope.rs:151](../../../../../crates/benitoite/src/builtins/funcs/scope.rs#L151) | `&#124;&#124; !destination.covers(source)` | 通常（path の実行）。Path の種類を二つとも確かめ、式のまま行き先が元を覆うことを要求する。成功時も同じ不透明値。 |
| C03 | [ir/check.rs:238](../../../../../crates/benitoite/src/ir/check.rs#L238) | `&& a.ret == b.ret && b.effects.covers(&a.effects)))` | 通常（IR の関数型または効果）。境界用の clause_effects とは別。既知の起点を式のまま比べる。 |
| C04 | [ir/check.rs:311](../../../../../crates/benitoite/src/ir/check.rs#L311) | `&#124;&#124; !expected.covers(actual)` | 通常（IR の関数型または効果）。境界用の clause_effects とは別。既知の起点を式のまま比べる。 |
| C05 | [typeck/context.rs:920](../../../../../crates/benitoite/src/typeck/context.rs#L920) | `&& super::scoped_calls::open_effects_covered(exposed, &pending.callee)` | 通常。ラムダの宣言が確定した後の開いた効果の比較。一原子ごとに同じ名前と起点の被覆を要求する。 |
| C06 | [typeck/generate.rs:1822](../../../../../crates/benitoite/src/typeck/generate.rs#L1822) | `&& super::scoped_calls::open_effects_covered(&exposed.fixed, &pending.callee);` | 通常。ラムダの宣言が確定した後の開いた効果の比較。一原子ごとに同じ名前と起点の被覆を要求する。 |
| C07 | [typeck/refine_check.rs:326](../../../../../crates/benitoite/src/typeck/refine_check.rs#L326) | `if to_ix.covers(from_ix) {` | 通常（値の部分型／関数の効果の分解）。範囲添字・原子を一つずつ比べる。起点の同一視と和の被覆を足さない。 |
| C08 | [typeck/refine_check.rs:391](../../../../../crates/benitoite/src/typeck/refine_check.rs#L391) | `if to.covers(from) {` | 通常（値の部分型／関数の効果の分解）。範囲添字・原子を一つずつ比べる。起点の同一視と和の被覆を足さない。 |
| C09 | [typeck/refine_check.rs:398](../../../../../crates/benitoite/src/typeck/refine_check.rs#L398) | `.all(&#124;inner&#124; to.names.iter().any(&#124;outer&#124; outer.covers(inner)));` | 通常（値の部分型／関数の効果の分解）。範囲添字・原子を一つずつ比べる。起点の同一視と和の被覆を足さない。 |
| C10 | [typeck/scope/accept.rs:192](../../../../../crates/benitoite/src/typeck/scope/accept.rs#L192) | `(!contract.covers(range)).then_some(ScopeCoverFailure::NotCovered)` | 通常。旧範囲解析の Range 同士の被覆。RangeExpr の読者ではなく、起点付きの変換・解決を追加しない。 |
| C11 | [typeck/scoped_calls.rs:319](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L319) | `} else if !open_effects_covered_at(` | 境界（生成の段）。今の節の文脈で open_effects_covered_at を使う。固定の起点は通常の被覆のまま。 |
| C12 | [typeck/scoped_calls.rs:1267](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L1267) | `pub(super) fn open_effects_covered(` | 宣言・コメント（呼び出しではない）。通常と境界の区別の説明または入口。 |
| C13 | [typeck/scoped_calls.rs:1291](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L1291) | `// 覆わない。節の境界の比較は &#96;open_effects_covered_at&#96; が` | 宣言・コメント（呼び出しではない）。通常と境界の区別の説明または入口。 |
| C14 | [typeck/scoped_calls.rs:1293](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L1293) | `caller.covers(callee)` | 通常。open_effects_covered の添字の比較を RangeIndex::covers へ渡す。 |
| C15 | [typeck/scoped_calls.rs:1296](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L1296) | `/// &#96;open_effects_covered&#96; の節の境界の版。呼出し元の宣言の効果の原子が、呼ばれる側の` | 宣言・コメント（呼び出しではない）。通常と境界の区別の説明または入口。 |
| C16 | [typeck/scoped_calls.rs:1302](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L1302) | `pub(super) fn open_effects_covered_at(` | 宣言・コメント（呼び出しではない）。通常と境界の区別の説明または入口。 |
| C17 | [typeck/scoped_calls.rs:1381](../../../../../crates/benitoite/src/typeck/scoped_calls.rs#L1381) | `matches!((outer, inner), (Some(outer), Some(inner)) if outer.covers(inner));` | 通常（拡大の許容）。RangeIndex の一原子の被覆。同じ起点を要求し、和を作らない。 |
| C18 | [typeck/solve.rs:4684](../../../../../crates/benitoite/src/typeck/solve.rs#L4684) | `None => n.covers(atom),` | 通常（closing=None の腕）。closing=Some は別の境界の腕。いずれも既知の起点は通常の式の被覆。 |
| C19 | [types/builtin.rs:764](../../../../../crates/benitoite/src/types/builtin.rs#L764) | `(Some(Index::Fixed(outer)), Some(Index::Fixed(inner))) => outer.covers(inner),` | 通常の固定添字の式の被覆。境界の入口もこの通常の判定を先に使い、Clause への例外だけを後で足す。 |
| C20 | [types/builtin.rs:791](../../../../../crates/benitoite/src/types/builtin.rs#L791) | `if self.covers(inner) {` | 通常の固定添字の式の被覆。境界の入口もこの通常の判定を先に使い、Clause への例外だけを後で足す。 |
| C21 | [types/builtin.rs:926](../../../../../crates/benitoite/src/types/builtin.rs#L926) | `assert_eq!(outer.covers(&inner), expected, "{name}");` | 試験。公開の固定添字・Var・Clause の通常の被覆を照合する。 |
| C22 | [types/builtin.rs:928](../../../../../crates/benitoite/src/types/builtin.rs#L928) | `RangeIndex::fixed_expr(outer).covers(&RangeIndex::fixed_expr(inner)),` | 試験。公開の固定添字・Var・Clause の通常の被覆を照合する。 |
| C23 | [types/builtin.rs:972](../../../../../crates/benitoite/src/types/builtin.rs#L972) | `assert_eq!(outer.covers(&inner), expected, "{name}");` | 試験。公開の固定添字・Var・Clause の通常の被覆を照合する。 |
| C24 | [types/mod.rs:162](../../../../../crates/benitoite/src/types/mod.rs#L162) | `(Self::Builtin(a, r), Self::Builtin(b, s)) => a == b && r.covers(s),` | 通常（原子と効果集合）。同名の一原子で覆う。all/any の対応を保ち、起点付きの原子を結合しない。 |
| C25 | [types/mod.rs:163](../../../../../crates/benitoite/src/types/mod.rs#L163) | `(Self::User(a, r), Self::User(b, s)) => a == b && r.covers(s),` | 通常（原子と効果集合）。同名の一原子で覆う。all/any の対応を保ち、起点付きの原子を結合しない。 |
| C26 | [types/mod.rs:325](../../../../../crates/benitoite/src/types/mod.rs#L325) | `.all(&#124;n&#124; self.names.iter().any(&#124;outer&#124; outer.covers(n)))` | 通常（原子と効果集合）。同名の一原子で覆う。all/any の対応を保ち、起点付きの原子を結合しない。 |
| C27 | [types/mod.rs:2256](../../../../../crates/benitoite/src/types/mod.rs#L2256) | `Some(single.covers(&other)),` | 試験。効果の原子の構造等号と被覆を区別する。 |
| C28 | [types/scope.rs:420](../../../../../crates/benitoite/src/types/scope.rs#L420) | `(Self::Name(p), Self::Name(q)) => p.covers(q),` | 通常の下位の原子の被覆。起点を持たない Range／Host／Endpoint の分類・条件を比較する。 |
| C29 | [types/scope.rs:421](../../../../../crates/benitoite/src/types/scope.rs#L421) | `(Self::Ip(p), Self::Ip(q)) => p.covers(*q),` | 通常の下位の原子の被覆。起点を持たない Range／Host／Endpoint の分類・条件を比較する。 |
| C30 | [types/scope.rs:511](../../../../../crates/benitoite/src/types/scope.rs#L511) | `self.host.covers(&inner.host) && self.ports.covers(inner.ports)` | 通常の下位の原子の被覆。起点を持たない Range／Host／Endpoint の分類・条件を比較する。 |
| C31 | [types/scope.rs:630](../../../../../crates/benitoite/src/types/scope.rs#L630) | `(Self::Path(p), Self::Path(q)) => p.covers(q),` | 通常の下位の原子の被覆。起点を持たない Range／Host／Endpoint の分類・条件を比較する。 |
| C32 | [types/scope.rs:631](../../../../../crates/benitoite/src/types/scope.rs#L631) | `(Self::Host(p), Self::Host(q)) => p.covers(q),` | 通常の下位の原子の被覆。起点を持たない Range／Host／Endpoint の分類・条件を比較する。 |
| C33 | [types/scope.rs:632](../../../../../crates/benitoite/src/types/scope.rs#L632) | `(Self::Endpoint(p), Self::Endpoint(q)) => p.covers(q),` | 通常の下位の原子の被覆。起点を持たない Range／Host／Endpoint の分類・条件を比較する。 |
| C34 | [types/scope/expr.rs:72](../../../../../crates/benitoite/src/types/scope/expr.rs#L72) | `(Self::Absolute(outer), Self::Absolute(inner)) => outer.covers(inner),` | 通常の式の被覆の本体。Absolute 同士、または起点名が等しい Based 同士で下位の原子を比べる。 |
| C35 | [types/scope/expr.rs:74](../../../../../crates/benitoite/src/types/scope/expr.rs#L74) | `base == other && outer.covers(inner)` | 通常の式の被覆の本体。Absolute 同士、または起点名が等しい Based 同士で下位の原子を比べる。 |
| C36 | [types/scope/expr/tests.rs:173](../../../../../crates/benitoite/src/types/scope/expr/tests.rs#L173) | `assert_eq!(outer.covers(inner), expected, "{name}");` | 試験。範囲式の契約を検査する。起点付きの被覆を絶対形へ変えない。 |
| C37 | [types/scope/expr/tests.rs:184](../../../../../crates/benitoite/src/types/scope/expr/tests.rs#L184) | `based(outer, "/data/**")?.covers(&based(inner, "/data/**")?),` | 試験。範囲式の契約を検査する。起点付きの被覆を絶対形へ変えない。 |
| C38 | [types/scope/expr/tests.rs:209](../../../../../crates/benitoite/src/types/scope/expr/tests.rs#L209) | `assert!(a.covers(a), "{a:?}");` | 試験。範囲式の契約を検査する。起点付きの被覆を絶対形へ変えない。 |
| C39 | [types/scope/expr/tests.rs:211](../../../../../crates/benitoite/src/types/scope/expr/tests.rs#L211) | `assert_eq!(a.covers(&RangeExpr::TOP), a == &RangeExpr::TOP);` | 試験。範囲式の契約を検査する。起点付きの被覆を絶対形へ変えない。 |
| C40 | [types/scope/expr/tests.rs:215](../../../../../crates/benitoite/src/types/scope/expr/tests.rs#L215) | `if a.covers(b) && b.covers(c) {` | 試験。範囲式の契約を検査する。起点付きの被覆を絶対形へ変えない。 |
| C41 | [types/scope/expr/tests.rs:216](../../../../../crates/benitoite/src/types/scope/expr/tests.rs#L216) | `assert!(a.covers(c), "{a:?} -> {b:?} -> {c:?}");` | 試験。範囲式の契約を検査する。起点付きの被覆を絶対形へ変えない。 |
| C42 | [types/scope/tests.rs:70](../../../../../crates/benitoite/src/types/scope/tests.rs#L70) | `PathPattern::parse(outer)?.covers(&PathPattern::parse(inner)?),` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C43 | [types/scope/tests.rs:148](../../../../../crates/benitoite/src/types/scope/tests.rs#L148) | `NamePattern::parse(outer)?.covers(&NamePattern::parse(inner)?),` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C44 | [types/scope/tests.rs:461](../../../../../crates/benitoite/src/types/scope/tests.rs#L461) | `parse_pattern(outer)?.covers(parse_pattern(inner)?),` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C45 | [types/scope/tests.rs:480](../../../../../crates/benitoite/src/types/scope/tests.rs#L480) | `HostPattern::parse(outer)?.covers(&HostPattern::parse(inner)?),` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C46 | [types/scope/tests.rs:561](../../../../../crates/benitoite/src/types/scope/tests.rs#L561) | `outer.covers(&EndpointPattern {` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C47 | [types/scope/tests.rs:588](../../../../../crates/benitoite/src/types/scope/tests.rs#L588) | `assert!(!halves.iter().any(&#124;outer&#124; outer.covers(&inner)));` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C48 | [types/scope/tests.rs:602](../../../../../crates/benitoite/src/types/scope/tests.rs#L602) | `assert!(!halves.into_iter().any(&#124;outer&#124; outer.covers(subnet)));` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C49 | [types/scope/tests.rs:622](../../../../../crates/benitoite/src/types/scope/tests.rs#L622) | `assert!(Range::Top.covers(&Range::Top));` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C50 | [types/scope/tests.rs:624](../../../../../crates/benitoite/src/types/scope/tests.rs#L624) | `assert!(Range::Top.covers(&range));` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C51 | [types/scope/tests.rs:625](../../../../../crates/benitoite/src/types/scope/tests.rs#L625) | `assert!(!range.covers(&Range::Top));` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C52 | [types/scope/tests.rs:629](../../../../../crates/benitoite/src/types/scope/tests.rs#L629) | `.covers(&Range::Path(PathPattern::parse("/localhost")?))` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C53 | [types/scope/tests.rs:639](../../../../../crates/benitoite/src/types/scope/tests.rs#L639) | `assert!(broad.covers(&narrow));` | 試験。絶対形の原子・下位のパターンの被覆を検査する。 |
| C54 | [types/signature.rs:223](../../../../../crates/benitoite/src/types/signature.rs#L223) | `matches!((outer, inner), (Some(outer), Some(inner)) if outer.covers(inner))` | 通常（署名の範囲の許容）。閉じた式・開いた添字の双方で種類を検査してから一原子の被覆を使う。 |
| C55 | [types/signature.rs:277](../../../../../crates/benitoite/src/types/signature.rs#L277) | `matches!((outer, inner), (Some(outer), Some(inner)) if outer.covers(inner))` | 通常（署名の範囲の許容）。閉じた式・開いた添字の双方で種類を検査してから一原子の被覆を使う。 |
| C56 | [types/signature.rs:632](../../../../../crates/benitoite/src/types/signature.rs#L632) | `assert_eq!(a.covers(b), a == b);` | 試験。原子の範囲変数の比較は同番号の構造等号だけである。 |

## 節の境界の三箇所

| R10b の分類 | 現在の入口 | 起点付きの扱いと所属 |
|---|---|---|
| 解く段 | `typeck/solve.rs` の `effect_accepts`。`propagate_effects` と `solve_effects` が呼ぶ | `closing=Some` のときだけ `covers_at_clause_boundary`。今閉じる節の剛な範囲変数だけを同名の Top で覆う。固定の起点付きの添字には通常の式の被覆を使う。 |
| 制約生成の段 | `typeck/scoped_calls.rs` の `signature_at_call` → `open_effects_covered_at` | `solver.clause_context()` を渡す。精密な受理は解く段が検査する。固定添字の起点を変えない。 |
| IR の検査 | `ir/check.rs` の `clause_effects` | `covers_at_clause_boundary(actual, &[clause])`。今の節一つだけを閉じる。固定の起点付きの範囲を Top に丸めて比較しない。 |

節の生成時の `widen_clause_effects` と、解く段・脱糖の `widen_clause_atom` による丸めは、節が束縛した剛な範囲変数の原子だけに適用する既存の処理である。固定した起点付きの添字を同一視する処理は足していない。

## 一原子ずつの比較

`EffectSet::covers`・`EffectSet::covers_at_clause_boundary`・`open_effects_covered`・`open_effects_covered_at` は、内側の各原子に対し、外側の一原子を `any` で探す。解く段の `effect_accepts` も `set.names.iter().any(...)` であり、範囲の和を作らない。部分型の分解の `cover_effects` も同じ対応を使う。署名の許容と実行時の拡大は、元と先の一つずつの添字だけを比べる。

`typeck::scoped_calls_tests::split_cover_is_not_inferred` は、`0..9` を `0..4` と `5..9` の二原子で覆おうとする入力を E0519 で拒否する。後の一原子だけで全体を覆う場合と Top は受理する。

## 変更の範囲と後の入口

静的な被覆の本体と呼び出し元は変更しなかった。R30.03 で固定添字を式の被覆へ接続済みであり、今回の表と指定の試験で確認できた。変更した実行の入口は `Scope.widenPathIn` だけである。`Http.widenRequestIn` の Absolute 限定は保つ。

閉じた起点付きの `File.readTextIn` と、ソースからの `Scope.widenPathIn` は、旧絶対形の範囲解析の読者に達した場合、既存の内部誤り `non-absolute range reached absolute scope analysis` で止まる。今回の静的な効果の試験は潜在効果、節の試験は利用者の範囲付き関数で狙った比較へ到達させる。ソースの At と拡大の実行の接続は計画どおり後の単位で扱う。
