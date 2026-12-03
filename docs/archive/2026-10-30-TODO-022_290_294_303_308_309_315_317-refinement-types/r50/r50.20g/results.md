# R50.20g F-CONN の m1macmini の四つの失敗の処置

基準は `m014/r50-f-int` の `4954e17867059d1ab3829806ed7c8bd3bd38f23a` である。F-CONN の比較は `c52cbfae9e7806ab88d839eb32fc134b706386b6` の版で走った（両者の差は `scripts/check/formal_plan.py` だけで、比較の意味に関係しない）。m1macmini の `batch4-independent-0000`・`program-desugar-0000`・`program-builtins-0000`・`program-coverage-0000` の四部分の失敗を調べた。取得関数の結果型の篩と末尾の match の数は R50.20e の担当なので扱っていない。

結果は次のとおりである。

| 部分 | 失敗の原因 | 処置 | 局所の再実行 |
|---|---|---|---|
| `batch4-independent` | 試験の入力の版が古い | 試験を直した | 通った |
| `program-desugar`・`program-builtins` | 読み手が `rustDiagnostic` の欄を知らない | 読み手を直した | 次の原因（カタログ対象外の鍵）で止まる |
| `program-coverage`（と上の二つの次の段） | 全件の三文書に P1 対象外の入力 24 件が残り、表 10 の読み手が対象外の鍵を拒否する | 直していない。計画と固定期待の判断が要る | 通らない |

## 1. `batch4-independent`: 試験の入力の版

m1macmini の生の出力では、`test_integer_readers_and_aliases` の `coverage-program` の 2 件が `coverageProgramDiff: unsupported coverage-program exchange version: 8; regenerate with version 9` で失敗した。試験は `integer outside i64` を期待していた。

R50-L.13（`f11dcdf77`）はプログラムの網羅性の交換を版 9 にし、読み手（`Refined.coverageProgramVersion`）、各 fixture、`test_named_exchange.py` の `EXCHANGE_VERSIONS` を版 9 に揃えた。`test_batch4_exchange.py` のこの試験だけは、独立の網羅性とプログラムの網羅性の両方に版 8 を書き込んでいた。読み手は値の範囲より先に版を照合するので、値の検査まで届かない。読み手の検査の順序は変わっていない。

処置: 版を `test_named_exchange.py` の `EXCHANGE_VERSIONS[f]` から取る（独立の網羅性は 8、プログラムの網羅性は 9）。期待（`integer outside i64` での終了 2）は変えていない。

最後に通った記録: R50.17 の独立八段の実行（`f19971a81`。この版はまだ L.13 の版 9 を含まない）と、群 C の締めの検査（11-23）である。L.13 の後、F-CONN の前にこの試験を通した記録は見つからなかった。

## 2・3. `program-desugar`・`program-builtins`: `rustDiagnostic` の欄

m1macmini の生の出力では、`desugarDiff` と `builtinCheck` が `unexpected exchange field: rustDiagnostic` で終了 2 になった。R50.20a（`71b2b0b21`）は、Rust が型付きの入力を作る前に拒否した入力の corpus の行に、先頭のエラーの符号と一次位置を `rustDiagnostic` として加えた（全件の書き出しでは 418 件の拒否のうち 415 件。残り 3 件は `NoMainFile` で欄を持たない）。比較の台本は C16 の除外の行をこの欄と独立の期待で照合する（`formal_plan.py` の `_surface_part`・`_prepared_surface_keys`）。一方、Lean の corpus の読み手（`Exchange/Version.lean` の `validateSyntaxFields`）は入力の行の欄を固定の一覧で照合しており、この欄を加えていなかった。

R50.20a の局所検査は、Rust の書き出し試験と `formal_plan.py --self-test` で欄の値を確かめたが、拒否の行を含む corpus を Lean の読み手へ渡していなかった。F-LOCAL の接続用の束は Rust の拒否 1 件を含んで `desugarDiff` が終了 0 だったが、R50.20a の前の書き出しである。表層の部分（`surface-all`）は Rust が拒否した入力について Lean を起動しないので、F-CONN でもこの欄を読まなかった。

処置: 読み手を直した。`stripRustDiagnostic` が `excluded` の空でない行に限って `rustDiagnostic` を受け、形（`code` は文字列か null、`location` は null か `{source,start,end,path,index}` で `start ≤ end`、`path`・`index` は null）を確かめてから取り除く。残りの欄は従来どおり固定の一覧で照合する。`excluded` が空の行にこの欄があれば `rustDiagnostic on a checked input` で拒否する。同じ関数を使う `desugarDiff`・`builtinCheck`・`surfaceCheck`・`surfaceCheckAll`（`V19.readCorpus`）と `readCorpusMaterial` がこの欄を読める。Lean の判定はこの欄を使わず、拒否の行は従来どおり除外として数える。

書き出しを変えなかった理由: 比較の台本は corpus の行からこの欄を読む（R50.20a の決定。C16 の除外の照合）。書き出しから外すと台本も変える必要があり、`formal_plan.py` はこの作業の範囲外である。読み手の変更は受ける欄を書き出しに合わせるだけで、P1 と比較の判定の意味、交換の版、Lean の定義・言明は変えない。設計書 07-04「交換の形式の版」に欄の形と読み手の扱いを一段落で加えた。

