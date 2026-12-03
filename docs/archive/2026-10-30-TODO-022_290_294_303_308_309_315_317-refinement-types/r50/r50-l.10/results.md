# R50-L.10 の結果

基準 B_WORK は `e8d57885c98591d0b8f16fb48a96fb37253de726`、ブランチは `m014/r50-l.10` である。群 C の受け入れは `13e4be4ae`、直前の Lean の単位は R50-L.08 である。

[StandardRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean) に、未変換の表層を corpus 19 と table 10 の読者から `prepareCanonical` と `checkProgramAccepted` に渡す固定例を加えた。正負の対照は同一の標準カタログを使う。範囲の必須判定を含め、結果は全プログラムの入口で読む。照会の採取は `CertificateScan.collect` と `ProofQueries.report`、証明書付きの判定は `ProofRecheck.checkTable` を使った。これらは既定のビルドに含まれる。固定例の役割は表層の受理と照会の検査である。脱糖した核との照合は後続の全比較に割り当てられている。

## 単位の完了条件

| 項目 | 観測した結果 |
|---|---|
| 非 Top の起点と拡大の向き | `at-widen-same-base` は `Except.ok ()`。同じ root の `exact ["data","a"]` から `tree ["data"]` へ拡大した。cwd への拡大と root 内の逆方向は `typing/rejected`、位置 `[0,0,1,1,0,1,0,0]`、理由 `call signature is invalid`。 |
| `returnE` の内外の二位置 | Ok の腕の射影を二つとも成功値に向けると、固定の root と開いた `rvar 0` がともに受理された。片方だけ同型の引数 `other` に替えると、どちらの添字でも型付けの後に `cover/unknownSource` となった。関数は `fn:0`、先行順は return の外が 7、子が 11 である。固定例と局所の実 CLI はそれぞれ At の 9 行で同じ判定となった。 |
| `directCallee`、`valueOf?`、`argValueOf?` | 標準の `List.at` の裸の頭と引数だけに括弧を置いた二行を受理した。頭に括弧、頭と引数に入れ子の括弧、局所に束縛した頭、添字 2 の四行は `typing/rejected`（`[0,0,1]`）。直接の三行は `[0,0,1,0,2,1]` で長さに `listValue [1,2]` を使う。間接の三行では位置の子 22 に進み、長さは値スロットを読む。局所に束縛する関数の型には `dependentFn` を使い、C2 が実引数の義務に到達することも検査した。既存のスカラーの固定例では `k`・`(k)`・`((k))` の扱いと `k - 1` の対照を再検査した。 |
| 開いた範囲の真偽の枝と前提の持ち上げ | C2 は候補六組に四鍵ずつ、計 24 行。位置 `[0,2,1,0]` の番号 1 が真、2 が偽である。sort は `[boolean,boolean,integer]`、条件値・外側の `flag`・`x` が順に 0・1・2 である。腕の引数では `[boolean,integer]` と位置 `[0,2,1,0,1,0,1]` または `[0,2,1,0,2,0,1]` を得た。順序付きの全前提とゴールを固定値と照合し、未参照の PathIn の値スロットを省いた元番号 3 と 2 も検査した。Rust の 24 応答で実 CLI が受理した。真偽の証明書と操作列を鍵を保ったまま入れ替えた対照は、`rejectedCertificate` が 12 件で、実入口は `[0,2,1]` で拒否した。 |
| 開いた範囲の合流 | ゼロと非負の二腕を、両方の並びで検査した。各並びで C2 は 12 行。合流の位置 `[0,0,1,0,3]` の番号 0 の六行は `[integer,boolean,integer,integer]` を持ち、比較の向きに応じたゴールを要求する。対応する固定証明書で受理し、証明書なしと別の並びの証明書で `[0,0,1]` の型付けを拒否した。 |
| 混在ラムダの Γ と逆変 | ラムダ自身の引数型は `x < 0` と書く。呼び出し側の C2 は `[0,3,1,0,2,3,0]` の番号 0 に六行を出した。sort は `[integer,integer]`。前提の先頭は `x < n`、末尾は `n = 0`、目標は `x < 0` である。閉じた版と開いた版を、適合する証明書付きで受理し、`n = 0` の前提を欠く型で拒否した。閉じた版のラムダ注釈に呼び出し側の番号を置く対照は準備で `invalid function body scope`。引数を `Integer` にした対照は、ラムダの本体の位置 `[0,3,1,0,0,1,0,0,0,2,1]` に義務を残し、外側の逆変の証明書を載せても拒否された。 |

