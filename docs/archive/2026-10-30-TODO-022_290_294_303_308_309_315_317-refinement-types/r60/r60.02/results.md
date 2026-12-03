# R60.02 の結果

基準 B_WORK は `793cb85188db1c847378387cfbb13f28ef2d48d8`（R60 の統合の枝 `m014/r60-int` の先頭。R60.01・01b・01c・L.01 を取り込み済み）、作業ブランチは `m014/r60.02` である。単位の定義は [units.md](../units.md) の R60.02 の行、注記の形は [signatures.md](../signatures.md) 第1.1節・第1.2節・第3節、表示の規則は [r60.01/results.md](../r60.01/results.md) に従った。ビルドと試験は m1macmini の作業木 `~/src/benitoite-m014/r602` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

E0474 の主文・符号・主位置・件数は変えず、注記と修正案を足した。受理と拒否は変えていない（第4節）。

### 1.1 注記と修正案の確定した文（`diag/codes.rs` の E0474）

| 鍵 | 文 |
|---|---|
| `required` | ``the destination requires `{predicate}` `` |
| `required_type` | ``the destination type is `{ty}` ``（頂上に篩の無い行き先。判定をしていない箇所だけが使う） |
| `required_hidden` | `the destination's refinement condition refers to a call argument or an unnamed value, so it is not shown` |
| `position` | `required by {position}` |
| `because` | `{because}`（理由の種類の文をそのまま入れる。第3節の推す案 2） |
| `known` | `known facts: {facts}` |
| `counterexample` | `counterexample: {assignments}` |
| `unproved` | `the known facts do not imply the condition; no counterexample was confirmed ({reason})`。`{reason}` は `UnrealizedReason::text` |
| `absent_local` | `the condition refers to a local value that is not visible here, because it is bound inside a block or call that has ended` |
| help `check` | ``check the value at runtime with `Refinement.check` and handle the failure`` |
| help `annotate` | `state the needed fact in an annotation where the value is bound` |
| 既存の `contravariant_slot`・`inner_slot` | 変えない |

説明（`explain` と生成 Skill が引く）の末尾に、注記が示すものと、反例は具体値で確かめたときだけ示すことの一文を足した。

`{position}` の文（`typeck/text.rs` の `position_text`・`reason_position`）:

| 位置 | 文 |
|---|---|
| 呼び出しの引数（名前の頭の関数） | ``argument `{name}` of `{function}` `` |
| 構成子の引数 | ``argument {index} of constructor `{constructor}` ``（1 から数える） |
| record の欄（全体の篩の葉が読む欄） | ``field `{field}` of `{record}` `` |
| 関数の結果（結果型のスロットを外へ出せない呼び出し、関数の本体） | ``the result of `{function}` `` |
| record 全体の篩で欄を読まない葉 | ``the refinement of record `{record}` `` |
| 束縛・定数の注釈、return、ラムダの結果、resume、handle、if・match の合流、リストの要素など | E0401 の `because_*` の文（`because` の鍵で、型の不一致と同じ文） |
| 名前の頭を持たない呼び出しの引数 | E0401 の `because_call_arg`（``argument {index} must match the parameter type of the called function``） |
| 名前の頭を持たない呼び出しの結果 | `required by the result type of the call` |
| そのほかの理由の種類（効果・補間・try・with・die・lazy・型クラスの制約・`Failure.Fail` の型など） | `required by` に続く句を一つずつ定めた（`reason_position` の全ての腕） |

`ReasonKind` の全 41 種を `Body::refine_site` と `reason_position` の両方で `_` を使わずに挙げた。対応の無い種類が残らないことは、コンパイラの網羅の検査と第2.1節の lib の試験で確かめた。

### 1.2 E0474 を作る 6 か所と付けた注記

