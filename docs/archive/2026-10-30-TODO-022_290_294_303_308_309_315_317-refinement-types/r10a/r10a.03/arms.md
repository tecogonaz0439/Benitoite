# R10a.03 腕の振り分けの表

2026-11-09。R10a.04（確定した型 `Ty` に `Ty::Refined` を足す）と R10a.06（推論の型 `ITy` と制約 `Constraint` に篩の構成子を足す）の担当が、そのまま腕を書けるようにするための読むだけの表である。基準は B_WORK `820c0bcfa37566ef008cbd4062789e7403dcaf88`（ブランチ `m014/r10a.03`）。ソースは変えていない。

対象は `crates/benitoite/src` の中だけである。`tests/` と `examples/` にも `Ty::Rigid` の腕があるが、依頼の grep の範囲の外なので、第5節に補足として分けた。

## 0. 数え方と振り分けの言葉

### 0.1 使ったコマンドと行数

リポジトリの根で実行した。

```text
cd crates/benitoite && grep -rnE '(^|[^I])Ty::Rigid \{' src | wc -l
61
cd crates/benitoite && grep -rlE '(^|[^I])Ty::Rigid \{' src | wc -l
23
cd crates/benitoite && grep -rnF 'ITy::Rigid' src | wc -l
49
cd crates/benitoite && grep -rlF 'ITy::Rigid' src | wc -l
10
```

`Constraint` は次の順で探した。

```text
cd crates/benitoite && grep -rn 'Constraint' src | wc -l
305
cd crates/benitoite && grep -rn 'Constraint::' src | grep -vE 'BuiltinConstraint|ClassConstraint|EffectConstraint|ConstraintRef' | wc -l
146
cd crates/benitoite && grep -rnE 'match (&?c|constraint|&constraint) \{' src/typeck
13 行
```

最後の 13 行のうち、`src/typeck/decls.rs:200` と `src/typeck/traits/collect.rs:49` は `ConstraintRef`（構文の制約）の match、`src/typeck/patterns.rs:1075` は文字の match であり、対象外である。残る 10 行が `infer::Constraint` を全ての場合で扱う `match` である（`src/typeck/effects/special.rs` の 3、`src/typeck/solve.rs` の 7）。`if let`・`matches!`・`let ... else` の箇所（`src/typeck/traits/solve.rs:435`・`454`・`459`、`src/typeck/solve.rs:1582`・`1615` など）は網羅の腕を要さないので、表には入れず第3節の末尾に記した。

表の行番号は上の grep の出力順である。行 N は grep の N 行目に対応する。

### 0.2 振り分けの言葉

| 振り分け | 意味 |
|---|---|
| 基へ委ねる | 篩を無視し、`RefinedTy` の基の型に同じ処理をすればよい。型の頭を見るだけ、子を辿るだけ、効果や値を集めるだけの箇所である。 |
| 篩を保って写す | 型を作り直す箇所であり、基だけでなく束縛名と述語も一緒に写す。`Ty::refined`（`ITy` は `ITy::Refined`）を通し、値の番号を移すときは `shift`（`Ty::shift_values`）か `bind`（`Ty::bind_values`）を使う。 |
| 処理系の不具合 | R10a の間は篩を持つ定義を受理しない（detail.md の J-R10a-1）ので、その段に篩型が届かない。届いたら `InternalError`（脱糖・コード生成）か処理系の不具合の報告にする。detail.md の R10a.04 の行により、交換の書き出しと `ir/check.rs` の腕はここに含める。 |
| 迷う | 二つの案があり、どちらを推すかを併記した行。件数は別に数える。 |
| 腕でない | grep の行が `Ty::Rigid`・`ITy::Rigid` の構築、文書コメント、又は別の型（`ITy` 又は `Ty`）の腕であり、この型の `match` の腕を要さない。 |

`Constraint` の `Refine` は型の構成子ではないため、「基へ委ねる」は「義務の基の型の処理に委ね、この段では義務を集めるだけにする（判定は R10a.28）」の意味で使う。

この表の `Ty` 61 行と `ITy` 49 行には、値の束縛の番号を移す腕が無い（型パラメータ・範囲の具体化・zonk・表示だけである）。したがって「篩を保って写す」の述語はすべてそのまま写し、`shift`・`bind` は使わない。値の置換で番号が変わる箇所は、別名の展開（R10a.22）、別名の値引数と捕獲（R10a.23）、依存する引数（R10a.26）であり、そこで `Ty::shift_values`・`Ty::bind_values` を使う。型引数に外側の値束縛を指す篩型を渡す捕獲は、J-R10a-3 の案 A（断る）と R10a.23 の検査で扱い、この表の腕では番号を移さない。

