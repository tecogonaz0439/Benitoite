# Benitoite R60 段末レビュー

**総合判定　条件付きで可。** 篩型の判定経路と再試行の採用条件は開始版と対応している。一方、Rust が受理する別名の一部では比較用の交換データを作れず、Lean による P1 の確認がその手前で止まる。別名に渡す実引数の順序や重複によって、同じ効果を宣言したメソッド実装を Rust が拒否する例も再現した。比較台本には証明交換の途中結果を P1 違反として記録できる経路がある。既定の Rust CLI で開始版と先頭版の1,361入力を比較したところ、受理から非受理への変化は0本、新規受理は予定された別名の5本だった。

| 対象 | 固定した版・範囲 |
|---|---|
| ブランチ | `review/r60-stage`。依頼書の先頭 SHA は未記入のため、取得時の先頭 `19a0b88a4f98c98182df38709fe191c9cee495f2` を採用 |
| 差分 | `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c..19a0b88a4f98c98182df38709fe191c9cee495f2` の第一親上の75コミット（取り込み32件）。R50 の道具の取り込みと、最後の R50.20tf3 を含む |
| P1 | 比較対象について Rust が型検査で受理したソースを、交換を通じて Lean の実入口も受理するという包含。以下で「拒否」とするには完了した対象の判定が必要 |

行番号とリンクはこの先頭版に固定した。「改造」は依頼書で指定された `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。既存の実験を引用する箇所には「保存記録」と付した。[対象コミット](https://github.com/tecogonaz0439/Benitoite/commit/19a0b88a4f98c98182df38709fe191c9cee495f2)

## 指摘

### 重 1　起点付きパスまたは secrets を効果に含む別名を Rust が受理しても、交換で停止する

`crates/benitoite/tests/desugar_export/atom_order.rs:187,228`、`exchange.rs:1636`、`builtins.rs:222`

`Eff` の右辺に `File.Read[P]` と `Http.Connect[E]` を置く。P に絶対パスを渡す代わりに `"{root}/data/**"` または `"{secrets}"` を渡すだけで、同じ二原子の交換結果を作れなくなる。corpus 19 は両方の記号的な範囲を規定している。[交換形式 07-04](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/07-quality/07-04-formal-semantics.md#L945)

**再現（先頭版）。** 次を `based.bnt` として `benitoite check based.bnt` に渡すと終了0。既存の書き出し試験に同じバイト列を渡すと終了101、`order effect atoms: unknown range` で停止した。第1実引数だけを `"{secrets}"` にしても同じ結果。対照の `"/data/**"` は Rust・交換とも終了0だった。失敗した二例では Lean に渡す corpus ができず、Lean の判定は得られない。

```benitoite
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Network.Http
type Eff[range P: path, range E: endpoint] = function() -> Unit uses File.Read[P], Http.Connect[E]
function sample(f: Eff["{root}/data/**", "api.example.com", 443]) -> Unit
  ()
end function

function main() -> Unit
  ()
