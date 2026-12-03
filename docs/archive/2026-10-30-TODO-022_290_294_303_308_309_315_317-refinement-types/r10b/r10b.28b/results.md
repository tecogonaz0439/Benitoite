# R10b.28b 群 D の処置の確認の残り（RV-R10b.D の N1〜N4）

## 1. 基準と変えたファイル

- 基準: `e584d18ba63ea937d0b5f91eae49deb4116006e7`（`B_WORK`。R10b.28a と R10b.29 の取り込みの後）。
- 変えたファイル:
  - `crates/benitoite/src/typeck/context.rs`（N1。判定の前提の絞りの閉包に、残す `Binding` の型と `Fact` の述語が読む `Arg` のスロットを足した。`collect_pred_slots` を足した）
  - `crates/benitoite/src/typeck/calls.rs`（N2。パイプの左辺を位置 0 の `Arg` として文脈へ積み、呼び出しの後に外す）
  - `crates/benitoite/src/typeck/records.rs`（N3。全体の篩の葉ごとの義務の主の位置を、葉が読む欄の値の式にした）
  - `crates/benitoite/src/types/mod.rs`（N4。関数型の引数の名前を、引数の型・結果型の中の値の番号の表示に写した）
  - `crates/benitoite/src/typeck/tests/refine_check.rs`（完了条件の 3 試験の行と、`refined_record_update_rechecks_whole` の義務の探し方）
- 公開の signature・構成子・関数の引数と戻り値は変えていない。git の操作（commit・checkout・branch・stash・reset など）はしていない。

## 2. 実装

### 2.1 N1: 前提の閉包で束縛の型と事実が読むスロットも集める

`context.rs` の `relevant_out_context` は、判定に渡す文脈から参照されない `Arg` を除く。従来は義務の型・値の項からだけスロットを集めていたが、残す `Binding` の型と
`Fact` の述語もスロットを読む（期待型から採ったラムダの引数の型、`.29` の分岐の事実）。
閉包の反復で、`Binding` の型は `collect_ty_slots`、`Fact` は `collect_pred_slots` で
スロットを集め、その `Arg` の節を残す。足すのは既に残している節が参照する `Arg` だけで、
新しい種類の前提は足さない（P2）。閉包は反復なので、足した `Arg` の型がさらに別の
スロットを読む場合も届く。

### 2.2 N2: パイプの左辺の位置 0 の `Arg` を後の引数の文脈へ積む

`calls.rs` の `generate` は、パイプの左辺を評価した後に、その型を
`ValueCtxEntry::Arg { call, index: 0 }` として値の文脈へ積み、`e.args` を型付ける。
呼び出しの後と、引数の型付けが失敗して戻るときは、積む前の文脈へ戻す（.20b の扱い）。
これで `5 |> hof(f: lambda(x) need(n: x) end lambda)` のラムダの本体が、位置 0 の
スロットを引ける（Lean の `E_CallDirect` の `bindParams Γ as`）。

積む処理は `#[inline(never)]` の `push_inserted_argument` に出す。`generate` は深い
呼び出しの入れ子で再帰するので、この関数の枠を大きくすると、16 MiB の測定用の
スレッドで `stages_fit_the_measured_stack_through_deep_operators` が溢れる
（実測: 呼び出しの形・深さ 996 で、基準 16,613,376 バイト、直後 16,859,136 バイト、
補助へ出した後 16,629,760 バイト。設計書 02-01「関数の呼び出しと処理系のスタック」）。

### 2.3 N3: 全体の篩の葉の診断を、葉が読む欄の値の位置にする

`records.rs` の `add_whole_obligation` は、全体の篩を連言の葉ごとの義務に分ける
（.28a の所見 2）。全ての葉に record の式の位置を与えると、同じ位置・同じ文の
E0474 が葉の数だけ並ぶ。葉の項から `ArgSlot` を集め、その位置の欄の値の式の位置を
主の位置にする（複数なら宣言の位置が最も小さい欄）。欄を読まない葉は record の式を
指す。判定（全ての葉が `Proved` のときだけ受理）は変えていない。

