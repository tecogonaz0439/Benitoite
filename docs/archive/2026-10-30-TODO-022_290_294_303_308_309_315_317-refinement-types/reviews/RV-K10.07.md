# RV-K10.07: K10.07（区間・非 Top と失敗の負例、区間の交換の版 3）のレビュー

レビュー担当: Claude（Opus 5.5）。基準 `3e0f9bace287fb2bd1d6c489203b8e77e6b87478`、対象 `8ff6349d9a3d3784df511fb2161ec2fbcb5a8110`。群 C を締めるレビューである。cargo と lake は走らせていない。

## 判定

**コードは取り込んでよい。ただし K10.07 を完了とする前に、results.md の記録を直す必要がある。** Lean・Rust・Python の変更に、検査を緩める誤りは見つからなかった。results.md には二つの問題がある。版 3 より前に書いた節が古いまま残っていること（影響段、変更ファイル、Lean の定義）と、締めの「合格に必要な観測は全て満たした」が、同じ文書が挙げた残りの工程と合わないことである。

- 件数: 重 0、中 3、軽 4、情報 4。
- 読んだ範囲:
  - `git diff 3e0f9bace..8ff6349d9` の全 30 ファイル（固定材料の JSON は構造の差分で確かめた）と、5 コミットの各 `git show`。
  - 周辺のコード: `Exchange/Version.lean::validateRanges`・`validateRangeInput`、`interval_definitions` と `connect` を呼ぶ箇所（`interval.rs`・`manifest.rs`・`vm.rs`）、`check_named.py` の範囲比較の前後、`formal_interval.py::counts`、`test_range_exchange.py::IntervalSurfaceVersionTests`。
  - 改造の文書: units.md の K10.07、checks.md の負例の表、changes.md の「比較の責任ごとの直接差分」、results.md の全文。
  - 記録の主張の照合: `790c846bf`・`ed2ab04df`・`eb4f0ef9b`・`1f62cf722`。
  - 相対リンクと見出しは短い Python で照合した。

## 中

### 中-1　results.md の影響段・変更ファイル・Lean の記述が版 3 の差分と合わない（読めば確定する）

- **箇所**: `k10/k10.07/results.md` 41 行（影響段）、49 行（「Rust ソースは変えていないため両構成 clippy・fmt は行わない」）、51 行（「変更した台本は…四つ」「既存 manifest の変更はない」）。
- **問題**: これらは初回のコミット `dc02c3db0` の時点の記述であり、版 3 の後の最終状態と食い違う。
  - 41 行は、直接差分を 07 と 12 に限る。さらに「01・02・03・04・05・06・08〜11 は…比較器・writer に直接差分はない」「既存の期待ファイル、Lean の定義…も変更していない」と書く。
  - 実際の差分は changes.md の行で次のとおりである。
    - 01・05: `exchange.rs`
    - 01・04: `desugar_export.rs`
    - 08: `interval.rs`・`interval/source.rs`・`formal/IntervalDiff/`
    - 09: `formal_interval.py`・`interval_artifacts.py`・`check-manifest.py`
    - 10: `desugar_export/interval/`（README・source.rs・check-manifest.py）
  - Lean の `Interval.Exchange.Definition` には欄が足された。固定材料 `formal/tests/interval-source-validation/interval-material.json` にも `rangeParams: []` が足された。
  - 後の「範囲宣言を持つ版 3 の実装」の表は、責任を F-LOCAL・F-CLOSE の名前で書いており、引用票の番号には戻していない。
- **根拠**: K10.08 は、引用票の番号ごとの直接差分で再利用と再実行を判断する（units.md の K10.08、checks.md の F-CLOSE）。古い 41 行がそのまま K10.08 へ渡ると、08〜10 の区間の段を「直接差分なし」と読む危険がある。
- **修正案**:
  - 41・49・51 行を最終の状態に書き直すか、「初回（`dc02c3db0`）の時点の記述。版 3 の後は下記」と明示して、番号つきの一覧を加える。
  - 14（処理系の `src/`）に変更がないことは正しいので、そのまま残す。
  - changes.md の表で `formal/Benitoite/Interval/` がどの行にも入っていないことも、08 の照合パスの欠けとして申し送る。

### 中-2　締めの「合格に必要な観測は全て満たした」が、残りの工程の一覧や負例の表の「別機待ち」と対応しない（読めば確定する）

