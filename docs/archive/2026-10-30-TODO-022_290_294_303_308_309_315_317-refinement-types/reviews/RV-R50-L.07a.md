# RV-R50-L.07a 照会の書き出しの独立レビュー

対象は作業木の `m014/r50-l.07a`（HEAD `0f67e3ba9324073352c5f3a01262cd50668e40d3`）の未コミットの変更である。追跡しているファイルの変更は `formal/SurfaceCheck/Main.lean` だけである。未追跡のファイルは `Exchange/ProofQueries.lean`、`Surface/CertificateScanBase.lean`・`CertificateScan.lean`・`CertificateDraftCheck.lean`・`CertificateDraftInfer.lean`・`generate_certificate_scan.py`、`r50/r50-l.07a/results.md` である。読んだ文書は依頼の一覧のとおりとした。

手元で走らせたのは、作業木の外の写し（`<scratchpad>/rv-r50-l07a/gen/`）での `generate_certificate_scan.py --check`（終了0）だけである。同じ写しで、元の定義と生成した定義の差分を Python で作って読んだ。Lean・lake・cargo・check 台本は手元でも別機でも走らせていない。別機の写しは前のコミットのもので未追跡の新しいモジュールを含まないため、Lean による再現は行わなかった。以下では、読めば確定する所見を「確定」、実行しないと分からない机上の判断を「机上」と書く。

## 判定

条件付きで可とする。重の所見はない。中の所見は六件である（中1〜中6）。最終の受理を、変更していない実入口が比較用の上限の下で判定する構成になっている。このため、写しの誤りが受理を誤らせることはない（健全性は保たれる）。中の所見は、照会の網羅・写しの保守・契約の欄に関するものである。条件は末尾の「受け入れの条件」に書く。

## 1. 完了条件の項目（依頼の1）

| 完了条件（units.md の R50-L.07a） | 判定 | 根拠 |
|---|---|---|
| その場で C2 の位置・番号・前提順・ゴール・sort・候補・上限を得る | 満たす | `CertificateScanBase.taggedProof` が生成の箇所で鍵を印し、`proofDraft` が独立検査の箇所で前提・ゴールを照合して sort と上限を付ける。`ProofQueries.queryJson` が C2 の10欄を出す（確定） |
| 不足を保留にし、同じ本体と複数の定義・実装にまたがる6件以上の照会を一回で出す | 満たす | `multi` で6鍵×6候補の36行を得た（記録）。`collect` が全定義・全実装を辿る（確定） |
| 先行保留への依存と自動証明・形成失敗を区別する | 満たす（ただし中2・中3） | `Draft.after` が束縛・枝・展開の後続に `dependsOn` を付ける。`auto` は内部証明6行と外部照会0、`formation` は形成失敗6候補（記録） |
| 候補内の衝突と候補間の同鍵の正負例 | 満たす | 候補内の衝突は `report` を合成した入力で呼ぶ単体の検査（`Axioms.lean`）で2件を拒否した。候補間の同鍵は実入口の `record` で6候補の行を保持した（記録） |
| 明示 return・record 全体・`need(xs: [x])`・展開の二列を corpus 19・table 10 に手で写し、写し方を記録する | 満たす | results.md「入力の写し方」と `make.py` |
| 実入口と下位の推論の定義・主定理の言明の差分0の監査 | 満たす | 追跡しているファイルの変更は `SurfaceCheck/Main.lean` だけである（`git status`、確定） |
| 別の観測関数を置く場合は判定の射影の等式を示す | 形式上は満たす（中1） | `observe_result` は `rfl` で、`observe` の第一成分が実入口の呼び出しそのものであることを述べる。写し（`collect`）の判定と実入口の関係は述べていない |
| R50.09 のデコーダの基準を渡す | 満たす | results.md「計画との差と引き渡し」 |

## 2. 写しと実入口の関係（依頼の2）

### 2.1 判定の同一性を示すもの

`CertificateScan.observe_result`（`CertificateScan.lean:137`）は Lean の核が検査した定理である。ただし、`observe` の第一成分が `CheckAccept.checkProgramAccepted (comparisonInput q p multiplier).1 A (comparisonInput q p multiplier).2` そのものであることを `rfl` で述べるだけである（確定）。報告の `result` が比較用の上限の下での実入口の判定であることは、これで保証される。

