# R60.05 の結果

基準 B_WORK は `4309d0674990850f0b37d602c194d358dddd81d5`（R60 の統合の枝 `m014/r60-int` の先頭。群 A の R60.01〜.04・.06〜.08 と L.01 を取り込み済み）、作業ブランチは `m014/r60.05` である。単位の定義は [units.md](../units.md) の R60.05 の行、位置の語は [signatures.md](../signatures.md) 第1.2節・第3節、O069 の位置の表は [r10b/r10b.08/results.md](../../r10b/r10b.08/results.md) 第4.1節の 14 行に従った。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r605` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

E0474・E0401・E0454 の主文・符号・主位置・件数は変えず、注記だけを足した。受理と拒否は変えていない（第4節）。

### 1.1 仕組み

- 構造の分解（`typeck/refine_check.rs` の `Decomposer`）に、位置を記録する経路を足した。判定の経路（`decompose`）は記録を持たず（`trace: None`）、型を写さない。拒否の診断を作るときだけ、`trace` が同じ分解を記録付きでやり直し、葉ごとの型の位置（`TypeStep` の列、外側が先）と、断った位置と比較の種類（`MismatchPoint`）を返す。`.02` の `failing_goal` と同じく判定の steps の外で行う。
- `failing_path`・`mismatch_point` は `failing_goal`・`combine_routes` と同じ経路の選び方で葉と不一致を引き直す。
- E0474（判定の結果の箇所 `refuted_diagnostic`）は、求める条件と行き先の位置の注記の直後に、通った型の位置を外側から一段ずつ示す。比べる向きが反対の段（関数型の引数、反変の型引数）が奇数個なら、行き先の位置を `RefinePosition::Contravariant` で包み、求める条件を元の値の側の型の条件として述べる（`.02` の申し送り (1)「反変の位置でも destination requires と述べている」への対処）。
- 分解が断った義務の E0401・E0454（`finish_refine_obligations` の `RefineVerdict::Mismatch`）に、行き先の位置・型の位置・断った比較（不変の型引数・効果の行・Fail の型・範囲の添字）の注記を足した。今までは注記が無かった。
- 型の位置の語の型板は E0474 の表に一度だけ置き、E0401・E0454 の注記も同じ型板から作る（`.02` が E0474 の `because` に E0401 の `because_*` を引いたのと同じ形）。これで F3 の位置は E0474 と E0401 で同じ語になる。

### 1.2 確定した英語の文

E0474 の表に足した鍵（`diag/codes.rs`）:

| 鍵 | 文 |
|---|---|
| `required_flipped` | ``the given value's type requires `{predicate}` here, so the destination's type must guarantee it`` |
| `required_flipped_hidden` | `the given value's type has a refinement condition here that refers to a call argument or an unnamed value, so it is not shown` |
| `in_parameter` | ``in parameter `{name}` of the function type, which is checked in the opposite direction`` |
| `in_result` | `in the result of the function type, which is checked in the same direction` |
| `in_type_argument` | ``in type argument {index} of `{container}`, which is checked in the same direction`` |
| `in_type_argument_opposite` | ``in type argument {index} of `{container}`, which is checked in the opposite direction`` |
| `range_index` | ``the scope of `{container}` must cover the scope of the given value`` |

`{index}` は 1 から数える。`{container}` はその段の行き先の側の型を `Ty::show`（生成 Skill の署名と同じ表示の関数）で描く。

`{position}` に埋める位置の文（`typeck/text.rs` の `position_text`。`required by {position}` の型板で示す）:

| 位置 | 文 |
|---|---|
| `RefinePosition::Contravariant(inner)` | `inner` の文（求める条件の鍵だけを `required_flipped` に替える） |
| `RefinePosition::Invariant { ty, index: Some(n) }` | ``type argument {n} of `{ty}`, which must be equal`` |
| `RefinePosition::Invariant { ty, index: None }` | ``the type arguments of `{ty}`, which must be equal`` |
| `RefinePosition::EffectRow { effect }` | ``the effects of the function type, which must cover `{effect}` ``（`{effect}` は関数型の `uses` の後と同じ書式） |
| Fail の型の不一致 | 既存の ``the error type of `Failure.Fail`, which must be equal``（`ReasonKind::FailureType` の文） |
| ハンドラの節・resume | 既存の `because_resume`・`because_handle`（変えない） |

