# R60.10 の結果

基準 B_WORK は `e73bf34d05060dc8e42308af118ecc1945db3006`（R60 の統合の枝 `m014/r60-int` の先頭。群 A を全て取り込み済み）、作業ブランチは `m014/r60.10` である。単位の定義は [units.md](../units.md) の R60.10 の行、文と注記は [signatures.md](../signatures.md) 第1.3節、符号は [detail.md](../detail.md) の J-R60-7（W0406）、判定は D62 と `formal/Benitoite/Release/Refinement/PathBaseDifference.lean` の `PathBasesDiffer`・`OutsideAllEnvs` に従った。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r610` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

受理と拒否は変えていない。既存の診断の件数・位置・文言も変えていない（既存の golden の差分は 0 件。第4節）。

### 1.1 判定と出す位置

- `typeck/scope/warnings.rs`（追加）の W0406 の塊が、判定と診断の組み立てを持つ。ファイルの先頭の `//!` と警告ごとの塊の見出し（`// ---- W0406: ... ----`）を置き、R60.09 の W0405 が別の塊として並べられる形にした。
- 出す位置は、本体の後の検査（`typeck/checked_args.rs` の `check_scope`）の `Scope.checkPathInAt` の直接の呼び出しである。既存の `check_at_path`（形式不良の E0459・E0460、絶対形どうしの不所属の E0462）が `Ok` を返した呼び出しにだけ、`path_base_warning` が判定する。したがって形式不良と E0462 には W0406 を重ねない。
- 判定（`path_base_difference`）は、pattern と対象がともに既知の単一の文字列（リテラルか定数）で、両方が `parse_pattern_text`・`parse_target_text` で読め、Lean の `PathBasesDiffer`（両方の起点が確定して違う）が成り立つとき、起点の組と、Lean の `OutsideAllEnvs`（全ての有効な σ で不所属）が成り立つかを返す。注記は、成り立たなければ `bases`（所属が起点の指す場所に依る）、成り立てば `outside`（どこを指しても対象は外にあり、At は必ず失敗する）とする（第8節の設計者の答え。初版は `OutsideAllEnvs` の組に出さなかった）。`OutsideAllEnvs` は、起点からの組について `outsideAllEnvs_based_iff` の特徴付け（同じ起点なら一致しないこと、違う起点なら完全一致の pattern で、要素の列と幹のどちらも他方の接尾辞でないこと）で計算する（`based_outside_all_envs`）。
- 主位置は対象の引数、補助の位置は pattern の引数（ラベル `pattern given here`）。定数から来た値には、E0459〜E0462 と同じ `origin_labels` で `constant declared here`（8 個を超えた分は `origins_omitted` の注記）を足す。自動の修正は付けない。
- 標準ライブラリと依存のモジュールの警告は、パイプラインの既存の除外（`pipeline::append_stage`）がまとめて除く。`--deny-warnings` の昇格も既存の `Diagnostic::deny_warning` のままである。

### 1.2 確定した英語の文（`diag/codes.rs` の W0406 の行）

| 欄 | 文 |
|---|---|
| 主文 | `this path pattern and target use different path bases` |
| 主ラベル | `different path base` |
| `pattern`（補助のラベル） | `pattern given here` |
| `constant`・`origins_omitted` | `constant declared here`・`{omitted} other constant declarations omitted`（E0459〜E0462 と同じ） |
| note `bases` | ``the pattern is resolved from `{pattern_base}` and the target from `{target_base}`; whether the target is inside the pattern depends on where these bases point when the program runs`` |
| note `outside`（全ての有効な σ で不所属の組） | ``the pattern is resolved from `{pattern_base}` and the target from `{target_base}`; wherever these bases point, the target is outside the pattern, so this call always fails when the program runs`` |
| help `explicit` | ``write the intended base explicitly, such as `{root}/data/a` or `{cwd}/data/a` `` |
| 説明（`explain` と生成 Skill） | ``In a direct `Scope.checkPathInAt` call with a known pattern and target, a bare relative pattern is resolved from `{root}`, while a bare relative target is resolved from `{cwd}` and a target starting with `~/` from `{home}`. When the two bases differ, the result usually depends on where the bases point at run time, so a result observed in one environment does not hold in another; when the target is outside the pattern wherever the bases point, the note says that the call always fails. The warning is not shown when the pattern is absolute or `{secrets}`, when the target is absolute, when the two bases are the same, or when either value is not known.`` |

