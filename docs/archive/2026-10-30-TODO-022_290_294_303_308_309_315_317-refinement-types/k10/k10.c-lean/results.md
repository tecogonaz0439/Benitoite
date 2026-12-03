# K10 段末の直し（Lean）

開始版は `3bb33787f`（`m014/k10-int`）。[段末レビュー B の重-1](../../reviews/RV-K10-stage-claude-B.md) と [段末レビュー A の指摘 2](../../reviews/RV-K10-stage-claude-A.md) の処置を行った。変更は `formal/` の Lean の定義・補題・例と固定入力、および本記録に限る。Rust の書き手・応答器、比較の台本と期待は次の単位に残す。

## 定数の宣言元の上限

corpus の現在の版は **21**。表は版 10 のままである。`constants[]` の各行は `package`、`name`、`ty`、`body` に加えて `effectiveProofSteps` を必須とする。値は宣言元のモジュールで選んだ実効値で、1 以上 `u64::MAX` 以下の JSON の整数とする。未指定の独立材料だけに明示の `null` を使い、準備時の既定値または独立材料用に指定された値を継承する。`null` と欄の欠落は区別する。版 20 は標準表の識別子や本文より先に拒否する。版なしの既存の採取資料を読む専用の入口は、定数欄の欠落を `null` として読む。この入口は版 20 の文書を受ける経路ではない。

`ConstantProofSteps.collect` は、定数を展開した位置と宣言元の上限を対応づける。位置は検査器が使う本体の番号と子の番号で数える。入れ子の定数も元の宣言を別に引く。直接呼出しの引数列では値を除いた番号を使い、篩付きの `and` の右辺を再推論する位置は、同じ右辺の再検査の位置に対応づける。

`Check.Input.forConstant` は `E_Const` の子を推論・再検査するときの上限だけを選ぶ。定数の初期値をその宣言型に変換する検査も子に含まれる。定数を使用側の型へ変換する検査は使用側の上限に戻る。`CertificateScan.comparisonInput` と照会の走査は宣言元の実効値に比較倍率を一度だけ掛けて飽和させる。各照会の `productionLimit` はその照会に適用した倍率前の値、`comparisonLimit` は倍率を適用した値である。したがって同じ本体の照会でも値が異なりうる。後続の応答器は本体の上限との一律の照合ではなく、照会ごとの適用元を見分ける必要がある。

`Input.forConstant_sound` は上限を選び直した入力で既存の健全性の前提が保たれることを示す。閉じた検査と範囲を開いた検査の `const_step` でこの補題を使う。`proofRecheck_sound` の証明は比較用の入力を組み立てる欄だけ追随させ、言明は変えていない。停止の診断の補題は各証明書の実際の検査上限を参照するようにした。`Expr.constE`、表層の `E_Const`、核の規則は変更していない。

## 束縛の関係の反射性

両推論器の `coerceExpr` は名前の束縛（`B_Bind` と `B_LastBind`）で、`bindingSeed?` が束縛型の末尾から右辺の関係を除いた残りの型を復元し、右辺の合成した型がその残りの型と正規形で一致するときに限り、`bindingAs?` で関係を反射性で導入する。この経路の `bindingReflCertificate` は探索も外部照会もせずに作り、利用者の証明上限に計上しない。一致しない束縛は、ほかの位置と同じ順序（`exprAs`、`related` の候補の `bindingAs?`、`E_Refine`）で検査し、その証明は利用者の上限に計上する。束縛の `bindingAs?` では、残りの型への部分型が論理の証明を要するときに、残りの型を右辺の値の代入（`E_Refine`）で示す（下の「束縛の反射性の直し」）。実入口は同じ規則の再検査に通すので、受理の健全性の証明は変更していない。走査も同じ推論の分岐を使う。走査の生成物を作り直し、生成器は変更しなかった。

## 例と検査

