# RV-R40-plan の処置

2026-11-18。[RV-R40-plan](RV-R40-plan.md)（ChatGPT Pro、一回目、不可。重は所見1・2・3・7・8）の全所見と、先行の単位の結果（[r40.01](../r40/r40.01/results.md)・[r40.02](../r40/r40.02/results.md)・[r40.06a](../r40/r40.06a/results.md)）を受けて、R40 の詳細の下書きを直した（再開1）。作業ディレクトリは `<repo>`（ブランチ `m014/r40-plan`、基準 `752caf7dd76d8edd59c87e6aadf55bb8b4023cc4`）。処理系・形式化・設計書・plan を変更せず、git の書き込み操作と Lean のビルドもしていない。R40.03 は、この処置の途中で別の作業木で完了した（`m014/r40.03`、`f9e5c5139`。触るファイルに `src/typeck/tests/refinement.rs` を足して再開し、完了条件は全て成功）。R40.03 の節は済みの形に書き換え、所見14 の不足を反映した。

所見の事実の主張は、レビューが挙げたファイルと行を読み直して確かめた。確かめた結果を各所見の「確かめた事実」に書く。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/`、`src/` は `crates/benitoite/src/` を指す。

## 要約

| 所見 | 重さ | 処置 | 主に直した節 |
|---|---|---|---|
| 1 | 重 | 受ける | detail 第4節、units 群 L（R40-L.02a・.02b を新設）、R40.14 の依存 |
| 2 | 重 | 受ける（R40.01 の結果も同じ） | units R40.01 を .01a・.01b に分割、R40-L.00・.01a〜.01c を必須に、detail 第4節・第6.2節 |
| 3 | 重 | 受ける | units 群 L の共通の完了条件（四条件）、群 F の依存 |
| 4 | 中 | 受ける（R40.06a の結果も同じ） | detail 第3.3節・A8、units R40.14、obligations O142、新しい J-R40-12 |
| 5 | 中 | 受ける。さらに、Lean は `Range.minimum(c)` を篩の中で断ると読めたので、R40.13 を Lean を先にする条件付きの単位にした | detail 第3.3節・第4節、units R40.13・R40-L.08、新しい J-R40-13 |
| 6 | 中 | 受ける | units R40.15a（新設）、signatures 第2.1節・第2.3節 |
| 7 | 重 | 受ける | units R40.05 を .05a・.05b に分割、detail A5・A6、signatures 第1.3節・第2.6節 |
| 8 | 重 | 受ける（R40.03 の work の結果で依存の順も直した） | units R40.06 を .06b（篩型の行と版。最初）・.06c（欄・全体・別名の読み出し元）に分割、R40.24 の例の置き場所、新しい J-R40-15・J-R40-17 |
| 9 | 中 | 受ける | units R40.04・R40.21、signatures 第4節 |
| 10 | 中 | 受ける | units R40.06d（新設）、新しい J-R40-16 |
| 11 | 中 | 受ける | obligations O119・O124・O125・O129・O137・O130〜O134 |
| 12 | 中 | 受ける | detail 第3.7節 |
| 13 | 中 | 受ける | checks 第10節（P3 の対照例の表）、units 共通の指示4 |
| 14 | 軽 | 受ける | units R40.03・.08・.10・.23・.27、共通の指示9 |
| 15 | 中 | 受ける（集計の誤りを認める） | detail 第11節 |
| 情報の訂正3行 | — | 受ける | detail 第1.3節・第4節、units R40-L.07 |
| J-R40-1〜11 の評価 | — | 全て反映。J-R40-11 を作り直し、J-R40-12〜17 を足した | detail 第10節 |

反論した所見は無い。所見5 は、レビューが「既存の欄への写しを使える可能性はある」とした点について、読み直した結果、今の Lean では使えないと判断した（所見5 の項）。

## 所見1【重】NonEmptyList.tail の抽象契約と実際の宣言表

- **確かめた事実**: `L/PublicNames.lean:78` の `unified_same_tel` は `InternalContracts.all` の中の `safeTail` と `NonEmptyList.tail` の lookup の等号だけを示す。`L/StandardModelDeclarations.lean` の `.b032` は `"NonEmptyList.tail"` を名乗り、本体は `StandardOrdinaryCoreProgram.program.defs "NonEmptyList.tail"`（441行）、精密側の印は `false`（308行）である。`safeEntries` の `NonEmptyList.tail` の行は `composed = none`。レビューの読みのとおりである。
- **処置**: 受ける。Lean の単位 R40-L.02a（`NonEmptyList.tail` の精密な本体・依存列を合成表の宣言へ置き、公開名をそれへ写す）と R40-L.02b（`NonEmptyList` の型の名前を `nonemptyType` の別名として宣言表に置き、名目の record と旧 getter を公開の経路から外す。実入口の局所確認を含む）を足した。R40.14 は両方の取り込みを待つ。detail 第4節の「署名だけを精密にし、本体は通常の本体の型付けで通す」の記述を消した。

## 所見2【重】R40-L.01 は必要であり、待ち合わせを R40.12 だけに置けない

- **確かめた事実**: `L/StandardOrdinaryCoreBodies.lean` の `Record.fields` の Checked* は整数・List・型変数だけを持ち、`.b016`・`.b020`・`.b025` の結果は篩の無い data を包む `Result` である。`L/StandardSafeContracts.lean:27` 以降の `checkedIntegerType` 等は明示の篩を持つ。R40.01 の担当も同じ結論で止まった（r40.01/results.md の (a)）。
- **処置**: 受ける。R40.01 を、標準のソースを変えずに宣言形を試験で確かめる R40.01a と、`std/Range.bnt` の宣言を変える R40.01b に分けた。R40.01b は R40-L.01c（実入口の局所確認）の取り込みを待つ。R40-L.01 を必須にし、R40-L.01a（依存列と本体）・.01b（宣言表と公開名の切り替え）・.01c（実入口の局所確認。三つの検査関数の成功値を精密な射影へ渡す受理例と、契約を越える主張の拒否例）に分けた。`checkLength` の本体の前提（t9）は、Lean の本体の方式を決める読みの単位 R40-L.00 を群 A に置き、Rust の本体は Lean の本体の写しとした（どの組込みの精密な行に依るかを R40-L.00 で決め、`List.length` の精密な行が要るなら R40-L.03 を先にする）。

## 所見3【重】`precisionProvider` への追加だけでは実際の `B.sig` は変わらない

- **確かめた事実**: `L/StandardModelSignatures.lean:1071` の `Primitive.provider` は、p256・p261〜p263・p265 を `source9`（`StandardListResponse.table`）、p273〜p276・p278・p284・p290・p291・p293 を `source22`（`collectionProvider`）、p295・p298・p125・p129・p135 を `source7`（`StandardBytesResponse.table`）へ写す。p271・p277・p288・p292・p076 は `source1`（`precisionProvider`）、p255・p260・p267 は `source0`（`StandardHeadTail.builtins`）である。レビューの読みのとおりである。
- **処置**: 受ける。群 L の全ての単位の完了条件に四条件を置いた。(1) `Primitive.provider`・`Primitive.signature`（又は `Body` の本体の参照先）を切り替える。(2) 合成表の `builtins.sig name`（又は `defs name`）が新しい依存列を返すことを `example … := rfl` か `#guard` で示す。(3) 合成表の応答の証明（`StandardModelResponse` 等）へ接続する。(4) 新しい契約を使う小さなプログラムを `checkProgramAccepted` が受理し、契約を越える主張を拒否することを `#guard` で示す。群 F の Rust の単位は、対応する Lean の単位の四条件がそろった取り込みの後にだけ起動する。