## 4. `program-coverage` と残る原因: カタログ対象外の鍵

m1macmini の生の出力では、`coverageProgramDiff` が `unknown builtin catalog key: Task.all` で終了 2 になった。2・3 を直した後、`desugarDiff` と `builtinCheck` も同じ拒否で止まる（下の表の「全件」）。

原因: 全件の書き出しの builtins には、Task・TaskGroup の 7 名を呼ぶ golden の 23 入力の参照がある。表 10 の読み手（R50.08c で導入）は、カタログの対象外の名前（J70-8 で署名を持たせない 7 名）を組み込みの鍵として認めない（`V19.readBuiltins`・`materializeBuiltins`）。対象外の 7 名を除いても、`Benitoite.Network.Http.serve`（対象外の標準本体）を参照する 1 入力で `out of scope standard key` の拒否が続く。これらは P1 の対象外の 24 入力（固定の入力表の `p1Outside`、24 入力・42 定義）である。

表層の部分は、P1 の対象外の入力を入力ごとに分けて Lean を起動しない（`_surface_part` の `outsideNames`）。プログラム全体の三段（`program-desugar`・`program-builtins`・`program-coverage`）は全件の三文書をそのまま渡す。加えて `named-final` の `check_program_desugar` は、固定の入力表の範囲の分類（24 入力の 42 定義はすべて `inScope`）から、これらの定義を `desugarDiff` の一致に数えることを期待している。表 10 の読み手の拒否の規則と、計画のプログラム全体の段と固定期待が食い違っている。全件の書き出しを読む `surfaceCheckAll` が `unknown builtin catalog key: Task.all` で止まることは R50-L.06as（11-23）が記録しており、群 C の締めは生成入力の `TaskGroup.open` による拒否を記録した。R50.17 と F-LOCAL がこの三段を通したのは、対象外の入力を含まない小束である。表 10 の後、全件の三文書をこの三つの読み手で通した記録は見つからなかった。

この原因は依頼の止める条件（計画の誤り）に当たるので、直していない。次のどちらかを決める必要がある。

| 案 | 内容 | 変える場所 |
|---|---|---|
| A（推す） | プログラム全体の三段に、表層の部分と同じ P1 の対象外の判定（`_scope`）で 24 入力を除いた三文書と網羅性の文書を渡す。`check_program_desugar` と builtins・網羅性の固定集計も、24 入力を対象外として数える | `formal_plan.py`（R50.20f の範囲）、`check_named.py`、固定期待の承認 |
| B | 比較の三つの読み手だけが対象外の鍵を受け、その入力を対象外に分類する。`surfaceCheck`・`surfaceCheckAll` は今の拒否を保つ | Lean の三つの読み手と 07-04、`named-final` の固定期待 |

A を推す理由: P1 の対象外の扱いを表層の部分と揃えられ、表 10 の読み手の規則（J70-8）を変えない。B は、読み手が鍵を拒否するという R50.08c の規則を比較の道具だけで変え、対象外の入力の脱糖を比べ続けるためには、署名のない鍵を持つ入力の準備の扱いを新しく決める必要がある。

## 原因を除いた写しでの観測

除いた写しは調査のための一時の入力で、計画の入力ではない。全件の入力は mpgz690edgew の F-CONN の束（m1macmini と同じ SHA-256。網羅性の文書は m1macmini の部分の出力の写し）を使った。読み手は本作業の worktree でビルドしたものである。

| 入力 | `desugarDiff` | `builtinCheck` | `coverageProgramDiff` |
|---|---|---|---|
| 全件 1,832 入力（`rustDiagnostic` あり） | 終了 2、`unknown builtin catalog key: Task.all`、42.45 秒 | 終了 2、同じ、45.27 秒 | 終了 2、同じ、0.69 秒 |
| 修正前の読み手、全件から `rustDiagnostic` を除いた写し | 終了 2、`unknown builtin catalog key: Task.all`、51.06 秒 | 終了 2、同じ、46.26 秒 | （未実行。この文書を読まない） |
| Task の 7 名を参照する 23 入力を除いた 1,809 入力 | 終了 2、`out of scope standard key: Benitoite.Network.Http.serve`、46.54 秒 | 終了 2、同じ、48.03 秒 | 終了 0、`matches=16472 bindings=6048 matched=22520 mismatched=0 outOfScope=0 fuelExhausted=0`、2.71 秒 |
| P1 の対象外の 24 入力を除いた 1,808 入力 | 終了 1、328.82 秒（下記） | 終了 0、`checkedInputs=1390`、`errors=[]`、要約の比較の不一致 0、324.01 秒 | 終了 0、`matches=16470 bindings=6048 matched=22518 mismatched=0 outOfScope=0 fuelExhausted=0`、3.91 秒 |

