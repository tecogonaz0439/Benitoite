# L-R10b.a・L-R10b.b の先行作業の計画

2026-11-14、設計者の決定の反映による改訂。計画・要件・受理の比較の基準は `d9b7f1b47408de9facacb717a011ca811650aef9`（以下 `B_PLAN`）、計画の最終処置と段A1の開始版は `7917665f8dfb15ecde8c17570a1058f1636bacdb`、作業枝は `m014/r10b-lean` である。B_PLAN へ切り替えていない。最新の detail.md・units.md・signatures.md は `git show d9b7f1b47:<path>` で読み、作業木の旧版を要件の正としない。B_PLAN と初稿のソース基準 `67d77510c` の間で formal、組込み表、交換の書き出しのソースに差がないことを読み取りの diff で確認した。2026-11-14の依頼により、最終処置を反映した後の段A1の実装が承認された。各実装段の依頼を受けてA1〜A4を実装し、aは設計者が受け入れた。B1〜B5の実装後、B6でb全体を監査した。B6の全比較はRustのexport_desugar_corpusで停止し、G8は未達である。独立レビュー・処置・bの設計者の受け入れは取りまとめが行う。

## 1. 対象と根拠

L-R10b.a は値の式を束縛するときの推論と、依存する結果型を外へ出す処理を直す。既存の表層の宣言的規則を使う。L-R10b.b は被演算子の型を束縛へ残せるように演算子の規則を一般化し、比較・線形整数算術・負号の結果の関係を推論と検査へ接続する。a の受け入れを先に済ませ、R10b.15・.16 を始められる区切りを設ける。b の受け入れは R10b.30 の開始条件とする。R10b.29 は b を待たない。

設計者は detail.md 第8節の J-R10b-1a・1b で、ともに案 A を選んでいる。本計画の第8節の J-L1・J-L2a・J-L2b は推す案、J-L3は「保つ」を2026-11-14に決定した。aにA2Lを含め、注釈のないletで値の式を束縛した局所にも関係を残す。改造前の受理を保つことを共通の条件とし、証明できない置換の層は除き、その強化のためにプログラムを断らない。主な言明の変更、公理の追加、`Builtins.*Assumptions` の追加、結論の弱化が必要と確定した箇所はない。aはA4の監査で開始版との同一性を確認した。bは実装した証明による確認前である。

根拠は次の資料と開始版の Lean ソースである。

- B_PLAN の [R10b の詳細](../detail.md) 第2.1・5.2・6・8節、[単位](../units.md) .15・.16・.29・.30、[署名](../signatures.md) 第2・4節。リンクは同じパスを指すが、この作業木で読む際は前述の git show を使う。
- B_PLAN の [RV-R10b-plan](../../reviews/RV-R10b-plan.md) 所見5・6、処置の確認の R2 とその処置。今回の [RV-L-R10b-plan](../../reviews/RV-L-R10b-plan.md) 所見1〜11。
- [LMR の計画](../../r10a/lmr-codex/plan.md) 第4節、[記録](../../r10a/lmr-codex/results.md) 段17・18。
- [00-01](../../../../design/00-overview/00-01-goals.md)、[07-04「01-12 との対応」](../../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)、AGENTS.md の formal と検査の規約。

以下、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` はその下の `Surface/`、`Exchange/` は `formal/Benitoite/Exchange/`、`R` は `Benitoite.Release.Refinement` を表す。「確認」は開始版のソースを読んで確定した事実、「設計案」は未実装・未型検査の提案、「見立て」は証明経路からの推定である。aで実装した名前と実際の署名はresults.mdと各段のdeclarations.md、および第7.2節を正とする。bの新しい名前は設計案であり、既存の定義として処理系へ写してはならない。

計画段階ではLeanの実行をしていない。最終処置の反映後に段A1を実装し、その実測・変更・監査は [results.md](results.md) に記録する。レビュー本文と処理系の計画の三文書は変更せず、gitの書き込み操作もしない。

## 2. 要件と現行の定義の照合

### 2.1 確認できた事実

| 根拠ID | ファイルと定義 | 確認できた内容と確度 |
|---|---|---|
| F1 | `S/Desugar.lean` の `Expr.valueOf?`、`L/Syntax.lean` の `Val.toTerm?` | 値の式は局所名・リテラル・符号付きリテラル・Unit・引数なし構成子に限る。括弧・関数名・呼び出し・一般の負号・リストの式そのものは含まない。`Val.toTerm?` の定義元は S/Syntax でなく L/Syntax である。確認 |
| F2 | `L/Context.lean` の `Ty.sort?`・`Pred.Sorted` | 整数の全幅と Byte は `.integer`。Float は `.float64`、Float32 は `.float32`。data と四容器にも sort がある。関数・型変数・Reference・Lazy・通常の opaque 等にはない。`Pred.eq` は整数専用であり、任意の sort の等号ではない。確認 |
| F3 | `S/Rules.lean` の `E_Refine`・`E_CallDirect`・`E_Call`・`E_List`、`S/CheckInfer.lean` の `inferExprsFuel` | E_Refine は値の項・sort・述語の Sorted/WF/Declared・基の型の Annotation・含意を要求する。引数列は元の文脈で型付け、後から bindParams で束縛する。現行の推論は要素の se.type をそのまま列へ保存する。したがって推論が適切な篩を選べば、呼び出し等の宣言的規則は据え置ける。確認 |
| F4 | `L/FieldRelationSyntax.lean` の `fieldRelation`・`floatFieldRelation`・`FieldRelation.Valid`、`L/FieldRelations.lean` | Float の関係は比較等号又は両辺 NaN と、六分類の同値の積である。容器は測度、data は有限の構成子判定の同値である。`fieldRelation_entails` は閉じた同じ観測を前提とする。開いた局所名の反射性をそのまま与える定理ではない。確認 |
| F5 | `S/CheckInfer.lean` と `S/CheckOpenInfer.lean` の `dropBound`・`outerType`・`.call`・`.pipe` | outerType は頂上の refined の鎖だけで、self の0以外の1〜nを参照する層を除き、renameValues で残る番号を戻す。型引数や関数内の篩は dropBound の再帰対象でない。二つの推論器に同形の定義がある。確認 |
| F6 | `S/Rules.lean` と `S/OpenSurface.lean` の `E_Binary`・`E_Neg`、`S/Basic.lean` の `Operator.allowed` | 二項は両子を t、文脈を bindParams Γ [t,t] とする。負号は子・結果とも t。allowed は大小比較・算術・負号を基の型に限り、eq/ne は別扱い。推論だけの変更では b を満たせない。確認 |
| F7 | `S/CheckNoRangeClauses.lean`・`S/CheckOpen.lean` の演算子の腕、`S/CheckExprCollectionSound.lean`・`S/CheckOpenExprCollectionSound.lean` | 独立検査器も同じ束縛の型を使う。負号には入力 t と出力 a の rawTyEq の検査がある。対応する健全性の binary_step/neg_step も変更対象である。確認 |
| F8 | `S/Property1.lean` の演算子の腕、`S/OpenSurfaceCallExpr.lean` の `binary_core`・`neg_core`、`S/OpenSurfaceProperty1.lean` | 性質1は既存の sequence_typed、CallHeadTy.glue、開いた側の direct_sequence_core を経由する。束縛を任意の子の型に一般化する証明経路が既にある。新しい遷移規則は必要ない見立ての根拠となる。確認 |
| F9 | `L/StandardDecodeComparison.lean` の `comparisonSignature`・`comparison_response` | これは decode 用 recordProgram に対する Integer.lessOrEqual の精密な内部契約である。正常な Bool と同じ二引数の比較を結び、実 δ への証明がある。全標準比較の共通署名ではない。確認 |
| F10 | `L/StandardOrderResponse.lean` の `signature`・`predicate`・`response_math`、`L/StandardArithmeticResponse.lean` の `API.signature` | 通常の大小比較の署名は結果 Bool、算術の署名は基の整数型である。比較の response_math は正常結果と述語の関係を別の結論で与える。算術の正常性には `L/StandardInteger.lean` の `integerChecked_normal` 等が使える。関係の証明が存在することと、署名が篩を持つことは別である。確認 |
| F11 | `L/StandardModelSignatures.lean` の `source14`・`source19`・`Primitive.signature` | 完成表の `%Integer.add`・`%Integer.negate` は StandardArithmeticResponse.table、大小比較は StandardOrderResponse.table を読む。F9 の精密署名を通常の演算子推論が既に読むとはいえない。確認 |
| F12 | `L/TermSyntax.lean` の Term、`L/EqCertificate.lean` の RewritePosition、`L/BuiltinSchema.lean` の fieldCandidates | 項の算術は add/neg/定数係数のscaleである。整数の等号による置換は整数の比較とこれらの項の位置に制限される。既存の fieldAtom は指定した scalar の比較・分類・構成子等の原子を移す。任意の data の欄や容器の要素の置換にはならない。確認 |
| F13 | `S/CheckInferCertificates.lean` の `logicProof`・`inferArg`、`S/CheckPropositional.lean` の `candidate` | inferArg は既に期待される refined の導入候補を作るが、裸の式を束縛する前の同一性は作らない。既定の logicProof は同じ前提・閉評価・命題的探索を試し、整数の一般の不等式探索は行わない。新しい問いには適切な有限証明書が必要である。確認 |
| F14 | `Exchange/CheckInput.lean` の `signatureGaps`・`BuiltinAgreement.standardCheck`、`Exchange/Convert.lean` の `makeOpPrim`、Rust の `builtins/table.rs` の `OPERATORS` と `tests/desugar_export/exchange.rs` の `operators` | 演算子の実名が交換の opPrim に渡り、参照閉包の組込み署名は結果型も含め標準表と照合する。既存内部名の署名だけを変えると不一致になる。確認 |
| F15 | `Exchange/BuiltinAgreement.lean` の `composedNames`・`standardCheck`、`BuiltinCheck/Main.lean` の `validate` | 照合は指定された名前とその閉包を対象とし、Lean に追加した未参照の行全件と Rust 表の行数の一致を要求する方式ではない。旧行を保つ別名の精密行を追加する段取りは、署名不一致の期間を避ける候補となる。関数本体を読んだ確認であり、全比較の成功は未確認 |
| F16 | `crates/benitoite/src/syntax/ast.rs` の `BindStmt`、`typeck/generate.rs` の `bind_stmt` | `BindStmt.ty : Option<TypeExpr>` が書かれた注釈の有無を保持し、patternは別の欄である。bind_stmtはbuilderを先に分岐し、注釈ありのflowと注釈なしの推論型を分けてから束縛を記録する。通常の名前の束縛を選ぶ情報がこの箇所にある。確認 |
| F17 | `S/Syntax.lean` の `Block.bind/lastBind`、`S/CheckSource.lean` の `BlockSupport`、両推論器の `inferBlockFuel/inferBlockExpectedFuel` | 型付きのbindはkind・boundTy・右辺・続きだけを持つ。CheckSourceはその構文の有限支持であり、注釈前のソース構文を表すものではない。推論器はboundTyでΓを拡張するので、ΓだけをRへ変えて元のbindを検査するとB_Bindの前提と一致しない。確認 |
| F18 | `tests/desugar_export/exchange.rs` の `Surface::statements`、`Exchange/Syntax.lean` の Block、`Exchange/Convert.lean` の `Block.toSurface` | 書き出しはASTのBindStmtを読み、`node_ty(b.id)`を既存のty欄へ置く。通常名・wildcard・pattern・builderを分ける。変換はty欄をそのままSurface.Blockへ渡す。現行のTy::Refinedの書き出しはpanicする。既存の交換スキーマは篩を表現でき、R50で完成したRをty欄へ書く際にも注釈由来の新欄は不要である。.15Lでは書き出しを切り替えない。確認 |
| F19 | `S/Rules.lean` の `B_Bind/B_LastBind` と `E_Refine`、`S/Desugar.lean` の `desugarBlock` | B_Bindは右辺と続きの文脈の両方に同じboundTyを使う。脱糖はbind/lastBindのboundTyを読まない。型の補完だけなら同じ脱糖項になる証明経路がある。確認 |

### 2.2 a の要件の補足

detail 第6節の方針は F1〜F5 と整合する。ただし「反射的な等号」は sort ごとの観測関係として定義する必要がある。Float へ `Pred.eq` を使うと Sorted に反し、`Pred.compare .float64 .eq` だけでは NaN に対する導入を正当化できない。data と容器で任意の項置換まで要求するなら、F4・F12 の既存関係だけでは足りない。この差を J-L1 として判断へ出す。

outerType の置換は数から数への renameValues では書けない。項への同時置換、self と依存列の束縛の下での持ち上げ、置換後に残る内側参照の検査が必要である。値を持たないスロットを none とする ObservationEnv を、そのまま termBind に渡してはならない。termBind は観測の欠けを integer 0 で補う場合があり、束縛の消去の根拠にならない。

### 2.3 b の要件の補足

規則の一般化だけでは `x + 1` の関係や比較の条件型は得られない。通常の B.sig が基の結果型を返す現状では、ValsTel で得る r にその関係が存在しないからである。F9 の comparisonSignature は実応答を精密に型付ける手本になるが、F10・F11 の供給先の変更も要る。精密化する範囲を J-L2a、契約を置く内部名を J-L2b に分ける。F14の照合の切り替えはR50で行う。.30では型検査の内部契約を合わせ、交換の書き出しは旧版を保つ。署名の篩を無条件に信用する新しい仮定は足さない。

「算術の契約」は正常結果についての関係である。幅のあふれによる Stop を静的に排除したり、演算が必ず正常終了したりすることを結論しない。Float の比較の偽の枝は、対応する compare の否定であり、NaN を含むので機械的に逆向きの大小比較へ変えない。

## 3. a の設計

### 3.1 値の束縛に使う観測関係

新規 `L/ValueBindingRelation.lean` に、既存の Pred だけで `valueBindingRelation? (a : Ty) (cs : List ConName) (x y : Term) : Option Pred` を置く案とする。結果が some の場合の述語は下表に固定する。s は a.sort? が返す sort、csは所有元の `dataConstructors` を宣言順のまま全件使う。並べ替え・間引き・重複除去はしない。

| 型・sort | 述語 | 保持する情報 |
|---|---|---|
| 全整数幅・Byte / integer | `.eq x y` | 数学的整数の等値。幅の上限下限は a の carrierFacts として別に保つ |
| Character | `fieldRelation .character [] none x y` | 比較等号と characterCode の等号 |
| String | `fieldRelation .string [] none x y` | 比較等号、UTF-8 bytes と characters の二測度 |
| Decimal・Bool・Unit | `fieldRelation s [] none x y` | 対応する反射的な compare の等号 |
| Float・Float32 | `floatFieldRelation w x y` | NaN 同士を認め、六分類を保存する。正負のゼロを同一視しない。NaN payload の一致までは意味しない |
| List・Bytes・Map・Set | `fieldRelation s [] none x y` | 各々 listLength・bytesLength・mapSize・setSize の等号。要素や鍵の同一性は意味しない |
| data | cs が空でなければ `constructorFieldRelation cs x y` | 列挙した構成子判定の同値。欄の内容の同一性は意味しない。空列なら none とする |
| scoped の target sort | none | 現行の fieldRelation は truth であり、所属の同一性の関係を与えない。sort があっても有用な等号を追加しない |
| sort のない型 | none | 関数型、dependentFn、型変数、Reference、Lazy、通常の opaque 等を強化しない |

「None は関係を追加しない」であり、式の通常の型付けまで拒否する意味ではない。data の列の完全性は既存の宣言表の契約の下で扱う。空列を、任意の構成子判定を証明する等号に変えない。

元の文脈 Γ で値の項 u を持つ式 e を型 a と推論したとき、関係が作れるなら次を生成する。`lift u` は u の自由な値番号を1増やす項である。

```text
旧: e : a
新: e : Ty.refineNorm a (valueBindingRelation a cs (var 0) (lift u))
    中間は e : refined a rel。子は旧の e : a の導出、既存の E_Refineを使う
    最後に既存の E_Sub と LeCertificate.convert で一層の正規形へ移す
    必要な問いは Γ.facts ++ Φ ⊢ relation u u
