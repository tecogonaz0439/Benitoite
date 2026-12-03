# R20 の型と公開の関数の Lean との対応表

2026-11-14。R20.42 の成果物である。R20 の型と公開の関数を、`<repo>/formal/Benitoite/Release/` の Lean の宣言に対応づける。Rust の側の署名は [signatures.md](../signatures.md)（以下「署名」）の第1〜19節、Lean の側は `formal/Benitoite/` の `Release/Refinement/` と `Release/Types.lean` を読んだ。基準のコミットは `ee2af117698e3711c4aec9a8c55348947ad219e7`。

各行は「Rust の項目」と「Lean の宣言名」または「Lean に無い（理由）」の対である。Lean の宣言名は、`<repo>/formal/Benitoite/` のソースを `grep` に当てて一致した行だけを書いた。一致したファイルと行は第7節にまとめた。一致を確かめていない Lean の名前は書いていない。

入口の対応は固定する。`proof::kernel::check_certificate` は `CertificateKernel.check`、`proof::kernel::check_certificate_list` は `Certificate.check` に対応する。R50 が証明書を比べるときは、比べる Lean の入口と同じ Rust の入口を使う（第5.3節）。

## 1. 型（51 型・52 行）

新しく置く型は 51 である。件数は署名の第20節の「型」の新規の欄と一致する。既存の `SortCtx`・`Term` などは第3節に回した。加えて、RV-R20.G の所見3 の処置で `Malformation` に足した構成子 `Internal` の行を第1.6節に 1 行置く。構成子は型ではないので、型の数 51 には数えず、第6.1節で構成子 1 として数える。

### 1.1 steps の計上（11 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 1 | `Phase` | `StepAccounting.Phase` |
| 2 | `Operation` | `StepAccounting.Operation` |
| 3 | `Cleanup` | `StepAccounting.Cleanup` |
| 4 | `ProofStop` | `ProofStop` |
| 5 | `Ticket` | `StepAccounting.Ticket`（`Nat × Cleanup` の対） |
| 6 | `Action` | `StepAccounting.Action` |
| 7 | `ActionSink` | Lean に無い（Lean は操作の列を `StepAccounting.runActions`・`StepAccounting.execute` へ直接渡し、記録先の型を持たない） |
| 8 | `NoRecord` | Lean に無い（記録しない計上器は Lean の `StepAccounting.StepState` と操作列の外にある処理系の便宜） |
| 9 | `ActionLog` | Lean に無い（Lean は操作の列を入力として受け取り、計上器が記録を返す形を持たない） |
| 10 | `StepUsage` | `StepAccounting.StepState`（`limit`・`used` と `StepAccounting.StepState.reserved`） |
| 11 | `StepMeter` | `StepAccounting.StepState`（状態）と `StepAccounting.stepAction`（遷移） |

### 1.2 固定幅（3 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 12 | `WideInt` | Lean に無い（Lean は数学の `Int` で計算し、多語の整数の型を持たない。対応する計算域は `CoefficientModel.temporaryProduct`・`CoefficientModel.decimalAligned`） |
| 13 | `Binary` | `CoefficientModel.Binary` |
| 14 | `CoefficientFailure` | Lean に無い（Lean の部分演算は `Option` の `none` で失敗を表し、理由を区別しない） |

### 1.3 構成子の名前（1 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 15 | `ConName` | `ConName`（`formal/Benitoite/Release/Types.lean` の `abbrev ConName := String`） |

### 1.4 証明書のデータ（12 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 16 | `RefIx` | Lean に無い（Lean の証明書は帰納型の木で、節を番号で指さない） |
| 17 | `CertIx` | Lean に無い（Lean の証明書は帰納型の木で、節を番号で指さない） |
| 18 | `EqIx` | Lean に無い（Lean の証明書は帰納型の木で、節を番号で指さない） |
| 19 | `Linear` | `Linear` |
| 20 | `LinearStep` | `LinearStep` |
| 21 | `EqualityMode` | `EqualityMode` |
| 22 | `EqNode` | `EqProof` |
| 23 | `BuiltinLemma` | `BuiltinLemma` |
| 24 | `PreparedLeaf` | `PreparedLeaf` |
| 25 | `RefutationNode` | `Refutation` |
| 26 | `CertificateNode` | `Certificate` |
| 27 | `CertificateTree` | `Certificate`（Lean は木。Rust は証明書・反証・等号の三つの配列と根で持ち、木に限る） |

### 1.5 問い合わせと上限（5 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 28 | `LogicQuery` | `LogicQuery`（Lean の `LogicQuery` は `path`・`premises`・`goal`。Rust は `sorts` を足す） |
| 29 | `VarSorts` | Lean に無い（Lean は `Ctx` と `Pred.Sorted` を使う。Rust の `proof` は `typeck` に依存しないため、変数の sort だけを持つ） |
| 30 | `QueryError` | Lean に無い（Lean の入口は整った問い合わせを受け、`Pred.Sorted` に当たる条件を `LeCertificate.check` が持つ。Rust は入口で `QueryError` として返す） |
| 31 | `LimitSource` | Lean に無い（Lean は上限を `Nat` で受け、出どころを持たない） |
| 32 | `StepLimit` | Lean に無い（Lean は `limit : Nat` を渡す。Rust は値と出どころを組にする） |