## 1. `Ty` の表（61 行）

| # | ファイル:行 | 囲む関数 | match がしていること | 振り分け | 理由 |
|---:|---|---|---|---|---|
| 1 | src/types/mod.rs:327 | `Scheme::signature_no_fail` | Fail の行変数を集める | 基へ委ねる | 篩は行を持たない。基を辿れば足りる |
| 2 | src/types/mod.rs:658 | `Ty::indices_valid` | 範囲変数の妥当性を調べる | 基へ委ねる | 範囲変数は基の型の添字にだけ現れる |
| 3 | src/types/mod.rs:690 | `Ty::instantiate_ranges` | 範囲変数を具体化して型を作り直す | 篩を保って写す | 基を具体化し `Ty::refined` で包み直す。述語はそのまま写す（shift・bind なし。述語の範囲は閉じている） |
| 4 | src/types/mod.rs:726 | `Ty::subst` | 型パラメータを置換して型を作り直す | 篩を保って写す | 基を置換し `Ty::refined` で包み直す。述語はそのまま写す（shift・bind なし。述語に型パラメータは現れない） |
| 5 | src/types/mod.rs:743 | `Ty::single_failure` | Fail の個数を数える | 基へ委ねる | 篩は Fail を持たない |
| 6 | src/types/mod.rs:764 | `Ty::failure_rows_valid` | Fail の行の宣言を調べる | 基へ委ねる | 篩は行を持たない |
| 7 | src/types/mod.rs:908 | `show_ty` | 型を診断の文字列にする | 篩を保って写す | `Integer{p \| 1 <= p}` の形に述語も出す（述語はそのまま描く。shift・bind なし）。述語の表示関数を R10a.04 で足す |
| 8 | src/types/mod.rs:1361 | `substitution_is_simultaneous_and_preserves_unbound_parameters`（テスト） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない。Refined の腕は要らない |
| 9 | src/types/mod.rs:1391 | 同上（テスト） | `Ty::Rigid` を構築する | 腕でない | 同上 |
| 10 | src/types/signature.rs:90 | `RangeSignature::type_valid` | 署名の型の範囲変数を検査する | 基へ委ねる | 範囲変数は基の添字だけにある |
| 11 | src/types/signature.rs:237 | `RangeSignature::instantiate` | 引数の型の範囲変数を具体化する | 篩を保って写す | 基が組み込みの値型なら添字を具体化し、`Ty::refined` で包み直す。述語はそのまま写す（shift・bind なし） |
| 12 | src/ir/decision.rs:968 | `Lowerer::build_tree` | パターンの対象の型で分岐する | 基へ委ねる | 篩は値の表現を変えないので、基でパターンの形を決める |
| 13 | src/ir/check.rs:195 | `valid_contracts` | 契約の型を辿って検査する | 処理系の不具合 | detail.md の R10a.04 の行により `ir/check.rs` は篩型を処理系の不具合にする |
| 14 | src/ir/check.rs:492 | `Checker::satisfies` | 等値・鍵・順序の制約を判定する | 処理系の不具合 | 同上。篩型は独立のコア検査へ届かない |
| 15 | src/ir/check.rs:638 | `Checker::rigid_scope` | 剛な型が節の範囲に収まるか調べる | 処理系の不具合 | 同上 |
| 16 | src/ir/check.rs:688 | `Checker::lambda` | ラムダの型から効果を取り出す | 処理系の不具合 | 同上 |
| 17 | src/ir/check.rs:706 | `Checker::list` | リストの要素型を取り出す | 処理系の不具合 | 同上 |
| 18 | src/ir/check.rs:980 | `Checker::application` | 適用の対象が関数か調べる | 処理系の不具合 | 同上 |
| 19 | src/ir/check.rs:1101 | `Checker::dictionary` | 辞書の剛な型引数を構築する | 腕でない | 構築であり腕ではない |
| 20 | src/ir/check.rs:1219 | `Checker::method` | メソッドの適用の型を調べる | 処理系の不具合 | detail.md の R10a.04 の行による |
| 21 | src/ir/check.rs:1488 | `Checker::clause` | 節の剛な型引数を構築する | 腕でない | 構築であり腕ではない |
| 22 | src/ir/check.rs:1662 | `Checker::pattern` | 構築子のパターンの対象型を調べる | 処理系の不具合 | detail.md の R10a.04 の行による |
| 23 | src/ir/check.rs:1696 | `Checker::pattern` | リストのパターンの対象型を調べる | 処理系の不具合 | 同上 |
| 24 | src/ir/check.rs:2513 | `handled_program`（テスト補助） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない |
| 25 | src/ir/check.rs:2670 | `clause`（テスト補助） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない |
| 26 | src/ir/check.rs:2851 | `handlers_resume_and_rigid_clause_parameters`（テスト） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない |
| 27 | src/ir/check.rs:2927 | `rigid_parameters_use_the_operation_builtin_constraints`（テスト） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない |
| 28 | src/ir/check.rs:4036 | `rigid_parameters_cannot_escape_their_clause_scope`（テスト） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない |
| 29 | src/ir/core_ir.rs:244 | —（文書コメント） | `Ty::Rigid` の `clause` の意味を説明する | 腕でない | コードではない |
| 30 | src/ir/desugar/effects.rs:354 | `handle`（脱糖） | 剛な型引数を構築する | 腕でない | 構築であり腕ではない |
| 31 | src/ir/desugar/dicts.rs:56 | `dict`（脱糖） | 剛な型引数を構築する | 腕でない | 構築であり腕ではない |
| 32 | src/ir/desugar/exprs.rs:490 | `placeholder` | ラムダの型から引数名を取り出す | 基へ委ねる | 基が `Fn` なら同じ `param_names` を使う。入口の `matches!(&ty, Ty::Fn(f) ...)` も基を見る必要がある（grep の行ではない） |
| 33 | src/ir/desugar/exprs.rs:718 | `lambda` | ラムダの型から引数名を取り出す | 基へ委ねる | 同上 |
| 34 | src/ir/desugar/exprs.rs:1295 | `basic_id` | 型から組み込みの型の番号を取る | 基へ委ねる | 基が組み込み型なら同じ番号になる |
| 35 | src/ir/decision/arena.rs:441 | `ty_bytes` | 型の確保量を数える | 迷う | 案 A: 基だけ数える（単純。述語の分を数えない）。案 B: 基と述語を数える（`Pred` の計数関数を足す）。R10a は A を推す。述語の大きさは構文の上限で抑えられており、計数の厳密化は R10b へ送れる |
| 36 | src/runtime/assert.rs:959 | `has_params` | 型パラメータを含むか調べる | 基へ委ねる | 値の表現は基と同じ |
| 37 | src/runtime/assert.rs:982 | `substitute` | 構成子の欄の型引数を置換する | 篩を保って写す | 基を置換し `Ty::refined` で包み直す。述語はそのまま写す（shift・bind なし） |
| 38 | src/builtins/table.rs:858 | `parameterize_builtin_signature` | 標準署名の戻り値の対象位置に範囲変数を入れる | 処理系の不具合 | 標準署名に篩は来ない。来たら表の不整合であり、既存の `None` が呼び出し側で内部診断になる |
| 39 | src/bytecode/codegen/emit.rs:699 | `equality` | 等値の opcode を選ぶ | 処理系の不具合 | J-R10a-1 により義務の残る定義は受理しないので、コード生成に篩型は届かない |
| 40 | src/external/types.rs:191 | `validate` | 外部型として表せるか検査する | 基へ委ねる | 外部 ABI の表現は基と同じ |
| 41 | src/external/types.rs:283 | `build` | 外部型の記述を作る | 基へ委ねる | 同上 |
| 42 | src/external/expansion.rs:149 | `walk` | 型の子を積む | 基へ委ねる | 辿るだけで、述語に型は無い |
| 43 | src/external/expansion.rs:230 | `check_dependencies` | 外部型の依存を集める | 基へ委ねる | 同上 |
| 44 | src/typeck/consts.rs:169 | `contains_param` | 型パラメータを含むか調べる | 基へ委ねる | 基を見れば足りる |
| 45 | src/typeck/traits/collect.rs:347 | `has_param` | 型パラメータを含むか調べる | 基へ委ねる | 同上 |
| 46 | src/typeck/traits/solve.rs:346 | `finalize_normalized` | `ITy` を確定した `Ty` へ写す | 腕でない | `ITy` の腕である。`ITy` の表の 19 行目で扱う |
| 47 | src/typeck/patterns.rs:232 | `Search::key_cost` | パターンの費用を数える | 基へ委ねる | パターンの形は基で決まる |
| 48 | src/typeck/patterns.rs:662 | `shapes` | 型からパターンの形を作る | 基へ委ねる | 同上 |
| 49 | src/typeck/limits.rs:86 | `substituted` | 置換した型の大きさを数える | 基へ委ねる | 型の大きさの上限は基で測る（述語は構文の上限で抑える） |
| 50 | src/typeck/decls.rs:323 | `push_type_children` | 型の子を積む | 基へ委ねる | 辿るだけ |
| 51 | src/typeck/decls.rs:887 | `has_effect` | 型が行の変数を含むか調べる | 基へ委ねる | 篩は行を持たない |
| 52 | src/typeck/decls.rs:1416 | `returns_result` | 戻り値が `Result` か調べる | 基へ委ねる | 型の頭は基で決まる |
| 53 | src/typeck/decls.rs:1517 | `summary` | 等値・鍵の要約を作る | 基へ委ねる | 篩型は基の等値・鍵に従う（signatures.md 第3節） |
| 54 | src/typeck/solve.rs:515 | `Solver::finalize_zonked` | `ITy` を確定した `Ty` へ写す | 腕でない | `ITy` の腕である。`ITy` の表の 32 行目で扱う |
| 55 | src/typeck/solve.rs:584 | `Solver::finalize_failure_type_normalized` | Fail の型を確定する | 腕でない | `ITy` の腕である。`ITy` の表の 33 行目で扱う |
| 56 | src/typeck/solve.rs:1016 | `Solver::diagnostic_type` | 診断用の `ITy` を `Ty` へ写す | 腕でない | `ITy` の腕である。`ITy` の表の 41 行目で扱う |
| 57 | src/typeck/solve.rs:1195 | `Solver::render_failure` | 逃げた剛な型の表示名を用意する | 腕でない | 構築であり腕ではない |
| 58 | src/typeck/effects/tests.rs:251 | `clause_parameters_include_wildcards_and_rigid_types`（テスト） | `Ty::Rigid` を構築する | 腕でない | 構築であり腕ではない |
| 59 | src/typeck/context.rs:271 | `Body::qualified_type_names` | 同名の型構成子の修飾名を集める | 基へ委ねる | 型の頭は基で決まる |
| 60 | src/typeck/context.rs:359 | `Body::name_rigid_types` | 剛な型の表示名を割り当てる | 基へ委ねる | 述語に剛な型は無い |
| 61 | src/typeck/context.rs:887 | `substitute`（`Ty` から `ITy` へ） | 型を推論の型へ写す | 篩を保って写す | `ITy::Refined` を作り、基を写す。述語はそのまま写す（shift・bind なし） |