写しの判定（`Draft.progress`）と照会の集合が実入口の判定と対応することを示す定理・`#guard`・`#eval` はない（確定）。台本の `--check` は、生成した二ファイルが今のソースから同じ文字列で再生成できることを照合する。意味の同一性は照合しない。実行時の照合は、実入口が拒否し外部照会が0件のときに失敗とする一方向（`Main.lean:77-78`）だけである。

### 2.2 元の定義が変わったときの検出

写しは生成した Lean のソースとして置いてあり、ビルドのときに元から抽出し直さない。元の `CheckInfer`・`CheckOpenInfer`・`CheckInferCertificates`・`CheckSubtyping`・`Check*Arguments`・`Check*Interpolation`・`CheckNoRangeClauses`・`CheckOpen` を変えても、写しは古いまま型検査を通るのが普通である（確定）。`generate_certificate_scan.py --check` は `scripts/check.sh`・`scripts/check-formal.sh`・`formal/tests` のどこからも呼ばれていない（`git grep` と台本の読み取り、確定）。このため、古くなった写しを検出する自動の経路はない。中1 とする。

さらに、台本の置換の多くは `str.replace` と件数を確かめない `re.sub` である。件数を確かめるのは展開の二つの `re.subn`（`generate_certificate_scan.py:89-96`）だけである。元の文面が変わって置換が当たらなくなっても、台本は黙って元の文面を残す（確定）。例えば次の置換が外れると、照会が黙って欠ける。

- `joinType` の置換（`:174-193`）。外れると合流の部分型を `joins` で検査し直さず、保留の行を出さない。
- `.rejected => if (certs.logic …).isSome …` の置換（`:194-196`）。外れると枝の任意の事実を保留にせず、落とす。
- `allChecks [checkExprAt … cond …` への `joins` の挿入（`:135-140`）。

外れたときに再生成した結果も、`--check` は自分自身と一致するので通る。

### 2.3 照会が黙って落ちる道

次の経路を読んだ。

1. 形成の失敗（`!draft.formed`）の候補は、その候補の観測を捨てて誤りの行だけを残す（`ProofQueries.lean:90-93`）。他の候補が続けば `incomplete` は立たない。候補ごとの失敗としては妥当である。ただし `proofDraft` の「query content differs」（`CertificateScanBase.lean:107-108`）は、写しの推論と写しの検査器が食い違ったことを表す内部の不整合であり、候補の失敗と同列に扱うと見落とす。軽3。
2. 打ち切り（`.unknown`）は `stopped` として `unsupported` の観測と `incomplete` になる。sort の欠けも観測と `incomplete` になる（保留の行のとき）。黙って落ちない（確定）。
3. 合流の写しは、順方向が保留なら順方向を選ぶ（`CertificateDraftInfer.lean:450-470`）。逆方向の候補が内部で証明できる場合も逆方向を辿らない。また、順方向の証明書が渡されて拒否されたときは、`stoppedForward` に入らないため、その拒否の観測を出さない。中2。
4. 枝の任意の事実は、元では内部で証明できず証明書もなければ捨てる。写しはすべて加えて保留とし、`required` の行にする（`CertificateDraftInfer.lean:497-499`）。中3。
5. `collect` は準備後のプログラムにない定義の名前を形成の誤りにする（`CertificateScan.lean:121-122`）。実入口の `checkNamed` は黙って飛ばす。落とす向きではなく、誤って失敗にする向きの差である。軽4。

## 3. 既定ビルドとの関係（依頼の3）

`lakefile.toml` の `defaultTargets` は `surfaceCheck` を含み、その根の `SurfaceCheck.Main` が `Benitoite.Exchange.ProofQueries` を、それが `CertificateScan`→`CertificateDraftInfer`→`CertificateDraftCheck`→`CertificateScanBase` を import する（確定）。新しいモジュールは既定の `lake build` で検査される。ライブラリの根 `Benitoite.lean` からは辿れないが、既存の 442 モジュールも同様であり、規約の違反ではない。`Axioms.lean` の 2055 宣言は、名前に `CertificateScan`・`CertificateDraft`・`Benitoite.Exchange.ProofQueries` を含む宣言と `_private.SurfaceCheck.Main` を数えており、新しい定義を含む（確定）。この監査は作業木の外の一時ファイルで行っており、リポジトリの検査には残らない（軽6）。

## 4. 実入口と既定の経路（依頼の4）