`CorpusProofStepsExamples.lean` は定数の実効値と明示の `null` を読み、欄の欠落と 0 を拒否する対照を持つ。`BodyProofStepsExamples.lean` は版付きの入力を準備し、同じ検査入口と照会の報告を使う。単一ファイル相当、依存相当、入れ子で、上限ちょうどの応答の受理と、一手増やしたときの停止を照合する。入れ子では宣言元二つと使用側の三つの上限を区別する。束縛は上限 1 で照会なしに受理する String の関係、元の右辺と一致しない等値の拒否、利用者の篩の証明が上限 1 で停止する対照を持つ。

手元では `git diff --check`、生成器の `--check`、版付き固定入力 7 件の JSON の比較、作業末の検査の `--dry-run` が終了 0。固定入力の差は版だけである。差分に `sorry` と新しい `axiom` の記述はない。ビルド、例の実行、公理の照合、修正前後での退行例の確認は手元では実施していない。

| 担当と手順 | コマンドと確認対象 | 見込み |
|---|---|---|
| 取りまとめ、必要なら最初に局所ビルド | `(cd formal && lake build +Benitoite.Exchange.ProofRecheckSound +Benitoite.Exchange.Version)`。読者、推論・走査・再検査、定数の補題を検査する | キャッシュ依存で数分〜30 分。コールド時は不明 |
| 取りまとめ、局所例の確認 | `(cd formal && lake env lean -M 12288 Benitoite/Exchange/CorpusProofStepsExamples.lean && lake env lean -M 12288 Benitoite/Exchange/BodyProofStepsExamples.lean)`。読者の拒否、上限の境界、束縛の対照を実行する。既定ビルドでもこれらの例は実行される | 依存のビルド後、数分の見込み。未測定 |
| 取りまとめ、作業末の既定ビルド | `scripts/check.sh --level work --base 3bb33787f --only formal_build`。既定の対象をすべてビルドし、証明を省いた宣言がないことを確認する | キャッシュ依存で数分〜40 分。コールド時は不明 |
| 取りまとめ、照会と公理の確認 | `(cd formal && lake env lean -M 12288 tests/CertificateScan.lean && lake env lean -M 12288 tests/refinement_type_audit.lean)`。走査・再検査の例と、公理が `propext`・`Classical.choice`・`Quot.sound` の範囲に収まることを確認する | 既定ビルド後、数分の見込み。未測定 |
| 取りまとめ、受け入れ | 上の結果と、言明・核および表層の型付け規則の差がないことを照合する。Rust と比較の台本が版 21 に追随した後に接続を確認する | 不明 |

版を 20 に固定している比較台本は本単位では走らせない。`try-exchange/corpus20.json` のファイル名は比較台本が読み込む既存名のままにした。内容は版 21 である。

## 別機での初回ビルドと直し

mpgz690edgew で `eb75fac61` に対して作業末の既定ビルドを実行した。1,346 秒で終了 1。2,696/2,759 まで進み、失敗は `CheckInferCertificates` と `CheckOpenExprSimpleSound` の二対象だった。両対象に依存するファイルのビルド結果は未確認である。

`logicProof` のレコード更新は `with` の次の行から欄を並べる書式に直した。後続の `CertificateScan` と `BodyProofStepsExamples` にあった同じ書式も直した。`CheckOpenExprSimpleSound` の `const_step` では、`forConstant_openSound` が検査上限の変更後も `OpenSound` を保つことを示す。通常の `Sound` は `Input.forConstant_sound` から得て、構成子の一覧の完全性と範囲の検査結果は元の前提を使う。前提の型、規則、公開定理の言明、公理は変えていない。

手元で `git diff --check` と照会の生成器の `--check` は終了 0。修正後の Lean は未実行。取りまとめは前回の成果物を残し、まず `(cd formal && lake build +Benitoite.Release.Refinement.Surface.CheckInferCertificates +Benitoite.Release.Refinement.Surface.CheckOpenExprSimpleSound)` で報告された二対象を再検査する。見込みは前回の成果物があれば数十秒。成功したら上記の作業末の既定ビルドを再実行し、後続の型検査と例まで確認する。増分の所要は不明である。

## 別機での二回目のビルドと直し

mpgz690edgew で `7eb9ec2c3` に対して作業末の既定ビルドを実行した。増分 24 秒で終了 1。前回の二対象は通り、`CheckInfer` と `CheckOpenInfer` で停止した。

