# K10-P.01　事実の構築と証明書の予算

基準は `f0543eb6b5592506314786475b1bb3269e5aef15`、作業ブランチは `m014/k10-p.01` である。担当は [K10-P.01](../units.md) の試行を用意した。Rust と Lean のビルド・実行は別機で取りまとめが行う。J-K10-9 の推奨は、実行結果と独立レビューがそろうまで保留する。製品コード、正式な Lean の定義・定理、既存の入力・期待値は変更していない。

## 試行の計画

### 入力と上限

[R70.C-fix の記録](../../r70/r70.c-fix/results.md) と `crates/benitoite/src/typeck/tests/refine_check.rs::preprocessing_facts_survive_a_small_proof_budget` は、低い上限でも Rust の型検査出力に事実が残ることを確かめた。プログラムの受理を確かめた試験ではない。今回も小さい上限で必須の葉の予算を使い切る可能性がある。

| `inputs/` の形 | `probe` の本体と観測する箇所 |
|---|---|
| `bind-slot` | `bind y <- 1` の後に `need(n: y)` を検査する。束縛と引数スロットの関係を、`0 < v` を要求する葉と区別する。 |
| `list` | `bind xs <- [1, one()]` の後に `needOnes(xs: xs)` を検査する。要素の値の関係、要素型を選ぶ合流、合流の結果を使う引数の葉を区別する。`one()` は `Integer{v \| v = 1}` を返す。 |
| `branch` | `b: Boolean{v \| v = true and 0 < x}` の `if b then need(n: x)` を検査する。開いた条件の連言と、正の整数を要求する引数の葉を区別する。 |

各形に `file/<上限>/main.bnt` を直接指定する四件と、`project/<上限>/` を指定する四件がある。計 24 入力である。対応する `main.bnt` のバイト列は同じである。呼び出さない `probe` も宣言として検査する。`main` は入口に必要な `Unit` を返すだけであり、`probe` の引数を満たすための別の葉を加えない。

| 上限のディレクトリ名 | `probe` の属性 | Rust の `probe` の上限 | 倍率 10 の比較で照合する `probe` の値（製品／比較） |
|---|---|---:|---:|
| `1` | `@proofSteps(1)` | 1 | 1／10 |
| `10` | `@proofSteps(10)` | 10 | 10／100 |
| `9000` | `@proofSteps(9000)` | 9,000 | 9,000／90,000 |
| `default` | なし | 100,000 | 100,000／1,000,000 |

上表は入力から求めた値であり、観測値ではない。ディレクトリ指定では [`settings-entry`](../../r70/r70.24/sources/settings-entry) に倣い、`package.bnt` に `limits` を置く。形ごとの属性付き三件では `proof-steps "17000"` を設定し、`probe` の属性と他の本体の継承を区別する。`default` では真に製品既定値を選ぶため、そのキーだけを省く。いずれにも `max-call-stack "2MiB"` があり、依存は置かない。したがってプロジェクトの属性付き三件と `default` とでは、補助本体の上限も異なる。原因を調べるときは `probe` の問い合わせと補助本体の問い合わせを混ぜない。

構文は `crates/benitoite/src/syntax/parser/` の `decls.rs::parse_function`、`items.rs::parse_attributes` と `proof_steps_integer`、`header.rs::parse_limits`、`exprs.rs::push_bind`・`parse_list`・`parse_if`、`types.rs::parse_refinement` と同ファイルの `refinement_inside_list_and_function_types_is_parsed` を読んで照合した。入口が `SingleFile` と `Project` に分かれることは `pipeline.rs::entry_spec` で確かめた。解析器による入力の実検査は未実施である。

### 実入口での観測と判定

[`run.sh`](run.sh) は各入力について `check` の後に `formal-check` を一度ずつ起動する。この版で構造化された診断と `proofSteps` を同じ JSON で得る指定は `check --report=json` である。`--format json` は `check` の引数ではない（`crates/benitoite/src/cli/mod.rs::parse_invocation`、`cli/check_report.rs::value` と `proof_steps_value`）。`formal-check` は `--lean-bin` だけを追加指定でき、比較倍率は 10 固定である（`cli/formal_check.rs::parse`・`execute`、`cli/formal_check/cycle.rs::compare` と `PROOF_MULTIPLIER`）。倍率 1 は局所対照で観測する。現在の CLI が Lean に渡す継承値は製品既定値で、Rust がプロジェクトに選んだ設定表とは別である。継承値の取り違えと事実側の予算不足は別の原因として扱う。

台本は 24 件の一覧を `cases.tsv` に先に保存する。各件の `rust.json` と `report.json` に加え、各起動の `.command`・`.stderr`・`.exit`・`.termination`・`.seconds` を保存する。Bash のジョブ制御を有効にして一起動を一プロセスグループとし、300 秒でそのグループへ `kill -KILL` を送る。Rust の拒否や打ち切りを理由にその入力のもう一方の報告を省略しない。途中でシグナルを受けた場合は実行中のグループを止め、取得できた範囲で集約する。Rust CLI 自身が設ける Lean の一ラウンド 60 秒の上限は変更しない（`cli/formal_check/cycle.rs::run`）。

[`summarize.py`](summarize.py) は `summary.tsv` に入力、外部問い合わせ、Lean の検査段の観測を別行で出す。入力の行には Rust の終了・診断符号・`proofSteps` と、Lean の終了・採否、交換の段と配列の件数を記録する。`proof.rounds[].queries` と同じラウンドの `responseSummaries` は `path`・`index`・`candidate` で照合し、`productionLimit`・`comparisonLimit`・`usedOperations` と応答の状態・理由を記録する。同じ鍵の `proofExchange.responses` があれば Lean 側の応答の採否も併記する。応答が一意でなければ流用せず、照会に対応できない Rust の応答は別行に保存する。`proofExchange.observations` の行は照会と応答の件数に含めない。未出力は「欠落」、読めない値は「不正」、明示された JSON の null は `null` とし、実際に空の配列だけ件数を 0 とする。欄の根拠は `cli/formal_check.rs::execute`・`report`、`cli/formal_check/cycle.rs::compare`、`crates/benitoite/tests/desugar_export/proof_queries.rs::Solved::summary`、`formal/Benitoite/Exchange/ProofQueries.lean` の `report` と `ProofRecheck.lean` の `responseJson`・`summarize` である。

以下を、三つの形、二つの入口、四つの上限の各行に適用する。`accepted-both` は外部応答の再検査後の受理、`accepted-without-exchange` は最初の厳密検査での受理である。いずれも事実構築の経路や予算が一致したことまでは表さない。各問い合わせの上限と鍵が `probe` のものかを原報告で照合する。`CertificateScan.collectWith` は準備済みの定義の番号をパスの第二要素に置く。原報告だけで番号と本体を対応付けられない場合は未確認とし、上限値から本体を逆算しない。低い上限で Rust が E0475 を出せば、必須の葉の停止と、事実が構築されなかったことによる E0474 とを区別する。符号だけから原因は決めない。

| 観測 | J-K10-9 の判定 |
|---|---|
| Rust が受理。Lean も終了 0、`result.ok=true`。応答の再検査を終えた `rechecked`（証明書の拒否 0 件）、または外部問い合わせを必要としなかった初回の `collected` | 当該の比較条件では採否の差は未再現。ほかにも条件を満たす差がなければ、観測範囲を示して (c) を推す。外部問い合わせがなかったことだけでは事実側の会計を確認できない。 |
| Rust が受理。倍率 10 の実入口で Lean が完了して拒否し、事実の構築・検査が原因と分かる。同じ入力に対応する対照で葉の上限を保ち、事実側だけを 100,000 にすると受理に変わる | 該当箇所に限り (a) を推す。閾値を作った局所対照だけで、当該実入力の原因や受理への変化を証明したとは扱わない。 |
| 完了した拒否の差が残り、事実側だけを 100,000 にしても解消しない。または差があるが、事実側と葉、設定の取り違え等をまだ切り分けられない | 理由・鍵・上限を調べて止める。候補の範囲、葉の上限又は比較条件を変えて差を隠さない。 |
| 局所の対照または倍率 1 だけで差が出る。倍率 10 の実入口で候補が出ない、または予算・反復・時間で比較が停止する | 当該経路を未確認とする。他に (a) の根拠や調べるべき完了した差がなければ (c) を推す。証明書の停止や候補の不在は受理の一致でも、P1 の確定違反でもない。`lean.status` が `rejected` でも、候補の不在・収集の未完・進展なしを報告している場合は根拠を原報告で分ける。 |
| Rust が拒否、Lean は `notRun` | Rust の診断と予算を残す。この行だけでは Lean の同じ経路を比較できない。他に差がなければ未確認範囲として (c) の根拠に併記する。 |
| 証明書の拒否、版不一致、環境・起動の失敗、報告の欠落、打ち切り | 成功・一致に数えない。証明書の拒否・道具の失敗・欠落は先に原因を調べる。打ち切りは停止の扱いに従い、区別して残す。 |

