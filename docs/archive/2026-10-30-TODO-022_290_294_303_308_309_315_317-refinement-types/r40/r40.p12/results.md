# R40.P12 型検査の性能の対策二つ（義務の近道を広げる・篩型の述語の共有）

2026-11-20。担当は Claude Opus 5.5（サブエージェント）。作業木は `../Benitoite-r40`（枝 `m014/r40.p12`）、基準 B_WORK は `7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f`。git の書き込み操作は行っていない（compare に渡すため `git stash create` で参照を作らないコミットの対象を一つ作っただけである。第4.3節）。原因の調べは [perf-r40-findings.md](../perf-r40-findings.md)。

## 1. 変えたファイル

| ファイル | 対策 | 内容 |
|---|---|---|
| `crates/benitoite/src/typeck/context.rs` | P1 | `finish_refine_obligations` の自明な義務（`trivial`）の条件から `obligation.value.is_none()` を外した。値の項の局所も `obligation_locals` に入れる。局所を読む自明な義務のために、文脈を写さずに従来の経路と同じ検査を確かめる `trivial_context_closed` と補助（`binding_entry_indices`・`entry_state_cached`・`entry_locals`・`context_has_ancestor`）を加えた。`locals_present_in` を、鎖の節を写さずに参照で辿る形に改めた |
| `crates/benitoite/src/types/refine.rs` | P2 | 共有の述語の型 `SharedPred`（`Arc<Pred>`）と、正規形の判定 `is_conjunct_normal` |
| `crates/benitoite/src/types/mod.rs` | P2 | `RefinedTy.pred` を `SharedPred` にし、`pred_shared` を加え、`into_parts` が共有の述語を返す。`Ty::refined` に正規形の近道を足し、共有の述語から作る `Ty::refined_shared` を加えた。`instantiate_indices`・`instantiate_ranges`・`subst`・`norm` は共有のまま作り直す |
| `crates/benitoite/src/typeck/infer.rs` | P2 | `IRefinedTy.pred` を `SharedPred` にした |
| `crates/benitoite/src/typeck/solve.rs`・`solve/layers.rs`・`solve/effect_key.rs`・`solve/provenance.rs`・`traits/solve.rs` | P2 | zonk（`ZonkHead::Refined` が共有の述語を指す）・finalize・層（`Layer.pred`）・制約の鍵（`Part::Refined`）・出どころの写しで、述語を `SharedPred::clone` で共有する |
| `crates/benitoite/src/typeck/calls.rs`・`decls.rs`・`effects/handle.rs`・`generate.rs`・`records.rs`・`refine_ctx.rs`・`scoped_calls.rs`・`src/runtime/assert.rs`・`src/types/signature.rs` | P2 | 新しい述語を作る箇所は `SharedPred::new` で包み、述語をそのまま保って基だけを作り直す箇所は `Ty::refined_shared` と `SharedPred::clone` にした |
| `crates/benitoite/src/typeck/tests/refine_check.rs`・`tests/refinement.rs` | P2 | 試験の中の `IRefinedTy` の構築を `.into()` に、述語の比較を `*refined.pred` に直した（確かめる内容は変えていない） |

設計書（`docs/design/`）は `RefinedTy`・`IRefinedTy` の表現と義務の近道を書いていない（`git grep` で確かめた）ので、変えていない。Lean（`formal/`）は変えていない。

## 2. P1 の論証（値の項を持つ自明な義務の近道）

### 2.1 対象の義務

`trivial` は、確定した行き先 `to` が篩を持たず、型引数の無い型構成子（スカラー）で、出どころ `from` の篩を全て除いた基 `from.base()` が `to` と等しい義務である。R40.39 の型クラスのメソッドの呼び出し（`Trait.Show.show(0)`・`Trait.Order.compare(x: 0, y: 1)`）と、R40.40 の値と lambda を混ぜた呼び出し（`apply(value: x0, f: lambda …)`）の値の引数の義務が、値の項を持ったままこの形になる。

### 2.2 判定が変わらないこと

処理系の判定 `refine_check::check_outcome` は、値の項の経路 `value_route` と型の経路 `type_route` の二つを試す。`value_route` は先頭の `outcome.value.as_ref()?` の後、`let Ty::Refined(target) = &outcome.to else { return None }` で、行き先の頂上が篩型でなければ働かない。したがって値の項の有無にかかわらず、この形の判定は `type_route` の `decompose(from, to)` だけで決まり、分解の葉が無いので `Accepted { usage: [] }` になる。値の項を持たない同じ形の義務と同じ判定であり、デバッグのビルドでは従来どおり `debug_assert_eq!` で全節の文脈の判定と照合する（lib の全件はこの照合を通った）。