`ScopeAccept.acceptOccurrence` は `CheckAccept.acceptDef` が選ぶ旧規則の側で範囲引数を認定する。At の既知の由来を持つ出現は `AtScopeAccept` が同じ鍵で引き受ける。異なる起点について、既存の At の固定例は `acceptAt` 側の `notCovered` も要求する。本単位の交換例の起点違いは、実入口が先に返す型付けの拒否を検査する。既存の範囲の判定器、本文の型付け、証明書の採否の規則、公開署名、主定理と実入口の四定理、01-12、交換形式、台本の引数は基準版を使った。

## 実行した検査

`locked` は取りまとめ指定の `LAKE_LOCK_DIR` と `lake-locked.sh codex-r50` を使う呼び出しを表す。作業ディレクトリは `<repo>/formal` である。既定ビルドのメモリ上限は `lakefile.toml` の `moreLeanArgs`、単ファイル検査は `-M 12288` で指定した。所要は外側の時間である。

| 対象 | コマンド | 終了と出力 |
|---|---|---|
| 交換の正負例、照会、固定証明書 | `locked env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean` | 終了 0、20.65 秒。前表の受理と拒否、`open branches: 24 C2 rows; true=1, false=2; sorts and ordered premises verified`、`open join: reverse arms=false; 12 C2 rows; accepted with matching proofs` と真の行、`mixed lambda: open=false; 6 contravariant C2 rows; n = 0 required` と真の行。 |
| 既存の範囲引数 | `locked env lean -M 12288 Benitoite/Exchange/RangeAdmissionExamples.lean` | 終了 0、0.82 秒。6 個の `#guard`。 |
| At の規則の試行 | `locked env lean -M 12288 Benitoite/Release/Refinement/Surface/AtScopeEntryExamples.lean` | 終了 0、ロックの待ち 488 秒、実行 21 秒。試行した帰属の対照は交換例へ移し、既存の固定例は既定ビルドで確認した。 |
| 括弧付きのスカラー値と実入口 | `locked env lean -M 12288 Benitoite/Release/Refinement/Surface/ParenValueEntryExamples.lean` | 終了 0、17.18 秒。14 行とも `true`。 |
| 既定ビルド | `locked build` | 終了 0、54.81 秒。 `Build completed successfully (2751 jobs).` と `[lake-locked] wait=0s run=54s rc=0`。 `sorry` の警告 0。差分の外の linter とリンカの既存警告を含む。 |
| A-L | `locked env lean -M 12288 --root=<tmp>/audit <tmp>/audit/Benitoite/Exchange/StandardRefinedEntryExamples.lean` | 終了 0、11.41 秒（うちロック待ち 10 秒）。追加した 42 宣言と既存の入口・補題 7 宣言を検査した。公理は `propext`・`Classical.choice`・`Quot.sound` の範囲、`sorryAx` 0。 |

既定ビルドと単ファイル検査の前に空き容量を確認し、下限の 30 GB を上回っていた。最大常駐量は計画上の非採取である。初回の局所検査で Lean の名前の曖昧さとリテラルの型の推定に失敗した。名前の開き方と型を明示して解消した。局所の At の試行は交換例へ移し、At の本番の定義と既存例は編集範囲に含めていない。

### 未変換の実 CLI と C2・C3

実 CLI の局所実行では、独立の固定入力の三文書を `C`・`B`・`L`、出力の作業ディレクトリを `T` とする。 `S` は `formal/.lake/build/bin/surfaceCheck`、`R` は既存の比較用機能付き `answer_proof_queries` である。三文書は一巡を通して同じ実バイトを渡した。C3 の索引には `basis`・回・照会と応答の相対名・大きさ・SHA-256 を置いた。

```sh
"$S" "$C" "$B" "$L" "$GROUP" "$INPUT" "$T/strict.json"
"$S" "$C" "$B" "$L" "$GROUP" "$INPUT" "$T/initial.json" \
  --write-queries "$T/first" --proof-multiplier 10 --proof-steps 100000
"$R" "$C" "$B" "$L" "$T/first/queries.json" "$T/responses.json"
"$S" "$C" "$B" "$L" "$GROUP" "$INPUT" "$T/recheck.json" \
  --read-answers "$T/answer-index.json" --write-queries "$T/next" \
  --write-certificates "$T/certificates" --proof-multiplier 10 --proof-steps 100000
```