## 所見4【中】t11・t12 の二段の読み

- **確かめた事実**: `S/CheckInfer.lean:547` の `.matchE` は照合の対象を `Γ.extend se.type` で新しい変数として加え、`S/CheckPatternFacts.lean:101` の観測はその新しい変数である。Rust の `src/typeck/refine_ctx.rs:1133` も、腕の事実の対象を `TermVar::ArgSlot` とし外側の束縛と同一視しないと書く。R40.06a の担当も同じ結論で止まった（Lean も t12 を受理しない）。
- **処置**: 受ける。detail 第3.3節と A8 を「Lean と同じく断る（P1 に合う）」へ直した。R40.14 と O142 の完了条件を、実際に受理される非空の取り方（`NonEmptyList.fromList` の `Ok` の値、精密な `List.append` の結果、J-R40-5 の案 A のときのリテラル、引数の篩で非空を受けた値）へ直し、外側の変数の非空を使う形の拒否を受理・拒否の表に残した。外側の変数と照合の対象を結ぶ事実を Lean に足すかを、独立の問い J-R40-12 にした。

## 所見5【中】R11 の対応先 `Row.projected` は別の機構

- **確かめた事実**: `S/PredicateProjectionSpec.lean` の `Projection.result` は `entry.result`（Boolean の判定の結果）を返し、`Row.projected` は欄を取り出して判定を適用する行である。`S/Basic.lean:509` の `Program.lookupFun` は、通常の定義（`p.defs`）を先に引き、定義が無いときだけ欄の取り出し（`p.accessors`）を引く。`S/PredicateAccessorTargets.lean:30` の解析も `p.defs s.function = none` を前提にする。`S/Predicates.lean:55` の `fieldTermOf` は構成子と欄の名前から `Term.field` を作るが、`L/` の中で定義と例の外に呼び手が無い（`grep -rn fieldTermOf L/` の結果は定義と `example` だけ）。
- **読み直した結論**: `Range.minimum` は合成表で定義を持つ（`.b017`、`%Range.minimum.ordinary`・`.refined`）ので、篩の中の `Range.minimum(c)` は Lean の表層で欄へ写らず、関数の呼び出しとして断られると読める（この入力を Lean で実行した結果ではない）。レビューは「既存の欄への写しを使える可能性」を残したが、上の三つの定義を読んだ限り、今の Lean には使える経路が無い。
- **処置**: 受ける。R40.13 を、J-R40-13 の案 A（Lean を先に、公開の射影を篩の中で欄へ写す規則を足す R40-L.08）のときだけ起動する条件付きの単位にした。案 B なら、利用者の篩の `Range.minimum(c)` は今と同じ E0469 で断る。Range.bnt の中の精密な署名は、定義を持たない欄の取り出し（`CheckedInteger.minimum(value)`。Lean の `p.accessors` の経路）で書く。

