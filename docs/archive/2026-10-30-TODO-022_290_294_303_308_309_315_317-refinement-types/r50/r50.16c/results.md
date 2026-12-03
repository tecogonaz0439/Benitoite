# R50.16c の結果

基準 B_WORK は `5a5037f8f7dbd6af8d312731a515745033578f5b`、作業ブランチは `m014/r50.16c` である。群 D の受け入れ `8cfa96f4326542dfc0a6030a11f73c2702348afb` と R50.16b までの入力表を継承した。ビルド前のディスクの空きは 68 GiB であった。 [群 C・D の結果](../results.md) [R50.16b の結果](../r50.16b/results.md)

| 変更したファイル | 内容 |
|---|---|
| [refinement-cases.json](../../../../../crates/benitoite/tests/desugar_export/refinement-cases.json) | O138〜O144 の必須 14 キー、Rust の元ソースと診断位置、Lean の負例の型付き本体、負例の宣言を供給する受理入力 7 件、追加の元ソースの負例 11 件を固定した。必須キーは O124 から合わせて 42 件である。 |
| [compare.py](compare.py) | R50.16 の共通処理で元の書き出し・実入口・消去後のコア・網羅性を照合し、C2/C3 の一巡と At の範囲・保持対象を確かめる。 |
| 本記録 | 局所検査、差と申し送り、再現手順を記録した。 |

## F-CONN の必須 14 キー

各キーは `group=refinements`、`kind=program`、`name=null` とし、表の名前に `-accept` または `-reject` を付けた。元ソースは既存の `refinement_domains.rs` の指定行と同じである。`compare.py compare` で受理 7 件、期待どおりの拒否 7 件、必須キーの欠落・重複・不一致は各 0 件であった。正例の消去後のコアは計 13 定義で一致した。負例は Rust の元ソースと、宣言を供給する入力の表層本体を手書きの本体に差し替えたものを使った。Lean は 7 件とも型検査で終了 1、`type or certificate check failed` を返した。

| 義務 | キーの共通部分 | 受理時の照会とコアの定義数 | Rust の診断と一次位置（UTF-8 バイト） | Lean の拒否位置 |
|---|---|---|---|---|
| O138 | `branch-and-short-circuit-facts` | 2 件、採用 0。3 定義一致 | E0474 [152, 153) | `[0,1,1]` |
| O139 | `named-function-and-lambda-contracts` | 0 件。2 定義一致 | E0474 [245, 248) | `[0,1,1]` |
| O140 | `higher-order-contracts` | 0 件。1 定義一致 | E0474 [158, 159) | `[0,0,1]` |
| O141 | `permission-uses-and-target-membership` | 0 件。2 定義一致 | E0519 [161, 176) | `[0,0,1]` |
| O142 | `nonempty-list-is-usable` | 0 件。1 定義一致 | E0474 [118, 120) | `[0,0,1]` |
| O143 | `same-length-index-is-usable` | 0 件。3 定義一致 | E0474 [289, 294) | `[0,1,1]` |
| O144 | `logic-measure-and-target-membership` | 0 件。1 定義一致 | E0470 [38, 60) | `[0,0,1]` |

## 付随条件

