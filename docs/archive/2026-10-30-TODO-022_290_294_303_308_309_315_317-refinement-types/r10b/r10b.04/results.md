# R10b.04 反例の台本を R10b へ写し、段階の期待を表す — 結果

2026-11-14。作業 ID は R10b.04。作業の木は `<repo>`（ブランチ `m014/r10b.04`）。

## 1. 基準

| 項目 | 値 |
|---|---|
| 基準のコミット（B_WORK） | `970380ddb05a28f25e9d151242e513feab2b3e57` |
| 実行ファイル | `<repo>/target/debug/benitoite`（B_WORK のソースから `cargo build -p benitoite --bin benitoite` で作ったもの） |
| 読んだもの | `AGENTS.md`「実装の規約」「テストの運用」、`r10b/detail.md` 第2.1・2.4・2.6・2.7・4.0・4.1・8節、`r10b/units.md` の冒頭と .04・.05・.13・.15・.26・.28・.31・.33・.36〜.41 の節、`r10b/signatures.md` 第2・3・5・6・7・8・11・13節、`r10a/r10a-stage-fix/sweep/`（`run.sh`・`expected.tsv`・`report.md`・`cases/`・`ext/`）、`r10a/r10a-stage-fix/results.md` 第10.7〜10.9節、`formal/Benitoite/Release/Refinement/` の `Surface/Rules.lean`・`Surface/Basic.lean`・`Patterns.lean`・`TermSyntax.lean`・`Context.lean`、枝 `m014/r10b-lean` の `r10b/lean/plan.md` 第1〜4・6節 |
| 分岐する判断の答え | `plan.md`「計画の変更と取りまとめへの確認点」の 2026-11-14 の項。J-R10b-1a・1b は案 A、J-R10b-2 は案 A、J-R10b-6 は案 A、J-R10b-13 は案 A。Lean の先行作業は J-L1・J-L2a が推す案、J-L3 が「保つ」 |

## 2. 変えたファイル

新しく置いたもの（`git status --porcelain` は `r10b/sweep/` と `r10b/r10b.04/` の二つを未追跡として示す。追跡済みのファイルと Rust のソースは変えていない）。

| パス | 内容 |
|---|---|
| `docs/…/r10b/sweep/README.md` | 台本の目的、列の意味、照合の規則、`final` の根拠、`未定` の件 |
| `docs/…/r10b/sweep/run.sh` | 照合の台本（`now` と `final` の列を選べる。既定は `now`） |
| `docs/…/r10b/sweep/expected.tsv` | 87 件 × 7 列（`case`・`now`・`now_diagnostic`・`final`・`final_diagnostic`・`moves_at`・`reason`） |
| `docs/…/r10b/sweep/cases/`（83 件） | `r10a/r10a-stage-fix/sweep/cases/` の写し（中身は同一。`diff -r` で確認） |
| `docs/…/r10b/sweep/ext/`（4 件と `x.wasm`） | `r10a/r10a-stage-fix/sweep/ext/` の写し（中身は同一。`diff -r` で確認） |
| `docs/…/r10b/r10b.04/results.md` | この記録 |

`r10a/` の下は変えていない。

## 3. 完了条件

### 3.1 `bash docs/…/r10b/sweep/run.sh <benitoite>` が R10b の開始の版で `misses=0`

```console
$ bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh "$PWD/target/debug/benitoite"
cases/a01_neg_list.bnt	reject	exit=2	ok	error[E0473]: the refinement condition cannot be checked yet
cases/a02_sub_list.bnt	reject	exit=2	ok	error[E0473]: the refinement condition cannot be checked yet
…（中略。全 87 行が ok）
cases/b15_bool_and.bnt	accept	exit=0	ok	
cases/b19_interp.bnt	accept	exit=0	ok	
cases/c09_record_field.bnt	internal	exit=3	ok	internal error: internal compiler error
cases/c15_lit_pattern.bnt	reject	exit=2	ok	error[E0401]: mismatched types
cases/e08_x_plus_1.bnt	accept	exit=0	ok	
cases/e09_mixed_ref.bnt	accept	exit=0	ok	
cases/i01_impl_ret_weaker.bnt	reject	exit=2	ok	error[E0711]: the method `g` does not match its declaration in `T`
cases/t02_add1.bnt	accept	exit=0	ok	
ext/j04_neg_runtime_generic.bnt	reject	exit=2	ok	error[E0821]: an external function cannot have a refinement type as its result
column=now
misses=0
```