両推論器の `coerceExpr` にあった `E_Sub` の複数行のレコードを、一欄ずつ並べる書式に直した。照会の走査コードを再生成したため、走査側の二箇所にも同じ直しが入った。基準から変更した Lean 30 ファイルを対象に、同じ行に最初の欄を置く複数行のレコードに同じ字下げの誤りがほかにないことを調べた。

両推論器にある従来候補の受理を保つ六つの証明では、`Certificates` の分解時に `constantProductionLimit` を受け取り、候補に渡すレコードにも元の値を入れた。証明だけの修正であり、定理の言明は変えていない。

手元では `git diff --check` と生成器の `--check` が終了 0。修正後の Lean は未実行である。次の作業末の既定ビルドで両推論器と後続の型検査・例を確認する。修正後の増分の所要は不明である。

## 別機での三回目のビルドと直し

mpgz690edgew で `c97a25d64` に対して作業末の既定ビルドを実行した。1,063 秒で終了 1。両推論器と照会の走査の生成物はビルドできた。報告された失敗は `CheckClauseExamples`、`CheckInferExamples`、`Interval.ExchangeExamples`、`Exchange.CheckInput` だった。

### 宣言の形成と区間の独立交換

`Exchange.CheckInput` では、定数の検索表を加えたレコードを宣言の形成にも使っていたため、元の原子列で組み立てた支持の証拠を渡す箇所で型が一致しなかった。宣言と外部宣言は従来の入力で形成し、実際に本体を検査する入力を組み立てる段で検索表を加える。

区間の独立交換では、共有する `ConstantEntry` の再出力に `effectiveProofSteps` が加わり、従来の四欄だけを持つ入力が厳密な照合で拒否された。区間の読者は従来の四欄を検査し、内部の定数表へ写すときだけ `null` を補う。区間の交換の版・欄と `Interval.ExchangeExamples` の期待は変えない。

### 計算量と例の扱い

推論では一つの定数の出現で同じ上限を二度引いていた。準備時には本体名から番号を引くたびに一覧を走査し、検査時にも出現位置を一覧から探していた。本体名・定数名・出現位置は準備時に一度ずつ索引にし、推論は出現ごとに一度だけ上限を引く。篩付きの `and` の右辺の再推論用の位置は、通常の位置で見つからないときだけ変換する。束縛の変換では同じ型の照合を再利用し、復元した関係が一致しない場合に同じ照合をもう一度行わない。走査にも同じ変更を生成した。

`CheckClauseExamples.issuing_clause_rejected` には定数も束縛もない。`CheckInferExamples.nested_proof_errors` とその停止の例には手で作った `constE` があるが、宣言元の上限の表はない。これらの停止は、ログでは具体例の証明を組み立てる際の `whnf`・`isDefEq` で起きた。定数表の収集や束縛の関係の比較がこれらの停止の直接の原因であるとは確認できない。期待は変えず、複合した結論を分けて `cbv` で計算する。見つけた不正な証明書が案内に含まれることは、証明書の列を先に計算してから示す。`maxHeartbeats` は引き上げておらず、例に大きな具体値を加えていない。

`proof_steps_accept_reject` と全プログラムの停止の例には同じ `proofDefinition` を使う。従来の篩 `v = 1` は右辺 `1` から復元する関係と一致し、上限 1 でも反射性で受理するのが今回の設計である。この二例が確かめるのは利用者の証明の停止なので、共通の入力だけを `1 = v` に直した。構文上は復元した関係と異なり、開いた後の目標は同じ `1 = 1` である。これまでと同じ二操作の証明書を使い、停止の期待と定理の言明は保つ。他の小さい上限と束縛を含む例も調べたが、同じ等値を停止の根拠にする共通入力はほかになかった。

手元で `git diff --check` と生成器の `--check` は終了 0。別機での修正後の型検査、例の削減した簡約で上限内に収まること、後続の例の受理は未確認である。

## 別機での四回目のビルドと直し