### 2.4 N4: 関数型の引数の名前を、内側の値の番号の表示に写す

`types/mod.rs` の `show_ty` は、型が現れる位置の外側の値の束縛の名前（`bounds`）を
受け取る。関数型の引数 `i` の型を描くときは前の引数の名前を近い順に、結果型を描く
ときは全ての引数の名前を渡す。`refinement_is_displayable` は、篩の自己（`Bound(0)`）と、
`bounds` で名前を引ける `Bound(k)` を表示できるとする。`show_term` はその番号を
引数の名前で描く。名前を引けない番号（関数型の外の値の番号・局所・引数のスロット）
を含む層は従来どおり省き、`#番号` を出さない（.28a の所見 7）。構成子の値を値として
使う形の結果の篩は、引数が欄の名前なので、この写しで欄の名前として表示される。

## 3. 完了条件の確かめ

（`<repo>` は作業ディレクトリの根。コマンドは `<repo>` の根で実行した。）

| 完了条件 | 実行したコマンド | 出力の行 |
|---|---|---|
| N1・N2 の行を足した試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::lambda_against_dependent_parameter_is_not_internal` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1939 filtered out; finished in 0.53s` |
| N3 の数と位置の行を足した試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::whole_record_obligation_splits_conjuncts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1939 filtered out; finished in 0.30s` |
| N4 の表示の行を足した試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_field_references_are_not_shown_in_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1939 filtered out; finished in 0.22s` |
| 途中の検査（refine_check） | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 15.23s` |
| `desugar_export` を別に一度 | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.79s` |
| `coverage_export` を別に一度 | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.13s` |
| 反例の台本（`misses=0`） | `bash r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now`・`misses=0` |
| lib 全件（表示と文脈の変更のため追加で一度） | `cargo test -p benitoite --lib` | `test result: ok. 1908 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 149.76s` |

### 3.1 表の形の試験の行

- `lambda_against_dependent_parameter_is_not_internal`: 受理の行は `k: 5`、`k37`
  （`hof(k: 5, f: lambda(x) need(n: 1) …)`）、`m04`（依存する `k` を持つ期待型の
  ラムダが `Span(low: 1, high: 2)` を返す）、`k17`（入れ子の `hof`・`hofy` の
  `need(n: y)`）、`e06`（`5 |> hof(f: …)`）。拒否の行は `k: -5` と `e07`
  （`-5 |> hof(f: …)`、E0474）。拒否の行は全て内部の不具合でないことを確かめる。
- `whole_record_obligation_splits_conjuncts`: 受理の行は自己だけを読む篩 10 欄を
  引数で作る行と 12 欄をリテラルで作る行。拒否の行は 12 欄の一つを 0 で作る行
  （E0474）と、5 欄を全て 0 で作る行（E0474 が 5 件、主の位置が 5 つの欄の値で
  全て異なる）。
- `record_field_references_are_not_shown_in_diagnostics`: `List.map(xs: xs, f: W)`
  の行（E0454、`#` を出さない、`-> W` を出す）、`Span(low: 1, high: 5)` を
  `Integer` の位置へ流す行（E0401、`Span.low(value)` と `Span.high(value)` を出す）、
  `h10` の行（E0401、expected が `b: Integer{v | a <= v}`、found が
  `b: Integer{v | a < v}` で異なり、`#` を出さない）。

### 3.2 N3・N4 の再現の確認

`r10b/rv-d2-probes/` の入力で、変更の前後の debug の実行ファイルの出力を確かめた。

- `c16.bnt`: 変更の前は同じ位置（`return R(a: 0, b: 0, c: 0, d: 0, e: 0)` の全体）に
  E0474 が 5 件。変更の後は 5 件の位置が `a: 0`・`b: 0`・`c: 0`・`d: 0`・`e: 0` の
  5 つのリテラルになる。
