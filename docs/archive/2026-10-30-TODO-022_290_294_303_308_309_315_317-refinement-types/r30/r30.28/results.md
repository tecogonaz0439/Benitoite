# R30.28 実装の結果

2026-11-18。指定の基準 B_WORK は `851987f535b13d3fedcdf04869684193b5ff4489`、作業場所は `<repo>`、ブランチは `m014/r30.28` である。開始時の `git diff --stat B_WORK` の出力は空であった。`private/AGENTS.md` は存在しなかった。依頼文の R30.28 の写しは、`units.md` から分割された `units-de.md` の該当節と一致した。作業中に別の担当によって HEAD が `bba54f2af2cc2ed846d8a9c999e12425218c5b2a` へ進んだ。B_WORK からの追加は R30.27 の結果記録の4行だけであり、本担当は同ファイルを編集していない。git の書き込み操作、ネットワークの利用、本番の処理と固定署名の変更は行っていない。

## 変更したファイル

| ファイル（リポジトリの根から） | 変更 |
|---|---|
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.28/inventory.md` | 新規。構築経路14行・範囲位置のある組込み14行・信頼境界6行を、現在の入口、Lean の相手、試験の完全名、実行の出どころに対応させた |
| 同ディレクトリの `denials.md` | 新規。DET-R01〜R26 の全番号、R30 の試験の完全名、後続の段が受け持つ部分と未実装の理由、TODO-341 の受理範囲の差を記録した |
| 同ディレクトリの `results.md` | 本書。完了条件と局所の検査、作成時の関門、grep、計画との差を記録した |
| `crates/benitoite/src/builtins/table.rs` | 試験だけ。既存の棚卸し試験を14件の名前の集合との一致まで強め、標準宣言の型引数と行引数が0である試験を追加した。実物の標準宣言と範囲署名の照合の準備を二試験で共有した |
| `crates/benitoite/src/types/scope/text/tests.rs` | 既存の表に、`$HOME/a` を展開せず語として保つ行と、対象の `{secrets}` から一覧の要素を自動選択しない行を追加した |
| `crates/benitoite/src/vm/tests.rs` | 検証器を通ったプログラムでも、隠れた範囲表の番号の負数・表外・u32 の範囲外・種類違いを実行時に止める受理・拒否の表を追加した |
| `crates/benitoite/tests/scope_annotations.rs` | 実行時の PathBases・List[String] の値名を型・効果へ直接埋め込めない表を追加した。静的な root・secrets の記号の受理と対にした |

指定外の試験ファイルの変更は、依頼の「読者の追随の許可」に基づく。削除した試験、追加した ignore、拒否の行の削除はない。本番のコードの増減は0行であり、Rust の試験は161行追加・6行削除（差引155行）。削除した6行は、棚卸しの準備を共有するための移動と、件数だけの比較を集合の比較へ替えた部分である。

## 完了条件と表の照合

inventory.md は K01〜K14・B01〜B14・T01〜T06 の34行であり、各行に完全名がある。第2.3節の ID は本単位で T01〜T06 とした。denials.md は DET-R01〜R26 の26行と、DET-R20・DET-R08 に関係する TODO-341 の差の1行である。At の該当行には「Lean L1 の後の照合で見直す」と明記した。

R30 の外の未実装の CLI・警告には、存在しない完全名を付けていない。受け持つ R50・R60・R70・D10・V10 と、今ある近接の試験では閉じられない理由を記した。TODO-341 は「後の版（TODO-341）」の担当とし、近接の return 内の拒否試験と、Lean だけが受理する文の位置の直接射影を区別した。この差を将来も拒否する規則として固定する試験は足していない。

表に挙げた Rust の完全名は Cargo の一覧と照合した。これは試験の再実行の証拠とは区別する。既存の行の実行の証拠は、表から相対リンクした各単位の結果の最終の追記を読む。今回の6完全名の実行と lib 全件は下に別記する。

## 試験の行の一覧

### 組込みの棚卸しと型・行引数

`range_positioned_builtins_are_inventoried` の期待する集合は、次の14入口である。実物の標準ソースを読み、各入口の `builtin_signature_valid` と型検査が保存した範囲署名を照合する。順序の変更では落ちないが、同じ件数の別の入口への置き換えでは落ちる。

| 行 | 名前（登録表の名前） |
|---|---|
| B01 | `Benitoite.IO.File.readTextIn` |
| B02 | `Benitoite.IO.File.readBytesIn` |
| B03 | `Benitoite.IO.File.writeTextIn` |
| B04 | `Benitoite.IO.File.appendTextIn` |
| B05 | `Benitoite.IO.File.writeBytesIn` |
| B06 | `Benitoite.IO.File.appendBytesIn` |
| B07 | `Benitoite.Network.Http.sendIn` |
| B08 | `Scope.checkPathIn` |
| B09 | `Scope.pathInValue` |
| B10 | `Scope.widenPathIn` |
| B11 | `Http.checkRequestIn` |
| B12 | `Http.requestInValue` |
| B13 | `Http.widenRequestIn` |
| B14 | `Scope.checkPathInAt` |

既存の At の範囲位置と admission、および範囲位置を持たない `Scope.checkPath` の対照も維持した。`range_positioned_builtins_have_no_type_arguments` は同じ14入口について、標準宣言の `type_params` と `effect_params` がともに空であることを確認する。N-9 の前提を破る標準宣言の変更を検出する契約なので、独立した一覧の字面だけを確認する試験ではない。この二試験は Lean の判定を場合分けする表ではない。

### 隠れた範囲表の番号

`vm::tests::hidden_range_values_reject_invalid_table_indices` は、長さ1の範囲表、隠れた引数1個の `Scope.pathInValue`、手組みの PathIn を使う。手組みの保持値の所属を主張する試験ではない。全行でバイトコード検証を通し、Direct・Request の両方式で実行した。

| 行 | 値 | 期待 |
|---|---|---|
| valid index | Int(0) | 保持パス `/data/a` が結果に残る |
| negative index | Int(-1) | `Stop::Internal("range value index is out of bounds")` |
| past table end | Int(1) | 同上 |
| past u32 | Int(4294967296) | 同上 |
| wrong value kind | Unit | `Stop::Internal("range value is not an integer")` |

範囲の値の表と番号は Rust の内部の表現なので、この表は Lean の受理規則の表ではない。検証器が確かめる Hidden の位置と、VM が確かめる隠れた整数の値域を区別した（inventory T03・T06）。

### 実行時の値を範囲引数へ埋め込む形

`runtime_bases_and_secret_lists_are_not_scope_arguments` は、実際の公開の検査入口を使う。各行を PathIn の添字と File.Read の引数に置く計8行である。ソースのコメントは Lean の `RangeIx.fixed`・`RangeExpr.based`・`RangeExpr.secrets` を対応先とする。

| 引数 | PathIn の添字 | File.Read の引数 |
|---|---|---|
| 静的な `"{root}/data/**"` | 受理 | 受理 |
| 静的な `"{secrets}"` | 受理 | 受理 |
| 引数 `bases: Scope.PathBases` の値名 | E0201 | E0520 |
| 引数 `secrets: List[String]` の値名 | E0201 | E0520 |

型引数の小文字の値名は既存の `malformed_type_arguments_keep_the_original_syntax_diagnostic` の `List[string]` と同じ構文上の拒否であり、uses の引数は式として読んだ後の範囲引数の拒否である。前段の無関係な失敗で通らないよう、静的な記号の対照では同じ準備の構文と型検査が成功することも確認する。

### パターンと対象の解析

既存の受理・拒否の行は残した。追加は、パターンの `$HOME/a` が `Based(Root, Exact(["$HOME", "a"]))` となる1行と、対象の `{secrets}` が `RelativePath(["{secrets}"])` となる1行である。それぞれ同じ表に既存の拒否の行がある。Lean の `parsePathPatternText`・`parseBasedRest`、`parseTargetInput`・`PathWordWF` をソースの各行に記した。

完全名の実行に含まれた全入力の一覧を次に示す。綴りは Rust の文字列リテラルの表記であり、`\0` は NUL、`\\` は逆斜線1個を表す。既存の期待する値は [R30.02 の表](../r30.02/results.md)とソースの独立した要素列の期待を維持した。

`pattern_text_follows_lean_parse_path_pattern_text` の38行: `"{work}/out/**"`、`"./data/a"`、`"data/**"`、`"."`、`"{cwd}/data/**"`、`"~/notes"`、`"{secrets}"`、`"/data/**"`、`"{root}"`、`"{cwd}"`、`"{home}/notes"`、`"{tmp}/cache"`、`"~"`、`"./**"`、`"資料/a"`、`"$HOME/a"`、`"~user/x"`、`"{root}/"`、`"a/../b"`、`"{base}/a"`、`".."`、`"a/./b"`、`"a//b"`、`"a/"`、`""`、`"./"`、`"~/"`、`"{work}//out"`、`"{root}data"`、`"a/**/b"`、`"a/*"`、`"~user"`、`"{name}"`、`"{name}/a"`、`"a/\0b"`、`"a\\b"`、`"**.EXAMPLE.com"`、`"bad..pattern"`。

`target_text_follows_lean_parse_target_input` の40行: `"/"`、`"."`、`"~"`、`"./a"`、`"~/a"`、`"a/b"`、`"/a/b"`、`"a/*"`、`"{name}/a"`、`"{secrets}"`、`"資料/a"`、`"~user/a"`、`"a/../b"`、`"a//b"`、`"a/"`、`"a/./b"`、`""`、`"./"`、`"~/"`、`"//"`、`"a/\0b"`、`"a\\b"`、`"EXAMPLE.com"`、`"example.com."`、`"https://example.com/"`、`"HTTP://EXAMPLE.com:/a%20b?x#y"`、`"https://example.com:65535"`、`"https://127.0.0.1/"`、`"http://[0:0:0:0:0:0:0:1]:0/"`、`"ftp://example.com/"`、`"https://example.com/資料"`、`"https://example.com/%xy"`、`"https://user@example.com/"`、`"https://example.com./"`、`"http://127.1/"`、`"https://example.com:65536/"`、`"https://example.com:+1/"`、`"https://example.com:80:90/"`、`"https://[::1]]/"`、`"https://[::ffff:127.0.0.1]/"`。

## test-audit の作成時の関門

以下の問いは `.claude/skills/test-audit/SKILL.md` の文のままである。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   組込みの二試験は、認定された14入口の標準宣言と範囲署名の接続、および N-9 の型・行引数0の前提を守る。解析の二行は環境変数の非展開と、secrets の単一対象の非選択を守る。型・効果の表は、実行時の値から静的な範囲を作れない契約を守る。VM の表は、検証器を通過した後にも隠れた整数の値域・種類を検査し、処理系の不具合として止める契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   14件を保って入口を取り違える、範囲位置を持つ標準宣言に型・行パラメータを足して N-9 の前提を崩す、環境変数を展開する、secrets の先頭を対象に選ぶ、値名を型や効果の引数に受ける、隠れた番号を検査せず範囲表に使う・Top で代用する変更で失敗する。今回は不具合修正の試験ではなく、棚卸しの契約に不足していた観測を足したものである。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の棚卸し試験は件数だけで、同数の入れ替えや型・行引数の増加を検出しなかったため、同じ境界を強めて準備を共有した。解析の既存の表には未知の起点の拒否はあったが、`$HOME` の語の保持と対象の secrets の非選択が無かったため、二行だけ足した。既存の不正範囲引数の表は文字列の定数名を扱うが、PathBases と秘密一覧の値を型・効果の両方へ置く対照を持たない。既存の検証器の試験は Hidden の位置・個数を扱い、実行時の整数の値域・種類を見ない。この危険だけを VM の実入口へ追加した。同じ契約の試験を別々の層へ重ねて追加していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の型検査の入口、実物の標準宣言、公開の解析の入口、既存のバイトコード組立器・検証器・VM・ヒープを使った。本番の公開の範囲・署名・フラグ・注入のための引数を変更していない。

新規の深い入れ子・長いリストはない。全ての追加・変更した試験は単独実行で10秒以内であり、長い試験へ分ける必要はない。gc-stress で大きさを下げる入力もない。既存の試験の削除候補の探索と本番コードの簡素化は、この単位の範囲に含めていない。

## 途中の失敗と修正

- VM の新規試験の最初のビルドは、手組みの `ConstDesc::Ctor.args` に `ConstDesc` を渡し、必要な `ConstIdx` と違ったため E0308 で失敗した。既存の組立器の `loadk` と Con 命令で保持値を作る形に直した。本番のコードと期待は変えていない。
- 型・効果の表の最初の準備は単独の `die` を式に書いたため E0201 で失敗した。既存の文法に従う Unit の本体へ直し、Scope の import を明示した。次の試行では、型引数の小文字の値名に効果引数と同じ E0520 を仮定していた誤りが分かった。既存の構文診断の試験 `List[string]` と parser の型引数の分岐を確認し、型の構文 E0201 と uses の契約 E0520 を分けた。拒否を受理に変えたり、診断を無視したりしていない。
- 表の静的な照合で、実通信の `send_in_uses_retained_endpoint` と、保持値の Lazy・Reference・ハンドラの試験のターゲットの取り違えを見つけ、現在のソースと Cargo の一覧で訂正した。
- 整形は `cargo fmt --all` で行い、下記の最終の `--check` で確認した。一コマンド20分の上限を設けて実行した。

## 計画からのずれと申し送り

- 二つの指定試験に加え、信頼境界 T06 と DET-R14 の独立した試験を1件ずつ、DET-R06・R10 の既存の解析表に1行ずつ足した。いずれも依頼の「読者の追随の許可」の範囲であり、本番のコード、Lean、受理の規則、固定署名は変更していない。
- detail.md 第2.3節の検証器の説明は、隠れた位置の検証と、実行時の範囲表を引く整数の検証を分けて読まなければならない。inventory T03・T06 では現行の `verify_tables` と `resolve_call_ranges` の責任を分け、新しい VM の試験で後者も観測した。検証器が対象の所属や任意の整数の値域を保証するとはしていない。
- At の該当行は全て Lean L1 の後の照合で見直す。現在の処理系が受ける形とその試験を記録したものであり、P1 の既知の差の解消・受け入れは取りまとめが照合する。home 未束縛も現在の Lean の模型の保証外として記した。
- TODO-341 の差は後の版へ残した。R30 の外の CLI・警告の制限を閉じる試験は、R50・R60・R70・D10・V10 の各入口を実装する段で確定する。全26番号の行を保ち、試験が無い理由を各行に記した。
- `scripts/check.sh --level work`、sandbox 外の HTTP の再実行、R10b の sweep の final、独立レビュー、段の受け入れは本担当では未実施であり、取りまとめの担当である。

## 実行したコマンドと出力

以下は `<repo>` で `rtk proxy` を付けて実行し、生の出力から件数と結果の行を写した。各コマンドには20分の上限を設けた。Cargo の最終の順序は build、clippy、fmt の検査、追加・変更した4完全名、lib 全件、指定された2完全名である。

### build: 済み

```sh
cargo build -p benitoite --all-targets
```

終了0、外側8.94秒。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.86s
```