`internal` の行は `run.sh` が終了 3 と報告の文（`record refinement obligation reached type checking`）の両方を照合して `ok` にしたものである。`misses=0` は外れ 0 件を意味する。

`final` の列の照合も同じ台本で走らせ、入口が動くことを確かめた（段の始まりなので外れは残る。R10b.41 で 0 にする）。

```console
$ bash docs/…/r10b/sweep/run.sh "$PWD/target/debug/benitoite" final
…
column=final
undecided=8
misses=68
```

`undecided=8` は `final` か `final_diagnostic` が `未定` の 8 行（`final` が `未定` の 3 行と、`final` は `reject` で符号だけ `未定` の 5 行）である。

### 3.2 `final` の受理・拒否・未定の件数

| `final` | 件数 | 件 |
|---|---:|---|
| `accept` | 13 | `a04`・`a10`・`b15`・`b19`・`e01`・`e02`・`e03`・`e08`・`e09`・`f04`・`i03`・`t00`・`t02` |
| `reject` | 71 | 残り。符号の内訳は下の表 |
| `未定` | 3 | `c15`・`d02`・`d04` |

`reject` 71 件の `final_diagnostic` の内訳（`expected.tsv` の値をそのまま数えた）。

| `final_diagnostic` | 件数 | 件 |
|---|---:|---|
| `E0474` | 60 | 篩を満たさない値の流れ |
| `E0433` | 1 | `d01`（定数の本体の形） |
| `E0711` | 2 | `i01`・`i02`（実装のメソッドの型の照合） |
| `E0821` | 3 | `j01`・`j02`・`j04`（J-R10b-6 の案 A で保つ） |
| `未定` | 5 | `b03`・`b04`・`b05`・`b06`（E0474 と E0705 の順）・`d03`（E0469 と E0474） |

60+1+2+3+5 = 71。`final` が `未定` の 3 件（`c15`・`d02`・`d04`）は `final_diagnostic` も `未定` である。`final` の `reject` の件数と `final_diagnostic` の合計が一致する。

### 3.3 `moves_at` の単位ごとの件数

| `moves_at` | 件数 | 件 |
|---|---:|---|
| `.05:accept` | 2 | `a10`・`t00` |
| `.05:reject E0474` | 22 | `a08`・`a09`・`b02`・`c01`・`c03`・`c04`・`c04b`・`c05`・`c06`・`c06b`・`c07`・`c08`・`c08b`・`e06`・`f01`・`f02`・`g04`・`g05`・`h01`・`h04`・`h05`・`j03` |
| `.05:reject 未定` | 1 | `b04` |
| `.13:accept` | 5 | `a04`・`e01`・`e03`・`f04`・`i03` |
| `.13:reject E0474` | 34 | `a01`・`a02`・`a03`・`a05`・`a06`・`a07`・`b01`・`b07`・`b08`・`b09`・`b10`・`b11`・`b12`・`b13`・`b14`・`b16`・`b17`・`b20`・`c10`・`c12`・`c16`・`c16b`・`c17`・`e04`・`e05`・`e07`・`f03`・`f06`・`f08`・`g01`・`g02`・`g03`・`h02`・`h03` |
| `.13:reject 未定` | 3 | `b03`・`b05`・`b06` |
| `.15:accept` | 1 | `e02` |
| `.20:reject E0474` | 3 | `b18`・`c13`・`f07`（合流の型） |
| `.26:reject E0474` | 1 | `c09` |
| `-`（R10b で変わらない） | 11 | `b15`・`b19`・`d01`・`e08`・`e09`・`i01`・`i02`・`t02`・`j01`・`j02`・`j04` |
| `未定` | 4 | `c15`・`d02`・`d03`・`d04` |

合計 2+22+1+5+34+3+1+3+1+11+4 = 87。

### 3.4 `now` の件数（R10b の開始の版の実測）

| `now` | 件数 |
|---|---:|
| `reject` | 81（`E0473` 71・`E0401` 1・`E0433` 1・`E0469` 3・`E0711` 2・`E0821` 3） |
| `accept` | 5（`b15`・`b19`・`e08`・`e09`・`t02`） |
| `internal` | 1（`c09`） |

`reject` 81 の符号の内訳は 71+1+1+3+2+3 = 81。R10a の台本の区分（`reject` 29・`either` 53・`accept` 4・`internal-listed` 1、合計 87。`awk` で数え直して一致）とは、`either` の行も実測の符号まで書く形に変えたため対応しない。