end function
```

**最短の追試。** `formal-exchange` 機能を有効にした先頭版の CLI で、上記のソースをそのまま検査できる。

```sh
benitoite check based.bnt
benitoite formal-check based.bnt
```

後者は終了3、`rust.status="accepted"`、`lean.status="notRun"`、`lean.detail.source="rustExport"`。Lean を起動する前に止まる。上記の終了101は、同じ入力を既存の Rust 統合試験 `scope_tables::at_entry::exports_at_entry_comparison` から書き出した場合のテストプロセスの値である。[CLI の書き出し経路](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/cli/formal_check.rs#L145)

単一の `File.Read` だけを含む別名でも、個別の効果行は通過するが、プログラム全体の候補原子を整列する段で同じ理由により終了101になった。[二原子の停止箇所](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/exchange.rs#L8548)・[一原子の停止箇所](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/named.rs#L710)・[候補原子の整列](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/builtins.rs#L222)

型を書き出す `eff_mode` は全原子を作った後で整列する。`scope::expression` は正しく `based` と `secrets` を出すが、`atom_order::range` が扱う閉じた範囲は従来の path・host・endpoint と Top に限られる。原子が一つの効果行では、この呼び出しに限り整列を省略する。開始版では二つの範囲パラメータを使う上の based・secrets は E0520・終了2。直接記述と単一範囲の対照は開始版でも Rust が受理し、交換が終了3だった。既存の制限が、R60 で新たに受理する形にも及んだことを前後の CLI で確認した。[範囲の書き出し](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/scope.rs#L89)・[効果の整列呼び出し](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/exchange.rs#L1632)・[対応が欠けた分岐](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/atom_order.rs#L187)

**修正案。** Lean の `Refinement.Atom.code` が拡張された原子を区別する規則と書き出し側を揃える。絶対パス、起点付きパス、secrets と同じ endpoint を組み合わせ、表層・コア・区間の原子の値と順序を照合したうえで `surfaceCheck` に渡す。原子の脱落で検査を通すと元の契約を検証できない。[Lean の原子の符号](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/Benitoite/Release/Refinement/AtomOrder.lean#L24)

### 中 1　別名展開後の効果の集合が正規化されず、等価なメソッド実装を拒否する

`crates/benitoite/src/typeck/decls.rs:368`、`typeck/traits/impls.rs:288`

`Double[P,Q]` の右辺を `function() -> Unit uses File.Read[P], File.Read[Q]` とする。trait `Reader[T]` のメソッド `read(value: T, f: Double[...])` と、`implement Reader[Integer]` の同じメソッドの `f` に下表の直接記述を用いた。実装本体はいずれも `()` である。

| trait 側の実引数 | 実装側の `f` の効果 | 先頭版の Rust |
|---|---|---|
| `"/a/**", "/a/**"` | `File.Read["/a/**"]` | E0711・終了2 |
| `"/z/**", "/a/**"` | `File.Read["/a/**"], File.Read["/z/**"]` | E0711・終了2 |
| `"/a/**", "/z/**"` | 同上 | 終了0 |

`map_ranges_effects` は添字を書き換えた列をそのまま `EffectSet` に戻す。同じ原子に潰れた場合の重複と、順序を逆転させた場合の逆順が残り、メソッド引数の型の構造比較で差になる。実際に実装照合のない入力を交換すると、同じ `File.Read` が表層・コア双方に2個残った。開始版では表の3形とも E0520・終了2だった。新しい形式のうち正順の対照だけが通り、残りはメソッドの照合まで進んで E0711 になる。さらに、実引数を閉じた範囲から二つのメソッド範囲変数 A・B に戻すと、開始版・先頭版とも `Double[A,A]` と `Double[B,A]` は E0711、`Double[A,B]` は終了0だった。集合を正規化しない問題は既存で、R60 が新たに許した閉じた実引数でも過剰な拒否を生む。添字の代入先自体は正しい。[別名の効果の代入](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/decls.rs#L368)・[メソッドの比較](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/traits/impls.rs#L288)・[効果原子の同一性](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/01-spec/01-07-effects.md#L57)

**修正案。** 範囲を置換した後に `EffectSet` の正規形を復元する。既存の添字具体化と同じ整列・重複除去を共有し、同一原子に潰れるケースと逆順のケースの両方で、直接記述と同じ契約を受理することを試験する。[既存の添字具体化](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/types/mod.rs#L355)

### 中 2　証明交換が完了する前の判定が、受理件数または P1 違反履歴に入る

`scripts/check/formal_plan.py:650,993,3558,3892,4353`

`_proof_cycle` は次の応答を待つ途中で異常終了すると、最後に読めた Lean 報告と終了理由を返す。`_surface_rows` はその理由があっても報告の `result.ok` から `lean.status` を決める。新しい `_p1_violations` は Rust・Lean の二つの status だけを見て失敗試行の履歴に残す。[交換を実行する箇所](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L3558)・[中間結果の保存](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L3892)・[行の分類](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L4353)・[違反履歴の条件](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L993)

**再現。** 保存済みの実入口報告と Rust 側を受理とした試験行を使い、先頭版の Python 関数を実行した。下表の「一致」はいずれも `mismatched` で、部分を合格として採用する後段の照合は働く。誤りはその前の意味付けと、再試行後に残す履歴にある。[使用した停止例](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50.20x/evidence/impl/test-proof-recheck.log#L17)

| 交換の終了 | 保存報告の `result.ok` | 現在の集計 |
|---|---|---|
| `selected-stop`、終了1、`failed / comparisonStepsExhausted` | `true` | `_counts` の `accepted` が1増える |
| `unaccepted-stops`、終了1、同じ理由 | `false` | `_p1_violations` が program キーを1件返す |

Lean が明示的に型付けの `error.kind:"unknown"` を返した保存例でも、同じ行生成を通すと `rejected` に分類され、違反キーが1件生じた。7手で `unknown`、8手で成功する既存の Lean 対照もある。[実入口の JSON 変換](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/SurfaceCheck/Main.lean#L10)・[手数の対照](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/tests/CertificateScan.lean#L321)

**先頭版の実入口報告でも確認。** `return-open` は照会発行直後に `collected / ok=false`。そこから応答器が停止したとする理由だけを与えると、現行の行生成・集計は `mismatched`、Lean `rejected`、違反キー1件とした。実際に正規の応答を与えた同じ照会（中3の72手）は `rechecked / ok=true` で `matched` になる。逆に実報告 `failed / ok=true`（74手）をそのまま失敗理由とともに渡すと、`mismatched` のまま受理件数が1増えた。集計試験では Rust の受理を仮定して1行の計画と空の周辺履歴を組み立て、Lean の結果には今回の実入口の値を使った。実行器全体での応答器停止の試験は、この環境で systemd の user scope を作れず完了していない。

**修正案。** 元の判定は証拠として保存し、交換の完了状態と失敗理由を独立に行へ渡す。必要な再検査に到達しなかった入力を `unknown` 等で表し、採否の件数と `attemptP1Violations` は終端の判定から作る。完了した本物の型拒否は、再試行が成功しても履歴に残す。上の二例と終端の真の拒否を対照にする。

### 中 3　D1 の「別候補」経路では、打ち切りの使用手数を検証しない

`formal/Benitoite/Exchange/ProofRecheck.lean:274`、`formal/SurfaceCheck/Batch.lean:615`、`scripts/check/formal_plan.py:4058`

07-04 は、証明書のない比較上限による停止では使用数が上限またはその1手前であることを両入口に求める。通常の任意義務の停止を確かめる分岐にはこの検査がある。一方、別候補の停止を交換失敗から外す分岐は、採用候補との差と `.ok none` だけで外せる。したがって「正規の打ち切りだった」という根拠が欠けても D1 が働く。[07-04](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/07-quality/07-04-formal-semantics.md#L107)・[単一入口](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/Benitoite/Exchange/ProofRecheck.lean#L274)・[一括入口](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/SurfaceCheck/Batch.lean#L613)・[応答の読者](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/Benitoite/Exchange/ProofAnswerData.lean#L140)

**再現。** 比較上限70の Python の合成検証 `_verify_proof_run` は使用数69・70だけを許し、0・null・68・71を拒否した。同じ数を与えた `formal_proof_compare.py` の前後比較は、D1 の非採用候補として六つすべてを通した。したがって正規の合成では不正な使用数を検出できるが、実入口と前後比較の判定基準は揃っていない。[合成時の使用数の照合](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L4058)・[前後比較の D1 判定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_proof_compare.py#L153)

**両実入口での再現。** 先頭版の `return-open` 試験で6件の照会を発行し、採用しない優先度1の応答だけを `status=stopped`・`reason=comparisonStepsExhausted`・証明書なしに変えた。上限は73。一括入口では自分で発行した照会への応答を読み、元の単一入口の結果を再利用していない。[再検査の試験入力](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/tests/test_proof_recheck.py#L322)

| `usedOperations` | 仕様に適合する停止 | `surfaceCheck` | `surfaceCheckAll` |
|---|---|---|---|
| 0・null・71 | いいえ | 各終了0・`rechecked` | 各終了0・`rechecked / matched` |
| 72・73 | はい | 各終了0・`rechecked` | 各終了0・`rechecked / matched` |
| 74 | いいえ | 終了1・`failed` | 終了1・`failed` |

74では双方の終了理由が `comparisonStepsExhausted`。単一入口の `result.ok` は6例とも `true` で、選んだ候補の型判定は共通して成功している。問題は、最初の3例で交換も完了したと報告する点にある。

**修正案。** 停止理由・証明書の不在・使用数を一つの検査で確かめ、その後に任意義務または別候補の例外を適用する。二つの Lean 入口、合成の検証、前後比較の台本に同じ境界値を与える。採用候補の完全な証明書表で型判定する仕組み自体に反例は見つからなかった。

### 中 4　元診断の符号・位置がともに空の入口で、C16 の取り違えを検出できない

`改造/r60/r60.21/verify_rejections.py:132,263,285`

`verify_rejections.py` は `noMainFile` の元の CLI 報告では入口と経路を照合する。一方、最終 C16 行を受け取ると、符号と一次位置の組 `(null, null)` を突き合わせて終了する。C16 行自身の `rust.detail` に残る入口名を使っていない。[元の入口との照合](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.21/verify_rejections.py#L132)・[C16 行の照合](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.21/verify_rejections.py#L285)

**再現。** 保存された R60 末の419拒否を元に C16 の入力を作り、`testdata/modules/c11-no-main` と `testdata/test/check_error` の `rust.detail` のディレクトリだけを入れ替えた。`--c16` は終了0で「拒否 419 行、未結合 0 行」とした。保存済み419行の正規データでは誤結合は見つかっていない。別の対照では、旧形式の通常診断の符号を違えると `--legacy-null` でも拒否した。

**修正案。** `noMainFile` では C16 の `detail` がそのキーに対応する入口の経路と一致することを要求する。可能なら構造化された入口パスを使う。また、同じ関数は拒否を抽出してからキーを一意化するため、既存の拒否に同じキーの受理行を足した420行も通った。検証対象の C16 のキーを先に一意化し、両方の取り違えを負例にする。[抽出と一意化](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.21/verify_rejections.py#L263)

### 中 5　RSS を監視する方式で、計測が失敗すると上限超過が正常終了になる

`scripts/check/formal_plan.py:3198,3304`

`_process_tree` は `ps` の終了状態を確認せず、出力のない失敗を空の木として返す。`_wait_child` は空の合計を0として処理を続ける。対象は macOS と、Linux で外側の scope 内にある子の監視。Linux の外側の cgroup による制限は別に働く。[プロセスの列挙](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L3198)・[監視方式の選択](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L3257)・[上限の判定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L3304)

**再現。** Python の実行器で、12 MiB を1秒保持する子に4 MiB の `watch` 上限を設定した。通常の `ps` では signal 9 とメモリ上限の理由が返った。同じ子で `ps` だけを終了1・標準出力空にしたところ、4回の計測が失敗しても、終了0・停止理由なしだった。これは比較器の型判定とは独立した、資源条件を守れたかの問題である。

**修正案。** 列挙の失敗を「使用量0」と区別する。子がすでに終了した場合を考慮しつつ、稼働中に計測できなければ子を回収し、実行環境の失敗として記録する。上限以下・上限超過に加えて、計測失敗を実行器の自己検査に入れる。

### 軽 1　E0474 の「既知の事実なし」が、失敗した葉の照会内容と食い違う

`crates/benitoite/src/typeck/context.rs:2723`、`typeck/refine_query.rs:258`

`refinement-o069-dependent-three.bnt` の引数 `c` の反変の比較で必要なのは `0 < v ⊢ b < v` である。診断は `b < v` と反例 `v = 1, b = 1` を表示しながら、`known facts: none` とも表示する。葉の照会には元の篩が入る一方、表示する事実は外側の `outcome.ctx` から集めている。R60.02 の単位記録では表示対象を閉包の文脈に限っており、利用者向けの文言にその限定が現れない。[試験入力](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/testdata/types/refinement-o069-dependent-three.bnt#L3)・[照会の生成](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/refine_query.rs#L254)・[診断の生成](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/context.rs#L2723)・[期待されている診断](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/testdata/types/refinement-o069-dependent-three.diag.json#L1)

**修正案。** 失敗した葉の照会から、元の篩と依存する引数を読める名前で示す。表示を外側の事実に限る設計を維持するなら、範囲が分かるラベルに直す。再現入力では反例も拒否判定も妥当である。

### 軽 2　check の起点観測が失敗すると work・tmp の未確定理由が変わる

`crates/benitoite/src/cli/check_report.rs:48,149`、`docs/design/06-tooling/06-01-cli.md:371`

`CheckObservation::observe` は実行環境の組み立て全体が失敗すると `env = None` にする。`observed_value` はそのとき、check では未登録と分かっている work・tmp にも `unavailable` を返す。06-01 が未登録の work・tmp・secrets に定める値は `notRegistered` であり、同じ経路でも secrets にはその値を返す。[06-01](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/06-tooling/06-01-cli.md#L371)・[観測](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/cli/check_report.rs#L48)・[理由の選択](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/cli/check_report.rs#L149)

**実 CLI で再現。** Unix で作業ディレクトリ名にバックスラッシュを含め、入力は同じ通常の絶対パスで指定した。通常ディレクトリからは main・test とも work/tmp/secrets が `notRegistered`。特殊なディレクトリからは work/tmp だけ `unavailable` になった。どちらも終了0で、効果の上限も同じだった。

**修正案。** check に登録がない起点は、他の起点の観測に失敗しても `notRegistered` にする。main と通常 test の両方で、同じ入力を観測成功・失敗の二つの環境に置いて比較する。

### 軽 3　別名の角括弧について、文法と診断の説明が実装の経路を区別していない

`docs/design/01-spec/01-02-syntax.md:1087`、`01-06-type-system.md:269`、`docs/design/02-impl/02-04-resolver.md:115`

01-02 の先頭字句による説明と生成文法では、実際の正例 `Api[R, "/data/**"]` を導けない。構文解析器は、名前で始まっても同じ角括弧に閉じた要素がある場合を先読みする。また、01-06 と 02-04 は要素の過不足を E0520 としているが、名前だけの角括弧は型引数側へ進む。[構文の説明](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/01-spec/01-02-syntax.md#L1087)・[名前だけの経路](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/syntax/parser/types.rs#L290)・[別名の個数の規定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/01-spec/01-06-type-system.md#L269)・[解決の規定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/02-impl/02-04-resolver.md#L115)

**実 CLI で再現。** path パラメータ二つをそれぞれ引数型に使う `Pair` に対し、正常な `Pair[P,P]` は終了0。欠けた `Pair[P]` は E0410、余る `Pair[P,P,P]` は3番目の P の位置で E0304。一方、`Pair["/a"]` と `Pair[P,"/a","/b"]` はともに E0520 だった。不正な4形はいずれも終了2。既存の混在の正例 `Api[R,"/data/**"]` は終了0だった。[混在の正例](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/testdata/types/alias-range-group-mixed.bnt#L4)

**修正案。** 先頭が閉じた要素、名前と閉じた要素の混在、名前だけ、の三形を同じ例で説明する。現在の符号を維持するなら、名前だけの過不足が通常の個数エラーへ進む条件を記し、R60 の説明を直す。文法表と生成文法の整備は既定の D10 にこの具体例を引き継ぐ。

### 軽 4　同名の二つの依存を `proofSteps.packages` の結果から識別できない

`crates/benitoite/src/pipeline/proof_steps.rs:169`、`cli/check_report.rs:198`

**再現。** 異なる別名 `First`、`Second` で、いずれも `package Kit` と宣言した二つの依存を取り込んだ。片方の `bump` にだけ篩の義務が1件ある。どちらの順序でも main の検査は終了0だが、宣言を入れ替えると公開配列の「package・件数」は `[(Kit,1),(Kit,0)]` から `[(Kit,0),(Kit,1)]` に変わる。内部では依存を別々に集計しており、件数は正しい。報告の利用者が義務のあった依存に戻るための識別子がない。[パッケージ別の集計](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/pipeline/proof_steps.rs#L169)・[公開する欄](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/cli/check_report.rs#L198)

**修正案。** `package` を保ち、パッケージ行と関数行を結び付けられる依存別名または設定ファイルの識別子を任意欄に加える。同名パッケージの順序を入れ替えても帰属を復元できることを試験する。

### 軽 5　入れ子の篩で、表示した修正案を値全体に適用できない

`crates/benitoite/src/typeck/text.rs:465,479`、`typeck/refinement_check.rs:68`

**再現。** `List[Integer]` の `xs` を `List[Integer{x | 0 < x}]` として返すと E0474・終了2となり、ヘルプは値に `Refinement.check` を使うよう案内する。返り値を `Result[List[Integer{x | 0 < x}], Refinement.CheckError]` にして `Refinement.check(value: xs)` を返すと E0401・終了2だった。この操作は最外層に篩を付けるため、要素の型は変換できない。診断は失敗した型の経路を持つので、その情報でヘルプを選べる。[ヘルプの付与](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/text.rs#L465)・[実行時検査の型の条件](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/refinement_check.rs#L68)

**修正案。** この例では各要素を検査して結果を集める方法を案内する。一般の入れ子に具体的な修正を示せないときは、外側の篩だけに適用できるヘルプを省く。

### 軽 6　未使用の host と型パラメータを同じ扱いとする説明には、宣言の限定が必要

`docs/design/01-spec/01-07-effects.md:27`、`crates/benitoite/src/typeck/decls.rs:3738`

01-07 は、未使用の host を許す理由に「未使用の型パラメータ」と同じ扱いであることを挙げる。別名で試すと、通常の型パラメータを使わない `type A[T] = Integer` は E0432・終了2、未使用の host を持つ既設の `alias-range-group-single.bnt` は終了0だった。別名の未使用検査は範囲パラメータを除外する。[設計上の理由](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/design/01-spec/01-07-effects.md#L27)・[別名の未使用検査](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/decls.rs#L3738)

**修正案。** 比較する対象を「関数の未使用型パラメータ」と書く。別名については、通常の型と範囲で未使用の扱いが異なる旨を 01-06 の規則に結び付ける。

### 情報　型パラメータと endpoint を併せ持つ既存経路で、不正入力が内部エラーになる

`crates/benitoite/src/resolve/scope.rs:193`、`crates/benitoite/src/typeck/decls.rs:1633,1755`

`type Mixed[T, range E: endpoint] = function(a: T, b: Http.RequestIn[E]) -> Unit` に `Mixed["api.example.com", 443]` を渡すと、先頭版は `alias type argument is missing in type checking`・終了3。型 T に対応する型引数がない。範囲だけを持つ別名の新しい分岐には入らないが、従来の分岐が範囲パラメータ1個として endpoint を認識した後、ホストとポートの字句2個を別名の総パラメータ2個と数えてしまう。開始版にも同じ入力を与え、内部エラー・終了3を確認した。

**修正案。** 通常の型引数の個数と正規化した範囲引数の個数を別々に照合し、型を展開する前に入力位置付きの診断を返す。開始版にも存在する経路のため、段の変更による退行とは区別して追跡する。[名前解決の既存経路](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/resolve/scope.rs#L193)・[型検査の個数の算定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/decls.rs#L1633)

## 依頼項目別の確認結果

| 観点 | 確認した内容 |
|---|---|
| (a) 別名と P1 | 名前解決と型検査はともに `accepts_scope_group` を呼び、値パラメータがなく、角括弧が空でなく、全宣言が範囲であることを確認する。両段とも `take_alias_argument` と `normalize_alias_argument` で宣言順に分ける。閉じた path・host と範囲変数は幅1、閉じた endpoint は幅2。実 CLI で正負の既設10件を確認した。入れ子 `Switch[P,Q] = Pair[Q,P]` に `"/a/**","/b/**"` を渡すと、表層・コアの双方で引数 left/right は順に /b・/a、効果 Read/Write も /b・/a だった。既設の `Multi` 宣言の Read・Write・Connect は `rvar 0,1,2`、`mixedRows` での適用後は Read=`rvar 1`、Write=`rvar 0`、Connect=固定の `api.example.com:443`。表層・コア・区間の三出力で原子列を照合した。[共通の条件](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/syntax/ast.rs#L275)・[幅の決定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/resolve/scope.rs#L513)・[型検査の呼び出し](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/decls.rs#L1858) |
| (b) 診断・会計と判定 | 旧 `combine_routes` と新 `chosen_route` の8分岐を対応付け、値側5状態（経路なしを含む）×型側4状態の20組で採用側の差は0だった。値側での早期成功を維持する。全節での再試行と、長い文脈を簡約する再試行では、採用する判定と葉の記録を同時に差し替える。分解の経路・束縛名は診断用の追跡で読み直す。契約の字面・出どころは報告作成時に読む。一方、葉の記録・集計には通常の検査でも費用がかかる。[経路選択](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/refine_check.rs#L969)・[再試行](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/context.rs#L3758)・[葉の集計](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/pipeline/proof_steps.rs#L148) |
| (c) 公開 JSON | 保存された診断 JSON 571ファイル・769診断を走査。E0519 の7件すべてに規定の9欄、残り762件では `data.scope` の出現は0。診断の実行例・保存例でも `known:[{"kind":"all"}]`（判明した Top）と配列全体の `null`（材料がない場合）を区別する。構文誤り E0201 は `proofSteps:null`、型検査済みの E0519 は `conditions.total:0`。main・通常 test・doc を実行し、版1の通常 test は `contracts` が各テスト、`proofSteps`・`limits` が各 target、doc 版2は追加欄なし。起点付き・secrets を旧 `bounds` に `all` と出すことで、未知欄を無視する読者は保守的な上限を保てる。任意欄の追加としての版1据え置きは妥当。[範囲の表示](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/diag/render.rs#L1037)・[互換用上限](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/cli/inspection.rs#L98)・[test の報告](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/cli/tools/test_runner/check_report.rs#L422) |
| (d) 期待と対応表 | 独立の起草から両検証台本を再実行し終了0。承認済み443行は起草442行と別承認の `budget-whole-inner` 1行。元と比べ7行の診断バイト数・SHA-256だけが変わった。新規92件は別表に残る。起草案の行削除・追加・`rust.status` 変更はいずれも拒否。対応表246行は両版の208符号を覆い、両版各419件（ゴールデン389、CLI 診断27、入口報告3）を復元した。`same` は必須の範囲判定の `notCovered`・`unknownSource`・`budgetExceeded` の3理由だけであり、ほかは `rustNarrower` 1、`noLeanCounterpart` 242。個々の入力が Lean で同じ採否になった件数はこの表から導けない。[期待の照合](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.23/verify_expectations.py)・[対応表](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.21/rejection-reasons.json) |
| (e) 設計・警告・整形 | W0405 の対象は IPv4 射影用の `::ffff:0:0/96` に全体が入る正規のホスト指定。W0406 は直接の `Scope.checkPathInAt` で、既知かつ正規な双方の起点が異なる場合に出る。全環境で不所属の組も含み、注記で区別する。W0405/W0406 の12入力を指定オプションで実行し、終了状態と診断 JSON 全体が期待に一致。依存先の W0405 は抑制され、入口の警告だけが `--deny-warnings` で昇格した。整形6件は期待出力とバイト一致し、再度の `fmt --check` も全件終了0。表示を共通にしない二例は、Lean 合成表の固定文 `expected refinement` と、実行時の期待型の節範囲変数 `[_]`（診断では宣言名）。J-R60-10 とその後の設計者判断に対応する。[警告の条件](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/src/typeck/checked_args.rs#L219)・[段末に記録された表示の例外](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/results.md#L350) |
| (f) 比較手順 | 方式3は絞った前提の証明書を元の番号へ戻し、元の全前提・目標で検査してから `proved` を返す。未証明、持ち上げ不能、検査失敗は残り予算で全前提へ戻る。Lean も元の照会とスロットで再生する。応答器の16試験を実行し、持ち上げ、キー・係数の復元、検証予算の不足の検出、深さ3の入力での全前提による再試行を含め全件成功した。方式3の手数配分を改める前（`99d4bc895`）と後の保存済み対照36入力を再集計し、すべてで応答文書の SHA-256 が一致した。前回証明できた照会が境界で打ち切られる可能性は残る。前後比較台本の自己検査は同じ照会の `proved → unproved`、採用候補の必須の停止を検出した。右から照会が消え右入口が完了した場合は別欄に残る。区間の逐次収集の自己検査では出力7件が一致し、末尾ヘッダーの食い違い・余分な JSON を拒否。模擬 scope の検査は他の実行を無視し、自分の残存 scope を検出。ビルド先の隔離・実行ファイルの SHA-256 の自己検査も通過した。[証明書の検査](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/crates/benitoite/tests/desugar_export/proof_queries.rs#L721)・[Lean の再生](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/Benitoite/Exchange/ProofAnswerData.lean#L94)・[36行の保存対照](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50.20tf/evidence/measure-b.jsonl)・[失われた照会の判定](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_proof_compare.py#L179)・[実行ファイルの照合](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/scripts/check/formal_plan.py#L826) |

## 実行の範囲と残る証拠

Rust はリポジトリ指定の 1.98.1、Lean は 4.34.1 を用いた。Rust の実行ファイルは交換を追試するため `formal-exchange` を有効にしてビルドし、通常の `check` は特記しない限り既定設定で実行した。実装・ゴールデン・承認済みの期待は編集していない。

**Rust CLI の前後比較（今回実行）。** 先頭版の `crates/benitoite/testdata` 配下の `.bnt` 全1,058本を同じファイルのまま、開始版と先頭版の `check --diagnostics=json` に一つずつ渡した。パッケージの一部も単独の入力として扱った。表の数値は入力本数である。

| オプション | 0 → 0 | 2 → 2 | 2 → 0 | 0 → 2 | 3 → 2 |
|---|---:|---:|---:|---:|---:|
| 既定 | 406 | 646 | 5 | 0 | 1 |
| `--deny-warnings` | 370 | 673 | 5 | 9 | 1 |

新規受理の5本は `alias-range-group-{path-endpoint,two-endpoints,mixed,single,effects}.bnt`。警告昇格時の終了0から2への9本は W0405 が7本、W0406 が2本だった。両設定で終了3から2になった1本は `@proofSteps` の整数溢れ。タイムアウトは0件。以下の追加別名はこの1,058本に含まない。

追加で、上の testdata を除く `crates/`・`formal/`・`tools/` の Git 追跡下のソース303本（順に244・3・56）を、両版ともリポジトリ直下から既定設定で個別に検査した。両版とも終了0が81本、両版とも終了2が222本。全303本で診断符号・重さ・主位置のファイルおよび開始・終了位置が一致し、29本では診断の出力バイト列が変わった。モジュールを独立の入口として与えた結果を含む。既定比較に用いたファイルは、二つの集合を合わせて異なるパスの1,361本である。

- **交換と Lean の受理（今回実行）。** 先頭版で `surfaceCheck` と `surfaceCheckAll` をビルドし、正例5本の corpus・builtins・stdlib を再生成した。二組の3ファイルの SHA-256 は段内の実行記録と6/6一致し、D-fix の coverage・interval-material も一致した。5本を各組の `surfaceCheck` に渡すと、既定（4,096手）と `--proof-steps 100000` の計10回すべてで終了0・`result.ok == true` だった。[3本の記録](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.18/results.md#L111)・[2本の記録](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/results.md#L277)・[D-fix の交換ハッシュ](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.d-fix/results.md#L63)
- **追加の別名4本（今回実行）。** 絶対パスと endpoint を持つ別名、同種の実引数を入れ替える入れ子、同一の `File.Read` 原子が重複する別名、二つの異なる `File.Read` を逆順で展開する別名についても、同じ2設定で `surfaceCheck` を実行した。8回すべて終了0・`result.ok == true`。同じ4ソースは公開の `formal-check` でもすべて終了0、Rust・Lean ともに `accepted`。中1のメソッド実装を伴わない入力で、重複・逆順だけによる Lean の拒否は観測しなかった。重1の起点付き・secrets の二例は、先頭版の Rust が受理した後、交換で停止した。

- **終了状態の境界。** `@proofSteps` に符号なし64ビットの最大値を指定すると終了0、その直後は E0201・終了2。E0481（係数の表現外）と E0475（手数上限）の既設入力はともに終了2だった。W0405/W0406 を含む診断16件で終了状態・JSON 全体が保存された期待と一致した。
- **形式化の変更範囲。** R60-L.01 の取り込み `793cb851` とその第一親だけを字句単位で照合した。Lean 62・Python 6ファイルの削除333行・追加327行がすべてコメントで、コメント・空白を除いたコードの差は0。R50.20x/tf は実際に再検査の制御を変更しているため別に評価した。[コメント差分の検査](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60-l.01/results.md#L56)
- **保存記録。** 群単位の実験では A の1,246本、B の1,228本で既定の受理／非受理の入れ替わりは0。D では書き出せた別名20件を実入口が受理した。対象と時点が異なるため、件数は合算しない。`8c37ce686` の work は Rust lib 2,174件、統合43ターゲット702件、Lean ビルドなどを含み終了0。段末指定の12ターゲットは345件成功・4件 ignored。tf3 取り込み後の `bd263bdd5` の work も終了0。段末 short の94点は、93点が判定不能、1点が閾値内だった。この測定から性能維持を判定できたのは1点である。[段末と取り込み後の検査](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/results.md#L358)
- **区間の分割と全比較。** tf3 は各入力行の原文を残し、最後に元のヘッダーも Lean の同じ読者へ渡す。観測と manifest の検査は独立し、それぞれ全行を走査する。保存記録では同一入力の `interval-0000` が分割後1,089,286,144 B、分割前12,388,528,128 B、保存物のハッシュ一致。これは当該部分の比較である。本レビュー環境では `formal_plan.py --self-test` の全体は Linux の user scope を作れず終了2。個別の台本・模擬 scope の試験結果を上記に示した。今回の先頭に対応する **F-CONN 全比較の最終結果は未受領**。K10 の F-CLOSE 新規入力・再利用指紋については R60.21 の申し送りがある。[分割処理](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/formal/tests/interval_source_compare.py#L26)・[実測値](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50.20tf3/results.md#L73)・[K10 への申し送り](https://github.com/tecogonaz0439/Benitoite/blob/19a0b88a4f98c98182df38709fe191c9cee495f2/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60.21/results.md#L34)

## 全体の判定

**条件付きで可。** R60 の受け入れ条件は次のとおりとする。

1. 起点付きと secrets をそれぞれ含む別名を、原子・添字を保って書き出し、同じ入力の `surfaceCheck` 受理を確認する。等価な効果を持つ別名と直接の型を同じメソッド契約として扱えることも確認する。
2. 未完了の交換を受理件数・P1 違反履歴から区別し、D1 の使用手数を両実入口で検証する。C16 の入口入れ替えと、メモリ監視に失敗した試行をそれぞれ検出する負例を通す。
3. 後送の F-CONN について、修正を含む道具・入力の版と SHA-256、前後の証明喪失、採用候補の停止、失敗・未到達の部分、再試行履歴を照合して記録する。判定可能になった個別結果を R60 の記録に追記する。

これまでに、同じ比較対象のプログラムについて Rust が受理し、必要な交換を完了した Lean の実入口が型として拒否する例は確認していない。