| 場所（今の版の関数） | 開始版の行 | 付けた注記 | 判定の材料 |
|---|---|---|---|
| `typeck/context.rs` の `reject_slot_call` | 2479 | 既存の `contravariant_slot`／`inner_slot` の後に `position`（呼ばれる関数の結果） | `ProofOutcome` が無いので `required`・`known`・`counterexample`・`unproved`・修正案を付けない |
| `typeck/context.rs` の `finish_refine_obligations` の、位置の引けなかった断った呼び出しの最初の義務 | 3197 | 既存の注記の後に `position`（その義務の理由） | 同上 |
| 同、文脈に無い局所を除けない義務（型の層を除けない） | 3220 | `required`（または `required_type`・`required_hidden`）、`position`、`absent_local` | 判定をしていないので `known`・`unproved`・修正案を付けない |
| 同、義務の文脈を作れない（文脈の節の型の層を除けない） | 3375 | 3220 と同じ | 同上 |
| 同、判定の結果（`Decision::Refuted`・`Unproved`） | 3618 | `required`、`position`、`known`、`counterexample`（`Refuted`）か `unproved`（`Unproved`）、help `check`・`annotate` | `ProofOutcome` と拒否した葉 |
| `typeck/solve/layers.rs` の隠れた層の衝突 | 822 | 既存の `HIDDEN_LAYER_CONFLICT` を先頭に保ち、`position` を足した | `ProofOutcome` が無い |

開始版の行は units.md の 2506・3224・3247・3402・3643 が R60.01 の後の 2479・3197・3220・3375・3618 に移ったものである。

判定の結果の箇所の材料の作り方:

- `required` は、拒否した葉が求める篩型の述語である。`RefineVerdict::NotProved` の葉の番号から、判定と同じ経路の選び方で葉を引き直す（`typeck/refine_check.rs` の `failing_goal`。値の項の経路の頂上は行き先の型、型の経路が分解できればその葉、できなければ値の項の経路の基の型への分解の葉）。引き直しは拒否の診断を作るときだけで、判定の steps の外である。述語は R60.01 の `Ty::show` と同じ書式（`types/mod.rs` の `show_refinement_pred`）で描き、描けない述語（引数のスロット・外側の値の番号・名前の無い局所を読む）は `required_hidden` にする。
- `known` は、判定に使った閉包の文脈（`relevant_out_context`）の事実である。束縛の篩は束縛の名前を自己として描き（`0 <= count`）、事実の節はそのまま描く。自明な `true` の事実は示さない。描けない事実（引数のスロットの型の篩など）は落とさず「`N that refer to call arguments or unnamed values`」と数で示す。8 件を超えた分は `and {count} more`。事実が無ければ `none`。
- `counterexample` は `Counterexample.assignment` の全ての変数を `name = value` で並べる。自己（番号 0）は `required` の述語の束縛子の名前、局所は束縛の名前、引数のスロットは `argument {n} of the call`、関数型の引数の番号は `parameter {k} of the function type` で示す。値は型の表示と同じ書式で描き、全体を 4096 バイト（`…` を含む）で切る。`Unproved` の候補（`UnrealizedReason` の 8 種）を反例と呼ばない。

### 1.3 変えた関数と行数（`git diff --numstat`、開始版から）

| ファイル | 追加 | 削除 | 関数 |
|---|---:|---:|---|
| `src/typeck/text.rs` | 289 | 0 | 新規: `RefinePosition`・`RefineSite`・`RequiredCondition`・`KnownFacts`・`RefineCondition`・`refine_failure`・`position_text`・`reason_position`・`known_facts`・`assignments`・`truncate_display` と定数 |
| `src/typeck/context.rs` | 289 | 24 | 新規: `with_refine_names`・`refine_site`・`record_field_position`・`slot_call_site`・`refine_condition`・`refine_site_diagnostic`・`absent_local_diagnostic`・`refuted_diagnostic`。変更: `reject_slot_call`、`finish_refine_obligations` の 4 か所。`Body` に欄 `refine_arg_positions`・`refine_field_positions`・`refine_call_callees` |
| `src/typeck/calls.rs` | 32 | 0 | 新規: `argument_refine_position`。`resolve_arguments` で引数の位置と呼び出しの頭を記録 |
| `src/typeck/records.rs` | 24 | 3 | 新規: `field_refine_position`。`add_whole_obligation` で葉が読む欄の位置を記録 |
| `src/typeck/refine_check.rs` | 27 | 0 | 新規: `failing_goal` |
| `src/typeck/solve/layers.rs` | 7 | 4 | 隠れた層の衝突の E0474 |
| `src/types/mod.rs` | 28 | 0 | 新規: `show_refinement_pred`・`show_refinement_term`・`show_local_name`（既存の表示の関数の薄い入口） |
| `src/diag/codes.rs` | 13 | 2 | E0474 の鍵と説明 |
| `src/typeck/tests/refine_check.rs` | 152 | 0 | 試験 1 件（第2.1節） |
| `skill/references/diagnostics.md` | 13 | 2 | `gen_skill` の生成物 |

位置の記録は篩に関わる呼び出し（`refinement_free` でない）と、全体の篩を持つ record の構築だけで行う。篩を書かない本体の呼び出しには表の項目を足さない。