- `h10.bnt`: 変更の前は expected と found がどちらも
  `Reference[function(a: Integer, b: Integer) -> Unit]`。変更の後は expected が
  `b: Integer{v | a <= v}`、found が `b: Integer{v | a < v}` になる。

## 4. 探りの比較

基準のコミットのソースからビルドした debug の実行ファイルと、この版の
`<repo>/target/debug/benitoite` で、次の 711 本を `check` し、終了状態と最初の
診断の符号を比べた（`r10b/rv-d2-probes/` 190 本、`r10b/rv-d-probes/` 279 本、
`r10b/r10b.24/probes/`〜`r10b/r10b.29/probes/` 232 本、`r10b/r10b.28a/probes/` 10 本）。
`rv-d2-probes` の `Lib/Bad.bnt` はモジュールなので数えない。

変わったのは 13 本で、全て終了状態 3（内部の不具合）から、受理か利用者向けの
E0474 へ移った。取り込み前に受理していた入力が拒否へ移ったものは無い。

| 入力 | 取り込み前 | この版 | 理由 |
|---|---|---|---|
| `rv-d2-probes/k37` | 終了状態 3（`IllSorted(UnboundVar(ArgSlot))`） | 受理 | N1。期待型のラムダの引数の型が読む `k` の `Arg` を前提に残す |
| `rv-d2-probes/k38` | 終了状態 3（同上） | E0474 | N1。`need(n: -1)` は `0 < -1` を満たさない（Lean も拒否） |
| `rv-d2-probes/k39` | 終了状態 3（同上） | 受理 | N1。`p: Integer{v | 0 < v}` の事実で `need(n: p)` が閉じる |
| `rv-d2-probes/k40` | 終了状態 3（同上） | 受理 | N1。後に書いた `k: 5` の `Arg` も前提に残る |
| `rv-d2-probes/k42` | 終了状態 3（同上） | 受理 | N1。`y <- 3` の型が `k` の `Arg` を読む。`0 < 3` |
| `rv-d2-probes/k17` | 終了状態 3（同上） | 受理 | N1。入れ子の `hof`・`hofy` の外側の `k` を前提に残す。`need(n: y)` は `y > 0` |
| `rv-d2-probes/k20` | 終了状態 3（同上） | 受理 | N1。外側の `k: 5` から `x > 5`、`need(n: x)` は `x > 0` |
| `rv-d2-probes/k21` | 終了状態 3（同上） | E0474 | N1。外側の `k: -5` から `x > 0` は出ない（Lean も拒否） |
| `rv-d2-probes/k22` | 終了状態 3（同上） | 受理 | N1。内側の `k: 0` から `y > 0`、`need(n: y)` が閉じる |
| `rv-d2-probes/k23` | 終了状態 3（同上） | 受理 | N1。同上（名前付き引数の順を逆にした形） |
| `rv-d2-probes/m04` | 終了状態 3（同上） | 受理 | N1。期待型のラムダの本体の `Span(low: 1, high: 2)` が全体の篩 `1 <= 2` を満たす |
| `rv-d2-probes/e06` | 終了状態 3（`OpenContext`） | 受理 | N2。パイプの左辺 `5` が位置 0 の `Arg` として文脈に在り、`x > 5` から `x > 0` |
| `rv-d2-probes/e07` | 終了状態 3（`OpenContext`） | E0474 | N2。`x > -5` から `x > 0` は出ない（Lean も拒否） |

`rv-d-probes`、`r10b.24`〜`r10b.29`、`r10b.28a` の探りでは、終了状態と符号の
変わった入力は無い。`rv-d2-probes` で終了状態 3 になる入力は 0 本になった。
711 本のうち終了状態 3 のまま残るのは `r10b.26/probes/phantom_param.bnt` の 1 本だけで、
単位の節が既知の形として残してよいとしたものである。

## 5. test-audit の作成時の関門

問いは `.claude/skills/test-audit/SKILL.md` の「作成時の関門」の四つである（文はそのまま）。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