`summary.tsv` を作る処理は、不完全な収集や停止が一件でもあれば終了 1 を返す。両側の結果がそろった Rust の拒否や、Lean が報告した拒否の採録自体では失敗にしない。終了 0 だけでは両側の受理、(a) または (c) の確定を意味しない。`formal_plan.py::_is_p1_violation` の対象は比較全体での program 行の確定した受理／拒否であり、局所の `Decision.unknown` や台本の打ち切りとは別である。

### Lean の局所の対照

[`LocalControl.lean`](LocalControl.lean) は一つの条件の真の枝と、その事実を使う篩導入の葉だけを組み立てる。`Check.Input` を一つ作り、本体と事実の呼出しに別々の `proofSteps` を持つ値を渡す。宣言、条件の型、前提、ゴール、証明書と操作列は有効な証明書を使う対照間で共通である。正式な定義の写しは置かない。局所の `observe` が、事実の採用後にだけ葉を検査する順序を組み立てる。元の `checkExprAt` 全体や実プログラムの型付けを再実行するものではない。

`CheckPropositional.automatic` で、条件を真で開いた連言と、外側の `x` に関する篩導入の証明書を作る。90,000 と 100,000 の間で計上だけが変わるよう、事実の操作列を 90,001、葉の操作列を 11 まで同じ基本操作で延ばす。これらは境界を指定する入力であり、Rust が実際に費やす手数でも、実入口が送った操作列でもない。構築した一つの事実について走査の `factsEntailed` と厳密検査の `factsEntailedAt` の採否を読み、別に `LogicCertificate.result` を読んで拒否と `stepsExhausted` を区別する。タグなしの走査の不成功だけから停止理由を求めない。

| `#eval` の行 | 事実／葉の上限 | 期待（未実行） |
|---|---:|---|
| `9000-x1` | 9,000／9,000 | 事実が `unknown (some .stepsExhausted)`。葉は未到達。 |
| `9000-x10` | 90,000／90,000 | 同じ証明書と操作列で事実が停止。葉は未到達。 |
| `fixed-facts` | 100,000／90,000 | 事実を採用、葉の `Check.subtype` も真。倍率 10 の行から葉の上限を変えない。 |
| `leaf-only-stop` | 100,000／10 | 同じ事実を採用するが、葉だけが `unknown (some .stepsExhausted)`。 |
| `invalid-at-100000`、`invalid-at-110000` | 100,000 と 110,000／90,000 | 事実の証明書本体だけを範囲外の参照に置き換える。操作列はどちらの予算でも計上できるが、再生は `rejected`、葉は未到達。 |
| `leafWithoutFact` | （事実を渡さない）／90,000 | 枝の事実を葉へ渡さないと、同じ葉の証明書が拒否される。事実が葉の前提になっていることを独立に確かめる。 |

局所ファイルで呼ぶ定義の名前と型は以下のソースで確かめた。正式なソースの編集、仮定の追加、定理の検査範囲の変更は行わない。

| ソース（`formal/Benitoite/Release/Refinement/` 以下） | 照合した名前と型または役割 |
|---|---|
| `Surface/CheckInput.lean`、`Surface/CheckBuiltinSource.lean` | `Check.Input` の `D`・`builtinSource`・`opPrim`・`formation`・`proofSteps : Nat`、`BuiltinSource.custom : Builtins → BuiltinSource`。未使用の表の形は `Surface/CheckInferExamples.lean` の `input` と `builtins` にもある。 |
| `Context.lean`、`TermSyntax.lean`、`ValueShiftSyntax.lean`、`Typing.lean`、`Le.lean` | `Ctx.extend : Ctx → Ty → Ctx`、`Ctx.facts : Ctx → List Pred`、`Pred.open : Pred → Term → Pred`、`Pred.lift : Pred → Pred`、`Pred.shiftV : Nat → Nat → Pred → Pred`、`boolCond : Term → Bool → Pred`、`assumptions : Ctx → List Pred → Ty → List Pred`。新しい束縛の下で外側の `x` の番号をずらす。 |
| `Surface/CertificateScan.lean`、`Surface/CheckPropositional.lean` | `comparisonLimit : Nat → Nat → Nat`、`automatic : Nat → List Pred → Pred → LogicCertificate`。後者は直接参照と閉じた述語の候補を作れる。 |
| `Surface/CertificateDraftCheck.lean`、`Surface/CertificateScanBase.lean` | `CertificateScan.factsEntailed : Ctx → Nat → List Pred → List Pred → List LogicCertificate → Draft`、`proofDraft`、`Draft.progress : Draft → Progress`。 |
| `Surface/CheckSupport.lean`、`Surface/CheckGuide.lean`、`Surface/CheckSubtyping.lean` | `Check.factsEntailedAt : Ctx → Nat → List Pred → List Pred → List LogicCertificate → Bool`、`Check.subtype : Check.Input → Ctx → List Pred → Check.Hints → Nat → Ty → Ty → Bool`、`Hints.subtypes`、`LeCertificate.introduce` と `checkAs`。 |
| `Surface/CheckSubtyping.lean`、`CertificateData.lean`、`ProofContract.lean`、`StepAccounting.lean` | `LogicCertificate.inContext`、`LogicCertificate.result : Nat → List Pred → Pred → LogicCertificate → Decision`、`Certificate.use`。 `checkAccounted` は `runActions` の後で `replayProof` を呼ぶ。`Action.work` は一操作である。 |