## 所見6【中】`List.at` の `None` を到達不能にする本体

- **確かめた事実**: `L/StandardSafeBodies.lean:116` の `safeGetBody` と `sameLengthBody` は `%List.getFront` を直接呼ぶ。`L/StandardSafeAccess.lean:11` の `frontSig` は `(xs: List[T], index: Integer) -> T`（篩なし）で、範囲外は `.err` の応答である。p377 の参照先は `source25`（`StandardSafe.builtins`）。
- **処置**: 受ける。本体の方式を固める単位 R40.15a を群 A に足し、Lean と同じく `%List.getFront` を呼ぶ形を推す案とした。標準のソースから `%` の組込みを呼ぶ宣言の方法は、実装中の R40.03（非公開の組込みの宣言）の結果に従う。`List.get` に精密な署名を足さない（K09）。

## 所見7【重】Property の篩付きの生成器の根拠と依存の順

- **確かめた事実**: `std/IO/Random.bnt:21` の `nextInteger(generator, low, high) -> Pair[Integer, Generator]` は篩を持たず、上端を含まない。`L/` に `IO.Random.nextInteger` の署名の行は無い（`StandardModelSignatures.lean` に Random の語は0件。名前は `StandardModelNameLists.lean` の一覧にだけある）。`std/Test/Property.bnt:28` の `Shrinker[T]` の欄 `candidates: function(value: T) -> ShrinkStep[T]` は T を引数と結果の両方に持つ。
- **処置**: 受ける。R40.05 を、最小の本体と完全署名を固める R40.05a（群 A）と、本体を実装する R40.05b（群 D、R40.07 の後）に分けた。乱数の結果は精密にせず、比較の枝の事実で端点の中へ収める構成（上端を含まない `nextInteger` の結果を `if` で端点の中へ写す）を推す形にした。長さの生成は精密な `List.append`（R40.07）に依る。縮小器は、候補を `Refinement.check` で調べ、通った値だけを Yield し、落ちた候補を Skip にする篩付きのアダプタ（signatures 第2.6節）を置く。構築時に `Result` を返す方針（J-R40-7 案 B）と、返す全ての値の篩を型付けで示すことを、別々の完了条件にした。

