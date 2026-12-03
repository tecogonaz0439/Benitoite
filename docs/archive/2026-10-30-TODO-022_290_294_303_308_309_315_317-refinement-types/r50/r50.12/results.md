# R50.12 の結果

基準 B_WORK は `13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40`、作業ブランチは `m014/r50.12` である。変更は本記録の追加のみである。指定された編集範囲外の区間の書き出し器に依存するため、実装は編集範囲の確認待ちである。

## 停止箇所

identity と VM の元位置付きの本文は、いずれも `definitions_recorded(p, &core, true)` から取得する。`Surface::ty_mode` はこの経路で `FnTy::is_dependent()` が真の場合に `outside("dependent function type")` を呼ぶ。その関数は除外理由を記録し、型の位置に `"unit"` を返す。同じ出力を受ける manifest は該当する本文を型付き材料から外し、`source::connect` は `outside` が空であることを要求する。[型の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L1755) [除外理由の記録](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L1357) [manifest の選別](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs#L185) [元位置の照合](../../../../../crates/benitoite/tests/desugar_export/interval/source.rs#L306)

`export/exchange.rs` の区間向けの分岐を外せば、直後の既存の `dependentFn` の経路で依存列を書き出せる。Lean 側には `dependentFn` の復号と、読んだ型を既存の区間用の型へ写す処理がある。この変更案に必要な編集範囲の追加は `export/exchange.rs` である。公開署名、交換の形式、台本の引数は現行の定義を使う。変更後は固定 18 入力の manifest も検査する。基準版では除外 19 定義のうち `outsideDependentFunction` が 17 定義に付き、うち 2 定義には `outsideGeneratedTester` も付く。[型の復号](../../../../../formal/Benitoite/Exchange/Syntax.lean#L120) [区間用の型への写像](../../../../../formal/Benitoite/Interval/SurfaceSyntax.lean#L25)

## 完了条件の結果

| 条件 | 基準版で確認した結果 |
|---|---|
| identity の 30 名を元の追跡鍵で比較し、`outside-dependent.json` を空にする | 未達。`range-identity` の通常解析は 30 名すべて `Prepared`。`outside-dependent.json` は 30 件で、その全名が `correspondence.json` の対象入力の行に現れなかった。 |
| VM の 32 名を元の追跡鍵で比較し、`outside-dependent.json` を空にする | 未達。元と計装後の通常解析はともに 32 名すべて `Prepared`。`range/outside-dependent.json` は 32 件、復帰対象に属する `vm-sites.json` の地点は 0 件、元と計装後の型付き材料はともに 46 定義中 32 定義を除外した。 |
| 元と計装後の標準名を照合する | 基準版の Range 表では元と計装後の宣言 ID が一致した。`checkInteger` は `fn:596`、`value` は `fn:599`。復帰対象の呼出しを元と計装後の両地点で突き合わせる検査は未実施。 |
| 実 CLI の番兵を照合する | 計装済みの対照 `.lower` は終了 0 で、標準出力が `REACH:.lower:2`、`VALUE:0:10:0` の順だった。`.importedAlias` と `.savedResult` を一つずつ呼ぶ対照は元と計装後の双方で終了 0、標準出力は `VALUE:5:5` の 1 行だった。復帰対象の計装地点の到達は未実施。 |

`.lowerValue` の通常解析では、identity の二つの `Call` の `(preorder, node, span)` が `("3", 17, [0, 227, 280])` と `("8", 22, [0, 317, 346])` であった。VM の元ソースでは `("3", 18, [0, 259, 308])` と `("8", 23, [0, 345, 370])` であった。各入力で独立に記録した元の追跡鍵を復帰時の照合に使える。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| identity の `outside-dependent.json` | 1,108 | `8a6b5dd7f7e6a83c1e5e672981376ea4191ca369349e2a773395589966d15c5f` |
| identity の `correspondence.json` | 413,270 | `5e170f676381340eb292e257be1ccc92adca74d8e52ca23bb2514e283928fcef` |
| VM の `range/outside-dependent.json` | 570 | `a74cb1ad62670cfe0e23d4cf7d837eb99bf5d5e534f0c0fbd6d821bd01c97f7b` |
| VM の `range/vm-sites.json` | 13,574 | `08a4d59bfe91521a6763f62ae8f5f2fcbb69d343a5c278b4ccdf373185d24443` |

## 局所検査

`<repo>` で指定の共有 `CARGO_TARGET_DIR`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を設定した。実行はすべて基準版である。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export export_interval_ -- --nocapture` | 0。`test export_interval_identity ... ok`、`test interval::vm::export_interval_vm ... ok`、`test interval::export_interval_range ... ok`、`test export_interval_manifest ... ok`。`4 passed; 0 failed; 0 ignored; 0 measured; 86 filtered out; finished in 12.17s`。VM の地点数は算術 80、Range 25、シフト 108。 |
| `python3 -I -` による区間の出力の照合 | `outside-dependent.json` の名前を、同じ入力の `interval-observations.json` の `bodies[].definition`、identity の `correspondence.json` の `name`、VM の `vm-sites.json` の `sites[].key[0]` と照合した。出力は `identity: outside-dependent=30, observed Prepared=30, compared restored names=0`、`VM: outside-dependent=32, observed Prepared=32, compared restored names=0`、`VM instrumented: outside-dependent=32, observed Prepared=32`。 |
| `benitoite run --diagnostics=json --allow-effects=Console.Write <tmp>/range.bnt` | 一時ファイルの末尾へ対照ごとの `main` を追加し、各実行が終了 0 で、上記の標準出力と完全一致することを確認した。`.lower` の `main` は `Result.Ok` の三欄を出力し、別名と保存済み Result の `main` は `VALUE:${importedAlias()}:${savedResult()}` を出力した。 |
| `cargo build -p benitoite --all-targets` | 0。`Finished dev profile [unoptimized + debuginfo] target(s) in 53.76s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。`Finished dev profile [unoptimized + debuginfo] target(s) in 18.74s`。 |
| `cargo fmt --all -- --check` | 0。出力なし。 |

`cargo test -p benitoite --lib` は未実施。Rust を変更していないため、sandbox の既知の失敗に当たる `runtime::io::http::tests` の 6 件は再計数していない。新規・変更の試験は 0 件で、test-audit の作成時の関門の記録対象はない。作業末の work、sandbox 外の試験、別機、全比較、独立レビューは未実施である。

## Rust 本体の差分

```sh
git diff 13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

該当 0 行。`grep` は終了 1 で出力なし。`git diff --check 13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40` は終了 0 で出力なし。

## 計画との差と申し送り

計画の編集範囲では、元の型を保持したまま対象を比較へ戻す条件を満たせなかった。群 C から R50.13 に引き渡した Surface の版差（Rust 17、Lean 18）は既知のままである。Lean の実読者による受理・拒否は未実施で、今回の観測は P1 候補に数えない。

| 残る作業 | 検査と受け入れ | 見込み |
|---|---|---|
| 共有の書き出しを編集範囲に加え、既存の `dependentFn` の書き出しで復帰する | identity の 30 名と VM の 32 名を元の追跡鍵と照合する。双方で除外 0 件を確認する。固定 18 入力の manifest で理由の減少と残る理由を照合する。 | 計画では単位全体で能動 35〜50 分。停止後の見込みは未計測。 |
| 計装前後の照合と局所検査 | 標準名、元と計装後の地点、実 CLI の番兵を照合し、対象試験、全ターゲットのビルド、clippy、fmt、既定 lib 全件を実行する。 | 不明 |
| 取りまとめ | 作業末の work、後続単位の後に区間の読者を含む全比較、群 D の独立レビューと処置の確認。 | 不明 |

## 統合試験の旧期待の更新

取りまとめの追加指定に従い、[desugar_export.rs の `export_refined_positions_are_covered`](../../../../../crates/benitoite/tests/desugar_export.rs#L2389) を更新した。固定入力の全 8 定義を照合し、各 `outside` は空配列であることを要求する。`.localResult`、`.nonvalueResult`、`.first`、`.mapped` はそれぞれの呼出しの頭を指定し、位置のノードとバイト範囲、`dependentFn` の引数名と結果の述語を照合する。バイト範囲の期待は固定の Benitoite ソース、型の期待は Lean の `localJson`、`headJson`、`mapJson` に基づく。従来の篩型の位置の検査と、受理・拒否の固定例は継続して実行した。

| 試験 | 守る契約 | 捕まえる退行 | 既存の検査で届かなかった理由 | 本番への追加 |
|---|---|---|---|---|
| `export_refined_positions_are_covered` | 四つの指定位置で元位置付きの依存する関数型を保持する。 | 除外だけを空にして頭を欠落させる、別の位置を記録する、先行引数を読む述語を消す。 | 旧試験は四つの定義を除外することを要求していた。identity と VM は `Range.value` を対象とし、この試験は利用者定義・組込み・標準の多相関数も含む。 | なし。 |

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export -- --nocapture` | 0。`test export_refined_positions_are_covered ... ok`。`87 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 26.29s`。identity は 30 名、VM は Range の 96 地点・32 名を照合した。 |
| `cargo clippy -p benitoite --test desugar_export -- -D warnings` | 0。`Finished dev profile [unoptimized + debuginfo] target(s) in 2.50s`。 |
| `cargo fmt --all -- --check` | 0。出力なし。 |
| `python3 -I -B <tmp>/r50-12-vm-witness.py <identity-export> <vm-export>/range <target>/debug/benitoite` | 0。全件試験が出した材料で、identity 30 名・VM 32 名の除外 0 件を再確認した。標準呼出し 81 地点と実 CLI の 64 実行も一致した。 |

この更新で、前節の `desugar_export` 全件の失敗を解消した。作業末の work は取りまとめが実施する。区間の埋込み Surface の版差は R50.13 への引き渡しである。

## 再開後の変更

基準とブランチは初回と同じである。取りまとめの追加指定に従い、元位置付きの書き出しにも既存の `dependentFn` を使った。

| 変更箇所 | 変更 |
|---|---|
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L1755) | 元位置を記録する場合の依存する関数型の除外を外した。先行の引数を含む依存列は従来の `telescope` で書き出す。 |
| [interval.rs](../../../../../crates/benitoite/tests/desugar_export/interval.rs) | identity で固定の 30 名を元順に照合する。固定 18 入力の manifest では残る除外 4 件を元名と理由で照合し、以前に依存だけで除外した 15 定義の名前を確かめる。 |
| [interval/source.rs](../../../../../crates/benitoite/tests/desugar_export/interval/source.rs#L506) | 対象定義ごとに `Prepared`、`Range.value` の一意な標準呼出しの元キー、呼出しと頭の位置の取得、篩付きの結果を持つ `dependentFn` を検査する。 |
| [interval/vm.rs](../../../../../crates/benitoite/tests/desugar_export/interval/vm.rs#L99) | 旧除外名 30 件と追加 2 件を元順に照合し、既存の計装を各定義へ適用する。 |

`outside-dependent.json` の空配列は、全定義が `source::connect` の空の `outside` の検査を通り、固定の元名が全件取得された後に書く。交換の欄、版、公開署名、台本の引数は現行の定義を使った。

### 完了条件

| 条件 | 再開後の結果 |
|---|---|
| identity の 30 名と元の追跡鍵 | `outside-dependent.json` は空。30 名が通常観測 `Prepared`、`correspondence.json`、型付き材料、`reader-corpus.json` に揃った。`.lowerValue` の 2 呼出しは再開前に記録した `(preorder, node, span)` と一致した。 |
| VM の 32 名と元・計装後の地点 | `range/outside-dependent.json` は空。元と計装後の材料はいずれも 46 定義で、32 名全件に計装地点がある。96 地点すべてで元の式・位置と計装後の位置・別番号を照合した。既存の `normalize` で計装の束縛と標識を除いた 46 本体が元と一致した。 |
| 元と計装後の標準名 | 標準表は全体が一致した。81 の標準呼出しで、元と計装後の対応表の宣言 ID と頭の式が一致した。`Range.checkInteger` は `fn:596`、`Range.value` は `fn:599` であった。 |
| 復帰対象の実 CLI の標識 | 32 名それぞれの元と計装後を計 64 回実行した。60 回で終了 0 と固定の値、4 回で終了 1 と `R0102` の対象加算の位置が期待と一致した。計装後の全実行で標識列を照合した。 |
| 固定 18 入力の manifest | `outsideDependentFunction` と外部型の除外は 0 件。残る 4 件は範囲変数 2 件と生成した判定関数 2 件である。依存する関数型だけで除外していた 15 定義が、4 入力の `interval-material.json` に本文と型表を持つことを確認した。 |

実 CLI は `benitoite run --diagnostics=json --allow-effects=Console.Write <tmp>/range.bnt` を使った。値と到達順は既存の `range-expectations.json`、`interval_range_vm.py` の `specifications` と `evaluation`、および観察専用の欄と別個体の呼出しの固定値から取った。照合用に元のマーカーを `interval_vm_compare.py` の `connect_sites` で計装後の式へ結び直した。Lean の評価はこの実 CLI の照合に含まない。

```text
identity: outside-dependent=0, acquired=30, material=30, reader-corpus=30
VM: outside-dependent=0, restored=32, original/marked definitions=46/46, sites=96, standard sites=81, names={'check': 'fn:596', 'value': 'fn:599'}
importedAlias instrumented: exit=0 output=['REACH:.importedAlias:3', 'REACH:.importedAlias:8', 'VALUE:5'] errors=[]
savedResult instrumented: exit=0 output=['REACH:.savedResult:1', 'REACH:.savedResult:9', 'VALUE:5'] errors=[]
incrementOverflow instrumented: exit=1 output=['REACH:.incrementOverflow:3', 'REACH:.incrementOverflow:9', 'REACH:.incrementOverflow:8'] errors=['R0102']
CLI: restored=32, runs=64, expected success=60, expected overflow=4
```

### 試験の作成時の関門

新しい試験の入口は加えず、既存の各書き出し試験の確認を変更した。

| 試験 | 守る契約 | 捕まえる退行 | 既存の検査で届かなかった理由 | 本番への追加 |
|---|---|---|---|---|
| `export_interval_identity` | 固定の 30 名を元番号・NodeId・span で照合し、標準の射影の頭に依存型を保持する。 | 除外行だけを消す、標準名を見失う、頭を `unit` にする、観測を欠く。 | 旧試験は対象を `connect` の手前で除外していた。 | なし。 |
| `interval::vm::export_interval_vm` | 固定の 32 名を観測し、元の標準の呼出しを計装へ渡す。 | 別名または保存済み Result の射影を対象から落とす。 | 旧試験は両方の射影を除外しても成功していた。 | なし。 |
| `export_interval_manifest` | 固定 18 入力の元定義を保ち、残る理由と元名を照合する。 | 依存による除外の再導入、既存の理由の消失、復帰対象の定義名の欠落。 | 旧試験は依存による除外を期待していた。 | なし。 |

### 再開後の局所検査

Rust の各コマンドに再開前と同じ環境変数を設定した。除外分岐だけを外した途中の `cargo test -p benitoite --test desugar_export export_interval_ -- --nocapture` は 1 件成功、3 件失敗だった。identity と VM は除外の実績 `[]` が旧期待の 30 名と 32 名に一致せず、manifest は実績 4 件が旧期待 19 件に一致しなかった。復帰と残る除外をそれぞれ検査する期待へ更新した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity --nocapture` | 0。`Interval identity: 30 restored Range definitions`。`1 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 9.30s`。 |
| `cargo test -p benitoite --test desugar_export -- --exact interval::vm::export_interval_vm --nocapture` | 0。`VM interval export (range): 96 operations, 32 restored Range definitions`。`1 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 5.98s`。 |
| `cargo test -p benitoite --test desugar_export -- --nocapture` | 101。`86 passed; 1 failed; 3 ignored; 0 measured; 0 filtered out; finished in 23.60s`。`export_interval_identity`、`interval::vm::export_interval_vm`、`export_interval_manifest` は成功。`export_refined_positions_are_covered` は `.localResult` の `outside` が `[]`、期待が `["dependent function type"]` で失敗した。 |
| `cargo build -p benitoite --all-targets` | 0。`Finished dev profile [unoptimized + debuginfo] target(s) in 42.50s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。`Finished dev profile [unoptimized + debuginfo] target(s) in 16.70s`。 |
| `cargo fmt --all -- --check` | 0。出力なし。 |
| `cargo test -p benitoite --lib` | 101。`2132 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out; finished in 110.78s`。6 件は `runtime::io::http::tests` の sandbox の既知の失敗で、すべて `Operation not permitted`（OS エラー 1）だった。 |
| `cargo test -p benitoite --lib exchange_tests` | 0。`13 passed; 0 failed; 1 ignored; 0 measured; 2158 filtered out; finished in 2.45s`。 |
| `python3 -I -B <tmp>/r50-12-vm-witness.py <identity-export> <vm-export>/range <target>/debug/benitoite` | 0。元の追跡鍵、元と計装後の宣言名、計装位置、実 CLI の標識・値・失敗位置を上記のとおり照合した。生の出力は 6,582 バイト、SHA-256 `1a6717720f0de74a30baf57f6571c0509e3bd7ea0348554910538b2df4af2367`。 |

指定の `git diff … -- crates/benitoite/src | grep -E …` は再開後も該当 0 行（`grep` 終了 1）。`git diff --check` は終了 0。Lean 側の変更はなく、照会の走査の再生成検査は未実施である。作業末の work、sandbox 外の試験、別機、Lean の実読者を使う全比較、群 D の独立レビューは未実施である。

### 申し送り

範囲外の [desugar_export.rs](../../../../../crates/benitoite/tests/desugar_export.rs#L2434) の `export_refined_positions_are_covered` が、`.localResult`、`.nonvalueResult`、`.first`、`.mapped` の旧除外を期待する。該当試験を編集範囲に加え、4 定義の依存する呼出しの頭と元位置、全定義の `outside=[]` を検査するよう更新すれば、全件を再検査できる。旧除外を要求する箇所は追加の編集指定を待っている。区間の埋込み Surface の版差は R50.13 へ引き渡す。

| 残る作業 | 検査と受け入れ | 見込み |
|---|---|---|
| 旧除外を期待する統合試験の更新 | 追加指定の後、該当試験と `desugar_export` 全件を再検査する。 | 編集時間は未計測。今回の全件実行は 23.60 秒。 |
| 取りまとめ | 作業末の work、後続単位の後に区間の読者を含む全比較、群 D の独立レビューと処置の確認。 | 不明 |

## 作業末の work（取りまとめ）

基準は `13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40`（群 C の受け入れ）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 13e4be4ae6213dfbbb8c1bd5cb4f85d577836d40 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 170 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `87 passed; 0 failed; 3 ignored` |
| 記録 | 生のログ 208,746 バイト、SHA-256 `c0ed456156764ec0500a552962589092038f3bb75be07d9800cda196f41ee96d` |

取りまとめの判断で、編集範囲に `exchange.rs` と `desugar_export.rs` の `export_refined_positions_are_covered` を加えた（依存の一時除外を全件戻す目的から、期待は除外 0 件）。独立のレビューは群 D のレビューで行う。