`{pattern_base}`・`{target_base}` には pattern の書き方と同じ綴りの `{root}`・`{cwd}`・`{home}`・`{work}`・`{tmp}` を埋める（`warnings.rs` の `path_base_text`）。help の `{root}`・`{cwd}` は引数に無い名前なので、型板の置き換え（`fill_template`）はそのまま残す。補助のラベルの文は signatures.md に無かったので、既存の警告（W0301 の `declared deprecated here`、W0403 の `first given here`）に揃えて決めた。

出力の例（golden `warnings/w0406-path-bases` の一件目）:

```text
warning[W0406]: this path pattern and target use different path bases
  --> testdata/warnings/w0406-path-bases.bnt:7:79
   |
 7 |   bind literal <- Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "data/in.txt")
   |                                                                               ^^^^^^^^^^^^^ different path base
   |                                                              --------- pattern given here
   |
   = note: the pattern is resolved from `{root}` and the target from `{cwd}`; whether the target is inside the pattern depends on where these bases point when the program runs
   = help: write the intended base explicitly, such as `{root}/data/a` or `{cwd}/data/a`
```

### 1.3 変えた関数と行数（`git diff --numstat e73bf34d0`）

| ファイル | 追加 | 削除 | 関数・項目 |
|---|---:|---:|---|
| `src/typeck/scope/warnings.rs`（追加） | 179 | 0 | `PathBaseDifference`・`path_base_difference`・`path_bases_differ`・`based_outside_all_envs`・`based_matches`・`path_base_name`・`path_base_warning`、試験の `path_base_tests`（2 件） |
| `src/typeck/checked_args.rs` | 40 | 2 | `check_scope`（結果の振り分け）、`path_base_warning`（追加。既知の値の取り出しと定数の出どころ） |
| `src/typeck/scope/mod.rs` | 2 | 0 | `mod warnings;` と `path_base_difference`・`path_base_warning` の再公開 |
| `src/diag/codes.rs` | 7 | 0 | W0406 の行だけ |
| `tests/cli_process/scoped_diagnostics.rs` | 40 | 0 | `path_base_warning_remains_when_run_observes_the_same_base`（追加） |
| `skill/references/diagnostics.md`（生成） | 13 | 0 | `cargo run -p benitoite --example gen_skill` で作り直した W0406 の節 |
| `testdata/warnings/w0406-*`（追加） | 第4節 | | golden 6 件 |

## 2. Lean の三例と lib の試験の対応

lib の試験は `typeck::scope::warnings::path_base_tests` の 2 件である（`cargo test -p benitoite --lib typeck::scope::warnings`、2 passed）。

| Lean の例（`PathBaseDifference.lean`） | `PathBasesDiffer` | `OutsideAllEnvs` | W0406 | 試験 |
|---|---|---|---|---|
| `data/**` と `data/in.txt` | 成り立つ（root と cwd） | 成り立たない（`tree_not_outside`） | 出す | `lean_examples_separate_base_difference_from_outside_all_envs` の 1 行目 |
| `{cwd}/a` と `./b` | 成り立たない（同じ cwd） | 成り立つ | 出さない | 同 2 行目 |
| `~/notes` と `data/a` | 成り立つ（home と cwd） | 成り立つ | 出す（note `outside`） | 同 3 行目 |

1 件目は、出すときの `outside_all_envs`（注記の選択）も確かめる。2 件目の `warning_needs_two_known_bases_and_separates_outside_all_envs` は、起点を持たない側（絶対形の pattern `/data/**`・`/**`、`{secrets}`、絶対形の対象）、形式不良（`data/../**`、`../a`）、違う起点の完全一致で接尾辞の関係があり所属しうる組（`{root}/a` と `x/a`、`{cwd}/x/a` と `~/a`。note `bases`）と無い組（`{root}/x/a` と `~/y/a`。note `outside`）、違う起点の木（`~/notes/**` と `data/a`。木は全 σ で不所属にならない〔Lean の `tree_not_outside`〕ので note `bases`）、`{work}` の木と `.` を並べる。

## 3. 出す・出さない形と golden・試験の対応

