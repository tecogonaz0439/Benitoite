# R40.33 の実装の結果

基準 B_WORK は `c1997c92bd1a1b5abe9ede3cedf70292194e0cc6`。作業日は2026-11-20。`<repo>` は依頼された作業木、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。git の書き込み操作は行わない。別の作業木は参照・変更しない。

担当は Claude Opus 5.5（Codex の続き）。前の担当（Codex）は宣言・試験・生成物と本書の第8節までを書いた後、ログインの期限切れで止まった。本担当は、未コミットの差分と第1・4節の対応を Lean の `L/StandardSetSizeRelations.lean` と `S/SetSizeRelationEntryExamples.lean` の字面で読み直し（6述語・24入力・受理14・拒否10が一致）、第5〜7節の検査を全て自分で走らせ直して、出力の行を本担当の実行のものに置き換えた。

## 1. 対象と P1 の根拠

Set.size・add・remove・union・intersection・difference の宣言に、Lean の結果の篩を置く。add は n か n+1、remove は n か n−1 の順の二枝である。減算は `Add(S(s), Integer(-1))` に写す。union は両入力以上かつ和以下の三つの連言で、宣言では括弧を付けて右結合にする。intersection は両入力以下、difference は左の入力以下である。型検査器の規則・組込みの本体は変えない。

`L/StandardSetSizeRelations.lean` の `sizeSignature`・`addSignature`・`removeSignature`・`unionSignature`・`intersectionSignature`・`differenceSignature` と `API.tel`、`L/StandardModelResponse.lean` の依存列の字面を期待とした。`L/StandardModelSignatures.lean` の p291・p284・p290・p293・p289・p286 は、provider が `StandardSetSizeRelations.withSignatures collectionProvider signatureBase.sat`、signature が `StandardSetSizeRelations.API.signature` の対応する行を参照する。`L/StandardModelGeneral.lean` の `signatureWith` も同じ行である。応答の証明は `StandardSetSizeRelations.response` → `StandardModelCollectionRows.lean` の `PureRow.setRelation` → `collection_rows_of` の6行へ接続する。6名は組込みであり、本体の行を替える必要は無い。

実入口は `S/SetSizeRelationEntryExamples.lean` の `entry` → `CheckAccept.checkProgramAccepted` である。`standardDecl` は `PublicNames.publicKey` と `StandardModel.program []`、組込みは合成表を読む。同ファイルの24件の `#guard` の字面を読んだ。先行の四条件の証拠は [R40-L.06x2 の結果](../r40-l.06x2/results.md) 第1・2節にある。Lean の実行は依頼に従い未実施。

**先行の記録の集計との食い違い**: R40-L.06x2 の結果は「受理13件・拒否11件」と書くが、同じ第2節の表と現在の `#guard` を数えると受理14件・拒否10件である。行ごとの入力と期待は一致する。今回の試験は24件の入力・各行の期待を全て保ち、集計を14・10とする。

## 2. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 実際の標準の宣言を読む型検査の出力の Scheme が、Lean の6署名の型引数・鍵の制約・引数名・引数と結果の型・空の効果・篩と一致することを守る。入口の試験はその契約を使う24入力の受理と拒否を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 通常の署名への戻り、add・remove の二枝の片方の消失、減算の写しやスロットの番号の誤り、union の下限の欠落と連言の結合の誤り、intersection・difference の入力の取り違え、callback の引数の義務を落とす変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の Set の署名の試験は toList・fromList・map・filter を対象とし、今回の6関数の関係を確かめない。署名の表を一つ置く。署名の照合だけでは結果の事実から他の篩への含意や逆変の義務の検査の誤りが分からないため、既存の run_rows を使う入口の表を一つ置く。準備の処理を増やさない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。型検査の出力と既存の pipeline の入口を使い、標準の写しや試験だけの公開の補助は作らない。

試験の削除・既存の期待の変更・ignore の追加は行わない。深い入れ子や長いリスト、実行時の値を作る試験は追加しない。

## 3. 変えたファイル

| ファイル（`<repo>/` からの相対パス） | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Set.bnt` | 6宣言の結果に Lean と同じ篩を置く。本体の変更は無い |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `set_size_relation_signatures_match_lean`。6行の表で実宣言の完全な署名を照合する |
| `crates/benitoite/tests/refinement_domains.rs` | `set_size_relations_match_lean_entry`。Lean と同じ24入力、受理14・拒否10 |
| `crates/benitoite/skill/references/stdlib/Set.md` | `gen_skill` による生成物 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.33/results.md` | 本書 |