## 所見8【重】derive の篩の読み出し元と共有予定の述語の出力

- **確かめた事実**: `examples/derive_inventory/mod.rs:149` の `record` は欄の型を `adt.ctors.first().fields` から読む。`src/typeck/decls.rs:2491` 以降は、構成子の欄に篩を除いた型を置き、元の型を `record_field_types`、全体へ移した述語を `record_refinements` に置く。`tests/desugar_export/exchange.rs:961` は `Ty::Refined` を版の外として断り、2422行は `RefineCheck` を断り、2924〜2928行は record の篩があれば panic する。`tests/desugar_export/named.rs:463` の `export_generated_record_property` は `tools/derive/examples/People.bnt` を書き出す。レビューの読みのとおりである。
- **処置**: 受ける。R40.06 を、在庫の型の木に篩型の行を足し版と意味ハッシュを切り替える R40.06b（`derive.py` の読みを含む。後述の R40.03 の work の結果により、標準の宣言に篩を置く全ての単位より前）と、`record_field_types`・`record_refinements`・別名から欄と全体の篩を失わずに読み、自己・前の欄・record 全体への参照を区別する R40.06c に分けた。交換の書き出しとは共有せず、在庫の形式を R40 で先に設け（R40.06b）、交換の接続を R50 に残す案を推した（J-R40-15）。R40.24 は `People.bnt` に篩付きの欄を足さず、交換の書き出しが読まない別の例のファイルに足す（同 J-R40-15）。

## 所見9【中】Codec の record 全体の篩の生成の入口と独立した失敗の試験

- **確かめた事実**: `examples/derive_inventory/mod.rs:343` 以降の収集は `Item::Record` だけを target にし、`Item::Alias` を除く。
- **処置**: 受ける。R40.04 の代表を、欄の条件（`low >= 0`）・欄の依存（`high >= low`）・全体の条件（`high - low <= 10`）の三つを持つ形にした。基の record `Span`、篩付きの別名の target `type Window = Span{s | Span.high(s) - Span.low(s) <= 10}`、構築子、検査後の結果型（`Window`）、在庫での全体の述語の置き場所（別名の行）を固定した。試験に `low = 0, high = 11`（欄を通り全体だけで失敗、経路 `[]`）を足した。R40.06c に別名の target の収集を入れ、R40.21 の生成物の試験に、手書きとの字面の一致とは別の、独立の期待（各失敗の経路と順）を置いた。

## 所見10【中】非空・長さの下限と再帰する型の有限基底

- **確かめた事実**: `tools/derive/type_graph.py:116` の `cost` は `Option`・`List`・`Map` を 0 とし（120〜121行）、空の容器を有限基底に使う前提である。
- **処置**: 受ける。群 A に R40.06d を足し、長さの下限を最小の費用へ反映する案を推した（J-R40-16）。完了条件に、レビューの `Node`（`children: List[Node]{xs | 0 < List.length(xs)}`）の生成前の拒否（`derive.no_finite_base`）、有限基底を持つ対照例、`size = 0` と正の長さの下限が両立する例（size は最小を超える分なので、size = 0 でも下限の個数を作る）を置いた。

## 所見11【中】義務の完了証拠

- **確かめた事実**: `tests/refinement_domains.rs` に `o124_integer_widths_and_signs`（84行）・`o125_byte_value_range`（123行）・`o129_decimal_range_and_comparison`（273行）・`o137_arithmetic_contracts`（629行）がある。O142 の `o142_nonempty_list_is_usable`（900行）もある。
- **処置**: 受ける。O124・O125・O129・O137 を「今回変更しない契約」「前段から継承する証拠と再実行する領域別の試験」「全標準本体の回帰の検査」の三つに分けた。O119 に、手書きの生成・縮小で全体の条件を通った候補だけが結果になり、落ちた候補が Skip として作業量に数えられる例を R40.23 に割り当てた。O130〜O134 に、J-R40-2 の案 B のときに延期する契約・未完の義務・後で行う作業を書いた。

