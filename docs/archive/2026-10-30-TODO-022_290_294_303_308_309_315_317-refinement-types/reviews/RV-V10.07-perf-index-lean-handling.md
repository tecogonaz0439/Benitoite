# RV-V10.07-perf-index-lean の処置

対象のレビュー: [RV-V10.07-perf-index-lean](RV-V10.07-perf-index-lean.md)（条件付き可、重 0・中 2・軽 2）。全ての指摘を、報告の修正案のとおりに直した。公理、`Builtins.Assumptions`、検査の規則、`from_typed`・`public_typed` の結論は変えていない。

| 指摘 | 処置 | 変更した箇所 |
|---|---|---|
| 中-1 | 共通の前提 `Common`（Option の宣言と制約充足）を分け、`Inputs` を `Common` の延長にした。`nonempty_typed`・`nonempty_public_typed`・`public_reference`・Option の補題・`primitive_annotation` は `Common` だけを前提にする。`primitive_reference` は使う一つの署名の lookup を引数で受け取る。合成表の写しでは、公開の `NonEmptyList.tail` の型付けの前提を `TailInputs`（`Common` と `List.tail` の署名）にした。合成表側は `precise_common`・`precise_tail` を別に供給する。担当記録は、公理・検査規則の不変と個別の定理の検索条件の変更を分けて書いた | `StandardHeadTailBodies.lean`、`StandardModelListBodies.lean`、`StandardCollectionRefinedBodies.lean`、担当記録 |
| 中-2 | 01-12・07-04 の英日両版で、`response_assumptions` の対象を十二の純粋署名（従来の八つと添字の helper が読む四つ）とした。本体用の五署名を持つ `bodyBuiltins` と、head・tail・append の既存の応答を供給する `StandardHeadTailResponse` を分けて書き、`List.getFront` の結果に篩が無いことを書いた。日本語版の訳の元の blob を更新した | `docs/design/01-spec/01-12-core-calculus.md`、`docs/design/07-quality/07-04-formal-semantics.md` と日本語版 |
| 軽-1 | 出口の段を二文に分けた。偽の枝の条件と比較の結果から `¬(i < n)` を得て `i ≤ n` と合わせて `i = n`、次に累積の不変条件から結果の篩を得る段で `n = length xs` を使う | 01-12 の英日両版 |
| 軽-2 | 比較した二つの目録を「`b35e2ee55` のソースから再生成した目録」と「`b35e2ee55` にコミットされていた `catalog.json`」と書いた | 担当記録 |

前提を分けた後の言明:

| 言明 | 前提 |
|---|---|
| `StandardHeadTail.from_typed`・`public_typed` | `Inputs`（`Common`、五つの署名、補助の定義の lookup） |
| `StandardHeadTail.nonempty_typed`・`nonempty_public_typed` | `Common` と `List.map` の lookup |
| `StandardModelPreciseList.from_typed`・`public_typed` | 同上の `Inputs` |
| `StandardModelPreciseList.nonempty_public_typed` | `Common` と `%List.map.refined` の lookup |
| `StandardModelPreciseList.public_tail_typed` | `TailInputs`（`Common` と `List.tail` の署名） |

## 検査

Lean は mpgz690edgew の作業木で、各プロセスに `-M 12288` を付けて実行した。

| コマンド | 終了 | 時間 | 出力 |
|---|---:|---:|---|
| `lake env lean -M 12288 Benitoite/Release/Refinement/StandardHeadTailBodies.lean` | 0 | 44 秒 | 出力なし |
| `lake env lean -M 12288 Benitoite/Release/Refinement/StandardModelListBodies.lean` | 0 | — | 誤り 0（既存の未使用の simp の引数の警告だけ） |
| `lake build`（既定の全対象） | 0 | 24 分 34 秒 | `sorry` の警告 0、最大常駐 11.3 GB |
| `#print axioms`（StandardHeadTail の `from_typed`・`public_typed`・`nonempty_public_typed`・`concrete_response`、`StandardModelPreciseList.public_tail_typed`、`StandardModel.list_bodies_typed`・`nonempty_map_typed`、`StandardCollectionRefinedBodies.program_typed`） | 0 | — | 各 `propext`・`Classical.choice`・`Quot.sound` だけ |
| `StandardBundleCertificates.lean check 3` | 0 | — | `realized=68 accepted=68 deferred=0 agrees=true` |

途中の失敗と修正: 構造体の延長の値は親の構造体の引数へ自動で変換されないので、公開の tail の証明で Option の補題に `inp.toCommon` を渡した。

## 処置の確認と Rust 側の指摘の処置

対象: 同じ報告の「処置の確認と Rust 側」（条件付き可、重 0・中 1・軽 2）。

| 指摘 | 処置 |
|---|---|
| 中-1 | 期待台帳の `crates/benitoite/testdata/names/prelude_only_hidden.diag.json` の証拠を、今のファイル（444 バイト、SHA-256 `24c7e8a2b98771e92b605031ab3d4d26218c1ed9bb9b8da73e560329c6f6bdbf`）に合わせた。台帳の全 1,117 の証拠を今のファイルと照合し、不一致 0 を確かめた。`b35e2ee55` の台帳と比べ、証拠の `bytes`・`sha256` を除く全行が同じで、指紋だけが変わった行は 25 行（目録 24、ゴールデン 1）である |
| 軽-1 | 03-06（英日）で、公開の関数が長さを求めて非公開の補助へ渡すと書き分けた。例の後の説明を `getFront`（添字ごとに独立に木を降りる。O(log n)）と `List.append`（O(log n)）の費用で書き直し、`List.map`・`List.filter` の表の計算量を O(n log n) に揃えた（コールバックの一回を 1 と数える）。List の内部表現の段落には触れていない。指摘の注記に従い、01-12・07-04 の「添字の helper が読む四つ」を「添字の helper と公開の本体が読む四つ」とした。日本語版の訳の元を更新した |
| 軽-2 | 添字1の負例の注記を、二つの義務（累積の初期化と、入力が空のときの添字の上限）を破る開始値と直した。累積の初期化だけを破る負例（添字0のまま長さ1の累積）を加えた |

軽-2 の負例を作るときに、処理系の別の不具合を見つけた。型変数の要素のリストのリテラル（`[seed]`、`seed: U`）を篩付きの引数へ直接渡すと、`check` が内部の誤り（`refine obligation query failed: IllSorted(UnboundVar(Local(...)))`、終了 3）になる。要素が `Integer` の同じ形と、束縛してから渡す形は E0474 で断る。この枝の処理系のソースは変えていないので、既存の不具合である。負例は束縛してから渡す形にした。

| コマンド（mpgz690edgew） | 終了 | 時間 | 出力 |
|---|---:|---:|---|
| `cargo fmt --all --check` | 0 | 7 秒 | — |
| `cargo test -p benitoite --test refinement_domains` | 0 | 17 秒 | `81 passed; 0 failed` |
| `scripts/check.sh --level work --base b35e2ee55402bfd426e2d8639ca3558f1e44fd93 --only policy_selftest,heading_refs` | 0 | 86 秒 | `selected checks passed` |