「同上」は群 F の型検査の試験・領域の試験・交換試験を指すと読んだ。交換のコードの変更は不要だった。生成物以外に触るファイルの外の追随は無い。`//!` の文書の例の変更は無く、例の件数も変えない。本担当は念のため `cargo test -p benitoite --test stdlib_doc_examples` を実行し、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.15s`（終了0）だった。

## 4. 実入口の24入力

`S/SetSizeRelationEntryExamples.lean` の `#guard` の字面と、処理系の表の行を対応させる。Lean の列の名前は同ファイルの非公開の定義である。各入力の本文は [R40-L.06x2 の結果](../r40-l.06x2/results.md) 第2節と同じ形で、処理系の試験の各行に全ソースを置いた。`main` は足さず `require_main: false` で検査する。

| 行 | Lean の `#guard` の式 | 処理系の期待・確認結果 |
|---|---|---|
| (a) | `accepted [("count", sizeDef (.eq r (ssize (.var 1))))]` | 受理 |
| (a 対照) | `rejected [("count", sizeDef (.eq r (.add (ssize (.var 1)) (.integer 1))))]` | E0474 |
| (b) | `accepted [("put", addDef (addBranches (.var 2)))]` | 受理 |
| (b 範囲) | `accepted [("put", addDef (addBounds (.var 2)))]` | 受理 |
| (b 対照) | `rejected [("put", addDef (addAlwaysGrows (.var 2)))]` | E0474 |
| (b 対照2) | `rejected [("put", addDef (alwaysSame (.var 2)))]` | E0474 |
| (c) | `accepted [("drop", removeDef (atMost (.var 2)))]` | 受理 |
| (c 下限) | `accepted [("drop", removeDef (removeLower (.var 2)))]` | 受理 |
| (c 対照) | `rejected [("drop", removeDef (removeAlwaysShrinks (.var 2)))]` | E0474 |
| (d) | `accepted [("join", algebraDef union unionUpper)]` | 受理 |
| (d 下限) | `accepted [("join", algebraDef union unionLower)]` | 受理 |
| (d 全体) | `accepted [("join", algebraDef union unionFull)]` | 受理 |
| (d 対照) | `rejected [("join", algebraDef union unionIsSum)]` | E0474 |
| (e) | `accepted [("meet", algebraDef intersection intersectionBoth)]` | 受理 |
| (e 片側) | `accepted [("meet", algebraDef intersection (atMost b))]` | 受理 |
| (e 対照) | `rejected [("meet", algebraDef intersection intersectionIsLeft)]` | E0474 |
| (f) | `accepted [("minus", algebraDef difference (atMost a))]` | 受理 |
| (f 対照) | `rejected [("minus", algebraDef difference differenceRight)]` | E0474 |
| (g) | `accepted [("grown", nestedDef (.le r (.add (ssize (.var 2)) (.integer 1))))]` | 受理 |
| (g 対照) | `rejected [("grown", nestedDef (.le r (ssize (.var 2))))]` | E0474 |
| (h) | `accepted [("joinTo", unionConsumerDef (.le (ssize a) (ssize r)))]` | 受理 |
| (h 対照) | `rejected [("joinTo", unionConsumerDef unionIsSum)]` | E0474 |
| (i) | `accepted [("grow", addConsumerDef (.le (ssize r) (.add (ssize (.var 2)) (.integer 1))))]` | 受理 |
| (i 対照) | `rejected [("grow", addConsumerDef (addAlwaysGrows (.var 2)))]` | E0474 |

(h)・(i) と対照は、前の引数のスロットを参照する篩を callback の引数の位置に置く逆変の探りである。checks.md 第10節には R40.33 固有の行は無い。指定された (b 対照)・(b 対照2)・(c 対照)・(d 対照)・(e 対照)・(f 対照) と、(g)〜(i) の対照を全て保った。

### 宣言を変える前の失敗