集計: 基へ委ねる 25、篩を保って写す 6、処理系の不具合 11、迷う 1（推すのは基へ委ねる）、腕でない 18。合計 61。

「篩を保って写す」の行はすべて `Ty::refined` を通す。置換や具体化で基が篩型になった場合は、`Ty::refined` が内側の述語を先にした一つの連言へ平坦化する（signatures.md 第2節の D07 の正規形）。

「処理系の不具合」の腕の返し方は、その関数が持つ手段に合わせる。`InternalError` を返せる脱糖・コード生成は `internal(...)`、`ir/check.rs` の `bool` を返す関数は `false`、診断を積める関数は `self.error(...)` で報告する。黙って篩を落とさない。

「基へ委ねる」の腕は、`Ty::base()` で一番外側の篩を除いた基を取り、その値で同じ処理をすればよい（`Ty::base` は R10a.05 で足す関数である）。

## 2. `ITy` の表（49 行）

| # | ファイル:行 | 囲む関数 | match がしていること | 振り分け | 理由 |
|---:|---|---|---|---|---|
| 1 | src/typeck/scoped_calls.rs:172 | `scope_shape` | 対象位置の型を調べ、変数に置き換える | 基へ委ねる | 範囲付きの値の型は基で決まる。この内側の match は外側の `if let ... ITy::Con` で `Con` に限られており、篩型は外側の `if let` を基で見る（grep の行ではない） |
| 2 | src/typeck/scoped_calls.rs:321 | `candidate` | 範囲付きの型の候補を取り出す | 基へ委ねる | 同上 |
| 3 | src/typeck/scoped_calls.rs:368 | `resolve_handler_body` | 呼び出しの元の型を集める | 基へ委ねる | 基を見れば足りる |
| 4 | src/typeck/solve/effect_key.rs:149 | `EffectConstraintKey::new` | 効果制約の構造の鍵を作る | 迷う | 案 A: 述語も鍵に含める（異なる篩を持つ制約を同じ鍵にしない。推す）。案 B: 基だけを鍵にする（簡単だが別の制約を同一視し得る）。R10a.06 は A を推す。`Part::Refined` に述語の構造を入れる |
| 5 | src/typeck/solve/provenance.rs:198 | `build_value` | 値の由来を子へ伝える | 基へ委ねる | 値の形は基で決まる |
| 6 | src/typeck/solve/provenance.rs:263 | `build_value` | 同上 | 基へ委ねる | 同上 |
| 7 | src/typeck/solve/provenance.rs:309 | `known_value_part` | 既知の値の部分を調べる | 基へ委ねる | 子は基の子である |
| 8 | src/typeck/solve/provenance.rs:322 | `known_value_part` | 子の型を選ぶ | 基へ委ねる | 同上 |
| 9 | src/typeck/solve/provenance.rs:508 | `uses_marked` | 印の付いた変数を使うか調べる | 基へ委ねる | 基を辿れば足りる |
| 10 | src/typeck/solve/provenance.rs:700 | `intrinsic_type` | 宣言に由来する型か調べる | 基へ委ねる | 由来は基で決まる |
| 11 | src/typeck/solve/provenance.rs:779 | `recovered_type` | 回復した型を zonk する | 篩を保って写す | 基を zonk し、束縛名と述語をそのまま保って `ITy::Refined` を作り直す（shift・bind なし） |
| 12 | src/typeck/solve/provenance.rs:801 | `has_recovery` | 回復を含むか調べる | 基へ委ねる | 基を見れば足りる |
| 13 | src/typeck/solve/provenance.rs:829 | `provisional_dependency` | 仮の依存があるか調べる | 基へ委ねる | 同上 |
| 14 | src/typeck/traits/mod.rs:140 | `check_rigid_bound` | 剛な型の境界を検査する | 腕でない | `ITy::Rigid` を構築する箇所であり腕ではない |
| 15 | src/typeck/traits/mod.rs:193 | `check_parameter_bound` | 剛な型の宣言元を診断に出す | 基へ委ねる | `if let` であり腕は必須でない。基が `Rigid` のとき同じ案内を出す |
| 16 | src/typeck/traits/solve.rs:108 | `resolve` | 型クラスの頭を解決する | 基へ委ねる | 型の頭は基で決まる |
| 17 | src/typeck/traits/solve.rs:157 | `resolve_normalized` | 剛な型の節の制約を引く | 基へ委ねる | `if let` であり腕は必須でない。基が `Rigid` のとき同じ経路を通す |
| 18 | src/typeck/traits/solve.rs:306 | `charge_type` | 型クラスの仕事量を数える | 基へ委ねる | 基を辿れば足りる |
| 19 | src/typeck/traits/solve.rs:346 | `finalize_normalized` | 型クラスの引数を確定する | 篩を保って写す | 基を確定し、述語をそのまま保って `Ty::refined` を作る（shift・bind なし） |
| 20 | src/typeck/traits/solve.rs:421 | `unresolved_argument` | 未解決の引数か調べる | 基へ委ねる | 基を見れば足りる |
| 21 | src/typeck/calls.rs:83 | `prepare` | 呼び出しの契約名と引数を取り出す | 基へ委ねる | 基が `Fn` なら同じ取り出しになる |
| 22 | src/typeck/calls.rs:123 | `ready` | 呼び出しを解く準備ができたか調べる | 基へ委ねる | 基が `Fn` なら同じ判定になる |
| 23 | src/typeck/calls.rs:271 | `generate` | 呼び出しの値の署名を取り出す | 基へ委ねる | 同上 |
| 24 | src/typeck/calls.rs:274 | `generate` | 値の署名の取り出しの網羅 | 基へ委ねる | 同上 |
| 25 | src/typeck/calls.rs:579 | `resolve_arguments` | 引数の値の署名を選ぶ | 基へ委ねる | 同上 |
| 26 | src/typeck/calls.rs:739 | `builder` | 呼び出しの記録を作る | 基へ委ねる | 同上 |
| 27 | src/typeck/calls.rs:742 | `builder` | 同上の網羅 | 基へ委ねる | 同上 |
| 28 | src/typeck/solve.rs:237 | `Solver::fresh_head` | 新しい型の頭を作る | 基へ委ねる | 作りたての型は `Var` だけであり、`Refined` は頭にならない（他の非 `Var` と同じ扱い） |
| 29 | src/typeck/solve.rs:339 | `Solver::zonk_checked` | 型を zonk する | 篩を保って写す | `ZonkHead::Refined` を足し、基を zonk する。述語はそのまま保つ（shift・bind なし）。`ZonkStep::Args` の組み立てにも腕が要る（grep の行ではない） |
| 30 | src/typeck/solve.rs:398 | `Solver::zonk_checked` | zonk の子を数える | 基へ委ねる | 基を数えれば足りる |
| 31 | src/typeck/solve.rs:481 | `Solver::invalid_contract` | 契約名の重複を調べる | 基へ委ねる | 基を辿れば足りる |
| 32 | src/typeck/solve.rs:515 | `Solver::finalize_zonked` | `ITy` を `Ty` へ確定する | 篩を保って写す | 基を確定し、述語をそのまま保って `Ty::refined` を作る（shift・bind なし） |
| 33 | src/typeck/solve.rs:584 | `Solver::finalize_failure_type_normalized` | Fail の型を確定する | 篩を保って写す | 515 と同じ。基を確定し、述語はそのまま保つ（shift・bind なし） |
| 34 | src/typeck/solve.rs:618 | `Solver::unresolved_type` | 未解決の型か調べる | 基へ委ねる | 基を見れば足りる |
| 35 | src/typeck/solve.rs:641 | `Solver::occurs` | 型変数が型に現れるか調べる | 基へ委ねる | 基を辿れば足りる |
| 36 | src/typeck/solve.rs:672 | `Solver::restrict_clauses` | 節の範囲の外の剛な型を拒む | 基へ委ねる | 基を辿れば足りる |
| 37 | src/typeck/solve.rs:685 | `Solver::restrict_clauses` | 同上の網羅 | 基へ委ねる | 同上 |
| 38 | src/typeck/solve.rs:758 | `Solver::equal_with_outer` | 剛な型どうしの一致を調べる | 基へ委ねる | `(Refined, Refined)` の腕を足し、基を単一化して述語を構造の等号で比べる。正規形の一致の判定は R10a.28 が仕上げる |
| 39 | src/typeck/solve.rs:762 | `Solver::equal_with_outer` | 同上（二つ目の `Rigid`） | 基へ委ねる | 同上。混合（`Refined` と篩の無い型）は既存の `_` の誤りに落とす |
| 40 | src/typeck/solve.rs:994 | `Solver::poison` | 型を誤りとして印する | 基へ委ねる | 基を辿れば足りる |
| 41 | src/typeck/solve.rs:1016 | `Solver::diagnostic_type` | 診断用の `ITy` を `Ty` へ写す | 篩を保って写す | 基を写し、述語をそのまま保って `Ty::refined` を作る（shift・bind なし）。表示の経路でも篩を落とさない |
| 42 | src/typeck/solve.rs:2008 | `Solver::bounds` | 型クラスの境界を検査する | 基へ委ねる | 基が `Rigid` のとき同じ境界検査を通す |
| 43 | src/typeck/solve.rs:2127 | `Solver::contains_float` | `Float` を含むか調べる | 基へ委ねる | 基を辿れば足りる |
| 44 | src/typeck/solve.rs:2280 | `Solver::failure_mentions_row` | Fail の型が行を含むか調べる | 基へ委ねる | 篩は行を持たない |
| 45 | src/typeck/solve.rs:2723 | `has_error` | 誤りの型を含むか調べる | 基へ委ねる | 基を辿れば足りる |
| 46 | src/typeck/effects/handle.rs:318 | `finish` | 剛な型引数を構築する | 腕でない | 構築であり腕ではない |
| 47 | src/typeck/effects/special.rs:133 | `solve_try` | `try` の対象の型の種類を決める | 基へ委ねる | 基が `Result`・`Option` なら同じ種類になる |
| 48 | src/typeck/effects/special.rs:195 | `solve_try` | 戻り値の型から要素型を得る | 基へ委ねる | 基を見れば足りる |
| 49 | src/typeck/context.rs:887 | `substitute`（`Ty` から `ITy` へ） | `Ty::Rigid` を `ITy::Rigid` へ写す | 腕でない | `Ty` の腕である。`Ty` の表の 61 行目で扱う |

