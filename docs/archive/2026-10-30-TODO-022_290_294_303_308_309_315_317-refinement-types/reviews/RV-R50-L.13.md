# R50-L.13 の独立レビューの報告（RV-R50-L.13）

対象はコミット `f11dcdf77`（親 `9321f7caa`）である。差分は `git show`・`git diff 9321f7caa f11dcdf77`・`git show f11dcdf77:<パス>` で読んだ。Lean・Cargo・Python の検査はどれも走らせていない。別機の Lean による探りも行っていない（読めば確定する範囲で判断できたためである）。以下の机上の所見はすべて机上の推論であり、再現は伴わない。

## 判定

**条件付きで可。**

条件は次の三つである。

1. 中-1: プログラムの網羅性を版 9 にしたことに合わせて、`scripts/check/formal_plan.py` の `_DOCUMENT_VERSIONS` と役割の割り当て、`scripts/check/test_policy.py` の固定文書、07-04「交換の形式の版」、`formal/README.md` を更新する。これを担う単位と時期を `units.md` に明記し、次に `check-formal.sh`（全比較）を走らせる前に済ませる。
2. 中-2: `f04_list_spread` と `f02_bindings` の Rust 側の処置（R50.17e）を終えた後、合成した対照でなく元の書き出しを使い、未変換とバッチの両入口で受理を確かめる。単位 R50-L.13 の完了条件 (3) を Rust の単位へ移したことは、計画の変更として `units.md` に記録する。
3. 軽の所見の試験（軽-1〜軽-3）は、群を締めるまでに足すか、足さない理由を記録する。

## 特に判定を求められた点への回答

### 1. `withE.o` の資源名の写し

**妥当である。** `<repo>/formal/Benitoite/Exchange/CanonicalNames.lean` の `renameString`（557 行）は、`withE` の文脈の欄 `o` を `names.opaqueName` で写す。型の位置（文脈 `opaque`・`scoped` など、551 行）と同じ関数である。

- `canonicalDocuments`（`CheckInput.lean` 313–328 行）が使う対応は、`ofInputs` の不透明型の有限表と `resourceAliases` の四つの資源を `compatibleKeys` で合わせたものである。`put` と `noCollision` が元の名前の衝突と曖昧さを断るので、元の名前が異なれば写した名前も異なる。したがって、写した後の `withE.o` と束縛式の型の名前は、元の名前が一致するときだけ一致する。
- 表にない名前は `lookup … getD name` によってそのまま残る。この扱いは型の位置と同じである。正規化した後の `isResource` は元の番号の名前（`"18:[]"` など）を資源と認めない（`CheckInput.lean` の `linkedResource` の `#guard` が `!p.input.B.isResource name` を確かめている）。よって、未知の名前や資源でない不透明型の名前が資源として通ることはない。
- `CertificateDraftCheck.checkExprAt` の `.E_With`（1025 行）は、`q.B.isResource o` と、束縛式を `.opaque o top` で検査する二つの条件を保っている。検査は外れておらず、golden の 11 定義の受理は名前の一致によって得られている。
- Lean の `withE` の符号化は `{"withE": {"o", "bound", "body"}}` である（`Syntax.lean` 367 行）。`rewrite` は欄が一つの対象で文脈を欄の名前に切り替えるので、文脈 `withE` で欄 `o` を読む位置はこの構成子の中に限られる。

### 2. 証明の再生の候補ごとの分離（`SurfaceCheck/Batch.lean`）

**規則は弱まっていない。`incomplete replay` は失敗として残る。** 採用 1・未使用 3・拒否 0 の結果は、コードの読みと矛盾しない。

- `trialSource`（461 行）は、固定の証明書を先に引く（`logic := q.logicCertificates`）。応答の証明書は、次の三つをすべて満たす候補だけに渡す。
  - 鍵が表の行にある。
  - その候補が応答を受けた候補であるか、または同じ鍵のどの照会も同じ文脈である。
  - その候補の再計算した照会が同じ鍵と同じ文脈を持ち、前提と結論が元の照会と構文で一致する。
  
  渡さないときは `(none, false)` を返す。この場合の証拠は `pending` になり、成功には変わらない（`CertificateScanBase.proofDraft`）。