### 1.6 結果と理由（11 型・12 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 33 | `Decision` | `Decision`（Lean は `proved`・`unknown`・`rejected` の三つ。Rust は `Refuted`・`Unproved` を足す） |
| 34 | `Counterexample` | Lean に無い（Lean の `Decision` は反例を持たない。反例の意味は処理系の決定（J-R20-2 の案 B）） |
| 35 | `Candidate` | Lean に無い（候補の実現は処理系の探索と反例の意味の側で、Lean に型が無い） |
| 36 | `ProofMeasures` | Lean に無い（Lean の `ProofContract.Accepted` は使用数と操作列を持つが、入力・生成・最終の証明書の節の数の内訳を持たない） |
| 37 | `ProofOutcome` | Lean に無い（Lean の `LogicCertificate.result` は `Decision` だけを返す。Rust は使用数・上限・版・量を併せて返す） |
| 38 | `ProofReport` | Lean に無い（人向けの報告は処理系の R60 の型。Lean に無い） |
| 39 | `ReportKind` | Lean に無い（`Decision` の五分類の見出しは処理系の報告の型） |
| 40 | `UnknownReason` | `ProofStop`（`Malformed` を除く `StepsExhausted`・`CoefficientRepresentation` の二つ） |
| 41 | `UnrealizedReason` | Lean に無い（候補の実現の失敗の理由は処理系の反例の意味の側。Lean に無い） |
| 42 | `CheckFailure` | Lean に無い（Lean の raw の検査は `Bool` を返し、停止と拒否を分ける型を持たない） |
| 43 | `Malformation` | Lean に無い（Lean の raw の検査は失敗の理由を持たない `Bool`） |
| 44 | `Malformation::Internal` | Lean に無い（処理系の不具合の分類。Lean の `classify` は `.stopped .malformed` を `.rejected` へ写すが、理由の構成子を持たない） |

### 1.7 鍵と否定標準形（4 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 45 | `KeyTable` | `KeyTable`（`List Term`） |
| 46 | `NnfIx` | Lean に無い（Lean の `NNF` は帰納型の木。Rust は節の配列の番号で指す） |
| 47 | `NnfNode` | `NNF` |
| 48 | `NnfArena` | Lean に無い（Lean は `NNF` の木を直接持ち、節の配列と番号を使わない） |

### 1.8 閉じた評価（1 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 49 | `ClosedValue` | `Observation`（Lean の閉じた項の値。Rust は整数を `WideInt` に限る） |

### 1.9 探索・算術・写し（3 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 50 | `SearchResult` | Lean に無い（Lean は探索を持たず、証明書を受けて検査する） |
| 51 | `ArithOutcome` | Lean に無い（Lean の算術の接続は `LinearStep`・`Refutation` の証明書の構成で表され、探索の結果の型を持たない） |
| 52 | `QueryShape` | Lean に無い（`assumptions` は問い合わせの前提の列を作るが、行き先の型の形で分ける型は Lean に無い） |

## 2. 公開の関数（107 行）

新しく置く公開の関数は 107 である。内訳は、署名の第1〜19節の Rust のブロックに書いた 103 と、R20.40 で足した四つの読み出し（`ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text`）である。四つは RV-R20.G の処置で署名の第6〜8節のブロックに宣言を足した。署名の第20節の「公開の関数」の欄は 107 に直した（第6節）。トレイトの実装の関数は数えない。

### 2.1 構成子の名前（6 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 1 | `ConName::declared` | Lean に無い（Lean の `ConName` は `String`。束縛の番号から "#<n>" を作る処理系の補助） |
| 2 | `ConName::empty` | Lean に無い（Lean では空の名前は `""`。処理系は `ConName` の構成子として持つ） |
| 3 | `ConName::from_text` | Lean に無い（Lean では字面がそのまま名前。処理系は正規の "#<n>" を宣言された名前にする） |
| 4 | `ConName::text` | Lean に無い（`ConName` の字面を返す読み出し。Lean では `String` そのもの） |
| 5 | `ConName::binding` | Lean に無い（宣言された名前から束縛の番号を戻す処理系の補助。Lean に無い） |
| 6 | `ConName::is_empty` | Lean に無い（空の字面の判定。Lean では `s = ""`） |

### 2.2 steps の計上（9 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 7 | `with_meter` | `StepAccounting.initial`（計上器の作成）と `AccountingWork.rollback`（終わりの破棄） |
| 8 | `StepMeter::work` | `StepAccounting.stepAction`（`.work`） |
| 9 | `StepMeter::work_many` | `StepAccounting.runActions`（成功の列）と `StepAccounting.execute`（停止した接頭辞） |
| 10 | `StepMeter::create` | `StepAccounting.stepAction`（`.create`） |
| 11 | `StepMeter::destroy` | `StepAccounting.stepAction`（`.destroy`） |
| 12 | `StepMeter::usage` | `StepAccounting.StepState`（`limit`・`used`・`StepAccounting.StepState.reserved`） |
| 13 | `StepMeter::remaining` | `StepAccounting.StepState.remaining` |
| 14 | `Ticket::id` | Lean に無い（`Ticket := Nat × Cleanup` の第一成分。読み出しの関数を持たない） |
| 15 | `Ticket::cleanup` | Lean に無い（`Ticket` の第二成分。読み出しの関数を持たない） |