- **箇所**: results.md 519 行。対応する記述は 14 行（named の負例の「別機待ち」）、負例の対応表の各行の「別機待ち」、109 行・279 行（文章だけで書いた対照）、286 行と 507 行（合格条件）。
- **問題**:
  - 別機の結果の表（516 行）が挙げるのは、区間の四書き出しと比較、named の正負、範囲・予算の固定部分、予算の一件、`test_interval_source_validation`・`test_range_exchange`・`test_proof_recheck`・`test_named_exchange`・`formal_plan --self-test` の範囲だけである。
  - 次の項目は、コマンドの塊に入っていないか、観測が記録されていない。
    - 別名の原子を一つ変えた `desugarDiff` の負例（正 0・負 1）と、builtins の重複を入れた `builtinCheck` の対照（279 行。文章だけで書かれている）
    - `profile-manifest.json` の一行を落とした `counts` と、VM の `shifts` を落とした `_interval`（109 行。文章だけ）
    - 範囲の既定拒否 8 と、C16 の 500 行（286・507 行の合格条件）
    - 外部名を一つ除く試行と、coverage の燃料切れの実部分（負例の表の該当行）
  - 507 行の合格条件は「部分終了 1」とするが、観測は `part.json` の部分・子が 2、`run` の返り値が 1、合成が 1 である（14・516 行）。units.md の完了条件も「負例の部分終了 1」と書く。準備の行では「表の 1 とは異なる」と明記しているのに、named の行には同じ注記がない。
- **根拠**: units.md の K10.07 の完了条件は、「負例の表の全行で検出を確認する」ことである。
- **修正案**:
  - 負例の表の各行に、最終の状態（別機で実行済み／手元の読者の対照だけで検出済み／未実施）を一列で書き足す。
  - 未実施が残るなら、実行してから締めるか、K10.08 の起動前に閉じる項目として明示する。
  - 「部分終了 1」と観測の 2 の差は、準備の行と同じ形で注記し、取りまとめの確認事項に入れる。
  - 14 行の「別機待ち」も更新する。

### 中-3　固定期待を足す前提（旧経路が検出しない）が、別機の観測と食い違う。その記録がない（読めば確定する）

- **箇所**: results.md 9 行（「変異後の型付けが実入口で通るという観測ではない」）と 61 行（迷った点）。516 行の観測。`check_named.py` の `NAMED_RANGE_EXPECTATIONS`・`check_named_ranges`。
- **問題**:
  - units.md は「負例を検出しなければ、`check_named.py` と必要な固定期待のみを変更対象に加える」としている。
  - 別機の観測では、負例の生の実行で `surfaceCheck`・`surfaceCheckAll` がともに終了 1 である。旧の `check_named` は `reports["surfaceCheck"]["result"] == {"ok": True}` と `surfaceCheckAll` の件数を要求するので、この変異は旧経路でも型検査の側で拒否される。追加の前提だった「検出しない」は、この変異では成り立たなかった。
  - 追加した固定照合自体は検査を厳しくするだけで緩めていない。件数の抜けを型検査の偶然に頼らず捕まえる価値もある。それでも、前提と観測の食い違いは記録に残っていない。
- **修正案**:
  - 9 行を別機の観測（`surfaceCheck`・`surfaceCheckAll` の 1）で更新する。
  - 「旧経路も型検査で拒否したが、件数の照合が独立でないため固定照合を残す」と、判断と理由を書く。
  - 残すか戻すかの判断を、取りまとめか設計者の決定として記録する。推奨は残すことである。

## 軽

### 軽-1　定数に範囲宣言を書いた場合の拒否に、正負例がない

- **箇所**: `formal/Benitoite/Interval/Exchange.lean` 642 行（`constant cannot have range parameters`）、`ExchangeExamples.lean` 144〜165 行。
- **問題**: 新しく足した拒否の経路を確かめる `#guard` がない。
- **修正案**: 定数の定義に `"rangeParams":["path"]` を足した入力が、この理由で拒否されることを `corpusRejected` で一行加える。

### 軽-2　`test_range_exchange.py` の `rvar` の場合が、終了 2 だけを見ている

- **箇所**: `formal/tests/test_range_exchange.py` の `test_surface_version_boundaries`。
- **問題**: 版 3 では、この場合が「`rangeParams: []` の下の `rvar:0`」という宣言の外の負例そのものになる。しかし理由を照合していない。このコミットで `run_interval` が `read_interval_report` を返すようになったので、理由は読める。
- **修正案**: `rvar` の場合だけ `invalidInput == "range variable outside declaration"` を照合する。

### 軽-3　`check_named_ranges` が、表にない stem で KeyError になる

- **箇所**: `crates/benitoite/tests/desugar_export/check_named.py` 266〜285 行。
- **問題**: 今 `rangeComparison` を持つのは `named-declarations` 一件だけであり（`exchange-manifest.json` 30 行）、表にない stem でも黙って通らない点は問題ない。ただ、KeyError では原因が読み取りにくい。
- **修正案**: `require(stem in NAMED_RANGE_EXPECTATIONS, f"{stem}: range comparison without fixed expectation")` を先に置く。

### 軽-4　「英語版へ移す箇所」が、07-04 の付随の文言の変更を挙げていない