## 2. 検査

### 2.1 局所の試験

| コマンド（m1macmini の作業木） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -q -p benitoite --lib` | 0 | 約 1 分 | 誤り・警告なし |
| `cargo test -q -p benitoite --lib -- typeck::tests::refine_check` | 0 | 58 秒（23:33:16〜23:34:14） | 168 件成功、1 件 ignored |
| `BENITOITE_BLESS=1 cargo test -q -p benitoite --test golden` | 0 | 約 2 分 | 2 件成功（作り直しの内容は第3節） |

足した試験（test-audit の作成時の関門に従った）: `typeck::tests::refine_check::refine_rejection_positions_cover_every_reason_kind`。`ReasonKind` の全 41 種と名前で示す 4 種の位置について、`refine_failure` が位置の注記を一つだけ付け、型板の鍵や `{…}` を残さず、判定の材料を渡さない箇所に修正案を付けないことを確かめる。持ち主の境界は `refine_failure` である。注記の全体の形（順・既知の事実・反例・候補不足）は golden が確かめるので、lib の試験に重ねていない。

### 2.2 作業末の work

先に `--dry-run` で選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。formal_build は選ばれない）。

```sh
bash scripts/check.sh --level work --base 793cb85188db1c847378387cfbb13f28ef2d48d8 \
  --test golden --test refinement_domains --test property_library
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `73e515880028cb7e8cb6b4db6a0a986a0b0460f3` | 0 | 6 分 4 秒（23:37:50〜23:43:54） | fmt・clippy（lint_default）成功、lib 2,153 件成功（ignored 34）、`golden` 2・`property_library` 21（ignored 2）・`refinement_domains` 81 件成功、source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

この後の変更は、コードのコメントの根拠の節名（存在しない節「02-10「E0474 の注記」」を既存の「02-10「診断コード」」へ、12 行）と本記録だけである。コメントだけの変更なので work をやり直していない（fmt の結果も変わらない行の短縮である）。

## 3. 書き直した・足した `.diag.json`

`BENITOITE_BLESS=1` の作り直しの差分を全件読んだ。(1) 文言・注記・修正案だけが変わった行 1 件、(2) 符号が変わった行 0 件、(3) 件数・位置が変わった行 0 件である。足した golden 10 件は新しい入力である。

作り直しの実行は、この単位と無関係な環境に依る出力 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した。これらは採らずに元へ戻し、`BENITOITE_BLESS` なしの `--test golden`（work の tests_related）が通ることで元の期待のままで良いことを確かめた。

| パス（`crates/benitoite/testdata/`） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `types/refinement-pending-obligation.diag.json` | 307 | `63496a83251020a93dccf1d0b98855b6831d519741cd5688184df0f8c4bac4ae` | 622 | `0534244e41255cc5851a24209a2e635fdc9999151eb41c76e20c98498213f5c1` |
| `types/refinement-e0474-absent-local.diag.json`（新規） | — | — | 1161 | `15fed64b0c42f555e735fcdc08caa9938fdb5e2645fde43a332bf068e4554711` |
| `types/refinement-e0474-argument.diag.json`（新規） | — | — | 635 | `2fd266df881ef88d721f12776b939f431a589cac2ff56273a95120a518c07f7a` |
| `types/refinement-e0474-const.diag.json`（新規） | — | — | 611 | `0244630a9fb352cabe9915efb3b61d3ac2255f5d25c91bd636b4e0e9a9f1c8be` |
| `types/refinement-e0474-constructor-argument.diag.json`（新規） | — | — | 643 | `35c1ca92b73626b4d87a4f3bf60df6de672143c589ca3a09ed2032be02cddbd1` |
| `types/refinement-e0474-field.diag.json`（新規） | — | — | 754 | `01e68d9d415f9fa2e512fb654b1b77991bda71e69cf05344b2ad81b81e126aff` |
| `types/refinement-e0474-known-facts-limit.diag.json`（新規） | — | — | 806 | `a4fa313be4bbcfcb6da559a96bae29a1c08a8aed7295c01bfead0c94dd8324de` |
| `types/refinement-e0474-record-unproved.diag.json`（新規） | — | — | 754 | `d896f4b571739fa2644ba17c307b7e7c57700383703c6bb9c6b97701da9ab64f` |
| `types/refinement-e0474-slot-contravariant.diag.json`（新規） | — | — | 1088 | `dbbe3137383f545d37ee1a0061892419295650a835dfd9d703a635ae26e22e61` |
| `types/refinement-e0474-slot-inner.diag.json`（新規） | — | — | 530 | `4a682f2a354d60f2c893669545d6bb40b1642cf25777bd46441a8ed43f87de10` |
| `types/refinement-e0474-unproved-string.diag.json`（新規） | — | — | 803 | `1af456eb3b3167b01b0d29a0cc2733f92ac5b7618c2424b6bde8b4055254296b` |