### 2.3 固定幅（11 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 16 | `WideInt::zero` | Lean に無い（Lean は `Int` の `0`。多語の整数の型を持たない） |
| 17 | `WideInt::from_i128` | Lean に無い（Lean は `Int` を直接使う） |
| 18 | `WideInt::to_i128` | Lean に無い（Lean は `Int` を直接使う） |
| 19 | `WideInt::add` | Lean に無い（Lean は `Int` の加算。多語の実装を持たない） |
| 20 | `WideInt::sub` | Lean に無い（Lean は `Int` の減算。多語の実装を持たない） |
| 21 | `WideInt::mul` | Lean に無い（Lean は `Int` の乗算。対応する計算は `CoefficientModel.temporaryProduct`） |
| 22 | `WideInt::neg` | Lean に無い（Lean は `Int` の負号） |
| 23 | `WideInt::mul_pow10` | `CoefficientModel.decimalAligned`（10 の冪の桁合わせ） |
| 24 | `WideInt::compare` | Lean に無い（Lean は `Int` の比較。多語の比較を持たない） |
| 25 | `WideInt::is_zero` | Lean に無い（Lean は `Int` の `0` との比較） |
| 26 | `WideInt::is_negative` | Lean に無い（Lean は `Int` の符号） |

### 2.4 係数（3 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 27 | `binary` | `CoefficientModel.binary` |
| 28 | `neg` | `CoefficientModel.neg` |
| 29 | `store` | `CoefficientModel.save`（`ProofContract.storeCoefficient` が保存幅の外を `ProofStop.coefficientRepresentation` にする） |

### 2.5 証明書のデータ（11 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 30 | `CertificateTree::new` | Lean に無い（Lean は `Certificate` の構成子で木を直接作る） |
| 31 | `CertificateTree::push_refutation` | Lean に無い（Lean は `Refutation` の構成子で木を作る。Rust は配列へ足す） |
| 32 | `CertificateTree::push_certificate` | Lean に無い（Lean は `Certificate` の構成子。Rust は配列へ足す） |
| 33 | `CertificateTree::push_equality` | Lean に無い（Lean は `EqProof` の構成子。Rust は配列へ足す） |
| 34 | `CertificateTree::set_root` | Lean に無い（Lean の木は根を持つ。Rust は配列と根の番号を結ぶ） |
| 35 | `CertificateTree::root` | Lean に無い（Lean の木は根を持つ。Rust は根の番号を読む） |
| 36 | `CertificateTree::refutation` | Lean に無い（Lean の木を番号で引く読み出しは無い） |
| 37 | `CertificateTree::certificate` | Lean に無い（Lean の木を番号で引く読み出しは無い） |
| 38 | `CertificateTree::equality` | Lean に無い（Lean の木を番号で引く読み出しは無い） |
| 39 | `CertificateTree::from_parts` | Lean に無い（Lean の木は型で木に限られる。Rust は配列を受けて木の規則を検査する） |
| 40 | `CertificateTree::node_count` | Lean に無い（Lean は木の節の数を数える関数を持たない。Rust は最終の証明書の節の数に使う） |

### 2.6 問い合わせと上限（6 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 41 | `VarSorts::new` | Lean に無い（Lean は `Ctx` を使う） |
| 42 | `VarSorts::insert` | Lean に無い（Lean は `Ctx` を使う。Rust は変数の sort を入れる） |
| 43 | `VarSorts::get` | Lean に無い（Lean は `Pred.Sorted` が `Ctx` を読む。Rust は `VarSorts` から引く） |
| 44 | `LimitSource::text` | Lean に無い（人向けの文は処理系の `proof::text`） |
| 45 | `StepLimit::default_limit` | Lean に無い（Lean は既定値を持たず、`limit : Nat` を受ける） |
| 46 | `StepLimit::for_function` | Lean に無い（Lean は `FunDecl.proofSteps` を `limit` として受け取る。Rust は `ProofSteps` から作る） |

### 2.7 結果と理由（6 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 47 | `Decision::is_proved` | `Decision.isProved` |
| 48 | `ReportKind::text` | Lean に無い（人向けの文は処理系の `proof::text`） |
| 49 | `ProofOutcome::report` | Lean に無い（人向けの報告は処理系の R60 の型） |
| 50 | `UnknownReason::text` | Lean に無い（人向けの文は処理系の `proof::text`） |
| 51 | `UnknownReason::from_stop` | Lean に無い（Lean の `Decision` への写しは `LogicCertificate.result` が行い、`Malformed` を除く二つの停止を報告の理由として返す公開の関数を持たない） |
| 52 | `UnrealizedReason::text` | Lean に無い（人向けの文は処理系の `proof::text`） |

### 2.8 鍵と連言（11 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 53 | `KeyTable::from_keys` | Lean に無い（`KeyTable` は `List Term` で、構成は列そのもの。Rust は鍵の表を作る） |
| 54 | `KeyTable::len` | Lean に無い（`KeyTable = List Term` の長さ） |
| 55 | `KeyTable::is_empty` | Lean に無い（`KeyTable = List Term` の空の判定） |
| 56 | `KeyTable::get` | Lean に無い（`KeyTable = List Term` の読み出し。Rust は鍵の表の番号で引く） |
| 57 | `KeyTable::lookup` | `keyIndex` |
| 58 | `conjuncts` | `Pred.conjuncts` |
| 59 | `of_conjuncts` | `Pred.ofConjuncts` |
| 60 | `term_linear_keys` | `Term.linearKeys` |
| 61 | `pred_linear_keys` | `Pred.linearKeys` |
| 62 | `certificate_keys` | `Certificate.keys` |
| 63 | `refutation_keys` | `Refutation.keys` |

