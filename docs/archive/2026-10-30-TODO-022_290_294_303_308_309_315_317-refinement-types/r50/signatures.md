# R50 の完全署名と交換の形式

以下を起動時の指定案とする。C1〜C19 は署名と形式の19項目である。現行の型や reader を引用した箇所は基準のソースで確認した。追加する Rust API、区間 v2、実行計画・結果 v1 と、複数の入口での条項の合成は未実装であり、群 A で形を確認し、対応する J50 の決定を各切替に反映する。

## 1. 証明書

### C1 Lean の問い合わせの収集と再検査

照会は、C17 が選んだ入力を通常と同じ表から準備し、収集専用の走査で集める。証明書が要るのに無い箇所では、照会を記録し、その義務を保留した候補の文脈で後続へ進む。通常・開いた範囲の両方で、同じ本体の後続と、残りの本体・定義・実装を一回の走査で辿る。候補と保留への依存を記録し、証明書以外の形成・型付けの失敗を保留へ置き換えない。後続の問い合わせが保留の採否に依存するときは、応答を読んで文脈を計算し直す。新しい鍵または変更された照会の内容が確認できた場合に限り、追加の応答を求める。

利用者のプログラムの閉包に含まれる標準本体では、先の走査結果が保留であり、保留した各鍵の義務が一つの枝の追加事実で、拒否・打ち切り・照会の不整合がない場合に、保留を仮定せず同じ候補を再検査する。再検査が検査済みで照会の失敗がなく、先に供給した各証明書が同じ鍵・前提列・目標・sort・上限で検証できた場合に、再検査の結果を採る。仮定しなかった枝の照会は、元の照会とともに観測の `status="unused"`、`reason="branch fact not assumed in checked replay"`、`obligation="branchFact"` で残す。元の照会の符号化に失敗した場合は C2 に従って比較を失敗にする。これらの観測は応答を求める照会や、後続の再計算で照合する照会に含めない。再検査の条件を満たさない場合は先の走査の結果を使う。

最終の受理は、収集に使った保留を含めず、C3 の証明書の表と比較用の上限を渡した未変更の `CheckAccept.checkProgramAccepted` の判定から得る。実入口とその下の型付けの定義、主定理の言明を変えない。 2026-11-23 に構成値の欄の解釈を対応する引数の解釈に揃えると設計者が決定したため、R50-L.07c ではこの制約の例外として、実入口の下の型付けの定義を `.checkAt` と `factsEntailedAt` に切り替えた。実入口が使った候補を記録する関数を別に置く場合は、同じ入力・表・上限に対する判定の射影が実入口に一致することを示す。収集の表示を変えても、同じ証明書表を与えた実入口の受理が変わらないことを試験で確かめる。表示が実際の照会・判定と食い違えば比較の失敗として別に記録する。

<a id="c2-観測される成功した問い合わせ"></a>

### C2 問い合わせの形式と採否

文書は `{version:1,basis,round,queryRows}`。 `basis={key,entry,corpusSha256,builtinsSha256,stdlibSha256,proofSteps,proofMultiplier}` の `key` は C16 の入力全体の鍵（`kind=program,name=null`）。 `entry={mode,target,variant}` は未変換のプログラム、またはバッチの定義・実装と変換の区分を識別する。ハッシュは初回の三文書の実バイトから取り、証明書表の差し替えは別の成果物とする。`proofSteps` は本番の継承値と由来、`proofMultiplier` は C14 の比較用倍率である。 `round` は Rust の応答の番号に対応し、最初の照会は1とする。

各行は `{path,index,premises,goal,sorts,candidate,priority,dependsOn,productionLimit,comparisonLimit}`。`path:u32[]` と `index:u32` の組は実入口の鍵である。比較の文書では `candidate={bindingMode,closeValues,operatorRelations}` も照会と応答の識別に含める。`priority` は実入口の候補順、`dependsOn` は走査で保留した先行照会の `{path,index,candidate}` の列。前提 `premises:Pred[]` は順序付き、`goal:Pred` は照会が求める述語、`sorts` は値スロット順の列である。項・述語・sort は `RefinedJson.lean` の形を使い、宣言・構成子・欄の同一性は入力束の表を参照する。必要な内容を確定できない場合は鍵・段・不足欄・理由を残す。

`productionLimit` は元の Header の明示値を優先した本番の照会ごとの上限。比較では `comparisonLimit = min(productionLimit × proofMultiplier, u64::MAX)` とし、倍率は暫定10とする。上限に丸めた場合は元の値と結果を記録する。Lean の分解では前提数やゴールが変わり、同じ本番上限だと論理上の受理差と操作数の差を区別できない。10倍は一桁の余裕を置いてその差を測る試行値であり、妥当性を F-LOCAL の数と例から見直す。照会・Rust の応答・Lean の証明書再生と実入口に同じ比較用値を適用する。比較用の準備で継承値と明示値を一度だけ変換し、元の corpus と通常の Rust 検査は元の値を使う。本番の全体の操作上限と E0519 の契約も維持する。

同じ入力・入口・候補の同じ鍵で内容が異なれば、同じ走査内の衝突として失敗にする。別の回でも変更を先行の答えに結び付けられない場合は内容の不一致として失敗にする。先行の答えで次の走査の保留に依存する照会が変わった場合は、旧の応答を無効にし、変わった照会と原因を記録する。候補をまたぐ同じ鍵で内容が異なる場合は各候補の照会を保持し、C3 の選択へ渡す。前提順・ゴール・sort・上限が一致する照会は同じ証明を再利用できるが、候補別の採否は残す。

値スロットの番号（2026-11-23、R50-L.07a のレビューの処置で確定）: `encodedQuery` は、宣言を照合できる構成値のリスト欄を長さで読む場合、または元の述語が sort のないスロットを参照する場合に、整数比較の射影を簡約する。省略の判定は簡約後に行う。前提とゴールのどちらからも参照されない sort なしの値スロットは照会から省き、残ったスロットの順に `premises`・`goal`・`sorts` の番号を付け直す。省いた元の番号と件数は、比較報告の `proofExchange.observations[].omittedSortSlots`（`indices`・`count`）に記録する。簡約の後も参照されるスロットの sort が得られない照会は `missing sort for value slot N` として比較を失敗にする。R50.09 は付け直した番号で解き、Rust が返す証明書の番号も付け直した番号である。R50-L.07b は証明書表へ渡す前に元のスロットの番号へ戻し、簡約前の文脈とゴールでも再検査する。

### 分岐する判断

J50-12 の比較専用機能 `formal-exchange` は既定で無効とし、R50.09 の応答の受け口に使う。R50.09a の観測はテスト構成の試行である。R50.09c で使い道を監査し、残す四条件を満たさない差し込み口と専用試験を戻す。実際に採用した葉とその来歴を調べる対照であり、案 B の照会・応答や鍵の生成には使わない。明示 `return` のように照会が対応する場合にも、前提と来歴の差を診断に残す。案 A のために残っていた枝・合流・実引数列・record の来歴の追加と、観測付きの公開三入口は作業の割り当てから外す。C19 のハンドラ観測は R50.08b の局所接続で扱う。

### C3 応答と証明書の表

R50.09 の受け口は比較用機能で有効にする `answer_proof_queries CORPUS BUILTINS STDLIB QUERIES RESPONSES`。入力束の宣言・構成子・欄と C2 を読み、順序付き前提・ゴール・スロットを `LogicQuery`、比較用上限を `StepLimit` に写し、`decide_recorded` を呼ぶ。R50.21 はこの変換と応答を Rust のライブラリ内で共有する。未対応の構成子・sort には `unsupported` と理由を返す。形式や入力束が不正なら非ゼロで理由を出す。

応答は `{version:1,basis,round,queriesSha256,responses}`。各行は `{path,index,candidate,status,reason,usedOperations,certificate,actions}`。 `status=proved|unproved|unsupported|stopped`。 `proved` は証明書と全操作を持ち `reason=null`、ほかは具体的な理由と `certificate=null,actions=[]` を持つ。`usedOperations` は解き手の計数器の値で、起動前に断ったときは null。照会と応答の鍵集合、版・束・回と照会の実バイトの SHA-256 を双方向に照合する。本番上限を超えた件数と例を記録し、比較用上限も超えたら `comparisonStepsExhausted` を報告する。比較の完了と P1 候補の判定は C17 に従う。上限到達で計数器の値が止まる場合も、次の操作が上限で拒まれた理由を保存する。係数の表現外は別の理由である。