mpgz690edgew で `ff42545bf` に対して作業末の既定ビルドを実行した。1,079 秒で終了 1。前回の推論器と例は通った。残る失敗は `Exchange.CheckInput` だった。

最初の型の不一致は、定数の検索表を足した `preparedBase` を `Parts.base` としたため、`checker.satSound` と `checker.ranges` の型が要求する組み込み表・判定との一致を推論できなかったことである。後ろの許容の安定性、組み込み名の所属、エフェクトの kind でも同じ照合が失敗した。元の `base` を戻し、定数の検索表は `Parts` の独立した欄に置く。`Parts.prepared` で本体の検査用の入力にだけ表を付ける。健全性の前提を引き継ぐ補題は任意の入力に対して証明し、組み込み表との一致は任意の `Parts` に対する等式で示す。大きな具体的レコードを展開する代わりに、その等式だけで必要な型を書き換える。

後続で入力全体の等しさを使う `checkCanonical_source` も照合した。この証明では、検査用の上限を持つ入力を証拠に選ぶ。述語行の収集に使う本体の列と名前の一覧は上限に依存しないことを個別に示す。収集そのものの計算は展開しない。定理の言明と例の期待は変えていない。

`prepareCheckedParts` の未定義の名前と LCNF の署名の欠落は、この定義がビルドされなかった後に出ている。kernel のメモリ超過もその後に報告された。型の不一致と `isDefEq` の停止が先行したことは確認したが、メモリ超過がそれだけで解消するかは未確認である。検査上限・メモリ上限は変えていない。

手元では `git diff --check` と照会の生成器の `--check` が終了 0。別機では既存の成果物を残して `(cd formal && lake build +Benitoite.Exchange.CheckInput)` を先に実行し、同じファイル内の後続の証明とメモリ超過の有無を確認する。成功したら作業末の既定ビルドで `ProofRecheckSound` と例まで確認する。いずれも今回の所要は不明である。

## `CheckInput` の原子の一覧の証拠

mpgz690edgew で `38bd3d6d6` の `CheckInput` を単独でビルドした。79 秒で終了 1。報告された誤りは、`Parts.prepared` の原子の一覧の証拠に、検査用の入力ではなく元の入力に対する `x.atoms_eq` を直接渡していた一件だった。kernel のメモリ超過は出なかった。

検査用の入力を作る二つの変換と上限表のレコード更新だけを簡約し、原子の一覧が変わらないことを明示した。同じ等式を、関数の署名、実装の対象と上位の辞書、本体の支持を移す証明にも使った。組み込み表の照合と、入力全体を比較する `checkCanonical_source` は上限表を持つ入力で既に整えている。公開定理の言明や検査上限は変えていない。手元の静的検査は終了 0。修正後の型検査は別機での確認を待つ。

## 別機ビルドで残った二つの例

mpgz690edgew で `5c9098168` の既定ビルドを実行した。増分 18 秒で終了 1。`CheckInput` と `ProofRecheckSound` は通り、`StandardRefinedEntryExamples` と `BodyProofStepsExamples` が失敗した。

`StandardRefinedEntryExamples` の三つの実行例は、共通の `originalEntry` が作る corpus の版に `V19.corpusVersion`（21）を使う。`5c9098168` とのファイル全体の比較で、変更がその版指定の一箇所だけであることを確認した。定数列は空なので、追加すべき定数の欄はない。標準表、併読する版 10 の二文書、入力本体、期待は変更していない。`formal/` の固定 JSON に版 20 はなく、Lean 内で残した版 20 の文書は旧版の拒否を確かめるものだけである。版 20 の文書を作る比較台本や Rust の出力を版 20 と照合する台本は次の単位に残した。

比較上限の不一致は、照会ごとに上限を分けたこと自体による変化ではない。定数から使用側の型への変換に `E_Sub` が付くと、推論は同じ式を元の位置で扱う一方、再検査は子 0 に進んでいた。子 0 は定数の初期値を表す位置でもある。再検査は、そこで宣言元の上限を引けず使用側の上限を使うか、入れ子の定数の上限を引いていた。範囲を開かない検査と開く検査の両方で、`E_Sub` と `E_Refine` が同じ式を調べるときは位置を保つ。照会の走査も同じ変更を生成した。`E_Const` は従来どおり初期値に進むときにだけ子 0 を使い、使用側への変換は使用側の上限で検査する。型付け規則、定理の言明、公理は変更していない。