- 渡した証明書が成り立たないとき、証拠は従来どおり `rejected` になり、`integrityError` を経て `selectUses` の `accepted batch target has incomplete replay`（506 行）で失敗する。採用した候補に証明書が渡らなければ、その本体は `checked` にならない。その場合は `no checked candidate …` で選択が失敗し、`accepted` は偽になる。つまり、以前より厳しくなる向きの変更である。
- 受理の判定は従来どおり実入口の `check certs`（`ProofRecheck.withCertificates`。固定の証明書が先）である。`selectUses` の `actual.sameContext answer.entry` の検査と、証明書を除いた再検査による採用の判定も変わっていない。拒否の数（`rejectedCertificates`）は応答の検証の結果から作るので、この変更の影響を受けない。
- R50.17 では、一つの証明を他の 5 候補にも読ませて 5 件が拒否になっていた。証明書を他の候補へ渡さなくなれば拒否は 0 件になる。応答は 4 件あり、そのうち表に入って使われたのが 1 件、ほかの候補の文脈の応答が表に入らず「未使用」になったのが 3 件と読める。これは記録の数と矛盾しない。数そのものは再実行していない。

### 3. 網羅性の交換の版 9

**読み手と書き出しは揃っており、欠けた欄・宣言の外の番号・旧版を断る。`at-open-io` の一致は、宣言を読んだ結果として得られている。** ただし、種類の列は長さしか検査に使っていない（情報-1）。

- Lean の読み手:
  - `Refined.versionOf` は `coverage-program` を版 9、`coverage` を版 8 とする。`exchangeJson` は本文を検査する前に版を読むので、版 8 は欄の形にかかわらず版の誤りで断られる。
  - `validateCoverageProgramRanges`（`Version.lean` 376 行）は、入力と各行の欄を `exactFields` で過不足なく照合し、`rangeParams` を必須にする。種類の列を `List Kind` として読み、`scrutineeTy`・`arms`・`kind`・`ty`・`pattern` を宣言の数の深さで `validateRanges` にかける。値の中の `rangeParams`・`rkinds`・`header` を断るので、内側の欄が深さを上書きすることはない。既定値で補う箇所もない（`getObjValAs?` は欄がなければ失敗する）。
  - `CoverageProgramDiff.RawMatch` と `RawBinding` は `rangeParams` を必須の欄として持つ。網羅性の判定そのものは変わっていない。比較件数が 0 のとき成功にしない扱い（`total > 0`）も保たれている。
- Rust の書き出し（`<repo>/crates/benitoite/tests/desugar_export/exchange.rs`）:
  - 関数の定義（4782 行）が、宣言の範囲の種類を `coverage_range_kinds` に入れる。
  - ハンドラの節（3331・3335 行）は、節の種類を先頭に差し込み、本体を書き出した後に先頭から外す。
  - `range_index`（1295 行付近）は節の変数を、内側の節から順に `shift + i`、外側の変数を `depth + variable` で番号付ける。種類の列の並び（内側の節、外側の節、定義の順）は、この番号の付け方と一致する。
  - `push` と `pop`、`splice` と `drain` は入れ子に対して後入れ先出しで対応している。
  - 照合の行（3004 行）と束縛の行（3748 行）の両方に欄を書く。網羅性の行を作る箇所はこの二つと `coverage_export.rs` の整数の照合だけであり、すべてに欄がある。
- 試験:
  - `test_program_coverage_reads_open_range_at_match`（`test_range_exchange.py` 321 行）は、手書きの文書に固定の期待を置いて確かめる。確かめる内容は、宣言 1 個と `rvar 0` の受理、`rvar 1` の宣言外による拒否、欄の欠落の拒否である。宣言を読まずに深さ 0 で検査した場合も、上限を検査しない場合も、この試験が失敗する。
  - `test_try_exchange.py` の版 8 の負例は、範囲の欄を除いた旧版の形で、版を理由に断られることを確かめる。期待する版は固定の表（`EXCHANGE_VERSIONS`）から読む。
  - 七つの固定例の書き換えは、版の数字と空の `rangeParams` を足しただけである。期待の側は変わっておらず、期待を出力から作ってはいない。

### 4. `f04_list_spread` と `f02_bindings` の切り分けと処置の方針

**切り分けは正しい。Rust の書き出しで直す方針で、Lean の判定の規則を変えずに受理になる見込みである。Lean は書き出された注釈と束縛型を検査するので、信頼の前提は増えない。** ただし f04 には、元の入力に注釈だけを替えた対照の実測がない（中-2）。