`checkCanonical`・`checkProgramAccepted`・`surfaceCheck` の判定、下位の推論・部分型・診断、主な定理の言明に差分はない（追跡ファイルの差分は `Main.lean` だけ、確定）。

`Main.lean` の既定の経路（`--write-queries` なし）は次のとおり変わらない（確定）。

- 三文書を `IO.FS.readFile` してから `Json.parse` する。旧の `readJson` と同じ処理である。
- `timedCheck` の反復と終了値（成功0、失敗1）、報告の欄は同じである。`proofFields` は空である。
- 引数の解釈は、`--` で始まる定義名を「unexpected or incomplete option」で断るようになった（`Main.lean:193`）。旧でもその名前は「not an ordinary definition」で終了2だったため、終了値は変わらない。

比較用の経路では、`--proof-steps` を `withInheritedLimit` で準備後の入力の三つの上限へ入れる。Header の明示値は `Def.proofSteps` に残り、`definitionInput` が優先する。正準の準備は `functionSteps`・`methodSteps` を既定値のままにしているので、この上書きで明示値が失われることはない（確定）。

## 5. C2 の書き出し（依頼の5）

文書 `{version:1,basis,round,queryRows}`、`basis` の7欄、行の10欄、`candidate` の三欄、`dependsOn` の `{path,index,candidate}`、索引の `{version:1,runs:[{basis,rounds:[{round,queries:{path,bytes,sha256}}]}]}` は signatures.md の C2・C14・C17 と一致する（確定）。三文書のハッシュは、準備に渡した同じ文字列から取る。照会文書のハッシュとバイト数は、書き出すバイト列そのものから取る（確定）。候補内の衝突（`insert`）は、同じ鍵・同じ候補で JSON が異なれば全体を失敗にする（確定）。

C2 の「上限に丸めた場合は元の値と結果を記録する」は実装されていない（中5）。

`sha256sum` を実行時に呼ぶ（`ProofQueries.digest`）。07-04 はビルドに `sha256sum` が要ることだけを書いている。比較用の入口の実行時の依存は、設計書にも道具の契約にも書かれていない。results.md は R50.21 へ渡すとしている（軽2）。

## 6. 正負の対照（依頼の6）

- 番号だけ・位置だけを変えた拒否（`return-wrong-index`・`return-wrong-path`）は、同じ証明書を正しい鍵に置いた正例（`return-proof`）と対になっている。鍵は照会の出力（`([0,0,1,0,0],0)`）と一致し、`check.py` がその鍵を独立に表明している（確定）。開いた範囲の側は正例だけで、負例がない（軽7）。
- 候補内の衝突2件の拒否は単体の検査で、外部同士と外部対内部を確かめている。件数を数えたうえで理由の接頭辞を照合しており、成功の数え方に問題はない（確定）。
- 候補間の同鍵は `record` で、関係付き14前提・通常12前提を候補ごとに照合している（確定）。
- 件数0の扱いは、`auto` が「実入口の受理・外部照会0・内部6行」を、`formation` が「終了1・形成失敗6候補」を表明しており、0件を成功に数えていない。打ち切りは単体の検査で `incomplete` と行0件を表明している（確定）。
- `list`・`spread` は鍵・状態・依存だけを表明し、前提・ゴールの内容を表明していない（軽7）。
- `record` の期待の前提は、最初の実行の後に候補ごとへ直した。直した根拠は束縛の規則（certificate-keys.md「通常の束縛では関係を増やさない」）であり、出力を写したものではない（情報1）。

## 7. 弱め方（依頼の7）

失敗を真として返す、検査を外す、層や義務を捨てて受理する、範囲を Top や空に落とす経路は見つからなかった。実入口は変わっておらず、写しの結果は受理に使われないからである（確定）。`Draft.and` は短絡しないが、左が失敗すれば全体も失敗するので受理は弱まらない。仮定が言明を空にする箇所もない。`observe_result` には仮定がない。ただし、言明の中身が写しについて何も言わない点は中1 で扱う。

残る弱め方は、写しの側で照会を出し過ぎる、または出さない経路である（中2・中3・中4）。いずれも受理を誤らせない。ただし後段では、照会の未解決が比較の失敗や偽の P1 候補として現れうる。

## 所見

### 中1 写しの同一性を保証するものがなく、古くなっても検出されない（確定）