| 入力 | 初回の出力 | Rust の応答と再検査の出力 |
|---|---|---|
| At の 9 行 | 3 行が終了 0、`result.ok=true`。4 行が終了 1、`cover.reason=unknownSource`（先行順 7・11）。2 行が終了 1、`error.reason=call signature is invalid`。 | 未実施。通常の入口で判定が確定した。 |
| `branch` | 終了 0、`stage=collected`、`result.ok=false`、24 件。 | Rust 終了 0、`proved` 24。Lean 終了 0、`result.ok=true, stage=rechecked, nextRound=null`。 |
| `branch-swapped` | 真の腕で負、偽の腕で非負を要求した。終了 0、`stage=collected`、24 件。 | Rust 終了 0、`proved` 12、`unproved` 12（`an atom in the query has no value in the candidate`）。Lean 終了 1、位置 `[0,2,1]`、`no progress: no new or changed pending query`。 |
| `branch` に真偽の誤った応答 | 元の 24 照会を使用した。 | 候補ごとに番号 1 と 2 の `certificate`・`actions`・`usedOperations` を交換した。Lean 終了 1、`stage=failed, reason=rejectedCertificates`。12 件すべて `malformed certificate or actions`、他の 12 件は `undetermined`。 |
| `join` と `join-reverse` | 各終了 0、`stage=collected`、各 12 件。 | Rust 終了 0。前者は `proved` 6 と `unproved/counterexample` 6、後者は `proved` 12。両方で Lean 終了 0、`result.ok=true, stage=rechecked, nextRound=null`。 |
| `mixed-refined` と `open-mixed-refined` | 各終了 0、`stage=collected`、各 6 件。 | 各 Rust 終了 0、`proved` 6。各 Lean 終了 0、`result.ok=true, stage=rechecked, nextRound=null`。 |
| `mixed-plain` と `open-mixed-plain` | 各終了 0、`stage=collected`、各 6 件。 | 各 Rust 終了 0、`unproved/counterexample` 6。各 Lean 終了 1、`[0,3,1]` の型付けの拒否と `no progress: no new or changed pending query`。 |

試行時に Lean の継承値 4,096 と倍率 1 で一巡を実行したところ、`branch` の 24 応答が全て `comparisonStepsExhausted` となった。この試行は失敗である。上表は C17 の比較の指定に合わせ、Rust の既定値 100,000 と暫定倍率 10 で照会から採り直した結果である。C3 の応答で Rust が記録した操作列を再検査に渡した。Lean の固定例の線形反証は、C4 で許された操作列が空の手書き証明書を使う。

## P1 候補と引き渡し

