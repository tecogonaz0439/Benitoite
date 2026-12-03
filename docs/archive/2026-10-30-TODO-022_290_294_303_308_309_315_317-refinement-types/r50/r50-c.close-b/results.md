# R50-C.close-b の結果

基準 B_WORK は `52996d30eee507d7f381798cbd789fd655d8bc9d`、ブランチは `m014/r50-c.close-b` である。結果の位置に関数の宣言型を書き出し、束 1〜8 の実現 550・受理 550 を確認した。通常入力の比較では、golden のうち四つのパッケージで Lean の判定が時間上限に達した。 [最終の束の件数](#最終の束の件数) [通常入力の最終比較](#通常入力の最終比較)

最初の試行では、空リストの長さを使う `List.map` と `List.filter` の証明書を得た。続く `None` の腕では、採取した表層の `match` に篩のない結果型が確定済みであり、腕の外で発行される含意照会に反例があった。当時の表層規則と採取入力を固定する条件で、ここを停止点とした。 [R50-C.close-a の結果](../r50-c.close-a/results.md) [設計者の決定](../../README.md)

編集したファイルは、この記録と、共通の解き手の `crates/benitoite/src/proof/search/atoms.rs` である。比較用の証明書は C4 の既存の `closed` の葉と反証の操作列で構成し、前の単位と同じ `logicCertificates` 欄から再検査した。

以下の「レビューの処置」より前の節は、各試行時点の記録である。レビュー後のファイルと検査結果は末尾の節に記す。

## 空リストの長さ

`len([])` が線形式の非零係数を持つ鍵であれば、探索に `len([]) = 0` の候補を加える。空リスト、リスト長、使用された鍵の三つを確認し、候補を生成する操作を数える。既存の `closed_true` で等式を検査し、証明書の検査器は元の前提とゴールに対して同じ葉を検査する。空リストの長さの等式が Lean の `Pred.closedTrue` で真であることも `decide` で確認した。 [Rust の探索](../../../../../crates/benitoite/src/proof/search/atoms.rs) [閉じた葉の健全性](../../../../../formal/Benitoite/Release/Refinement/BuiltinFacts.lean)

## 残る含意が成立しない理由

採取した `mapFrom` と `filterFrom` の `matchE.ret` は、外側と内側の両方で篩のないリスト型である。`NonEmptyList.tail` の `matchE.ret` も同じ形である。既存の `E_Match` は、その注釈を腕の期待型と式全体の型に使う。このため、腕の検査では `Option.None` と `Option.Some` の事実を使えるが、関数の戻り値の篩との比較は `match` の外側に置かれる。外側の部分型の証明では、新しい結果スロットの長さを、どの腕が返した値の長さにも結び付けられない。 [E_Match の規則](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean#L909) [実入口の独立検査](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckNoRangeClauses.lean#L688)

次表は束 3 の照会の優先度 0 から採った反例である。スロット番号は交換用に圧縮した後の番号であり、`Lᵢ` はスロット i のリスト長を表す。`NonEmptyList.tail` の Option 値の型と欄は採取された宣言に合わせた。三つの含意の否定を `Entails.sound` で証明した。

| 定義 | 照会の位置、番号 | 前提とゴール | 前提を満たしゴールを偽にする値 |
|---|---|---|---|
| `fn:161` mapFrom | `[0,1,1,0,0,20]`、0 | `L₁ + L₂ = L₃` から `L₀ = L₃` | `L₀=0, L₁=1, L₂=0, L₃=1` |
| `fn:163` filterFrom | `[0,3,1,0,0,20]`、0 | `L₁ + L₂ ≤ L₃` から `L₀ ≤ L₃` | `L₀=1, L₁=0, L₂=0, L₃=0` |
| `fn:1187` NonEmptyList.tail | `[0,5,1,1,0,0,20]`、0 | 入力の非空と `List.tail` の条件付きの結果契約から `L₀ = L₂ - 1` | `L₀=1, v₁=Option.Some([]), L₂=1` |

照会だけを変更して腕の事実を加えると、実入口が再計算する前提と一致しない。腕で元の関数の結果契約を検査するには、採取資料の表層注釈を生成・補完する箇所を対象に含めるか、`E_Match` の規則を改める必要がある。前者では、結果型を各腕の文脈へ移し、表層注釈の変更が脱糖後の本体を保つことを確認する必要がある。 [照会の文脈照合](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean) [既存の束縛補完と脱糖の一致](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingSource.lean#L99)

一時の対照入力で関数の結果の篩を `matchE.ret` へ移す試行も行った。`NonEmptyList.tail` では照会が腕に移り、`None` の腕の前提に `constructorIs … Option.None` が現れ、Rust は 12 件すべてを証明した。`mapFrom` と `filterFrom` では、外側と内側の `ret` を補った試行でも各候補で `type formation failed` が出た。対照入力の成否は、元の採取入力の受理件数に含めない。

## 残りの見込み

| まとまり | 結果と残る手順 | 能動時間の見込み |
|---|---|---:|
| 空リストの長さ | `List.map`・`List.filter` の 2 定義について応答と束の判定を確認した。 | 実施済み |
| `None` の腕 | 3 定義。既存の規則で注釈を補完できる範囲と、交換入力からの脱糖の一致を設計者・取りまとめが確認する。 | 不明。試行の結果、前回の 110〜220 分は更新が必要である。 |
| 集合・辞書の結果の大きさ | 3 定義。前の単位で調べた束縛の型と元の契約を結ぶ。実装・局所検査は未実施。 | 95〜195 分（前回の見込み） |
| Range の `Result.Error` の具体化 | 3 定義。実装・局所検査は未実施。 | 240〜480 分（前回の見込み） |
| Property の生成器と型の形成 | 4 定義。実装・局所検査は未実施。 | 345〜690 分（前回の見込み） |
| `NonEmptyList.fromList` | 1 定義。実装・局所検査は未実施。 | 60〜120 分（前回の見込み） |
| 局所の再採取、8 束の再検査、独立レビュー、受け入れ | 残りの実装を取り込んだ状態で実施する。独立レビューと受け入れは取りまとめの割り当てである。 | 不明 |

## 束の実現と受理

束 1・3・4・6・8 の 22 定義から比較用上限 40,960 で 292 件を再採取した。照会文書の SHA-256 は R50.09 の 5 件と一致した。新しい Rust の応答は `proved` 121、`unsupported` 89、`unproved` 74、`stopped` 8 である。束 3 の `proved` が 24 から 36 に増え、差の 12 件は `List.map` と `List.filter` の各候補に対応する。束 1・4・6・8 の応答は R50-C.close-a の記録にあるバイト数・SHA-256 と一致した。束 3 の応答は 23,591,777 バイト、SHA-256 は `bcbe34298a7d4ca17ee7b557437dd203f7f010eaf730516876d31f8792f7959c` である。 [照会の採取台本と SHA-256](../r50.09/results.md#束の証明書待ち22行) [応答の先行記録](../r50-c.close-a/results.md#再現用の台本と資料)

比較用上限で、束 3 の 36 応答を圧縮後と元のスロットの両方で再生した。`fn:160`・`fn:162` は、候補間で前提・ゴール・sort・上限が一致するため、各 6 応答から鍵を 1 件ずつ採った。操作数は順に 2,244 と 1,184 であった。先行する `fn:1188` の鍵と合わせ、項目別の判定、受理した定義の閉包、旧核への照合に渡した。束 1・2・5・7 には倍率 1 を、束 3・4・6・8 には倍率 10 を適用した。束 7 には先行の固定証明書を付けた。

| 束 | 実現 | 受理 | 受理待ち | 実入口の記録 |
|---|---:|---:|---:|---|
| 1 | 64 | 60 | 4 | `agrees=true`、終了 0、19.30 秒 |
| 2 | 72 | 72 | 0 | `agrees=true`、終了 0、31.17 秒 |
| 3 | 68 | 62 | 6 | `agrees=true`、終了 0、33.85 秒 |
| 4 | 75 | 72 | 3 | `agrees=true`、終了 0、35.46 秒 |
| 5 | 54 | 54 | 0 | `agrees=true`、終了 0、20.62 秒 |
| 6 | 70 | 69 | 1 | `agrees=true`、終了 0、39.51 秒 |
| 7 | 76 | 76 | 0 | `agrees=true`、終了 0、13.30 秒 |
| 8 | 71 | 71 | 0 | `agrees=true`、終了 0、24.31 秒 |
| 合計 | 550 | 536 | 14 | 目標まで残り 14 |

最初の採取から束 3 で新しい 2 定義の受理を得るまでの外側の時間は約 6 分であった。この後、候補を作る二操作の計上を追加して再採取・再検査した。能動時間の内訳は未計測である。

## 局所の検査

`T` は作業木の外の一時ディレクトリを表す。Lean を直接起動したコマンドでは `<repo>/formal` を作業ディレクトリとし、`LEAN_PATH=<repo>/formal/.lake/build/lib/lean`、`-M 12288` を指定した。Cargo では `CARGO_TARGET_DIR=<target>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を使った。ビルド着手時の空きは 68 GiB であった。表の時間は外側の時間である。

| 完了条件・検査 | コマンド | 終了と出力 |
|---|---|---|
| 照会の再採取 | `lean -M 12288 --run T/BundleQueries.lean N <入力> <組み込み> <演算子> T/bundleN.json`（N=1,3,4,6,8） | 各 0。`46・72・120・48・6 queries`。束 1 は `12 errors, incomplete=true`、ほかは `0 errors, incomplete=false`。採取資料は先行の 3 件の SHA-256 に一致する写しを用いた。 |
| Rust の応答 | `T/run-bundle T/bundleN.json`（N=1,3,4,6,8） | 各 0。292 行を返し、`proved=121`。束 3 の `fn:160`・`fn:162` は各 `proved=6`。 |
| 束 1〜8 | `lean -M 12288 --run T/RunBundles.lean N <入力> <組み込み> <演算子>` | 各 0。上表の `realized`・`accepted`・`deferred`・`agrees=true`。 |
| 証明書を除いた対照 | `R50_CLOSE_NO_ANSWERS=1 lean -M 12288 --run T/RunBundles.lean 3 <入力> <組み込み> <演算子>` | 1、10.22 秒。`fn:160` は `[0,0,1]`、`fn:162` は `[0,2,1]` で `type or certificate check failed`。 |
| 既定上限の対照 | `R50_CLOSE_PRODUCTION=1 lean -M 12288 --run T/RunBundles.lean 3 <入力> <組み込み> <演算子>` | 0、24.52 秒。`multiplier=1`、`realized=68 accepted=62 deferred=6 agrees=true`。 |
| 反例と空リストの等式 | `lean -M 12288 T/MatchResultCounterexamples.lean` | 0、0.60 秒。3 定理の公理は各 `[propext, Classical.choice, Quot.sound]`。空リストの等式の `decide` も成功した。 |
| 元の規則での注釈の対照 | `lean -M 12288 --run T/BundleQueries.lean 3 <対照入力> <組み込み> <演算子> T/variant.json`、`T/run-bundle T/variant.json`、同じ対照入力で `T/RunBundles.lean` | `NonEmptyList.tail` だけの対照は各 0。`78 queries, 0 errors, incomplete=false`、対象 12 応答を再生し、`realized=68 accepted=63 deferred=5 agrees=true`。三つを変えた形成の対照は照会収集が終了 0 で、本体の形成失敗 12 行を報告した。 |
| 既定の Lean ビルド | `lake build` | 0、0.71 秒。`Build completed successfully (2747 jobs).`、`declaration uses 'sorry'` と `sorryAx` は 0 行。 |
| A-L | `lean -M 12288 tests/CertificateScan.lean` | 0、2.19 秒。27 件の公理表示に `sorryAx` 0。`C2 sort compaction [0, 2], referenced sort, stopped proof, and query mismatch verified`、`closed and open reverse joins accepted; rejected forward certificates preserved (6 each)`。変更した Lean の定義は 0。 |
| 走査の生成物 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 0、出力なし。 |
| 証明書の再検査 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 0、15.95 秒。`mixed-recheck: … stage=rechecked`。sort を変えた正逆の対照は終了 2。構成子を変えた `recheck` は終了 1、`reason=rejectedCertificates`。 |
| 射影の固定例 | `python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck` | 0、2.28 秒。`record-recheck`・`record-strict` は終了 0、欄を除いた両対照は終了 1。 |
| 作業末の work、sandbox 外の試験、別機、全比較、独立レビュー | 取りまとめの割り当て | 未実施。 |

## 再現に使った差分

照会の台本と Rust の応答台本は、それぞれ R50.09 と R50-C.close-a のとおりである。Rust の台本は当該版の `cargo build -p benitoite --features formal-exchange --example answer_proof_queries --message-format=json` が示した rlib に結び付けた。束の検査台本は R50-C.close-a の `RunBundles.lean` のとおりで、束 3 の対象を `[("fn:160", 1), ("fn:162", 1), ("fn:1188", 1)]` にした。 `Bundle1` から `Bundle8` の import で読み込む定義と写しの定義の衝突を避けるため、写しを `Benitoite.Exchange.StandardBodyBundles.CloseB` に置いた。 `Material.index` の内部呼び出しも写しの `CloseB.index` に揃え、ルートの `main` は `CloseB.main` を呼ぶ。台本の引数は先行どおりである。 [先行の台本](../r50-c.close-a/results.md#再現用の台本と資料)

注釈の対照では、入力 JSON の `fn:1187` の本体で、先頭の束縛の後の `returnE.inner.matchE.ret` にヘッダーの結果の篩を写した。篩の自己スロット 0 を保ち、外側のリストの番号を 1 から 2 へ変更した。束の台本の束 3 に `("fn:1187", 2)` を足して実入口で検査した。三定義の対照では、`fn:161` と `fn:163` のヘッダーの結果の篩を外側の `match` に写し、内側の `match` では照合値・`Some` の欄・直前の実行結果の三束縛だけ外側の参照をずらした。これらの入力は対照だけに使った。

<details>
<summary>含意の反例を確かめる Lean の台本</summary>

```lean
import Benitoite.Release.Refinement.LogicSound

namespace Benitoite.Release.Refinement.CloseB

private def len (t : Term) : Term := .measure .listLength t
private def xsLen (i : Nat) : Term := len (.var i)
private def accumulated : Term := .add (xsLen 1) (xsLen 2)

private def model : ObservationEnvModel
  | 1 | 3 => some (.listValue [some .unitValue])
  | _ => some (.listValue [])

theorem mapFrom_match_result :
    ¬ Entails [.eq accumulated (xsLen 3)] (.eq (xsLen 0) (xsLen 3)) := by
  intro h
  have contra := h.sound model (by
    intro p hp
    cases List.mem_singleton.mp hp
    decide)
  have falseGoal : (Pred.eq (xsLen 0) (xsLen 3)).interpret model = false := by decide
  rw [falseGoal] at contra
  cases contra

theorem filterFrom_match_result :
    ¬ Entails [.le accumulated (xsLen 3)] (.le (xsLen 0) (xsLen 3)) := by
  let η : ObservationEnvModel := fun i =>
    if i = 0 then some (.listValue [some .unitValue]) else some (.listValue [])
  intro h
  have contra := h.sound η (by
    intro p hp
    cases List.mem_singleton.mp hp
    decide)
  have falseGoal : (Pred.le (xsLen 0) (xsLen 3)).interpret η = false := by decide
  rw [falseGoal] at contra
  cases contra

private def tailLength : Term := .add (xsLen 2) (.integer (-1))
private def tailModel : ObservationEnvModel
  | 0 | 2 => some (.listValue [some .unitValue])
  | 1 => some (.dataValue "Option.Some" [some (.listValue [])])
  | _ => none

private def tailPremises : List Pred :=
  [.or (.not (.constructorIs (.var 1) "Option.None")) (.eq (xsLen 2) (.integer 0)),
   .or (.not (.constructorIs (.var 1) "Option.Some"))
     (.eq (len (.field ⟨"Option", "Option.Some", 0, .list⟩ (.var 1))) tailLength),
   .lt (.integer 0) (xsLen 2)]

theorem tail_match_result :
    ¬ Entails tailPremises (.eq (xsLen 0) tailLength) := by
  intro h
  have contra := h.sound tailModel (by
    intro p hp
    simp only [tailPremises, List.mem_cons, List.not_mem_nil, or_false] at hp
    rcases hp with rfl | rfl | rfl <;> decide)
  have falseGoal : (Pred.eq (xsLen 0) tailLength).interpret tailModel = false := by decide
  rw [falseGoal] at contra
  cases contra

example : (Pred.eq (len (.listValue [])) (.integer 0)).closedTrue = true := by decide

#print axioms mapFrom_match_result
#print axioms filterFrom_match_result
#print axioms tail_match_result

end Benitoite.Release.Refinement.CloseB
```

</details>

## test-audit の作成時の関門

追加の対照は一時台本で実行した。既存の試験集合への追加は 0 件である。

| 問い | 空リストの証明書と束の実入口 | `match` の結果の反例と注釈の対照 |
|---|---|---|
| 守る振る舞い | 元の照会の空リスト長を証明し、既存の C4 で操作列を再生し、閉包の 2 定義を受理する。 | 実入口の証明書は同じ前提とゴールに対して健全であり、枝の事実はその腕の文脈で使う。 |
| 捕まえる退行 | 鍵の長さを任意の整数と扱う、候補間で違う文脈へ証明書を流用する、外部の証明書を実入口で使い忘れる。 | 腕の外で `Option.None` や結果の長さの同一性を仮定する、閉じた証明書を異なる入力へ移す。 |
| 既存の試験がこの失敗を捕まえない理由 | 先行の束では 2 定義を証明書待ちとしていた。固定例の初期値ではリスト長を定数に書き換えたゴールも使う。 | 既存の腕の固定例は、この三つの採取済み定義に対する外側の部分型の前提とゴールを調べない。 |
| 本番の差し込み口 | 追加なし。 `Bundle::solve`、`ProofAnswerData.replay`、`ProofRecheck.checkTable` を使った。 | 追加なし。既存の表層の読者と実入口、`Entails.sound` を使った。 |

## 固定例と Rust の回帰検査

固定例は `python3 -B formal/tests/test_<対象>_exchange.py -fv` で実行した。次の 9 コマンドはそれぞれ終了 0 で、全 94 試験が成功した。

| 対象 | 出力 | 秒 |
|---|---|---:|
| `width` | `Ran 4 tests … OK` | 30.82 |
| `named` | `Ran 13 tests … OK` | 60.78 |
| `extensible` | `Ran 22 tests … OK` | 101.72 |
| `try` | `Ran 9 tests … OK` | 76.31 |
| `batch2` | `Ran 8 tests … OK` | 15.54 |
| `batch3` | `Ran 6 tests … OK` | 27.64 |
| `batch4` | `Ran 15 tests … OK` | 71.02 |
| `range` | `Ran 9 tests … OK` | 17.37 |
| `batch5` | `Ran 8 tests … OK` | 56.92 |

空リストの等式を候補に足す初版で局所検査を始めた。その後、整数定数と等式の候補生成をそれぞれ一操作として記録するようにした。次表には最終差分で実施した検査を示す。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 0、64.68 秒。`Finished … in 1m 04s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、20.04 秒。`Finished … in 19.93s`。 |
| `cargo fmt --all -- --check` | 0、4.14 秒。整形差分の出力なし。 |
| `cargo test -p benitoite --lib` | 101、115.81 秒。`2131 passed; 6 failed; 34 ignored`。6 件はすべて `runtime::io::http::tests` のソケット作成で `Operation not permitted` と報告した sandbox の既知の失敗。 |
| `cargo test -p benitoite --test desugar_export --test refinement_domains --test golden --no-fail-fast` | 101、102.02 秒。`desugar_export` は `86 passed; 0 failed; 2 ignored`、`refinement_domains` は `80 passed; 0 failed`。`golden` は `1 passed; 1 failed`、`golden: 846 cases; differential (golden run and bench): 296 matched`。不一致は `testdata/network/` の 10 入力に限られ、各入力の Direct・Request の実行が `Operation not permitted (os error 1)` となった。ネットワークを使う部分は sandbox の既知の失敗である。 |
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 0、24.54 秒。`2 passed; 0 failed`。 |

lib のログは 199,061 バイト、SHA-256 `cd0548b6e0b3eb0a89fbf86431f1e77d0251d98a419f4242e8450cad6396324c` である。統合試験のログは 25,191 バイト、SHA-256 `6e9b8bfbf65c49bb272d395e901584eddb6a44409ce0cf02c228248dd24830a8` である。

指定の Rust 本体の差分走査は `git diff` が終了 0、`grep` が終了 1、該当 0 行であった。

```sh
git diff 52996d30eee507d7f381798cbd789fd655d8bc9d -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と申し送り

空リストの長さは、証明書の線形化を変更せず、既存の閉じた等式を枝に置いて証明した。証明書を出力する候補の生成と検査には比較用と本番の共通の解き手を使う。比較資料には、元の採取資料と SHA-256 が一致する写しを使った。採取資料そのものの再書き出しは未実施である。

`None` の腕の修正は、表層の結果型を生成・補完する範囲の判断が必要である。設計者・取りまとめへ三つの元の照会の反例と、注釈を補った `NonEmptyList.tail` が通る対照を渡す。次に、注釈を補う時点と、同じ元の本体の脱糖・型付けを保つことの検査を決める。他の 11 定義の実装は未実施である。

## match の結果型に関する再開後の確認

設計者は既存の交換欄 `matchE.ret` に篩付きの期待型を書く方針を決めた。追加の依頼では、注釈を Rust が対象の `match` に実際に下ろした期待型に限る。この条件を確認するため、標準の全モジュールを読み込む入力を `pipeline::check_text` に渡した。補助の利用者関数 `userMatch` は、非空のリスト引数を Boolean の照合の両腕で返し、同じ非空の篩を戻り値に宣言した。検査・脱糖は終了 0 だった。 [設計者の決定](../../README.md)

| 定義 | モジュール種別 | 関数の結果型の篩 | 外側から順に見た `match` の式の型の篩 | 篩の義務数 |
|---|---|---|---|---:|
| `mapFrom` | Prelude | あり | なし、なし | 0 |
| `filterFrom` | Prelude | あり | なし、なし | 0 |
| `NonEmptyList.tail` | Stdlib | あり | なし | 0 |
| `userMatch` | Entry | あり | あり | 3 |

`return_expr` は宣言された戻り値の型を `mark_expected_call` に渡す。そこから `match` の結果と腕に期待型を伝えるには、`expected_branch_destination` の `!skip_provenance` が必要である。`Body::new` は Prelude・Stdlib の本体で `skip_provenance` を設定する。従って 3 定義では、各腕の値を合流してから、その結果を関数の戻り値の型と比べる。書き手はこれらの `match` で、処理系が確定した式の型を `matchE.ret` へ書いている。 [モジュール種別による設定](../../../../../crates/benitoite/src/typeck/context.rs#L303) [期待型を採る条件](../../../../../crates/benitoite/src/typeck/generate.rs#L1614) [合流と戻り値の検査](../../../../../crates/benitoite/src/typeck/generate.rs#L3122) [書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L1829)

関数の戻り値に宣言された篩を比較用の書き出しで腕に適用するには、「その `match` に実際に下ろした期待型に限る」という条件について標準本体の扱いを決める必要がある。再開後に追記したファイルはこの記録である。書き手の修正、新しい負例の追加、残りのまとまりの実装、通常の書き出し全件の変更前後比較はいずれも未実施である。

### 既存の規則で注釈を検査する対照

前回の対照で `mapFrom`・`filterFrom` の内側の `match` に付けた注釈は、交換入力の段階で照合値のスロットを一つ余分に数えていた。既存の `Convert.toArms` がそのスロットを挿入するため、型に現れる外側の参照は、交換入力では `Some` の欄と `bind` の二つだけずらす。外側の `match` では 0、`NonEmptyList.tail` では先行する `bind` の 1 だけずらした。修正した一時入力により、前回の 12 件の形成失敗は解消した。 [交換入力から腕への変換](../../../../../formal/Benitoite/Exchange/Convert.lean#L730)

| 検査 | コマンド | 終了と出力 |
|---|---|---|
| Rust が確定した型の観測 | `rustc --edition=2024 … T/InspectMatch.rs -o T/inspect-match`、`T/inspect-match` | 各 0。`check_text errors=0; desugar ok`。標準の 3 定義と利用者の 1 定義の結果は上表のとおり。 |
| 一時入力の照会と Rust の応答 | `lean -M 12288 --run T/BundleQueries.lean 3 <対照入力> <組み込み> <演算子> T/queries.json`、`T/run-bundle T/queries.json` | 各 0。`90 queries, 0 errors, incomplete=false`。3 定義は順に `proved=18,24,12` で、対象 54 行がすべて証明済み。 |
| 一時入力で束 3 の受理と旧核照合 | `lean -M 12288 --run T/RunVariant.lean 3 <対照入力> <組み込み> <演算子>` | 0、35.99 秒。`replayed 72/90 proved responses`、`realized=68 accepted=65 deferred=3 agrees=true`。 |
| 既存の注釈の正負例 | `lean -M 12288 Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` | 0。`(B 引数) 受理（証明書なし）: true`、`(B 引数) 受理（証明書あり）: true`、`(B 引数 対照) xs: List[Integer] の拒否: true`。 |

`RunVariant.lean` は先に記した束の台本に `("fn:161", 3)`、`("fn:163", 4)`、`("fn:1187", 2)` を追加したもので、検査入口と外部証明書の形は同じである。対照入力は 1,310,604 バイト、SHA-256 `5da7ac7015a3664a29d32cdc9f1b73c2496a5206c39f5a2dca0975f1dae8f0ec` である。応答は 42,406,442 バイト、SHA-256 `dba5b815a85628730e60f75b519c109fc32094a8032d3f7cfe1f3653c44bf49c` である。この対照は注釈を与えた同じ表層規則の判定を確かめるもので、通常の書き出しによる集計は実現 550・受理 536 のままである。

## 宣言された関数の結果型の書き出し

書き手は、`return` の値がそのまま伝わる位置を脱糖の末尾位置と区別した。宣言の `Scheme.ret` を読み、関数の引数の後に入った値の束縛の数だけ参照番号を移して、`matchE.ret` を書く。戻り値に篩がなければ従来の書き出しを使う。照合対象、ガード、束縛の右辺、通常の実引数には結果型を伝えず、ラムダとプレースホルダの内側では外側の宣言を使わない。同じ書き出しを標準本体・利用者の本体に使う。変更した箇所は `exchange.rs`、`named_calls.rs` と、Lean の固定例 `ExpectedBranchEntryExamples.lean` である。 [書き手](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) [プレースホルダの境界](../../../../../crates/benitoite/tests/desugar_export/named_calls.rs)

新しい書き出しで、`mapFrom`、`filterFrom`、`NonEmptyList.tail` に対する 54 応答を再生し、実入口が 3 定義を受理した。束 1〜8 の `realized`／`accepted` は順に 64/60、72/72、68/65、75/72、54/54、70/69、76/76、71/71 であり、実現 550・受理 539・受理待ち 11 である。どの束も終了 0、`agrees=true` だった。比較用上限の倍率は前回と同じである。篩がある `Result` を返す Range の三定義と `NonEmptyList.fromList` でも結果の位置に注釈が入った。四定義は受理待ちである。

### 利用者の本体で見つかった型の差

次の入力は `pipeline::check_text` で終了 0、診断 0 である。Rust が内側の `match` に確定した型は `List[Integer]{r | List.length(r) = 1}` で、書き手が参照する関数の宣言型は `List[Integer]{r | 0 < List.length(r)}` である。`mark_expected_call` は `Expr::Block` を越えて期待型を下ろさない。Rust は `block` の中で型を推論し、`return` で二つの型を比較している。候補の書き手に置いた等値の検査では、この二つの型が一致しない。この位置に宣言の型を書いてよいか判断が要るため、集合・辞書の実装へ進む前に止めた。 [期待型の伝播](../../../../../crates/benitoite/src/typeck/generate.rs#L1510)

```text
function blockMatch(b: Boolean, xs: List[Integer]{r | List.length(r) = 1}) -> List[Integer]{r | 0 < List.length(r)}
  return block
    match b with
      case true -> xs
      case false -> xs
    end match
  end block
end function
```

集合・辞書については、本番の型検査を読むところまで行った。 `Set.map`・`Set.filter`・`Map.filter` では、`fromList` を呼ぶ式の確定型に「大きさは実引数のリストの長さ以下」という篩がある。後続の文から読む束縛の確定型は、ソースに書かれた篩のない型である。三定義の書き出し・Lean の推論の修正は未実施である。

### 検査と所要

| 検査 | コマンド | 終了と出力 |
|---|---|---|
| 実際の標準本体の採取 | `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` と同じ実行器 | 0、`1 passed`、`accessor: 108, inScope: 442, outside: 2`。 |
| 採取した照会と応答 | `lean -M 12288 --run T/BundleQueries.lean N <入力> <組み込み> <演算子> T/bundleN.json`、`T/run-bundle T/bundleN.json`（N=1,3,4,6,8） | 各 0、照会 46・96・144・48・6 件。束 1 は前回と同じ形成失敗 12 件。対象の三定義は順に `proved=18,24,12`。 |
| 束の受理 | `lean -M 12288 --run T/RunVariant.lean N <入力> <組み込み> <演算子>`（N=1〜8） | 各 0。束 3 は `replayed 72/96 proved responses`、`realized=68 accepted=65 deferred=3 agrees=true`。 |
| 注釈を満たさない腕の負例 | `lean -M 12288 Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean` | 0、`(A return match) 両腕が結果型を満たす: true` と `(A return match 対照) 偽の腕が結果型を満たさない: true`。負例は既存の `proofRejected` で義務の再検査での拒否を確認。 |
| 通常の golden の書き出し | 前後の実行器で `export_desugar_corpus --exact --ignored --nocapture`。出力から `random` の最初の行に至るまでの `golden` 全件を比較。 | corpus・builtins・stdlib・coverage がそれぞれ 832 入力で一致し、`excluded` と `scopeAcceptance` の差は 0。書き出された同じ Lean 入力に対し型付け規則の変更はない。 |
| 範囲の実ソース | `cargo test -p benitoite --test desugar_export export_range_sources` が含まれる全ターゲットを前後で実行し、出力ディレクトリを `diff -rq` で比較。 | 終了 0。33 ソース、`rust-observed.json` を含む全ファイルに差なし。 |
| Rust の書き出し・篩の領域 | `cargo test -p benitoite --test desugar_export --test refinement_domains --no-fail-fast` | 終了 0、`86 passed; 0 failed; 2 ignored` と `80 passed; 0 failed`。 |

腕の負例は、本体に明示の `returnE` と結果型の付いた `matchE` を持つ。偽の腕の値を 0 から −1 に変え、結果の整数篩 `0 ≤ v` を満たさなくした。既存の引数の位置の例は、この組合せを通らない。表層の独立検査が腕の検査を飛ばして注釈だけを受け入れる退行を捕まえる。本番の差し込み口は追加していない。

この再開で着手した最初の共通修正は、実際の束 3 の再検査までの外側の時間が約 13 分であった。次のまとまりの能動時間は前回の見込み（集合・辞書 95〜195 分、Range 240〜480 分、Property 345〜690 分、`NonEmptyList.fromList` 60〜120 分）であり、設計判断とその後の全件検査・独立レビュー・受け入れの時間は不明である。

標準本体の最終の採取資料で束 3 の照会を再採取し、受理の検査に使った照会文書と `cmp` で一致した。採取資料の本体は 1,313,497 バイト、SHA-256 `e1b7e9e21c843ad81af379fee3f3c608dedcaa9b1d3075638f6f1699e952c282`。組み込みと演算子の SHA-256 は最初の採取と一致した。束 3 の応答は 42,408,093 バイト、SHA-256 `7471eb2b7b32ebb75344442ee4eff109af720ca7f5abc82d999346c287e31588`。

`export_desugar_corpus` は golden 全件を比較した後も、生成入力 1,000 件の書き出しを続けた。基準のコマンドは 20 分の上限で中断し、進行中の候補も止めた。停止時の生成ソースのファイル数は基準 693、候補 362 であり、生成入力全件の比較は未実施である。どちらも書き出し全体の成功には数えない。大きな一時資料は比較後に削除した。

全ターゲットの `cargo build -p benitoite --all-targets` は終了 0、`Finished … in 49.39s`。 `cargo clippy -p benitoite --all-targets -- -D warnings` は終了 0、`Finished … in 20.01s`。 `cargo fmt --all -- --check` は終了 0、出力なし。 `lean -M 12288 tests/CertificateScan.lean` は終了 0、`2452 declarations audited, no unexpected axioms or sorryAx`。指定の Rust 本体の差分走査は引き続き該当 0 行である。

既定の `lake build` は終了 0、302.98 秒、`Build completed successfully (2747 jobs).`。 `sorry` の警告と `sorryAx` の表示は 0 行。 `cargo test -p benitoite --lib` は終了 101、`2131 passed; 6 failed; 34 ignored`（試験時間 110.59 秒）。失敗は前回と同じ `runtime::io::http::tests` の 6 件で、ソケット作成を拒まれる sandbox の既知の失敗である。独立レビューと作業末の work は未実施である。

## 宣言型の扱いと集合・辞書の受理

取りまとめの追記に従い、結果位置の `matchE.ret` と本番の式の確定型の等値検査を外した。結果位置には関数の宣言型を使い、Lean が各腕をその型で検査する。前節の反例の `block` 内もこの扱いに含む。

`Set.map`、`Set.filter`、`Map.filter` の `fromList` の呼出しには、結果の大きさは実引数のリストの長さ以下という確定済みの契約がある。基の型で注釈された単純な束縛を表層へ書くときにその契約を保持した。Lean の呼出しと束縛の検査が、値がこの型を満たすことを確かめる。後続の照会はその束縛の型から大きさの上界を得る。交換の欄と走査の定義の変更は 0 件である。

標準本体の再採取は終了 0、`accessor: 108, inScope: 442, outside: 2`。先行の台本による照会と Rust の応答は 5 束とも終了 0 であり、照会は 46・96・144・48・6 件であった。束 1 の形成失敗は 12 件であった。対象三定義の応答は各 `proved=6`。束の検査で圧縮前後とも再生し、同じ前提とゴールの候補から各 1 鍵を採った。操作数は `fn:202` が 2,371、`fn:203` と `fn:188` が各 2,115 であった。

| 束 | 実現 | 受理 | 受理待ち |
|---|---:|---:|---:|
| 1 | 64 | 60 | 4 |
| 2 | 72 | 72 | 0 |
| 3 | 68 | 67 | 1 |
| 4 | 75 | 72 | 3 |
| 5 | 54 | 54 | 0 |
| 6 | 70 | 70 | 0 |
| 7 | 76 | 76 | 0 |
| 8 | 71 | 71 | 0 |
| 合計 | 550 | 542 | 8 |

検査は全束が終了 0、`agrees=true`。`RunCollections.lean` は前節の束検査台本の対象に束 3 の `("fn:202", 1), ("fn:203", 1)`、束 6 の `("fn:188", 1)` を加えた。書き手を変更してから全束の再検査までの外側の時間は約 9 分であった。

| 残るまとまり | 定義数 | 能動時間の見込み |
|---|---:|---:|
| Range の `Result.Error` の具体化 | 3 | 240〜480 分 |
| Property の生成器と型の形成 | 4 | 345〜690 分 |
| `NonEmptyList.fromList` | 1 | 60〜120 分 |
| 生成入力の残りの比較、最終の局所検査、独立レビュー、受け入れ |  | 不明 |

### 通常の書き出しの前後比較

基準と候補で `export_desugar_corpus` と同じ入力の発見、`pipeline::check_path`・`pipeline::check_text`、`CorpusStream` を通した。一時の実行器では golden と、生成器 `generator::generate_formal` のシード 0〜999 を 100 件ずつ別コマンドにした。Rust の受理と `render_json_line` の診断を入力ごとに採り、入力名の集合と件数も確認した。基準の書き手は B_WORK から `git show` で得た。生成ソースのバイト列、診断、corpus・builtins・stdlib・coverage の四文書は、golden 832 件と生成入力 1,000 件で一致した。範囲の実ソースは `range_sources::export_range_sources --exact --nocapture` を両方で実行し、33 ソースと `rust-observed.json` を含む出力を `diff -rq` で比較した。終了 0、差分 0 件であった。

全シード区間が終了 0 であり、100 件の出力を各区間で確認した。集合・辞書の修正を含む版の所要は区間あたり 156.86〜217.70 秒、Range の書き手の候補も含む版は 218.93〜292.44 秒であった。両版で同じ入力を Lean へ渡す比較では差分が 0 件である。既存の `surfaceCheckAll` を基準の一括文書に適用する試行では、golden は `unknown builtin catalog key: Task.all`、シード 0〜99 は `unknown builtin catalog key: TaskGroup.open` で入力の読込みを拒否した。この一括試行から受理件数は得ていない。

### Range の調査と途中の検査

`Range.checkInteger`・`Range.checkLength`・`Range.checkIndex` の宣言型には、`Result` の成功側にレコードの篩がある。採取した表層の `Result.Ok`・`Result.Error` の型実引数では成功側が基の型であった。結果位置の構成子に同じ関数の宣言の成功型を具体化し、`Ok` の実引数は Lean の構成子の欄の検査に渡した。

三定義の `Refinement.check` では、Rust が採取した表層の入力と目標がどちらも基の型であり、核では空の検査を `Ok` を返す関数へ脱糖していた。書き手の候補では両者に同じ束縛型の成功側を使い、もとのレコードの欄の宣言を既存の `records` 欄へ加えた。Lean は構成値がレコードの篩を満たすことを検査する。この候補で束 4 の照会は 144 件から 114 件に減った。`CheckedIndex` の構成値では型変数 `T` の欄の値が受け手に含まれ、既存の C2 読込みは `missing sort for value slot 0` を六候補で報告した。

`CertificateIntegerProjection.lean` の候補は宣言で照合できた構成値のリスト欄だけを選び、その長さを読む。`encodedQuery_sound` は、任意の値の代入と観測環境で、簡約したゴールと各前提の意味が元と等しいことを示す。応答は簡約した C2 と、元の前提・ゴールの両方で再検査する。定理の単独検査は終了 0、`[propext, Classical.choice, Quot.sound]`。実入口の検査は継続中である。

| 検査 | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0、`Finished … in 1m 07s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回は `wildcard_enum_match_arm` で終了 101。型の分岐を書き直した再実行は終了 0、16.84 秒。 |
| `cargo fmt --all -- --check` | 終了 0、出力なし。 |
| `cargo test -p benitoite --test desugar_export --test refinement_domains --no-fail-fast` | 終了 0、順に `86 passed; 0 failed; 2 ignored` と `80 passed; 0 failed`。 |
| `cargo test -p benitoite --lib` | 終了 101、`2131 passed; 6 failed; 34 ignored`、120.82 秒。失敗は `runtime::io::http::tests` の六件で、sandbox の既知の失敗。 |
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了 0、出力なし。 |
| `lake build` | 20 分で中断、終了 130。最後の完了行は `[2155/2747] Built …StandardModelFieldGetters`。既存の生成物を使った再実行は継続中である。 |

指定の `git diff 52996d30eee507d7f381798cbd789fd655d8bc9d -- crates/benitoite/src | grep -E …` は今回も該当 0 行である。

### Range の再検査

標準本体を採り直した。採取した入力は 1,333,776 バイト、SHA-256 は `28e91199a528553cd3b88cdb7be4c1ebf8a7b74a9963895efe7fb745918e4035` である。束 4 の照会は `120 queries, 0 errors, incomplete=false` であった。もとの比較上限 40,960 での Rust の応答は `proved=89, stopped=19, unproved=12`。優先度 0 の 11 件は上限で停止した。別の試行で同じ前提とゴールに上限 250,000 を指定して証明書を得た。停止した応答を成功に置き換えず、別試行の検査段で記録した操作と証明書を、元の比較上限で再検査した。照会の圧縮前後の両方で 11 件が成功し、検査の操作数は 4,850〜19,773 であった。

先行と同じ `logicCertificates` 欄で、`fn:1149` に 11 鍵、`fn:1162` に 13 鍵、`fn:1173` に 9 鍵を渡した。以前の `fn:1165` と `fn:1166` の各 1 鍵も再検査した。束 4 は `realized=75 accepted=75 deferred=0 agrees=true`。束 1〜8 はすべて `agrees=true` であり、上の表から変わった受理件数は束 4 の 72 → 75 であった。合計は実現 550、受理 545、受理待ち 5 である。集合・辞書の再検査から Range の再検査までの外側の時間は約 54 分であった。このうち最初の既定ビルドで 20 分を使った。

| 残るまとまり | 定義数 | 能動時間の見込み |
|---|---:|---:|
| Property の生成器と型の形成 | 4 | 345〜690 分 |
| `NonEmptyList.fromList` | 1 | 60〜120 分 |
| 最終の局所検査、独立レビュー、受け入れ |  | 不明 |

## Property の結果

型形成の失敗箇所を一時の走査で調べた。`integer` のラムダ末尾と `stringOfLength` の関数末尾では、すべての腕に `return` があっても、書き手が `matchE.ret` に `Unit` を残していた。Lean の末尾の `return` は各腕を結果型で検査するため、`Unit` への部分型の検査に失敗した。明示の篩を含むラムダの宣言型と、関数およびラムダの末尾を追跡するようにした。

書き手は、引数に篩のない `Pair` と `Result` を結果位置で作るとき、実際に使った基の型に対応する宣言の篩を具体化する。明示型の `Gen` 束縛では、同じ型の篩をレコードの型実引数に使う。Lean は各構成子・レコードの欄を具体化して検査する。`listOfLengthFrom` の再帰の実引数では、同じ加算の応答を持つ既存の `%Integer.add.refined` の署名を束の演算子表で使う。`List.append` の契約と `len(acc)=k` に加え、加算結果が `k+1` であることを前提にできる。 [精密な加算の契約と応答](../../../../../formal/Benitoite/Release/Refinement/StandardOperatorPrecision.lean#L49) [値を二つ渡す加算の検査](../../../../../formal/Benitoite/Release/Refinement/Surface/OperatorPrecisionExamples.lean#L30)

実際の採取資料で束 1 は `135 queries, 0 errors, incomplete=false`。Rust の応答は `proved=56, stopped=24, unproved=55`。優先度 0 の停止 12 件は Range と同じ手順で別に証明書を得た。元の上限で圧縮前後の再検査に通り、検査の操作数は 7,755〜22,221 であった。四定義に順に 23・4・3・3 鍵を渡し、束 1 は `realized=64 accepted=64 deferred=0 agrees=true`。Range の再検査から束 1 の受理までの外側の時間は約 26 分であった。残る定義は `NonEmptyList.fromList` の 1 件である。

## NonEmptyList.fromList の照会

Lean の規則は空リストのパターンを除いた後の腕に、照合値の長さが正である事実を渡す。空リストをガードなしで除き、次の腕が照合値を変数一つで受ける場合に、照合値を既存の `bindValue` で型付けするようにした。ここでは元の局所リストと照合値の長さが等しい。次の腕の変数は照合値と同じ篩付きの型を持ち、その長さが照会で元の局所リストの長さと結び付く。値束縛の証明書は `bindingReflCertificate_entails` で健全性を得ており、実入口は同じ前提とゴールで証明書を検査する。 [パターンの除外](../../../../../formal/Benitoite/Release/Refinement/PathFacts.lean#L140) [値束縛の証明](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckValueBinding.lean#L44)

一時の走査による試行で、`fn:1184` の優先度 0 の照会は `[0,4,1,0,0,1,1,0,0,1]`、番号 0 であった。前提は、腕の変数・照合値・元のソースのリストの長さの等式と、空リストを除いた結果の不等式を含む。Rust は 3,879 操作で証明した。生成器で閉じた本体と開いた本体の走査へ同じ変更を写した。

## 追加した固定例の作成時の関門

1. `tests/CertificateScan.lean` の例は、構成値のリスト欄を読む照会から、使わない型変数の値スロットだけが除かれ、同じ証明書が元のゴールで通る契約を検査する。
2. リストの長さを読む欄を取り違える、射影の可否の照合を飛ばす、または簡約後だけで再検査する退行で失敗する。射影の照合を拒否した対照は `missing sort` による未完了を要求する。
3. 既存の整数欄の例にはリストの測度と sort のない別の欄の組合せがなく、既存の sort 圧縮例にも、簡約してから元の義務を再検査する箇所がない。
4. 既存の照会と応答の再検査を呼ぶ。処理系の本番の差し込み口を加えていない。

## 最終の束の件数

標準本体を採り直し、束 1・3・4・6・8 の全照会を作り直した。束ごとの行と種別の期待には既存の `Bundle1`〜`Bundle8` を使った。比較用の上限を適用した束では、各定義と閉包の実入口を同じ上限で検査した。全束が終了 0 であり、`agrees=true`、`rejected=[]` であった。元の 16 定義の受理を確認した。最後の束 3 では `fn:1184` の優先度 0 の 1 鍵を 3,879 操作で再検査した後、束の閉包が受理された。Property の束の受理から全束の確認までの外側の時間は約 23 分であった。

| 束 | 実現 | 受理 | 受理待ち | 照会 | Rust の `proved` / `stopped` / `unproved` | 圧縮前後の再検査を通過した応答 |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 64 | 64 | 0 | 135 | 56 / 24 / 55 | 68 |
| 2 | 72 | 72 | 0 | 対象 0 | — | — |
| 3 | 68 | 68 | 0 | 90 | 88 / 0 / 2 | 88 |
| 4 | 75 | 75 | 0 | 120 | 89 / 19 / 12 | 100 |
| 5 | 54 | 54 | 0 | 対象 0 | — | — |
| 6 | 70 | 70 | 0 | 48 | 48 / 0 / 0 | 48 |
| 7 | 76 | 76 | 0 | 対象 0 | — | 固定証明書 2 鍵 |
| 8 | 71 | 71 | 0 | 6 | 6 / 0 / 0 | 6 |
| 合計 | 550 | 550 | 0 | 399 | 287 / 43 / 69 | 310 |

束 1・4 の再検査の欄には、別試行で得て元の比較上限で検査した 23 証明書も含む。元の Rust の応答欄では、この 23 件を `stopped` と数えた。照会を採った 5 束は `0 errors, incomplete=false` であった。束 2・5・7 は既定上限とし、束 7 は先行の固定証明書を使った。 [先行の束検査と固定証明書](../r50-c.close-a/results.md#再現用の台本と資料)

### 最終の再採取と束の再検査

1. `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` で採取する。出力は `381 functions (including accessors), 349 builtin declarations, 84 implementations`、`accessor: 108, inScope: 442, outside: 2`、終了 0、`1 passed`。採取の三資料を作業木の外の一時ディレクトリ `T/capture/` に置く。
2. 先行の `BundleQueries.lean` と `run-bundle` を今回のソースで実行する。`lean -M 12288 --run T/BundleQueries.lean N <入力> <組み込み> <演算子> T/bundleN.json`、`T/run-bundle T/bundleN.json > T/answerN.json`。対象の束は 1・3・4・6・8 である。 [先行の応答台本](../r50-c.close-a/results.md#再現用の台本と資料)
3. 束 1・4 の優先度 0 で `stopped` の行を、前提・ゴール・sort・値スロット・鍵を固定して別に解く。別試行の `comparisonLimit` は 250,000 とする。証明書と、応答の操作のうち最初の `work` の phase が `checkCertificate` となった点からの同 phase の操作およびそこで作った ticket の作成・破棄を採る。作成順に ticket を 0 から付け直し、各 ticket の破棄と cleanup の一致を確かめる。元の `comparisonLimit` 内で、これらの操作と証明書を `ProofAnswerData.replay` に渡し、簡約前後の C4 を検査する。未完了と元の停止の行は元の件数に残す。
4. 先行の `RunBundles.lean` に次表の鍵を設定する。束 1・4・`fn:1184` は優先度 0 の照会すべてに重複のない応答があることを確かめる。他の定義では六候補の全件を再検査し、同じ文脈を確認する。証明書は先行と同じ `logicCertificates` に入れる。閉包ごとに準備し直し、パスの先頭二要素を定義の番号に合わせ、照会の文脈と鍵を再照合する。旧核照合で本体がない鍵は同じ閉包の旧核宣言を確かめる。実行は `lean -M 12288 --run T/RunFinal.lean N <入力> <組み込み> <演算子>`（N=1〜8）。各束は 22.31〜281.17 秒で終了した。照会がある束の所要は採取と応答も含む。

| 束 | 定義の鍵と証明書表の鍵数 |
|---|---|
| 1 | `fn:973` 23、`fn:980` 4、`fn:981` 3、`fn:982` 3 |
| 3 | `fn:160` 1、`fn:161` 3、`fn:162` 1、`fn:163` 4、`fn:1184` 1、`fn:1187` 2、`fn:1188` 1、`fn:202` 1、`fn:203` 1 |
| 4 | `fn:1149` 11、`fn:1162` 13、`fn:1165` 1、`fn:1166` 1、`fn:1173` 9 |
| 6 | `fn:187` 1、`fn:1128` 6、`fn:188` 1 |
| 8 | `fn:1174` 1 |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,337,347 | `fa7a40ae3218ec40eccc1d3c294595f3bc778b36965d8009d4d96394c468bd79` |
| `standard-bodies-builtins.json` | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| `standard-bodies-operators.json` | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| `answer1.json` | 45,884,319 | `d7f333a2917caf41a1438b5a20a06aed7e91a41f97cdd6a91f49078f1beae5d8` |
| `answer3.json` | 44,348,178 | `8084a382fd237e9e04b2e0e5d0ed11254394f2c1023a352318c2a7d0bfa9cd50` |
| `answer4.json` | 64,653,846 | `5b1d96b5d4e0d94657df59e9329ef8eba1dfd8975d5f40dcd78e2c08ff479e36` |
| `answer6.json` | 26,896,549 | `5748f9419d6b4a4fd5d8f11f83443a50142861ef3293c03bb98f14314fa18053` |
| `answer8.json` | 1,663,212 | `e410e3aa8d2dfce520c997897e1ba6da96b25b6024f6324866c8c77bfbcf4a26` |
| `with-bounded1.json` | 55,095,341 | `52022e3a6d3281b9c20cf519d23c82d16ea0cca11e0e5aeadc66ac08c8766d30` |
| `with-bounded4.json` | 70,351,258 | `b82299d4319dc9347999160f9aed1686744b0c9e496b70a03fd96b93c33f0d03` |

### 最終の局所検査

`<target>` は指定された Cargo の共有出力先である。Cargo に `CARGO_TARGET_DIR=<target>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を渡した。Lean の単独の検査は `<repo>/formal` で `LEAN_PATH=.lake/build/lib/lean` と `-M 12288` を指定した。

| 完了条件・検査 | コマンド | 終了と出力 |
|---|---|---|
| 既定ビルド | `lake build` | 0、`Build completed successfully (2747 jobs).`。最終実行は約 19 分 41 秒。 `sorry` の警告 0 件。 |
| A-L | `lean -M 12288 tests/CertificateScan.lean` | 0、`2472 declarations audited, no unexpected axioms or sorryAx`。 `C2 record length rechecked; the unapproved projection remained unsupported`。 |
| 走査の生成物 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 0、出力なし。 |
| 変更した Lean 定義の公理 | `lean -M 12288 T/ChangedAxioms.lean` | 0。 `#print axioms` を実行した 11 定義の公理は `propext`、`Classical.choice`、`Quot.sound` の範囲で、`encodedQuery` は `[propext]`。 |
| 照会と応答の再検査 | `python3 tests/test_proof_recheck.py .lake/build/bin/surfaceCheck`、`python3 tests/test_record_projection.py .lake/build/bin/surfaceCheck` | 各 0。 `handwritten` と `strict-positive` を受理し、`bad-premises`・`bad-ticket`・`strict-negative` を拒否した。 `record-recheck` と `record-strict` を受理し、`missing-field-recheck` は `rejectedCertificates`、`missing-field-strict` は `type or certificate check failed`。 |
| 結果型の注釈を満たさない腕 | `lake build` 内の `ExpectedBranchEntryExamples.lean` | `(A return match) 両腕が結果型を満たす: true`、`(A return match 対照) 偽の腕が結果型を満たさない: true`。 |
| 全ターゲット | `cargo build -p benitoite --all-targets` | 0、`Finished … in 2m 06s`。 |
| Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、`Finished … in 1m 05s`。 |
| 整形 | `cargo fmt --all -- --check` | 0、出力なし。 |
| Rust の書き出しと篩の領域 | `cargo test -p benitoite --test desugar_export --test refinement_domains --no-fail-fast` | 0。順に `86 passed; 0 failed; 2 ignored`（42.22 秒）、`80 passed; 0 failed`（20.41 秒）。 |
| lib 全件 | `cargo test -p benitoite --lib` | 101、`2131 passed; 6 failed; 34 ignored`（213.50 秒）。 `runtime::io::http::tests` の 6 件はソケット作成が `PermissionDenied` となる sandbox の既知の失敗。 |
| 独立レビュー、work、sandbox 外の試験、別機、改造全体の比較 | 取りまとめの割り当て | 未実施。 |

公理を確認した `T/ChangedAxioms.lean` は次のとおりである。

```lean
import SurfaceCheck.Main
open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
#print axioms IntegerProjection.predicate_sound
#print axioms CheckFormation.certificateProjectionCheck
#print axioms CheckSubtyping.LogicCertificate.projection
#print axioms CheckInfer.inferExprFuel
#print axioms CheckOpenInfer.inferExprFuel
#print axioms CertificateScan.ClosedInfer.draftWith
#print axioms CertificateScan.OpenedInfer.draftWith
#print axioms Benitoite.Exchange.ProofQueries.encodedQuery
#print axioms Benitoite.Exchange.ProofQueries.encodedQuery_sound
#print axioms Benitoite.Exchange.ProofQueries.report
#print axioms Benitoite.Exchange.ProofAnswerData.replay
```

Rust 本体の指定の差分走査は該当 0 行、`grep` の終了は 1 であった。`git diff --check 52996d30eee507d7f381798cbd789fd655d8bc9d` は終了 0、出力なしであった。

```sh
git diff 52996d30eee507d7f381798cbd789fd655d8bc9d -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

変更した Rust ファイルは `src/proof/search/atoms.rs` と `tests/desugar_export/{exchange,named_calls}.rs` である（`<repo>/crates/benitoite` 配下）。Lean では `Exchange/{ProofAnswerData,ProofQueries}.lean`、`Release/Refinement/CertificateIntegerProjection.lean`、`Release/Refinement/Surface/{CertificateDraftInfer,CheckFormation,CheckInfer,CheckOpenInfer,CheckSubtyping,ExpectedBranchEntryExamples}.lean`、`tests/CertificateScan.lean` を変更した（前 3 群は `<repo>/formal/Benitoite` 配下、最後は `<repo>/formal` 配下）。作業の記録は本ファイルである。

### 通常入力の最終比較

書き手の前後比較では、golden 832 件と生成入力 1,000 件について四つの交換資料と入力ごとの Rust の判定・診断がバイト単位で一致した。33 件の範囲の実ソースについては `rust-observed.json` を含む全出力が一致した。生成入力はシード 0〜999 を 100 件ずつ指定し、各区間について終了 0 と入力名 100 件を確認した。golden の corpus は SHA-256 `fba9311f9444352bb321ae147e2bcdd72644a15354c61089872dbd4b4cd2639c`、Rust の判定と診断の記録は SHA-256 `3610643cd939f495e752acdc264361c35e6ee70c118af405171a6898cc0a44eb` であった。

同じ交換資料を基準と候補の `surfaceCheckAll <corpus> <builtins> <stdlib> <report>` に渡した。出力は実行時間の欄を除き、終了コード、入力名と各定義の分類、拒否位置・理由を照合した。

| 入力 | 件数 | Lean の比較結果 |
|---|---:|---|
| golden | 832 | 828 件で前後一致し、このうち完全に検査した入力 369、読込みを拒否した入力 23、既存の除外 418、その他の検査結果 18 であった。定義と実装の分類は `matched=850`、`mismatched=20`。残り 4 件の判定は未確認。 |
| 範囲の実ソース | 33 | 書き出された 20 件は前後一致、完全に検査した入力は 19。1 件は準備段階で `standard body awaits a certificate: Benitoite.Scope.checkEndpoint`。C2 が出なかった 13 件は Rust の結果と書き出しの比較に含めた。 |
| 生成入力 | 1,000 | 100 件ずつでは、基準と候補の 10 区間がすべて終了 2、`unknown builtin catalog key: TaskGroup.open`。各入力を個別に `StandardDocument.readInputs` で読む診断でも、1,000 件すべて同じ拒否であった。前後で読込み関数と交換資料は一致した。Lean の型検査まで進んだ入力は 0 件。 |

golden の一括実行では、100 件の区間が 20 分の上限内に結果を返さなかった。96 件を 24 件ずつに分けると前後一致した。次の 4 件は一入力ずつにしても、前後どちらも約 1,135 秒で `TimeoutExpired`、報告ファイルなしであった。いずれも Rust の判定と交換資料は前後一致した。Lean の受理件数の比較には含めていない。

- `testdata/packages/json-wasm-same`
- `testdata/packages/json-pure-same`
- `testdata/packages/json-pure-depth-array`
- `testdata/packages/json-pure-depth-object`

候補の `SurfaceCheck.Batch` の一時の写しで、各関数の検査開始を表示して同じ入力を試した。`lean -M 12288 --run T/BatchTrace.lean <corpus> <builtins> <stdlib> <report>` は `json-wasm-same` で `compare (fn:45)`、残りの三入力で `JsonChecks.Check.compare (fn:584)` の検査開始までを表示し、90〜95 秒で中断した。この試行から受理件数は得ていない。

完了した Lean の判定で受理が減った入力は 0 件である。golden の 4 件の再試行と、生成入力を Lean の型検査まで通す比較は未完了である。

Rust の解き手も含めて比較するため、作業木の外の写しで、Rust の変更三ファイルを `git show B_WORK:<path>` の内容に戻して同じ一時の試験を作った。 `cargo test -p benitoite --test desugar_export --no-run --message-format=json` で作った基準の実行器で、`r50_authorized_shard --exact --nocapture` を golden とシードの各区間に、`range_sources::export_range_sources --exact --nocapture` を範囲の実ソースに適用した。基準の写しには最初ライセンス二ファイルが不足しておりビルドが終了 101 となった。同じ版の二ファイルを加えた後は終了 0 であった。診断に含まれる作業木の根だけを `<repo>` にそろえて照合した。

| Rust 本体を含む比較 | 終了と出力 |
|---|---|
| golden | 0、`golden 832 diagnosticsDiff=0 exchangeSame=4/4 185.23s`。 |
| 生成入力 | 10 区間すべて 0。各 `100 diagnosticsDiff=0 exchangeSame=4/4`、177.91〜216.90 秒。 |
| 範囲の実ソース | 0、`range files= 115 diff=0 9.01s`。33 ソースと対応する診断・交換資料を含む。 |
| 共有出力先への候補の実行器の再作成 | `cargo test -p benitoite --test desugar_export --no-run` は 0、`Finished … in 36.35s`。 |

申し送りは、20 分の上限に達した golden 4 件の Lean の判定、生成入力の読込み制約、取りまとめに割り当てられた独立レビューと work である。

比較と再検査に使った大きな一時資料は削除した。

## レビューの処置

レビューの基準は冒頭の B_WORK である。上限を上げる探索を標準本体の束に限る決定、整数の測度の射影の簡約、書き出しの注釈の許可を適用した。 [独立レビュー](../../reviews/RV-R50-C.close-b.md) [設計者の決定](../../README.md)

### 重 1　探索と検査の上限

束 1・4 の対象 23 件は、40,960 操作の通常の比較用探索が停止した。独立の探索は上限 250,000、再生は元の 40,960 とした。 `standard_bundle_retry.py` は元の停止の応答を保持し、別試行の使用操作数と全操作列の長さを照合する。検査段の操作と同じ段で作った ticket の処分を取り出し、作成順に ticket を付け直す。 `StandardBundleCertificates.lean replay` は圧縮前後の照会で元の上限の検査を行う。再採取した束 1 の照会 135 件と束 4 の 120 件を使い、保存用の表とバイト単位で一致した。 [C3・C4](../signatures.md#c3-応答と証明書の表) [探索台本](../../../../../formal/tests/standard_bundle_retry.py) [照会・再生台本](../../../../../formal/tests/StandardBundleCertificates.lean)

次表の鍵は照会の定義別の本体内のパスと番号である。原文の照会パスの先頭二要素は束内の定義の位置である。探索と検査の操作数は別試行で得た値である。

| 束・定義 | 本体からのパス | 番号 | 探索と検査の全操作 | 検査段の操作 |
|---|---|---:|---:|---:|
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 0, 0, 1]` | 0 | 52,060 | 7,755 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 0, 0, 3]` | 0 | 64,133 | 10,943 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, 1]` | 0 | 103,695 | 11,530 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, 3]` | 0 | 123,129 | 15,335 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0]` | 5 | 117,375 | 13,145 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 0]` | 6 | 139,413 | 15,547 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 0, 0, 1]` | 0 | 209,577 | 17,298 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 0, 0, 3]` | 0 | 187,179 | 22,221 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 0, 0, 1]` | 0 | 143,193 | 14,930 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 0, 0, 3]` | 0 | 162,667 | 19,219 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 0, 1]` | 0 | 118,941 | 12,480 |
| 1 `fn:973` | `[1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 0, 3]` | 0 | 138,591 | 16,569 |
| 4 `fn:1149` | `[1, 0, 0, 2, 2, 2, 0, 0, 0]` | 0 | 77,537 | 8,223 |
| 4 `fn:1149` | `[1, 0, 0, 2, 2, 2, 1, 0, 1, 0, 0, 3]` | 0 | 53,272 | 9,820 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0]` | 6 | 51,429 | 5,495 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0, 2]` | 4 | 44,023 | 5,538 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0, 2]` | 8 | 65,666 | 6,701 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0, 2, 2, 0, 0, 0]` | 0 | 171,280 | 14,026 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0, 2, 2, 0, 3]` | 0 | 71,072 | 13,538 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0, 2, 2, 1, 0, 1, 0, 0, 1]` | 0 | 96,535 | 13,753 |
| 4 `fn:1162` | `[1, 0, 0, 2, 2, 1, 0, 2, 2, 1, 0, 1, 0, 0, 3]` | 0 | 160,883 | 19,773 |
| 4 `fn:1173` | `[1, 1, 0, 0, 2, 1, 1, 0, 1, 1, 0, 0, 0, 0]` | 0 | 46,088 | 4,850 |
| 4 `fn:1173` | `[1, 1, 0, 0, 2, 1, 1, 0, 1, 1, 0, 1, 0, 1, 0, 0, 3]` | 0 | 52,279 | 8,671 |