集計: 基へ委ねる 39、篩を保って写す 6、処理系の不具合 0、迷う 1（推すのは篩を保って写す）、腕でない 3。合計 49。

「篩を保って写す」の行は `ITy::Refined` を作り直す。入れ子の篩を一つの篩へ正規化するかは R10a.06 の設計で決める（`Ty::refined` と同じ正規形にすると R10a.28 の Equal の判定が単純になる）。

「基へ委ねる」の腕は、基の型に対して同じ処理をすればよい。`ITy` には `Ty::base` に当たる関数が無いので、R10a.06 で非公開の補助（`IRefinedTy::base` の読み出し）を足してよい（署名を変えない）。

## 3. `Constraint` の表（10 行）

`Constraint::Refine` の腕は、R10a.06 では義務を集めるだけで、判定は R10a.28 に送る。どの行も「基へ委ねる（集めるだけ）」である。

| # | ファイル:行 | 囲む関数 | match がしていること | 振り分け | 理由 |
|---:|---|---|---|---|---|
| 1 | src/typeck/effects/special.rs:27 | `solve` | `try` と `resource` の対象の型を取り出す | 基へ委ねる | `Refine` はこの段の対象でない。`continue` し、義務は `ctx.add` で残す |
| 2 | src/typeck/effects/special.rs:42 | `solve` | `try` と `resource` を解く | 基へ委ねる | `Refine` は既存の `{}` に落とし、義務を残す |
| 3 | src/typeck/effects/special.rs:82 | `solve` | 最終の巡で未確定の対象を報告する | 基へ委ねる | `Refine` は型を要求する対象ではない。義務を残す |
| 4 | src/typeck/solve.rs:1405 | `Solver::solve` | 制約を宣言・通常・境界・特別に分ける | 基へ委ねる | `Refine` は `Class`・`Try`・`Resource` と同じく `ctx.add` へ回し、R10a.28 まで保留する |
| 5 | src/typeck/solve.rs:1437 | `Solver::solve` | 分けた制約を解く | 基へ委ねる | 上の分類で `Refine` はこの列に入らない。腕は `{}` でよい |
| 6 | src/typeck/solve.rs:1519 | `Solver::solve` | 節を生成した後の制約を解く | 基へ委ねる | `Refine` は `ctx.add` へ回して残す |
| 7 | src/typeck/solve.rs:1729 | `Solver::generated_constraints` | 生成した制約を分ける | 基へ委ねる | `Refine` は `ctx.add` へ回して残す |
| 8 | src/typeck/solve.rs:1773 | `Solver::generated_constraints` | 分けた制約を解く | 基へ委ねる | 上の分類で `Refine` はこの列に入らない。腕は `{}` でよい |
| 9 | src/typeck/solve.rs:1793 | `Solver::solve_pair` | 一組の制約を解く | 基へ委ねる | `Refine` の判定は R10a.28。ここでは何もしない |
| 10 | src/typeck/solve.rs:1948 | `Solver::bounds` | 型クラスの境界の制約を取り出す | 基へ委ねる | `Refine` は境界の制約でない。`continue` する |