### 2.3 文脈を作る途中の検査が変わらないこと

従来の経路は、記録する文脈を作る途中で、未確定の型の E0407（`obligation_context_refs`）と、文脈に無い局所を除けない E0474（`out_context_entries_checked`）を出しうる（RV-R10b.38c4b-perf の F1）。近道でもこの二つを従来と同じに保つ。

- 義務の型と値の項が局所を読まないときは、従来の近道と同じく `always_kept_resolved` で、常に残す節が全て確定して局所を読まないことを確かめ、未確定なら同じ E0407 を出す。値の項の局所を `obligation_locals` に入れたので、値の項が局所を読む義務はこの枝に入らない。
- 局所を読むときは `trivial_context_closed` が真のときだけ文脈を省く。真になるのは、常に残す節と、義務の型・値の項・残す節が読む局所の節の閉包の全ての節について、型が確定していて（`kept_entry_state` が `Unresolved` でない）、閉包の各局所の `Binding` の節が値の文脈の表に一つだけあり、その節が義務の文脈の鎖に在るときである。このとき、従来の `obligation_context_refs`（`narrow` でない形）が残す節はこの閉包と同じであり、どの節も確定しているので E0407 は出ない。残す節の型と事実が読む局所は全て鎖に在るので、`out_context_entries_checked` は局所を除かず E0474 も出ない。偽なら従来の経路で文脈を作るので、診断は従来と同じ位置に出る。
- 表の中に同じ局所の節が二つ以上ある場合と、親が子より後に積まれた表（`UNKNOWN_CONTEXT_LINK`）では偽を返し、従来の経路に任せる。

省くのは判定と、記録に使わない狭い文脈と、局所を読まない場合の記録する文脈だけである。記録する文脈を空で残すのは従来の近道と同じ扱いであり、記録する文脈を読むのは試験だけである。義務の数・番号・値の項・`refine_results` の判定は変わらない。

### 2.4 Lean の実入口での同じ形

作業木の `formal/` の `CheckInfer` で、引数の部分型の義務は次のように作られる。

- 直接の呼び出しの値の引数（`Benitoite/Release/Refinement/Surface/CheckInfer.lean` 506〜516 行、`.call f _ positions args` の `callValues?` の枝）と、値と値でない引数が混ざる呼び出し（同 517〜524 行、`inferExprsFuel` の後の `valTelInfo`）、メソッドの頭（429 行の `.methName` も同じ `valTelInfo`）は、どれも `inferValsTel` を通る。
- `inferValsTel`（`CheckInferCertificates.lean` 343〜352 行）は、引数ごとに `inferArg` で実引数の型 `b` を計算し、義務を `inferLe q certs Γ Φ (argumentObligation path) 0 b a`（350 行）で作る。値の項は `inferArg`（286 行〜）の期待型が `.refined base p` の場合（289 行）だけに読まれ、篩の無い期待型では `.var j` は文脈の型（296 行）、`.const c` は定数の型（299 行）を返すだけで、値の項から義務を作らない。
- `inferLe` の `leFuel`（`CheckInferCertificates.lean` 111〜121 行）は、`b = {x | p}` と `a = x` のとき `.trans (.forget x p) (.refl x)` を返す（`a` が既に等しければ 112 行の `.refl`）。`LeCertificate.check`（`CheckSubtyping.lean` 208 行）は `.forget`・`.refl` を論理の問い合わせ無しに `true` にし、`Γ`・`Φ` を読まない。
- 期待型の位置の強制 `coerceExpr`（`CheckInfer.lean` 94 行〜）も、値の項を使うのは行き先が `.refined b p` の場合（111 行）だけで、それ以外は `inferLe s.type target` の `E_Sub`（115 行）である。

したがって Lean の実入口でも、篩の無い行き先への値の引数は、値の項を読まず、文脈にもよらない forget の証明書で自明に閉じる。値の引数で型クラスのメソッドを呼ぶ形が実入口（`checkProgramAccepted`）で受理されることは、既存の `ValueCallEntryExamples.lean` 59 行の `#guard accepted (methodMaterials [] (.fixed .top) [.fixed .top])` が確かめている。Lean のビルドは走らせていない（Lean を変えていない）。