`refinement-pending-obligation.diag.json` は、R50.20c の F-CONN の承認済みの期待（`r50/r50.20c/expected.json` 441 行）が旧の大きさと SHA-256 を証拠に固定している。.23 が上の表の新しい値で再固定する。

足した golden と、確かめる箇所・位置:

| golden（`types/refinement-e0474-*`） | 箇所 | 位置・注記 |
|---|---|---|
| `argument` | 判定（`Refuted`） | 名前の頭の関数の引数、既知の事実 `count < 10`、反例 `v = 0, count = 0` |
| `constructor-argument` | 判定（`Refuted`） | 構成子の引数（E0416 は出ない形にした） |
| `field` | 判定（`Refuted`） | record の欄。述語が引数のスロットを読むので `required_hidden`、描けない事実の数 |
| `const` | 判定（`Refuted`） | 定数の注釈（`because_const_annotation`） |
| `known-facts-limit` | 判定（`Refuted`） | return（`because_return`）、既知の事実 10 件のうち 8 件と `and 2 more` |
| `record-unproved` | 判定（`Unproved`） | record 全体の篩、候補不足と理由 `a key of the candidate cannot be realized` |
| `unproved-string` | 判定（`Unproved`） | 候補不足と理由 `the string byte length is inconsistent with its character length` |
| `absent-local` | 文脈に無い局所を除けない義務（3220）と判定 | `required_type`・if の合流（`because_if_branches`）・`absent_local`、修正案なし |
| `slot-contravariant` | `reject_slot_call`（`contravariant_slot`）と判定 | パイプの呼び出しの結果 ``the result of `mk` ``、局所の関数値の引数 ``argument `x` of `h` `` |
| `slot-inner` | `reject_slot_call`（`inner_slot`） | パイプの呼び出しの結果 ``the result of `wrap` `` |
| （既存）`refinement-pending-obligation` | 判定（`Refuted`） | 束縛の注釈（`because_bind_annotation`） |

## 4. 受理の変化

0 件である。根拠: 作り直した既存の golden 1 件は注記と修正案だけが変わり、符号・主位置・件数は同じである。work の `golden`・`refinement_domains`（E0474 を名指しする期待 30 余件を含む）・`property_library` と lib 全件が、期待を変えずに通った。足した golden 10 件は新しい入力である。変更は診断を組み立てる経路（誤りを出すときだけ通る関数と、篩に関わる呼び出しの位置の記録）に限り、判定・義務・文脈の作り方は変えていない。

## 5. 推す案で進めた点

1. `refine_failure` に第 5 引数 `condition: Option<&RefineCondition>` を足した。signatures.md 第3節の署名（`builder`・`outcome`・`site`・`names`）では、求める条件の述語と既知の事実を作れないためである。`ProofOutcome` は判定の結果と会計だけを持ち、行き先の型と文脈は義務（`RefineOutcome`）の側にある。また `ProofOutcome` の無い 3220・3375 も `required` を付ける。`RefineSite` と `RefinePosition` の名前と、signatures.md の欄は変えていない。`names` は R60.01 が広げた `TyNames` を使い、`DisplayNames` という型は作っていない（R60.01 も作っていない）。
2. 理由の種類で示す位置は、E0401 の `because_*` の型板を実行時に引いて埋め、E0474 の `because`（`{because}`）の鍵で一つの注記にした。signatures.md 第1.2節の「既存の `because_*` の文」を、E0474 の表に二十余りの文を写さずに使うためである（`diag/codes.rs` を並行の R60.08 と同時に書く行を減らす意図もある）。生成 Skill の参照には `because`: `{because}` と出る。
3. `RefinePosition` の `Contravariant`・`Invariant`・`EffectRow` は足していない。作る箇所が .05（F3 の位置）であり、作らない構成子を置くと dead_code の警告になるためである。`Annotation(ReasonKind)` を、名前で示せない位置の受け皿にした。
4. 名前の頭を持たない呼び出し（括弧の頭・式の頭）の引数は `because_call_arg`、結果は `the result type of the call` で示し、位置を落とさない。パイプの呼び出しは呼び出しの頭の名前の表（`refine_call_callees`）で関数の名前を示す（呼び出しの計画 `CallPlan.direct_callee` はパイプで `None` のため）。
5. 判定をしていない 3220・3375 に、頂上に篩の無い行き先は `required_type`（型全体の表示）を付けた。頂上の述語を一つに選べないためである。修正案は付けていない。
6. 単位の編集範囲に挙がっていない `typeck/calls.rs`・`typeck/records.rs`・`typeck/refine_check.rs`・`types/mod.rs` を変えた。引数・欄・結果の名前は義務を作る時点にしか無く、拒否した葉の引き直しと述語の表示は既存の関数の入口を足すだけで済むためである。