```

**Rの正規形の決定（N2、2026-11-14）：`R(a,u) = Ty.refineNorm a rel` とする。** `rel = valueBindingRelation a cs (var 0) (lift u)` であり、既存の篩と新しい関係を一層の連言へ畳む（連言の具体的な列の順は既存のTy.refineNormの定義に従う）。RustのTy::refinedと同じ形を使う。自動の反射性の証拠は、旧来の入れ子の入力と一層の連言の入力の両方を扱い、両方を例で検査する。既存の篩の意味を残す。基の型へ消してから等号だけを付ける処理にしない。E_Refine が要求する Annotation、Sorted、WF、Declared と、元の型への適合を全て検査する。幅付きのリテラルは推論で確定した型と Const の項を使い、integer sort だからという理由で別幅の型付けを省略しない。

開いた u の反射性は F4 の閉観測の定理では足りないため、`valueBindingRelation_refl_sound_at`（新規）を全置換 ν と全解釈 η について証明する。整数・測度の等号は同じ射影、data の判定は同じ命題の同値、scalar は observeAs と Observation.default の sort、および既存の scalar_eq_refl、Float は ieee_eq_or_nan と分類の反射性を使う。部分評価 evalWith の成功を、開いた項に仮定しない。

その証明を有限証明書から使うため、必要なら `PreparedLeafSyntax.lean` の BuiltinLemma に `valueBindingRefl`（案）を加え、`BuiltinSchema.candidates` と `BuiltinLogic.candidates_sound_at` の実装された節として供給する。A1の実装の決定どおり、整数・測度を含む対象13sortすべてで新しいvalueBindingReflの葉を使う。推論は `bindingReflCertificate`（案）でこの葉を直接生成し、既定の logicProof の探索や利用者の certs.logic に依存しない。生成の全域性と独立検査での成功を、有効化した sort ごとに証明する。予算を消費する場合は操作列にも計上し、上限内で新しい経路が検査できないときは従来の経路を保つ。

外部の証明書なしに反射性の証拠を必ず生成できると確認できない sort は、静的な `bindingRelationEnabled`（案）の対象に入れず、関係を作らない。実行ごとの探索の成功を有効化の基準にしない。表の全 sort を初期の対象候補とするが、確定した対象一覧を A1 のレビューで処理系へ渡す。各有効 sort の開いた局所を引数へ渡す実入口の例を、外部証明書なしで一例以上受理することを条件にする。

Pred、Entails、E_Refine に新しい構成子や公理を加えない。符号化の読者と生成する証明書も同じ段で更新する。これは表層の宣言的規則の変更ではないが、有限な論理補題の登録の変更として写し・レビューに含める。

### 3.2 推論と案内

共通の述語・項の処理を新規 `S/CheckValueBinding.lean` に置く。CheckInfer と CheckOpenInfer の Synth は別の構造体なので、それらを統合する改造は行わない。共通補助は Ty・Guide・有限証明書を受け渡し、各推論器に薄い呼び出しを置く。

| 対象 | 旧 | 新しい形 |
|---|---|---|
| 両推論器の `Sequence` | types/effect/build | 既存三欄に `terms : List (Option Term)` を加える。types と同じソース順・同じ長さで、各項は元の Γ の番号を持つ |
| `inferExprsFuel` | se.type を保存し、その型へ coerce | 値の式なら上記の強化型と E_Refine の案内を保存し、その型で Types_cons を構成する。terms に元の項、関係を作れない場合は none を保存する |
| 直接・外部・関数値の call | 型列を bindParams、位置を recordFields で並べる | 同じ順序を保ち、強化型を束縛する。関数値自身の追加スロットには none を前置する。辞書の前置とソース引数を混同しない |
| pipe の全経路 | 左辺と右辺の実引数を個別に推論 | 左辺が値の式のときも強化し、call と同じ束縛順に terms を組み立てる。callee のスロットは none |
| conCall・record・recordUpdate・list | inferExprsFuel の型列を束縛 | 変更した共通経路を使用する。更新時に保存する既存欄の束縛には値の式からの関係を捏造しない |
| builderOp・spread・interpolation・`inferFixedFuel` | 同じ Sequence の利用者 | 今回は強化しない。共通の列の推論に `CheckValueBinding.BindingMode`（ordinary/related）を明示し、これらは通常を選び terms に none を置く。既存の型・評価順・部分適用の固定式の評価位置を保つ。共有関数の変更だけで受理を広げない |
| `inferArg`・`inferValsTys`・`inferValsTel` | 期待型による候補と再検査 | 基本契約は保つ。強化型からの忘却と篩の導入の証明書の生成を補う。宣言順への代入をこの段で別方式へ変更しない |

名前付き引数は、強化型と元の項をソース順に束縛し、boundVars の値だけを positions で宣言順へ並べる。たとえば `f(x: 1, n: 2)` の二スロットはソース順で1と0、契約の n は0、x は1を読む。推論の最初から引数列を宣言順へ並べ替えると、評価順と番号の両方を変えるので採らない。

A1のbindingValueGuide?は、反射性を入れ子のE_Refineで導入してからbindingNormCertificateで正規形へ変換する有限な補助である。A1ではcoerceExpr・両推論器・命題論理の候補生成を変更しなかった。A2でこの補助を指定位置へ接続し、実際の元の項との一致と形成をcheckerで再検査する。

この段で演算子の被演算子は強化しない。単独のlocalやliteralの通常の推論型を常に強化する方針も採らず、値を新たに束縛する指定位置に限る。設計者のJ-L3の決定に従い、注釈のないletの型の補完は次のA2Lで加える。A2LはΓだけを強めず、型付きのbindのboundTyにRを置いてから通常の独立検査へ渡す。

### 3.3 結果型からスロットを除く処理

値番号だけの項置換 `Ty.substValueTerms`・`Tel.substValueTerms`・`Eff.substValueTerms`（新規）を設ける。Pred には upValues ν を渡し、Tel.param の下でも ν を一度持ち上げる。型・行・範囲の置換は行わない。既存の Ty.rawBind は rows/ranges も具体化するため、開いた範囲の文脈で恒等になることを未証明のまま流用しない。A1ではValueExchange.leanのrawSubstVと既存の合成・持ち上げの補題を再利用し、像を全域な `Nat → Term` に限定したTy/Tel/Eff.substValueTermsを実装する。恒等・合成・shiftとの対応を証明する。

新しい `outerTypeWithValues n terms r`（案）は、頂上の refined の鎖の**元の層**を単位として、層を残すか除くかを先に決める。`retainableLayer slots p : Bool`（案）は値の型、項、述語の構文だけを読み、論理探索や外部証明書を呼ばない。slot の各出現について下表を全て満たす層だけを置換する。selfは0として保ち、各自由スロットの元の番号iについて下表の位置の条件を検査する。and/or/not は子の条件の積とし、未知のスロットが一つでも残ればその層は除く。もともとスロットを読まない層は従来どおり残す。

| slotのsortと出現 | 残せる構文上の位置 | 残さない出現 |
|---|---|---|
| integer | EqCertificate の RewritePosition.integer と同じ整数比較の項位置。var・integer・add・neg・scaleを再帰し、焦点slotを読まない部分項はそのまま許す | slotを読むfield、比較sortをまたぐ置換 |
| 測度の関係を持つ型 | その型に対応する `measure m (var slot)` を整数の等号・不等号とadd/neg/scaleの下で使用する位置。Stringの二測度とCharacterのcodeも対応表で許す | 別の測度、slotを含む欄の内容・要素への参照 |
| scalar | FieldAtom の compareLeft/compareRight、StringのcharactersIn、FloatのfloatClassに対応する原子の直接の項位置。複数slotは元のスロットの番号の昇順で一つずつ移す | FieldAtomにないdecimalRepresented、member、slotを読むfield |
| data | csにあるconstructorIsの直接の項位置 | dataのfield、列挙外の構成子判定 |
| target・関係なし・非値のslot | slotを参照しない位置だけ | slotを参照する全ての位置 |

N5の順序は、元の層に対して各slotを独立に判定し、証明書の移送を**元のスロットの番号の昇順**に固定する。判定途中の置換結果を次の判定へ渡さず、同時置換の像には再適用しない。Rustも同じ番号順を使う。

この判定の実装は`ValueSlot.retainableAt`であり、`retainableAt_sound`・`transferCheck_sound`と`CheckOuterValues.retainedLayerCertificate`を対応させる。trueとなる全構文について、関係の仮定から置換の前後の原子と論理結合の意味を同じ構文帰納で保存し、有限の葉`valueSlotTransfer`を必ず生成する（`transferLeaf_complete`）。一般の`inferLe`が偶然証明を見つけることを条件にしない。測度の等号の部分もFieldAtomの全項置換と混同せず、`integerPosition_sound`の整数射影の一致から導く。生成できない構文は判定をfalseとする。新しい宣言的規則や信頼条件を追加して保持条件を広げない。登録した有限の葉と従来の葉の区別は第7.2節に記す。

処理は次の順に固定する。

1. 元の層がスロットを読むかと retainableLayer を判定する。falseなら、その層は**置換する前に従来のdropBoundと同じく除く**。そのことだけでプログラムは断らない。層の一部の原子だけを都合よく残す処理もしない。
2. trueの層では、ソース順のterms[i]=some uが表す束縛後の位置 `n - 1 - i` を、uをnだけ持ち上げた項へ同時置換する。他の位置は同じvarとし、像へ再適用しない。元の型の篩の層との対応を保つ。
3. 残る番号をunshiftValueで戻し、生成した証明書で `r ≤ result.shiftV n 0` と外側のAnnotationを独立検査する。層を除いた場合にも、忘却の証明を作る。証明の生成の不備を、利用者の新たな拒否として受け入れない。

型引数・関数型・入れ子のdependentFnには、頂上のdropBoundだけでは処理できない位置がある。今回の新しい層の保持は頂上に限定し、入れ子の置換で範囲・不変位置の契約が保てることを構文上で確認できない型は、新しい置換を行わず従来の推論候補を使う。`valueSlotsFree`は新候補の健全性の確認に使い、開始版で通った入力を新たに断るための追加条件にしない。upValuesを使った入れ子の置換の補題と、従来どおり扱う型の境界はA3で具体化した。従来受理した入力に不正なスロットがあると実行で判明した場合は、受理保持と健全性の衝突として設計者へ報告し、未確認の反例を理由に規則を変えない。

値のスロットの列を持たない従来の outerType の利用者（ラムダ・ハンドラ・通常の束縛等）は、none の列を渡す従来の処理に保つ。効果の範囲の意味も保つ。a では呼び出しの外へ出す結果型を対象とし、outerEffect の範囲の選択を拡張しない。

期待型へ直接検査する exprAs は、従来どおり全引数の bindParams 文脈と閉じる前の r を使う。先に外側の型へ閉じてから、失った事実で期待型を検査する形にしない。新しい閉じ方は、注釈のない局所へ束縛する場合など、式の推論型として外へ出す経路に使う。

### 3.4 改造前の受理と証明書入力の保持

a と b の両方で、B_PLAN で checkProgramAccepted を通った全ての既存例・試料を、同じソース・許可・予算・外部の証明書入力で再び通すことを完了条件にする。新しい反射性と層の移送の証明書は推論が自動生成し、既存の `(path,index)` の入力を反射性の問いへ転用しない。専用の内部キーと由来を持たせ、既存キーの意味と区別する。

型の強化で古い `.use i` の前提位置や目標が変わる場合は、外部データを書き換えて受理保持を装わない。まず旧推論と同じ型・前提列・目標を作る互換候補を保持し、新候補の再検査が通らなければ同じ入力証明書でその候補を独立検査する。a では追加する関係を使わず旧型を選べる。b では実際のB.sigが精密な場合も、生成した `LeCertificate.trans` と `forget` で新しく追加した結果の層だけを忘れて旧結果型へ渡し、旧問い合わせを再構成する。ユーザーが書いた篩まで消さず、実際のhead・ValsTel・効果は新しい表で検査する。旧Bを仮定して新Bの下の導出とする経路は作らない。

互換候補は旧の意味の独立検査に成功した場合だけ受理し、unknownを成功扱いにしない。新候補だけが上限に達した場合にも旧候補の検査を従来の予算で行えるよう、試行の予算と診断の由来を分ける。既存の非空証明書を使う代表例も追加し、前提の番号がずれる回帰を確かめる。互換候補から新規則への導出、有限証明書、実入口の選び方はA2/A3・B4の証明と監査の対象である。Rustが保存する式の型は構文上のretainableLayerで決め、Leanの互換候補の探索の偶然によって篩を残さない。

変更する入口は `S/CheckEntrypoints.lean` の定義・本体の検査経路と、それを呼ぶ宣言・プログラムの入口である。新しい推論候補と互換候補を同じ本物のcheckerで順に検査する有限な処理とし、利用者の設定で検査を無効にするフラグは加えない。両推論器には候補生成だけを選ぶ内部modeを渡す。入口の健全性の証明は、どちらの成功も同じ新しい宣言的判断を与えることから構成し、checkProgram_soundの前提・結論を変えない。

### 3.5 A2L: 注釈のないletの関係を型付き構文へ補完する

#### 対象と、注釈由来の情報を使う境界

設計者の決定（2026-11-14、J-L3）に従い、通常の名前への注釈なしの束縛で、**元の右辺**がExpr.valueOf?とVal.toTerm?を通る場合だけ、束縛型をR(a,u)へ補完する。aは右辺から推論した型、uは束縛前の文脈の同じ値の項である。letという略記は、実装時の例では現在のソースのbind/shadowの構文とASTへ写す。通常名のshadowも同じ条件で対象とし、右辺の名前解決は新しい名前を追加する前に行う。

注釈由来は型付きのSurface.Blockへ新しい意味を付けるために使わない。新規 `S/LetBindingSource.lean` に次のソース補完用の有限な記述と純粋な補助を置く案とする。これらは入力を作る側の情報であり、Check.Input.Soundや型付けの前提には追加しない。

```text
LetOrigin = inferred | written | legacy
LetSite   = named | discard | pattern | builder | constant
LetSourceInfo = { origin : LetOrigin, site : LetSite }
LetSourceTable = List (List Nat × LetSourceInfo)

eligibleLet : LetSourceInfo → Expr → Bool
completeLetType : (DataName → List ConName) → LetSourceInfo → Ty → Expr → Ty
completeLet : (DataName → List ConName) → LetSourceInfo → BindKind →
              Ty → Expr → Block → Block
completeLastLet : (DataName → List ConName) → LetSourceInfo → BindKind →
                  Ty → Expr → Block