## 4. 期待の決め方（`final` を実装の出力に合わせていないこと）

`now` は B_WORK の実測（終了状態と最初の符号）を写した。`final` は実測から決めず、Lean の実入口の受理を Lean の規則で読んで決めた。根拠は `README.md` の「`final` を決めた根拠」と `expected.tsv` の `reason` の列に書いた。今の `formal/` の定義（`S/Rules.lean` の `E_Refine`・`E_CallDirect`・`E_List`・`E_Binary`・`E_Neg`・`E_If`・`E_Match`・`E_TryResult`・`E_Handle`・`E_RecordRefined`・`E_RecordUpdateRefined`・`E_Lam`、`S/Basic.lean` の `testerDecl`・`accessorRet`、`Patterns.lean` の `PatTy`、`TermSyntax.lean` の `Pred`、`Context.lean` の `Ordinary`）と、L-R10b.a・L-R10b.b の計画が足す規則（`R(a, t)` の束縛、演算子の子の型の一般化、大小比較・add・subtract・negate の精密な結果の契約、J-L2a の 66 名の範囲）を区別して書いた。

特に、R10a の台本が `reject E0473` としていた 27 件は、いずれも値が実際に篩を満たさない（`-x` が負、`x - x` が 0 など）ので、受理へ移していない。L-R10b.b が足す関係を使っても証明できないことを `reason` に書いた。27 件の一覧は `awk -F'\t' 'NR>1 && $2=="reject" && $3=="E0473"'` で R10a の `expected.tsv` から数え直した（`a01`・`a02`・`a03`・`a06`・`a07`・`a08`・`b07`・`b09`・`b12`・`b13`・`b14`・`b18`・`c01`・`c16`・`c17`・`e04`・`e05`・`e06`・`e07`・`f06`・`f07`・`f08`・`g01`・`g02`・`g03`・`g04`・`h02`）。

意味の上では値が篩を満たすが、Lean の規則が結果の関係を持たないために証明できず、`final` が `reject` になる件が三つある。`b05`（`Semigroup.combine(x: x, y: x)` は `x + x`）・`b08`（`x * x`）・`b11`（`x div x` は `x > 0` で 1）である。乗算・除算・型クラスの組合せは J-L2a の精密な 66 名に入らないので、結果の型は基の型のままで正の関係を導けない。意味の上で成り立つことを理由に受理へ移していない。R10b.39 の「Lean より狭い点」に記録する申し送りである。

`final` を Lean の規則で決められない 3 件は `未定` として取りまとめへ返す。`c15`（`PatTy.P_Refined` と処理系の E0401 の差）と、`d02`・`d04`（述語の `Option.isSome`・`Result.isOk` の表層の文法と E0469 の制限を外す単位が R10b に無いこと）である。`d03` は拒否で確定だが、符号が E0469 か E0474 か決まらない。`b03`・`b04`・`b05`・`b06` は拒否で確定だが、E0705 との順が Lean で決まらない。

## 5. test-audit の作成時の関門（SKILL.md の文のまま）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。 — CLI の `check` の終了状態と最初の診断の符号という観察可能な振る舞いを守る。受理・拒否を変える単位ごとに、反例 87 件の期待を段階に分けて固定する。個々の言語規則（`docs/design/01-spec/` の型と篩の規則）の契約を、実入口の組で確かめるものである。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。 — 判定の接続・構造の分解・引数の関係・演算子の結果の篩・record の義務の変更で、反例が受理に移る、又は最初の符号が E0473・E0474・E0475 の間で変わる。とくに、値の項の経路で基の型への適合を省く退行、行き先の篩を出どころへ移す退行、`Unknown` を受理にする退行があれば、`reject` の行が `accept` になって外れる。
3. 既存のテストがその失敗を捕まえないのはなぜか。 — lib の試験は個々の形を一つずつ見るが、R10a の反例 87 件の組を段階の期待で持つ表が無い。R10a の台本は R10a の期待で止まり、`either` の 53 件は符号まで照合しない。`testdata/` のゴールデンは受理するプログラムが主で、この組を持たない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。 — 要しない。CLI の `check` の入口だけを使う。`run.sh` は実行ファイルのパスと列の名前だけを受け取る。

台本を足すときに「価値の低いテストの型」に当たらないことを確かめた。`cases/` と `ext/` を字面で探すだけのテストではなく、`check` の終了状態と符号を実際に走らせて比べる。期待値を対象の処理で作っていない（`now` は実測、`final` は Lean の規則）。否定の行は、意図した符号まで照合するので別の理由で通らない。