| 形 | W0406 | 置き場 |
|---|---|---|
| リテラルの組（`data/**` と `data/in.txt`、root と cwd） | 出す | golden `warnings/w0406-path-bases`（通常、終了 0、`.diag.json` と `.text.stderr`） |
| 定数の pattern（`dataTree` と `~/data/in.txt`、root と home） | 出す（定数の位置を補助に置く） | 同上の二件目 |
| 起点が違い全ての σ で不所属（`~/notes` と `data/a`、home と cwd） | 出す（note `outside`） | 同上の三件目 |
| 上の三つを `--deny-warnings` | 誤りとして出す（`treated as an error because of --deny-warnings`、終了 2） | golden `warnings/w0406-path-bases-denied`（`.options`） |
| JSON | `severity`・`code`・補助の位置・note・help | 上の二つの `.diag.json`（golden は JSON の出力を比べる） |
| `run .`（root と cwd が同じ。O110） | 出す。実行は成功し、対象は所属する | `cli_process` の `path_base_warning_remains_when_run_observes_the_same_base`（`run --diagnostics=json .`） |
| 同じ入口を下のディレクトリから `run ..` | 出す。実行は成功し、対象は所属しない（`outside`） | 同じ試験の二周目。注記の「起点の指す場所で所属が変わる」を実 CLI で確かめる |

### 3.1 除外の 5 種と E0462 との対照

| 除外 | 例 | 結果 | 置き場 |
|---|---|---|---|
| Top・絶対形の pattern | `/data/**`・`/**` と `data/in.txt` | 出さない（起点を持たない） | golden `warnings/w0406-not-shown`（`.diag.json` なし＝診断 0 件、終了 0）、lib の 2 件目 |
| `{secrets}` | `{secrets}` と `data/in.txt` | 出さない | 同上 |
| 絶対形の対象 | `data/**` と `/srv/data/in.txt` | 出さない | 同上 |
| 未知の値 | 引数 `path` を渡す `Scope.checkPathInAt(..., path: path)` | 出さない（既知の文字列でない） | golden `w0406-not-shown` の `unknown` |
| 間接の呼び出し | `(Scope.checkPathInAt)(...)` | 出さない（`CallPlan` の直接の呼び先でない） | golden `w0406-not-shown` の `indirect` |
| 同じ起点 | `{cwd}/data/**` と `data/in.txt`。全 σ で不所属の `{cwd}/a` と `./b` も同じ | 出さない（起点の違いではない） | golden `w0406-not-shown`、lib の 1 件目の 2 行目 |
| 形式不良の pattern | `data/../**` と `data/in.txt` | E0459 だけ | golden `warnings/w0406-bad-pattern`（終了 2） |
| 形式不良の対象 | `data/**` と `../data/in.txt` | E0460 だけ | golden `warnings/w0406-bad-target`（終了 2） |
| E0462（絶対形どうしの不所属） | `/data/**` と `/other/in.txt` | E0462 だけ | golden `warnings/w0406-outside`（終了 2） |

E0462 は絶対形どうしだけで出る（R30.16 の決定）。絶対形は起点を持たないので、E0462 の形はもともと `PathBasesDiffer` の外であり、W0406 と重ならない。

## 4. ゴールデン

既存の golden の差分は 0 件である。`BENITOITE_BLESS=1 cargo test -p benitoite --test golden` で作り直したとき、環境に依る 6 件（`concurrency/c12-deadlock.stdout`・`concurrency/c12-group-released.stdout`・`modules/f18_directory.stderr`・`modules/f18_hello.stderr`・`modules/f18_implicit_shebang.stderr`・`patterns/todo195-decision-tree-budget.diag.json`）が消えたので採らずに戻した。足した golden は `testdata/warnings/` の 6 件（第8節の追加の変更で `w0406-path-bases`・`-denied` に三件目を足し、`w0406-not-shown` から同じ形を外した）（`w0406-path-bases`・`w0406-path-bases-denied`・`w0406-not-shown`・`w0406-bad-pattern`・`w0406-bad-target`・`w0406-outside`）で、`.diag.json` を持つのは次の 5 件である（R60.23 が使う。旧はいずれも無し）。