- 場所: `CertificateScan.lean:137-140`（`observe_result`）、`generate_certificate_scan.py` 全体、`scripts/check.sh`・`scripts/check-formal.sh`。
- 問題: 2.1・2.2 のとおり、写しの判定と照会が実入口と対応することを示すものは、生成の手順と局所の対照だけである。生成の照合 `--check` はどの検査台本にも入っていない。置換の大半は、当たらなくても黙って通る。results.md の「`CertificateScan.observe_result` は、観測の判定の射影が実入口の判定と等しいことを示す」は字義どおりには正しい。しかし `observe` は実入口を呼んで写しの結果と組にするだけであり、射影の等式として意味のある内容を持たない。
- 根拠: `observe` の定義（`CertificateScan.lean:132-135`）、`git grep generate_certificate_scan` の結果が0件であること、`:174-198` の `replace` の連なり。
- 修正案:
  1. `generate_certificate_scan.py --check` を `check.sh` の `formal_build`（または同じ分類で選ばれる単位）と `check-formal.sh` に加える。
  2. すべての `replace` と `re.sub` を、件数を表明する形（`subn` と件数の照合、`str.count` の事前確認）にする。
  3. results.md の記述を「`observe` の第一成分は実入口の呼び出しそのものである（`rfl`）。写しの判定と実入口の対応は定理にしておらず、生成の手順と局所の対照で確かめた」と改める。
  4. C1 の「表示が実際の照会・判定と食い違えば比較の失敗として別に記録する」に沿い、実行時の照合を逆の向きにも加える。例えば、実入口が受理したのに、写しのどの候補も `checked` にならない本体があれば失敗とする。

### 中2 合流の写しが実入口と違う型を選び、逆方向の経路を辿らない（確定、影響は机上）

- 場所: `CertificateDraftInfer.lean:450-470`（`ClosedInfer.joinType`。開いた側も同じ）。
- 問題: 元では、証明書の表が空のとき、順方向の部分型が証明できなければ逆方向を試し、逆方向が内部で証明できれば型 `a` を選ぶ。写しは、順方向が `pending`（内部で証明できず証明書もない）なら `canContinue` によって順方向を選び、型 `b` で続ける。このため次のことが起きる。
  - 実入口が必要としない順方向の照会を `required` として出す。
  - 実入口が辿る逆方向の経路（型 `a` の下の後続の照会）を、初回に集めない。
  - Rust が順方向に答えられない場合でも、写しには「答えられなかった」を表す入力がない（中3）。このため、二回目の走査でも逆方向へ移れない。
  - 順方向の証明書が渡されて拒否されたとき、その拒否の観測を出さない（`stoppedForward` は `stopped` だけを拾う）。
  - 合流で選んだ型に依存する後続の比較（親の `E_Sub` の `(p/19,0)` など）に、合流の保留への `dependsOn` が付かない。`joins` は `Draft.all` の一要素で、`Draft.after` で後続を包んでいない（`CertificateDraftCheck.lean:889`・`:901`・`:1041`）。
- 根拠: 2.3 の3、元の `CheckInfer.lean:205-218`。例えば、then 枝が `Integer`、else 枝が `Integer{0 < v}` の `if` で、表が空のとき、実入口は逆方向の内部証明で `Integer` を選ぶ。写しは順方向の保留（`0 < v` を前提なしで示す照会）を出し、`Integer{0 < v}` で続ける（机上）。
- 修正案: 選択の順を実入口に合わせる。順方向が `checked` なら順方向、そうでなく逆方向が `checked` なら逆方向を選ぶ。どちらも `checked` でなければ、順方向が `pending` なら順方向を保留にする。拒否された証明書の観測は、選ばなかった側の分も `observed` に残す。後続の比較に合流の鍵を `dependsOn` として付ける。再現の対照を L.07a か L.07b に置く。

### 中3 任意の義務を `required` と区別せず、「答えられなかった」を走査に戻す入力がない（確定）