completeBlock : (DataName → List ConName) → LetSourceTable → List Nat → Block → Block
```

originの意味は、inferredがソースに型注釈なし、writtenが注釈あり、legacyが由来を記録しない既存の型付き入力である。siteはASTの束縛の種類を表し、対象はnamedだけである。eligibleLetはorigin=inferred、site=named、元の右辺のvalueOf?/toTerm?の成功を全て要求する。括弧・定数のインライン化・生成した一時変数によって後から値に見える形になっても、元の右辺が条件を満たさなければ対象にしない。

Leanのソース補完では、LetSourceInfoを元の型付き入力の本体内のchild pathへ対応させたLetSourceTableとして持つ。表にない位置はlegacyとし、Sourceに対応する情報を持たない旧試料を推測で強化しない。completeBlockは実際にbind/lastBindである節だけで情報を読み、bindPat・builderBind・constE等を名前の束縛として読み替えない。constEの内部と定数の本体は今回の補完の走査対象外とする。bindPatやbuilderBind自身は保ち、その後の通常の続きは各位置の情報に従って走査する。本体・右辺・続きの構造とpathは変えず、型の欄だけを補完する。RustではASTの該当ノードから直接同じLetSourceInfoを決められるため、このpath表自体を交換へ書く必要はない。

completeLetTypeはeligibleLetがfalse、sortなし、又はA1のbindingRelationEnabledがfalseならaを返す。trueで関係relが作れる場合は、A1と同じ `R(a,u) = Ty.refineNorm a (rel (var 0) (lift u))` を返す。aの既存の篩・型域・幅を消さず、行き先の期待型から述語を借りない。二重補完は同じrelが既に最外の篩の列にあるかを構文で照合して避け、同じ入力を二度補完しても同じ型になる補題を作る。既に完成した型付き入力はorigin=legacyとしてそのまま読む。

written、非値の右辺、wildcard、単純名以外のパターン、builder、定数の宣言は補完しない。たとえば `let n:Integer=5` はIntegerのままであり、`let n:Integer{v｜0<v}=0` の契約を推論した型で置き換えない。非値の式がもともと精密な結果型を持つ場合、その既存の篩は保つが、元の式との新しい反射的な関係は追加しない。

#### 型付きのbind、両推論器と独立検査

completeLetは `Block.bind k (completeLetType cs info a e) e rest`、completeLastLetは同じ型を持つlastBindを構成する。**bindのboundTyそのもの**を補完するので、既存のB_Bindと推論・checkerは同じ型を読む。元のBlock.bind k a e restを残して、続きのΓだけをR(a,u)へ変える設計は採らない。lastBindは最後にUnitを返す現在の規則を保ち、存在しない続きへ事実を追加しない。

| 対象の定義・規則 | 旧から新への変更と、保持する前提 |
|---|---|
| Sourceから型付き構文への補完 | ソースの注釈の有無を失う前にLetSourceInfoを作り、aと元のeからboundTy=tを補完する。completeBlockを定義と実装メソッドの本体へ適用したProgramを通常の実入口へ渡す。関数署名・明示注釈・ラムダの引数の型は書き換えない。CheckSource.BlockSupportは型付き構文の支持の判断として保つ |
| S/SyntaxのBlock、Rules/OpenSurfaceのB_Bind・B_LastBind | 構成子と宣言的規則は変更しない。t=R(a,u)を持つ既存のbindを使い、右辺e:tと、Γ.extend tの下の続きの導出を要求する |
| 両推論器のinferBlockFuel | **変更なし（確認）**。補完されたtを通常どおり読み、右辺をtへcoerceし、続きもΓ.extend tで推論する。元のaとeの型適合は省かない。通常名shadow、入れ子の関数・節でも同じ規則を使う |
| 両推論器のinferBlockExpectedFuel / inferBlockExpected | **変更なし（確認）**。宣言の期待型が続きへ渡されても、局所のtを結果の期待型に置き換えない。右辺をtで再検査し、続きの文脈・Φ・R・target・allowedの値番号を現行と同じく一段ずらす |
| 両coerceExprとA1のbindingReflCertificate | targetがR(a,u)の形で、実際のe.valueOf?/toTerm?が同じuを返す場合、子のe:aと自動の反射性証明からE_Refineの案内を作る。一般の含意探索や外部の反射性証明書に依存しない。生成した証拠も既存のcheckerが再検査する |
| CheckNoRangeClauses/CheckOpenのB_Bind・B_LastBind・E_Refineの腕 | 規則の形は保つ。元のe、補完したt、子の型適合、Sorted/WF/Declared、反射性の証拠を検査する。自動生成を理由とする検査の免除を足さない |
| 閉じた/開いた性質1 | 補完後の型付きbindへ既存のHasBlockQ.desugarを適用する。補完前の本体が型付くと仮定する必要はない。補完前と後の脱糖項の一致は別の構造的補題で示す |

LetSourceInfoは、どの型候補を作るかを選ぶだけである。origin=inferredという記録自体から等号をΦへ追加せず、`Input.Sound`、`Builtins.*Assumptions`、Programの整形式に「記録が正しい」という新しい欄を足さない。誤ったseedの型、別の値との関係、偽の反射性証明を持つ型付きbindは、通常の型適合・E_Refine・B_Bindの検査で断る。ソースの明示注釈を保持したかというRustからの忠実な写しは、ASTからの書き出しの対応として別に照合する。

#### Exchangeの由来の欄は追加しない

今回の結論は、**受理のための新しい由来の欄は不要**である。Rustの書き出しはASTのBindStmtを読め、既存の交換スキーマのty欄は篩型を表せるが、現行のRustの書き出しはTy::Refinedでpanicする。以下の書き出しへの切り替えはR50の仕事であり、.15Lでは行わない。処理系が選んだ完成した束縛型t=R(a,u)を `node_ty(b.id)` から既存のbind/lastBindのtyへ書けば、Block.toSurfaceはそのまま通常の型付き構文を構成する。Leanのcheckerはソースの注釈の有無を知らなくても、このtとeの対応を再検査できる。署名の精密な行と同様に、型が書かれただけで真とは扱わない。

新しいLetSourceInfoはLeanのソース補完の仕様と例の構築に使い、JSONの受理フラグ・Sidecar・Check.Inputの信頼する欄へは格納しない。既存の型付き試料はlegacyのまま保持する。A2LのLeanの例は、この補助で完成したProgramに対して推論・checker・checkProgramAcceptedを実行する。Rust接続の例は、元のASTのtyの有無と書き出したtyを独立期待値へ照合し、交換器の受理だけで注釈の忠実な写しを保証したとはしない。

S/CheckPreparation.prepareのProgramの書き換えに、この補完を混ぜない。主なcheckProgram_soundは従来どおり渡された型付きProgramのprepare後の判断を結論し、A2Lのために結論を別の補完済みProgramへ変更しない。JSONの既存スキーマとcorpus/sidecarの版をA2Lだけのためには変更しない。実装でその欄が必要と判明した場合は、必要な具体的入力を示して計画を見直し、旧版の意味を黙って広げない。

#### A2Lで補完済み入力の受理を保つ規則（N1）

両推論器のjoinTypeは従来どおり両方向の型適合を先に試す。両方が失敗し、二型のcoreが構文で等しい場合は、篩を消した共通のcoreを返す。選ぶ枝に依存しない決定的な規則とし、Rust .20のjoin_type（違えば篩を消す）と合わせる。coreが異なる場合の既存の分岐は保つ。関数型の潜在効果が異なればcoreも異なるので、その場合は従来の効果の結合を使う。Lean内部のordinaryの互換候補は旧規則を保ち、旧入力の独立検査の成功を保持する。Rustが写す新しい規則はrelated側である。

branchFactsは、基のBoolの上の全ての篩の原子をTy.refinementPredicatesで内側から順に集め、p.open true/falseの各候補を作る。成功又は打ち切りの候補と、外部証明書が明示された候補を残し、生成しただけで証明できない候補は除く。残した各候補はboolHintsが同じ前提・番号で既存checkerへ渡す。腕のguardはPred.ofConjunctsで全原子の連言を作り、その型への適合を検査する。一層の連言と入れ子の入力の両方で、補完前からある枝の事実を保持する。宣言的規則は変更しない。ordinaryでは従来の枝の候補生成を保つ。

A2L・A3・A4では、G7の旧入力だけでなく、その成功全件のうち元の値の右辺を持つ通常名の束縛のboundTyをRへ補完した試験用入力でも、同じ外部証明書・予算で再実行して脱落0を要求する。`let k=1; let j=2; g(if c { k } else { j })` と、篩付きBoolの`let c=b`後の分岐を対照する。補完した型だけの検査や旧候補だけの成功で代用しない。.15L・.20・.29へこの規則を申し送る。

#### 追加する補題と、既存の主な言明への接続

新規 `S/LetBindingSourceSound.lean` と例のモジュールに次の補題を置き、既定のimportと公理監査へつなぐ。完全なLeanの署名はA2Lの実装で確定する。いずれも設計案であり、証明済みではない。

| 補題の仮名 | 前提・結論と供給源 |
|---|---|
| completeLetType_unchanged | originがwritten/legacy、対象外site、非値、関係なしの場合は結果=a。構文による分岐を計算して示す |
| completeLetType_idempotent / core / ranges | 二重補完の不変性、補完前後のcore・sort・範囲の添字の一致。A1の関係が型の基部や範囲を変えないことから得る |
| completeLetType_formation / support | aのAnnotationと実際の値の項・宣言表の適格性から、tのSorted/WF/Declaredと有限支持を構成する。metadataの正しさを追加の仮定にしない |
| completeLetType_typed | 既存のe:aの導出とAnnotation、実際のvalueOf?/toTerm?、A1の自動反射性の証明からe:tを構成する。trueのmetadataだけでe:tを与えない |
| completeLet_typed / completeLastLet_typed | e:tと実際のΓ.extend tの下の続きの導出から既存のB_Bind、又はB_LastBindを適用する。開いた側はAnnotationR・rangeCtx・値番号の移送を同じ形で保持する |
| completeLet_desugar_eq / completeLastLet_desugar_eq | 同じeとrestについて、boundTy=aとboundTy=tの脱糖は同一の項。desugarBlockがこの型を読まない定義から示す |
| completeBlock_desugar_eq | 対象の束縛を複数・入れ子で補完した本体も、全ての外側文脈・Position・opPrimについて同じ脱糖項。名前・値番号・評価回数・順序・範囲列を変えない構造帰納で示す |
| letBinding_checked | 自動生成の案内を両checkerが受理することを、実際の型・前提・論理会計で示す。健全性には既存のcheckBlockAt_soundとHasBlockQ.desugarを使い、別の公理で補わない |

十言明の字面とその展開先の信頼条件を変更せずに進められる見立てである。Source補完は未検査の型付き入力を作る側、型付けと性質1はその入力を再検査して保証する側として接続する。特に、元の型付き本体の「型付け」を補完後へ無条件に移す定理を仮定しない。旧受理の保持は第3.4節の互換経路と全件の実行で確認する。主な言明の前提・結論や信頼条件の追加が必要なら第5節の停止条件を適用する。

#### 例、完了条件、実装の順序

| 守る契約 | 受理する例・確認 | 断る例・追加しない関係 |
|---|---|---|
| 注釈なしの値の保存 | `let n=5; needPositive(n)`。nの型に元の5との関係を残す。正値への整数の含意には外部証明書が要る（既定のlogicProofだけでは閉じない）。反射性は自動生成する | `let n=0; needPositive(n)`。束縛自体は通常に受理し、後の正値の要求を断る |
| 明示注釈の契約 | `let n:Integer{v｜v=5}=5; needPositive(n)` | `let n:Integer{v｜0<v}=0`。`let n:Integer=5; needPositive(n)`も勝手に強化して通さない |
| localの値・shadow・番号 | `let n=5; let m=n; needPositive(m)` と、外のnを右辺に読む注釈なしshadow | 新しいmを元のnの位置へ誤って代入する案内、shadowの右辺が新しい自身を指す循環した関係 |
| 元の右辺が値の式か | 符号付きリテラル・Unit・引数なし構成子はA1のsortごとの規則に従う | 基の型しか返さない関数の呼び出し、括弧式、リストの式そのもの、constEへ展開する定数名は追加の関係なし。非値の旧受理は保つ |
| 対象外の束縛 | wildcard・パターン・builder・定数は既存の受理と型を保つ | source側の対象外siteをnamedとして扱う書き出しを、ASTとの対応の検査で捕まえる |
| 両推論器・期待型 | 同じ局所の例を閉じた関数、範囲変数のある関数、期待結果型を渡すinferBlockExpectedで確認する | 期待結果型の篩を局所のaへ流入させる形。外の値番号・範囲の添字の取り違え |
| sortと自動証拠 | A1で有効にした各sortの局所を保存し、反射性は外部証明書なしで検査する。FloatはNaN/±0の観測を保つ | sortなし・A1で未有効のsortは関係を付けず通常の型。別の値に等しい偽の型を書いた入力をcheckerが拒否 |
| 脱糖と旧受理 | 型の補完前後の脱糖項を同一と示し、B_PLANの成功全件を同じ証明書入力で再実行する | 本体・評価順・binder数の変更や、型の出力だけをテスト用に差し替えて正値の例を通す方法 |

A2LはA2の後、A3の前に一つの取り込みの段として置く。能動時間4〜8時間の内訳は、(1) Sourceの選別と型補完の補助、(2) 両coerce/推論と形成・型付けの補題、(3) 実入口の例と脱糖の同一性、(4) 写し・監査・申し送りとレビュー処置を各1〜2時間とする。Floatの束縛は一回ごとに7連言を加え、refineNormは重複を除かないため、letの連鎖による証拠・操作列の大きさと予算を短い試行で測って見込みへ反映する。最初の30〜45分でIntegerの局所の例を補完→両checkerへ通す最小入力と、Exchangeの既存ty欄の経路を試す。この試行は段の時間の内数である。

段の完了条件はGに加え、対象外条件の全行、閉じた/開いた両入口とinferBlockExpectedでの代表例、B_Bind/E_Refineの独立再検査、上記補題の公理監査、B_PLANの旧入力とRへ補完した試験用入力の成功全件の脱落0、元と補完後の同じ脱糖項、01-12/07-04の同じ変更での写し、.15Lへの対応表を満たすことである。補完が正値の利用を可能にする新しい例に、互換候補の成功だけを代用しない。A4ではこの段で追加した例も含めてa全体を再確認する。

## 4. b の設計

### 4.1 宣言的な規則の一般化

t を演算子の選択・許容判定に使う型として保ち、子の型 l、u と結果型 a を分ける。概略は以下である。D/B/opPrim/Q/Δ/C/Γ/Φ/R/p、名前・型引数・head の前提は全て既存のまま保持する。

```text
旧 E_Binary:
  lhs : t ! ε   rhs : t ! ε
  Γ' = bindParams Γ [t,t]
  ValsTel Γ' [var 1,var 0] (shift 2 s) r e
  Γ'; liftMany 2 Φ ⊢ r ≤ shift 2 a
  Eff.Covers Γ' (liftMany 2 Φ) (shift 2 ε) e
  Annotation Γ a
  ------------------------------------------
  binary o t lhs rhs : a ! ε

新 E_Binary:
  lhs : l ! ε   rhs : u ! ε
  Γ' = bindParams Γ [l,u]
  ValsTel / 結果の部分型 / 効果の被覆 / Annotation は同じ形で Γ' を使う
  allowed と opPrim と typeArgs は t を使う
  ------------------------------------------
  binary o t lhs rhs : a ! ε

旧 E_Neg:
  子の型・束縛の型・結論の型 = t
新 E_Neg:
  e0 : l ! ε   Γ' = bindParams Γ [l]
  ValsTel Γ' [var 0] (shift 1 s) r e
  Γ'; liftMany 1 Φ ⊢ r ≤ shift 1 a
  Eff.Covers Γ' (liftMany 1 Φ) (shift 1 ε) e
  Annotation Γ t
  Annotation Γ a
  neg t e0 : a ! ε
