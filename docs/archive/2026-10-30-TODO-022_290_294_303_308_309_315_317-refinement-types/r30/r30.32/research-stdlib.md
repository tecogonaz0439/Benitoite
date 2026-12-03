# R30.32 調査: 標準の宣言の検査による起動の遅れ（docs/todo の TODO-340）

調べた版: ブランチ `m014/r30.32`（`2ce82fb5a`）のソース。計時は、ベンチの道具が作った release の実行ファイル二つで行った。R30 の開始（`46f3ff1ea`。表では「開始」）と R30.27（`851987f53`。表では「R30.27」）である。`851987f53` から `2ce82fb5a` までの 12 のコミットは、標準の宣言（`src/prelude/`）・コード生成の起点の収集（`bytecode/codegen/mod.rs`・`ir/required.rs`）を変えていない（`git log 851987f5..HEAD -- <それらのパス>` が空）。ソースは変えていない。

## 1. 今の経路と時間の内訳

### 1.1 標準の宣言の読み込みと検査の経路

標準の宣言は、実行のたびに、利用者のモジュールと同じ段を最初から通る。キャッシュはない。

| 段 | していること | 場所 |
|---|---|---|
| 埋め込み | 64 個のモジュールのソースを `include_str!` で `prelude::STDLIB`（`StdlibModuleSource` の表。`path`・`prelude`・`unofficial`・`text`）に置く。prelude のモジュールは 32 個・2,055 行・85,620 バイト、それ以外は 32 個・2,995 行・130,734 バイト | `<repo>/crates/benitoite/src/prelude/mod.rs` |
| 読み込み・字句解析・構文解析 | 入口を `FileId(0)` として先に読み、次に prelude のモジュールをすべて待ち行列に置く。import で辿れる非 prelude のモジュールは、見つけた順に加える。埋め込みのモジュールも、ファイルと同じく毎回 `lex`・`resolve_newlines`・`parse` する。`IdGen`（ノードと束縛の番号）は全モジュールで一つを共有する | `modules/load.rs` の `load_with_limits` |
| 内部依存 | `try … or die` があると、`Benitoite.Trait` と `Benitoite.IO.Process` を暗黙に読む | `modules/internal.rs` の `requested` |
| 名前解決 | 読んだ全モジュールを一度に解決する | `pipeline.rs` の `check_stages_counted` → `resolve::resolve` |
| 型検査 | プログラム全体で一度に行う。宣言の収集（`declaration_context`）、定数（`consts::check`）、全モジュールの全関数と実装の本体（`generate::check_function` のループ）、範囲の受理（`scoped_calls::accept_program`）、区間解析の順。区間解析だけは、標準のモジュールの定義を対象から除いている | `typeck/decls.rs` の `check_recorded`、`typeck/interval/mod.rs` の `AnalysisState::new` |
| 脱糖・コード生成（`run` だけ） | 読んだ全モジュールの定義を脱糖し、全トップレベルの定義に起点の収集（`required_bases_for`）を一度の走査で行い、全定義のバイトコードを作る | `pipeline.rs` の `desugar_checked`・`compile`、`bytecode/codegen/mod.rs` の `generate` |

`IdGen` を共有し、入口を先に読むので、標準のモジュールに振るノードの番号・束縛の番号・ファイルの ID は、利用者のプログラムの大きさと import の順で変わる。この点は 3 節の (a)(b) の費用に関わる。

`Process.bnt` は `Process.pathBases` の結果型 `Scope.PathBases` を書くために `Benitoite.Unofficial.Scope` を import する（R30.05）。`Scope.PathBases` は `Scope.bnt` の宣言ではなく、組み込みの型の表（`types/builtin.rs`。`module: &["Scope"]`）が持つ型である。`Trait.bnt` は R30 の前から `Scope` を import しており、R30.09 で At の Show の補助が加わった（R30 の前後で `Trait.bnt` 631→779 行、`Scope.bnt` 179→314 行、`IO/Process.bnt` 57→63 行。前は `git show 46f3ff1ea:<パス>` で数えた）。