- 場所: `CertificateDraftInfer.lean:497-499`（`branchProofs`）、`:874-878`（`subOk`・`falseOk`）、`CertificateScanBase.lean:110-115`、`ProofQueries.lean:96-101`。
- 問題: 枝の事実の追加候補、関係付きの `and` の `subOk`・`falseOk`、合流の向きは、元では「証明できれば使い、できなければ別の経路を取る」任意の義務である。写しはこれらも `pending` とし、C2 の行と観測の `required` にする。さらに、走査が読むのは `q.logicCertificates` だけである。Rust が `unproved` と答えた鍵を「棄却した」として渡す手段がない。このため、事実を落とした文脈や別の経路での照会を、次の回で計算し直せない。C1 の「後続の問い合わせが保留の採否に依存するときは、応答を読んで文脈を計算し直す」を L.07b で実現するには、走査の入力を足す必要がある。また、`.supplied` を一律に `unused` と表示している（`ProofQueries.lean:98`）。初回は表が空と決めているので今は現れないが、L.07b で誤った表示になる。
- 根拠: 元の `CheckInfer.lean:264-266`・`:712-719` との差分。
- 修正案: 観測と行に、義務が必須か任意か（または任意の候補の役割）を表す欄を加え、R50.09 と L.07b の契約に入れる。走査に「棄却した鍵の集合」を受け取る引数を加え、`.rejected, false` を `pending` でなく元と同じ扱い（任意なら捨てる、必須なら拒否）にできるようにする。L.07a で作らないなら、results.md の引き渡しに、この二点と `used`・`unused` の判別を L.07b の義務として書く。

### 中4 sort のない値スロットが文脈に一つでもあると、その文脈の照会がすべて扱えない（確定、頻度は机上）

- 場所: `CertificateScanBase.lean:116`（`Γ.map (·.bind Ty.sort?)`）、`ProofQueries.lean:49-52`。
- 問題: `Ty.sort?` は、関数型・依存関数型・`lazy`・参照・型変数・辞書・不透明型などに `none` を返す（`Refinement/Context.lean:19-38`）。`extendNone` のスロットも `none` である。照会が参照しない位置でも、一つでも `none` があれば、その行は `missing sort` の `unsupported` になる。保留ならば `incomplete`、つまり入力全体が失敗になる。高階の引数を持つ関数、型パラメータの値、辞書引数を持つメソッド、節の継続を含む文脈の照会がすべて対象外になる。失敗は記録されるので黙っては落ちないが、F-LOCAL で網羅が大きく欠けるおそれがある。
- 修正案: R50.09 と合意して、参照されないスロットに置く印（例えば `null` や不透明の印）を C2 に定める。あるいは、前提・ゴールが参照するスロットに限って sort を要求する。どちらにするかを R50.09 の契約に書く。

### 中5 比較用の上限を丸めたときの元の値を記録していない（確定）

- 場所: `CertificateScan.lean:29-30`、`ProofQueries.lean:53-57`。
- 問題: C2 は「上限に丸めた場合は元の値と結果を記録する」と定める。行には `productionLimit` と丸めた後の `comparisonLimit` しかなく、積の元の値も丸めの有無も出ない。results.md の `saturation` の「積は184467440737095516150」は `check.py` が自分で計算した値であり、出力から得た値ではない。
- 修正案: 丸めたときだけ行に `comparisonLimitUnclamped`（積）を置く、または `basis` に丸めの件数と例を置く。どの欄にするかは R50.09 の読者と同じ変更で決める。`saturation` の対照はその欄を表明する。

### 中6 局所の対照がリポジトリに残らない（確定）

- 場所: results.md「局所検査の再現」の `make.py`・`check.py`・`Axioms.lean`。
- 問題: C2 の書き出し、衝突の拒否、比較用の引数の負例は、作業木の外の一時ファイルだけで確かめた。後の改修（中1 の写しの更新を含む）で退行しても、`check-formal.sh` も `formal/tests` も検出しない。R50.09 と L.07b はこの出力を前提にするため、退行の検出が要る。
- 修正案: 三つを `formal/tests/` の検査（例えば `test_proof_queries.py` と、`#guard` を含む Lean の検査ファイル）として置き、`check-formal.sh` から呼ぶ。少なくとも `return`・`record`・`multi`・`auto`・`formation`・`saturation`・C17 の負例を含める。

### 軽1 生成物の見出しに作業 ID を引いている（確定）

`generate_certificate_scan.py:8` が、生成した二ファイルの先頭に「R50-L.07a の結果を参照」と書く。既存の Lean のソースは作業 ID を引いていない。AGENTS.md「コメントと名前」の趣旨に沿い、根拠は設計書の節（07-04）か台本の場所で示す。台本を `formal/tests` または `scripts/` 側へ置くことも検討する。

### 軽2 `sha256sum` の実行時の依存が文書にない（確定）

`ProofQueries.digest` は比較用の入口の実行時に `sha256sum` を起動する。07-04 には「ビルドには `sha256sum` が必要」とだけある。07-04 と C17（または R50.21 の道具の契約）に、比較用の入口の実行時の依存として書く。macOS での有無は確かめていない。

