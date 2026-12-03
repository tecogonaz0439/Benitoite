# K10.03 応答器と六入口の読み手

基準は `d168f593608039c159f023fe8e8284d0a94dad3d`、枝は `m014/k10.03` である。応答器と台本の corpus を版 20 にそろえた。Lean の定義・証明・カタログ、言語の受理と拒否、診断の符号と主位置、公開 CLI は変更していない。以下の「六入口」は、脱糖・組み込み・独立網羅性・プログラム網羅性・単独表層・一括表層の六つを指す。局所で確認したのは、Rust の応答、Python による準備と再読、独立入力の移行である。Lean の実行ファイルを使う六入口の照合は別機へ渡す。

## 変更と署名

| 署名 | 変更と照合した境界 |
|---|---|
| S08 | `crates/benitoite/tests/desugar_export/proof_queries.rs` の `body_limits(input: &Value, stdlib: &Value, catalog: &Value) -> Result<BodyLimits, String>` と `Bundle::read` の署名を維持した。三文書の SHA-256 を照合して corpus 20・両表 10 を読む。実効値の欄がない場合、属性と不一致の場合、空の鍵、重複、宣言した型クラスと異なるメソッドは拒否する。関数と実装メソッドは文書から正規化した本体位置で引き、隣の本体や呼出し先から上限を取らない。 |
| S08 | `productionLimit` を選択済みの値、独立入力の継承値、固定表の値のいずれかと照合する。`comparisonLimit` はその値に比較倍率を一度掛け、u64 最大で止める。固定標準本体は 40,960 と倍率 1。旧来の標準実装 `CheckInput.standardImpls` は固定表から追加された本体には数えず、従来どおり継承する。 |
| S09 | `scripts/check/formal_plan.py` の版表、生成直後の検査、束の準備、照会発行と再読を更新した。版 20 の手書き入力は由来を明示した入口で読み、型検査を経た利用者本体の `null` と区別する。計画版 2、部分・合成・ルート manifest の欄、`prepare`・`run`・`merge`・`verify` の引数と報告の形は維持した。Python は発行と再読で同じ倍率の検査を行う。正規化したメソッドの所有者と上限の照合は応答器が行う。 |
| S09 | `crates/benitoite/tests/desugar_export/` の `check_named.py`・`check_at.py`・`interval/prepare-range.py`、二つの manifest、`scripts/check/test_policy.py` の版を更新した。独立入力を読む `formal/tests/` の Python・JSON とその説明だけを更新した。 |

応答器では、関数の位置は表層の利用者関数に続けて、束から選ばれた標準関数を列挙して決める。実装の位置は利用者実装、束から補った実装、旧来の標準実装の順とする。型クラスを補う順序はカタログから取り、メソッド名を正規名へ写した上で宣言したクラスのメソッドかを照合する。根拠は Lean の `StandardDocument.materialize`、`CheckInput.canonicalSource` と `addBundledBodies`、`StandardBodies.collect`、`Materials.input`、`CertificateScan.collectWith` である。核で供給する関数の鍵は `StandardModelDeclarations.lean` の `Body.key` から読む。この有限列が読めない場合は準備の誤りとし、束に入るかどうかを推測しない。

照会で検査する位置は本体を識別する接頭部である。選択された入口の外、存在しない本体、違うメソッド所有者を拒否する。ルート以下の式の位置と、前提・目標・ソートが Lean の再計算と一致することは、従来どおり証明書の読み戻しで検査する。応答の鍵は `path`・`index`・`candidate` である。候補名だけ、または照会の配列の順だけで照合しない。

## 読み手と版の対応