### 2.9 項の操作（8 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 64 | `term_eq` | `termEq` |
| 65 | `pred_eq` | `predEq` |
| 66 | `term_hash` | Lean に無い（Lean は構造の等号だけを使い、hash を持たない） |
| 67 | `clone_term` | Lean に無い（Lean の項は不変の値で、複製を明示しない） |
| 68 | `clone_pred` | Lean に無い（Lean の述語は不変の値で、複製を明示しない） |
| 69 | `pred_size` | Lean に無い（Lean は述語の節の数を数える関数を持たない） |
| 70 | `open` | `Pred.open` |
| 71 | `check_sorts` | `Pred.Sorted`（Lean は命題。Rust は `Term.Source`／`Pred.Source` の範囲では同じ規則を数えながら `SortError` を返す。スナップショットのスロットの中の、参照できるが sort を持たない変数を Rust は断る） |

### 2.10 否定標準形（11 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 72 | `NnfArena::new` | Lean に無い（Lean は `NNF` の木を直接持つ） |
| 73 | `NnfArena::push` | Lean に無い（Lean は `NNF` の構成子で木を作る。Rust は配列へ足す） |
| 74 | `NnfArena::get` | Lean に無い（Lean の木を番号で引く読み出しは無い） |
| 75 | `NnfArena::len` | Lean に無い（Lean の木は長さを持たない） |
| 76 | `NnfArena::is_empty` | Lean に無い（Lean の木は長さを持たない） |
| 77 | `NnfArena::truncate` | Lean に無い（Lean は木を戻さず、枝ごとに新しい木を作る） |
| 78 | `linearize` | `linearize` |
| 79 | `key_coefficients` | `keyCoefficients` |
| 80 | `normalize` | `normalize`（境界は `normalizeBound`） |
| 81 | `linear_to_pred` | `Linear.toPred` |
| 82 | `nnf_to_pred` | `NNF.toPred` |

### 2.11 線形の導出（1 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 83 | `check_linear_step` | `LinearStep.check`（和は `linearCombination`） |

### 2.12 検査器（5 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 84 | `refute` | `CertificateKernel.refute` |
| 85 | `check_eq` | `EqProof.checkRaw` |
| 86 | `rewrite_position` | `rewritePosition` |
| 87 | `check_certificate` | `CertificateKernel.check` |
| 88 | `check_certificate_list` | `Certificate.check` |

### 2.13 閉じた評価（5 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 89 | `eval_term` | `Term.observe` |
| 90 | `eval_pred` | `Pred.evalClosed` |
| 91 | `closed_true` | `Pred.closedTrue` |
| 92 | `same_closed_observation` | `sameClosedObservation` |
| 93 | `eval_pred_with` | `Pred.evalWith` |

### 2.14 登録済みの論理補題（5 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 94 | `candidates` | `BuiltinSchema.candidates` |
| 95 | `field_relation` | `fieldRelation` |
| 96 | `field_candidates` | `fieldCandidates` |
| 97 | `measured_candidates` | `measuredCandidates` |
| 98 | `check_raw` | `PreparedLeaf.checkRaw` |

### 2.15 探索・算術・実現・入口（5 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 99 | `search` | Lean に無い（Lean は探索を持たず、証明書を検査する） |
| 100 | `close_branch` | Lean に無い（Lean の算術の接続は `LinearStep.check`・`Refutation` の構成で表され、探索の関数を持たない） |
| 101 | `realize` | Lean に無い（反例の実現は処理系の決定（J-R20-2 の案 B）） |
| 102 | `decide` | `LogicCertificate.result`（`ProofContract.checkAccounted`） |
| 103 | `decide_recorded` | Lean に無い（操作の記録を取る版は R50 の比較のための処理系の入口） |

### 2.16 葉の問い合わせの写し（4 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 104 | `carrier_facts` | `Ty.carrierFacts` |
| 105 | `assume` | `Ty.assume` |
| 106 | `leaf_query` | `assumptions` |
| 107 | `function_limit` | Lean に無い（Lean は `FunDecl.proofSteps` を `limit` として受け取る。Rust は `ProofSteps` を `StepLimit` に写す） |

## 3. 変更した既存の項目（4 行）

第20節の「変更」の欄の 4 行である。これらは新規の型と関数ではないので、第1節・第2節の行数には含めない。

| # | Rust | Lean の宣言 / Lean に無い（理由） | 変更の内容 |
|---:|---|---|---|
| 1 | `SortCtx` | Lean に無い（Lean の `Ctx` と `Pred.Sorted` が文脈の sort を読む。`ArgSlot` に当たる名前は Lean に無い） | 既定の実装を持つ `arg_slot` を足す。署名は変えない |
| 2 | `Term` | `Term` | `Clone`・`PartialEq`・`Eq`・`PartialOrd`・`Ord`・`Hash`・`Debug`・`Drop` を導出から手書きへ変える。結果と `{:?}` の書式は変えない |
| 3 | `Pred::ConstructorIs` | `Pred.constructorIs` | `constructor` の欄を `BindingId` から `ConName` へ変える |
| 4 | `Term::DataValue` | `Term.dataValue` | `constructor` の欄を `BindingId` から `ConName` へ変える |