説明の文（`explain` と生成 Skill）: E0474 に「型の位置を外側から順に、同じ向きか反対の向きかとともに示す」一文、E0401 に「関数型や型引数の中の違いでは、注記が囲む位置と断った比較を示す」一文を足した。

注記の例（golden `types/refinement-o069-list-parameter`）:

```text
= note: the given value's type requires `0 < v` here, so the destination's type must guarantee it
= note: the value must match the type annotation
= note: in type argument 1 of `List[function(x: Integer) -> Integer]`, which is checked in the same direction
= note: in parameter `x` of the function type, which is checked in the opposite direction
= note: known facts: none
= note: counterexample: v = 0
```

### 1.3 変えた関数と行数（`git diff --numstat 4309d0674`、コードと試験）

| ファイル | 追加 | 削除 | 関数 |
|---|---:|---:|---|
| `src/typeck/refine_check.rs` | 253 | 35 | 新規: `TypeStep`・`MismatchPoint`・`DecomposeTrace`・`trace`・`Decomposer::fail`・`Decomposer::decompose_within`・`first_unequal`・`failing_path`・`mismatch_point`。変更: `Decomposer` の欄（`path`・`trace`）、`decompose`・`push_leaf`・`decompose_con`・`decompose_data`・`decompose_builtin`・`decompose_fn`・`compare_telescope`・`cover_effects`（断る箇所を `fail` に、型の位置を下りる箇所を `decompose_within` に） |
| `src/typeck/text.rs` | 192 | 1 | `RefinePosition` に `Contravariant`・`Invariant`・`EffectRow`。新規: `refine_failure_in`・`mismatch_notes`・`path_is_flipped`・`path_notes`・`position_note`・`refine_extra`・`show_effects`・`USES_SEPARATOR`。変更: `refine_failure`（反対の向きの求める条件）、`position_text`（三つの腕） |
| `src/typeck/context.rs` | 30 | 12 | 変更: `refuted_diagnostic`（型の位置と向き）、`finish_refine_obligations` の `RefineVerdict::Mismatch` の腕（注記） |
| `src/diag/codes.rs` | 9 | 2 | E0474 の鍵 7 個と説明、E0401 の説明 |
| `src/typeck/tests/refine_check.rs` | 344 | 0 | 試験 1 件（第2.1節） |
| `skill/references/diagnostics.md` | 9 | 2 | `gen_skill` の生成物 |

## 2. 検査

### 2.1 局所の試験

| コマンド（mpgz690edgew の作業木） | 終了 | 結果 |
|---|---:|---|
| `cargo test -q -p benitoite --lib -- typeck::tests::refine_check` | 0 | 170 件成功、1 件 ignored（14 秒） |
| `BENITOITE_BLESS=1 cargo test -q -p benitoite --test golden` | 0 | 2 件成功（作り直しの内容は第3節） |
| `cargo run -q -p benitoite --example gen_skill` | 0 | `skill/references/diagnostics.md` だけが変わった |
| `python3 notes-match.py target/debug/benitoite <golden の入力 18 本>`（[notes-match.py](notes-match.py)） | 0 | 18 本とも、文章の形式の `= note:` の列と JSON の `notes` の列が同じ（第5節） |

足した試験（test-audit の作成時の関門に従った）: `typeck::tests::refine_check::function_position_notes_follow_f3`。O069 の位置の表の 14 行と、不変の型引数（Reference・Map の鍵）・共変の位置の中の不変の型引数・引数の中の引数・data の反変の型引数の 5 行について、`trace` が記録した位置から作る注記の全文を、02-05「篩の検査の診断コード」の規則から書いた期待と比べる。受理の行は葉も不一致も無いこと、葉の行は記録付きのやり直しの葉の数が `decompose` と同じであること、断る行は `decompose` の `Mismatch` の種類が期待どおりであることも確かめる。持ち主の境界は `trace` と `refine_failure_in`・`mismatch_notes` である。既存の `function_positions_follow_f3`（葉と `Mismatch` の型）と重ならないよう、この試験は注記の文と位置の記録だけを見る。

### 2.2 作業末の work

先に `--dry-run` で選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally）。