### 重 2　標準カタログと実入口

採取した注釈を `standard/generate.py` で標準カタログへ写した。公開の組込み名 `Map.replaceValues` と正規名の準備で使う内部名との対応を保持した。元の 552 行のうち本体 14 件が変わった。Range の三つのレコードの宣言も同じ入力から採った。 `Inventory.lean` の受理待ちは 0 行になった。 `StandardProofs.attach` は選択された標準本体の正規鍵から固定証明書を引き、準備後の関数の位置を使って C4 の鍵にする。利用者の入力の鍵と衝突する場合は拒否する。比較の再検査でも同じ固定証明書を使う。証明書は `CheckInput` と `ProofRecheck` が、各本体から得た前提とゴールで検査する。

証明書を添える標準本体には、束と実入口で同じ 40,960 操作を指定する。利用者のプログラムの既定上限と C2〜C4 の比較の上限は従来の定めを使う。標準本体の閉包が `listOfLengthFrom` を含む場合は、束と実入口で精密な整数加算を選ぶ。基の加算と精密な加算の応答は同じである。カタログが持つ演算子列自体には基の加算を記録する。 精密な加算が閉包に現れた場合、合成表の精密な結果の型と基の組込みの宣言から署名の照合用の行を形成する。利用者の入力が提出した組込みの照合は元の演算子の列で行う。

| ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `formal/Benitoite/Exchange/standard/catalog.json` | 1,879,545 | `00f1237e2f4927516f9051a7ef0fad2b6ab3349873d91133eed02a04440b051e` |
| `formal/Benitoite/Exchange/standard/bundle-certificates.json` | 5,164,517 | `1b322d44a90df26497b9fe11c2439ab1ba6d3b3d86484b95e208e9c918319e7a` |

証明書表は 23 本体の 94 鍵で、束 7 の固定 2 鍵を含む。ファイルでは同じ操作が続く箇所を操作の番号と回数で表す。読者は元の順で操作列へ戻し、付随するカタログの SHA-256 と `StandardDigest.lean` の同一性を照合する。C4 は既存の証明書と操作列で検査する。 [証明書表の生成器](../../../../../formal/tests/pack_standard_bundle_certificates.py)

再現には作業木の外の `T` を使い、Lean のコマンドは `<repo>/formal` から `lake-locked.sh codex-close-b env lean -M 12288 …` で実行する。Rust の採取は `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture`。 `T/capture/` に採取資料を置く。

1. `Benitoite/Exchange/standard/Keys.lean` を `--run` で実行し、`T/capture/catalog-capture.json` から `T/keys.json` を作る。 `python3 -B Benitoite/Exchange/standard/generate.py T/capture/catalog-capture.json T/capture/standard-bodies-input.json T/keys.json Benitoite/Exchange/standard/catalog.json` でカタログと digest を更新する。採取鍵の列を順序ごとに照合し、`CatalogKeys.lean` の digest を更新する。
2. `--run tests/StandardBundleCertificates.lean queries N <入力> <組み込み> <演算子> T/bundleN.json` で束 1・3・4・6・8 の照会を採る。Rust の `T/run-bundle` は close-a の応答台本を同じ Rust の版で作る。束 1・4 は `python3 -B tests/standard_bundle_retry.py N T/run-bundle T/bundleN.json T/answerN.json` を使う。他の束は `T/run-bundle T/bundleN.json > T/answerN.json`。 [Rust の応答台本](../r50-c.close-a/results.md#再現用の台本と資料)
3. `--run tests/StandardBundleCertificates.lean replay N <入力> <組み込み> <演算子> T/answerN.json T/fixedN.json` で再検査する。束 7 は先行の固定二鍵のパスから先頭二要素を除き、`fn:916` の配列として `T/fixed7.json` に置く。 `python3 -B tests/pack_standard_bundle_certificates.py Benitoite/Exchange/standard/catalog.json T/capture/standard-bodies-input.json Benitoite/Exchange/standard/bundle-certificates.json T/fixed{1,3,4,6,7,8}.json` で表を生成する。 [束 7 の固定証明書](../r50-l.06ak/results.md#束-7-の証明書)

`--run tests/StandardBundleCertificates.lean check N <入力> <組み込み> <演算子>` は束 1〜8 が各終了 0。受理数は 64・72・68・75・54・70・76・71、受理待ち 0、`agrees=true` が 8 件であった。

#### 決定 (c) の検査

L.06as の 25 入力を採り直した。通常プログラム 23 件は `export_desugar_corpus` と同じ入口で対象の名前を指定し、`check_named.py` の単独・全件入口と標準本体の閉包の照合を使った。 `generated-record-property` と `batch3/k3/scope` はそれぞれの既存の Rust 書き出しを実行した。 `old-ip` と `request-errors` は範囲の実ソースの試験に含めた。 [25 件の基準と内訳](../r50-l.06as/results.md#manifest-の局所照合)

| 対象 | 結果 |
|---|---|
| 通常プログラム 9 件 | `process_run`、`f15_list_functions`、`list_functions`、`l40-process-commands`、`l40-random-handled`、`todo-handler`、`bytes_l03_contracts`、`l40-collections`、`scope` が両入口で受理。各 `preparationFailure=0, mismatched=0, q11=0`。 |
| `generated-record-property` | `check_named.py` の両入口が受理。利用者の検査 30、標準の検査 92、準備拒否 0、型の不一致 0。manifest の証明書待ちを外した。 `check_named` 全体は既存の脱糖の既知差の件数で終了 1（期待 5、実際 1）。 |
| `batch3/k3/scope` | `check_batch3.py --rust-dir T/named-exports/batch3/k3 --report T/batch3-final.json` は終了 0、1 入力・5 定義・6 入口、準備拒否 0。 |
| 並行操作の 10 件 | `address-in-use.bnt` は `out of scope standard key: Benitoite.Network.Http.serve`。 `todo198-cancelled-accept-reregisters.bnt` は `unknown builtin catalog key: Task.withTimeout`。 `redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`unanswered-exchange.bnt` は `unknown builtin catalog key: Task.await`。 |
| `json-pure-depth-array`、`json-pure-depth-object`、`json-pure-same` | 各単独入口は準備を通過し型検査で終了 1。 `PureJson.Strings.readFrom (fn:734)` の `[0,25,1] type or certificate check failed`。 |
| `opaque-wrapper-key.bnt` | 単独入口は準備を通過し型検査で終了 1。 `structuralKeys (fn:43)` の `[0,0,1] type or certificate check failed`。L.06as で確認した拒否と同じである。 |
| `old-ip`、`request-errors` | 両方が単独・全件入口で受理された。前者の固定の標準本体の期待を `Scope.checkEndpoint`・`Scope.checkHost`・`stdlib:Benitoite.Scope.stringError` に更新した。後者は従来の `Http.clientRequest` 1 鍵で一致した。 |

指定された 25 件のうち受理は 11 件、並行操作で読込みを拒否したものは 10 件、型検査で拒否したものは 4 件であった。範囲の `python3 -B formal/tests/test_range_sources.py --exports T/range-sources --cli <target>/debug/benitoite --output T/full-range` は終了 0、`matched=17, mismatched=0, preparationRejected=0`。20 定義、実ソースの拒否 8 件、除外 8 件、診断の部分集合 26 入力・50 コマンドを照合した。

### 中 1〜3　文書と恒久試験

01-12 にはリストの長さの引数にある射影の簡約、07-04 には照会の簡約と sort の失敗・注釈の位置・照合値の束縛、02-05 には処理系と Lean が検査する射影の範囲を書いた。C2 の `missing sort` は、簡約後に参照が残る値スロットについて報告する。 [01-12](../../../../design/01-spec/01-12-core-calculus.md) [07-04](../../../../design/07-quality/07-04-formal-semantics.md) [02-05](../../../../design/02-impl/02-05-typechecker.md) [C2](../signatures.md#c2-問い合わせの形式と採否)

`export_annotation_rejection_sources` で実際の書き出しを作り、`test_result_annotations.py` で `match`、`Result`、`Pair`、`Gen`、`Set`、`Map` の各正負を Lean の実入口に渡した。 `Refinement.check` は `StandardBundleCertificates.lean refinement-contrast 4` で、採取した `Range.checkInteger` の二つの型引数の篩を保ち、構成値の下限を 1、上限を 0 にして拒否を確認した。 `list-contrast 3` は採取した `NonEmptyList.fromList` の空リストの腕を偽のガードで無効にする。後続の変数の腕からの非空の主張は型検査に拒否された。無変更の本体は束 3 と束 4 で受理した。

| 試験 | 守る契約 | 捕まえる退行 | 先行の検査で届かない理由 | 差し込み口 |
|---|---|---|---|---|
| `empty_list_length_proves_additive_identity` | `len([]) + len(xs) = len(xs)` を前提なしで証明し、証明書の再検査と操作の計上を通す。 | 空リストの契機を外す、または二つの探索操作の計上を省く。 | 既存のリスト長の試験は非負性を扱う。 | 本番の `decide_recorded` と既存の証明書検査を呼ぶ。 |
| `exported_match_result_annotations_follow_return_positions` | 結果位置だけが宣言の篩を持ち、局所値の番号を保つ。 | 末尾・腕の return・block への型の伝達漏れや、照合値・束縛の右辺・実引数・else なし・and の右辺・結果型の指定がないラムダ・部分適用の実引数への過剰な伝達。 | 既存の手書き Lean 例には Rust の位置の選択がなく、以前の通常 corpus でもこの書き出しを通る入力は 0 件だった。 | 既存の書き出しで型を読む。 |
| 注釈の正負 | 各注釈を使う本体は、腕・構成子・レコード・実引数・束縛の値をその型で検査する。 | 注釈を無条件で使う、または注釈を読み違える。 | 手書きの入力からは、書き出しで選んだ位置と型を照合できない。 | 実ソースの書き出し、採取資料、既存の Lean の検査を呼ぶ。 |
| 束 3 とガード付きの対照 | 空リストを除いた腕だけで、変数の長さに非空の事実を使う。 | 照合値の長さを束縛しない、ガード付きでも空リストを除く。 | リストの長さの単独の照会の試験は二つの腕を含まない。 | 既存の標準本体の採取と `CheckDeclarations.checkDef` を使う。 |
| 固定証明書と束 | 同じ標準の本体と閉包を実入口が再検査し、行をすべて実現・受理する。 | 誤った定義への証明書の付け替え、操作数・演算子・カタログの食い違いで失敗する。 | 一時の表はリポジトリの固定の証明書と入口を使わなかった。 | 固定証明書の読込み、既存の C4 と `CheckInput.checkCanonical` を呼ぶ。 |

隔離した B_WORK の Rust で solver の正例は `Unproved(UnsupportedKey)`、末尾の照合の書き出しは `Unit` となり、対応する試験が失敗した。現版から計上の二行だけを除いた対照では独立の証明書検査が通り、探索の操作列の検査が失敗した（期待 2 箇所、実際 0 箇所）。現版の同じ照会は Rust の既定上限 100,000 で 2,244 操作だった。

### 中 4　倍率 1 の対照

最終の固定証明書を使い、`--run tests/StandardBundleCertificates.lean production N <入力> <組み込み> <演算子>` で本番相当の 4,096 操作を指定した。N は 1・3・4・6 である。対象 16 本のうち 6 本が受理、10 本が `proof accounting stopped` だった。前節の 23 件の別試行とは別の集計である。

| 束 | 停止箇所 | 受理 |
|---|---|---|
| 1 | `fn:973 [0,29,1]`、`fn:980 [0,36,1]`、`fn:981 [0,37,1]`、`fn:982 [0,38,1]` | 0 件 |
| 3 | `fn:161 [0,1,1]`、`fn:163 [0,3,1]`、`fn:1187 [0,44,1]` | `fn:160`、`fn:162`、`fn:1184`、`fn:202`、`fn:203` |
| 4 | `fn:1149 [0,6,1]`、`fn:1162 [0,10,1]`、`fn:1173 [0,15,1]` | 0 件 |
| 6 | 0 件 | `fn:188` |

停止した定義について、固定の表にある操作列の長さも照合した。別試行の証明書を使った欄では検査段の操作数であり、全探索の操作数は重 1 の表に記した。

| 定義 | 4,096 を超えた固定の鍵数 | 固定の操作列の最大長 |
|---|---:|---:|
| `fn:973` | 23/23 | 40,943 |
| `fn:980` | 4/4 | 18,614 |
| `fn:981` | 3/3 | 20,255 |
| `fn:982` | 3/3 | 26,091 |
| `fn:161` | 2/3 | 39,195 |
| `fn:163` | 3/4 | 23,177 |
| `fn:1187` | 2/2 | 18,959 |
| `fn:1149` | 11/11 | 35,625 |
| `fn:1162` | 13/13 | 40,430 |
| `fn:1173` | 9/9 | 34,580 |

### 軽の所見

1. 生成器 `generate_formal` はシードにかかわらず `TaskGroup.open()` を持つ。J70-8 の範囲外の鍵なので、以前の生成 1,000 件はすべて交換の読込みで拒否される。Lean の型検査の受理数を比較できる入力は 0 件である。
2. 以前の全件入口で時間切れだった golden の 4 件には L.06as でも打ち切った入力が含まれる。今回の単独入口は JSON の 3 入力を `readFrom` で拒否した。 `json-wasm-same` と JSON 比較の全件入口の所要は未実施であり、検査性能の所見として取りまとめに渡す。
3. 冒頭に作業時点の記録とレビュー後の記録の境界を示した。以前の golden 828 件は前後で同じ報告を返した母数で、`matched=850` は Lean が受理した定義・実装、`mismatched=20` は取得した型の検査が通らなかった定義・実装の件数である。その他 18 入力は全定義・実装の受理に至らなかった 17 入力と、準備の拒否 1 入力である。
4. 07-04 に空リストを除いた腕の照合値を束縛する条件と再検査の根拠を記した。

### 最終状態の検査

精密な加算の設定を使う実入口の対照は、次のソースを `pipeline::check_text` と同じ通常の書き出しで採取した。単独・全件の両入口は終了 0、利用者 1 定義と標準 3 定義を受理した。 `Benitoite.Test.Property.listOfLength` と `stdlib:Benitoite.Test.Property.listOfLengthFrom` はともに `matched` である。また `old-ip` の実ソースを `surfaceCheck … --write-queries T/old-ip-queries --proof-multiplier 1` へ渡す対照は終了 0、`result.ok=true`、`stage=collected` だった。

```text
import Benitoite.Unofficial.Test.Property

function generate(gen: Property.Gen[Integer]) -> Result[Property.Gen[List[Integer]], String]
  return Property.listOfLength(element: gen, minimum: 2, maximum: 3)
end function
```

| 検査 | コマンド | 終了と出力 |
|---|---|---|
| 既定ビルド | `lake-locked.sh codex-close-b build` | 0、`Build completed successfully (2749 jobs).`、`wait=0s run=61s rc=0`。 `sorry` の警告 0 件。 |
| A-L | `lake-locked.sh codex-close-b env lean -M 12288 tests/CertificateScan.lean` | 0、`2473 declarations audited, no unexpected axioms or sorryAx`。 |
| 公理 | `lake-locked.sh codex-close-b env lean -M 12288 T/ChangedAxioms.lean` | 0。前節の 11 定義に `StandardProofs.attach`、`StandardBodies.select`、`CheckInput.bundleOperators`・`prepareCanonical`・`checkCanonical`・`proofRecheck_sound`、`ProofRecheck.withCertificates` を加えた。出力の公理は `propext`・`Classical.choice`・`Quot.sound` の範囲。 |
| 走査の生成器 | `python3 -I Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 0、出力なし。 |
| 照会と再検査 | `python3 -B tests/test_proof_recheck.py .lake/build/bin/surfaceCheck` と `python3 -B tests/test_record_projection.py .lake/build/bin/surfaceCheck` | 各 0。 `strict-positive`・`record-strict` は受理、`strict-negative`・`missing-field-strict` は拒否。 |
| 固定例 | `StandardBundleCertificates.lean list-contrast 3`、`refinement-contrast 4`、`test_result_annotations.py` | 各 0。空リストのガード対照と、`Refinement.check` の不正レコードは拒否。通常の書き出し 6 対の各正例は受理、各対照は型検査で拒否。 |
| Rust の全ターゲットと静的検査 | `cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 各 0。順に 55.63 秒、17.61 秒、出力なし。 |
| Rust の lib 全件 | `cargo test -p benitoite --lib` | 101、`2132 passed; 6 failed; 34 ignored`（116.97 秒）。失敗 6 件はすべて `runtime::io::http::tests` の `PermissionDenied`。sandbox の既知の失敗。 |
| Rust の統合試験 | `cargo test -p benitoite --test desugar_export --test refinement_domains --no-fail-fast` | 0。 `desugar_export` は `87 passed; 0 failed; 3 ignored`、`refinement_domains` は `80 passed; 0 failed`。 |
| シェルの構文 | `bash -n scripts/check-formal.sh` | 0、出力なし。 |
| work、sandbox 外の試験、別機、改造全体の比較 | 取りまとめの割り当て | 未実施。 |

指定の Rust 本体の差分走査には次の 2 行が出た。どちらも `proof/decide.rs` 内の新しい試験で、独立した sort の登録と試験で記録した操作列の件数の変換を確かめる。試験の外の行は 0 行である。

```diff
+        sorts.insert(TermVar::Bound(0), Sort::List).unwrap();
+            u64::try_from(log.actions.len()).unwrap()
```

レビュー後は、Lean の標準カタログと digest、束の在庫と検査、固定証明書の読込み、正規名の準備、照会の再検査、`formal/tests` の標準本体と注釈の試験・台本を変更した。Rust は `proof/decide.rs` と `tests/desugar_export` の試験・fixture・manifest、実行台本は `scripts/check-formal.sh` を変更した。設計書 01-12・02-05・07-04、C2〜C4、この記録を更新した。

再現と局所検査に使った大きな一時資料は削除した。

## 処置の確認への処置

条件 3 の停止条件に該当した。golden の Lean 比較で、基準で検査を通った入力が 2 件減った。この時点で実装と追加の検査を停止した。git の基準は `52996d30eee507d7f381798cbd789fd655d8bc9d` である。前後比較の基準には、この節の作業を始める前の作業木をビルドした比較器を使った。

### 受理が減った入力

同じ Rust の書き出しを両版の `surfaceCheckAll CORPUS BUILTINS STDLIB REPORT` に渡した。通常の入力を最大 20 件で分け、読込みで対象外の入力と所要の長い JSON の 4 件は 1 入力ずつに分けた。各コマンドの実行上限は 1,135 秒である。832 件のうち 828 件で両版の終了と報告が揃った。内訳は型検査に進んだ 386 件、Rust 側の除外 418 件、準備の拒否 24 件で両版とも同じであった。型検査に進んだ入力のうち、全定義を受理した件数は 369 件から 367 件になった。JSON の 4 件は両版の照合が未完了であり、受理に数えていない。

| 入力 | 基準 | 候補で新たに拒否した標準本体と位置 |
|---|---|---|
| `testdata/stdlib/l40-regex.bnt` | 全 19 定義を受理 | `stdlib:Benitoite.Regex.appendPart` `[0,14,1]` |
| `testdata/traits/standard-traits.bnt` | 全 21 定義を受理 | `stdlib:Benitoite.Trait.compareListsFrom` `[0,3,1]`、`stdlib:Benitoite.Trait.flatMapFrom` `[0,5,1]`、`stdlib:Benitoite.Trait.applyFrom` `[0,6,1]` |
| `testdata/packages/wasm-regex-same` | 利用者定義 `fn:46` を拒否。ほかの 31 定義を受理 | `stdlib:Benitoite.Regex.appendPart` `[0,24,1]`。基準と同じ `fn:46` の拒否もある |

追加の拒否の理由はすべて `type or certificate check failed` で、準備は両版とも通過した。各入力を含む 20 件の組の終了は表の順に `1 → 1`、`0 → 1`、`1 → 1` である。組の終了と入力ごとの判定は `outcomes` の `input`、`definition`、`category`、`error` を照合して区別した。書き出した corpus、組込み表、標準参照表、Rust の診断の SHA-256 は次のとおりである。両版が読む資料は同一であり、この処置で Rust のファイルは変更していない。

| 資料 | SHA-256 |
|---|---|
| `named-programs-corpus.json` | `25c58c96d255b9c58b90e26bec10f19b1dca1cf66d0a9a2dab1fb43759802f1d` |
| `named-programs-builtins.json` | `7e32c0a4426a93f27c3f21f3fc6543ad13e944a29ef97cf6d1acd7be0a080de3` |
| `named-programs-stdlib.json` | `046f83ed65eca54f28bac6b4f0a5eb8538ad43df4f40be8140655a1f222c8c30` |
| `rust-diagnostics.jsonl` | `c69aafba145c5fb8b33f06a1d367e5824c2987528b63b9a14b713ef43c93a303` |

### 条件ごとの状態

| 条件 | 候補の差分と検査の結果 |
|---|---|
| 1 | 正規名の準備で標準の関数と実装を記録し、照会の走査と実入口の再検査でその本体の倍率を 1 にした。C3 と 07-04 に、閉包内の標準本体の上限 40,960 と固定証明書の扱いを書いた。比較上限の対照は下記の準備の試験で未確認。 |
| 2 | `listOfLengthFrom` の鍵による演算子表の置換を外した。候補では、カタログから取り込む標準本体の `Integer` の二項加算を `%Integer.add.refined` の明示呼出しに写す。利用者の演算子表は `%Integer.add` を使う。適用範囲を 07-04 に書いた。この方式と上限の変更を同時に試しており、追加の拒否の箇所ごとの原因は切り分けていない。 |
| 3 | golden は上表のとおり。利用者の `records` とカタログの 3 件を連結する際の同名検査を加えた。golden 832 件に利用者のレコード宣言が 37 件（16 種）あり、3 件と同名の宣言は 0 件であった。採取した batch・範囲の入力には利用者のレコード宣言がなかった。候補の全組の試験の完了は下記の検査表を参照。 |
| 4 | `scripts/check-formal.sh` に Rust の標準本体の採取と束 1〜8 の `StandardBundleCertificates.lean check` を接続した。束 3 に別定義の証明書と位置ずれの対照を置き、`StandardPreparation.lean` に利用者の証明書の鍵の衝突とレコード重複の対照を置いた。実行の成否は下記の検査表のとおり。 |
| 軽 | `test_range_sources.py` の `DIRECT_GAPS` から `Benitoite.Scope.checkEndpoint` と `Benitoite.Test.Property.integer` を除いた。 |

本節で編集した Lean のファイルは、`Benitoite/Exchange/{CheckInput,ProofQueries,ProofRecheckSound,StandardModel,StandardProofs}.lean`、`Benitoite/Exchange/StandardBodyBundles/Check.lean`、`Benitoite/Release/Refinement/Surface/{CertificateScan,CheckInput}.lean`、`tests/{CertificateScan,StandardBundleCertificates,StandardPreparation}.lean` である（`<repo>/formal` 配下）。ほかに `formal/tests/test_range_sources.py`、交換の固定例の 21 JSON ファイル、`scripts/check-formal.sh`、C3、07-04 とこの記録を更新した。21 ファイルの変更は `standardTable.digest` を現行カタログと一致させる置換だけである。基準コミットの内容に同じ置換を施したバイト列と全件一致した。

### 実行した検査

| コマンド | 終了と出力 |
|---|---|
| `lake-locked.sh codex-close-b build Benitoite.Exchange.StandardBodyBundles.Check Benitoite.Exchange.ProofRecheckSound` | 0、`Build completed successfully (1170 jobs).`、実行 235 秒。 |
| `lake-locked.sh codex-close-b build surfaceCheck surfaceCheckAll desugarDiff builtinCheck coverageDiff coverageProgramDiff intervalDiff` | 0、`Build completed successfully (2420 jobs).`、実行 77 秒。 |
| 標準本体の書き出し `exchange::export_standard_bodies --exact --ignored --nocapture` | 0、`1 passed`。 `381 functions (including accessors), 349 builtin declarations, 84 implementations`。 |
| `lake-locked.sh codex-close-b env lean -M 12288 --run tests/StandardBundleCertificates.lean check 1 INPUT BUILTINS OPERATORS` | 1、`rejected bundle rows differ from the deferred rows`。 `fn:977 [0,33,1]`、`fn:978 [0,34,1]`、`fn:980 [0,36,1]`、`fn:986 [0,42,1]`。すべて `type or certificate check failed`。 |
| 同上の `check 7` | 1、同じエラー。 `rejectExtraFrom (fn:916)` の `[0,11,1] type or certificate check failed`。他の 6 束は未実施。 |
| `lake-locked.sh codex-close-b env lean -M 12288 --run tests/StandardPreparation.lean` | 1、`64:5: error: unexpected token 'from'; expected '(', ':=', 'rec', '|', identifier or term`。停止時の候補にはこの構文エラーが残る。上限・演算子・衝突・レコード重複の各対照は未実施。 |
| `formal/tests/test_{batch2,batch3,batch4,batch5,named,extensible,try,range,width}_exchange.py` | 両版で全 94 メソッドが成功。旧版の呼出しを分けた 136 組、計 1,525 呼出しの報告も時間欄を除いて一致した。 |
| `check_batch3.py --rust-dir DIR --report REPORT` と `surfaceCheckAll CORPUS BUILTINS STDLIB REPORT` | batch3 の k3・k4・t3・m1・g2・g3・b3 と batch4 の blocks の 8 組で前後一致。k4・g3 の厳密比較は各終了 1 で、後掲の既知 5 定義を両版とも拒否した。残る 6 組は終了 0。 |
| `python3 -B formal/tests/test_range_sources.py --exports DIR --cli CLI --output REPORT` と範囲の負例 | 基準側の範囲実ソースは 17 入力 20 定義の表層照合、拒否 8 件、除外 8 件、独立 16 群 26 定義、CLI 26 入力 50 コマンドを検査した。候補側の範囲実ソースは停止時に 108 呼出しの生報告まで取得した。完了の報告は未取得。候補側の範囲の負例の別実行は未実施。 |
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` と `bash -n scripts/check-formal.sh` | 各 0、出力なし。 |
| 既定 `lake build`、A-L、変更した定義の `#print axioms`、照会と再検査の試験 | 未実施。上記の対象ビルドの成功とは別に扱う。 |
| Rust の clippy・fmt・lib・`desugar_export`・`refinement_domains` | 未実施。本節の処置では Rust の差分を追加していない。 |

### 作成時の関門

| 試験 | 守る契約 | 捕まえる退行 | 既存の試験で届かない理由 | 差し込み口 |
|---|---|---|---|---|
| 束 3 の固定証明書の差し替えと位置ずれ | 捕捉した定義の前提・ゴール・位置で証明書を検査する | 別の定義の証明書を受理する、または位置を一つずらした鍵を使って受理する | 束の件数の正例では誤配置の拒否を観察できない | 採取した束の定義と既存の `CheckDeclarations.checkDef` を使う。試験専用の本番経路は加えていない |
| Range 閉包の証明書の衝突とレコードの同名 | 利用者の入力と標準本体を合わせる準備が、同じ論理証明書鍵と同じレコード構成子を拒否する | 連結順で既存の証明書または宣言が隠れる | 独立した証明書の再検査や既存の利用者入力には、標準本体の取り込みと同じ鍵を持つ例がない | 交換の既存の入力に一件を加え、`prepareCanonical` を使う。試験専用の本番経路は加えていない |
| 上限と加算の所属 | 同じ閉包にある標準本体と利用者本体が、それぞれの比較上限と加算を使う | 標準本体への倍率の再適用、または閉包にある標準本体への参照による利用者の演算子の変更 | 証明書と加算の個別の例では、両者が同一の閉包にあるときの違いを検査しない | 既存の `prepareCanonical` と本番が使う比較用入力の作成・脱糖を使う。試験専用の本番経路は加えていない |

負例の実行確認は未完了である。次の処置では、標準本体の加算を明示呼出しに写した影響と、上限の変更の影響を切り分ける。再現の最小対象は上表の golden 3 入力と束 1・7 である。準備の試験は `from` を局所変数名に使った構文エラーから再開できる。現候補は受け入れ条件を満たしていない。

### 次単位で扱う既知の拒否

いずれも準備を通過した後の `type or certificate check failed` である。次単位に渡す四つの入力と L.06as の六つの定義は、`structuralKeys` の 1 件が重なる。JSON の 3 件と `opaque-wrapper-key` の位置は前節の単独検査の記録である。k4・g3 は本節の基準と候補でも同じ位置と理由を確認した。

| 入力 | 定義と拒否位置 |
|---|---|
| `testdata/packages/json-pure-depth-array`、`testdata/packages/json-pure-depth-object`、`testdata/packages/json-pure-same` | 各 `PureJson.Strings.readFrom (fn:734)` `[0,25,1]` |
| `testdata/test/opaque-wrapper-key.bnt` | `structuralKeys (fn:43)` `[0,0,1]` |
| batch3 k4 | `recheck (fn:48)` `[0,5,1]`、`checkedValue (fn:49)` `[0,6,1]` |
| batch3 g3 | `lengthSummary (fn:44)` `[0,1,1]`、`indexSummary (fn:46)` `[0,3,1]`、`main (fn:50)` `[0,7,1]` |

## 追加の拒否の切り分け

単位の基準は `52996d30eee507d7f381798cbd789fd655d8bc9d` である。前節の停止時点の候補を起点に、加算の写し方を戻す対照と、比較の倍率を戻す対照を別々に試した。入力は `export_desugar_corpus` が書き出した三つの golden 入力であり、各対照で同じ交換資料を使った。

加算の写し方を戻す対照では、カタログから標準本体を読むときの明示呼出しへの変換を外し、以前の整数加算の演算子表を復元した。対象の三つの入力の閉包には `listOfLengthFrom` が含まれず、いずれも通常の整数加算を使った。`lake-locked.sh codex-close-b build surfaceCheckAll` は終了 0、`Build completed successfully (2326 jobs).`。作った比較器と候補の比較器で `surfaceCheckAll CORPUS BUILTINS STDLIB REPORT` を各入力に実行した。

比較の倍率を戻す対照では、候補の `prepareCanonical` が作った表と定義を共有し、`CertificateScan.comparisonInput` に記録した標準本体の指定を渡す場合と外す場合を調べた。倍率は両方 10 で、対象の実効上限は 40,960 と 409,600 である。 `lake-locked.sh codex-close-b env lean -M 12288 --run T/LimitProbe.lean CORPUS BUILTINS STDLIB` は終了 0。両方の比較用の入力で `CheckPreparation.prepare` と `CheckDeclarations.checkDef` を実行し、案内が持つ個々の証明書の判定も調べた。厳密な入口の 40,960 での判定も同じであった。

| 入力と標準本体 | 候補の拒否位置 | 加算の写し方だけを戻した結果 | 比較上限だけを戻した結果 |
|---|---|---|---|
| `wasm-regex-same` の `Regex.appendPart` | `[0,24,1]` | 受理。既知の利用者定義 `fn:46` の拒否は残った | 同じ位置で拒否。案内の論理証明書 10 件はすべて成立し、打ち切り 0。操作列の最大は 4 |
| `l40-regex.bnt` の `Regex.appendPart` | `[0,14,1]` | 受理。入力全体も終了 0 | 同じ位置で拒否。案内の論理証明書 10 件はすべて成立し、打ち切り 0。操作列の最大は 4 |
| `standard-traits.bnt` の `Trait.compareListsFrom` | `[0,3,1]` | 受理 | 同じ位置で拒否。案内の論理証明書 0 件 |
| 同入力の `Trait.flatMapFrom` | `[0,5,1]` | 受理 | 同じ位置で拒否。案内の論理証明書 0 件 |
| 同入力の `Trait.applyFrom` | `[0,6,1]` | 受理。入力全体も終了 0 | 同じ位置で拒否。案内の論理証明書 0 件 |

候補と上限だけを戻した対照の拒否はすべて `type or certificate check failed` で、`Check.ErrorKind` は `rejected` だった。標準本体を明示呼出しへ写すときに二つの引数を無名で渡していた。通常の位置引数は一引数の場合に限られ、二引数の呼出しに対して `CallOk` は契約の引数名を照合するため、変換後の呼出しを拒否していた。

### 修正と再検査

`formal/Benitoite/Exchange/StandardModel.lean` で明示呼出しに `left` と `right` を付けた。上の 5 件の標準本体はすべて受理に戻り、`l40-regex.bnt` と `standard-traits.bnt` は入力全体で終了 0 になった。 `wasm-regex-same` で残る拒否は基準と同じ `fn:46 [0,3,1]` である。 `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` では、通常の Rust 採取にある `%Integer.add` の行と合成表の結果型から、束で参照する `%Integer.add.refined` の照合用の行を形成した。以前の採取と現行の採取では 11 定義の書き出しに差があった。束の受理の確認には現行の Rust の書き出しを使った。カタログと固定証明書は前節のものを使った。

`formal/tests/StandardPreparation.lean` では、局所変数に予約語 `from` を使っていた箇所と、Range の固定証明書の鍵に不要な `stdlib:` を付けていた箇所を直した。 `lake-locked.sh codex-close-b env lean -M 12288 --run tests/StandardPreparation.lean` は終了 0。 `duplicate logic certificate key`、`duplicate record declaration when importing standard bodies`、`closure proof limits: standard=40960 user=409600`、`closure addition: standard=%Integer.add.refined user=%Integer.add` を確認した。設計書 07-04 には明示呼出しの引数名を追記した。Rust の追加の変更はない。

| 検査 | 終了と出力 |
|---|---|
| `exchange::export_standard_bodies --exact --ignored --nocapture` | 0、`1 passed`。段階内の書き出しは `442 inScope` と `108 accessor`。ほかに対象外 2 件。 |
| `lake-locked.sh codex-close-b env lean -M 12288 --run tests/StandardBundleCertificates.lean check N INPUT BUILTINS OPERATORS` | 8 束とも 0。実現・受理はいずれも束 1 から順に 64、72、68、75、54、70、76、71。合計は実現 550・受理 550・保留 0。束 3 の出力は `fixed certificates: another body's proof and a shifted position rejected`。 |
| `StandardBundleCertificates.lean queries 1 INPUT BUILTINS OPERATORS REPORT` | 0、`bundle 1: 135 queries`。 |
| `lake-locked.sh codex-close-b build` | 初回は 20 分の上限で中断、終了 130。中断前の最終表示は `[2745/2749]`。中断したロックの持ち主の終了を PID で確認してロックを外した。増分再実行は 0、`Build completed successfully (2749 jobs).`、実行 537 秒。 `sorry` 警告 0 行。 |
| `lake-locked.sh codex-close-b env lean -M 12288 tests/CertificateScan.lean` | 0、`2477 declarations audited, no unexpected axioms or sorryAx`。 |
| `lake-locked.sh codex-close-b env lean -M 12288 T/ChangedAxioms.lean` | 0、25 定義・定理。公理の出力は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0。 |
| `python3 -I Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 0、出力なし。 |
| `python3 -B tests/test_certificate_scan.py`、`python3 -B tests/test_proof_recheck.py .lake/build/bin/surfaceCheck`、`python3 -B tests/test_record_projection.py .lake/build/bin/surfaceCheck` | 各 0。 `all expected C2 and strict-entry outcomes reached`。 `strict-positive` と `record-strict` は受理し、`strict-negative` と `missing-field-strict` は拒否した。 |
| `python3 -B formal/tests/test_result_annotations.py SURFACE_CHECK EXPORTS` | 0。6 対で書き出しの原本を受理し、篩と値が食い違う対照を拒否した。 |
| `python3 -B formal/tests/test_range_sources.py --exports DIR --cli CLI --output REPORT` | 0、`status=passed`。17 入力・20 定義が一致し、拒否 8、除外 8。 `old-ip` と `request-errors` も一致した。 |
| `python3 -B formal/tests/test_range_rejections.py --exports DIR --output REPORT` | 0、`status=passed`。負例と受理の対照は 16 群・26 定義で、受理の対照 8 件、準備の拒否 0 件。 |
| `batch3::export_batch --nocapture`、`check_batch3.py --rust-dir DIR --report REPORT` | 書き出しは 0、8 件成功。8 組の厳密比較では k4 と g3 が終了 1 で、前節と同じ先頭の型検査拒否を報告した。ほかの 6 組は終了 0、六入口を確認した。 |
| `python3 -I formal/tests/test_{batch2,batch3,batch4,batch5,named,extensible,try,range,width}_exchange.py` | 9 系統で計 94 メソッド成功。extensible の初回はビルド中に `builtinCheck` が一時的に無く、2 対照で `FileNotFoundError`。再リンク後の再実行は終了 0、`Ran 22 tests`、`OK`。 |
| `bash -n scripts/check-formal.sh`、`git diff --check` | 各 0、出力なし。 |

通常の `surfaceCheckAll` で照合を終えた golden 828 入力は、実行時間を除いた全報告が前後で一致した。両版とも全定義を受理した入力は 369 件、不一致は 20 定義、Rust の判定による除外は 418 入力である。準備の拒否 24 件には、入力を一件ずつ分けた読込みの拒否 23 件を含む。

書き出しの `export_desugar_corpus --exact --ignored --nocapture` は golden 832 件の後に生成入力へ進み、1,140 秒で終了 124 となった。照合には、この実行で先に三文書への書き込みを完了した golden 832 件だけを使った。三文書の入力名と順序がすべて一致することを確認して 68 組に分け、生成入力の打ち切りを受理に数えなかった。組名順に各ファイルのバイト列をつないだ資料の大きさと SHA-256 は次のとおりである。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| corpus | 8,040,421 | `5f7be5ecbc51af54f503185b1d0dcf422b75503bd12a076d3007ede6a4c9fd60` |
| builtins | 861,110 | `2fd0b3ca7a3901e665da5783494f1a0099c8eb2d48ccc8f9fad815ccd2e37a10` |
| stdlib | 9,326,803 | `db7845f05da4ec15cb103642c4e1e632212a0ba0b43ff53c578196d7d4a13f93` |

残る JSON パッケージ 4 件では、通常の `surfaceCheckAll` が両版で入力ごとの上限 1,135 秒に達した。そこで `SurfaceCheck.Batch` の一時の比較器で、入力の準備、全宣言と閉包、末尾の照合、定義の番号、`checkDef` と `acceptDef` の呼出しを保ったまま、検査する定義の範囲を分けた。各入力の拒否を示す定義は、前後とも終了 1、同じ位置で `type or certificate check failed` だった。したがって全 832 入力で受理されていた入力の減少は 0 件と確認できた。

| 両版で拒否した入力 | 定義と位置 |
|---|---|
| `testdata/packages/json-pure-depth-array`、`testdata/packages/json-pure-depth-object`、`testdata/packages/json-pure-same` | 各 `PureJson.Strings.readFrom (fn:734)` `[0,25,1]` |
| `testdata/packages/json-wasm-same` | `PureJson.Strings.readFrom (fn:866)` `[0,28,1]` |

分割器を既知の 3 入力に範囲指定なしに相当する `0 1000` で適用した対照では、各入力の 19、21、32 行を含む報告全体が通常の比較器と前後とも一致した。JSON の 4 件では、各版の準備後の関数・実装の計 227 行のうち、照合が完了した 223 行がすべて一致した。未完了は `PureJson.Writer.writeFrom` の 4 行である。純粋版の 3 入力では `fn:785` の定義位置 47、Wasm 版では `fn:917` の定義位置 50 で、各定義を含む範囲の検査が 1,135 秒に達した。純粋版 array の候補では `47 48` で一つに絞った再試行も `checking fn:785 at 47` の後、`TIMEOUT 1135.01`、終了 124 だった。これらの 4 行は受理・拒否とも未確認とし、入力全体の判定は上表の完了した拒否に基づく。

試行用の基準を作る際は、標準本体の読込み・上限・固定証明書の適用を前節開始時の実入口の扱いに戻し、同じ Lake パッケージで比較器をビルドした。その後、基準の試行前に保存した候補のバイト列と、復元後のソースが一致した。 `lake build surfaceCheck surfaceCheckAll` は終了 0、`Build completed successfully (2343 jobs).`。指定された Rust 本体の差分走査は前節の試験 2 行と同じで、今回の追加行は 0。Rust の clippy・fmt・lib・通常の統合試験は今回未実施である。

## 作業末の work（取りまとめ）

基準は `52996d30eee507d7f381798cbd789fd655d8bc9d`。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 52996d30eee507d7f381798cbd789fd655d8bc9d --test desugar_export --test refinement_domains` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、spec_examples、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 206 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `87 passed; 0 failed; 3 ignored`、`refinement_domains` `80 passed; 0 failed`、`spec_examples` `7 passed` |
| 記録 | 生のログ 213,637 バイト、SHA-256 `f8aa68ad4c572f910cdc3700a586afac423e9a3b0a1c356de000f50ee717d068` |

独立のレビュー（[RV-R50-C.close-b](../../reviews/RV-R50-C.close-b.md)）は条件付きで可、処置の確認は条件付きで可で、その条件 1〜4 は処置した（条件 1 は設計者の決定）。条件 5（型検査で拒否される利用者のプログラムと L.06as の 6 定義）は次の単位 R50-C.close-c が受け持つ。

## 群 C のレビューの追試

空リストの長さの変更を含む版 `e71e52969` と、その前の `52996d30e` で、既定構成の `refinement_domains` を入力ごとに照合した。R50.09c の採取台本を同じように適用し、解き手の二ファイルを切り替えた。両版の試験の再コンパイルを確認した。 [採取と照合の台本](../r50.09c/compare-checks.py)

各版とも 80 試験が成功し、ファイル名とソースのバイト列が揃う 650 記録で、新規受理、新規拒否、全診断の差は各 0 件であった。既に記録したゴールデン、生成入力、範囲の実ソースでも Rust の新規受理と新規拒否は各 0 件である。

| 生の採取ログ | バイト数 | SHA-256 |
|---|---:|---|
| `52996d30e` | 2,013,578 | `3788a44ceae8392b8b21febe433abc005306a21e069a64953315a3ff8205b103` |
| `e71e52969` | 2,013,578 | `e2329365e3da73fa8212f4d74bf63c5afedd6730c6514f2a3b226961d57f358a` |