P1 の対象外を除くと、`builtinCheck` は 1,390 入力を検査して終了 0 になった（1,808 入力のうち 418 件は Rust の拒否）。`desugarDiff` は文書を読み終え、定義ごとの比較で終了 1 になった。golden はプログラム 388 一致・2 不一致・418 除外、定義 1,189 一致・2 不一致。random はプログラム 1,000 件すべて不一致、定義 71,778 一致・1,000 不一致である。不一致 1,002 件の内訳は次のとおりである。

| 定義 | 差の位置 | 件数 | 内容 |
|---|---|---:|---|
| `FormalOuter.inner`（random 全件） | `definition.header.ret` | 1,000 | Lean の脱糖の取得関数の結果型は欄の構成子の判定の篩を持つ。Rust の書き出しは篩のない data の型 |
| `Model.Positive.hidden`（`testdata/eval/k1-opaque`） | `definition.header.ret` | 1 | 同上 |
| `structuralEquality`（`testdata/test/opaque-wrapper-equality.bnt`） | 組み込みの呼び出しの型実引数 `prim.tys[0].data.args[0]` | 1 | Lean は `List[Integer]` に長さ 0 より大の篩を残し、Rust は篩のない `List[Integer]` |

前の 1,001 件は R50.20e が扱う取得関数の結果型の篩と同じ形に見える。最後の 1 件は呼び出しの型実引数の篩であり、R50.20e の範囲に入るかは確かめていない。

## 同じ原因の調査

- `rustDiagnostic`: F-CONN の束の corpus のうち、この欄を持つのは `named-programs-corpus.json` と `interval/manifest/manifest-corpus.json` だけである。後者は区間の照合の台本（`check-manifest.py` の `--legacy-corpus`）が入力の名前だけを読み、Lean の読み手には渡らない。欄を書くのは `desugar_export.rs` の拒否の分岐だけである。corpus の行を読む Lean の入口は `validateSyntaxFields` を共有するので、今回の変更で全て読める。
- カタログ対象外の鍵: 束の builtins のうち対象外の 7 名を参照するのは `named-programs-builtins.json` だけである。この文書を全件で読む段は `program-desugar`・`program-builtins`・`program-coverage` で、表層の部分は入力ごとに分けて対象外を除く。`named-final` は三段の報告を前提にするので、三段が通るまで通らない。

## test-audit の作成時の関門

| 試験 | 観察可能な契約 | 捕まえる退行 | 既存の試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `test_named_exchange.py` の `test_whole_corpus_readers_keep_rust_rejections` | 全件の書き出しと同じ形の拒否の行（`rustDiagnostic` あり・位置 null の両方）を、`desugarDiff`・`builtinCheck`・`coverageProgramDiff`・`surfaceCheckAll` が除外として読み、検査した入力の件数を変えない。形の違う診断と検査済みの行の診断を終了 2 で拒否する | 読み手が書き出しの欄を拒否する、除外の行を検査済みに数える、欄を検査済みの行で黙って読む | 既存の独立入力は拒否の行を持たない。Rust の書き出し試験は Lean の読み手を起動しない | 不要。既存の fixture に書き出しと同じ形の行を加える |
| `RefinedExamples.lean` の `#guard` 5 件 | `validateSyntaxFields` が受ける形と拒否する形 | 同上（ビルド時に確かめる） | 同上 | 不要 |
| `test_batch4_exchange.py` の版の取り方 | 値の範囲の拒否を現行の版で確かめる | 版の照合が先に断り、値の検査が試されない | 期待は既存。版の固定値が古くなった | 不要 |

新しい試験を修正前の読み手（F-CONN の版のビルド）へ向けると、`desugarDiff`・`builtinCheck`・`surfaceCheckAll` の受理の 3 件と、位置のない診断の `desugarDiff` の 1 件、計 4 件が `unexpected exchange field: rustDiagnostic` で失敗した。

## 検査

検査は mpgz690edgew の worktree で行った。Lean のプロセスは `lakefile.toml` の `-M 12288` で動かした。

| コマンド | 終了 | 外側の時間 |
|---|---:|---|
| `cd formal && lake env lean -M 12288 Benitoite/Exchange/Version.lean` | 0 | 3.13 秒 |
| `cd formal && lake build`（既定。F-CONN の版の生成物を写してから） | 0、`Build completed successfully (2753 jobs).`、`sorry` なし、最大常駐 8,966,808 KB | 3 分 57 秒 |
| `python3 -B formal/tests/test_batch4_exchange.py` | 0、`Ran 15 tests`、`OK` | 100.45 秒 |
| `python3 -B formal/tests/test_named_exchange.py` | 0、`Ran 14 tests`、`OK` | 166.90 秒 |
| `scripts/check.sh --level work --base 4954e17867059d1ab3829806ed7c8bd3bd38f23a --dry-run` | 0。`formal_build` だけを選んだ | 数秒 |
| `scripts/check.sh --level work --base 4954e17867059d1ab3829806ed7c8bd3bd38f23a` | 0、`selected checks passed` | 数秒（直前の `lake build` の生成物を使った） |
| 全件と除いた写しへの三つの読み手 | 上の表 | 上の表 |

`test_named_exchange.py` の初回は、加えた試験の期待の件数（fixture の入力が 2 件であること）を誤って 1 件としていたので 2 件失敗した。件数を fixture から数えるように直した。