振る舞いを変える既存の関数は二つある。`Term::sort` と非公開の `check_references` の `ArgSlot` の腕が `arg_slot` を読む（署名の第1.2節）。どちらも署名は変えない。`check_references` は非公開なので第2節の行には無い。

## 4. 定数（3 行）

| # | Rust | Lean の宣言 / Lean に無い（理由） |
|---:|---|---|
| 1 | `STEPS_VERSION` | `StepAccounting.version` |
| 2 | `STORAGE_BITS` | `CoefficientModel.storageBits`（`ProofContract.coefficientBits`） |
| 3 | `DEFAULT_PROOF_STEPS` | Lean に無い（Lean は既定値を持たない。仮の値（D44）） |

第20節の「既存のファイルの一行の宣言」の 3 は、`lib.rs` の `pub mod proof;`、`typeck/mod.rs` の `pub mod refine_query;`、`typeck/tests.rs` の `mod refine_query;` である。モジュールの宣言であり、Lean の宣言に対応しないので、型と関数の行には含めない。

## 5. Rust が Lean より狭い点（R50 へ送る）

R50 が Rust と Lean の受理を比べるとき、Rust が Lean より狭い（Lean が受理する証明書、又は Lean が証明できる問い合わせを、Rust が受理しない、又は証明しない）点をここにまとめる。R50 はこれらを既知の差として扱い、受理の不一致として数えない。

### 5.1 係数の表現外（`CoefficientRepresentation`）

Rust の係数と線形式は `i128`（符号付き 128 ビット）で持つ。Lean の `Linear`・`NNF`・`Certificate` の係数は数学の `Int` で、幅を持たない。

- 保存する値の幅は同じである。`coefficient::store` と `WideInt::to_i128` は `i128` の外を `ProofStop::CoefficientRepresentation` にし、Lean の `CoefficientModel.save 128` も `CoefficientRepresented 128` の外を `none` にする。`ProofContract.storeCoefficient` はその `none` を `ProofStop.coefficientRepresentation` にする。
- 差は保存の前の中間の値に出る。`linearize`・`normalizeBound`・`keyCoefficients` の途中の和・積が `i128` を超えると、Lean が `some` を返す入力でも Rust は `Unknown(CoefficientRepresentation)` になる（RV-R20.B の所見）。
- Fourier–Motzkin の結合の乗数と積も同じである。RV-R20.F の所見1の処置の後の入力 `(2^70+1)·x + y ≤ 0 ∧ −(2^70−1)·x + y ≤ −1` は解 `x = 0, y = −1` を持ち、最初の結合の積 `(2^70+1)(2^70−1) = 2^140 − 1` が保存幅を超えるので Rust は表現外で止まる。Lean は数学の `Int` で同じ結合を閉じられる。丸めを先に試す処置の後も、どの消去の経路も保存幅に収まらないときだけ表現外を返す。
- 閉じた評価では、位置（列・対応・集合・data の欄）の中の `i128` を超える整数を `None`（評価不能）にする。Lean の `Term.observe` はその値を `some` で返す（RV-R20.C の所見9・11）。`eval_term` の `ClosedValue::Integer` が `WideInt` を持つのはこのためである。

### 5.2 `split` の `cut = i128::MAX` の途中のあふれ

`kernel::refute` の `split` は右の事実を `coefficient::binary(Binary::Add, cut, 1)` と `coefficient::neg` の二段で作る。`cut = i128::MAX` のとき `cut + 1 = 2^127` が `i128` の外になるので、保存する値 `−(cut+1) = i128::MIN` が収まっても Rust は `Unknown(CoefficientRepresentation)` で止まる。Lean の `CertificateKernel.split` は数学の `Int` で `−(cut+1)` を作るので止まらず、この入力の raw の検査は偽（拒否）になる。Rust は `Malformed` でなく表現外の unknown を返す。どちらも受理しないので健全性には関わらない（RV-R20.D の所見3）。

### 5.3 二つの入口と raw の範囲

Rust の検査器の二つの入口は、Lean の二つの入口に一対一に対応する。

- `proof::kernel::check_certificate` は `CertificateKernel.check` に対応する。前提を `Pred.ofConjuncts` してから `Pred.conjuncts` で分けて渡す。
- `proof::kernel::check_certificate_list` は `Certificate.check` に対応する。前提の列をそのまま受ける。

R50 は、比べる Lean の入口と同じ Rust の入口を使う。`legacySix` のような `Certificate.check` の例を `CertificateKernel.check` の入口で比べると、前提の形が変わって結果が食い違う。

Rust の検査器は raw の検査だけを行う（J-R20-8）。Lean の `Certificate.checkIn` に当たる上層（全ての鍵の整数 sort と宣言、途中の等号の適格性、置換の後の述語、`FieldRef.Declared` の名目型）は実装しない。Rust の `decide` は入口で `Pred.Sorted` に当たる sort の条件を `QueryError::IllSorted` として確かめる。Lean の `LogicCertificate.result` はこの条件を検査しないので、`result` とだけ比べると Rust が狭く見える。R50 は `LeCertificate.check`（`p.Sorted Γ`）と `decide` を比べ、raw の証明書は `CertificateKernel.check`・`Certificate.check` と比べる。

### 5.4 木に限る証明書