### clippy: 済み

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

終了0、外側6.96秒。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.82s
```

### fmt: 済み

```sh
cargo fmt --all -- --check
```

終了0、外側3.65秒。

出力なし、整形差分なし。

### vm-index: 済み

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_range_values_reject_invalid_table_indices
```

終了0、外側0.21秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s
test vm::tests::hidden_range_values_reject_invalid_table_indices ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2108 filtered out; finished in 0.01s
```

### runtime-scopes: 済み

```sh
cargo test -p benitoite --test scope_annotations -- --exact runtime_bases_and_secret_lists_are_not_scope_arguments
```

終了0、外側0.78秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test runtime_bases_and_secret_lists_are_not_scope_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.67s
```

### pattern-text: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text
```

終了0、外側0.15秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2108 filtered out; finished in 0.00s
```

### target-text: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::text::tests::target_text_follows_lean_parse_target_input
```

終了0、外側0.14秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test types::scope::text::tests::target_text_follows_lean_parse_target_input ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2108 filtered out; finished in 0.00s
```

### lib: sandbox の既知の失敗

```sh
cargo test -p benitoite --lib
```

終了101、外側103.72秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
running 2109 tests
test result: FAILED. 2070 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 103.56s
```

失敗の完全名は次の6件だけである。除外せずに全件を実行した。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

先頭4件は次の誤り、残り2件はその次の誤りである。いずれもソケット操作を断る sandbox の既知の失敗であり、成功として数えていない。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

### inventory: 済み

```sh
cargo test -p benitoite --lib -- --exact builtins::table::tests::range_positioned_builtins_are_inventoried
```

終了0、外側0.31秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test builtins::table::tests::range_positioned_builtins_are_inventoried ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2108 filtered out; finished in 0.16s
```