### 1.2 計時の方法

段ごとの時間を測る仕組みは処理系にない（`Instant::now` を使うのは実行時と範囲の計測だけ）。そこで、プロファイラを使わず、決まった段で止まる入力を `check` に与えて、壁時計の差から段の時間を求めた。入力は次の三種を、import なし・`Scope`・`Process`・`Trait` の四通りで作った。

- `par`: `main` の本体に構文の誤りを置く。読み込み・字句解析・構文解析だけを行う（読み込みの段の誤りがあると名前解決へ進まない。02-01「誤りが見つかったときの段の進め方」）。構文の誤りがあっても import は辿る（`par_Trait` が `par_none` より 1.5 ms 長い）。
- `res`: 未定義の名前を参照する。名前解決まで行い、型検査へ進まない。
- `ok`: 空の `main`。型検査（位置の式の展開と外部の照合を含む）まで行う。`run:ok` はさらに脱糖・コード生成・実行を行う。

Python の `subprocess` と `os.wait4` で、二版と全入力を交互に 40 回（`or die` の計時は 30 回）走らせ、中央値を取った。機械は aarch64 の macOS（10 コア）で、ほかの作業（Lean と rustc）が並行して動いていた。表 1 の計時の時点の負荷平均は約 15、表 2 の計時の時点は約 3 である。負荷平均が約 30 のときの試行では、全ての値が約 1.9 倍に伸びた（表にしない）。表 1 の Process・Trait の値は TODO-340 の計時（Process 14.73→15.87 ms、Trait 22.44→23.71 ms）に近い。

### 1.3 結果

表 1　段で止まる入力の壁時計（中央値、ms）

| 入力 | 開始 | R30.27 | 差 |
|---|---:|---:|---:|
| `--version`（起動だけ） | 4.71 | 4.75 | 0.0 |
| `par` import なし | 7.02 | 6.97 | −0.1 |
| `res` import なし | 8.40 | 8.39 | 0.0 |
| `ok` import なし | 15.21 | 15.25 | 0.0 |
| `run:ok` import なし | 18.45 | 18.70 | +0.3 |
| `ok` Scope | 16.20 | 16.64 | +0.4 |
| `ok` Process | 15.53 | 16.88 | +1.35 |
| `run:ok` Process | 18.93 | 21.57 | +2.64 |
| `par` Trait | 8.15 | 8.49 | +0.34 |
| `res` Trait | 9.96 | 10.63 | +0.67 |
| `ok` Trait | 22.75 | 25.24 | +2.49 |
| `run:ok` Trait | 28.97 | 33.90 | +4.93 |

表 2　`try … or die` を使う小さなプログラム（`import Benitoite.Unofficial.IO.Process` と `uses Process.Exit` を書く。中央値、ms）

| 入力 | 開始 | R30.27 | 差 |
|---|---:|---:|---:|
| `--version` | 4.97 | 4.91 | 0.0 |
| `ok` import なし | 14.57 | 14.66 | +0.1 |
| `ok` Trait | 22.18 | 24.72 | +2.54 |
| `ok` `or die` | 22.58 | 24.95 | +2.37 |
| `run:ok` `or die` | 28.93 | 33.73 | +4.80 |

表 3　表 1 の R30.27 の列から求めた内訳（ms）

| 部分 | 構文解析まで | 名前解決 | 型検査 | 脱糖・コード生成・実行 |
|---|---:|---:|---:|---:|
| prelude（import なしと `--version` の差） | 2.2 | 1.4 | 6.9 | 3.5 |
| Trait と Scope の追加分（Trait と import なしの差） | 1.5 | 0.7 | 7.8 | 5.2 |
| Process と Scope の追加分 | 0.2〜0.5（雑音の幅） | 同左 | 約 1.4 | 1.2 |
| R30 で増えた分（Trait） | 0.3 | 0.3 | 1.8 | 2.4 |