単一ファイル相当の `3 → 30`、依存相当の `4 → 40`、入れ子と使用側の `4 → 40`、`5 → 50`、`1 → 10` は変更していない。失敗時には照会位置と実際の上限を表示し、上限ちょうどと一手超過の対照は比較だけでなく通常の検査でも確認する。手元では差分の検査、生成物の照合、固定入力の版の確認が終了 0。修正後の Lean のビルドと例の実行は別機で確認する。

## 別機で直接ビルドした確認と直し

mpgz690edgew の `3ce0efa33` の取り出しで、残っていた `BodyProofStepsExamples` の「依存の定数を参照する定数と使用側の変換」の失敗を調べた。照会を出力すると、上限と義務の対応は次のとおりで、取り違えはなかった。

| 照会の位置 | 本体の上限 | 前提と目標 | 適用元 |
|---|---|---|---|
| `[0,0,1,0,0,0]` | 4 | `10 < 20` | 依存の定数の初期値 |
| `[0,0,1,0,0,20]` | 5 | `10 < v` から `1 < v` | 外側の定数の宣言型への変換 |
| `[0,0,1,0,20]` | 1 | `1 < v` から `0 < v` | 使用側の型への変換 |

原因は例の応答の作り方である。例が使う `CheckPropositional.automatic` は整数の不等式を探索しないので、下の二つの照会の証明書を作れなかった。単一ファイル相当と依存相当の例は閉じた目標しか持たないため通っていた。例の上限の不足でも、定数の上限の割当の誤りでもない。

`BodyProofStepsExamples.lean` に、下限の事実と目標の否定を足して反証する証明書を組み立てる処理を足した。証明書は `Certificate.check` で照合してから応答に使う。上限の期待 `[4,5,1]` と各定数の上限は変えていない。従来の照合は上限の集合を比べるだけで、外側の定数と使用側の上限の入れ替わりを区別できなかったので、上限ごとの目標の照合を加えた。

既定のビルド対象の外にある `tests/CertificateScan.lean` は、`eb75fac61` で `CertificateScan.Query` に足した欄に追随しておらず、型の誤りで停止した。手で組み立てる照会に `productionLimit` の `none` を足した。

| 確認（`3ce0efa33` に上の二ファイルの差分） | 結果 |
|---|---|
| `lake build +Benitoite.Exchange.BodyProofStepsExamples` | 終了 0、増分 15 秒。定数の三例と束縛の反射性の例が通った |
| `scripts/check.sh --level work --base 3bb33787f --only formal_build` | 終了 0。直前までの成果物があり 3 秒。`lake build` は 2,759 件が成功 |
| `lake env lean -M 12288 tests/CertificateScan.lean` | 終了 0、3 秒。2,548 宣言の照合を含む |
| `lake env lean -M 12288 tests/refinement_type_audit.lean` と `formal_axioms.awk` | どちらも終了 0、監査は 91 秒。`Benitoite axiom scan: 208490 constants; axioms: [propext, Classical.choice, Quot.sound]` |
| `tests/` のほかの Lean の 6 ファイルの型検査 | すべて終了 0 |

Rust と比較の台本の版 21 への追随、`check-formal.sh` の全比較は実行していない。

## 束縛の反射性の直し（RV-K10-fix-lean）

[Lean のレビュー](../../reviews/RV-K10-fix-lean.md)の重-1 と軽-1 を直した。中-1（利用者が書いた同じ形の篩が上限に計上されないこと）は扱いが未決なので変えていない。

### 原因

前の版は束縛で、束縛型の末尾が右辺の関係と一致すれば、残りの型（seed）が右辺の型と一致するかを見ずに `bindingAs?` を使った。この使い方は `bindingMode` にもよらず、全ての候補が同じ経路になった。`bindingAs?` は残りの型への部分型の証明が通るかを見ずに `some` を返すので、`E_Refine`（右辺の値を代入して全体を示す経路）へ戻らなかった。残りの型への部分型は値の項を使わないので、`Integer ≤ Integer{5 = v}` のような形は示せず、変更前に受理していた束縛を拒否した。