| パス（`crates/benitoite/` から） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `testdata/warnings/w0406-bad-pattern.diag.json` | — | — | 362 | `8665188696f2032e1d1e072f3bfaee0c5d02df871c376032e50813521b776785` |
| `testdata/warnings/w0406-bad-target.diag.json` | — | — | 408 | `c4c81ecfbf3aabf8b280ebf49b4ed74394cc029d879ca604dd47a6959be99866` |
| `testdata/warnings/w0406-outside.diag.json` | — | — | 485 | `f36aabb667b13d9388ac01628a1355d7eb476ac70e439f4901d0d3971303c5aa` |
| `testdata/warnings/w0406-path-bases-denied.diag.json` | — | — | 2670 | `27a2d3a5f7b75dd456ec04f1c137b5deeec69a3f7d7700017ec47dbc911b823a` |
| `testdata/warnings/w0406-path-bases.diag.json` | — | — | 2474 | `9259c5cf07c0274ecc486b7cccdfaf4c380d30e90d2c8b08cafc134bda2ebf5e` |

「旧」は開始版 e73bf34d0 の状態（ファイル無し）である。初版のコミット `ab773738e` では、`w0406-path-bases-denied.diag.json` は 1830 バイト・`70754a607db3865b30aaeec7f1f2fceda224b2f499f119fbe90c8463b60c9d8a`、`w0406-path-bases.diag.json` は 1697 バイト・`07d621b875c75cfda994fbe84877a583b158ab492fa6d08e470c9b13821f0d28` だった（統合の枝に取り込み済みの版から変わる）。ほかの 3 件は変わらない。

checks.md 第2節の分類では、全件が (3)「新しい警告の追加」（新しいファイル）であり、(1)・(2) は 0 件である。

## 5. 検査

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `cargo test -p benitoite --lib typeck::scope::warnings` | 0（2 passed） | 数秒 |
| `cargo test -p benitoite --test cli_process path_base` | 0（1 passed） | 数秒 |
| `cargo test -p benitoite --test scoped_calls`・`refinement_domains`・`vm_handlers`・`vm_reference_cells`・`checked_args`・`desugar_export`（At を使う統合試験。work の名指しの外を含む確認） | すべて 0（69・81・9・3・11・100 passed） | 126 秒（6 本の合計） |
| `scripts/check.sh --level work --base e73bf34d05060dc8e42308af118ecc1945db3006 --test golden --test scoped_calls --test cli_process --dry-run` | 0。選択は fmt・lint_default・lib_default・tests_related（golden・scoped_calls・cli_process）・source_rules・skill_generated・spec_tally | — |
| `scripts/check.sh --level work --base e73bf34d05060dc8e42308af118ecc1945db3006 --test golden --test scoped_calls --test cli_process` | 0（`selected checks passed`。lib 2159 passed・34 ignored、cli_process 47・golden 2・scoped_calls 69 passed。検査したコミットは `652e754a8`） | 428 秒（最大常駐 3.4 GB） |

作業の外側の時間は約 28 分（03:41〜04:09 JST。別機のビルド・試験の待ちを含む）。

## 6. 計画からのずれと推す案で進めた点

1. **全ての σ で不所属でも E0462 にならない起点からの組**: signatures.md 第1.3節は「W0406 は、全ての有効な σ で不所属と示せる場合（`OutsideAllEnvs`）には出さず、既存の E0462 だけを出す」とするが、今の E0462（R30.16）は絶対形どうしだけを判定し、起点からの組（Lean の二例目 `{cwd}/a` と `./b`、三例目 `~/notes` と `data/a`）には出ない。初版は signatures.md の条件どおり W0406 を出さなかった。設計者の答え（第8節）により、起点が違う組には別の注記で W0406 を出すように改めた。
2. 補助のラベル `pattern given here` は signatures.md に文が無かったので決めた（第1.2節）。
3. 「Top の pattern」は At の pattern の文字列には現れない（`parse_pattern_text` は Top を返さない）。D62 の除外は、絶対形の木 `/**` と絶対形の pattern で確かめた。どちらも `RangeExpr::base()` が None を返すので、Top と同じ経路で外れる。

## 7. 申し送り

