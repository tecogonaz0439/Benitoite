# RV-R50-L.11 の報告

対象はコミット `52e2c284c`（親 `8cfa96f43`）の差分である。`git show`・`git diff` で読み、Lean・Rust・Python は実行していない。所見はすべて机上の判断であり、再現していない（「再現」と書いた箇所はない）。

## 読んだもの

- `AGENTS.md` の「コンセプト」「レビューの観点」
- 改造の `r50/units.md` の R50-L.11・R50.17・R50.18a・R50.18 の行
- 改造の `r50/signatures.md` の C1〜C3・C15〜C17
- 改造の `r50/r50-l.11/` の `results.md`・`check_entries.py`・`check_c16.py`・`Axioms.lean`・`reproduce_entry_rejection.py`
- `formal/SurfaceCheck/{Main,Batch}.lean` の新旧全文、`formal/Benitoite/Exchange/CheckInput.lean` の差分と `prepareCheckedParts` の該当部分
- 参照先の `ProofRecheck.lean`、`ProofRecheckSound.lean`、`ProofQueries.lean`（`Entry.sameKey`・`sameContext`・索引の書き出し）、`ProofAnswerData.lean`（`Answer`・`decodeAnswer`）、`CertificateScan.lean`（`withInheritedLimit`・`comparisonInput`）
- `crates/benitoite/tests/desugar_export/proof_queries.rs` の差分と `body_limits`
- `scripts/check/formal_plan.py` の `_rows`、旧欄を読む既存の台本（`check_named.py` ほか）

## 判定してほしい点への答え

1. **判定の中身と言明。** 定理を含むファイルの変更は `CheckInput.lean` だけである。非公開の `prepareCheckedParts` に既定値付きの引数を足し、`prepareWithProofSteps` を加えた。既存の定理の言明は変わっていない。差分に `axiom`・`sorry`・`implemented_by`・`extern`・`unsafe`・`partial` の追加はない。`--proof-steps` を省いたときの `surfaceCheck` の既定の経路（`prepareCanonical` から `timedCheck`）と終了値は変わらない。変わったのは報告に `effectiveDefaultProofSteps` が加わったことだけである。`surfaceCheckAll` の既定の経路は、各本体の判定を `Target.check p m 1 []` で求めるようになった。`comparisonInput` を倍率 1 で通し、証明書表を `withCertificates production []` とする形である。机上で追うと旧の `checkDef`・`acceptDef`・`checkImpl`・`acceptMethod` と同じ入力になる（上限は `min (x*1) u64::MAX`、表は元の表に空の表を足しただけ）。ただし、新旧の出力が同じことを既存の固定入力で確かめた記録はない（中-3）。`--proof-steps` を付けた経路は、主な定理の仮定の形から外れた（中-1）。
2. **分割・再利用・付け替え。** 件数 0 と打ち切りを成功に数えていない。空の部分は終了 1、`outcomes` が空でも終了 1、交換の失敗はすべて `proofFailed` で終了 1、回数上限・進展なし・繰り返しも失敗になる。再利用の述語 `borrowAnswers` は、`sameKey`（path・index・候補）、`sameContext`（omitted・premises・goal・sorts・productionLimit・comparisonLimit）、元の照会の premises・goal・sorts の一致、証明書の存在のすべてを要求する。これは C17 の条件どおりである。旧照会の付け替えは、`advance` が照会文書を再計算した文書と比べて拒否する。ただし、再利用した件数が報告に残らない（中-2）。同じ鍵で文脈だけが違う場合を再利用しないことを確かめる負例もない（軽-4）。
3. **Rust の C2 読者。** `EntryTarget::read` は `program/null/original`・`definition/<鍵>/normalized`・`implementation/<名>/normalized` だけを受け付ける。対象の不在と重複を拒否する。照会行と `dependsOn` の各パスは `check_path` で対象の根と照合する。入力全体の鍵の照合は以前からある。C2・C3 の欄は増えていない。ただし、停止時の再現台本はこの変更で期待が外れ、今は失敗する（軽-5）。
4. **C16 の 14 件の対照。** 分類を固定したまま、新しい拒否（または打切り）・理由・位置・符号・`check=null`・欄の欠落・行の欠落を各分類で起こし、既存の `_rows` が終了 1 にすることを確かめている。期待は台本の中で固定してあり、出力から作っていない。行の欠落の対照は 0 行の検査だけに当たり、鍵集合の比較には当たらない（軽-6）。
5. **生成器・公理・ビルド・後段の形。** `generate_certificate_scan.py --check` は終了 0 で出力がない。既定のビルドは 2,752 ジョブで終了 0、`sorry` の警告は 0 件である。`Axioms.lean` は対象の定義 416 件を `propext`・`Quot.sound`・`Classical.choice` に限って監査する。バッチの照会・証明書の索引（`{version:1,runs:[{basis,rounds}]}`）と `ANSWER_INDEX` の読み方は、単独入口と同じ形である。バッチ v2 の `effectiveDefaultProofSteps`・`inputKeys`・`inputOutcomes`・`check`・`tailMatch*`・`counts.tailMatchNormalized` は C17 の欄名と一致する。ただし、`tailMatchOriginalError` の中身は旧の `q11OriginalError` と同じではない（軽-1）。交換の場合の終了値と行の読み方は、R50.17・R50.18 に明示して渡す必要がある（軽-3）。
6. **弱め方。** 失敗を真として返す箇所、検査を外した箇所、既定値の補完で値や比較不能を落とす箇所は見つからなかった。旧の `(lookup ws n).getD {}` は、走査が欠けたら失敗する形に変わった。理由のない未変換の本体は準備の失敗として拒否する。`catch` は二箇所ある。交換の例外は `failed` の記録と終了 1 になり、準備・記録の例外は `preparationFailed` と終了 2 になる。どちらも成功には変わらない。試験は消していない。ただし、既存の台本の一部が旧欄を読んだまま壊れている。いずれも失敗する側に壊れているが、記録されていない（中-3）。