- `f04_list_spread`:
  - 元の交換の `matchE.ret` は `Unit` である。`E_Match` は各腕を注釈の型で検査するので、`return [pair]` の値の型と `Unit` が合わず、外側でも `Unit <: List[...]` が失敗する。記録の形成の診断の二つの位置はこの読みと一致する。
  - 全腕が `return` で抜ける `match` の型は、どの型を選んでも意味は変わらない。注釈を宣言した結果の型にすれば、腕は `List[Pair] <: List[Pair]`、外側も同じ型どうしの照合になる。
  - 書き出しには既に、戻り値の位置の `match` に結果の型を書く経路（`annotation` の `kind == "match" && position.is_returned()`）がある。直すのは、この経路に乗らない末尾の位置だけである。
  - 注釈は `E_Match` が腕ごとに検査し、`CheckFormation.declaredTy` が形成を検査する入力である。誤った注釈は拒否になり、受理にはならない。
  - バッチの `tailMatchNormalized` は同じ置き換えをした後の受理であり、方針の傍証になる。ただし、未変換の入口での直接の対照ではない。
- `f02_bindings`:
  - 関数の結果は篩のない `Integer` である。等式の照会は、書き出された `bindPat` の型が `first = 旧 x + 1` を持つ一方で、`shadow` の束縛型が `Integer` のまま関係を落としているという、書き出しの内側の食い違いから生じている。
  - 01-12「値の束縛の観測関係と値の項置換」の `LetBindingCompletion` は、値でない右辺を補完しないと定めている。Lean の側で補うには 01-12 を変える必要があり、これは単位の止める条件にあたる。したがって、Rust 側で直す判断は妥当である。
  - `shadow` の型に `self = old_x + 1` を書けば、`B_Bind` が右辺をその型で検査する（対照で証明書 1 件を再利用した）。その後の文脈の延長にも同じ型を使う。束縛型は検査される入力であり、新しい信頼の前提にはならない。
  - 別の直し方として、`bindPat` の型を新しい `x` で書くことでも書き出しの食い違いは解ける。どちらを選ぶかは R50.17e の判断でよい。

### 5. 定理の言明・公理・既定のビルド

**変わっていない。**

- 差分は、Lean の定理を含む宣言を変えていない。`Version.lean` の `checkRefinedIxInput_sound` などは変わっておらず、`Refined.lean` の `example … := by decide` の版の表だけが更新された。
- 差分に `axiom`・`sorry`・`admit`・`native_decide`・`implemented_by`・`extern`・`unsafe`・`theorem` を足した行はない（`git diff … | grep` で確かめた）。
- 記録された `#print axioms` は、変えた 14 の宣言がすべて `propext`・`Classical.choice`・`Quot.sound` 以下であることを示す。既定のビルドは `Build completed successfully (2752 jobs)` であり、`sorry` の警告はない。
- 主な定理と実入口の四定理の `#print axioms` は、この単位では取り直していない。それらの定理は変えた宣言に依存しない読み手と道具の層の外にあり、ビルドは通っているので、問題はないと判断する。

### 6. 弱め方の確かめ

該当する弱め方は見つからなかった。

- 失敗を真として返すもの: なし。
- 検査を外すもの: なし。
- 想定外の形を正常に抜けるもの: なし。新しい読み手の分岐は `exactFields` と `getObjValAs?` で失敗する。
- 既定値で補うもの: なし。Rust の `range_signatures` がないとき `&[]` にするのは従来の `map_or(0, …)` と同じである。
- 件数 0 を成功に数えるもの: なし（`total > 0` を保つ）。
- 期待を出力から作るもの: なし。
- 試験を消す・弱めるもの: なし。`check_named.py` の `coverageProgramDiff` の負例は理由の文字列まで照合するので、版の変更で別の理由の終了 2 に化けることはない。

## 所見

### 重

なし。

### 中

**中-1 版 9 に検査の計画・設計書・README が追随していない**

- 場所:
  - `<repo>/scripts/check/formal_plan.py` 1008 行 `_DOCUMENT_VERSIONS = {"corpus": 19, "table": 10, "coverage": 8, …}`
  - 同 2030 行（`named-programs-coverage.json` を役割 `coverage` で読む）
  - `docs/design/07-quality/07-04-formal-semantics.md` 875・881 行
  - `formal/README.md` 189 行
- 問題: Rust の `CorpusStream::finish` は `{stem}-coverage.json` を版 9 で書くようになった。一方で計画の台本は、役割 `coverage` を独立の網羅性（版 8）とプログラムの網羅性に共通で使い、版 8 を要求している。このため、次の `check-formal.sh` の新経路は `coverage exchange version differs from plan` で止まる。失敗する向きなので弱めではないが、全比較を走らせられない状態である。07-04 と README は「coverage・coverage-program は版 8」と書いており、実装と食い違う（レビューの観点 2）。
- 根拠: results.md の「計画との差と申し送り」が自らこの残りを挙げ、見込みを「不明」としている。
- 修正案: 計画に `coverage-program: 9` の役割を分けて加え、`test_policy.py` の固定文書を合わせる。07-04 の「交換の形式の版」と README の該当の文を版 9 に直す。どの単位がいつ行うかを `units.md` に書き、全比較の前に済ませる。

