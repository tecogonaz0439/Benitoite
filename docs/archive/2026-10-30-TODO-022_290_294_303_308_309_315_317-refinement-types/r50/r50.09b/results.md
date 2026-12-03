# R50.09b の結果

基準 B_WORK は `1ad9ad60ff031d4db50bd362f0d667ab6a95229d`、作業ブランチは `m014/r50.09b` である。変更したファイルは本記録のみである。変数を含むレコード構成値の欄と射影を結ぶ証明規則が Lean の検査器に必要と判断し、単位の停止条件に従って実装を保留した。通常の書き出しで、既定構成の Rust が受理するレコードを Lean の実入口が拒否することを確かめた。群 C の P1 候補である。 [起動単位](../units.md#r5009b-の本番の完了条件) [署名](../signatures.md#1-証明書)

## 射影の検査が止まる箇所

R50-L.07a の固定入力の鍵は `([0,0,1,0,0],0)` である。関係付きの4候補は14前提、通常の2候補は12前提を持ち、全候補に整数の値スロットが4つある。ゴールは `(0 < field(R, 0, R(var 1, var 0))) ∧ ((0 < field(R, 1, R(var 1, var 0))) ∧ True)` の形である。省略した値スロットの件数は0で、本番と比較の照会ごとの上限は100,000と1,000,000である。再検査は実入口を含む R50-L.07b の受け入れ済みの実行ファイル（SHA-256 `d1a640cec4969540489d1a56bb70a7782bbb4aadddccf479dcf46cc49547270e`）で行った。 [固定期待](../../../../../formal/tests/test_certificate_scan.py#L128) [L.07a](../r50-l.07a/results.md) [L.07b](../r50-l.07b/results.md) [L.07a のレビュー](../../reviews/RV-R50-L.07a.md) [L.07b のレビュー](../../reviews/RV-R50-L.07b.md)

| 入力または対照 | 実行と観測 |
|---|---|
| 元の固定入力 `certificate-scan record` | `surfaceCheck --write-queries …` は終了0、`stage=collected`、`result.ok=false`、照会6件。`answer_proof_queries` は終了0、全6件 `unsupported / UnsupportedKey`。14前提の4件は各11,750操作、12前提の2件は各6,463操作。`surfaceCheck --read-answers …` は終了1、`stage=failed`、`no progress: no new or changed pending query`、`result.ok=false`、失敗位置 `[0,0,1]`。 |
| 射影だけを欄の項に換えた照会 | 前提、値スロットと連言の構造を保ち、欄0を `var 1`、欄1を `var 0` にした。`answer_proof_queries` は終了0、全6件 `proved`。14前提の4件は各9,132操作、12前提の2件は各6,431操作。14前提の先頭候補は Lean の `Certificate.check` が `true`、`checkAccounted` が `proved`。 |
| 同じ証明書と操作列を元の照会へ渡す対照 | C2 は初回の実バイトを使い、C3 と索引にそのハッシュを入れた。`surfaceCheck --read-answers …` は終了1、`stage=failed`、`reason=rejectedCertificates`。全6件が `rejectedCertificate / malformed certificate or actions`。表に入った証明書は各候補0件、`result.ok=false`、失敗位置 `[0,0,1]`。先頭候補の操作列は Lean の計数器の単独再生で通り、元の照会に対する `Certificate.check` は `false`、`checkAccounted` は `rejected` だった。 |
| 通常の書き出し `golden record.bnt` | 下記のソースを `pipeline::check_text` で受理し、診断0件。`CorpusStream` で corpus 19・表10を書き出した。`surfaceCheck → answer_proof_queries → surfaceCheck` の終了は順に0、0、1。固定入力と同じ鍵・前提数・スロット数で、6件とも `unsupported / UnsupportedKey`（各11,750または6,463操作）。実入口の失敗位置は `[0,0,1]`、比較の理由は `no progress: no new or changed pending query`。 |
| 実ソースの前提不足 | 下記の `y` の型注釈だけを `Integer` に変更した。既定構成の `pipeline::check_text` は拒否、診断1件。符号 `E0474`、理由 `the refinement condition is not satisfied`、一次位置は6行21列から22列まで（バイト174–175、`b: y` の `y`）。 |

Lean の `Term.linearKeys` と `linearize` は、変数を含む欄の射影をそれ自身の線形鍵として扱う。先頭候補の前提と元のゴールから得る係数幅は18で、欄0と欄1の鍵の最初の位置は16と17、対応する `var 1` と `var 0` の位置は5と0である。変数の全位置を1、射影の位置を0とする線形鍵の割り当てが `normalize keys (premise ∧ ¬goal) false` を満たすことを Lean で確かめた。この割り当ては線形鍵を独立としたときの解である。元の語の観測では、構成値の欄が1であればその射影も1になるため、プログラムの反例ではない。係数を並べ直しても、射影と欄の項を結ぶ等式が無いまま線形反証を閉じることはできない。 [鍵列](../../../../../formal/Benitoite/Release/Refinement/CertificateData.lean#L17) [線形化](../../../../../formal/Benitoite/Release/Refinement/Linearization.lean#L43)

既存の `EqProof.field` は同一の欄を持つ二つの射影で受け手の構造一致を確かめる。片側が欄の項である等式はこの構成子に合わない。`EqProof.hyp` は既存の整数等式だけを参照する。`fieldAtom` は既に成立する欄の関係を使って原子を移す。調べた整数射影の引数では候補が0件だった。`valueSlotTransfer` は移送先の項との関係を前提に要求し、置換する値スロットが射影の中にある位置を許さない。`closed` の葉は、同じ欄に具体的な整数を置いた閉じた等式を受理し、元の変数を含む等式を拒否した。現在の `Refutation.builtin` はこれらと同じ葉の検査を呼ぶ。射影を簡約した項を探索へ渡すだけでは、元の前提とゴールを再検査する証明書を作れない。 [等号](../../../../../formal/Benitoite/Release/Refinement/EqProofSyntax.lean#L19) [組込みの葉](../../../../../formal/Benitoite/Release/Refinement/BuiltinLogic.lean#L268) [値スロットの移送](../../../../../formal/Benitoite/Release/Refinement/ValueSlotSyntax.lean#L57) [反証](../../../../../formal/Benitoite/Release/Refinement/RefutationSyntax.lean#L61)

## 再現

固定入力の三文書は既存の `formal/tests/test_proof_recheck.py` の `fixtures` で作る。次のコマンドを `<repo>` で実行する。 `T` は空の一時ディレクトリ、`Q=formal/.lake/build/bin/surfaceCheck`、`R=<target>/debug/examples/answer_proof_queries` とする。

```sh
PYTHONPATH=formal/tests python3 -B -c '
from pathlib import Path
from test_proof_recheck import fixtures
import sys
fixtures(Path(sys.argv[1]))
' "$T"
"$Q" "$T/corpus.json" "$T/builtins.json" "$T/stdlib.json" certificate-scan record \
  "$T/initial.json" --write-queries "$T/initial" --proof-multiplier 10 --proof-steps 100000
"$R" "$T/corpus.json" "$T/builtins.json" "$T/stdlib.json" \
  "$T/initial/queries.json" "$T/initial/original-responses.json"
```

対照では `queries.json` を複製し、各行の `goal.and.left.lt.right` と `goal.and.right.and.left.lt.right` だけを順に `{"var":{"index":1}}` と `{"var":{"index":0}}` にした。変更した照会を同じ `R` へ渡し、証明書と操作列を得た。再検査は元の `queries.json` と、対応する応答を参照する索引で行う。対照の応答を意図的に元の照会へ割り当てるときは、応答の `queriesSha256` を元の照会の実バイトのハッシュへ換え、索引をその二文書から作る。全6行の `path`、`index`、`candidate`、操作列と証明書を保つ。索引の作り方は R50.09 と同じである。 [R50.09 の再現](../r50.09/results.md#実行の再現)

```sh
"$Q" "$T/corpus.json" "$T/builtins.json" "$T/stdlib.json" certificate-scan record \
  "$T/recheck.json" --read-answers "$T/answer-index.json" --write-queries "$T/next" \
  --write-certificates "$T/certificates" --proof-multiplier 10 --proof-steps 100000
```

局所の Lean の検査は `<repo>/formal` で `LEAN_PATH=<repo>/formal/.lake/build/lib/lean lean -M 12288 --run T/ProjectionProbe.lean T/initial/queries.json T/initial/scalar-control.json T/initial/scalar-responses.json` を実行した。外部の一時ファイルは `Benitoite.Exchange.RefinedJson` と `Surface.CheckSubtyping` を import し、三文書の先頭行を読み取った。 `LogicCertificate.result 1000000` と `cert.check premises goal` に同じ証明書と各ゴールを渡した。 `StepAccounting.runActions (StepAccounting.initial 1000000) actions` は成功した。独立な鍵の割り当てでは `premise.linearKeys ++ goal.linearKeys` の各位置に、変数なら1、射影なら0を割り当てた。 `normalize` の結果の `linear` を `l.eval valuation ≤ l.bound` で評価し、連言・選言・真偽をそのとおり評価した。出力は次のとおりである。

```text
checkAccounted: scalar=Benitoite.Release.Refinement.Surface.CheckSubtyping.Decision.proved; original=Benitoite.Release.Refinement.Surface.CheckSubtyping.Decision.rejected; operations=9132
raw certificate: scalar=true; original=false; meter replay=true
normalized: width=18; a=some 16; b=some 17; x=some 5; y=some 0; independent assignment satisfies premises and negated goal
projection equation: closed(open)=false; closed(concrete)=true; fieldAtom(integer) candidates=0
```

通常の交換は、`desugar_export.rs` の一時の写しに `main` を置いて行った。既定構成の rlib と同じ依存を `rustc --edition=2024 -L dependency=<target>/debug/deps --extern …` でリンクした。 `main` は下記のソースを `pipeline::check_text("record.bnt", …, CheckOptions { require_main: false, deny_warnings: false })` に渡し、受理したとき `CorpusStream::new(output, "record-")`、`export("golden", "record.bnt", checked, &exchange::complete_stdlib())`、`finish(output, "record")` の順に呼んだ。ソース・出力のディレクトリは作業木の外に置いた。上のコマンドの三文書と鍵を、この書き出しの `record-corpus.json`、`record-builtins.json`、`record-stdlib.json` と `golden record.bnt` に置き換えて一巡させる。この入力は群 C・R50.17・R50.20 へ渡す。

```text
record R
  a: Integer{v | 0 < v}
  b: Integer{v | 0 < v}
end record
function probe(x: Integer{v | 0 < v}, y: Integer{v | 0 < v}) -> R{r | 0 < R.a(r) and 0 < R.b(r)}
  return R(a: x, b: y)
end function
```

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 固定入力の C2 | 15,350 | `a7209ab9f0e9547f7dda2e035623604792d94ff978b5b1c6d71d8aa860448804` |
| 射影を置換した対照の C2 | 10,638 | `c230dcead21e23e187dd5b21c6b40cc8cd81bed5e45e2ebd4c8c16101bbf889b` |
| 射影を置換した対照への C3 | 2,263,586 | `f1280553e20377f8a22694bdcd86f430a6d5d1a7f5653e317cb5b6d4b1d457a9` |
| 通常の書き出しの corpus | 7,807 | `d4f7902a8af3722266a14ad75de6604eeadd190a91ff29e605a1e2e8dd18d96a` |
| 同 builtins | 1,854 | `f727cca82d06f75533fd28eb28707f2194c7c32a7e080060f1205abc4ec7c509` |
| 同 stdlib | 20,993 | `fa0c2b3fbbcd9a29dd8111d4af901d8dd097d66475f3ef8342ea8c2652b08552` |
| 同 C2 | 15,755 | `82e87442059c8b1ed402f1cc2f0d9fa87ac309010aeb942eb1be0b12c9e3afeb` |
| 同再検査の報告 | 38,258 | `f061c761da3f85f522aad544c3292b3017b9d02565dd336ec545542d6f63a97d` |

## 束の引き渡し

束の22定義の再採取は未実施である。次表は同じ解き手に対する R50.09 の採取結果である。照会単位の応答であり、定義全体の受理は群 C の締めで確かめる。 [22定義の件数と理由](../r50.09/results.md#束の証明書待ち22行) [L.06 の引き渡し](../r50-l.06/acceptance.md#引き渡し)

| 応答 | 定義と残った理由 |
|---|---|
| 全照会に証明書あり（6定義） | `NonEmptyList.map`、`Range.checkedLength`、`Range.lengthValues`、`Map.map`、`Scope.checkEndpoint`、`Range.indexValue`。 |
| 一部に証明書あり（7定義） | `listOfLengthFrom` は非空のコレクションが必要、反例。`Property.listOfLength` は `UnsupportedKey`、原子の値を実現できない、反例、比較上限。`mapFrom`・`filterFrom` は非空のコレクションが必要。`Range.checkInteger` は `UnsupportedKey`。`Range.checkLength` は `UnsupportedKey` と比較上限。`Range.checkIndex` は `UnsupportedKey` と非空のコレクションが必要。 |
| 照会はあるが証明書0件（7定義） | `List.map`・`List.filter` は `UnsupportedKey`。`NonEmptyList.fromList` は反例。`NonEmptyList.tail`・`Set.map`・`Set.filter`・`Map.filter` は非空のコレクションが必要。 |
| 照会なし（2定義） | `Property.integer`・`Property.stringOfLength` は `type formation failed` が各6候補。 |

## 既定構成と局所検査

Cargo は `CARGO_TARGET_DIR=<target>` と `CARGO_NET_OFFLINE=true` を指定した。新しいビルドの前に空きを確認し、最小は42 GiBだった。

| 対象 | コマンド | 結果 |
|---|---|---|
| Golden の基準版 | `cargo test -p benitoite --test refinement_domains --test golden --locked` | Golden は846入力、実行・ベンチの差分296一致、check のコア IR 71一致。ネットワーク10入力の Direct・Request が `Operation not permitted (os error 1)` で不一致（sandbox の既知の失敗）。`test result: FAILED. 1 passed; 1 failed`、80.41秒、終了101。先に Golden が失敗したため、この呼出しで `refinement_domains` は未実施。 |
| 交換・篩の領域の基準版 | `cargo test -p benitoite --test refinement_domains --test desugar_export --no-fail-fast --locked` | 終了0、`desugar_export` は85成功・2 ignored（24.29秒）、`refinement_domains` は79成功（15.97秒）、両方とも失敗0。 |
| 操作列の再生 | `cargo test -p benitoite --lib proof::steps::tests::recorded_actions_replay_to_the_same_state --locked -- --exact` | 終了0、`1 passed; 0 failed; 2171 filtered out`。 |
| 段用のスタック | `cargo test -p benitoite --lib stages_fit_the_measured_stack_ --locked` | 終了0、`5 passed; 0 failed; 5 ignored`。長い ignored の5件は未実施。 |
| 比較用の受け口と機能付き再生 | `cargo build -p benitoite --features formal-exchange --example answer_proof_queries --locked`、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries --locked` | ともに終了0。試験は `accounting_rejects_missing_work_and_reservation_overflow` の1件成功、失敗0。この実行ファイルで上の固定入力と通常の入力へ応答した。 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 終了0、`Finished … in 34.01s`。 |
| 全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、`Finished … in 17.64s`。 |
| 整形 | `cargo fmt --all -- --check` | 終了0、出力なし。 |
| 既定構成の lib 全件 | 未実施。Rust の変更が無い。 | R50.09 の基準記録は2132成功・6失敗・34 ignored。6件は `runtime::io::http::tests` の sandbox の既知の失敗。 |

指定の `git diff 1ad9ad60ff031d4db50bd362f0d667ab6a95229d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` は該当0行で、個別の終了値は0と1だった。

Golden の生ログは15,394バイト、SHA-256 は `be610a8ba3b2b833c11925d04e7ff5d781d9dd62b74c2cf361fa4a10a56e43b4` だった。

## 残る完了条件と申し送り

| 条件 | 状態 |
|---|---|
| 本番と比較で同じ解き手を拡張し、元の連言を両検査器で再生 | 未実施。元の照会の6候補で未解決を再現した。 |
| `record_field_projection_exchange` と `record_field_projection_typecheck` | 未実施。固定入力と通常の書き出しで停止箇所を調べた。別欄・別構成子・違う sort・前提不足を対象とする追加の回帰試験と、既定の本番上限を超える `E0519` の対照は未実施。リポジトリへの試験追加は0件であり、test-audit の作成時の関門の記録は実装時の試験追加に残る。 |
| 入力ごとの全診断・受理の候補版との差、新規受理と `E0519` の一覧 | 未実施。表の試験は基準版で実行した。候補版を作成していないため差は未計測である。 |
| 02-05 と 07-04 の対応、D10 への引き渡し | 未実施。現在の設計書は実装後に更新する。この記録の実入力を差の確認に使える。 |
| work、short、sandbox の外の試験、別機、全比較、群 C のレビュー | 未実施。取りまとめの割り当てである。 |

Lean の先行単位では、構成値に対する射影を検査する規則と言明を決め、所有者・構成子・欄の位置・結果 sort の検査をどの入口で行うかを定める。既存の反証に射影と欄の値の等式を追加する案では、開いた等式の検査規則が要り、組込みの葉の構成子を増やすなら C4 の改訂が要る。正規化で簡約する案では、元の前提とゴールに対する健全性と、再計算する鍵列・係数幅・操作の対応が要る。どちらの案でも、元の14前提・4スロットの連言を正例にし、異なる欄や構成子、違う sort、欠けた欄と前提を負例にする。Lean の既定ビルド、公理、定義・言明・仮定の独立レビューと処置の確認を Rust の再開に先行させる。 [01-12 との対応](../../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)

## 再開

再開の基準 B_WORK は `b8e1f4ef429bebf586d3a1dc9ece9dfcdd4d20a6`、作業ブランチは `m014/r50.09b-2` である。2026-11-23 の決定と R50-L.07c の処置の確認を取り込んだ。R50-L.07 は再検査の受理を型付けに接続した。 [決定](../../README.md) [L.07c の結果](../r50-l.07c/results.md) [L.07c のレビュー](../../reviews/RV-R50-L.07c.md) [L.07 の結果](../r50-l.07/results.md) [C1・C4](../signatures.md#1-証明書)

### 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/{mod,query,term,decide,projection}.rs` | 元の前提とゴールの整数比較・算術の位置で、所有者、構成子、欄数、位置、宣言の sort と選んだ項の sort が合う構成値の射影を簡約する。探索と証明書の再検査は元の照会からそれぞれ簡約し、鍵と係数の順序を作る。着目した欄の内側だけを再帰の対象とする。 |
| `crates/benitoite/src/typeck/{context,records,refine_check,refine_ctx}.rs` | 既定の型検査と証明観測が同じ宣言表を渡す。整数比較の葉で構成値を開き、一葉が観測する欄を前提に含める。診断の一次位置と他の形の義務には従来の組み立てを使う。 |
| `crates/benitoite/tests/desugar_export/{proof_queries,proof_query_syntax}.rs` | C2 の宣言を同じ射影の簡約へ渡す。元の連言を解く正例と不一致の負例を追加した。 |
| `crates/benitoite/tests/refinement_domains.rs` | 実ソースの正負、既存の偽の欄の拒否、照会と本体の上限の対照を追加した。 |
| `formal/tests/test_proof_recheck.py`、`r50-l.07c/results.md` | 宣言した欄の型の差と別構成子による拒否を試験し、既存の欄欠け試験が捕まえる範囲を訂正した。 |
| `docs/design/02-impl/02-05-typechecker.md`、`docs/design/07-quality/07-04-formal-semantics.md`、本記録 | 簡約の条件、予算と拒否の例、実行結果と申し送りを記した。 |

`LogicQuery` に宣言の照合結果を登録する入口を追加した。既存の署名と C1〜C4・C16・C17 の各欄を保った。Rust は整数の位置に来ない射影や成立しない照合を新しい簡約の対象にしない。記録付きの探索は簡約前の前提とゴールを保ち、簡約と検査の操作を記録する。比較は付け直された値スロットのまま証明書を発行した。

### 固定入力と通常の交換

「再現」の固定入力と通常の書き出しを使い、表の作成を含めて一巡させた。通常の入力は上記の `probe` と空の `main` を持つ `golden record.bnt` である。固定入力の C2 は再開前と同一のバイト列であり、14前提の4候補、12前提の2候補の全てが4値スロットと元の射影付き連言を持つ。

| 各入力で実行した手順 | 固定入力・通常の交換の出力 |
|---|---|
| `surfaceCheck … GROUP KEY T/initial.json --write-queries T/queries --proof-multiplier 10 --proof-steps 100000` | 終了0。照会6件、`stage=collected`、`result.ok=false`。 |
| `answer_proof_queries CORPUS BUILTINS STDLIB T/queries/queries.json T/responses.json` | 終了0。全6件 `proved`、操作数は書き出し順に9,474、9,474、6,737、9,474、9,474、6,737。通常の探索が作った証明書を Rust の検査器で検査した。 |
| C2 と C3 を実バイトのハッシュで参照する索引を作り、`surfaceCheck … GROUP KEY T/recheck.json --read-answers T/answer-index.json --write-queries T/next --write-certificates T/certificates --proof-multiplier 10 --proof-steps 100000` | 終了0、`stage=rechecked`、`round=1`、`result.ok=true`。証明書は6候補で各1件受理、`used` 1件、`unused` 5件、拒否0件、本番の上限超過0件。 |
| 得た表を `logicCertificates` に置き、`surfaceCheck … GROUP KEY T/strict.json` | 終了0、`result.ok=true`。 |

固定入力の C2 は15,350バイト、SHA-256 は `a7209ab9f0e9547f7dda2e035623604792d94ff978b5b1c6d71d8aa860448804`。C3 は2,610,557バイト、`48e9e7205bd652c3a6a4a303d422efb06169530dacd6a78c6779c0caf2c05933`。通常の交換の C2 は15,755バイト、`b2f984299ef2ec85ff066b6ad8399dad87b701258f29f110b88d87d79caed515`。C3 は2,610,551バイト、`a434f73d49d667b81f06573097cf4aa7a4056186be301f85bb62b4c02c59033b`。

軽7では、固定入力の欄1の宣言だけを `String` に換え、正例と同じ証明書を使った。Rust は `field result sort mismatch: R/1` で拒否した。Lean の `--read-answers` とオプションなしの実入口 はともに終了2、`invalid function declaration scope` だった。この入力は再検査の射影規則へ到達しない。射影規則を検査する第二の対照では、同じ所有者 `D` の二つの構成子 `A`・`B` を宣言した。 `field(A, 0, A(x))` と `field(A, 0, B(x))` はどちらも照会を6件発行した。前者で受理した証明書 `use 2` を後者に渡すと、再検査は終了1、全6件が `rejectedCertificate / malformed certificate or actions`、実入口も終了1だった。 [Lean の試験](../../../../../formal/tests/test_proof_recheck.py) [関門の表](../r50-l.07c/results.md)

### 既定構成の入力ごとの比較

基準版と候補版を機能指定なしでビルドした。基準版の `refinement_domains.rs` と `golden.rs` の一時の写しに診断の記録だけを足し、Cargo が選んだ同じ構成の依存と各版の rlib に `rustc --edition=2024 --test -L dependency=<target>/debug/deps --extern …` でリンクした。 `T/baseline-refinement_domains --nocapture --test-threads=1`、`T/candidate-refinement_domains --nocapture --test-threads=1`、`T/{baseline,candidate}-golden --nocapture --test-threads=1` を実行した。元の期待値の検査も実行した。比較は入力の識別子ごとに、受理または終了値と JSON の診断列全体を並べた。篩の領域では入力ファイルの名前と UTF-8 のバイト列も照合した。

| 対象 | 基準版と候補版の出力 | 差 |
|---|---|---|
| `refinement_domains` の既存入力 | 各版 `79 passed; 0 failed`。645件の判定と診断列を記録した。 | 0件。 |
| Golden | 両版846入力。Direct 803件、Request 343件、実行・ベンチの内部検査334件の判定と診断を記録した。各版で実行・ベンチの差分296一致、check のコア IR 71一致。 | 1,480記録の差0件。各版 `1 passed; 1 failed`。ネットワーク10入力の Direct・Request の `Operation not permitted (os error 1)` は sandbox の既知の失敗。 |

この比較と次の固定対照では、新規の本番受理、新規の拒否、E0519 の診断差は各0件だった。正例の本番受理は従来も成立していた。同じ正例の証明観測では、候補版の証明検査へ整数の構成値の射影が欄0・欄1の2件とも届くことを確かめた。交換では同じ形が `UnsupportedKey` から証明可能になった。

| ソース・対照 | 判定、符号、一次位置、理由 |
|---|---|
| 上記の `R` と `probe` | 両版受理、診断0件。生成したレコードを16・24・32欄に増やし、ゴールが読む欄を2欄に保つ対照も両版受理。 |
| 上記の `probe` の `y` の型を `Integer` にする | 両版拒否。E0474。固定ソース6行21–22列の `b: y` の `y`。一行空けた CLI の比較では7行21–22列。欄1が正である前提がない。 |
| 上記の戻り値の `b: y` を `b: 0` にする | 両版拒否。E0474、CLI の比較で7行21–22列の `0`。欄1の宣言が要求する正値の条件が偽である。 |
| 上記の `probe` に `@proofSteps(1)` を付ける | 両版拒否。E0475、CLI の比較で8行15–16列の `x` と21–22列の `y`。篩の上限は照会の葉ごとに既定100,000操作であり、対照では明示の1操作で止まる。 |
| `probe` の本体で `bind make <- R` として `return make(a: x, b: y)` を呼ぶ | 両版拒否。E0474、呼び出し全体の7行10–26列。間接呼び出しの結果に戻り値の篩を示す事実がそろわない。 |
| R30 の `generate-budget.py` で作った `budget-at-limit.bnt` と `budget-past-limit.bnt` に `probe` と実行用の `main` を加える | 両版の `benitoite check --diagnostics=json` で、上限内は終了0、直後は終了2、診断の差0件。E0519、直後の入力の4,359行27–44列の `Scope.pathInValue`、`reason: budgetExceeded`、`the final pass of local Scope analysis still exceeds the body operations limit`。Scope の本体上限は16,384操作、定義全体は65,536操作。この例は本体の上限による。 |

| 採取ログ | バイト数 | SHA-256 |
|---|---:|---|
| 基準版の篩の領域 | 854,778 | `5c5fab7ed38b4196024ef789dd023a38746cb6f5d7609e3cf206fc4037c45b1e` |
| 候補版の篩の領域 | 854,779 | `e9d2e0d3578f0393751a549177416dc6d969d5fdb538dae36aa4c1b0a63470d7` |
| 基準版の Golden | 548,485 | `f84a4784cab7faa69185fdac166c0d5c01f9f2bce0618cce243e96b32908f21c` |
| 候補版の Golden | 548,486 | `5744b46a3fad67379631b27ffd4514befefc4f0bfeab519fc8e64e64fa0006d5` |

### 束の22定義

R50.09 の採取台本を使い、候補の Rust から束の標準本体と宣言を書き出し直した。 `<repo>/formal` で `LEAN_PATH=<repo>/formal/.lake/build/lib/lean lean -M 12288 --run T/BundleQueries.lean N T/standard-material/standard-bodies-input.json T/standard-material/standard-bodies-builtins.json T/standard-material/standard-bodies-operators.json T/bundleN.json`、候補の `Bundle::solve` に結んだ `T/run-bundle T/bundleN.json` を実行した。束1・3・4・6・8の終了はそれぞれ0、照会は46・72・120・48・6件である。束1は `12 errors, incomplete=true`、他の束は `0 errors, incomplete=false` だった。照会・診断の5文書と Rust の応答の5文書はそれぞれ R50.09 の SHA-256 と一致した。よって上の「束の引き渡し」の全・一部・証明書0件・照会なしの一覧、各定義の件数と不応答の理由は再採取でも同じである。合計292照会は `proved` 109、`unsupported` 101（全件 `UnsupportedKey`）、`unproved` 74、`stopped` 8。 [22定義の一覧と SHA-256](../r50.09/results.md#束の証明書待ち22行)

### 作成時の関門

| 対象 | 何が壊れるか | どの保証に当たるか | 既存試験で捕まるか | 本番に不要な差し込み口を要するか | 固定した期待の根拠 |
|---|---|---|---|---|---|
| `record_field_projection_exchange` | 射影を解けない、一方の葉で連言を証明した扱いにする、別の欄・別構成子・違う sort・欠けた欄を簡約する。 | C1・C4 の元の前提と結論、連言、値スロット、構成子の宣言。 | 操作の再生試験は語の意味を検査しない。従来の交換対照は元の連言へ Rust の証明書を作らない。 | 要しない。実際の `Bundle::solve` を使う。 | R50.09a の14前提・4スロットを固定し、欄1の正値の根拠を削って欄0だけの証明が通ることを別に定めた。構成子と sort と欄欠けの入力差も明示した。 |
| `record_field_projection_typecheck` と既存の観測試験の追加の検査 | 本番の正例を拒否する、前提不足や偽の欄を通す、観測と通常の型検査で経路が異なる、上限を脱落させる。 | 02-05 の篩の判定、葉ごとの証明上限、本体の Scope 上限。 | 既存のレコードの受理だけでは実際に届いた射影と経路が分からない。既存の上限試験はレコードを含む入力との対照を持たない。 | 要しない。`pipeline::check_text` と既存の証明観測を使う。 | 正値の条件を実ソースで固定した。違反例は基準版と宣言から、照会と本体の上限は明示の1操作と R30 の固定した生成条件から定めた。 |
| `test_proof_recheck.py` の宣言の負例 | 宣言した sort の不一致を受理する。型の整う別構成子で同じ欄の証明書を流用する。 | 01-12 の整数射影の照合と C4 の再検査、実入口での拒否。 | 欄欠けは照会の形または候補の対応が変わる段階で弾けるため、再検査の照合の省略を捕まえない。 | 要しない。既存の `surfaceCheck` と交換の補助を使う。 | `String` 宣言で前段の拒否を固定した。第二の対照は同じ所有者・引数・sort の構成子だけを取り替え、正例と同じ手書きの証明書を使った。 |

### 局所の検査

`CARGO_TARGET_DIR=<target>`、`CARGO_NET_OFFLINE=true` を指定した。新しいビルドを始める前に空きを確認し、最小35 GiBだった。

| コマンド | 出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0、`Finished … in 36.68s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、`Finished … in 20.77s`。機能付きの同じ Clippy は JSON fixture の添字への指摘を試験モジュールに限定して処置し、再実行で終了0。 |
| `cargo fmt --all -- --check` | 終了0、出力なし。 |
| `cargo test -p benitoite --test refinement_domains --test desugar_export --no-fail-fast --locked` | 終了0。 `refinement_domains` は80成功・失敗0、`desugar_export` は85成功・失敗0・2 ignored。 |
| `cargo test -p benitoite --test refinement_domains record_field_projection_typecheck --locked` | 終了0、`1 passed; 0 failed`。 |
| `cargo test -p benitoite --lib proof::steps::tests::recorded_actions_replay_to_the_same_state --locked -- --exact` | 終了0、`1 passed; 0 failed; 2171 filtered out`。 |
| `cargo test -p benitoite --lib stages_fit_the_measured_stack_ --locked` | 終了0、`5 passed; 0 failed; 5 ignored`。長い ignored の5件は未実施。 |
| `cargo test -p benitoite --lib refine_observation_preserves_verdicts_and_records_selected_return --locked` | 終了0、`1 passed; 0 failed`。 |
| `cargo test -p benitoite --lib --locked` | 終了101、`2132 passed; 6 failed; 34 ignored`（156.77秒）。6件すべてが `runtime::io::http::tests` のソケット作成で `Operation not permitted` となる sandbox の既知の失敗。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries --locked`、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries --locked` | ともに終了0、`record_field_projection_exchange` と操作の対照の試験は `2 passed; 0 failed`。 |
| `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了0。 `changed-sort-recheck: exit=2`、`changed-sort-strict: exit=2`、別構成子で `recheck: exit=1 … reason=rejectedCertificates`、`strict: exit=1`。 |
| `python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck` | 終了0。 `record-recheck: exit=0 … stage=rechecked`、`record-strict: exit=0`。 |

`git diff --check` は終了0。 `git diff b8e1f4ef429bebf586d3a1dc9ece9dfcdd4d20a6 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` は該当0行。元の指定の基準 `1ad9ad60ff031d4db50bd362f0d667ab6a95229d` でも該当0行。新規の `proof/projection.rs` も同じ語で検索し、該当0行だった。

### 計画からのずれと申し送り

本番で構成値を開く際、葉が読まない欄も前提へ入れた試行は、既定で受理する16・24・32欄の対照を E0475 にした。葉が読む欄だけから前提を取るように戻し、基準版の受理を確かめた。最終の比較で J50-4 に戻す診断差は0件だった。実ソースの前提とゴールを先に簡約する従来の経路のうち、整数の位置と照合が保証できる部分を共通の解き手に移した。非整数の比較や測度の内部などでは従来の経路を使う。

R50.17・R50.20 と F-CONN には `certificate-scan record` と `golden record.bnt` を固定キーとして渡す。両方を Lean の実入口で受理したため、再開前に記したこのレコードの P1 候補を解消した。本番の入力比較からの新規受理と、新規の P1 候補は0件だった。束の未受理の集計と閉じ込みは群 C の対象である。D10 には本記録の診断と予算の対照、および更新した設計書を渡す。 [02-05](../../../../design/02-impl/02-05-typechecker.md#篩の義務から判定への接続) [07-04](../../../../design/07-quality/07-04-formal-semantics.md)

取り込み直後の short と群 C のレビュー・性能の比較、work、sandbox の外の試験、別機、全比較は未実施。取りまとめの割り当てである。

## 作業末の work（取りまとめ）

基準は `b8e1f4ef429bebf586d3a1dc9ece9dfcdd4d20a6`。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。ディスクの空きのため、増分のキャッシュを作らない `CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base b8e1f4ef429bebf586d3a1dc9ece9dfcdd4d20a6 --test desugar_export --test refinement_domains` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 244 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `85 passed; 0 failed; 2 ignored`、`refinement_domains` `80 passed; 0 failed` |
| 記録 | 生のログ 213,292 バイト、SHA-256 `8d5f489a25e25244d5b6aeb237408de17ca5ee84f900dc66f017712a5dc10f12` |

取り込み直後の short は、計画（units.md の行）のとおり群 C の short と兼ねる。独立のレビューは群 C のレビューで行う。