## 所見

### 中-1 `--proof-steps` を付けた実入口が、主な定理の仮定の形から外れた

- 箇所: `formal/SurfaceCheck/Main.lean` の `run`（`prepared ← match steps with … prepareWithProofSteps …`）と `runQueries`（`let q := prepared.input`）、`formal/SurfaceCheck/Batch.lean` の `runV19`、`Benitoite.Exchange.CheckInput.prepareWithProofSteps`。
- 問題: 親のコミットでは、交換の経路で `--proof-steps n` を受けると、`prepareCanonical` の結果に `CertificateScan.withInheritedLimit p.input n` を適用していた。これは `proofRecheck_sound`・`proofRecheck_completed_sound`・`proofRecheck_response_exists` の仮定 `prepareCanonical … = .ok p` と `checkTable (match limit with … | some n => withInheritedLimit p.input n) …` に一致する。新しい版では、準備そのものを `prepareWithProofSteps` で行う。この関数については、`prepareCanonical` との関係も健全性も示していない。そのため、上の三定理と `prepareCanonical` を仮定に取る実入口の定理は、`--proof-steps` を付けた単独入口の判定（交換あり・なしの両方）にも、バッチの判定にも直接は当たらない。C17 は R50.17 が Rust の継承値を `--proof-steps` で渡すと定めているので、P1 に使う Lean の判定がこの経路を通る。
- 根拠: `prepareCheckedParts` の `base` で、`proofSteps`・`functionSteps`・`methodSteps` は `inheritedProofSteps` から作られる。`fixedProofFunctions = bundledKeys`・`fixedProofImplementations = bundleOwners` なので、各点では `withInheritedLimit` と同じ値になると読める。ただし、それを述べた補題はない。docstring の「明示された本体の上限と標準本体の固定上限を保つ」も証明されていない。`Axioms.lean` の監査は公理がないことを示すだけで、この等しさは示さない。
- 修正案: 次のどちらかを行う。(a) `prepareWithProofSteps input b s ops n = .ok p' → ∃ p, prepareCanonical input b s ops = .ok p ∧ p' = {p with input := CertificateScan.withInheritedLimit p.input n}` の形の補題を加え、三定理と実入口の定理を `--proof-steps` の経路へ写す系を置く。(b) `prepareWithProofSteps` を「`prepareCanonical` の結果に `withInheritedLimit` を適用する」形で定義し、等しさを定義から得る。少なくとも、この接続が未証明であることを results.md と R50.17 への引き渡しに書き、P1 の判定にこの経路を使う前に閉じる。

### 中-2 再利用した証明書の件数と行が報告に残らない

- 箇所: `SurfaceCheck.Batch.finishExchange` の `exchange` の JSON、`checkExchange`、`borrowAnswers`。
- 問題: C17 は「再利用・追加照会の件数 … を記録する」と定め、units の L.11 の行も「再利用と追加照会の件数 … を保存する」と求める。`borrowed` の答えは `state.responses` に入らないので、報告の `responses` に現れない。現れる経路は二つだけである。一つは、`adoptObservation` が `undetermined` の観測に状態を写す経路である。もう一つは、`used` のときの理由 `"reused original certificate"` である。再利用した答えが `unused`・`undetermined` になると、再利用でない答えと区別できない。再利用の件数を数えた欄もない。`check_entries.py` の「6 件の再利用」は報告の欄ではなく、追加の照会が 6 行であることと証明書表の鍵から間接に導いたものである。C16 の `proof.used`・`unused`・`proved` を `responses` から数えると、再利用した証明書（`proof_chain` の RETURN の行）が数から落ちる。
- 修正案: `proofExchange` に `reused`（`responses` と同じ行の形で、`round=0` と元の run の basis への参照を持つ）を加え、件数を出す。または、`responses` に再利用の行を区別できる印付きで入れる。追加照会の件数（回ごとの `queryRows` の数）も同じ報告に出す。`check_entries.py` の `proof_chain` は、その欄の 6 件を独立の期待と照合する。