```

l/u から実 primitive の入力型への適合は ValsTel が検査する。元の t に篩を含ませて allowed を再帰的に通す設計にはしない。したがって `Operator.allowed` と `Operator.typeArgs` のコードを変える必要はない見立てである。新しいE_Negにも旧前提の `Ty.Annotation Γ t` を明示して残し、結果aのAnnotationと別に検査する。`Operator.allowed` の「篩付きの型は型付けの前に基の型へ戻す」というコメントは、「演算子の選択に使うtは基の型、実被演算子の型は別に保つ」へ改め、写しと同時に更新する。基の演算子の種類・型・typeArgs・opPrim の対応を落とさない。eq/ne の多相型引数も従来の t に基づける。誤った型の l/u で primitive を呼ぶ案内を拒否する例を置く。

`S/Rules.lean` と `S/OpenSurface.lean` を同じ形に変える。旧の規則の利用者には l=u=t、負号は l=a=t を渡せる。旧導出が新導出に埋め込めることを `binary_legacy`・`neg_legacy`（案）として証明する。単に既存の呼び出しがコンパイルするだけで旧受理の保持としない。

性質1は子を l/u で脱糖し、sequence_typed 又は direct_sequence_core の as を [l,u]/[l] として、同じ primitive の応用へ接続する。脱糖の項・評価順・実行時の算術を変える必要はない見立てである。新しい核の演算子規則や遷移を足さない。開いた側は rangeTy と型列の写像、bindParams、FullShiftMap の対応を合わせる。

### 4.2 標準の内部精密契約

設計者が決定したJ-L2aに従い、新規 `L/StandardOperatorPrecision.lean` と応答証明のモジュールを置き、整数に加えてCharacter・Decimal・Float二幅の比較まで精密化する。J-L2bに従い、**既存名の旧署名を保ち、別名の精密な行を追加する**。精密名の案は既存名へ `.refined` を付ける形（例 `%Integer.add.refined`）である。未実装の署名を公理として登録しない。ここでの「旧」は現在の完成表の署名、「新」は精密な行に置く設計案である。

| 演算 | 旧の結果型 | 新しい正常結果の契約と根拠 |
|---|---|---|
| 整数の大小比較（Byte を含む）、Character・Decimal・Float 二幅の大小比較 | Bool | `refined Bool (predicateIff (boolCond self true) p)`。p は StandardOrderResponse.predicate kind op (var 2) (var 1)。同じ二値の response_math から正常値の V_Refine を構成する |
| 整数の add | 基の整数型 | `refined base (eq (var 0) (add (var 2) (var 1)))`。同じ幅の正常応答の数値契約を使う |
| 整数の subtract | 基の整数型 | `refined base (eq (var 0) (add (var 2) (neg (var 1))))`。同上 |
| 整数の negate | 基の整数型 | `refined base (eq (var 0) (neg (var 1)))`。`NumericContracts.neg_normal` と実 δ の正常枝を使う |
| それ以外の算術、多相の eq/ne、String の大小比較 | 既存の型 | 汎用規則は使えるが、新しい精密契約をこの計画から捏造しない。既存の Pred/Term で表せる範囲との対応を一覧にする |

整数の対象幅は、既存の API が add/subtract を持つ七幅、negate を持つ既存の符号付き四幅である。Byte の大小比較は含むが、Byte の算術を新設しない。一般の乗算・除算・剰余を add/neg/scale だけで表せるとはしない。Float・Decimal の算術は丸めを含むので、整数の式の等号を流用しない。この精密化の範囲は J-L2a で設計者の判断を得る。

比較の精密化は `< <= > >=` の既存の各実名と比較の向きを保つ。Float の p は Pred.compare であり、真の枝と偽の枝の両方を実 δ の値から導く。NaN で `not (x > 0)` が真でも `x <= 0` は導かない。内部の値の束縛には a の floatFieldRelation を使い、比較の契約には IEEE の compare を使う。

署名は正常値だけを精密にする。既存の失敗の outcome、正常値の Ground/AdequateResult、範囲の閉性、型と行の全適格引数、効果と名前の整合も、旧応答と同じ引数から供給する。算術は公開の `StandardInteger.lean` の `StandardScalar.integerChecked_normal` から正常値の関係を導き（privateの `StandardArithmeticResponse.checked_math` を新規モジュールから参照しない）、あふれの既存の `.err "IntegerOverflow"` を正常値へ変えない。Stop に達した結果に V_Refine を要求しない。`x = Integer.max` の `x + 1` は、正常結果の関係の正しさと overflow の Stop を別々に確かめる。

完成表には新しい precision provider を署名・応答の組として追加する。旧名は旧provider、精密名は新providerを読む。精密名のδは、同じ実引数を対応する旧名の実δへ渡す名前の変換だけを行い、正常・失敗・Ground・範囲の条件を保つことを証明する。StandardModelSignatures の Primitive、支持、応答の組立て、Completion、StandardModel.core と標準本体の型付け、名前の一意性・対応の全読者を追う。既存の FunctionNameMap/PublicNames の `.refined` の前例は命名の参考であり、primitiveの新名が自動で対応するとの根拠にはしない。ExchangeのCanonicalNames、名前の閉包と合成表の対応も明示的に確認する。

B1では、精密署名を読む模型について既存のCoreAssumptionsの `sig_scoped`・`ResponseAssumptions`・`NormalRangeAssumptions` まで証明し直す。局所のresponse_mathだけの成功で完成表の信頼条件を充足済みとはしない。これらを新しい仮定として受け取る欄は追加しない。

精密名での例も完成表の同じ行を使うことを受け入れ条件にする。精密providerだけの小さい表で例が通っても、完成表への接続の代わりにしない。既存名の署名をその場で変えるJ-L2bの代替案なら、旧署名を使う全本体・補題とRust側の同じ名前の署名を合わせる必要がある。

### 4.3 交換の署名照合と .30 の接続

**取りまとめの判断（N3、2026-11-14）：交換の書き出しはR50まで旧版を保つ。** .15Lと.30は型検査の内部だけを変える。.30では精密名の組込みの登録・実δへの接続・型スキームと内部のOPERATORSの参照先を合わせる。交換用のoperators()と組込み署名の書き出しは旧名・旧署名を保ち、Rの型の書き出しもまだ有効にしない。

B1で旧名を残したまま66名の精密な別名を完成表へ追加し、Leanの精密な例は別名を選ぶ。B6では旧Rust出力が旧名の旧署名へ一致することを全比較で確認する。R50でRの型・演算子名・組込み署名の書き出しをまとめて切り替え、新しい本番出力の全比較を行う。.15L/.30の内部の成功をこの新出力の接続の成功とは報告しない。未接続の期間は.15L/.30の内部受け入れからR50の切り替えまでであり、旧交換に意図的な失敗期間を作らない。型検査の新しい出力を旧書き出しが誤って読む経路がないことも各単位で確認する。

既存名をその場で精密化する案では、**bの候補を受け入れてから .30 の組込み署名・書き出しを接続するまで**、旧Rust出力との結果型の不一致が予想される。実時間は .30 の再計画と実測に依るので不明である。その間は候補を隔離し、san_benitoにはbと接続済み .30 をまとめて取り込む。LeanのGの成功を全比較の成功としない。別名案でも部分的な改名を先に接続すれば新名の未登録・署名不一致になるので、そのような取り込みは行わない。

結果の申し送りには選んだ案、b受け入れ版、接続前・接続後の版、下表から実際に変更した名前、予想と実測の不一致、全比較の終了値を記す。既存名変更案の不一致の完全な予定一覧は以下である。J-L2aの整数限定案は最初の8行の50名、拡張案は全12行の66名を対象とする。別名案の精密名は、対象の各名前に `.refined` を付けたものとする。

| 型 | 大小比較の既存名 | 算術の既存名 |
|---|---|---|
| Integer | `%Integer.less`, `%Integer.lessOrEqual`, `%Integer.greater`, `%Integer.greaterOrEqual` | `%Integer.add`, `%Integer.subtract`, `%Integer.negate` |
| Integer8 | `%Integer8.less`, `%Integer8.lessOrEqual`, `%Integer8.greater`, `%Integer8.greaterOrEqual` | `%Integer8.add`, `%Integer8.subtract`, `%Integer8.negate` |
| Integer16 | `%Integer16.less`, `%Integer16.lessOrEqual`, `%Integer16.greater`, `%Integer16.greaterOrEqual` | `%Integer16.add`, `%Integer16.subtract`, `%Integer16.negate` |
| Integer32 | `%Integer32.less`, `%Integer32.lessOrEqual`, `%Integer32.greater`, `%Integer32.greaterOrEqual` | `%Integer32.add`, `%Integer32.subtract`, `%Integer32.negate` |
| UnsignedInteger16 | `%UnsignedInteger16.less`, `%UnsignedInteger16.lessOrEqual`, `%UnsignedInteger16.greater`, `%UnsignedInteger16.greaterOrEqual` | `%UnsignedInteger16.add`, `%UnsignedInteger16.subtract` |
| UnsignedInteger32 | `%UnsignedInteger32.less`, `%UnsignedInteger32.lessOrEqual`, `%UnsignedInteger32.greater`, `%UnsignedInteger32.greaterOrEqual` | `%UnsignedInteger32.add`, `%UnsignedInteger32.subtract` |
| UnsignedInteger64 | `%UnsignedInteger64.less`, `%UnsignedInteger64.lessOrEqual`, `%UnsignedInteger64.greater`, `%UnsignedInteger64.greaterOrEqual` | `%UnsignedInteger64.add`, `%UnsignedInteger64.subtract` |
| Byte | `%Byte.less`, `%Byte.lessOrEqual`, `%Byte.greater`, `%Byte.greaterOrEqual` | なし |
| Character | `%Character.less`, `%Character.lessOrEqual`, `%Character.greater`, `%Character.greaterOrEqual` | なし |
| Decimal | `%Decimal.less`, `%Decimal.lessOrEqual`, `%Decimal.greater`, `%Decimal.greaterOrEqual` | なし |
| Float | `%Float.less`, `%Float.lessOrEqual`, `%Float.greater`, `%Float.greaterOrEqual` | なし |
| Float32 | `%Float32.less`, `%Float32.lessOrEqual`, `%Float32.greater`, `%Float32.greaterOrEqual` | なし |

直接の標準署名照合を行うExchange/CheckInputの各入口は、この参照閉包に上記の名があれば結果型の不一致を報告する。builtinCheckを含むcheck-formal.sh全体で終了値と失敗入口を採取する。builtinCheckのvalidate自体をStandardModelとのShapeEq照合と同一視せず、どの入口が実際に失敗したかを記録する。

### 4.4 検査器・案内・推論

| 対象 | 変更 |
|---|---|
| `CheckGuide.lean` の Hints/Guide と Rule | Rule の E_Binary/E_Neg は保つ。既存の typeLists に束縛の型を保存する。二項は types=[r]・typeLists=[[l,u]]、負号は types=[r]・typeLists=[[l]] とする。負号の結果 a は検査入口の期待型であり、r と混同しない |
| `CheckNoRangeClauses.lean`・`CheckOpen.lean` | typeLists の長さを二項2・負号1と検査し、l/u による子の検査、bindParams、ValsTel、結果の部分型、被覆と Annotation を全て再検査する。負号の rawTyEq t a を外し、r ≤ a.shiftV とt/a両方のAnnotationを残す |
| `CheckExprCollectionSound.lean`・`CheckOpenExprCollectionSound.lean` | binary_step/neg_step を新規則に合わせる。案内の型列の支持・形成を確認し、結果の健全性を子の型の取り違えで構成しない |
| `CheckInfer.lean`・`CheckOpenInfer.lean` | .binary/.neg の子の推論型を保持し、a の値の強化を適用して [l,u]/[l] を束縛する。primitive の署名の r を得て outerTypeWithValues で外へ出す。両側とも exprAs を構成する |
| `CheckInferCertificates.lean`・`CheckInferRequests.lean`・`CheckDiagnostics.lean` | 新しい案内の番号と問い合わせを一致させる。論理証明書は入力可能な有限証拠と、生成した候補の独立再検査に限る。unknown を成功へ変えない |
| `branchFacts`・`boolHints` | 宣言的規則を保ち、A2Lで基のBoolの上の全層からp.open true/falseを得る。精密なBoolでもこの処理を使い、入れ子と一層の連言を実入口で確認する |
| 全ての構造的な帰納・変換の読者 | OpenSurface.rebuild、ScopedProof、OpenSurfaceScoped、性質1、predicate の導出の解析・投影・simulation の演算子の腕を検索し、増えた子の型と結果型を保持する。旧 t=t の等式を暗黙に利用している証明を残さない |

両被演算子が値の式の場合は第3.3節と同じretainableLayerを使い、trueの層に自動生成の証明を付け、falseの層は除く。被演算子が値の式でない場合、外へ返す演算子の型の計算では従来の outerType を用い、被演算子のスロットを参照する頂上の層を除く。片方だけ値の式の場合も、この保守的な扱いを既定とする。層が移せないために既存プログラムを断る処理にしない。期待型への exprAs は実際に型付けた子の契約の下で検査できるが、非値の式を元の項として Φ に追加しない。括弧や一般の呼び出しを valueOf? に加える変更は今回行わない。

## 5. 言明・規則・信頼条件の監査

主な十言明は以下を開始版へ比較する。前提・結論のトークン列を同一に保つ。コメントとコード外の空白だけを除く比較とし、型別名や Statement の本体を変更して同じ字面を装うことを認めない。

| 場所 | 対象 |
|---|---|
| `R/MainTheorems.lean` | preservation、steps_preservation、progress、step_sound、initial_typing、step_target_sound、reachable_target_sound、reachable_target_sound_event |
| `S/Theorems.lean` | desugar_typed |
| `S/CheckProgramSound.lean`（CheckTables 名前空間） | checkProgram_sound |

a ではこれらの証明の前提となる宣言的判断を変えず、既存の E_Refine/E_Sub と checker を使う。b では子の型と束縛の型を合わせて sequence と primitive 応用へ写すため、性質1の公開言明を保てる見立てである。核の型付け・StateTyE・StartCondition・遷移の変更を要する理由は見つかっていない。checker の出力する判断は一般化されるので、字面の保持に加えて、変更した規則から同じ核の判断を構成する証明をレビューする。

監査の対象には、十言明が展開する MainStatements、ProgramGuarantees、CheckedUnder、Input.Sound、DefSupport/ImplSupport、Builtins.ValueAssumptions/CoreAssumptions とその全構成要素を含める。仮定の数や前提を別の構造体へ移すことも差に数える。b の精密 provider は同じ既存の信頼条件を実際に充足する証明を新たに与えるものであり、新しい Assumptions の欄を追加するものではない。

補助定理は、a の関係の反射性・Sorted/WF/Declared・項置換の持ち上げ、b の新規則の性質1・形成・legacy 系・checker の健全性・精密署名の応答の証明を主な監査対象に加える。effect_soundness、surface_effect_soundness、surface_guarantees、checkProgramAccepted_guarantees、標準模型・外部の証人への依存も確認する。LMR の既存689対象を削らず、新しい定理を共通の監査対象へ追加する方針とする。

主な言明の前提・結論の変更、新しい公理、新しい Builtins.*Assumptions、結論の弱化が必要になった場合は、その段の変更を受け入れず停止する。必要な差、証明できない前提、代替案と影響を結果へ記し、設計者へ判断を戻す。今回決定したJ-L1・J-L2a・J-L2b・J-L3は、これらの停止条件が既に成立したとの報告ではない。A2LのSource補完は型付き入力を作る補助として設計し、十言明の前提・結論と既存の信頼条件を変えない見立てである。

## 6. 段取りと検査の割り当て

### 6.1 各実装段の完了条件 G

LMR第4節のGを次の形で適用する。設計者の決定に従い、aはA2Lを含む五段、bは六段、計十一段である。レビュー・処置・受け入れを各組の最後に含める。規則とその読者を変更途中の状態で取り込まない。

1. その段を含む既定の八ターゲットの lake build が終了0で、sorry の警告がない。単一モジュールの成功だけで閉じない。
2. 全 formal の sorry/admit がなく、axiom 宣言を追加せず、主な補題に sorryAx と許可外の公理の依存がない。#print axioms の印刷命令と出力件数を照合し、複数行を含む依存名を抽出して propext・Classical.choice・Quot.sound だけであることを機械検査する。
3. 十言明と信頼条件の開始版との比較、変更した規則・案内・証明の旧と新、各前提の供給源を結果へ残す。新規ファイルも既定の import へつなぐ。
4. 形式化した定義を変えた段で、01-12 と07-04の該当の写しを同じ変更で直す。規則が変わったのに最終段まで写しを旧状態にしない。
5. 受理・拒否の例は、推論が案内を返し、独立 checker がその案内を実際に検査する境界に置く。組の最終段では checkProgramAccepted を通す代表例を持つ。拒否は支持・名前・形成の欠けによる別の失敗で代用しない。unknown と反証・未証明を区別する。
6. 能動時間、build等の待ち、レビュー待ち、終了値、最大常駐量（未取得ならその旨）、実行 argv と基準版を記録する。生ログが200 KBを超える場合は大きさとSHA-256を残し、最終の証拠を work/ のリンクに依存させない。
7. aのA4とbのB6の各完了条件として、B_PLANでcheckProgramAcceptedを通った**全ての既存例・試料**が、同じ外部証明書の入力・予算で引き続き通る。A1の初回build後に基準版の受理を実測し、入力・証明書のハッシュと全件の成否を `baseline-acceptance.json`（案）へ固定する。除外・試料の削除・証明書の差し替えを合格の理由にしない。aの受け入れで追加した例もbでは保持する。基準版自体が失敗したものは失敗と理由を別に報告する。A2L・A3・A4では、同じ成功全件を第3.5節の規則でRへ補完した試験用入力でも再実行し、脱落0を要求する。
8. 推す別名案では、B6で旧Rustの出力と新Lean候補のcheck-formal.sh全体が基準の成功を保つことを確認する。R50でR・精密名・署名の書き出しを切り替えた後に新しい本番出力で確認する。.15L/.30は型検査の内部だけを変える。既存名変更案を選んだ場合、Gの全既定buildの成功と交換不一致を区別し、隔離した候補の予想される失敗の名前・入口を記録する。接続した版をsan_benitoへ取り込む条件は全比較の成功である。

### 6.2 段ごとの変更・完了条件・見込み

時間は能動時間であり、検査の実行待ちと独立レビューの待ちを含まない。下表は決定済みの66名・別名追加・letの関係保持の見込みである。各段のGと固有の条件をともに満たして取りまとめへ渡す。第8節の判断は回答済みであり、レビューは終了し、今回の依頼でA1の開始が了承された。後続段は別依頼で行う。

| 段 | 変更と固有の完了条件 | 能動時間 |
|---|---|---:|
| A1 | 基準版の受理一覧を採取し、反射的な関係、有限補題と自動の証明書生成、valuesだけの項置換と持ち上げの補題を追加する。最初の30〜45分で開いたFloatの反射性の自動生成を試す。生成できないsortは有効化しない。G、写し、早期レビューまで | 1時間30分〜3時間 |
| A2 | 両推論器のSequence、指定位置のBindingMode、R2の同じR(a,t)による束縛、旧候補を保持する経路を変更する。needPositive・名前付き引数・list・recordを確認する。builder/spread/interpolation/固定式は強化しない。型と案内を一つの関数で返すかisSomeの一致を証明する。旧受理保持に必要なら案内の受理の一般補題も加える。閉じた側とCheckOpenInfer側の実入口の例をそろえる。G | 1時間30分〜3時間 |
| A2L | 第3.5節のLetSourceInfo・型の補完・両coerce/推論・補題・実入口の例をそろえる。注釈なしの通常名と元の値の式だけを対象に、型付きbindのtyへRを置く。B_Bind/E_Refineを保ち、Exchangeの新欄は追加しない。脱糖項の同一性と旧受理全件、写し・監査・.15Lへの申し送りまでGで閉じる。最初の30〜45分でIntegerの最小入力を試す。A2後・A3前 | 4〜8時間 |
| A3 | retainableLayerと全域な証明書生成、outerTypeWithValuesとexprAsを接続する。条件外の層を除いて受理を保ち、番号・callee・入れ子の従来候補を対照する。G | 2〜4時間 |
| A4 | aの実入口の新しい例とB_PLANの受理全件を照合する。十言明・公理・写し、独立レビューと処置、証拠照合・設計者の受け入れを終える。aだけでGをそろえて.15/.16へ渡す | 1〜2時間 |
| B1 | 精密署名と全実応答、別名の登録と実δへの接続、旧名の保持、完成表の充足をそろえる。最初の45〜60分で整数addとFloat比較の一例と名前の読者を試す。Gと早期レビューまで | 7〜13時間 |
| B2 | E_Binary/E_Neg、tのAnnotation、全構造的読者と性質1を一般化する。旧導出の系、同じ脱糖、主な言明・信頼条件を監査する。Gと早期レビューまで | 3〜6時間 |
| B3 | 両checker、typeLists、binary_step/neg_stepを変更し、型列・sort・適合の誤りを拒否する。G | 2時間30分〜4時間30分 |
| B4 | 両推論器とexprAs、retainableLayer、自動生成と互換候補を接続する。非値や移せない層を除いて旧受理を保つ。G | 2〜3時間30分 |
| B5 | 真偽の枝・算術・Stop・NaN、旧名/精密名それぞれの実入口を確認する。交換の旧入力と別名追加の両立、写しと.30への接続表をそろえる。G | 3〜6時間 |
| B6 | bの新しい例とB_PLAN/aの受理全件、旧Rust出力との全比較、十言明・公理、独立レビュー・処置・証拠照合と設計者の受け入れを終える。Gをそろえ.30へ渡す | 1時間30分〜3時間 |
| 計画のレビューと実装開始の受け入れ | 決定の反映とA2Lの具体化をレビューし、設計者が実装の開始を了承する。独立担当の時間は本計画では見積もれない | 不明 |
| 各段の全既定build・公理監査の待ち | 再構築の範囲に依存する。初回は約25分、以後は一段1〜30分を仮置きする。監査は別に1〜5分/段を仮置きする。全て40分のコマンド上限の下で行う | 能動時間外 |
| a/b の独立レビューの待ち | 取りまとめが担当を決める。レビューを省略して受け入れない | 不明 |
| Rustの.30の追加作業と接続 | 契約範囲・内部名・組込みスキーム・内部のOPERATORS・実δ接続（両書き出しはR50）を第7.1節の案別の追加幅で再計画する。既存.30の60〜90分の枠には収まるとしない | 本計画のLean時間外。追加幅は第7.1節 |
| 全比較の実行待ち | B6で旧出力との互換、R50で新しい本番出力と最終関係状態を確認する。所要は不明で、接続前に短い署名照合から見積もる | 能動時間外・不明 |

### 6.3 例と拒否の理由

以下は完成したソースコードではなく、実装時に elaborated surface と有限の証拠へ具体化する入力の略記である。各表の一行を一つの契約とし、同じ主張を各層で重複検査しない。旧版の実入口での拒否の再現と新候補の受理を、同じ入力・支持・宣言表で比較する。改造前に断るべき入力は改造後にも断ることを確かめる。

| a の契約 | 受理する例 | 断る例・区別するもの |
|---|---|---|
| 裸のリテラルと基の型 | needPositive(1) | needPositive(0)、wrong sort。頂上の篩が真でも基の型への適合がないものは断る |
| 名前付き引数の同時代入 | f(n:Integer,x:Integer{v｜v<n}) へ f(x:1,n:2) | f(x:3,n:2)。二つの別の呼び出しのスロットを混ぜた証明書も拒否 |
| リストの要素 | [1,2] を List[Integer{v｜0<v}] へ渡す | [0]、内側に篩を満たさない要素。リストの式そのものを valueOf? であるとはしない |
| record の欄・構成子・pipe | 正の欄へ裸の1を渡す。pipeの左辺の1を正の引数へ渡す | 0 の欄、不適合な型の欄。record の全体の篩と欄の検査は別々に確認 |
| 注釈なしの値の局所（A2L） | `let n=5; needPositive(n)`、`let m=n`、通常名shadowをSource補完から実入口まで確認する | 0からの正値、書いた注釈の勝手な強化、非値・パターン・builder・定数への追加の関係。第3.5節の各行と脱糖の同一性も確認する |
| 結果型の閉じ方 | 値の引数に依存した結果を、注釈なしの束縛後も元の値の項に依存する篩として使う | 非値引数のスロット漏れ、入れ子の篩の不正な番号、二重置換で元のlocalを別のlocalへ変える候補 |
| Float の観測関係 | NaN を新しいスロットに束縛しても矛盾しない。正負のゼロの分類を保存 | NaN だから任意の篩が成立する導入、比較等号だけによる正負のゼロの分類の移送 |
| data・容器・sortなし | 列挙した構成子判定、対応する測度。関数引数等は通常の型付けを保つ | 構成子の一致だけから欄の値の一致、長さの一致だけから要素の一致を導く候補 |

| b の契約 | 受理する例 | 断る例・区別するもの |
|---|---|---|
| 比較から真の枝へ | Integerのxについて if x > 0 の真の枝で needPositive(x) | 同じelseの枝で needPositive(x)。条件型のp.open falseを落とさない |
| 線形整数算術 | let y:Integer{v｜v>x}=x+1、x-1の対応する関係 | x+0へ v>x を要求する形。証明書で部分型の全葉を満たさなければ断る |
| 正常とStop | x+1の正常結果はxより大きい | 最大値での実δのoverflow/Stopを正常値の存在の証明にしない。受理が停止性を保証すると解釈しない |
| 一般の負号 | 負号のAST negへlocalを渡し、結果が -x に等しい契約を使う | signed literalのnegIntだけを検査して一般負号が済んだとしない。不正な子のsortも拒否 |
| 非値の被演算子 | 非値の式の比較・算術自体は基の結果型で受理する | f()>0から、別のf()の結果又は任意の外側localへの正値の事実を作る形。推論した外側の型に引数依存の層が残らないことも確認 |
| Float二幅 | NaNとの大小比較の真偽を実δ・compareの契約と照合する。非NaNの対照例を持つ | not(x>0)からx<=0への誤変換、NaNの比較等号を反射的な導入へ使う候補。±0・±Infinityも同じ表に入れる |
| 範囲と効果 | 外側に範囲変数がある関数内でも値番号だけを置換する | 範囲をTopに変える、効果の被覆を省く案内。LMRの節境界の被覆の例も保持する |

受理の代表例は自明な空のプログラムだけでなく、同じ有限表と本体について推論・checker・checkProgramAccepted を実行する。反射性とretainableLayerがtrueの層の移送は、外部証明書なしに自動生成する。一方、利用者の期待型への一般のintegerの含意には、独立に作った正しいExchangeCertificateを供給してよい。両者を混同しない。各有効sortの開いた局所の反射性、既存の非空証明書の互換、条件外の層を除いて旧プログラムが通る例を追加する。J-L1の具体例の表とG7の全件照合もa/b双方の完了条件である。

例を追加する際には test-audit の四問に回答する。主な持ち主は実入口であり、案内の検査器の局所拒否は案内の改ざんという別の危険に限る。原子の支持の不足で拒否した例を、含意を誤って受理しない証拠に数えない。

### 6.4 コマンドと証拠

実装段で使うコマンドはこの節へ集約する。`<記録>` は本ディレクトリ、`<段開始版>` は取りまとめが各段の開始時に固定する完全IDである。A1の開始版は`7917665f8dfb15ecde8c17570a1058f1636bacdb`とするが、取り込みによって変われば取りまとめが記録を更新する。既定buildと単独の検査を同じ生成物へ並行実行しない。

| 目的と時期 | コマンド・方法 |
|---|---|
| 初回の生成物の準備 | cwd=formal、`lake build` を一度だけ実行して記録する。実装開始後に行う。今回の計画では未実行 |
| 途中の局所型検査 | cwd=formal、`lake env lean -M 12288 <file>`。一ファイルの検査は必ずこの形にする |
| 各段末の自動選択の確認 | repo根で `scripts/check.sh --level work --base <段開始版> --dry-run`。選択と固定集合を照合する |
| 各段末の全既定八ターゲットと穴の警告の拒否 | repo根で `scripts/check.sh --level work --base <段開始版> --only formal_build` を一度実行する。内部は cwd=formal の lake build。自動選択で追加が必要なら理由とともに指定へ加える |
| 公理の依存 | cwd=formal、`lake env lean -M 12288 <記録への相対パス>/axioms.lean`。実装時にLMRの共通入力を本ディレクトリへ写し、新しい対象を追加する。印刷命令・結果の件数と許可リストを監査する |
| 穴・新しい公理宣言 | repo根で `rg -n -e '\bsorry\b' -e '\badmit\b' formal --glob '*.lean' --glob '!**/.lake/**'` と `rg -n '^\s*.*\baxiom\b' formal --glob '*.lean' --glob '!**/.lake/**'`。命中は本文を読んで宣言とコメントを区別する。一致なしの終了1を成功とし、終了2は道具の失敗として扱う |
| 言明・構造・写し | 実装時に `audit-signatures.py` と `audit-structure.py` を本ディレクトリへ作る。開始版の git show と未追跡を含む候補を比較する。LMRの監査器の段Nの基準を流用して今回の開始版との比較を省かない |
| 改造前の受理の保存 | 実装時に `audit-acceptance.py`（案）で基準版の全例・試料とcheckProgramAcceptedを通る対象を列挙し、入力・証明書・予算と結果を保存する。A4/B6で同じ入力を全件再実行し、成功対象の脱落0を要求する。基準版の別名名前空間等を使う再現入力は本ディレクトリに保存する |
| 交換の接続と最終状態 | repo根で `scripts/check-formal.sh` 全体。B6の別名追加と旧出力の互換、R50の新しい本番出力への切り替えと最終状態で実行又は条件を満たす成功を引用する。同じ接続の全比較を各段で反復しない |
| スコープと空白 | `git diff --check`、`git diff <段開始版> -- formal docs/design`、未追跡ファイルの明示的な一覧。新規ファイルも控えと監査へ含める |
| 01-spec の既存 text 例を変更した場合だけ | repo根で `cargo test --test spec_examples`。説明・規則の写しだけならRustの全libは追加しない |

work の入口が成功時の build の生ログを保存しない場合だけ、LMR と同じく、先に全既定 lake build の終了値・生ログ・時間・最大常駐量を記録器で取得し、work はキャッシュの確認とする。その場合は二実行の理由を残す。通常は同じ全体検査を別名で重ねない。

全コマンドに40分の外側上限を設け、超えたらプロセス群を停止して報告する。単独検査にもメモリ上限を付ける。`.lake` は消さない。生成物の共有による競合が起きた LMR 段18の教訓から、build は直列とし、import の変更を済ませてから全体のグラフを構築する。計画段階の検査はリンク・対応表・時間の和・書き込み範囲・空白の確認であり、この実装段の G を満たしたとはしない。

### 6.5 写しと Rust との接続

| 時期 | 01-12 の同じ変更に含める写し | 07-04 と後続の検査 |
|---|---|---|
| A1 | 篩を含む表層の検査と受理の節に、観測関係・反射性の有限補題・項置換の定義 | 対応するモジュールと、開いた関係・観測の限界を追加 |
| A2 | 値を新たに束縛する位置、E_Refineを選ぶ案内、ソース順と契約順の対応 | 推論が関係を作る位置と、sortなしの扱いを対応表へ追加 |
| A2L | 注釈由来と対象の構文判定、SourceからboundTyへの補完、既存B_Bind/E_Refineの再検査、補完前後の同じ脱糖 | LetBindingSourceとその補題・例を対応表へ追加。Exchangeに由来の新欄を追加しない根拠と、Rustの.15Lが未接続であることを記す |
| A3 | 元の層のretainableLayer判定→条件外の層の除去→残す層の項置換→外側の番号への移し、互換候補・入れ子・exprAs | Rustはまだ未接続と書き、a受け入れで.15/.16へ判定を申し送る |
| B1 | 内部精密契約、旧名/精密名の対応と実δの正常応答、失敗の扱い | 完成表の充足を追加。演算子の内部署名は.30で接続し、両書き出しはR50で切り替える |
| B2 | E_Binary/E_Neg、tのAnnotation、および同じ脱糖の説明。Basic.leanのallowedのコメントも更新 | 性質1、閉じた/開いた判断の対応行を更新。核の規則は不変と確認 |
| B3/B4 | 演算子の案内の型列と検査、推論型、非値の場合の忘却 | 閉じた/開いた checker の健全性と依存の境界を更新 |
| A4/B5/B6 | それまでの写しとの突き合わせ。未実装の先の内容は設計書へ書かない | .15/.16/.30・R40・R50の担当と時期、未接続の契約を結果へ残す |

Leanの各組の受け入れは、定義・言明・仮定の独立レビューとGの証拠を必要とする。Rustの.15/.16/.30の実装・検査は取りまとめが担当し、bのB6では別名追加と旧出力の互換、.30では型検査の内部だけを変え、R50でRと精密な演算子・署名の書き出しへの切り替えを全比較する。既存名変更案の隔離期間は第4.3節に従う。R50の最終状態の全比較、改造全体のchangeと公開候補のreleaseを、この先行作業のGだけで完了扱いにしない。

## 7. 見込みと処理系への申し送り

### 7.1 時間の見込みと実績の根拠

LMRの結果の段ごとの「所要」を再読し、以下の外側の経過を確認した。出典は全て [LMR results.md](../../r10a/lmr-codex/results.md) の同名の段の所要・最終照合であり、能動時間の実測へ読み替えてはいない。開始前の資料再読や独立レビューの待ちが含まれない行がある。段12a・13・18は結果作成より後の最終照合までを採った。段00・10a・13は記録の概数である。

| 根拠ID・段 | 記録した区間の外側の経過 | 今回の見込みに使う範囲 |
|---|---:|---|
| E00・00 | 約28分 | 供給点・証拠の接続 |
| E01・01 | 52分18秒 | 定義・移送の準備と全体build |
| E02・02 | 40分40秒 | 注釈の正規化・型付け |
| E03・03 | 約41分48秒 | 値代入と全読者の変更 |
| E04・04 | 36分47秒 | 規則の条件・代入 |
| E05・05 | 1時間3分55秒 | 範囲を束縛する規則と移送 |
| E06・06/07 | 28分41秒 | 本体・形成・保存・進行 |
| E08・08/09 | 31分41秒 | 操作の署名・節と主定理 |
| E10・10 | 26分12秒 | 表層構文と全走査 |
| E10a・10a | 約28分 | 相互帰納の添字化 |
| E11・11 | 20分18秒 | 表層の性質1 |
| E12a・12a | 約31分18秒 | 操作と入れ子の性質1、最終照合まで |
| E12b・12b | 41分6秒 | 全読者・言明の再監査 |
| E13・13 | 約22分 | checkerの健全性、最終照合まで |
| E14・14 | 38分10秒 | 操作・入れ子のchecker |
| E15・15 | 25分36秒 | 例・拒否・写し・申し送り |
| E17・17 | 15分57秒 | レビュー処置・全監査 |
| E18・18 | 公理照合まで1時間8分13秒、最終照合まで1時間12分33秒 | 開いた規則・推論・checker・例。初回の全体再build約29分41秒を含む |
| 集計 | 最終照合を採る上の18区間の和は約10時間45分 | 段16の独立レビュー、記録開始前の再読等は含めず、未計測の時間を0と断定しない |

記録された区間内の能動時間は、その区間の外側の経過を超えない。したがって、能動と待ちの厳密な分離がなくても、LMRの見込み35〜67時間より記録された作業が大幅に短かった事実は読み取れる。detail第6節の「見込みの3〜4倍になった」はこの段別記録からは裏付けられず、本計画の上端を大きくする根拠に使わない。別の改訂前の見込み等との比較を意味するかは未確認であり、取りまとめへ表の根拠とともに訂正を申し送る。

前回の改訂では、初稿のa 12〜22時間・b 32〜64時間の上端を引き下げ、A2Lを含まないaを6〜12時間、66名の別名追加を行うbを19〜36時間とした。今回は設計者のJ-L3の決定によりA2Lの4〜8時間をaへ加える。A2Lは既存の型付きbindを構成する補助とし、新しいExchangeの由来の欄や規則を設けないため、前回の追加の幅を維持する。元のaの四段とbの六段を減らして追加分を隠さない。

決定後の段ごとの能動時間は以下である。build・全比較・独立レビューの待ちは別とする。

| 作業 | 段 | 能動時間 | 主な内容 |
|---|---|---:|---|
| a | A1 | 1時間30分〜3時間 | 観測関係・自動の反射性証拠・項置換の補題 |
| a | A2 | 1時間30分〜3時間 | 引数・要素・欄とR2の対応、互換候補 |
| a | **A2L** | **4〜8時間** | 注釈なしの値の局所の型の補完、両検査、脱糖・例・写し・監査 |
| a | A3 | 2〜4時間 | 層の構文判定・保持する層の証拠・閉じ方 |
| a | A4 | 1〜2時間 | aの受理全件、レビュー処置と受け入れ |
| **a計** | **5段** | **10〜20時間** | A2L以外の四段6〜12時間に、A2Lの4〜8時間を加えた |
| b | B1 | 7〜13時間 | 66名の精密契約・別名・完成表と全実応答 |
| b | B2 | 3〜6時間 | 演算子規則と性質1 |
| b | B3 | 2時間30分〜4時間30分 | 両checkerと健全性 |
| b | B4 | 2〜3時間30分 | 両推論器、層の保持と互換候補 |
| b | B5 | 3〜6時間 | 例・交換の互換・写し・接続表 |
| b | B6 | 1時間30分〜3時間 | 全監査・旧受理・全比較・レビュー処置と受け入れ |
| **b計** | **6段** | **19〜36時間** | 決定した66名・別名の追加。前回から変更なし |
| **合計** | **11段** | **29〜56時間** | aの10〜20時間とbの19〜36時間の和。A2Lを二重加算しない |

A2Lの4〜8時間の内訳と短い試行は第3.5節に定めた。Sourceの補完を新しい型付き構文の規則や信頼条件にしない設計で進め、試行の結果で残る証明・読者数を再見積もりする。Rust側の新しい.15Lには追加2〜4時間を仮置きし、既存の.15と.30の枠へ混ぜない。Rust・測定・全比較の実行待ちはこのLean合計の外である。

J-L2a/J-L2bの決定は拡張66名・別名追加で確定した。以下は比較した案の時間の記録であり、現在の作業範囲を選び直す表ではない。既存のRust .30（60〜90分）に**追加で必要となる作業**も併記する。Rustの数字は取りまとめが詳細化するための幅であり、Lean時間へ加算しない。

| J-L2a：範囲 | J-L2b：場所 | bのLean能動時間 | .30へ追加するRustの能動時間と変更 |
|---|---|---:|---|
| 整数限定50名 | 既存名で精密化 | 14〜26時間 | 2〜4時間：OPERATORSの名は保持、型スキーム・組込み署名の書き出しと対応する出力を同時変更 |
| 整数限定50名 | 別名を追加 | 17〜32時間 | 4〜8時間：上記に加えて別名の宣言・実δへの接続、OPERATORSとその書き出し、名前の対応を変更 |
| 拡張66名 | 既存名で精密化 | 16〜30時間 | 3〜6時間：上記の署名・出力をCharacter・Decimal・Float二幅にも実施 |
| 拡張66名 | 別名を追加（決定） | 19〜36時間 | 5〜10時間：66名の別名・実δへの接続、OPERATORS、型スキーム、二つの書き出しと名前の対応 |

整数限定案はB1の精密応答の対象を減らす分だけ、拡張案から2〜4時間を引く。既存名案は別名の登録・名前の読者・旧名との併存の確認が減る分だけ、別名案から3〜6時間を引く。既存名案で避けられない隔離・統合の作業はその枠に含める。Character・Decimalは元の要件を超える追加である。Floatを精密化しない整数限定案では、通常のFloat比較のNaNの健全性・旧受理は検査するが、Floatの結果の篩を外へ保存する作業は未実施として残る。この範囲の変更を設計者が了承しなければ、整数限定案でbの全要件を閉じない。

最初の短い試行は各段の内数とする。A1の30〜45分、A2Lの30〜45分、B1の45〜60分で、自動反射性、注釈なしの局所の型の補完、精密応答・名前の読者の一例をそれぞれ試す。A1/A2L後にa、B1/B2後にbを再見積もりする。各段の上端の2倍を超えたら気付いた時点で原因・残る証明を報告し、長い延長を始める前に了承を得る。単一コマンドは常に40分で停止する。別名案での全比較の実行待ちは未実測であり、最初に小さい署名照合を試して全体の見込みを取りまとめへ示す。

B2後の再見積もりでは、B3〜B6の能動時間の合計9〜17時間を据え置く。B1/B2では既存の実応答と任意の子の型に対するsequenceの証明を再利用できた。一方、型列の案内・両checkerの独立検査・推論の互換候補・新しい実入口の例は未実装であり、前半の短縮だけを根拠に後半を縮めない。外側の時間と能動時間の区別、先に短い試行で不確かな部分を確かめる規約も保つ。実績はresults.mdの各段を正とする。

### 7.2 Rust が写す契約

本節はA4で実装と照合したaと、B1の精密な別名・B2の宣言的な演算子規則・B3/B4のchecker・推論・B5の実入口の申し送りである。B6では下記の対応をソースと監査で照合したが、全比較のRust書き出しの失敗により、bの受け入れ済みの引渡しには至っていない。aは設計者の受け入れ後に`44917baa0`で取り込まれた。Leanの照合版はA3取り込み`46c0795896c46e2cfd0bd59db26f806a125b7935`であり、A4は受け入れの例とそのimportだけを追加し、推論・規則・証明の本体は変更していない。完全名の接頭辞を、`R = Benitoite.Release.Refinement`、`S = Benitoite.Release.Refinement.Surface`とする。下記のaと第7.2.9節のB1・第7.2.10節のB2・第7.2.11節のB3/B4と第7.2.12節のB5の名前は実在する定義であり、bの後続段の規則・推論の案と区別する。ソースの署名は[A1-declarations.md](A1-declarations.md)・[A2L-declarations.md](A2L-declarations.md)・[A3-declarations.md](A3-declarations.md)、全体の検査は[results.md「a の全体」](results.md#a-の全体)へ対応させる。

#### 7.2.1 対応する単位と入口

| 単位 | 写すLeanの定義・規則 | 処理系が保持する対応 |
|---|---|---|
| .15 | `S.Expr.valueOf?`、`R.Val.toTerm?`、`R.valueBindingType`、`S.CheckValueBinding.bindingAt?`、両`inferExprsFuel`・`bindValue` | 値の引数のArgの型と、そのスロットの値の義務のfromを同じRにする。値の式・sort・所有元の構成子列・ソース順の項を同じ判定で取得する |
| .15L | `S.LetBindingSource.eligibleLet`・`completeLetType`、`S.LetBindingSource.completeBlock`・`completeProgram`（定義元はLetBindingCompletion.lean）、`S.CheckValueBinding.bindingSeed?`・`bindingAs?`、既存`B_Bind/B_LastBind/E_Refine` | 元のASTの注釈の有無と通常名の束縛を判定し、推論したseedから束縛型と局所の型を同じRへそろえる。.15のArgとは別に既存Bindingを更新する |
| .16 | `R.ValueSlot.retainableAt`、`S.CheckOuterValues.slots`・`retainableLayer`・`replaceLayer`・`outerValues?`・`outerTypeWithValues`・`valueSlotsFree`、両推論器の`closeCallResult`・`exprAs` | 元の層を単位に構文判定し、値の項による同時置換と外側の番号への移しを行う。直接の期待型には全引数の文脈を使う |
| .20 | 両推論器の`joinType`、`R.Ty.core`、`S.CheckCompare.rawTyEq`、if/match等の`blockAs/exprAs` | Rの異なる枝を片方の篩へ一律に結ばず、共通coreへ忘却できる。直接の期待型は各出どころから検査する |
| .29 | 両推論器の`branchFacts`・`boolHints`、`R.Ty.refinementPredicates`、guardの`inferArmsFuel`、既存`E_If/E_And/E_Or/B_Seq` | 基のBoolの上の全層を内側から読み、真偽で開く。追加する事実の証拠を省かず、if-return後へ事実を広げない |
| .30 | `R.StandardOperatorPrecision.Entry.original/name/signature`、`Entry.row`、`model_lookup/model_delta`・`complete_lookup/complete_delta` | 66名の精密な別名を旧名の同じ実δへ接続する。型スキームは依存する結果型を保つ。内部のOPERATORSと組込みの精密名はbの受け入れ後に一緒に切り替え、書き出しの切り替えはR50で行う |

`joinType`・`branchFacts`・`boolHints`・`closeCallResult`は両推論器内のprivateな補助である。公開APIの名前として呼び出すのではなく、同じ計算をRustへ写す。以下の契約を.15の依頼文へ写し、処理系のunits/signaturesの仮のrelと対応表を取りまとめが更新する。

#### 7.2.2 共通の値の式とRの正規形

元の式eについて`e.valueOf?.bind Val.toTerm?`が成功して得る項uだけを用いる。対象は局所参照、リテラル、符号付きリテラルの専用構文、Unit、引数なし構成子である。括弧式・定数名や定数式・関数名・一般の呼び出し・一般の負号・list式・record式そのものを追加で値の式にしない。局所のlistやdataの値は、この判定とsortの判定に通れば対象になる。符号付きリテラルの写しはIntegerのnegValue、Float64の符号反転後のbits、Float32の符号bit反転等、`Expr.valueOf?`の各枝に合わせる。

```lean
R.valueBindingRelation? (a : Ty) (cs : List ConName) (x y : Term) : Option Pred
R.valueBindingType (a : Ty) (cs : List ConName) (u : Term) : Ty
```

`lift u = termBind (fun i => some (.var (i+1))) u`とし、`rel = fieldRelation s cs none (.var 0) (lift u)`を作る。有効なら`R(a,u) = Ty.refineNorm a rel`、無効なら元のaである。selfは0であり、uは元の文脈での項である。**Rの正規形は既存の篩とrelを一層の連言へまとめる形**に固定する。既存の篩とcarrierFactsを落とさず、先の行き先の述語をaやrelへ移さない。型変数・整数幅・sortが確定してから同じ型と項を使い、幅の候補を整数0などで埋めない。

| aのsort | 有効化とrel（measure=None） |
|---|---|
| 整数の全幅・Byte | `Pred.eq x y`。幅の上下限は元のaのcarrierFactsを保つ |
| Character | 比較等号とcharacterCodeの等号 |
| String | 比較等号とstringBytes・stringCharactersの二測度の等号 |
| Decimal・Bool・Unit | そのsortの比較等号 |
| Float64・Float32 | `floatFieldRelation w x y`。IEEE等号又は両辺NaNに加え、六分類の各同値。±0の分類は区別し、NaN payloadの一致は要求しない |
| List・Bytes・Map・Set | 対応するlistLength・bytesLength・mapSize・setSizeの等号。要素・鍵・値の同一性へ広げない |
| data | 所有元の`D.dataConstructors`を**宣言順のまま全件**csへ入れ、各構成子判定の同値を作る。空列では作らない。字順への整列・重複除去・使用した構成子だけへの縮約をしない |
| target、sortを持たない型 | 関係を作らず通常の型付けを続ける。関数型・dependentFn・型変数・Reference・Lazy・通常のopaque等を強化しない |

有効化は`R.bindingRelationEnabled`と同じくtargetならfalse、dataならcsが非空のときだけtrue、他のsortならtrueである。これらのsortの開いた反射性は外部の証明書なしに生成できる。Rustは既存の`proof::builtin::field::field_relation`（measure=None）を再利用する。

#### 7.2.3 .15のArgの型と義務

R2に従い、同じスロットについて次を一緒に変更する。

1. `OutCtxEntry::Arg {call,index,ty}`のtyをR(a,u)にする。型確定前の対応は`ValueCtxEntry::Arg`と保留した`SlotValue`で保持し、型確定後に同じa/uを使う。
2. **そのスロットの値の義務のfromも同じR(a,u)にする。** 義務の自己値はそのスロットの値の変数であり、元の値とは別の新しい自己変数を作らない。義務のvalueはNoneを保ち、Factだけを追加する方法で代用しない。
3. 義務の行き先への適合・型域・逆変/不変・効果の被覆は通常どおり検査する。元の式の型aの篩と、行き先の篩を混ぜない。

Leanの`CheckInfer.Sequence`・`CheckOpenInfer.Sequence`は、typesと`terms : List (Option Term)`を同じソース順・同じ長さで持つ。Rを付けた位置のtermsは元のuをsomeで持ち、対象外はnoneにする。`Types_cons`の子の案内の型と、後のbindParamsの束縛型が同じRになる。契約順への代入だけpositions・recordFieldsで並べ替える。別の呼び出しのArgを混ぜず、動的callee用の追加位置とpipeの左辺を識別する。

| 対象の位置 | Rustの対応 |
|---|---|
| 通常の呼び出し・構成子の引数 | `Arg {call: 呼び出しノード,index: ソース順の位置}`。後の引数の義務は更新済みArgの型の事実を使う |
| pipe | 左辺を一回評価した値として同じRで束縛する。callee用の位置を値の引数と混ぜない |
| listの要素 | 要素ごとに`Arg {call: リスト式のノード,index: 要素の位置}`を作り、その型と義務のfromを同じRへ更新する。list式全体を新たな値の式とはしない |
| recordの欄・更新した欄 | 欄の値を書いた順に`Arg {call: record式のノード,index: 欄の位置}`を.15で初めて作る。欄ごとの義務のfromも同じRにする。保存欄の元の対応を保ち、.26の全体の篩の義務へ同じスロットを渡す |
| builderOp・spread・interpolation・部分適用の固定式 | ordinaryと同じ元の型を使い、今回のRを追加しない。演算子の被演算子はaの対象外 |

代表のLeanの例は`S.ValueBindingInferExamples.positive_call`・`named_arguments`・`elements_and_fields`・`open_arguments_elements_fields`・`owner_constructor_order`・`nonempty_certificate_legacy`、および`S.ValueBindingAcceptanceExamples.dependent_named`・`dependent_program`である。needPositive(1)の一般の整数の含意には別の正しいExchangeCertificateを使うが、Rの導入には使わない。needPositive(0)、不適合な型、別callの関係の流用は断る。

#### 7.2.4 .15Lの注釈なしlet

.15Lを.15の後・.16の前に置く独立の単位として申し送る。依存は.02の局所への型の移し、.13の値の流れの分担、.15とaの受け入れである。Argの対応とBindingの更新を別の完了条件にする。Rust側の作業の能動時間2〜4時間は仮置きであり、取りまとめがunits/signaturesへ反映する。

```lean
S.LetBindingSource.eligibleLet (info : LetSourceInfo) (e : Expr) : Bool
S.LetBindingSource.completeLetType
  (constructors : DataName → List ConName) (info : LetSourceInfo) (a : Ty) (e : Expr) : Ty
