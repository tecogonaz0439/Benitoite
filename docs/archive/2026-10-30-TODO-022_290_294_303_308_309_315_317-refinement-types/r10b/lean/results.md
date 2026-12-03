# L-R10b の先行作業の記録

## 段 A1

A1の実装と自己検査を終えた。最終の既定八ターゲットのbuildは終了0・誤り0件、主な十言明は開始版と同一、公理の印刷は739命令・739結果が一致し、依存はpropext・Classical.choice・Quot.soundだけである。既存の受理七入力の脱落は0だった。独立した早期レビューと取り込みの受け入れは取りまとめへ渡す。計画の再レビューを要求するものではない。

開始版は `7917665f8dfb15ecde8c17570a1058f1636bacdb`、枝は `m014/r10b-lean` である。計画の要件基準B_PLANとのformalの差はない（`git diff d9b7f1b47408de9facacb717a011ca811650aef9 7917665f8dfb15ecde8c17570a1058f1636bacdb --stat -- formal` は出力なし）。gitの書き込み操作は行っていない。A2以降とRustは変更していない。

### 計画の最終処置

N1〜N6を実装より先にplan.mdへ反映した。Rの正規形は `Ty.refineNorm a rel` の一層の連言とし、入れ子の入力も自動証拠の対象にした。A2LのjoinType・Boolの全層の事実と補完済み入力の全件保持、R50への書き出し切り替えの延期、公開の算術補題の使用、slot番号の昇順、既存のbind推論の確認と外部証明書の注記を追加した。第11節にN1〜N6の処置を一行ずつ残した。

N4の公開名は、実際の名前空間を読んで `StandardInteger.lean` の `StandardScalar.integerChecked_normal` とした。privateのchecked_mathは変更しない。実装後には第3節へ既存rawSubstVの再利用と入れ子の導入から正規形へ変換する経路を追記し、実装済みの名称と後続段の仮名を区別した。

### 変更したファイルと定義・補題

以下の `R/` はformal/Benitoite/Release/Refinement/である。新しい定義・補題の旧と新の言明は [A1-declarations.md](A1-declarations.md) に全て列挙した。新規名には旧の言明はない。既存の登録の旧と新、および公開の補題の前提・結論も同資料に記す。

| ファイル | 変更 |
|---|---|
| R/ValueBindingRelation.lean（新規） | bindingRelationEnabled・valueBindingRelation?・valueBindingType、全置換・全解釈の反射性、自己束縛を開く等式、core・sortの保持 |
| R/ValueTermSubstitution.lean（新規） | 全域なNat→Termの像、Ty/Tel/Eff.substValueTerms、恒等・合成・refined/Tel.paramの持ち上げ・shiftとの対応。既存rawSubstVを再利用 |
| R/Surface/CheckValueBinding.lean（新規） | 反射性の葉と証明書の全域な生成・独立再検査、bindingNormCertificateとその検査成功、bindingValueGuide?、Sorted・WF・Declaredの供給源 |
| R/Surface/ValueBindingExamples.lean（新規） | 対象13sortの開いた項の自動証拠、通常の推論から作った子と独立checkerでの13sortの局所、篩付き整数・Float、偽の元の項、NaN・±0、未宣言の構成子、会計、値置換、JSON往復のassert |
| R/PreparedLeafSyntax.lean | 旧14構成子を保持してBuiltinLemma.valueBindingRefl sort constructorsを追加 |
| R/BuiltinSchema.lean | 一項uからfieldRelation s cs none u uだけを返す有限の節を追加。旧節は同一 |
| R/BuiltinLogic.lean | candidates_sound_atの言明を保ち、新節の全置換・全解釈での健全性の枝を追加 |
| formal/Benitoite.lean | 新規四モジュールを既定importへ追加 |
| docs/design/01-spec/01-12-core-calculus.md | 観測関係・Rの正規形・証明書と案内・全域な値の項置換、15種類の有限補題の写し |
| docs/design/07-quality/07-04-formal-semantics.md | 同じ補助と証明の対応行、Lean先行・推論器とRustは未接続という範囲 |
| 本ディレクトリ | 計画、開始版と候補の受理の固定、言明・構造・公理監査、計測器と控えの記録 |

Pred・Entails・E_Refine・E_Sub・B_Bindなどの宣言的判断、Builtins.*Assumptions、両推論器、CheckPropositionalは変更していない。新しい信頼条件と書ける形の制限も追加していない。

### 反射性と正規形の接続

integerの全幅とByte、Character、String、Decimal、Bool、Unit、Float二幅、List・Bytes・Map・Set、空でない構成子列のdataを有効にした。targetとsortのない型、構成子列が空のdataには関係を付けず、元の型を保つ。有効なsortを反射性の証明の不備のために除いた箇所はない。

`bindingReflCertificate_check` は任意の前提列・元の項について、探索や外部証明書なしに生成した葉がraw検査を通ることを示す。valueBindingReflの引数は元の項一つ、参照列は空である。sort・自由な値番号・宣言の適格性は別に確認する。dataのDeclaredの補題は列の各構成子について両項の所有元と実際のP.consを要求する。metadataから事実や信頼条件を作らない。

Rへの案内は、元のe:aの子をE_Refineの下に保ち、中間の `refined a rel` を既存のE_Sub・LeCertificate.convertで `Ty.refineNorm a rel` へ移す。bindingNormCertificate_checkは元の型の有限支持からこの変換の成功を証明する。元の篩の含意を再探索せず、入れ子と正規形の両方を独立checkerが再検査する。実際のe.valueOf?/toTerm?と異なるuを使った案内は拒否される。新しい案内生成は補助としてのみ追加し、Sequence・coerceExpr・outerTypeへの接続はA2以降へ残した。

### 完了条件Gの証拠

`<repo>` はリポジトリの根、`<記録>` は本ディレクトリを指す。Leanを単独検査した全argv・終了値・資源使用量と、中間の不成功を含む生ログの大きさ・SHA-256は [A1-evidence.json](A1-evidence.json) にある。以下は最終の成功であり、中間の不成功を合格へ数えていない。

| G | コマンド・検査 | 結果と出力の行 |
|---|---|---|
| G1 全既定build | ``cwd=<repo>`/formal`で `lake build`。直前に例を既定importへ追加 | [最終buildの要約](A1-final-build-summary.log): `Build completed successfully (2483 jobs).`、exit=0、error_lines=0、sorryの警告=0、27.428秒 |
| G1 作業末の入口 | `cwd=<repo>`で `scripts/check.sh --level work --base 7917665f8dfb15ecde8c17570a1058f1636bacdb --only formal_build` を一度実行 | [A1-work.log](A1-work.log): `== formal_build`、`selected checks passed`、exit=0、1.014秒 |
| G2 穴 | `rg -n -e '\bsorry\b' -e '\badmit\b' formal --glob '*.lean' --glob '!**/.lake/**'` | 命中なし、終了1。道具の失敗の終了2とは区別 |
| G2 公理宣言 | `rg -n '^\s*.*\baxiom\b' formal --glob '*.lean' --glob '!**/.lake/**'`、宣言に限定して `rg -n '^\s*(private\s+)?axiom\s' formal --glob '*.lean' --glob '!**/.lake/**'` | 広い検索は既存Release/Assumptions.lean:7のコメント一行のみ、開始版と同一。宣言の検索は0件・終了1。新しいaxiom宣言0 |
| G2 公理依存 | ``cwd=<repo>`/formal`で `lake env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/lean/axioms.lean`。`cwd=<repo>`で `python3 <記録>/audit-axioms.py --log A1-axioms.log --report A1-axiom-dependencies.json` | [生の印刷](A1-axioms.log)・[監査](A1-axioms-audit.log): `印刷命令: 739、結果: 739`、`依存公理: Classical.choice, Quot.sound, propext`、`判定: OK`。LMRの689対象を全て保持し、50対象を追加。sorryAx・許可外の公理なし |
| G3 十言明と展開先 | `cwd=<repo>`で `python3 <記録>/audit-signatures.py` | [A1-signatures.log](A1-signatures.log): `主な言明: 10/10 同一`。言明だけでなくファイル全体が一致。変更を許した登録・importの四ファイル以外の既存formalにも差がなく、Assumptionsと展開先のすり替えがない |
| G3 既存の規則と登録 | `python3 <記録>/audit-structure.py` | [A1-structure.log](A1-structure.log): 旧14構成子・全ての旧節を保持、candidates_sound_atの言明は同一、CheckPropositionalはファイル全体を変更しない。各前提の供給源は上記とA1-declarations.md |
| G4 写し | 01-12と07-04を同じ差分で更新し、既存textブロックを開始版へ機械比較 | 既存24ブロックが同一。新しいコードはleanブロック。Leanの補助の実装とRustとの未接続を区別 |
| G5 境界例 | ``cwd=<repo>`/formal`で `lake env lean -M 12288 Benitoite/Release/Refinement/Surface/ValueBindingExamples.lean` | 最終単独検査exit=0、error=0、21.844秒。通常のinferExprの子→新しい案内→checkExprAtで13sortと偽の項を確認。基のBoolではなく実際のFloat等の型で検査。JSONの往復は#evalのIO assertとして別に実行 |
| G6 計時・資源 | run-command.pyによる外側40分上限・os.wait4、控えのSHA-256 | 全コマンドが40分未満。最大の一コマンドは初回26分40.510秒。最大常駐量の最大値は5,043,830,784 bytes（lakeの子を含むwait4の値。機械全体ではない）。全ての単独検査に-M 12288 |
| G7 開始版の受理 | `python3 <記録>/audit-acceptance.py --baseline <記録>/baseline-acceptance.json --output <記録>/A1-acceptance.json --raw-dir <一時の出力先>` | [A1-acceptance.json](A1-acceptance.json): total=8、accepted=7、lost_acceptance=0。同じソース・証明書・予算のハッシュを照合。開始版の失敗一入力も保持。A2L/A4の補完した入力の全件保持は後続段の条件 |
| G8 交換 | A1では新しいRustの出力への切り替えを行わない | B6の旧出力の互換とR50の切り替え後の全比較へ申し送る。今回check-formal.shを実行したとの主張はしない |

作業末のdry-runはspec_tally・spec_examples・formal_buildを自動選択した。計画第6.4節の条件に従い、既存text例24ブロックが同一であることを確認してspec_examplesのRust検査は省略した。spec_tallyは読み取り専用の `python3 tools/spec-coverage/spec_coverage.py` が終了0だった。同道具自体の自己検査を再実行したとはしない。Rustの全libや別の処理系の検査は追加していない。

work入口は成功時のlakeの生出力を保存しないため、計画第6.4節の例外に従い、直前の同一ソースの全既定buildを計測器で記録し、workはキャッシュを確認した。最終buildの482警告は既存モジュールの再表示を含み、誤りやsorryの警告はない。新しい補助・例の最終単独検査は警告もない。

### 開始版の受理の固定

[baseline-acceptance.json](baseline-acceptance.json)は全七組のcorpus・builtins・stdlib、八入力のハッシュと成否、checkProgramAcceptedを含む開始版の19ソースファイルのハッシュを固定した。引数を持つLeanの受理言明を有限個の入力へ数え直さず、既定buildのカーネル検査で保持する。保存済みの他のinputsを持つJSONも調べ、coverage-programとrust-manifestであり、追加の全プログラムの三点の交換試料がないことを確認した。

batch3-exchangeの一入力は意図した拒否の試料である。根拠は、Exchange/Version.lean:220がrejectFields ["refs","newRef","getRef","setRef"]で断ることと、formal/tests/test_batch3_exchange.pyのtest_legacy_builder_fields_are_rejectedが終了2と同じ文言をassertしていることである。これらとcorpusはA1で変更していない。開始版でも `surfaceCheck: unsupported exchange field: refs`、終了2で準備に失敗した。これを削除・差し替え・成功扱いにせず記録した。候補でも同じ失敗である。残る七入力は同じ全プログラムのsurfaceCheck入口で受理され、脱落0だった。外部証明書・予算は入力のハッシュに含まれる。

### 短い試行、所要とずれ

A1の開始は08:26:45 UTC（17:26:45 JST）。最終の記録時点は09:58:01 UTC（18:58:01 JST）で、A1の外側時間は1時間31分16秒である。計画の最終処置はこのA1の計時より前に行った。開始から約31分で、開いたFloat二幅を含む反射性、Rのcore・sortの保持、値の項置換の恒等・合成・持ち上げ・shiftとの対応の単独検査と、補助二モジュールを既定importへ加えたbuildが終了0となった。この時点で能動時間の見込みを1時間30分〜3時間の幅内とした。

| 全体buildの区切り | 終了値 | 外側の時間 | 誤りの行数 |
|---|---:|---:|---:|
| 初回・開始版 | 0 | 26分40.510秒 | 0 |
| 関係・項置換の補助の接続 | 0 | 2.014秒 | 0 |
| 有限補題の登録と全読者の再構築 | 1 | 24分20.251秒 | 9 |
| 表層補助の名前解決・帰納の修正後 | 0 | 7.063秒 | 0 |
| 正規形への変換と旧候補生成の保持 | 0 | 5分28.530秒 | 0 |
| 最終の例を含む八ターゲット | 0 | 27.428秒 | 0 |
| 作業末のwork入口 | 0 | 1.014秒 | 0 |

全体buildのコマンド時間の合計は57分5.796秒であり、その間に調査・編集・監査を並行した。これを外側時間から全て差し引いて能動時間とはしない。能動時間は約1時間30分の概算であり、build中の読解・編集・監査を含む。能動と専従の待機の連続した切替は厳密には計測していないため、外側の時刻と個々のコマンドの時間を正とする。上端の2倍の6時間へ達する見込みはなく、延長の判断を求める条件は生じなかった。

主な実装上のずれは次のとおりである。

- 既存rawSubstVに型・行・範囲の恒等性と持ち上げ・合成の補題があることを確認し、重複する相互再帰を追加しなかった。像を全域なNat→Termにした公開補助を追加した。
- 整数と測度も含め、反射性を一つの登録済みの有限の葉で供給した。Entailsの構成子や型付けの規則は追加していない。
- 一層の連言を命題論理で再構成する試行は、整数の既存の篩を返せず、Float二幅では200000 heartbeatsの上限へ達した。例の単独検査で再現してから、その試行を外した。元の子を入れ子のE_Refineに保ち、既存の正規形の変換を使うことで解消した。CheckPropositionalは開始版と同じである。
- 中間の表層補助の九つの誤りは、Surface.ProgramとRefinement.Programの名前解決と、構成子列の帰納の展開によるもので、言明や前提を弱めずに解いた。新しいソースにsorry等を入れて通した箇所はない。
- JSON往復のcbvの証明がkernelのite_trueの型不一致で拒否されたため、JSONはIO assertで照合する形にした。型検査の例のcbvの証明はkernelを通り、名前付きの代表六定理も公理監査へ含めた。JSONの実行の成功を形式的なJSONの往復定理としない。

### 控えと生ログ

成功した全体buildと単独検査の区切りで、新規四Leanファイルも含めたformalの差分をA1-01.patch〜A1-12.patchへ控えた。最終の控えはA1-12.patchである。ハッシュと大きさはA1-evidence.jsonにある。追跡済みの差は `git diff 7917665f8dfb15ecde8c17570a1058f1636bacdb -- formal`、新規ファイルは `git diff --no-index -- /dev/null <file>` の出力を同じ控えへ追加した。gitへ登録はしていない。

200 KBを超える生ログは本ディレクトリへ置かず、一時の控え側へ保存した。根拠の再実行に必要な入力・台本・全公理の印刷と抽出結果・受理結果を本ディレクトリに残し、一時の場所へのリンクを証拠にしない。

| 生ログの代表 | 大きさ（bytes） | SHA-256 |
|---|---:|---|
| A1-baseline-build.log | 414706 | dde18d808e8a264d2655aa250bb4da4d9ddcc0c00eda966a1eaab20713c3a546 |
| A1-final-build.log | 224745 | 1f848f9489f348a3008dff5512f164ce5583130f96d2f1b93cb54aa396a52620 |
| A1-axioms.log（本ディレクトリにも保存） | 90793 | 3782ee0f1f68e76ed2fbe6ff85570214cae1eec2b9968706514ff078f30aa35d |

### 後続段への申し送りと停止条件

A2は実際の元の式のvalueOf?/toTerm?からuを得て、`valueBindingType a cs u` と `bindingValueGuide? a cs u effect child actions` を同じa・cs・uで使う。最終型は一層のRであり、中間の入れ子の型は証拠の内部にだけ現れる。.15のArgの型と義務のfrom、.15LのBindingの型にも同じ正規形を写す。dataのcsは実際の所有元の構成子表から得る。対象外では旧型・旧候補を保つ。

反射性のLogicCertificateのqueryは現在noneであり、A2で実際のpath・前提列・目標を診断用に付ける。既存の外部証明書のpath/indexを反射性へ転用しない。actionsも呼出側が実作業に対応させて供給し、新しい経路の予算切れで旧受理を失わせない。例の一操作の会計を、全実作業の計上の証明として写さない。

A3は全域なTy/Tel/Eff.substValueTermsとupValueTermsを使う。未知のslotをnoneとして整数0へ置換せず、構文上の保持条件外の層を先に除く。保持条件とouterTypeWithValues、旧候補、引数の名前の並べ替え・list要素の実入口は未接続であり、A1だけを根拠に.15/.16の新しい受理を有効にしない。

A2LのjoinTypeの決定的な忘却・基のBoolの全層の事実・補完した成功全件の保持は計画へ反映済みであり、実装は後続段で行う。.15L/.30は型検査の内部、Rと精密名・署名の書き出しと全比較はR50という判断も保つ。

停止条件に当たる点はない。主な十言明の前提・結論、公理・Builtins.*Assumptions、結論の強さ、宣言的判断、書ける形を変える必要はなかった。新しい設計者判断は求めない。取りまとめには、上記の定義・言明・仮定と証拠を段A1の早期レビューへ渡す。

A1レビュー所見6の処置として、受理JSONの一覧の欄名をbaseline_lean_source_inventoryへ改めた。この欄は開始版のソースの一覧であり、候補の版のハッシュではない。候補の同一性は言明・構造の監査と全既定build、交換試料の再実行で確認する。


## 段 A2

開始版は `0127cd868a9cf35daa38374a63b9aec9523bfcdb`。`git log -1` で、A1レビューを記録した `Record the Opus early review of L-R10b.a stage A1` の後のHEADであることを確認した。gitの書込み・コミットは行っていない。A1の生成物が残っていたため、全体の作り直しは不要だった。