### 中-3 旧欄を読む既存の台本が壊れたまま記録されていない。既定の経路が変わらないことも確かめていない

- 箇所: バッチの報告の欄の改名（`q11Agrees`→`tailMatchAgrees`、`counts.q11`→`counts.tailMatchNormalized`、`q11Paths`→`tailMatchPaths`、`q11OriginalError`→`tailMatchOriginalError`、未変換の行の `category` が `outOfScope`→`unconverted`）。
- 問題: 新しい版でも旧欄を読む台本がある。`crates/benitoite/tests/desugar_export/check_named.py` は 185 行で `report["q11Agrees"]` を読み、404 行で `"q11": 0` を含む件数を期待する。ほかに `formal/tests/test_named_exchange.py`（171・374 行）、`formal/tests/test_range_sources.py`（94〜98 行）、`formal/tests/test_batch5_exchange.py`（62 行）と、これらを読み込む `check_batch3.py`・`check_failure.py`・`test_batch2_exchange.py` がある。どれも KeyError か不一致で失敗する側に壊れるので、弱め方ではない。しかし results.md の完了条件・申し送りに書かれていない。`scripts/check-formal.sh` の全比較もこの状態では通らない。さらに、既定の `surfaceCheckAll` の判定が親の版と同じことを、既存の固定入力（golden・range・batch の各集合）で比べた記録がない。L.11 で走らせたのは `test_certificate_scan.py`・`test_proof_recheck.py` と自前の対照だけである。
- 修正案: 壊れた台本の一覧を results.md と R50.18 への引き渡しに書く。欄名を写す箇所（R50.18 の「旧 q11 の集計と対象の診断は意味名に写し」）と、それまで全比較が通らないことを明示する。可能なら、旧欄名を新欄名に置き換えるだけの読み替えで、既存の固定入力に対する `outcomes` の判定（`category`・`error`）と件数が親の版と一致することを一度確かめ、結果を記録する。

### 軽-1 `tailMatchOriginalError` の中身が旧の `q11OriginalError` から広がった

- 箇所: `SurfaceCheck.Batch.recordBody`（`target.check p p.materials 1 []` と `legacyResult`）。
- 問題: 旧の版は、定義についてだけ、型付け（`checkDef`）の誤りを `{path,reason}` で出していた。新しい版は必須の判定（`coverError` の形。`path=[]`）と `kind:"unknown"` も含め、実装にも出す。C17 は改名について「診断・位置・件数はそのまま照合する」と定めている。旧の manifest（`exchange-manifest.json` の `q11OriginalError`）と照合するとき、型付けを通って必須の判定で落ちる元の本体は、旧の null と新しい値で食い違う。
- 修正案: 欄の意味を広げるなら C17 と R50.18 の引き渡しに明記する。旧と同じ意味を保つなら、型付けの誤りだけを出す欄にする。

### 軽-2 必須の判定の位置が、定義と実装で非対称である

- 箇所: `SurfaceCheck.Batch.checkJson` の `.cover` の分岐。
- 問題: 定義の位置は `t.path = [0,i]`、実装の位置は `[1,i,1,j]`（本体の子 `1` を含む）である。照会の鍵は定義でも `[0,i,1,…]` で始まる。C16 は「Lean の出現鍵の元の報告と同じ位置を保存する」と定めるが、単独入口の `cover` の報告は位置を持たないので、どちらに揃えるかの根拠が報告の中にない。
- 修正案: 定義も本体の位置 `[0,i,1]` にする。または、この形を C16・C17 の注記に書き、R50.18 の照合に渡す。

### 軽-3 交換の場合の終了値と行の読み方を、後段へ明示して渡していない

