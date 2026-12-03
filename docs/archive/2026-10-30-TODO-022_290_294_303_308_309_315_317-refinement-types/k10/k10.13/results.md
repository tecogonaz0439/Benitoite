# K10.13 の結果

基準は `18738c828b71fce6eec3290151845daa75465e9f`、ブランチは `m014/k10.13` である。J-K10-9 の24件の取り直しと、案 A の先行確認の台本を用意した。手元では Rust の通常の検査、現行の交換の採取、手書きの対照の組み立てまでを実行した。Lean の実行、書き出しの修正、S15 の実装は行っていない。

## J-K10-9 の取り直し

[元の入力](../k10-p.01/inputs/)と[保存済みの報告](../k10-p.01/evidence/run1/summary.p01b.tsv)を比較の起点にする。リスト8件の写しでは `one` の `1` だけを `return 1` にした。他の16件は元のファイルを直接指定する。プロジェクト12件の設定のバイト列はすべて元と同じである。[旧新のバイト数と SHA-256](evidence/input-audit.json)と[8件の差分](evidence/list-inputs.diff)を保存した。[採取台本](replay.py)は起動前にも元の指紋、ファイル構成、写しの差、属性、設定を照合する。

[実行入口](run.sh)は通常の `check --report=json` と比較の `formal-check … --lean-bin …` を使う。比較側の[採取用の子](capture.sh)は Rust の三文書を写し、実 `surfaceCheck` へ引数をそのまま渡す。各ラウンドで三文書を再照合し、報告と出力がある照会・応答・証明書を残す。倍率は製品の比較入口の固定値10である。単体ファイルの指定とプロジェクトのディレクトリ指定は区別したままにする。

| 期待の出どころ | `probe` の製品／比較上限 | 他の利用者本体 |
|---|---:|---|
| `@proofSteps(1)` | 1／10 | 単体は 100,000／1,000,000、設定付きプロジェクトは 17,000／170,000 |
| `@proofSteps(10)` | 10／100 | 同上 |
| `@proofSteps(9000)` | 9,000／90,000 | 同上 |
| 属性なし・上限設定なし | 100,000／1,000,000 | 100,000／1,000,000 |

[集約器](summarize.py)は元の欄を保ち、本体と製品／比較の独立期待を加える。設定と宣言名の元位置（ファイル、行・列・バイト位置）を通常の報告へ結び、交換の関数鍵と本体パスの先頭三要素で照会と突き合わせる。通常報告に属性行のない補助本体も corpus の `effectiveProofSteps` を照合する。全体の `effectiveDefaultProofSteps` は記録だけに使う。 `old-new.json` では発行・内部観測・応答の出どころを区別し、同じ本体の相対パス・照会番号・候補とラウンドを対応させる。片側だけの候補と対応不能の行を残し、前提・目標・操作数・状態を両方の原報告と照合できるようにする。

通常の Rust 拒否では corpus は生成されない。これを上限の照合済みには数えず、普通の報告の属性・診断と `formal-check` の `notRun` を照合する。受理行でも照会を出さなかった本体は corpus の値だけを照合する。照会なし、内部観測で手数なし、応答で手数 `null`、欄の欠落は別に示し、0 操作に置き換えない。本試行の元入力にない利用者本体や本体の所属・位置と結べない照会は成功に含めない。

## 先行確認の対照

[手書きの交換差分](controls/edits.json)には欄の位置・旧値・新値を置いた。[組立てと検査](controls.py)では、Rust の原本を残し、別の corpus に一箇所ずつ適用する。通常のコア期待値、右辺の式、型引数、宣言の上限、比較器の許容条件は変えない。後続だけの負例は表層検査専用の別な交換とし、脱糖の期待に使わない。

| 対照 | 変更する欄と判定 |
|---|---|
| [予算の4入力](controls/) | 各上限に閉じた `probe`、範囲パラメータを持つ `opened`、末尾束縛の `last` を置いた。`bind.ty` または `lastBind.ty` の `Integer` に `v = 1` を一つ加える。後続に篩を要求しない。原本・手書きとも、各本体の上限で受理されることが先に進む条件である。末尾の本体の結果型は `Unit` のままとする。 |
| 取り直しの `bind-slot` | 9,000 と既定の単体・プロジェクト計4件は、採取した原本と `v = 1` を付けた写しを使う。証明書の往復なしでは両方の後続の拒否を観測し、往復ありでは原本の終端拒否と写しの受理を区別する。1 と10は通常の Rust が後続の引数で E0475 を報告して corpus を出さない。この2上限の右辺そのものは上の対照で確認する。 |
| [右辺0](controls/zero.bnt) と [後続の拒否](controls/late-reject.bnt) | 閉じた本体と開いた本体の双方で、原本と真の `v = 0` を付けた写しは受理、偽の `v = 1` だけを付けた写しは右辺で拒否を期待する。真の `v = 0` の束縛を通した上で、後続だけを `need(n: y)` にした交換は呼出しで拒否される。Rust では対応する負例が E0474、引数 `y`（7行11〜12列、UTF-8 バイト113〜114）、終了2で、Lean は起動しない。 |
| [値と束縛の形](controls/forms.bnt) | 別名・`shadow` は `v = x`、負の数は `v = -1`、真偽値は `v = true`、引数なしの構成子は宣言順の構成子判定の同値、リストの別名は長さの等式を加える。`shadow` の右辺は旧名を指す。レコード構築とリストリテラルは局所の値の項に分類されないので書き換えず、欄・要素の型とレコードの射影の受理を別に見る。注釈付き通常名、分解パターン、`_` も現行の欄を照合する。真偽値と構成子の束縛に続く `match` は、原本と写しの双方に残す。 |

Rust の `typeck/generate.rs::bind_stmt` は束縛を文脈へ加える前に値の候補を取る。`typeck/context.rs::finish_binding_values` は `FIELD_RELATION_BUILD_LIMIT`（`FIELD_RELATION_BUILD_STEPS = 100_000`）で関係を作り、局所の型と後続の義務に使う。これは本体上限で数える義務の手数とは別であり、通常の `expr_types` には足さない。Lean の厳密検査は受け取った `ty` に対して右辺を検査する。その証明書の検査は、選ばれた本体の `q.proofSteps` の対象である。手元で関係構築の操作数を採取したわけではない。後続に篩を要求しない対照が、先に後続の葉で止まる対照とは別に必要な理由である。

### 束縛型の読者