## 6. 計画からのずれと申し送り

- **作れなかった golden**: 6 か所のうち、位置の引けなかった断った呼び出しの最初の義務（3197）、義務の文脈を作れない義務（3375）、隠れた層の衝突（`layers.rs`）は、ソースから出す入力を見つけられなかった（探りは m1macmini の `~/src/benitoite-m014/r602-probes` の 25 本）。前者は呼び出しの式の位置が常に引けるので出ない見込みで、後の二つは R10b の結果型の閉じ方と三相化の後に、試した形（ブロックの外へ出る関数値、Reference の不変の位置、合流）では別の箇所が先に断るか受理された。三つとも同じ補助の関数（`refine_site_diagnostic`・`absent_local_diagnostic`）を通り、3375 は golden のある 3220 と同じ関数で組み立てる。完了条件の「6 か所に一件ずつ」はこの 3 か所で満たしていない。
- **resume・handle の位置の golden** は足していない。文は `because_resume`・`because_handle` で、lib の試験が文の有無を確かめる。
- **.05 へ**: (1) 関数型の引数の中（反変）の葉でも `required` は行き先の述語を「destination requires」と述べる（例: `apply(f: mk(n: 5))` で ``the destination requires `5 < v` `` と ``argument `f` of `apply` ``）。反変の位置の語（`Contravariant`）を足すときに、この文の主語も合わせて直す。(2) 引数のスロットを読む述語・事実・反例の変数（record の欄の値 `argument 1 of the call = 0`、依存する引数）は、呼び出しの引数の名前や欄の名前で描けるとよい。今は `required_hidden`・数・`argument {n} of the call` で落とさずに示すに留めた。
- **.23・K10 へ**: `refinement-pending-obligation.diag.json` の証拠の再固定（第3節）。足した golden 10 件は、F-CONN の全件の書き出し（`export_desugar_corpus` が `testdata` を走査する）の新しい入力になり、承認済みの期待に行が無い。Rust の拒否（E0474）の行として期待に加える必要がある。
- **.22 へ**: 02-10 に E0474 の注記（鍵・位置の語・既知の事実と反例の示し方・判定をしていない箇所に候補不足と述べないこと）を書く。今の 02-10 には E0474 の節が無いので、コードのコメントは根拠を 02-10「診断コード」で示した。節を足したら、コメントの根拠をその節へ改めるとよい。
- **.03・.04 へ**: E0475 と表現外は変えていない。`Decision::Unknown` の E0475 は従来どおり注記なしである。

## 取りまとめの追記（RV-R60.A の軽-1、2026-11-27、R60.A-fix）

隠れた層の衝突（`typeck/solve/layers.rs` の `show_type_with` の比較）は、二つの型の表示が一致するときだけ E0474（`HIDDEN_LAYER_CONFLICT`）、違えば E0401 を選ぶ。表示の規則を変えると、同じ入力で符号の選び方が変わりうる箇所である。R60.01 は局所を含む層を束縛の名前で示し、名前を引けない範囲変数を `[_]` にした。R60.A-fix は依存する関数型の中の葉の述語、述語のリテラル、`<>` の表示を変えた（[R60.A-fix の記録](../r60.a-fix/results.md)の第1節の軽-1）。符号の選び方は変えていない（R60 は J-R60-2 の外の符号の変化を許さない）。上の第6節の「作れなかった golden」のとおり、この箇所へ届く入力は見つかっていない。入力から届かないことを .21 の対応表で確かめる項目として K10 へ渡す。`HIDDEN_LAYER_CONFLICT` の「omitted from this type display」は、局所の層を示すようになった後は、引数のスロットの層だけを指す。