### no-type-arguments: 済み

```sh
cargo test -p benitoite --lib -- --exact builtins::table::tests::range_positioned_builtins_have_no_type_arguments
```

終了0、外側0.26秒。

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test builtins::table::tests::range_positioned_builtins_have_no_type_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2108 filtered out; finished in 0.16s
```


## 表の静的な確認

次の入力を `<repo>` で実行した。Cargo の一覧の取得だけを行い、試験を再実行しない。Python の assert が一つでも失敗すれば非0で止まる。

```python
from pathlib import Path
import re, subprocess
p=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.28')
inv=(p/'inventory.md').read_text()
den=(p/'denials.md').read_text()
for prefix,count in [('K',14),('B',14),('T',6)]:
 rows=re.findall(r'^\| '+prefix+r'(\d{2}) \| (.+)$', inv, re.M)
 assert [int(n) for n,_ in rows]==list(range(1,count+1))
 assert all(re.search(r'`(?:lib|\w+): [\w:]+`', row) for _,row in rows)
 print(f'{prefix}: {len(rows)} rows; every row has a full test name')
rows=re.findall(r'^\| DET-R(\d{2}) \| (.+)$',den,re.M)
assert [int(n) for n,_ in rows]==list(range(1,27))
assert all(re.search(r'`(?:lib|\w+): [\w:]+`',row) or ('未実装（完全名なし）' in row and re.search(r'R[567]0', row)) for _,row in rows)
print('DET-R: 26 rows; every row has a full test name or explicit future owner and reason')
targets = ['lib', 'scoped_calls', 'runtime_builtins', 'vm_handlers', 'declarations',
           'l32_http_client', 'refinement_domains', 'scope_annotations', 'vm_lazy',
           'vm_reference_cells']