```sh
bash scripts/check.sh --level work --base 4309d0674990850f0b37d602c194d358dddd81d5 \
  --test golden --test refinement_domains --test named_arguments --test skill_docs
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `4610fdc6f` | 1 | 52 秒（02:43:45〜02:44:37） | lint_default が失敗（`let _ =` の `let_underscore_must_use`、`wildcard_enum_match_arm`、`clone_on_copy`。いずれも `refine_check.rs` の足した行） |
| 2 | `3713cd814a44d9e6f4db1a9fb50eb43e2815c949`（1 回目の修正を含めたコミット） | 0 | 4 分 41 秒（02:46:36〜02:51:17） | fmt・clippy（lint_default）成功、lib 2,157 件成功（ignored 34）、`golden` 2・`named_arguments` 22・`refinement_domains` 81・`skill_docs` 8 件成功、source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

1 回目の失敗の修正: `trace` は断った結果を読み、位置を引けない不一致も `MismatchPoint::Shape` として残す（注記を黙って落とさない）。`mismatch_point` の `match` を `if let` に、`to_con.clone()` を `*to_con` にした。局所の clippy（同じ構成）が通ることを確かめてから work をやり直した。

## 3. 書き直した・足した `.diag.json`

`BENITOITE_BLESS=1` の作り直しの差分を全件読んだ。既存の golden は (1) 注記だけが変わった行 1 件、(2) 符号が変わった行 0 件、(3) 件数・位置が変わった行 0 件である。足した golden 17 件（うち `.diag.json` を持つもの 16 件、受理の 1 件は `.diag.json` を持たない）は新しい入力である。

作り直しはこの単位と無関係な環境に依る出力 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した。採らずに元へ戻し、work の tests_related（`BENITOITE_BLESS` なしの `--test golden`）で元の期待のまま通ることを確かめる。

| パス（`crates/benitoite/testdata/`） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `types/refinement-e0474-absent-local.diag.json` | 1161 | `15fed64b0c42f555e735fcdc08caa9938fdb5e2645fde43a332bf068e4554711` | 1302 | `a7ae73fb8492cf73fb0eb50b951ce19466e6733692db6b18b5e2e8aa9ebae86d` |
| `types/refinement-o069-data-contravariant.diag.json`（新規） | — | — | 758 | `6ff847703b205e8742fa89f257e3a6785115be2f38761f0b1d815933fa000573` |
| `types/refinement-o069-data-invariant.diag.json`（新規） | — | — | 461 | `ee49dc65422f819dfce429f570b8992d37c7499a81edb3fd0f57a0f3beef028b` |
| `types/refinement-o069-dependent.diag.json`（新規） | — | — | 823 | `0859973c7d03673d62c0d7737c185beef4d38cd54b9c7da0600510dc707f7edf` |
| `types/refinement-o069-fail-shrink.diag.json`（新規） | — | — | 678 | `96e720407bb7eaedca63f16eff4ac72f979b2fa1cd7c67e6412e1560e3e7b8d1` |
| `types/refinement-o069-fail-type.diag.json`（新規） | — | — | 507 | `c176eeb023b15b2b9701285cc7d7227b3c49f872728d9474fbbb6e72f7b018a7` |
| `types/refinement-o069-list-parameter.diag.json`（新規） | — | — | 863 | `f1c1c7534f0a9f62e73669b30864bc384a159c67426477c933ab5c364fdbea8a` |
| `types/refinement-o069-map-key.diag.json`（新規） | — | — | 474 | `233ffb6340acbb26e231971e2971cc9424faec037700b62583fd469f5d1c13f6` |
| `types/refinement-o069-names.diag.json`（新規） | — | — | 561 | `3736dd41ba0dd38125b7cc5f686aa7893553a1bd83a47bf3189f55f50f1c5f79` |
| `types/refinement-o069-option-in-result.diag.json`（新規） | — | — | 823 | `82c55224a0e49bbd1cdf75234821220f645bdb7aeaf4402926d6a4c5b081dcf2` |
| `types/refinement-o069-parameter-of-parameter.diag.json`（新規） | — | — | 789 | `ecb442eb80566b7080b5653fbf9cb5b4ee8efa97db2a0f71edd214ea1ac9ddc1` |
| `types/refinement-o069-parameter.diag.json`（新規） | — | — | 749 | `9e3bdd1c4aa4a65d2d9de28321a28f3ab86a9defb457586e3f66e7dafafe2645` |
| `types/refinement-o069-reference.diag.json`（新規） | — | — | 470 | `05c546591ac70626eb31e9e3701288e7d516742350c868571e085f16c9312966` |
| `types/refinement-o069-result.diag.json`（新規） | — | — | 720 | `cd18833d4b8e3803a6d67d00eafd4ac46a9c4f38123b90dc32fb100d55226b9b` |
| `types/refinement-o069-resume.diag.json`（新規） | — | — | 642 | `7426417deefcf782e592f31b612bcb313a4d4012bb6b230668af4678c94a3090` |
| `types/refinement-o069-set.diag.json`（新規） | — | — | 446 | `a21a72f93ce6abd1b9c541c193f7103b6dea57dcda036cb2bc231300966682e9` |
| `types/refinement-o069-standard-signature.diag.json`（新規） | — | — | 760 | `fa5d03867487dd4ac135a2aedd8f2ef5e30b31896acb98720c63d3eed6ef284b` |

`refinement-e0474-absent-local` の変更は 2 件目の診断の注記だけである（if の合流の else の lambda の引数が `0 < v` を求める葉。反対の向きの位置なので、求める条件を `required_flipped` で述べ、`in parameter `x`` を足した）。符号・主位置は旧と同じ（2 件とも）であることを機械で比べた。

## 4. 受理の変化

0 件である。根拠: 作り直した既存の golden 1 件は注記だけが変わり、符号・主位置・件数は同じである。新しい golden の終了状態と符号は探り（第5節の前の CLI の実行）と同じである。変更は拒否の診断を作るときだけ通る経路（記録付きの分解のやり直しと注記の組み立て）に限り、判定の経路の `decompose` は `trace: None` で型の位置を積まず、断る箇所は同じ `Mismatch` を返す（lib の試験が `decompose` の結果と記録付きのやり直しの葉の数と `Mismatch` を比べる）。work の lib 全件と `golden`・`refinement_domains`・`named_arguments`・`skill_docs` が期待を変えずに通ることで確かめる（第6節）。

## 5. O069 の位置の表と試験の対応

表の行は [r10b/r10b.08/results.md](../../r10b/r10b.08/results.md) 第4.1節の 14 行（`F a r` は引数 `a`・結果 `r` の一引数の関数型、`I` は `Integer`、`R` は篩型）と、この単位で足した位置の行である。lib は `typeck::tests::refine_check::function_position_notes_follow_f3` の行、golden は `crates/benitoite/testdata/types/` の名前である。「CLI の経路」は golden の入力を `benitoite check` に通したときに断る段と符号である。

| 行 | 位置・契約 | 期待 | CLI の経路と符号 | golden | lib の行 |
|---|---|---|---|---|---|
| 1 | `F I U ≤ F R U`（引数中。旧受理の拡大） | 受理 | 受理 | `refinement-o069-accepted`（`narrow`） | argument |
| 2 | `F R U ≤ F I U`（引数中の逆向き） | E0474。反対の向き、`in_parameter` | 篩の判定の拒否 E0474 | `refinement-o069-parameter`・`refinement-o069-standard-signature` | argument reversed |
| 3 | `F U R ≤ F U I`（結果中。旧受理の拡大） | 受理 | 受理 | `refinement-o069-accepted`（`widen`） | result |
| 4 | `F U I ≤ F U R`（結果中の逆向き） | E0474。同じ向き、`in_result` | E0474 | `refinement-o069-result`・`refinement-o069-option-in-result`（結果の中の型引数） | result reversed |
| 5 | `List[F I R] ≤ List[F R I]`（型引数の中の関数。旧受理の拡大） | 受理 | 受理 | `refinement-o069-accepted`（`fs`） | list of functions |
| 6 | `List[F R I] ≤ List[F I R]` | 葉 2 件。要素の段（同じ向き）の中の引数（反対）と結果（同じ） | E0474（リストのリテラルは要素ごとの義務なので、注釈の束縛では要素の段と引数の段を示す） | `refinement-o069-list-parameter` | list of functions reversed |
| 7 | 依存する引数の篩 | E0474。後ろの引数 `b` の段、反対の向き、述語は引数を読むので `required_flipped_hidden` | E0474 | `refinement-o069-dependent` | dependent argument |
| 8 | 効果の拡大（`File.Read` の `/data/input` → `/data/**`。旧受理の拡大） | 受理 | 受理 | `refinement-o069-accepted`（`reads`） | effect widening |
| 9 | 効果の縮小 | 分解の不一致 E0401。``the effects of the function type, which must cover `File.Read["/data/**"]` `` | 範囲の受理の段が先に E0519 で断る（[effect-shrink.bnt](effect-shrink.bnt)。E0519 のラベルが ``…is not covered by `File.Read["/data/input"]` `` で向きを示す。E0519 の注記は .11a の受け持ち） | なし（E0519 の文は .11a が書き直すので、この単位で期待を固定しない） | effect shrinking |
| 10 | 効果なし → Fail `Integer`（旧受理の拡大） | 受理 | 受理 | `refinement-o069-accepted`（`fails`） | fail widening |
| 11 | Fail `Integer` → 効果なし | 分解の不一致 E0401。``…which must cover `Failure.Fail[Integer]` `` | 効果の推論の段が先に E0501 で断る（注記なし。第7節の申し送り） | `refinement-o069-fail-shrink` | fail shrinking |
| 12 | 名前違い | E0454。行き先の位置 | 型の単一化の段が先に E0454 で断る（既存の `contracts`・`first_name` の注記） | `refinement-o069-names` | names |
| 13 | Fail の型が `Integer` と `Integer{v \| v = 7}` | 分解の不一致 E0401。``the error type of `Failure.Fail`, which must be equal`` | 分解の不一致 E0401（注記を足した） | `refinement-o069-fail-type` | fail type |
| 14 | 引数の個数の違い | E0401（形）。行き先の位置だけ | 型の単一化の段が先に E0402 で断る（既存の `types/arity.diag.json`・`arity-single.diag.json`） | 既存の `types/arity`・`types/arity-single` | arity |
| 追加 | 不変の型引数（Reference・Set・Map の鍵・data の不変の型引数） | 分解の不一致 E0401。``type argument 1 of `…`, which must be equal`` | 分解の不一致 E0401（注記を足した） | `refinement-o069-reference`・`refinement-o069-set`・`refinement-o069-map-key`・`refinement-o069-data-invariant` | reference・map key |
| 追加 | 共変の位置の中の不変の型引数（`List[Reference[…]]`） | E0401。要素の段の後に不変の型引数（入れ子を最外で代えない） | — | — | reference in list |
| 追加 | 引数の中の引数（反対の向きが二度で同じ向き） | E0474。`required`、段 2 つ | E0474 | `refinement-o069-parameter-of-parameter` | parameter of a parameter |
| 追加 | data の反変の型引数 | E0474。`in_type_argument_opposite`、反対の向き | E0474 | `refinement-o069-data-contravariant` | contravariant data argument |
| 追加 | ハンドラの節・resume | E0474。既存の `because_resume` | E0474 | `refinement-o069-resume` | （.02 の `refine_rejection_positions_cover_every_reason_kind` が文を確かめる） |

旧受理の拡大（F3 で新しく受理する形）は行 1・3・5・8・10 であり、一つの golden `refinement-o069-accepted`（終了 0、診断なし）にまとめた。

JSON と文章: 足した golden 17 本と書き直した `refinement-e0474-absent-local` の入力 18 本を、`benitoite check`（文章）と `benitoite check --diagnostics=json` に通し、診断ごとの注記の列が同じであることを [notes-match.py](notes-match.py) で確かめた（18 本とも同じ。注記は 67 件）。どちらの形式も `Diagnostic.notes` を読むので、文章にだけ出る注記は無い。

生成 Skill の署名: `refinement-o069-standard-signature` は `List.map` に引数の篩を持つ lambda を渡す。注記は ``required by argument `f` of `map` `` と ``in parameter `value` of the function type`` で、生成 Skill の `skill/references/stdlib/List.md` の署名 `map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E)` と同じ引数の名前 `f`・関数型の引数の名前 `value` を使う。段の注記の型（`{container}`）と E0401 の期待・実際の型は `Ty::show` で描き、生成 Skill の署名の表示（R60.01c が `Ty::show` に揃えた）と同じ関数である。

## 6. 作業末の work の結果

第2.2節の 2 回目のとおり、終了 0 で全ての選んだ単位が通った。この後の変更は本記録と、根拠として写した [notes-match.py](notes-match.py)・[effect-shrink.bnt](effect-shrink.bnt) だけである（文書と台本だけなので work をやり直していない）。作業の外側の時間は約 30 分（02:22〜02:52）である。

## 7. 推す案で進めた点

1. `RefinePosition::Invariant` に `index: Option<usize>`（1 から数える）を足した。signatures.md 第3節の `Invariant { ty: String }` では、Map の鍵（型引数 1）と値（型引数 2）や data の複数の型引数のどれが等しくないかを示せないためである。文は signatures.md 第1.2節の ``the type argument of `{type}`, which must be equal`` を ``type argument {n} of `{type}`, which must be equal`` にした（位置を引けないときは ``the type arguments of `{type}` ``）。型と関数の名前は変えていない。
2. 型の位置の段は、段ごとに一つの注記にした（signatures.md 第1.2節の「`contravariant` の注記として足す」の文 `a parameter of the function type, which is checked in the opposite direction` を、引数の名前を入れた `in_parameter` にした）。引数の中の引数や型引数の中の関数のように同じ種類の段が重なる形で、入れ子の位置を最外の位置で代えないためである（units.md の弱め方）。`DiagBuilder` の引数は診断ごとに一つの表なので、段の注記は E0474 の型板を `fill_template` で埋めて `Diagnostic.notes` に挿す（`refine_failure_in`・`mismatch_notes`）。`refine_failure` の署名は変えていない。
3. 反対の向きの位置では、求める条件の主語を元の値の側の型にした（`required_flipped`）。反対の向きの段が偶数個（引数の中の引数）なら同じ向きに戻るので、`required` のままにする（`path_is_flipped`）。
4. 位置の語の型板は E0474 の表だけに置き、E0401・E0454 の注記も同じ型板から作る。F3 の位置を二つの符号で同じ語にするためである（signatures.md 第1.2節）。
5. 分解の不一致の E0401 に注記を付けるのは、篩の義務の分解の経路（`RefineVerdict::Mismatch`）だけである。型の単一化（E0401・E0402・E0454）・範囲の受理（E0519）・効果の推論（E0501）が先に断る形は、それぞれの既存の文のままにした（第5節の行 9・11・12・14。単位の編集範囲が E0401・E0474 の注記と `typeck/text.rs` であるため）。
6. 編集範囲に挙がっていない `typeck/refine_check.rs` と `typeck/context.rs` を変えた。型の位置は分解の途中にしか無く、分解の外から引けないためである。判定の経路（`decompose`）の振る舞いは変えていない。

## 8. 計画からのずれと申し送り

- **効果の行の位置の golden が無い**: 行 9（効果の縮小）・行 11（Fail の縮小）は、CLI では F3 の分解より前の段（E0519・E0501）が断るので、`EffectRow` の注記は lib の試験だけが確かめる。探った形（関数値の引数・束縛の注釈・合流）はいずれも先の段で断った。
- **.11a へ**: 行 9 の E0519（関数値の効果の行の縮小）の注記を書き直すとき、関数型の効果の行の位置であることを `EffectRow` の文（``the effects of the function type, which must cover `{effect}` ``）と同じ語で示せるとよい。
- **取りまとめへ**: 行 11 の E0501（`refinement-o069-fail-shrink`）は、呼び出しの位置で ``this function performs `Failure.Fail[Integer]` but does not declare it`` と述べ、渡した関数値の効果が引数の関数型の効果の行に収まらないことを示さない。効果の推論（`typeck/solve.rs` の効果の制約の解決）の診断であり、この単位の編集範囲の外なので変えていない。R60 のどの単位が受け持つかの判断を求める。
- **.22 へ**: 02-05「篩の検査の診断コード」（または 02-10）に、型の位置の注記（段の語・向き・反対の向きの求める条件・分解の不一致の E0401 の注記）を書く。コードのコメントは根拠を 02-05「篩の検査の診断コード」で示した。
- **.23・K10 へ**: `refinement-e0474-absent-local.diag.json` の証拠の再固定（第3節の表）。足した golden 17 件は F-CONN の全件の書き出しの新しい入力になり、承認済みの期待に行が無い。