## 6. 局所の検査

| コマンド | 出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 19.94s`（終了 0） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 8.15s`（終了 0、警告 0） |
| `cargo fmt --all -- --check` | 出力なし（終了 0。`cargo fmt --all` による修正は不要だった） |
| 台本（途中の検査） | 上の 3.1 のとおり `column=now`・`misses=0` |

## 7. 共通の指示の 9 の grep

```console
$ git diff 970380ddb05a28f25e9d151242e513feab2b3e57 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（該当なし。終了 1）
```

Rust のソースを変えていないので、写す行は無い。

## 8. 計画からのずれと申し送り

1. 台本の `run.sh` に、引数の列（`now`・`final`）を選ぶ口を足した。単位の節は「`run.sh` は `now` の列で照合する」とだけ書くが、R10b.41 の完了条件が「`final` の列で外れ 0」を求めるため、同じ照合の規則で `final` を選べる形にした。既定は `now` で、`now` の照合の規則は R10a の台本と同じである。`internal-listed` の語も R10a との互換のために受け付ける。
2. 台本の `case` の語彙を R10a の `internal-listed` から `internal` に変えた（意味は同じ。終了 3）。`either` は今の 87 行では使っていないが、照合の規則を保つため `run.sh` に残した。
3. `moves_at` は `units.md` の各単位の目的と完了条件から予測した値である。とくに `.05` と `.13` の境目（義務が入れ子の構造を持つか、値の項の位置で決まるか）と、`b03`・`b04`・`b05`・`b06` の E0705 と E0474 の順は、実装してみなければ確定しない。受理・符号を変える単位は、`expected.tsv` の `now` を直すときに `moves_at` と `reason` も実測に合わせて直す必要がある（`README.md` の「`moves_at`」の節）。この直しは単位の仕事であり、ここで確定した値ではない。
4. `final` の 3 件（`c15`・`d02`・`d04`）と `final_diagnostic` の 5 件（`b03`・`b04`・`b05`・`b06`・`d03`）は `未定` である。取りまとめの判断が要る。`c15` は R10b.31・.37 で Lean に合わせるか、`.39` の「Lean より狭い点」に記録するか。`d02`・`d04` は E0469 の制限（述語の関数呼び出し）を R10b の外に置くか、単位を足すか。`b03`・`b04`・`b05`・`b06` は E0705 の順を R10b.37 の診断の並びの確認で決めるか。
5. `E0474` と `E0475` の区別（J-R10b-2）は、`final_diagnostic` では `E0474` を既定にした。上限で止まる `Unknown` がどの行で起きるかは、判定の手続きの steps の上限（`function_limit`）を実装して測るまで決まらない。R10b.05・.13 で実測し、`final_diagnostic` を直すこと。
6. `c09` は B_WORK で処理系の不具合（終了 3、`record refinement obligation reached type checking`）になる。`now` はその実測を写した。R10b.26 で E0474 に移る予定である。R10b.05 の完了条件「終了状態 3 の件数が .05 の前より増えていないこと」の基準として、この 1 件を `results.md` と台本に残した。
7. 見込み（45〜75 分）の上端を超えた。おもな原因は、87 件の `final` を Lean の規則（今の `formal/` と L-R10b.a・b の計画の区別を含む）で一件ずつ決めるのに時間がかかったことである。能動時間は実測していない（作業の区切りごとの記録を取っていない）。共通の指示の 11 の「上端の 2 倍」に達したかは判定できないが、成果物は予定の範囲（`r10b/sweep/` の五つと `r10b.04/results.md`）に収まり、完了条件と局所の検査は通っている。残りの作業は無い。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。1・2・5・6・7 は受け入れる。3（`moves_at` は予測）は、受理・符号を変える単位が同じ単位で `now`・`moves_at`・`reason` を実測に合わせて直す。4 の未定の 8 件は、該当する単位の段で取りまとめが決める（`c15` は .31・.37 の前、`d02`・`d04` は群 E の前、`b03`〜`b06` の E0705 と E0474 の順は .13 の後）。
- 台本: `bash r10b/sweep/run.sh <debug の benitoite>` が B_WORK の版で `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 970380ddb05a28f25e9d151242e513feab2b3e57 --dry-run` が「nothing to check: only documents changed」なので実行しない（detail.md 第7.2節の .04 の行）。
