# RV-R50.20b-expect の報告（起草した期待の承認のための確認）

## 対象と方法

作業木は `<repo>`（ブランチ `m014/r50-f-int`）である。依頼の HEAD は `6b7562d38` だが、確認の途中で HEAD は `ec0329e02`（J50-16 の承認の記録）へ進んだ。両者の差は改造の `README.md` の 1 行だけで、本確認が読んだ入力（`formal_plan.py`、固定データ、manifest、golden、カタログ）は同一である。作業木のファイルは変えず、git の書き込み、`cargo`・`lake`・`lean`・`scripts/check*.sh` の実行もしていない。

`python3 -B` で `formal_plan._draft_surface_expectations()` をプロセス内で呼び、書き出しと同じ直列化で起草案を再現した。結果は 384,425 バイト、SHA-256 `7249c825974c6515335bb1ae02e53c12ae415cd1ac51c2874ef9f92cc793aff9` で、results.md の記録と一致した。起草案の写しは一時の置き場に置き、確認後に消した。作業木に `__pycache__` は生じていない（`git status` は空）。

入力の SHA-256 は次のとおりである。

| 入力 | SHA-256 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange-manifest.json` | `1d0f991ba31228fb577a66b6bc9792139d6a244c73ca9f8811d3e414833fc211` |
| `crates/benitoite/tests/desugar_export/routing-manifest.json` | `8c764bec482b95d400ee558a159e3e0122e0ee1a8c2b8957ff50a6ccd9043af6` |
| `scripts/check/fixtures/formal-fragment-rejections.json` | `6890e0a6f76702adf476849a047a2c45c237569ae759f596f064e503d6438360` |
| `formal/Benitoite/Exchange/standard/catalog.json` | `00f1237e2f4927516f9051a7ef0fad2b6ab3349873d91133eed02a04440b051e` |
| `scripts/check/formal_plan.py` | `997c60c2808fde02d945195581636165966d20bd569a7000d03cb110fccce337` |
| `formal/tests/p1_scope.py` | `988cb0e1ac2b2e161523de4948b8fed4b528372e6e4274a298cb91e01f5c7be0` |

## 1. 起草の入力（出力から期待を作っていないか）

満たす。`_draft_surface_expectations`（`formal_plan.py` 1856–1929 行）が読むのは、`exchange-manifest.json`（`programs` と `p1OutsideByGroup`）、`routing-manifest.json`、カタログ（`outside_names` だけ）、`formal-fragment-rejections.json`、golden の `.diag.json` と `.mode`、ソースの存在と大きさだけである。書き出しの出力、Lean の報告、処理系の実行は使わない。`p1_scope.py` は `runpy` で読むが、使うのは `expected_inputs`・`outside_names`・`CATALOG` という純粋な読み取りの関数である。

注意点が一つある。`routing-manifest.json` の `excluded` の列は、過去の書き出しの出力から作り、manifest のレビューで承認してきた固定の在庫である（`docs/archive/` の `prepare_exchange.py` 群）。起草はこの列を「どの入力が拒否されるか」の在庫と符号の列の照合にだけ使い、一次位置は使わない。位置の出どころは golden の `.diag.json`（golden の試験で固定した記録）と断片の固定データである。この使い方は checks.md「独立した期待の準備」の「Rust の拒否 418 件の在庫は `routing-manifest.json` で固定する」と一致する。

## 2. 断片の 26 件の符号と一次位置

満たす。26 件すべてについて、ソースのバイト列を固定した範囲で切り出し、指す文字列を確かめた。符号ごとの件数は E0321 8、E0332 4、E0414 9、E0908 1、E0301 1、E0401 1、E0469 2 で、results.md の表と一致する。各行の先頭の符号は routing の `excluded` の先頭と一致する。

位置の規則は、処理系の診断の関数と、同じ符号の既存の golden の両方で確かめた。

| 符号 | 処理系の根拠 | 既存の golden での同じ規則 |
|---|---|---|
| E0321 | `modules/find.rs` 368–386 行の `stdlib` は `import_span` の全名を一次位置にする。`prelude/mod.rs` で `IO.Console` は `unofficial: true` | `stdlib/l40-import-json` は `Benitoite.Json` 全体、`modules/f20-standard-import` は `Benitoite.Unofficial.Map` 全体を指す |
| E0332 | `resolve/lookup.rs` 1395–1398 行は `name.span`（先頭名）を一次位置にする | `names/c11-missing-import` は `Console` を指す |
| E0414 | `typeck/decls.rs` 3942–3944 行は `primary` を付けない | `types/missing_main` は `primary: null` |
| E0908 | `modules/package.rs` 334–337 行は `decl.version.span`（引用符を含む文字列リテラル）を指す | `packages/older-language` は `"0.0.4"`（7 バイト）を指す |
| E0401 | `typeck/generate.rs` 2640 行以降の `list` は、要素ごとに要素型への流れを作り、食い違った要素の式を理由の位置にする | `types/no_cascade` の `[1, "wrong"]` は `"wrong"`、`patterns/match_on_error_type` も同様 |
| E0469 | `typeck/refine_lower.rs` 362 行は `IntDiv` に `binary.span` を使う | `types/refinement-div-product-rejected` は `v div 2`、`types/refinement-unknown-function-rejected` は呼出し全体を指す |

同じ段の診断は `pipeline.rs` 428–436 行の `append_stage` が（ファイル、開始位置）で並べ、位置のない診断を最後に置く。このため先頭のエラーは、最初に誤りを出した段のうち最も前の位置の診断であり、E0469 と E0414 が並ぶ s3・s4 で E0469 が先になることとも合う。ソースの位置は BOM を含む元のバイトで数える。`base/source.rs` の試験（BOM の直後が `BytePos(3)`）と、golden の `lexical/bom_at_start`（offset 54 が CR を指す）で確かめた。

バイト位置を行の長さから数え直した例を示す（行の長さは改行を含む）。

| 入力 | 数え方 | 結果 |
|---|---|---|
| `fmt/line_ends.bnt`（E0321、BOM と CRLF あり） | 1 行目 31（BOM 3 を含む）＋2 行目 31＝62、`import ` の 7 で 69、全名 20 バイトで 89 | 固定値 69–89 と一致 |
| `fmt/check_canonical.bnt`（E0321） | `import ` の 7 で 7、全名 20 で 27 | 7–27 と一致 |
| `fmt/blank_lines_comments.bnt`（E0332） | 18 行の計 214＋`  with r = ` の 11＝225、`File` の 4 で 229 | 225–229 と一致 |
| `fmt/directory/main.bnt`（E0332） | `import Util\n` の 12＋`function main() -> Unit uses ` の 29＝41、`Console` で 48 | 41–48 と一致 |
| `fmt/header.bnt`（E0908） | 1 行目 46＋`language    ` の 12＝58、`"0.0.6"` の 7 で 65 | 58–65 と一致 |
| `fmt/try-actions.bnt`（E0301） | 3 行の計 161＋` bind bare<-try ` の 16＝177、`r` で 178 | 177–178 と一致 |
| `fmt/width-literals.bnt`（E0401） | 1 行目 23＋`bind signed <- [` の 16＋`42s8,` の 5＝44、`0o177s16` の 8 で 52 | 44–52 と一致 |
| `syntax/…-s3-predicate`（E0469） | 22＋46＋1＝69、`type Even = Integer{n \| 2 * (` の 29 で 98、`n div 2` で 105 | 98–105 と一致 |
| `syntax/…-s8-range-parameter`（E0332） | 22＋`function readInput[range R: path](path: ` の 40＝62、`Scope` で 67 | 62–67 と一致 |

E0414 の 9 件はいずれもソースに `main` の文字列がない。固定データの各行の `reason` の文も、指す箇所と合っている。

## 3. golden 389 件・`NoMainFile` 3 件・対象外 24 件の規則と件数

満たす。独立に数え直した結果は次のとおりである。

- 両 manifest の 1,832 鍵は同じ順で一致し、`programs` の `excluded` と routing の `excluded` の差は 0 件である。
- routing の非空の `excluded` は 418 件（すべて golden）で、内訳は `NoMainFile` 3、`.diag.json` あり 389、断片 26、その他 0 である。断片の固定データの 26 入力はすべて使われ、`.diag.json` を持つ入力とは重ならない。
- `p1Outside` を持つ入力は 24 件（すべて golden）で、`excluded` とは重ならない。名前はすべてカタログの対象外の集合に含まれる（`TaskGroup.open` 16、`TaskGroup.spawn` 16、`Task.await` 13 など）。`p1OutsideByGroup` は空である。
- 起草案の 442 行は鍵の重複がなく、`excluded/rustDiagnostic` 415、`excluded/noMainFile` 3、`notComparable/outOfScope` 24 である。golden の 832 から 442 を除く 390 が比較対象で、results.md の内訳と一致する。
- golden の 389 行は、`.diag.json` の先頭のエラーから独立に作った `{status, code, location}` と全件一致した。一次位置のファイルはすべてその入力自身（ディレクトリの入力ではその下）で、範囲はファイルの大きさに収まる。位置が null なのは `types/missing_main`（E0414）の 1 件である。
- `NoMainFile` の 3 件（`modules/c11-no-main`、`test/check_error`、`test/directory`）は `code=null`・`location=null`・`reason=noMainFile` である。`test/check_error` は `.diag.json` を持つが、起草は `NoMainFile` の判定を先に行うので、golden の診断には落ちない。
- `.mode` が `check` でない golden は `acceptance/type_error_run`（run）と `fmt/syntax_error`（fmt）の 2 件である。符号の列は routing と一致し、位置は書き出し後の照合（下の 4.）で確かめられる。

## 4. `prepare` の照合

書き出しを伴う `prepare`（`_generate_bundle`、2860 行以降）は、書き出しの前に `_preparation_diff`（期待の差分の形・ハッシュ・`unexplained` が空であること・各承認）、`_plan`（各期待の証拠と承認記録が在庫にあること）、`_require_independent_surface_expectations`（起草をその場で作り直し、承認済みの行と比べる）を順に行う。書き出しの後は `_prepared_surface_keys`（2747 行以降）が、拒否の入力ごとに書き出しの `rustDiagnostic` の符号・一次位置と `NoMainFile` の理由を承認済みの期待と比べる。`merge`・`verify` の `_rows`（588 行以降）は、一致以外の行の集合と `expected` の鍵の集合の完全一致を要求する。このため承認のない差、現れない期待、期待のない差は終了 1 になる。依頼の要求は大筋で満たすが、次の二点に穴がある（所見 M1・L1）。

## 所見

### M1（中）書き出しを伴わない `prepare` は独立の照合を通らない

- 箇所: `scripts/check/formal_plan.py` 2588–2590 行（`_bundle_source`）、2972–2973 行（`_prepare_cli`）、2874 行（唯一の呼出し）、3137–3157 行（`_verify_cli`）。
- 問題: `_require_independent_surface_expectations` を呼ぶのは `_generate_bundle` だけである。計画の `artifacts` が空でない場合と、計画の隣に `bundle/` がある場合は書き出しを行わず、独立の照合も行わない。この経路の残る照合は、承認済みの期待と既存の書き出しの出力を比べる `_prepared_surface_keys` だけである。期待を出力から作った場合でも、この照合は必ず通る。`verify` も独立の照合をやり直さない。
- 根拠: C14「入力カタログと期待の固定値は書き出しと独立に用意する」、checks.md「独立した期待の準備」。
- 修正案: `profile=full` かつ `surface-all` の部分を持つ計画では、`_prepare_cli` と `_verify_cli` の両方で、生成の有無によらず `_require_independent_surface_expectations` を呼ぶ。コードを直さない場合は、F-CONN の `prepare` を書き出しを伴う経路（`artifacts` が空で、計画の隣に `bundle/` がない）で一度だけ行い、そのことを results.md に記録することを受け入れの条件にする。

### L1（軽）期待の余りを `prepare` で拒否しない

- 箇所: `formal_plan.py` 2841–2858 行、2758–2775 行。
- 問題: 独立の照合は「起草の鍵 ⊆ 承認済みの鍵」だけを確かめる。起草にない `program` 行の `excluded`、または `reason=outOfScope` の `notComparable` が承認済みの期待に混じっても、`prepare` は通る。書き出しが受理した入力に余分な `excluded` があっても、`_prepared_surface_keys` は確かめない。余りは `merge` の「approved difference not observed」で拒否されるが、それが分かるのは全件の比較の後である。
- 修正案: 独立の照合で、承認済みの `surface-all` の期待のうち `kind=program` かつ（`comparison=excluded`、または `comparison=notComparable` かつ `reason=outOfScope`）の鍵の集合が、起草の 442 鍵と等しいことを要求する。J50-10 の打切りや定義単位の `notComparable` はこの条件に当たらないので、引き続き使える。

### L2（軽）群 E の承認に従う 4 行の証拠に群 E の承認がない

- 箇所: `scripts/check/fixtures/formal-fragment-rejections.json` の s3・s4・s8・s9 の行（195 行付近ほか）、`formal_plan.py` 1918 行。
- 問題: 理由の文は「群 E の承認済みのとおり」と書くが、起草の証拠は固定データ・routing・モード・ソースだけである。診断の順の根拠（`r50/r50.18a/expected-diff.md#c14-の承認`）は証拠に入っていない。
- 修正案: 承認済みの行の `evidence` に `r50/r50.18a/expected-diff.md` を加える。独立の照合は「起草の証拠 ⊆ 承認済みの証拠」なので、加えても通る。

### I1（情報）対象外の名前の一致は別の段が受け持つ

`surface-all` の行の照合（`_rows`）は対象外の行の `status/code/location` だけを比べ、対象外の名前の列は比べない。名前の固定値との全件照合は `p1-scope` の段（`formal_plan.py` 106 行、固定の段の一覧に含まれる）が行う。F-CONN の計画から `p1-scope` を外さないこと。

### I2（情報）`expected-diff.json` の `draft` は承認後の行と等しくなる

`_preparation_diff` は、訂正がなければ `draft == after` を要求する（2653・2672 行）。このため `draft` に承認前の起草（`approval=null`）は置けず、実測前に固定した承認済みの行を置く。承認前の起草案そのものは、承認記録に SHA-256 を書けば足りる。`prepare` が同じ入力から起草を作り直して照合するので、起草案のファイルを証拠として束に入れる必要はない。

## 5. 承認の記録に書くこと

承認記録（例: `r50/r50.20b/approval.md`。`prepare` の前にコミットする）には次を書けば足りる。

1. 判断者と日付: C14 に従い意味を表す名前（例: 「取りまとめ」）と ISO の日付を書く。独立確認の記録（本報告）は承認記録の本文から参照する。s3・s4・s8・s9 の診断の順は群 E の承認（RV-R50.E と取りまとめ）に依ることも書く。
2. 対象: 442 行の内訳（`rustDiagnostic` 415、`noMainFile` 3、`outOfScope` 24）と、起草案の再現の手順（基準のコミット、`formal_plan.py draft-surface-expectations`）、起草案の大きさ 384,425 バイトと SHA-256 `7249c825…793aff9`、上表の入力の SHA-256。
3. 根拠の形: 区分ごとの規則として、golden は `.diag.json` の先頭のエラー、断片は固定データと results.md の根拠の表と本報告の 2.、`NoMainFile` は `main.bnt` のないディレクトリの入口、対象外は `p1Outside` とカタログを書く。符号の列は routing と照合済み、位置は書き出し後に `prepare` が照合することも書く。
4. 判断: 承認する（条件付きなら条件）。

`expected-diff.json` の各 `changes` の行は、`before=null`、`draft=after`（承認済みの行）、`reason`（例: F-CONN の Rust 拒否・対象外の独立期待の新設）、`evidence`（起草の証拠に L2 の追加を足したもの）、`approval={date, reviewer, decision: "<承認記録の相対パス>"}`、`corrections=[]` とする。442 行をすべて新設とし、ほかに旧期待がなければ、`baseSha256` は `_canonical([])` の SHA-256 `4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945` になる。`unexplained` は空とする。承認記録は `_generation_evidence` が作業木から読むので、追跡するファイルにしておく。

## 判定

条件付きで承認してよい。起草の 442 行は、独立の資料だけから作られている。断片 26 件の符号と一次位置は処理系の規則と一致し、件数に欠けも重なりもない。条件は次の二つである。

1. M1: F-CONN の `prepare` を書き出しを伴う経路で行い、記録する。または、独立の照合を `prepare` のすべての full の経路と `verify` に加える。
2. L1: 承認済みの期待へ反映するときに、`excluded` と `outOfScope` の `program` 行の鍵の集合が起草の 442 鍵と等しいことを一度照合し、記録する（コードを直す場合はそれで代える）。

L2 は承認の際に直すことを勧めるが、条件にはしない。