| 読者 | `bind.ty`・`lastBind.ty` または別の欄を読む箇所 | 対照 |
|---|---|---|
| 表層の型付け | `formal/Benitoite/Exchange/Syntax.lean::decodeBlock`、`Convert.lean::Block.toSurface`。厳密検査は `Surface/CheckNoRangeClauses.lean::checkBlockAt` と `Surface/CheckOpen.lean::checkBlockAt` の `B_Bind`・`B_LastBind`。右辺は子0、通常の束縛の後続は子1。 `CheckDeclarations.lean::checkDef` が範囲パラメータのある宣言を `CheckOpenDeclarations.checkDef` へ分ける。 | `surfaceCheck` で関数鍵を指定する。偽の関係を置いた負例は準備失敗と打切りを拒む。型の診断が本体の位置までしか出ない場合は、元の本体が受理され、変更が右辺に要求する型だけで、後続に篩を要求しないことを合わせて帰属を確認する。 |
| 脱糖 | `formal/DesugarDiff/Main.lean::run` と `compareInputWith` が表層と期待コアを読む。 `Surface/Desugar.lean::desugarBlock` は両タグの型を使わず、右辺を脱糖して `letIn` にする。 | `bind` と `lastBind` の差し替え前後4文書でそれぞれ同じ4定義、網羅性・区間と共有する `manifest:nonintegerMatch` では前後とも同じ1定義を比較する。既存の reader が要求する群名だけを複写で `golden` にする。 |
| プログラムの網羅性 | `crates/benitoite/tests/desugar_export/exchange.rs::Surface::statements_in` は分解パターンの `bindPat`・`lastPat` だけを束縛表に書く。 `Surface::expr_unlocated` は `match` の `scrutineeTy` を別に書く。 `formal/CoverageProgramDiff/Main.lean::compareBinding` は束縛表の `b.ty`、`compareMatch` は `m.scrutineeTy` を読む。通常名の `bind.ty`・`lastBind.ty` は読まない。 | `nonintegerMatch` の通常名の束縛に続く `match` 1件と、既存の `random-0.bnt` の `match` 17件・パターン束縛6件を Rust の書き出しから選ぶ。通常名の束縛で件数を増やさない。 |
| 独立の網羅性 | `formal/CoverageDiff/Main.lean::run` と `compare` は独立入力の型とパターンで検査し、表層の `bind.ty`・`lastBind.ty` を読まない。 | 既存の `coverage_export::export_named_coverage` の10件。 |
| 独立の区間交換 | `exchange.rs::interval_definitions` が `record_origins` を設定し、`Surface::statements_in` が `prepare_interval_binding_type` を呼ぶ。 `formal/IntervalDiff/Main.lean::run` は `Benitoite/Interval/Exchange.lean::readCorpus` と `analyzeCorpus` に渡す。 `Interval/Analyze.lean::discoverBlock` の通常束縛は後続の局所位置に束縛型を使い、末尾束縛では右辺だけをたどる。解析時の末尾の結果型は `Unit`。 `Interval/EvalClosed.lean::blockType` と評価の束縛の節も独立の型を読む。 | `nonintegerMatch` の `Integer` を区間 writer の原本で照合し、独立の reader で通常予算の解析1本体と元位置・警告を照合する。表層の写しから区間の型を移さず、全体予算0の未着手を一致に数えない。 |

[読者の台本](readers.py)には、既存の Rust の局所書き出しを使う。同じ選択済みの交換で脱糖・網羅性・区間を準備できるので、任意のソースを採取するための Rust の非公開の補助や example は加えていない。`coverageDiff` の単独の比較を、改めた束縛型が網羅性 writer へ伝わった証拠にはしない。

## 手元の検査

| 検査 | 終了と結果 |
|---|---|
| `cargo build --locked --offline -p benitoite --features formal-exchange --bin benitoite` | 終了0、最初のビルド24.84秒。Cargo の出力先は `<tmp>/target`、`CARGO_INCREMENTAL=0`。Rust/Cargo は 1.98.1、処理系の表示版は 0.0.13。 |
| [取り直しの Rust 限定採取](evidence/rust-only.tsv) | 台本終了0。全24件で入口設定・関数属性を照合。通常の検査は受理16件、E0475で拒否8件。リスト8件はすべて受理し、元の E0416 は出なかった。他の16件は採否・診断符号・主位置が元の証拠と一致。受理16件の利用者本体56件で corpus の値が一致し、拒否8件には corpus がない。 |
| 現行 corpus と対照の組み立て | `controls.py` を `--lean-dir` なしで実行し終了0。7入力で Rust の結果を照合し、26件の型の差し替えと、後続だけを変えた独立の負例1件を用意できた。 |
| 網羅性と区間の書き出し | `cargo test --locked --offline -p benitoite --test desugar_export export_interval_manifest -- --exact` は終了0（試験12.93秒）、`cargo test --locked --offline -p benitoite --test coverage_export export_named_coverage -- --exact` は終了0（試験0.15秒）。両 writer は出力を作業木内に置く制約があるため、一時的に未追跡の `target/` へ書き出してから `<tmp>` へ移した。`readers.py` を `--lean-dir` なしで実行し終了0。 |
| 台本・照合器 | `bash -n run.sh`、`sh -n capture.sh`、Python 4本の `ast.parse` と読込み、元の集約器の `--self-test` は終了0。旧9,000の報告にある 100,000／1,000,000 を新期待と照合すると拒否し、同じ照会鍵で 9,000／90,000 が通ることを確認した。保存済みの報告から作った集約専用の対照では、24入力の集約と、内部観測の手数が欠落のまま残ること、1件だけ 90,001 にすると集約が終了1になることを確かめた。この対照は Lean の採否の証拠ではない。 |
| 検査の分類 | `scripts/check.sh --level work --base 18738c828b71fce6eec3290151845daa75465e9f --dry-run` は終了0。 `== stop:` なし。変更は `docs/*` に分類され、`scripts/check/test_policy.py` にも改造内の Python の対応する対照がある。分類や対照は増やさず、局所台本は上の直接検査で確認した。 |

最初の集約ではプロジェクトの corpus の入力名をディレクトリだと扱い、該当する8件が照合で止まった。CLI がディレクトリから補った `main.bnt` を名前にすることを原報告で確かめ、指定そのものはディレクトリのまま、対応の条件だけを修正した。最大常駐量は採取していない。Lean の実行と Rust の比較用の証明書再検査の観測はこの表に含まれない。

## mpgz690edgew での実入口の検査