### 2.5 `locals_present_in` の書き換え

`locals_present_in` は、値の文脈の鎖を `value_context_chain` で節の写しの列にしてから探していた。値の項を持つ呼び出しの義務ごとに問うので、classes-300 では本体の長さと呼び出しの数の積の写しになっていた。鎖を参照のまま近い側から辿り、全て見つかった時点で止める形にした。鎖が途中で引けない場合は、従来も見つかっていない局所が残るので偽であり、答えは変わらない。

## 3. P2 の設計（篩型の述語の共有）

- **共有の型**: `crate::types::refine::SharedPred = std::sync::Arc<Pred>`。`IRefinedTy`・`RefinedTy`・層の `Layer`・制約の鍵の `Part::Refined` の述語をこの型にした。`Rc` でなく `Arc` にしたのは、確定した型 `Ty` が段のスレッドから呼び出し側へ返るためである（`pipeline::on_large_stack` は `T: Send` を要し、`CheckResult` は `TypeckOutput` の `Ty` を持つ）。推論の型 `ITy` は段のスレッドの中だけで使うが、finalize が `ITy` の述語を写さずに `Ty` へ渡せるよう、同じ型にした。大域の可変状態は足していない。
- **共有で O(1) になった箇所**: `ITy` と `Ty` の複製と解放（派生の `Clone`・`Drop`）、`Solver::zonk_checked` の篩型の包み直し、`finalize_zonked`・`finalize_failure_type_normalized`・`diagnostic_type`・`traits::solve` の確定、層の取り出し、出どころの写し、制約の鍵、`Ty` の `instantiate_indices`・`instantiate_ranges`・`subst`・`norm` と、宣言・ハンドラ・範囲の具体化（`decls`・`effects/handle`・`scoped_calls`・`signature`・`runtime/assert`）。
- **正規形の近道**: `Ty::refined` は述語の連言の葉を集めて右へ入れ子の `And` に組み直す。基が篩型でなく、述語が既にその形（`is_conjunct_normal`: `True` でなく、`And` の左が `True` でも `And` でもない葉で、右へ続く）なら、組み直しても同じ木になるので、組み直さずに使う。`Ty::refined_shared` は同じ条件で共有の述語をそのまま使い、そうでなければ `Arc::unwrap_or_clone` で取り出して `Ty::refined` に渡す。
- **書き換えの箇所**: 共有の述語をその場で書き換える箇所は無かった（`&mut` で述語を書き換える箇所があれば型の誤りになるが、一つも出なかった）。述語を変える箇所（`bind`・`replace_slots`・`abstract_lambda_pred`・値の束縛の述語など）は、どれも新しい述語を作って `SharedPred::new` で包む。今後その場で書き換えるときは `Arc::make_mut` を使う（`SharedPred` の説明に書いた）。
- **等号・ハッシュ・順序・表示**: `Arc<Pred>` の `PartialEq`・`Hash`・`Ord`・`Debug` は中の `Pred` に委ねるので、型の等号・制約の鍵の重複の除去・表示は変わらない。lint の `clippy::clone_on_ref_ptr` に従い、共有の写しは `SharedPred::clone(&…)` と書いた。

## 4. 性能

### 4.1 測り方

- 版: R40 の開始 `922bfdd7b`（compare の既存のビルド）、B_WORK（作業木で `cargo build --release --locked` したもの。表の「B_WORK」）、P1 の後（P1）、P1＋P2 の後（P2。今の作業木）。
- 主な数値は、`/usr/bin/time -l` の命令数（instructions retired、Apple の CPU の計数）で取った。測った間、別の作業木の担当の cargo のビルドが重なり、load average は 4〜18 だった。外側の時間は負荷で 10〜40% ぶれたが、命令数は同じ版を繰り返して ±1% 以内（interval-range-256 だけ ±2%）で安定していたので、前後の比較に使った。入力は short の入力そのもの（`target/bench/compare/inputs/<名前>/…/main.bnt`）を `check` した。測りの台本は scratchpad の `perf/ti.py`・`perf/rows.sh`（一時のもの）。

### 4.2 検査の行の命令数（百万命令、`check`）