listed = {}
for target in targets:
    selection = ['--lib'] if target == 'lib' else ['--test', target]
    run = subprocess.run(['cargo', 'test', '-p', 'benitoite', *selection, '--', '--list'],
                         capture_output=True, text=True, check=True)
    listed[target] = set(re.findall(r'^([\w:]+): test$', run.stdout, re.M))
refs=set(re.findall(r'`(lib|scoped_calls|runtime_builtins|vm_handlers|declarations|l32_http_client|refinement_domains|scope_annotations|vm_lazy|vm_reference_cells): ([\w:]+)`',inv+'\n'+den))
refs={(t,n) for t,n in refs if n != '完全名'}
missing=sorted((t,n) for t,n in refs if n not in listed.get(t,set()))
assert not missing, missing
print(f'Rust full names: {len(refs)} target/name pairs; all present in cargo --list')
for f in [p/'inventory.md',p/'denials.md']:
 for link in re.findall(r'\]\(([^)]+)\)',f.read_text()):
  assert (f.parent/link.split('#')[0]).exists(), (f.name,link)
 assert '/Users/' not in f.read_text() and 'work/' not in f.read_text() and 'reference/' not in f.read_text()
 print(f'{f.name}: relative link files exist; no local absolute paths or temporary source references')
```

終了0。出力は次のとおりであった。

```text
K: 14 rows; every row has a full test name
B: 14 rows; every row has a full test name
T: 6 rows; every row has a full test name
DET-R: 26 rows; every row has a full test name or explicit future owner and reason
Rust full names: 76 target/name pairs; all present in cargo --list
inventory.md: relative link files exist; no local absolute paths or temporary source references
denials.md: relative link files exist; no local absolute paths or temporary source references
```

## 共通の指示9の grep と差分の確認

```sh
git diff 851987f535b13d3fedcdf04869684193b5ff4489 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