### 1.4 読み取り

検査の時間の大部分は型検査である。prelude だけで `check` は起動の後に 10.5 ms を使い、その 66% が型検査、21% が構文解析まで、13% が名前解決である。prelude は全てのプログラムが読むので、どのプログラムもこの 10.5 ms を払う。

Trait を読むプログラムは、型検査にさらに 7.8 ms を使う。Trait と Scope は合わせて 1,093 行で、prelude（2,055 行）の約半分の行数なのに、型検査の時間は prelude より長い。Trait は 64 個の実装と 111 個の関数（`match` が 68 箇所）を持つので、行あたりの本体の検査が重い可能性がある（測っていない）。`try … or die` は内部依存で Trait と Process を読むので（表 2）、Trait の費用は Trait を import しないプログラムも払う。

R30 の増分は、Trait を読むプログラムで `check` が約 2.5 ms、`run` が約 4.9 ms である。`run` の増分の半分（2.4 ms）は検査の後の段（脱糖・コード生成）にあり、標準のモジュールの全定義を脱糖・コード生成することによるとみる（段の中の内訳は測っていない）。Process だけを読むプログラムの増分（1.35 ms）は、Scope の読み込み（`ok` Scope が import なしより 1.4 ms 長い）とほぼ一致する。

`--version` だけでも約 4.7 ms かかる。これは検査と関係がなく、本調査の対象の外である。

## 2. 他の言語の処理系の方式