| 行 | 開始 922bfdd7b | B_WORK | P1 | P2（今） | B_WORK → P2 |
|---|---:|---:|---:|---:|---:|
| interval-range-64 | 273.1 | 639.4 | 626.5 | 408.4 | −36% |
| interval-range-256 | 653.8 | 2105.1 | 2043.7 | 1173.4 | −44% |
| classes-300 | 639.8 | 734.8 | 672.3 | 659.6 | −10% |
| higher-0-300 | 483.5 | 532.4 | 504.6 | 498.3 | −6% |
| order-string-candidates | 242.9 | 273.6 | 273.3 | 263.7 | −4% |
| order-map-candidates | 246.2 | 284.1 | 284.8 | 273.5 | −4% |
| order-record-candidates | 218.7 | 245.4 | 244.1 | 236.8 | −4% |
| runtime-list-short | 145.3 | 169.9 | 169.9 | 158.5 | −7% |
| 空の main | 99.8 | 108.3 | 107.9 | 107.3 | −1% |

単位の版で見ると（同じ測り方）、classes-300 は R40.39 の前（20f41a6ad）692.6 → R40.39（f2917caae）759.2 で、P1 の後は 671.9 と R40.39 の前を下回った。higher-0-300 は R40.40 の前（91eb8dad0）493.8 → R40.40（1b22160d8）530.9 で、P1 の後は 504.2（R40.40 の増分 37 のうち 27 が戻った）。残りの差は `trivial_context_closed` が節の状態を初めて調べるときの finalize（`kept_entry_state`）と、R40.40 のほかの変更（呼び出しの生成の側）である。

interval-range-256 の P2 の後のプロファイル（8 kHz、593 標本）では、`Pred::clone`・`clone_pred_spine`・`Pred` の drop は上位から消えた。残りは層の決定（`LayerState::finish` 20%）、義務の判定（`finish_refine_obligations` 23%、うち証明 8%）、zonk（16%。束縛名 `BinderName` の `String` の複製を含む）であり、調べの見立てのとおり R40.12 が意図して加えた篩の検査が大半である。

### 4.3 short（compare）

`python3 tools/bench/compare/run.py --tier short --state before=922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0 --state after=449c022c82cca171be153fa39c0c02cd3ba5bd9f --name r40-p12-vs-r30` を、ビルドを使い回せる本体のリポジトリの根（`<本体の作業木>`。compare の道具は 922bfdd7b と B_WORK で同じ）で一度走らせた。`after` は作業木の今の変更（この results.md を除く追跡中のファイル）を `git stash create` で作ったコミットの対象であり、参照・索引・作業木を変えない。compare の README は状態に完全なコミット ID を求めるので、この方法を選んだ。作業木と `449c022c8` の木の差が無いことを `git diff --stat 449c022c8` で確かめた。記録は本体のリポジトリの `tools/bench/results/2026-11-20-449c022c-r40-p12-vs-r30/`（未追跡。前の short の記録と同じ扱い）にある。

- 条件: 既定5標本、全族の代表点。始めの load average は 7.0（1 分）、終わりは 19.2（別の作業木のビルドが重なった）。所要 133 秒（after のビルドを含む）。出力の照合は全節で通った。
- 判定: 退行の疑い 3（interval-range-64・interval-range-256・runtime-list-short）、判定不能 53、ほかは達成。前の short（`2026-11-20-9fa2dc5f-r40-stage-vs-r30`）の退行の疑いは 8 だった。

| 行 | 前の short の before → after（秒） | 今の short の before → after（秒） | 今の判定 |
|---|---|---|---|
| interval-range-64 | 0.0197 → 0.0392 | 0.0203 → 0.0275 | 退行の疑い（+7.3 ms） |
| interval-range-256 | 0.0410 → 0.1194 | 0.0419 → 0.0692 | 退行の疑い（+27.4 ms） |
| classes-300 | 0.0396 → 0.0462 | 0.0404 → 0.0423 | 達成 |
| higher-0-300 | 0.0301 → 0.0336 | 0.0312 → 0.0316 | 判定不能（差がぶれ以下） |
| order-string-candidates | 0.0221 → 0.0245 | 0.0218 → 0.0233 | 達成 |
| order-map-candidates | 0.0223 → 0.0250 | 0.0221 → 0.0243 | 達成 |
| order-record-candidates | 0.0196 → 0.0223 | 0.0199 → 0.0216 | 達成 |
| runtime-list-short | 0.0271 → 0.0552 | 0.0279 → 0.0553 | 退行の疑い（実行の R40.08。この作業の対象外で、別の担当の P3 が扱う） |