変更候補の範囲は [`limits.md` の使用箇所](../limits.md#lean-の事実構築と証明書検査) に従う。枝の照会の採用は `CertificateDraftInfer.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean` の `branchProofs`、採用後の検査は `CertificateDraftCheck.lean`・`CheckNoRangeClauses.lean`・`CheckOpen.lean` の `checkExprAt` で上限を読む。`CheckSupport.factsEntailed_sound` と `LogicCertificate.soundAt` は、成功から含意を得る。篩導入の葉とリストの合流で含意を問う葉は同じ変更の対象にしない。束縛・スロット・リストで証明書をどこまで事実側として扱えるかは、局所の枝の対照では未確認である。

予算の伝達は `CertificateScan.comparisonInput` と `collectWith`、`CheckDeclarationBase.lean::checkBodyTel` と `methodInput`、`CheckDeclarations.lean::definitionInput` と `bodyResult` で照合した。実入口の収集／再検査は `formal/SurfaceCheck/Main.lean::runQueries`、名前付きの検査は `formal/SurfaceCheck/Batch.lean::Target.check` が比較条件を使う。`formal/Benitoite/Exchange/ProofRecheckSound.lean::observe_fst_eq_checkTable_nil` と `proofRecheck_sound` は準備済みの表と比較用の予算を保った実入口の言明であり、この局所対照はどちらの前提や結論も変更しない。実入力で差が出た場合は、該当する `probe` の鍵、事実の前提・ゴール・証明書、必須の葉、準備と終端を対応させる。要約だけで証明書を復元できない場合、追加の採取範囲を示し、同じ入力の対照を得たことにしない。

## 取りまとめが実行するコマンド

mpgz690edgew の `<repo>` の根から実行する。`<tmp>` は別機上の作業領域で置き換える。入力一式を反映してから以下を行う。試行の基準コミットから製品とツールチェーンの設定に差がないことを照合する。ビルドに失敗したら実行ファイルを使わない。実行時の失敗は終了状態を採り、ログを残す。

```bash
p=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10-p.01
tmp='<tmp>'
evidence=$(mktemp -d "$tmp/k10-p01.XXXXXXXX") || exit 1
base=f0543eb6b5592506314786475b1bb3269e5aef15

# ログ、外側の実時間、コマンドの終了を別々に残す。
capture() {
    local name=$1 rc=0
    shift
    { time "$@" > "$evidence/$name.stdout" 2> "$evidence/$name.stderr"; } 2> "$evidence/$name.time" || rc=$?
    printf '%s\n' "$rc" > "$evidence/$name.exit"
    return "$rc"
}
build_lean() { (cd formal && lake build surfaceCheck); }
build_rust() { CARGO_INCREMENTAL=0 cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange; }
local_control() { (cd formal && lake env lean -M 12288 "../$p/LocalControl.lean"); }

# ここまでを定義した後、二つとも終了 0 であることを見て次のコードブロックへ進む。
capture lake-build build_lean && capture cargo-build build_rust
```

```bash
set -o pipefail
scope=(Cargo.toml Cargo.lock .cargo rust-toolchain.toml crates/benitoite formal)
bins=(target/debug/benitoite formal/.lake/build/bin/surfaceCheck)
{
    hostname
    uname -sm
    git rev-parse HEAD
    rustc --version
    cargo --version
    (cd formal && lean --version && lake --version)
    if command -v elan >/dev/null; then elan --version; else printf '%s\n' 'elan 未使用'; fi
    python3 --version
    bash --version
    "${bins[0]}" --version=json
} > "$evidence/versions.txt" 2>&1
git status --porcelain --untracked-files=all -- "${scope[@]}" > "$evidence/source-status.txt"
git diff --no-ext-diff --binary "$base" -- "${scope[@]}" > "$evidence/source.diff"
git ls-files --others --exclude-standard -z -- "${scope[@]}" |
    xargs -0 -r sha256sum -- > "$evidence/untracked-sources.sha256"
sha256sum -- "$evidence/source.diff" "${bins[@]}" > "$evidence/build.sha256"
wc -c -- "$evidence/source.diff" "${bins[@]}" > "$evidence/build.bytes"
find "$p" -type f -print0 | sort -z | xargs -0 -r sha256sum -- > "$evidence/trial.sha256"
find "$p" -type f -print0 | sort -z | xargs -0 -r wc -c -- > "$evidence/trial.bytes"
```

確認した版・ハッシュを残してから次へ進む。K10-P.01 用の二つの起動は独立しているので、実入口の集約が停止を報告しても局所対照の結果は別に採る。

```bash
capture entry bash "$p/run.sh" "$evidence/entry" || printf '%s\n' '実入口の終了・停止は entry.exit と要約を確認する。' >&2
capture local local_control || printf '%s\n' '局所の対照の終了・原因は local.exit とログを確認する。' >&2
# ハッシュ台帳自身はまだない状態で入力一覧を確定してから書く。
find "$evidence" -type f ! -name logs.sha256 ! -name logs.bytes -print0 |
    sort -z | xargs -0 -r sha256sum -- > "$evidence/logs.sha256"
find "$evidence" -type f ! -name logs.sha256 ! -name logs.bytes -print0 |
    sort -z | xargs -0 -r wc -c -- > "$evidence/logs.bytes"
```

| 残る手順 | 見込みの実時間とメモリ |
|---|---|
| `(cd formal && lake build surfaceCheck)` | 同機の [R70.E-fix2](../../r70/r70.e-fix2/results.md) では 2,121 秒、変更のない再採取では 0 秒。成果物を再利用できれば数秒〜数分、再構築なら約 35 分が目安。ピーク常駐量は不明。`lakefile.toml` の `-M 12288` は Lean 一プロセスの制限であり、並列ビルド全体の上限ではない。 |
| `CARGO_INCREMENTAL=0 cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange` | 数分を暫定目安とする。依存からの再構築時は時間・メモリとも不明。既定機能・非最適化・`formal-exchange` 付き。Lean のビルドと重ねない。 |
| 版・設定の照合、SHA-256 とバイト数の採取 | 数秒〜1 分の暫定見込み。ピーク常駐量は不明。実行ファイルとログはストリームで読む。 |
| `bash "$p/run.sh" "$evidence/entry"`（24 入力の通常の型検査と実入口での比較） | 3〜10 分を暫定目安とする。依拠した実績は同機の別入力 `disequality-10` の 3 秒であり、この行の実測ではない。一起動当たり 300 秒が上限。連続して止まる場合は各行の終了を見て原因を調べる。メモリは [K10 の小試行](../checks.md#f-local) の見込み（Lean 8 GiB、応答側 2 GiB、全体 10 GiB）を別機の暫定目安とする。 |
| `cd formal && lake env lean -M 12288 ../<改造のパス>/k10/k10-p.01/LocalControl.lean`（事実・葉・不正証明書の局所対照） | import のビルド済み成果物があれば数秒〜1 分の暫定見込み。ピーク常駐量は不明、Lean 一プロセスを `-M 12288` に設定する。 |
| 証拠の照合、Claude（Opus）の独立レビュー、設計者による J-K10-9 の決定 | 時間は不明。レビューでは実入口の終端と局所の境界を区別する。決定を得るまで K10-L は起動しない。 |

取りまとめは機械・OS・HEAD、ソースの差分の有無とハッシュ、未追跡ソースの有無とファイル別ハッシュ、道具の版、入力と両実行ファイル・原報告・要約のバイト数とハッシュを照合する。確定した採否表と判断に必要な記録は改造内に保存し、大きな原本はバイト数と SHA-256 を残す。最大常駐量はこの単位の正式な採取対象ではない。採らなければ「未取得（計画上の非採取）」とする。

## 準備時の検査

| 検査 | 終了・外側の実時間 |
|---|---|
| `bash -n run.sh` | 0、約 0.01 秒。 |
| `python3 -I -X pycache_prefix=<tmp>/pycache -m py_compile summarize.py` | 0、約 0.04 秒。 |
| `python3 -I summarize.py --self-test` | 0、約 0.10 秒。手元では一時領域を `<tmp>` に指定した。 |
| 入力・文書・書き込み範囲の静的照合 | 0。対応する `main.bnt` の同一性、属性・設定、相対リンクの参照先、文書のコマンドの Bash 構文と、作業木の追加がこのディレクトリの 40 ファイルに限られることを確認した。 |

最後の集約器の編集で一度、Python の字下げの誤りを検出し、修正後の構文検査と自己検査はいずれも成功した。仮の報告では問い合わせと応答の並び替え、ラウンドの違い、片側の報告・応答の欠落、空の配列と欄の欠落、明示的な null、Lean 停止、打ち切り、Rust 拒否、鍵の重複と対応しない応答を確認した。Rust CLI による入力の採否・実入口の比較・Lean の `#eval` は未実施で、試行の所要時間・最大常駐量も未取得である。

## 一回目の実行

2026-11-28。取りまとめは mpgz690edgew（`versions.txt` のホスト名は bocaboca-mpgz690edgew、Linux x86_64）の `6eee4ec4d1b4c346b6610790b1ca4750c7860ddc` で実行した。これは準備時の基準 `f0543eb6b5592506314786475b1bb3269e5aef15` に試行一式を加えた版である。製品とツールチェーン設定の差分、未追跡ソースの一覧はともに空であった。採取済みの `logs.sha256`・`logs.bytes` にある原本 314 件は、手元に写した全件と SHA-256 および大きさが一致した。試行入力・台本等 40 件の `trial.sha256`・`trial.bytes` も実行版の Git の内容と照合した。道具の版は Rust 1.98.1、Cargo 1.98.1、Lean 4.34.1、Lake 5.0.0-src+5045d00、elan 4.4.0、Python 3.13.5、Bash 5.2.37、処理系の表示版は 0.0.13 である。

| 起動 | 終了 | 外側の実時間 |
|---|---:|---|
| `lake build surfaceCheck` | 0 | 取りまとめの報告は 1,917 秒。回収した `lake-build.time` の `real` は 0.352 秒 |
| Cargo の `formal-exchange` 付きビルド | 0 | 取りまとめの報告は 102 秒。回収した `cargo-build.time` の `real` は 30.425 秒、Cargo の出力は 30.39 秒 |
| `entry`（`run.sh`） | 1 | 18.992 秒。子の 48 起動はすべて `exited`。台本による打ち切り・中断は 0 件 |
| `local`（修正前の `LocalControl.lean`） | 1 | 0.809 秒。`#eval` の型の解決に失敗し、対照の結果は出ていない |

二つのビルド時間には、取りまとめの報告と回収した計時ファイルの両方を残す。同じ起動の時間とみなさず、必要なら取りまとめが対応を確認する。最大常駐量は未取得（計画上の非採取）。

### 入力別の採否と問い合わせ

`cases.tsv` の 24 入力について通常の `check` の原報告 24 件と `formal-check` の原報告 24 件を照合した。Rust の内部エラー・環境エラーは 0 件。Rust は 8 件受理、16 件拒否であり、後者の Lean はすべて `notRun` だった。Lean に到達した 8 件では、終端拒否が 4 件、初回の厳密検査での受理が 4 件であった。Lean の停止と再検査後の受理（`rechecked`）はいずれも 0 件である。

表の Rust の手数は `proofSteps.totalUsed`。8 件の E0475 と受理 8 件では対象の条件が各 1 件で、`maxUsed` も表の値と同じである。E0416 の手数 0 は Rust の報告値であり、Lean の手数を表さない。Rust の入口継承値は、プロジェクトの属性付き 9 件で 17,000、ほか 15 件で 100,000。`probe` の属性は 18 件すべて `proofSteps.functions[].limit` で確認した。表の上限欄は Rust の `probe` の選択値である。

| 入力 | Rust の上限 | Rust の採否・診断 | Rust の手数 | Lean の終端（下記） |
|---|---:|---|---:|---|
| `bind-slot/file/1` | 1 | 拒否 E0475 | 1 | 未実行 N |
| `bind-slot/file/10` | 10 | 拒否 E0475 | 10 | 未実行 N |
| `bind-slot/file/9000` | 9,000 | 受理、診断なし | 1,201 | 拒否 B |
| `bind-slot/file/default` | 100,000 | 受理、診断なし | 1,201 | 拒否 B |
| `bind-slot/project/1` | 1 | 拒否 E0475 | 1 | 未実行 N |
| `bind-slot/project/10` | 10 | 拒否 E0475 | 10 | 未実行 N |
| `bind-slot/project/9000` | 9,000 | 受理、診断なし | 1,201 | 拒否 B |
| `bind-slot/project/default` | 100,000 | 受理、診断なし | 1,201 | 拒否 B |
| `list/file/1` | 1 | 拒否 E0416 | 0 | 未実行 N |
| `list/file/10` | 10 | 拒否 E0416 | 0 | 未実行 N |
| `list/file/9000` | 9,000 | 拒否 E0416 | 0 | 未実行 N |
| `list/file/default` | 100,000 | 拒否 E0416 | 0 | 未実行 N |
| `list/project/1` | 1 | 拒否 E0416 | 0 | 未実行 N |
| `list/project/10` | 10 | 拒否 E0416 | 0 | 未実行 N |
| `list/project/9000` | 9,000 | 拒否 E0416 | 0 | 未実行 N |
| `list/project/default` | 100,000 | 拒否 E0416 | 0 | 未実行 N |
| `branch/file/1` | 1 | 拒否 E0475 | 1 | 未実行 N |
| `branch/file/10` | 10 | 拒否 E0475 | 10 | 未実行 N |
| `branch/file/9000` | 9,000 | 受理、診断なし | 1,626 | 受理 C |
| `branch/file/default` | 100,000 | 受理、診断なし | 1,626 | 受理 C |
| `branch/project/1` | 1 | 拒否 E0475 | 1 | 未実行 N |
| `branch/project/10` | 10 | 拒否 E0475 | 10 | 未実行 N |
| `branch/project/9000` | 9,000 | 受理、診断なし | 1,626 | 受理 C |
| `branch/project/default` | 100,000 | 受理、診断なし | 1,626 | 受理 C |

| 終端 | `formal-check` 終了、`lean.status`、`result.ok` | 交換の段、理由 | `rejectedCertificates` ／ `aboveProductionLimit` ／ `comparisonLimitExceeded` | 1 入力当たりの上限と操作数 |
|---|---|---|---|---|
| N | 2、`notRun`、欄なし | 欄なし。Rust 拒否で交換資料なし | 欄なし／欄なし／欄なし | 外部 0 件。Lean の上限・手数は未観測 |
| B | 1、`rejected`、`false`（型付け・証明書の検査失敗、`kind: unknown` なし） | `failed`、ラウンド 1、`no progress: no new or changed pending query`、`nextRound: null` | 0／0／0 | 外部 6 候補すべて 100,000／1,000,000、各 499 操作、`unproved / counterexample`。Lean にも同じ 6 応答が載る |
| C | 0、`accepted`、`true` | `collected`、ラウンド 1、理由 `null`。再検査なし | 欄なし／欄なし／欄なし | 外部 0 件。内部観測 16 件（`branchFact` 10 件、`required` 6 件、すべて `internal`）。各 100,000／1,000,000、操作数は報告されない |

B の 6 行は第 1 ラウンドの `path=[0,1,1,1,0,1]`・`index=0` を共有し、`candidate` が異なる。いずれも必要な葉（`obligation: required`、`dependsOn: []`）である。ソースは `y` を 1 に束縛して `need(n: y)` に渡すが、原報告のゴール `0 < v₀` の前提は `Integer` の上下限だけで、リテラルや束縛との等号がない。従って、応答の `counterexample` はこの問い合わせの前提に対するものであり、プログラムが誤っているという判定ではない。6 候補すべて応答した後、6 表を試し、`selectedBodies` は空で、Lean は拒否して終わった。499 操作は葉の応答の使用数であり、前段で事実を構築したか、そこで何操作使ったかは示さない。

C の 16 観測には、閉じた `true = true` と外側の整数が正であるという `branchFact` の両方がある。初回の厳密検査が成功し、交換する外部照会を出さなかった。これは候補を作れず比較不能になったという意味ではない。ただし、`9000` の入力の内部観測にも比較上限 1,000,000 が記録されており、90,000 での受理を示さない。B と C のどちらも、各入口で `9000` と `default` の `observations` が同じで、B の `responses` も同じだった。

`9000` で本体の値が交換に反映されない理由は、`crates/benitoite/tests/desugar_export/exchange.rs::header_mode` が `proofSteps: null` を作り、同ファイルの `definition` が利用者関数の header にその値を残すためである。 `cli/formal_check.rs::execute` が継承値 100,000 を指定し、`formal/Benitoite/Exchange/CheckInput.lean::prepareWithProofSteps` と `CertificateScan.withInheritedLimit` が適用する。 `CertificateScan.collectDefinition` と `CheckOpenDeclarations.definitionInput` に明示値が届かないと、その継承値を使う。従って 9,000／90,000 という比較条件の実入口の証拠は、今回得られていない。

リストは全 8 件とも `one()` 本体の 2 行目の `1` で E0416 になった。Rust はこの式の値が使われていないと報告し、`return` を案内した（`typeck/solve.rs::render_failure`）。リストの合流や要素の事実に起因する拒否とは扱わない。採取済みの版を保つため入力は変更していない。リストの実入口を再試行する場合の最小の修正候補は、補助関数の本体を `return 1` とすることである。その場合は別の入力としてハッシュを採る。

### 停止・欠落・照合不能と表示された入力

依頼文に挙がった 5 件は次のとおり。手元の `entry.stderr` では同じ文言が合計 **8 件** に出ており、追加の 3 件も表の最後に示す。

| 入力 | 原報告からの判定 |
|---|---|
| `bind-slot/project/default` | B。Rust は受理、Lean は 1 ラウンド・6 応答後に終端拒否。操作数超過・証明書拒否・報告欠落ではない。旧集約器が `result` と `proofExchange` を拾えなかった。 |
| `branch/file/9000` | C。初回の厳密検査で受理。実際の比較上限は 1,000,000。再検査用の配列はこの報告形式にない。 |
| `branch/file/default` | C。初回の厳密検査で受理。実際の比較上限は 1,000,000。 |
| `branch/project/9000` | C。初回の厳密検査で受理。Rust の入口設定 17,000 と本体属性 9,000 は、そのまま Lean の上限になっていない。 |
| `branch/project/default` | C。初回の厳密検査で受理。実際の比較上限は 1,000,000。 |
| `bind-slot/file/9000`、`bind-slot/file/default`、`bind-slot/project/9000` | いずれも B。`bind-slot/project/default` と同じ理由で拒否。旧集約の表示はこの 3 件にも出た。 |

### 修正と確認

- `summarize.py` は Lean の公開 JSON の `lean.detail` 直下から `result` と `proofExchange` を読むようにした。旧版は `lean.detail.report` を読んでいた。 `cli/formal_check/cycle.rs::compare` の内部結果には `report` があるが、`cli/formal_check.rs::execute` がその値を取り出し、`report` 関数が公開 JSON の `detail` に格納する。
- `cycle.rs::compare` は初回の照会行が空で、厳密検査が `{"ok":true}` のときも、`collected` の報告をそのまま受理として返す。これを `accepted-without-exchange` として、外部応答を再検査した `accepted-both` と区別した。 `proofExchange.observations` は `lean-observation` 行に出し、外部の `query` 行には混ぜない。初回報告の未出力の配列や操作数は欠落のままである。元の集約を残して再集約するため、`--summary` で別出力を指定できるようにした。
- `run.sh` の起動、終了状態、タイムアウトの記録には不具合を認めなかった。終了 1 は旧集約器が返したものなので、台本は変更していない。
- `LocalControl.lean` は `leaf` の戻り値と期待値を `Decision × Bool` と明示し、`(.rejected, false)` に含まれていた構成子を `Decision.rejected` と名指しした。期待の行でも `Decision.proved`・`Decision.unknown`・`Decision.rejected` と `ProofStop.stepsExhausted` を名指しし、走査の成否には別の型の `CertificateScan.Progress.checked` を使う。条件、証明書、操作列、上限、期待する判定は変更していない。

局所ファイルの参照先は上の「Lean の局所の対照」の型表を再確認した。そのほか、以下の定義で構成子、レコード、成功・停止・拒否の型を照合した。これはソースの確認であり、修正版の実行結果ではない。

| `formal/Benitoite/Release/Refinement/` 以下 | 再確認した名前と型 |
|---|---|
| `Types.lean`、`TermSyntax.lean`、`Context.lean` | `Ty.base` の整数・真偽値の型、`Ty.refined : Ty → Pred → Ty`、`Term.integer : Int → Term`、`Term.var : Nat → Term`、`Term.boolean : Bool → Term`、`Pred.lt : Term → Term → Pred`、`Pred.and : Pred → Pred → Pred`、`Ctx = List (Option Ty)`。 |
| `Syntax.lean`、`Surface/Syntax.lean`、`Surface/CheckInput.lean`、`Surface/CheckBuiltinSource.lean`、`Surface/CheckFormation.lean` | `Builtins` の `sig`・`delta`・`ioResponse`・`releaseResponse`・`isResource`・`effects`・`sat`・`refGet`・`refSet`、`Declarations` の `funs`・`cons`、`OpPrim = Operator → Ty → Option (PrimName × List Ty)`、`Check.Input` で指定した欄、`BuiltinSource.custom`、`CheckFormation.Input` の `atoms`・`ctors`。 |
| `Surface/CheckSubtyping.lean`、`Surface/CheckGuide.lean`、`CertificateData.lean` | `Decision.proved : Decision`、`Decision.rejected : Decision`、`Decision.unknown : Option ProofStop → Decision`、`Decision.isProved : Decision → Bool`、`Decision` の `DecidableEq` と `Repr`、`LogicCertificate.certificate : Certificate`、`actions : List StepAccounting.Action`、`Certificate.use : Nat → Certificate`、`LeCertificate.introduce : Ty → Pred → LogicCertificate → LeCertificate`、`Hints.subtypes : List LeCertificate`。 |
| `StepAccounting.lean`、`Surface/CertificateScanBase.lean` | `ProofStop.stepsExhausted : ProofStop`、`Action.work : Phase → Operation → Action`（`Phase.checkCertificate`、`Operation.node`）、`Draft.progress : Draft → Progress` と `Progress.checked : Progress`（`BEq` あり）。 |

修正後、`bash -n run.sh`、Python の構文検査と `--self-test`、保存済みの原報告の再集約はすべて終了 0（各約 0.01、0.04、0.11、0.12 秒）。自己検査には公開報告と同じ形、外部交換なしの受理、観測の欄や報告の欠落、初回に応答が混入した場合、再集約で旧 TSV が残ることを含めた。再集約は入力 24 行、外部問い合わせ 24 行、Lean の観測 88 行、対応しない応答 0 行、集約上の問題 0 件である。原報告、旧 TSV、既存の入力は書き換えていない。終了 0 は再集約の成功であり、B の拒否 4 件が受理に変わったことを意味しない。

### 現時点の見立てと次の起動

[判定基準](../units.md)に照らし、(a) を推す条件はまだ満たしていない。`bind-slot` では Rust 受理／Lean 終端拒否という採否の差がある。実入口の `no progress` は必須の葉を証明できず次の照会がなくなった結果であり、予算停止ではない。`scripts/check/formal_plan.py::_strict_terminal_rejection` も、再検査でこの理由に `kind: unknown` のない型付けの拒否が伴えば、終端拒否として扱う。今回は同台本による全比較の program 行まで採取したわけではない。

B の葉には既に比較上限 1,000,000 があり、前提に等号がない。葉の予算不足の証拠はなく、事実側だけを 100,000 にした対照で直ることも確認していない。まず束縛・引数の関係をどの段で失ったかを調べる扱いとする。枝は現行の実効条件では受理したが、90,000 での経路と内部の使用数は未確認で、リストは入口に届いていない。局所対照が期待どおりでも、その結果だけで B の拒否原因を決めたり (a) を採ったりはできない。局所の結果と独立レビューがそろうまでは (c) も含めて結論を保留する。

次はリポジトリの根から、同じ成果物を使い、修正後の局所ファイルだけを取りまとめが起動する。原報告を再集約する場合は別出力に書く。`run.sh` やビルドをやり直す必要はない。

```bash
p=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10-p.01
tmp='<tmp>'

python3 -I "$p/summarize.py" "$tmp/run1/entry" --summary "$tmp/summary.p01b.tsv"

local_status=0
(cd formal && lake env lean -M 12288 "../$p/LocalControl.lean")   > "$tmp/local.p01b.stdout" 2> "$tmp/local.p01b.stderr" || local_status=$?
printf '%s\n' "$local_status" > "$tmp/local.p01b.exit"
sha256sum "$p/LocalControl.lean" "$tmp/local.p01b."{stdout,stderr,exit}
wc -c "$p/LocalControl.lean" "$tmp/local.p01b."{stdout,stderr,exit}
```

| 残りの手順 | 時間とメモリの見込み |
|---|---|
| 必要なら原報告の再集約、ハッシュの照合 | 数秒以内の暫定見込み。手元の再集約は約 0.12 秒。最大常駐量は未取得。 |
| 修正後の Lean 局所対照 | 数秒〜1 分の暫定見込み。ピーク常駐量は不明。Lean 一プロセスは `-M 12288`。 |
| 束縛・引数の前提の由来の照合、独立レビュー、設計者による J-K10-9 の判断 | 所要は不明。束縛の差を枝の局所対照で閉じない。判断を得てから K10-L に進む。 |

### 証拠の保存先

取りまとめが `evidence/` に写す一回目の資料は次のとおり。経路は採取一式からの相対で示した。元の `entry/summary.tsv` は上書きせず、再集約の TSV を別名で置く。各入力の原報告・終了記録の個別のバイト数と SHA-256 は、照合済みの `logs.bytes` と `logs.sha256` で引ける。

| 写すファイル | 大きさ（バイト） |
|---|---:|
| `versions.txt`、`source-status.txt`、`source.diff`、`untracked-sources.sha256` | 1,367、0、0、0 |
| `build.bytes`、`build.sha256`、`trial.bytes`、`trial.sha256`、`logs.bytes`、`logs.sha256` | 187、338、4,912、7,299、35,162、53,674 |
| `lake-build.exit`、`lake-build.time`、`cargo-build.exit`、`cargo-build.time`、`cargo-build.stderr` | 2、42、2、44、163 |
| `entry.exit`、`entry.time`、`entry.stderr` | 2、44、3,704 |
| `entry/cases.tsv`、`entry/summary.tsv`、再集約の `summary.p01b.tsv` | 3,173、41,340、92,131 |
| `entry/<形>/<入口>/<上限>/rust.json` と `report.json`（各 24 件） | 336,080 と 144,204（各組の合計） |
| 同じ各ディレクトリの `rust.exit`、`formal.exit`、`rust.termination`、`formal.termination`、`rust.seconds`、`formal.seconds`、`formal.stderr`（各 24 件） | 48、48、168、168、48、48、12,356（各組の合計） |
| 修正前の `local.stdout`、`local.stderr`、`local.exit`、`local.time` | 639、0、2、42 |

| 主要な原本・生成物 | バイト数 | SHA-256 |
|---|---:|---|
| `target/debug/benitoite`（`build.sha256` の申告値） | 653,133,104 | `988b7ab4002c063f9dc297f2eb04141f07659d92bb871981db577e139c4b3cf8` |
| `formal/.lake/build/bin/surfaceCheck`（同上） | 211,100,088 | `8db8700c43fedcc31ed91c30ec7bf9d93ea9d32c9a926eb4f537586ac724fe58` |
| `source.diff` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `trial.sha256` | 7,299 | `072f3d28e7df67091f99b8a011a947c7ada71e11cbf0bbdfefc14d1352248db3` |
| `logs.sha256` | 53,674 | `2e4cc4747e245384b99db515a7fd2893a7042873bbca09f1d958515b330c0694` |
| `entry/cases.tsv` | 3,173 | `a2ee6c3523c4476967cfb14b4a57db1d49f061c128b969d753ccb8765b7b630c` |
| `entry/summary.tsv`（旧） | 41,340 | `76f98bae9e14aa55d9ff6d54716ba2e07d7b33504bd27fa7017d1c0218a08e65` |
| `summary.p01b.tsv`（再集約） | 92,131 | `e335eafe74f212d142369abdee24fafe48d7598d0d323844681626c944aa92a6` |
| `entry.stderr` | 3,704 | `f35fb41c9e7559b02a58559c1f61fa1326c153398bfc84bfe25bf2e3b5cbf72a` |
| 修正前の `local.stdout` | 639 | `5f3521ee80b220533ec6002bf14a590cfd8dd645233b7be81b243e5c2fea31d6` |
| `lake-build.stdout`（台帳だけ残す） | 207,904 | `f4c683c1ea7d1d2ccc986fc559b6276a68a4e644fb4549284075d2d7d2409e94` |

修正後の局所対照は次節に記録する。一回目に保留した案と、束縛の拒否の原因は、その次の節で分けて扱う。

## 二回目の実行

取りまとめが mpgz690edgew で修正後の `LocalControl.lean` を `lake env lean -M 12288` で実行した。終了 0、1 秒、stderr は空であった。事実の証明書の操作列は 90,001、必須の葉は 11 であった。操作列の長さは同じ証明書を使った対照の条件であり、停止した行の消費数を表さない。

| 局所の対照 | 事実側／葉の上限 | 事実の判定（草案・厳密検査） | 必須の葉の判定（厳密検査） |
|---|---:|---|---|
| `9000-x1` | 9,000／9,000 | `unknown (stepsExhausted)`（偽・偽） | 事実が成立せず未評価 |
| `9000-x10` | 90,000／90,000 | `unknown (stepsExhausted)`（偽・偽） | 事実が成立せず未評価 |
| `fixed-facts` | 100,000／90,000 | `proved`（真・真） | `proved`（真） |
| `leaf-only-stop` | 100,000／10 | `proved`（真・真） | `unknown (stepsExhausted)`（偽） |
| `invalid-at-100000`、`invalid-at-110000` | 100,000・110,000／90,000 | どちらも `rejected`（偽・偽） | 事実が成立せず未評価 |
| `leafWithoutFact` | 事実を与えない／90,000 | 該当なし | `rejected`（偽） |

事実の証明書だけに操作を足した枝の局所対照では、葉の上限を変えずに事実側だけを 100,000 とすると通った。葉だけが止まる条件と、不正な証明書を増額しても通さない条件も分離できた。実入口の入力全体を変えた試行ではなく、束縛の拒否の原因や修正効果をこの結果からは判定しない。

R70 の開始版 `6bb207274fdf4302982bb3c5d21e5b4db018cc83` の Rust（報告の `producer.build.commit`、版 0.0.13）を `formal-exchange` 付きでビルドし、`check --report=json` で束縛の 4 入力を調べた。ビルドは終了 0、101 秒。現在版の比較値は一回目の報告であり、二回目に再実行した値ではない。

| `bind-slot` の入口／上限 | R70 開始版の Rust | 現在版の Rust | 現在版の Lean 実入口 |
|---|---|---|---|
| `file/default` | 終了 0、診断なし、証明 1/1、`maxUsed=1201` | 同左 | 終端拒否 |
| `file/9000` | 終了 0、診断なし、証明 1/1、`maxUsed=1201` | 同左 | 終端拒否 |
| `project/default` | 終了 2、`E0201`・`E0912`、`proofSteps=null` | 終了 0、診断なし、証明 1/1、`maxUsed=1201` | 終端拒否 |
| `project/9000` | 終了 2、`E0201`・`E0912`、`proofSteps=null` | 終了 0、診断なし、証明 1/1、`maxUsed=1201` | 終端拒否 |

ディレクトリの開始版は、`package.bnt` の最初の `limits` で構文・宣言の診断を出した。束縛の本体を検査した結果ではない。ファイル 2 件で Rust の受理が R70 の開始前から同じと分かる。開始版でも、束縛の関係を型検査の局所に留めるコードと、それを読み出さない書き出しが既にあった（次節）。開始版の Lean 実入口は起動していない。開始版から現在版までの当該 Lean の読取り・束縛の定義にも差分はないが、開始版で Lean の拒否を観測したとは数えない。

### 二回目の証拠の保存先

本単位の結果は 07-03 の引用に使わない。二回目の局所対照と R70 開始版の観測は参考の記録である。一回目のビルドの計時の不一致と、二回目の実行版・差分・実行機でのハッシュの欠けがある。後で引用が必要になれば、欠けた欄を実行時の証拠から取り直す。

次表の 12 ファイルを、取りまとめが `<tmp>/run2/` から `evidence/run2/` へ同名で写す。一回目の一覧に含まれる `entry/bind-slot/file/default/rust.json` と `report.json` は原因の判定に使った原報告であり、併せて残す。終了状態と秒数は `p01c.status` にある。個々の `check` の所要時間、最大常駐量、開始版の実行ファイルの SHA-256 は二回目の一式にない。

| 写すファイル | バイト数 | SHA-256 |
|---|---:|---|
| `p01c.status` | 175 | `19bb01eca447830a05e0800ae27dcc0ceac368f946d515d3ea4e45b707f2ecc4` |
| `local2.stdout` | 1,978 | `10b5e04cedba43b38b2643aa5aa419d4a1bf96d3effae96cf73d94af8e308caf` |
| `local2.stderr` | 0 | 空ファイル（下記） |
| `r70start-cargo.log` | 4,760 | `a0c31177cde6919e3d0b3b911eeb22cdc9ffd5c052adc9d6d58691840fc071de` |
| `r70start-file_default_main.bnt.json` | 13,220 | `2fb0babbcbc6f08457951568223ec4d684e1f153b93d43f25be768351d681514` |
| `r70start-file_9000_main.bnt.json` | 13,879 | `f9d764230bd989452009dec185b5cf12a305c57dee892e1493e371a4b23acd6d` |
| `r70start-project_default.json` | 12,955 | `d38baea1dd14c82231c6637c79d0718f4645e525c846128c6b60f541405075c1` |
| `r70start-project_9000.json` | 12,934 | `e8fa877024f3e70cb0f2c60e31651b21d934eff28194f916d3e964a4fc4c4f93` |
| 上の 4 報告の `.json` を `.stderr` に置き換えた各ファイル | 各 0 | 空ファイル（下記） |

空ファイルの SHA-256 は `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。照合した作業版 `fa2857974ac027e743e0544fbd4bb157aaff835b` の [LocalControl.lean](LocalControl.lean) は 5,844 バイト、`7d1b01862b39a8be1c912dc797b68cb5c4547509b86b3853ffeb75c779ed3a93`（手元のソースの値であり、実行機の台帳から得た値ではない）。一回目の束縛ファイルの既定上限の `rust.json` は 13,228 バイト、`3d46fc9122cb4f0d1c4507318aa34f54279aee25efbf8251884530df31f65049`、`report.json` は 15,550 バイト、`832d02714fa070e7839a81b37302dd4bc30d915365563a329bc63e17eb3b8492` である。

## 束縛の入力の P1 の違反

原因は **(ii) Lean に規則はあるが、Rust の書き出しがその規則に必要な情報を載せていない** である。通常の Rust の型検査は `bind y <- 1` の後続で `y = 1` を使う。書き出しは右辺の `1` を載せるが、束縛型を基の `Integer` として載せ、注釈なしと判定した由来も載せない。Lean の実入口の束縛規則は、右辺を交換にある束縛型に対して検査し、後続にはその型から得た事実を渡す。したがって `need(n: y)` の照会に `y = 1` が入らない。Rust の受理に対応する規則が Lean にないという (i) や、Rust がその規則より広く誤って受理したという (iii) には当たらない。

### 原報告と Rust の型検査

`<tmp>/run1/entry/bind-slot/file/default/rust.json` の `proofSteps` は、証明 1/1、`maxUsed=1201`、`work.queries=1`、`work.totalUsed=1201` である。通常の `check` の原報告には Rust の証明時の照会式がない。以下の目標・前提・経路はコードから特定したもので、保存済みの Rust 証明書を読み取ったものではない。

| 段 | 確認した箇所（`crates/benitoite/src/` 以下、現行版の行） |
|---|---|
| 候補を記録 | `typeck/generate.rs::literal`（2246–2275）が右辺の `1` に整数型を与える。`bind_stmt`（3416–3434、3486–3503）は注釈なしの通常名の束縛について `value_candidate` を記録し、局所束縛と値文脈を作る。`typeck/refine_value.rs::value_candidate`（50–59）と `value_term`（92–98）が右辺を整数値の項 `1` にする。 |
| 束縛の関係を作る | `typeck/context.rs::finish_refine_obligations`（3457、3492–3496）は `finish_slot_values` と `finish_binding_values` を固定上限で呼ぶ（`typeck/limits.rs:17–25`）。`relation_type`（1474–1513）と `proof/builtin/field.rs::field_relation`（68、83–86）が整数に対する `v = 1` を作る。計数器は `NoRecord` である。`finish_binding_values`（1525–1583）は後続の値文脈の `Binding(y)` を `Integer{v \| v = 1}` に替え、該当する義務の出どころも替える。一方で `expr_types` は替えない（1559–1561）。 |
| 呼出しの義務で使う | `typeck/calls.rs::direct_value_terms`（1557、2095）から `argument_flow_value`（2439、2477–2502、2535–2557）に、名前付き引数 `n` の値として `Local(y)` が渡る。`typeck/context.rs::recorded_obligation_context`（1653–1672）と `finish_refine_obligations`（3708–3745、3757–3809）が検査に渡す文脈を用意する。引数スロットの `self = y` と、束縛から来る `y = 1` は別の事実である。 |
| 証明する | `typeck/refine_check.rs::check_outcome_inner`（905–940）は値の経路 `value_route`（953–985）を先に試す。`typeck/refine_query.rs::value_query_with`（389–429）は行き先の篩を `Local(y)` で開いて目標を `0 < y` とし、`Binding(y)` の篩を開いて `y = 1` を前提にする。この引数の義務が 1 件であり、束縛の関係の構築を別の証明 1 件には数えない。 |

同じディレクトリの `report.json` では、`proof.rounds[0]` の問い合わせ・応答・観測は各 6 件である。`lean.detail.proofExchange.observations` の 6 件とも `required`、パス `[0,1,1,1,0,1]`、番号 0、依存なし。目標は `0 < v0` で、前提は `-9223372036854775808 ≤ v0` と `v0 ≤ 9223372036854775807` だけであった。例えば `v0 = 0` がこの前提と両立する。6 応答とも 499 操作で `unproved / counterexample` となった。四つの束縛入力で `productionLimit=100000`、`comparisonLimit=1000000`、証明書拒否・各上限超過は 0 件である。

終端は `proofExchange.stage=failed`、`nextRound=null`、理由 `no progress: no new or changed pending query` であり、厳密検査は `result.ok=false`（パス `[0,1,1]`、型または証明書の検査の拒否、`kind: unknown` なし）である。`scripts/check/formal_plan.py::_strict_terminal_rejection`（3462）と `_is_p1_violation`（1007）が区別する終了条件に照らして、Rust 受理に対する Lean 終端拒否である。六つの候補が同じ等式を持たなかったのであって、証明書検査の予算による停止ではない。ここで参照したのは実 CLI の報告であり、全比較の program 行を新たに実行して得たものではない。

### 書き出しと Lean の束縛

現行版の `crates/benitoite/src/cli/formal_check.rs::exchange_material`（259–272）は、共通の `tests/desugar_export/program.rs::typed_input`（16–28）を使う。`tests/desugar_export/exchange.rs` の `definitions`（6246）から `selected_definitions`（7401）を経て本体を書き出す。`Surface::statements_in`（4515、4542–4603）は右辺を別に書き（整数は `expr_unlocated` 3314–3322）、今回の束縛型を `node_ty(b.id)`（4576）から取る。`node_ty` と `expression_ty`（2362–2397）は算術用の例外を除き `expr_types` を読むので、先の局所 `Binding(y)` の関係を見ない。JSON の `bind` に入るのは `shadow`・`ty`・`expr`・`rest` で、`ty` を補うための注釈由来もない。開始版の `context.rs::finish_binding_values`（1441、1475–1477、呼出し 3435）と `exchange.rs::statements_in`（同じ箇所）にも、この区別があった。実 CLI の中間 corpus は保存されていない（`formal_check.rs:195–198`）。この入力で `bind.ty` が基の型になることは書き出しからの帰結であり、一回目に保存した照会の前提とも一致する。

この区別は [R10b.15L の第10節](../../r10b/r10b.15l/results.md) で意図的に置いた。関係を広く `expr_types` に出した際に旧書き出しの試験が落ちたため、当時は局所の義務でだけ使い、既存の書き出しを保った。`crates/benitoite/tests/desugar_export.rs::export_unannotated_binding_keeps_the_pre_relation_type`（3025–3069）は今も `bind y <- 1` の `bind.ty` が基の `Integer` と期待する。この対照の後続は `return y` で戻り型も `Integer` なので、欠けた関係を必要としない。R70 で予算が変わる前から、受理に使う局所型と書き出す型は異なっていた。

| Lean の段 | 確認した箇所（`formal/Benitoite/` 以下、現行版の行） |
|---|---|
| 関係の構築は既に定義されている | `Release/Refinement/Surface/LetBindingSource.lean::relation?`（29–38）は整数値の右辺から等式を作る。`eligibleLet`（26–27）と `completeLetType`（44–50）は、推論由来かつ通常名で右辺が値の項になる場合にだけ関係を足す。由来表に無い位置は `sourceAt`（23–24）が `.legacy` とする。`LetBindingCompletion.lean::completeBlock`（65–77）と `completeProgram`（86–92）はその表を使う。 |
| 実入口は交換にある型を使う | `Exchange/Syntax.lean::decodeBlock`（567、578–579）は `ty` を読み、`Convert.lean::Block.toSurface`（747–753）および `BodyFormation.lean::formedBlock`（548、565–569）はその型を後続に使う。`Exchange/CheckInput.lean::prepareCanonical`（3215）と `prepareCheckedParts`（2611）の準備には由来表も `completeProgram` の呼出しもない。基の型で届いたことだけから「注釈なし」と推定する経路はない。 |
| 受け取った関係は検査できる | `Release/Refinement/ValueBindingRelation.lean::valueBindingType`（22）を `Surface/CheckValueBinding.lean::bindingValueGuide?`・`bindingValue?`（69–83）が使う。`bindingAt?`（128）、`bindingSeed?`・`bindingAs?`（149–171）は、右辺から作った関係と、要求された篩付きの型を照合する。`CheckInfer.lean::coerceExpr`（124–145）で目標が基の型のままなら、この経路は束縛型を補完しない。 |
| 照会側と厳密検査の両方で後続に同じ型を渡す | `Surface/CertificateDraftInfer.lean` の `.bind` 節（1179、1497、2478、2793）、`CheckInfer.lean` の推論と期待型付き検査（1011–1016、1364–1368）、厳密検査の `CheckNoRangeClauses.lean`（940–942）・`CheckOpen.lean`（950–952）は右辺を指定された `t` に対して検査し、後続を `Γ.extend t` と持ち上げた `Φ` で検査する。`Release/Refinement/Context.lean::Ctx.facts`（218–224）はその `t` から事実を取り出す。整数の基の型は `y = 1` を与えない。 |

`Surface/LetBindingProgramExamples.lean::completed_program_accepted`（46–58 の例）は、由来を与えて補完した整数の束縛を使い、`v = 5` から `0 < v` を証明して受理する。これは実交換を通す例ではないが、今回と同種の受理を Lean の規則で構成できる根拠である。設計書 02-05「値の項と束縛の関係」（706–712）と 01-12「値の束縛の観測関係と値の項置換」（3731–3754）もこの区別を定めている。交換の束縛型だけを補った今回の入力について、実 reader と再検査の受理は要確認である。

### 既存入力への広がり

ファイル名や診断だけで同形とは判定しなかった。追跡済みの `.bnt` を `git ls-files` と `git grep`、旧版を `git show` で調べた。第一段では、一行に `bind`・`let`・`shadow` のいずれかに続く名前と直後の `<-` があるもの（注釈付き、パターン、`_` は除く）と、篩の記法 `{名前 |` があるものの積を取った。第二段では積に入った入力を読み、同じ束縛の値の関係を直接の呼出しの篩引数に使うかを区別した。件数はファイルまたは一覧の入力の数で、束縛や照会の数ではない。

| 読んだ集合 | 入力数 | 第一段の積 | 今回と同じ直接の引数の形 |
|---|---:|---:|---|
| 現行の `crates/benitoite/testdata/` | 1,060 ファイル | 20（無注釈の名前の束縛 334、篩の記法 74） | 確認 0。例えば `types/refinement-e0474-absent-local.bnt` のリテラル束縛は、外に出るラムダで局所を使えない拒否の例である。 |
| R50 の全比較の `routing-manifest.json`（F-CONN 6 の版 `31ba23f48727796a4e7458f8c3fa07544b4a534a`。同ファイルは R70 開始版・現行版と同じ） | 1,832 項目（golden 832、random 1,000）。golden はファイル 725、ディレクトリ 107 | golden の入口で 1。現行のディレクトリ配下も含めて積を取っても 1。 | その 1 件の `types/refine-context-undetermined.bnt` は `Some(E0407)` で Rust が拒否する除外行であり、今回の受理・拒否差を持つ入力ではない。 |
| R50.19 の `entry-inventory.json` | 50 項目 | 入口ソースで 0 | 確認 0。設定・依存の入口の目録。 |
| `crates/benitoite/tests/desugar_export/` の `.bnt` | 182 ファイル | 4 | 確認 0。`connection-dependent.bnt` は関数値の束縛、`match-result-annotations.bnt` の名の束縛は返り値の義務、`refined-positions.bnt` と `entry-acceptance/range-f2.bnt` の右辺は呼出しである。 |
| R50〜R70 の改造内の `.bnt` | 118 ファイル | 6 | 確認 0。R60.04 のリスト要素の義務 1 件と R60.08 のラムダ構文の試行 5 件である。 |
| R60.21 の `new-corpus.jsonl` | 92 項目 | 19 | 確認 0。現行ゴールデンとの重複がある。R60 の C16 台帳の 419 行は Rust の拒否の照合である。 |
| R70.24 の `inputs.tsv` と `controls.tsv` | 26 項目 | 1 | 確認 0。該当は `tools/derive/examples/Bounded.bnt` で、篩付きの引数を渡す箇所は生成部で得た型や明示の `Refinement.check` を使う。 |

単独の Rust の試験には同形がある。`crates/benitoite/src/typeck/tests/refine_check.rs::unannotated_let_literal_is_related`（3314–3364）は今回と同じ `bind y <- 1` と `needPositive(n: y)`、および右辺が `0` の拒否を検査する。同じ Rust の `let_relation_shadow` には旧名を参照する対照がある。`crates/benitoite/tests/refinement_domains.rs::parenthesized_values_follow_lean_entry`（5124–5147）にも、括弧付きのリテラル束縛の受理 2 件と、値ではない `block 5 end block` の拒否 1 件がある。いずれもその入力を交換へ書き出す試験ではない。Rust の単独試験、基の型を書き出す試験、および由来を別に与える Lean の補完例がそれぞれ通っても、その間で失う情報は捕まらない。

一方、過去の全比較は近い不具合を捕まえていた。[R50.17 の再現](../../r50/r50.17/results.md) の `syntax/f02_bindings.bnt` は `shadow x <- x + 1` の後の `Pair(x, 2)` で、今回と同じく書き出された束縛型に等式がなく、6 照会が反例になった。[R50-L.13 の対照](../../r50/r50-l.13/results.md) では束縛型だけに等式を記した交換が受理され、[R50.17e](../../r50/r50.17e/results.md) が書き出しを修正した。現行 manifest ではこのファイルは対象内 2 定義である。`tests/desugar_export/result_annotations.rs::exported_shadow_binding_type_keeps_inferred_relation`（159–180）は算術の関係を既存の `bind.ty` に載せることを固定する。リテラル値から後で局所的に作る関係は、この算術用の書き出しの分岐の対象ではない。この類例は `Pair` の契約を利用しており、入力自体に篩の記法がないため第一段の積には入らない。

したがって、確認した一覧で今回の組合せが出なかった理由は、同形を対象内で実交換まで通す入力が見つからなかったためであり、今回の形を明示的に除外した行が見つかったためではない。[R50 の全比較の記録](../../r50/r50.20/fconn6-results.md) にある除外 418 件という総数は、今回の除外を示さない。R70.E-fix2 の `compare.py::inputs`（15–45）の 1,205 件は Rust の新旧比較であり、[R70.26](../../r70/r70.26/results.md) は Lean の全比較を K10 に残している。文字列による選別では、別名・標準ライブラリ・他ファイルで定めた契約、複数行にまたがる形、生成済みで保存されていない入力は網羅しない。random は一覧と `tests/random_programs/generator.rs` の生成元までの調査で、放出した 1,000 件の型と照会は再生成していない。広がりの総数は未確定である。

### 修正の案と順序

**案 A を推す。** 算術の `shadow` で実績のある既存の `bind.ty` に、Rust が検査に使った関係の型を載せる。等式を照会の前提だけに足すと、元の本体に対する Lean の厳密検査で根拠が得られない。束縛型に載せれば、Lean は右辺から検査してから後続の前提にできる。公開の式の型、利用者の構文、二つの予算の扱いは変えない。

| 案 | 変更箇所と Lean を先に置く範囲 | 主定理・公理、利用者への影響 | K10 での扱いと能動時間 |
|---|---|---|---|
| A。既存の束縛型に関係を載せる（推奨） | `typeck/context.rs::{BindingValue,finish_binding_values}` で、形成した関係の型を束縛位置と対応づけて交換用に保持する。必要なら `generate.rs::bind_stmt` と `typeck/mod.rs::TypeckOutput` からその対応だけを公開し、`exchange.rs::Surface::statements_in` で既存の `bind.ty`／`lastBind.ty` に書く。通常の `expr_types` は維持する。先に Lean 実 reader へ `ty` だけを補った対照を渡し、`bindingAs?` と厳密検査が使えることを確かめる。 | 既存形式・既存規則の範囲に収まれば、主定理の前提・結論も公理も変えない。利用者の形を狭めない。明示注釈・パターン・捨てる束縛と、`shadow` の右辺の旧名を区別する。 | 新単位を作らず、承認を得て K10-L.03 の確認に加え、K10.02 の書き出し、K10.04/.05 の実入口と採否表を拡張する。110〜175 分（Lean の対照 25〜40、Rust 60〜95、回帰 25〜40）。 |
| B。束縛の由来を交換し、Lean の既存の補完を使う | `Exchange/{Version,Syntax,BodyFormation,CheckInput}.lean` に、本体と束縛パスで引く由来を置く。推論／明示／旧版を区別し、欠落を推論にしない。`LetBindingCompletion` を照会・再検査に共通の材料の準備で使う。Lean の reader・準備を先に実装し、その後 `exchange.rs::Surface::statements_in` と他の reader・fixture を追随させる。 | 由来だけを証拠にしない。`LetBindingSourceSound.lean::completeLetType_typed`（127）・`completeBlock_desugar_eq`（509）を使い、`CheckInput.lean::prepareCanonical_completed_sound`（4311）・`ProofRecheckSound.lean::proofRecheck_sound`（37）の証明は再確認する。主定理の前提・結論は保ち、新公理は加えない方針であり、それで足りなければ変更案を諮る。利用者の形は狭めないが、交換の読者と独立入力が追随を要する。 | 新しい Lean 先行の単位を K10-L.03 より前に設け、K10.02/.03 と K10.04/.05 を拡張する。165〜250 分。 |
| C。Rust の局所関係を作らない | `generate.rs::bind_stmt` か `context.rs::finish_binding_values` の対象を狭める。引数スロットを止めるだけでは `Binding` の等式は消えない。Lean の定義の変更は不要だが、先に 02-05／01-12 との適合を判断する。 | 主定理の前提・結論や公理は触らない。一方、例えば `bind port <- 1` の直後に正の整数を要求する引数へ `port` を渡すだけで拒否される。利用者は篩の注釈や値の直接記述を求められ、明記した受理範囲を狭める。 | K10 の書き出しの修正には含めない。採るなら別の設計変更・承認と対照が要る。90〜140 分。 |

案 A の先行検査は、今回と同じ入力について、基の型の交換と `v = 1` を足した交換を比べる。受理の対照には同じ既定上限を使い、右辺が `0` で関係も `v = 0` の入力は正の引数で拒否、右辺が `0` なのに `v = 1` を書いた交換は束縛で拒否することを確かめる。案 A を採るなら、R10b.15L が旧書き出しを保つために設けた `export_unannotated_binding_keeps_the_pre_relation_type` の期待は、既存の `bind.ty` に限って意図的に改める必要がある。通常の `expr_types` と独立の区間交換を維持し、旧期待を守るために呼出し側で使われる関係だけを推測して出し分けない。元の Rust 入力からの書き出しと両入口の終端が揃うまで P1 を閉じない。この修正は今回実装しておらず、所要時間にビルドの待ち時間・独立レビューは含めない。

### J-K10-9 の推す案

[判定基準](../units.md#k10-l-の前の調査)に従い、**事実の予算については (c) の現状維持を推す**。局所の対照は事実側だけを増額する効果を示したが、承認済みの比較条件にある実入口で同じ予算差による終端拒否は確認できなかった。特に、枝の 9,000 の入力も現在の実入口では比較上限が 1,000,000 であり、90,000 での採否は未確認である。リストは実入口に届かず、低上限での停止も一致に数えていない。束縛の終端拒否は欠けた等式によるため、(a) の根拠にしない。

**束縛の P1 は「原因を調べて止める」に該当する。** (c) を推すことは、この P1 を受け入れたり K10-L の着手を承認したりすることではない。交換の変更範囲、独立レビューと設計者の判断は残っている。今回の手元では、保存済み報告、台帳、追跡済みの入力とソースを読んだ。ビルド、Rust・Lean の再実行、製品コード・Lean の正式な定義・テストの変更はしていない。

## 設計者の決定と詳細への反映

2026-11-28。上の案と見込みは試行時の記録である。[独立レビュー](../../reviews/RV-K10-P.01.md)（重 0・中 3・軽 3）の後に設計者が決めた内容を [K10 の詳細](../detail.md) に反映した。今回の基準は `3b77b7007085ff8a120bbc45a92990c087ecc7ab` である。

[束縛の形を変えた 8 入力の終了状態](evidence/bindvar/status)では、v01（リテラル）、v04（別名）、v05（負の数）、v06（真偽値）、v07（`shadow`）は Rust が受理し Lean の実入口は拒否した。v02（篩付き注釈）、v03（算術）、v08（直接渡す）は両側が受理した。この読み取りは再実行の結果ではない。

| 決定・所見 | 詳細への反映 |
|---|---|
| 案 A と中 1 | 群 B の K10.13 に割り当てた。K10.04 後に小さい本体上限、リテラル以外の値の項、脱糖・網羅性・区間の読者と期待の差を先に確認する。`finish_binding_values` の関係を `Surface::statements_in` が `bind.ty` / `lastBind.ty` に書く。通常の `expr_types`・利用者のスクリプト・Lean・主定理は変えない。誤った関係は Lean が束縛で拒否する負例で確認する。問題が出れば案 B と比べ直して止める |
| 広がりと中 2 | 群 B の K10.14 で、ゴールデン、全比較の入力、標準ライブラリ、依存から、Rust が作り義務で使った関係と書き出しを機械で照合する。[束縛型の入力一覧](../checks.md#束縛型の局所対照と入力の登録)の正負・対照を揃え、.05 に渡す。全比較の新規鍵と判定欄の変更は J-K10-4 で承認を得る |
| J-K10-9 と中 3 | 案 (c)。Lean の事実構築の上限は変えず、K10-L.02 の条件付き拡張を外した。K10.04 の直後に K10.13 で 24 入力を本体別の上限で取り直す。別の写しでリストの補助関数を `return 1` に直し、同じ要約の形で採否・上限・操作数を比べる。所定の訂正と既知の P1 を区別したうえで差が出れば止めて諮る |
| 軽 1・2・3 | 0.0.14 公開前の見直しの対象に `evidence/` を加え、元の証拠は書き換えない。本試行は 07-03 の引用に使わない。07-04 の束縛型の説明と旧試験の期待を意図して改める理由は [D10 への申し送り](../obligations.md#d10-へ渡す束縛型の説明)に加えた |

順序は K10.02 の共通書き出しと K10.04 の後に .13 → .14 → .05 とする。[現行の集計](../results.md#k10-p01-後の計画の更新)は 19 単位・750〜1,185 分（能動時間）、申し送り 38 件、段固有の義務 5 行、問い 10 件、署名 15 項目。今回の反映は文書だけであり、実装、ビルド、比較の再実行、追加単位の独立レビューは行っていない。