終了0、13行。全て `src/vm/tests.rs` の試験専用モジュール内である。試験のモジュールの外の該当行は0、数値の `as` の追加も0である。

```text
+        let main = b.proto("main", 0, 16).unwrap();
+        let path = b.ctor("Scope.PathIn", "internal", tags::RECORD, 1).unwrap();
+        b.loadk(main, 3, ConstDesc::Str("/data/a".into())).unwrap();
+            .unwrap()
+            .op(Opcode::Con, 0, u16::try_from(path.0).unwrap(), 3);
+        b.loadk(main, 1, index).unwrap();
+            .unwrap();
+        let reference = &mut b.program.builtins[usize::try_from(builtin.0).unwrap()];
+            PathPattern::parse("/data/**").unwrap(),
+            .unwrap()
+            .op(Opcode::Prim, 2, u16::try_from(builtin.0).unwrap(), 0);
+        let program = b.finish(main).unwrap();
+        crate::bytecode::verify::verify(&program).unwrap();
```

`git diff --check` は終了0、出力なし。新規の文書3ファイルの末尾空白・最終改行と Markdown の表の列数も別に確認した。本番のファイルの試験モジュールの外に変更がないことを差分で確認した。

## 取りまとめの確かめと work

取りまとめ（Claude）が表を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base bba54f2af2cc2ed846d8a9c999e12425218c5b2a`（自動の選択。この版の先頭は群 D の締めのコミット `bbbbd9e1f` を含む）、外側 291 秒、終了 1。失敗は `cli_process::check_report_write_failures_exit_once_without_stderr_fallback` の一件で、閉じたパイプへの報告の書き込みが終了 0 になった。この単位はこの試験と報告の経路に触れていない。同じ別機で同じ版の単独の実行を三回行い、三回とも成功したので、並列の試験の間の不安定さとみて docs/todo の TODO-342 に登録した。ほかの選択した検査は全て成功した。