リポジトリの根で実行する。 `T` は Cargo の出力先、`O` は新規の出力先、`HEAD_ID` は第1段の成果を反映し、書き出しをまだ変えていない版の完全 ID である。下のブロックは同じ Bash で順に実行する。ビルドに失敗した版は使わない。採取用の子は実 `surfaceCheck` を呼ぶが、ユーザー向けの入力・倍率・終了の扱いは変えない。出力は新規のディレクトリに置き、再試行の採取物を先行確認で上書きしない。Python の採取台本は子の打切りを管理する。ビルドなどの起動は取りまとめが見張り、20分で止める。ログは指定先に残す。

```bash
T='<tmp>/target'
O='<tmp>/k10.13-evidence'
HEAD_ID='<検査する状態の完全なコミット ID>'
set -eu
export CARGO_TARGET_DIR="$T" CARGO_INCREMENTAL=0
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.13
L="$PWD/formal/.lake/build/bin"
test "$(git rev-parse HEAD)" = "$HEAD_ID"
mkdir -p "$(dirname "$O")"
mkdir "$O"

run_logged() {
    local label=$1 status=0
    shift
    { time "$@"; } >"$O/$label.stdout" 2>"$O/$label.stderr" || status=$?
    printf '%s\n' "$status" >"$O/$label.exit"
    return "$status"
}
run_logged lean-versions bash -ec 'cd formal; lean --version; lake --version; elan --version'
run_logged lean-build bash -ec 'cd formal; lake build surfaceCheck desugarDiff coverageDiff coverageProgramDiff intervalDiff'
run_logged rust-build cargo build --locked -p benitoite --features formal-exchange \
  --bin benitoite --example answer_proof_queries
cp "$T/debug/benitoite" "$T/debug/examples/answer_proof_queries" "$O/"
run_logged retry bash "$K/run.sh" --rust "$O/benitoite" --lean "$L/surfaceCheck" \
  --head "$HEAD_ID" --output "$O/retry"
```

`O/retry/summary.tsv` に入力24行と照会・観測の各行、`old-new.json` に対応と差、入力別のディレクトリに原報告と終端が残る。終了0でも、次の表の条件を満たすかを原報告で確かめてから次のブロックへ進む。初回の実行は終了1であり、今回の依頼で判断済みの停止は下の追記に記す。今回の対照の修正では、すでに採取した24件を取り直す必要はない。

```bash
run_logged controls python3 -B "$K/controls.py" --rust "$O/benitoite" --lean-dir "$L" \
  --solver "$O/answer_proof_queries" --retry-output "$O/retry" --head "$HEAD_ID" --output "$O/controls"
mkdir -p target
D=$(mktemp -d "$PWD/target/k10.13-readers.XXXXXX")
run_logged interval-writer env BENITOITE_DESUGAR_DIFF_DIR="$D" \
  cargo test --locked -p benitoite --test desugar_export export_interval_manifest -- --exact
run_logged coverage-writer env BENITOITE_COVERAGE_DIFF_DIR="$D/coverage" \
  cargo test --locked -p benitoite --test coverage_export export_named_coverage -- --exact
mv "$D" "$O/rust-reader-export"
run_logged readers python3 -B "$K/readers.py" --source "$O/rust-reader-export" \
  --lean-dir "$L" --head "$HEAD_ID" --output "$O/readers"
```

| 残る手順 | 合格に必要な観測と保存先 | 外側の時間の見込み |
|---|---|---|
| 実行ファイルの準備 | 両ビルド終了0、実行ファイルと版が同じ状態。実行ごとの `basis.json` に HEAD・道具の指紋・差分情報、`O` に版とビルドのログ。 | Rust は手元で25秒。別機の Lean と冷たいビルドの所要は不明。 |
| J-K10-9 の実入口24件 | `O/retry`。本体の上限が表と一致し、診断・終了・内部観測・候補・応答を区別できること。リストは E0416 が消えた後の Lean の判定を新たに観測する。既知の `bind-slot` の P1 は、同じ葉で `y = 1` の前提がないことを確かめ、上限による差には数えない。 | ビルドを除き暫定で30秒〜2分。手元の通常検査24回は計1.16秒、Rust の corpus 採取を含む比較側の起動24回は計10.29秒（受理側の代表値は約0.62秒）。元の別機の比較側は最長3秒、整数秒表示の合計17秒だが、リストは当時 Lean に達していない。新しい Lean の待ちは不明なので最初の数入口で見積もりを更新する。 |
| 右辺・後続・期待コアの先行確認 | `O/controls` の `type-ledger.json`、`surface-results.json`、`bind-slot-proof-results.json`、`issues.json` と各報告。全上限の右辺と末尾値、基の型／真の関係の受理、偽の関係の右辺での拒否、真の関係と後続だけの拒否が区別される。期待コアとの不一致は0。 | Rust 限定は約4秒。実 Lean の待ちは短い対照から見積もる。 |
| 網羅性・区間の照合 | `O/readers`。脱糖は前後各1定義一致。 `coverageProgramDiff` は照合18・束縛6の計24件が一致し、対象外・燃料切れは0。 `coverageDiff` は10件一致、燃料切れ0。区間は元資料の読取りと本文1件の通常予算での一致が必要で、対象外・深さ停止・警告差は0。 | Rust の既存試験の実行は計約13秒（ビルド別）。Lean の待ちは不明。 |
| 独立レビューと判断 | 取りまとめが原報告と旧新差を照合して群 B のレビューへ渡す。設計者が判断するまで第2段の書き出しを変更しない。 | 不明。 |