先に二つの新試験を追加し、宣言を変える前に次の完全名で実行した。

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::set_size_relation_signatures_match_lean` | `assertion left == right failed: Set.size`、`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2155 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --test refinement_domains -- --exact set_size_relations_match_lean_entry` | `Set size relations/a: expected acceptance`、`E0474`、`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 74 filtered out; finished in 0.08s` |

署名の試験は `Set.size` の戻り値に篩が無いため失敗し、入口の試験は最初の (a) を拒否するため失敗した。期待は Lean を読んで決めたものであり、実装の出力に合わせて変えていない。

## 5. 完全名の存在と完了条件の実行

コマンドは全て `<repo>` で実行した。シェルでは `rtk proxy` を前置し、以下の引数をそのまま cargo に渡した。存在の確認と成功の確認を分けて記す。

### 5.1 存在の確認

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2156 tests, 0 benchmarks` |
| `cargo test -p benitoite --test refinement_domains -- --list` | `75 tests, 0 benchmarks` |
| `cargo test -p benitoite --test desugar_export -- --list` | `69 tests, 0 benchmarks` |

名指しした試験のリストの行:

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
resolve::tests::all_stdlib_sources_resolve: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
typeck::tests::refinement::set_size_relation_signatures_match_lean: test
set_size_relations_match_lean_entry: test
batch3::export_batch3_builders: test
export_batch2_failure: test
```

### 5.2 成功の確認

各行を別のコマンドで実行した。署名の試験は6行、入口の試験は24行を全て含む。

| 完了条件 | 実行したコマンド | 出力の行 |
|---|---|---|
| 6署名の構造の一致 | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::set_size_relation_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2155 filtered out; finished in 0.07s` |
| 24入力の受理・拒否 | `cargo test -p benitoite --test refinement_domains -- --exact set_size_relations_match_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out; finished in 1.46s` |
| 標準の全本体の型検査 | `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2155 filtered out; finished in 0.34s` |
| 標準の全ソースの脱糖・順序・名前 | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2155 filtered out; finished in 0.39s` |
| 標準の全ソースの名前解決 | `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2155 filtered out; finished in 0.06s` |
| CLI の届く標準本体の検査 | `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2155 filtered out; finished in 0.10s` |
| 第7.2節の既存の交換試験（builders） | `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_builders` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 3.11s` |
| 第7.2節の既存の交換試験（failure） | `cargo test -p benitoite --test desugar_export -- --exact export_batch2_failure` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.75s` |
| 交換試験の全件 | `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 30.69s` |

全コマンドは終了0（本担当の実行）、名指しした完全名は全て `... ok` だった。交換試験の既存の ignored 1件は `export_desugar_corpus`（`formal: scripts/check-formal.sh が走らせる`）である。今回は変更していない。長い形式化の検査は依頼に従い実行しない。

`cargo run -p benitoite --example gen_skill` は終了0。`wrote <repo>/crates/benitoite/skill/references/stdlib/Set.md` を含む生成の出力を確認した。本担当が作り直した Set.md は前の担当の生成物と `cmp` で同一であり、作り直しの後の `git status` で変わった生成物は Set.md だけだった。手で編集していない。

追加した二つの試験は0.07秒・1.46秒である。10秒を超える試験は追加していないため、長い試験にはしない。

## 6. 局所の検査

| コマンド | 終了 | 出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s` |
| `cargo fmt --all -- --check` | 0 | `出力なし` |

前の担当は追加した試験を `cargo fmt --all` で整形した。本担当の fmt の確認は差なし・終了0だった。build・clippy は前の担当のビルドの後にソースの変更が無いので、cargo の指紋の一致で短時間に終わった（`-D warnings` の下では警告が誤りになり成功として記録されないので、終了0は警告0を示す）。

### 6.1 最後の lib 全件（一度）

局所の build・clippy・fmt の終了を確認した後、`cargo test -p benitoite --lib` を本担当が一度実行した。終了は0、外側の時間は131秒である。

```text
test result: ok. 2123 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 122.08s
```

本担当の環境はソケットの操作を断らないので、`runtime::io::http::tests` の6件も成功した。sandbox の既知の失敗は0件である（前の担当の sandbox の実行では、同じ6件が `Operation not permitted (os error 1)` で失敗し `2117 passed; 6 failed; 33 ignored` だった）。

[R40.32 の結果](../r40.32/results.md) の直前の lib 全件は計2155件だった。今回は署名の表試験1件を加えた計2156件（成功2123・無視33）である。領域の表試験1件は別の統合ターゲットに含まれる。今回実行した範囲では、精密な結果の型が効果の型引数や不変の位置に入ることによる E0514・E0401 の既存入力の失敗は出なかった。