網羅の腕を要さない箇所（`match` ではない）: `src/typeck/traits/solve.rs:435`・`454`・`459` の `if let`・`matches!`・`let ... else`、`src/typeck/solve.rs:1582`・`1615` の `if let Constraint::Flow`。`Refine` はここを通らないので、R10a.06 で腕を足さない。

## 4. 型の表示の関数の場所

型を人に見せる文字列にする関数を、呼び出しの入口から描画の実体まで挙げる。`Ty::Refined` の腕を足すのは `show_ty` であり、述語を描く関数はまだ無いので R10a.04 で `show_ty` の隣に足す（`Pred` の表示。`Integer{p | 1 <= p}` の形）。

| # | ファイル | 関数 | 役割 |
|---:|---|---|---|
| 1 | src/types/mod.rs | `Ty::show` | `Ty` を文字列にする入口 |
| 2 | src/types/mod.rs | `Ty::show_qualified` | 型構成子の修飾名を適用して `Ty` を文字列にする |
| 3 | src/types/mod.rs | `show_ty` | 再帰的な描画の実体。`Ty::Refined` の腕をここに足す |
| 4 | src/types/mod.rs | `show_args` | 型引数の描画 |
| 5 | src/types/mod.rs | `param_name` | 型パラメータ・剛な型の表示名（既定は `_`） |
| 6 | src/types/mod.rs | `TyNames` | 表示に使う名前の表（関数ではないが表示の入力） |
| 7 | src/types/builtin.rs | `BuiltinTypeId::display_name` | 組み込みの型の表示名 |
| 8 | src/types/builtin.rs | `RangeIndex::suffix` | 範囲の添字の表示 |
| 9 | src/types/scope.rs | `Range::suffix` | 範囲の表示 |
| 10 | src/typeck/context.rs | `Body::show_type` | `ITy` を診断の文字列にする入口 |
| 11 | src/typeck/context.rs | `Body::show_types` | 複数の `ITy` を同じ名前の表で描画する |
| 12 | src/typeck/context.rs | `Body::show_type_with` | 解決中の `Solver` を受けて `ITy` を描画する |
| 13 | src/typeck/context.rs | `Body::show_type_named` | 名前の表を共有して `ITy` を描画する |
| 14 | src/typeck/context.rs | `Body::show_type_qualified` | `ITy` を `Ty` に確定して描画する |
| 15 | src/typeck/context.rs | `Body::type_param_names` | 表示名の表を作る |
| 16 | src/typeck/context.rs | `Body::qualified_type_names` | 同名の型構成子の修飾名を集める |
| 17 | src/typeck/solve.rs | `Solver::show` | 診断のための `ITy` の表示 |
| 18 | src/typeck/solve.rs | `Solver::diagnostic_type` | `ITy` を表示用の `Ty` へ写す（篩を保つ必要がある） |
| 19 | src/typeck/solve.rs | `Solver::render_failure` | 逃げた剛な型の表示名を用意する |
| 20 | src/typeck/traits/collect.rs | `show` | 型クラスの診断で `Scheme` の `Ty` を描画する |
| 21 | src/typeck/traits/solve.rs | `show_argument` | 型クラスの引数（`ITy`）を描画する |
| 22 | src/typeck/decls.rs | `Decls::check_failure_types` | Fail の型を診断に出す |
| 23 | src/typeck/generate.rs | `report_value_call` | 呼び出しの値の型を診断に出す |
| 24 | src/external/check.rs | `unsupported` | 外部型の非対応を `Ty::show` で診断に出す |
| 25 | src/external/check.rs | `mismatch` | 外部型の不一致を `Ty::show` で診断に出す |
| 26 | src/external/check.rs | `user_type_note` | 利用者の型の名前を注記に出す |
| 27 | src/ir/desugar/decls.rs | `implementation` | 実装の対象型の名前を `Ty::show` で作る |
| 28 | src/cli/tools/skill/generate.rs | （`Ty::show` の呼び出し） | Skill の文書に型を出す |