番号は [K10-L.01 の棚卸し](../k10-l.01/results.md#読み手の入口) に対応する。版の条件と件数を別に数え、旧版拒否の負例、名前空間の `V19`、別形式の版、過去の記録は現行の版 19 の受理に数えていない。

| 棚卸し | 読み手または準備 | 旧 → 新と件数 |
|---|---|---|
| 1–9 | Lean の corpus 本文・ヘッダ、標準表、脱糖・組み込み・単独および一括の表層 | 群 A のまま。corpus の版判定 2 箇所が 20。四つの実行入口は共有の `readInputs` を使う。表 10 は不変。 |
| 10–12、33 | 独立網羅性、プログラム網羅性、独立区間 | 変更 0。網羅性 8/9、区間 2、埋め込み表層 18、走査 1。 |
| 13–19 | 標準採取資料と Lean の対照、標準準備・固定証明書の読者 | 変更 0。版なし資料の契約は維持。版付きの Lean の例は群 A の状態である。標準準備が読む `named-exchange`、固定証明書の検査が読む生成入力だけが下記の版切替の対象。 |
| 20–26 | `named`・`batch2`〜`batch5`・`extensible`・`try` の試験 | 共有版表の corpus 1 欄を 19 → 20。七つの入口用の束が同じ版表を使う。named の旧版拒否の対照には 17・18・19 を加えた。 |
| 27–31 | 範囲・幅・照会・再検査・レコード射影・Rust が書き出す範囲と受理の対照 | 範囲の独立版 1、範囲拒否の writer と実出力照合の 2、幅の版表 1、照会 writer 1、範囲ソースの版照合 1 を 19 → 20。既存の共有 reader を経る入口では版の直書きはない。 |
| 32 | `p1_scope.py`・`test_named_final.py` | 選別・再読の共通処理は変更せず、named final の corpus writer・版表・経路表の期待 3 箇所を 19 → 20。 |
| 34–35 | `formal_plan.py`・`test_policy.py` | 計画の corpus 版表 1、台本が作る既存の固定入力と経路の期待 3、検査方針の固定版表 3 を 19 → 20。新しい対照では 19 を拒否する。 |
| 36 | Rust の共通 writer と `answer_proof_queries` | writer の 20 は .02 のまま。応答器の版判定 1 と深い corpus の試験入力 1 を 19 → 20。 |
| .02 の申し送り | `check_named.py`・`check_at.py`・`interval/prepare-range.py` と manifest | 幅の版照合 1、At の版照合 2、区間用の準備の版照合 1 を 19 → 20。named の報告文と区間用の版の誤りの文も更新した。交換 manifest の版 1 欄と routing manifest の 1,832 行を更新し、版以外の値は変えていない。 |

作業木の Rust・Python・Lean・JSON・シェルを `git grep` で調べた。現行の比較で corpus 19 を受理する条件は残していない。未使用の旧版記録を新版の期待へ書き換えていない。具体的には、batch3/batch4 の manifest の版 17 は旧い採取の記録である。try の別ファイル `corpus.json` は版 17 の lib の独立例であり、六入口の試験は `corpus20.json` を読む。診断の E0519、定義件数 19、証明書の path に現れる 19 は交換の版ではない。

## 独立入力と生成入力

| 独立資料 | corpus 文書 / 入力 | 上限欄の付与 |
|---|---:|---|
| `formal/tests/named-exchange/corpus.json` | 1 / 2 | 17 本体に明示の `null` |
| `batch2-exchange/corpus.json` | 1 / 1 | 7 本体に明示の `null` |
| `batch3-exchange/corpus.json` | 1 / 1 | 11 本体に明示の `null` |
| `batch4-exchange/corpus.json` | 1 / 1 | 48 本体に明示の `null` |
| `batch5-exchange/corpus.json` | 1 / 1 | 29 本体に明示の `null` |
| `extensible-exchange/corpus.json` | 1 / 1 | 6 本体に明示の `null` |
| `try-exchange/corpus19.json` → `corpus20.json` | 1 / 1 | 11 本体に明示の `null` |
| `test_range_exchange.py`・`test_range_rejections.py` | 2 / 18 | 範囲の正負 14 本体、拒否の独立対照 26 本体に明示の `null` |
| `width-exchange.json`・`test_width_exchange.py` | 1 / 1 | 40 本体に明示の `null` |
| `certificate_scan_inputs.py` | 1 / 18 | 22 本体に明示の `null`、属性付きの 4 本体は従来の属性値 17 が 1 件、73 が 3 件 |
| 派生する固定例 | 追加文書なし | `test_named_exchange.py` のエフェクト順の関数と `test_extensible_exchange.py` の上位辞書の単位、各 1 本体に明示の `null` |
| Rust が JSON を組み立てる独立例 | 2 / 2 | `named-types` と `named-static-calls` の 4 本体は .02 で明示の `null`。準備・発行・再読の三段で、固定の入力一覧から独立入力と指定する。 |

固定 JSON の七つの文書は、版を戻して追加欄を消すと基準版の JSON と全欄で一致した。独立の照会で明示属性も `null` にすると、元の予算と証明書の結果が変わる。そこで属性付きの 4 本体は `header.proofSteps` を残し、追加欄だけを同じ値にした。明示属性を持たない独立入力の既存の期待は変更していない。batch5 の生成出力と独立入力の比較では、前者の実効値が 100,000、後者が `null` であることを別々に確認してから、それ以外の欄の全体を照合する。

.02 の局所出力の再読では、型検査を経た 140 文書・227 入力の利用者関数 786 本体、実装メソッド 48 本体で正の実効値を確認した。上位辞書の 38 単位は `null` であった。別に数えた独立 2 文書・2 入力は 4 本体とも `null` であった。この照合は表現と分類の確認であり、由来から期待値を計算する S10 の独立照合ではない。

## 原子の符号

[Lean の `Refinement.Atom.code`](../../../../../formal/Benitoite/Release/Refinement/AtomOrder.lean) と [Rust の `atom_order.rs`](../../../../../crates/benitoite/tests/desugar_export/atom_order.rs) を照合した。旧の原子へ戻せる場合は `2 * Release.Atom.code old`、戻せない場合は `2 * Refinement.code atom + 1` である。Rust の `Code` の分岐は同じ偶奇を付け、原子内の対にはまだ `RangeIx.code` の偶奇を付けていない添字の符号を使う。Python の任意精度整数で `natPair` と文字列、パターン、原子の式を固定例に当て直した。小さい方から絶対パス、secrets、端点、root 起点付きパス、tmp 起点付きパスの順であり、符号の偶奇は順に偶・奇・偶・奇・奇であった。固定の別名対照と `exports_effect_atoms_in_lean_code_order` は統合試験で成功した。符号の実装は変更していない。

## 作成時の関門と省略の確認

| 試験の境界 | 守る観測と失敗する退行 | 既存の試験で届かない理由・差し込み口 |
|---|---|---|
| Rust 応答器の文書の入出力 | 同じ文脈での再生と証明書の鍵、通常倍率 10、存在しない本体、選択された入口と違う所有者、別の型クラスのメソッド、両上限の細工、文書の SHA-256、旧版と上限欄の欠落を区別する。 | 既存の深さ・複数行・解き手の試験は、同名の別実装や選択済みの値を区別しない。既存の `answer` を使い、公開 API や試験専用の引数は追加していない。 |
| Rust 応答器の固定標準 | 固定関数と固定実装は 40,960・倍率 1、旧来の標準実装は継承。核で供給する関数を表層本体として数える、固定本体に倍率 10 を掛ける、実装の列を付帯表の順で引く退行を捕まえる。 | 以前の試験に標準本体を追加した正規名の入口がなかった。同じ応答器の入口と実カタログを使う。 |
| Python の束の準備と照会の読み戻し | 版 19、生成 corpus の `null`・欠落・属性との不一致、通常本体と固定本体の誤った倍率、両上限を同時に変えた照会を拒否する。独立入力の明示 `null` と上位辞書は拒否しない。 | 既存の発行・読み戻しの試験は応答の履歴と上限の倍率を照合していたが、生成 corpus の本体の上限を読まなかった。Rust 側には入力の由来の欄がないため、この区別は束を作る側で検査する。 |

変更前の Rust で先に追加した正例は版 19 の照合により終了 101 となった。基準の実装に版 20 の読取りだけを入れた対照でも、選択済みメソッドの正例は `productionLimit differs`、固定標準の正例は `unknown query entry target` で失敗した。既存の 16 件は成功した。既存の深い corpus の対照は、入力の欄を追加して存続させた。テストを削除していない。

変更箇所に `unwrap_or`、`filter_map`、`continue`、無条件の `=> true` はない。アクセサと `outOfScope` は scope の排他的な形を照合する。上位辞書の単位は所有者と `null` を照合する。これらは証明を発行する本体ではない。標準のアクセサと核で供給する関数も、存在と分類を確かめてから表層本体の位置には数えない。束の依存関係を再訪した場合は同じ正規鍵を二重には列挙しない。認識できない本体、矛盾する所有者、誤った上限はエラーにし、応答できた行だけを採用しない。Rust の変更外にある操作件数の飽和、応答要約の欄の選択、証明探索を分割する箇所は以前のままである。

応答器の本体は 625 行追加・156 行削除、同じファイルの試験は 160 行追加・2 行削除である（関数の移動を含む差分）。これは製品クレートの API や実行系への追加ではない。台本の段、独立入力の期待、版付きの報告の欄を削除していない。

## 局所の検査

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0` で起動した。時間は外側の時間である。正式な最大常駐量の採取はこの作業の割り当て外であり、未取得である。

| コマンドまたは対象 | 終了・外側時間 | 結果 |
|---|---|---|
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` の新規正例（最初の基準） | 101、27.9 秒 | corpus 20 を版 19 の読者が拒否。 |
| 同じ example の全件（基準に版 20 の読取りだけを適用し、新しい試験を入れた対照） | Cargo 101、25.2 秒 | 16 件成功、意図した 2 件失敗。応答器の実装を戻してから後の検査を実行した。 |
| 同じ example の全件（最終差分） | 0、26.3 秒 | 18 件成功。独立の継承、選択済みの値、固定標準の関数と実装、旧来の標準実装を区別した。 |
| `cargo test -p benitoite --lib proof_steps` | 0、40.4 秒 | 16 件成功。低水準、入口と依存、実装メソッド、再推論、報告を含む。 |
| `cargo test -p benitoite --test desugar_export` | 0、46.1 秒 | 110 件成功、既存の ignore 4 件。R60.F1/F1b の固定対照を含む。 |
| `cargo build -p benitoite --all-targets` と `cargo clippy -p benitoite --all-targets -- -D warnings` | ともに 0、初回 26.4 秒と 19.7 秒 | 最終差分でも再実行して成功。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` と `cargo clippy -p benitoite --features formal-exchange --example answer_proof_queries -- -D warnings` | ともに 0、0.8 秒と 8.7 秒 | 既定の全ターゲットには含まれない応答器の実行ファイルと警告を別に検査した。 |
| `cargo fmt --all -- --check` | 0、4.3 秒 | 整形の差なし。 |
| `python3 -I scripts/check/formal_plan.py --self-test` | 初回 1、0.2 秒 | `-I` が台本のディレクトリを import から外すため補助を読めなかった。隔離時だけ同じディレクトリを明示して再実行した。 |
| 同じ自己検査（再実行、最終の試行は `-I -B`） | 2、4.1 秒 | 段 92 の照合、合成の拒否対照 48、corpus/上限 7 変異、照会の通常回と負例の一部を通過。タイムアウト試験では RSS 監視が `ps` を起動できず、台本が `timeout exit lost` と報告した。別実行の子の記録で `Operation not permitted: 'ps'` を確認した。監視も期待も変更していない。 |
| `formal_plan.py` の局所関数を `python3 -I -B` で直接実行 | 0、2.1 秒 | `_test_generated_limit_exchange`、`_test_comparison_stops`、`_test_reuse`、`_test_reuse_units`、`_test_program_scope`、`_test_program_surface_counts`、`_test_external_replay_gate`、`_test_publish_surface_reports` が成功。再利用の細工 10 件を拒否し、再読用の参照 16 件を開いた。 |
| `python3 -B formal/tests/test_named_final.py` | 0、2.2 秒 | 8 件成功。束の生成、版と経路の照合、同じ報告の読み戻しを確認。 |
| `python3 -I -B scripts/check/formal_proof_compare.py --self-test` | 0、0.3 秒 | 採らない候補の停止、証明の消失、停止理由と証明書を区別した。 |
| `python3 -I -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 0、0.1 秒 | 正例 2 件、拒否 22 件。Lean を起動する At の照合とは別である。 |
| `python3 -B crates/benitoite/tests/desugar_export/interval/prepare-range.py <入力> --save-dir <出力>` | 0、0.05 秒 | 版 20 の実出力から 15 例・65 定義の元表層と節点番号の対応を保存した。 |
| `python3 -I -B formal/tests/test_range_rejections.py --freeze <出力>`、batch5 の `check_rust` の発行前部分 | 0、0.2 秒と 0.1 秒 | 拒否の独立文書を作成。batch5 は 25 定義の実出力と独立の表層・コアの照合を終えてから、未配置の `desugarDiff` の起動に達した。 |
| `<tmp>/target/debug/examples/answer_proof_queries` への実ファイルの入力 | 正例 7 件は終了 0、各負例は終了 1、計 2.4 秒 | 実書き出し 3 件、Rust の手書き 1 件、独立 JSON 3 件。同じ鍵の応答と SHA-256 を確認し、両上限を比率ごと細工した 7 件では書きかけの応答ファイルが残らなかった。 |
| corpus 版、独立 fixture、原子の符号の読み合わせ、`git diff --check` | 0 | 固定 7 文書、経路表 1,832 行の版以外を基準と照合。Python の変更ファイル 19 件は構文解析できた。 |

通信が必要な試験は、以上の実行対象になかった。実行した Rust 試験には、ネットワークを理由に計上から外した件はない。既定 lib 全件、作業末の work、および Lean の実行は局所検査の内数ではない。

局所結果の対象は、基準に対する `crates/`・`scripts/`・`formal/` の作業木差分である。追跡済み差分の `git diff --binary HEAD -- crates scripts formal` の SHA-256 は `3fc05185b8a28e054c86d8a9b1b6fa024927d263b327871a2e518970d70a2980`。新しい試験入力 `formal/tests/try-exchange/corpus20.json` は 140,471 bytes、SHA-256 は `a3f5377ffa91c8c11cc52f90d9bbb29a1d0fd98b7cd01ad15269eee4fe158544`。結果の文書自身は差分の指紋に含めない。

## 計画との差と申し送り

群 B 前半の作業末の実績と F-LOCAL の残りは [群 B のレビューの処置](../k10.b-fix/results.md) を参照する。

変更範囲の追加は、目録で指名された独立入力の Python と JSON、.02 の申し送りにある At・区間準備・検査方針の読者、版を記す fixture の説明である。版が同じでも Rust が型検査した本体と Rust が手で組み立てた独立本体を混ぜないよう、準備・発行・再読で二つの独立ステムを同じ一覧から引く。Lean の定義や交換の欄を追加しない。H26 の原子符号と局所の対照、H32 の応答の鍵の局所対照を記録した。H26 の比較入力の全体照合、H32 の Lean での再検査と最終の確認は後の段で行う。

この環境には `formal/.lake/build/bin` の六つの実行ファイルがなかった。取得や再ビルドは行わず、次表の局所の実行を取りまとめへ渡す。以下の `L` は `formal/.lake/build/bin`、`D` は対象の書き出し先、`O` は新しい報告先、`T` は比較用の Cargo の出力先を表す。

| 残る手順 | mpgz690edgew でのコマンドと期待 | 見込み |
|---|---|---|
| 六入口の独立交換 | `python3 -I formal/tests/test_named_exchange.py`、同じく `test_extensible_exchange.py`、`test_try_exchange.py`、`test_range_exchange.py --output "$O/range"`。batch2〜4 は各 `python3 -B formal/tests/test_batchN_exchange.py`、batch5 は同様に `--rust-dir "$D/batch5"`。固定の受理、拒否の終了状態・位置、期待コア、件数を維持する。named の六入口の主対照は脱糖 18、一括表層 17、両網羅性 2 件ずつであり、旧版の負例は終了 2。 | 少数試行を 10 分以内の目安とする。各入口の全対照の所要は未測定。 |
| 幅、At と範囲 | `python3 -B scripts/check/formal_plan.py _width "$O/width"`、`python3 -B crates/benitoite/tests/desugar_export/check_at.py "$D/at-entry" --self-test` と同台本の `"$D/at-runtime"`。範囲の拒否は `python3 -B formal/tests/test_range_rejections.py --exports "$D/range-sources" --output "$O/range-rejections"`。幅 40 本体、At の対応、従来の拒否の符号・主位置・終了状態を保つ。 | 未測定。 |
| 発行と証明書の再検査 | `CARGO_TARGET_DIR="$T/formal-exchange" CARGO_INCREMENTAL=0 cargo build -p benitoite --features formal-exchange --example answer_proof_queries` の後、`CARGO_TARGET_DIR="$T" python3 -B formal/tests/test_proof_recheck.py "$L/surfaceCheck"`、同じ形で `test_record_projection.py "$L/surfaceCheck" "$T/formal-exchange/debug/examples/answer_proof_queries"`。 `python3 -B formal/tests/test_certificate_scan.py` も実行する。同じ文脈だけの再生、停止と欠落の負例、証明書拒否、候補の異なる文脈の読み戻しを確認する。 | 計画の少数試行は 10 分以内の目安。 |
| 名前付き局所段と自己検査 | `CARGO_TARGET_DIR="$T" python3 -B scripts/check/formal_plan.py _named-input "$D" named-static-calls` と、型検査を経た `named-calls` の同じ段を実行する。発行と読み戻しを確認し、`python3 -I scripts/check/formal_plan.py --self-test` を RSS 監視が動く環境で終える。 | 未測定。 |
| 作業末・独立レビュー・受け入れ | 取りまとめが .02 とそろった状態で、`scripts/check.sh --level work --base d168f593608039c159f023fe8e8284d0a94dad3d --test desugar_export` の選択を確認して実施する。既定 lib 全件・関係する統合テスト・clippy・fmt を含む。発行と読み戻しの差分と fixture の漏れを独立レビューした後、.12/.04 で属性付きメソッドと S10 の照合へ進む。 | 既定 lib、レビュー、受け入れの所要は未測定。 |

証明器側の版名 `V19` と現行設計書の更新はこの単位に含めない。取りまとめは D10 で 07-04 の版と読者の説明をそろえる。局所の成功を F-CLOSE の全比較済みとは数えない。