## 所見12【中】置き換えの保証の対応表の不足

- **確かめた事実**: `std/Range.bnt:47` 付近の文書は、元の List の要素・順序の保持、成功した要素と位置の対応、Reference の共有を書く。`CheckedIndex.element = values[index]` は Lean の型に無い（r40.01/results.md の (b)）。
- **処置**: 受ける。detail 第3.7節に、Checked*（等値・鍵の順・表現）、CheckedLength・CheckedIndex（元の List の要素・順序・共有、element と添字の一致は型でなく実行の試験で確かめる）、Map.filter、Set.map・filter の対応表を足した。型で保証する部分と実行の試験で確かめる部分を列で分けた。

## 所見13【中】P3 の対照例

- **処置**: 受ける。checks.md に第10節「P3 の対照例」を足し、レビューの四つの対照（元が `List[Integer]` の値に非負の callback を渡す拒否、元の要素型に非負の篩がある受理、`Refinement.check` の結果の期待型を元の値へ入れない、`Map.replaceValues` の前の引数を参照する篩と Map の鍵・Set の要素の不変位置の受理と拒否の対）を、単位・Rust の試験名・Lean の実入口の判断と一行で結んだ。units の共通の指示4 からこの表を参照する。

## 所見14【軽】触るファイルと完了条件の食い違い

- **確かめた事実**: 非再帰の record の縮小の組立ては `tools/derive/derive.py:1043` の `generate_property` にある。
- **処置**: 受ける。R40.03 に `src/typeck/tests/refinement.rs`、R40.08・.10 に `tests/refinement_domains.rs`、R40.23 に `tools/derive/derive.py`（縮小の組立て）を足した。R40.27 と共通の指示9 の完全名の確かめを、`cargo test -p benitoite --lib -- --list` と各統合ターゲットの `cargo test -p benitoite --test <t> -- --list` の出力に対する存在確認と、`--exact` の実行による成功確認の二つに分けた。

## 所見15【中】実績の集計と見込み

- **確かめた事実**: effort-ledger.md を Python で数え直した（台本と出力は [r40/results.md](../r40/results.md) 第6節）。R30 の段の名前を持ち担当が Codex の行は 66 行・60,054 秒（約16.68時間、平均約910秒）。うちレビュー（RV-R30.32）1行 384 秒を除くと 65 行・59,670 秒で、レビューの数と一致する。下書きの 41,713 秒は、時間の欄を「秒」で終わる形だけ読んだ集計の誤りである。R10b の Codex の行は 37 行・約29.4時間、DeepSeek の行は 74 行・約34.8時間である（下書きの「4行・7,675秒」は `R10b.` に数字が続く Codex の行だけを数えたもので、区分が R30 と揃っていなかった）。群 F の見込みの食い違い（J-R40-2 本文の 4〜6時間と第11節の 150〜210分）も確かめた。
- **処置**: 受ける。第11節を、判断ごとの積み上げの表に作り直し、総時間を一つの数に断定しない形にした。Lean の単位を、署名・本体の証明・宣言表への接続・実入口の局所確認に分けた。途中の成果を P1 を満たさない状態で取り込まないことを、共通の指示13 と第6.2節に書いた。R30 の Lean L1（設計と D1〜D4f）の外側の時間 21,259 秒（約5.9時間）を、Lean の単位の見込みの参考に足した。

## 情報の対応表の訂正