Lean は `proved` の全行を該当の C2 の前提・ゴール・比較用上限に対して `checkAccounted` で検査する。採用しない候補への答えも検査する。拒否または打切りの行は `rejectedCertificates` とし、一件でもあれば別の候補で実入口が受理しても比較は失敗とする。検査を通った行から corpus の表 `logicCertificates:[{path,index,certificate,actions}]` を作る。初回の表は空配列。候補をまたいで同鍵の内容が違うときは、各回の候補順で、対応する照会を解けた候補の表を一つずつ組み、元の実入口で検査する。全ての候補で同じ文脈の鍵（一つの候補にだけ現れる鍵を含む）は、最初の有効な答えを全ての表に共通に入れ、文脈が異なる鍵だけを候補ごとに入れる（2026-11-23、R50-L.07b のレビューの処置）。既に得た答えで別の表を試すことは応答回数に数えない。表の試行は走査で得た候補順に限り、鍵ごとの組合せは列挙しない。候補間の同鍵は、実入口が受理する表が得られればその採否と件数を保存する。全候補を検査できなければ、その入力と理由を失敗の記録に残す。

先行の答えによって照会が変わった場合は、古い証明書を新しい前提で再利用せず、保留に依存した箇所を走査し直す。実入口で受理したときも、実際に使った行を再計算した前提・ゴール・sort・上限と照合する。未使用の正しい証明書、検査で断られた証明書、選んだ経路の未解決照会を区別する。照会が変わったときだけ次の応答を求める。必要な照会の未対応、進展なし、繰り返し、同じ候補での衝突、応答回数・時間の超過は比較の失敗であり、Rust 受理なら P1 候補とする。比較用上限の超過は C17 の完了条件に従う。 [検査](checks.md#分割と合わせ方)

**C3 の応答と採否。** C3 の応答文書の `status` は `proved|unproved|unsupported|stopped` のままとする。`declined` は Lean の走査の内部状態である。答えが証明書にならない場合、または標準の固定証明書を別候補の異なる問いに適用しない場合に、内部の検査も証明できなければ付ける。必須の義務はその候補を失敗にし、観測で `status="required"`、`reason="required query was not proved"` と表示する。この行を新しい照会として発行しない。任意の義務は証明できない場合に取る分岐に進む。応答の状態と理由は後述の `responses` に保持する。応答を再走査する際の扱いは、2026-11-23 に R50-L.07b のレビューの処置で確定した。

**標準本体の束の例外（2026-11-23）**

束 1・4 の優先度 0 の照会で 40,960 操作の探索が `stopped` になった 23 件に限り、同じ照会を 250,000 操作の上限で別に解く。元の応答と別試行の全操作数をそれぞれ記録し、元の応答の状態を保持する。別試行で得た証明書と C4 の手順で取り出した検査の操作列は、元の 40,960 操作の上限で Lean が再生する。簡約した文脈と簡約前の文脈の両方で検査に通った証明書を、標準本体の束の受理に数える。利用者のプログラムの比較には、C3 の全操作の計上を適用する。 [再試行の台本](../../../../formal/tests/standard_bundle_retry.py)

利用者のプログラムの閉包に含まれる標準本体の検査には、カタログの正規名に対応する固定の証明書と 40,960 操作の上限を使う。準備時に閉包内での定義位置を求め、固定の証明書の鍵をその位置に移す。利用者の証明書と同じ鍵になれば準備を拒否する。比較時も標準本体の上限は 40,960 とし、比較の倍率は利用者の定義にだけ適用する。利用者の定義の照会・応答と操作数は C3 の通常の手順で検査する。

照会の収集では、優先番号 0 の候補が検査済みで照会に不整合がなく、同じ鍵の観測が一つで固定の証明書がそこで成立した場合に、別候補への適用を同じ前提列と目標の照会に限る。適用する証明書は別候補の値の文脈と上限で独立に検査する。問いが異なる場合は内部の証明を試し、成立しなければ `declined` とする。優先番号 0 で適用先を確定できない鍵は、各候補で固定表を使って検査する。

### C4 証明書・操作列の構成子

`tests/desugar_export/refined.rs` の `RefinementScope` から項・述語の符号化を使う。Rust の `CertificateTree::root/certificate` と同ファイルの反証・等号のアクセサを使って三つの配列を辿る。対応する構成子と JSON のペイロードは Lean の型の欄名を正とし、下記の列を全場合とする。引数なしは Lean の導出する文字列を使う。番号や正規化済み制約を処理系の配列の番地として JSON に出さない。

| 型 | タグと欄 |
|---|---|
| `RefinedJson.WireCertificate`（七構成子。内部の `CertificateData.Certificate.projected` と `conjunction` は交換しない） | `use(index)`, `leaf(value)`, `substitute(predicate,left,right,eq,proof,mode)`, `consume(next)`, `cases(left,right)`, `discard(next)`, `refute(proof)` |
| `EqProofSyntax.EqProof` | `refl`, `symm(proof)`, `trans(middle,left,right)`, `add(left,right)`, `neg(proof)`, `scale(coefficient,proof)`, `hyp(index)`, `field(proof)`, `measure(proof)` |
| `RefutationSyntax.Refutation` | `consume(next)`, `cases(left,right)`, `derive(step,next)`, `closeLinear(index)`, `closeAtom(positive,negative)`, `split(key,cut,left,right)`, `discardTodo(next)`, `discardFact(index,next)`, `builtin(leaf,next)` |
| `LinearCombination.LinearStep`・`LinearSyntax.Linear` | `combine(terms,expected)`, `round(source,divisor,expected)`。 `terms` は `[index,multiplier]` の列、`expected={coefficients,bound}`。係数列は読者が再計算する鍵順を使う |
| `PreparedLeafSyntax.PreparedLeaf` | `{predicate,lemma,arguments,references}`。 `BuiltinLemma` は `closed,lengthNonnegative,measureNonnegative,booleanApart,compareComplement,charactersSubset,constructorApart,sameObservation,scalarOrder,characterCodeRange,characterCompare,floatCompareClass,fieldAtom(sort,constructors),measured,valueBindingRefl(sort,constructors),valueSlotTransfer(sort,constructors,index,source),listValueLength` |
| `EqualityMode` | `structural` または `integer` |
| `StepAccounting.Action` | `work(phase,op)`、`create(cleanup)`、`destroy(ticket)`。ticket は `[id,cleanup]`。phase/op/cleanup の全構成子は `StepAccounting.lean` の文字列。Rust は `Work {phase,op}, Create(Cleanup), Destroy {id:u64,cleanup}` |

{} への変換や無いキーの 0 補完を用いない。証明書・操作の未知構成子、根欠落、枝の欠落・係数順不一致・有効な上限を超えた操作列を入力の失敗とする。 `proof-steps-v1` と `StepAccounting.replay` の検査を保つ。`checkAccounted` は証明書を検査し操作を再生する。計上漏れは `decide_recorded` の計数器の消費と、応答に記録した操作列を同じ規則で計上し直した消費を照合して調べる。Lean の `StepAccounting.replay` の結果とも比較する。列の一部を消し、再生だけでは発見できない欠けも計数器との不一致で検出できることを確かめる。record の射影の簡約を用いる証明書も、元の射影付きのゴールと元の前提に対して Rust の検査と Lean の再生を通す。手書きの証明では空の操作列も正当なので、空であることだけを理由に Lean の受理規則を変えない。初回の手書きの対象は閉じた葉、線形の反証、等号と枝、破損した鍵と操作。R50.07 の符号化を応答に用い、R50-L.07b が証明書必須の例と鍵・前提・操作列を壊した例を検査する。

束の例外では、別試行の全操作の計数器と操作列を照合した後、最初の `work(phase=checkCertificate, op)` から同じ段の作業と、その段で作られた ticket の作成・破棄を元の順に取り出す。採った `create` の順に 0 から付け直し、対応する `destroy` に同じ番号を使う。探索の段で作られた ticket の `destroy` は検査段の列に含めない。検査段の列の長さと元の照会の上限を照合し、Lean の `ProofAnswerData.replay` に渡す。これは検査の段の操作数であり、C3 の応答の `usedOperations` は別試行の計数器の値のまま記録する。

## 2. 型・宣言・外部

### C5 依存する関数の型と核のラムダ

型は `{"dependentFn":{"names":string[],"params":Ty[],"ret":Ty,"eff":Atom[]}}`、核のラムダは `{"dependentLam":{"signature":Ty,"body":Comp}}`。前者は `Exchange.Syntax.Ty.dependentFn` と `FormationTypes.formedTy`、後者は `Val.dependentLam` と `Convert` の対応を用いる。`names` と `params` の長さは一致させ、引数の型は前の束縛の下、結果・効果は全引数の下、外側の型・効果・範囲番号は各名前空間のまま読む。非依存の `{"fn":{…}}`／`lam` の契約は現行どおり。 `FnTy` と `ValKind` の公的な型を増やす案は A では採らず、生成ラムダが既存の式の型から依存列を復元できる条件を群 B で確認する。

corpus 19 の表層の `lam.params` と `partialCall.args[].hole.ty` は、先行する引数またはソース順の先行する穴の束縛の下で読む。`lam.ret` と `lam.eff` は全引数の束縛の下で読む。部分適用の結果型と潜在効果は、従来どおり全穴の束縛の下で読む。三種の注釈のいずれかがその束縛を参照する場合に `dependentFn` と `dependentLam` を使う。外側の値だけを指す注釈は外側の文脈へ戻して非依存の型と核の `lam` にする。現役の独立例を新版で作るときは、外側の値の番号を注釈の位置にある先行束縛の個数だけ増やす。

### C6 篩・別名・record・tester

`aliases:[{name,tparams,tparamKinds,valueParams,rangeParams,body}]`、`records:[{constructor,data,ntys,fields}]`、`testers:[{function,constructor}]` は corpus 19 の必須欄。 `valueParams/fields` は `[name,Ty]` の宣言順の配列である。 `refined:{base,predicate}` は `Exchange.Syntax.encodeTy`、`Term/Pred` は `RefinedJson.lean`。取得関数の `decl:{fields,data,ntys,args}` と `core.header.ret` を `Surface.accessorRet` とそろえる。型変数、値の項、効果、範囲で別の番号を持ち、捕捉しない。配列が空になるのは実宣言0件の入力だけである。

### C7 型パラメータ・data・標準表

`Header` の10欄は `tparams,tparamKinds,neffs,effParams,names,params,ret,eff,rangeParams,proofSteps`。 `proofSteps` は宣言の指定値（自然数）または明示の指定が無いとき `null` である。Lean の既定値と Rust の既定値が別の層に掛かる可能性を A で確認し、明示値・既定値・問い合わせごとの上限・Scope の上限を同一視しない。開始版の Lean の既定は 4,096（`CheckInput.defaultProofSteps`）。R50 の比較は C17 で実際の Rust の継承値を Lean へ渡し、同じ上限で判定する。標準の型検査で実際に使った `data_variances` を全件照合用の資料に書き、Lean の標準と結合先が同じ metadata を引く。

corpus と builtins／stdlib の両表の上位に `standardTable: {revision, profile, digest}` を持つ。入力固有の `standardRefs` は stdlib 表の同じ `group,name` の行に置く。関数は `{name,bodyKey}` とし、実装は `{name,bodyKeys:{implementation,cls,methods,supers}}` とする。実装の `name` は `impl:<番号>`、関数は `fn:<番号>` であり、標準鍵から宣言・型と本体を引く。メソッドと super は所有者の中で `[入力鍵,標準鍵]` の列を持つ。残る標準参照（型・構成子・定数・組込み・効果・生成取得・tester など）は種別付きの `[入力鍵,標準鍵]` の対応として持つ。型・効果・範囲の実引数、外部、証明書・必須判定・観測、入力固有の宣言は各入力に残す。

`Benitoite.Exchange.V19` に新版の欄の型を置く。stdlib 表の各行は `{group,name,functions,impls,standardRefs}` である。配列は空でも必須である。`standardRefs` の各要素は `{kind,keys:[入力鍵,標準鍵]}` であり、どちらの鍵も文字列である。例えば `{"kind":"data","keys":["data:2","Option"]}` と書く。

| 参照する宣言 | 鍵の所在 |
|---|---|
| 標準関数と標準実装 | `functions[].bodyKey` と `impls[].bodyKeys.implementation`。既存の核本体は `StandardModel.Body.key` のまま使う。例えば `%List.map.ordinary` と `%List.map.refined` は別の鍵である |
| 実装が所有する本体 | `bodyKeys.cls` はクラスの宣言鍵、`methods` は入力のメソッド鍵からメソッド本体への対応、`supers` は入力の親クラス鍵から辞書本体への対応である。例えば `Trait.Monoid.String.super.Semigroup` は `Trait.Monoid.String` が所有する辞書本体であり、クラスの鍵は `Trait.Semigroup` である |
| その他の標準参照 | `kind` は `class, method, data, constructor, opaque, constant, alias, accessor, tester, primitive, operation, effect` のいずれかである。`method` の参照先はクラスのメソッド宣言である。組込みの操作で用いる `operation` の鍵の綴りは、その操作を実装する `primitive` の鍵と同じである |

鍵は解決済みの宣言・登録行に割り当て、書き手はその対応を使う。既存の正規鍵は `StandardModel` と `CanonicalNames` の対応を使う。例えば起点発行の正規鍵は `Example.pathBases` である。追加の公開宣言の鍵には完全修飾した宣言名を使う。追加する内部定義・生成定義・実装およびそのメンバーの本体鍵は標準宣言の採取表で割り当てる。追加する内部定義には、旧標準本体が持つ `%` と区別する接頭辞 `stdlib:` を使う。数値の束縛 ID は入力の列だけに置く。宣言と解決先が一対一にならない場合は明示した対応を採取し、同じ署名から実体を選ばない。

標準の `header/dictParams`、実装の重複する `signature/methods/supers`、`prims/effects` の標準行、標準の `resources/opaqueNames/dataDecls` の内容、`statePure`、補足の標準行、標準の範囲・対象の欄はカタログから得る。 `summaries` は宣言から再計算する。正規化後の宣言と演算子表を元に、同じ `bodyKey` で `funName/funDicts/fnRef` の参照を写す。版・表の識別子・鍵の所属・一意性・全メンバーを照合する。公開と内部、通常と精密の鍵を署名から推定しない。[全件の静的な表](r50-l.06/redesign.md#2-全件の静的な標準表)

R40 の標準の本体は別の入力 `standard-bodies` へ出す。選ぶのは R40 の在庫を含む形式化対象の標準本体全件と、必要な生成取得・実装・内部補助である。 `CoreDef::origin` の `StdlibPublic` と `StdlibHelper` を拾い、`skipped_bodies` を読み出して不足を失敗とする。現行の `definitions_recorded` は `User` のみを出し、`named_stdlib_declarations` は標準を信頼する署名として出すため、この両方を使うだけでは本体を検査できない。

`export/exchange.rs` で既存の `definitions_recorded` とその利用者を保ち、本体を選ぶ入口を同じ変換で加える。

```rust
pub(super) fn standard_body_program_parts(
    program: &CheckedProgram,
    core: &c::CoreProgram,
    definitions: &BTreeSet<BindingId>,
    implementations: &BTreeSet<NodeId>,
) -> (Vec<Value>, Value, CoverageExport);
```

実装を選ぶ場合はメソッド・親辞書を組で出す。corpus に本体を置いた同じ名前/ID の行は信頼する stdlib sidecar の一覧から外し、名前・効果・変性等の宣言は残す。呼出し先の不足と重複はエラー。 `CheckInput.prepareParts` の defs/impls/trustedFuns/trustedImpls と照合し、被検査の本体が信頼行へ移らないようにする。全選択を一つの入力とした場合の所要が大きければ、依存する表と名前を保持して入力全体を module 群で分ける。利用者の各ファイルに標準の全本体を重複して添付しない。

### C8 外部の識別と宣言

新しく置く `tests/desugar_export/external.rs` の局所的な表を用いる。既存の `ExternalTypeSpec.id/ExternalSpec.id: u32` を各名前空間で保つ。型・関数の ID は相互に別の名前空間に属する。component は一つの検査で共有される `ComponentSource` の同一性を、宣言順で割り当てた `u32` へ写す。メモリアドレスを永続化せず、同じ読み込みの型と関数に同じ番号を割り当てる。resource の写しは Wasm 照合が認定した同じ component の WIT 資源の同一性を使う。表示名やファイル内容の一致だけから同一資源を推定しない。`external/check.rs::check_externals_counted` は `cache` の正準パスごとの `Arc<ComponentSource>` を共有する。資源型は局所の `resources` にだけ残り、`ExternalTypeSpec` に同一性の番号が無い。C10 を A で確認する。

```rust
pub(super) enum ExternalPosition { Argument(u32), Result }
pub(super) enum ExternalPathStep {
    Element,
    Key,
    Value,
    Field { constructor: String, index: u32 },
}
pub(super) enum ExternalMode { Borrow, Own }
pub(super) struct ExternalUse {
    pub position: ExternalPosition,
    pub path: Vec<ExternalPathStep>,
    pub mode: ExternalMode,
    pub type_id: u32,
}
pub(super) enum ExternalRow {
    Type { id: u32, component: u32, display_name: String, arity: u32, resource: u32 },
    Function { id: u32, component: u32, display_name: String, header: serde_json::Value,
               uses: Vec<ExternalUse> },
}
```

`Input.externals` は `Syntax.ExternalEntry` が導出したタグ `type(id,component,displayName,arity,resource)`、`function(id,component,displayName,header,uses)` の配列。use の各要素は `{position,path,mode,typeId}` であり、各構成子の欄は `Release.Refinement.Syntax` の `ExternalPosition/ExternalPathStep/ExternalMode/ExternalId` に従う。 `typeId` は `ScopeSyntax.ExternalId.mk(declaration)` の導出形 `{"mk":{"declaration":Nat}}` である。 `ExternalEntry.type.id` は裸の自然数。 `position` は `{"argument":{"index":Nat}}` または `"result"`、`path` は `"element"`、`"key"`、`"value"`、`{"field":{"constructor":string,"index":Nat}}` の列、`mode` は `"borrow"` または `"own"`。型の入れ子は `WitPlan` と製品の確定型の両方を突き合わせる。引数の位置と結果の位置、variant/record の構成子と欄、List と Map/Set の経路を列挙する。結果に borrow を置く形、同じ型名でも別宣言・成分・資源である形は `formedExternal` と `ExternalSignature.WF` の対応で照合する。

### C9 外部の参照と呼び出し

`{"external":{"id":Nat,"args":Ty[]}}`、`{"externalName":{"id":Nat,"tys":Ty[]}}`、`{"externalRef":{"id":Nat,"tys":Ty[]}}`、`{"externalCall":{"id":Nat,"tys":Ty[],"args":Val[]}}` は `Exchange.Syntax.encodeTy/encodeExpr/encodeVal/encodeComp` の形である。現行の製品が外部関数の値を断る場合も、その差を受理したことにせず、呼出しだけを書き出す。Lean の値の形の対照は別に置く。 `ExternalSignature` の effect の State と応答関係の前提を保ち、IO 事象や純粋関数へ写さない。


`Refinement.check` の比較では、型検査が元の名前のノードに残した型引数 `[T,U]` を保持する。Lean の交換は表層の `primName`、核の `prim:{name:"Refinement.check",tys:[T,U],effs:[],ranges:[]}` と `app` を用いる。 `RefinementCheck.signature/delta`、`PublicNames.checkAdmits`、`Capture.closeVal` の `.prim` の型引数の閉じ方を照らす。Rust の `ir::desugar::State::refinement_check` は `RefineCheckPlan.env` の実際の隠れた引数を持つため、核を写すときに、同じ局所で参照する一対一の型内観測であることを独立に検証する。等価と示せない計画を隠れた引数の単純削除で交換しない。型引数の束縛が出せない入力は P1 の処置候補とする。消去したケースは `SafeCheckErasure` の条件と結果を比べ、未消去の呼出しへ書き換えて差を隠さない。

### C10 外部の照合結果に足す欄

`external::ExternalTypeSpec` の完全な形は次のとおりである。

```rust
#[derive(Clone, Debug)]
pub struct ExternalTypeSpec {
    pub id: u32,
    pub component: Arc<ComponentSource>,
    pub instance: Option<String>,
    pub name: String,
    pub resource: u32,
}
```

checker は同一 component の資源型の等号で代表番号を登録する。代表番号は同じ成分のソース宣言順。同じ WIT 資源の二つの言語上の宣言は別の `id` を持ちうる。型の同一性と WIT の資源の同一性は別々に比較する。 `ExternalDecl` と `WitPlan` の構成子は維持する。A で等号の由来と例を確認し、公開 API の判断に含める。

## 3. 区間の必須欄

### C11 Rust の値と Lean reader

`Approx` の既存の `normal`、`returned`、`widths`、`returned_widths` を使い、フィールドの追加は要らない。 `Approx::json` の出力の既存7欄 `integer,boolean,other,widths,nonIntegerOther,mayFail,returnedInteger` に、必須の `returnedWidths` を加える。 `widths/returnedWidths` のキーは `Integer8,Integer16,Integer32,UnsignedInteger16,UnsignedInteger32,UnsignedInteger64`。Rust の元観測は `"bottom"` または `{"closed":[decimalString,decimalString]}`。区間 corpus と Lean 報告では型の全域を `"top"` へ正規化する。 `returnedInteger` は通常の Integer の早期 return で、`integer` は正常継続値である。

区間 corpus の新しい版案は v2（`surfaceVersion` は採用した C18 の corpus 版、`traversalVersion=1`）、区間解析の報告 `interval-report` は v2、`interval-source-observations`、観測の参照を持つ `interval-source-index`、それらを束ねる `formal-interval-inputs` と `formal-interval-run` も v2 とし A で読者を再照合する。構造が同じ `interval-source-summary/manifest/material` は v1 を維持し、束の SHA-256 で v2 の観測と組み合わせる。 `Interval.Exchange.Expected` の欄として `returnedInteger`・`returnedWidths` を読む。 `actualJson/expectedJson/differences`、親と独立入力の `FlowApprox` を照合し、早期 return の点区間と普通の Bottom を別に比較する。 `mayFail` は既存の片方向の性質に従う。値の一致だけで失敗の逆向きの保証を結論しない。

### C12 区間の報告と所有

`interval-corpus` のトップは `kind,version,surfaceVersion,traversalVersion,profile,inputs`。全プロファイルで型のある解析済み本体の正常・早期 return と6幅は必須で、未解析は既存の `notAnalyzed` と停止種別、評価は互いに排他的な `normal/returned/failed`、評価不能は評価の層だけに `excluded` と理由を持つ。元定義・別本体の対応、`bodyManifest`、`interval-source-manifest` の所有と元順、及び `budgetLedger` は保持する。 `source.rs::connect` と `formal_interval.py` が同じ入力の `name/definition/sourceKeys` を渡す。停止・未対応の近似は状態と理由から区別する。比較可能な入力の返却値は `Interval.ReportFlow.view` の旧 `.unknown` から生成できないので、L.08a/b が新しい解析で保持する返却値とその所属を先に用意する。読者の版と読取り箇所を A で全て突き合わせ、未解析を return の無い解析済みへ変換しない。

## 4. 全比較の台本と後段への形

区間の観測の行の種別（2026-11-24、R50.14 で確定。取りまとめの判断）: 観測の全ての行に `kind` を必須で置く。値は `whole`（検査全体の行）・`definition`（元の定義）・`separate`（別本体）のいずれか。交換の版は群 D で導入した版 2 のままとする（受け入れ前の同じ群の中で欄を足すため）。除外の行の必須欄（定義名・理由・本体の鍵）が欠けた入力は読者が拒否する。

### C13 台本の引数

```text
scripts/check-formal.sh
scripts/check-formal.sh prepare --plan PLAN --output ROOT
scripts/check-formal.sh run --plan PLAN --part ID --input BUNDLE --output ATTEMPT
scripts/check-formal.sh merge --plan PLAN --input BUNDLE --results DIRECTORY --output ROOT
scripts/check-formal.sh verify --plan PLAN --output ROOT
scripts/check-formal.sh pack-worker --plan PLAN --input BUNDLE --output PACK (--part ID | --stage STAGE)...
scripts/check-formal.sh run-worker --plan PLAN --input BUNDLE --output RESULTS --machine NAME --jobs N --part ID...
scripts/check-formal.sh collect --plan PLAN --output STORE [--source RESULTS]... [--attempt KEY=DIRECTORY --cause TEXT --fix TEXT]...
```

`pack-worker`・`run-worker`・`collect` は版 2 の計画（C14）だけを受ける。`run-worker` の `NAME` は操作者が渡す機械の名前（英小文字・数字・ハイフン。ふつうはホスト名）で、`run` も版 2 の計画では `--machine` を要する。`collect` の `KEY` はビルド以外の部分では部分の ID、ビルドでは `NAME/ID` とし、`--cause` と `--fix` を `--attempt` と同じ順で一つずつ渡す。

引数なしは plan の全実行と同じ工程を単機で行う。既存の三環境変数と出力先の隔離を維持する。分割入口は既存の三出力先の規約を引き継ぎ、`ROOT` と `ATTEMPT` はリポジトリ内の空の専用出力先とする。 `prepare` は元入力の書き出し・在庫の固定、`run` は定義済みの部分一つ、`merge` は重複・欠落・改変・不一致の拒否と集約、`verify` は同じ集約の読み戻しを行う。終了は 0（要求した工程の成功）、1（不一致、失敗、必要な未完）、2（使い方または入力/結果の形式の誤り）。各子プロセスの終了・signal・timeout は結果に生の値を残す。段選択は計画で割り当てた ID を用い、臨時の除外フラグは置かない。

### C14 実行計画と入力束

`PLAN` は版1（単機）か版2（複数機）の JSON。必須の欄は `version,profile,base,head,source,tools,config,artifacts,units` で、版2は `distributed:true` を加える。版1の担当の割り当て（`workers`）を持つ計画は断る。 `profile` は `full` または `local`。 `local` は F-LOCAL 専用であり全比較の成功に引用できない。 `source` は `{changedPaths,diffSha256,untracked}`、`tools` は `[{name,version,sha256}]`、`config` は `{cargoFeatures,leanArgs,exchangeVersions,seed,proofSteps,timeoutSeconds,proofExchange,memoryLimits}`（full は `exportTestOptLevel,productionProofMultiplier` を加える）。`memoryLimits={answerer:{value:2147483648,source},lean:{value:8589934592,source},script:{value:10737418240,source}}` は応答器・Lean の比較の実行ファイル・中でそれらを起動する Python の台本の段（台本と子孫の全体）を起動するときのメモリの上限（バイト）で、台本の `_MEMORY_LIMITS` と一致しなければ断る。`proofSteps` は `{value,source}`、`timeoutSeconds={namedPerInput:{value:60,source:"check_named.py::run"},budgetWholeInner:{value:600,source:"budget-whole-inner の既定予算"}}`。秒数は外側の1起動に掛け、Rust/Lean の steps の上限とは区別する。 `artifacts/untracked` は `[{path,bytes,sha256}]` で、束内の相対パスである。 `units` は `[{id,stage,first,last,dependsOn,keys,rowKeys,expected}]`。 `first,last` は段の元入力順の半開区間で、`keys` は順序を持つ `[{group,input}]`、`rowKeys` は予定する C16 の鍵をすべて並べた配列。 `expected` は一致以外の行だけの `[{key,comparison,rust,lean,batch,reason,evidence,approval}]`。 `key,comparison` は C16 と同じ型で、各側の期待は `{status,code,location}`、`batch` は C16 の同名の欄（対象外の行では null）、`reason` は下記の理由（必要な補足は証拠へ）、`evidence` は非空の `artifacts` と同型の配列、`approval={date,reviewer,decision}` は日付、判断者、承認記録の束内の相対パス。製品が読む計画・期待・規則の由来は意味を表す名前で記す。作業 ID と作業の記録先は別のレビュー記録に置き、承認証拠の SHA-256 から参照できるようにする。入力カタログと期待の固定値は書き出しと独立に用意する。詳細の期待が別ファイルにある場合は、その入力を artifacts に含める。ID は段名と4桁の区間番号をハイフンでつなぐ。一入力の全宣言・標準参照・証明書の鍵を同じ部分に置く。`head/base` は完全 Git ID、ハッシュは 64 桁小文字16進。`prepare` の引数の計画は取りまとめが固定した体裁で、生成後の成果物の欄は空でもよい。生成した実在庫との照合後、`ROOT/expected-diff.json`（`{version:1,baseSha256,expectedSha256,changes:[{key,before,draft,after,reason,evidence,approval,corrections}],unexplained:[key]}`。`draft` は実測前に固定した最初の期待。 `corrections:[{before,after,failure,sourceBefore,sourceAfter,reason,approval}]` は、訂正前後の期待、失敗の生報告、入力資料の訂正前後の参照、理由・承認の順序付きの記録。各参照は `artifacts` と同じ `{path,bytes,sha256}`、入力資料に変更がない場合は両方同一。訂正が無ければ空列。初稿・途中の期待と失敗を別の場所に保ち、以前の実行の計画ハッシュを書き換えない。版だけの差は鍵 `{group:"manifest",input:<schema>,kind:"version",name:null}`）を報告し、説明の無い差分を拒否してから `ROOT/execution-plan.json` と `ROOT/bundle/` を確定する。以後の `--plan` はこのファイルの完全な写しで、`--input` は `bundle/`。 `run` は `ATTEMPT/part.json`、 `merge` は `ROOT/results.json` と旧の三出力先の manifest、`verify` は照合結果を出す。別機のビルド実ファイルは配布せず、ソースと版を照合して各機でビルドし、そのハッシュは実行結果にも記す。

### C15 部分結果とまとめた関係状態

部分 JSON v1 は `{version,planSha256,id,stage,first,last,keys,rowKeys,expected,toolArtifacts,environment,command,exit,commandExits,wallNanos,counts,rows,artifacts}`。 `environment` は `{head,worker,node,platform,architecture,role,leanToolchain,leanVersion,rustcVersion,leanArgs,memoryLimitBytes,peakRssBytes}`（`peakRssBytes` は部分が起動した子のうち最大の `wait4` の `ru_maxrss` をバイトにした値、`memoryLimitBytes` はその子に付けた上限。子を起動しなかった部分は両方 `null`、上限を付けない子なら上限だけ `null`）、`command` は argv の文字列配列、`exit` は `{code,signal,timedOut}`（該当しない欄は null、`timedOut` は真偽値）。`commandExits` は `[{key,argv,exit,wallNanos,artifact}]`（子の入力キー、引数、同じ終了形、外側の時間、生の報告の参照）。決めた時間に達した行は部分が後続を実行してもここで残す。 `counts` は `{accepted,rejected,matched,mismatched,knownNarrower,expectedRejection,notComparable,excluded,preparationFailed,notReached}`、`rows` は C16。 `toolArtifacts` は C14 の `tools`、`artifacts` は C14 の `artifacts` と同じ形である。途中失敗もこの形を保存する。

複数機で起動する計画（版2）は部分を走らせる機械を定めず、操作者が `run-worker --machine` で渡した名前を `environment.worker` に記す。`node`・`platform`・`architecture` は記録だけで照合しない。ビルドの部分は段ごとに一つ置き、機械ごとに一つずつ結果を持つ。ビルドの部分の `dependsOn` はビルドだけを含み、ビルド以外の部分の `dependsOn` はビルドを含まない。ビルド以外の部分が使うビルドは段の道具から求める（道具の実行ファイルを作るビルドと、すべての段に共通の `lean-build`）。`lean-build` の `toolArtifacts` は七つの Lean の実行ファイルの SHA-256 も含む。`run-worker` は出力先に錠 `run-worker.lock` を排他で作る。結果はビルド以外を `<ROOT>/<ID>/part.json`、ビルドを `<ROOT>/machines/<NAME>/<ID>/part.json` に置き、ビルド以外の部分の `dependencies.json` は `dependsOn` の後に求めたビルドを並べる。合成は、ビルド以外の部分を計画の各 ID でちょうど一つ採り、各部分が使うビルドが同じ機械の名前の下にあって段の判定を通り、`node` が同じで、使った実行ファイルの SHA-256 が一致することを確かめる。どの部分も使わなかったビルドも受け入れる。合成と再読では、各部分の HEAD を計画に照合し、`environment.leanArgs` を `config.leanArgs` と順序込みで比較する。`environment.leanToolchain` と `leanVersion` は、計画の `tools` に必須の `lean-toolchain`（`formal/lean-toolchain` の行）と `lean`（`lean --version` の出力）の `version` とそれぞれ一致させる。複数機の場合、Lean の版表示のターゲット欄だけは OS と CPU による違いを許し、Rust は実際の `rustc --version` も計画に照合する。各部分の `toolArtifacts` は非空で、記録した道具ごとに計画に同じ名前・版が必要である。各部分で使った実行ファイルの SHA-256 はその部分に記録する。異なる機械の実行ファイルには同じ SHA-256 を要求しない。同じ機械の名前の同じ実行ファイルは、ビルド部分と使用部分の間を含め SHA-256 が一致しなければならない。交換の版は R50.17 が段の生報告を `config.exchangeVersions` と照合する。

C14 の `config.exchangeVersions` に `proofQueries=1,proofResponses=1` を、`config` に `proofExchange:{maxRounds,proofMultiplier,source}` を加える。`maxRounds=2` は Rust の応答の回数の上限。照会0の初回は応答なしで実入口を検査する（照会と検査を一起動で記録してよい）。2回目の応答を読んでも次の照会が変われば、追加の応答を起動せず回数上限の失敗とする。対象は Rust が受理した全プログラム、その定義・実装のバッチ、別に予定した証明書付きの対照である。C14 では入力全体の鍵を固定し、実行時に定まる照会の鍵は各実入口のログから得る。C15 の `commandExits` の各行に `proofExchange` を加える。該当する子起動では `{round,phase}`（`phase=queries|answer|recheck`）、他の子起動では null とする。実行順に argv・終了と外側時間を残す。再検査が次の照会を出した場合は再検査の一起動だけを記録する。応答なしの初回は `responses=null`、応答回数0とし、実入口の判定は `final` に残す。空の照会、打切り、未起動の段も C16 の記録から辿れるようにする。

部分 JSON の `proofRuns` は入力と C2 の入口ごとの `[{key,entry,rounds,final,assessment}]`。 `rounds` は `[{round,issued,queries,responses,certificates,recheck}]`。各参照は `artifacts` と同じ型とし、失敗・未起動で作れなかった成果物は null とする。`final` は最後の再検査報告への同じ型の参照、`assessment` は C16 の `proof`。合成と再読で、回の連続、入力束と各回の応答の SHA-256、再検査報告の採否と C16 の内訳を照合する。再試行では `attempts` から以前の部分結果と照会・応答・再検査を辿れるようにする。

集約 JSON v1 は `{version,planSha256,head,parts,counts,failed,notReached,artifacts,judgment}`。 `parts` の要素は `{id,resultPath,sha256,attempts}`（版2の計画では機械の名前の `machine` を加え、ビルドは機械ごとに一つずつ並べる）、`attempts` は `[{path,bytes,sha256,outcome,cause,fix,rerunOf,record}]`。`outcome=passed|failed|timedOut|notReached`、`cause/fix` は原因と修正の文字列（該当しなければ null、原因未判明ならそう明記）、`rerunOf` は前回結果の SHA-256 または null、`record` は `results.md` の該当節の相対パスとアンカー。初回失敗の修正と実際に再実行した記録を同じ連鎖でたどれる。 `failed/notReached` は部分 ID の配列、`judgment` は `{date,reviewer,base,relatedChanges,rationale,reused}`。段ごとの生報告の読み方は [検査](checks.md) に従う。K10/V10 が引用するときは新旧 HEAD と差分・変更の影響を記し、影響のある部分だけを計画に再登録する。R60/R70 は `rows` の診断、入口表、範囲の根拠を参照する。入口表は `{version:1,inputs:[{key,entry,config,dependencies}]}` で、`key={group,input}`、`entry={original,kind,displayName,source,root}`（`kind=file|directory|package|memory|doc`）、`config={read,proofSteps,limitSource}`、`dependencies` は名前と入力束の相対パスの組の配列とする。 `read` は読んだ設定の相対パスの配列、値・出どころは未適用なら null。元指定と root は `<repo>`・`<tmp>` を基準とする。R70 の設定の採否をここで決めず、開始版の読者の値を記録する。

### C16 入力ごとの比較結果

`rows` の要素は `{key,rust,lean,batch,comparison,reason,witnesses}`。 `key={group,input,kind,name}`（入力全体は `name=null`）、`rust/lean={status,code,location,detail}`（`status` は `accepted,rejected,unknown,preparationFailed,outOfScope,notRun`、`code,location,detail` は無いとき null）、`location` は `{source,start,end,path,index}`（元ソースの相対パスと UTF-8 バイト位置、Lean の鍵の各欄は該当しなければ null）。 `comparison` は `matched,mismatched,knownNarrower,notComparable,expectedRejection,excluded,notReached` の一つ。 `reason` は文字列か null、`witnesses` は根拠の相対パスの配列とする。 `knownNarrower/notComparable` は一致件数に入れない。通らなかった側の理由が記録にない場合は期待との差となる。 `counts` は判定と実行分類を別軸として行から再計算し、同じ軸の合計だけを実行計画の件数と照合する。

`batch` は定義・実装ごとの表層バッチの行だけに置く必須の観測で、他の行では null。形は `{category,unconvertiblePrims,check}`。`category` はバッチの分類、`unconvertiblePrims:string[]` は名前の列、`check` は `{status,phase,code,location,reason}`。 `phase=typing|requiredCheck`、`status=accepted|rejected|unknown`、`code` は Lean が出した符号（なければ null）、`location` は上記の形、`reason` は `Check.Error.reason`（成功なら null）。型付けが通った後の必須判定では、Lean の出現鍵の元の報告と同じ位置を保存する。真に変換できず checker を起動しなかった `unconverted` だけは `check=null` とし、変換できなかった理由と対象名を保存する。報告が欠けた場合は失敗。

証明書の一巡を予定したプログラム行と定義・実装のバッチ行は `proof={status,needed,proved,used,unused,unresolved,rejectedCertificates,candidateKeyVariants,aboveProductionLimit,comparisonLimitExceeded,reason,p1Candidate}` を持つ。それ以外の行では null とする。`status=complete|failed|notReached`。各件数は同じ入口・候補・鍵・照会内容を一度ずつ数える。候補間で内容が異なる鍵、Lean が拒否した証明書、本番上限超過と比較用上限超過はそれぞれ数と例・回・理由を報告する。`comparisonLimitExceeded` は C17 で失敗に数えない任意の停止も含む。`needed` は外部の証明書を求めた鍵、`proved` はそのうち証明書を得た鍵、`used` は最終の採用経路が検査した応答、`unused` は得られた証明書で最終の採用経路に入らなかったもの、`unresolved` は最後の判定でも必要なまま残った照会である。候補を確定できなかった場合はその理由を残す。未解決の鍵、同鍵の内容の違い、進展なし、打切りは、鍵・回・両側の結果を `witnesses` から辿れるようにする。一巡が失敗した行は `mismatched`。Rust 受理の未変換プログラムでは `p1Candidate=true` とし、バッチの失敗は未変換の判定と別に残す。Lean の最終判定が得られたときは `lean.status` にその生の結果を置く。判定が得られなければ `unknown` と理由を置く。独立の負例は固定期待に定めた段・理由と退出に従う。

受け入れは次を全て満たすときに限る。

1. 同じ段・部分の `rowKeys` の集合と実行結果の鍵の集合が一致し、それぞれ重複0。両側が比較可能で同じ判定・値・必須欄を持つ行を `matched` とする。Rust 受理と Lean 実入口拒否を置く行は P1 違反である。
2. `matched` 以外の行の集合は `expected` の鍵の集合と完全一致し、分類、両側の status/code/location、`batch`（分類・変換できない名前の列・下の判定と段・符号・位置・理由）、理由、証拠の照合が全て成功し、承認記録が有効であること。どちら側だけに残る行も1件以上で終了1。`mismatched` と `notReached` は承認で成功に変えられない。シグナル・想定外の timeout・失敗したコマンドも未承認の差として失敗する。既定の拒否を表す非ゼロの終了値は、対象の行、拒否の報告、退出の契約も一致した場合にのみ `expectedRejection` として扱う。
3. `excluded` を使えるのは、原ソースが既決の Rust 診断により型付きの入力になる前に拒否された場合（`rustDiagnostic`）と、実入口で `NoMainFile` だった場合（`noMainFile`）だけである。F-CONN で Rust の実入口が書き出し前に拒否した入力は `excluded` とし、先頭のエラーの符号・一次位置（位置がない診断は null）または `NoMainFile` の理由を独立の期待と照合する。比較側が負例の入口を実際に起動し、所定の拒否を返した場合は `expectedRejection` とし、採否・符号・位置・理由と終了状態を固定期待および生の報告と照合する。Lean が元ソースを型付きの入力として読めない入口の拒否では、実際に読まない側を `notRun` とし、その理由を付ける。この状態を予定していた実行の `notReached` や準備の失敗と混同しない。Rust の受理後に `external function`、`externalType`、`outsideDependentFunction`、変換失敗、証明書が不足、比較器の未対応を理由に `excluded` を作れない。理由の文字列を改名しても判定は変えない。
4. `knownNarrower` は Lean の実入口が受理し Rust が既決の理由で拒否する個々の行に限る。`notComparable` は既決の観測境界の個々の行、及び J50-10 が承認したときだけ所定の600秒の打切りに使う。集計上はいずれも未比較。J50-11 で段の受け入れを別に判断する。承認前の600秒の打切りは `mismatched` である。
5. バッチの `outOfScope`・`lazyRestriction` は行の分類の根拠であり、固定期待を要する。下の判定が成功でも、一致行に繰り入れない。既知の分類の下で新しく拒否・打切りが生じた場合、拒否の位置・理由・符号が変わった場合、又は下の判定が欠けた場合は `mismatched`。未変換の全プログラムが Lean の実入口で拒否され Rust が受理した場合は、バッチの分類と別に P1 違反として失敗する。

**C16 の集計。** `proof.undetermined:Nat` を加える。`responses` の `status="undetermined"` を、既存の `used`・`unused` と同じく入口・候補・鍵・照会内容の組ごとに一度ずつ数える。同じ文脈の答えを複数の候補から受け取ると、表に入らなかった側は `unused` に数える。このため `unused` は同じ文脈の重複を含み、`undetermined` の件数は別に数える。（2026-11-23、R50-L.07b のレビューの処置で確定。実装の出力と一致させた欄である。）`proof.used`・`proof.unused`・`proof.proved` は応答だけから数え、再検査で仮定しなかった枝の照会など、観測の `unused` は `proof.unused` に含めない。

### C17 Lean のバッチ入口

引数と出力の案は次のとおりである。

```text
surfaceCheck CORPUS BUILTINS STDLIB GROUP INPUT REPORT [DEFINITION [REPETITIONS]] [--proof-steps POSITIVE]
surfaceCheckAll CORPUS BUILTINS STDLIB REPORT [--proof-steps POSITIVE]
surfaceCheck CORPUS BUILTINS STDLIB GROUP INPUT REPORT --write-queries QUERIES --proof-multiplier POSITIVE [--proof-steps POSITIVE]
surfaceCheck CORPUS BUILTINS STDLIB GROUP INPUT REPORT --read-answers ANSWER_INDEX --write-queries QUERIES --write-certificates CERTIFICATES --proof-multiplier POSITIVE [--proof-steps POSITIVE]
surfaceCheckAll CORPUS BUILTINS STDLIB REPORT --write-queries QUERIES --proof-multiplier POSITIVE [--proof-steps POSITIVE]
surfaceCheckAll CORPUS BUILTINS STDLIB REPORT --read-answers ANSWER_INDEX --write-queries QUERIES --write-certificates CERTIFICATES --proof-multiplier POSITIVE [--proof-steps POSITIVE]
```

`--proof-steps` は一度だけ末尾に置く。単位は `proof-steps-v1` の操作数、整数は `1..u64::MAX`。省略時は現行の Lean の既定を使う。指定したときだけ `CheckInput.prepareWithProofSteps` の入口（追加）から base の既定へ渡し、Header の明示値を優先する。引数誤りは終了2。全体を分けるときは corpus/sidecar の同じ入力鍵を切り出し、tailMatch 等の集計を入力ごとの独立の期待から組み直す。

各比較用入口は `--proof-multiplier POSITIVE` を `--proof-steps` の前に一度だけ取る。通常の検査と手書きの旧例は倍率1で、比較用の二入口は C14 に固定した倍率を明示する。`surfaceCheck` の比較用入口は全プログラムを対象とし、定義名・反復回数との併用を拒否する。

`ANSWER_INDEX` は `{version:1,runs:[{basis,rounds:[{round,queries,responses}]}]}`。ファイル参照は C14 の成果物と同じ形で、入力と入口ごとに各回を順に渡す。`QUERIES` と `CERTIFICATES` は比較用の成果物を置く専用のディレクトリで、入力と入口を識別する索引と C2 の照会文書、または C3 の証明書表を置く。Lean が初回に照会を収集し、再検査時は検査済みの表と次に必要な照会を保存する。報告に `proofExchange:{basis,round,observations,stage,reason}` の行を加え、各観測に C2 の照会と `status=internal|required|used|unused|unsupported|rejectedCertificate`、理由を置く。照会を確定できなければ鍵・候補・不足欄を記録する。

`surfaceCheckAll` は R50-L.11 がバッチの収集・再検査を作り、R50.17 が部分内で応答をつなぐ。元の定義・実装ごとに、変換後の材料で C2 の照会を調べる。未変換の証明書を、入口以外の鍵と前提・ゴール・sort・上限が一致する場合だけ再利用する。内容が変わる定義・実装は `entry` を分けて収集し、Rust の応答を得てから定義別の型付けと必須判定を再検査する。収集前後の定義・実装の全鍵、再利用・追加照会の件数、前提が変わった実例と破損例を記録する。件数のための欄は報告に足さない（R50-L.11 のレビューの処置、取りまとめの判断）。再利用した応答は `proofExchange.responses` に `round=0` の行として元の状態（`used`・`unused`・`undetermined`）のまま残し、再利用の件数はその行数、追加照会の件数は回 1 以降に発行した C2 の文書の `queryRows` の行数で数える。C16 の `proved`・`used` は回 0 の行を含めて数える。回 0 の行は元の入口で既に受け取った答えの写しであり、Rust を呼んだ回数や新しい応答の数には数えない。バッチの `counts.outOfScope` は、`category="outOfScope"` の行と `category="unconverted"` の行（対象名・理由付きで `check=null`）の和である。入力の `excludedInputs` はこの和と別に数える。未変換の P1 は常に C1 の判定から得る。

`surfaceCheck` の既存報告欄に `effectiveDefaultProofSteps` を追加する。 `SurfaceCheck.Batch` の報告は版2で、既存欄と定義ごとの理由に加え `effectiveDefaultProofSteps` と `inputKeys:[{group,input}]` と `inputOutcomes:[{group,input,status,reasons}]`（`status=checked|excluded|preparationFailed|notReached`、`reasons:string[]`） を持つ。`outcomes` は各行に C16 の `batch.check` と同じ必須の `check` を加える。既存の `error` を保ち、旧 `q11OriginalError/q11Paths/q11Agrees` は v2 では `tailMatchOriginalError/tailMatchPaths/tailMatchAgrees` とする。旧分類 `q11` と同名の件数欄は `tailMatchNormalized` とし、診断・位置・件数はそのまま照合する。`Batch.category` は分類の根拠を、`Batch.record/outcomeJson` は検査の判定を出す。P1 に使う未変換の全プログラム判定は各部分が `surfaceCheck` で全入力について得る。 `surfaceCheckAll` は定義/実装ごとの型・必須判定・正規化の判定を保持し、合成時に同じ入力の未変換の判定を照合する。バッチの正規化で全プログラムの失敗を覆わず、三度目の全件検査を付けない。

**C17 の観測。** `proofExchange.observations` の照会付きの行では、`query` に C2 の照会行、`status` に `internal|required|used|unused|undetermined|unsupported|rejectedCertificate`、`reason` に文字列または null を置く。`obligation` は `required|branchFact|andSubtype|andFalse|join` または null である。順に必須、枝の追加の事実、関係付き `and` の部分型、同じ `and` の偽の枝、合流の向きを表す。義務を付けずに作った観測では null になる。`required` という状態名は証明されていない照会を示し、義務が必須かは `obligation` で判別する。`omittedSortSlots` は `{count:Nat,indices:Nat[]}`。上限の丸めがあった観測だけに `comparisonLimitUnclamped:Nat` と `comparisonLimit:Nat` を加える。照会の符号化に失敗した行は、`query` に代わって `path:Nat[],index:Nat,candidate:Candidate,stage="query",missing:string,reason:string,proofFailure:string|null` を持つ。拒否・停止でない行の `status` は `unsupported` とし、拒否・停止の行は元の `status` を保つ。義務など、ほかの観測欄も保つ。エラーの行は `path:Nat[],stage:formation|inference|query,candidate:Candidate|null,reason:string` を持つ。推論と検査で同鍵の照会が一致しないエラーでは `index:Nat` も持つ。エラーの行に照会の状態はない。

**C17 の再検査報告。** `proofExchange.stage` は `collected|rechecked|failed`。初回収集または次の応答を求める段が `collected`、実入口の受理と比較上の検査が通った段が `rechecked`、比較失敗が `failed` である。`reason` は失敗の理由の文字列または null。再検査の `round:Nat` は反映した応答の回で、反映前は0である。実入口の判定は既存の `result` に保持する。

一巡の完了は、完全な証明書表で実入口が受理し、保留を仮置きしない再走査が各本体で選んだ候補と証明書の文脈を照合できたときに判定する。照会を発行したときの観測が `branchFact`・`andSubtype`・`andFalse`・`join` のいずれかであり、応答が証明書を含まず、使用操作数と比較用上限で停止した理由を持つ正しい形式の `stopped` なら、その応答の証明書なしで受理した一巡を完了とする。照会の鍵・使用操作数・理由は `comparisonLimitExceeded` と応答履歴に残す。 Python の部分報告では、応答した各回の `issued` に発行時の報告の参照を保存する。読み戻しでは、その報告で照会行全体が一致する観測をすべて照合する。それ以外の比較用上限の超過と、採った経路の必須の義務の未解決、供給した証明書の不正は比較の失敗とする。Rust が受理した入力の比較の失敗は P1 候補とする。

| 再検査で追加する欄 | 型と意味 |
|---|---|
| `responses` | `{path:u32[],index:u32,candidate:Candidate,query:QueryRow,round:Nat,status:string,reason:string|null,usedOperations:u64|null}[]`。受け取って検査した応答の履歴。 `status` は `unproved|unsupported|stopped|used|unused|undetermined|rejectedCertificate` |
| `rejectedCertificates` | `responses` と同型。検査または会計で拒否された行 |
| `aboveProductionLimit` | `responses` と同じ行の形。使用操作数が `productionLimit` を超えた応答。ここでの `status` は元の C3 応答の状態 |
| `comparisonLimitExceeded` | `responses` と同じ行の形。使用数の超過または次の操作のために比較上限で止まった応答。`reason` に停止の理由を残し、`status` は元の C3 応答の状態を保つ |
| `changes` | `{path:u32[],index:u32,candidate:Candidate,before:QueryRow,after:QueryRow,dependsOn:{path:u32[],index:u32}[]}[]`。先行の応答で同鍵の文脈が変わった行。依存鍵の候補は行の `candidate` と同じ |
| `tableTrials` | `{candidate:Candidate,certificates:Nat,accepted:Bool}[]`。候補順の表の行数と、実入口の生の判定。共通の行を含めて数える |
| `selectedBodies` | `{path:Nat[],candidate:Candidate,priority:Nat}[]`。受理した表について、保留を仮置きしない再走査で照合した各本体とその候補 |
| `nextRound` | `Nat|null`。追加の応答を求める回の番号。追加照会がなければ null |

`Candidate` は C2 の候補、`QueryRow` は C2 の照会行である。`used` は、採用した表で文脈を照合し、その一行を抜くと実入口が拒否することを確認した証明書の応答に付ける。`unused` は受理した表に入らなかった有効な応答に付ける。同じ文脈の答えを複数候補から受け取っても、表に入れた一つの答えにだけ使用を帰属させる。`undetermined` は検査済みの証明書について使用の有無を確定できない状態であり、比較の失敗を表すものではない。
（2026-11-23、R50-L.07b のレビューの処置で確定。実装の出力と一致させた欄である。）

### C18 バージョンと読者

R50 の組は `corpus=19, table=10, coverage=8, proofSteps=proof-steps-v1`。builtins と stdlib はともに10で、カタログの識別子が一致するときだけ用いる。R50.08c で書き手と読者を組にし、R50-L.06al/am で corpus 17・18 と table 8・9 の成功経路・旧比較の起動を撤去する。過去の出力は履歴として保持し、旧版で再計算しない。区間の独自の版、C14〜C17 の計画・結果、公開 check の JSON・診断、CLI、inventory 5・意味ハッシュ5は独立の契約である。

`standardTable.revision` はカタログの版を示す自然数、`profile` は採取に使った構成の識別文字列、`digest` はその版と構成の全件カタログを生成する採取資料の確定バイト列の SHA-256（小文字の16進表記64桁）である。三文書に同じ識別子を格納し、読者が使うカタログの識別子とも三欄を照合する。被検査の各入力のハッシュには C2 の欄を使う。

### C19 効果の所属・範囲と差し引き

`Exchange.Syntax.EffectEntry` の候補は `{name:string,ops:string[],issuers:string[],declaredRange:RangeIx}`。利用者の行は `Input.effects`、標準の行は全件カタログに置く。 `issuers` は宣言順の発行の名前。利用者の行では空配列が必須であり、組込みでは `EffectDef.issuers` を正準の prim 名へ写す。`EffectDef.ops` と互いに素。 `Failure.Fail` は既存の専用形とその件数を台帳に明記する。R30 の所属の規則に従う。現行 `named_builtin_tables` の操作列は `opEff` による列で、`Process.pathBases` 用の `kind=pathBases` の分岐が無い。追加する発行として明示し、Lean の `BuiltinEntry` の kind の文字列の reader と照合する。 `IO.All` は注釈の別名なので原子の表には入らず、別名の数を台帳に記録する。組込みの差し引きの照合では、操作の列と発行の列の和を `B.effects` の選択済みの所属へ正規化し、`Builtins.issuesIn` が `B.sig.kind=.pathBases` から導く列を別に照合する。現在の書き出しから生成した組込み表と、R30 で合意した完成表との所属差を記録し、後者を正とする。

`OpEntry` は既存の `{dictParams,effectKind,name,eff,header}` に必須の `declaredRange` を加える。 `EffectEntry` にも同名の必須欄を加える。値は `Exchange.Syntax.Atom.name` がエンコードする `RangeIx` と同じ形で読み、効果の宣言・操作の範囲パラメータと、実際の効果原子の範囲を照合する。組込みの効果の宣言は、個々の発行・操作の範囲を代用せず、宣言で確定した範囲と既存の `effKinds` を使う。`effectKind="ordinary"` は操作の分類で、範囲の情報は `header.rangeParams/declaredRange` と参照側の `Atom` に置く。現在 `Convert.validateClauses` が TOP と比べる潜在効果は `OpEntry.toRelease` の `rkinds` と**参照側の実際の範囲引数**で具体化した効果と比べる。Rust の `decls.rs::effect_name` が通常の利用者宣言を TOP とすることを保ち、型が許す場合に操作の `rangeParams` と範囲参照の実値をそのまま運ぶ。宣言自体が非 TOP の交換例は形成の負例と区別し、処理系の利用者構文に新しい範囲の指定を認める変更は J50-4 で独立に諮る。A は実ソースの範囲パラメータ（`effect Source / fetch[range R: path]`）と Lean の形成・判定を一対で確認する。専用の判断へ移せない形は失敗として名前と件数を出し、TOP の置換は行わない。

corpus 19 の `Syntax.Input` には `issuerEffects:string[]` と `handlerObservations:[{definition:string,path:Nat[],effect:Atom,issuesSelected:bool,rustTypeckHandled:bool,rustIrHandled:bool}]` を必須欄として加える。比較の生報告には `handlerObservations` の各行に `leanIssuesSelected:bool,leanHandled:bool` を付す。両側は同じ行を持ち、いずれかの値の差や欠けがあれば C16 の `mismatched`。採用された各ハンドラの観測の根は元の入力キーと鍵表の本体位置で識別する。 `issuerEffects` は Rust の `CoreProgram.issuer_effects` を正準名へ写した順であり、行の issuers が空でないラベルの集合と照合。Lean は提供された真偽値を信用せず、形成した `Program` と `B` により `issuesSelected/handled` を計算する。ここでの `handled` は静的な効果の差し引き判定である。新たに観測する Rust 型の候補は書き出しファイル内の `EffectExchangeRow { name: String, ops: Vec<String>, issuers: Vec<String>, declared_range: serde_json::Value }` と `HandlerEffectObservation { definition: String, path: Vec<u32>, effect: serde_json::Value, issues_selected: bool, rust_typeck_handled: bool, rust_ir_handled: bool }`。輸送の型は局所のままにし、比較報告の `leanHandled` は Lean が付ける。Rust を再検査する入口と観測の接続は A と J50-12 の判断に従う。

## 5. 一つのプログラムを検査する道具

比較用の `benitoite formal-check ENTRY [--lean-bin PATH]` を、既定で無効の Cargo 機能 `formal-exchange` に置く。通常の静的検査と同じ入口・設定・依存解決を使い、型付きの材料を得たときは群 E の一入力の書き出しを再利用する。同じ欄を試験と CLI で別々に生成しない。比較用のファイルは衝突しない専用ディレクトリに置く。ホストでビルド済みの `surfaceCheck` を直接起動し、C1〜C4 の一巡を Rust で制御する。既定では `benitoite` と一緒に配布した同じ OS・アーキテクチャの実行ファイルを使い、明示したパスでも交換の版を照合する。Rust・Lean のツールチェーンを子プロセスから呼ばない。

表示は Rust の判定と Lean の判定を並べ、診断の位置と理由、照会・応答の件数と内容、比較用の操作上限と超過、形式化の範囲外となった理由を示す。Rust が拒否して型付き材料を得られないときは、Rust の診断と Lean の未実行理由を表示する。Lean が断った場合は実際の段・位置・理由を表示し、形式化の範囲外、準備エラー、実行ファイル不在・版不一致・打切りを区別する。双方を受理として表示するには未変更の Lean の実入口の成功と一巡の証拠が要る。検査するのは静的な判定である。

配布の確認は macOS と Linux のそれぞれで行う。Lean の実行ファイルを `otool -L`（macOS）と `readelf -d` および実際の解決先（Linux）で調べ、動的に読むものは対象 OS の標準ライブラリだけとする。依存の解決先と、標準ライブラリ以外を検索する実行時のパスの有無も記録する。Lean のランタイム等に動的依存があれば成果物のリンク方法を直し、再検査する。版・対象・必要な OS の版とハッシュを記録し、両ツールチェーンを入れていない環境に同じ成果物を置いて受理と拒否の対を通す。実行ファイルや交換文書の破損と欠けを成功にしない。配置と結果の例は R50.21 の記録に保存する。