Rust の `CertificateTree` は証明書・反証・等号の三つの配列と根で持ち、木に限る（J-R20-10）。子の番号は親より小さく、各節は一度だけ参照され、根から全ての節に届き、配列をまたぐ参照は相手の配列の範囲内にある。共有した節、届かない節、番号の順序を満たさない節、配列をまたぐ範囲外は `Malformation` で断る。Lean の `Certificate` は帰納型の木なので共有を表せないが、R50 の交換の形が DAG や節の番号を持たない形なら、Rust は受理しない。R50 は木に展開し、子の番号を親より小さく振る。受理する木の内容は Lean の木と一対一に対応し、節の数は Lean の木の節の数と一致する。

### 5.5 一覧に入れないもの

- 既定の上限の内で探索が閉じない形（`Character` の等号の推移など）は、証明書が検査器と Lean の両方で受理される形であり、Rust の受理の集合が Lean より狭いのではない。使用数の問題として .43 の付表と docs/todo の TODO-334 に送る（RV-R20.F の判断）。
- 構成子の名前（J-R20-1 の案 B）は Lean の `ConName := String` と同じ情報の形にしたので、この一覧に入れない。
- `Malformation` の構成子は Rust だけの詳細である。Lean の raw の検査は理由を持たない `Bool` を返すので、R50 は受理・拒否の別だけを比べる。

### 5.6 内部の不具合の分類（`Malformation::Internal`）

`Malformation::Internal` は Lean に無い（処理系の不具合の分類）。入口・探索・実現の内部の不具合（`ProofStop::Malformed`）を表し、`decide` は `Rejected(Internal)` として返す。Lean の `classify` は `.stopped .malformed` を `.rejected` へ写すので、受理・拒否の別は Lean と一致する。Lean は raw の検査の失敗の理由を持たないので、R50 はこの構成子を比べない。

### 5.7 スナップショットのスロットの中の sort を持たない変数

Lean は、変数を参照できること（`Ctx.Readable`。文脈にあり、型が `Ordinary`）と、項が sort を持つこと（`Term.HasSort`）を分ける。`listValue` などのスナップショットの `Shape` は外側の sort を決めるが、各スロット内の項に sort は要求しない（`formal/Benitoite/Release/Refinement/Context.lean`）。したがって Lean は、通常の関数型のような「`Ordinary` だが `Ty.sort? = none`」の変数もスロットの中で参照でき、`f : 通常の関数型`、`p := Eq(Measure(ListLength, ListValue([Some(Var(f))])), Integer(1))` の `[p] ⊢ p` を受理する。

Rust の `check_references` はスロット内まで走査し、変数ごとに `SortCtx` から sort を引く。`VarSorts` は「参照できるが sort を持たない」を表せず、`leaf_query` も `sort_of_ty` が `Some` の変数だけを表に登録する。そのため Rust はこの形を `QueryError::IllSorted`（`UnboundVar`）で断る。この差は `Term.Source`／`Pred.Source` の範囲の外の形に限られ、受理を広げずに保守的に断る側の差である。

R50 は差分照合の入力で、スナップショットのスロットに sort を持たない変数を置く形を比べない。比べる入力は `Term.Source`／`Pred.Source` の範囲に限る。第2.9節の `check_sorts` の対応も、この入力条件の下で読む。この差を受理の不一致として数えない理由は、比べる入力に現れないことである。

## 6. 数え方と集計

### 6.1 行の数

| 区分 | この表の行 | 署名の第20節 | 一致 |
|---|---:|---:|---|
| 型（新規） | 51 | 51 | 一致 |
| 構成子（新規） | 1 | 1 | 一致 |
| 公開の関数（新規） | 107 | 107（101 から直した） | 一致 |
| 変更した既存の項目 | 4 | 4 | 一致 |
| 定数 | 3 | 3 | 一致 |

型の 51 は、署名の第20節の内訳（steps 11・固定幅 3・構成子の名前 1・証明書 12・問い合わせと上限 5・結果と理由 11・鍵と NNF 4・閉じた評価 1・探索と算術 2・写し 1）と一致する。R20.39 で `QueryShape::Leaf` を `Box` にしたことは型の数を変えない。構成子の 1 は `Malformation::Internal`（RV-R20.G の所見3 の処置）であり、型の数には数えない。署名の第20節の「構成子」の欄と一致する。

### 6.2 署名の第20節の関数の数の食い違い

署名の第20節は公開の関数を 101（再開1の 95 に `ConName` の 6 を足した数）としていたが、実装は 107 である。差の 6 の内訳は次のとおりである。

1. `KeyTable::is_empty` と `NnfArena::is_empty` の 2 は、2026-11-13 に `clippy::len_without_is_empty` を避けるために足した（R20.09・R20.05）。署名の第9.2節・第10.2節には入っているが、第20節の 101 はこの 2 を数えていなかった。
2. `ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` の 4 は R20.40 で足した。R20.40 の results.md のずれ 2 として取りまとめが受け入れた公開の読み出しである。RV-R20.G の処置で署名の第6〜8節のブロックに宣言を足した。

したがって 101 + 2 + 4 = 107 である。R20.40 の results.md は 101 + 4 = 105 としていたが、同じ 2 を数えていなかった。この表は実装の 107 を数え、署名の第20節の「公開の関数」の欄を 107 に直した。四つの `text` は人向けの報告のための本番の入口であり、テスト専用の差し込み口ではない。

### 6.3 行の過不足の確かめ方