- 箇所: `SurfaceCheck.Batch.run` の `passed := if io.isSome then !r.proofFailed else …`、`finishExchange`、`checkInput` の `catch`。
- 問題: 交換の場合の約束は三点ある。(1) 次の照会を待つ本体は、判定が拒否でも `stage="collected"` で `failed=false` になり、終了 0 になる。これは単独入口の `complete || next.isSome` と同じ約束である。(2) 分類付きの拒否（`lazyRestriction` や、拒否された `outOfScope`）は照会がなければ「no progress」で失敗し、終了 1 になる。既定の場合は終了 0 である。(3) ある試行の表が受理しても `selectUses` が失敗すれば、行の `check.status` は `accepted`、`category` は `matched` のまま、交換は `failed` になる。どれも失敗を隠してはいない。ただし、R50.17・R50.18 が `check` や件数だけを読むと、(1) と (3) を一致に数えるおそれがある。
- 修正案: R50.17・R50.18 への引き渡しに「交換の場合は各行の `proofExchange.stage`・`reason`・`nextRound` を必ず読む。`check` だけで一致にしない」と書く。C16 の `batch.check` は、既定の場合は本番の上限、交換の場合は比較用の上限と証明書表の下の判定であることも書く。

### 軽-4 同じ鍵で文脈だけが違う場合を再利用しない負例がない

- 箇所: `check_entries.py` の `proof_chain`、`SurfaceCheck.Batch.borrowAnswers`。
- 問題: 正例では、前提の変わった照会は鍵（path）ごと `LEGACY` から `ADDITIONAL` へ移る。そのため `sameKey` だけで再利用から外れ、文脈の比較（前提・sort・上限）が試されていない。健全性は損なわない。再利用した証明書も実入口の `checkProgramAccepted` が検査し、`selectUses` も文脈を照合するからである。影響は件数の帰属にとどまる。
- 修正案: 同じ path・index で sort や上限だけを変えた元の答えを索引に入れ、その答えが再利用されず追加の照会になることを確かめる負例を、R50.17 の固定対照に加える。

### 軽-5 停止時の再現台本が、この版では期待どおりに動かない

- 箇所: 改造の `r50/r50-l.11/reproduce_entry_rejection.py`。
- 問題: 台本は `definition/fn:1/normalized`・`implementation/ProbeInt/normalized` の入口が終了 1 で拒否されることを期待している。新しい読者は対象の根の下の照会行を受け付けるので、この版では終了 0 となり、台本は AssertionError で止まると読める。この挙動からは、Rust の読者が「元の照会の行を正規化後の入口に付け替えた文書」を区別できないことも分かる。区別は Lean の `advance` だけが行う。
- 修正案: results.md と台本の docstring に「基準版 `8cfa96f43` でだけ成り立つ再現」と書くか、期待を新しい読者に合わせて直す。Rust は付け替えを区別できず Lean が拒否する、という分担も同じ箇所に書く。

### 軽-6 C16 の「行の欠落」の対照が 0 行の検査だけに当たる。未変換の行の分類と件数がずれる

- 箇所: `check_c16.py` の `missing outcome`、`SurfaceCheck.Batch.recordOutside`。
- 問題: `rows=[]` は `_rows` の「part has zero rows」で止まり、鍵集合の比較（`row keys differ`）には届かない。また、未変換の行は `category="unconverted"` で出るのに、件数は `counts.outOfScope` に加わる。行から件数を数え直すと一致しない。
- 修正案: 二つの行の一方を欠く対照を加え、`row keys differ` で止まることを確かめる。未変換の件数は `counts` に別の欄を設けるか、`outOfScope` に含めることを C17 に注記する。

### 情報-1 新しい契約の対照が恒久の試験に入っていない

`check_entries.py` と `check_c16.py` は改造のディレクトリにあり、`check-formal.sh` からも `cargo test` からも呼ばれない。Rust の `EntryTarget` の拒否も、Rust の単体試験には入っていない。units の L.11 の行は、正例と負例を .17/.18 へ渡すと定めているので、計画の範囲内である。R50.17 で恒久の対照へ移すまでは、退行を捕まえる試験がない。

## 判定

**条件付きで可。**

条件は次のとおりである。

1. 中-1: `prepareWithProofSteps` と `prepareCanonical`・`withInheritedLimit` の関係を補題で示すか、定義から等しさが成り立つ形に改める。改めない場合は、未証明の接続であることを results.md と R50.17 への引き渡しに記録し、P1 の判定にこの経路を使う前に閉じることを計画に書く。
2. 中-2: 再利用した答えの行と件数、追加照会の件数を `proofExchange` に出し、`proof_chain` で独立の期待と照合する。
3. 中-3: 旧欄を読む既存の台本の一覧と、全比較が通らない状態を results.md と R50.18 への引き渡しに記録する。可能なら、既定の `surfaceCheckAll` の判定と件数が親の版と一致することを既存の固定入力で一度確かめる。

軽-1〜軽-6 は、R50.17・R50.18 への引き渡しに書けば足りる。