RV-R40-stage 情報-1 の元ソースを既存の Rust CLI に渡した。 `benitoite check --diagnostics=json <tmp>/mixed-refined.bnt` は終了 0。 `zeroE` を `zero` に改名し、宣言の結果を `Integer` にした対照は終了 2、`E0474`、11 行 46 列から 47 列（UTF-8 バイト 289..290、`need(n: 0, k: x)` の `x`）であった。 [RV-R40-stage 情報-1](../../reviews/RV-R40-stage.md#情報-1-混在の呼び出しのラムダの引数へ引数のスロットを含む期待型が渡るr40-の前からr50-の比較の入力に)

正例を、基準の実 `pipeline::check_files` と `desugar_export::export` で採取した。一時ディレクトリに置いた `desugar_export.rs` の写しに一件の入口を足し、`rustc --test --edition=2024` で、既存の既定構成の統合試験と同じ rlib を指定した。 `<tmp>/capture-mixed --exact capture_mixed_for_l10 --nocapture` の型検査は成功したが、交換の書き出しは終了 101。 `exchange.rs:1671` の `a lambda or hole annotation refinement must not be dropped` で停止し、三文書は生成されなかった。 `lambda_annotation` が引数型の `ArgSlot` を扱うとき、`zeroE()` は呼び出しの値として直接置換できない。篩を外して進むことを禁止する検査が作動した。 [Rust の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L1660)

R50.15 には、この書き出しの停止を `mixed-lambda-refined` の P1 候補として引き渡す。終了 101 は比較前の書き出しの失敗として数える。Lean は独立に書いた `x < 0` のラムダを、外側の `n = 0` に基づく逆変の証明書付きで受理した。元の Rust の正例から同じラムダ注釈が得られるかの確認は R50.15 の範囲である。書き出しが停止した入力の Lean による判定は未実施であり、独立固定例の受理をこの入力の一致件数に加えない。J50-3・J50-4 の規則変更を今回の試行に加える必要は生じなかった。[正例](mixed-refined.bnt)・[篩を外した拒否の対照](mixed-plain.bnt)

R50.13 には R50-L.08 の区間の交換版 2 と埋込み表層の版の照合を、R50.16 にはここで確かめた実入口の型付け・必須判定・証明書の結果を引き渡す。区間の未対応時の Rust の Bottom と `[3,3]`、Lean の全値域の差は R50-L.08b と R50-L.08 の記録を使う。本単位では区間比較を未実施とした。 [R50-L.08b](../r50-l.08b/results.md#後続の比較への引き渡し) [R50-L.08](../r50-l.08/results.md#差分と引き渡し)

## test-audit の作成時の関門

1. 観察する契約は、未変換の表層の受理、型付けと必須判定の拒否理由、C2 の鍵・sort・前提順、同じ文脈での証明書の採否である。
2. At の由来の欠落、`returnE` の子の走査の省略、起点や拡大方向の混同で対照が失敗する。括弧付きの頭に直接のリスト値を渡す変更、真偽の鍵の衝突、前提のずれ、呼び出し側のスロットをラムダの宣言に混ぜる変更も検出する。
3. 既存の範囲引数・At の例は、個々の判定や Lean 内で構成したプログラムを検査する。標準カタログで形成した三文書から、return の内外の出現鍵と同じ入口の C2 を照合する例は無かった。既存のスカラーの括弧の例を再利用し、新しい対照は標準の `List.at` とリスト値の直接・間接の違いを扱う。
4. 本番への差し込み口は不要である。既存の標準カタログ、復号と準備、全プログラムの検査、照会と証明書の再検査を呼んだ。

## 差分と残る検査

`git diff --check e8d57885c98591d0b8f16fb48a96fb37253de726` は終了 0。指定の Rust 本体の照合は該当 0 行（`git diff` 終了 0、`grep` 終了 1）。

```sh
git diff e8d57885c98591d0b8f16fb48a96fb37253de726 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

| 残る工程 | 状態と担当 | 見込み |
|---|---|---|
| 作業末の work、sandbox の外でしか通らない試験、別機での実行 | 未実施。必要な対象を取りまとめが実行する。 | 不明 |
| 証明書走査の生成物の照合 | 未実施。今回の差分に生成元の表層の推論・検査を含まない。 | 対象外 |
| 元ソースの P1 固定入力、区間の読者と台本の接続、全比較 | 未実施。R50.15・R50.16 と取りまとめが実行する。 | 不明 |
| 測定、群 D の独立レビュー・処置・受け入れ | 未実施。取りまとめが担当する。 | 不明 |

## A-L の出力

```text
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.integer' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.unit' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.boolean' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.zero' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.nonnegative' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.below' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.negative' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.defn' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.call' depends on axioms: [propext]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.originalEntry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.checkOriginal' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.queries' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.boolIs' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.condition' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.branchEntry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.joinEntry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.mixedEntry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.listAtHead' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.listAtEntry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.literalList' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.listIndexGoal' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.string' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.pathType' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.scopeCall' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.project' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.atEntry' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.atReturn' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.atWiden' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.require' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.typeRejection' depends on axioms: [propext]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.coverRejection' depends on axioms: [propext]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.proofRejection' depends on axioms: [propext]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.sameField' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.branchQuery' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.consumeSteps' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.closeSum' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.recheck' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.proofAt' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.mixedKey' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.mixedProof' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.joinKey' does not depend on any axioms
'_private.Benitoite.Exchange.StandardRefinedEntryExamples.0.Benitoite.Exchange.StandardRefinedEntryExamples.joinProofs' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ScopeAccept.acceptOccurrence' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.AtScopeAccept.acceptBody_target' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.ScopeSound.productionRules_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofQueries.report' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.checkTable' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 一時資料

検査に使った一時資料は作業木の外に置いた。照合に用いた資料の大きさと SHA-256 を記録する。

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `default-build.log` | 392019 | `155471f4d5f3d83d35458bd1062722da8b22f1912e265bccf6650e01a2676a9e` |
| `standard-final.log` | 3114 | `d12ac5b8dfd24ca146d951864e5fbe3c61fb5dfafdf14c905cdfc314c2c7b62b` |
| `range-local.log` | 63 | `d4cfc668ab70fac101bc87ffcb10290daee7668d98bee6938b65608ce8156667` |
| `paren-local.log` | 1393 | `7b6a72d354d5f6534bd75ddfbdcf3c672cf140ec2c6b45a516b256884a8629ed` |
| `axioms.log` | 7549 | `ab0b2643e1a78f9e444e175bdd2508a2d0e392c83c259afee79776c6f74be0be` |
| `at/corpus.json` | 140578 | `720d3a049821e9cefadb4482e90ac904b429642ae9956525e9b2fb95e8585a37` |
| `at/builtins.json` | 2904 | `51e9a59399af00df39b5939626ba0ed160f6d0bd3727cebfa53b67d964a427ff` |
| `at/stdlib.json` | 1484 | `2eeafc2557400b32d58a501bf2a92ec8e70623daa76f490ba270c7c3f90e06c6` |
| `branch-queries/queries.json` | 58209 | `5e186efe230b17d33338f32bfafaf4f42e21514671e7acb83c7df8b05e59239a` |
| `branch-queries/answers.json` | 9610405 | `489a57e00622a8064f40bd9c9eba5a040899ff575decaa246ea269d4f44ae573` |
| `branch.recheck` | 135676 | `573f1ad62953f9f15004e53fc67d80df83276a3e46ef1c2da3b4e07253c55da3` |
| `branch-queries/swapped-responses.json` | 10655671 | `5e49fd2e5d9a168d59a70b82f49a1964cf71f6f8bbaa0976a38e33fe3f7f92a4` |
| `branch-queries/swapped.report` | 174193 | `b70761a8de838ff8299a88974539f2db09e2831b1e3d914cb07941526c0534f8` |
| `join.recheck` | 39693 | `9caeec55e07e38fc2ffd3b9cd775104c4fd4b4ba29fbcb6537465a01d1b77ff0` |
| `join-reverse.recheck` | 39132 | `ff0d9be25a35650ad59f8f790faaa7858d8045617a9e7bdf8326498b989e69ac` |
| `open-mixed/open-mixed-refined.recheck` | 32874 | `db1f795ad9b6202c7a1f022bab816d42223b4d5bb0684be11960236b80627062` |
| `open-mixed/open-mixed-plain.recheck` | 30011 | `cb71a2a4e5319fb066ea58546dbab0665a4fd9761da50e6c80557c7ddd52bd17` |
| `mixed-refined.bnt` | 330 | `12d3f21a3b486090418bbf39139e1443d349c5495298bb1d7b89c5aefdc47dc7` |
| `mixed-plain.bnt` | 317 | `f1c226cd36bec1180970f10d4474291b59264e84742ef5273a7d75f59161b0ba` |
| `CaptureMixed.rs` | 152795 | `131e917d1e7132cb0848e84c926eaef4919dfaaac8b5c89cebd2f602461239c8` |
| `capture-mixed.log` | 1283 | `c6be364f9c308c2c3eee8eb37a779c67997b53a5c31c12c5764ba471549915a5` |

## 作業末の work（取りまとめ）

基準は `e8d57885c98591d0b8f16fb48a96fb37253de726`（R50-L.08）。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `scripts/check.sh --level work --base e8d57885c98591d0b8f16fb48a96fb37253de726` |
| 選んだ単位 | formal_build |
| 終了状態と時間 | 終了 0、`selected checks passed`（ビルドは単位の既定のビルドで済んでいた） |
| 記録 | 生のログ 435 バイト、SHA-256 `1f15164a7bde5dff864b67ef4f9dde508e05512f75f22a663c8e08a9a6b80c18` |

[RV-R50-L.08b](../../reviews/RV-R50-L.08b.md)（可、条件なし）の報告をこのコミットで改造に置く。