### `lambda_against_dependent_parameter_is_not_internal` に足した行

1. Lean の `E_CallDirect` が引数の値を `bindParams Γ as` の下で型付ける形を守る。
   依存する引数を持つ期待型のラムダの本体が、前の引数の `Arg` のスロットを引けること
   （受理 5 行）と、引けない・満たさない形が利用者向けの E0474 になること（拒否 2 行）、
   内部の不具合（終了状態 3）を出さないことを守る。
2. N1 の閉包から `Binding`・`Fact` のスロットを落とすと k37・m04・k17 が終了状態 3 に
   戻る。N2 の `Arg` を積むのをやめると e06・e07 が終了状態 3 に戻る。受理の行を
   E0474 に変える（証明を通さない）と受理の行が落ちる。
3. .28a の試験は `k: 5`・`k: -5` の 2 行だけで、期待型の引数が前の引数以外の
   スロット（`need(n: 1)`・record の結果・入れ子・パイプ）を読む形を持たない。
4. 要しない。`check_files`（型検査の公開の入口）だけを使う。

### `whole_record_obligation_splits_conjuncts` に足した行

1. 全体の篩の葉ごとの義務が、落ちた葉を欄の値の位置で報告することを守る
   （E0474 が 5 件、主の位置が 5 つで全て異なる）。受理の条件（全ての葉が `Proved`）
   は .28a の行が守る。
2. 全ての葉に record の式の位置を与えると、主の位置が 5 つとも同じになり、
   この行が落ちる。葉を `True` として捨てる・`Proved` 以外を受理に使うと、
   0 を含む record が受理されて E0474 の数が 0 になる。
3. .28a の試験は 12 欄の一つを 0 にする行で「E0474 があること」だけを見ており、
   同じ位置の重複も葉ごとの位置も見ていない。
4. 要しない。`check_files` だけを使う。

### `record_field_references_are_not_shown_in_diagnostics` に足した行

1. 関数型の中の値の番号を引数の名前に写して表示することを守る。比べる二つの型が
   同じ文字列にならず、`a <= v` と `a < v` の差が出て、`#` を出さない。
2. 表示の判定を「`Bound(0)` 以外は省く」に戻すと、expected と found がどちらも
   `b: Integer` になり、この行が落ちる。引数の名前の写しを外すと `_` になる。
3. .28a の試験は欄の観測（`Span.low(value)`）と結果型の全体の篩を見るが、
   関数型の引数を読む篩の表示を見ていない。
4. 要しない。`Ty::show` の表示だけを変え、公開の signature は変えない。

## 6. 共通の指示の 9 の grep

`<repo>` の根で実行した。

```text
$ git diff e584d18ba63ea937d0b5f91eae49deb4116006e7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            .expect("the record binding resolves");
```

この行は `src/typeck/tests/refine_check.rs` の試験のモジュールの中（`refined_record_update_rechecks_whole`）である。全体の篩の義務を位置ではなく理由の欄で探すために、record の束縛の解決を確かめる。`unwrap`・`expect`・`as` の数値の変換は、試験のモジュールの外では増やしていない。

## 7. 計画からのずれと申し送り

### 7.1 実装の選び方

- N3 は「落ちた葉を一つの診断にまとめて注記で列挙する」ではなく「葉が読む欄の
  引数の位置を主の位置にする」を採った。診断の文言の表（`diag::codes`）を変えずに
  済み、どの欄の値が葉を満たさないかが位置で分かる。
- N4 は関数型の引数の名前を `show_ty` の再帰へ渡す形にした。`Ty::show` の公開の
  signature は変えていない。構成子の値を値として使う形の結果の篩は、引数が欄の
  名前なので、同じ写しで欄の名前として表示される。
- N2 の `Arg` を積む処理は `#[inline(never)]` の補助へ出した。`generate` の枠を
  大きくすると、深い呼び出しの測定用の試験（16 MiB）が溢れるためである（第 2.2 節）。