### 直し

- 反射性の経路（利用者の上限に計上しない）は、右辺の合成した型が残りの型と正規形で一致するとき（`normTyEq`）に限る。一致しない束縛は、変更前と同じ順序（`exprAs`、`related` の候補の `bindingAs?`、`E_Refine`）で検査する。
- 分岐の事実に頼る反例（`if 0 < x` の中の `bind y: Integer{v | 0 < v and v = x} <- x`）は、順序を戻すだけでは受理にならない。この形は変更前の Lean（`c6697c78c`）でも拒否されることを、照会の往復を手で行って確かめた。重-1 の退行ではなく、以前からの受理の原則の違反である。`related` の候補では右辺が変数なら `bindingAs?` に進み、残りの型への部分型は分岐の事実（右辺の値についての事実）を値に結び付けられない。`ordinary` の候補の前提には分岐の事実がない。そこで束縛の `bindingAs?` に限り、残りの型への部分型が論理の証明を要するときは、残りの型を右辺の値の代入（`E_Refine`）で示し、関係はこれまでどおり反射性で足す。部分型が論理の証明を要しないとき（篩を忘れるだけのとき）は変えない。候補の順序、型付け規則、定理の言明、公理は変えていない。
- 途中の案（束縛では合成した型に篩がないか右辺が変数のときに `bindingAs?` を飛ばす）は、全ビルドで `LetBindingCases.float_precise_alias` が失敗した。Float の関係そのものを論理で証明する必要が生じたためである。関係を反射性で足す上の形に改めた。
- 走査の生成物を作り直した。生成器は変更していない。

### 足した例

`BodyProofStepsExamples.lean` に次を足した。名前の束縛の例は `bind` と `lastBind` の両方で確かめる。

- 実入口と比較の入口（倍率 10）の受理: 右辺 `5` に対する `{v | 5 = v and v = 5}`、右辺 `(5)` に対する同じ型、`{v | v = 5 and 5 = v}`、`{v | 5 = v}`。
- 分岐の事実に頼る受理: 引数が `Integer` のときと `Integer{v | 0 < v}` のとき。命題論理の候補は二つの一次の事実を組み合わせないので、応答は例の中の反証の探索で作り、証明書の検査器で照合する。
- 拒否: 右辺 `1` に対する偽の連言 `{v | 5 < v and v = 1}`。
- 注釈なしの束縛を上限 1 で照会なしに受理: Float、String、構成子が 8 個の data、篩付きの別名にあたる型。
- 軽-1: `checkConstants` に、実装メソッドの本体から定数を参照する例（照会の位置は実装とメソッドの番号で数え、上限は 4・5・1）。

### 確認

mpgz690edgew の `43ebee895` の取り出しに、この直しの `formal/` の四ファイルを写して実行した。最後に取り出しの変更は戻した。

| 確認 | 結果 |
|---|---|
| `scripts/check.sh --level work --base 3bb33787f --only formal_build` | 終了 0、938 秒。直前に例と `LetBindingCases` などを先にビルドした（287 秒）後の値 |
| `lake env lean -M 12288 tests/CertificateScan.lean` | 終了 0、3 秒 |
| `lake env lean -M 12288 tests/refinement_type_audit.lean` と `formal_axioms.awk` | どちらも終了 0。監査は 93 秒、最大常駐量 6,694,612 KiB。`Benitoite axiom scan: 208678 constants; axioms: [propext, Classical.choice, Quot.sound]` |
| `tests/` のほかの Lean の 6 ファイルの型検査 | すべて終了 0 |
| 手元の `generate_certificate_scan.py --check` と `git diff --check` | 終了 0 |