A1レビューの全九所見の処置を先に行った。Rustの葉は案(b)とし、.15で注記を直し、既存field_relation（measure=None）を使うこと、R50ではRustが出す証明書にvalueBindingReflが現れないことを申し送った。dataの列を所有元の宣言順の全件へ固定し、A2の型と案内の一致・開いた側の例を完了条件へ加えた。計画と07-04の記述、開始版の一覧の欄名、意図した拒否の分類、A2LのFloatの大きさの見込みも訂正した。所見ごとの処置は [レビューの末尾](../../reviews/RV-L-R10b.A1.md#処置) に記した。

### 変更したファイル

以下のRは `formal/Benitoite/Release/Refinement/`、Sはその `Surface/` を表す。既存15ファイルを変更し、1ファイルを追加した。最終の内容のSHA-256は [A2-source-fingerprints.json](A2-source-fingerprints.json) に固定した。

| ファイル | 変更 |
|---|---|
| S/CheckValueBinding.lean | BindingMode、型と案内を組で返すbindingValue?、一致の補題、元の式から生成するbindingAt?、操作列、独立検査で候補を選ぶpreferCheckedと受理保持の補題 |
| S/CheckInferCertificates.lean | Certificatesに内部のbindingModeを追加。外部のlogicCertificatesの型と読み方は保持 |
| S/CheckInfer.lean・S/CheckOpenInfer.lean | Sequence.terms、指定位置の強化、pipeの左辺、ordinaryの候補の再検査、期待型のある入口の受理保持の補題 |
| S/CheckEntrypoints.lean・S/CheckDeclarations.lean・S/CheckDeclarationsSound.lean・S/CheckOpenDeclarations.lean | Certificatesの一欄の位置指定の構築を `{logic := q.logicCertificates}` という名前指定へ変更。入力・checker・健全性の言明は保持 |
| S/CheckInferExamples.lean・S/CheckOperationRangeExamples.lean・S/CheckPredicateProjectionExamples.lean | 同じ構築記法の変更。旧い受理・拒否・停止の言明を保持 |
| S/CheckClauseExamples.lean・S/LogExamples.lean | 同じ構築記法の変更と、既存三定理の局所的なmaxHeartbeats。前者の一件は1200000、後者の二件は8000000。関数のproofStepsと証明書を変更していない |
| R/SurfaceCheckedMainExamples.lean | 旧案内の厳密な形を使う非公開の補助をordinaryへ明示。実入口の成功は新しい受理保持の補題から導く。公開の言明を保持 |
| S/ValueBindingInferExamples.lean（新規）・formal/Benitoite.lean | 実際の推論と独立checkerを実行する16の名前付き定理を追加し、既定importへ接続 |

01-12の「値の束縛の観測関係と値の項置換」、07-04の同じ対応行とLean先行の段落も同じ差分で更新した。値の束縛は接続済み、outerTypeの値置換・letの補完・Rustの接続は未実施と区別した。主な十言明のファイル、宣言的規則、checker本体、脱糖の規則、Builtins.*Assumptions、Exchangeの形式と読出しは変更していない。

### 定義と補題の旧と新

| 名前 | 旧 | 新 |
|---|---|---|
| 両Sequence | types/effect/build | types/terms/effect/build。termsは同じソース順・同じ長さの `List (Option Term)`。someの項は束縛前のΓの番号を持つ |
| CheckValueBinding.BindingMode | なし | ordinary/related。指定位置の引数と内部の候補生成の選択に使う。検査を省く設定ではない |
| CheckInfer.Certificates | logicだけ | logicと `bindingMode := .related`。Check.Input・交換入力・Soundの欄は追加しない |
| bindingValue? | なし | `(a,cs,u,effect,child,actions) → Option (Ty × Guide)`。bindingValueGuide?が成功する分岐だけで `(valueBindingType a cs u,g)` を返す |
| bindingValueGuide_isSome | なし | 同じa/cs/uについて `bindingValueGuide? ... .isSome = valueBindingRelation? a cs (var 0) (lift u) .isSome` |
| bindingValue_type | なし | `bindingValue? ... = some (t,g) → t = valueBindingType a cs u` |
| bindingAt? | なし | `Declarations → Ctx → List Pred → List Nat → Expr → Ty → Eff → Guide → Option (Ty × Guide × Term)`。元のvalueOf?/toTerm?と所有元のdataConstructorsを使う |
| bindingProofActions | なし | fieldRelationの連言の数をmとして、書出しm+1操作と検査m+1操作を返す。全実作業との一致は結論しない |
| 両bindValue | なし | ordinaryなら元のSynthとnone。relatedならbindingAt?で型・案内・項を同時に生成し、対象外なら元のSynthとnone |
| 両inferExprsFuel | fuelの後にq/certs | fuelの後にmode/q/certs。Types_consの子と後のbindParamsに同じRを使う。builder・spread前後・interpolationの4箇所はordinary、指定位置の8箇所はrelated。部分適用の固定式は強化せずtermsにnoneを置く |
| 閉じたinferExpr/inferBlock/inferBlockExpected、開いたinferBlockExpected | 単一候補を返す | relatedを実入口と同じ有限支持付きcheckerで検査し、不成功なら同じ外部証明書・予算のordinary候補を検査する。両方が不成功ならrelatedの結果と診断を保つ |
| preferChecked_legacy | なし | `legacy () = ok value` かつ `test value = true` なら、`∃ result, preferChecked test preferred legacy = ok result ∧ test result = true` |
| 両inferBlockExpected_legacy | なし | ordinaryのinferBlockExpectedがlegacyを返し、その案内が同じtarget/allowedのcheckerを通るなら、元のcertsによる入口が返す案内にも同じ成功が存在する |
| SurfaceCheckedMainExamples.body_result | 旧い案内の等式で実入口を展開 | 同じ言明を保ち、旧案内の独立検査とinferBlockExpected_legacyから、新しい実入口の成功を示す |

反射性は新しい葉を直接生成し、外部の(path,index)へ問い合わせない。内部の識別は葉のsort・構成子列・元の項で行い、query.pathは診断のソース位置に使う。一般の数値の含意は既存logicProofで別に検査する。型と案内を組で返し、一致の二補題も加えたため、A1所見2の有効化の重複を例だけへ依存させていない。旧受理は候補全体の独立検査とpreferChecked_legacyから保つので、任意の子の案内についての構造帰納的な受理定理はこの段の証明には不要だった。

bindingProofActionsの操作列は、生成する有限の節の根と各連言の書出し・検査を数える。raw再生と全実作業の会計との区別は既存ProofContractのままであり、Rustの探索費用や実行時間との一致を証明したとはしない。Rustは案(b)によりこの葉を生成しない。

### 完了条件 G と証拠

以下の `<記録>` はこのresults.mdのディレクトリを表す。Leanの各コマンドはrun-command.pyで40分上限を付けた。計測器をA1から再利用したため、末尾の機械用タグはA1_MEASUREMENTのままであり、実行の識別はargvとA2のファイル名による。

| 条件 | コマンド・確認 | 結果の行 |
|---|---|---|
| G1 全既定build | `cwd=<repo>/formal` で `lake build`。最後はA2-build-08.log | [要約](A2-final-build-summary.log): `Build completed successfully (2485 jobs).`、exit=0、error_lines=0、sorry_warnings=0、67.025秒 |
| G1 作業末の入口 | `scripts/check.sh --level work --base 0127cd868a9cf35daa38374a63b9aec9523bfcdb --only formal_build` を一度実行 | [A2-work.log](A2-work.log): `== formal_build`、`selected checks passed`、exit=0、1.013秒 |
| G2 穴 | `rg -n '\b(sorry|admit)\b' formal --glob '*.lean' --glob '!**/.lake/**'` | [静的監査](A2-static-audit.log): `holes: 0 matches; rg exit=1`。検索の失敗の終了2ではない |
| G2 公理宣言 | `rg -n '^\s*(private\s+)?axiom\s' formal --glob '*.lean' --glob '!**/.lake/**'` | `axiom_declarations: 0 matches; rg exit=1`。開始版にも宣言はなく、新規0 |
| G2 公理依存 | `cwd=<repo>/formal` で `lake env lean -M 12288 ../<記録>/A2-axioms.lean`。`python3 <記録>/audit-axioms.py --source A2-axioms.lean --log A2-axioms.log --report A2-axiom-dependencies.json` | [印刷](A2-axioms.log)・[監査](A2-axioms-audit.log)・[依存一覧](A2-axiom-dependencies.json): `印刷命令: 824、結果: 824`、`依存公理: Classical.choice, Quot.sound, propext`、`判定: OK`。A1の739項目を全て保持し85項目を追加。sorryAx・許可外の公理なし |
| G3 十言明・信頼条件 | `python3 <記録>/audit-a2-signatures.py` | [監査](A2-signatures-audit.log): `主な言明: 10/10 同一`。十言明は証明を含めファイル全体が一致。許可一覧外の全既存formalファイルにも差がなく、宣言的判断・Assumptionsを保護 |
| G3 既存公開定理と位置 | `python3 <記録>/audit-a2-structure.py` | [監査](A2-structure-audit.log): `既存公開theorem: 92言明の前提・結論を保持`。旧Certificatesの構築記法だけを正規化した比較。両推論器のordinary4箇所・related8箇所とpipe左辺、型と案内の同時生成、dataの宣言順も確認 |
| G4 写し | 01-12と07-04を同じ差分で更新し、開始版とのtextブロック比較 | `01-12既存textブロック: 24件同一`。言語仕様の既存のtext例を変更しない |
| G5 適用例 | 既定importのValueBindingInferExamplesの16定理を通常のLean kernelで検査 | 下表の受理・拒否・停止。native_decideや新しい公理を使わず、cbvの証明も824項目へ含めた |
| G6 時間・資源・控え | run-command.pyのargv/exit/外側の秒数/ru_maxrss、snapshot-a2.pyの追跡済み差＋新規ファイル | [コマンドの記録](A2-command-evidence.json)・[控え](A2-checkpoints.json)。上限による停止0。最終buildのru_maxrss=3214786560 bytes |
| G7 基準試料 | `python3 <記録>/audit-acceptance.py --output <記録>/A2-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <指定のcheckpoints>/A2-acceptance` | [再実行](A2-acceptance.json): `total=8, accepted=7, lost_acceptance=0`。入力・表・証明書のハッシュを照合。同じ予算・同じ証明書の成功7件を全件保持 |
| G8 Rustとの全比較 | この段の実行対象外 | 計画どおりB6/R50の担当へ残す。A2の成功でRustの接続や全比較を完了扱いにしない |

作業末のworkは成功時のlakeの生出力を残さないため、同じformalソースの直前の既定buildを計測器で保存し、workはキャッシュの確認とした。計画第6.4節に従い、text例24ブロックが同じなのでRustのspec_examplesは省略した。読み取り専用の `python3 tools/spec-coverage/spec_coverage.py` は終了0、`Unfilled first-release acceptance conditions (未記入): none` だった。Rustの全lib・clippy・fmt、check-formal.shはこのLeanだけの段へ追加していない。

基準8入力の残る1件はbatch3の意図した拒否であり、開始版と同じ `unsupported exchange field: refs`、終了2だった。Version.leanのrejectFieldsとtest_batch3_exchange.pyの期待どおりの拒否というA1所見7の根拠を保つ。A2開始版0127cd868a9cf35daa38374a63b9aec9523bfcdbの入力・表と19ソースのハッシュも、固定済みの基準と全件一致することをgit showで確認した。baseline_lean_source_inventoryの19ファイルは開始版のソース一覧であり、候補の版のハッシュとしては使わない。その既存の公開言明は、変更したファイルでは上記の92言明の比較、それ以外ではファイル全体の同一性と既定buildのkernel検査で保持した。

### 受理・拒否・停止の例

| 例・定理 | 確認した境界 |
|---|---|
| positive_call・public_entry・open_positive_call | needPositive(1)を閉じた実入口と開いた期待型の入口で受理し、同じ外部証明書で0を拒否。関係のないordinary候補では1も通らない |
| named_arguments・open_arguments_elements_fields | ソース順の0/1を契約順[1,0]へ並べて受理。拒否側[0,1]では名前の列もその契約順に合わせ、名前不一致でなく正の整数の義務で拒否 |
| elements_and_fields・open_arguments_elements_fields | listの正の要素1を受理、0を拒否。recordの欄の並べ替えを受理し、正の欄へ0を渡すものを拒否。独立checkerへ同じRの型列を渡す |
| non_value | blockの最後が1でも、元の式がvalueOf?の形でなければ関係を作らず、正の整数の義務を通さない。閉じた側・開いた側で同じ拒否 |
| low_budget_legacy・budget_unknown | 追加の反射性の予算が足りなくても、従来の無篩の契約の成功を保持。両候補で成功しない正の契約ではunknownを保つ |
| pipe_argument | 値の左辺1は正の契約へ渡せるが、0は渡せない |
| sequence_order・ordinary_sequence・function_local | ソース順の型と元の項、ordinaryでの元の型とnone、sortを持たない関数の局所の非強化を、生成後の案内の再検査とともに確認 |
| nan32_element | binary32のNaNの元のビット列の項から反射性を自動生成し、Sequenceの子を独立検査。IEEE等号単独へ置き換えない。A1の両幅NaN・±0の例も全既定buildで保持 |
| owner_constructor_order | 所有元の二構成子を宣言順[Second,First]の全件で使う。字順の[First,Second]とは型の構文が一致しないことと、生成した案内の受理を同時に確認 |
| nonempty_certificate_legacy | 外部証明書use 4が旧候補では成功するが、R追加後には前提の番号がずれて失敗する。入力の証明書を変更せず、新しい実入口が旧候補を再検査して成功することを確認 |

### 試行、所要、ずれと申し送り

最初の全体成功はA2-build-05で、依頼全体の開始から約36分、A2の最初の単独検査から約28分だった。短い試行で両推論器・旧候補・主要例まで見通しが付いたため、了承済みの上端3時間の範囲で続けた。上端の2倍を超える見込みも、40分を超えるコマンドもなかった。

初期のbuildの失敗はCertificatesの位置指定の構築、Sequenceの新しい欄とmodeの引数、旧い案内そのものを要求する非公開の補助証明、既存例のheartbeatsの上限によるものだった。局所上限への書き方と追加例の名前空間の誤記も修正した。言明の弱化、未証明の目標の穴埋め、宣言的規則の変更は行っていない。成功した全体buildは05・07・08であり、各区切りの控えは05・06・07、作業末の同一ソースの控えは08である。01〜04は単独検査の区切りの控えである。最後の07/08は新規Leanファイル1件も含む73680 bytesの同じ差分となる。

所要の最終時刻は末尾の計測欄に記す。能動時間の概算は約30〜40分であり、専用の開始・停止の時計で実測した値ではない。Leanコマンドの外側の累計は1287.768秒（約21分28秒）で、文書・監査の準備を並行した待ちを含むため、能動時間へ単純加算しない。独立レビューの待ちは0である。ru_maxrssはos.wait4の値であり、同時に動く全プロセスのメモリ合計ではない。200 KBを超える生のbuildログは指定のcheckpointsへ置き、大きさとSHA-256をA2-command-evidence.jsonへ残した。恒久的な証拠は、この結果、最終buildの要約、公理・言明の監査、受理JSONにまとめた。

A2は値の束縛へのRの導入までである。outerTypeは既存のdropBoundのままであり、termsを使う結果型の置換はA3へ残す。注釈なしletとjoinType・Boolの全層の事実の変更はA2Lへ残す。推論で型と案内の両方を変えた後にも旧受理を保つ一般補題が必要と分かったため、preferChecked_legacyと両inferBlockExpected_legacyをこの段で実装した。checkProgram_soundや表層の健全性の定理の字面を変えず、独立checkerの成功へ戻す形で接続できた。

処理系.15はbindingAt?の元のvalueOf?/toTerm?の判定、所有元のdataConstructorsの全件・宣言順、同じRをArgの型と義務のfromへ置く形を写す。位置の対応はSequenceのソース順と既存positions/recordFieldsに従う。builder・spread・interpolation・固定式を強化しない。RustにはvalueBindingReflを足さず、certificate.rsの14構成子の注記だけを.15で直す。R50の証明書の照合ではRustの出力にこの葉が現れないことを確認する。書出しの切替えは従来の判断どおりR50とする。

停止条件に当たる点はない。主な十言明の前提・結論、公理・Builtins.*Assumptions、結論の強さ、宣言的規則、書ける形を変える必要はなかった。設計者の新しい判断は求めない。独立レビューと取り込み、A2L・A3以降とRustの接続の実装は取りまとめ・後続の依頼へ渡す。

計測欄（JST、2026-11-14）: 依頼全体は19:08:26〜20:03:56、外側55分30秒。A2の最初の単独検査のログから最終照合・記録整理までの区間は19:16:35〜20:03:56、外側47分21秒である。A2の最初の定義の編集は単独検査の直前であり、その開始秒は別計時していない。


## 段 A2L

開始版は `c326e2a3cce276a6975e4706fcc940052603a877`。git log -1で取りまとめのA2のコミットを確認した。設計者のJ-L3と計画第3.5節・N1に従い、注釈由来の情報は型付き入力の補完だけに使う。実装と検査の結果を以下に記す。

### 結果と変更したファイル

段A2Lの実装とGの検査を終えた。注釈のない通常名のbind/shadowで、元の右辺が値の式である場合だけ、型付き構文のboundTyへ元の値との関係を補完する。閉じた推論と開いた推論の両方が同じ型を読み、既存のB_Bind・E_Refine・E_Subで再検査する。既定buildは終了0、誤り0、sorryの警告0である。主な十言明、宣言的規則、公理宣言、Builtinsの仮定は変更していない。独立レビューと取りまとめの受け入れはこの実装報告の後に残る。

以下のSは `formal/Benitoite/Release/Refinement/Surface/` を表す。

| ファイル | 変更 |
|---|---|
| 新規 S/LetBindingSource.lean | 注釈由来、対象の選別、Rへの型の補完、core・sort・二重補完の保持、一つの束縛の脱糖の一致 |
| 新規 S/LetBindingCompletion.lean | 本体内位置の有限表による全構文の走査。constEの内部は走査せず、定義と実装メソッドの本体へ適用 |
| 新規 S/LetBindingSourceSound.lean | 実際の値・項・sortからの関係の特定、形成と支持、閉じた/開いた型付け、全走査とProgramの脱糖の一致 |
| 新規 S/LetBindingExamples.lean | 正値・0・未使用の外部証明書の互換、生成した反射性の葉の改ざんを独立検査が断る例 |
| 新規 S/LetBindingCases.lean | 明示注釈、非値、パターン、builder、定数、別名、shadow、13sort、Float、開いた範囲、Boolの全層、結合の例 |
| 新規 S/LetBindingProgramExamples.lean | 補完した非空のProgramを実際のcheckProgramAcceptedで受理する例 |
| S/CheckValueBinding.lean | bindingPredicatesEq・bindingSeed?・bindingAs?を追加。元の項と同じ関係の末尾を照合し、導入元の型へ適合させる子を受け取る |
| S/CheckInfer.lean・CheckOpenInfer.lean | 両coerceExprの自動導入。related側の共通coreへの結合、Boolの全層とguardの連言。ordinary側は従来の候補を保持 |
| S/CheckInferExamples.lean | 真のRの導入が自動で可能になったため、診断用の拒否入力を偽の等号へ変更。成功入力と主な言明は変更しない |
| formal/Benitoite.lean | 新しい六モジュールを既定のimportへ追加 |
| 01-12・07-04 | 型付き入力の補完、独立検査、形成・型付け・脱糖の一致、N1の写しを同じ変更で追加 |
| 本ディレクトリ | 言明・構造・公理の監査、補完入力の再実行器と結果、控えとコマンドの要約。本計画第3.5・7.2節も実装の形へ補足 |

### 定義と補題の旧と新

新規の公開宣言82件の言明を [A2L-declarations.md](A2L-declarations.md) に記した。いずれも開始版に対応する宣言はない。追加した三つのCheckValueBindingの補助も公理監査へ含めた。以下は設計上の差と、各前提の供給源である。

| 定義・補題 | 旧 | 新と前提の供給源 |
|---|---|---|
| LetOrigin・LetSite・LetSourceInfo・LetSourceTable | なし | inferred/written/legacy、named/discard/pattern/builder/constant、本体内位置の有限表。sourceAtは最初の一致を読み、未指定はlegacy。補完専用でありInput.Soundや交換へ追加しない |
| eligibleLet | なし | inferredかつnamedかつ元のe.valueOf?.bind Val.toTerm?の成功。注釈や対象外の構文を推測で変更しない |
| relation?・containsRelation・completeLetType | なし | 実際の項uとsortからfieldRelation s cs none self (lift u)を作る。dataのcsは所有元の全件を宣言順に使う。有効化されない場合は元のa。同じ関係の全連言が既にあればaを保ち、それ以外はTy.refineNorm a p |
| completeLet・completeLastLet | なし | bind/lastBindのboundTyそのものをcompleteLetTypeの結果へ置く。式と続きとBindKindは保持する |
| completeExpr/Exprs/Holes/Arms/Clauses/Block・completeProgram | なし | 定義と実装メソッドの本体を走査して束縛の型だけを変更。署名、ラベル、位置、子の順序は保つ。定数の内部は除外。本体内位置は補完専用であり証明書のpathとは別 |
| completeLetType_unchanged / core / sort / ranges / support / idempotent | なし | 対象外なら=a、coreとsortは同一、RangesScopedは同値、元の有限支持を保持、二度目の補完は同一。メタデータの正しさを仮定しない |
| relation_spec / from_value / sorted_wf / declared / entails | なし | 実際のvalueOf?/toTerm?、同じsort、項のHasSortとDeclared、dataの各構成子について両項の宣言照合を使う。反射的な含意はA1の自動の葉で任意の前提列に対して構成する |
| completeLetType_formation / formation_open / typed / open_typed | なし | 元のaのAnnotation/AnnotationRとe:a、生成されたpの既存Sorted/WF/Declaredからtの形成とe:tを構成。pの形成は直前のrelationの補題から供給できる。由来が真だから形成や含意を仮定する形にはしない |
| completeLet_typed / completeLastLet_typed、開いた二補題 | なし | e:tと、実際のΓ.extend tの下の続きの導出から既存B_Bind/B_LastBindへ接続。元の続きが無条件に強い文脈でも通るとは仮定しない |
| completeLet_desugar_eq / completeLastLet_desugar_eq | なし | 補完前後の同じeとrestの脱糖項は同一 |
| completeExpr/Exprs/Holes/Arms/Clauses/Block_desugar_eq・completeProgram_desugar_eq | なし | 全ての外側文脈・Position・opPrimについて、全走査と全Programの脱糖は同一。binder数、評価順、評価回数を変更しない |
| bindingSeed?・bindingAs? | なし | 目標の末尾の連言が元の項の関係と一致するときだけ導入元の型を復元する。子をその型で独立検査してから自動のE_Refine、正規形のE_Subを作る |
| 両coerceExpr | 一般のE_Refineで外部又は既定のlogicProofを読む | relatedで実際のRに一致する場合は自動の反射性を使う。元の右辺が既に精密なら導入元への適合を先に検査。ordinaryは旧経路を保つ |
| 両joinType | 両方向失敗後は既存の関数の潜在効果の結合等へ進む | relatedでcoreが構文で等しければ共通coreを返す。異なる潜在効果を持つ関数型はcoreが異なるため従来の結合へ進む。ordinaryは旧規則 |
| 両branchFacts・boolHints | 基のBoolに直接付いた一層だけを読む | relatedでは全層を内側から原子へ分解する。各候補を既存の前提・目標・番号で検査し、証明できない自動候補は除く。腕のguardは全原子の連言。ordinaryは旧候補 |
| 両inferBlockFuel / inferBlockExpectedFuelのbindの腕 | 明示されたboundTyで右辺と続きの文脈を検査 | 腕の本文を変更しない。補完された同じboundTyを通常の型として読む |

主な十言明を含む三ファイル全体と、変更を許した五つの既存formalファイル以外は開始版と同一である。既存の公開theoremは変更ファイル内の24言明をそのまま保持した。例外の `refinement_accept_reject` と `nested_proof_errors` は、真の1=1に不正な外部証明書を渡して失敗させる入力から、2=1を要求する入力へ変更した。privateのnestedRefinementと匿名の診断の証人も同じ拒否入力へそろえた。自動で正しい証拠を作れる入力の拒否を維持するために、その証拠の利用を止める設計は採っていない。主な言明や健全性の結論の弱化ではない。

### 完了条件Gと証拠

`<記録>` は本ディレクトリ、`<一時の出力先>` は依頼で指定された控え先を表す。コマンドのargv、終了値、計時、最大常駐量、大きさとSHA-256は [A2L-command-evidence.json](A2L-command-evidence.json)、控えは [A2L-checkpoints.json](A2L-checkpoints.json) にある。200 KBを超える生ログは本ディレクトリへ置かない。

| 項目 | コマンド・方法 | 結果の行と解釈 |
|---|---|---|
| G1 全既定build | cwd=formalで `lake build`。最終はA2L-build-07.log | [最終要約](A2L-final-build-summary.log): `Build completed successfully (2491 jobs).`、exit=0、error_lines=0、sorry_warnings=0、63.515秒 |
| G1 作業末の入口 | `scripts/check.sh --level work --base c326e2a3cce276a6975e4706fcc940052603a877 --only formal_build` を最終の既定build後に実行 | [A2L-work.log](A2L-work.log): `== formal_build`、`selected checks passed`、exit=0、1.012秒。生ログと計測を残す既定buildの後のキャッシュ確認 |
| G2 穴と新しい公理宣言 | `rg -n -e '\bsorry\b' -e '\badmit\b' formal --glob '*.lean' --glob '!**/.lake/**'` と、公理宣言の `rg -n '^\s*(private\s+)?axiom\s' ...` | [静的監査](A2L-static-audit.log): `holes: 0 matches; rg exit=1`、`axiom_declarations: 0 matches; rg exit=1`。道具の失敗の終了2ではない |
| G2 公理依存 | cwd=formalで `lake env lean -M 12288 ../<記録>/A2L-axioms.lean`。`python3 <記録>/audit-axioms.py --source A2L-axioms.lean --log A2L-axioms.log --report A2L-axiom-dependencies.json` | [印刷](A2L-axioms.log)・[監査](A2L-axioms-audit.log)・[依存](A2L-axiom-dependencies.json): `印刷命令: 909、結果: 909`、`依存公理: Classical.choice, Quot.sound, propext`、`判定: OK`。A2の824件を全て保持し85件追加。sorryAxと許可外の公理なし |
| G3 主な十言明・信頼条件 | `python3 <記録>/audit-a2l-signatures.py` | [監査](A2L-signatures-audit.log): `主な言明: 10/10 同一`。証明を含むファイル全体が一致。宣言的規則・Assumptions・Inputの信頼条件・準備と交換の実装を変更しない |
| G3 構造と既存公開定理 | `python3 <記録>/audit-a2l-structure.py` | [監査](A2L-structure-audit.log): 両bindの腕の本文不変、子のseedへの適合、共通core、Boolの全層、互換候補、data全件を確認。既存公開24言明同一、拒否入力の二言明の変更を明示 |
| G4 写し | 01-12・07-04を同じ差で更新し、開始版の既存textブロックと比較 | [静的監査](A2L-static-audit.log): `01-12... existing text blocks 24 unchanged`。説明の写しだけなのでRustのspec_examplesは追加しない |
| G5 境界例 | 新規六モジュールを既定importから通常のLean kernelで検査。途中は `lake env lean -M 12288 <file>` | 新規の例は21定理。正値、対象外、独立再検査、Float、開いた範囲、N1、実Program入口を下表のとおり検査。native_decideは使わない |
| G6 時間・資源・控え | run-command.pyの外側40分上限、os.wait4、snapshot-a2l.pyによる追跡済み差と新規六ファイル | 計測したコマンドの上限超過0。最長414.936秒。最大ru_maxrss=5,691,572,224 bytes。控えA2L-08/09は80,991 bytesで同一ハッシュ。途中の失敗とその修正もコマンド一覧へ保持 |
| G7 通常の基準試料 | `python3 <記録>/audit-acceptance.py --output <記録>/A2L-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <一時の出力先>/A2L-acceptance` | [再実行](A2L-acceptance.json): `total=8, accepted=7, lost_acceptance=0`。入力・表・証明書・予算のハッシュを固定。batch3は意図した拒否のまま |
| G7 補完した成功全件 | cwd=formal、出力先の環境変数BENITOITE_A2L_REPLAY_DIRを指定し `lake env lean -M 12288 ../<記録>/A2L-replay.lean` | [台本](A2L-replay.lean)・[結果](A2L-completed-acceptance.json): `total=7, lostAcceptance=0, changedTypes=1`。同じ材料から作ったProgramの対象のboundTyを実際に補完し、同じinput・acceptでcheckProgramAcceptedを再実行。batch4の1束縛が変化 |
| G8 Rustとの接続 | 今回は実行対象外 | .15L・.20・.29へ実装した名前と形を申し送り。交換の書き出しの切り替えと全比較はR50。check-formal.shを実行したとの主張はしない |

作業末のdry-runはformal_buildに加えてspec_tallyとspec_examplesを選んだ。仕様のtext例24件が同一であるため、計画第6.4節に従ってspec_examplesを省略した。`python3 tools/spec-coverage/spec_coverage.py --self-test` は `self-test passed`、通常の集計も終了0で `Unfilled first-release acceptance conditions: none` だった。形式化の節を含む既存の未参照の一覧は残り、Rustの検査を追加した結果ではない。空白の検査も終了0である。

基準版のcheckProgramAcceptedを含むLeanの19ファイルの一覧は、有限の成功入力19件という意味ではない。開始版の一覧を固定したまま、既存の受理の言明を同じ既定buildで再検査した。有限交換試料は8入力中7成功であり、その成功7件の補完入力も全件再実行した。既存の型付き入力には注釈由来がないため、本番ではlegacyとする。再実行台本だけが対象の通常名の値の束縛をinferredとして試す。

### 受理・拒否の例

| 契約 | 実際の検査 |
|---|---|
| 注釈なしの正値 | positive_let・positive_let_open。5は受理、0は拒否。反射性は自動、5から正値への整数の含意には独立の外部証明書を供給 |
| 実Program | completed_program_accepted。needPositiveとmainの二定義を持つProgramをcompleteProgramで補完してcheckProgramAcceptedを受理 |
| 明示注釈と非値 | written/legacyのInteger=5を勝手に強化しない。正値注釈への0を拒否。block・paren・constE・基の型を返す呼出しは新たな関係なし。既存の精密な注釈と非値の精密な結果型は保つ |
| 別名とshadow | 通常名とshadowのlet m=nを、束縛前のnの位置を参照するRで保存。閉じた/開いた入口で受理。正値の移送には外部の等式と整数の証明書を使う |
| パターン・builder・定数 | Boxのパターンの欄へリテラル5との関係を推測しない。Unitのパターンとbuilder後のUnitは旧規則で受理。builderの位置を通常局所として読む入力は拒否。constEの内部は補完しない |
| 全有効sort | supported_sortsで13sortの開いた局所を外部の反射性証明書なしで保存。dataのBoxも所有元の全構成子列を使う |
| Float | 二幅のfiniteの局所から基のFloatをseedにした別名を受理。NaNの束縛を受理。+0を−0との関係の型で束縛する入力は拒否 |
| 不正な型と証拠 | Boolのseedへ整数5を渡す入力、0とのRへ5を渡す入力を拒否。letBinding_checkedでは正常な案内を受理した後、E_Refineの葉をuse 999へ改ざんした同じ案内を拒否 |
| 未使用の証明書 | 通常のInteger=5で使われなかった不正な外部証明書があっても、補完前後とも受理。自動の反射性へこの証明書を流用しない |
| 開いた範囲 | rvar 0を持つScope.PathInの局所と結果を保ち、その間で正値の局所を使う。値番号だけを延長し、範囲をTopへ変更しない |
| N1 | Boolに既存の0<xの層がある局所を束縛し、一層の連言と入れ子の両方で枝の利用を受理。閉じた/開いた入口を確認。異なるRのIntegerの枝を通常の引数へ渡す例と、異なる潜在効果を持つ関数型の結合も受理。guard_layersは一層と入れ子の両方で、真のguardの腕が元のBool値との関係を使えることを要求し、開いた入口でも確認 |

### 短い試行、ずれと申し送り

計画第6.3節に従い、test-auditの四問は次のように適用した。Rustのテストの監査キャンペーンは行っていない。

1. 守る契約は、元のソースの選別とboundTyへの補完、同じ右辺の独立検査、開いた範囲と値番号、Boolの全層と結合、同じProgramの実受理である。型を表示するだけの確認を受理の証拠に数えない。
2. 現実的な退行は、明示注釈や非値の強化、shadowで新しい自己を読むこと、元のseedへの適合の省略、NaNにIEEE等号だけを使うこと、Boolの内側の層や共通coreの忘却を落とすこと、未使用の証明書を新しい問い合わせへ流用することである。改ざんの例は、生成側を信頼してcheckerの再検査を省く退行を対象にする。
3. A1/A2は主に一時の引数の束縛であり、注釈由来のSource補完から通常のletを構成する契約は持たない。閉じた/開いた推論は別の実装、Program入口は材料と準備を含む別の境界なので、それぞれ代表例を置く。sortの行はsupported_sortsの一表へまとめた。形式化の構造・公理の静的監査は、利用者の振る舞いの試験とは区別する。
4. 本番のInputや交換にテスト専用の注入欄を足していない。LetSourceInfoは設計者が決めたSource補完そのものの入力であり、checkerへ渡す成功フラグではない。独立の外部証明書は既存の入口から供給し、材料や検査の段をテストダブルへ置き換えない。

最初の単純な補完と両推論の最小例は、開始から約25分の11:31:24 UTCに最初の既定buildを通った。計画の30〜45分の試行枠内であり、残る主な作業を形成・型付け・全脱糖の構造帰納と境界例・監査へ絞れた。最初の成功時点で全Gが完了したとは扱っていない。全脱糖の証明では直接のcalleeとpipeの脱糖、部分適用の穴の数・位置・名前を保つ補題が追加で必要だった。

一度、外部証明書を優先してから自動の反射性を使う形を試したが、通常入力では未使用だった不正な証明書が補完後の問い合わせに一致すると受理を失う入力を確認した。最終実装ではrelatedのRの導入は外部証明書を読まず、ordinaryは旧経路を保つ。unused_certificate_preservedを既定buildと公理監査に含めた。別名とFloatのfiniteの例では、補完前のseedより右辺の推論型が精密になるため、bindingSeed?で元の型へ適合させる子が必要だった。この適合も既存checkerで再検査する。

条件付きのBoolについて、`(self=true ∧ 0<x) ∨ (self=false ∧ ¬(0<x))` を持つ局所から既定の候補生成だけで正値へ移す追加試行は、補完前後とも拒否された。予算10,000でも同じである。[再現入力](A2L-conditional-limit.lean)と[出力](A2L-conditional-limit.log)を保存した。これは基準の成功試料の脱落ではなく、任意の条件付きの含意を自動生成できるという保証を追加する結果でもない。反射性の生成と、一般の含意の証明書を区別する従来の契約を保つ。

Floatの関係の導入は既存どおり七連言であり、反射性の操作列は一回あたり16操作、整数は4操作である。二重補完はcontainsRelationで避けるが、異なる局所の束縛を続けると関係の型と証拠は増える。長いFloatの連鎖の性能・予算境界やRustとの全実作業の会計一致はこの段で測定していない。ProofContractのrawの再生と全実作業の会計の区別を保つ。

処理系への写しは計画第7.2節へ補足した。.15Lは元のASTの型注釈の有無・通常名・元の値の式からcompleteLetTypeと同じ条件を使い、Bindingの型と局所の型を同じRへそろえる。.20は両方向失敗後の共通coreへの忘却、.29はBoolの全層の原子とguardの連言を写す。自動の反射性へ外部証明書を使わず、Rの導入元への適合を省かない。書き出しと全比較はR50である。

停止条件に該当する変更はない。主な十言明とその展開先の信頼条件、宣言的規則、書ける形を保った。設計者による新たな判断を要する分岐はない。独立レビュー、取りまとめの受け入れ、後続A3/A4、Rustの接続は別の作業である。

### 所要と控え

開始は2026-11-14 11:06:40 UTC（20:06:40 JST）である。最終の記録照合までの外側の所要は末尾へ記す。能動時間は専用の開始・停止時計では測定しておらず概算である。保存した計時付きログ55件の外側の累計は2,438.004秒（約40分38秒）であり、文書の準備などと並行した待ちを含むため能動時間へ単純加算しない。独立レビューの待ちは0である。計画の上端8時間の2倍に達する見込みはなく、途中停止はしていない。

既定buildの成功後は毎回、開始版との差と新規LeanファイルをA2L-<連番>.patchへ控えた。控え01/02/04は単独検査後の追加の控え、03/05/06/08はそれぞれ成功した既定build後、07/09は作業末の入口の成功後である。最終の08/09は新規六ファイルを含む同一の80,991 bytesである。途中の控えを段の受け入れ済み版とは扱わない。ハッシュは上記JSONへ記した。gitの書き込み・コミット・Rustの変更は行っていない。

作業末の入口は、guard_layersを追加する前にも一度成功した（A2L-work-pre-guard.log、0.507秒）。その後に例を追加したため、新しい既定build・公理監査・作業末の入口を再実行した。後の成功を最終の証拠とし、先の実行も計時一覧へ保持した。形式化本体・証明・importは848行追加/6行削除、例は340行追加/4行削除である。Rustの本体とテストの変更は0行であり、テスト専用の本番の差し込み口は追加していない。

最終の証拠照合は2026-11-14 13:38:29 UTC（22:38:29 JST）、外側の所要は2時間31分49秒である。能動時間は概算1時間45分〜2時間5分であり、専用の時計による実測ではない。A1/A2の反射性・正規形の変換・独立検査への接続を再利用でき、Exchangeの新欄も不要だったため、計画の4〜8時間の下端を下回った。独立レビューの待ちは含まない。

## 段 A3

### 基準と範囲

開始版は`f6708d194482150cb9ce4ead6659d793a9f5e106`である。`git log -1 --format='%H %s'`でA2Lの取り込みを確認した。gitの書き込み・コミット・Rustの変更は行っていない。対象は呼び出しの結果の頂上の層であり、主な十言明・宣言的な規則・BuiltinsのAssumptions・書ける形は保った。

変更した既存のLeanファイルは、`Benitoite.lean`、`Refinement/PreparedLeafSyntax.lean`・`BuiltinLogic.lean`・`CertificateEntails.lean`、`Surface/CheckInferCertificates.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean`の七ファイルである。新規は次の八ファイルである。パスの接頭辞は`formal/Benitoite/Release/Refinement/`とする。

- `ValueSlotSyntax.lean`・`ValueSlotSound.lean`・`ValueSlotStable.lean`。
- `Surface/CheckOuterValues.lean`・`CheckOuterValuesFree.lean`・`CheckOuterValuesSound.lean`。
- `Surface/OuterValueExamples.lean`・`OuterValueCases.lean`。

01-12「値の束縛の観測関係と値の項置換」「有限の論理補題」と07-04「01-12との対応」およびモジュールの対応表を同じ変更で直した。計画の第3.3・6.1・7.2節にも実装名・互換候補・処理系.16への対応を反映した。

### 定義・証明の旧と新

新規の定義と補題の言明は[A3-declarations.md](A3-declarations.md)へ採取した。旧は全て「なし」である。公開の定義・補題は前段の監査対象に追加し、privateの補助はそれらの依存として調べる。既存の主な変更は次のとおりである。

| 定義・証明 | 旧 | 新 |
|---|---|---|
| BuiltinLemma | A1からのvalueBindingReflを含む十五構成子 | 順序と形を保ち、末尾にvalueSlotTransfer sort constructors index sourceを追加した。sourceは元の層pであり、証明を格納する欄ではない |
| PreparedLeaf.checkRaw | 旧十五種類の有限検査 | 上記の葉だけ、元のpとfieldRelation s cs none (var i) uの各連言が実際の前提列にあること、retainableAt、置換後の目標の構造を検査する。uがvar iならpの前提だけによる恒等移送を許す。旧十五分岐は字面を保つ |
| PreparedLeaf.raw_sound_at / raw_entails | 検査成功と同じν・ηの前提から目標の真／Entailsを得る | 言明を保ち、ValueSlotの全解釈の移送から新しい葉の枝を証明した。raw_entailsでは前提の連言の平坦化との一致を証明して既存のEntails.checkedへ接続する |
| Certificates | logic・bindingMode | 内部の候補選択closeValues : Bool := trueを追加した。falseでA2Lと同じ閉じ方を再生する。Exchange・Check.Input.Soundの新欄ではない |
| 両推論器の呼び出し六経路 | 束縛後の結果rを従来のouterTypeで閉じ、inferLeで外側への証拠を試す | 型列・元の項列をcloseCallResultへ渡し、outerValues?が同時に作る型と証拠を使う。直接・動的call、引数を持つpipeの直接・動的call、pipe applyの直接・動的callをそろえた |
| pipeの左辺 | bindValueが返す元の項を捨てる | 型と同じ束縛から得たlhsTermを結果の閉じ方へ渡す。calleeの追加位置はnoneのまま |
| coerceExpr / coerceBlock | 型と効果が同じ場合以外はexprAs/blockAsを優先 | 新しい閉じ方の候補で頂上に篩を持ち、期待型とrawTyEqがtrueのときは、生成済みの案内へE_Sub/B_Subと反射的な部分型証拠を付けて効果を拡大する。他の期待型へのexprAsは全引数の文脈を使う |
| inferExpr / inferBlock / inferBlockExpected（開いた側は最後の入口） | related候補→ordinary候補 | 新しい閉じ方→A2Lと同じrelatedの閉じ方→ordinaryを同じ独立checkerへ渡す。同じ外部証明書と予算で、成功した案内だけを採る |
| inferBlockExpected_legacy（両側） | ordinaryの候補の実検査の成功から、公開入口の実検査済み成功を得る | 言明は同一。追加の候補選択に合わせて証明を直した。preferClosing_legacy・preferClosing_middleは前の候補の成功の一般の保持を示す |
| 主な十言明・Rules/OpenSurface・Assumptions・脱糖 | 開始版の定義と言明 | ファイル全体を同一に保つ。宣言的規則の追加・結論の弱化・入力の信頼条件の追加はない |

`ValueSlot.retainableAt_sound`は、構文上trueの全述語について、fieldRelationの仮定の下で任意のν・ηに対する移送前後の意味の一致を示す。整数のvar/add/neg/scaleと七測度はintegerPosition_sound、scalar・文字域・Float分類・data判定の直接の位置はFieldAtom.soundで示す。and/or/notも同じ帰納で扱う。`transferLeaf_complete`はpとRが前提にある全true入力で、探索と外部証明書なしに有限の葉を生成してraw検査できることを示す。

`slots`は元のソース順の型列を逆順の番号へ対応させ、篩のselfを0、元のスロットを1〜n、元の値の項uの像をn+1だけ持ち上げる。dataのcsは所有元の全構成子を宣言順で使う。動的calleeの位置を値の引数の位置へ混ぜない。`retainableLayer_perm`は元の層の判定の順序不変性、`slots_unique`・`replaceLayer_slots_perm`は実際のスロットの番号の一意性と同時置換の順序不変性を示す。証拠は番号の昇順に移す。`lifted_image_free`・`retainableAt_replace`・`replacePred_commute`は他の元のスロットを移す順が証拠の生成を妨げないことを示す。

`closeLayers`は条件外の元の層を置換前に丸ごと除き、部分的に都合のよい原子だけを残さない。結果の述語はreplaceLayerで一度だけ同時置換する。証明書の順次置換との一致は既存のconvertでも再検査する。`valueSlotsFree`は型・効果・依存列の内側のselfとTel.paramを保護する。内側に古い自由スロットが残る型は新しい候補を作らず、従来の候補へ戻す。valueSlotsFree_roundtripが外へ出して戻す型の一致を示す。outerValues_endpointsは生成した同じ証明書の両端、outerValues_soundは独立検査の成功から既存のTy.LeQを得る。これは追加の信頼条件ではなく、既存の検査済み案内の健全性の系である。

### 例と検査の持ち主

例を加える前にtest-auditの四問へ次のように回答した。契約の持ち主は実際の推論結果と独立checkerであり、実際の推論型を束縛するプログラムにはcheckProgramAcceptedを使う。検出する回帰はslot/self/calleeの番号、ソース順と契約順、像への再適用、層の部分的な保持、FloatのIEEE等号への取り違え、外部の証明書の転用、低予算による旧受理の脱落である。A1/A2/A2Lの例は束縛時の関係導入を検査し、呼び出し結果の外側への型の保存は今回の別の境界である。新しい試験専用の本番の差し込み口は作らず、既存の有限な宣言表と両実入口を使う。型の期待値は独立したリテラルや外側の変数番号で固定した。

| 例 | 確かめた境界 |
|---|---|
| literal_result / caller_local | id(1)の実推論型がself=1を保持し、呼び出し元のlocal0は結果の自己束縛の下のvar1へ戻る。閉じた側・開いた側の実検査を通す。closeValues=falseの対照は基のIntegerを返す |
| named_result / named_original_local | 名前付き引数[1,0]の入れ替え、二つの異なる値と元の局所を含む像を一度だけ使う。契約順とソース順を混ぜない |
| dynamic_result / piped_call_result / pipe_result | calleeの追加位置とpipeの左辺を区別し、六つの呼び出し経路を実検査する |
| non_value_drops / whole_layer_drop | 値でない引数やdecimalRepresentedを読む層を除き、基の型でのプログラムの受理を保つ。頂上の一層の連言は全体を除き、別の独立した内側の層は残す |
| measurements / scalar_and_data | 七測度、文字の比較と文字域、Decimalの比較の右位置、Float二幅のNaN・負のゼロ・or/not、所有元の構成子全件を宣言順で使うdataの判定を、両側の実推論とcheckerで照合する |
| nan_result / forged_transfer | NaNのリテラルの分類を戻す。元の関係がない葉、値を差し替えた葉、条件外の葉はraw検査で拒否する。支持や名前の不足による拒否をこの例へ数えない |
| nested_fallback_and_binders / rejected_positions | 内側に古い自由slotがある型は従来候補へ戻り、自身のTel.paramのbinderは保つ。field・member・列挙外の構成子は構文判定で除外する。この行の拒否は純粋な保持判定の境界である |
| open_ranges / open_range_call | 値番号の置換だけを行い、範囲変数rvar0を保つ。開いた範囲の関数の実推論とCheckOpen.checkExprAtも通す |
| effect_widening / external_table_independent / low_budget_fallback | 生成した同じ結果型への効果の拡大、未使用の外部証明書、予算0で旧型へ戻す受理を照合する |
| program_accepted | idの本体をlocal0とする実定義と、id(1)を実際に推論した型で束縛するmainを受理する。続きの局所には独立に宣言したself=1を要求し、単に呼び出しの期待型だけを書き換えた例と区別する。外部の証明書は使わない |

A2/A2Lで追加したneedPositive・名前付き引数・list・record・非空の外部証明書・letの正値と拒否の例も既定buildで再検査した。今回の自動移送の例に外部の整数の証明書は不要である。利用者の一般の整数の含意に別のExchangeCertificateが必要なことは変わらない。

### 完了条件Gの検査

以下の`<記録>`は本ディレクトリ、`<checkpoints>`は指定された作業用の出力先を指す。途中の失敗や未登録の試しのファイルを含む控えは、段の完了の証拠とはしない。

| G | コマンド・方法 | 出力・根拠 |
|---|---|---|
| G1 既定build | cwd=formal、`python3 ../<記録>/run-command.py --log <checkpoints>/A3-build-14.log -- lake build` | `Build completed successfully (2503 jobs).`、終了0・誤り0件・sorryの警告0。[終了の記録](A3-final-build-summary.log)。新規八モジュールの警告も0 |
| G1 作業末 | repo根、`scripts/check.sh --level work --base f6708d194482150cb9ce4ead6659d793a9f5e106 --only formal_build,spec_tally` | [記録](A3-work.log): `selected checks passed`、終了0。形式化の既定buildと穴の警告の拒否、仕様の被覆の自己検査と集計を各一度実行した |
| G2 穴と公理宣言 | 全formalを`rg`で検索し、axiomの語の命中は本文と開始版を照合 | [静的監査](A3-static-audit.log): sorry/admitの命中0（終了1）、axiomの命中は開始版と同一のAssumptions.lean冒頭の説明コメント一件。公理宣言0（終了1） |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/A3-axioms.lean`、続けて`audit-axioms.py --log A3-axioms.log --source A3-axioms.lean --report A3-axiom-dependencies.json` | [入力](A3-axioms.lean)・[印刷](A3-axioms.log)・[監査](A3-axioms-audit.log)・[依存一覧](A3-axiom-dependencies.json): 命令1007・結果1007。依存はpropext・Classical.choice・Quot.soundだけ。sorryAx・新しい公理・許可外の依存0。両コマンド終了0 |
| G3 言明と信頼条件 | `python3 <記録>/audit-a3-signatures.py`、`python3 <記録>/audit-a3-structure.py` | [十言明と変更範囲](A3-signatures-audit.log): 十言明のファイル全体が開始版と同一。宣言的判断とAssumptionsを含む許可一覧外の既存formalファイルの差0。[構造](A3-structure-audit.log): 変更した四ファイルの既存公開定理17言明が同一、旧十五構成子とraw検査分岐が同一。六呼び出し、演算子とexprAsの既存契約、新規八モジュールのroot到達を照合 |
| G4 写し | 01-12・07-04を更新し、開始版との既存text例の比較とspec_tallyを実行 | 01-12の既存textブロック24件は同一。spec_tallyの自己検査と集計が終了0、`Unfilled first-release acceptance conditions (未記入): none`。説明と規則の写しだけなのでRustのspec_examplesは省略した |
| G5 境界例 | 新規二つの例のモジュールを既定buildの通常のLean kernelで検査。途中の単独検査は全て`lake env lean -M 12288 <file>` | OuterValueExamplesの13定理とOuterValueCasesの9定理、計22定理が成功。両実推論器、独立checker、実Programの受理を上表のとおり確認。native_decideは使わない |
| G6 時間・控え | run-command.pyの40分上限、os.wait4、snapshot-a3.pyで開始版の追跡済み差と新規八ファイルを控える | [コマンド一覧](A3-command-evidence.json)・[控え一覧](A3-checkpoints.json)。上限超過0。最長1638.374秒。最大ru_maxrss=5,840,224,256 bytes。これはos.wait4が返す値であり同時実行プロセスの合計ではない。最終のA3-06/07.patchは同一の101,927 bytes |
| G7 基準試料 | `python3 <記録>/audit-acceptance.py --output <記録>/A3-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/A3-acceptance` | [結果](A3-acceptance.json)・[実行記録](A3-acceptance-audit.log): total=8、accepted=7、lost_acceptance=0。入力・表・外部証明書・予算のハッシュを固定したまま、従来の成功全七件が通る |
| G7 Rへ補完した成功全件 | cwd=formal、BENITOITE_A3_REPLAY_DIRを指定して`lake env lean -M 12288 ../<記録>/A3-replay.lean` | [台本](A3-replay.lean)・[出力](A3-replay.log)・[結果](A3-completed-acceptance.json): total=7、lostAcceptance=0、changedTypes=1。batch4の通常名の値の束縛一箇所をRへ補完し、同じinput・acceptで補完前後のcheckProgramAcceptedが全件成功 |
| G8 処理系と交換 | 今回は接続の全比較を実行しない | .16とR50へ新規の内部葉二種類を外部の証明書へ出さないこと、元の層の構文判定・番号・同時置換の形を申し送った。Rust・check-formal.shの成功とは区別する |
| 差と記録 | `git diff --check`、未追跡を含む変更15 Leanファイルのハッシュ、記録の大きさとパスの確認 | 空白の誤り0。[ソースの照合用ハッシュ](A3-source-fingerprints.json)。大きな生のログは改造の文書へコピーしていない |

基準八入力のうちbatch3の一件は、以前と同じ意図した拒否の試料である。終了2・`unsupported exchange field: refs`を保った。根拠はA1の所見7の処置と同じく、Version.leanのrejectFieldsとtest_batch3_exchange.pyの期待する拒否であり、いずれも開始版から変更していない。基準の十九ソースの一覧はB_PLANのソースの目録であり、十九個の有限入力の成功数とはしない。既存の受理言明は既定buildのkernel検査と変更範囲の監査で保った。

作業末の入口は成功時のlakeの生出力を保存しないため、同じformalソースの直前の既定buildを計測器で保存し、作業末の入口はキャッシュの確認とした。dry-runは01-12のパスからspec_examplesも自動選択したが、計画第6.4節の条件に従い既存text例24件の同一性で省略を判断し、formal_buildとspec_tallyを明示した。Rustの全lib・clippy・fmtは追加していない。

200 KBを超える生のログ十三件は指定の出力先へ置き、ファイル名・大きさ・SHA-256を[A3-command-evidence.json](A3-command-evidence.json)へ記した。計時付きログは重複した要約を除き二十九実行、外側の時間の累計は3,585.219秒（約59分45秒）である。文書の作成などと並行した待ちを含むため、段の能動時間へ単純加算しない。控え01〜06はそれぞれ既定build 03/04/06/09/11/14の成功後、07は作業末の入口の成功後である。途中の控えには当時まだrootへ登録していない試しのファイルも含み、最終版と区別する。最終の06/07は新規八ファイルを含み、SHA-256は`b43874d7a409f8b19e9d12acf8e7cfe8a83118de50fcacf0cad8015abf2acdf2`である。

### 所要・ずれと申し送り

開始は2026-11-14 13:39:55 UTC（22:39:55 JST）である。最終の時刻と外側の所要は末尾へ記す。最初の短い試行では構文判定と全解釈での移送の補題を作り、既定buildを試した。共有する葉の型を変えるため基礎から再構築となり、最長の既定buildは27分18秒を要した。全コマンドは40分上限の下で直列に実行し、全体buildと一ファイルのLean検査を並行していない。

計画との差は、原子・測度と論理結合の移送の有限な証拠を、証明済みの一種類の葉valueSlotTransferへまとめた点である。構文上の保持条件を広げず、全解釈の健全性と全true入力のraw検査成功を証明した。旧十五種類の検査分岐は保ち、宣言的な規則と主な言明を変えずに既存のEntails.checkedへ接続する。Rustはこの内部生成用の葉を外部の証明書として出す必要はない。第7.2節の.16とR50への申し送りへ、その区別を明記した。

追加の試行で、同じ篩の結果型への効果の拡大がexprAsを作り直し、自動生成の移送の証拠を失う不一致を型検査した（A3-widen-repro.log）。頂上に篩があり期待型と構造比較で同じ場合に限り、既存のE_Sub/B_Subで案内を再利用して直した。単に正規化比較を増やす形では既存LogExamplesのproofのheartbeat上限に達したため、基の型の経路はそのまま保つ形へ限定した。推論のproofStepsや既存の主張を弱めて対応していない。

.16はslotsの元の対応、元の層でのretainableLayer、条件外の全層の除去、同時置換と像への再適用の禁止、valueSlotsFreeの内側の境界を写す。外部の問い合わせの鍵を保ち、新しい移送の診断だけpath++[18]を使う。LeanのcloseValuesは互換候補の再生用であり、Exchangeへ追加しない。型と案内を同じ計算から返し、直接の期待型のexprAsは全引数の文脈を保つ。Rustの接続、交換の書き出しの切り替え、check-formal.shの全比較は今回行っていない。

最終の証拠照合は2026-11-14 15:21:24 UTC（2026-11-15 00:21:24 JST）、外側の所要は1時間41分29秒である。能動時間は概算1時間10分〜1時間25分であり、専用の開始・停止時計では測定していない。計画の2〜4時間の下端を下回ったのは、A1/A2/A2Lの観測関係・束縛の案内・項置換の補題を再利用し、移送を一種類の証明済みの葉へまとめられたためである。独立レビューの待ちは0であり、今回そのレビューは行っていない。上端4時間の2倍に達する見込みはなく、途中停止はしていない。

完了後のformal十五ファイルのハッシュはbuild・作業末の入口の版と全件一致し、変更範囲・未追跡を含む空白・記録中の手元の絶対パス・200 KBの制限の最終照合も問題0だった。止める条件に当たる変更と、設計者へ追加判断を求める点はない。aの組全体の受け入れと処理系への接続は後続の段に残す。

## 段 A4

### 開始版と変更した範囲

開始版は`46c0795896c46e2cfd0bd59db26f806a125b7935`である。`git log -1 --format='%H %s'`でA3の取り込みを確認した。aの計画基準はB_PLANの`d9b7f1b47408de9facacb717a011ca811650aef9`であり、A1の実装開始版`7917665f8dfb15ecde8c17570a1058f1636bacdb`とformal全体に差がないことも再確認した。A4一段の差と、a全体の差を別々に監査する。

A4は、受け入れの例一ファイルとrootのimportだけをformalへ追加した。新規ファイルは`formal/Benitoite/Release/Refinement/Surface/ValueBindingAcceptanceExamples.lean`である。既存の推論・規則・checker・証明の本体は変更していない。文書は計画第7.2節と実装状況、01-12・07-04のaの写し、本記録を直し、監査の台本と証拠を本ディレクトリへ追加した。Rustとgitの書き込み・コミットは行っていない。

| 定義・言明 | 旧 | 新 |
|---|---|---|
| ValueBindingAcceptanceExamplesの準備 | なし | 同じ有限な宣言f(n:Integer,x:Integer{v｜v<n})、ソース順x,nの呼び出し、別の整数の含意の証明書、両実入口と全プログラムの受理を使う |
| dependent_named | なし | 両実入口でf(x:1,n:2)を受理する。f(x:3,n:2)は閉じた側で通常のrejected、開いた側でも不受理となる。wrong sortも不受理となる |
| dependent_program | なし | fの本体をUnitとする実定義とmainを同じ材料から作り、checkProgramAcceptedが1の例を受理し、3の例を受理しない |
| Benitoite.lean | A3までのimport | 新規の例を既定buildへ一行で接続する |
| 計画第7.2節 | 各段の仮名・補足が分散し、aの実装済み名とbの予定が混在 | .15・.15L・.16・.20・.29の実名、R2の同じR、対象の式とsort、番号と元の層の保持条件、N1、内部の葉と交換の境界を一節で写せる形へ確定した |
| 01-12・07-04 | aの各段で足した説明。二候補と三候補の重複、作業段の呼称が残る | 三候補と独立検査、枝の候補と事実の根拠の区別、宣言的判断と信頼条件の保持を統一した。作業段・R50の予定をaの写しへ書かない |

新規の定義と二言明の署名は[A4-declarations.md](A4-declarations.md)に採取した。test-auditの四問へは、(1)依存する第二引数と名前の並べ替えの実受理、(2)ソース順と契約順を混ぜる回帰やfromへ行き先を流入させる回帰、(3)A2の名前付き引数の例は独立した正値条件であり、この相互依存を直接検査しない、(4)既存の有限表・両実入口・checkProgramAcceptedをそのまま使い本番の差し込み口は不要、と回答した。

一般の整数の含意だけに外部の証明書を与えた。証明書は現在の前提にある二つのRを使い、1<2だけを閉評価する。同じ証明書を3の例にも渡すので、行き先の条件をfromへ移して無条件に受理する実装では拒否の例が失敗する。Rの反射性には外部の証明書を供給しない。通常のrejectedとunknownも区別した。全プログラムの例は、関数宣言だけを信じる局所のcheckExprと別に、実際の本体と材料の完全性を検査する境界である。

### 完了条件Gの検査

以下の`<記録>`は本ディレクトリ、`<checkpoints>`は指定された作業用の出力先である。全体buildと単独のLean検査は直列に実行し、全て40分上限と規定のメモリ上限を使った。

| G | コマンド・方法 | 結果と証拠 |
|---|---|---|
| G1 既定build | cwd=formal、`python3 ../<記録>/run-command.py --log <checkpoints>/A4-build-03.log -- lake build` | `Build completed successfully (2504 jobs).`、終了0・誤り0件・sorryの警告0。[終了の記録](A4-final-build-summary.log) |
| G1 作業末 | `scripts/check.sh --level work --base 46c0795896c46e2cfd0bd59db26f806a125b7935 --only formal_build,spec_tally` | [記録](A4-work.log): `selected checks passed`、終了0。既定八ターゲットと穴の警告の拒否、仕様被覆の自己検査と集計を実行 |
| G2 穴・公理宣言 | 全formalをrgで検索し、axiomの語の命中は本文と開始版を照合 | [記録](A4-static-audit.log): sorry/admitは0（終了1）、axiomは開始版と同一のAssumptions.lean冒頭の説明コメント一件だけ。公理宣言0（終了1） |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/A4-axioms.lean`、`audit-axioms.py --source A4-axioms.lean --log A4-axioms.log --report A4-axiom-dependencies.json` | [入力](A4-axioms.lean)・[印刷](A4-axioms.log)・[監査](A4-axioms-audit.log)・[依存](A4-axiom-dependencies.json): 1009命令・1009結果。許可したpropext・Classical.choice・Quot.soundだけで、sorryAxと許可外の依存0 |
| G3 A4とa全体の言明 | `python3 <記録>/audit-a4-signatures.py` | [記録](A4-signatures-audit.log)・[比較の全件](A4-whole-a-signatures.json): 十言明と展開先をB_PLANからファイル全体で照合し同一。A4の既存formalの差はrootのimportだけ |
| G3 構造と対象の網羅 | `python3 <記録>/audit-a4-structure.py` | [記録](A4-structure-audit.log): 旧十四種類の構成子・検査・候補は同一。新規二十モジュールのroot到達と公開定義・言明257件の公理印刷、LMR共通689件の欠落0を照合 |
| G4 写し | 01-12・07-04の対象の段落を全体で確認し、B_PLANとA4開始版の既存text例と比較 | 既存24ブロックは同一。aの写しに作業段やR50の予定の文はない。spec_tallyは終了0、`Unfilled first-release acceptance conditions (未記入): none`。既存text例を変えていないのでRustのspec_examplesは追加しない |
| G5 実入口の例 | 新規の二言明と、A1〜A3で追加した全ての例を既定buildで検査。途中の単独検査は`lake env lean -M 12288 <file>` | 新規二言明が通常のLean kernelで成功。一般の整数の含意の証明書の実再検査、両側の推論、通常の拒否、実Programの受理まで照合。native_decideは使わない |
| G6 控え・資源 | run-command.pyの外側40分上限とos.wait4、snapshot-a4.pyで未追跡を含む差を控える | [計時と生ログの大きさ・SHA-256](A4-command-evidence.json)・[控え](A4-checkpoints.json)。上限超過0。最長35.780秒、最大ru_maxrss=2,471,526,400 bytes。同時実行プロセスのメモリ合計とはしない |
| G7 基準試料 | `python3 <記録>/audit-acceptance.py --output <記録>/A4-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/A4-acceptance` | [結果](A4-acceptance.json)・[出力](A4-acceptance-audit.log): total=8、accepted=7、lost_acceptance=0。入力・表・証明書・予算のハッシュを維持 |
| G7 N1の補完した成功全件 | cwd=formal、BENITOITE_A4_REPLAY_DIRを指定し`lake env lean -M 12288 ../<記録>/A4-replay.lean` | [台本](A4-replay.lean)・[出力](A4-replay.log)・[結果](A4-completed-acceptance.json): total=7、lostAcceptance=0、changedTypes=1。通常名で値の右辺を持つboundTyをRへ実際に補完し、同じinput・acceptで全件成功 |
| G8 交換と処理系 | 今回は接続の全比較を実行しない | 第7.2節へ確定したaの名前と形を渡した。Rustの内部の実装とR50の本番出力・全比較の成功は未確認 |
| 名前と型の照合 | cwd=formal、`lake env lean -M 12288 ../<記録>/A4-handoff.lean` | [入力](A4-handoff.lean)・[型](A4-handoff.log): 第7.2節で使う公開名31件の実際の型を確認。privateの四補助はソースの同じ計算として対応させる |

基準八入力の残る一件はbatch3の意図した拒否である。Version.leanのrejectFieldsとtest_batch3_exchange.pyが期待する終了2・`unsupported exchange field: refs`をそのまま保った。除外や成功への読み替えをしていない。N1の試験ではbatch4の一箇所の型が変わり、補完前後とも七件がcheckProgramAcceptedを通る。入力の外部証明書と予算は同じである。基準の十九ソースの目録を十九個の有限入力の成功数へ数え直さず、既存言明は既定buildのkernel検査でも保つ。

基準・補完試料の実行後に加えたA4のformalの差は例とrootのimportだけであり、両再実行が読む実装・宣言表・入力・証明書・予算に差はない。最終のソースは[A4-source-fingerprints.json](A4-source-fingerprints.json)で照合した。作業末の入口は成功時のlakeの生出力を保存しないため、直前の同じformalソースの全既定buildを記録し、作業末はキャッシュの確認とした。dry-runはspec_examplesも自動選択したが、計画第6.4節に従い既存text例24件の同一性で省略し、formal_buildとspec_tallyを明示した。Rustの全lib・clippy・fmtは追加していない。

### 所要と申し送り

開始は2026-11-14 15:23:22 UTC（2026-11-15 00:23:22 JST）である。最終時刻と外側の所要は末尾へ記す。計画の1〜2時間に対し、既存の証明と例を再利用し、追加は依存する名前付き引数の受け入れ例に限った。最初の既定buildは1.011秒で成功した。新しい例の短い試行では外部の整数証明書の前提番号を、各整数の二つのcarrierFactsを含む並びへ合わせて修正し、単独検査が35.780秒で成功した。その後、拒否を通常のrejectedまで固定した例を含む既定buildが27.710秒で通った。推論や規則の修正を必要とする反例は見つかっていない。

控えA4-01.patchは、例を加える前の最初の既定build後の空の差分である。02は新しい例の最初の成功、03は通常の拒否を固定した最終の成功、04は同じformalの作業末の成功後である。新規ファイルも含む。A4-whole-a.patchはB_PLANからのaの全体の控えであり、段の開始版からの差と区別して基準ID・大きさ・SHA-256をJSONへ残した。200 KBを超える三つの生のbuildログと、全体の控えは指定の出力先へ置き、改造の文書へ生の内容をコピーしていない。

申し送りは計画第7.2節を正とする。.15は同じRをArgの型と義務のfromに置き、自己値をそのスロットの変数へつなぐ。.15Lは元のASTの注釈と通常名を選別し、束縛型・局所参照・義務の文脈を同じRへそろえる。.16は元の層の構文判定・同時置換・番号とcalleeの対応・直接の期待型を保つ。.20は共通coreへの忘却、.29は全層のBoolの事実と独立検査を対応させる。Rustは内部生成用の二種類の葉を外部証明書へ出さず、既存のrankと符号化を保つ。

## a の全体

### 比較の基準と不変条件

aの計画基準B_PLANは`d9b7f1b47408de9facacb717a011ca811650aef9`、実装の最初はA1の`7917665f8dfb15ecde8c17570a1058f1636bacdb`である。二つのformal全体が同一なので、aの全体をB_PLANから直接比較した。各段の前の取り込みだけとの比較を合算して済ませず、[全体の監査](A4-signatures-audit.log)を別に実行した。

主な十言明は、証明を含む三ファイル全体がB_PLANと同一である。MainStatements、ProgramGuarantees、CheckedUnder、Input.Sound、DefSupport/ImplSupport、Builtins.ValueAssumptions/CoreAssumptionsとその展開先、Rules/OpenSurface、Basic・Desugar、checkerの規則もファイル全体で同一である。B_PLANの既存formal 1,480ファイルのうち変更を許可した18ファイル以外は差0である。追加は二十モジュールであり、aの変更全体は三十八ファイルとなる。主な言明の前提・結論の変更、新しい公理・BuiltinsのAssumptions、結論の弱化、宣言的規則の変更、書ける形の制限は必要なかった。

変更した既存ファイルの公開補助言明101件のうち、93件は同一であり、8件の差を[A4-whole-a-signatures.json](A4-whole-a-signatures.json)へ旧・新を省略せず記録した。6件はCertificatesを位置指定の構築からlogic欄を明示する構築へ変えた表記の差である。残る2件はCheckInferExamplesのrefinement_accept_reject・nested_proof_errorsで、既存の拒否用リテラルの最後の1を2へ変えたものだった。他の前提・結論は同一であることも機械比較した。自動反射性で正しい1を証明できるようになった後に、不要な不正の外部証明書があっても1を拒否するという期待は使えないため、同じ篩を満たさない2の拒否へ移した。これを主な言明の同一性や旧成功の保持と混同しない。

公理宣言は全formalで0であり、現在の監査1009件の依存は許可した三公理だけである。LMRの共通689対象を削らず、A1/A2/A2L/A3の対象を含み、新規ファイルに明示した公開定義・言明257件に未印刷はない。A1からの有限の葉valueBindingReflと、A3のvalueSlotTransferは全解釈の健全性を証明して既存のEntails.checkedへ接続した。旧十四種類の構成子の順序・raw検査・有限の候補はB_PLANと同一である。内部生成用の葉の追加を、宣言的な型規則や信頼条件の追加とはしない。

### 実装した振る舞いと受け入れの証拠

| aの範囲 | 実装と証拠 |
|---|---|
| A1 観測関係と反射性 | valueBindingRelation?・valueBindingTypeは元の篩を一層のRへ保つ。FloatのNaNと±0、七測度、dataの全構成子、sortなしの扱い、開いた反射性と値だけの項置換の補題を通常のkernelで検査した |
| A2 引数・要素・欄 | 両推論器のSequenceの同じ型・案内・元の項、ソース順と契約順、needPositive・list・record・pipe・非空の外部証明書と旧候補の受理保持を検査した。A4の追加例で依存する第二引数の名前の並べ替えを両実入口と実Programで確認した |
| A2L 注釈なしの局所 | eligibleLetとcompleteLetType、補完した型付き構文、元のB_Bind/E_Refineによる再検査、形成・型付け・冪等性・補完前後の同じ脱糖を証明した。0・明示注釈・非値・pattern・builder・定数・別名・shadow・Float・開いた範囲を区別する |
| N1 結合と枝の事実 | Rの異なる値の合流の共通coreへの忘却、篩付きBoolの別名の後の真偽の枝、全層のguardを入れ子と一層の両方で検査した。候補を残すことと証拠の成功を区別し、unknownを事実の根拠にしない |
| A3 結果型の外側への移し | 元の各層を構文判定し、条件外の全層を先に除き、残す層を同時置換する。六呼び出し、二重置換、入れ子、七測度・scalar・data、開いた範囲、外部表の非転用と低予算の旧受理を実検査した。構文上trueの原子・論理結合の意味保存、rawな葉の生成、順序不変性と持ち上げの補題を検査した |
| A4 全体の照合 | 現在の既定buildが終了0・誤り0件で、同じ基準入力の受理七件とR補完後の七件の脱落がともに0。aの全ての定義・例を既定importから検査し、名前・署名・写し・申し送りを確定した |

基準の受理は有限の入力に対する照合であり、全てのソースプログラムについて処理系とLeanの受理が等しいという定理ではない。Rustの内部への写しと、元のASTから作る注釈由来の忠実な対応、本番の書き出し・全比較は今回の検査へ含めない。Leanの補完の健全性・同じ脱糖の証明と、Rustの本番の接続の証拠を分ける。

01-12・07-04はaの現在の実装を写し、後のbやR50の予定を対象の段落へ書いていない。処理系への契約は第7.2節だけを写して依頼文へ使える形にした。公開名はA4-handoff.leanの#checkで実際の型を照合した。Sourceのファイル名LetBindingCompletionと、その名前空間LetBindingSourceを区別する。

### aの受け入れの状態

A1〜A4の実装と担当内のGの検査を終え、aの全体の独立レビューへ渡せる状態である。計画第6.2節の「独立レビューと処置」「設計者の受け入れ」は今回まだ行っていない。A1の早期レビューと計画のレビューを、a全体の独立レビューへ読み替えない。設計者の新しい設計判断を求める点はなく、停止条件にも当たらない。

取りまとめは、この節、計画第7.2節、全体の比較JSON、公理の印刷と対象一覧、aの全体の控えを独立レビューへ渡す。重点は、全sortの反射性、保持条件の全true入力の移送と複数slot、三つの候補と同じ外部証明書・予算、注釈由来と独立再検査、N1、Rustが写すR2と書き出しの境界である。所見の処置と設計者の受け入れが済むまで.15の新しい受理を有効にしない。bの演算子の一般化と精密な66名の契約は未実装であり、aの受け入れへ混ぜない。

### 各段の所要と最終の照合

各段の依頼の記録した外側時間と、能動時間の概算は次のとおりである。計画策定、依頼間の時間、独立レビューの待ちはこの合計へ含めない。A1の計画の最終処置はA1の計時より前、A2の外側時間にはA1レビューの処置も含む。能動時間は専用の時計で測定した値ではない。

| 段 | 記録した外側時間 | 能動時間の概算 |
|---|---:|---:|
| A1 | 1時間31分16秒 | 約1時間30分 |
| A2（依頼全体） | 55分30秒 | 約30〜40分 |
| A2L | 2時間31分49秒 | 約1時間45分〜2時間5分 |
| A3 | 1時間41分29秒 | 約1時間10分〜1時間25分 |
| A4 | 47分33秒 | 約40〜45分 |
| 五段の合計 | 7時間27分37秒 | 約5時間35分〜6時間25分 |

A4の最終の証拠照合は2026-11-14 16:10:55 UTC（2026-11-15 01:10:55 JST）である。A4の能動時間は計画の1〜2時間の下端を下回った。既存の証明と生成物を再利用でき、A4で変更したformalは受け入れ例とimportだけだったためである。計画の上端2時間の2倍を超える見込みはなく、途中停止はしていない。独立レビューの待ちは今回0であり、そのレビューは未実施である。

A4で保存した計時付きログ十三件のコマンドの外側時間の累計は141.249秒（約2分21秒）である。これは記録のある実行分の累計であり、段の能動時間へ単純に足し引きしない。控え03/04は新規ファイルを含む同一の4,838 bytes、SHA-256は`bf98a3852f5be46cda07e77c9c33a011ed5ad87ae77ce3c576b32c72fb73e35f`である。aの全体の控えは274,485 bytes、SHA-256は`902d0a57df380d99fadab0ac21db780bb24ed9429c6b6936ebf28b5f74e435b6`である。いずれも基準IDとともにA4-checkpoints.jsonへ記録した。

最終の三十八formalファイルのハッシュ、主な言明と信頼条件、既定import、公理監査の対象と出力、基準と補完試料の結果、写し、未追跡を含む空白、変更範囲、記録の200 KB制限と手元の絶対パスを照合し、問題は0だった。停止条件に当たる点や、新しい設計判断を求める点はない。gitの書き込みとコミットは取りまとめへ残す。

## a の受け入れ

2026-11-15、設計者が a を受け入れ、san_benito へ取り込んだ（`44917baa0`）。独立レビューは [RV-L-R10b.a](../../reviews/RV-L-R10b.a.md)（Opus、条件付き可、健全性の問題なし）で、条件の処置は同記録の「処置」の節にある。

## 段 B1

### 基準・結果と変更の範囲

開始版は `e3bf81110aedd8634f6fea71429ee57a35012865`（枝 `m014/r10b-lean`）である。開始時と最終照合時の `git log -1 --format='%H %D'` で確認した。計画基準B_PLANとaを含むこの開始版の受理を保ち、精密な別名66名を完成表へ接続した。最終の既定八ターゲットのbuildは終了0、誤り0件、sorryの警告0件である。主な十言明、公理宣言、BuiltinsのAssumptions、宣言的な規則、両推論器は変更していない。

formalの変更は既存16ファイルと新規7モジュールの計23ファイルである。ファイルごとの大きさ・SHA-256は [ソースの一覧](B1-source-fingerprints.json)、定義・補題の旧と新、各前提の供給源は [B1-declarations.md](B1-declarations.md)、追加した118言明の完全なソース上の署名は [B1-signatures.json](B1-signatures.json) のaddedStatementsへ記録した。

| 変更したファイルの族 | 内容 |
|---|---|
| 新規 `StandardOperatorPrecision`・`StandardOperatorPrecisionResponse`・`StandardOperatorPrecisionRanges`・`StandardOperatorPrecisionModel` | 精密な署名、全実応答、範囲の閉性、完成表の行との対応と既存CoreAssumptionsの充足 |
| 新規 `Surface/OperatorPrecisionSupport`・`Surface/PredicateSimulationOperatorPrecision`・`Surface/OperatorPrecisionExamples` | 有限支持、既存シミュレーションへの接続、実完成表を使う受理と拒否の例 |
| `StandardArithmeticResponse`・`StandardOrderResponse` | 基の型の実値からの応答をresponse_valuesへ分ける。旧response_mathの前提・結論と旧lookup/tableは同一 |
| `StandardModelSignatures`・`StandardModelPrimitiveLookup`・`StandardModelOperatorRows`・`StandardModelPureInputs`・`StandardModelScoped`・`StandardModelCoreRows`・`RangeStandardPureRows` | p393〜p458と実providerの登録、全引数の応答、非空な前提の入力、スコープ・範囲・既存の完成表の条件の再証明 |
| `SurfaceStandardSupport`・`Surface/PredicateStandardSupport`・`Surface/PredicateSimulationFixedProviders`・`Surface/PredicateRowCollection`・`Surface/PredicateSimulationLookup` | 新66行の有限支持と、同じ実引数・新しい鍵を作らない結果の接続、有限な台帳の計算の上限の調整 |
| `Surface/CheckInferExamples`・`Benitoite.lean` | 非値式への不正な明示証明書の拒否例、既定importへの新規モジュールの接続 |

精密名は旧内部名の末尾へ`.refined`を付ける。比較は整数七幅とByte・Character・Decimal・Float二幅の48名、add/subtractは整数七幅の14名、negateは符号付き四幅の4名である。署名の結果にはBoolと比較述語の同値、又はselfと算術項の等号を置く。旧名・旧署名・providerの式は392行全件で同一であり、新名を読んだδだけが同じ引数を旧名の実δへ渡す。正常結果を精密型で証明し、整数のoverflowとFloatのNaNを従来の実応答のまま保つ。

完成表の全行は458、pureは442、演算子の行は175になった。新66行の全BuiltinArgsに対するSP.responseだけでなく、signature_scoped・signature_instance、PureRow.Satisfiable.operatorPrecision、table_delta_rangesClosed、二つの表層の有限支持の読者、固定providerのシミュレーションを実際に再構築した。SP.complete_coreは任意のexternalsで実完成表の既存CoreAssumptionsを導く。部分表の成功や、成立しない引数の前提だけで完成表の充足を代用していない。

### 初めの試行と実入口の例

開始は2026-11-14 16:34:29 UTC（2026-11-15 01:34:29 JST）である。開始24分32秒で、任意のIntegerのaddの正常結果、任意のFloatのビット列のgreaterの結果、二つの精密名をCanonicalNamesが保つ試行が通った。[保存した入力](B1-trial.lean) に外部の証明書や新しい仮定はない。26分18秒で全66名の実応答、約53分で完成表のlookup・同じδ・CoreAssumptionsまでの接続が単独検査を通った。45〜60分の試行で、別名の登録と既存の応答の再利用を続けられると判断した。

| 例の言明 | 実際に検査した境界と結果 |
|---|---|
| `OperatorPrecisionExamples.input_sound` | 実完成表の全署名の有限支持と、精密名の許容判定からInput.Soundを独立に証明した |
| `inferred_types` | `%Integer.add.refined(left: 1, right: 2)` とNaNを含む `%Float32.greater.refined` が、値の項へ置換した精密な結果型を返す。Boolを整数の引数へ渡す例は拒否 |
| `open_calls` | 同じ二つの式をCheckOpenInferへ渡し、返る案内をCheckOpen.checkBlockAtが独立に受理する。wrong sortは拒否 |
| `programs` | 実定義の本体を持つProgramを同じ表のcheckProgramAcceptedへ渡し、二つの正常例を受理、wrong sortを拒否 |
| `replies` | 完成表の同じ実δでInteger8の127+1はIntegerOverflow、Float32のNaN>0はfalse、Integerの1+2は3 |
| `nan_boundary` | NaN>0の否定が真でもNaN<=0は偽。比較述語の否定から反対側の大小比較を導かない |
| `CheckInferExamples.explicit_certificate_nonvalue_true` | valueOf?がnoneである式と真の目標で、正しい明示証明書は受理され、不正な明示証明書は通常のrejectedとなる |

例は通常のLean kernelで検査し、native_decideは使わない。新しい回帰の主な境界は完成表の実lookup・δと表層の実入口である。既存の試料には精密な別名がなく、名前の誤読・基の型だけの結果・NaNの誤った補集合・overflowの正常化を捕まえられないため、この例を加えた。両推論の案内とProgramの検査にはそれぞれ独立の入口がある。例のための本番の差し込み口や、支持を仮定する新しい信頼条件は設けていない。

### 完了条件Gの検査

以下の`<記録>`は本ディレクトリ、`<checkpoints>`は指定された作業用の出力先を指す。小さいログは手元の絶対パスをこの表記へ置換した写しである。原出力の大きさとSHA-256は [コマンドの証拠](B1-command-evidence.json) に残した。

| G | コマンド・方法 | 出力・根拠 |
|---|---|---|
| G1 既定八ターゲット | cwd=formal、`python3 ../<記録>/run-command.py --log <checkpoints>/B1-build-07.log -- lake build` | `Build completed successfully (2515 jobs).`、終了0、誤り0件、sorry警告0。[終了の抜粋](B1-final-build-summary.log)。93.264秒、ru_maxrss=5,231,362,048 bytes |
| G1 作業末 | repo根、`scripts/check.sh --level work --base e3bf81110aedd8634f6fea71429ee57a35012865 --only formal_build,spec_tally` | [記録](B1-work.log): `selected checks passed`、終了0。既定buildと穴の警告の拒否、仕様の被覆の自己検査と集計を実行 |
| G2 穴と公理宣言 | 全formalのrg検索と開始版との比較 | [静的監査](B1-static-audit.log): sorry/admitは命中0・終了1。axiomの語は開始版と同一の説明コメント一件だけ。公理宣言0・終了1。新しいaxiomは0 |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/B1-axioms.lean`、続けてrepo根で `python3 <記録>/audit-axioms.py --source B1-axioms.lean --log B1-axioms.log --report B1-axiom-dependencies.json` | [入力](B1-axioms.lean)・[印刷](B1-axioms.log)・[監査](B1-axioms-audit.log)・[依存](B1-axiom-dependencies.json): 命令1092・結果1092、欠落0。依存はpropext・Classical.choice・Quot.soundだけ。sorryAx・許可外の公理0。両コマンド終了0 |
| G3 言明と信頼条件 | `python3 <記録>/audit-b1-signatures.py --base e3bf81110aedd8634f6fea71429ee57a35012865 --target WORKTREE --report <記録>/B1-signatures.json` | [出力](B1-signatures-audit.log)・[比較](B1-signatures.json): 主な十言明、宣言的判断、Builtins.*Assumptionsと信頼条件の展開先のファイル全体が同一。全既存のソース上の言明18208件、うちprivate4284件の差0、追加118件 |
| G3 台帳と読者 | `python3 <記録>/audit-b1-structure.py --base e3bf81110aedd8634f6fea71429ee57a35012865 --target WORKTREE --report <記録>/B1-structure.json` | [出力](B1-structure-audit.log)・[対応](B1-structure.json): 旧392行の名前・署名・provider同一、新規66名だけを追加。全458名の重複0。既存δの振分け・Completion・置換・演算子選択・両推論器・宣言的規則のファイル全体が同一 |
| G4 写し | 01-12・07-04を精密契約・実δ・既存条件の充足に合わせて更新 | 01-12の既存text例24ブロックは開始版と同一。spec_tallyは終了0、`Unfilled first-release acceptance conditions (未記入): none`。後のR50の予定は写しへ足していない |
| G5 実入口と拒否 | 上表の例を既定buildでkernel検査。途中の単独検査は全て`lake env lean -M 12288 <file>` | 実完成表、実推論と案内の独立検査、Programの受理、真の目標への不正な明示証明書の通常の拒否が成功。新しい例の最後の単独検査は35.034秒、終了0 |
| G6 控え・資源 | run-command.pyの外側40分上限とos.wait4、snapshot-a4.pyの`--base`で新規ファイルを含めて控える | [全計時](B1-command-evidence.json)・[控え](B1-checkpoints.json)。上限超過0、最長923.974秒。最大ru_maxrss=5,830,213,632 bytes。これは各コマンドのos.wait4の値であり同時実行プロセスの合計ではない |
| G7 B_PLANとaの基準試料 | `python3 <記録>/audit-acceptance.py --base e3bf81110aedd8634f6fea71429ee57a35012865 --target WORKTREE --output <記録>/B1-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/B1-acceptance` | [結果](B1-acceptance.json)・[出力](B1-acceptance-audit.log): total=8、accepted=7、lost_acceptance=0。入力・表・外部証明書・予算のハッシュを固定し、従来の成功全七件を保持 |
| G7 Rへ補完した成功全件 | cwd=formal、BENITOITE_B1_REPLAY_DIRを指定し `lake env lean -M 12288 ../<記録>/B1-replay.lean` | [台本](B1-replay.lean)・[出力](B1-replay.log)・[結果](B1-completed-acceptance.json): total=7、lostAcceptance=0、changedTypes=1。同じinput・acceptと外部証明書・予算で補完前後が全件成功 |
| G8 処理系と交換 | B1ではRustの接続とcheck-formal.sh全体を実行しない | 旧名の全行の同一性と旧交換試料の受理を確認した。計画どおり、旧出力との全比較はB6、R・精密名・署名の本番出力の切り替えと全比較はR50へ残す |
| 再実行と差 | `--target HEAD`で現在の基準HEADを自己比較、`git diff --check` | [HEADの自己比較](B1-head-self-audit.log): 終了0、既存18208言明同一・追加0。基準と対象を固定して読める。空白の誤り0 |

基準八入力の残る一件は、以前と同じbatch3の意図した拒否である。終了2・`unsupported exchange field: refs`を保持した。根拠はVersion.leanのrejectFieldsとtest_batch3_exchange.pyの期待する拒否の二点であり、今回も両方は変更していない。成功の試料として数えたり、試料から除いたりしていない。B1開始版のcheckProgramAcceptedを含むソースの目録は22ファイルであり、これを有限入力22件の成功とは数えない。aで追加した受理言明を含む既存言明の保持は、既定buildのkernel検査と上記の全言明監査でも確かめた。

Rへ補完するN1の再実行ではbatch4の通常名の値の束縛一箇所だけが対象となり、実際に型が変わった。他六入力の対象箇所は0である。この七件は保存した成功全件であり、任意のソース全ての受理の等価性の定理ではない。新規の精密名の例は別に上表の実入口で検査した。

作業末の入口は成功時のlakeの生ログを保存しないため、同じformalソースの直前の全既定buildを記録し、作業末はキャッシュの確認とした。[dry-run](B1-work-dry-run.log)は01-12のパスからspec_examplesも選んだが、計画第6.4節に従い既存text例24件の同一性を確認して省略し、formal_buildとspec_tallyを明示した。Rustの全lib・clippy・fmtは追加していない。

### a の独立レビューの申し送りの処置

| 所見 | B1での処置 |
|---|---|
| 5 監査の基準・対象とprivate | audit-b1-signatures.pyとaudit-b1-structure.pyは`--base`と`--target`を受け、WORKTREE又はコミットを読む。属性付きのprivateと字下げしたmutual内の言明を含める。audit-acceptance.pyにも両引数を足し、コミット対象は検査する作業木のformalと一致するときだけ実行する。B1のコミット後も開始版とHEADで再実行できる |
| 6 公理監査の直接の対象 | surface_guarantees・checkProgramAccepted_guarantees・PreparedLeaf.raw_entails・PreparedLeaf.raw_sound_at・BuiltinSchema.candidates_sound_atの五つをB1-axioms.leanへ直接追加し、印刷と依存を全件照合した |
| 9 非値式と不正な明示証明書 | explicit_certificate_nonvalue_trueを追加。valueOf?=none、同じ真の目標への正しい明示証明書の成功と、不正な明示証明書での通常のrejectedを固定した |

### 所要・ずれと申し送り

初めの既定buildは923.974秒（15分24秒）で成功した。最終の台帳を含むbuildまでの途中の失敗は、登録分岐の挿入位置、既存のcollectionの補助名との衝突、458行の有限計算のheartbeat不足、二つの有限支持の読者とシミュレーションのimportの追加漏れ、例の構築にあった。全て最終buildまでに解消した。途中の各終了値・誤り数・argv・計時はB1-command-evidence.jsonへ残し、途中の成功を最終版の成功へ読み替えない。

計画からの実装上の補足は、二つのstandard supportの読者に同じ補題を用意したことと、既存の有限な三証明だけのheartbeat上限を200,000から2,000,000へ上げたことである。宣言的規則とcheckerの予算・判断は同一であり、言明の弱化はない。例の最初の試行では完成表の展開が遅く、一回を中断した。証明済みの完成表のlookupの等式をcbv_evalで使う形へ直し、通常のkernel検査を保った。単一コマンドの40分超過はない。公理監査の引数を誤った一実行も記録し、正しい相対引数で終了0を再確認した。

控えB1-01.patchは最初の既定buildの成功後、02は最終の全既定buildの成功後、03は作業末の入口の成功後である。未追跡の新規Leanファイルも含む。最終の02/03は同一の187,270 bytes、SHA-256は`8c63d87cbeb3d92c07fd6385e4c980b26da289d92c14326d13fe1265cab44e68`である。200 KBを超える生のログ六件は指定の出力先だけへ置き、改造の文書には大きさとSHA-256だけを残した。計時付き53実行の外側時間の累計は2,912.260秒（48分32.260秒）であり、文書作成などとの重なりを含むため段の能動時間へ単純加算しない。中断した一試行の空のログには計測器の終了行がない。

処理系への契約は計画第7.2.9節へ確定した。.30はSP.Entry.original/name/signatureと66件の対応、依存する結果のself/left/rightの番号、正常結果だけの篩、同じδ・overflow・IEEE比較を写す。旧名と旧署名は残す。内部のOPERATORSと型スキームの切り替えと、本番の書き出し・全比較のR50での切り替えを区別する。B1は演算子の宣言的な規則・opPrim・両推論を変更しておらず、それらは後続段に残る。

停止条件に当たる変更は必要なかった。新しい設計判断を求める点はない。独立レビューは今回未実施であり、B1の早期レビューへ本節と台帳・言明・公理の一覧を渡せる状態である。最終の外側の所要は次の照合欄へ記す。

最終の証拠照合は2026-11-14 18:29:38 UTC（2026-11-15 03:29:38 JST）、外側の所要は1時間55分9秒である。能動時間は概算1時間20分〜1時間40分であり、専用の時計では測定していない。計画の7〜13時間より短く、既存の応答・完成表の証明を再利用し、有限な登録と読者の変更を共通のEntryへまとめられたためである。上端の2倍を超える見込みはなかった。独立レビュー待ちは今回0であり、そのレビューは未実施である。最終の[証拠の照合](B1-final-validation.log)で、ソースのハッシュ、root到達、信頼条件と公理、受理、変更範囲、記録の大きさと絶対パス、相対リンク、未追跡を含む空白に問題はなかった。gitの書き込みとコミットは取りまとめへ残す。

## 段 B2

### 基準・結果と変更の範囲

開始版は `2d7043c087402533c622626703748c0225f2fde7`（枝 `m014/r10b-lean`）である。`git log -1 --format='%H %D'` で確認した。B1の取り込み`512140937`と早期レビューの所見1・3の処置を含む。この開始版から、閉じた／開いたE_Binary・E_Negと構造的な読者、性質1を一般化した。担当内のGを満たし、既定八ターゲットのbuildは終了0、誤り0件、sorryの警告0件である。

formalの変更は既存11ファイル、新規モジュールは0である。全ファイルの大きさ・SHA-256は [ソースの一覧](B2-source-fingerprints.json)、規則・補題の旧と新、前提の供給源は [B2-declarations.md](B2-declarations.md) を正とする。変更した定義の本体の差と、補助言明二件の旧・新の完全な署名は [B2-signatures.json](B2-signatures.json) へ保存した。

| ファイル | 変更 |
|---|---|
| Surface/Rules・OpenSurface | E_Binaryの実際の子の型をl/u、束縛を[l,u]へ分ける。E_Negは子l・束縛[l]・結果aを分け、選択のtと結果aのAnnotationを独立に残す。両判断にbinary_legacy/neg_legacyを追加 |
| Surface/Property1・OpenSurfaceCallExpr・OpenSurfaceProperty1 | 子を実際のl/uで脱糖し、同じ型の列のFullShiftMap・sequence_typed/direct_sequence_coreで、同じ核の応用へ接続 |
| Surface/ScopedProof・OpenSurfaceScoped | 新規則の構造的な場合分けと、明示したrecursorの変数・前提を更新。OpenSurfaceのrebuildも負号の二つのAnnotationを保つ |
| Surface/CheckExprCollectionSound・CheckOpenExprCollectionSound | 旧checkerの負号の健全性をneg_legacyへ接続。両checkerの計算は同一 |
| Surface/Basic・RangeStandardIORows | allowedのコメントで選択のtと実被演算子を区別し、全行数のコメントを392から458へ直す。計算の変更はない |

### 変わった定義本体の全件と意図

監査は全formalのdef・abbrev・instance・inductive・structureに加えclass・opaqueも読む。コメントと文字列中の偽の宣言を除いて宣言を見つけ、コメントを除いた本体を比較し、ファイル・名前・同名の出現番号・旧新SHA-256・unified diffを出す。意味の等価性を判定するLeanの構文木の比較ではなく、差を列挙するソースの監査である。匿名instance、private、多重属性、mutual内の宣言も対象とする。[自己検査の入力](B2-audit-selftest.py)・[結果](B2-audit-selftest.log) で、七種類それぞれの本体の変更と、コメントだけの変更を区別した。

| 変更した定義 | 本体の差 | 意図した変更か |
|---|---|---|
| `Surface.HasTypeQ` | E_Binaryのl/uと束縛の型列、E_Negのl/aと束縛の型列・結果の部分型・aのAnnotation | 意図した変更。第4.1節どおりであり、allowed/opPrim/typeArgsはtを保つ。他の構成子は同一 |
| `Surface.OpenSurface.HasTypeQ` | 同じ四つの分離を範囲文脈ksで行い、AnnotationRを使う | 意図した変更。範囲の写像・具体化と同じ子の型の対応を保つ。他の構成子は同一 |

**定義本体の変更はこの2件だけであり、同一10,143件、追加0件、削除0件である。** BasicとRangeStandardIORowsの差はコメントとして別に確認した。既存の言明は18,324件が同一で、private 4,353件も比較対象である。差のある既存言明はOpenSurface.binary_core/neg_coreの2件であり、上記のl/u/aへ一般化する意図した補助言明の差である。主な十言明の前提・結論は同一である。

旧規則の系は閉じた／開いた各二件、計四件である。binary_legacyはl=u=t、neg_legacyはl=a=tを渡す。後者は旧のtのAnnotationを二箇所へ渡し、旧前提を増やさない。構造監査で各系の前提・結論を開始版の構成子の旧前提・結論と照合した。性質1は実際の子の型を持つ導出全てについて同じ脱糖を型付けるため、既存の呼び出しがコンパイルすることだけを旧導出の保持の根拠にしていない。

### 完了条件Gの検査

以下の`<記録>`は本ディレクトリ、`<checkpoints>`は指定された作業用の出力先である。小さいログは手元の絶対パスをこの表記へ置換した写しである。原出力の大きさ・SHA-256・argv・終了値・計時は [コマンドの証拠](B2-command-evidence.json) に残した。

| G | コマンド・方法 | 出力・根拠 |
|---|---|---|
| G1 全既定八ターゲット | cwd=formal、run-command.pyを介した`lake build` | build-02: `Build completed successfully (2515 jobs).`、終了0、誤り0件、sorry警告0。457.953秒、ru_maxrss=5,842,845,696 bytes。実行ファイルの再リンク後のbuild-03も同じ2515 jobsで終了0、2.519秒。[最終の抜粋](B2-final-build-summary.log) |
| G1 作業末 | repo根、`scripts/check.sh --level work --base 2d7043c087402533c622626703748c0225f2fde7 --only formal_build,spec_tally` | [記録](B2-work.log): `selected checks passed`、終了0。全既定buildと穴の警告の拒否、仕様の被覆の自己検査と集計を実行 |
| G2 穴と公理宣言 | 全formalのrg検索と開始版との比較 | [静的監査](B2-static-audit.log): sorry/admit命中0・終了1。axiomの語は開始版と同じ説明コメント一件だけ。公理宣言0・終了1、新しい公理宣言0 |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/B2-axioms.lean`。repo根で`python3 <記録>/audit-axioms.py --source B2-axioms.lean --log B2-axioms.log --report B2-axiom-dependencies.json` | [入力](B2-axioms.lean)・[印刷](B2-axioms.log)・[監査](B2-axioms-audit.log)・[依存](B2-axiom-dependencies.json): 命令1104・結果1104、欠落0。propext・Classical.choice・Quot.soundだけ。sorryAx・許可外の依存0、両コマンド終了0。B1の1092対象を全て保ち、新規の系・変えた構造的読者・checkerの接続を直接加えた |
| G3 言明・信頼条件・全定義 | `python3 <記録>/audit-b2-signatures.py --base 2d7043c087402533c622626703748c0225f2fde7 --target WORKTREE --report <記録>/B2-signatures.json` | [出力](B2-signatures-audit.log)・[一覧](B2-signatures.json): 主な十言明、Builtins.*Assumptionsと信頼条件の展開先、checker・脱糖はファイル全体で同一。既存言明の同一18324件・意図した一般化2件・新規の系4件。定義本体の差は上表の2件だけ |
| G3 規則と同じ脱糖 | `python3 <記録>/audit-b2-structure.py --base 2d7043c087402533c622626703748c0225f2fde7 --target WORKTREE --report <記録>/B2-structure.json` | [出力](B2-structure-audit.log)・[一覧](B2-structure.json): 四構成子の差を計画の置換と照合。旧規則の系四件の前提・結論が同一。AST・脱糖・両checkerと推論の計算・核の型付け・旧/精密署名と実δのファイル全体が同一 |
| G4 写し | 01-12「演算子」と07-04の性質1・規則の段落を更新 | 子の型、束縛、tとaのAnnotation、旧規則の系、同じ脱糖を写した。01-12の既存text例24ブロックは同一。07-04の表の175行の内訳も明記し、構造等号2行を重ねて数えない形にした。spec_tallyは終了0、未記入なし |
| G5 例と規則の境界 | 既定buildの通常のkernelでB_PLAN・a・B1の全受理・拒否言明と四つの系を再検査 | needPositive・名前付き引数・list/record・注釈なしlet・outerType、B1の実完成表と両推論・Program・wrong sort・overflow・NaN・非値式の不正な明示証明書の拒否を保持。案内の新しい型列の実入口はB3/B4の対象で、B2では旧計算を系で閉じた。native_decideは使わない |
| G6 時間・資源・控え | run-command.pyの40分上限、os.wait4、snapshot-a4.pyの`--base`で差を控える | [全計時](B2-command-evidence.json)・[控え](B2-checkpoints.json)。上限超過0、最長914.366秒、最大ru_maxrss=5,842,845,696 bytes。同時実行プロセスのメモリの合計ではない |
| G7 基準試料 | `python3 <記録>/audit-acceptance.py --base 2d7043c087402533c622626703748c0225f2fde7 --target WORKTREE --output <記録>/B2-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/B2-acceptance` | [結果](B2-acceptance.json)・[出力](B2-acceptance-audit.log): バイナリの鮮度を確認後、total=8、accepted=7、lost_acceptance=0。同じ入力・表・外部証明書・予算のハッシュを保持。終了0、12.690秒 |
| G7 Rへ補完した成功全件 | cwd=formal、BENITOITE_B2_REPLAY_DIRを指定し`lake env lean -M 12288 ../<記録>/B2-replay.lean` | [台本](B2-replay.lean)・[出力](B2-replay.log)・[結果](B2-completed-acceptance.json): total=7、lostAcceptance=0、changedTypes=1。補完前後が同じinput・accept・証明書・予算で全件成功。終了0、3.050秒 |
| G8 処理系と交換 | B2ではcheck-formal.sh全体とRustの切り替えを実行しない | 署名・実δ・旧入力の受理を保持した。旧Rust出力の全比較はB6、新しい本番の書き出しと全比較はR50へ残す |
| 監査の再実行 | `audit-b2-signatures.py --base 2d7043c087402533c622626703748c0225f2fde7 --target HEAD --report <checkpoints>/B2-head-self-audit.json` | [出力](B2-head-self-audit.log): 現在の開始版HEADの自己比較が終了0。既存言明18326件・定義10145件が同一。コミット後も同じ開始版と対象HEADを指定できる |

基準八入力の残る一件は従来と同じbatch3の意図した拒否である。終了2・`unsupported exchange field: refs`を保った。根拠はVersion.leanのrejectFieldsとtest_batch3_exchange.pyの期待する拒否の二点で、いずれも変更していない。ソースの目録はB1の精密な実入口の例を含む23ファイルであり、23件の有限入力の成功とは数えない。保存した成功七入力では、Rへの補完はbatch4の一束縛だけを実際に変え、他六入力には対象箇所がない。全てのソースについての受理の等価性を主張していない。

作業末の入口は成功時のlakeの生ログを保存しないため、直前の同じformalの全既定buildを記録し、workはキャッシュの確認とした。[dry-run](B2-work-dry-run.log)は01-12のパスからspec_examplesも選んだが、計画第6.4節に従い既存text例24件の同一性を確認して省略し、formal_buildとspec_tallyを明示した。Rustの全lib・clippy・fmtは追加していない。

### B1レビューの申し送りの処置と鮮度の実測

| 所見 | 処置 |
|---|---|
| 2 RangeStandardIORowsの行数 | 全392行を全458行へ直し、既定buildで再検査した |
| 4 定義本体の差 | audit-b2-signatures.pyとaudit_definitions.pyで全宣言の本体を比較し、変更した二定義を上表へ全件記録した。theorem/lemmaのprivateを含む頭部の比較と、主な言明・信頼条件のファイル全体の保護も継続する |
| 5 バイナリの鮮度 | audit-acceptance.pyで、全formalのLeanソース（.lakeを除く）とlakefile.toml・lake-manifest.json・lean-toolchainの最新mtime_nsを求め、surfaceCheckのmtime_nsが古ければ試料の実行前に失敗させる。対象がWORKTREEの場合も検査する。成功時は比較した時刻をJSONへ記録する |

鮮度の実測では、最初に成功した全既定buildの後でもsurfaceCheckの古い実行ファイルが再利用されていた。新しい判定は `surfaceCheck is older than source: Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean` で終了1となり、試料を実行しなかった。[拒否の記録](B2-acceptance-stale.log) が実ファイルでの拒否の証拠である。

対処として、古いバイナリとリンクのtraceだけを指定の出力先へ控え、全既定buildを再実行してリンクを作り直した。ソースやmtimeを細工せず、.lake全体も消していない。build-03は2.519秒で成功し、その後の全件再実行は鮮度を含めて成功した。比較対象は1436ファイル、最新のソースはOpenSurfaceScoped.leanであり、実際の比較時刻はB2-acceptance.jsonにある。控えた二ファイルと新しいバイナリの大きさ・SHA-256は [リンクの控え](B2-relink-artifacts.json) に残した。再リンクだけでformalの差は変わらず、公理監査とR補完の再実行の対象も同じである。

### 所要・ずれと申し送り

開始は2026-11-14 18:43:37 UTC（2026-11-15 03:43:37 JST）である。最初のbuildは914.366秒で終了1となった。開いたスコープの証明がrecursorの旧変数列を明示していた二箇所に四つの誤りがあり、l/u/aと追加のAnnotationの前提へ合わせた。修正したbuild-02で全既定ターゲットが成功した。他の構造的な場合分け、型・範囲の写像、性質1、checkerの接続の一般化で追加の信頼条件は必要なかった。

14実行の記録した外側時間の累計は1,515.651秒（25分15.651秒）である。文書・監査の作成をbuildと並行したため、能動時間へ単純加算しない。200 KBを超える生のログ三件は指定の出力先だけへ置き、大きさとSHA-256をB2-command-evidence.jsonへ残した。最長コマンドは15分14秒であり、40分上限の超過はない。

控えB2-01.patchは最初に成功した全既定build後、02は再リンクした全既定build後、03は作業末の成功後である。新規formalファイルはなく、いずれも11ファイルの同一の25,639 bytes、SHA-256は`558e337b10b3570fbc3c6c886fc4fdfead60311cab70d09fef4ce04d4e27e924`である。

処理系への契約は計画第7.2.10節へ確定した。.30は選択のt、実被演算子l/u、結果aを分け、ValsTelのスロットと子の型をそろえ、負号のtとaの注釈を独立に検査する。AST・脱糖・核の規則は保つ。B3/B4は両checkerのtypeListsと計算・案内・推論を変更する段であり、B2の旧案内の成功をその完了へ読み替えない。B1レビューの所見6の偽の枝とwrong sortの理由の例はB5、所見7の旧署名を名乗る精密名の交換の照合はB6へ残す。

主な十言明・公理・BuiltinsのAssumptions・結論の強さ・書ける構文の制限について、停止条件に当たる変更は必要なかった。宣言的規則の変更は今回承認された四構成子に限る。新しい設計者の判断を求める点はなく、B2の担当内の検査の証拠を早期レビューへ渡せる。独立レビューは今回未実施であり、gitの書き込みとコミットは取りまとめへ残す。

最終の証拠照合は2026-11-14 19:17:51 UTC（2026-11-15 04:17:51 JST）、外側の所要は34分14秒である。能動時間は概算25〜35分であり、専用の時計では測定していない。既存の任意の子の型に対するsequenceとFullShiftMapの補題を再利用でき、計画の3〜6時間を下回った。上端の2倍を超える見込みはなく、途中停止はしていない。B3〜B6の残る能動時間の合計9〜17時間は据え置いた。独立レビュー待ちは今回0であり、そのレビューは未実施である。[最終照合](B2-final-validation.log)で、主な言明と信頼条件・定義の差・公理・受理・鮮度・ソースのハッシュ・変更範囲・相対リンク・記録の大きさと絶対パス・未追跡を含む空白に問題はなかった。

## 段 B3

### 基準・結果と変更の範囲

開始版は `f585a1088095432e17e97dce13e9fe0632d8ceea`（枝m014/r10b-lean）であり、`git log -1 --format='%H %D'`で確認した。B2の取り込み389288918と早期レビューの所見1・2・4の処置を含む。B3では両checkerの演算子の型列と健全性の証明を変更し、型列・sort・primitiveへの適合の誤りを拒否する例をそろえた。担当内のGの検査は終了し、最終の既定八ターゲットのbuildは終了0、誤り0件、sorryの警告0件である。

formalの変更は既存6ファイルと新規1モジュール、計7ファイルである。[ソースの一覧](B3-source-fingerprints.json)に全件の大きさ・SHA-256、[B3-declarations.md](B3-declarations.md)に定義・言明の旧と新と前提の供給源、[B3-signatures.json](B3-signatures.json)に全本体の差・追加した本体と13言明の署名を記録した。

| ファイル | 変更 |
|---|---|
| Surface/CheckGuide | Hints.operatorTypesと支持の補題を追加。Hints・Guide・Rule・Hints.Supportの欄と構成子は同一 |
| Surface/CheckNoRangeClauses・CheckOpen | checkExprAtのE_Binary/E_Negの腕だけを変更。typeListsの位置0から子の型を読み、その型と同じ束縛の文脈でValsTel・結果の部分型・効果を検査する |
| Surface/CheckExprCollectionSound・CheckOpenExprCollectionSound | binary_step/neg_stepを、案内の実際の型列の支持と子の帰納仮定からB2の規則を構成する証明へ変更。四言明の前提・結論は同一 |
| 新規Surface/OperatorGuideExamples・Benitoite.lean | 実標準表を使う両checkerの境界例と、その既定importへの接続 |

型列全体を省略した旧案内は、Hints.operatorTypesで従来の[t,t]/[t]へ補完する。明示した型列は二項2・負号1の長さと各型のAnnotationを検査する。旧省略形に新しい形成条件は足さない。明示した空列を旧省略形へ読み替えず、長さの誤りは拒否する。typesの位置0は依存列の結果r、外側の結果aは検査入口の期待型である。負号のrawTyEq t aを除き、rからaのずらした型への部分型と、t/aそれぞれのAnnotationを残した。

### 定義・言明と核の保証の監査

| 既存の定義本体の変更の全件 | 差と意図 |
|---|---|
| Check.checkExprAt（定義元CheckNoRangeClauses.lean） | 上記の二腕でl/u/[l]を独立に読む意図した変更。他の腕・補助関数は開始版と同一 |
| CheckOpen.checkExprAt | 同じ意図した変更。演算子二腕のソースは閉じた側と同一で、開いた型・範囲の検査を使う |

既存の比較対象10,847件は同一、上表の変更2件、追加32件、削除0件である。追加は本番のHints.operatorTypesが1件、例の準備・観測のprivate定義が29件、証明済みのlookupでcbvの展開を制御する局所attributeコマンドが2件である。全32件の名前と用途をB3-declarations.mdへ列挙した。監査の対象を前行の属性と独立したコマンドへ広げたので、B2時点の件数と今回の件数をそのまま増減として比較しない。

既存の18,330言明（private 4,353件を含む）は前提・結論の差0件である。主な十言明、Builtins.*Assumptionsと信頼条件の展開先、宣言的判断、核の型付け、脱糖の保護対象のファイル全体も同一である。両推論器と証明書の生成の計算、標準の旧署名・精密署名と実δは変更していない。

**表層の判断を結論に持つcheckerの健全性は、字面の同一性だけで保証を保ったとはしない。** B3はB2のHasTypeQを変更せず、受理する案内の範囲を実際のl/u/aへ拡張した。binary_step/neg_stepは、その型列の支持と子の導出、同じbindParamsで検査したValsTel・結果の部分型・被覆・Annotationから、新規則の全前提を供給する。一般化した導出全体に対するdesugar_typedとlink_additionsは既定buildで再検査済みであり、surface_guarantees・checkProgramAccepted_guaranteesは同じ核の型付け・整形式・開始の条件・エフェクトの保証を結論する。核の保証の弱化、新しい信頼条件、公理の追加はない。

### 境界例と拒否の理由

新規例は同じ完成済み標準表の実際の%Integer.add/%Integer.negateを使う。input_soundは任意のksでInput.Soundを証明し、開いた検査の実例ではks=[path]を使う。guideは既存の公開のinferHeadGuide/inferValsTel/inferLeから候補を組み、CheckFinite.guideで有限支持を持たせたうえで独立checkerへ渡す。候補の作成を検査の成功とはしない。

| 公開言明 | 確認した契約 |
|---|---|
| positives | 明示した型列と旧省略形の整数の加算・一般の負号、子の篩を保持したlと基の型uの組、tと構造的に異なる篩付き結果aを、両checkerで受理 |
| arity_rejections | 同じ成功案内の型列だけを空・短過ぎる・長過ぎる列へ変え、二項と負号の両checkerがそれぞれ拒否 |
| compatibility_rejections・compatibility_boundary | Boolの左辺／右辺／負号の子はその型で検査でき、案内の規則・子の数、実head、型の形成、支持もそろう。しかしIntegerのprimitiveの引数へのValsTelが失敗し、両checkerが拒否 |
| sort_rejections・sort_boundary | 同じ実headと形成された型を保ったまま、整数リテラルをBoolの型で読む案内を両checkerが拒否。子のsortの検査が失敗することを別に確認 |
| formation_boundary | Integerの自己値をBoolとして読む篩は支持を持っていてもAnnotationに失敗し、同じ実headを保った両checkerが拒否 |
| guides_supported・result_is_distinct | 全ての有限化した案内の支持を証明し、独立の結果aが旧のrawTyEq t aでは受理されない型であることも確認 |

拒否を一方だけの失敗で代用しない。arity/formationのrejects=trueは両側の否定の連言であり、sort/compatibilityの言明も閉じた側と開いた側のfalseをそれぞれ要求する。unknownの案内を拒否しただけの例や、名前・支持の欠けによる別の失敗を拒否の根拠にしていない。

test-auditの関門では、実用の契約を「案内を信用せず同じ子の型とprimitiveの適合を独立に検査すること」とした。現実的な退行は型列を無視すること、長さの誤りをfallbackで通すこと、負号をtへ固定すること、子やスロットの型を取り違えることである。従来の例は型列を省略するため新しい腕のこの退行を捕まえない。持ち主は両checkerの公開入口であり、拒否の理由を特定する補助の観測だけを加えた。本番へ例のための差し込み口や公開範囲の拡大は足していない。

### 完了条件Gの検査

以下の`<記録>`は本ディレクトリ、`<checkpoints>`は指定の作業用の出力先である。小さいログは手元の絶対パスをこの表記へ置換した写しであり、原出力の大きさ・SHA-256・argv・終了値・資源は[B3-command-evidence.json](B3-command-evidence.json)へ記録した。

| G | コマンド・方法 | 出力・根拠 |
|---|---|---|
| G1 既定八ターゲット | cwd=formal、run-command.pyを介した`lake build` | 最初のbuild-01は2515 jobs、373.083秒で終了0。例を既定importへ加えたbuild-02は`Build completed successfully (2516 jobs).`、終了0・誤り0・sorry警告0、24.855秒。鮮度の再生成後のbuild-03も2516 jobsで終了0、1.011秒。[最終抜粋](B3-final-build-summary.log) |
| G1 作業末 | `scripts/check.sh --level work --base f585a1088095432e17e97dce13e9fe0632d8ceea --only formal_build,spec_tally` | [記録](B3-work.log): `selected checks passed`、終了0。全既定buildと穴の警告の拒否、仕様の被覆の自己検査と集計が成功 |
| G2 穴と公理宣言 | 全formalのrg検索と開始版との比較 | [静的監査](B3-static-audit.log): sorry/admitは命中0・終了1。axiomの語は従来の説明コメント一件だけ。公理宣言0・終了1、新しいaxiom0 |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/B3-axioms.lean`。続けて`python3 <記録>/audit-axioms.py --source B3-axioms.lean --log B3-axioms.log --report B3-axiom-dependencies.json` | [入力](B3-axioms.lean)・[印刷](B3-axioms.log)・[監査](B3-axioms-audit.log)・[依存](B3-axiom-dependencies.json): 命令1116・結果1116、欠落0。依存はpropext・Classical.choice・Quot.soundだけ。sorryAx・許可外の公理0。両コマンド終了0、既存1104対象を全て保持 |
| G3 言明と全本体 | `python3 <記録>/audit-b3-signatures.py --base f585a1088095432e17e97dce13e9fe0632d8ceea --target WORKTREE --report <記録>/B3-signatures.json` | [出力](B3-signatures-audit.log)・[全一覧](B3-signatures.json): 既存18330言明が同一、新規13。既存の本体の変更は二つのcheckExprAtだけ。前行の属性と独立したコマンドも比較 |
| G3 構造 | `python3 <記録>/audit-b3-structure.py --base f585a1088095432e17e97dce13e9fe0632d8ceea --target WORKTREE --report <記録>/B3-structure.json` | [出力](B3-structure-audit.log)・[一覧](B3-structure.json): 両checkerの差は演算子二腕だけで、その腕のソースは両側で同一。Rule/Hints/Guideは同一。宣言的規則・AST・脱糖・核・両推論の計算・旧/精密署名・実δはファイル全体で同一 |
| G4 写し | 01-12・07-04のcheckerと案内の段落、計画第7.2.11節を更新 | 01-12の既存text例24ブロックは同一。spec_tallyは終了0、未記入なし。現在の検査と旧省略形を写し、設計書へ後のR50の予定は足していない |
| G5 例 | 新規モジュールと既存全例を既定buildのkernelで検査 | 上表の実入口の受理・拒否が成功。最後の単独検査は`lake env lean -M 12288 <file>`で終了0、18.802秒。native_decideを使わない |
| G6 控えと資源 | run-command.pyの40分上限、os.wait4、snapshot-a4.pyの`--base` | [全計時](B3-command-evidence.json)・[控え](B3-checkpoints.json)。上限超過0、最長373.083秒。最大ru_maxrss=5,840,846,848 bytesで、同時実行プロセスの合計ではない |
| G7 基準全件 | `python3 <記録>/audit-acceptance.py --base f585a1088095432e17e97dce13e9fe0632d8ceea --target WORKTREE --output <記録>/B3-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/B3-acceptance` | [結果](B3-acceptance.json)・[記録](B3-acceptance-audit.log): 鮮度を確認し、total=8・accepted=7・lost_acceptance=0。同じ入力・表・外部証明書・予算のハッシュで全成功を保持。終了0、13.700秒 |
| G7 Rへ補完した成功全件 | cwd=formal、BENITOITE_B3_REPLAY_DIRを指定し`lake env lean -M 12288 ../<記録>/B3-replay.lean` | [台本](B3-replay.lean)・[記録](B3-replay.log)・[結果](B3-completed-acceptance.json): total=7・lostAcceptance=0・changedTypes=1。補完前後が同じinput・accept・証明書・予算で全件成功。終了0、5.589秒 |
| G8 交換と処理系 | 今回はcheck-formal.sh全体とRustの切り替えを行わない | B6の旧出力の全比較、R50の本番の切り替えと全比較へ残す。新しいExchangeの欄・論理証明書の葉はない |
| 再実行 | `audit-b3-signatures.py --base f585a1088095432e17e97dce13e9fe0632d8ceea --target HEAD --report <checkpoints>/B3-head-self-audit.json` | [出力](B3-head-self-audit.log): 現在の開始版HEADの自己比較が終了0、差0・追加0。コミット後も基準と対象を指定して再実行できる |

基準八入力の残る一件は、従来どおりbatch3の意図した拒否である。終了2・`unsupported exchange field: refs`を保持した。根拠はVersion.leanのrejectFieldsとtest_batch3_exchange.pyの期待する拒否の二点で、いずれも変更していない。B_PLAN・a・B1・B2の受理言明は既定buildで再検査した。ソースの目録は23ファイルであり、23個の有限入力の成功と数えない。R補完の試験はbatch4の一束縛を実際に変え、他六入力に対象箇所はない。任意の全ソースの受理の等価性を主張していない。

成功時のworkはlakeの生出力を保存しないため、直前の同じformalの全既定buildを記録し、workはキャッシュの確認とした。[dry-run](B3-work-dry-run.log)はspec_examplesも選んだが、計画第6.4節どおり既存text例24件の同一性で省略し、formal_buildとspec_tallyを明示した。Rustの全lib・clippy・fmtは追加していない。

### B2レビューの申し送りの処置

| 所見 | 処置 |
|---|---|
| 3 属性・記法・マクロの監査 | audit_definitions.pyを拡張。前行の属性を次の宣言へ含め、theorem/lemmaの属性も独立に捕捉する。attribute、notation/infix/prefix/postfix、macro/macro_rules、syntax、elab/elab_rules、deriving instanceを独立に比較する。自己検査に指定された四形と、そのほかの記法・構文の例を追加した |
| 7 誤ったl/uの案内 | OperatorGuideExamplesに両checkerの例を追加し、同じ実head・支持・形成・子の成功を保ったprimitiveへの不適合と、型列の長さ・子のsort・篩の形成の誤りを区別した |

[監査の自己検査](B3-audit-selftest.py)・[出力](B3-audit-selftest.log)は終了0である。これは字句監査の試料であり、Leanのプログラムとして受理した例の数へ含めない。新規モジュールの二つの局所attributeコマンドも本体の監査へ現れ、証明済みのlookupの等式をcbvで使う目的として個別に確認した。

### 所要・ずれと申し送り

開始は2026-11-14 19:29:48 UTC（2026-11-15 04:29:48 JST）である。両checkerの計算と健全性の証明は最初の全既定buildで成功した。例の途中の失敗は、予約語localを補助名に使ったことと、Γに置いた篩と案内の型列の篩をそろえなかったことによる試料の作成の誤りだった。補助名と同じRの対応を直し、最後の単独検査と全既定buildが成功した。規則・信頼条件・書ける形を変える反例は出ていない。

新規の例とrootの更新はsurfaceCheckの依存外であり、時刻の事前照合は既存バイナリを古いと判定した。[事前照合](B3-freshness-preflight.json)を残し、旧バイナリとtraceを指定の出力先へ控えて全既定buildで再生成してから全件を実行した。ソースやmtimeを細工せず、.lake全体も消していない。実行時の比較対象1437ファイルの最新ソースはBenitoite.leanであり、時刻はB3-acceptance.jsonへ、控えの大きさ・SHA-256は[B3-relink-artifacts.json](B3-relink-artifacts.json)へ記録した。

20実行の記録した外側時間の累計は612.854秒（10分12.854秒）である。文書・監査・例の作成をbuildと並行したので、能動時間へ単純加算しない。200 KBを超える生のログ三件は指定の出力先だけへ置き、B3-command-evidence.jsonに大きさとSHA-256を残した。最長コマンドは6分13秒で、40分上限の超過はない。

控え01はchecker本体の最初の成功後、02は例を含む全既定build後、03は実行ファイルの再生成後、04は作業末の成功後である。01と最終版を区別し、02〜04は新規一ファイルを含む同一の34,174 bytes、SHA-256は`814e9008e8cff4eccbd1eff754daccdc56e769296336eaf617e3d44b32bb8ce4`である。

処理系への申し送りは計画第7.2.11節を正とする。実際の子の型、スロットの型、ValsTel・結果の部分型の文脈をそろえ、rと外側のaを混同しない。両推論器の生成する案内はまだ旧省略形であり、実際の子の型・値の関係・outerTypeの移送の自動生成はB4へ残る。B5の精密な別名を選ぶ表での実プログラムの例、B6の旧出力の全比較、R50の本番出力の切り替えも今回の完了へ読み替えない。

停止条件に当たる変更、新しい設計者判断を求める点はない。B3の独立レビューは未実施であり、担当内の証拠を取りまとめへ渡せる状態である。gitの書き込みとコミットは行っていない。

最終の証拠照合は2026-11-14 20:09:16 UTC（2026-11-15 05:09:16 JST）、外側の所要は39分28秒である。能動時間は概算25〜40分であり、専用の時計では測定していない。既存の型列の支持・子の帰納仮定・ValsTelの健全性を再利用でき、計画の2時間30分〜4時間30分を下回った。上端の2倍を超える見込みはなく、途中停止はしていない。B4〜B6の能動時間の見込みの合計6時間30分〜12時間30分は据え置く。独立レビュー待ちは今回0であり、そのレビューは未実施である。[最終照合](B3-final-validation.json)で、言明と信頼条件・本体とコマンドの差・公理・受理と鮮度・ソースのハッシュ・既定import・変更範囲・相対リンク・記録の大きさと絶対パス・未追跡を含む空白に問題はなかった。

早期レビュー（[RV-L-R10b.B2](../../reviews/RV-L-R10b.B2.md)）の所見2の処置として記す。表層の判断を結論に持つ言明（`checkProgram_sound`・checkerの健全性）は、字面が同じでも、判断の拡大で意味が広がる。核の保証は、拡大した判断を前提に取る `desugar_typed`・`link_additions` が支えるので、`surface_guarantees`・`checkProgramAccepted_guarantees`・`linked_main` の強さは保たれる。B3/B4でcheckerの結論が新しい形を使うときも同じ扱いとする。

## 段 B4

### 基準・結果と変更の範囲

開始版は `617a0ede1e8aef6dcea96639d8d59eeb6a7b784f`（枝m014/r10b-lean）であり、`git log -1 --format='%H %D'`で確認した。B3の取り込みb3dbb0859と早期レビュー所見2の処置を含む。両推論器に実被演算子の型列と値のR、結果の層の移送、exprAs、旧演算子の互換候補を接続した。担当内のGの検査は成功し、最終の全既定八ターゲットのbuildは終了0、誤り0件、sorryの警告0件である。

formalの変更は既存6ファイルと新規1モジュール、計7ファイルである。[ソースの一覧](B4-source-fingerprints.json)に全件の大きさ・SHA-256、[B4-declarations.md](B4-declarations.md)に定義と補題の旧と新、前提の供給源、[全言明・本体の監査](B4-signatures.json)に本体の全差と追加した言明の全文を記録した。

| ファイル | 変更 |
|---|---|
| Surface/CheckInferCertificates | Certificates.operatorRelations : Bool := trueを内部候補の選択として追加。論理の証明書・Exchange・信頼条件を増やさない |
| Surface/CheckInfer・CheckOpenInfer | inferExprFuelの二項・負号の通常候補に実際の子の型と値のRを使い、明示型列、valTelInfo、A3のcloseCallResult、exprAsを接続する。既存の三候補の計算をprivateな補助へ移し、演算子だけを旧計算へ戻す最後の候補を独立検査する |
| Surface/OperatorGuideExamples | sortと形成の拒否を、それぞれ子の型・Annotationだけの失敗へ切り分ける |
| SurfaceCheckedMainExamples | body_inferredの言明を保ち、新しいprivateの候補関数を先に展開する証明へ合わせる |
| 新規Surface/OperatorInferenceExamples・Benitoite.lean | 実完成表の精密な別名を選ぶ加減算・負号、非値、推論の案内の型列の受理・改ざんの拒否を、両推論と全プログラムの実入口で検査し、既定importへ接続する |

通常の二項は子をそれぞれ推論し、bindValue .relatedで値の式にだけRを付ける。型列[l,u]と同じbindParamsでValsTelと結果の部分型を作る。負号も[l]を使い、結果をtへ固定しない。typesの位置0のrは束縛後の依存列の結果、外側の結果はcloseCallResultのresultであり、混同しない。exprAsの期待型も同じ文脈へ2又は1だけずらす。

移送は変更していないA3のCheckOuterValues.outerValues?・retainableLayer・certificateQueriesを使う。二項で一方でも値の項を得られなければ[none,none]を渡し、非値のスロットに依存する頂上の層を外へ持ち出さない。保持条件に合わない層は除き、残せないことをプログラムの拒否の条件にしない。全スロットを元の層で判定するため順に依存せず、残す各層にはA3の全域な有限証拠がある。その証拠と反射性の証拠も独立checkerが再検査する。

### 定義・言明と核の保証の監査

既存の定義本体の変更は次の八件だけであり、いずれも意図した変更である。全ての本体の差と追加36件の名前・用途はB4-declarations.mdへ列挙した。

| 定義 | 変更の意図 |
|---|---|
| CheckInfer.Certificates | 演算子だけの旧計算の候補を選ぶ内部フラグ |
| CheckInfer.inferExprFuel | 二つの演算子の腕だけに、子のR・実型列・結果の移送とexprAsを接続 |
| CheckOpenInfer.inferExprFuel | 開いた推論の同じ二腕。新旧の各腕のソースは閉じた側と同一 |
| CheckInfer.inferExpr | aの三候補をそのままprivateな補助に保ち、旧演算子の候補を追加 |
| CheckInfer.inferBlock | 同じ互換候補をブロックへ接続 |
| CheckInfer.inferBlockExpected | 同じ互換候補を期待型付きの入口へ接続 |
| CheckOpenInfer.inferBlockExpected | 開いた期待型付きの入口へ同じ候補を接続 |
| OperatorGuideExamples.fits | 任意のΓを扱う新規fitsAtへ委譲し、形成だけの拒否を観測 |

他の既存本体11,991件は同一、削除0件である。監査対象にvariable・open・set_option・exportの文脈のコマンドを追加したので、B3の対象件数とそのまま増減を比較しない。前行の属性、attribute、記法、マクロ・構文・elab・deriving instanceも引き続き比較する。

既存18,343言明のうち18,340件（privateを含む、全既存privateは4,355件）は同一であり、差三件はレビュー所見1に従って切り分けた例のsort_rejections・sort_boundary・formation_boundaryだけである。主な十言明・信頼条件・Builtins.*Assumptions・宣言的規則・核・脱糖の保護対象はファイル全体で同一である。新規11言明は実lookupの三件、実入口の例六件、下記の受理保持の二件である。両inferBlockExpected_legacyとbody_inferredは前提・結論を変えずに証明を更新した。

旧候補は、bindingMode=ordinaryなら最初から旧腕を使い、通常のrelatedではoperatorRelations=falseによって演算子だけをB3の計算へ戻す。aのcloseValues=false/ordinaryの候補まで含む計算のソースをそのまま保持したことを構造監査で確認した。呼び出しの値の置換や注釈なしletを一律に無効にする互換ではない。新規の両inferBlockExpected_operatorLegacyは、この旧演算子の候補が独立検査に成功した場合、新入口も検査を通る候補を返すことを証明する。同じ外部証明書と予算を使い、不正な明示証明書を無視して受理する経路を足さない。B1の値でない式に対する不正な証明書の拒否例も既定buildで保持した。

**表層の判断を結論に持つ言明では、字面の同一性だけを核の保証の根拠にしない。** B4の推論も変更していないcheckerへ案内を渡し、実際のl/u・同じbindParams・ValsTel・結果の部分型・効果の被覆・Annotationを独立に検査する。B3のbinary_step/neg_stepがB2の一般化した導出の全前提を供給し、その導出全体を扱うdesugar_typedとlink_additionsが同じ脱糖・核の型付けを支える。surface_guarantees・checkProgramAccepted_guarantees・linked_mainの整形式・開始の条件・エフェクトの保証は弱めていない。推論の成功自体や内部フラグを新しい事実・公理・信頼条件にしない。

### 実入口の例とレビューの処置

新規例はStandardModel.completeの実際の%Integer.add.refined・%Integer.subtract.refined・%Integer.negate.refinedを使う。Input.Soundを既存の全完成表の支持と精密な行の許容の契約から証明し、例だけの仮定を追加しない。結果は計算済みの整数そのものへの一般の含意ではなく、実署名の `v = 1+2`・`v = 2+(-1)`・`v = -1` を元の項へ閉じた型として照合する。Rの導入と層の移送は外部証明書なしに生成する。一般の整数の含意や比較の真偽の枝の受け入れはB5で別に確認する。

| 契約 | 受理 | 拒否・境界 |
|---|---|---|
| 推論から独立検査 | 1+2・2-1・一般負号neg 1の精密な結果を、閉じたcheckExpr・開いたinferBlockExpected/checkBlockAt・checkProgramAcceptedで受理 | 各演算の被演算子をBoolへ変えた入力を三つの実入口で拒否 |
| 推論器の出力した型列 | 同じ推論の出力に明示された型列があることと、その案内を両checkerが受理することを確認 | その案内の型列だけを[bool,int]/[bool]へ変えて拒否。名前・支持・子・その他の証明書を変えない |
| 非値 | (neg 1)+2・2-(neg 1)・neg(1+2)の外側の推論型が基のIntegerであることを確認。開いた推論と全プログラムの非値の代表例も受理 | 計算する子の値のスロットへ依存する頂上の層を残さない |
| sortだけの拒否 | binaryGoodの型列[int,int]、同じ実head・ValsTel・形成を保持 | add yes oneとneg yesを同じ案内で検査し、Boolの子だけがIntegerでの検査に失敗 |
| Annotationだけの拒否 | Γ=[some illSorted]のlocal 0を同じillSortedの型で両checkerが受理し、同じ案内のValsTelも両方成功 | 実addの明示型列[illSorted,int]の形成だけが失敗して拒否。名前・支持の欠けや子・ValsTelの別の失敗で代用しない |

この例は、子をtへ消してから束縛する、型列を省略する、負号の結果をtへ戻す、exprAsで子の実型を失う、結果のスロットの移送を飛ばす、型列を再検査しない、という退行を検出する。既存のA3の条件外の層の除去・順・入れ子・開いた範囲・改ざんの例も変更せず既定buildで保持した。

| 申し送り | B4の処置 |
|---|---|
| B3所見1 拒否の切り分け | sortの型列を[int,int]/[int]に保ち子だけをBoolへ変更。形成も同じill-sorted型の局所とValsTelの成功を保って切り分け、07-04へ写した。切り分け不能の注記は不要になった |
| B3所見2 負号の省略形 | 開始版の取りまとめの処置を保持。省略形でもa=tのrawTyEqを再導入しない |
| B3所見3 文脈の監査 | variable・open … in・set_option … in・exportを独立した比較対象に追加し、四形の差を自己検査で検出 |
| B3所見4 算術と負号の実試料 | 精密な実署名を使う加算・減算・一般負号の受理と拒否を、両推論器の案内から全プログラムの受理まで追加 |
| B3所見5 旧省略形 | Hints.operatorTypesを残すと決定。旧・外部・手作りの案内と独立検査済みの旧候補を保つ目的であり、検査の省略ではない。理由を計画第7.2.11節へ記した |
| B2所見6／B3所見6 推論の境界 | 推論器の出力から正しい型列の受理と型列だけの改ざんの拒否を両側に追加 |

### 完了条件Gの検査

以下の`<記録>`は本ディレクトリ、`<checkpoints>`は指定の作業用の出力先である。小さいログは手元の絶対パスをこの表記へ置換した写しである。原出力の大きさ・SHA-256・argv・終了値・計時・資源は[コマンドの証拠](B4-command-evidence.json)に残した。

| G | コマンド・方法 | 出力・根拠 |
|---|---|---|
| G1 既定八ターゲット | cwd=formal、run-command.pyを介したlake build | build-06: `Build completed successfully (2517 jobs).`、終了0・誤り0・sorry警告0、473.683秒。再リンクしたbuild-07も2517 jobs・終了0・2.546秒。[最終の抜粋](B4-final-build-summary.log) |
| G1 作業末 | `scripts/check.sh --level work --base 617a0ede1e8aef6dcea96639d8d59eeb6a7b784f --only formal_build,spec_tally` | [記録](B4-work.log): selected checks passed、終了0・1.530秒。全既定buildと穴の警告の拒否、仕様の被覆の自己検査・集計を実行 |
| G2 穴と新しい公理 | 全formalのrg検索と開始版との比較 | [穴](B4-static-holes-final.log)・[公理宣言](B4-static-axioms-final.log)は命中0・終了1。監査でもsorry/admit 0、新しいaxiom 0 |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/B4-axioms.lean`。続けて`python3 <記録>/audit-axioms.py --source B4-axioms.lean --log B4-axioms.log --report B4-axiom-dependencies.json` | [入力](B4-axioms.lean)・[印刷](B4-axioms.log)・[監査](B4-axioms-audit.log)・[依存](B4-axiom-dependencies.json): 命令1130・結果1130、欠落0。propext・Classical.choice・Quot.soundだけ。sorryAx・許可外の公理0、両方終了0。従来1116対象と、surface_guarantees・checkProgramAccepted_guarantees・PreparedLeaf.raw_entails・raw_sound_at・BuiltinSchema.candidates_sound_atの直接の指定も保持 |
| G3 全言明・全本体 | `python3 <記録>/audit-b4-signatures.py --base 617a0ede1e8aef6dcea96639d8d59eeb6a7b784f --target WORKTREE --report <記録>/B4-signatures.json` | [出力](B4-signatures-audit.log)・[一覧](B4-signatures.json): 既存言明18340件同一、意図した例の差3件、新規11件。既存本体の差は上記八件のみ、追加36・削除0。privateの言明も含む |
| G3 構造 | `python3 <記録>/audit-b4-structure.py --base 617a0ede1e8aef6dcea96639d8d59eeb6a7b784f --target WORKTREE --report <記録>/B4-structure.json` | [出力](B4-structure-audit.log)・[一覧](B4-structure.json): 差は演算子二腕と入口の候補だけ。旧腕四件・aの三候補の計算四件を保持し、新しい腕は両側同一。規則・両checker・AST・脱糖・核・旧/精密署名と実δはファイル全体同一 |
| G3 監査の自己検査 | `python3 <記録>/B4-audit-selftest.py`、基準を上記完全IDとしてaudit-b4-signatures.pyのtarget HEADも実行 | [自己検査](B4-audit-selftest.log)・[HEADの自己比較](B4-head-self-audit.log)が終了0。追加した四形を含む属性・記法・マクロ・宣言本体の差と鮮度の境界を検出。基準と対象を引数で受け取るのでコミット後も再実行可能 |
| G4 写し・申し送り | 01-12の演算子、07-04の推論・例、計画第7.2.11節を更新 | 実際の型列・R・同じ束縛・移送・旧候補と独立検査を写した。01-12の既存text例24ブロックは同一。spec_tally終了0・未記入なし。設計書へ後の予定を足していない |
| G5 例と受理の保持 | 全既定buildの通常のkernelでB_PLAN・a・B1〜B3の全例と新規例を検査 | 上記の両推論・全プログラム、型列改ざん、非値と拒否の切り分けが成功。native_decideを使わない。保存した試料だけで旧受理を代用しない |
| G6 控え・時間・資源 | run-command.pyの40分上限、os.wait4、snapshot-a4.pyの--base | [全計時](B4-command-evidence.json)・[控え](B4-checkpoints.json)。上限超過0、最長473.683秒、最大ru_maxrss=7,088,816,128 bytes（同時実行した全プロセスの合計ではない） |
| G7 保存済み全件 | `python3 <記録>/audit-acceptance.py --base 617a0ede1e8aef6dcea96639d8d59eeb6a7b784f --target WORKTREE --output <記録>/B4-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/B4-acceptance` | [結果](B4-acceptance.json)・[出力](B4-acceptance-audit.log): 鮮度を確認し、total=8・accepted=7・lost_acceptance=0。同じ入力・表・外部証明書・予算のハッシュを保持。終了0・12.657秒 |
| G7 Rへ補完した成功全件 | cwd=formal、BENITOITE_B4_REPLAY_DIRを指定し`lake env lean -M 12288 ../<記録>/B4-replay.lean` | [台本](B4-replay.lean)・[出力](B4-replay.log)・[結果](B4-completed-acceptance.json): total=7・lostAcceptance=0・changedTypes=1。同じ入力・証明書・予算で補完前後の全件が成功。終了0・3.553秒 |
| G8 処理系と交換 | 今回はRustの変更とcheck-formal.sh全体を行わない | 旧名・旧署名・実δは同一。旧出力の全比較はB6、新しい本番の書き出しと全比較はR50へ残す |

基準八入力の一件は従来どおりbatch3の意図した拒否であり、終了2・unsupported exchange field: refsを保った。根拠はVersion.leanのrejectFieldsとtest_batch3_exchange.pyの期待する拒否の二点で、変更していない。開始版の受理入口のソース目録は23ファイルであり、23個の有限入力の成功とは数えない。R補完の再実行はbatch4の一束縛を実際に変え、他六入力に対象はない。任意の全ソースの受理の等価性や、旧Rust出力との全比較の成功をこの結果から主張しない。

B3レビュー所見4のとおり保存済みの交換試料には一般負号が無いため、新規モジュールで実完成表・両推論器・独立checker・全プログラムの入口を通る一般負号と加減算を追加した。ソース上の全受理言明を既定buildで再検査し、保存済み試料の再実行と区別する。

### 所要・ずれと申し送り

開始は2026-11-14 20:21:52 UTC（2026-11-15 05:21:52 JST）である。最初の約15分で、両推論器の本体の型検査と整数の精密な実署名の例を短く試した。生成するrecordのレイアウト、内部フラグを増やした場合分け、旧例のprivateな補助の展開、新規例の有限木の再帰と関数引数を直し、build-06で全既定ターゲットが通った。途中の失敗は実装と例の証明の作成上の誤りであり、規則や信頼条件を変える必要がある反例は出ていない。形成の切り分けの試行は18.754秒・終了0で、同じΓ・子・ValsTelの成功を検査してから既定例へ写した。

全既定build後の鮮度の事前判定は古いsurfaceCheckを検出した。[事前照合](B4-freshness-preflight.json)に記録し、古い実行ファイルとリンクのtraceだけを指定の出力先へ控えて、既定build-07で再リンクしてから試料を実行した。ソースやmtimeを細工せず、.lake全体も消していない。比較対象は1438ファイルであり、実際の比較時刻はB4-acceptance.jsonへ、控えの大きさとSHA-256は[B4-relink-artifacts.json](B4-relink-artifacts.json)へ残した。

主な検査23実行の記録した外側時間の累計は1,158.449秒（19分18.449秒）である。能動時間とbuild・監査の待ちを厳密には分離しておらず、並行した区間を能動時間へ加算しない。200 KBを超える生ログ七件は指定の出力先だけへ置き、B4-command-evidence.jsonに大きさとSHA-256を残した。コマンドの40分上限を超えたものはない。作業末のworkは成功時のlake生出力を保存しないため、直前の同じformalの全既定buildを記録し、workはキャッシュの確認とした。[dry-run](B4-work-dry-run.log)はspec_examplesも選んだが、計画第6.4節に従い既存text例24ブロックの同一性で省略し、formal_buildとspec_tallyを指定した。Rustの全lib・clippy・fmtは追加していない。

控え01は全既定buildの最初の成功後、02は再リンク後、03は作業末の成功後である。全て新規一ファイルを含む同一の52,771 bytes、SHA-256は `a5e9d5df5c7c6e02be1452a8586a1ca39affbd5d79056e410d5d817af970a73b` である。

処理系への申し送りは計画第7.2.11節を実装に合わせて更新した。実際の子の型とRを[l,u]/[l]へ置き、同じ文脈のValsTel・部分型・exprAsを使う。値のスロットだけを構文上の保持条件で閉じ、非値・移せない層は除く。旧省略形は残し、互換候補でも独立検査を省略しない。内部フラグは本番のExchangeの欄へ足さない。精密な別名を選ぶ本番の表への接続、比較の枝・算術の一般の含意・Stop・NaN・範囲の新しい実入口の照合はB5へ、旧出力の全比較はB6へ、R・精密名・署名の本番の書き出しと全比較はR50へ残す。

主な十言明・公理・Builtins.*Assumptions・結論の強さ・宣言的規則・書ける形の制限について、停止条件に当たる変更は必要なかった。新しい設計者の判断が要る点はない。独立レビューとコミットは未実施であり、取りまとめへ渡す。gitの書き込みは行っていない。

最終の証拠照合は2026-11-14 20:57:32 UTC（2026-11-15 05:57:32 JST）、開始から35分40秒である。能動時間は概算25〜35分であり、専用の時計では測定していない。A3の生成器とB3のcheckerをそのまま使えたため、計画の2〜3時間30分を下回った。上端の2倍を超える見込みはなく、途中停止していない。B5〜B6の能動時間の見込みの合計4時間30分〜9時間は据え置く。独立レビュー待ちは今回0であり、そのレビューは未実施である。

[最終照合の台本](B4-final-validate.py)・[出力](B4-final-validation.log)・[結果](B4-final-validation.json)で、言明と信頼条件・全本体と文脈の差・公理・受理と鮮度・ソースのハッシュ・控え・既定import・変更範囲・相対リンク・記録の大きさと絶対パス・未追跡を含む空白を確認した。最後の照合では台本の自己走査の文字列と抜粋の末尾の空行を直し、再照合は終了0となった。この三実行の終了値・計時・生ログの大きさとSHA-256は、B4-command-evidence.jsonのfinalValidationCommandsに主な検査と分けて残した。

計画と記録の追記後にも同じ台本で再照合し、2026-11-14 20:59:42 UTC（2026-11-15 05:59:42 JST）に終了0を確認した。[再照合](B4-final-recheck.json)も全項目OKであり、この時点の外側の所要は37分50秒である。formalの差と控え、公理・言明・受理の監査対象は変わっていない。

## 段 B5

### 基準・結果と変更の範囲

開始版は `78bde0759ac6cf91c18c09c356fdd07d5613b390`（枝m014/r10b-lean）である。`git log -1 --format='%H %D'`で確認し、B4の取り込み82785960dと早期レビュー所見1・2の処置を含む。担当内のGの検査は成功した。追加した例を含む既定の全八ターゲットのbuild-03は終了0・2517 jobs・誤り0件・sorryの警告0件、実行ファイルを再リンクしたbuild-04も終了0である。規則・推論・checkerの計算は変更せず、実入口・実応答の例と旧受理の保持の補題を追加した。

formalの変更は既存四ファイルで、新規モジュールはない。[ソースの一覧](B5-source-fingerprints.json)に大きさとSHA-256、[定義・補題の旧と新](B5-declarations.md)に全追加と本体の差を記録した。主な十言明、公理、Builtins.*Assumptions、宣言的規則、脱糖と核の保証の強さ、書ける形を変える必要はなかった。

| ファイル | 変更の意図 |
|---|---|
| Surface/CheckInfer | inferExpr_operatorLegacy・inferBlock_operatorLegacyを末尾へ追加。relatedで演算子だけを旧計算へ戻した候補が有限化後の独立検査を通れば、通常の入口も検査を通る候補を返す |
| Surface/CheckEntrypoints | 公開のcheckExpr_operatorLegacy・checkBlock_operatorLegacyを追加。同じ予算・外部証明書での旧候補の成功から公開入口の成功を得る。新旧の型の同一性は要求しない |
| Surface/CheckOpenDeclarations | bodyResult_operatorLegacy・expressionBodyResult_operatorLegacyを追加。開いた推論には独立した公開checkExpr/checkBlockがないため、inferBlockExpected→checkBlockAt→bodyResultという本番のブロック／式の本体入口で示す |
| Surface/OperatorInferenceExamples | openedの有限化を空の原子列からinput.formation.atomsへそろえる。末尾へ実完成表・Input.Sound・新旧のopPrim・固定した証明書・真偽の枝・算術・予算・型不一致・NaN・Stopの例を追加 |

### 定義・言明と核の保証の監査

[全言明・本体の監査](B5-signatures.json)は、既存18,354言明をprivate 4,358件を含めて全件同一、変更・削除0件と判定した。追加42件は、旧受理の保持6件、実lookup/δの補助25件、入力のSound 1件、実入口／応答の例10件である。定義本体の既存の差はopened一件だけで、他12,038件は同一、削除0件である。追加59件（試料の定義39件、local attribute 20件）も全件を列挙した。lookup/δの証明済み等式をcbvへ渡す属性は、完成表の全展開を避けるための局所的な計算の設定であり、新しい等式や信頼条件を仮定しない。

[構造の監査](B5-structure.json)は、三つの補題のファイルで既存の計算・証明の全prefixが同一であること、既存の例の差がopenedの原子の表だけであることを確かめた。AST・脱糖・宣言的規則・両checker・開いた推論・核・主な言明・旧/精密の署名と実δ・Exchangeの全読者は、保護したファイル全体で同一である。B_PLAN・a・B1〜B4の既存の受理の全言明を通常のkernelの既定buildで再検査し、保存済み七成功入力だけで代用しない。

**表層の判断を結論に持つ言明について、字面だけを保証の強さの根拠にしない。** B5ではその判断もcheckerの計算も変えず、新しい例はB3のcheckerがB2の一般化した導出の全前提を供給する経路を通る。実際の子の型と同じbindParams、ValsTel、結果の部分型、Annotation、効果の被覆を独立検査し、その導出を扱うdesugar_typed・link_additionsが同じ脱糖と核の型付けを支える。surface_guarantees・checkProgramAccepted_guarantees・linked_mainの整形式・開始・エフェクトの保証は弱めない。追加した受理保持の補題も推論の成功を型付けの根拠へ格上げせず、独立checkerの成功を前提と結論の双方に残す。

### 実入口・実応答の例とレビューの申し送り

例の入力は同じ実 `StandardModel.complete` を使う。operatorSelectはIntegerのgreater/add/subtract/negateとFloat二幅のgreater/lessOrEqualの8組で旧名又は精密名を選ぶ。全66別名の一般の署名・実応答・範囲閉性はB1の証明を保持し、8組の有限例で置き換えない。operatorInput_soundは既存の完成表のlookup・許容と精密行の契約からInput.Soundを証明する。既定の交換のopPrimは変更していない。

| 言明 | 実入口で検査した受理・拒否と理由 |
|---|---|
| integer_true_branch | 精密なx>0の真の枝で0<xを要求する本体を受理し、同じソース・証明書を旧名の表で拒否する。非空の範囲文脈でも受理し、偽の枝から正値を要求する形は拒否 |
| integer_false_branch | Integerの偽の枝からx<=0を、固定した整数の証明書を検査して受理する。旧名では拒否し、非空の範囲文脈でも同じ精密な受理を確認 |
| float_false_branches | Float32/Floatそれぞれの偽の枝からnot greaterを要求する本体をcheckProgramAcceptedが受理し、x<=0への強化は拒否する。旧名ではnot greaterも得られない。zero引数の型は数値等号で0を表し、±0を含む。閉じた側と非空の範囲文脈の双方で照合 |
| integer_arithmetic | x+1>x・x−1<xを固定した有限の外部証明書で受理し、旧名の表では同じ強い結果型を拒否する。負号の等式は自動移送で受理し、旧名では拒否する。x+0>xは拒否する。非空の範囲文脈の加算も受理 |
| budget_boundaries | 同じ1+2について、予算0/2/3はcheckExprがIntegerを返し、プログラムはIntegerで受理・精密型で拒否する。4では精密型を返し、プログラムは基本型・精密型とも受理する。開いた側の予算2/4も確認。0は内部Inputの対照であり、定義の明示proofSteps=0を許す例ではない |
| budget_compatibility | 予算2では通常のinferExprFuel候補の独立検査が失敗する一方、公開推論が旧省略形の案内を持つ互換候補を返す（RV-L-R10b.b 所見2: この互換候補はaの `bindingMode := .ordinary` の候補であり、`operatorRelations=false` の候補ではない）。4では通常候補が成功し、明示型列を返す。同じ予算・証明書で検査し、低予算をunknownの成功へ置き換えない |
| wrong_sort_boundary | 旧/精密のheadが実際に存在し、公開checkExprがrejected/type or certificate check failedを返す。旧候補では両子の検査・両型のAnnotationを成功させ、ValsTelの適合だけを失敗させることを両checkerで固定。全プログラムも新旧・閉じた/開いた側で拒否し、支持・名前の欠けで代用しない |
| float_actual_replies | 実完成表のgreater/lessOrEqualをNaN・+0・−0・+∞・−∞・1と0の組で呼ぶ。両幅・旧/精密の両名で同じ6応答組を照合し、NaNでは両方falseとなる。偽の枝からlessOrEqualへ強められない反例を実δで固定 |
| integer_actual_stop・old_and_precise_programs | MAX+1の精密な正常応答型を持つプログラムを受理し、同じ実δの旧/精密addがIntegerOverflowを返すことを確認。MINのnegateも両名で同じStop。精密な型から停止しないとは結論しない。旧名の基本型、精密名から基本型への忘却、旧名で精密型を要求した拒否も対照 |

整数の一般の含意とBoolの真偽から枝の事実への問い合わせには6個の固定した有限証明書を置いた。Rの導入・層の移送には外部証明書を使わない。試行の解法から得た証明をソース中のデータとして固定し、既存のraw検査で再検査する。新しい自動解法・論理公理・証明の免除はない。証明書のpathは同じ問い合わせ位置の末尾で照合し、精密/旧の対照で同じ証明書を渡す。一般の整数の含意を証明書なしで解けるとの報告ではない。

B4所見1に従う予算試料では、proofStepsとfunctionSteps/methodStepsを同時にそろえた。record更新でproofStepsだけを更新すると、関数欄は元の予算を捕捉したままになり、プログラムの境界試料にならないためである。Inputの本番の定義や予算の会計は変更していない。B1所見6、B2所見6、B4所見1・3・5の対応は上表と新規の保持の補題・openedの修正で完了した。

B4所見4の監査はinclude・omit … in・universeを追加し、文脈のコマンドを直後の宣言のkind・名前・同名出現番号に対応させた。同じ字面のset_option … inを別の宣言の前へ移す変更も検出する。監査JSONの@following_declarationは対応を記録する仮想の末尾であり、Leanのソースへ足した文ではない。[自己検査](B5-audit-selftest.py)・[出力](B5-audit-selftest.log)は、今回の三形とset_option/open/omitの移動、従来の属性・記法・マクロ・本体の変更と鮮度の境界を検出した。字句監査であり、任意のLean構文の意味の等価性を証明する道具とは扱わない。

### 完了条件Gの実行と出力

以下の<記録>は本ディレクトリ、<checkpoints>は指定の大きな出力の保存先を表す。コマンドのcwdは指定がなければ<repo>である。

| 項目 | コマンド・監査 | 出力の行と判定 |
|---|---|---|
| G1 既定build | cwd=formal、run-command.pyを通じて `lake build` | [抜粋](B5-final-build-summary.log): build-03はBuilt OperatorInferenceExamples (175s)、Build completed successfully (2517 jobs)、終了0・178.971秒。build-04は終了0・2.545秒。誤り0・sorryの警告0。最初の補題の成功build-02は終了0・331.221秒 |
| G1 作業末 | `scripts/check.sh --level work --base 78bde0759ac6cf91c18c09c356fdd07d5613b390 --only formal_build,spec_tally` | [出力](B5-work.log): selected checks passed、終了0・1.013秒。全既定buildと穴の警告の拒否、仕様の被覆の自己検査・集計、未記入none |
| G2 穴・新公理 | 全formalのrg検索と開始版との比較 | [穴](B5-static-holes-final.log)・[公理宣言](B5-static-axioms-final.log)は命中0・終了1。全ソースの監査もsorry/admit 0、新しいaxiom 0 |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/B5-axioms.lean`、`python3 <記録>/audit-axioms.py --source B5-axioms.lean --log B5-axioms.log --report B5-axiom-dependencies.json` | [入力](B5-axioms.lean)・[印刷](B5-axioms.log)・[監査](B5-axioms-audit.log)・[依存](B5-axiom-dependencies.json): 命令1148・結果1148、欠落0、許可外0。propext・Classical.choice・Quot.soundだけ。surface_guarantees・checkProgramAccepted_guarantees・PreparedLeaf.raw_entails・raw_sound_at・BuiltinSchema.candidates_sound_atを含む従来全対象と、新規保持の補題・例・Exchange.CheckInput.prepare_agreesを直接指定 |
| G3 言明・本体 | `python3 <記録>/audit-b5-signatures.py --base 78bde0759ac6cf91c18c09c356fdd07d5613b390 --target WORKTREE --report <記録>/B5-signatures.json` | [出力](B5-signatures-audit.log)・[全件](B5-signatures.json): 既存18354言明同一、差0、追加42。既存本体の差1・追加59・削除0。全差をB5-declarations.mdで意図した変更として確認 |
| G3 構造 | `python3 <記録>/audit-b5-structure.py --base 78bde0759ac6cf91c18c09c356fdd07d5613b390 --target WORKTREE --report <記録>/B5-structure.json` | [出力](B5-structure-audit.log)・[全件](B5-structure.json): 既存の計算の全prefixと保護したファイル全体を保持。01-12の既存text例24ブロック同一 |
| G3 台本の自己検査 | `python3 <記録>/B5-audit-selftest.py`、audit-b5-signatures.pyのtarget HEADによる自己比較 | [自己検査](B5-audit-selftest.log)・[HEAD比較](B5-head-self-audit.log): 終了0。基準・対象を引数で受け取り、コミット後のHEADにも再実行できる |
| G4 写し・申し送り | 01-12の演算子、07-04の実入口・保持の補題、計画第7.2.12節の接続表 | 真偽・NaN・Stop・実opPrimと旧名の区別、予算と独立検査を現行のLeanに合わせて記載。設計書へ後の予定は足さない |
| G5 例と旧受理 | 全既定buildでB_PLAN・a・B1〜B4の既存例と今回の全例を通常のkernelで再検査 | 受理・拒否の上表、閉じた/開いた実入口、予算の互換候補が全て成功。native_decideを追加していない |
| G6 控え・時間・資源 | run-command.pyとsnapshot-a4.pyの--base、全成功buildの差をB5-01〜04.patchへ控える | [計時](B5-command-evidence.json)・[控え](B5-checkpoints.json)。全patchは新しいformalファイルがないことも確認。40分を超えるLeanコマンドは確認されていない。中断時の一試行の計時の制約は次節へ記載 |
| G7 保存済み全件 | `python3 <記録>/audit-acceptance.py --base 78bde0759ac6cf91c18c09c356fdd07d5613b390 --target WORKTREE --output <記録>/B5-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/B5-acceptance` | [結果](B5-acceptance.json)・[出力](B5-acceptance-audit.log): total=8・accepted=7・lost_acceptance=0。終了0・12.668秒。同じ入力・表・外部証明書・予算のハッシュとバイナリの鮮度を確認 |
| G7 R補完した成功全件 | cwd=formal、BENITOITE_B5_REPLAY_DIRを指定し `lake env lean -M 12288 ../<記録>/B5-replay.lean` | [台本](B5-replay.lean)・[出力](B5-replay.log)・[結果](B5-completed-acceptance.json): total=7・lostAcceptance=0・changedTypes=1。終了0・3.545秒。補完前後で同じ外部証明書・予算を使う |
| G8 交換の併存 | 旧読者・旧名・旧署名・実δ・既定opPrimの全ソース同一とprepare_agrees、上記の旧交換全試料の再実行 | 完成表の未参照の精密な別名が旧参照閉包を変えない。Rustは変更せず、check-formal.sh全体の成功とは数えない |

保存済み一入力は、従来からのbatch3の意図した拒否であり、終了2・unsupported exchange field: refsを保持した。根拠はVersion.leanのrejectFieldsとtest_batch3_exchange.pyの期待する拒否の二点である。R補完した再実行はbatch4の一束縛を実際に変え、他六入力には対象がない。開始版の受理入口のソース目録23ファイルと有限の試料8入力を混同しない。任意の全ソースの受理の等価性や、旧Rust出力の全比較の成功をこの再実行から結論しない。

### 所要・ずれと申し送り

開始は2026-11-14 21:12:50 UTC（2026-11-15 06:12:50 JST）である。最初の短い試行では閉じた公開入口の保持の補題が型検査を通り、開いた側は実際のbodyResultへの接続へ合わせた。新規のrecord更新のレイアウト、ソース位置の問い合わせの末尾、関数欄まで含む予算の設定を試行で直した。例の一般の整数の含意は外部証明書を固定する方針どおりで、推論に新しい解法を足していない。反例抽出用の試行でSomeの証明書や実際の予算別の結果を表示するため意図的に不一致にした検査と、Gの成功を全計時で区別する。単なるコマンドのパスの誤記による二失敗も記録から除外していない。

Floatのδについて任意の値列のまま完成表をcbvで全展開する試行は、約6分46秒で中断した。親の終了130の後にlake/Leanが残り、手元のシグナルは実行環境にOperation not permittedで拒否された。ユーザーへ端末からの停止を依頼し、22:45:56 UTCには残った二プロセスがないことをlsofで確認した。生ログには4件のheartbeat上限の誤りが残ったが、親から回収できなかったため、プロセスの終了状態・正確な時刻・RSSは未確認である。ログ作成22:16:53.919849 UTCから終了確認までは最大29分3秒であり、40分超過とは扱わない。計時の末尾が無い一件を成功や0秒で集計していない。

この中断の問題に対し、run-command.pyがSIGINT/SIGTERMを子のプロセス群へ転送し、回収して計時の末尾を残すよう修正した。[実プロセスの自己検査](B5-command-selftest.py)・[再実行](B5-command-selftest-02.log)で、中断時の終了130と、1秒上限で子を回収する終了124を確認した。初回の再実行では前回のログを開始済みと誤認した試験自身の競合があり、開始前にそのログを除いて再検査を成功させた。Floatの本体の証明は既存のcomplete_deltaからδを取り出し、有限の具体的なビットの応答を計算する形で終了0となった。任意の実入力の応答の保証は変更していないB1の一般の証明を使う。

受理監査の前に、[鮮度の事前照合](B5-freshness-preflight.json)が古いsurfaceCheckを検出した。旧実行ファイルとリンクtraceだけを指定の出力先へ控え、既定build-04で再リンクしてから全件を実行した。[控えの大きさとSHA-256](B5-relink-artifacts.json)を残し、ソースとmtimeを細工せず、.lake全体を消していない。作業末のworkのdry-runはspec_examplesも選んだが、[dry-run](B5-work-dry-run.log)と計画第6.4節に従い既存text例24ブロックの同一性で省略した。Rustの全lib・clippy・fmtは追加していない。

計時のある37実行の外側時間の累計は1,437.521秒（23分57.521秒）で、中断後の回収を測れなかった一試行は別欄で扱う。記録した最長の単一コマンドは331.221秒、最大ru_maxrssは8,236,384,256 bytesである。後者はコマンドの子の最大使用量で、同時に動くRust等も含む機械全体の合計ではない。200 KBを超える生ログ六件は指定の出力先だけへ置き、B5-command-evidence.jsonに大きさとSHA-256を残した。

控え01は保持の補題とopenedの最初の成功後、02は全例を含むbuild-03の成功後、03は再リンク後、04は作業末の成功後である。02〜04は同じ45,956 bytes、SHA-256はB5-checkpoints.jsonのとおりであり、01と最終版を区別する。

処理系への申し送りは計画第7.2.9〜12節、特に今回の.30への接続表を正とする。66組の内部名・署名・実δをそろえ、実際の子の型とR・同じ束縛のValsTel・結果の移送・真偽の枝・Floatの否定とNaN・Stopを同じ意味で写す。R50までの既定opPrimは旧名を選ぶので、精密な試料の受理がそのまま本番へ広がったとは扱わない。予算によるLeanの候補選択をRustへ写さず、構文判定と.39の差の記録を保つ。B6の旧Rust出力のcheck-formal.sh全比較、独立レビューと設計者の受け入れ、R50の本番の書き出しの切り替えと全比較は未実施である。

停止条件に当たる変更、新しい設計者判断が要る点はない。gitの書き込みとコミットは行っていない。

[最終照合の台本](B5-final-validate.py)・[結果](B5-final-validation.json)で、言明と信頼条件・全本体の差・公理・受理と鮮度・ソースのハッシュ・控え・既定import・変更範囲・相対リンク・記録の大きさと絶対パス・未追跡を含む空白を確認し、2026-11-14 22:55:16 UTC（2026-11-15 07:55:16 JST）に終了0となった。この時点の外側の所要は1時間42分26秒である。能動時間は概算1〜1時間40分であり、専用の時計では測定していない。文書・例・監査をbuildと並行し、中断後の子の待ちを能動時間へ足していない。計画の3〜6時間を下回り、上端の2倍を超える見込みはなかった。独立レビュー待ちは今回0であり、そのレビューは未実施である。B6の見込み1時間30分〜3時間は据え置く。

記録の追記後にも同じ台本で再照合する。最終の再照合の時刻・外側の所要は[B5-final-recheck.json](B5-final-recheck.json)、出力は[B5-final-validation.log](B5-final-validation.log)へ残す。formalのソース・控え・公理・言明・受理の監査対象は変わっていない。

## 段 B6

### 基準・結果と未完了の範囲

開始版は `f5e4d25c221c827a027da09119278c3134962920`（枝m014/r10b-lean）であり、`git log -1 --format='%H %D'`で確認した。B5の取り込み `ddda654c4aedd0e1577818eb24dbe2086cda2477` と、型検査内部の.18までを含むsan_benitoの `b852b1e1ee3deebf10122d7e7d09f753d4a5f829` を両親とする。取り込みの間でformalに差がないことも確認した。B5の早期レビューは取りまとめの判断で省略し、b全体の独立レビューに含める。

**B6は未完了であり、bの受け入れ済みの引渡しには至っていない。** Leanの既定build・公理・言明・規則の監査と、保存試料の受理保持は成功したが、G8の全比較がRustの書き出しで停止した。主な十言明・公理・Builtins.*Assumptions・結論・宣言的規則・書ける形を変える必要は見つかっていない。この停止はLeanの未証明目標によるものではなく、現在のRustの関係状態で全比較の成功を得られなかったためである。

B6ではformalの定義・証明・importは変更していない。旧と新の言明・本体は全件同一で、追加も0件である。追加したのは改造内の再現・監査の台本と記録、.30への対応の確認、01-12・07-04の写しである。Rustの本番のコードとテストは変更していない。

### 全比較の短い試行・ディスクと実行結果

最初の `df -h /` は空き39 GiBだった。[初回](B6-disk-before.log)と[B6-start.json](B6-start.json)へ記録した。短い試行は、Leanの全既定buildが終了0・1.533秒、Rustの `cargo test --test coverage_export --no-run` が終了0・64.433秒だった。署名と実受理の対照は0.506秒で成功し、旧入力・旧addを受理し、参照する精密名の旧署名だけを拒否した。入力と結果は[B6-exchange-controls.json](B6-exchange-controls.json)へ固定した。後の補完した五例の実行は0.503秒で成功している。

全比較は前の改造の約10分という依頼文の参考値と、上記の現在版の試行から10〜30分と見積もった。過去の約10分を現在版の実測とは扱わない。Rustの残りのリンク、全書き出し、全件の表層検査と区間/VM比較の増分を見込み、40分を超える見込みはこの時点ではなかった。[実行直前](B6-disk-before-full.log)の空きは35 GiB（37,847,040,000 bytes）で、25 GB以上を確認してから実行した。[見込みと根拠](B6-preflight.json)は実行前に保存した。

repo根で40分上限のrun-command.pyを通し、`scripts/check-formal.sh` 全体を一度実行した。出力先にはtarget/desugar-diff/B6・target/coverage-diff/B6・target/interval-diff/B6を指定し、前の実行の報告と混ぜていない。結果は**終了101・116.091秒**で、Rust exportの `export_desugar_corpus` が `rvar outside signature/rkinds` で停止した。Rust検査ターゲットは50件成功・1件失敗・4件フィルタである。フィルタはスクリプト既定の区間専用書き出し四件で、今回新たに除外したものではない。

各入口の結果・未到達の一覧は[B6-full-comparison.json](B6-full-comparison.json)、出力の抜粋は[B6-full-comparison-summary.log](B6-full-comparison-summary.log)へ記録した。通常網羅性10,020件とview付き10,028件は全件一致、不一致・燃料切れ0で、width・named・extensible・try・batch2/3/4・rangeの独立交換も成功した。しかし全件のdesugarDiff・builtinCheck・coverageProgramDiff・surfaceCheck・surfaceCheckAll、区間のRust書き出しと比較・VM、最後の六入口とmanifestの照合は未到達である。独立交換の成功を全件の成功へ読み替えない。

実行直後の空きは35 GiB、実CLIの型検査のdevビルドなどの調査後は33 GiBであり、[実行後](B6-disk-after-full.log)・[調査後](B6-disk-after-investigation.log)へ保存した。ディスク条件と40分上限による停止はない。全比較は途中で停止しているので、116.091秒を成功した全比較の所要や、当初の見込みの精度の根拠にしない。

### 再現した失敗と申し送り

失敗入力は `crates/benitoite/testdata/eval/range-selection-waits.bnt` であり、範囲パラメータ付きの `size[range R: path](p: Scope.PathIn[R])` を含む。[ソースの控え](B6-failing-source.bnt)と[実CLIのcheck](B6-source-check.log)を残した。checkは終了0・43.014秒（devビルドを含む）である。全件のRust書き出しだけを同じ入力順のまま再実行すると、27.276秒・終了101で同じassertに達した。[スタック付きの再現](B6-export-repro.log)を保存した。

スタックはexchange.rsのinterval_definitions（引数型の変換2880行）→Surface::tyのopaqueの範囲番号（855行）→scope.rsのscope_export::index（74行）である。interval_definitionsはSurface::newのrange_bound=Noneを設定し直さずに署名の引数型を変換する。indexは範囲変数に対し有効なSome(bound)を要求するため、範囲変数を持つ署名がここで停止する。127入力を書き出した後、次の当該入力を区間材料へ変換する段で止まっている。入力自体はR10a.29a由来なので、今回の.15〜.18やLeanのbが原因を新たに導入したと断定しない。

[B6-exchange-failure.md](B6-exchange-failure.md)へ、各入口、再現コマンド、原因、修正の担当、再開の条件をまとめた。Rustの書き出しは許された書き込み範囲の外なので適用していない。元の署名と本体の範囲文脈を現在の交換の契約へそろえる必要がある。範囲をTopへ変える、当該入力を除外する、比較を省く、未束縛の範囲変数を単に許す方法で解消したとは扱わない。交換の版・書ける形・信頼条件の変更が必要なら、その時点で設計者へ戻す。

大きな生ログ二件と全比較の部分出力は、指定の大きな出力の保存先だけへ置いた。全比較の生ログは1,510,424 bytesで、SHA-256は[B6-command-evidence.json](B6-command-evidence.json)を正とする。三つの部分出力先の控えはB6-partial-full-output.tar.gz、4,098,281 bytes、SHA-256 `37509fa2e114c0b07ba74de8532465d1b8141a01a0e7e5de7c9766fbecdac438` である。部分出力を完成したmanifestとは扱わない。

### 完了条件Gの実行と出力

以下の<記録>は本ディレクトリ、<checkpoints>は指定の大きな出力の保存先を表す。cwdは指定がなければrepo根である。表のG8の未達を、他の検査の成功で代用しない。

| 項目 | コマンド・監査 | 出力の行と判定 |
|---|---|---|
| G1 既定build | cwd=formal、run-command.pyを通じて `lake build`。全比較も先頭で同じ全既定buildを実行 | [抜粋](B6-final-build-summary.log): Build completed successfully (2517 jobs)、終了0・1.533秒、誤り0・sorryの警告0。八ターゲットの既存の生成物を再利用 |
| G1 作業末 | `scripts/check.sh --level work --base f5e4d25c221c827a027da09119278c3134962920 --only formal_build,spec_tally` | [出力](B6-work.log): selected checks passed、終了0・1.525秒。全既定buildと穴の警告の拒否、仕様の被覆の自己検査と集計、未記入none |
| G2 穴・新公理 | 全formalのrg検索と開始版との比較 | [穴](B6-static-holes-final.log)・[公理宣言](B6-static-axioms-final.log): 命中0・終了1。監査もsorry/admit 0、新しいaxiom 0 |
| G2 公理依存 | cwd=formal、`lake env lean -M 12288 ../<記録>/B6-axioms.lean`、`audit-axioms.py --source B6-axioms.lean --log B6-axioms.log --report B6-axiom-dependencies.json` | [入力](B6-axioms.lean)・[印刷](B6-axioms.log)・[監査](B6-axioms-audit.log)・[依存](B6-axiom-dependencies.json): 命令1148・結果1148、欠落0。propext・Classical.choice・Quot.soundだけ。両コマンド終了0。従来の直接指定とbの全追加対象を保持 |
| G3 B6の全言明・本体 | `audit-b6-signatures.py --base f5e4d25c221c827a027da09119278c3134962920 --target WORKTREE --report <記録>/B6-signatures.json` | [出力](B6-signatures-audit.log)・[全件](B6-signatures.json): 既存18,396言明（private 4,383件）同一、変更・追加0。全既存の定義本体も同一、変更・追加0 |
| G3 三基準の十言明と信頼条件 | `audit-b6-main-baselines.py` の--baseへB_PLAN・B1開始版・B6開始版、--target WORKTREEを指定 | [台本](audit-b6-main-baselines.py)・[出力](B6-main-baselines.log)・[結果](B6-main-baselines.json): 展開先を含む18ファイルが三基準のそれぞれからファイル全体で一致 |
| G3 b全体の言明・本体 | `audit-b6-signatures.py --base e3bf81110aedd8634f6fea71429ee57a35012865 --target WORKTREE --scope b --details <checkpoints>/B6-b-signatures-full.json --report <記録>/B6-b-signatures.json` | [出力](B6-b-signatures-audit.log)・[一覧](B6-b-signatures.json): 既存18,206言明同一、意図した補助二言明の一般化、新規188。既存本体の差18・新規185・削除0。全差を[B6-b-declarations.md](B6-b-declarations.md)で確認。全本体の生の差276,178 bytesは大きさとSHA-256を一覧のdetailsへ記録 |
| G3 b全体の規則・旧表・核 | `audit-b6-structure.py --base e3bf81110aedd8634f6fea71429ee57a35012865 --target WORKTREE --report <記録>/B6-b-structure.json` | [出力](B6-b-structure-audit.log)・[結果](B6-b-structure.json): 四構成子だけの差、allowed/typeArgsはコメント以外同一。旧392行の名前・署名・providerを全件保持、66別名を追加。核・脱糖・信頼条件・Exchangeの全読者は保護したファイル全体で同一 |
| G3 再実行 | audit-b6-signatures.pyの--target HEADで現在の開始版との自己比較 | [出力](B6-head-self-audit.log)・[結果](B6-head-self-audit.json): 終了0・変更0。基準と対象を引数で渡し、コミット後も再実行可能。文脈のinclude/omit/universeと宣言間の移動もB5の監査器を継承 |
| G4 写し・申し送り | 01-12の演算子、07-04の表層・交換、計画第7.2.9〜12節を照合 | 四構成子の一般化と核の保証、精密名の標準署名の照合を現行のLeanへ合わせた。既存text例24ブロック同一。計画には全比較の失敗と再開条件を記し、設計書へ後の予定は足さない |
| G5 新旧の例 | 既定buildでB_PLAN・a・B1〜B5の全既存例・言明を検査。B6-exchange-controls.pyで公開surfaceCheckを実行 | [台本](B6-exchange-controls.py)・[最終出力](B6-exchange-controls-final.log)・[結果](B6-exchange-controls.json): 旧fixture・旧add・旧subtractのlocal・旧negateのlocalを受理し、精密名の旧署名だけを意図した準備エラーで拒否。新しい本番の差し込み口はない |
| G6 控え・時間・資源 | run-command.pyの40分上限とsnapshot-a4.pyの--base | [全計時](B6-command-evidence.json)・[控え](B6-checkpoints.json): タイムアウト0、最長116.091秒、記録した最大ru_maxrss 3,973,365,760 bytes。B6のformalの控え01〜03は差がない0 bytes。b全体の336,661 bytesの控えを別に保存 |
| G7 保存済み全件 | `audit-acceptance.py --base f5e4d25c221c827a027da09119278c3134962920 --target WORKTREE --output <記録>/B6-acceptance.json --baseline <記録>/baseline-acceptance.json --raw-dir <checkpoints>/B6-acceptance` | [出力](B6-acceptance-audit.log)・[結果](B6-acceptance.json): total=8・accepted=7・lost_acceptance=0、終了0。入力・外部証明書・予算のハッシュとバイナリ鮮度を保持 |
| G7 R補完した成功全件 | cwd=formal、BENITOITE_B6_REPLAY_DIRを指定し `lake env lean -M 12288 ../<記録>/B6-replay.lean` | [台本](B6-replay.lean)・[出力](B6-replay.log)・[結果](B6-completed-acceptance.json): total=7・lostAcceptance=0・changedTypes=1、終了0・3.553秒。同じ証明書と予算で全件成功 |
| G8 旧Rust出力との全比較 | repo根で `scripts/check-formal.sh` 全体 | [結果](B6-full-comparison.json): **未達**。Rustのexport_desugar_corpusで終了101・116.091秒。未到達の入口と再現は上記。全比較の成功として引用しない |

基準八入力のうちbatch3の一入力は従来からの意図した拒否であり、Version.leanのrejectFieldsとtest_batch3_exchange.pyの期待を根拠に、終了2・unsupported exchange field: refsを保持した。R補完した成功全件はbatch4の一束縛を実際に変え、他六入力には対象がない。受理入口のソース目録23ファイルを23個の有限試料の成功とは数えない。保存済み試料の成功と、今回のRustの全件書き出しの失敗を区別する。

### 所要・ずれ・再開の条件

開始は2026-11-14 22:59:29 UTC（2026-11-15 07:59:29 JST）である。既存のLeanの生成物を再利用でき、Rustの初回コンパイルも短い試行で終わった。全比較の所要を支配する全件の検査に入る前にRustの書き出しが停止したため、B6の成功時の時間は未測定である。計画の能動時間1時間30分〜3時間の上端の2倍を超える見込みはなかったが、今回はG8を閉じられていないので、成功して計画を下回ったとの評価はしない。

現在の21実行の計時の累計は446.434秒である。最大常駐量は各コマンドの子の最大値で、同じ機械の全プロセスの同時使用量ではない。ソース・台本・監査の作成とbuildを並行したため、計時の累計を能動時間へ単純に足し引きしない。担当内の独立レビュー待ちは0であり、レビュー・処置・設計者の受け入れは取りまとめへ残す。

途中の試行では、監査の保護対象へBasic.leanのコメントだけの変更を含めて失敗したため、コードの同一性を別の構造監査で確認する形へ直した。旧の一般負号の対照を加えた台本の括弧の誤りも修正し、最終の五例は成功した。これらをLeanの規則や信頼条件の反例とは扱わない。Rustの書き出しの失敗は再現し、解消していない。終了101を期待した拒否の成功へ数え直していない。

Rustの担当が書き出しを修正した後、その関係状態と空き・見込みを改めて確認して全比較を再実行する必要がある。今回の.30の対応表は契約の参照として渡せるが、bの受け入れ済みという前提には使えない。新しいLeanの設計判断を求める点はなく、Rustの修正の範囲を取りまとめへ戻す。gitの書き込みとコミットは行っていない。

[最終照合の台本](B6-final-validate.py)・[結果](B6-final-validation.json)は2026-11-14 23:27:29 UTC（2026-11-15 08:27:29 JST）に終了0となった。この時点の外側の所要は28分00秒で、能動時間は概算20〜30分、専用の時計では測定していない。照合が成功したのは証拠の整合であり、JSONにもG8未達・B6未完了・b受け入れ待ちを明記した。最初の照合は関数の範囲パラメータの記法をMarkdownのリンクと誤認したため、コードを除いてリンクを読むよう台本を修正して再検査した。記録の追記後にも同じ台本で再照合し、その時刻・外側の所要を[B6-final-recheck.json](B6-final-recheck.json)、出力を[B6-final-validation.log](B6-final-validation.log)へ残す。formal・Rustのソースと公理・言明・受理の監査対象は変わっていない。

## b の全体

### 主な十言明・公理・信頼条件

b全体の基準はB1開始版 `e3bf81110aedd8634f6fea71429ee57a35012865` とし、計画基準B_PLAN `d9b7f1b47408de9facacb717a011ca811650aef9`、B6開始版からも直接照合した。主な十言明とその展開先・信頼条件を含む18ファイルは、三基準のそれぞれからファイル全体で同一である。MainStatements・ProgramGuarantees・CheckedUnder・Input.Sound・DefSupport/ImplSupport・BuiltinsのAssumptionsを別名や別の構造体へ移して字面を保つ変更もない。全formalのsorry/admit 0、新しいaxiom 0、公理監査1,148対象にsorryAxや許可外の依存はない。

B1〜B5で変更したformalは45ファイル（うち新規9）で、[全ソースの大きさとSHA-256](B6-b-source-fingerprints.json)を保存した。B6では定義・証明を追加せず、この同じソースを既定buildと監査で確認した。既存18,206言明が同一、差二件は性質1の開いたbinary_core/neg_coreの一般化、新規188言明である。既存の定義の本体の差18件と新規185件を[B6-b-declarations.md](B6-b-declarations.md)と監査JSONへ全件列挙した。核・脱糖・主な言明・信頼条件の変更はない。

### 宣言的規則の四構成子と核の保証

宣言的な判断を変えたのは、B2のRules.HasTypeQとOpenSurface.HasTypeQのE_Binary・E_Negの四構成子だけである。他の構成子と判断の型はコードを直接比較して同一だった。Operator.allowedとtypeArgsもコメント以外は同一である。四構成子の旧と新はB6-b-structure.jsonへ保存した。

E_Binaryは選択に使うtと実際の子l・uを分け、同じbindParams Γ [l,u]でValsTel・結果の部分型・効果の被覆を要求する。E_Negも子lと結果aを分け、tとaのAnnotationを保つ。核へ渡す項は同じ二つ又は一つの束縛とprimitive応用である。性質1の閉じた証明とOpenSurfaceのbinary_core/neg_coreは、実際の子の型の導出を同じ型のsequenceへ組み合わせ、既存のdirect_sequence_coreを使う。範囲を開いた側でも同じ範囲具体化を通す。旧導出は両判断のbinary_legacy/neg_legacyで新規則の系となる。

表層の判断を結論に持つcheckerの健全性の言明について、字面だけを保持の根拠にしない。B3のbinary_step/neg_stepは、案内の実型列・形成・子・同じ文脈のValsTel・部分型と効果から四構成子の全前提を供給する。その判断全体を扱うdesugar_typedとlink_additionsが、同じ脱糖と核の型付けを支えるため、surface_guarantees・checkProgramAccepted_guarantees・linked_mainの整形式・開始・エフェクトの保証を弱めない。B4の内部フラグやB5の固定した外部証明書も、独立checkerの検査を省略する信頼条件にはしない。

### 処理系.30への対応と残る条件

.30が写す契約は計画第7.2.9〜7.2.12節を正とし、B6で実装と照合した。対応は次のとおりである。

| 節 | .30が写すLeanの名前と形 |
|---|---|
| 7.2.9 精密な66行 | StandardOperatorPrecision.Entry.signature/result/delta、complete_lookup・complete_delta。比較48・add/subtract 14・negate 4の別名、同じ旧δ。旧392行を保持。内部のOPERATORS・署名・δの接続を同じ66組でそろえる |
| 7.2.10 宣言的な規則 | 実子l/uと選択のt、bindParams、ValsTel、結果rと外側のaのずらし、効果の被覆。負号のt/aのAnnotationを残す。核の項と評価順を変えない |
| 7.2.11 案内・両checker・両推論器 | typeLists=[[l,u]]/[[l]]、types=[r]。Hints.operatorTypesは旧の省略形だけを補完。値のRと同じ文脈のexprAs、CheckOuterValuesの構文上の保持条件と自動の有限証拠、非値・移せない層の除去。互換の候補も同じ予算・外部証明書で独立検査する |
| 7.2.12 実入口と境界 | 真偽の枝・一般の整数の含意・Float二幅のNaN・正常結果とStop、旧/精密の表の対照。予算2/3と4の候補の違いをRustの構文判定へそのまま写さない。旧受理を保ち、処理系の狭い差は.39へ記録する |

B1レビュー所見7の精密名の偽の名乗りは、B6の実surfaceCheckで標準署名との不一致により拒否した。B3レビュー所見4の不足は、固定八試料とB5の精密な例に加え、旧名の一般負号と減算を同じ公開入口で受理する対照を補った。全比較の途中の最初の127入力にも一般負号1・加算100・減算9の出現があったが、Leanの全件受理の結果には数えない。B4レビュー所見1の全比較で互換候補を経た試料の有無は、今回の出力からは未確認である。B5の低予算の証明を全比較の件数へ混ぜない。

旧名と精密な別名のLeanでの併存・旧の固定試料の受理は確認したが、現在のRustの全件書き出しとのG8は未達である。したがってb全体を完了・受け入れ済みとしない。取りまとめによるRustの書き出しの修正、全比較の再実行、B5も含む独立レビュー・処置・設計者の受け入れが残る。本番のR・閉じた型・精密名・署名の書き出しと全比較は、従来の決定どおりR50の担当へ申し送る。01-12・07-04は現行のLeanの定義と保証を書き、後の予定と未達の検査は本記録と計画へ置いた。

独立レビュー（[RV-L-R10b.b](../../reviews/RV-L-R10b.b.md)）の所見4の処置として記す。旧受理の保持の補題の前提は、現行のコードの中の `operatorRelations=false` の候補の成功である。その候補の計算がB4の開始版の計算と同じであることは、構造の監査（ソースの同一性）が支えるもので、Leanの定理ではない。

## b の受け入れ

2026-11-15、設計者が b を受け入れた（取りまとめの推す案）。取りまとめが san_benito へ取り込んだ。独立レビューは [RV-L-R10b.b](../../reviews/RV-L-R10b.b.md) である（Opus、条件付き可、健全性の問題なし）。条件の処置は、同じ記録の「処置」の節にある。

完了条件 G8（旧の Rust の出力との `scripts/check-formal.sh` の全比較）は未達のままである。

- B6 の実行は、Rust の書き出しの試験 `export_desugar_corpus` で止まった。原因は R10a.29a からある書き出しの不具合である（[B6-exchange-failure.md](B6-exchange-failure.md)）。
- 全比較を走らせる時期は、設計者が別に指示する（2026-11-15 の設計者の指示）。
- 全比較が通るまで、b の G8 を閉じたと扱わない。
- 処理系の .30 を取り込む前の条件にするかどうかも、その指示に従う。