[再試行の停止条件](../checks.md#j-k10-9-の再試行)に従い、期待した本体上限との不一致、Rust が受理した修正版リストでの Lean 拒否・停止、証明書拒否、未完、説明のつかない採否・候補・操作数の差があれば、証拠を添えて設計者に諮る。差を調べるときは、事実の側、必須の葉、基の束縛型の欠落を分ける。事実の予算に原因があれば J-K10-9 に戻し、葉の予算や倍率は変えない。案 A の対照で新しい拒否・停止や読者の結果の差が出た場合は、注釈の由来を交換する案 B と比較し直す。比較鍵や判定欄の差は J-K10-4 に報告し、期待を変えて一致にしない。

試行の原報告、入力ごとの照会・終端と集約、道具の指紋を取りまとめが結果へ写す。大きい原本はバイト数と SHA-256 を記録する。この先行確認と既存の K10-P.01 は F-CLOSE の代用にしない。第2段で書き出しを直した後に、未編集の既知8入力と読者を同じ条件で確かめる。S15 の変更と D10・K10.14 への引き渡しは第1段では完了扱いにしない。

## 別機での初回結果と束縛位置の対照の修正

mpgz690edgew の `573f68a1b789c11d7fdaf0e3cd10ecf39c170104` では、`run.sh` は終了1だった。リストの上限1・10の4件は比較上限で止まった。今回の依頼で伝えられた設計者の判断に従い、一致には数えず、照会の出どころは K10.14 で調べる。`bind-slot` の9,000・既定の4件は、既知の P1 と同じ終端拒否だった。脱糖・網羅性・区間の書き出しは別機の出力先共有の問題で再採取中であり、読者の台本は変えていない。

初回の `controls.py` では56観測のうち52件が期待どおりで、`bind-slot` の `related` 4件だけが、期待した受理に反して `base` と同じ本体位置 `[0,1,1]` で拒否された。両交換に利用者側の `logicCertificates` がなく、起動は `fn:44` を指定した厳密検査だけだった。 `formal/SurfaceCheck/Main.lean::run` のこの分岐では `timedCheck` が準備済みの表で型検査する。 `Exchange/CheckInput.lean` は利用者の証明書を入力の表から取り、`Surface/CheckDeclarations.lean::bodyResult` がそれを推論に渡す。一方、実入口では `runQueries` が照会を出し、 `Exchange/ProofRecheck.lean::checkTable` が応答から得た証明書を表に加えて検査する。別機の原報告では、`base` のこの経路は後続の `0 < y` を6候補で照会し、どの前提にも `y = 1` がなく、各499操作で `unproved / counterexample`、再検査は `no progress` だった。本体位置だけの厳密検査の拒否を根拠に、関係を付けた右辺が拒否されたとは判定できない。[初回の観測と局所の応答](evidence/bind-slot-followup.json)

4件の `related` は厳密検査の対照として `later-rejected` に改めた。受理の条件は、[証明書の往復](binding_proof.py)に独立して置いた。単独プログラムの入口で `base`・`related` をそれぞれ照会し、既存の `answer_proof_queries CORPUS BUILTINS STDLIB QUERIES RESPONSES` で答え、指紋付きの応答索引を Lean へ戻す。倍率10、応答は最大2回で、どちらの版の証明書も他方に流用しない。`base` は `y = 1` を持たない必須の葉と既知の終端拒否、`related` は `y = 1` を前提に `0 < y` を証明した応答が `used` となり、再検査が受理することを要求する。証明書拒否・打切り・ラウンド超過は成功に数えない。他の52観測の起動と期待は変えていない。

手元では Rust の応答器をビルドし、別機の `base` の全24照会で既存の応答と同じ結果を再現した。応答器だけの対照として、同じ照会文に `y = 1` の前提を手で加えると24件とも `proved`（各1,196操作）だった。これは新しい Lean がその照会を発行し、証明書を採用することの確認ではない。変更後の `controls.py` の Rust 限定実行、Python の構文と読込みを確認した。手元で Lean は実行していない。

取りまとめは、上の変数のうち `O` を初回の採取先、`HEAD_ID` を対照を直した版の完全 ID として、次をリポジトリの根で起動する。実行ファイルと応答器は上の Cargo コマンドでそろえる。

```bash
python3 -B "$K/controls.py" --rust "$O/benitoite" --lean-dir "$L" \
  --solver "$O/answer_proof_queries" --retry-output "$O/retry" \
  --head "$HEAD_ID" --output "$O/controls-proof"
```

新しい `surface-results.json` の56件に加え、`bind-slot-proof-results.json` の8件と、各 `base/proof`・`related/proof` の照会・応答・終端を確認する。所要は初回の本体検査約34秒に8件の往復が加わる。別機の再実行を待ち、`related` で前提・証明済みの応答・採用・受理を結べなければ、案 A の可否は保留して設計者に諮る。

## 取りまとめの実行（mpgz690edgew、2026-11-28）

取りまとめは、mpgz690edgew の Lean のビルド済みの作業ディレクトリに、`573f68a1b789c11d7fdaf0e3cd10ecf39c170104`（取り直しと先行確認の最初の版）と `b964e300dac81610089cda1d4d0c0e2a7c0fcddb`（束縛位置の対照を往復付きに直した版）を順に取り出し、未コミットの差分のない状態で上の二つのブロックを走らせた。`timeout` は使わず、各段を外側の時間で見張った。メモリは 24 GiB の上限の scope の中で走らせた（`CARGO_INCREMENTAL=0`、並列 4）。道具は Lean 4.34.1、Lake 5.0.0、elan 4.4.0、rustc・cargo 1.98.1、処理系の表示版 0.0.13 である。

| 実行 | 版 | 終了 | 所要（外側） |
|---|---|---|---:|
| `lake build surfaceCheck desugarDiff coverageDiff coverageProgramDiff intervalDiff`（再ビルドなし） | 573f68a1b、b964e300d | 0、0 | 1 秒、1 秒 |
| `cargo build --locked -p benitoite --features formal-exchange --bin benitoite`（b964e300d では `--example answer_proof_queries` も） | 573f68a1b、b964e300d | 0、0 | 51 秒、31 秒 |
| `run.sh`（J-K10-9 の 24 入力） | 573f68a1b | 1（下の停止） | 37 秒 |
| `controls.py`（往復なし） | 573f68a1b | 1（束縛位置の 4 件。上の節で原因を調べて直した） | 43 秒 |
| `export_interval_manifest`・`export_named_coverage`（初回） | 573f68a1b | 101、101 | — |
| 同（Cargo の出力先を分けて取り直し） | 573f68a1b | 0、0 | 122 秒、1 秒 |
| `readers.py` | 573f68a1b | 0 | 2 秒 |
| `controls.py --solver …`（往復付き） | b964e300d | 0。`issues.json` は空 | 57 秒 |

書き出し器の初回の失敗は、取りまとめが別の取り出しと Cargo の出力先を共有したため、試験のバイナリの `CARGO_MANIFEST_DIR` が別の取り出しを指し、出力先がリポジトリの中という検査に掛かったものである。台本と処理系の不具合ではない。出力先を分けて取り直した。Rust のソースは二つの版で同じである。

### J-K10-9 の 24 入力

| 形 | 上限 | Rust | Lean の実入口 | 比較の上限での停止 |
|---|---|---|---|---|
| `bind-slot`（単体・プロジェクト） | 1、10 | 拒否 E0475、終了 2 | 実行せず（`notRun`） | — |
| 同 | 9,000、既定 | 受理 | 終端拒否（`no progress`）、ラウンド 1 | 0 |
| リスト（単体・プロジェクト） | 1、10 | 受理 | 受理（`rechecked`） | 各 2（比較の上限での停止 2 件、製品の上限を超えた応答 2 件） |
| 同 | 9,000、既定 | 受理 | 受理（`rechecked`） | 0 |
| 分岐（単体・プロジェクト） | 1、10 | 拒否 E0475、終了 2 | 実行せず（`notRun`） | — |
| 同 | 9,000、既定 | 受理 | 受理（`collected`。照会なし） | — |

本体の上限は全 24 行で設定から求めた期待と一致した。リストの 8 件は、補助関数を `return 1` にした写しで E0416 が消え、両側が受理した。リストの上限 1・10 の 4 件の比較の上限での停止は、設計者の決定（改造の README の「J-K10-9 の取り直しのリストの停止」）により一致に数えず、ここに分けて記す。照会の出どころは K10.14 で調べる。`bind-slot` の 9,000・既定の 4 件は、既知の束縛の P1 であり、必須の葉 `0 < y` の 6 候補の照会のどの前提にも `y = 1` がなく、各 499 操作で `unproved / counterexample` だった。

### 先行確認

- 往復なしの 56 観測は全て期待どおりだった（`surface-results.json`、`issues.json` は空）。予算の 4 入力（上限 1・10・9,000・既定）で、`probe`・`opened`・`last` の原本と `v = 1` を加えた写しが受理された。右辺 0 は、真の `v = 0` で受理、偽の `v = 1` で拒否、真の関係と後続の `need(n: y)` で後続の拒否だった。値と束縛の形（別名・`shadow`・負の数・真偽値・構成子・リスト・レコード・注釈付き・パターン・`_`）も期待どおりだった。
- 往復付きの `bind-slot` の 8 件（`bind-slot-proof-results.json`）: 原本の 4 件は終端拒否（`no progress`）、照会 6 件のどれにも `y = 1` の前提がなく、応答は全て `unproved / counterexample`（各 499 操作）。`v = 1` を加えた写しの 4 件は、Lean が出した照会 6 件の全てに `y = 1` の前提が入り、応答は全て `proved`（各 1,196 操作）、再検査で `used` と `unused` に分かれて受理（`rechecked`、ラウンド 1）された。証明書の拒否・打切り・ラウンド超過は 0 件である。
- 読者（`readers.py`）: `coverageProgramDiff` は照合 18・束縛 6 の計 24 件が一致し、対象外・燃料切れは 0。`coverageDiff` は 10 件一致、燃料切れ 0。区間は 1 入力・1 本体で一致（`matched: true`）、除外 0。脱糖は関係を加える前と後の両方で台本の照合を通った。

以上で、案 A の先行確認の条件（小さい本体の上限での右辺の検査、後続が篩を要求しない対照、新たな Lean の拒否・停止がないこと、読者の結果が変わらないこと）を満たした。取りまとめは第 2 段（書き出しの修正）へ進む。

### 証拠

[`evidence/remote/`](evidence/remote/) に、別機の出力のうち `retry/`（`summary.tsv`・`basis.json`・入力別の原報告と終端）、往復なしの `controls/` の `issues.json`・`surface-results.json`・`type-ledger.json`、往復付きの `controls-proof/`、`readers/`、各段の終了と標準エラーを写した。交換の三文書（`corpus.json`・`builtins.json`・`stdlib.json`）、網羅性・区間の大きな入力、照会・証明書・応答の原本、`old-new.json`（2,487,745 バイト）、読者用の Rust の書き出しは写さず、全 2,050 ファイルのバイト数と SHA-256 を [`raw-manifest.txt`](evidence/remote/raw-manifest.txt) に残した。報告の中の絶対パスは別機のものである。

## 第2段　束縛型の書き出しの修正

基準 B_STAGE2 は `4e3d2af6c48dd17ba2e59499058dd01acb0c605e` である。右辺の値との関係を足した型を S15 の表へ束縛文のノードで保存し、通常の表層の `bind.ty` と `lastBind.ty` に書いた。右辺を読む時点の文脈で変換するので、`shadow` の右辺から同名の外側の局所を参照できる。通常の `expr_types`、分解束縛、`match` の照合対象の型、区間の独立交換は変えない。Lean のソースも変更していない。

### 型の保存と書き出しの範囲

`finish_binding_values` が局所の検査に使う型と、S15 の表に保存する型は、同じ確定型から作る。未検査の本体、明示の注釈、分解パターン、`_`、値の項を持たない右辺は関係付きの束縛型を記録しない。既存の関係構築が適用されない型、型が未確定または回復中の形、元の型に同じ関係がある形も記録しない。確定後の保存失敗と異なる型の再記録は内部エラーとする。交換への変換では注釈と同様に述語の脱落をエラーにし、元の型で代用しない。固定の対照では、記録が必要な関係と不要な形の双方を交換の欄と照合する。

既存の算術の型は維持する。値の別名などで元の型に別の関係がある場合は、その元の型から新しい関係を含む連言を作る。局所の対照で `bind x <- 1 + 1`、`bind y <- x`、`need(n: y)` とつないだところ、`y` の交換の型には `v = 1 + 1` と `v = x` が両方残った。コレクションの特別な型選択は注釈付きの通常名を対象とするため、注釈なしに限る S15 と重ならない。

### 既知の8入力の型

[確認済みのソース](../k10-p.01/evidence/bindvar/)を編集せず、各版の実 CLI から子に渡る交換を採取した。各版の型検査の公開出力から `expr_types` も採取し、8入力で全ノードの型が等しいことを確認した。表の通常型と異なる右辺の型は v02 のリテラルの `Integer` だけである。ここでの Lean 側の終了は採取専用の子のものであり、実 Lean の採否は後述の別機の検査で確かめる。表の複数の型はソースに現れる順である。

| 入力 | 通常の束縛文の型（変更前後で同じ） | 表層の束縛型（変更前 → 変更後） |
|---|---|---|
| v01 リテラル | `Integer` | `Integer` → `Integer{v \| v = 1}` |
| v02 注釈付き | `Integer{v \| 0 < v}` | `Integer{v \| 0 < v}` → 同じ |
| v03 算術 | `Integer{v \| v = 1 + 1}` | `Integer{v \| v = 1 + 1}` → 同じ |
| v04 別名 | `Integer`、`Integer` | `Integer`、`Integer` → `Integer{v \| v = 1}`、`Integer{v \| v = x}`（`x` は述語中で添字 1） |
| v05 負の数 | `Integer` | `Integer` → `Integer{v \| v = -1}` |
| v06 真偽値 | `Boolean` | `Boolean` → `Boolean{v \| v = true}` |
| v07 `shadow` | `Integer`、`Integer` | `Integer`、`Integer` → `Integer{v \| v = 0}`、`Integer{v \| v = 1}` |
| v08 直接渡す | 束縛なし | 束縛なし → 同じ。引数はリテラル `1` |

予算の対照では通常束縛と末尾束縛の右辺が `1` のとき、型は `Integer` から `Integer{v | v = 1}` になった。値の形の対照では、旧名を読む `shadow` とリストの別名も右辺の文脈で変換した。構成子の関係だけは先行確認で手書きした述語と JSON の形が異なり、`Ty::refined` の正規化で連言の末尾の `truth` が消える。二つの構成子判定の同値は両方残る。対照の台本では手書きの固定期待からこの末尾だけを除き、実値で期待を作り直さない。レコード構築、リストリテラル、注釈付きの通常名、分解パターン、`_` の固定欄は変更前と同じである。

J-K10-9 の `bind-slot` の上限 9,000・既定の単体／プロジェクト4件では、実 writer の `bind.ty` は、第1段で `v = 1` を手で加えた型と JSON の値が同じだった。手元での一致は交換の値についてであり、Lean が発行する照会や採否は含まない。

### 右辺と後続の拒否

閉じた `probe` と範囲パラメータを持つ `opened` それぞれで、実 writer の正例（右辺 1／`v = 1`）と、右辺 0／`v = 0` の受理を確かめる。偽の関係の負例は、後続に篩の要求がない右辺 0 の実交換を複写し、`bind.ty` だけを `v = 1` に替える。後続の拒否は別の複写で、右辺と真の束縛型を保ち、後続を `need(n: y)` に替える。後続の式は v01 を未編集で書き出した交換から取り、参照する宣言の鍵が同じことを確かめる。偽の関係を含む入力と後続で拒否される入力は Rust が受理する入力ではないため、どちらも利用者のソースを変更せず、Lean の表層の検査だけに渡す。既存の Rust 負例は別に E0474・引数の主位置・終了2を確かめる。

厳密検査は準備の成功と対象の本体を確認し、子位置が報告されれば右辺の子0と後続の子1を区別する。本体位置までしか報告されない場合は、受理した原本に対して右辺への要求だけを変えた対照と、後続だけを変えた対照によって拒否を帰属させる。準備失敗、打切り、後続の拒否を、右辺での拒否に数えない。

### テストの作成時の関門

| 対象 | 守る契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `export_unannotated_binding_keeps_relation_out_of_expression_types`（旧 `export_unannotated_binding_keeps_the_pre_relation_type` を改名） | 通常の `expr_types` の束縛文・右辺・参照は基の `Integer` のまま、交換の通常束縛と末尾束縛は `v = 1` を持つ | 関係を式の表へ混ぜる、交換で落とす、末尾束縛だけ元の型に戻す | 旧試験は `bind.ty` が基の型であることを要求し、式の表と末尾束縛を比較しない | 不要。既存の型検査・表層 writer を使う |
| `formal_check_exports_related_binding_types` | 実 CLI が確認済みの8入力から、関係を作る5件と対照3件の型を、子プロセスへ渡す corpus に書く | 実入口が別の型表を使う、別名の添字をずらす、`shadow` の型や既存の注釈・算術の型を上書きする | 脱糖の書き出し試験は実 CLI が選ぶ corpus に届かない。既存の上限の試験は型の欄を読まない | 不要。既存の `--lean-bin` に採取専用の子を渡す。Lean の判定は模倣しない |
| `formal_check_exports_selected_body_limits`（採取の準備を共有） | 実 CLI の報告と corpus が本体別の上限を区別する | 属性や所属の値を入口の既定値で上書きする | 型の新試験は上限を見ない。上限の試験の入力・期待・検査は従来どおり | 不要。子とその終了状態は従来どおり |

最初の二つの試験は、修正前の本体では `bind.ty` が `Integer` で `v = 1` を欠くため終了101だった。修正後は通った。既存の採取の準備を共通関数へ移し、試験のためだけの製品 API は加えていない。

### 第2段の手元の検査

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`、`--locked --offline` で実行した（`fmt` を除く）。Lean のビルド・実行、作業末の work、独立レビューは手元では行っていない。

| 検査 | 終了と観測 |
|---|---|
| `cargo test -p benitoite --test desugar_export` | 終了0、114件成功・4件無視。約76秒。試験の列挙型の分岐を Clippy の規約に合わせた後、改名した試験を再実行して終了0（約7秒） |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 終了0、4件成功。約33秒（試験約6秒） |
| `cargo test -p benitoite --lib typeck` | 終了0、632件成功・2件無視。約91秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。列挙型へのワイルドカードの使用を試験から除いた後、約2秒 |
| `cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 終了101、約8秒。残る指摘は example `wit_transfer_cost` に読み込まれる `pipeline.rs::check_reachable` の `dead_code` だけである。B_STAGE2 のソースの写しで `--example wit_transfer_cost` に絞っても同じ指摘（終了101、約16秒）。この作業では変更しない |
| 同構成の `--lib --bins --tests --example answer_proof_queries -- -D warnings` | 終了0、約19秒。全対象の結果とは分けて記録する |
| `cargo fmt --all -- --check` | 終了0、約4秒 |
| Rust 限定の採取と台本の読込み | 既知の8入力、J-K10-9 の24入力、`controls.py` の対照の組み立てを採取専用の子で実行。通常の Rust は前の採否・診断・位置を維持し、受理の16件で本体上限を照合した。Shell と Python の構文・読込み、元の集約器の自己検査も終了0。保存済みの第1段の報告を使って照合器の分類を確認したが、新しい Lean の採否には数えない |
| 読者の準備 | `export_interval_manifest` と `export_named_coverage` は各1件成功（試験約13.5秒と0.2秒）。書き出し先をリポジトリ内に限る既存の制約があるため、仮の出力をただちに `<tmp>` へ移し、`readers.py` の入力の照合に使用した。独立区間の型と本文、網羅性の入力の件数を照合した |
| 検査の分類 | `scripts/check.sh --level work --base 4e3d2af6c48dd17ba2e59499058dd01acb0c605e --dry-run` は終了0、`== stop:` なし。既存の Rust・改造内の文書と Python の分類を使用した。新しい種類のファイルや `test_policy.py` の対照は加えていない |

### mpgz690edgew での再検査

第2段を取り込んだ状態のリポジトリの根で実行する。`T` はこの取り出し専用の Cargo の出力先、`O` は新規の採取先、`HEAD_ID` は取り込んだ完全 ID である。共有の Cargo 出力先を使わない。取りまとめが各コマンドを見張り、20分を超えたものはその起動だけを止めて報告する。採取の台本は自分が起動した子の打切りを管理する。

```bash
T='<tmp>/target'
O='<tmp>/k10.13-stage2-evidence'
HEAD_ID='<第2段を取り込んだ完全なコミット ID>'
set -eu
export CARGO_TARGET_DIR="$T" CARGO_INCREMENTAL=0
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.13
L="$PWD/formal/.lake/build/bin"
B_STAGE2=4e3d2af6c48dd17ba2e59499058dd01acb0c605e
test "$(git rev-parse HEAD)" = "$HEAD_ID"
mkdir -p "$(dirname "$O")"
mkdir "$O"

run_logged() {
    local label=$1 status=0
    shift
    { time "$@"; } >"$O/$label.stdout" 2>"$O/$label.stderr" || status=$?
    printf '%s\n' "$status" >"$O/$label.exit"
    return "$status"
}
run_logged lean-versions bash -ec 'cd formal; lean --version; lake --version; elan --version'
run_logged lean-build bash -ec 'cd formal; lake build surfaceCheck desugarDiff coverageDiff coverageProgramDiff intervalDiff'
run_logged rust-build cargo build --locked -p benitoite --features formal-exchange \
  --bin benitoite --example answer_proof_queries
cp "$T/debug/benitoite" "$T/debug/examples/answer_proof_queries" "$O/"
run_logged retry bash "$K/run.sh" --stage2 --rust "$O/benitoite" --lean "$L/surfaceCheck" \
  --head "$HEAD_ID" --output "$O/retry"
run_logged controls python3 -B "$K/controls.py" --stage2 --rust "$O/benitoite" --lean-dir "$L" \
  --solver "$O/answer_proof_queries" --retry-output "$O/retry" \
  --head "$HEAD_ID" --output "$O/controls"
mkdir -p target
D=$(mktemp -d "$PWD/target/k10.13-stage2-readers.XXXXXX")
run_logged interval-writer env BENITOITE_DESUGAR_DIFF_DIR="$D" \
  cargo test --locked -p benitoite --test desugar_export export_interval_manifest -- --exact
run_logged coverage-writer env BENITOITE_COVERAGE_DIFF_DIR="$D/coverage" \
  cargo test --locked -p benitoite --test coverage_export export_named_coverage -- --exact
mv "$D" "$O/rust-reader-export"
run_logged readers python3 -B "$K/readers.py" --stage2 --source "$O/rust-reader-export" \
  --lean-dir "$L" --head "$HEAD_ID" --output "$O/readers"
run_logged work bash scripts/check.sh --level work --base "$B_STAGE2" \
  --test desugar_export --test coverage_export --test cli_process
```

| 残る手順 | 合格に必要な観測と保存先 | 外側の時間の見込み |
|---|---|---|
| 道具の準備 | 同じ版の五つの Lean の読者、Rust の CLI と応答器。ビルド・版・指紋と終了を保存 | 第1段は更新のない Lean 約1秒、Rust 約31〜51秒。冷たいビルドは不明 |
| J-K10-9 の24入力 | `retry/summary.tsv` と `old-new.json`、原報告。上限9,000・既定の `bind-slot` 4件では `leaf-observations.json` に、`0 < y` の前提の `y = 1`、証明済みの応答、採用が結び付き、両側が受理する。`no progress` は残らない。上限1・10の4件は Rust の E0475・終了2、Lean は未起動 | 第1段は約37秒。再検査の変化を含め約1分を目安にする |
| リスト・分岐の照合（上の24件の内数） | リスト8件と分岐8件の採否・診断・主位置・本体上限は第1段と同じ。リストの上限1・10の4件は `comparison-stopped` として別掲し、一致に数えない。ほかのリスト4件は両側で受理。分岐は4件受理、4件は E0475・終了2。比較上限で止まる照会の由来は K10.14 へ渡す | 上と同じ実行 |
| 真偽の束縛・往復・既知の8入力 | `controls/surface-results.json` の57観測と `issues.json`。閉じた本体・開いた本体の両方で右辺の拒否と後続の拒否を分ける。`bind-slot-proof-results.json` は基の型4件が終端拒否、実 writer の型4件が証明書を採用して受理。`type-ledger.json` で手書きの `bind.ty` と実値に差がないことを確認する。`known-inputs.json` の8件は実 `formal-check … --lean-bin <surfaceCheck>` で両側が受理し、打切り・証明書拒否はない | 第1段の往復付きは約57秒。既知8件と開いた後続の対照を加え、1〜2分を目安にする |
| 脱糖・網羅性・区間の読者 | `controls/` と `readers/`。脱糖は既存の期待コアと一致（予算の対照は各4定義、共有対照は各1定義）。`coverageProgramDiff` は照合18・束縛6、`coverageDiff` は10件が一致。燃料切れ・対象外・不一致はない。独立区間の束縛型は `Integer` のままで、元資料の読取りと通常予算の1本体が一致し、除外・深さ停止・警告差はない | 第1段実績は Rust の書き出しに約2分（ビルド込み）、読者は約2秒 |
| 作業末の検査・測定 | 上の `work` を一度実行する。既定 lib、脱糖・網羅性の書き出しと CLI の統合試験、clippy、整形、規約、生成物を確かめる。製品の取り込みには [群 B の short](../checks.md#局所作業末群末) を割り当てる | 作業末は既往約13〜15分。short の採取は既往約2分、ビルド別 |
| 独立レビュー・受け入れ | 取りまとめが原報告と既存の期待を照合し、群 B のレビューへ渡す。想定しない停止、採否、上限、候補、操作数の差は別に報告し、期待や除外を変更しない | 不明 |

K10.14 へは B_STAGE2 と取り込み後の版、固定の8入力の型、J-K10-9 の本体パスと照会の対応、別掲したリストの停止を渡す。今回の局所対照だけでは欠落の全件数も新しい全比較の判定も確定しない。

### D10 への 07-04 の文案

> 表層の交換では、型検査が注釈のない通常名の束縛の局所型に右辺との関係を新たに加えた場合、その関係を `bind.ty` または `lastBind.ty` に書く。理由: Lean は書き出された型に対して右辺を検査し、通常の束縛では検査した型を後続の前提に使うためである。通常の式の型と区間解析の独立交換にはこの関係を追加しない。

## 第2段の取りまとめの実行（mpgz690edgew、2026-11-28）

取りまとめは、mpgz690edgew の Lean のビルド済みの作業ディレクトリに `252468591cd891c6005d479246f0d394ee8cb7b3`（第2段）を取り出し、未コミットの差分のない状態で上の「mpgz690edgew での再検査」のブロックを走らせた。Cargo の出力先はこの実行だけのものとし、`timeout` は使わず、メモリは 24 GiB の上限の scope の中で走らせた（`CARGO_INCREMENTAL=0`、並列 4）。対照の台本が既知の入力の照合で止まったため、取りまとめが台本を直した `f7784b5ad4c5311dcd33dd18b0aa873941ab7777` で対照だけを取り直した（24 入力の採取と Rust の実行ファイルは `252468591` のものを使う。二つの版の Rust のソースは同じである）。

| 実行 | 版 | 終了 | 所要（外側） |
|---|---|---|---:|
| `lake build …`（再ビルドなし） | 252468591 | 0 | 1 秒未満 |
| `cargo build --locked -p benitoite --features formal-exchange --bin benitoite --example answer_proof_queries` | 252468591 | 0 | 103 秒 |
| `run.sh --stage2`（J-K10-9 の 24 入力） | 252468591 | 0 | 36 秒 |
| `controls.py --stage2 --solver …` | 252468591 | 1（下の台本の欠け） | 60 秒 |
| `export_interval_manifest`・`export_named_coverage` | 252468591 | 0、0 | 50 秒、1 秒 |
| `readers.py --stage2` | 252468591 | 0 | 3 秒 |
| `cargo test --locked -p benitoite --features formal-exchange --test cli_process formal_check::` | 252468591 | 0。4 件成功 | 8 秒 |
| `cargo clippy --locked -p benitoite --features formal-exchange --all-targets -- -D warnings` | 252468591 | 101（下の既存の指摘） | 47 秒 |
| `scripts/check.sh --level work --base 4e3d2af6c48dd17ba2e59499058dd01acb0c605e --test desugar_export --test coverage_export --test cli_process` | 252468591 | 0。既定 lib 2,206 件（無視 34）、cli_process 78 件、coverage_export 5 件（無視 1）、desugar_export 114 件（無視 4）が成功。fmt・lint・source_rules・skill_generated・spec_tally も成功 | 307 秒 |
| `controls.py --stage2 --solver …`（取り直し） | f7784b5ad | 0。`issues.json` は空 | 72 秒 |

**対照の台本の欠け。** 既知の 8 入力の照合が、照会のない受理（`stage: collected`）の報告に `nextRound` の欄を求めて `KeyError` で止まった。照会のない受理の報告は `basis`・`observations`・`reason`・`round`・`stage` の五つの欄だけを持つ（24 入力の採取の分岐 4 件も同じ）。取りまとめは、この場合に欄がその五つであること、`reason` が null であること、全観測が `internal` であることを確かめる形に直した（欠けた欄を空の値と読み替えない）。`rechecked` の照合は変えていない。

**既存の clippy の指摘。** `--features formal-exchange --all-targets` の clippy は、example `wit_transfer_cost` が `#[path]` で取り込む `pipeline.rs::check_reachable`（`#[cfg(any(test, feature = "formal-exchange"))]`）が未使用という `dead_code` で失敗する。この関数を使うのは lib だけが持つ `cli/formal_check.rs` と試験であり、example の木には含まれない。CLI がこの関数を使わなくなった変更（`95c9ca696`）の後から出る既存の失敗であり、第2段の変更とは関係しない。K10.14 で直す。

### J-K10-9 の 24 入力（第2段）

| 形 | 上限 | Rust | Lean の実入口 | 第1段との差 |
|---|---|---|---|---|
| `bind-slot`（単体・プロジェクト） | 1、10 | 拒否 E0475、終了 2 | 実行せず | なし |
| 同 | 9,000、既定 | 受理 | **受理**（`rechecked`、比較の上限での停止 0、証明書の拒否 0） | 終端拒否（`no progress`）から受理へ。束縛の P1 の違反が解消した |
| リスト（単体・プロジェクト） | 1、10 | 受理 | 受理（`rechecked`） | なし。比較の上限での停止は各 2 件のまま（一致に数えない。K10.14 へ） |
| 同 | 9,000、既定 | 受理 | 受理（`rechecked`） | なし |
| 分岐（単体・プロジェクト） | 1、10 | 拒否 E0475、終了 2 | 実行せず | なし |
| 同 | 9,000、既定 | 受理 | 受理（`collected`） | なし |

本体の上限は全 24 行で設定から求めた期待と一致した。

### 対照・既知の入力・読者（第2段）

- 往復なしの 57 観測は全て期待どおりだった（`controls-b/surface-results.json`、`issues.json` は空）。
- 既知の 8 入力（[確認済みのソース](../k10-p.01/evidence/bindvar/)を未編集）は、実 `formal-check … --lean-bin <surfaceCheck>` で全て両側が受理した（`known-inputs.json`）。K10-P.01 で Lean が拒否した 5 件（v01・v04・v05・v06・v07）も受理になり、対照 3 件（v02・v03・v08）は受理を保った。打切り・証明書の拒否はない。
- 往復付きの `bind-slot` の 8 件（`bind-slot-proof-results.json`）: 書き出しの前の型の 4 件は終端拒否、処理系が書き出した型の 4 件は照会 6 件の全てに `y = 1` の前提が入り、証明・再検査で受理された。`type-ledger.json` で、第1段の手書きの `bind.ty` と処理系の値に差はない。
- 読者（`readers.py --stage2`）は終了 0。網羅性はプログラム側 24 件（照合 18・束縛 6）・独立側 10 件が一致し、燃料切れ 0。区間は 1 本体が一致し、独立の区間の束縛型は `Integer` のままである。脱糖は期待コアと一致した。

以上で K10.13 の完了条件を満たした。手元の short は、取り込みの前に K10 の開始版と比べる。

### 第2段の証拠

[`evidence/remote-stage2/`](evidence/remote-stage2/) に、別機の出力のうち `retry/`、最初の `controls/` の `issues.json`・`surface-results.json`、取り直しの `controls-b/`、`readers/`、各段の終了と標準エラー、作業末の work の要約（[`work-summary.txt`](evidence/remote-stage2/work-summary.txt)）を写した。交換の三文書、網羅性・区間の大きな入力、照会・証明書・応答の原本、`old-new.json`、読者用の Rust の書き出しは写さず、全 2,400 ファイルのバイト数と SHA-256 を [`raw-manifest.txt`](evidence/remote-stage2/raw-manifest.txt) に残した。報告の中の絶対パスは別機のものである。