interval-range の残りの退行の疑いは、第4.2節のとおり R40.12 が加えた篩の検査そのものの費用である（申し送り）。

## 5. 検査と測定の実行

| 何を | コマンド | 終了 | 外側の時間 |
|---|---|---|---|
| P1 の後の試験 | `cargo test --locked -p benitoite --test refinement_domains --test property_library` | 0（21 passed・2 ignored、79 passed） | 1 分 36 秒（ビルド込み） |
| P1 の後の lib の typeck | `cargo test --locked -p benitoite --lib typeck` | 0（607 passed・2 ignored） | 2 分 23 秒 |
| P2 の後の試験 | `cargo test --locked -p benitoite --test refinement_domains --test property_library --test desugar_export --test golden` | 0（golden 71 passed・1 ignored、desugar_export 2 passed、21、79） | 2 分 30 秒 |
| P2 の後の lib の typeck | `cargo test --locked -p benitoite --lib typeck` | 試験の中の `IRefinedTy` の構築が型の誤りでコンパイルできず、直して下の lib の全件で走らせた | — |
| clippy の全対象 | `cargo clippy --locked -p benitoite --all-targets` | 0（警告なし） | 数分 |
| 作業末の検査 | `scripts/check.sh --level work --base 7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f --test refinement_domains --test property_library`（fmt、既定の構成の clippy〔lib・tests・examples〕、lib の全件、関係する統合試験、ソースの規則、生成した Skill の照合、仕様の網羅の集計） | 0（lib 2125 passed・33 ignored、21、79） | 2 分 52 秒 |
| short | 第4.3節のコマンド | 0 | 2 分 13 秒 |

依頼の順（short の後に build・clippy・fmt・lib の全件）と逆に、作業末の検査を short の前に走らせた。検査で直しが要ると short を測り直すことになるためである。検査の後にソースは変えていない。

途中でディスクの空きが 27 GB まで減ったので（別の作業木のビルドと重なった）、short の前にこの作業木の `target/debug/incremental`（3.9 GB）だけを消した。


## 6. test-audit の四つの問い

試験は加えていない。既存の試験の直しは、型の変更に伴う構築と比較の書き方だけである。

1. 守る振る舞い: 受理と拒否・診断・義務の番号と判定・型の等号と表示を変えないこと。どちらの対策も観察できる振る舞いを変えない性能の対策である。
2. 捕まえる退行: P1 の近道が判定か文脈の検査を変えれば、デバッグのビルドの `debug_assert_eq!`（全節の文脈の判定との照合）、篩の試験（lib の `typeck::tests::refinement`・`refine_check`、`refinement_domains`・`property_library`）、ゴールデン試験の診断が失敗する。P2 の共有が述語の内容を変えれば、同じ試験と `desugar_export` の書き出しの照合が失敗する。
3. 既存の試験で足りる理由: 近道の条件（局所を読まない・読む、値の項の有無）と E0407・E0474 の経路は、以前の近道（RV-R10b.38c4b-perf）で加えた試験と篩の試験群が既に通っており、新しい規則は加えていない。性能そのものは試験にせず compare の short で見る（07-03 の方針）。
4. 本番に要らない差し込み口: 加えていない。

## 7. 共通の指示の grep

`git diff 7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|=> true|unwrap_or|filter_map|continue;)'` の行は次の二つである。

| 行 | 場所 | 扱い |
|---|---|---|
| `continue;` | `context.rs` の `trivial_context_closed`、閉包の局所の重複を飛ばす `if visited.contains(&binding) { continue; }` | 既に調べた局所を二度調べないだけで、誤りを捨てない |
| `Ty::refined(base, binder, refine::SharedPred::unwrap_or_clone(pred))` | `types/mod.rs` の `Ty::refined_shared` | `Arc::unwrap_or_clone`（共有していなければ取り出し、していれば写す）であり、`Option`・`Result` の既定値への置き換えではない |

## 8. 申し送り

- interval-range の残りの増分（開始の版の約 1.8 倍）は、層の決定と義務の判定そのものである。調べの候補 2（同じ形の義務の判定の結果を覚える）と、束縛名 `BinderName` の共有（zonk ごとに `String` を写している）は、この作業では行っていない。
- 計測の補助（`perf/ti.py`・`perf/rows.sh`・`perf/tc.py`）は scratchpad の一時のものであり、改造のディレクトリへは写していない。
