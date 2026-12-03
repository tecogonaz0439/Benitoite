# R50-C.close-a の結果

基準 B_WORK は `d57e20a8e01fdad43be3f814587a6ddb1c5641b1`、ブランチは `m014/r50-c.close-a` である。比較用上限 40,960 で、証明書待ちだった 6 定義を含む閉包を実入口が受理した。束 1〜8 の実現は 550 行、受理は 534 行、受理待ちは 16 行である。編集したファイルはこの記録だけである。証明書の受け渡しには、束 7 と同じ `logicCertificates` の入力欄を使う一時台本を作成した。 [2026-11-23 の決定](../../README.md) [束 7 の固定証明書](../r50-l.06ak/results.md#束-7-の証明書)

## 6 定義の受理

R50.09 の台本で照会を再採取した。標準本体・組み込み・演算子の採取資料は R50-L.06ar の 3 件すべて、照会・診断は R50.09 の 5 件すべてとバイト数・ SHA-256 が一致した。Rust の `Bundle::solve` は 292 照会に `proved` 109、`unsupported` 101（全件 `UnsupportedKey`）、`unproved` 74、`stopped` 8 を返した。型形成の失敗は束 1 の 12 件である。 [照会と採取資料の先行記録](../r50.09/results.md#束の証明書待ち22行) [採取資料の SHA-256](../r50-l.06ar/results.md#束-18-の検査)

対象の 6 定義では、六つの候補から得た 66 応答を `ProofAnswerData.replay` で再生した。再生では圧縮した値スロットと元の値スロットの両方で証明書と全操作列を検査する。同じ定義・位置・番号を持つ応答の前提・ゴール・sort・省いたスロット・上限は候補間で一致し、証明書表の鍵は 11 件となった。閉包の入力を作るたびに、定義名と準備後の番号を照合し、位置の先頭二要素をその入力の番号に揃えた。再走査した照会の文脈は元の照会と一致した。旧核照合で本体を核の宣言に置き換える際は、置き換えた鍵を核の宣言の列で確認した。 [C1〜C3](../signatures.md#1-証明書)

項目ごとの判定と、閉包の受理・旧核照合に、同じ比較用上限を適用した。閉包の受理・旧核照合は `ProofRecheck.checkTable` から既存の `CheckAccept.checkProgramAccepted` を呼んだ。各束の受理待ちの期待は、既存の `Bundle.deferred` から設計者が指定した鍵を除いた一覧で固定し、種別別の件数は `Summary.agrees` で照合した。各束の出力は次のとおりである。

| 束 | `realized` | `accepted` | `deferred` | 終了 |
|---|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 0 |
| 2 | 72 | 72 | 0 | 0 |
| 3 | 68 | 60 | 8 | 0 |
| 4 | 75 | 72 | 3 | 0 |
| 5 | 54 | 54 | 0 | 0 |
| 6 | 70 | 69 | 1 | 0 |
| 7 | 76 | 76 | 0 | 0 |
| 8 | 71 | 71 | 0 | 0 |
| 合計 | 550 | 534 | 16 | |

束 1・2・5・7 は倍率 1 で実行し、束 7 に先行の固定証明書 2 件を渡した。束 3・4・6・8 は倍率 10 とした。この 4 束の証明書なしの対照はすべて終了 1 となり、次表の各位置で `type or certificate check failed` が出た。倍率 1 の対照では、同じ操作列を渡した 4 定義で `proof accounting stopped` が出た。この 4 定義の受理の根拠は比較用上限での実行である。

| 束 | 定義 | 証明書なしの拒否位置 | 応答数／表の鍵数 | 1 鍵の操作数 | 4,096 の対照 |
|---|---|---|---:|---:|---|
| 3 | `fn:1188` NonEmptyList.map | `[0,45,1]` | 6／1 | 2,601 | 束の閉包まで受理 |
| 4 | `fn:1165` Range.checkedLength | `[0,13,1]` | 6／1 | 12,016 | 操作計数で停止 |
| 4 | `fn:1166` Range.lengthValues | `[0,14,1]` | 6／1 | 6,947 | 操作計数で停止 |
| 6 | `fn:187` Map.map | `[0,0,1]` | 6／1 | 2,372 | 項目の判定を通過 |
| 6 | `fn:1128` Scope.checkEndpoint | `[0,40,1]` | 36／6 | 15,706（各鍵） | 操作計数で停止 |
| 8 | `fn:1174` Range.indexValue | `[0,11,1]` | 6／1 | 6,041 | 操作計数で停止 |

## 受理待ちの 16 定義

Rust の本番の型検査を `pipeline::check_text` から、全標準モジュールを読む採取と同じ入力で呼んだ。終了 0、出力は `check_text errors=0; desugar ok` であり、対象の 16 定義すべてに本体と確定型があり、`skipped_bodies` に含まれず、各 `refine_obligations=0` だった。表の「Rust のモジュール種別」はこの実行の出力である。通常の CLI は到達する標準本体を選び、選んだ本体は同じ `generate::check_function` で検査する。 [標準本体の選択](../../../../../crates/benitoite/src/typeck/reachable.rs) [型検査の入口](../../../../../crates/benitoite/src/pipeline.rs)

`Prelude` と `Stdlib` はどちらも標準本体用の制約解決を使う。`Body::new` が `skip_provenance` を設定し、`generate::add_refine_obligation_value` がこのモジュール種別の篩の義務を作らない。等しい制約で篩同士を比べる箇所では `Solver::equal_after_zonk` が基の型と正規化した述語の一致を求める。従ってこの 16 定義に対応する本番の含意照会は存在しない。Lean の照会と比べられるのは、ソース上の条件・型と、Rust が実際に選んだ標準本体用の検査である。 [制約の解決](../../../../design/02-impl/02-05-typechecker.md#制約の解決) [義務の生成](../../../../../crates/benitoite/src/typeck/generate.rs) [等しい制約](../../../../../crates/benitoite/src/typeck/solve.rs)

表の番号は依頼の分類である。(1) は解き手が `UnsupportedKey` を返したもの、(2) は Lean の照会の前提にソース上の枝や束縛に対応する事実が欠けたもの、(3) は解き手が照会の反例を構成したもの、(4) は Lean の走査で型形成が失敗したものである。`NonEmptyCollection` は反例候補を具体化するときの解き手の理由で、空でない列の事実が欠けたこと自体は、前提とゴールを読んで確かめた。例えば `mapFrom` では `len(acc) + len(rest) = len(xs)` はあるが、`head(rest) = None` の枝で `len(rest) = 0` と、結果と `acc` の長さが一致する事実がない。 [反例候補の実現](../../../../../crates/benitoite/src/proof/realize.rs)

| 束・定義 | Rust のモジュール種別 | 分類と照会の根拠 | 直す場所と作業 | 能動時間の見込み |
|---|---|---|---|---|
| 1 `fn:973` Property.integer | Stdlib | (4) 6 候補で本体 `[0,0,1]` の `type formation failed`。照会 0。結果は外側の `low`・`high` を参照する篩を `Gen` のラムダの結果に含む。 | Lean。閉じた本体の `Draft.formed` を落とす箇所を最小化し、`Gen` 構築時のラムダの期待型・外側の値スロットと型形成を照合して直す。 | 90〜180 分 |
| 1 `fn:980` listOfLengthFrom | Stdlib | (2)(3) 非空候補 7、反例 5、証明 2。早期 return の照会で `len(acc)=k` とゴールの結果スロットが結び付かない。候補 1〜5 は `n=k` の二つの枝条件も持たない。再帰側の引数の照会では append の結果の長さを求める。 | Lean。枝条件を保持し、`Pair` の第 1 欄と `acc`・append 結果の長さを義務に結ぶ。早期 return と再帰引数で照合する。 | 75〜150 分 |
| 1 `fn:981` Property.listOfLength | Stdlib | (1)(2)(3) `UnsupportedKey` 5、原子の未実現 12、反例 6、比較上限停止 1、証明 8。`Result.Error` 側にも成功値の長さの照会があり、別の照会では下限・上限と結果の長さが独立する。 | Lean。Error 側の型引数の具体化と、Ok 側で長さ生成器の境界を `Gen` のラムダへ移す箇所を調べて直す。Rust。再採取後に残る文字列欄の測度・構成子原子・上限停止を同じ入力で精査する。 | 120〜240 分 |
| 1 `fn:982` Property.stringOfLength | Stdlib | (4) 6 候補で本体 `[0,3,1]` の `type formation failed`。照会 0。パターンから得た `Gen.run` の戻り値と、文字数の篩を含む別の `Gen` の結果を扱う。 | Lean。形成失敗の位置を狭め、`Gen` のパターンから得たラムダと `String.fromCharacters` の長さ契約の間で、外側の境界値のスロットを照合する。`fn:973` の修正後に再採取する。 | 60〜120 分 |
| 3 `fn:160` List.map | Prelude | (1) 6 件。前提は空、ゴールは `len([]) + len(xs) = len(xs)`。 | Rust・Lean。空リストの長さを 0 にする正規化と再生の対応を確かめ、双方で扱う。 | 45〜90 分 |
| 3 `fn:161` mapFrom | Prelude | (2) 非空候補 6、証明 6。 `head(rest)` の `None` の枝の長さと、戻り値と累積値の長さの対応が前提にない。 | Lean。head の構成子判定付き契約から `len(rest)=0` を導き、枝の戻り値に累積値の長さを移す。 | 45〜90 分 |
| 3 `fn:162` List.filter | Prelude | (1) 6 件。前提は空、ゴールは `len([]) + len(xs) <= len(xs)`。 | Rust・Lean。List.map の空リストの正規化を共有し、不等式の照会でも再生する。 | 15〜30 分（共有分を除く） |
| 3 `fn:163` filterFrom | Prelude | (2) 非空候補 6、証明 12。 `head(rest)` の `None` の枝で `len(rest)=0` と戻り値の長さの対応がない。 | Lean。`mapFrom` の枝の処理を共有し、累積値の不等式と残り二つの証明が保たれることを確かめる。 | 20〜40 分（共有分を除く） |
| 3 `fn:1184` NonEmptyList.fromList | Stdlib | (2)(3) 6 件。空リストを除いた枝でも前提が空で、ゴール `0 < len(v0)` を `v0=[]` が反証する。 | Lean。空パターンを除外した腕の非空事実を束縛したリストと `Result.Ok` の欄へ結ぶ。 | 60〜120 分 |
| 3 `fn:1187` NonEmptyList.tail | Stdlib | (2) 6 件。入力の非空と tail の条件付き契約はあり、`None` の判定と `[]` の長さ 0 が前提にない。 | Lean。 `Option.None` の腕で条件付き契約の前件と非空条件を照合し、腕の結果の長さに結ぶ。空リストの正規化を共有する。 | 45〜90 分 |
| 3 `fn:202` Set.map | Prelude | (2) 6 件。入力集合と中間リストの長さ・大きさは結ばれ、結果集合と中間リストの上限がない。ソースは `fromList` の結果を基の型で束縛する。 | Lean。通常の型注釈を維持しつつ、`Set.fromList` の結果の測度の事実を束縛へ結ぶ規則と証明を揃える。 | 60〜120 分 |
| 3 `fn:203` Set.filter | Prelude | (2) 6 件。選別後リストの長さの上限はあり、結果集合の上限との関係がない。 | Lean。Set.map と同じ束縛の処理を使い、選別による不等式を含む照会で確かめる。 | 15〜30 分（共有分を除く） |
| 4 `fn:1149` Range.checkInteger | Stdlib | (1) 30 件、証明 6。 `CheckedInteger` を保持しない早期 Error の枝にも、結果の整数欄だけを参照する上下限の照会がある。 | Lean。各 `Result.Error` の型引数と成功値の義務の由来を追い、`Refinement.check` と Ok の枝に実際に存在する欄を使う。Rust。修正後にも残る射影鍵を確認する。 | 90〜180 分 |
| 4 `fn:1162` Range.checkLength | Stdlib | (1) 32 件、停止 7、証明 5。篩のゴールは長さ欄とリスト欄の測度、上下限の整数欄を含む。停止には比較演算子の枝の事実の照会も含まれる。 | Lean。 `checkInteger` と共有する Error の具体化を直し、成功側の `length = List.length(values)` を結ぶ。Rust・Lean。比較上限で停止した 7 件を再採取し、前提数と操作を調べる。 | 75〜150 分（共有分を除く） |
| 4 `fn:1173` Range.checkIndex | Stdlib | (1)(2) `UnsupportedKey` 22、非空候補 2、証明 4。成功側の照会にも元のリスト・添字と結果の射影を結ぶ事実がなく、`index < len(values)` を欄のゴールに適用できない。 | Lean。Error 側の具体化を共有し、`List.get` と成功レコードの欄を枝の添字条件に結ぶ。Rust。残るリスト欄の測度の鍵を照合する。 | 75〜150 分（共有分を除く） |
| 6 `fn:188` Map.filter | Prelude | (2) 6 件。選別後リストの長さの上限はあり、基の型で束縛した結果マップとリストの大きさの関係がない。 | Lean。Set.map と同じ束縛の処理で `Map.fromList` の上限を使い、標準の辞書の引数を含む場合も照合する。 | 20〜45 分（共有分を除く） |

形成失敗の 2 定義では、候補の本体パスまでを確認した。表のラムダと外側の値スロットは絞り込みの対象であり、失敗した形成規則の同定は未実施である。Range 3 定義での `UnsupportedKey` は反例候補の実現が返した状態であり、各照会が要求する成功値の範囲は修正時に再確認する。 [形成失敗を記録する箇所](../../../../../formal/Benitoite/Exchange/ProofQueries.lean) [本体の案内を再検査する箇所](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateDraftInfer.lean)

### 反例の再確認

R50.09 の解き手の一時の写しで、`Decision::Refuted` の値を標準エラーに出した。束 1 と 3 は終了 0、通常の応答 JSON は `cmp` で両方一致した。次表の番号は圧縮後の照会の値スロットである。いずれも解き手は前提を真、ゴールを偽と再評価した上で反例を返している。 [反例の再評価](../../../../../crates/benitoite/src/proof/realize.rs)

| 定義 | 照会の位置・番号・候補優先度 | 割当と偽になるゴール |
|---|---|---|
| `fn:980` | `[0,1,1,0,1,0,1,0,0,20,0]`、0、1〜5 | `v0=[]`、`v1=[]`、`v2=0`、`v3=1`、`v4=-9223372036854775808`。前提の `len(v1)=v2` は真、`len(v0)=v3` は偽。 |
| `fn:981` | `[0,2,1,1,0,0,20,0,0]`、0、0〜5 | `v0=[]`、`v1=-9223372036854775808`、`v2=1`。前提の二つの Integer の表現可能性は真、`v2 <= len(v0) and len(v0) <= v1` は偽。 |
| `fn:1184` | `[0,4,1,0,0,20,0]`、0、0〜5 | 前提は空。`v0=[]` で `0 < len(v0)` は偽。 |

## 局所検査

`T` は作業木の外の一時ディレクトリ、`<target>` は指定された共有 Cargo 出力先である。Cargo では `CARGO_TARGET_DIR=<target>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を設定した。Lean の起動時に `<repo>/formal` をカレントディレクトリとし、`LEAN_PATH=<repo>/formal/.lake/build/lib/lean`、`-M 12288` を指定した。

| 完了条件・検査 | 実行したコマンド | 終了と出力 |
|---|---|---|
| 標準本体の採取 | `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` | 0。 `1 passed; 0 failed`。`accessor: 108, inScope: 442, outside: 2`。 |
| 22 定義の照会と応答の再採取 | `lean -M 12288 --run T/BundleQueries.lean N <入力> <組み込み> <演算子> T/bundleN.json`、`T/run-bundle T/bundleN.json`（N=1,3,4,6,8） | 各 0。照会 46・72・120・48・6。束 3・4・6・8 では、証明書を得た応答 24・27・42・6 件も再生した。束 1 は `12 errors, incomplete=true`、他は `0 errors, incomplete=false`。 |
| 8 束と 6 定義の受理 | `lean -M 12288 --run T/RunBundles.lean N <入力> <組み込み> <演算子>`（N=1〜8） | 各 0。 `agrees=true` は 8 件、各束の `realized`・`accepted`・`deferred` は「6 定義の受理」の表のとおり。 |
| 同じ上限で証明書を除く負例 | `R50_CLOSE_NO_ANSWERS=1 lean -M 12288 --run T/RunBundles.lean N <入力> <組み込み> <演算子>`（N=3,4,6,8） | 各 1。 `rejected bundle rows differ from the deferred rows` に続き 6 定義に `type or certificate check failed`。 |
| 証明書付きの既定上限の対照 | `R50_CLOSE_PRODUCTION=1 lean -M 12288 --run T/RunBundles.lean N <入力> <組み込み> <演算子>`（N=3,4,6,8） | 順に 0・1・1・1。4 定義は `proof accounting stopped`。 |
| 16 定義の Rust の本体検査 | `T/rust-bodies` | 0。 `check_text errors=0; desugar ok`、`body checked, refine_obligations=0` が 16 行。 |
| 統合試験 | `cargo test -p benitoite --test desugar_export --test refinement_domains --no-fail-fast` | 0。 `desugar_export` は `86 passed; 0 failed; 2 ignored`（19.40 秒）、`refinement_domains` は `80 passed; 0 failed`（13.86 秒）。 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 0。 `Finished … in 52.25s`。 |
| 全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 `Finished … in 17.77s`。 |
| 整形 | `cargo fmt --all -- --check` | 0、出力なし。 |
| 既定 lib の全件 | `cargo test -p benitoite --lib` | 未実施（Rust の永続ファイルの変更 0）。sandbox の既知の失敗 6 件はこの単位では未計測。 |
| 作業末の work、sandbox の外の試験、別機、全比較 | 取りまとめの割り当て | 未実施。旧束の負例 23 件の一括再実行と最大常駐量の採取も未実施。 |

`git diff --check d57e20a8e01fdad43be3f814587a6ddb1c5641b1` は終了 0 で出力なし。Rust 本体の次の検索は `grep` 終了 1、該当 0 行である。

```sh
git diff d57e20a8e01fdad43be3f814587a6ddb1c5641b1 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### test-audit の作成時の関門

追加の検査は一時台本に置いた。通常のテスト集合への追加は 0 件である。

| 問い | 束の正負の対照 | Rust の経路の照合 |
|---|---|---|
| 守る契約 | 読み込んだ証明書と操作列で同じ実入口を再検査し、指定 6 定義とその閉包を受理する。 | 16 定義の本体が標準の制約解決を経て型検査・脱糖に入り、篩の義務を生じない。 |
| 捕まえる退行 | 定義番号や値スロットの読み替え違い、証明書の欠落、操作列に対する予算の適用漏れ。 | 本体を検査から外した場合、篩の含意を解く利用者用の経路を選んだ場合。 |
| 既存の検査が届かない理由 | 束 7 の固定証明書は R50.09 の応答と閉包ごとの鍵の付け直しを使わない。 | 全標準の採取は成功を確かめるが、16 定義の本体の選択と義務数を表示しない。 |
| 本番の差し込み口 | 既存の `logicCertificates` と `ProofRecheck.checkTable` を使う。追加 0。 | 既存の `pipeline::check_text` と `TypeckOutput` を使う。追加 0。 |

## 計画との差と申し送り

比較用の上限は C2 で定めた倍率 10 を適用した。倍率 1 で止まる 4 定義の操作数と位置を上に記した。16 定義には修正案と能動時間の見込みを示した。群 C に含める範囲は設計者の判断に渡す。

| 残る手順 | 見込み |
|---|---|
| 群 C で直す定義の決定 | 不明（設計者の判断待ち） |
| 選んだ修正の実装と局所検査 | 定義別の能動時間は上表。共通の修正後に照会を採り直し、後続の見込みを更新する。 |
| 群 C の接続検査、独立レビュー、受け入れ | 不明（取りまとめの割り当て）。 |

## 再現用の台本と資料

採取した三ファイルを `T/capture/` に移す。`BundleQueries.lean` は R50.09 の「束の照会を採取する台本」のとおりである。`run-bundle` は同節の `probe` と同じく、比較機能の Rust のソースを一時ディレクトリに写し、`Bundle::solve` を呼ぶ。写すのは `proof_queries.rs`、`proof_query_syntax.rs`、`proof_query_scope.rs`、`certificate_json.rs` である。一時の `proof_queries.rs` の `include_bytes!` が参照する catalog を `<repo>/formal/Benitoite/Exchange/standard/catalog.json` に向ける。下記の `probe` で応答を組み立て、応答の全操作列を `T/answerN.json` に保存する。診断の `rows` の各要素に C3 応答の内容・照会の鍵・候補を保存した。 [R50.09 の採取台本](../r50.09/results.md#束の証明書待ち22行)

| 束 | 応答のバイト数 | SHA-256 |
|---|---:|---|
| 1 | 5,217,002 | `3a6e95e9ae5d86516769498695f9311dd955b2e7473f31f413e97a76c37f1180` |
| 3 | 22,654,445 | `165fac2ea95deaabfec22ee40d71072252bc5e3400c204ebd210b2793a9f2763` |
| 4 | 17,513,474 | `46a328e0ac99266a7203ed9cc182fd934e99e9c6c0b94ffe53c1a6e431a96b39` |
| 6 | 26,313,841 | `0b4d52760c3b51a251bc1a05b4ca77e7585bdd1774422f784a88080a739107d5` |
| 8 | 1,663,212 | `e410e3aa8d2dfce520c997897e1ba6da96b25b6024f6324866c8c77bfbcf4a26` |

<details>
<summary>Rust の応答台本</summary>

`proof_queries.rs` に足した `probe` は次のとおりである。

```rust
pub(super) fn probe(bytes: &[u8]) -> Result<Value, String> {
    let query = parse("bundle query probe", bytes)?;
    let catalog = parse("standard catalog", CATALOG)?;
    let declarations = Declarations::read(&catalog, &json!({"dataTypes":[],"records":[]}),
        &json!({"dataDecls":[]}), &json!({"standardRefs":[]}))?;
    let bundle = Bundle { declarations, inherited: StepLimit::default_limit(), multiplier: 10,
        definitions: Vec::new(), methods: BTreeMap::new() };
    let mut results = Vec::new();
    for row in array(field(&query, "queryRows")?)? {
        let limit = StepLimit {value: nat(field(row, "comparisonLimit")?)?, source: LimitSource::Default};
        let mut response = match bundle.solve(row, limit) {
            Ok(response) => response,
            Err(SyntaxError::Unsupported(reason)) => unsuccessful("unsupported", &reason, None),
            Err(SyntaxError::Coefficient) => unsuccessful("stopped", "coefficientRepresentation", None),
            Err(SyntaxError::Invalid(reason)) => return Err(reason),
        };
        let fields = response.as_object_mut().ok_or("expected response object")?;
        for key in ["path", "index", "candidate", "priority"] {
            fields.insert(key.to_owned(), field(row, key)?.clone());
        }
        results.push(response);
    }
    Ok(json!({"rows":results}))
}
```

`T/RunBundle.rs` は次のとおりである。

```rust
#[path = "proof_queries.rs"]
mod proof_queries;
fn main() -> Result<(), String> {
    let [_, input] = std::env::args().collect::<Vec<_>>().try_into().map_err(|_| "expected one input")?;
    let bytes = std::fs::read(input).map_err(|e| e.to_string())?;
    println!("{}", proof_queries::probe(&bytes)?);
    Ok(())
}
```

使用した rlib で一時の実行器を作る。各ファイルは同じ Cargo 出力先の `debug/deps` にある。

```sh
deps="$CARGO_TARGET_DIR/debug/deps"
rustc --edition=2024 -A dead_code -L dependency="$deps" \
  --extern benitoite="$deps/libbenitoite-9079bb174780fba1.rlib" \
  --extern serde_json="$deps/libserde_json-9b612bdb460c85f9.rlib" \
  --extern sha2="$deps/libsha2-5de0b2cf64183236.rlib" \
  "$T/RunBundle.rs" -o "$T/run-bundle"
"$T/run-bundle" "$T/bundle3.json" >"$T/answer3.json"
```

反例を採る対照では、一時の `Bundle::solve` の `Decision::Refuted(_)` を `Decision::Refuted(counterexample)` にして、`row` の path・index・priority と `counterexample` の Debug 表示を標準エラーへ出す。束 1 と 3 の標準出力を別に保存し、上の応答と `cmp` で比較する。

</details>

<details>
<summary>束の検査の一時台本</summary>

`<repo>/formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` の写しへ次の差分を適用し、後続の Lean コードを末尾に加えて `T/RunBundles.lean` とする。写しは既存の束の実現、項目の判定、受理、旧核照合の順を使う。証明書を渡す段ごとに元の `logicCertificates` が空と確認する。`ProofRecheck.checkTable` の倍率の指定で、比較用上限と既定上限を対照にした。

```diff
--- T/Check.lean
+++ T/RunBundles.lean
@@ -0,0 +1,2 @@
+import Benitoite.Exchange.ProofAnswerData
+import Benitoite.Exchange.ProofRecheck
@@ -196 +198,2 @@
-private def itemChecks (m : Material) (input : Json) (functions : List FunEntry) :
+private def itemChecks (m : Material) (input : Json) (functions : List FunEntry)
+    (multiplier : Nat := 1) :
@@ -200 +203,3 @@
-  let ready := Benitoite.Release.Refinement.Surface.CheckPreparation.prepare p.input p.materials.program
+  let (q', prog') := Benitoite.Release.Refinement.Surface.CertificateScan.comparisonInput
+    p.input p.materials.program multiplier
+  let ready := Benitoite.Release.Refinement.Surface.CheckPreparation.prepare q' prog'
@@ -300 +305,8 @@
-def check (b : Bundle) (m : Material) : Except String Summary := do
+private def checkWith (b : Bundle) (m : Material) (multiplier : Nat)
+    (certify : Json → List FunEntry → Except String Json) : Except String Summary := do
+  let acceptAt := fun input entries => do
+    let (i, table, ops) ← readMaterial m input
+    let p ← prepareCanonical i table {group := i.group, name := i.name, functions := entries, impls := []} ops
+    (ProofRecheck.checkTable p.input p.accept p.materials.program multiplier i.logicCertificates).mapError reprStr
+    unless p.outside.isEmpty do throw s!"out of scope definitions: {p.outside.map Prod.fst}"
+    return p.materials
@@ -322 +334 @@
-  let items ← itemChecks m input dependencyEntries
+  let items ← itemChecks m (← certify input dependencyEntries) dependencyEntries multiplier
@@ -342 +354 @@
-  let bodies ← accept m acceptedInput acceptedEntries
+  let bodies ← acceptAt (← certify acceptedInput acceptedEntries) acceptedEntries
@@ -351 +363 @@
-  let collated ← accept m (← selectInput m ix rest) collatedEntries
+  let collated ← acceptAt (← certify (← selectInput m ix rest) collatedEntries) collatedEntries
```

```lean
open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Exchange.StandardBodyBundles
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface

private def ranked (m : Material) (input : Json) (deps : List FunEntry) :
    Except String Prepared := do
  let (i, table, ops) ← readMaterial m input
  prepareCanonical i table {group := i.group, name := i.name, functions := deps, impls := []} ops

private def scanReport (p : Prepared) (defs : List String) : Except String ProofQueries.Report := do
  let q := {p.input with defs, impls := []}
  let scan ← (CertificateScan.collect q p.materials.program 10).mapError (·.reason)
  ProofQueries.report scan 10

private def readJson (path : System.FilePath) : IO Json := do
  IO.ofExcept (Json.parse (← IO.FS.readFile path))

private def readProofs (r : ProofQueries.Report) (file : System.FilePath) :
    IO (Array (ProofQueries.Entry × LogicCertificateEntry)) := do
  let raw ← readJson file
  let rows ← IO.ofExcept (raw.getObjValAs? (Array Json) "rows")
  unless rows.size == r.rows.size && !rows.isEmpty do
    throw (IO.userError "response count differs from the nonempty query count")
  let mut result := #[]
  for (query, response) in r.rows.zip rows do
    for field in ["path", "index", "candidate", "priority"] do
      unless (← IO.ofExcept (query.query.getObjVal? field)) == (← IO.ofExcept (response.getObjVal? field)) do
        throw (IO.userError s!"mismatched response field {field}")
    let status ← IO.ofExcept (response.getObjValAs? String "status")
    match status with
    | "proved" =>
      let actions ← IO.ofExcept (response.getObjValAs? (List StepAccounting.Action) "actions")
      let certificate ← IO.ofExcept (response.getObjValAs? Certificate "certificate")
      let used ← IO.ofExcept (response.getObjValAs? Nat "usedOperations")
      unless used == actions.length do throw (IO.userError "usedOperations differs from actions")
      let entry ← IO.ofExcept ((ProofAnswerData.replay query actions certificate).mapError
        (fun e => s!"proof {repr query.key}: {e}"))
      result := result.push (query, entry)
    | "unproved" | "unsupported" | "stopped" =>
      let reason ← IO.ofExcept (response.getObjValAs? String "reason")
      unless !reason.isEmpty && (← IO.ofExcept (response.getObjVal? "certificate")) == .null &&
        (← IO.ofExcept (response.getObjValAs? (Array Json) "actions")).isEmpty do
        throw (IO.userError "invalid unsuccessful response")
    | _ => throw (IO.userError s!"unknown answer status {status}")
  return result

private def tailKey (entry : LogicCertificateEntry) : List Nat × Nat :=
  (entry.path.drop 2, entry.index)

private def proofTable (b : Bundle) (m : Material) (targets : List (String × Nat))
    (file : System.FilePath) : IO (List (String × List (ProofQueries.Entry × LogicCertificateEntry))) := do
  let ix ← IO.ofExcept m.index
  let selection ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  let deps ← IO.ofExcept (coreEntries m ix coreLinks selection.core)
  let p ← IO.ofExcept (ranked m (← IO.ofExcept (selectInput m ix selection.bodies)) deps)
  let r ← IO.ofExcept (scanReport p b.deferred)
  let proofs ← readProofs r file
  IO.println s!"bundle {b.name}: replayed {proofs.size}/{r.rows.size} proved responses"
  targets.mapM fun (key, count) => do
    let some (_, pos) := b.deferred.zipIdx.find? (·.1 == key)
      | throw (IO.userError s!"target outside the deferred list: {key}")
    let rows := r.rows.filter (fun e => e.key.path.take 2 == [0, pos])
    let proved := proofs.toList.filter (fun (_, e) => e.path.take 2 == [0, pos])
    unless rows.size == count * 6 && proved.length == rows.size do
      throw (IO.userError s!"incomplete answers for {key}: {proved.length}/{rows.size}")
    let first ← proved.filterM fun (q, _) => do
      return (← IO.ofExcept (q.query.getObjValAs? Nat "priority")) == 0
    unless first.length == count && (first.map (tailKey ∘ Prod.snd)).eraseDups.length == count do
      throw (IO.userError s!"unexpected priority-0 keys for {key}")
    for (q, e) in proved do
      let some (orig, _) := first.find? (fun (_, ref) => tailKey ref == tailKey e)
        | throw (IO.userError s!"unmatched candidate key for {key}")
      unless q.sameContext orig do throw (IO.userError s!"candidate context differs for {key}")
    IO.println s!"{key}: {rows.size} replayed, {count} keys, operations={first.map (·.2.actions.length)}"
    return (key, first)

private def certify (m : Material)
    (proofs : List (String × List (ProofQueries.Entry × LogicCertificateEntry)))
    (input : Json) (deps : List FunEntry) : Except String Json := do
  let old ← input.getObjValAs? (List LogicCertificateEntry) "logicCertificates"
  unless old.isEmpty do throw "expected an empty certificate table"
  let p ← ranked m input deps
  let q := (CheckPreparation.prepare p.input p.materials.program).input
  let mut entries := []
  for (name, answers) in proofs do
    match q.defs.zipIdx.find? (·.1 == name) with
    | none =>
      unless deps.any (·.name == name) do throw s!"definition has neither a body nor a core key: {name}"
    | some (_, position) =>
      let report ← scanReport p [name]
      unless !report.incomplete && report.rows.size == answers.length * 6 do
        throw s!"query count or completeness changed for {name}"
      for (original, answer) in answers do
        let query ← report.rows.toList.filterM fun row => do
          return (← row.query.getObjValAs? Nat "priority") == 0 &&
            (row.key.path.drop 2, row.key.index) == tailKey answer
        let [row] := query | throw s!"missing or duplicate remapped key for {name}"
        unless row.sameContext original do throw s!"query context changed for {name}"
        entries := entries ++ [{answer with path := [0, position] ++ answer.path.drop 2}]
  LogicCertificateEntry.validate entries
  return input.setObjVal! "logicCertificates" (toJson entries)

private def contradictLength (index : Nat) : Refutation :=
  .consume (.derive (.combine [(index, 1), (10, 1)] ⟨List.replicate 10 0, -1⟩)
    (.closeLinear 11))

private def branchCertificate : Certificate :=
  .refute ((List.range 20).foldl (fun proof _ => .consume proof)
    (.cases (.consume (.closeAtom 3 10))
      (.cases (.cases (contradictLength 5) (contradictLength 4))
        (.cases (contradictLength 7) (contradictLength 6)))))

private def withCertificates (m : Material) : Except String Material := do
  let original ← m.input.getObjValAs? (List LogicCertificateEntry) "logicCertificates"
  unless original.isEmpty do throw "expected the unmodified capture with no logic certificates"
  let path := [0, 11, 1, 0, 0, 1, 1, 0, 0]
  let entries : List LogicCertificateEntry :=
    [⟨path, 1, branchCertificate, []⟩, ⟨path, 5, branchCertificate, []⟩]
  return {m with input := m.input.setObjVal! "logicCertificates" (toJson entries)}

private def total (c : Counts) : Nat :=
  c.functions + c.accessors + c.methods + c.implementations

private def summarize (b : Bundle) (s : Summary) : IO Unit := do
  unless s.agrees b do throw (IO.userError s!"counts disagree for bundle {b.name}")
  IO.println s!"bundle {b.name}: realized={total s.realized} accepted={total s.accepted} deferred={s.rejected.length} agrees=true"
  IO.println s!"rejected={s.rejected}"

def main (args : List String) : IO Unit := do
  let [number, input, builtins, operators] := args | throw (IO.userError "expected bundle and three files")
  let (b, targets) ← IO.ofExcept <| match number with
    | "1" => .ok (Bundle1.bundle, [])
    | "2" => .ok (Bundle2.bundle, [])
    | "3" => .ok (Bundle3.bundle, [("fn:1188", 1)])
    | "4" => .ok (Bundle4.bundle, [("fn:1165", 1), ("fn:1166", 1)])
    | "5" => .ok (Bundle5.bundle, [])
    | "6" => .ok (Bundle6.bundle, [("fn:187", 1), ("fn:1128", 6)])
    | "7" => .ok (Bundle7.bundle, [])
    | "8" => .ok (Bundle8.bundle, [("fn:1174", 1)])
    | _ => .error "unknown bundle"
  let m ← load input builtins operators
  let identity := fun input _ => .ok input
  if targets.isEmpty then
    let material ← IO.ofExcept (if number == "7" then withCertificates m else .ok m)
    summarize b (← IO.ofExcept (StandardBodyBundles.checkWith b material 1 identity))
  else
    let SomePath : System.FilePath := ⟨input⟩
    let some root := SomePath.parent >>= (·.parent)
      | throw (IO.userError "capture directory has no parent")
    let proofs ← proofTable b m targets (root / s!"answer{number}.json")
    let keys := targets.map Prod.fst
    let closed := {b with deferred := b.deferred.filter (!keys.contains ·)}
    let multiplier := if (← IO.getEnv "R50_CLOSE_PRODUCTION") == some "1" then 1 else 10
    let useAnswers ← IO.getEnv "R50_CLOSE_NO_ANSWERS"
    let table := if useAnswers == some "1" then identity else certify m proofs
    IO.println s!"multiplier={multiplier}, targets={keys}, expected deferred={closed.deferred}"
    summarize closed (← IO.ofExcept (StandardBodyBundles.checkWith closed m multiplier table))
```

</details>

<details>
<summary>Rust の標準本体の照合台本</summary>

`T/RustBodies.rs` を、上と同じ `-L dependency="$deps"` と `--extern benitoite=…` で `rustc --edition=2024` に渡し、`-o "$T/rust-bodies"` を指定する。実行器は `check_text` と `desugar_checked` を呼び、採取と同じ関数 ID を型検査の出力へ照合する。

```rust
use benitoite::base::BindingId;
use benitoite::modules::ModuleKind;
use benitoite::pipeline::{self, CheckOptions};
use benitoite::syntax::ast::Item;

fn main() -> Result<(), String> {
    let mut imports = String::new();
    for module in benitoite::prelude::STDLIB.iter().filter(|module| !module.prelude) {
        let prefix = if module.unofficial { "Unofficial." } else { "" };
        imports.push_str(&format!("import Benitoite.{prefix}{}\n", module.path.join(".")));
    }
    let result = pipeline::check_text("builtin-declarations.bnt", imports.as_bytes(),
        CheckOptions { require_main: false, deny_warnings: false });
    let errors = result.error_count();
    if errors != 0 {
        return Err(format!("{errors} diagnostics: {:?}", result.diagnostics));
    }
    let checked = result.program.ok_or("checked program missing")?;
    let _ = pipeline::desugar_checked(&checked).map_err(|error| format!("{error:?}"))?;
    let targets = [
        (973, "integer"), (980, "listOfLengthFrom"), (981, "listOfLength"), (982, "stringOfLength"),
        (160, "map"), (161, "mapFrom"), (162, "filter"), (163, "filterFrom"),
        (1184, "fromList"), (1187, "tail"), (202, "map"), (203, "filter"),
        (1149, "checkInteger"), (1162, "checkLength"), (1173, "checkIndex"), (188, "filter"),
    ];
    println!("check_text errors={errors}; desugar ok");
    for (id, name) in targets {
        let key = BindingId(id);
        let binding = checked.resolved.bindings.get(key).ok_or("definition binding missing")?;
        let module = checked.modules.get(binding.module).ok_or("definition module missing")?;
        let decl = checked.asts.iter().flat_map(|ast| &ast.decls).find_map(|top| {
            let Item::Fn(decl) = &top.item else { return None };
            (checked.resolved.decls.get(decl.id) == Some(&key)).then_some(decl)
        }).ok_or("function declaration missing")?;
        if binding.name != name || decl.body.is_none() || checked.types.skipped_bodies.contains(&decl.id)
            || checked.types.decl_types.get(key).is_none()
            || !matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib) {
            return Err(format!("fn:{id} {name}: missing checked standard body"));
        }
        let obligations = checked.types.refine_obligations.iter().filter(|obligation| obligation.def == key).count();
        if obligations != 0 {
            return Err(format!("fn:{id} {name}: expected zero Rust obligations, found {obligations}"));
        }
        println!("fn:{id} {name}: {:?}, body checked, refine_obligations={obligations}", module.kind);
    }
    Ok(())
}
```

</details>
