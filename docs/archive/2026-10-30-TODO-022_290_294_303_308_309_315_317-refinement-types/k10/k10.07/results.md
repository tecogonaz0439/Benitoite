# K10.07 区間・非 Top と失敗の負例

基準は `3e0f9bace287fb2bd1d6c489203b8e77e6b87478`、作業木は `m014/k10.07` である。版 3 の実行は mpgz690edgew で行い、正負の六入口、失敗部分の合成拒否、区間の比較を確認した。レビュー処置では手元で Rust と Python の検査を行い、Lean は実行していない。追加の実入口の検査と実報告の再読は[別機の台本](#レビュー処置の追加対照)にまとめた。

## 非 Top 一箇所の対照

`export_named_declarations_smoke` の `named-declarations` 一入力を使う。元ソースは既存の `named-declarations.bnt`（1,339 B、SHA-256 `c814f989e479884072469f0138a4874a4bcdf409c70bd7ca932ea8a9d4fda393`）である。候補欄を空にすると非 Top は `project` に 5、`readScoped` に 7、`requestProject` に 5、計 17 箇所ある。残る二定義は 0 箇所である。負例は同じ入力を複写し、`project` の表層の `bind.ty.data.args[0].opaqueApp.ix.fixed` だけを `{"path":{"tree":["data"]}}` から `"top"` にする。ここは `Scope.PathIn["/data/**"]` を入れた `Result` の引数に当たる。定義、元のコア、他の 16 箇所、表と網羅性の資料は変えない。

旧関門の件数条件 `reportCount == inputCount > 0` には 16・16・16 が適合した。一方、別機では同じ負例の生の `surfaceCheck` と `surfaceCheckAll` がともに終了 1 となった。旧経路も型検査でこの変異を拒否するため、旧経路が負例を検出しないという追加の前提は成り立たなかった。取りまとめは `check_named.py` の固定照合を残すと決めた。旧経路では件数の欠落の検出が型検査から独立していないためである。固定照合では候補なしの元入力を、報告を作る前に固定の 17 箇所と `project` の束縛型の範囲に照合する。別の非 Top で件数を埋め合わせても、位置の照合で拒否する。従来どおり、入力から数えた件数と `desugarDiff`・`surfaceCheckAll` の二報告も照合する。

| 対照 | 入力側で観測した件数・結果 | 実報告と部分の確認 |
|---|---|---|
| 正例 | 17、固定期待の照合を通過 | 別機で六入口とも終了 0、`desugarDiff` と `surfaceCheckAll` がともに 17、部分・合成・最終再読も 0 |
| 一箇所 Top | 16、`_named-input` は終了 2、`project: bind.ty range differs (non-Top occurrences 16, expected 17)` | 別機で両生報告の範囲は 16、`surfaceCheck`・`surfaceCheckAll` は終了 1。固定関門で拒否した実部分の `part.json` は部分・子ともに 2、外側の `run` は 1。合成は `unexpected command exit 2` で終了 1、結果を発行しなかった |

手元の伝播の対照では、実際の Rust の資料から四つの計画と束を作り、道具の版と指紋だけを検査用の値に置き換えた。非 Top 負例の段では、監視を付けずに実際の Python の子を起動した。固定関門が最初に拒否するので Lean は起動しない。失敗した `part.json` は実際の合成の読者に渡し、合成結果を発行しないことを確認した。この試行を実機の正式な部分には数えない。**named の実部分は 2 であり、計画の「部分終了 1」とは異なる。** 1 は外側の `run` と `merge` の終了状態である。準備の行と同様に読み替えず、取りまとめの確認事項とする。

## 負例の対応表

[検査計画の表](../checks.md#非-top-の関門と失敗の伝播)と同じ順で示す。「読者」は、Lean を動かさずに保存物や対照を読む検査を指す。子・部分・合成の終了は同じ数値とは限らない。

| 段 | 対照と手元での観測 | 部分・集約と別機で残る確認 | 最終の状態 |
|---|---|---|---|
| 書き出しと準備 | named の実書き出しで準備の正例は 0。stdlib の入力鍵を一つずらすと `corpus and sidecar input order differs`。E0912 の証拠を 1 B 変えて元の指紋を渡すと `artifact size or SHA-256 differs` | **実際の prepare は 2**。表の 1 とは異なる。既存の `ValueError` の経路で計画を発行せず、部分と合成は未到達。1 に読み替えない | 手元の読者の対照だけで検出済み |
| desugarDiff / builtinCheck | Rust の別名の関連試験 6 件が成功。レビュー処置で Rust の実書き出しから `absolute` のコアの原子だけを替えた入力と、builtins 側の同じ入力を一件重ねた文書を生成した | 台本で脱糖の正 0・負 1（変更した定義の引数エフェクトに差 1）、組込みの正 0・負 2（`duplicate builtins input identity`、報告なし）を照合する | 別機で実行済み（追加対照の台本。脱糖の正 0・負 1、組込みの正 0・負 2） |
| coverageDiff / coverageProgramDiff | `_check_gate` は燃料切れ 1、matched の不足、比較 0 を `coverage is incomplete` で拒否。`test_prepared_scope_and_routing` で入力鍵を保ったまま別表の match 一件を落とすと `coverage counts` で拒否 | 台本で `coverage-total` の実部分を走らせ、燃料切れ 1、子・部分・合成の終了 1 と結果未発行を確認する。別表の欠落は読者の対照で検出済み | 別機で実行済み（追加対照の台本。燃料切れの対照で子・部分・合成 1、`fuelExhausted` 1。正例は 0・0） |
| surfaceCheck | `_test_surface_verdicts` で拒否と unknown を区別。R60.11b の読者で E0519 の実書き出し 3 件（`notCovered` 1、`unknownSource` 2、いずれも `sample`・先行順 0）と理由・定義名・先行順の変異 9 件を照合 | 別機で範囲の固定部分と `test_proof_recheck.py` を実行。完了した Lean 拒否と最終応答欠落は同じ判定にしない。既定拒否 8 の件数は台本で実報告を再読する | 別機で実行済み（件数の再読も追加対照の台本で、C16 の拒否 500 行・未結合 0） |
| surfaceCheckAll | 停止上限との差、隣の本体の状態、無効証明書、未完を Python の読者で区別。終了 1 の再読を確認 | `test_proof_recheck.py` と named の生の一括入口を別機で実行。Rust CLI の内部誤りの 3 は Lean の比較の 1 や読者の対照と区別する | 別機で実行済み（Lean の入口・証明応答）。Rust CLI の 3 は今回の観測に含めない |
| 独立六入口・範囲・外部 | `_test_external_replay_gate` で必須ログ等の欠落、`_test_program_scope` で外部条件の変異を拒否。レビュー処置では実 Rust 出力の `c12-all-results.bnt` から `Task.all` 一名を外し、固定 manifest は変えずに `P1 outside names: expected ['Task.all'], got []` を確認 | 別機で named の正負各六入口と失敗部分の合成を確認。外部名の対照は Lean を使わない P1 の読者で検出した。比較 0 件は既存の合成の自己検査で拒否 | 別機で実行済み（named）。外部名は手元の読者の対照だけで検出済み |
| 区間 identity / manifest / range / vm | 四 writer と観測目録の負例 11 件。レビュー処置で 10 行の小さい profile 資料から `width/eval` を落とし、`counts` が `missing profile/mode` で拒否。実 VM 書き出しから `shifts` を除くと、シフト読者が `shifts/original/interval-material.json` の欠落で停止 | 別機で版 3 の区間比較と manifest の再読は実行済み。台本で実報告の profile 行を一つ落とした再読と、実 `_interval` の `shifts` 欠落（終了 1）を照合する | 別機で実行済み（追加対照の台本。profile 一行の欠落は `counts` が `missing profile/mode`、`shifts` の欠落は `_interval` が終了 1） |
| 名前付き全関係定義 | `alias-range-effect-set` の実交換から `Reader[Integer].same` を除くと `definition count`。E0519 の実 Rust 診断は `budgetExceeded`・`analysisBudget`・`sample` の先行順 82481・`at/whole/operations` の上限 65,536。`resource` を `items` に替えると `whole-budget Rust diagnostic differs`。無承認停止等も読者で拒否 | 予算の部分 0、子 1、両側 E0519、`budgetExceeded/expectedRejection` を別機で観測。C16 は台本で表層 499 とこの予算の一件を再読する | 別機で実行済み（予算の正例）。定義・診断の変異は手元の読者の対照だけで検出済み |
| 集約と最終 manifest | `_test_merge` は欠落、重複、指紋の不一致、子の非 0、偽の件数を拒否。再試行後も `attemptP1Violations` の一行を保持 | 別機で実 named の負例の合成を拒否し、正例の合成と再読を確認。無再利用の最終再読は既存の方針の自己検査で確かめ、F-CLOSE の実行には数えない | 別機で実行済み（named の合成と再読）。無再利用の対照は手元の読者の対照だけで検出済み |
| 資源・内部異常 | `_test_budget_timeout` と `_test_merge` は保存した停止・signal・子の非 0 を照合 | 別機で実監視を含む `formal_plan.py --self-test` を実行した。小さい模擬上限の対照であり、実際に 10 GiB を消費させてはいない | 別機で実行済み（監視の自己検査） |

## K10.05 と K10.08 への対応

閉じた範囲群の正 5・負 5 を Rust の `golden_suite` の `alias-range-group` 選択で実行した。負 5 は E0520、`single-width` の二つの範囲は [246, 265) と [313, 353) である。前者のみが C16 の主位置に入る。R60 の読者で固定 419 行を再照合して未結合 0。K10.05 の保存済み Rust writer の 499 行と承認済み予算 1 行を使う読者の対照では、正例 500 行を照合し、予算行の欠落・重複と、`single-width` の二番目を先頭に入れる 3 変異を拒否した。この 500 行は現行 Lean の実測ではない。実部分の C16 は K10.05 の手順で表層の 499 と `budget-whole-inner` の 1 を結ぶ。予算の元の診断と C16 の `location:null` を区別する。

[K10.05 の申し送り](../k10.05/results.md#k1006k1007-への申し送り)、[R60.11b の E0519](../../r60/r60.11b/results.md)、[R60.F1/F1b の別名](../../r60/r60.f1/results.md)、[R70 の F3/F5/F8](../../r70/checks.md#k10-へ渡す比較への影響) に対応する。区間実ソースの入口・設定、元の診断、VM の上限は引き続き既存の writer / reader の契約であり、この単位では変更していない。

### 引用票ごとの直接差分

[比較の責任ごとの直接差分](../changes.md#比較の責任ごとの直接差分)のパスを、単位の基準からレビュー保存版 `19025e599` までの `git diff --stat` と照合した。共有ファイルは各責任に記す。区間の共通ファイルは同節の照合パスに載らないものも、実際に読む段を示す。表の「なし」はその責任の比較器・writer に直接差分がないという意味であり、再実行不要という意味ではない。

| 引用票 | 直接差分のファイル（リポジトリ相対） |
|---|---|
| 01 脱糖 | `crates/benitoite/tests/desugar_export.rs`、`crates/benitoite/tests/desugar_export/exchange.rs`（共有 writer） |
| 02 組込み | なし |
| 03 独立の網羅性 | なし |
| 04 プログラムの網羅性 | `crates/benitoite/tests/desugar_export.rs`（共有 writer） |
| 05 表層単独 | `crates/benitoite/tests/desugar_export/exchange.rs`（共有 writer） |
| 06 表層一括 | なし |
| 07 独立交換 | `formal/tests/test_interval_exchange.py`、`formal/tests/test_interval_source_validation.py`、`formal/tests/test_named_final.py`、`formal/tests/test_range_exchange.py`、`formal/tests/interval-source-validation/interval-material.json`、`formal/tests/interval_source_compare.py`、`formal/tests/interval_vm_compare.py`、`formal/tests/interval_range_vm.py`、`formal/tests/interval_shift_vm.py` |
| 08 区間 identity | `crates/benitoite/tests/desugar_export/interval.rs`、`crates/benitoite/tests/desugar_export/interval/source.rs`、`formal/IntervalDiff/Main.lean`、`formal/Benitoite/Interval/Exchange.lean`、`formal/Benitoite/Interval/ExchangeExamples.lean` |
| 09 区間 manifest | `scripts/check/formal_interval.py`、`scripts/check/interval_artifacts.py`、`crates/benitoite/tests/desugar_export/interval/check-manifest.py` |
| 10 区間 range | `crates/benitoite/tests/desugar_export/interval/README.md`、`crates/benitoite/tests/desugar_export/interval/source.rs`、`crates/benitoite/tests/desugar_export/interval/check-manifest.py` |
| 11 区間 VM | `formal/tests/interval_vm_compare.py`、`formal/tests/interval_range_vm.py`、`formal/tests/interval_shift_vm.py`（07 と共有）。`interval/vm.rs` 自体には差分なし。VM の書き出しは共通の `interval.rs`、`interval/source.rs` と `exchange.rs` の変更を受ける |
| 12 全関係定義 | `crates/benitoite/tests/desugar_export/check_named.py` |
| 13 最終 manifest | 合成・再読の判定に直接差分なし。`scripts/check/test_policy.py` は非 Top の読者の自己検査だけを追加 |
| 14 処理系の本体別 F4 | なし。処理系の `crates/benitoite/src/` は変更していない |

表に含めない差分は、版 3 の文書 3 件（`formal/README.md`、`docs/design/01-spec/01-12-core-calculus.md`、`docs/design/07-quality/07-04-formal-semantics.md`）と、改造内の `effort-ledger.md`、`k10/k10.07/results.md`、`reviews/RV-K10.07.md`、この単位の `evidence/range-selection-waits-material.json`、`evidence/range-selection-waits-split.json`、`evidence/range-selection-waits-split-report.json` である。レビュー処置は 07・08・12 の既存ファイル各 1 件、本文と[追加対照台本](verify-rv-k10.07.py)に限る。

区間の `Exchange.Definition` に `rangeParams` を追加し、固定材料の `interval-material.json` にも `rangeParams: []` を足した。比較の鍵・判定欄、既存の固定期待そのもの、範囲検査の一般則、Lean の主な定理・補題の言明と仮定は変えていない。Rust の試験コードと Python の読者を版 3 に合わせたが、既存の交換・routing manifest は変えていない。

### K10.08 への申し送り

- [changes.md の照合パス](../changes.md#比較の責任ごとの直接差分)には `formal/Benitoite/Interval/` がどの行にもない。08 の照合パスへの追加候補として渡す。区間の読者と例の変更が 09〜11 の再読にも及ぶことを、F-CLOSE の起動前に確かめる。
- 07-04 の 78・891・899・901 行などに通常の交換を「corpus 19」と書いた箇所が残る。実装の通常の corpus は版 20 である。版 3 の区間交換とは別の既存の差なので、この単位では設計書を直さず D10 に渡す。
- K10.08 へ渡すのはレビュー後の関門、局所の成否、未実施の一覧である。局所の結果を F-CLOSE の部分に採らない。K10.06 の新受理 26 行の扱いは [同単位の締め](../k10.06/results.md#締め2026-11-29)を維持する。

## 手元の検査と変更ファイル

| 検査 | 観測 |
|---|---|
| Rust の既存 writer | `named-declarations`、`range-sources`、予算の書き出し、区間四 writer はすべて試験 1 件成功。区間の個別所要は約 5〜13 秒、予算は約 74 秒。別名の関連試験は 6 件成功 |
| 固定期待と最終読者 | `test_policy.py FormalProofReadbackTests` は 2 件、`test_named_final.py` は 8 件成功。区間の収集自己検査と、形式化の合成・予算・表層の Python のみの自己検査も通過。保存した資料や小対照の再読であり、Lean の結果には数えない |
| 構文・分類 | 変更した Python の構文と読込み、記載したコマンドの構文、`scripts/check.sh --level work --base 3e0f9bace287fb2bd1d6c489203b8e77e6b87478 --dry-run`、`--only python_syntax` の構文検査、`git diff --check` は終了 0。`== stop:` はない。左の検査は初回のもの。版 3 では Rust の試験ソースも変えたため、追加の書き出し・統合試験・clippy・fmt は[版 3 の実装](#範囲宣言を持つ版-3-の実装)に記す。手元の Cargo target は `<tmp>/target`、`CARGO_INCREMENTAL=0` とした |

追加試験の作成時の関門では、次を区別した。

| 対照 | 守る契約と退行 | 既存との違いと持ち主 |
|---|---|---|
| named の固定照合 | 両報告も同数を失う場合、または別の範囲で件数を埋めた場合に、元入力の範囲の欠落を拒否する | 以前の非ゼロ・同数の比較ではこの条件を要求していない。named の入力読者を直接使い、試験専用の入口を作らない |
| 区間の返却と番兵 | 正常 Bottom・returned の一点・返却後の非到達を独立に保つ | 同じ本体の既存の表に 3 変異を追加。前の値違いと欄欠落では Top 化と正常域への混入を直接区別しない。実 `intervalDiff` の入口を使う |
| 最終読者の入力欠落 | 鍵・順序が同じでも定義や match の欠落を拒否する | 既存の鍵・順序の対照に加え、同じ固定期待と最後の入力読者を使う。台本や監視に差し込み口を追加しない |

迷った点は、旧関門の件数条件の不足と、同じ変異が型検査で拒否されたことの区別である。取りまとめの決定は[非 Top 一箇所の対照](#非-top-一箇所の対照)に記した。準備と named の部分はいずれも計画と実際の境界別の終了状態が異なるが、比較器・共通実行器の終了条件は変更しない。

## mpgz690edgew での再現

初回は `_interval` で停止した。版 3 の動作を確認する場合は、先に[版 3 の別機検査](#版-3-の別機検査)を実行する。この節の冒頭の台本は初回の記録である。[六入口と固定部分](#六入口と固定部分)は版 3 の別機検査の後に使う。

取り込み後の作業木の根で実行する。既存の同一版のビルドを使う場合は道具の指紋を照合する。以下の少数用の計画は版 1 なので `run` に `--machine` は渡さない。合成に採らない予算一件の計画のみ `profile=full` を使う。既存の実行器がこの段に full の予算設定を要求するためであり、F-CLOSE とは別である。

```sh
set -eu
mkdir -p target
O=$(mktemp -d "$PWD/target/k1007.XXXXXX")
export O CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$O/cargo}"
(cd formal && lake build)
CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-cli" \
  cargo build --locked -p benitoite --features formal-exchange --bin benitoite
for kind in identity manifest range vm
do
  BENITOITE_DESUGAR_DIFF_DIR="$O/interval/$kind" \
    cargo test --locked --test desugar_export "export_interval_$kind" -- --nocapture
done
BENITOITE_DESUGAR_DIFF_DIR="$O/named" \
  cargo test --locked --test desugar_export export_named_declarations_smoke -- --exact --nocapture
BENITOITE_DESUGAR_DIFF_DIR="$O/alias" \
  cargo test --locked --test desugar_export alias_ranges::export_alias_range_atom_order -- --exact --nocapture
BENITOITE_DESUGAR_DIFF_DIR="$O/range" \
  cargo test --locked --test desugar_export range_sources::export_range_sources -- --exact --nocapture
python3 -B scripts/check/generate-budget.py "$O/budget/source"
BENITOITE_AT_ENTRY_SOURCES="$O/budget/source" BENITOITE_DESUGAR_DIFF_DIR="$O/budget" \
  cargo test --locked --test desugar_export exports_at_entry_comparison -- --nocapture

CLI="$CARGO_TARGET_DIR/formal-cli/debug/benitoite"
python3 -B scripts/check/formal_plan.py _interval -- \
  --output "$O/interval-comparison" --source-dir "$O/interval/identity" \
  --rust-dir "$O/interval/identity" --rust-dir "$O/interval/manifest/manifest-interval" \
  --rust-dir "$O/interval/range/interval" --vm-dir "$O/interval/vm" --cli "$CLI"
python3 -B crates/benitoite/tests/desugar_export/interval/check-manifest.py \
  --source-dir "$O/interval/identity" --independent-dir "$O/interval-comparison" \
  --output "$O/interval-manifest"
python3 -B formal/tests/test_interval_source_validation.py
python3 -B formal/tests/test_proof_recheck.py "$PWD/formal/.lake/build/bin/surfaceCheck"
python3 -I formal/tests/test_named_exchange.py
python3 -B scripts/check/formal_plan.py --self-test
```

区間の再読では独立の 5 profile × 2 mode が各 1 で、比較件数は正。実 VM の arithmetic・range・shifts を区別する。次の対照は出力先を分け、成功資料を上書きしない。番兵・returned・別本体・段停止は区間台本が実入口で照合する。profile 欠落は `profile-manifest.json` の `profiles` 一行を除いた別の `comparison` を `formal_interval.counts` に渡し、`missing profile/mode` を確認する。VM 出力自体の欠落は四 writer の VM の複写で `shifts` ディレクトリを一つ除き、同じ `_interval` を別出力へ渡す。領域・入力が欠けた試行を比較成功や予算停止に数えない。

### 六入口と固定部分

六入口と部分の入力には次のコマンドで同じ複写を用意する。独立の網羅性（版 8）は既存の named fixture、プログラムの網羅性（版 9）は同じ `named-declarations` writer の sidecar を二試行でそのまま使う。先に生報告を別に採るのは、固定関門が負例を起動前に拒否するためである。

```sh
python3 -B - <<'PY'
from copy import deepcopy
from pathlib import Path
import hashlib, os, runpy, shutil, subprocess, sys
sys.path.insert(0, 'scripts/check')
import formal_plan as p

root = Path.cwd()
out = Path(os.environ['O'])
stem = 'named-declarations'
stage = 'named-input-' + stem
reader = runpy.run_path('crates/benitoite/tests/desugar_export/check_named.py')
source = out/'named'/f'{stem}-corpus.json'
good = reader['without_candidates'](p._read(source))
bad = deepcopy(good)
def binding(corpus):
    [d] = [d for d in corpus['inputs'][0]['definitions'] if d['name'].partition(' (')[0] == 'project']
    return d['scope']['inScope']['surface']['body']['bind']['ty']['data']['args'][0]['opaqueApp']['ix']
assert binding(bad) == {'fixed': {'path': {'tree': ['data']}}}
binding(bad)['fixed'] = 'top'
assert reader['check_named_ranges'](good, stem) == 17 and reader['non_top_ranges'](bad) == 16

def git(*args):
    return subprocess.check_output(['git', *args])
head = git('rev-parse', 'HEAD').decode().strip()
base = '3e0f9bace287fb2bd1d6c489203b8e77e6b87478'
changed = git('diff', '--name-only', '-z', 'HEAD').split(b'\0')[:-1]
state = dict(changedPaths=[path.decode() for path in changed],
             diffSha256=hashlib.sha256(git('diff', '--binary', 'HEAD')).hexdigest(), untracked=[])
lean = subprocess.check_output(['lean', '--version'], cwd='formal', text=True).strip()
config = dict(cargoFeatures=[], leanArgs=['-M','12288'], exchangeVersions=p._DOCUMENT_VERSIONS,
              seed=0, proofSteps=dict(value=100000, source='製品の既定'), timeoutSeconds=p._TIMEOUTS,
              memoryLimits=p._MEMORY_LIMITS,
              proofExchange=dict(maxRounds=2, proofMultiplier=10, source='比較の既定'))

def draft(folder, stage, bundle, *, expected=(), profile='local'):
    names = p._unit_tools(stage) | {'lean'}
    tools = [dict(name=name, version=lean if name=='lean' else p._tool_file(name).name,
                  sha256=p.digest(p._tool_file(name))) for name in sorted(names)]
    toolchain = root/'formal/lean-toolchain'
    tools.append(dict(name='lean-toolchain', version=toolchain.read_text().strip(), sha256=p.digest(toolchain)))
    if expected:
        [fixed] = expected
        key = dict(group=fixed['key']['group'], input=fixed['key']['input'])
        keys, rows = [key], [fixed['key']]
        for name in {fixed['approval']['decision'], *(ref['path'] for ref in fixed['evidence'])}:
            target = bundle/name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(root/name, target)
        sha = hashlib.sha256(p._canonical(expected).encode()).hexdigest()
        p._write(folder/'expected-diff.json', dict(version=1, baseSha256=sha, expectedSha256=sha,
                                                 changes=[], unexplained=[]))
    else:
        keys, rows = [p._gate_key(stage)], []
    unit = dict(id=stage+'-0000', stage=stage, first=0, last=1, dependsOn=[],
                keys=keys, rowKeys=rows, expected=list(expected))
    conf = dict(config, exportTestOptLevel=p._EXPORT_TEST_OPT_LEVEL,
                productionProofMultiplier=1) if profile=='full' else config
    plan = dict(version=1, profile=profile, base=base, head=head, source=state, tools=tools, config=conf,
                artifacts=[p._reference(bundle, f) for f in sorted(bundle.rglob('*')) if f.is_file()], units=[unit])
    p._plan(plan, bundle)
    p._write(folder/'draft.json', plan)

for label, corpus in (('named-ok',good), ('named-top',bad)):
    folder = out/label
    bundle = folder/'bundle'
    bundle.mkdir(parents=True)
    for name in p._gate_inputs(stage):
        shutil.copyfile(out/'named'/name, bundle/name)
    p._write(bundle/source.name, corpus)
    draft(folder, stage, bundle)

    raw = folder/'raw'
    raw.mkdir()
    c,b,s = (bundle/f'{stem}-{role}.json' for role in ('corpus','builtins','stdlib'))
    commands = dict(desugarDiff=[c,b,s], builtinCheck=[c,b,s], surfaceCheck=[c,b,s,'golden',stem],
                    surfaceCheckAll=[c,b,s], coverageProgramDiff=[out/'named'/f'{stem}-coverage.json',b],
                    coverageDiff=[root/'formal/tests/named-exchange/coverage.json'])
    exits = {}
    for tool,args in commands.items():
        report = raw/f'{tool}.json'
        with (raw/f'{tool}.log').open('w') as log:
            child = subprocess.run([p._tool_file(tool), *args, report], stdout=log, stderr=subprocess.STDOUT)
        exits[tool] = child.returncode
    p._write(raw/'exits.json', exits)
    assert len(exits) == 6 and all(code in (0,1,2) for code in exits.values()), exits
    if label == 'named-ok':
        assert list(exits.values()) == [0]*6, exits
    for tool in ('coverageDiff','coverageProgramDiff'):
        report = p._read(raw/f'{tool}.json')
        assert exits[tool] == 0 and report['matched'] > 0 and report['mismatched'] == report['fuelExhausted'] == 0
    wanted = 17 if label=='named-ok' else 16
    for tool in ('desugarDiff','surfaceCheckAll'):
        report = p._read(raw/f'{tool}.json')
        assert report['nonTopRanges'] == wanted, (label,tool,exits[tool],report)
    print(label, wanted, exits)

folder = out/'range-part'
shutil.copytree(out/'range/range-sources', folder/'bundle/range-sources')
draft(folder, 'range-sources', folder/'bundle')

folder = out/'budget-part'
bundle = folder/'bundle'
shutil.copytree(out/'budget/source', bundle/'whole-budget/source')
at = bundle/'whole-budget/at-entry'
shutil.copytree(out/'budget/at-entry/budget-whole-inner', at/'budget-whole-inner')
shutil.copyfile(out/'budget/at-entry/rust-observed.json', at/'rust-observed.json')
[fixed] = [row for row in p._read(root/'scripts/check/fixtures/formal-surface-expectations.json')
           if row['key']['input'] == 'budget-whole-inner']
draft(folder, 'budget-whole-inner', bundle, expected=[fixed], profile='full')
PY

formal() { bash scripts/check-formal.sh "$@"; }
for label in named-ok named-top range-part budget-part
do
  folder="$O/$label"
  formal prepare --plan "$folder/draft.json" --output "$folder/prepared"
  case "$label" in
    named-*) part=named-input-named-declarations-0000 ;;
    range-part) part=range-sources-0000 ;;
    budget-part) part=budget-whole-inner-0000 ;;
  esac
  P="$folder/prepared/execution-plan.json"
  B="$folder/prepared/bundle"
  S="$folder/attempts"
  mkdir "$S"
  if [ "$label" = named-top ]; then
    code=0
    formal run --part "$part" --plan "$P" --input "$B" --output "$S/$part" || code=$?
    test "$code" -eq 1
    rg -F 'project: bind.ty range differs (non-Top occurrences 16, expected 17)' "$S/$part/command-0000.log"
    code=0
    formal merge --plan "$P" --input "$B" --results "$S" --output "$folder/merged" \
      > "$folder/merge.log" 2>&1 || code=$?
    test "$code" -eq 1
    rg -F 'unexpected command exit 2' "$folder/merge.log"
    test ! -e "$folder/merged/results.json"
  else
    formal run --part "$part" --plan "$P" --input "$B" --output "$S/$part"
    if [ "$label" != budget-part ]; then
      formal merge --plan "$P" --input "$B" --results "$S" --output "$folder/merged"
      formal verify --plan "$P" --output "$folder/merged"
    fi
  fi
done
python3 -B - "$O" <<'PY'
import json, sys
from pathlib import Path
out = Path(sys.argv[1])
bad = out/'named-top/attempts/named-input-named-declarations-0000/part.json'
failed = json.loads(bad.read_bytes())
assert failed['exit']['code'] == failed['commandExits'][0]['exit']['code'] == 2, failed['exit']
assert not failed['rows'] and failed['counts']['matched'] == 0
budget = out/'budget-part/attempts/budget-whole-inner-0000/part.json'
observed = json.loads(budget.read_bytes())
[row] = observed['rows']
assert observed['exit']['code'] == 0 and observed['commandExits'][0]['exit']['code'] == 1
assert (row['comparison'], row['reason']) == ('expectedRejection', 'budgetExceeded'), row
for side in ('rust', 'lean'):
    assert (row[side]['status'], row[side]['code'], row[side]['location']) == ('rejected', 'E0519', None), row
PY
```

別名の負例は `$O/alias/alias-range-atom-order-corpus.json` の複写で、`absolute` のコア側 `header.params[0].fn.eff` にある `File.Read` の固定絶対パスを、同じ入力の `based` の固定起点付きパスに一つだけ替える。元と複写をそれぞれ `desugarDiff corpus builtins stdlib report` に渡し、正例 0 と負例 1、差の定義名と欄を採る。 `builtinCheck corpus builtins stdlib report` の別の複写では builtins の `inputs` に同じ要素を一つ追加し、重複による準備拒否を採る。これらのコマンドは `formal/.lake/build/bin/` の実行ファイルを使う。`test_named_exchange.py` の並び・重複だけの受理と、原子の欠落の拒否とは別に記録する。

全体予算の実部分の子は 1 でも、既存の承認どおり両側 E0519、解析状態一致、`budgetExceeded/expectedRejection`、位置 null なら部分は 0 である。K10.05 の [実行手順](../k10.05/results.md#mpgz690edgew-での確認)で採った同条件の表層 499 行との `--registered --c16` に、新しい `$O/budget-part/attempts/budget-whole-inner-0000/part.json` を渡す。同条件の表層部分を引用できなければ、K10.05 の手順で再採取する。固定 419 から現行 500 への対応、符号と一次位置、未結合 0、予算行が一度だけ現れることを確認する。

| 残る工程 | 合格に必要な観測 | 見込み |
|---|---|---|
| writer・区間・独立交換の小試行 | 四 writer 各 1 件、正常 Bottom と返却一点、番兵を混ぜた試行の差、別本体・profile/VM 欠落・打切りの理由を生報告と再読で照合。範囲の署名と終了を変えない | 既存ビルド込みの現行は不明。まず少数の個別 writer と独立比較を実行し、10 分を超える範囲を分ける |
| 名付きと範囲・予算の固定部分 | 部分の ID と指紋、六入口の 17／16、正例の合成成功、負例の外側の run と合成の 1（部分と子の実測は 2）、範囲の既定拒否 8、0 件成功なし、C16 の 500 行を記録 | 小試行から更新。全件 writer をやり直す場合は時間を別に見積もる |
| 作業末とレビュー | `scripts/check.sh --level work --base 3e0f9bace287fb2bd1d6c489203b8e77e6b87478 --only python_syntax,policy_selftest` と変更台本の構文検査。Claude に全行の観測と終了差を確認してもらい、未確認を K10.08 の起動前に閉じる | 検査・レビュー待ちは不明 |

## 別機での停止原因と再開

mpgz690edgew では `dc02c3db0136042002b9777442992a8627cfc86d` で区間四 writer、名前付き・範囲・予算の書き出しと作業末の work が通った。`_interval` は `real-source-1/source-analysis-15-definition-0` の読取りで終了 2 を受け、以降の手順は未到達である。取りまとめが同じ出力に `3e0f9bace287fb2bd1d6c489203b8e77e6b87478` の台本を適用しても再現した。原ログ `<tmp>/k1007-remote/repro.log` は 408,236 B、SHA-256 `c889aa554c4aab907ecdc970457474133ad16d35fbe08559b9e4d819a526ba56` である。

### 入力と読者の切り分け

| 資料 | 実際の入力鍵と観測 |
|---|---|
| `real-source-0/source-analysis-15.json.gz` | `interval:arithmetic-Integer8`。identity writer の別入力。本体 12 件、`matched=true`、`accepted=true`。2,057 B、SHA-256 `ba2ab78acfcd68f91de075e3395e2e2d9b682a9c1164fa0acfc312b50331d93a` |
| [絞る前の Rust の材料行](evidence/range-selection-waits-material.json) | `golden:testdata/eval/range-selection-waits.bnt`。区間 manifest writer から採った。比較材料は `.size` 一定義で、引数に `rvar:0` があるが範囲宣言の欄はない。全関係定義は `.size` と `.main` であり、元の manifest で除外するのは `.main`（`outsideRangeVariable`）だけ |
| [別機で拒否された入力](evidence/range-selection-waits-split.json) と [報告](evidence/range-selection-waits-split-report.json) | 上と同じ入力鍵。唯一の変数は `modules[0].definitions[0].params[0].opaque.ix.rvar = 0`。`invalidInput: "range variable outside declaration"`、終了 2。入力 8,737 B、SHA-256 `d32cf8d8d5558e33d4dbd6d156f4afda0ec012726c6433f05bcb162da3a0e9cb` |

`source-analysis-15` の番号は各資料の集合で数え直すので、同じ番号だけで前後を結べない。`.size` については、手元にあった基準版の writer 三文書から同じ入力鍵を選んだ。`expected` を除く定義 JSON は絞り込み前と別機の失敗入力で完全に一致した。さらに、実際の `compare_excluding` が子に渡す JSON を、Lean を起動せずに採ると、別機の失敗入力の全体と JSON として一致した。台本は選んだ定義をそのまま再利用し、先行する本体の消費を初期状態に残す。範囲宣言を削る処理はなく、元の `apiAt` も空である。同じ入力鍵の `interval-manifest-corpus.json` にも、絞り込み前から同じ宣言なしの `rvar:0` があった。

原因は [Rust の区間 writer](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) と [独立区間の読者](../../../../../formal/Benitoite/Interval/Exchange.lean) の契約の食い違いである。元ソースは `size[range R: path](p: Scope.PathIn[R])` と宣言する。Rust の `interval_definitions` は宣言の個数を `Surface.range_bound = Some(1)` に設定する。これによって `range_index` は 0 を宣言内と判断して書き出すが、`interval_definitions` の出力と `interval/source.rs::connect` が作る材料のどちらにも範囲宣言の欄がない。通常の corpus では `header.rangeParams = ["path"]` があり、区間の材料とは別である。

Lean の `decodeCorpus` は、独立区間の版 2・埋め込み表層 18 を確認した後に `validateRanges 0` を呼ぶ。`validateRanges` は定義とその祖先に宣言欄がないので深さ 0 を引き継ぎ、`checkRefinedIxInput` の `0 < 0` が成り立たない。今回の深さ 0 は入力の形に対して正しい。また、`readDefinition` は既存の欄と任意の `evaluation` だけを許す。したがって、Python で `rangeParams` を足しても既存の区間の形式には適合しない。解析時に `eraseTy` が行う変換も、この読取りの拒否より後であり、`eraseIndex` は `rvar` の番号を保持する。

### 発生時期と見落とした範囲

`checkRefinedIxInput` の範囲外の検査は `eb4f0ef9b`、独立区間の `decodeCorpus` から `validateRanges 0` を呼ぶ変更は `ed2ab04df`（2026-11-07）にある。K10-L.01 の `1f62cf722`（2026-11-28）は通常の corpus を版 20 にしたが、区間の読者のこの呼び出しや深さの計算は変更していない。

差が生じたのは **R60.D-fix の `790c846bf`（2026-11-27）** である。この差分が区間 writer に宣言の深さを渡す処理を加え、`.size` を比較対象に戻した。変更前は `.size` と `.main` が両方とも除外されていた。R60 の局所検査は Rust の書き出しで列挙と添字を確認したが、独立区間の全比較は K10 に残した。[R60.D-fix の局所検査](../../r60/r60.d-fix/results.md#局所検査)、[R60 の引き渡し](../../r60/checks.md)

K10-L.01 以降の記録を照合したところ、K10.13 は `nonintegerMatch` の閉じた一入力を `intervalDiff analyze` に直接渡し、K10.14 は区間の書き出しと元位置の照合まで行った。K10-L.03 の既定ビルド、後続の表層・名前付き・予算の局所検査にも、この範囲パラメータ付き入力を除外付きの `_interval` に渡した記録はない。確認した記録では、K10.07 の別機試行がこの経路の最初の実行である。前段の成功をこの経路の成功として引用しない。[K10.13 の別機の観測](../k10.13/results.md)、[K10.14 の採取範囲](../k10.14/results.md)

### 処置案と別機での再開

この時点では調査と資料の保存だけを行い、Rust・Lean・比較台本・固定期待は変更していない。処置案は、Rust の `range_signatures` から得た**種類の順序付きの列**（`.size` は `["path"]`）を、区間の定義ごとの範囲宣言として材料と manifest 用入力の両方に保持することである。次に、区間の厳密な読者がその欄を正規の宣言として受け入れ、宣言の深さで既存の範囲検査を行う。宣言を使うので、出現する最大の添字から深さを推定する必要はない。`validateRanges` の一般則や通常 corpus 20 の署名・版を緩める案ではない。独立区間の形式と互換性の判断は設計者に諮り、読者を先に確定してから writer を合わせる。`.size` を再び除外する、Top にする、終了 2 を成功にする処置は行わない。

修正前の負例だけを別機で再確認する場合は、版 2 の読者をビルドしたリポジトリ根で次を実行する。止まった過去の出力を上書きしない。版 3 の読者での旧版の拒否と宣言欠落の拒否は、後掲の二つの別の対照で確認する。

```sh
D=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.07
mkdir -p target
R=$(mktemp -d "$PWD/target/k1007-range-probe.XXXXXX")
rc=0
formal/.lake/build/bin/intervalDiff analyze "$D/evidence/range-selection-waits-split.json" \
  "$R/split-report.json" > "$R/split.log" 2>&1 || rc=$?
test "$rc" -eq 2
rg -F 'range variable outside declaration' "$R/split.log"
```

## 範囲宣言を持つ版 3 の実装

2026-11-29 の設計者の決定に従い、独立区間の入力と報告を版 2 から 3 に上げた。定義の `rangeParams` は必須の配列で、範囲パラメータの種類 `path`・`host`・`endpoint` を宣言順に並べる。宣言のない関数と定数では `[]` とする。通常の corpus 20、埋め込みの表層 18、走査順 1、比較鍵、判定欄、終了条件は変更していない。

| 責任 | 直接差分と確認 |
|---|---|
| Lean の独立区間の読者と報告（F-LOCAL、F-CLOSE の区間段） | `Interval/Exchange.lean` の `decodeCorpus` と `readDefinition` を先に変更した。従来の `validateRanges 0` が定義オブジェクトの配列長を深さに採る。新たに深さを推測したり二重に走査したりせず、`readDefinition` は欄の存在と種類を厳密に照合し、復号済みの `Definition` に保持する。`analyzeCorpus`・`evalCorpus`・`IntervalDiff/Main.lean` の入力拒否報告は同じ版 3 を使う。範囲の一般則、`checkRefinedIxInput_sound` の言明、主定理・公理・信頼条件は変更していない |
| 読者の固定例 | `Interval/ExchangeExamples.lean` で、`["path"]` を持つ引数の `rvar:0` の受理、宣言欠落、`rvar:1`、未知の種類、版 2 を別々に検査する。変数のない入力でも欄の省略を拒否する。レビュー処置では定数の空配列を `["path"]` にすると `constant cannot have range parameters` で拒否する例を追加した。追加例の実行は別機の台本に残る |
| Rust の書き出し（F-LOCAL、F-CLOSE の区間資料） | `desugar_export/exchange.rs::interval_definitions` は `range_signatures` の並びから欄を書き、その配列と同じ長さを表層の書き出しに使う。`interval/source.rs::connect` で欠落を空配列にせず、解析材料と manifest 用入力に同じ欄を渡す。`interval.rs` の独立区間の版は 3 とする。`desugar_export.rs` の固定例は範囲なし、`["path"]`、`["host","path","endpoint"]` の順と既存の範囲外の扱いを確かめる |
| Python の交換と再読（F-LOCAL、F-CLOSE の区間段） | `interval_artifacts.py` で版と報告の読取りを共用し、`formal_interval.py`、`check-manifest.py`、`test_interval_exchange.py`、`test_range_exchange.py`、`interval_source_compare.py`、`interval_vm_compare.py`、`interval_range_vm.py`、`interval_shift_vm.py` を合わせた。除外付きの集約は同じ形を保ち、その子の実報告を再読する。`test_interval_source_validation.py` とその材料は空の宣言と版 3 を要求し、その二点だけを元の字面に戻して既存の固定指紋と照合する。K10.05 の期待、保存済みの版 2 の失敗資料、固定指紋そのものは書き換えていない |

手元では `<tmp>/target` で `desugar_export` の 115 件、区間四 writer の各 1 件、範囲宣言の固定試験 1 件が通った。clippy は既定の `gc-mark-sweep` と検査用の `gc-mark-sweep,heap-verify,alloc-stats`、および `formal-exchange` の追加構成で通った。いずれも `--all-targets -- -D warnings` を使った。fmt は `--all -- --check` が通った。

変更した Python の構文と読込み、`formal_interval.py --self-test`、work の dry-run（基準 `3e0f9bace287fb2bd1d6c489203b8e77e6b87478`、`== stop:` なし）を確認した。固定指紋のうち正負の入力 10 ファイルは、Lean を介さず生成して照合できた。報告の指紋の照合は別機に残る。

新しい Rust 出力では、解析材料と manifest 用入力の双方で `.size` が `rangeParams: ["path"]` と `rvar:0` を持ち、除外は `.main` だけであった。さらに比較器を起動せずに `compare_excluding` が渡す入力を採ると、過去の失敗入力との JSON の差は版とこの宣言だけであった。子の期待終了は 0 のままである。手元では Lean、lake、surfaceCheck を実行していない。

### 英語版へ移す箇所

| 日本語の変更箇所 | 英語版へ移す内容 |
|---|---|
| [01-12「区間解析の独立交換の読者」](../../../../design/01-spec/01-12-core-calculus.md#区間解析の独立交換の読者) | `Exchange.Definition` の範囲宣言、番号の上限と版 3 |
| [07-04「区間解析の独立交換の読者」](../../../../design/07-quality/07-04-formal-semantics.md#区間解析の独立交換の読者) と「区間解析を含む全比較への接続」 | 必須の欄、種類と順、宣言がない場合の空配列、旧版の拒否、材料と manifest の両方での保存、報告の版。「既存 corpus・sidecar と別の」を「通常の corpus と別の」に変更し、評価モードの段落の「corpus 19」も「通常の corpus」に変更した。「範囲の欄は区間解析の結果を変えない」に代えて、宣言の検査から区間解析の結果やエフェクトの被覆を結論しないとした。`standards` と `apiAt` は宣言の検査とは別の段落にした |
| [formal の README](../../../../../formal/README.md) と [区間の書き出しの README](../../../../../crates/benitoite/tests/desugar_export/interval/README.md) | 区間の三つの版と、材料・正規の manifest 用入力の違い |

利用者向けの構文・署名と六入口の書式には移す変更がない。

### 版 3 の別機検査

初回の既定ビルドと work の `formal_build` は `ExchangeExamples.lean` の二対象の `match` で停止した。不一致枝を `| _, _ => false` に直したので、mpgz690edgew で `(cd formal && lake build intervalDiff && lake build)` を再実行し、以下の手順を続ける。手元では Lean を実行していない。

mpgz690edgew で、修正版の作業木の根から実行する。`OLD` は修正前の `649bc3a229e2c5204d8e0b4075d76670db53792e` の作業木を指す。初回の資料は上書きしない。`R` は監査、四 writer、区間比較の新しい出力先である。

```sh
set -eu
: "${OLD:?版 2 の作業木の絶対パスを指定する}"
test "$(git -C "$OLD" rev-parse HEAD)" = 649bc3a229e2c5204d8e0b4075d76670db53792e
mkdir -p target
R=$(mktemp -d "$PWD/target/k1007-interval-v3.XXXXXX")
export R CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$R/cargo}"

(cd "$OLD/formal" && lake build) >"$R/build-before.log" 2>&1
(cd "$OLD/formal" && BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 \
  lake env lean -M 12288 tests/refinement_type_audit.lean) >"$R/axioms-before.log" 2>&1
(cd formal && lake build intervalDiff && lake build) >"$R/build-after.log" 2>&1
(cd formal && lake env lean -M 12288 Benitoite/Interval/ExchangeExamples.lean) \
  >"$R/exchange-examples.log" 2>&1
(cd formal && BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 \
  lake env lean -M 12288 tests/refinement_type_audit.lean) >"$R/axioms-after.log" 2>&1
cat >"$R/interval-axioms.lean" <<'LEAN'
import Benitoite
#print axioms Benitoite.Exchange.checkRefinedIxInput_sound
#print axioms Benitoite.Interval.analyzeBase_normal_sound
#print axioms Benitoite.Interval.analyzeBase_warning_sound
#print axioms Benitoite.Interval.BudgetAnalysis.analyze_warning_sound
#print axioms Benitoite.Interval.BudgetAnalysis.analyzeBody_independent_sound
LEAN
(cd "$OLD/formal" && lake env lean -M 12288 --stdin) \
  <"$R/interval-axioms.lean" >"$R/interval-axioms-before.log" 2>&1
(cd formal && lake env lean -M 12288 --stdin) \
  <"$R/interval-axioms.lean" >"$R/interval-axioms-after.log" 2>&1
for stage in before after
do
  awk -f scripts/check/formal_axioms.awk "$R/axioms-$stage.log"
  awk -f scripts/check/formal_axioms.awk "$R/interval-axioms-$stage.log"
done
diff -u "$R/axioms-before.log" "$R/axioms-after.log"
diff -u "$R/interval-axioms-before.log" "$R/interval-axioms-after.log"

CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-cli" \
  cargo build --locked -p benitoite --features formal-exchange --bin benitoite
for kind in identity manifest range vm
do
  BENITOITE_DESUGAR_DIFF_DIR="$R/interval/$kind" \
    cargo test --locked --test desugar_export "export_interval_$kind" -- --nocapture
done
```

最初に既存の失敗入力で受理・宣言欠落・範囲外・旧版を区別する。正例に足す宣言は、新しい材料と manifest 用入力に同じ形で存在することを先に要求する。期待値は過去の失敗入力のままである。

```sh
python3 -B - <<'PY'
from copy import deepcopy
import json, os, subprocess, sys
from pathlib import Path
sys.path.insert(0, 'scripts/check')
from interval_artifacts import INTERVAL_EXCHANGE_VERSION, input_rows, read_interval_report

root = Path(os.environ['R'])
evidence = Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.07/evidence')
old = json.loads((evidence/'range-selection-waits-split.json').read_bytes())
[entry] = old['inputs']
[module] = entry['modules']
[definition] = module['definitions']
source = root/'interval/manifest/manifest-interval'
for filename in ('interval-material.json', 'interval-manifest-corpus.json'):
    [row] = [r for r in input_rows(source/filename) if r['name'] == entry['name']]
    [actual] = [d for m in row['modules'] for d in m['definitions'] if d['name'] == definition['name']]
    assert actual['rangeParams'] == ['path']
    assert actual['params'] == definition['params']
good = deepcopy(old)
good['version'] = INTERVAL_EXCHANGE_VERSION
good_definition = good['inputs'][0]['modules'][0]['definitions'][0]
good_definition['rangeParams'] = ['path']
missing = deepcopy(good)
del missing['inputs'][0]['modules'][0]['definitions'][0]['rangeParams']
outside = deepcopy(good)
outside['inputs'][0]['modules'][0]['definitions'][0]['params'][0]['opaque']['ix']['rvar'] = 1
for label, corpus, code, reason in (
    ('declared', good, 0, None),
    ('missing-declaration', missing, 2, 'range variable outside declaration'),
    ('outside-declaration', outside, 2, 'range variable outside declaration'),
    ('old-version', old, 2, 'unsupported interval corpus version'),
):
    inp, report = root/(label+'.json'), root/(label+'.report.json')
    inp.write_text(json.dumps(corpus, ensure_ascii=False))
    child = subprocess.run(['formal/.lake/build/bin/intervalDiff', 'analyze', inp, report],
                           capture_output=True, text=True)
    (root/(label+'.stdout')).write_text(child.stdout)
    (root/(label+'.stderr')).write_text(child.stderr)
    assert child.returncode == code, (label, child.returncode, child.stderr)
    value = read_interval_report(report)
    if reason is None:
        assert value['matched'] and value['accepted'] and value['comparedCount'] == '1', value
    else:
        assert not value['accepted'] and value['invalidInput'] == reason, value
PY
```

初回に止まった `_interval` を先頭から再開する。出力先を分け、初回に成功した名前付き・範囲・予算の書き出しとは混ぜない。

```sh
CLI="$CARGO_TARGET_DIR/formal-cli/debug/benitoite"
python3 -B scripts/check/formal_plan.py _interval -- \
  --output "$R/interval-comparison" --source-dir "$R/interval/identity" \
  --rust-dir "$R/interval/identity" --rust-dir "$R/interval/manifest/manifest-interval" \
  --rust-dir "$R/interval/range/interval" --vm-dir "$R/interval/vm" --cli "$CLI"
for source in identity manifest/manifest-interval
do
  case "$source" in
    identity) label=identity ;;
    *) label=manifest ;;
  esac
  python3 -B crates/benitoite/tests/desugar_export/interval/check-manifest.py \
    --source-dir "$R/interval/$source" --independent-dir "$R/interval-comparison" \
    --output "$R/interval-manifest-$label"
done
python3 -B formal/tests/test_interval_source_validation.py
python3 -I formal/tests/test_range_exchange.py
python3 -B formal/tests/test_proof_recheck.py "$PWD/formal/.lake/build/bin/surfaceCheck"
python3 -I formal/tests/test_named_exchange.py
python3 -B scripts/check/formal_plan.py --self-test
```

続いて [六入口と固定部分](#六入口と固定部分) を最初の Python の塊から実行する。初回の出力の `named`・`alias`・`range`・`budget` だけを新しい `O` に複写するか、初回台本の四 writer の後から `CLI=` の前までを新しい `O` で再実行する。初回の `interval-comparison` は複写しない。新しい状態で `answer_proof_queries` を用意してから再開する。

```sh
mkdir -p target
O=$(mktemp -d "$PWD/target/k1007-parts.XXXXXX")
export O
: "${PREVIOUS_O:?初回の named・alias・range・budget の書き出し元を指定する}"
for part in named alias range budget
do
  cp -R "$PREVIOUS_O/$part" "$O/$part"
done
CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
```

| 残る工程 | 合格条件 | 見込み |
|---|---|---|
| Lean のビルド・局所例と監査 | `intervalDiff` の対象ビルド、既定ビルド、全 `#guard` が通る。前後の公理の許容検査と一覧の差分検査が通る | 不明。旧版の既存ビルドの有無による |
| 四 writer と一定義の試行 | 各 writer が 1 件成功する。`.size` は終了 0、比較 1。宣言欠落と `rvar:1` は範囲外で終了 2、版 2 は版の不一致で終了 2 | writer は手元で個別に約 5〜13 秒。別機は不明 |
| 失敗段の再開と再読 | `_interval` は終了 0、独立の 5 profile × 2 mode の比較件数は正、実 VM の三領域が揃い、`check_stopped_independent: 1` が残る。元入力では `.size` が一致し、`.main` だけが元の理由で除外される。区間 manifest 二系統と固定指紋の照合も通る | 不明 |
| 未到達の六入口・固定部分とレビュー | K10.07 の正 17・非 Top 一つの負 16、外側の run と合成の終了 1（部分と子の実測は 2）、`range-sources`・`budget-whole-inner` と C16 の 500 行を確認する。取りまとめのレビュー後に K10.08 へ渡す | 不明 |

## 取りまとめが別機で走らせた版 3 の結果（mpgz690edgew、2026-11-29）

取りまとめが `e062c26b05586e3db2cf540b551e43fc7b64ecda` を取り出し、上の「版 3 の別機検査」の三つの手順の塊、元の「mpgz690edgew での再現」の手順の全体（六入口と固定部分を含む）、作業末の work を続けて走らせた（`timeout` は使わない）。一回目（`5efdb2f9f`）は `ExchangeExamples.lean` の `match` の誤りで Lean のビルドが止まり、直した後にやり直した。再現の手順の一回目は、別機に `rg` がないため途中で止まった（その時点までの段は通っていた）。`rg -F` を `grep -F` に替えて走らせ直した。

| 実行 | 終了 | 観測 | 所要 |
|---|---:|---|---:|
| 版 3 の別機検査の三つの塊（版 2 の作業木 `649bc3a22` と比べる） | 0 | 版 2・版 3 とも Lean のビルドが通り、局所の例 `ExchangeExamples.lean` が通った。公理の監査の宣言ごとの依存の一覧と、区間の主な補題 5 件の `#print axioms` は、版 2 と版 3 で差がない。`.size` の一件は、宣言付きで終了 0・一致（比較 1 件）、宣言の欠落と範囲外の添字は終了 2「range variable outside declaration」、旧い版 2 は終了 2「unsupported interval corpus version」。`_interval` を最初から新しい出力先で走らせ、`check-manifest.py` の identity と manifest の両方の再読が通った | 440 秒（最大常駐量 4.6 GB） |
| 元の再現の手順の全体（`rg` を `grep` に替えたもの） | 0 | 区間の四つの書き出しと比較、名前付きの正例（六入口とも 0）と非 Top を一箇所 Top にした負例（`surfaceCheck`・`surfaceCheckAll` が 1、部分の終了 2、`named-declarations: project: bind.ty range differs (non-Top occurrences 16, expected 17)`、合成は `unexpected command exit 2` で 1）、範囲・予算の固定部分、予算の一件の `expectedRejection`・`budgetExceeded`・両側 E0519 | 747 秒 |
| `scripts/check.sh --level work --base 3e0f9bace287fb2bd1d6c489203b8e77e6b87478` | 0 | 29 ファイルの差分から、書式、既定の clippy、既定の lib、関係する統合テスト、規約、Skill 生成、仕様集計、方針の自己検査、形式化の既定のビルドを選び、全て成功 | 1,033 秒 |

全出力の SHA-256 は、版 3 の検査 `b04425e9bf2c09554630c2b061043ae37456b13028f529d081666904a7096b76`、再現 `e500161b644cd99656f7b556bc09fe3540efd261b5a5ae1c85aba459690f2a47`、作業末 `adc3c10f7efcbc89a8e7c7d1bc55e36ea91bf55444280c05e0bd7ac3564efc32` である（写していない）。この実績に、下の追加対照の成功は含めない。

## レビュー処置の追加対照

手元では、保存済みの Rust 出力と Python の読者を使った。profile の十行から一行を除くと `missing profile/mode`、実 VM の書き出しから `shifts` を除くと `shifts/original/interval-material.json` の欠落になった。実 Rust 出力の外部名の対照では、同じ `Task.all` が builtins・stdlib の両方にあるため、両方の参照を取り除いた。元入力は P1 の対象外一件として報告され、複写は固定 manifest との不一致で拒否された。別名と builtins の負例は、実書き出しからの生成までを確認した。

保存済みの Rust の 499 行に検査用の予算一行を足した C16 の読者の対照は 500 行で一致し、その一行を欠落・重複させると拒否された。別機で実行した二部分の再読には数えない。Rust の `cli_process formal_check::` は試験用の外部プロセスを用いる四件が成功し、`test_named_final.py` は八件が成功した。未登録の stem も `range comparison without fixed expectation` で拒否することを確認した。

範囲の既定拒否は、保存済みの `rust-observed.json` と `test_range_rejections.py` の読者で照合した。通常の七件と Rust の元ソースだけで検査する一件の計八件が E0519 であり、理由の内訳は `notCovered` 二件、`unknownSource` 五件、`atomicCoverOnly` 一件だった。別登録の E0459〜E0462 はこの件数に入れない。実部分の集計は台本で再読する。

作業末に `scripts/check.sh --level work --base 3e0f9bace287fb2bd1d6c489203b8e77e6b87478 --only python_syntax,policy_selftest` を一度実行した。Python 構文は成功したが、方針の自己検査は 42 件中 1 件が失敗して全体は終了 1 となった。失敗した `test_formal_plan_self_test` のタイムアウト試行を切り出すと、手元で許されない `ps` による常駐量監視が先に失敗し、子は signal 9・`timedOut: false` となった。タイムアウトの期待は変えない。版 3 の別機の自己検査が通った記録とは区別する。追加した台本を含む三つの Python ファイルの構文、引用票と差分の 31 ファイル、負例 10 行、相対リンクと `git diff --check` は手元で確認した。

燃料切れの台本は、同じ整数の一件を実際の部分に渡す。正例は既存の `coverageDiff` を使う。負例は一時ディレクトリの Lean ソースで、網羅性の報告を作る際の監査一回だけを燃料 0 にする。判定結果や期待値は変えず、既存の実行器で Lean の生報告・部分・合成まで確認する。通常の燃料の計算で入力が燃料切れになる試験ではない。手元では Lean を呼ばず、外部プロセスによる小報告を使って試験計画の準備と、実行器が 0 と 1 を区別して合成まで伝えることを自己検査した。

[追加対照台本](verify-rv-k10.07.py)は mpgz690edgew の作業木の根で一度実行する。既存の版 3 の実行ファイルと元の再現の出力を使う。`REPRO` は [元の再現](#mpgz690edgew-での再現)で使った `O`、`SURFACE_PART` は [K10.05 の確認](../k10.05/results.md#mpgz690edgew-での確認)で採った同条件の `surface-all-0000/part.json`、`CLI` は元の再現で使った比較用 `benitoite` である。引用できる表層部分がなければ K10.05 の手順で再採取する。台本の入力とログは実行時に `target/k1007-review.*` を作って保存する。全対照が期待どおりなら終了 0、一つでも異なれば終了 1 とする。

```sh
D=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types
python3 -B "$D/k10/k10.07/verify-rv-k10.07.py" \
  --reproduction "$REPRO" --surface-part "$SURFACE_PART" --cli "$CLI"
```

| 残る確認 | 合格条件 | 見込み |
|---|---|---|
| 生報告の再読 | profile 一行欠落を拒否。実部分の範囲の既定拒否 8。C16 は表層 499 と予算一件の計 500、未結合 0 | 既存資料を使う場合は数秒。表層出力の再採取は K10.05 の手順の見積もりによる |
| 実入口の対照と追加例 | 脱糖の 0/1、組込みの 0/2、燃料切れの子・部分・合成の 1、`shifts` 欠落の `_interval` の 1。定数の `#guard` と `rvar` の拒否理由の照合は成功 | 不明。既存ビルドを使用 |
| 取りまとめの確認と締め | 台本の観測を負例の表へ反映する。準備と named の記録上の部分終了 2 を取りまとめが確認してから K10.08 に進む | 不明 |

K10.07 の完了判定は追加対照の結果と終了状態の確認を待つ。この時点では F-CLOSE を起動しない（結果は次節）。

## RV-K10.07 の処置の別機の確認（取りまとめ、2026-11-29）

処置の版 `91e70fdab604f47b977d645b4ec126369a92830e` を mpgz690edgew で確かめた。

| 確認 | コマンド | 終了 | 外側の時間 | 観測 |
|---|---|---:|---:|---|
| 作業末 | `scripts/check.sh --level work --base 8ff6349d9a3d3784df511fb2161ec2fbcb5a8110 --test desugar_export` | 0 | 393 秒 | 自動の選択の 9 単位（fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build）が成功。最大常駐 6.65 GB |
| 区間の交換の試験 | `python3 -B formal/tests/test_range_exchange.py` | 0 | 20 秒 | 10 件成功（`rvar` の拒否理由の照合を含む） |
| 追加対照の台本 | `python3 -B "$D/k10/k10.07/verify-rv-k10.07.py" --reproduction <元の再現の O> --surface-part <K10.05 の surface-all-0000/part.json> --cli <比較用 benitoite>` | 0 | 21 秒 | 下の箇条 |

- `counts` は `domain/eval` の一行を除くと `missing profile/mode` で拒否した。
- `desugarDiff` は正 0・負 1（`absolute`（`fn:44`）の `definition.header.params[0].fn.eff[0].name.ix.fixed`）、`builtinCheck` は正 0・負 2（`duplicate builtins input identity`）。
- 範囲の元の資料は部分終了 0、元のソースの拒否 8（比較の入力の準備の拒否 0）。C16 の実測は拒否 500 行、未結合 0 行。
- coverage の全体は、正例で子・部分・合成が 0・`fuelExhausted` 0、燃料切れの対照で 1・1。
- `shifts` を欠いた VM の資料では、`_interval` が終了 1（`shifts/original/interval-material.json` がない）。
- 定数の範囲の宣言の `#guard`（作業末の formal_build で確認）と、`rvar` の実入口の診断の照合が成功した。

これで負例の表の全行の検出を確かめた。準備と named の部分の終了 2（表の「部分終了 1」との差）は、固定の関門で止まった部分・子の値であり、外側の `run`・合成は 1 であることを取りまとめが確かめた（前節の注記のとおり）。K10.07 を完了とし、K10.08 へ進む。