```

`LetSourceInfo`はorigin（inferred/written/legacy）とsite（named/discard/pattern/builder/constant）を持つ。eligibleLetはorigin=inferred、site=named、元のeがvalueOf?/toTerm?を通る場合だけtrueである。completeLetTypeはそのとき同じrelを作り、`containsRelation`でrelの全連言が既存の`a.refinementPredicates`にある場合だけ再追加を省き、他はTy.refineNorm a relとする。元の篩を捨てない。無効なら元のaを返す。

Rustは`typeck/generate.rs::bind_stmt`でbuilderを先に分岐し、**ASTの`BindStmt.ty.is_none()`と`Pattern::Var`を直接読む**。推論後の型から注釈の有無を推測しない。通常名のbind/shadowだけに適用し、明示注釈・wildcard・pattern・builder・定数を強化しない。元の右辺の値の式の判定を使い、定数畳み込みや括弧の除去で対象を広げない。shadowの右辺は外側のBindingIdを参照する。

型確定前にはBindingId・bindノード・元の値の候補・右辺から得たseedを保持し、sortと幅が決まった後にRを作る。義務を判定する前に、`ValueCtxEntry::Binding`から確定した`OutCtxEntry::Binding`、bindノードと局所参照の型、続きの義務の文脈を同じRへそろえる。表だけを最後に書き換えず、全ての局所参照の読者をRust実装で列挙する。明示した注釈への適合を省かず、後の期待型の篩をseedへ流入させない。

右辺が既に精密な型を持つ場合、`bindingSeed?`は実際の元のuから作ったrelと目標の末尾の連言を構造で照合する。`bindingAs?`は右辺をrel導入前のseedへ適合させてから、元の値の反射性を導入する。`B_Bind/B_LastBind`と`E_Refine`の独立再検査を残す。由来の情報は未検査の型付き入力の補完にだけ使い、事実や新しい信頼条件にしない。`completeProgram_desugar_eq`は補完前後の核の項の同一性を示す。

既存Exchangeに由来の新欄は追加しない。.15Lでは書き出しを切り替えず、R50でASTから対象を独立に判定したうえで、確定した`expr_types`のbindノードの型を既存のty欄へ出す。Lean側で型付き構文へ変換すると、既存のboundTyをそのまま同じcheckerへ渡せる。Rustの本番出力を試験用のRで上書きして照合しない。

例の持ち主は`S.LetBindingCases`・`LetBindingExamples`・`LetBindingProgramExamples`である。正値、0からの正値の拒否、局所の別名、shadow、明示注釈・非値・pattern・builder・定数、Float、開いた範囲、改ざんの独立再検査をそろえる。整数の一般の含意の証明書と反射性の自動生成を区別する。元の成功全件と、対象のboundTyをRへ補完した成功全件の脱落0を完了条件にする。

#### 7.2.5 .16の外側への結果型

```lean
S.CheckOuterValues.outerValues? (D : Declarations) (n : Nat) (types : List Ty)
  (terms : List (Option Term)) (a : Ty) : Option (Ty × LeCertificate)