| 処理系 | 保存するもの | 作る時点 | 版の不一致の検出 | 読み方 |
|---|---|---|---|---|
| OCaml の `.cmi` | モジュールの名前、シグネチャ（`Types.signature_item` の並び）、依存するインタフェースの名前と CRC の一覧、フラグ（[cmi_format.ml](https://raw.githubusercontent.com/ocaml/ocaml/5.2/file_formats/cmi_format.ml)） | `x.mli` のコンパイル時。`.mli` がなければ `x.ml` のコンパイル時（[マニュアル 13.1](https://ocaml.org/manual/5.2/comp.html)）。標準ライブラリの `.cmi` は標準ライブラリのディレクトリに置かれ、既定で探索される（同、`-I`・`-nostdlib`） | 先頭の magic number を比べ、末尾 3 バイトを除いて一致すれば別の版の処理系の物として `Wrong_version_interface`、一致しなければ `Not_an_interface`（cmi_format.ml の `read_cmi`）。依存の CRC が食い違えば `Inconsistent_import`（[persistent_env.ml](https://raw.githubusercontent.com/ocaml/ocaml/5.2/typing/persistent_env.ml)） | モジュール名を初めて参照したときに `Mod.cmi` を探して読み、表に置く（persistent_env.ml の `find_pers_struct`、マニュアル 13.3） |
| GHC の `.hi` | 依存するモジュールをコンパイルするのに要る情報（公開する関数の型、データ型の定義など）。バイナリの形式（[User's Guide 5.8.2](https://downloads.haskell.org/ghc/latest/docs/users_guide/separate_compilation.html)） | 各モジュールのコンパイル時。内容が同じなら上書きしない（同 5.8.7） | magic number（64 ビットの対象と 32 ビットの対象で値が違う）、インタフェースの版、プロファイルの印を比べる（[GHC.Iface.Binary](https://raw.githubusercontent.com/ghc/ghc/master/compiler/GHC/Iface/Binary.hs) の `readBinIfaceHeader`）。再コンパイルの要否は、各インタフェースの MD5 の指紋と、使った物の指紋の一覧で判断する（User's Guide 5.8.9） | 読んだ宣言の型検査を遅延する（[GHC.IfaceToCore](https://raw.githubusercontent.com/ghc/ghc/master/compiler/GHC/IfaceToCore.hs) の Note [Lazily checking Unfoldings]、Note [Positioning of forkM]） |
| Lean 4 の `.olean` | 精緻化した後の環境を直列化した物で、環境が要る実行時の対象を詰めたヒープの領域を含む。非公開・公開・サーバ用の三つのファイルに分ける（[Language Reference 5.5](https://lean-lang.org/doc/reference/latest/Source-Files-and-Modules/)） | モジュールの精緻化の後 | 先頭の `olean` の印、形式の版とフラグを常に比べ、`LEAN_CHECK_OLEAN_VERSION` を定義したビルドでは githash も比べる（[module.cpp](https://raw.githubusercontent.com/leanprover/lean4/master/src/library/module.cpp)）。保存と読み込みは同一の実行ファイルで行う前提である（[Lean.CompactedRegion](https://lean-lang.org/doc/api/Lean/CompactedRegion.html)） | 保存した基底の番地へ mmap し、置けなければ確保して全体を読む（module.cpp）。読み込みで命令を再実行しない（Reference 5.5） |
| Rust の rlib・rmeta | 依存の側からパスで参照するのに要る情報（公開するマクロ・トレイト・型・項目）と、コード生成に要る場合だけ MIR。独自のバイナリ形式（[rustc-dev-guide「Libraries and metadata」](https://rustc-dev-guide.rust-lang.org/backend/libs-and-metadata.html)） | クレートのコンパイル時。標準ライブラリは対象ごとの `rust-std` の部品として配る（[rustup「Components」](https://rust-lang.github.io/rustup/concepts/components.html)） | rustc の版を記録し、別の版の物を読まない。Strict Version Hash（HIR のノード・上流のハッシュ・ソースのファイル名から作る 64 ビットのハッシュ）が違うクレートを飛ばす（rustc-dev-guide） | 依存を参照したときに読む（同） |
| Scala 3 の TASTy | 型検査の後の完全な AST（[Scala 3 の TASTy の概要](https://docs.scala-lang.org/scala3/guides/tasty-overview.html)） | `scalac` が `.class` と一緒に作る（同） | 先頭の 4 バイトの後に major・minor・experimental の版と道具の版の文字列を置く。major が一致し、安定版の minor が読む側より小さいか、三つの値が全て一致すれば読む（[TastyFormat.scala](https://raw.githubusercontent.com/scala/scala3/main/tasty/src/dotty/tools/tasty/TastyFormat.scala)） | 分割コンパイルで、Scala 3 のライブラリの `.class` の代わりに読む（概要） |
| Python の `.pyc` と凍結したモジュール | `.pyc` はバイトコード。3.11 から、起動に要る中核のモジュールのコードの対象を、インタプリタの中に静的に確保する（[What's New in 3.11「Faster Startup」](https://docs.python.org/3/whatsnew/3.11.html)） | `.pyc` は import の時点。凍結したモジュールはインタプリタのビルドの時点 | `.pyc` の先頭の magic number がバイトコードと形式の版を表す。ソースとの一致は、時刻と大きさ、またはソースのハッシュ（確かめる・確かめないの二種）で判断する（[PEP 552](https://peps.python.org/pep-0552/)） | 凍結したモジュールは、キャッシュを読んで復元する手順を省いて評価する。起動は 3.10 より 10〜15% 速い（What's New in 3.11） |
| Erlang の `.beam` | BEAM の目的コード（[Code Loading](https://www.erlang.org/doc/system/code_loading.html)） | コンパイル時。起動に要るモジュール（preloaded）は、通常のビルドでは作り直さず、作った物を固定の場所に写して使う（[erts/preloaded/src/Makefile](https://raw.githubusercontent.com/erlang/otp/master/erts/preloaded/src/Makefile)） | 本調査では確かめていない | 対話の形態では初めて参照したときに読み、組み込みの形態では起動の台本に従って起動時に全てを読む（Code Loading、[System Principles](https://www.erlang.org/doc/system/system_principles.html)） |

共通する点は二つある。一つは、型検査の結果を、依存の側が要る形（OCaml・GHC・Rust はインタフェース、Lean・Scala は検査後の構造の全体）でファイルに保存し、処理系の版を表す印と内容のハッシュで食い違いを断ることである。もう一つは、読み込みか読んだ物の検査を、参照されるまで遅らせることである（OCaml・GHC・Rust・Erlang の対話の形態）。どの処理系も、保存の形式を処理系の版に強く結び付けている。Lean は同一の実行ファイルを前提とし、GHC は版の文字列が違えば読まない。保存の形式を持つ方式は、保存の形式と検査器の両方を保守する費用を伴う。

## 3. Benitoite で取れる案

### 3.1 案に共通する制約

- 大域の可変状態の禁止（AGENTS.md「大域の状態」）: `OnceLock` で実行の間に結果を使い回すことはできない。実行ファイルに埋め込む不変のバイト列（`include_bytes!` の値）は、初期化の後に変えない表と同じ扱いになる（02-04「標準ライブラリのソースの持ち方」の表の扱い）。復元は実行ごとに行う。
- 組込み向けの構成: 新しい大きな依存を足さない。保存の形式は、`usize` ではなく固定の幅の整数で書き、32 ビットの対象でも同じ物を読めるようにする。
- 標準の宣言の誤りは処理系の不具合である: どの案でも、標準の全ての宣言と本体を検査するテストを lib の既定の集合に残す。
- 全体の検査であること: 型検査は全モジュールを一度に扱い、出力（`TypeckOutput`）をノードの番号で引く。標準のモジュールの ID は利用者のプログラムで変わる（1.1）。

### 3.2 案

**(a) ビルドの時点で標準の宣言を検査し、結果を埋め込む。** 解決と型検査の出力を直列化して実行ファイルに埋め込み、実行のたびに復元して、利用者のモジュールの検査をその続きから行う。`build.rs` からは処理系自身を呼べない（クレートが自分に依存できない）ので、実際には `gen_skill` と同じく、生成の段（example）で作った物を版の管理に入れ、古くないことをテストで確かめる形になる。必要な作業は、(1) 標準のモジュールの番号を利用者のプログラムから独立させる（標準のモジュールを先に読むか、番号の空間を分ける。`FileId(0)` を入口とみなす箇所を全て直す）、(2) AST・解決の表・型検査の表・型クラスの実装の表・エフェクトの表などの直列化、(3) 型検査を「標準の側の状態から始める」形へ分ける（実装の重なりや孤立した実装の検査は全モジュールを見ている）、の三つである。読むモジュールの集合が import で変わるので、モジュールごとのインタフェースにするか、全ての標準のモジュールの一つの写しにするかを決める必要がある。全てを一つの写しにすると、import していないモジュールの実装が見える・コード生成の対象が増えるなど、振る舞いが変わる可能性がある。効果の上限は、prelude で 10.5 ms、Trait で 10.0 ms から復元の時間を引いた値で、復元の時間は測っていない。費用は最大で、型検査の内部の型を変えるたびに生成物を作り直すことになる。並行の worktree の間で生成物が衝突しやすい。

**(b) 処理系の版ごとの検査の結果を、実行時のディスクのキャッシュに置く。** (a) の (1)〜(3) を全て要し、加えてキャッシュの置き場・同時の書き込み・処理系の版とソースのハッシュによる無効化を要する。初回の実行は速くならない。書き込めない環境（ハーネスのサンドボックス、組込み）では効果がない。キャッシュを書き換えられると型とエフェクトの検査を飛ばせるので、静的検査の保証がキャッシュの完全性に依存する。推さない。

**(c) モジュールを分け、`Process.bnt` が `Scope` の全体を読まずに `Scope.PathBases` を書けるようにする。** 言語に再公開（re-export）の規則がない（01-03 に見当たらない）ので、`Scope` を小さなモジュールに分けると公開の名前 `Scope.PathBases` が変わる。公開の名前を保つ形として、標準のモジュールの中に限り、組み込みの型の表にある型（`Scope.PathBases` は `types/builtin.rs` の型）を、そのモジュールを import せずに限定名で書ける規則（(c1)）が考えられる。型の同一性と表示名は表のままなので、公開の名前・診断の型の表示・生成 Skill の署名は変わらない見込みである（確かめていない）。効果は Process だけを読むプログラムで約 1.4 ms で、Trait を読むプログラム（`or die` を含む）には効果がない。Trait から Scope への依存を除くには、Scope の型の Show の実装を `Scope.bnt` へ移す必要がある（実装は型クラスか型の宣言のモジュールにしか書けない。01-06）。すると `Scope` が `Trait` を import し、`Scope` を読むプログラムが Trait の 7.8 ms を払うので、逆効果になりうる。

**(d1) prelude のモジュールを、参照されたときだけ読む。** OCaml・Erlang の対話の形態に当たる。prelude の幅付きの数の型のモジュール（`Integer8`〜`UnsignedInteger64`、約 700 行）などを、名前か型が現れたときだけ読む。リテラル（`1s8`）やほかのモジュールの実装のように、名前を書かずに型が現れる場合の規則を足す必要があり、型クラスの実装の見え方が変わる可能性がある。prelude の意味（import なしで使える）を変える度合いが大きい。

**(d2) 標準のモジュールの本体を、使われる物だけ検査する。** 宣言（型・レコード・型クラス・実装の頭部・エフェクト・関数の署名）は今のまま全て検査し、標準のモジュールの関数と実装のメソッドの本体だけを、利用者の本体から到達する物に限って検査する。GHC が読んだ宣言の検査を遅延するのに近い。関数の署名を全て書く言語なので、本体の検査は他の本体の検査の結果を要しない見込みである（`check_recorded` は本体を一つずつ `check_function` で検査する）。区間解析が既に標準の定義を除いている（1.1）ことが前例になる。`check` では、標準の本体を一つも検査しなくてよい。`run` では、利用者の本体の解決と型検査の結果（束縛の参照と辞書の選択）から到達する標準の定義を求め、それらを検査し、そこから到達する物を繰り返し加える。脱糖・コード生成も同じ集合に限る。脱糖が挿入する標準の関数（`or die` の報告、文字列の埋め込みの Show、篩の検査、Property など）は、常に起点に入れる。診断の位置・公開の振る舞い・生成 Skill（ソースと宣言から作る）は変わらない。標準の本体の誤りは、全ての本体を検査する形態のテストで検出する。効果の上限は、`check` で標準の本体の検査の時間（prelude と Trait の型検査の 6.9 ms と 7.8 ms のうち本体の分）、`run` で加えて到達しない定義の脱糖・コード生成（Trait で 5.2 ms のうち到達しない分）である。本体の分の割合は測っていない。

**(e) 標準の宣言の検査そのものを速くする。** Trait と Scope の型検査は、行あたり prelude の約 2 倍の時間を使う（7.8 ms／1,093 行と 6.9 ms／2,055 行。1.4）。実装や関数の数に対して線形より速く増える処理（実装の表の作り直し、網羅性の判定など）があれば、プロファイルで見つけて直せる可能性がある。保存の形式も規則の変更も要らない。効果は見つけた物による。

### 3.3 比較

| 案 | 実装の大きさ | 保守 | 公開の振る舞い・診断の位置・Skill | 制約との関係 | 効果の見込み（R30.27、表 3） |
|---|---|---|---|---|---|
| (a) 埋め込み | 最大。番号の独立、直列化、型検査の分割 | 型検査の内部の型を変えるたびに生成物を作り直す。worktree の間で衝突する | 位置は保てる（ソースも埋め込む）。読むモジュールの集合の扱いで振る舞いが変わりうる | 不変のバイト列なら大域の状態の規約に触れない | 上限: 全プログラムで約 10 ms、Trait でさらに約 10 ms。復元の時間を引く |
| (b) ディスクのキャッシュ | (a) より大きい | (a) に加え無効化と置き場 | (a) と同じ | 書き込めない環境で効かない。保証がキャッシュの完全性に依存する | 二回目以降は (a) と同程度。初回は無し |
| (c1) 組み込みの型の限定名 | 小。名前解決の特例とテスト | 小 | 変わらない見込み（確かめる） | 触れない | Process だけを読むプログラムで約 1.4 ms。Trait・`or die` には無し |
| (d1) prelude の遅延読み込み | 中 | 中 | prelude の意味と実装の見え方が変わりうる | 触れない | 幅付きの数の型の分（測っていない） |
| (d2) 本体の遅延検査 | 中。到達の繰り返し、脱糖・コード生成の対象の限定、全検査の形態のテスト | 脱糖が挿入する標準の関数の一覧を保つ | 変わらない | 触れない | `check`: 標準の本体の検査の分（上限は prelude 6.9 ms＋Trait 7.8 ms の本体の分）。`run`: 加えて未到達の定義の脱糖・コード生成 |
| (e) 検査の高速化 | 見つけた物による | 小 | 変わらない | 触れない | 不明 |

## 4. 推す案と、R30 の中で行う場合の作業の分け方

(d2) を推し、(c1) を任意で加える。(d2) は、公開の振る舞い・診断・Skill を変えず、保存の形式を持たないので保守の費用が小さい。効果は全てのプログラムに及び、R30 の増分（At の Show の補助の本体、Scope の At の関数の本体）はほとんどのプログラムから到達しないので、`check` の R30 の増分の大部分を消す見込みである。ただし効果の大きさは本体の検査の割合で決まり、その割合はまだ測っていない。そこで最初に短い試行で割合を測り、小さければ (e) へ切り替える。(a)(b) は、本体の遅延の後も宣言の検査と構文解析・名前解決（prelude で約 3.6 ms）が残る場合の次の段の候補とし、R30 の中では行わない。

| 作業 | 内容 | 見込み | 短い試行で確かめる点 |
|---|---|---|---|
| T1 試行（本番に残さない計測） | 手元で `check_stages_counted` と `check_recorded` の各段に一時の計時を入れ、release でビルドして、表 1 の入力で段ごとと、本体の検査の利用者・標準の別を測る | 能動 1 時間程度。release のビルドの所要は不明 | 標準の本体の検査が型検査の何割か。Trait の本体の検査が行あたり重い理由（(e) の候補の有無） |
| T2 依存の確かめ（読むだけ） | 標準の本体の検査の結果を他の段が使うか調べる。定数の評価、範囲の受理（`accept_program`）、篩の計画、`narrowed`、脱糖が挿入する標準の関数の一覧 | 能動 1〜2 時間 | 本体を検査しない関数があると誤りになる段の一覧 |
| T3 `check` の本体の省略 | `check` で標準のモジュールの本体の検査を省く形態を加え、全てを検査する形態をテストに残す | 能動 半日程度（T2 の結果による） | 標準の全てのテスト（ゴールデン、spec_examples、生成 Skill の照合）が変わらないこと |
| T4 `run` の到達の繰り返し | 到達する標準の定義の本体だけを検査し、脱糖・コード生成も同じ集合に限る | 能動 1 日程度（T2 の結果による） | `run`・`test`・`--report=json` の出力と、標準の本体の誤りのテストが変わらないこと |
| T5 (c1)（任意） | 標準のモジュールの中だけ、組み込みの型の表の型を import なしの限定名で書けるようにし、`Process.bnt` の `import Benitoite.Unofficial.Scope` を外す | 能動 2〜4 時間 | 型の表示・診断・生成 Skill の `Process.pathBases` の署名が `Scope.PathBases` のままであること |
| T6 測定 | short の比較（benchmark の手順）と表 1・表 2 の再計時 | 能動 1 時間程度 | R30 の開始と比べた退行の疑いの件数 |

見込みの時間は、類似の作業の記録で校正していない推定である。T1 の後に見積もり直す。