`crates/benitoite/src/proof/`・`crates/benitoite/src/types/refine.rs`・`crates/benitoite/src/typeck/refine_query.rs` の `#[cfg(test)] mod tests` の外の `pub struct`・`pub enum`・`pub trait` と、トレイトの実装でない `pub fn` を数え、この表の行の集合と比べた。結果は型 51・関数 107 で、集合の差は無い。第1.6節の `Malformation::Internal` は構成子なので、型の集合の外に置いた（構成子 1）。R20.42 の時点のコマンドと出力は [results.md](results.md) に写した。RV-R20.G の処置の後の数の確かめは `r20/r20-g-fix/results.md` に写す。

## 7. Lean の宣言の確認

第1〜5節で使った Lean の宣言を、`<repo>/formal/Benitoite/` のソースで確かめた結果である。`grep` の当たりは 92 件で、下の表のファイルと行に一致した。ファイルの列は `<repo>/formal/Benitoite/` からの相対パスである。

| # | Lean の宣言 | ファイル | 行 |
|---:|---|---|---:|
| 1 | `ProofStop` | `Release/Refinement/StepAccounting.lean` | 6 |
| 2 | `StepAccounting.Phase` | `Release/Refinement/StepAccounting.lean` | 14 |
| 3 | `StepAccounting.Operation` | `Release/Refinement/StepAccounting.lean` | 19 |
| 4 | `StepAccounting.Cleanup` | `Release/Refinement/StepAccounting.lean` | 24 |
| 5 | `StepAccounting.Ticket` | `Release/Refinement/StepAccounting.lean` | 28 |
| 6 | `StepAccounting.Action` | `Release/Refinement/StepAccounting.lean` | 53 |
| 7 | `StepAccounting.StepState` | `Release/Refinement/StepAccounting.lean` | 30 |
| 8 | `StepAccounting.StepState.reserved` | `Release/Refinement/StepAccounting.lean` | 37 |
| 9 | `StepAccounting.StepState.remaining` | `Release/Refinement/StepAccounting.lean` | 38 |
| 10 | `StepAccounting.stepAction` | `Release/Refinement/StepAccounting.lean` | 60 |
| 11 | `StepAccounting.runActions` | `Release/Refinement/StepAccounting.lean` | 142 |
| 12 | `StepAccounting.execute` | `Release/Refinement/StepAccounting.lean` | 174 |
| 13 | `StepAccounting.initial` | `Release/Refinement/StepAccounting.lean` | 42 |
| 14 | `StepAccounting.version` | `Release/Refinement/StepAccounting.lean` | 12 |
| 15 | `AccountingWork.rollback` | `Release/Refinement/AccountingWork.lean` | 165 |
| 16 | `CoefficientModel.Binary` | `Release/Refinement/CoefficientModel.lean` | 24 |
| 17 | `CoefficientModel.temporaryProduct` | `Release/Refinement/CoefficientModel.lean` | 61 |
| 18 | `CoefficientModel.decimalAligned` | `Release/Refinement/CoefficientModel.lean` | 73 |
| 19 | `CoefficientModel.binary` | `Release/Refinement/CoefficientModel.lean` | 32 |
| 20 | `CoefficientModel.neg` | `Release/Refinement/CoefficientModel.lean` | 48 |
| 21 | `CoefficientModel.save` | `Release/Refinement/CoefficientModel.lean` | 16 |
| 22 | `CoefficientModel.storageBits` | `Release/Refinement/CoefficientModel.lean` | 14 |
| 23 | `CoefficientRepresented` | `Release/Refinement/CoefficientModel.lean` | 6 |
| 24 | `ProofContract.storeCoefficient` | `Release/Refinement/ProofContract.lean` | 32 |
| 25 | `ProofContract.checkAccounted` | `Release/Refinement/ProofContract.lean` | 87 |
| 26 | `ProofContract.coefficientBits` | `Release/Refinement/ProofContract.lean` | 68 |
| 27 | `ProofStop.coefficientRepresentation` | `Release/Refinement/StepAccounting.lean` | 7 |
| 28 | `ProofContract.Accepted` | `Release/Refinement/ProofContract.lean` | 71 |
| 29 | `ConName` | `Release/Types.lean` | 20 |
| 30 | `Ctx` | `Release/Refinement/Context.lean` | 11 |
| 31 | `Term` | `Release/Refinement/TermSyntax.lean` | 10 |
| 32 | `Pred` | `Release/Refinement/TermSyntax.lean` | 35 |
| 33 | `Linear` | `Release/Refinement/LinearSyntax.lean` | 6 |
| 34 | `LinearStep` | `Release/Refinement/LinearCombination.lean` | 6 |
| 35 | `EqualityMode` | `Release/Refinement/EqualityMode.lean` | 4 |
| 36 | `EqProof` | `Release/Refinement/EqProofSyntax.lean` | 8 |
| 37 | `BuiltinLemma` | `Release/Refinement/PreparedLeafSyntax.lean` | 6 |
| 38 | `PreparedLeaf` | `Release/Refinement/PreparedLeafSyntax.lean` | 14 |
| 39 | `Refutation` | `Release/Refinement/RefutationSyntax.lean` | 7 |
| 40 | `Certificate` | `Release/Refinement/CertificateData.lean` | 7 |
| 41 | `LogicQuery` | `Release/Refinement/Surface/CheckSubtyping.lean` | 15 |
| 42 | `Decision` | `Release/Refinement/Surface/CheckSubtyping.lean` | 28 |
| 43 | `Decision.isProved` | `Release/Refinement/Surface/CheckSubtyping.lean` | 34 |
| 44 | `LogicCertificate.result` | `Release/Refinement/Surface/CheckSubtyping.lean` | 49 |
| 45 | `LeCertificate.check` | `Release/Refinement/Surface/CheckSubtyping.lean` | 206 |
| 46 | `KeyTable` | `Release/Refinement/CertificateSyntax.lean` | 7 |
| 47 | `keyIndex` | `Release/Refinement/CertificateSyntax.lean` | 10 |
| 48 | `NNF` | `Release/Refinement/CertificateSyntax.lean` | 29 |
| 49 | `Observation` | `Release/Refinement/Observation.lean` | 7 |
| 50 | `termEq` | `Release/Refinement/TermStructuralEq.lean` | 10 |
| 51 | `predEq` | `Release/Refinement/TermStructuralEq.lean` | 52 |
| 52 | `Pred.conjuncts` | `Release/Refinement/Conjunction.lean` | 6 |
| 53 | `Pred.ofConjuncts` | `Release/Refinement/Conjunction.lean` | 11 |
| 54 | `Term.linearKeys` | `Release/Refinement/CertificateData.lean` | 17 |
| 55 | `Pred.linearKeys` | `Release/Refinement/CertificateData.lean` | 23 |
| 56 | `Certificate.keys` | `Release/Refinement/CertificateData.lean` | 43 |
| 57 | `Refutation.keys` | `Release/Refinement/CertificateData.lean` | 29 |
| 58 | `Pred.open` | `Release/Refinement/TermSyntax.lean` | 154 |
| 59 | `Pred.Sorted` | `Release/Refinement/Context.lean` | 105 |
| 60 | `Term.dataValue` | `Release/Refinement/TermSyntax.lean` | 24 |
| 61 | `Pred.constructorIs` | `Release/Refinement/TermSyntax.lean` | 45 |
| 62 | `linearize` | `Release/Refinement/Linearization.lean` | 43 |
| 63 | `keyCoefficients` | `Release/Refinement/Linearization.lean` | 23 |
| 64 | `normalize` | `Release/Refinement/LogicNormalization.lean` | 15 |
| 65 | `normalizeBound` | `Release/Refinement/LogicNormalization.lean` | 11 |
| 66 | `Linear.toPred` | `Release/Refinement/LinearSyntax.lean` | 22 |
| 67 | `NNF.toPred` | `Release/Refinement/CertificateSyntax.lean` | 36 |
| 68 | `LinearStep.check` | `Release/Refinement/LinearCombination.lean` | 54 |
| 69 | `linearCombination` | `Release/Refinement/LinearCombination.lean` | 15 |
| 70 | `CertificateKernel.refute` | `Release/Refinement/RefutationSyntax.lean` | 65 |
| 71 | `EqProof.checkRaw` | `Release/Refinement/EqProofSyntax.lean` | 19 |
| 72 | `rewritePosition` | `Release/Refinement/EqCertificate.lean` | 81 |
| 73 | `CertificateKernel.check` | `Release/Refinement/CertificateKernel.lean` | 108 |
| 74 | `CertificateKernel.split` | `Release/Refinement/RefutationSyntax.lean` | 39 |
| 75 | `Certificate.checkIn` | `Release/Refinement/Certificate.lean` | 68 |
| 76 | `FieldRef.Declared` | `Release/Refinement/Declared.lean` | 38 |
| 77 | `ProofResult` | `Release/Refinement/ProofContract.lean` | 24 |
| 78 | `Certificate.check` | `Release/Refinement/CertificateKernel.lean` | 9 |
| 79 | `Term.observe` | `Release/Refinement/Observation.lean` | 119 |
| 80 | `Pred.evalClosed` | `Release/Refinement/ClosedEvaluation.lean` | 141 |
| 81 | `Pred.closedTrue` | `Release/Refinement/ClosedEvaluation.lean` | 145 |
| 82 | `sameClosedObservation` | `Release/Refinement/BuiltinSchema.lean` | 161 |
| 83 | `Pred.evalWith` | `Release/Refinement/ClosedEvaluation.lean` | 129 |
| 84 | `BuiltinSchema.candidates` | `Release/Refinement/BuiltinSchema.lean` | 185 |
| 85 | `fieldRelation` | `Release/Refinement/FieldRelationSyntax.lean` | 22 |
| 86 | `fieldCandidates` | `Release/Refinement/BuiltinSchema.lean` | 102 |
| 87 | `measuredCandidates` | `Release/Refinement/BuiltinSchema.lean` | 179 |
| 88 | `PreparedLeaf.checkRaw` | `Release/Refinement/BuiltinLogic.lean` | 237 |
| 89 | `Ty.carrierFacts` | `Release/Refinement/Context.lean` | 156 |
| 90 | `Ty.assume` | `Release/Refinement/Context.lean` | 179 |
| 91 | `assumptions` | `Release/Refinement/Le.lean` | 21 |
| 92 | `FunDecl.proofSteps` | `Release/Refinement/Surface/Syntax.lean` | 285 |

Lean の組込みの型（`Int`・`Nat`・`Bool`・`Option`・`List`・`String`）は、対応先の宣言名ではなく理由の説明に使った語であり、この表の確認の対象にしていない。