- **箇所**: results.md 349 行以下と、07-04 の差分。
- **問題**: 次の変更が表の内容欄に現れない（節としては挙げられている）。
  - 「既存 corpus・sidecar と別の」を「通常の corpus と別の」に変えたこと。
  - 評価モードの段落の「corpus 19」を「通常の corpus」に変えたこと。
  - 「範囲の欄は区間解析の結果を変えない」を削り、「宣言の検査から区間解析の結果やエフェクトの被覆を結論しない」に替えたこと。
  - `standards`・`apiAt` の段落を分けたこと。
- **修正案**: 07-04 の行の内容欄に、この四点を足す。

## 情報

- 区間の読者は、`rangeParams` の種類（path・host・endpoint）を読んで保持する。宣言の種類と、引数の型での使われ方は照合しない（`validateRanges` は深さだけを見る）。これは一般の規則と同じであり、07-04 の「宣言の検査から…結論しない」とも合う。順序は Rust 側の試験 `export_preserves_range_parameter_context`（`["host","path","endpoint"]`）が確かめている。
- `test_interval_source_validation.py` は固定指紋を作り直さず、出力を版 2 の字面へ戻してから照合する。戻すのは版と空の宣言の二点だけであり、それぞれ出現が一回であることも assert で確かめている。黙って弱める形ではない。後で設計者が了承すれば、固定指紋を作り直して変換を外せる。
- 07-04 の 78・891・899・901 行などには「corpus 19」が残る（実装は `corpusVersion := 20`）。この単位の前からある問題であり、範囲の外である。D10 の申し送りに入っているかを確かめるとよい。
- `formal_interval.py` に足された `if outside:` の分岐は、除外付きの集約の種類・子の報告の名前の一覧・子の版 3 を新しく要求する。以前より厳しくなっている。

## 確かめて問題がなかった点

1. Lean
   - `readDefinition` は `rangeParams` を必須の欄として読み（`fieldsOptional` の必須の列に含め、`getObjValAs? (List Kind)` で読む）、未知の種類と欄の欠落を拒否する。
   - `decodeCorpus` は版の照合（`exchangeVersion = 3`）を `validateRanges 0` より前に行う。`validateRanges` は以前からの一般の規則で、定義のオブジェクトの `rangeParams` の配列の長さを深さに使う。`Version.lean` に差分はなく、`checkRefinedIxInput` も変わっていない。
   - 例で、欠落は「missing definition field」、宣言を落とした場合と `rvar:1` は「range variable outside declaration」、版 2 は「unsupported interval corpus version」で拒否されることを確かめている。
   - `Interval/Exchange.lean` に定理はなく、差分のどの行にも補題・定理の言明や仮定の変更はない。
   - `e062c26b0` の `| _, _ => false` は `match` が二つの対象をとるための構文の直しだけである。受理の例は `[.path]` と `[.opaque "32:[]" (.rvar 0)]` を両方とも照合していて、意味は弱まっていない。
   - 未来の版の拒否の例が 3 から 4 に変わったのは妥当であり、版 1 の拒否の例も残っている。
   - 報告の版（`analyzeCorpus`・`evalCorpus`・`IntervalDiff/Main.lean` の入力の誤りの報告）は、すべて `exchangeVersion` を使う。
2. Rust と Python
   - `interval_definitions` は、同じ `range_kinds` の並びから `range_bound` と `rangeParams` を作る。署名の表にない定義では `[]` になる。種類の綴りは `scope_export::kind` で、Lean の `Kind` と一致する。
   - `connect` は欄がないと panic し（試験のコードなので許される）、`[]` で補わない。材料・manifest 用の入力・VM の三経路は、いずれも `connect` を通る。
   - 処理系の `src/` に差分はない。
   - Python の側に `rangeParams` を補う箇所はない。`read_interval_report` が kind と版 3 を assert し、旧い版の報告を通さない。区間の corpus を組み立てる各台本も、共通の定数で版 3 を書く。
3. 非 Top の負例
   - 負例は、ほかに 16 箇所の非 Top が残る同じ入力から、`project` の `bind.ty` の一箇所だけを Top にした複写である。既存の固定期待ファイルは改変していない。
   - `range_count > 0` を、固定の 17 と位置の照合に置き換えた。これは検査を厳しくする変更である。両報告と入力から数えた件数の照合も残っている。
   - `test_policy.py` の対照は、件数の減少、位置の違い、件数の埋め合わせの三つを区別している。
4. 設計書: 01-12 の表と 07-04 の各段落（必須の欄、種類と順、空配列、`validateRanges 0` から始めて定義ごとの深さで検査すること、旧版の拒否、報告の版 3、材料と manifest の両方での保持）は、Lean と Rust の実装と一致する。
5. 記録
   - `790c846bf`（R60.D-fix、2026-11-27）は `interval_definitions` に `range_bound` を加え、`ed2ab04df` は区間の `decodeCorpus` に `validateRanges 0` を加えた。いずれも results.md の記述どおりである。
   - 改造の文書に、手元の絶対パス・`work/`・`private/`・docs/todo へのリンクはない（一時の場所は `<tmp>` で書かれている）。相対リンクとアンカーは切れていない。