| 記載 | 確かめた事実 | 処置 |
|---|---|---|
| head・tail・append は `precisionProvider` 経由 | p255・p260・p267 の参照先は `source0 = StandardHeadTail.builtins`（`StandardModelSignatures.lean:1003`）。`precisionProvider` の `sig` も同じ名前を `StandardHeadTail.builtins.sig` へ流すが、合成表の経路は `source0` | detail 第1.3節・第4節を直した |
| b101〜b111・b129・b130 を精密側として列挙 | b129・b130 は精密側の印が `false`、合成名は `%List.mapFrom.ordinary`・`%List.filterFrom.ordinary`（`StandardModelDeclarations.lean:405`・`670`） | 精密側（印が `true`）は b092〜b111、`Internal.*`（b086〜b091）は印が `false` の別の名前の本体、b129・b130 は通常側と分けて書いた |
| リストのリテラルの確認先が脱糖と `Val.toTerm?` | `S/CheckInfer.lean:499` の `.list` は、篩付きの List の期待型に `E_ListRefined` を作り、要素の束縛の上で述語を `listValue` で開いた論理の証明を要求する | R40-L.07 の確認先に `E_ListRefined` を加え、実入口の局所確認の単位にした |

## J-R40-1〜11 の評価の反映

| 判断 | レビューの評価 | 反映 |
|---|---|---|
| J1 | 案 A で差し支えない。実入口と表の定義を独立に照合することが条件 | 推す案 A のまま。依頼文に、実入口と表の定義の照合をレビューの観点として書く |
| J2 | 案 A を推す。所見3 の実表接続が必要。案 B なら延期を明記 | 群 L の四条件を足した。案 B の延期を obligations に書いた |
| J3 | 案 B を先に試す方針は妥当 | R40.01a で実際の `record_refinements` の出力を試験で確かめる |
| J4 | 案 A が適切 | 推す案 A のまま |
| J5 | 案 A の理由は妥当。`E_ListRefined` を確認先に加える | R40-L.07 を実入口の局所確認にした |
| J6 | 順は案 A が妥当 | 推す案 A のまま。通常 decode の失敗・欄・全体の順を R40.04 の試験に置いた |
| J7 | 案 B は構築時に不能を決められる範囲で妥当。生成契約・有限基底・手書き経路を補う | R40.05a・.06d・.23 を足した |
| J8 | 版を上げる方向は妥当。スキーマと出力元を先に確定 | 番号の決定を R40.06c の後にした |
| J9 | #16 案 B は妥当。#17 は R50 が主張する観測を明記する条件で | #17 の案 A に「`expected` の欄を除いた比較を値全体の一致と呼ばない」を書いた |
| J10 | 妥当 | そのまま |
| J11 | 「J7 案 A だけ」と今確定するのは早い。狭める変更と延期する変更を分ける | J-R40-11 を、既存の受理を狭める変更・予定した提供範囲の延期・道具の対象の制限に分けた一覧へ作り直した |

## R40.03 の work の結果への対応（処置の途中で受けた入力）

R40.03 の版で取りまとめが work を走らせたところ、`tests/declarations.rs` の在庫の試験4件が `invalid declaration inventory type, kind, or signature` で落ちた。在庫（`examples/derive_inventory/mod.rs`）が読み込んだ全てのモジュールの関数を `functions` の表に入れ、`schema.rs` の `Ty::Refined(_) => Err(INVALID_SCHEMA)` が篩型を断るためである。所見8 の分割を組み替え、在庫が篩型を表す単位 R40.06b（篩型の行・版の切り替え・`derive.py` の読み）を、標準の宣言に篩を置く全ての単位（R40.03 の取り込み、.02・.07・.09・.01b・.05b・.12・.14・.15a・.15・群 F）より前に置いた。欄・全体・別名の読み出しは R40.06c にした。R40.03 のコミットは R40.06b の取り込みまで取り込まない（同じ一回の取り込みにまとめてよい）。在庫が標準の非公開の関数を表に入れ続けるかを J-R40-17 にした。units の共通の指示14、detail 第6.2節・第7節 A7、J-R40-8 の時期を直した。

## 足した判断

J-R40-12（照合の対象と外側の変数を結ぶ事実）、J-R40-13（篩の中の `Range.*` の公開の射影、R11）、J-R40-14（標準の組込みの精密な署名の与え方、A2 の決め直し）、J-R40-15（derive の篩付きの欄と交換の書き出しの分担、例の置き場所）、J-R40-16（篩を持つ再帰の容器の有限基底）、J-R40-17（在庫が標準の非公開の関数を表に入れること）を足した。案と推す案は detail 第10節にある。
