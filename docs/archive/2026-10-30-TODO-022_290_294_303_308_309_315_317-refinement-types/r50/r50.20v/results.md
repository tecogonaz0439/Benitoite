# R50.20v 段末の前の F-CONN に向けた修正

基準は `115131c34708dc834263fc6570ddcd7324d22d01`、ブランチは `m014/r50.20v` である。担当は Claude（実装）。[F-CONN の 5 回目の評価](../r50.20/fconn5-evaluation.md) と、それに対する設計者の決定（2026-11-26、「F-CONN の 5 回目の評価の残り」の (1)〜(7)）に従って直した。Rust と Lean のビルドと試験は intelmacmini の別の作業木で行い、手元（m4macmini）では Python の自己検査だけを走らせた。F-CONN の本番は走らせていない。 [設計者の決定](../../README.md#設計者の決定)

## Range と CheckedIndex に固有の外部の証明書の再生

決定 (1) と [R50.20a の案](../r50.20a/results.md#range-と-checkedindex-に固有の再生) に従い、名前付きの固定入力 `checked-index-replay` を加えた。

| 項目 | 内容 |
|---|---|
| 入力 | `crates/benitoite/tests/desugar_export/named.rs` の `CHECKED_INDEX_REPLAY`。`Range.checkIndex` の成功 `c` から `ys <- Range.indexValues(c)` と `k <- Range.indexValue(c)` を取り、`within(ys: ys, k: k)` を呼ぶ。`within` の引数 `k` の型は `Integer{v \| 0 <= v and v < List.length(ys)}` である |
| 照会になる理由 | 義務 `k < List.length(ys)` は、`indexValue` の結果の `k < List.length(CheckedIndex.values(c))` と、`indexValues` の結果の `List.length(ys) = List.length(CheckedIndex.values(c))` を足し合わせないと閉じない。Lean の内部探索（`Surface.CheckPropositional`）は一つの線形の事実の矛盾だけを閉じるので、この義務は外部の照会になる。評価が挙げた `Range.getFrom` に `indexValues` の結果を渡す形は、長さの等号がそのまま前提にあるので `use` で閉じ、照会にならない |
| 書き出し | 試験 `named::export_checked_index_replay`。`desugar-export` の段で `checked-index-replay-{corpus,builtins,stdlib,coverage}.json` を書く。定義は 2（`within`・`probe`）、網羅性は match 1・束縛 0 |
| 読む段 | 新しい段 `named-input-checked-index-replay`（`formal_plan.py` の `_NAMED_INPUTS` に足した）。`_named-input` が `check_named.py` の `check_named` を呼び、manifest の `externalReplay` を持つ行で `check_external_replay` を実行する。`named-final` は他の名前付きの段と同じくこの段の報告を読み、`p1-scope` は manifest の `named` の全行を照合する |
| 固定した期待 | `exchange-manifest.json` の `named` の行 `externalReplay`: `owner` `Benitoite.Range.CheckedIndex`、`queries` 6、`used` 1。承認済みの期待（C16 の `expected`）の行は要らない。名前付きの段は `surface-all` の行を作らず、段の照合が期待を持つからである |

`check_external_replay` が照合することは次のとおりである。

1. 未変換の入口の回 1 の照会が 6 件で、すべての前提か目標に `Benitoite.Range.CheckedIndex` の欄の射影がある。6 件は一つの義務（同じ経路と添字）に対する候補の 6 通り（優先度 0〜5。`operatorRelations`・`closeValues`・`bindingMode` の組合せ）であり、照会の件数は義務の数ではない。
2. Rust の応答器が 6 件すべてを `proved` で返し、未変換の入口の再検査が `rechecked`・受理で、証明書の拒否が 0、`used` が 1 である。採るのは優先度 0 の候補の 1 件で、残りの 5 件は `unused` である。
3. バッチの入口（`surfaceCheckAll`）が全件 matched で、回 0 で再利用した応答のうち `used` が 1 である。
4. 線形の組合せ（`combine`）が引く事実の番号を一つずつ後ろへずらした同じ 6 件の応答を、未変換の入口は終了 1、`stage=failed`、`reason=rejectedCertificates`、拒否した証明書 6 件で断る。バッチの入口は、回 0 で再利用する前に未変換の入口の証明書を再検査し、終了 2、`preparationFailure` 1、理由 `original rejected certificate in round 1 at { path := [0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 2, 1], index := 0 }: malformed certificate or actions` で断る。

### 照会が出て再生されたことの証拠

intelmacmini の作業木で、書き出しの後に `python3 -B scripts/check/formal_plan.py _named-input <書き出し先> checked-index-replay` を実行した。終了 0、外側の時間 10.36 秒である。出力の要点は次のとおりである。

```text
golden/checked-index-replay: ... 'original': {'result': {'ok': True}, 'reason': None}, 'batch': {'reason': None, 'counts': {... 'matched': 2 ...}, 'reused': 6, 'additionalQueries': 0, ...}
checked-index-replay: 6 Benitoite.Range.CheckedIndex queries proved by Rust, 1 certificate used at both entries; shifted premises rejected at both entries
```

先に同じ資料で `_surface` を実行して中身を確かめた。照会の一行目は経路 `[0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 2, 1]`、添字 0、sort は `integer, list, data, data, integer, list`、前提 12 で、前提には `field`（`owner`・`constructor` が `Benitoite.Range.CheckedIndex`、位置 0 の `list` と位置 1 の `integer`）と `listLength` の測度がある。応答の証明書は `refute` で、二つの枝の `combine` がそれぞれ事実 `[4, 15]` と `[15, 2, 9, 7]` を足して `0 ≤ -1` を得る。応答器の使用数は 10,964 である。

照合が退行を捕まえることは、同じ資料で二つの変異を当てて確かめた。所属を `Benitoite.Range.CheckedLength` に替えた期待は `external queries without the Benitoite.Range.CheckedLength projection` で断り、番号をずらさない（証明書をそのまま返す）変異は `surfaceCheck did not reject certificates with shifted premises: 0` で断った。

## surfaceCounts の固定

決定 (2) に従い、`exchange-manifest.json` に `programReports` を足し、群と分類ごとの件数を固定した。

| 群 | matched | tailMatchNormalized | outOfScope | lazyRestriction | mismatched | preparationFailure |
|---|---:|---:|---:|---:|---:|---:|
| golden | 1,084 | 0 | 0 | 0 | 0 | 0 |
| random | 50,778 | 0 | 0 | 0 | 0 | 0 |

値の出どころは [評価](../r50.20/fconn5-evaluation.md#全体の数) の集計である（定義・実装の matched の行の数。golden は定義 1,067・実装 17、生成は定義 40,778・実装 10,000）。R50.20v では、mpgz690edgew の F-CONN 5 の合成（再利用なしの回）の `surface-all` の全部分の行を読み、群・バッチの分類・比較区分の組ごとに数え直した。結果は `('random', 'matched', 'matched')` 50,778 と `('golden', 'matched', 'matched')` 1,084 の二組だけだった。固定の入力表から [checks.md の母数の規則](../checks.md#独立した期待の準備) で求めた値（R50.17 の `draft_full_plan.py` の `surface_count_basis`）も同じ golden 1,084・random 50,778 である。

照合は `check_named.py` の `check_program_surface_counts` が行う。`check_programs` がバッチの比較の行を群と分類ごとに数え（標準の本体の行は数えず、未変換は outOfScope）、合計が集約の件数と一致すること、群ごとの値が固定と一致することを確かめ、`program surface counts: golden 1084 matched, random 50778 matched agree with the fixed counts` を出す。`named-final` の段の照合（`formal_plan.py` の `_check_gate`）はこの行を要求する。自己検査 `_test_program_surface_counts` は、一致する場合の受理と、群の間の入れ替え・分類の付け替え・集約との食い違いの三つの拒否を確かめる。

旧の `desugarKnownDifferences` は、`historicalProgramReports` と `named` の `generated-record-property` の行の二か所から消した。読者は無い（`git grep` で `KnownDifferences` を読むのは `formal_interval.py` の `rangeKnownDifferences` だけで、別の欄である）。改造の文書に残る言及は、その時点の記録として残した。

## O118 の作業 ID の残り

決定 (6) に従い、三種を意味の名前へ置き換えた。

| 字面 | 置き場 | 置き換え | 読む段の扱い |
|---|---|---|---|
| `K10.2b担当` | `range-budget/expected.json` 1、`range-sources/expected.json` 3、`range-sources/contract-counterparts/expected.json` 1 の `decisionBy` | 範囲の由来の側は `範囲の由来の固定期待の作成担当`、範囲の予算の側は `範囲の予算の固定期待の作成担当`（レビューの軽-6） | `decisionBy` を読む台本は無い。`range-sources`・`range-budget`・`interval-manifest` は期待の別の欄と、実行時に求める期待のハッシュ（`rangeSourceExpectedHashes`）だけを使うので、照合の変更は要らない |
| `pending-X02b` | `interval/manifest.rs` が書く `interval-material.json` の頭の `expectations` | `none` | 頭の欄を読む読者は無い。材料が期待値を持たないことを示す値にし、コメントで理由を書いた |
| `r50-dependent` | `named.rs` の `export_dependent_lambda_annotations` の入力名と書き出し先 | `dependent-lambda-annotations` | この書き出しを名前で読む段は無い。束の中のファイル名だけが変わる |

承認済みの期待の `approval`・`evidence` の欄は、レビューの記録への参照として残し、O118 の「製品と比較器が読む ID」の対象の外とする。理由: 比較器（`formal_plan.py` の `_expected`・`_approval`・`_preparation_diff`）はこれらの欄の存在と、参照するファイルの大きさ・SHA-256 を照合するだけで、字面を判定に使わない。欄の値は承認の文書と根拠の資料の置き場であり、意味の名前へ替えると承認済みの期待の作り直しと再承認を要する。

### 走査の件数

[units.md の O118 の式](../units.md#o118-の監査0518a1820) で、置き換えた四ファイルと manifest を基準と作業木で走査した（`LC_ALL=C git grep -cE "$O118_PATTERN"`）。

| ファイル | 基準 | 作業木 | 判定 |
|---|---:|---:|---|
| `range-budget/expected.json` | 1 | 0 | `K10.2b` を除いた |
| `range-sources/expected.json` | 3 | 0 | 同上 |
| `range-sources/contract-counterparts/expected.json` | 1 | 0 | 同上 |
| `interval/manifest.rs` | 1 | 0 | `X02b` を除いた |
| `named.rs` | 2 | 0 | `r50` を除いた |
| `exchange-manifest.json` | 44 | 44 | 一致は欄 `name` の 36 行（試験入力の構成子名など）、旧集計の `q11` 2 行・`q3/…` 4 行、`input`・`category` 各 1 行で、R50.18・R50.18a の判定どおり算入しない。足した行に一致は無い（`P1` を含んだ規則の文を言い換えた） |

R50.20v の差分で足した行（`crates/`・`scripts/`・`formal/`）にも一致は無い。書き出しの束の全件の再走査と、行・欄ごとの判定は、段末の前の F-CONN の書き出しで行う（下の「段末の F-CONN で確かめること」）。

## NoMainFile の書き出しの相対パス

決定 (7) に従い、`export_desugar_corpus` が `main.bnt` のない入力について書く `excluded` と区間の `unavailable` の文字列を、`entry: NoMainFile { dir: "crates/benitoite/<入力>" }` の形にした（`desugar_export.rs` の `repository_relative_entry_error`）。固定の入力表の文字列と同じである。`check_named.py` の照合（`repository_relative_routing`、旧名 `relocation_independent_routing`）は、絶対パスを受け付けず、相対パスとの完全一致だけを認めるようにした。新しい試験 `entry_failures_use_repository_relative_directories` は、固定の入力表の `NoMainFile` の 3 行すべてに同じ補助を当て、文字列が一致することを確かめる。全件の書き出しは長い試験なので、この試験を作業末の work で走らせ、全件は段末の前の F-CONN で確かめる。

## ラムダの返却の位置の with

RV-R50-stage-3-check の残り 2 の机上の反例を固定入力にした。結果型を書かないラムダを、結果型が引数を読む関数型 `function(source: File.Reader, m: Integer) -> Integer{r | r = m} uses State` の引数に渡し、本体の `with` の中の `match` の腕で `return m` とする形である。

| 版 | 書き出しの注釈 | Lean（`surfaceCheck`） |
|---|---|---|
| 基準 | `with` の中の `matchE.ret` と二つの `returnE.ret` が `r = var 1`（`scoped` を指す） | 終了 1、`type or certificate check failed`、経路 `[0, 1, 1]`。机上の反例が再現した |
| 基準の書き出しの番号を手で 2 に替えたもの | `r = var 2`（`m` を指す） | 終了 0、受理 |
| 修正後 | `r = var 2` | 終了 0、受理。腕の `returnE.ret` の番号を 1 に戻した対照は拒否 |

修正は `exchange.rs` の返却の位置の注釈で、結果型を書かないラムダの本体の中では、引数までの文脈の長さ（`RefinementContext.inferred_result_parameters`）から局所の分だけ推論した結果型の番号をずらす。宣言した結果型の `return_type_in_scope` と同じ計算を `result_in_scope` に分けて共有した。穴から作るラムダ（`named_calls.rs`）では外側の値を引き継がない。P1 の向きの差（処理系が受理し Lean が拒否する）の修正であり、健全性には関わらない。

固定入力は二つ置いた。`match-result-annotations.bnt` の `lambdaDependentWith` は、書き出しの `matchE.ret` と二つの `returnE.ret` が `r = var 2` であることを Rust の試験 `exported_match_result_annotations_follow_return_positions` で確かめる（基準の書き出しは `var 1` なので失敗する）。`export_annotation_rejection_sources` の `lambda-dependent-with` は、`result-annotations` の段（`test_result_annotations.py`）で原本の受理と、腕の注釈の番号を 1 にした対照の拒否を Lean で確かめる。07-04「篩を含む形式化の範囲」の結果位置の注釈の段落にもこの規則を書いた。

## 承認済みの期待の根拠の参照

`exchange-manifest.json` を変えたので、これを根拠に持つ範囲外の 24 行の参照（大きさと SHA-256）を更新した（[承認の節](../r50.20c/approval.md#manifest-の更新に伴う根拠の参照の更新r5020v)）。新しい manifest は 559,147 バイト、SHA-256 `df4757072d5c2101b26d533aafebff281b12fd8c3186c6b72c3b1f0a32495f60`、差分台帳の `expectedSha256` は `3522949cc6c830aaa0882f92d8c31de906ad98765ad803e599de0d4426568ab8`（旧 `74f960c5…19ae9`）である。[`verify_expectations.py`](verify_expectations.py) は、manifest の差が R50.20v の三か所だけで `p1Outside` などを変えないこと、期待と台帳の差が manifest の参照と `expectedSha256` だけであること、443 行が `_expected`・`_preparation_diff`・独立資料との照合を通ることを確かめる。[R50.20p の検証の台本](../r50.20p/verify_budget_row.py) も終了 0 だった。

| 文書 | バイト数 | SHA-256 |
|---|---:|---|
| `r50.20c/expected.json` | 421,705 | `6335667e591e22f78050f69fea725d2dd543dfabecd7b237fdc7e3b46b7f3920` |
| `r50.20c/expected-diff.json` | 1,200,811 | `7a0d1f8da6dec8ec6125c3a74f6a52f2ff909596ce3609e5c9c412100c7e5e11` |

## P1 の状態の表の結び直し

軽-7 に従い、[改造の結果](../results.md) の群 B に表を置き、群 E の表に「前の群から閉じた行（F-CONN 5）」として群 C の範囲外の golden 24 件・manifest の過不足 40 入力と、群 D の逆変の対照を足した。根拠は F-CONN 5 の `notComparable/outOfScope` 24 行の一致、`named-final` の `final input routing: 1832 inputs …`、`entry-acceptance` の `contravariant-*` の判定（`expectedRejection` 8・matched 5、終了 0）、準備の書き出しの `refinement_comparison_source_diagnostics` の成功である。

## 記録だけで閉じた項目

決定 (3)〜(5) の三項目と、評価の「取りまとめが確かめる点」の二点を、[checks.md](../checks.md#f-conn-の-5-回目の評価で記録して閉じた項目) に記録した。checks.md 第 3 節の J50-2 の行は、`undetermined` を失敗に数えない実装に合わせて書き直した。

## 交換の形式の版

`config.exchangeVersions`（corpus 19・table 10・coverage 8・coverage-program 9・proofQueries 1・proofResponses 1）は変えない。理由: 交換の文書の欄の形は変えていない。変えたのは、`excluded` の文字列の中のパスの値、`interval-material.json` の頭の読まれない欄の値（区間の材料の版 1 は交換の版の表に無い）、注釈の型の番号の値、manifest（交換の文書ではない）である。07-04「交換の形式の版」も変えない。

## 設計書

| 章と節 | 変更 |
|---|---|
| 07-04「篩を含む形式化の範囲」の結果位置の注釈の段落 | 結果型を明示しないラムダの推論した結果型も、局所の分だけ番号をずらすと書いた |
| 07-04「篩を含む形式化の範囲」の比較用の打切りの段落の後 | 名前付きの固定入力 `checked-index-replay` による Range に固有の外部の証明書の再生の照合と、その理由を足した |
| 07-04「交換の形式の版」の `rustDiagnostic` の段落 | `NoMainFile` の `excluded` をリポジトリの根からの相対パスで書くと足した |

07-03・02-05 は、全比較の段の一覧や manifest の欄を書いていないので変えない。

## 局所検査

すべて intelmacmini（Linux、4 コア）の作業木 `benitoite-m014/r50v` で行った。Lean の実行ファイルは全比較の担当の作業木から `formal/.lake` を写したもので、`formal/` のソースは基準と同じである。

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 0 | 174.6 秒 | 依存を含む初回のビルド |
| `cargo test --test desugar_export -- --exact named::export_checked_index_replay result_annotations::export_annotation_rejection_sources --include-ignored`（書き出し先を指定） | 0 | 15.4 秒 | 2 成功 |
| `python3 -B scripts/check/formal_plan.py _surface <書き出し先> <出力> checked-index-replay-` | 0 | 数秒 | 照会 6、応答 6 件 `proved`、未変換の再検査 `used` 1、バッチの再利用 6 |
| `python3 -B scripts/check/formal_plan.py _named-input <書き出し先> checked-index-replay` | 0 | 10.36 秒 | 上の「照会が出て再生されたことの証拠」 |
| `cargo test --test desugar_export result_annotations -- --include-ignored` | 0 | 約 6 秒 | 4 成功 |
| `python3 -B formal/tests/test_result_annotations.py formal/.lake/build/bin/surfaceCheck <書き出し先>` | 0 | 21.7 秒 | 11 形すべて原本を受理し対照を拒否 |
| 手元の `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 6.1 秒 | `program surface counts: fixed grouped counts compared; 3 changes refused` を含む |
| 手元の `python3 -B scripts/check/test_policy.py` | 0 | 44.0 秒 | 36 試験 |
| 手元の `python3 -B r50/r50.20v/verify_expectations.py 115131c34…` と `r50/r50.20p/verify_budget_row.py` | 0 | 各 1 秒未満 | 上の「承認済みの期待の根拠の参照」 |

## test-audit の作成時の関門

| 試験・対照 | 観察可能な契約 | 捕まえる退行 | 既存の試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `named::export_checked_index_replay` と段 `named-input-checked-index-replay` | Range の検査済みの添字の射影を含む照会が出て、外部の証明書を両入口が採り、ずらした証明書を両入口が断る | 内部探索の拡張や書き出しの変更で照会が消える、射影の所属が変わる、再検査が証明書の前提を照合しなくなる | F-CONN 5 では Range に固有の照会が 0 件だった。`record-projection` は手書きの交換で、Range の標準の宣言を通らない | 不要。既存の `_named-input`・`check_named` に manifest の欄で分岐を足した |
| `formal_plan.py --self-test` の `_test_program_surface_counts` | 全プログラムのバッチの件数が群と分類ごとの固定と一致する | 群の間の入れ替え、分類の付け替え、集約と群の合計の食い違い | 既存の `check_programs` は合計だけを固定表の和と比べていた | 不要。`check_named.py` の関数を直接呼ぶ |
| `entry_failures_use_repository_relative_directories` | `NoMainFile` の除外の文字列が固定の入力表と同じ相対パスになる | 書き出しに作業木の絶対パスが戻る | 全件の書き出しは長い試験（ignored）で、work では走らない。照合の側は絶対パスも受け付けていた | 不要。書き出しと同じ補助を使う。直す前の `format!("entry: {error:?}")` は絶対パスになり、期待と一致しない |
| `lambdaDependentWith`（Rust）と `lambda-dependent-with`（Lean） | 結果型を書かないラムダの返却の位置の注釈が、推論した結果型を局所の分だけずらして書く | 番号をずらさない書き出しへの後退 | 既存の `lambdaWithMatch` は篩のない `Integer` で、番号のずれが出ない | 不要。直す前の書き出しは Rust の期待（`var 2`）と合わず、Lean は原本を拒否した（上の表） |

## 作業末の work

intelmacmini の作業木で、先に `--dry-run` を付けて選択を確かめた。`== stop:` は無く、fmt・lint_default・lib_default・tests_related（`--test desugar_export`）・source_rules・skill_generated・spec_tally・policy_selftest・formal_build を選んだ。見込みは lint が 1〜3 分、lib が約 1 分（4 コアの機械では長くなる）、formal_build が数分（`formal/.lake` を写したので既存のビルドの確かめだけ）だった。

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `bash scripts/check.sh --level work --base 115131c34708dc834263fc6570ddcd7324d22d01 --test desugar_export` | 0 | 658 秒 | `selected checks passed`。lib `2150 passed; 0 failed; 34 ignored`（293.89 秒）、`desugar_export` `100 passed; 0 failed; 4 ignored`（121.89 秒）。ログ 215,391 バイト、SHA-256 `cd5dc45ed4aedbe9ee0890b520cd9fb6680c90593bb3f874ee3faf48948689da` |
| 同じ基準で `--only policy_selftest` | 0 | 54 秒 | 上の実行の後に manifest の規則の文と文書を直したので、古くなった単位だけをやり直した。ログの SHA-256 `fcab5e62995a79534fecd72c9da1c34ccfa2a9ffe3387e5f43f6ca9097402a0f` |

上の二回の後に変えたのはコミットの作成だけである。最後の状態で `formal_plan.py --self-test` と `verify_expectations.py` も終了 0 だった。

## 段末の F-CONN で確かめること

| 段 | 確かめること |
|---|---|
| `desugar-export`（準備の書き出し） | `NoMainFile` の 3 入力の `excluded` に作業木の絶対パスが無いこと。`named::export_checked_index_replay` と `named::export_dependent_lambda_annotations` の成功 |
| `named-input-checked-index-replay` | 照会 6 件の `Benitoite.Range.CheckedIndex` の射影、Rust の証明 6 件、両入口の `used` 1、前提をずらした証明書の両入口での拒否 |
| `named-final` | `program surface counts: golden 1084 matched, random 50778 matched agree with the fixed counts` と `final input routing: 1832 inputs …`（相対パスとの完全一致の照合を通る） |
| `result-annotations` | `lambda-dependent-with` を含む 11 形。全件で、ラムダの番号のずらしによる新しい P1 の差が 0 件であること |
| `range-sources`・`range-budget`・`interval-manifest` | `decisionBy` と区間の材料の `expectations` の値を変えた後も成功すること |
| `prepare`・`verify` | 承認済みの期待の範囲外 24 行の新しい manifest の参照で準備が通ること（計画の差分台帳の `expectedSha256` を `3522949c…` に合わせる） |
| O118 | 書き出しの束の再走査で `K10.2b担当`・`pending-X02b`・`r50-dependent` が 0 件であること、残りの一致の行・欄ごとの判定、最初と最後の走査の件数 |
| 評価の S3・S4 | Range に固有の再生は `surface-all` ではなく名前付きの段で数える |

## intelmacmini に作ったもの

`~/src/benitoite-m014/` の下の `r50v`（作業木。`formal/.lake` を `repo` から、`target` を `r50pr-target` から写した）、`r50v.bundle`、`r50v.patch`、`r50v-*.log`、`r50v-work.{start,end,exit}`。作業木の `target/r50v-probe/` に試しの書き出しと照合の資料を置いた。`repo` とその `target/` は読んだだけで変えていない。mpgz690edgew では F-CONN 5 の合成を読んだだけである。

## 作業の時間

外側の時間は 14:47〜15:35（約 50 分）である。そのうち intelmacmini のビルドと検査の待ちは、初回のビルド約 4 分と作業末の work 約 11 分だった。

## 計画からのずれと申し送り

- ラムダの反例は再現したので、評価の最小の作業の表のとおり Rust の書き出しを直した（依頼の 5 は確かめて書くことだけを求めていた）。P1 の主張を弱める変更ではない。
- 承認済みの期待の 24 行の根拠の参照を更新した。判定の欄は変えていないが、承認の扱いは取りまとめが決める（[承認の節](../r50.20c/approval.md#manifest-の更新に伴う根拠の参照の更新r5020v)）。
- Range に固有の再生の固定入力は `surface-all` ではなく名前付きの段に置いた。全件の入力表（`routing-manifest.json`）に足すと、承認済みの期待の 29 行が根拠に持つ入力表のハッシュと、決めた `surfaceCounts` の golden 1,084 が変わるためである。評価の S3・S4 の集計（`surface-all` だけを読む）では、この入力は数えられない。
- 名前付きの段の照合は、未変換の入口が回 1 で照会を出し、バッチが回 0 で再利用する形を前提にしている。全比較の台本がこの入力をバッチの独立の照会（`_BATCH_WITHOUT_REUSE`）にすることはない。

## レビューの軽い所見の処置

RV-R50.20v（361734b53、重・中なし）の軽い所見を、同じ作業木で直した。

| 所見 | 処置 | 確かめたこと |
|---|---|---|
| 軽-1 ラムダの番号の修正の固定入力が一つの形だけ | `match-result-annotations.bnt` に `lambdaNestedDeclared`（`applyTwo` を足した）を、`export_annotation_rejection_sources` に `lambda-nested-declared` を足した。推論のラムダの中に結果型を宣言したラムダを束縛し、`with` の局所が 2 個（`scoped`・`again`）の後で外側の腕が `return m` する形である | Rust: 外側の `matchE.ret` が `r = var 4`、内側の宣言したラムダの `matchE.ret` が `r = var 1`、外側の早期返却 2 件が `var 4`。Lean（`test_result_annotations.py`）: 原本を受理し、外側の腕の番号を 3（`scoped`）にした対照を拒否。外側の腕で内側のラムダを呼ぶ形（`return exact(m)`）は、処理系が E0474 で断るので固定入力に使わなかった |
| 軽-2 台帳の draft の書き換えの記録 | [承認の節](../r50.20c/approval.md#manifest-の更新に伴う根拠の参照の更新r5020v) に、書き換え、起草案の再現（384,425 バイト、`9c2e6425…`）、比較の結果、取りまとめの確認を書いた。`verify_expectations.py` に起草案を作り直して台帳の draft と比べる確かめを足した | 起草 442 件が `approval` の欄（起草案は null）を除いて台帳と一致。範囲外の 24 行は残りの全欄が一致し、承認の証拠を足した 4 行は `evidence` が上位の集合 |
| 軽-3 ずらした番号の拒否が範囲の確かめだけで起きうる | `check_named.py` に `rotate_premises`（各項の番号を、同じ組合せの最大の番号までの範囲で一つ先の別の事実へ替える）を足し、ずらす変異と同じく両入口での拒否を求めた。共通の部分は `map_premises`・`refuse_tampered` に分けた | 範囲内の変異も、未変換の入口が `rejectedCertificates`（拒否 6）、バッチが準備の失敗で断った |
| 軽-4 段の照合が再生の照合の行を要求しない | `formal_plan.py` の `_check_gate` の名前付きの段で、manifest に `externalReplay` を持つ stem では要約の行（候補・ずらした番号・範囲内の番号の拒否）を要求する。自己検査 `_test_external_replay_gate` を足した | 自己検査で、固定の stem だけが要求され、要約の欠け・範囲内の拒否の欠け・別の stem の行の三つを断った |
| 軽-5 照会 6 の意味 | 本書と 07-04 に、一つの義務の候補 6 通り（優先度 0〜5）で、採るのは優先度 0 の 1 件と書いた。照合にも、6 件が同じ経路と添字で優先度が異なることを足した | 局所の段の要約が `(candidates of one obligation) … (priority [0])` |
| 軽-6 範囲の予算の判断者の名前 | `range-budget/expected.json` の `decisionBy` を `範囲の予算の固定期待の作成担当` にした | 読む台本は無い |

### 処置の後の検査

| コマンド（intelmacmini、作業木 `benitoite-m014/r50v`） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo test --test desugar_export result_annotations -- --include-ignored`（書き出し先を指定） | 0 | 約 6 秒 | 4 成功 |
| `python3 -B formal/tests/test_result_annotations.py formal/.lake/build/bin/surfaceCheck <書き出し先>` | 0 | 24 秒 | 12 形すべて原本を受理し対照を拒否 |
| `python3 -B scripts/check/formal_plan.py _named-input <書き出し先> checked-index-replay` | 0 | 15 秒 | `checked-index-replay: 6 Benitoite.Range.CheckedIndex queries (candidates of one obligation) proved by Rust, 1 certificate used at both entries (priority [0]); shifted premises rejected at both entries; rotated premises within range rejected at both entries`。この記録を `_external_replay_logged` が受理 |
| 手元の `formal_plan.py --self-test` | 0 | 約 6 秒 | `external replay gate: summary required for the fixed stems; 3 logs refused` を含む |
| 手元の `test_policy.py` | 0 | 約 44 秒 | 36 試験 |
| 手元の `verify_expectations.py 115131c34…`・`verify_budget_row.py` | 0 | 各 1 秒未満 | 起草 442 件の比較を含む |
| 起草案の再現 `formal_plan.py draft-surface-expectations --output <作業木内の新しい出力先>`（手元、Python だけ） | 0 | 0.2 秒 | 384,425 バイト、`9c2e6425dbc77a0fc885f51badc381703ee3b76fb7ec612857237980c1569ba9` |

### 処置の後の作業末の work

基準は `361734b53391ebcb693c9aa6da8c6f040fc0ed20`。`--dry-run` は `== stop:` なしで fmt・lint_default・lib_default・tests_related（`--test` なしなので全統合ターゲット）・source_rules・skill_generated・spec_tally・policy_selftest・formal_build を選んだ。

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| intelmacmini で `bash scripts/check.sh --level work --base 361734b53391ebcb693c9aa6da8c6f040fc0ed20` | 1 | 1,269 秒 | fmt・lint・lib（`2150 passed; 0 failed; 34 ignored`）は成功。tests_related は build_info から random_programs までの 29 ターゲットを走らせ、`random_programs::random_differential` だけが失敗した（`programs: 300, counterexamples: 0, elapsed: 142.19s`、60 秒の上限の超過）。ログ 233,713 バイト、SHA-256 `a71f7c1f67411ce1ea24994cfaaf84984097a188fef36138cf45c505540daeda` |
| intelmacmini で同じ基準に `--only tests_related,source_rules,skill_generated,spec_tally,policy_selftest,formal_build` と、走らなかった 14 ターゲット（reference_examples から vm_reference_cells まで）の `--test` | 0 | 438 秒 | `selected checks passed`。14 ターゲットの 15 の結果で 294 成功・失敗 0。ログ 28,610 バイト、SHA-256 `096e895717482409e665d3a0ea9c0e7c624a1624c4a0defd5214a657b798dada` |
| mpgz690edgew の別の作業木（同じ版と差分）で `cargo test -p benitoite --test random_programs` | 101 | 152 秒 | `counterexamples: 0, elapsed: 75.37s` で、同じく 60 秒の上限の超過。ほかの 6 試験は成功。ログの SHA-256 `1b316c6b…` |
| mpgz690edgew の同じ作業木を基準 `361734b53` に戻して `random_differential` | 101 | 103 秒 | `counterexamples: 0, elapsed: 75.89s`。処置の前の版でも同じ所要なので、超過は機械の速さによる。ログの SHA-256 `2195dfa9…` |

`random_differential` は反例 0 で、上限の超過だけが残った。checks.md 第 5 節に従い、予算と seed は緩めていない。この作業で使ってよい二機（intelmacmini・mpgz690edgew）はどちらも上限の 60 秒に届かないので、速い機械（手元の m4macmini など）での同じ条件の実行は取りまとめに渡す。今回の差分は `tests/desugar_export/` と比較の台本・文書だけで、`random_programs` の経路を変えていない。


## 取り込みの後の作業末の検査（取りまとめ）

統合の枝の `528b76932`（R50.20v の取り込み）を、m1macmini の作業木で検査した。予算を 180 秒に上げた `random_differential` を含む。

| コマンド | 終了 | 外側の時間 | 選ばれた単位 |
|---|---|---|---|
| `bash scripts/check.sh --level work --base c1f523d7f1be7ad801d614457c38499626e57881` | 0 | 3,824 秒 | fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・policy_selftest・formal_build（作業木を新しくしたので Lean の全体のビルドを含む） |