- 第6節の 1: E0462 を起点からの全 σ で不所属の組へ広げる形は、取りまとめが docs/todo の TODO-373 として足す（この単位は足さない）。起点が同じで全 σ で不所属の形（`{cwd}/a` と `./b`）は起点の違いの警告ではないので W0406 を出さず、今は診断なしで受理され実行時に At の `Error` を返す。TODO-373 で E0462 を広げるときに、この形も同じ判定（`based_outside_all_envs` の同じ起点の分岐）で扱える。
- R60.09 と同じファイル `typeck/scope/warnings.rs` と `typeck/scope/mod.rs` の `mod warnings;` を足しているので、取り込みで衝突する。W0406 の塊は `// ---- W0406: ... ----` の見出しから末尾の `path_base_tests` までである。`diag/codes.rs` は W0404 の直後に W0406 の行を足しただけで、W0405 の行は W0404 と W0406 の間に入る。
- 新しい golden の `.diag.json` 5 件は F-CONN の承認済みの期待に無い。F-CONN が golden を列挙して期待を要求するなら、R60.23 の再固定の対象に加える（第4節の表）。
- R60.22（設計書の反映）へ: 02-10 の符号の表に W0406 の行、02-05「本体の後の検査」に W0406 の判定と除外、01-07「閉じた範囲引数」に、裸の相対形の pattern と対象の起点が違う直接の At へ警告することを書く。D10 へ: 用語集に起点差の警告の語を足す候補。
- V10 へ: 実 CLI の入力と期待の候補は第3節の golden と `run .` の試験である。

## 8. 判断が要る点への設計者の答え（2026-11-27）と追加の変更

設計者の答え: 起点が違い、全ての有効な σ で不所属の組にも W0406 を出す。注記は別の鍵にし、どの起点の値でも対象は pattern の外にある（実行すると At は必ず失敗する）旨の文にする（`bases` の「起点の指す場所で所属が変わる」は付けない）。受理・拒否は変えない。E0462 をこの組へ広げる形は docs/todo の TODO-373 として取りまとめが足す。起点が同じで全 σ で不所属の形は今のとおり出さない。

追加の変更（基準は初版の記録のコミット `ab773738ed526a94acffecfc9b6d51e488915fdb`）:

| ファイル | 追加 | 削除 | 中身 |
|---|---:|---:|---|
| `src/typeck/scope/warnings.rs` | 48 | 29 | `PathBaseDifference` に `outside_all_envs` を足し、`path_base_difference` は起点が違えば常に返す。`path_base_warning` が注記の鍵 `bases`・`outside` を選ぶ。`path_bases_differ` は起点の組を返す。試験の三例目を「出す」に、2 件目に違う起点の木と全 σ で不所属の完全一致を足した |
| `src/diag/codes.rs` | 2 | 1 | W0406 の行に note `outside` を足し、説明の文を改めた |
| `skill/references/diagnostics.md`（生成） | 2 | 1 | `gen_skill` で作り直した |
| `testdata/warnings/w0406-path-bases`・`-denied` | | | 三件目（`~/notes` と `data/a`）を足し、`.diag.json`・`.text.stderr` を作り直した（第4節の表） |
| `testdata/warnings/w0406-not-shown.bnt` | 0 | 1 | 同じ形を外した |

例として取りまとめの文に挙がった `~/notes/**` と `data/a` は木の pattern であり、Lean の `PathBasesDiffer.tree_not_outside` により全 σ で不所属にならない（例えば home が `/x`、cwd が `/x/notes` の σ では対象 `/x/notes/data/a` が所属する）ので、note `bases` になる。全 σ で不所属の例は Lean の三例目どおり完全一致の `~/notes` と `data/a` を使った。lib の 2 件目に `~/notes/**` の行を置き、この区別を確かめる。

検査:

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `cargo test -p benitoite --lib typeck::scope::warnings` | 0（2 passed） | 数秒 |
| `BENITOITE_BLESS=1 cargo test -p benitoite --test golden`（環境に依る 6 件は戻した） | 0 | 86 秒 |
| `scripts/check.sh --level work --base ab773738ed526a94acffecfc9b6d51e488915fdb --test golden --test scoped_calls --test cli_process` | 0（`selected checks passed`。lib 2159 passed・34 ignored、cli_process 47・golden 2・scoped_calls 69 passed。検査したコミットは `7d81510f3`） | 546 秒（最大常駐 3.2 GB） |

追加の変更の作業の外側の時間は約 15 分（04:10〜04:25 JST。検査の待ちを含む）。