### 軽3 写しの内部の不整合を候補の失敗と区別しない（確定）

`proofDraft` の「query content differs」は、写しの推論と写しの検査器が異なる前提を使ったことを表す。この誤りは `formed=false` として候補の失敗に紛れ、他の候補が続けば `incomplete` にならない。理由の文字列で見分け、`incomplete` にして段を `failed` にする。

### 軽4 準備後の一覧と表の食い違いの扱いが実入口と違う（確定）

`collect` は `q.defs` にあって `p.defs` にない名前を誤りにする（`CertificateScan.lean:121-122`・`:128-129`）。実入口の `checkNamed` は飛ばす。今の corpus では現れていない。実入口と同じく飛ばすか、比較の失敗として理由を分けて記録する。同様に、`collectDefinition` の「proof step limit must be positive」は継承した値も検査する（`:63`）。一方、実入口の `checkDef` は明示値だけを検査する。

### 軽5 照会の重複の検査が二乗の時間である（確定）

`ProofQueries.insert` は行ごとに全行を走査する。全入力で行が多い入力の時間を F-LOCAL の前に一度見積もる。

### 軽6 公理の監査がリポジトリの検査にない（確定）

`Axioms.lean` は作業木の外にあり、2055 宣言の監査を後で再現する経路がない。中6 の Lean の検査ファイルに含める。

### 軽7 対照の表明が一部弱い（確定）

`list`・`spread` は前提・ゴールの内容を表明していない。開いた範囲の側に、鍵を変えた拒否の負例がない。`make.py` の `return-bad` は作るが、`check.py` で使っていない。

### 情報1 record の期待の訂正

最初の実行の後に、record の期待の前提を候補ごとへ訂正した。根拠は certificate-keys.md の束縛の規則であり、出力から作った期待ではない。

## 受け入れの条件

1. 中1 の修正案1・2（`--check` を検査台本へ入れる、置換の件数を表明する）と修正案3（results.md の記述を改める）を行う。修正案4（逆向きの実行時の照合）は、L.07a で行うか L.07b の義務として results.md に書く。
2. 中2 の合流の選択の順を実入口に合わせ、拒否の観測と `dependsOn` を残す。直さない場合は、再現の対照と L.07b での扱いを results.md の引き渡しに書く。
3. 中3 の二点（必須と任意の区別、棄却した鍵を走査に戻す入力）と `used`・`unused` の判別を、L.07b と R50.09 の契約の義務として results.md の引き渡しに書く。
4. 中4 の sort の扱いを R50.09 と決め、決めるまでの暫定の扱いを results.md に書く。
5. 中5 の丸めの記録を加え、`saturation` の対照でその欄を表明する。
6. 中6 の対照を `formal/tests` と `check-formal.sh` に置く。置かない場合は、置く単位を指定する。

軽の所見は、処置か見送りの理由を処置の記録に書けばよい。

## 処置の確認

対象は同じ作業木の未コミットの変更（処置の後）と、results.md「レビューの処置」の節である。読んだのは、生成器と生成した二ファイル、`CertificateScanBase.lean`・`CertificateScan.lean`・`ProofQueries.lean`・`Main.lean` の差分、`formal/tests/test_certificate_scan.py`・`certificate_scan_inputs.py`・`CertificateScan.lean`、`scripts/check-formal.sh`・`formal/README.md` の差分である。手元で走らせたのは、作業木の外の写しでの `generate_certificate_scan.py --check`（終了0）だけである。Lean と交換の試験は走らせていない。試験の結果は results.md の記録に拠る。

### 判定

条件付きで可とする。受け入れの条件 2〜6 は満たされた。条件 1 は、生成の照合を `check-formal.sh` だけに入れ、`check.sh` には入れていない。処置が持ち込んだ弱め方は見つからなかった。

### 条件ごとの確認