## 7. 共通指示10の grep

指定のコマンドを実行した。

```sh
git diff c1997c92bd1a1b5abe9ede3cedf70292194e0cc6 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の1行、grep の終了は0だった。

```diff
+        let binding = resolved.stdlib(&format!("Benitoite.Set.{name}")).unwrap();
```

この行は `src/typeck/tests/refinement.rs` の試験の中だけにある。標準の宣言の名前が解決されなければ試験を失敗させる。試験の外の該当行は0件で、事実も義務も落としていない。篩を Top や true にする変更、検査の省略、標準の本体の検査の経路の変更は無い。

## 8. 計画からのずれと申し送り

依頼の写しと units.md の R40.33 の行は一致した。「下書き」との記述は補足に従い読み飛ばし、judgments.md 冒頭の回答と現在の Lean を正とした。signatures.md には群 F の6宣言の個別の行が無いが、同ファイル第3節は群 F の表層で書ける述語を `.bnt` の宣言へ置くと定めている。従って、個別の形は Lean と R40-L.06x2 の申し送りに従った。union の異なる個別の行は見つからず、下限と右結合を保った。R40-L.06x2 の集計の誤りは第1節に記した。

標準の本体へ篩を忘れる注釈を足す追随は不要だった。受理の規則・公開の API の引数と戻り値の基の型・既存の試験の期待は変更していない。本番の Rust のコードの変更は無い。変更の行数は標準の宣言が追加6・削除6、生成物が追加6・削除6、試験が追加303・削除0である。

取りまとめの work は [r40/results.md](../results.md) の群 F の締めの行を正とする。本担当では依頼どおり未実施。Lean のビルド・長い形式化の検査も未実施である。

`git diff --check` は出力なし・終了0。結果文書の相対リンクの存在と、手元の絶対パスが無いことを確認した。20分を超えたコマンドは無い。最も長いコマンドは最後の lib 全件（本担当の実行で外側131秒）だった。

担当の完了条件は全て確認した（第5〜7節は本担当が走らせ直した結果）。work・レビュー・受け入れは取りまとめに委ねる。

## R40.27 の追記: 証明書付きで Lean が受理する形（RV-R40.DF 軽-1）

2026-11-20、R40.27 が追記した。plan.md の 2026-11-20 の (4) に従い、Lean が証明書付きでだけ判定した受理の行を名指しする。Lean の例 `SetSizeRelationEntryExamples` は、全ての `#guard` を `certifiedInput` を渡した `CheckAccept.checkProgramAccepted` で判定する（`formal/Benitoite/Release/Refinement/Surface/SetSizeRelationEntryExamples.lean` の `entry`）。`certifiedInput` は、核の検査を通る証明書が同じ位置の全ての問い合わせにあればそれを `logicCertificates` に載せる入力であり、証明書なしの入力での判定は置いていない。したがって、下の処理系の受理の行は「証明書付きで Lean が受理する形」であり、証明書なしで Lean の実入口が受理するかは確かめていない。処理系の交換の書き出しは今は証明書を載せないので、F-CONN での一致は R50 の義務「解き手の含意の証明書の書き出し」（[obligations.md](../obligations.md) の末尾の表。出どころに本単位を足した）に従う。行の名前は `refinement_domains: set_size_relations_match_lean_entry` の行のラベルである。

| 処理系の受理の行 | Lean の判定 |
|---|---|
| a | 証明書付きで受理（証明書なしは未確認） |
| b | 証明書付きで受理（証明書なしは未確認） |
| b bounds | 証明書付きで受理（証明書なしは未確認） |
| c | 証明書付きで受理（証明書なしは未確認） |
| c lower | 証明書付きで受理（証明書なしは未確認） |
| d | 証明書付きで受理（証明書なしは未確認） |
| d lower | 証明書付きで受理（証明書なしは未確認） |
| d full | 証明書付きで受理（証明書なしは未確認） |
| e | 証明書付きで受理（証明書なしは未確認） |
| e right | 証明書付きで受理（証明書なしは未確認） |
| f | 証明書付きで受理（証明書なしは未確認） |
| g | 証明書付きで受理（証明書なしは未確認） |
| h | 証明書付きで受理（証明書なしは未確認） |
| i | 証明書付きで受理（証明書なしは未確認） |
