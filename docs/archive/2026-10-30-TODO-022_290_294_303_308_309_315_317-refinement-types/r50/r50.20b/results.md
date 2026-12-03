# R50.20b F-CONN 前の準備と複数機での分割

基準は `67f38fa46408e0694b194f0725617dd4a1520463` である。処理系の本番の判定・診断・CLI および Lean の判定の定義に変更はない。F-CONN、全件の書き出し、作業末の work は実行していない。

## 処理系の拒否の独立期待

不足していた 26 件はすべて整形用の断片であり、通常の静的検査の拒否を golden の診断ファイルに持たない。[固定した 26 行](../../../../../scripts/check/fixtures/formal-fragment-rejections.json) に、入力ごとの符号、一次位置、根拠を記録した。根拠は以下のとおりである。位置は元ソースの指定箇所を含む半開の UTF-8 バイト範囲で、BOM と CRLF を数える。通常の `check` の出力は、固定後の照合にだけ使った。26 件とも終了 2 で、先頭のエラーの符号・一次位置が一致した。

| 符号 | 件数 | 符号と位置の根拠 |
|---|---:|---|
| E0321 | 8 | [標準モジュール表](../../../../../crates/benitoite/src/prelude/mod.rs) の Console は非公式である。[読み込みの診断](../../../../../crates/benitoite/src/modules/find.rs) は、`Unofficial` のない最初の `Benitoite.IO.Console` の全名を指す |
| E0332 | 4 | [名前解決の診断](../../../../../crates/benitoite/src/resolve/lookup.rs) は、未 import の先頭名を指す。行ごとに File・Console・Scope の最初の出現を選んだ |
| E0414 | 9 | `main` の宣言が無い。[入口の診断](../../../../../crates/benitoite/src/typeck/decls.rs) は一次位置を持たない |
| E0908 | 1 | [版の検査](../../../../../crates/benitoite/src/modules/package.rs) は互換性の無い版の文字列リテラルを指す |
| E0301 | 1 | [名前解決の診断](../../../../../crates/benitoite/src/resolve/lookup.rs) は、先頭の未定義名 `r` を指す |
| E0401 | 1 | [リストの要素の型の検査](../../../../../crates/benitoite/src/typeck/generate.rs) は、最初の要素と幅が異なる最初の式 `0o177s16` を指す |
| E0469 | 2 | [篩の検査](../../../../../crates/benitoite/src/typeck/refine_lower.rs) は未対応の二項式または呼出し全体を指す。s3・s4 の診断順と、E0332 の s8・s9 の診断順は [群 E の承認](../r50.18a/expected-diff.md#c14-の承認) に従った |

`draft-surface-expectations` は 442 行を起草した。内訳は golden の診断 389、断片の診断 26、`NoMainFile` 3、カタログの対象外 24 で、独立資料が足りない行は 0 である。取りまとめは、起草案を承認済みの `expected` と `expected-diff.json` に反映する。書き出しを伴う `prepare` は先に独立資料・期待・承認を照合し、書き出し後に拒否の符号・一次位置を照合する。実書き出しの小束 3 件は `prepare` を通り、一次位置だけを 1 バイトずらした期待は拒否された。

C16 では、Rust の実入口が型付き入力の作成前に拒否した行は `excluded` とし、Lean の判定は `notRun` とする。符号と一次位置を照合する。位置を持たない診断の一次位置は null であり、`NoMainFile` は診断ではなく入口の理由を照合する。比較側の実入口も実行する負例が予定どおり拒否された場合は、符号・位置・理由・終了状態も確認して `expectedRejection` とする。除外・打切りだけの部分を比較の成功として数えない。07-04 には、返却の位置の `with` の本体にある `match` と `return` 式の結果型の注釈を追記した。 [検査の割り当て](../checks.md#独立した期待の準備) [C16 の受け入れ](../signatures.md#c16-入力ごとの比較結果)

## 複数機での起動と回収

全件の入力は手元の `prepare` が一度だけ書き出す。出力の `execution-plan.json` は全機で同じバイト列を使う。`pack-worker` はその写しと、当該機に割り当てた段が読む入力ファイルを選び、ハッシュを照合して出力する。表層の部分は共通の corpus・builtins・stdlib の三文書を一組だけ送る。各部分が選ぶ入力と出力の行は計画に固定し、入力順を変えない。期待、承認、書き出しログなどの完全な束は `merge` と `verify` のため手元に残す。

- 計画の `workers` は、例えば `"a":{"platform":"Darwin","architecture":"arm64","jobs":1,"parts":["surface-all-0007",…]}` の形である。手元は `local`、m1macmini・intelmacmini・mpgz690edgew は、計画の worker のラベルで `a`・`b`・`c` とする。intelmacmini・mpgz690edgew は `Linux`・`x86_64`。全部分を重複なく割り当てる。`tools` には `rustc --version` を `rustc` の版として加える。
- 使用する実行ファイルのビルド部分を機械ごとに置く。元の段名を保ち、同じ段を増やすときは ID を次の連番、`first`・`last` を連続する区間、ビルドのキーを例えば `{"group":"stage","input":"build-surfaceCheck/a"}` とする。`dependsOn` は当該機のビルド ID に付け替える。別機のビルド部分を参照する計画は拒否する。依存する結果を使う部分には、その部分のディレクトリと生の報告を先に置く。
- 各作業木の HEAD・追跡ファイルの差分・列挙した未追跡ファイルを計画と同じにしてからビルドする。Lean の実行ファイルは `<repo>/formal/.lake/build/bin/`、応答器は `$cargo_target/debug/examples/answer_proof_queries`、実 CLI は `$cargo_target/debug/benitoite` から読む。別 OS のバイナリは転送しない。初回の Lean ビルドに 600 秒を超える機械では、機別に先行ビルドし、計画のビルド部分をキャッシュ付きで実行する。
- Lean のコンパイルと `lake env lean` の単独起動は `-M 12288` を使う。前者は `lakefile.toml` で指定する。コンパイル済みの比較実行ファイル自体には Lean ドライバ用の引数を渡さない。その同時数は表の `jobs` を上限とし、ビルドと比較を同じ機械で重ねない。手元でロックの包みを使うときは `BENITOITE_FORMAL_LAKE_WRAPPER=<ロックの包み>` と `LAKE_LOCK_DIR=<ロックの置き場>` を指定し、同時数は 1 とする。比較の打切りは通常の子ごとに 60 秒、標準八束 120 秒、全体予算の対照 600 秒、区間 1,500 秒、最終読者 1,800 秒である。任意の義務の手数の停止はこの壁時計の打切りと区別する。 [段ごとの枠](../checks.md#起動の時間上限と書き出しの構成)

`repo`・`prep`・`pack`・`results`・`cargo_target` は各機の絶対パスを指定する。出力は `<repo>/target/` の下の新しい置き場を使う。次の前半は手元、後半は転送後に別機を起動するコマンドである。最後に省略可能な部分 ID を並べれば、その部分だけを実行できる。

```sh
bash scripts/check-formal.sh prepare --plan "$draft" --output "$prep"
bash scripts/check-formal.sh pack-worker --plan "$prep/execution-plan.json" \
  --input "$prep/bundle" --worker "$label" --output "$local_pack"
# local_pack の内容を別機の pack へ転送する。
ssh "$host" "bash '$repo/scripts/check-formal-worker.sh' '$repo' '$label' '$pack' '$results' '$cargo_target'"
```

手元の最初の起動では、別機の結果を読む `named-final` を指定せず、手元の残りの部分 ID を起動台本に渡す。別機から各部分のディレクトリ全体を重複なく `$attempts` に戻したら、同じ起動台本を `named-final` の ID だけで呼ぶ。機械をまたぐほかの依存がある場合も、先行部分の回収後にその ID を名指しする。出力は、別の機械の部分や前の試行に上書きしない。

```sh
bash scripts/check-formal.sh merge --plan "$prep/execution-plan.json" \
  --input "$prep/bundle" --results "$attempts" --output "$merged"
bash scripts/check-formal.sh verify --plan "$prep/execution-plan.json" --output "$merged"
```

部分結果に HEAD、機械の論理名と実行元、OS、CPU、Lean と Rust の版、各実行ファイルの SHA-256 を残す。合成は計画のハッシュとこれらの識別を検査し、一機械の中で実行元や実行ファイルが変わった報告を拒否する。異なる OS の実行ファイル間には SHA-256 の一致を要求しない。合成で採った依存部分は、実行時に参照した部分のハッシュと一致しなければならない。別機への取り違え、別 HEAD、同じ番号で異なる Lean のコミット、異なる Rust の版、識別の欠落、同じ機械での実行ファイルの差し替えを `test_policy.py` で拒否した。

## 割り振りと所要

現行の routing は 1,832 入力である。生成 1,000 入力のほか、golden の 832 入力を含む。golden の内訳は比較対象 390、Rust の拒否 418、カタログの対象外 24 である。拒否と対象外の 442 入力の照合は、隣接する比較対象と同じ部分に割り当てる。生成入力の定義・実装の比較は固定表で 50,778 行であり、倍率 1 の未変換の実入口は比較対象の 1,390 入力すべてで一回ずつ起動する。行数を入口の起動回数に換算しない。 [生成入力の固定表](../r50-s.fix/results-rust.md#p1-の生成入力)

手元で生成入力の種 0〜15 と 984〜999 の局所書き出しを一度実行した。そのうち種 0・1・2・3・12・14・984・999 の 8 件を `prepare`、`pack-worker`、起動台本に通した。比較自体は 57.41 秒、子の合計は 55.03 秒であった。入力あたりの子の合計は 6.33〜8.67 秒で、倍率 1 の子は計 6.77 秒（入力あたり 0.82〜0.86 秒）だった。全 40 起動は終了 0、406 行が一致し、倍率 1 は初回・再検査との対比で各 8 受理であった。同じ原本から部分結果を読み戻して件数を照合した。`time -l` は手元の制約で RSS を採れず終了 1 になったが、起動台本の終了一覧と部分結果は両方とも終了 0 を記録している。

見込みでは、生成入力を手元換算で 5.5〜10.5 秒、通常の golden を倍率 1 の分も含めて 1.2〜3.2 秒とした。golden の典型的な一巡は R50-E.fix と F-LOCAL で約 0.9〜2.2 秒であり、R50.20a で照会が残った `width-arithmetic` は通常束の上端寄りに置く。JSON 4 件は R50.17p の旧経路の打切りを見積もりに含めず、候補の R50-E.fix の合計 132.3 秒に、倍率 1、読み戻し、余裕を加えて 2.5〜4.5 分とした。4 件は 1 入力ずつ独立の部分とする。生成入力は 30〜50 入力程度を一区間とし、末尾の偏りを避けるため実測後に機械への割り当てを替えられる大きさにする。 [F-LOCAL の測定](../r50-e.flocal/measurements.tsv) [R50.17p の旧経路](../r50.17p/results.md#時間上限の候補) [R50-E.fix の現経路](../r50-e.fix/results.md#入力ごとの結果) [R50.20a](../r50.20a/results.md#照会がある実入力)

Lean の全ビルドの比は、手元 1,875 秒に対し intelmacmini が 6,542 秒（速度比 0.29）、mpgz690edgew が 2,662 秒（0.70）である。これは比較の速度比そのものではないため、比較では intelmacmini を 0.22〜0.38、mpgz690edgew の三枠を合わせた処理量を手元の 1.4〜2.2 倍と仮定した。m1macmini の比較速度は未計測で、同系統の CPU に対する仮値を 0.75〜1.00 とした。約 7〜12 GiB を要する Lean の過程を想定し、16 GB 前後の二機は各一枠とする。mpgz690edgew の三枠は、推論負荷を除いて Lean・Python・OS 用に 48 GiB 以上の空きがある場合の案である。

| 機械 | 分割する部分 | 同時数 | 入力が届き、ビルドを再利用できるとき |
|---|---|---:|---:|
| 手元 | 生成 230、golden 84（JSON 4 と width-arithmetic を含む）、標準八束・資源・公理と構成確認、外部照会の確認の一部 | 1 | 34〜68 分 |
| m1macmini（macOS） | 生成 235、golden 100、通常と view の網羅性、全プログラムの脱糖・組み込み・網羅性 | 1 | 28〜74 分 |
| intelmacmini（Linux、4 コア） | 生成 50、軽い golden 20、起動時間の短い独立対照。JSON・標準・区間は置かない | 1 | 15〜51 分 |
| mpgz690edgew（Linux、12 コア） | 生成 485、golden 186、区間・VM・範囲の関連部分とその報告の依存、600 秒の全体予算の対照 | 3 | 28〜90 分 |

この表は固定の全段を削らないための配分である。表で名指ししていない named・batch の独立部分は手元と m1macmini、区間 manifest が読む `batch-profile-g2` は mpgz690edgew に寄せる。標準の第 1 束は手元の実測 64.696 秒に対して枠が 120 秒のため、低速機へは移さない。390 件の golden のうち固定の個別部分を除く配分は目標数であり、完成した計画では区間と既決の差の鍵を優先する。

| 手順 | 所要の見込み | 受け入れ |
|---|---:|---|
| 別機での小試行と割り振りの修正 | 各機で一区間の数分の一。ビルド後は手元の 8 入力で約 1 分、別機は未計測 | 倍率 1 と 10 の子ごとの時間、RSS、出力サイズ・空き容量を確認し、同時数と区間を確定する |
| J50-16 の了承、手元の全件の準備と入力の転送 | 了承は不明。準備 15〜30 分、転送 5〜15 分を仮置き | 独立期待、版、計画と台本を先に確認する。初回ビルドは機械ごとにこの準備と重ねる |
| 各機での比較 | 最長の機械は 34〜90 分の見込み | 予定した入口の出力・退出と倍率別の判定を回収する。初回ビルド込みでは intelmacmini を 105〜130 分＋比較 15〜51 分と見込む |
| 回収・`named-final`・合成と再読 | 回収 5〜20 分、最終読者 8〜30 分、合成と再読 5〜15 分を仮置き | 期限超過・P1・既決の差・Range と CheckedIndex の再生、C14〜C17 の件数を照合する |
| 群 F のレビューと受け入れ | 不明 | J50-11 に従い取りまとめが記録する |

キャッシュがそろった場合は全体で **約 1 時間 15 分〜3 時間 20 分**、各機を初回ビルドから始める場合は **約 2 時間 20 分〜4 時間 10 分** の暫定見込みである。後者は intelmacmini が最長の見込みで、全ビルドと比較の機械別の長さを比べて算出した。転送・最終読者・全量の合成は未計測である。8 入力の試行で、三文書のうち corpus は約 2.7 MB、部分出力全体は約 30 MB であった。生成 1,000 件だけでも部分出力は数 GB になり得るため、転送に加え、原本・回収・最終読者の写し・合成済みの同時保持を見込んで空きを確認する。

## test-audit の作成時の関門

| 対照 | 観察可能な契約 | 捕まえる退行 | 既存の試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `test_policy.py` の配布・起動・合成・再読 | 同じ計画と版の別 OS の結果は合成でき、割り当て違い・版違い・識別の欠落・一機械でのハッシュの変化は拒否する | 終了 0 と計画のハッシュだけで採用する、異なる OS のバイナリに同一 SHA-256 を要求する | 従来の一機械の対照は OS の異なる結果と同じ機械の違うバイナリを区別しない | 不要。既存の公開入口と外部の道具の試験用代替を使う |
| 拒否の局所 `prepare` の正負対照 | 書き出しの前に起草した期待と、実書き出しの符号・一次位置が一致する | 同じ符号でも一次位置のずれを受け入れる | C16 の読み戻しは `prepare` の受け入れを検査しない | 不要。既存の独立の golden と書き出し試験を使う |
| 別機の起動台本の分類 | 台本だけの変更では work の計画が `formal_build` だけを選び、分類不能で止まらない | 台本が未知のシェルとして終了 3 になる | 従来の対照は `check-formal.sh` のパスだけを確かめていた | 不要。既存の分類の表に一行を足した |

## 検査と資料の照合値

Cargo は `CARGO_TARGET_DIR=<共有のビルドの領域>`、`CARGO_INCREMENTAL=0`、生成の局所書き出しに最適化レベル 1 を指定した。空きは開始時 47 GiB、確認時 48 GiB であった。

| 検査 | 結果 |
|---|---|
| 既定・機能 `formal-exchange` 付きの `cargo build -p benitoite --all-targets` | 各終了 0。51.85 秒・57.58 秒 |
| 既定・機能付きの `cargo clippy -p benitoite --all-targets -- -D warnings` と `cargo fmt --all -- --check` | 各終了 0 |
| `desugar_export` の `export_rejection_diagnostics_match_check`、`export_desugar_corpus_p1_sample`、`result_annotations::exported_match_result_annotations_follow_return_positions` | 各 1 件成功。拒否 3 件、生成 32 入力、返却位置の注釈を確認した |
| 機能付きの `cli_process` の `formal_check::` | 1 件成功、46 件選外 |
| `python3 -B scripts/check/test_policy.py` と `formal_plan.py --self-test` | 各終了 0。前者は 33 試験、後者は 12 書き出しの模擬起動・合成の負例 41 件・C16/C17 の対照 |
| シェル二本の構文と差分の空白の検査 | 各終了 0 |

| 削除した一時資料 | バイト数 | SHA-256 |
|---|---:|---|
| 拒否 3 件の corpus | 2,114 | `065000ba4a169b0b54a07d32bc417243e1ed518847d217bd75048784f2642e6d` |
| 生成 32 件の corpus | 11,114,382 | `1626ecfcba3af480f6da7c197eda374a58ffcf04c901f8b98fc697521cff806c` |
| 配布した生成 8 件の corpus | 2,748,881 | `4e7f60f5fe9b67640deb49bda6f7b83e38b17ed3854e4c1e0ad5a5a3fa949f4c` |
| 同じ束の計画 | 36,706 | `5da90379c3282cbae4f07d938795a983b5b88f11395b4db601c04c4203914b45` |
| 生成 8 件の部分結果 | 764,815 | `37d9df1b99252f12de9d8ea8f57a6b43980d6b08d4ffa2338ccdfae2343cf21b` |
| 生成 8 件の表層報告 | 354,391 | `ecec4a021fcc58b8a633e75d4f534bc00e9e7750817137fcbbd58b1953483ea4` |
| 442 件の期待の起草案 | 384,425 | `7249c825974c6515335bb1ae02e53c12ae415cd1ac51c2874ef9f92cc793aff9` |
| 作業木の `target/` に置いた試行資料の tar ストリーム全体 | 130,037,760 | `ab24cb390137ba6711b50de2207cebac13f6c3b72ec5c762f2177310a14c5690` |

## 作業末の work の最初の試行（取りまとめ）

基準 `67f38fa46408e0694b194f0725617dd4a1520463` の work は、新しい台本 `scripts/check-formal-worker.sh` がどの種類にも入っておらず、`== stop: files outside every kind` で止まった（終了 3）。新しい台本の分類を足させなかったのは取りまとめの依頼の漏れであり、この単位の続きで分類（`check-formal.sh` と同じ formal）と方針の自己検査を足した。

## 作業末の work（取りまとめ）

基準は `67f38fa46408e0694b194f0725617dd4a1520463`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 67f38fa46408e0694b194f0725617dd4a1520463` は policy_selftest と formal_build を選び、終了 0、外側の時間 26 秒。ログ 692 バイト、SHA-256 `b91845c5ee1013526e3651ae2f9743b11f7d3e0201701c86a0669942780b2f6c`。