| 条件 | 確認 |
|---|---|
| 1 中1 | 置換はすべて `replace`・`sub` を通るようになった。どちらも件数が期待と違えば `ValueError` で止まる（`generate_certificate_scan.py:10-23`、確定）。`--check` は、再生成した文字列と置いてあるファイルが一致しなければ終了1になる。このため、抽出した範囲の元の文面が変われば必ず検出される。合流の規則を空白一字変えると件数の不一致で終了1になる試験もある（`test_certificate_scan.py:19-39`）。results.md の `observe_result` の記述は、定理の範囲どおりに改められた（`:21`）。逆向きの実行時の照合は L.07b へ引き渡した。残り: `--check` を呼ぶのは `check-formal.sh` だけである（`:127-132`）。作業ごとの `check.sh` の `formal_build` では、写しが古くなっても検出されない（残る条件1） |
| 2 中2 | 合流の写しは、順方向の `checked`、逆方向の `checked`、順方向の `pending`、逆方向の `pending`、元の残りの処理、の順で選ぶ（生成器 `:213-226`、確定）。表が空のときの選択は実入口と一致する。選ばなかった向きの拒否・打ち切り・不整合は `hasQueryFailure` で `observed` に残る。合流の保留は `pendingJoins` を通して、`Draft.afterJoins` で枝・親の部分型・評価済みの実引数の比較の `dependsOn` に付く。閉じた側と開いた側で、逆方向の受理と拒否された順方向の証明書6件を確かめる Lean の対照、`join-pending` の依存の対照がある |
| 3 中3 | 行に必須・任意の欄は加えなかった。必須と任意の区別、`unproved` の再入力、`used`・`unused` の判別は、results.md の引き渡しに L.07b・R50.09 の義務として書かれた。証明書が渡された観測は `undetermined` と表示するようになった（`ProofQueries.lean`、確定）。条件どおりである |
| 4 中4 | 前提にもゴールにも現れない sort なしのスロットを省き、残りの番号を詰める。省いた元の番号を観測の `omittedSortSlots` に記録する。参照されるスロットの sort が欠ければ報告して失敗にする。番号が文脈の外を指すときも失敗にする。`Pred` には束縛子がないので、`predBind` による番号の付け替えは正しい（確定）。Lean の対照で、`[0, 2]` を省いたときの前提・ゴール・sort を照合している |
| 5 中5 | 丸めたときだけ、観測に `comparisonLimitUnclamped` と `comparisonLimit` を置く。`saturation` の対照は出力から読んだ二つの値を固定値と照合し、`lean-default` は丸めない場合に欄がないことを照合する（確定） |
| 6 中6 | 入力・交換の試験・公理の監査を `formal/tests` に置き、`check-formal.sh`（`set -euo pipefail`）が既定のビルドの後で呼ぶ（確定）。`list`・`spread` の前提とゴールの内容、開いた範囲で番号を移した負例、sort の付け替え、不整合を隠さないことも表明に加わった |

軽1〜軽7 の処置も足りている。軽1 は見出しから作業 ID を除いた。軽2 は `formal/README.md` に実行時の依存を書いた。軽3 は不整合を `incomplete` とし、別の候補が成立しても失敗にする。軽4 は、明示値だけを検査する形に直した。一覧の食い違いは、見送る理由を記録した。軽5 は F-LOCAL の前の計測へ引き渡した。軽6・軽7 は試験に入った。

### 処置が持ち込んだ変化の確認

- 形成に失敗した候補でも、拒否と打ち切りの観測は残して `incomplete` にするようになった。照会の書き出しの誤りは、内部証明の行でも `incomplete` にするようになった。いずれも厳しくする向きである（確定）。
- `insert` は、省いたスロットの列も同一性に含める。同じ鍵で省き方が異なれば衝突になる。弱めてはいない（確定）。
- 置換の件数を固定したので、元の規則に無関係な出現が増えても生成は止まる。保守の手間は増えるが、黙って通る道はない。

### 残る条件と申し送り

1. （残る条件1）`generate_certificate_scan.py --check` を `check.sh` の formal の単位でも呼ぶ。Python だけで数秒で終わる照合である。呼ばない場合は、`check-formal.sh` だけで足りる理由（写しを変える作業は区切りごとに必ず全比較を通す、など）を計画の検査の割り当てに書く。
2. （申し送り、軽）sort なしのスロットを省いて番号を詰めたことで、C2 の `premises`・`goal`・`sorts` の番号は元の文脈の番号ではなくなった。Rust が返す証明書の項・葉の引数・線形の係数の順も、詰めた番号で書かれる。L.07b は、それを元の文脈へ戻してから実入口で再検査する必要がある。results.md の引き渡しには書かれているが、R50.09 と L.07b が読む signatures.md の C2 にはまだない。L.07b・R50.09 の起動の前に、取りまとめが C2 へ反映する。