**中-2 未完了の二件の受け入れの条件と計画の変更の記録**

- 場所: `r50/units.md` の R50-L.13 の行の完了条件 (2)(3)、`r50/r50-l.13/results.md`「計画との差と申し送り」。
- 問題: (3) は「Lean の束縛の形成で保つ」ことを完了条件としていたが、Rust の単位 R50.17e へ移された。判断そのものは妥当である（回答 4）。ただし、計画の変更として記録されていない。また、f04 には元の入力の注釈だけを替えた対照の実測がなく、未変換の入口での受理はバッチの置き換え後の受理からの推論にとどまる。
- 修正案:
  - `units.md`（または README の決定）に、(3) を R50.17e へ移したことと、その理由（01-12 の `LetBindingCompletion` が値でない右辺を対象にしない）を書く。
  - R50.17e の完了条件に、次の二点を入れる。
    - 元の書き出しで未変換の入口が `ok=true`、バッチが `matched` になること（対照ではなく元の書き出し）。
    - f04 でバッチの `tailMatchNormalized` が 0 になること（未変換とバッチが同じ注釈を読むことの印）。

### 軽

**軽-1 `withE.o` の写しの回帰の試験がない**

- 場所: `CanonicalNames.lean` 557 行。`CheckInput.lean` の `linkedResource`（4977 行付近）。
- 問題: 証拠は golden の 11 定義の実行だけで、リポジトリに固定の例がない。将来、文脈の名前や符号化が変わると、資源の写しが黙って外れる。外れた場合は拒否として現れるので、全比較で捕まえることはできる。
- 修正案: `linkedResource` と同じ形で、次の二つの `#guard` を加える。
  - `withE` の `o` に資源の番号名を置いた正例。
  - 型と異なる資源（Writer の値を Reader の `o` で開く）の負例。

**軽-2 候補ごとの証明書の分離に固定の試験がない**

- 場所: `SurfaceCheck/Batch.lean` 461 行 `trialSource`。
- 問題: width-arithmetic の実行でだけ確かめている。全候補へ同じ表を渡す形に戻る退行は、全比較の該当入力でしか捕まらない。文脈の異なる同じ鍵の照会に証明書を渡さない分岐も、試験で確かめられていない。
- 修正案: `formal/tests` の証明の再検査の試験（`test_proof_recheck.py` の形）に、二候補が同じ鍵で異なる文脈を持つ小さな入力を加える。採用の候補だけが `used`、他方は `rejectedCertificates` が空で `unused` になることを確かめる。

**軽-3 節の範囲パラメータと照合を組み合わせた書き出しの試験がない**

- 場所: `exchange.rs` 3331・3335 行。
- 問題: 節の種類を前に置く経路を、どの固定例も実際の書き出しも通していないとみられる（記録の比較は定義の宣言 1 個の `at-open-io` だけである）。Lean は種類の列の長さしか読まないので、並びの誤りは比較でも捕まらない。
- 修正案: 範囲パラメータを持つ操作の節の中に `match` を置く小さな入力を、Rust の書き出しの試験に加える。`rangeParams` の並びが `[節の種類…, 定義の種類…]` になることを確かめる。

### 情報

- 情報-1: `rangeParams` の種類は、`List Kind` として読めることと長さだけを検査に使っている。範囲変数を使う位置の期待する種類（`PathIn` の位置が `path` であることなど）との照合はない。これは corpus の `header.rangeParams` の扱いと同じであり、網羅性の判定は範囲の種類に依らないので、結果には影響しない。宣言の欄を「宣言と位置」と説明するなら、「種類は照合しない」と 07-04 に一文添えるとよい。
- 情報-2: R50.17e で f04 の書き出しを直した後は、バッチの `walkExpr` の末尾の置き換えが働かなくなるはずである。両入口が同じ注釈を読むようになるので、置き換えを残すかどうかは後で整理してよい。
- 情報-3: results.md の取りまとめの work は `policy_selftest` を選んでいない。この単位は `scripts/` を変えていないので、選ばれないのは妥当である。中-1 の修正で `formal_plan.py` と `test_policy.py` を変えるときに選ばれる。