- `refined_record_update_rechecks_whole` の義務の探し方を、`reason.span` の一致から
  `ReasonKind::RecordField { field }` が record の束縛であることに変えた。N3 で
  全体の篩の葉の主の位置が欄の値になったためである。確かめる契約（全体の篩の義務が
  在り、行き先が篩型であること）は変えていない。

### 7.2 触るファイルの外

無い。`types/refine.rs` の試験も、表示の変更で期待が変わるものは無かった
（`cargo test -p benitoite --lib types::` で 69 passed、2 ignored）。

### 7.3 申し送り

- 性能: 群 C の後の性能の入力（`http64`・`http256`・`classes300`・`range256`）は
  この作業木に無い。取りまとめの比較に委ねる。探りでは、N1 で前提に足す `Arg` は
  残す節が参照するものだけであり、N2 はパイプの呼び出しだけに `Arg` を一つ積む。
  711 本の探りで E0475 が新しく出た入力は無い。深い呼び出しの測定用のスタックは、
  基準 16,613,376 バイト、この版 16,629,760 バイト（+16,384 バイト）である。
- `r10b.26/probes/phantom_param.bnt` の終了状態 3 は既知の形として残した（.28a の
  N5 と同じ）。
- N4 の表示で、`bounds` に名前が無い引数（`param_names` の欠け）は `_` と描く。
  名前を引けない番号として層を省くのは、局所・引数のスロット・関数型の外の値の
  番号だけである。`.28a` の所見 7 の「`#番号` を出さない」は保っている。

## 8. 局所の検査（取りまとめの依頼の三つ）

| 検査 | コマンド | 出力 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s``（直前の試験のビルドの後で最新） |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.79s``（警告なし） |
| fmt | `cargo fmt --all -- --check` | 差なし（`cargo fmt --all` で直した後に確かめ直した） |

## 取りまとめの確かめ（2026-11-15）

- 第7.1節の実装の選び方を受け入れる。N3 は、落ちた葉を、葉が読む欄の値の位置で報告する。
- 取りまとめは、群 C・D のレビューの探りと処置の確認の探り、.24〜.29・.28a の探り、計 1,136 本を、取り込み前の版（.28a と .29 を合わせた版）とこの単位の debug の実行ファイルで走らせて比べた。
  - 変わったのは 13 本で、第4節の表と一致した。どれも終了状態 3 から、受理か E0474 へ移った。
  - 受理していた入力が拒否へ移った例は無い。
  - 終了状態 3 で残るのは、既知の `c07b`・`c07c`・`phantom_param` の 3 本だけである。
- 作業末の work
  - コマンド: `scripts/check.sh --level work --base e584d18ba63ea937d0b5f91eae49deb4116006e7 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 1、約 7 分半。落ちたのは `random_programs` の `random_differential` だけである。反例は 0 件で、300 本の所要（80 秒）が試験の予算（60 秒）を超えた。
  - 原因: 別の作業木で R10b.30 のビルドと試験が並んでおり、負荷平均が 30〜38 だった。負荷が下がった後（負荷平均 3 前後）に比べ直した。
    - 基準の版（変更を一時に退けた同じ作業木）: 54.6 秒。
    - この版: 56.2 秒と 54.7 秒（試験の一式は 7 件とも通った）。
  - 差は揺らぎの範囲で、この単位の退行ではない。古くなった検査として `random_programs` だけを走らせ直し、通った。基準の版でも予算の 60 秒まで約 1 割しか余裕がないことを、取りまとめの申し送りに書いた。
- 性能: `http64`・`http256`・`classes300`・`range256` は 0.19・0.33・0.37・0.35 秒で、取り込み前は 0.17・0.32・0.36・0.34 秒である（3 回の最小。負荷の高い間の測定）。
- 深い呼び出しの測定用のスタックは、16 MiB の測定用のスレッドの 99% に近い（第7.3節。基準 16,613,376 バイト、この版 16,629,760 バイト）。段末までに確かめる申し送りの項目である。