反例は `formal-check` の 9 件で確かめ、全て Rust と Lean がともに受理した。内訳は、レビューの表の形（`{v | 5 = v and v = 5}` の `bind`・`lastBind`・右辺の括弧と、二つの対照）、分岐の事実に頼る形（`bind`・`lastBind`・引数が篩付きの `bind`）、注釈なしの束縛（Float の引数、String の引数、Float のリテラルの三つの束縛を一つの関数に並べた 1 件）である。比較用の CLI は `43ebee895` の `--features formal-exchange` のビルドである（その後の作業木の差は記録だけである）。

### 残り

束縛以外の位置には、同じ仕組みの不一致が残る。戻り値の型が `Integer{v | 0 < v and v = x}` の関数で `if 0 < x` の中の `return x` は、Rust が受理し Lean が拒否する。右辺が括弧の値の束縛（同じ分岐の中の `bind y: Integer{v | 0 < v and v = x} <- (x)`）も、括弧の中の検査が束縛として扱われないので、Rust が受理し Lean が拒否する。二つとも変更前の Lean でも拒否されるので、今回は直していない（下の「括弧の値と戻り値の位置への拡張」で直した）。

## 括弧の値と戻り値の位置への拡張（設計者の決定、2026-11-30）

上の「残り」の二件を、設計者の決定（改造の README）に従って直した。どちらも K10 の段末の直しより前からある受理の原則の違反である。

### 原因と直し

`related` の候補は、束縛以外の位置でも、目標の型が右辺の関係で終わるときに `bindingAs?` を使う。直前の直しでは、残りの型（seed）への部分型が論理の証明を要するときに seed を右辺の値の代入（`E_Refine`）で示す処理を、`coerceExpr` の `binding` が真のとき（名前の束縛）に限っていた。括弧の右辺の束縛は、外側の `coerceExpr` が `E_Paren` の `exprAs` を通して内側の値を `binding` なしで検査する。戻り値（`E_Return`）も `binding` なしで検査する。そのため、どちらも値の項を使わない部分型 `Integer ≤ Integer{0 < v}` に進み、分岐の事実を値に結び付けられずに拒否していた。

両推論器の `coerceExpr` で、この代入の条件から `binding` を外した。seed への部分型が論理の証明を要し、右辺が項を持つ値なら、位置によらず値の代入で seed を示し、関係はこれまでどおり反射性で足す。論理の証明を要しないとき（篩を忘れるだけのとき）は変えない。反射性で利用者の上限に計上しない経路（合成した型が残りの型と一致する束縛）、候補の順序、型付け規則、定理の言明、公理は変えていない。案内は実入口で同じ規則の再検査に通すので、受理の健全性の証明は変更していない。走査の生成物は生成器で作り直した。生成器は変更していない。

### 調べた位置

mpgz690edgew で `1b321be0b` の取り出しと比較用の CLI（`--features formal-exchange`。Rust は `43ebee895` から変わっていない）を使い、直す前の `surfaceCheck` と直した後の `surfaceCheck` で `formal-check` を比べた。

| 位置（入力の形） | Rust | 直す前の Lean | 直した後の Lean |
|---|---|---|---|
| 分岐の中の `bind y: Integer{v \| 0 < v and v = x} <- (x)`（後続あり、ブロックの末尾） | 受理 | 拒否 | 受理 |
| 戻り値の型 `Integer{v \| 0 < v and v = x}` で分岐の中の `return x`、`return (x)` | 受理 | 拒否 | 受理 |
| 同じ戻り値で `else if` の枝の `return (x)`、引数が `Integer{v \| v < 10}` で戻り値が `0 < v and v < 10 and v = x` | 受理 | 拒否 | 受理 |
| 束縛の右辺の `if` 式の枝の末尾の値、`match` の枝の値（`x` と `(x)`） | 受理 | 拒否 | 受理 |
| 戻り値の `if` 式の枝の末尾の値 | 受理 | 未実行 | 受理 |
| 依存する引数 `b: Integer{v \| 0 < v and v = a}` への `x`・`(x)`、リストの要素 `[x]`・`[(x)]`・`[1]`、record の欄（`(x)` と `1`）、data の構成子の引数 `1`、`0 < v and v = 1` の引数 | 受理 | 受理 | 受理 |
| `return 5`（戻り値の型 `{v \| 5 = v and v = 5}`）、`5 = v and v = 5` の `bind`・`lastBind`、分岐の事実に頼る `bind y ... <- x` | 受理 | 受理 | 受理 |
| 注釈なしの束縛（Float・String の引数と Float のリテラル、`@proofSteps(1)`） | 受理 | 受理 | 受理 |