S.CheckOuterValues.outerTypeWithValues (D : Declarations) (n : Nat) (types : List Ty)
  (terms : List (Option Term)) (a : Ty) : Ty
```

`outerValues?`は型と`a ≤ result.shiftV n 0`の証拠を同じ成功分岐から返す。Rustの`close_call_result`は同じ型の計算を写す。元の型の頂上の各層pについて、まず`retainableLayer slots p`を**元のpのまま全slotへ独立に**適用する。falseならその層を置換前に丸ごと除く。一つの連言の一部だけを残さず、その強化のためにプログラムを新たに断らない。

各slotには元の番号・sort・所有元の全構成子の宣言順の列・元のuの有無を渡す。焦点slot iを読む位置は、次の`R.ValueSlot.retainableAt`の構文条件だけを許す。焦点を読まない位置はそのまま保つ。

| 述語・位置 | 焦点slotを移せる条件 |
|---|---|
| 整数のeq/le/lt | 整数sortの直接のvar、add/neg/定数係数scaleの再帰、適合する七測度の`measure m (var i)`。焦点を読むfield等は不可 |
| scalarのcompare | 述語のsortがslotのsortと一致し、Character・Decimal・Float64/32・Bool・String・Unitのいずれか。左右の焦点を読む位置は直接のvarだけ |
| charactersIn / floatClass | Stringの文字域、幅に対応するFloatの分類。焦点を読む項は直接のvarだけ |
| constructorIs | dataで、構成子が所有元のcsにある。焦点を読む項は直接のvarだけ。欄の同一性には使わない |
| and/or/not | 全ての子について同じ条件を満たす |
| target・関係なし・非値のslot | 元の層がそのslotを読まない場合だけ残す |
| 上記以外 | 焦点を読むdecimalRepresented・member等を含む層は除く。未知の構文を証明探索で補って残さない |

`slots D n types terms`はソース順のtypes/termsを逆順の番号へ対応させる。篩のselfは0、元の束縛slotは1〜nであり、ソース順の0始まりの位置jは`n-j`に対応する。元のuをn+1だけ持ち上げた像で一度だけ同時置換し、他の位置は同じvarとし、最後にunshiftValueで外側の番号へ戻す。像へ再適用せず、noneを整数0にしない。判定の順は結果に影響しない（retainableLayer_perm）。証拠は元の番号の昇順に移し、実際の型はreplaceLayerで同時置換する（slots_unique・replaceLayer_slots_perm・lifted_image_free・retainableAt_replace・replacePred_commute）。

| 呼び出しの経路 | 型列・項列の対応（ソース順） |
|---|---|
| 直接call | 引数のtypes / terms |
| 動的call | dependentFn t :: types / none :: terms |
| 引数を持つpipeの直接call | 左辺の型 :: types / 左辺のu :: terms |
| 引数を持つpipeの動的call | 左辺の型 :: dependentFn t :: types / 左辺のu :: none :: terms |
| pipe applyの直接call | [左辺の型] / [左辺のu] |
| pipe applyの動的call | [左辺の型,dependentFn t] / [左辺のu,none] |

頂上より内側の型・効果・依存列は`valueSlotsFree n 0 a.core`で判定する。refinedのselfとTel.paramの各binderを保護し、消えるslotを内側に読む場合は新しい置換をしない。従来の候補も独立検査し、不正な自由slotを残した型を受理扱いにしない。valueSlotsFree_roundtripがこの条件で外へ出して戻す型の一致を示す。ラムダ・ハンドラ・通常の束縛・固定式・演算子とouterEffectはaでは変更しない。

直接の期待型への義務は、元のcall_contextsと閉じる前のrを使う。閉じた結果型を先に作って事実を失わせない。生成済みの頂上の篩の型と期待型がrawTyEqで同じで効果だけを拡大する場合は、両coerceExpr/coerceBlockと同じくE_Sub/B_Subで案内を再利用する。異なる期待型のexprAsは全引数の文脈を保つ。

例は`S.OuterValueExamples`・`OuterValueCases`にあり、六経路、名前の並べ替え、元のlocalと二重置換、非値、七測度、scalar・data・NaN・±0、入れ子、開いた範囲、低予算、外部の証明書の非転用、実際の推論型を束縛するProgramの受理を照合する。

#### 7.2.6 .20の結合と.29の全層の事実

LeanのjoinTypeはa≤bを試し、成功ならb、次にb≤aを試し、成功ならaを返す。両方向が失敗して`rawTyEq atoms a.core b.core`がtrueなら、**篩を除いたa.coreを返す決定的な規則**を使う。失敗した含意を新しい篩の根拠にしない。この忘却を、coreの異なる関数型の潜在効果の結合より先に行う。Rustの.20のjoin_typeの「違えば篩を消す」規則に対応するN1の条件はこの共通coreへの忘却である。直接の注釈への義務は各出どころから同じ行き先へ分け、最初の枝の篩を他の枝の目標にしない。

.29は`Ty.refinementPredicates`で基のBoolの**全ての頂上の層**を内側から連言の原子へ分解し、真の枝にp.open true、偽の枝にp.open falseを作る。Boolでないcoreからは作らない。if・else if・and/orの短絡の文脈と、事実を残さないB_Seqの境界を保つ。guardでは全原子の`Pred.ofConjuncts`をtrueで開き、元のguardを同じ全原子の篩を持つBoolとして独立検査する。

LeanのbranchFactsは、rejectedで外部の証明書もない追加候補だけを除く。unknownや明示の証明書がある候補は、拒否・打ち切りの診断を保つため案内に残る場合がある。boolHintsの証拠と独立checkerでProvedにならなければ、その追加事実を使う案内は受理されない。RustもP2の全葉Provedを保ち、未証明・不正な証明書・unknownを事実の証拠にしない。候補を作ることと型付けの根拠にすることを区別する。

N1の例は`S.LetBindingCases.join_completed_values`・`bool_layers`・`guard_layers`である。Rの異なる二つの値を合流させる例、篩付きBoolの別名の後の真偽の枝、入れ子と一層のguardを同じ両checkerで受理する。これらと補完した成功全件の脱落0を、.15L・.20・.29の申し送りで同じ条件にする。

#### 7.2.7 証明書・互換候補・信頼条件

Rustの判定の手続きと検査器には、Leanの内部生成用の`BuiltinLemma.valueBindingRefl`・`valueSlotTransfer`を追加しない。Rの導入と保持可能な層の移送は構成上真であり、Leanはその事実から生成する有限の証明書を独立検査する。前者は全置換・全解釈の反射性、後者は元のpとRの前提の下での構文帰納の意味保存で証明済みである。保持するかを一般の含意探索の成功に依存させない。

.15で`crates/benitoite/src/proof/certificate.rs`の「LeanのBuiltinLemmaと同じ14構成子」という注記を直し、冒頭の一対一の対応の説明も交換対象の部分へ限定する。Rustの旧14種類のrank・符号化・検査を保ち、Leanの16種類のうち2種類が内部生成用であると区別する。R50でRustの外部の証明書にこの2種類が現れないことを照合の前提にし、Rust側の出力の検査で確かめる。Leanの交換の読み込みは導出したFromJsonなので、外部の証明書にこの2種類が書かれていても読み、同じraw検査で検査する（健全性は同じ補題による。RV-L-R10b.a所見2）。既存の外部の`(path,index)`は保つ。自動の反射性と移送に既存の未使用の証明書を転用せず、移送の診断だけpath++[18]を使う。

Leanの`Certificates.bindingMode`・`closeValues`は内部の互換候補の選択であり、交換の欄・事実・信頼条件ではない。入口は新候補、Rを持ち結果は従来の方法で閉じる候補、ordinaryの順で実checkerへ渡し、独立検査の成功だけを受理する。同じ外部の証明書と予算で旧受理を保つ。Rustが保存する型は上記の構文判定で決め、Leanの互換候補の探索の偶然へ置き換えない。

P1のLean先行と独立レビュー、P2の全葉Proved、P3の契約の流入の禁止、P4の逆変・不変・効果の構造的な検査を保つ。aの主な十言明と信頼条件はB_PLANと同一である。rawの証明書の検査成功と、全実作業の会計との一致は別の条件であり、Leanの内部の操作列をRustの全探索の費用として写さない。

#### 7.2.8 処理系の受け入れと交換の境界

.15はneedPositiveの1/0、名前付き引数、list、record、別call、sortとFloat、Argの型とfromの一致を検査する。.15Lは注釈由来とRの型、局所の別名・shadow・対象外の位置、型の表と義務の文脈、.20/.29のN1の例を検査する。.16は六呼び出し、直接の期待型、値でない引数、入れ子、スロットの残らない外側の型、元の像への再適用の禁止を検査する。Leanで用いた一般の整数の証明書をRustの自動探索の実装済みという根拠にはしない。

aは独立レビューと処置・設計者の受け入れを終えた。処理系側は同じ契約を満たしてから.15の新しい受理を有効にする。より狭い点が残れば.39の一覧へ理由と対象を記し、Leanより広い受理を既知の差として残さない。builderOp・spread・interpolation・固定式は対象外を保つ。注釈なしletの制限を恒久的に残す扱いにはしない。

.15Lと.30は型検査の内部だけを変え、R・精密名・署名の本番の書き出しと全比較はR50で切り替える。66名の精密な別名・正常応答はB1で実装した。演算子の宣言的な規則はB2で一般化した。typeListsとcheckerはB3で変更した。推論の計算の拡張はB4で接続した。.30はbの受け入れ後に第4節と第7.2.9節の対応を写す。今回のaの検査をcheck-formal.sh全体の成功として引用しない。

#### 7.2.9 .30の精密な別名（B1の実装）

`R.StandardOperatorPrecision`を以下のSPと略す。名前は`SP.Entry.original`へ`.refined`を付けた`SP.Entry.name`で固定した。`SP.entries`は比較48・加減算14・符号反転4の計66名であり、`entries_unique`と完成表の`primitive_lookup`が同じ名前の一意な行を示す。全件の行・名前・署名の対応は[B1-structure.json](B1-structure.json)のaliasesと、`SP.Entry.row`に記録する。

| API | 型の範囲 | 引数名・型と結果の篩 |
|---|---|---|
| less/lessOrEqual/greater/greaterOrEqual | Integer・Integer8/16/32・UnsignedInteger16/32/64・Byte・Character・Decimal・Float・Float32 | `[left,right]`、両方とも同じ基の型。結果はBoolで、`predicateIff (boolCond (var 0) true) (StandardOrderResponse.predicate kind op (var 2) (var 1))`。`predicateIff p q` は `or (and p q) (and (not p) (not q))`（FieldRelationSyntax.lean）である |
| 比較の述語の展開 | 種類ごと | 整数七幅とByteは整数の原子を使う（Byteの項のsortもinteger）。less/lessOrEqualは`lt (var 2) (var 1)`／`le (var 2) (var 1)`、greater/greaterOrEqualは引数を入れ替えた`lt (var 1) (var 2)`／`le (var 1) (var 2)`。Character・Float32・Float・Decimalは`compare <sort> op (var 2) (var 1)`で、sortはそれぞれcharacter・float32・float64・decimal |
| add/subtract | 上記の整数七幅。Byteは含まない | `[left,right]`。結果も同じ整数幅で、`eq (var 0) (add (var 2) (var 1))`／`eq (var 0) (add (var 2) (neg (var 1)))` |
| negate | Integer・Integer8/16/32 | `[value]`。結果も同じ整数幅で、`eq (var 0) (neg (var 1))` |

66署名は型・効果行・範囲のパラメータを持たず、効果は空、kindはpure、admitsは型引数が空のときに限る。結果のselfは0であり、引数の番号を通常のfnの閉じた結果型へ取り違えない。`SP.Entry.signature`のretをそのまま依存列の結果へ写す。Byteの算術、UnsignedIntegerのnegate、Float/Decimalの算術、Stringの大小比較、多相eq/neにはこの別名を足していない。

`SP.Entry.delta`は実引数を変えず旧名の実δへ渡す。旧名の旧署名・providerは全392行で保持する。正常値だけに精密な篩を要求し、整数の`IntegerOverflow`を保つ。FloatはIEEE比較の真偽と結果Boolとの同値であり、NaNのgreaterの否定からlessOrEqualを導かない。`SP.response`と`signature_scoped`、`SP.table_delta_rangesClosed`を、既存の`StandardModel.core`・`completion_core`の同じ条件へ接続している。別名のための新しい公理、信頼条件、Rustの証明書の葉は要らない。

処理系は.30で型スキーム・内部のOPERATORS・別名から旧δへの呼び出しを同じ66名で切り替える。`SP.complete_lookup`と`complete_delta`は、完成表の仮定側がこの行を上書きしない契約である。B1では演算子規則・opPrim・両推論器を変えず、B2は宣言的な演算子規則と証明だけを一般化した。B1/B2の時点ではopPrim・checker・両推論器の計算を変更していない。B3/B4での接続は第7.2.11節を正とする。N3の決定どおり、本番の組込み署名・演算子名・Rの書き出しはR50で切り替える。B1の新規行を旧交換の参照閉包へ足さず、旧名の照合を保つ。

#### 7.2.10 .30の演算子規則（B2の実装）

`S.HasTypeQ.E_Binary`と`S.OpenSurface.HasTypeQ.E_Binary`は、選択の型tに対し、子の型l/uと結果aを独立に持つ。子の導出はl/uであり、ValsTel・結果の部分型・効果の被覆には `bindParams Γ [l,u]` と `liftMany 2 Φ` を使う。allowed/opPrim/typeArgsとASTの型欄はtを保つ。eq/neの型引数もtである。l/uから選んだprimitiveへの適合はValsTelが確認する。

`E_Neg`は選択のt、子l、結果aを分け、束縛の文脈を `[l]` にする。`r ≤ a.shiftV 1 0` と効果の被覆、tとaの独立のAnnotationを残す。開いた側は同じ箇所でAnnotationRを使う。Rustの.30でも、選択に使う型と実引数の型を混ぜず、子の型と義務を置くスロットの型をそろえる。結果をtへ一律に戻さず、実際の結果aを独立に検査する。

両判断の `HasTypeQ.binary_legacy/neg_legacy` が旧規則の系である。閉じた性質1と `OpenSurface.binary_core/neg_core` は実際の子の型の列で同じ核の項を型付ける。`Surface.Desugar`・AST・核の型規則・遷移は変更していない。B2では両checkerはlegacyの系で従来の案内へ接続しており、案内のtypeListsと計算の拡張はB3/B4へ残す。署名と実δは第7.2.9節を写し、本番の書き出しと全比較はR50で切り替える。

番号とずらしの約束は次のとおりである。`bindParams Γ [l,u]` はlとuを両方とも外側のΓで解釈して2だけずらし、rhsの型はlhsのスロットを参照しない。束縛後の文脈では`var 1`がlhs、`var 0`がrhsである。二項の結果の条件は `r ≤ a.shiftV 2 0`、負号は `r ≤ a.shiftV 1 0` であり、aはスロットを参照しないΓの型である。eq/neではValsTelが `l ≤ t` と `u ≤ t` を課す。E_Binaryはtの Annotation を要求せず（aのAnnotationだけ）、E_Negはtとaの両方を要求する（旧規則からの非対称）。

#### 7.2.11 .30の演算子の案内・検査・推論（B3/B4の実装）

RuleとHintsの欄・構成子は保つ。二項は `types=[r]`・`typeLists=[[l,u]]`、負号は `types=[r]`・`typeLists=[[l]]` とする。rは束縛後の文脈の依存列の結果であり、aは外側の期待型である。`Hints.operatorTypes`は、typeLists全体が空の旧案内だけを[t,t]/[t]へ補完する。明示した空列 `[[]]` や位置0の長さの誤りをfallbackで受理しない。使わない後続のHintsの欄は従来の規約どおり判断の根拠にしない。

閉じた `Check.checkExprAt`（定義元CheckNoRangeClauses.lean）と開いた `CheckOpen.checkExprAt` は、型列の長さ、明示したl/uのAnnotation、子の型、`bindParams Γ [l,u]`／`[l]`、ValsTel、rから `a.shiftV 2 0`／`a.shiftV 1 0` への部分型、効果の被覆を再検査する。二項はaのAnnotation、負号はtとaの両方のAnnotationを残す。旧省略形には従来なかったl/uの形成条件を追加しない。省略形は二項を`[t,t]`、負号を`[t]`で補う。負号の省略形でも従来の `a = t` の比較（rawTyEq）はせず、rから `a.shiftV 1 0` への部分型とt・aのAnnotationで検査するので、tと異なる篩付きのaを受理する（E_Negの前提に沿い、従来より広い）。処理系は従来の `a = t` の比較を写さない。型列の支持は既存Hints.Supportから `Hints.Support.operatorTypes` で得て、新しい信頼条件にしない。

処理系の.30も第7.2.10節の番号・ずらし・eq/neの適合と、この同じスロットの型の対応を保つ。新しい論理証明書の葉やExchangeの欄は足していない。両推論器の通常候補は、子を実際の型で推論し、`bindValue .related`で値の式だけにRを付ける。二項は`typeLists=[[sl.type,sr.type]]`、負号は`[[se.type]]`を出し、その同じ列で`bindParams`・`valTelInfo`・`exprAs`の部分型の問い合わせを作る。結果はA3の`closeCallResult`から`CheckOuterValues.outerValues?`・`retainableLayer`へ接続する。二項の片方が値でなければ両項をnoneとして、スロットを参照する頂上の層を除く。移せない層も同じ構文判定で除き、プログラムを拒否する条件にはしない。本番の書き出しと全比較の切り替えはR50で行う。

旧の型列省略形は`Hints.operatorTypes`に残す。外部・手作りの旧案内と、独立検査を通った互換候補を引き続き受理するためである。`Certificates.operatorRelations=false`は演算子だけをB3の計算へ戻す内部候補であり、aの呼び出しの値の置換や注釈なしletを無効にしない。通常候補・aの互換候補の全てが独立検査を通らなければ、この候補を同じ予算・証明書で試す。新しい候補を信頼して検査を省略しない。Rustはこの探索の成功順から篩の保持を決めず、上記の構文判定を写す。内部フラグはExchangeの欄や信頼条件にしない。

推論器の候補の選択は証明の予算に依る。値の子に関係Rを付ける証明書が予算を使うので、予算が足りないと通常の候補の検査が失敗し、互換の候補が選ばれる。予算2で選ばれる互換の候補は、aの `bindingMode := .ordinary` の候補（呼び出しの値の置換と注釈の無いletの関係も無効にする）であり、その候補が検査に通るので、外側の `operatorRelations=false` の候補は評価されない（両者は型列が空であることでは区別できない）。`operatorRelations=false` の候補だけが通る具体例はまだ無い（RV-L-R10b.b 所見2）。このとき本体全体が互換の候補へ戻り、推論した演算子の結果型は基の型になる（例: `1+2` は予算1000で `{v | v = 1+2}`、予算2で `Integer`）。旧の受理はこの互換の候補が保つ。処理系はこの探索を写さず構文の判定を写すので、予算の境界の近くでは処理系の型とLeanが選ぶ型が食い違いうる。処理系の方が狭くなる場合は、第7.2.8節のとおり.39の一覧へ載せる。

#### 7.2.12 .30への接続表と実入口の対照（B5の確認）

B5は規則と推論の計算を変更せず、次の表を実入口と実応答で確認した。全66別名の署名と全応答の一般の証明はB1の `SP` の定義と補題を正とし、下表の代表8名の試料をその代わりにしない。`OperatorInferenceExamples.operatorInput_sound` はこの対照用の表の `Input.Sound` を、同じ実完成表のlookupと許容の契約から証明する。

| .30が写す接続 | Leanの名前・形とB5の確認 |
|---|---|
| 内部のOPERATORSと署名・δ | 第7.2.9節の66組の旧名→精密名と `SP.Entry.signature`・`delta` を同じ行で接続する。`operatorSelect` はそのうちInteger greater/add/subtract/negate、Float/Float32 greater/lessOrEqualの8組を選ぶ試料。旧名を選ぶ表も同じ実完成表を使う |
| 比較から枝の事実 | `SP.Entry.order` の結果のpredicateIff、既存のbranchFactsとBoolの全層を使う。`integer_true_branch` は真の枝の0<x、`integer_false_branch` は偽の枝のx<=0を実受理する。一般の整数の含意は同じ固定外部証明書を渡し、旧名の表では同じ形を拒否する |
| Floatの偽の枝 | `float_false_branches` は両幅・閉じた／非空の範囲文脈でnot greaterを受理し、lessOrEqualへの強化を拒否する。zeroの引数は数値等号で0の篩を持ち、±0を含む。`float_actual_replies` はNaN・±0・±∞・1の実δを旧/精密の両名で照合する。否定からIEEEの全順序を仮定しない |
| 算術の関係とStop | `integer_arithmetic` はx+1>x・x−1<xを固定外部証明書で、負号の等式を自動移送で受理する。旧名の表は同じ強い結果型を拒否する。`old_and_precise_programs`・`integer_actual_stop` はMAX+1の精密な正常応答型の受理と、旧/精密add・negateのIntegerOverflowを並べる。正常応答の契約から停止しないとは結論しない |
| 型不一致の拒否 | `wrong_sort_boundary` は旧/精密の実headがあり、旧の候補では両子・形成が成功してValsTelの適合だけが失敗することを両checkerで示す。公開入口のreasonと全プログラムの拒否も固定する。支持や名前の欠けで代用しない |
| 予算と互換の候補 | `budget_boundaries`・`budget_compatibility` は1+2を予算2・3でInteger、4で精密型として返す。予算2では通常候補の独立検査が失敗し、旧省略形の案内を返す互換候補が成功する。予算2で選ばれる互換の候補は、aの `bindingMode := .ordinary` の候補（呼び出しの値の置換と注釈の無いletの関係も無効にする）であり、その候補が検査に通るので、外側の `operatorRelations=false` の候補は評価されない（両者は型列が空であることでは区別できない）。`operatorRelations=false` の候補だけが通る具体例はまだ無い。`operatorInput` はproofStepsとfunctionSteps/methodStepsを同時にそろえる。実際のInputの関数欄はrecord更新前の値を捕捉しうるため、一欄だけ更新する試料にしない |
| 公開入口での旧受理 | 閉じた宣言の本体の入口の保持は `CheckInfer.inferBlockExpected_operatorLegacy` から直ちに従う（専用の包みの補題は置いていない）。プログラム単位の保持の定理は無く、全比較のsurfaceCheckAllの実測で支える。`Check.checkExpr_operatorLegacy`・`checkBlock_operatorLegacy`、開いた側は `CheckOpenDeclarations.bodyResult_operatorLegacy`・`expressionBodyResult_operatorLegacy`。前提はrelatedと同じ入力・予算・証明書での旧演算子候補の成功と有限化後の独立検査の成功。新入口は独立検査を通る結果を返す。新旧の型の同一性は要求しない。開いた側に独立した公開checkExpr/checkBlockはないため、実際の本体入口を使う |
| 旧交換と別名の併存 | Exchangeの読者・欄・既定のopPrim・旧行を変えない。`Exchange.CheckInput.prepare_agrees` は完成表に別名があっても旧入力の参照閉包との署名の対応を与える。保存済み八入力とR補完した七成功入力を再実行し、脱落0。旧Rust出力の全比較はB6で実行したがRust exportのexport_desugar_corpusで停止した。G8未達として結果を残す。新しい本番の書き出しの切り替えと全比較はR50へ残す |

Rustの.30は型検査内部で精密な行を選ぶ。R50までの書き出しの既定表は旧名を選ぶので、同じソースが精密な関係を使えるとは扱わない。予算の候補探索をRustへ写す判断も加えず、第7.2.11節の構文判定と.39への記録を保つ。外部証明書の前提番号は精密な問いに合わせて再生成し、内部の反射性・移送の葉を外部の証明書へ混ぜない。

.30の後R50までは、Rustの型検査が内部で精密名を選ぶ。そのため、比較から枝の事実や算術の関係を使う形（例: `if x > 0 then needPositive(n: x)`）をRustが受理し、同じソースの旧名の書き出しをLeanが検査すると拒否する差が生じうる。B5の `integer_true_branch`・`integer_arithmetic` は、旧名の表で同じ形を拒否すると固定している。aの.15・.16ではLeanの推論が関係Rを自分で導くので、この差は生じなかった。第4.3節の「旧交換に意図的な失敗期間を作らない」と衝突しないよう、.30はこの差を既知の差として扱う。具体的には、.30が新しく受理する形の試料と、全比較のコーパスの入力のうちこの差に当たるものを、入力と原因（旧名の書き出しでは精密な関係が無いこと）で期待値に固定して記録する。R50の切り替えの後の全比較で、差が消えることを確かめる。差の記録の無い不一致は失敗とする（RV-L-R10b.b 所見1）。

## 8. 設計者の決定と未確認事項

### J-L1: 観測関係と層を残す構文上の条件

**設計者の決定（2026-11-14）：推す案を採る。**

第3節の関係とretainableLayerを使う。反射性の証明は外部証明書なしに必ず生成できるsortだけで有効化し、置換する層には構文帰納で有限証拠を生成する。条件外の層は従来のdropBoundと同じく除く。元から通ったプログラムは断らず、a/bの受理全件の照合を完了条件にする。初稿の「証明が見つからなければプログラムを断る」は撤回する。この方針は設計者の決定として確定した。

次の例で、slotは閉じる前の引数スロット、tは元の値の項とする。表の略記は実装時に正しいsortと宣言を持つ入力へ具体化する。外部証明書なしを要求するのは関係の反射性と層の移送であり、利用者の任意の目標まで自動で解く要求ではない。

| 層を残す例 | 残せる理由 |
|---|---|
| `Integer{v｜v = slot + 1}` を `Integer{v｜v = t + 1}` へ | 整数のeqとaddはRewritePosition.integerの許す位置 |
| `Integer{v｜v = measure listLength slot}` を同じ測度のtへの式へ | Listの関係が同じlistLengthの等号を与える。要素への置換ではない |
| `Bool{b｜predicateIff (b=true) (floatClass binary64 finite slot)}` をtへの分類へ | Floatの分類の移送はFieldAtomの許す位置 |

| 層を除く例 | プログラムの受理への影響 |
|---|---|
| `Integer{v｜v = field ref slot}` のslotがdata | 構成子判定の一致から欄の値の一致は導かない。注釈なしの `let y = get(d)` 自体は従来どおり受理し、この頂上の層を除く |
| `Bool{b｜predicateIff (b=true) (member path slot R)}` のslotが対象値 | targetの有用な関係は作らず、層を除く。呼び出し自体を新たに断らない |
| `Bool{b｜predicateIff (b=true) (decimalRepresented slot)}` | Decimalの数としての比較等号を表現の同一性へ拡張しない。この層を除いて元の基の結果型を保つ |

層が除かれた後、その失われた関係を必要とする新しい期待型へ渡す形は、元と同じく証明できない場合がある。これは呼び出し自体を新たに拒否することとは区別する。型引数や関数内の篩を勝手に消して受理する変更も含めない。

代替案は、dataの全欄・容器の全要素・targetの所属まで置換できる新しい観測等号を設計することである。追加の書ける形は増えるが、aを既存の宣言的規則で進める範囲を超えるため、この計画では推さない。必要なら別計画とし、所要は未見積もりである。決定した構文上の制限をdetail第6節と.16/.30へ写す。aの通常四段の6〜12時間に含め、A2Lの4〜8時間と合わせてa全体は10〜20時間とする。

### J-L2a: 精密な契約の範囲

**設計者の決定（2026-11-14）：推す案の拡張66名を採る。**

整数八種（Byteを含む）の大小比較、既存の整数add/subtract/negateに加え、Character・Decimal・Float二幅の大小比較を含める。FloatのNaNを含む結果の篩を要求どおり使え、共通のStandardOrderResponse.response_mathから四比較の同じ形の証明を作れるためである。Character・Decimalは元の必須要件の外だが、同じ比較の構文・応答の供給経路を使う追加として、設計者が今回の範囲へ含めることを決定した。

代替案は整数限定50名である。整数のifとx+1の要件を先に閉じる。Character・Decimal・Floatの比較の結果型は基のBoolに保ち、NaNの旧挙動の検査は残す。Floatの精密な結果の保存を延期する範囲変更を設計者が了承しなければ、この案でb全体を完了扱いにしない。どちらでも丸め算術・非線形算術・汎用eq/neを今回の精密化へ加えない。

Leanの見込みは、既存名案で整数限定14〜26時間／拡張16〜30時間、別名案で整数限定17〜32時間／拡張19〜36時間である。Rustでは第7.1節の50/66名に対応する型スキームと組込み署名の書き出し、.30の内部契約と例を同じ範囲にする。名前とOPERATORSの切り替えはJ-L2bに従う。

### J-L2b: 契約を置く内部名と交換を壊さない順序

**設計者の決定（2026-11-14）：推す案の別名の精密な行の追加を採る。**

旧名の旧署名を保持し、精密名を新たに完成表へ登録する。bの受け入れ時点では旧Rust出力の照合を保ち、.30が内部の精密名の宣言・実δへの接続・型スキーム・OPERATORSを切り替える。取りまとめのN3の判断に従い、組込み署名・演算子名・Rの型の書き出しと全比較はR50へ送る。Leanに追加した未参照の行の存在だけでは、現行の参照閉包の照合に結果型の差は生じないというソース上の根拠がある。B6で全比較を実行してこの見立てを確認する。

代替案は既存の内部名をその場で精密化することである。OPERATORSの名前は変えず、Rustの型スキームと組込み署名の書き出しを.30で同時に変える。bの候補受け入れから.30の接続まで、旧Rust出力には第4.3節の50/66名の署名不一致が予想されるため候補を隔離し、san_benitoへは接続と合わせて取り込む。その期間の長さは未定で、.30の実測を残す。

別名案は既存名案に対しLeanが追加3〜6時間、Rustの.30が追加2〜4時間を要する見込みである。関数名の対応・新しいprimitive行の一意性と実δの接続、旧行との併存、交換の両名の確認が追加分である。案別の総時間は第7.1節の表にまとめた。いずれでも演算子の署名の接続を「R40の公開署名」として先送りしない。

### J-L3: 注釈のないletで元の値との関係を保つ

**設計者の決定（2026-11-14）：「保つ」を採る。前回の推す案であった非強化は採らない。**

注釈のない通常名のletで、元の右辺がvalueOf?/toTerm?を通る値の式の場合、推論した型aへR(a,u)を補完し、続きの局所の型として使う。`let n=5; needPositive(n)` を受理する。0からの正値や偽の関係の導入は通常の型検査で断る。aのA2Lは任意の追加段ではなく、A2の後・A3の前の必須の段である。

情報の持ち方・型付きのbindへの補完・両推論器・inferBlockExpected・E_Refine/B_Bindの独立再検査・追加する証明と全ての例は第3.5節に定める。LetSourceInfoはソースを型付き構文へ補完する側だけに置き、metadataから事実や新しい信頼条件を作らない。明示注釈、非値の右辺、単純名以外のパターン、wildcard、builder、定数は追加の関係の対象にしない。

Exchangeには新しい由来の欄を足さず、処理系が確定したRを既存のbind/lastBindのty欄へ書く。型付き入力の独立検査と、元のソースで注釈がなかったことの対応は別に確かめる。前者は既存のcheckerの保証、後者はASTからの本番の書き出しの照合として扱う。元と補完後の脱糖項が同一であることを証明し、明示注釈の契約とB_PLANの受理全件を保つ。

A2Lは4〜8時間、aは五段で10〜20時間、bの19〜36時間と合わせて十一段・29〜56時間である。Rustは第7.2節の新しい.15L（仮名、追加2〜4時間）を候補とし、.15/.16の間へ置く。注釈なしの値の保存を断る制限は.39へ残さず、接続前の途中の制限だけを区別して記録する。

### 追加の停止判断

主な言明の前提・結論、公理、Builtins.*Assumptions、結論の強さに関する変更の判断は、現時点ではない。実装で必要と分かった場合は第5節に従って停止し、先に設計者へ戻す。

### まだ確かめていないこと

aの既定build、開いた反射性、構文上の移送の意味保存とtransferLeaf_complete、複数slotの補題、十言明と信頼条件の機械比較、公理依存の印刷、基準試料とRへ補完した試料の受理の再実行は、A4までに確認した。LetBindingSourceの形成・型付け・冪等性・脱糖の同一性と、両coerce/inferBlockExpectedの実入口の例も検査した。実際の名前・条件・出力はresults.mdの各段と「aの全体」を正とする。

残る未確認の範囲は次のとおりである。

- bの全体の独立レビューと処置、設計者の受け入れ。aは受け入れ済みであり、B1〜B4の早期レビューも済んだ。B5の早期レビューは取りまとめの判断で省略し、b全体の独立レビューへ含める。B6のG8未達を受け入れ済みと読み替えない。
- 旧Rust出力とのcheck-formal.sh全体はB6で実行し、Rustの区間材料の書き出しでrvar outside signature/rkindsとなったため未完了である。比較の真偽の枝・固定外部証明書を使う整数の含意・Stop・NaN・非空の範囲文脈の実入口はB5で確認した。精密な別名と完成表の充足はB1、宣言的な演算子規則と性質1はB2、両checkerと型列の境界はB3、両推論器の実型列・R・結果の移送・互換候補と加減算・負号・非値の実入口はB4で確認した。
- .15・.15L・.16・.20・.29のRustへの写しと、その本番の入力・書き出し・全比較。Exchangeに由来の新欄を追加せず既存ty欄を使う経路はLeanの型付き入力で確認したが、Rustの本番の書き出しでは未確認である。
- detailの「3〜4倍」の元の比較対象、独立レビューの待ち時間、.15L/.30の追加作業の実測と全比較の所要・具体的な候補版。

## 9. レビューの処置

[RV-L-R10b-plan](../../reviews/RV-L-R10b-plan.md)の全11所見を処置した。下表はコミット3a84cb457までの処置の履歴であり、当時の推す案を記録する。今回のJ-L3の決定による変更は第3.5・7・8・10節を正とする。証明・実入口・交換の実行による確認が済んだとの報告ではない。レビュー本文は書き換えていない。

| 所見 | 処置 |
|---|---|
| 1【中〜重】改造前の受理・層の保持条件 | 第3.1・3.3・3.4節で自動反射性、構文判定と全域な有限証拠、条件外の層の除去、旧候補の再検査を定め、A4/B6のG7へ同じ証明書入力での旧受理全件の保持を追加した |
| 2【中】交換の署名照合 | J-L2aとJ-L2bを分離し、別名追加を推す段取り、.30のOPERATORS・スキーム・両書き出し・実δの接続、既存名変更案の隔離期間、50/66名の一覧と案別の時間を記した |
| 3【中】基準とR2の契約 | B_PLANをd9b7f1b47へ更新し、最新三文書をgit showで確認、.15のArg型と義務のfromに同じR(a,t)、自己値をslotのvarとする文面、list/recordのslot生成を第7.2節へ写した |
| 4【中】注釈なしlet | J-L3を独立させ、今回は付けない案を推し、受理・拒否例、注釈による回避、.39への記録、採る場合のA2Lと追加時間を示した |
| 5【軽】J-L1の具体的な影響 | 整数・測度・Float分類で残す3例と、dataのfield・member・decimalRepresentedで層を除く3例を示し、呼び出し自体を新たに断らないと明記した |
| 6【軽】E_Negの整形 | 新規則とcheckerへ入力tのAnnotationを明示して保持し、Operator.allowedのコメントの更新をB2と写しの対象へ加えた |
| 7【軽】Leanだけ強化する位置 | builderOp・spread・interpolation・inferFixedFuelは今回強化しないとBindingModeで明示し、この変更による新しいRustだけの狭さを作らない方針を.39へ申し送った |
| 8【軽】見込みの根拠 | LMRの18区間の外側時間と約10時間45分の集計を根拠表に載せ、「3〜4倍」を根拠から外し、a 6〜12時間・推すb 19〜36時間へ上端を見直し、J-L2/J-L3の全案に時間を付けた |
| 9【軽】実名と補題名 | `%Integer.add`・`%Integer.negate` と `NumericContracts.neg_normal` へ直し、内部名・公開契約の区別を修正した |
| 10【情報】証明書の鍵と番号 | 第3.4・7.2節で自動生成の問いと既存path/indexの区別、同じ旧証明書入力の保持、新しいR50の精密試料での前提番号を含む証明書の再生成を定めた |
| 11【情報】健全性と言明 | 十言明・信頼条件を保つ見立てを維持し、標準模型のsig_scoped・ResponseAssumptions・NormalRangeAssumptionsを同じ既存条件の下で再証明する責任をB1に保持した |

## 10. 設計者の決定の反映

2026-11-14の設計者の回答を反映した。今回も計画だけを変更し、formalの既存ファイル・レビュー本文・処理系の計画の三文書は変更していない。

| 変更箇所 | 反映した内容 |
|---|---|
| 第1・8節 | J-L1、J-L2a、J-L2bは推す案、J-L3は「保つ」を「設計者の決定（2026-11-14）」として確定し、未回答の問いとしての記述を改めた |
| 第2.1節F16〜F19 | Rustの注釈の有無と束縛生成、Leanの型付きbindと既存規則、Exchangeの既存ty欄をソースで確認した根拠を追加した |
| 第3.2・3.5節 | A2Lを具体化し、対象の構文判定・LetSourceInfo・型補完・両推論器と期待型・E_Refine/B_Bindの再検査を定めた |
| 第3.5・5節 | metadataを新しい事実・信頼条件としない境界、既存の十言明を保つ接続、追加する補題・脱糖項の同一性・例と完了条件を定めた |
| 第3.5・6.5節 | Exchangeに由来の新欄は不要とし、Source側で補完したRを既存の型付きbind/lastBindのtyへ渡す方針と写しの更新を定めた |
| 第6.2・7.1節 | A2LをA2後・A3前の必須段へ移し、a五段10〜20時間、b六段19〜36時間、計十一段29〜56時間を段ごとに示した |
| 第7.2節 | ASTのBindStmt.tyとPattern::Varから対象を判定し、局所の型・Binding・義務・出力の型を同じRへそろえる新単位.15Lと本番の書き出しの対応を申し送った |
| 第8・9節 | let非強化を現在の方針から外し、過去のレビュー処置の推す案は履歴として区別した。未確認の証明・実入口・接続を残した |


## 11. 処置の確認N1〜N6の反映

[処置の確認](../../reviews/RV-L-R10b-plan.md#処置の確認opus2026-11-14)と取りまとめの判断に従った。計画のレビューは終了し、今回の実装はA1に限る。

| 所見 | 処置 |
|---|---|
| N1【中〜重】補完済み入力の受理 | 第3.5節とG7へcore同一時の決定的な篩の忘却、Boolの全層の枝の事実、A2L/A4の補完した成功全件の脱落0を追加し、.15L・.20・.29へ申し送った |
| N2【中】Rの正規形 | A1開始前にTy.refineNorm a relの一層の連言へ固定し、第3節・.15・.15Lへ明記。自動証拠と例は入れ子と正規形の両方を扱う |
| N3【中】書き出しの時期 | 第4.3・7.2節・F18を直し、.15L/.30は型検査内部、R・精密名・署名の書き出しの切り替えと全比較はR50とした。新しい設計者判断は不要 |
| N4【軽】private補題 | 第4.2節でStandardInteger.leanの公開のStandardScalar.integerChecked_normalから導く方針へ変更し、checked_mathの公開化は行わない |
| N5【軽】複数slotの順 | 元の層に対する各slotの独立の判定と、証明書の移送の元のslot番号の昇順を第3.3節へ固定した |
| N6【情報】既存の推論の行 | 第3.5節の両inferBlockFuel・inferBlockExpectedを「変更なし（確認）」とし、正値への整数の含意は外部証明書が要ると例に注記した |


## 段 A2 の実装で確定した形

型と案内は `bindingValue?` が組で返す。`bindingValueGuide_isSome` と `bindingValue_type` でも有効化と型の一致を監査する。`bindingAt?` は元のvalueOf?/toTerm?、所有元のdataConstructorsを宣言順のまま全件、元のΓ/Φとソースpathから反射性の案内を作る。両推論器の `bindValue` と `inferExprsFuel` はこれを共用し、Sequence.termsはソース順に保持する。

旧候補の選択は、内部の `Certificates.bindingMode` をordinaryにして同じ推論を再実行する形とする。閉じた側のinferExpr・inferBlock・inferBlockExpected、開いた側のinferBlockExpectedで、有限支持への写像を含め実入口と同じ独立checkerを使う。`preferChecked_legacy` と両側の `inferBlockExpected_legacy` が旧候補の受理保持を示す。新しい入力の欄・信頼条件や宣言的判断は足さない。一般の案内受理の構造帰納法は旧受理の証明には不要であり、型と案内の一致の補題と全候補の独立検査を使う。

処理系.15はこの位置の判定と、Argの型・義務のfromに同じRを使う形を写す。Rustは反射性の葉を生成しないという第7.2節の案(b)を保ち、Leanの操作列をRustの証明探索の費用として写さない。A2のbindingProofActionsは生成する有限の節の根と各連言の書出し・検査を数える操作列であり、raw検査と全実作業の会計との区別は既存ProofContractのままとする。A3のouterTypeWithValues、A2Lのletの補完、R50の書出しはこの段の実装に含まない。

A2の反射性の内部の識別には、生成するvalueBindingReflのsort・構成子列・元の項を使う。LogicCertificate.queryのpathは診断のソース位置であり、外部の(path,index)から証明書を読む鍵にはしない。bindingAt?はlogicCertificatesを参照せず、既存の外部問い合わせはlogicProofの経路だけで読む。既存のuseの番号がずれる例では、新候補の独立検査の失敗と、同じ外部証明書を使う旧候補の成功を対照する。

## 段A3の実装による具体化

| 箇所 | 具体化した内容 |
|---|---|
| 第3.3・7.2節 | 元の層の判定と同時置換、番号順の証拠、入れ子の互換境界を実装名で確定した |
| 第3.3節の有限証拠 | FieldAtomと測度の意味の保存を証明したvalueSlotTransferを登録し、全true入力にraw検査できる葉を生成する。宣言的な規則・主な言明・信頼条件は変えない |
| 期待型の経路 | 同じ結果型への効果拡大で自動移送の案内を失う例を再現し、E_Sub/B_Subで再利用する。異なる期待型のexprAsは維持する |
| 処理系.16 | Rustは内部の判定と項置換を写し、自動生成用の二種類の葉は外部の証明書へ出さない |

## 段A4の全体照合による確定事項

| 箇所 | 確定した内容 |
|---|---|
| 第7.2節 | .15・.15L・.16・.20・.29の実装済みの名前と形、R2、値とsort、元の層の判定、番号と同時置換、N1、証明書と交換の境界を一節で写せる形へまとめた |
| 第7.2.6節 | branchFactsがunknownや明示の証明書を持つ候補を診断用に残す場合も、独立checkerの成功だけを事実の根拠にする実装を明記した |
| 開始版と監査 | A4開始版とB_PLANを分け、主な十言明・宣言的規則・信頼条件をaの計画基準から直接監査する。A4は依存する名前付き引数の実受理の例とそのimportだけを追加し、既存の本体は保つ |
| aの受け入れ | 実装と手元のGの検査の完了を、取りまとめによる独立レビュー・処置・設計者の受け入れと区別する |

## 段B6の照合と全比較の障害

B6の開始版はf5e4d25c221c827a027da09119278c3134962920であり、san_benitoのb852b1e1e（型検査内部の.18まで）を含む。bの全体の基準はB1開始版e3bf81110aedd8634f6fea71429ee57a35012865として、主な十言明・公理・BuiltinsのAssumptions・信頼条件、四構成子だけの一般化、旧392行と66別名、既存例・保存試料を直接監査した。

全比較は実行前に空き35 GiBと短い試行から10〜30分の見込みを確認して実行したが、116.091秒・終了101でRustのexport_desugar_corpusが停止した。型検査を通るrange-selection-waits.bntの区間用の引数型の書き出しで範囲の上限が未設定であり、再現も同じ理由で停止した。全件のdesugarDiff・builtinCheck・coverageProgramDiff・surfaceCheckAllなどには未到達で、既存の独立交換の成功を全比較の成功へ読み替えない。[B6の障害と再開の条件](B6-exchange-failure.md)と[results.md](results.md)へ、各入口・出力・控え・未完了の範囲を残す。Rustの書き出しの修正と、その関係状態での全比較の再実行は取りまとめへ申し送る。範囲変数の削除・Top化・試料の除外・比較の省略は解決案としない。