| 義務 | コマンドと結果 |
|---|---|
| O138 | `compare.py compare` の `branch-if`・`branch-or`・`branch-guard-and-constructor` は受理した。guard が真のときに使える正値と `Option.Some` の正値の欄をそれぞれ呼び出しに渡し、網羅性の照合 1 件も一致した。枝を出た後で正値を要求した `branch-facts-do-not-escape` は E0474 [162, 163)、Lean は終了 1、位置 `[0,1,1]`。短絡の真偽と通常の if の照会は下表のとおりである。 |
| O139 | `compare.py compare` の `contract-effects` は受理した。名前付き関数とラムダが同じ正値の引数・結果を持ち、名前付き関数・ラムダ・引数に受ける関数型に潜在効果 `Audit` が残った。混在ラムダのうち `mixed-lambda-bounds` は、束縛位置と呼び出し位置を分けた下表の照会で受理した。群 D で受理した残り 2 変種と既知の長さ付きリストの P1 候補は群 D の記録を引く。 [R50-L.10](../r50-l.10/results.md) [群 D の処置](../r50-d.review-fix/results.md) |
| O140 | `compare.py compare` の `higher-order-result-and-list` は、結果と List 要素の両方に関数を置いて受理した。ラベル違いの `callback-wrong-name` は E0454 [151, 155)、Lean の `[0,1,1]`。余分な潜在効果の `callback-extra-effect` は E0401 [551, 552)、Lean の `[0,2,1]`。両方とも終了 1、型検査で拒否した。スロットを読む map の逆変は必須対と下表の `contravariant-proof` で確認した。 |
| O141 | `compare.py compare` の `at-open-io` と範囲引数の転送は実入口で受理した。必須正例と `at-open-io` の IO 呼び出しは拡大前から `rvar 0` である。At の成功値・引数の順と群 D の逆変の対照は下記のとおりである。 |
| O142 | `compare.py compare` の必須正例は `fromList` の成功値を head と tail の両方へ渡し、網羅性 1 件が一致した。篩付きの別名 `nonempty-alias` は空の腕を持たず、実入口と網羅性 1 件が一致した。`nonempty-tail-may-be-empty` は尾に非空を要求すると E0474 [263, 291)、Lean は終了 1、位置 `[0,0,1]`。 |
| O143 | `compare.py compare` の必須対は同長・異長の二つの List を照合した。`list-at-bare` は受理し、添字を 2 に変えた `list-at-outside` は E0474 [58, 59)、Lean は終了 1、位置 `[0,0,1]`。チェック済み添字から別の List を参照する二例は下記の P1 候補である。独立の `SafeGetEntryExamples` と `CheckedRangeEntryExamples` では、証明書付きの同長と、長さ 0・別の検査で得た List の拒否が通った。元ソースの `same-length-empty-list` は E0474 [279, 281)。括弧付き・入れ子・間接の頭と裸の頭の対照は R50.15 を引く。 [R50.15](../r50.15/results.md#at-の非-top-と証明書の比較) |
| O144 | `compare.py compare` の `finite-logic` では、入れ子の連言から `true` を消した後の述語と `Reference` の不変な型の構造等号を照合した。空篩は同じ入力表の `coverage-empty` を引く。組込み測度と文字列の等号は必須正例で、入れ子測度は必須負例で照合した。`fixed-target-membership` は実入口と網羅性 1 件が一致し、広い対象を狭い対象として返す `broader-target-does-not-narrow` は E0401 [119, 124)、Lean は終了 1、位置 `[0,0,1]`。Rust の診断試験で利用者関数の述語内呼び出し E0469 [93, 102)、一般量化の `forall` E0301 [30, 36)、変数同士の積 E0469 [30, 35) を確かめた。 [R50.16 の空篩の照合](../r50.16/results.md#追加対照) |

### 枝・逆変の C2/C3

`surfaceCheck --write-queries` と `answer_proof_queries` には同じ三文書を渡した。比較の倍率は 10、継承する上限は 100,000 操作である。C2 の入力鍵と三文書の SHA-256、C3 の回・`basis`・照会の SHA-256、および照会と応答の件数を照合した。`--read-answers` で再検査し、下表の正例では `stage=rechecked`、`result.ok=true`、次の照会・棄却された証明書・比較用または本番の上限超過は各 0 件であった。応答は最大 2 回とし、表の正例はいずれも 1 回で確定した。

| 入力 | C2 の位置と前提 | C3 の内訳 |
|---|---|---|
| 必須の短絡 and・`branch-or` | 位置 `[0,1,1,0,0]`。真は番号 1、偽は番号 2。sort は `[boolean,boolean,integer]`。条件の値と左辺の束縛を別のスロットに置き、どちらの前提にも整数スロット 2 の正値を持つ。 | 各 2 件。and は未使用 2、or は未使用 1・未確定 1。初回も実入口で受理した。 |
| `branch-proof` | if の条件位置 `[0,1,1,0]` で真・偽の各 1 件。真の腕の引数 `[0,1,1,0,1,0,1]`、番号 0 は 6 件であり、ゴールは `0 < x`。関係を使う候補の前提に `1 < x` がある。 | 8 件。採用 2・未確定 1・証明なし 5。採用された経路で受理した。 |
| `contravariant-proof` | `[0,0,1,0,0,3]`、番号 0。sort は `[integer,list,integer]`。要素の前提 `v < n` から callback が要求する `v < n + 1` を示す。外側の `n` はスロット 2。 | 6 件。採用 1・未使用 5。 |
| `mixed-lambda-bounds` | `[0,3,1,0,2,3,0]`、番号 0。sort は `[integer,integer]`。`x < n` と `0 <= n`、`n <= 0` から `x < 0` を示す。 | 6 件。採用 1・未使用 5。 |

K07・K15・K17 の位置と前提の割り当てを使った。群 D の開いた範囲での真偽の鍵の移植、逆変の前提欠落、別の範囲の合流の拒否は R50-L.10 と R50.15 の共通対照を引く。 [証明書の鍵](../certificate-keys.md) [R50-L.10](../r50-l.10/results.md#未変換の実-cli-と-c2c3) [R50.15](../r50.15/results.md#at-の非-top-と証明書の比較)

### At の範囲・保持対象

`at-open-io` では `Scope.checkPathInAt` の三引数が `bases=2`、`pattern=1`、`input=0` のスロットを読み、専用核でも同じ引数を保持した。成功腕の `File.readTextIn` と `Scope.pathInValue` は両方ともその腕で束縛した `value` を読む。型の `Scope.PathIn`、専用核の添字、拡大前の `Benitoite.IO.File.readTextIn.ranges`、宣言の `IO.File.Read` の添字はすべて `rvar 0` である。実入口は受理、C2 は 0 件、消去後のコアは 1 定義一致した。局所の `scoped_calls` ではDirect・Request の両方で、At の成功値が保持した対象を読み書きした。IO 側の cwd を替えた場合も同じ対象を使った。固定範囲の A/B を使う At の核の対照も専用核の 1 出現が一致した。

`contravariant-open-range-forward` は、呼び出しの witness と callback 引数型、呼び出し先の範囲実引数に `rvar 0` を保持して受理された。C2 は 0 件であった。群 D の `contravariant-open-range.bnt` は E0519 [357, 393) で拒否された。Lean の対応する `open-range-top-callback` は、転送の第 2 引数だけを Top の `topPath` に替えると終了 1、型検査の位置 `[0,2,1]` で拒否した。照会の入口も終了 1、`incomplete certificate query collection`。6 候補が同じ位置で `type formation failed` を記録し、照会の行は 0 件、C3 は未実施であった。 [群 D の逆変の対照](../r50-d.review-fix/results.md)

### 準備の差と申し送り

`same-length-other-list` と `same-length-checked-projection` は Rust が受理し、Lean の実入口は三文書の準備中に終了 2、`surfaceCheck: property not found: inScope` を返した。報告と照会は得られなかった。2 件を P1 候補として R50.17 に渡す。二例は `Range.indexValues` と `Range.getFrom` を共有する。確認先は `Exchange.StandardBodies.collect` の核の関数の分岐である。標準カタログの `Benitoite.Range.CheckedIndex.values` は取得関数の行であり、標準の核にも同名の項目がある。分岐が取得関数に対して通常関数の `inScope` を読む可能性がある。元の書き出しで準備を成功させる処置は未実施である。

`at-open-io` の追加の `coverageProgramDiff` は終了 2、`range variable outside declaration`。網羅性の比較には不一致 1 件を残した。同じ入力に対する `surfaceCheck` と `desugarDiff` は成功した。開いた範囲の match を網羅性の交換で扱う箇所を R50.17 に渡す。

## 局所検査

Cargo は `CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を付けた。`<unit>` は本記録のディレクトリ、`<tmp>` は専用の一時ディレクトリである。Lean のビルドと単ファイルの検査は `<repo>/formal` で `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を付けた。

```sh
python3 -B -I <unit>/compare.py sources <tmp>/sources
BENITOITE_AT_ENTRY_SOURCES=<tmp>/sources BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export> \
  cargo test -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture
cargo test -p benitoite --test coverage_export refinement_comparison_source_diagnostics -- --nocapture \
  > <tmp>/diagnostics.log 2>&1
python3 -B -I <unit>/compare.py compare <repo>/target/<export>/at-entry <tmp>/comparison \
  <cargo-target>/debug/examples/answer_proof_queries <tmp>/diagnostics.log
```

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test refinement_domains -- o138_ o139_ o140_ o141_ o142_ o143_ o144_` | 0、外側 3.07 秒。`7 passed; 0 failed; 73 filtered out`。 |
| `cargo test -p benitoite --test coverage_export refinement_comparison_source_diagnostics -- --nocapture` | 0。`1 passed; 0 failed; 5 filtered out`、試験実行 4.13 秒。`refinement source rejections: 66`（既存 48 件、この単位 18 件）。 |
| `compare.py sources`、`desugar_export … exports_at_entry_comparison` | 各 0。`Rust comparison sources: 33`。`1 passed; 0 failed; 95 filtered out`、試験実行 4.65 秒。最終の書き出しは Cargo が作った同じ試験実行ファイルを直接起動した。 |
| `compare.py compare` | 1、外側 27.78 秒。`surfaceCheck required: {'matched': 7, 'expectedRejection': 7}`。追加の受理期待 26 件のうち 24 件は一致、P1 候補 2 件。独立の追加拒否 7 件、網羅性の追加比較の不一致 1 件。 |
| `cargo test -p benitoite --test refinement_domains safe_list_access_returns_the_selected_element` | 0、外側 0.31 秒。`1 passed; 0 failed; 79 filtered out`。 |
| `cargo test -p benitoite --test scoped_calls at_value_reads_and_writes_same_target` | 0、外側 1.76 秒。`1 passed; 0 failed; 68 filtered out`。 |
| `BENITOITE_DESUGAR_DIFF_DIR=<repo>/target/<export> cargo test -p benitoite --test desugar_export exports_at_runtime_correspondence -- --nocapture` | 0、外側 0.78 秒。`1 passed; 0 failed; 95 filtered out`。 |
| `python3 -B -I crates/benitoite/tests/desugar_export/check_at.py <repo>/target/<export>/at-runtime --self-test` | 0、外側 0.47 秒。`2 accepted, 22 rejected`、`1 inputs, 1 At occurrences matched`。 |
| `lake build surfaceCheck desugarDiff coverageProgramDiff` | 0、実行 1 秒。`Build completed successfully (2346 jobs).` |
| `lake env lean -M 12288 Benitoite/Release/Refinement/Surface/SafeGetEntryExamples.lean` | 0、実行 140 秒。`(e) 受理（証明書あり）: true`、`(f) 違う長さの拒否: true`。 |
| `lake env lean -M 12288 Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean` | 0、実行 344 秒。`(c 直接) 同じ長さの List の受理: true`、`(c 対照) 長さ0の別の List の拒否: true`。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries --locked` | 0、外側 23.60 秒。`Finished dev profile`。 |
| `cargo build -p benitoite --all-targets` | 0、外側 56.69 秒。`Finished dev profile`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、外側 19.28 秒。`Finished dev profile`。 |
| `cargo fmt --all -- --check` | 0、外側 4.10 秒。出力なし。 |
| `git diff --check 5a5037f8f7dbd6af8d312731a515745033578f5b` | 0、出力なし。 |

既定 lib 全件は未実施（Rust ソースの差分なし）。`runtime::io::http::tests` の 6 件は sandbox の既知の失敗である。件数の根拠は R50.16 の局所実行である。最大常駐量は未取得（局所の割り当てなし）。 [R50.16 の局所検査](../r50.16/results.md#局所検査の再現)

```sh
git diff 5a5037f8f7dbd6af8d312731a515745033578f5b -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff` は終了 0、`grep` は終了 1、該当 0 行であった。

## test-audit の作成時の関門

| 対照 | 守る観測可能な契約 | 捕まえる退行 | 既存試験で届かない境界 | 本番の差し込み口 |
|---|---|---|---|---|
| 必須対と追加の負例 | 鍵と元ソースの診断位置、実入口の判定と拒否位置、消去後のコア | 短絡の偽側の取り違え、ラベルや効果・非空・長さの制約の消失、拒否が型検査に届く前に起きる | 既存の Rust 試験は元ソースの静的判定を守る。この対照は同じ入力を交換の実読者の判定と結ぶ。 | 不要。既存の診断試験、書き出し、実入口を使う。 |
| 枝と逆変の照会 | 真偽の位置と番号、外側の値のスロット、順序付き前提、実際の証明書の採用 | 真偽を同じ鍵で証明する、逆向きの含意を使う、呼び出し側のスロットがラムダの宣言へ入る、必要な証明書の検査が抜ける | 独立の Lean の例は手で与えた型と項を検査する。この対照は Rust の書き出しが作る位置と、同じ文書を読む C2/C3 の一巡を確かめる。 | 不要。既存の `surfaceCheck` と `answer_proof_queries` を使う。 |
| At と範囲付きの IO | At の引数順、保持した値、範囲の添字、拡大前の IO、Top の callback の拒否 | 同型の別の値を IO に渡す、範囲引数を Top にする、対象の同定のために値の位置を落とす | 既存の At の VM 試験は実行結果を守る。この対照は開いた範囲の添字と IO の添字を同じ交換で照合する。 | 不要。既存の At の書き出しと専用核を使う。 |

## 計画との差

- 必須対の期待は単位の表に従った。Rust の一次位置の初稿を 3 件訂正した。O138 はラベルの `x` から実引数の `x`、O141 は呼び出し全体から呼び出し先、O144 は外側の測度全体から引数位置の内側の測度である。診断符号と Lean の拒否位置は変えていない。
- 作業末の work、sandbox の外の試験、別機、F-LOCAL と F-CONN の全比較は未実施（取りまとめの割り当て）。`generate_certificate_scan.py --check` は未実施（生成元の推論・検査の差分 0）。
- 比較の終了 1 の内訳は O143 の P1 候補 2 件と At の網羅性の追加比較 1 件である。実入口の受理・拒否に加算していない。

## 採取資料

再現用の入力と台本は上記のファイルに置いた。実行で生じた資料の大きさと SHA-256 を記録する。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| Rust の領域試験 | 699 | `84ef087e4e76ce03bf5b3ccec35a21d909a13caf456ec396cff2426d3d568700` |
| Rust の診断の初稿 | 6,552 | `12d6dcc5524dba6020658800739f29cfbffc9020527cb549b52ed6165a9eeba4` |
| Rust の診断 | 3,626 | `21c0bf1e3378e615ef2c9633c6808002084abbf2288bce50b4f27fab77a7d836` |
| Rust の書き出し | 206 | `b86df1bec04745a7a226a6d7c8c680c901fbc8aaf4896d4eba74a795d95bc5c9` |
| Rust の同長の List の VM 試験 | 421 | `0026a1fb2c52c42d1eff56fd46742ab23185134cc6362c6bbe82a0e80600950a` |
| Rust の At の IO 試験 | 410 | `e262033c68b8bc76af949318286365b608cc5f563fdfb610a6d057ceb04ea821` |
| At の実行時の書き出し | 425 | `b7953e1b09989a25b6be7f919d4759451b750830283763ccd2637dd76bca09ad` |
| At の実行時の核の比較 | 135 | `426f6b687501037597699d3bd8ff806fcb8d5eea04795faedae06ebb215bb26e` |
| Lean の独立例（SafeGet） | 4,570 | `162fc741922e053fe82eb63042e37e56e8b07f8530a7718109d908f6efa97800` |
| Lean の独立例（CheckedRange） | 5,354 | `4ae293ab6253c40bbfdc1960a29963deca6613c0bb64a2a0d4fa8b6a8eb083e3` |
| 解き手のビルド | 190 | `61157ebfa2c3a86ee0c8b79ed1acd45a7cd70371b9792ab1f18897ec7a956d1d` |
| 全ターゲットのビルド | 192 | `1cda457c5f82351385803967269c60e15e410750166bb3f812a7146b33797bc2` |
| clippy | 190 | `ca53939b8ddd6a4545d58c434a7b26872e38050ba1c43f9083574821471ce44c` |
| fmt | 29 | `e1aee9a701c532d17b281df56ed5755e1fa637158b68fb0aafa0a5ed6f7e3eba` |
| 実入口と対象の局所比較 | 5,970 | `b545f7209ef7243c6e2bf2ca8b445a93b04edf004354faf4338c77bdac4a986f` |
| At の拡大前 IO の記録 | 439 | `e02f7e8b641f1a598161279542cc3a3a716a99a93f1967ab63fbc6e543c8ee14` |
| At の網羅性の比較の標準エラー | 56 | `d5d624f8525541edbeff22d8a5dd783707892f5aa95ba5588f6219fecc42e3a6` |
| Top の callback の照会結果 | 3,242 | `f356585b1805f6206a01d33a3d830dd4b5f10dd1e0d80c9cb36fdff3271362de` |
| 枝の前提の照会 | 9,537 | `0112468514977a8fdb82a507dfc76917fc2b77eac01bd85a997afa8ab278b36a` |
| 枝の前提の応答 | 532,543 | `740f8ab9642a6857259f460cab8eca63ffc8cf4121c9be05740517146d9e9edb` |
| 枝の前提の再検査 | 25,934 | `b53ddad1f18e0e35ac8d7ad4f6406e6e754d5cdda91019e076ee9cb6021c3621` |
| map の逆変の照会 | 6,504 | `ffecf8c018303c45b2184490f5d642005b0ddf83de9aee3ae6ab5df361cd1d1b` |
| map の逆変の応答 | 604,020 | `2ce6aa53469ca3f2df63b2195ef1ade6995db60861b0a360bfa2bd8262e30085` |
| map の逆変の再検査 | 18,708 | `9cbcbbb1eb85e0735e745cf53c158eedf48066f9e9070c90c91ce20c7bbfa238` |
| 混在ラムダの照会 | 7,050 | `3b20e3171dad3a71a2064d40a784ab06b48c99ff75de134b712d37b80fd1f3e7` |
| 混在ラムダの応答 | 782,184 | `a6705c3168ceb066fd9e39f9eaffd2a5d24e6ebe6681494b3cf690395cf9a1c0` |
| 混在ラムダの再検査 | 37,964 | `03f68ec0bdae17f159851b2c42b1e3b0844b7ed9192bfa5649c28a1c5feb892b` |
| `same-length-other-list` のcorpus | 8,035 | `ac611bf11d3c344f23be13b7e2c6636eac65d8eb3775fb7f056591d84aa76ad8` |
| `same-length-other-list` の標準の表 | 27,495 | `75abed9ca9f8be303df84fbd03d6ae74197ac62f887442d71b246c7daf77a3c5` |
| `same-length-other-list` の組込みの表 | 1,699 | `01d2ea2b5fb020958993563b2a0b79e638a62cacdab3d5136ed24ecaf48c3848` |
| `same-length-other-list` の標準エラー | 42 | `dfef1ad6394e3844708da2760410ee04fcc24b3939bcee4e100ce25bd9c1a48f` |
| `same-length-checked-projection` のcorpus | 6,964 | `4b2959c8d1edd14a47e14ebce2eedf7482eb2adf2d391c9d5e6584205d127389` |
| `same-length-checked-projection` の標準の表 | 27,451 | `f44346412f3dca0dd53d5fff44518b168aadea31b22935e89e3a518a10932c5c` |
| `same-length-checked-projection` の組込みの表 | 1,707 | `f5786fbbf23b823eae9c33ab92146a43b0319b8404a28108d1e601c675b5257e` |
| `same-length-checked-projection` の標準エラー | 42 | `dfef1ad6394e3844708da2760410ee04fcc24b3939bcee4e100ce25bd9c1a48f` |

作業木の外の専用の一時ディレクトリと、この単位の書き出し先を削除した。

## 作業末の work（取りまとめ）

基準は `5a5037f8f7dbd6af8d312731a515745033578f5b`（R50.16b）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 5a5037f8f7dbd6af8d312731a515745033578f5b --test desugar_export --test refinement_domains --test coverage_export --test scoped_calls` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 189 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 93 passed（3 ignored）、`refinement_domains` 80 passed、`scoped_calls` 69 passed。失敗 0 |
| 記録 | 生のログ 219,519 バイト、SHA-256 `8e016d8404b873ec96f29baf3e58e4ea41e79507253621af5879cd2990c64097` |

局所比較（`compare.py compare`）の終了 1 は、O143 の P1 候補 2 件と At の網羅性の追加比較の不一致 1 件を数えた結果であり、上の検査には含めない。3 件は R50.17 へ渡す。群 D から渡した開いた範囲を Top の関数へ渡す対照は、O141 で両側の拒否を確かめた。