関数の引数、record の欄、data の構成子の引数、リストの要素は、実引数を束縛した値の番号で引数の型の列を検査する経路（`valTelInfo`・`valTysInfo`）または要素の型への検査で示し、`bindingAs?` を通らないので、直す前から受理していた。関数値の戻り値（`bind f: function() -> Integer{v | 0 < v and v = x} <- lambda() return x`）は Rust が E0474 で拒否するので、受理の原則の対象ではない。分岐の事実のない `return x` は Rust が E0474 で拒否する。

### 足した例

`BodyProofStepsExamples.lean` の `checkBindingUserRelation` に、実入口と比較の入口（倍率 10）の両方で次を足した。

- 分岐の事実に頼る束縛（引数が `Integer` と `Integer{v | 0 < v}`）の右辺に、括弧の値と、枝の末尾で値を返す `if` 式を足し、`bind` と `lastBind` で受理する。
- 分岐の事実に頼る戻り値の型 `Integer{v | 0 < v and v = x}` で、分岐の中の `return x`、`return (x)`、`if` 式を返す形を受理する。ほかの枝は同じ関数を呼んで同じ型の値を返す。
- 拒否: 右辺 `(1)` に対する偽の連言 `{v | 5 < v and v = 1}`（`bind`・`lastBind`）。分岐の事実のない `return x` と `return (x)` は、走査の照会のうち証明書の検査を通る応答を全て渡しても受理しない。

また `checkSameShapeException` を足し、設計者の決定で例外として残す形（利用者が書いた右辺と同じ形の篩）を固定した。`bind y: Integer{v | v = 1} <- 1` と右辺 `(1)` を `bind`・`lastBind` で、上限 1 のとき照会なしに走査し、実入口で受理する。Rust は同じ入力（`@proofSteps(1)`）を E0475 で停止するので、この形では Lean だけが受理する。受理の側が Lean なので受理の原則には反しない。

### 確認

mpgz690edgew の `1b321be0b` の取り出しに、この直しの `formal/` の四ファイルを写して実行した。最後に取り出しの変更は戻した。

| 確認 | 結果 |
|---|---|
| `lake build +Benitoite.Exchange.BodyProofStepsExamples`（推論器・走査の再ビルドを含む） | 終了 0、278 秒、最大常駐量 11,350,536 KiB。足した例の行が全て出力された |
| `scripts/check.sh --level work --base 3bb33787f --only formal_build` | 終了 0、964 秒、最大常駐量 8,150,436 KiB |
| `lake env lean -M 12288 tests/CertificateScan.lean` | 終了 0、3 秒 |
| `lake env lean -M 12288 tests/refinement_type_audit.lean` と `formal_axioms.awk` | どちらも終了 0。監査は 90 秒、最大常駐量 6,736,712 KiB。`Benitoite axiom scan: 208680 constants; axioms: [propext, Classical.choice, Quot.sound]` |
| `tests/` のほかの Lean の 6 ファイルの型検査 | すべて終了 0 |
| 手元の `generate_certificate_scan.py --check` と `git diff --check` | 終了 0。差分に `sorry`・新しい `axiom`・`native_decide`・`maxHeartbeats` はない |

`formal-check` は直した後に 27 件を実行した。Rust が受理した 23 件は、直した後の Lean もすべて受理した。直す前に Lean が拒否していたのは、括弧の束縛 2 件、戻り値 4 件、`if` 式と `match` の枝の束縛 2 件の 8 件である。Rust が拒否した 4 件は、Rust の拒否を見込んだ対照 2 件（分岐の事実のない `return x`、上限 1 の同じ形の篩）と、関数値の戻り値の 2 件である。直す前の判定で構文の誤りにより Rust が拒否した入力（関数値の型の書き方の誤り、`return` のない末尾の値）は、書き直すか除いた。