`Display` の実装は `Ty`・`ITy` には無く、上の関数が文字列を作る。篩型を人に見せる形にする変更は 3・4 と 18・14 の経路に集中する。`Ty` の `Debug` の導出による `{:?}` は処理系の不具合の報告（`ir/check.rs`・脱糖の `internal`）にだけ使い、利用者に見せる型の表示には使わない。`{:?}` は篩型を構造のまま出すので、人に見せる経路へ広げない。

## 5. 補足: `src` の外にある腕（表の行数には含めない）

`cargo build -p benitoite --all-targets` は `tests/` と `examples/` もコンパイルするので、R10a.04 では次の腕も要る。依頼の grep は `src` だけなので、表の 61 行には含めない。

```text
cd crates/benitoite && grep -rnE '(^|[^I])Ty::Rigid \{' tests examples | wc -l
10
```

| ファイル:行 | 囲む関数 | 振り分け | 理由 |
|---|---|---|---|
| tests/coverage_export.rs:275 | `gen_pat` | 基へ委ねる | テスト用の独立検査。篩は基の形で見る |
| tests/coverage_export.rs:297 | `ty_json` | 基へ委ねる | 同上 |
| tests/coverage_export.rs:788 | `named_ty_json` | 処理系の不具合 | 既に `panic!` で未対応を表している。交換の版の外 |
| tests/desugar_export/exchange.rs:783 | `ty`（交換の書き出し） | 処理系の不具合 | 交換の書き出しに篩型は届かない。R10a.04 で不具合にする |
| tests/desugar_export/builtins.rs:157 | `opaque_arguments` | 基へ委ねる | 辿るだけ |
| tests/desugar_export/builtins.rs:220 | `remap_ty` | 篩を保って写す | 写す箇所なので `Ty::refined` で包み直す |
| tests/desugar_export/named.rs:384 | `well_formed` | 基へ委ねる | 基を見れば足りる |
| examples/derive_inventory/mod.rs:143 | `dependencies` | 基へ委ねる | 辿るだけ |
| examples/derive_inventory/schema.rs:90 | `ty` | 処理系の不具合 | 未対応の型として拒む。既にエラーを返す |
| examples/try_actions_inventory.rs:301 | `inventory` | 基へ委ねる | 辿るだけ |

交換の書き出しの本体は `tests/desugar_export/exchange.rs` にあり、`src` には無い。detail.md の R10a.04 の行が「書き出しの腕」と呼ぶのはこのファイルである（R10a.30 が確かめる）。交換の書き出しは、篩型に加えて依存する `FnTy`（前の引数を指す `TermVar::Bound`）にも処理系の不具合を返す（signatures.md 第2節・第9節）。R10a.04 の担当は、このことを R10a.04 の results.md へ申し送る。
