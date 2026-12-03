# R30 Lean L1: At の必須の判定の設計

## 1. 範囲と結論

2026-11-18。開始版は `cac463e413be3486af8a4c022995ed94ce416cfd`、対象ブランチは `m014/r30-lean` である。本書は設計案であり、実装済みの仕様ではない。実装の依頼と取りまとめの了承を受けるまで、Lean のコードを書かない。この段で変更するのは本書だけである。git の書き込み、ネットワーク、Lean・Rust のビルドと試験は行っていない。

At 専用の事実に、呼び出しの出現と、型の制約で確定した **`RangeIx`** を保持する案を推す。既存の `Scope.Inference` の `Range`・`Bound`・`ScopeRule` を一括して一般化しない。At の成功から得た同じ局所の値だけを射影・明示拡大へ接続し、固定の式の被覆には `RangeExpr.Covers`、範囲変数には全適格具体化での被覆を使う。σ は静的な判定へ渡さない。

受理対象の台帳は、三つの型検査表の **85受理入力** とする。既存動作を保つ10受理入力と55拒否入力を対照にする。追加で統合試験の15完全名と、IO・保持値の試験を対応付ける。今回、現在の受理形を「Lean も断る」側へ移す提案はない。一般の関数引数の選択を広げる TODO-341 は扱わない。

ただし、必須の規則表を足すだけでは実入口を通らない。`Scope.checkPathInAt` は現在の `ScopeSignatures.entries` に無く、`PublicNames.checkPathInAt` は核の計算を作る関数である。実入口の通常の呼び出しとして型検査するため、**標準表へ At の署名と応答を一行追加する案**を第3.5節に示す。これは依頼の停止条件「標準表の変更」に当たる。設計者には、この追加まで L1 の実装範囲に含めるかの判断を求める。了承前に実装へ進まない。

以下、`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`src/` と `tests/` は `<repo>/crates/benitoite/` の各ディレクトリを指す。新規の定義・定理名は実装案の名前である。

## 2. 写す対象と対照

### 2.1 件数と出どころ

現在のコードを正とし、過去の結果の表の件数をそのまま使わない。特に `.17b` の60入力は `.17d` 後には156入力になっている。[units.md](../units.md) の R30.14・.17a〜.17d、[detail.md](../detail.md) の第3.3節・J-R30-8、[signatures.md](../signatures.md) の第7・10節、各単位の `results.md`、[群Bレビュー](../../reviews/RV-R30.B.md) の所見2〜4・N1/N2と[群Cレビュー](../../reviews/RV-R30.C.md) の所見1を照合した。群Bの結果にある「核で型が付くので実入口も受理する」という説明は採用しない。

| 台帳 | 試験の完全名（lib の Rust モジュール名を含む） | 現在の At 入力数 | 内訳 |
|---|---|---:|---|
| A | `typeck::scoped_calls_tests::at_value_projected_inside_expression` | 130 | 5入力種 × 26行。移植対象75受理、既存動作10受理、拒否45 |
| B | `typeck::scoped_calls_tests::at_projection_and_widening_preserve_provenance_and_base` | 8 | 移植対象4受理、拒否4 |
| C | `typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening` | 12 | 6行 × 2文脈。移植対象6受理、拒否6 |
| 合計 | 上の三完全名 | 150 | 移植対象85、既存動作10、拒否55 |

A の旧 `checkPathIn` の26入力はこの150入力に数えず、旧六規則を保つ対照にする。85は試験関数の数でも、VM モードごとの実行回数でもない。A・B・C の重なる形も入力として数える。

### 2.2 添字を確定する規則

| 種類 | A の入力種名／ほかの試験 | 添字の決定と根拠 |
|---|---|---|
| 絶対形 | `At absolute literal` | 直接のリテラル `/data/a` を `at_literal` で解析し、その固定添字を選ぶ |
| 絶対形 | `At absolute expected` | 動的な `pattern` と束縛の `Result[PathIn["/data/a"], …]` の期待から `resolve_at` が選ぶ |
| 起点付き | `At based literal` | リテラル `{root}/data/a` の解析結果を保つ。裸の `data/**` も root の式になる |
| 起点付き | `At based expected` | 動的な pattern と起点付きの期待から選ぶ。起点を絶対パスへ変換しない |
| secrets | `At secrets literal` | リテラル `{secrets}` を `.fixed .secrets` にする。複数の絶対原子へ静的展開しない |
| 範囲変数 | C の `parameter` | 関数の R を `.rvar 0` として保持する |
| 節の剛な範囲変数 | C の `rigid clause` | 節の witness と `expectChecked` の引数の制約で At の添字を決める。節の witness 自体を成功の由来にはしない |

根拠は `src/typeck/scoped_calls.rs` の `at_literal`・`resolve_at` と `src/typeck/scope/accept.rs` の `select_index`・`arg_index` である。`resolve_selected` は At の選択を先に解き、その後で射影・拡大の要求を読む。`fixed_index` は閉じた `RangeExpr` を得るための補助であり、範囲変数の成功値の判定へ戻さない。

補助の完全名 `typeck::scoped_calls_tests::at_literal_pattern_selects_based_index`、`at_dynamic_pattern_uses_expected_index`、`at_dynamic_pattern_without_expectation_is_top` は同じモジュールにある。前二者は裸の pattern・cwd・secrets、束縛／return／引数位置の期待、範囲パラメータを検査する。後者は期待が無い動的 pattern を Top にする。これらは成功値の射影の85入力に重ねて数えない。

### 2.3 A の式内の受理形（各行を5添字入力で検査）

この表の全行の完全名は `typeck::scoped_calls_tests::at_value_projected_inside_expression` であり、行名までを試験の識別子とする。最初の At を `bind checked <- …` で保存し、`match checked` の一変数の Ok 腕で `value` を得ることが共通の前提である。

| 行名 | 事実の使用場所 | 処理系の根拠 |
|---|---|---|
| `constructor argument` | `Result.Ok(pathInValue(value))` | `lower::at_expression` の Call、`local::at_arguments` |
| `match inside constructor` | 構成子の引数内で `match checked` し、Ok 腕で射影 | `at_expression` の Match、`success_binding`、`Instruction::Ok { at_only: true }` |
| `function argument` | `identity(text: pathInValue(value))` | Call の引数の走査と `ReadAt` |
| `match arm` | 式内の別の match の腕で元の value を射影 | Match の Save/Restore、`ReadAt` |
| `pipe projection` | `value \|> Scope.pathInValue()` | `Work::AtPipeRight`、`ReadAt.pipe`、`local::at_arguments` |
| `pipe widening` | パイプで Top へ明示拡大し、関数引数へ渡す | 同上、`arg_index`、`scope_value_ranges_admitted` |
| `try projection` | `try Result.Ok(pathInValue(value))` の入力内部 | `at_expression` の Try、`ReadAt` |
| `try widening` | try の入力内部で Top へ明示拡大 | 同上、`scope_value_covers` |
| `lambda projection` | リストの要素のラムダ自身の本体で At を bind し、Ok 腕で射影 | Enter/Leave、`at_block(bind_at := true)` |
| `lambda widening` | 同じラムダ自身の成功値を Top へ明示拡大 | 同上、`local::transfer` の At 専用分岐 |
| `interpolation` | `${pathInValue(value)}` | Interp の全挿入式の走査 |
| `record field` | record の欄の式で射影 | Record の欄と base の走査 |
| `binary operand` | 等号の被演算子で射影 | Binary の両辺の走査 |
| `else-if` | else-if の条件と枝で射影 | `at_conditional` の条件・各本体の走査 |
| `top widening` | 構成子／関数引数内で直接 Top へ拡大 | `ReadAt`、`arg_index` と `scope_value_covers` |

以上15行 × 5入力が移植対象75入力である。`try` の結果を新しい成功値の由来へ変換する規則ではなく、try の入力の部分式の読み取りである。ラムダの外側の value を捕捉して由来まで引き継ぐ規則でもない。

同じ完全名の `unknown top projection` と `partial application stays ordinary` は各5入力、計10受理入力の対照である。前者は未知でも Top なら受理し、後者は Top の通常の関数値を作る部分適用である。At 専用の事実を必要としない。

### 2.4 B・C の bind と明示拡大

| 台帳・行名 | 添字／事実の流れ | 根拠 |
|---|---|---|
| B `literal projection` | based の At の Result を保存 → Ok の同じ値 → bind の右辺で射影 | `local::transfer(CheckPathAt)` → Ok → `arg_index(Selected)` |
| B `dynamic projection` | 動的 pattern と based の期待 → 同上 | `resolve_at` → `select_index` → 同上 |
| B `same base widening` | based exact の成功値 → 同じ起点の tree へ bind で拡大 → その値を射影 | `local::transfer(WidenPath)` が拡大の節点の選択を記録する |
| B `top widening` | based の成功値 → Top へ bind で拡大 → 射影 | 同上。既知の Top と未知の由来を区別する |
| C `projection` × 2文脈 | R の Result を保存 → Ok → bind の右辺で射影 | `arg_index(Selected)` は `RangeIndex` のまま読む |
| C `same variable widening` × 2文脈 | R の成功値 → R へ bind で拡大 → 射影 | `scope_value_ranges_admitted` と `scope_value_covers` の同じ変数 |
| C `top widening` × 2文脈 | R の成功値 → Top へ bind で拡大 → 射影 | 全具体化での `RangeExpr.top_covers` |

`local::transfer` は `id = success_id` と At の `Selected` を再照合した WidenPath だけに新しい Checked を付ける。別名・射影の結果・一般の関数の戻り値への転送は無い。`ScopeBound::Known` は旧検査の絶対形の条件、`Selected` は At またはその拡大の確定添字という区別を Lean でも保つ。

### 2.5 統合試験の全15完全名と保持値の試験

`tests/scoped_calls/at.rs` は `tests/scoped_calls.rs` から `include!` される。次の完全名はテストターゲット `scoped_calls` の直下にあり、`at::` を前置しない。実行の両 VM モードは同じ受理形として数える。

| 完全名 | 添字と流れ／担当する対照 |
|---|---|
| `range_value_survives_gc_in_closure` | R の関数内のラムダ自身で動的 At → bind Result → Ok 腕の直接射影。閉包に別々の具体化と bases を保存する。外側の成功の事実は使わない |
| `at_resolves_pattern_from_root_and_target_from_cwd` | 裸の based pattern → bind Result → Ok → bind 射影。root と cwd の違いを観測 |
| `at_expression_projection_returns_resolved_absolute_path` | based リテラル／based の期待 × 構成子の引数・構成子内の match・リスト内の三射影。bind の拡大を挟む |
| `at_pipe_projection_returns_resolved_absolute_path` | based → Ok → パイプの直接射影 |
| `at_home_target_uses_fixed_home` | home の based → Ok → bind 射影。保存した home で解決 |
| `at_projection_returns_resolved_absolute_path` | based → Ok → bind 射影。相対・`./`・絶対の対象が同じ絶対パスになる |
| `at_unbound_work_is_error` | リテラルの based は静的契約の必要起点として main 前の R0302。動的 pattern のみなら At の Unbound(Work)。成功側の射影は Top |
| `at_unbound_home_is_error` | 動的 pattern／対象の home。Rust の home 未束縛は既存 Lean の模型外であり、L1 で模型へ追加しない |
| `at_secrets_unbound_and_bound` | secrets リテラルの成功 → bind 射影。未指定の静的契約は R0302、動的条件のみの未指定は SecretsUnbound。空一覧・第二原子・一覧外を対照にする |
| `at_static_index_failure` | 動的 pattern と based の期待 → Ok → bind 射影。StaticIndex・形式不良も検査 |
| `at_value_widens_within_same_base_and_to_top` | based exact → 同じ起点の tree → Top。三つの bind 射影 |
| `at_static_index_follows_caller_instantiation` | 絶対形の呼び出しの具体化。`caller` と `expected-result`。Result の成否を観測し、射影の由来を返却値へ伝えない |
| `at_static_index_follows_each_range_parameter` | 二つの範囲パラメータの具体化の順序。Result の成否を観測 |
| `at_static_index_in_reversed_closures` | 別々の具体化を捕捉した閉包の逆順の呼び出し。Result の成否を観測 |
| `at_range_parameter_projection_runs_in_both_vm_modes` | R の At の Result → Ok → bind 射影。R の外では StaticIndex |

| ターゲットと完全名 | 扱い |
|---|---|
| `scoped_calls` / `at_value_reads_and_writes_same_target` | based の Ok の値を File の6本へ渡す。射影・拡大の必須規則を新設する対象ではなく、保持対象と型・効果の対照 |
| `scoped_calls` / `based_effect_covers_at_value` | root の受理と cwd の拒否。後者はリテラルの添字を固定する Rust の追加の狭さであり、Lean が他の添字を選べないという主張にしない |
| `vm_handlers` / `at_static_index_across_resume`、`at_static_index_in_method` | 節／メソッドの At の実行時添字の対照。Result の成否を観測 |
| `vm_handlers` / `at_value_through_handler_clause_is_same` | 外で得た At の値を節へ渡しても由来は忘れる。Top の節引数を Top へ拡大し、再拡大／bind 射影／resume の引数内で射影する受理を保つ。非 Top の節引数の射影・拡大は拒否のまま |
| `vm_lazy` / `path_bases_in_lazy_is_same_env` | Lazy が保持するのは bases。共有の `project` の動的 At は Top であり、狭い成功の事実を Lazy の境界越しに伝える試験ではない |
| `vm_reference_cells` / `path_in_in_reference_is_same_path` | 絶対形の At の値を Reference に保存・更新し、File で観測する。`Reference.get` の戻り値に射影の由来を付けない |

### 2.6 拒否の対照と、受理を新設しない形

| 完全名／行名 | 判定 |
|---|---|
| A `unknown pipe projection`、`unknown try projection`、`lambda unknown projection`、`unknown narrow projection`、`unknown narrow widening` | 各5入力。E0519 / `unknownSource` |
| A `different pipe widening`、`different try widening`、`lambda different widening`、`different index widening` | 各5入力。E0519 / `notCovered`。異なる起点、互いに素の絶対形、secrets から based への拡大 |
| B `different base`、`absolute destination` | E0519 / `notCovered` |
| B `unknown projection`、`unknown widening` | E0519 / `unknownSource`。この位置は元の関数パラメータの選択の対象にもならない |
| C `different variable widening`、`fixed narrow widening` × 2文脈 | E0519 / `notCovered`。R と S、R と固定非 Top を比較して推測しない |
| C `unknown projection` × 2文脈 | E0519。元の witness の型だけでは、この文脈で局所の由来を作らない |
| `typeck::scoped_calls_tests::legacy_dynamic_pattern_rule_is_unchanged`、`legacy_check_path_in_range_variable_index` | 旧検査は動的 pattern から狭い添字／R を得ない。E0519 |
| `typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound` | 旧検査の based・secrets は E0520。旧検査を At へ読み替えない |
| `typeck::scoped_calls_tests::at_dynamic_pattern_uses_expected_index` / `conflicting literal` | E0401。既知のリテラルの添字を期待で上書きしない |
| `typeck::scoped_calls_tests::at_requires_path_bases_argument` | bases の欠落・不適合を既存の型／引数検査で拒否 |
| `typeck::scoped_calls_tests::range_parameter_from_expected_result_type` | 効果だけ・期待なし・呼出し先の未具体化の変数の流用は E0519、入力との競合は E0401、結果の篩の義務は E0474。N1 は .17d の基準で既に断られていたという記録を保つ |

別名、再包装、直接の At を照合する未保存の `match`、一般の関数の戻り値、部分適用、Reference の読み出し、ラムダ／Lazy／節への捕捉には、At 専用の事実を作らない。これらが Top で型付けと旧受理を通る場合は、従来の受理を保つ。狭い値についての新しい網羅的な拒否試験を確認したという意味ではなく、`lower.rs`・`local.rs` の転送規則から定める境界である。

## 3. Lean の変更の骨格

### 3.1 既存の Range の事実と At の事実を分ける

`Scope.Inference` の事実を `RangeIx` へ一括で変える案は採らない。旧 `RuleSound` は「任意の `rs` で run が成功したら、`transfer key aargs` の事実が値に対応する」と述べ、transfer は選ばれた具体化を引数に取らない。At の上限はその出現で選んだ添字であり、pattern の条件から独立に定まる。ここを単に七つ目の `checkRule` にしては、異なる具体化で実行した値にも同じ添字の事実を付ける誤りになる。

`Surface/AtScopeState.lean`（新規）の事実を次の三欄で定める。

| データ | 内容 |
|---|---|
| `AtOrigin` | `key : Key` と `index : RangeIx`。種類は path に限定する |
| `AtFact.result origin` | 保存した At の Result の事実 |
| `AtFact.checked origin successId` | その Result の Ok の同じ成功値、又はそれを bind で明示拡大した同じ値 |

At の記録は旧 Scope の状態と別の成分に置き、`Interval.BindingScope` の番号と `Identity` の出現番号を共有する。型の注釈を局所の事実として読み戻さない。型の情報を付けた入力の呼び出しの添字だけを、Result を作る出現から記録する。Rust の `Selected(NodeId)` は型確定後にはこの `AtOrigin` に対応する。未確定の入力を読む比較器は失敗させ、Top へ補完しない。

`ScopeRule` は旧型のまま残す。`ScopeRules.Rules` に `checkPathAt : AtScopeRule` を足し、旧六項目の `lookup` と、At の名前だけを返す `lookupAt` を分ける。`AtScopeRule` は公開パス At だけを表す有限の規則とし、任意の転送関数を交換入力から受け取らない。At の射影・拡大の処理は、この規則の成功の事実を読む固定の補助とする。`productionRules` にその項目を置き、`Rules.Sound` に従来の六条件と `AtScopeRule.Sound` を要求する。`Rules.lookup_sound` は六条件への射影で従前と同じ言明を保つ。

### 3.2 記号的な被覆と具体の所属

値の添字用の `AtCovers outer inner` は `OpenScopeAccept.covers outer inner = true` と同じ判定にする。共通部分を下位のモジュールへ移す場合も、`OpenScopeAccept.covers` の定義・定理の意味を保つ。`RangeIx.Covers` や効果原子の `Atom.Covers` 自体を変えない。

| outer / inner | 受理する条件 |
|---|---|
| 固定の式 / 固定の式 | `RangeExpr.Covers`。絶対形どうし、同じ起点の based どうし、secrets どうし、又は outer が Top |
| 範囲変数 / 範囲変数 | 同じ局所の範囲束縛の同じ番号 |
| Top / 範囲変数 | 全ての適格具体化を Top が覆う |
| 上記以外 | 拒否 |

`close θ ix` は既存の `OpenScopeAccept.close` を使う。`AtCovers` の健全性は、inner が θ で r に閉じるなら outer も s に閉じて `s.Covers r` となることである。`covers_sound` の既存の証明を共通化／公開して再利用する。範囲変数の有効番号と種類は、定義・節の範囲文脈と通常の型検査で検査する。節の `nranges` を外側の文脈へ前置する際、外側の番号を移す既存の `CheckRangeShift` と同じ順序を使う。違う節で導入した二つの「0」を同じ変数と扱わない。

At の Checked の意味 `AtCheckedModels θ o v` は、おおむね次の存在命題である。

```text
∃ r ρ stored t,
  close θ o.index = some r ∧
  v = Val.checkedAt stored (some ρ) t none ∧
  r.Mem ρ path t ∧ ρ.Valid
```

stored は値に保存された元の上限であり、明示拡大後の o.index と等しいことは求めない。拡大は同じ値を返すからである。Result の事実は、指定の Ok の構成子から取り出せた各 payload にこの命題が成り立つこととする。Checked の事実はこれに `successId = 読む位置の束縛番号` を加える。

局所の対応はまず値に保存された ρ で述べる。実行の σ との一致が要る系では、既存の `Val.Adequate σ` と `Val.adequate_checkedAt_current` から `ρ = σ` を得る。これは既存の実行状態の適格性を使う補題であり、受理や主定理へ「今回の bases は σ と等しい」という新しい信頼条件を足すものではない。

### 3.3 受理と旧六規則の振り分け

新しい `AtScopeAccept` は、At の成功値を引数にする `Scope.pathInValue` と `Scope.widenPathIn` の出現で、全記録の状態に対する要求を計算する。添字は `RangeIx` のまま比較し、`absoluteRanges` を通さない。射影の要求は引数の At の添字、拡大の要求も元の添字一つであり、拡大先は通常の型検査と `AtCovers destination source` の両方で検査する。拡大先の列の位置1が無ければ拒否する。拡大の結果を bind した場合だけ、新しい束縛番号と拡大先の添字の Checked を作る。

At 自体の必須の判定は、型付け済みの一つの選択添字をそのまま使う。pattern の範囲からその添字を再推論しない。選択した添字の形成と種類、実行時の StaticIndex の検査を根拠に Result の事実を作る。動的 pattern と狭い期待を許す既存の核の `AtCallAdmissible.text`／`AtCallAdmissibleR` の範囲を保つ。

旧 `ScopeAccept.acceptOccurrence`・`acceptCall` は、旧 `ScopeRule` の `Range` に対する関数として残す。その上に At の判定を足す。これにより、旧絶対形の記録の健全性・接続定理の型を変更せずに済む。全体の受理は次の順序にする。

1. 同じ本体から At の記録と、その事実を読む射影・拡大の出現の集合を計算する。
2. その集合の全出現を `AtScopeAccept` で検査する。無記録・未知・予算超過は既知にせず、要求を Top とする。非 Top の契約は `unknownSource`／`budgetExceeded`、既知で覆わなければ `notCovered` にする。
3. `CheckAccept.tableFor` で、その集合の出現だけを旧 `ScopeTable` の規則の適用先から外す。標準宣言の所有元・名前の解決は従来どおり行う。残りの出現は従来の Scope／OpenScope の入口で検査する。

これは任意の呼び出しを規則なしにする仕組みではない。集合への登録は、標準の二宣言・唯一の局所の実引数・成功値番号の一致・At の事実を、全ての該当する記録で確認できた場合に限る。交換入力に「At 由来である」という真偽値を許さない。集合に入れた出現を第2段が必ず検査することを `at_dispatch_total` で証明する。被覆が失敗しても旧判定へ逃げて受理せず、全体を拒否する。記録の一つでも未知なら集合から外し、旧側で Top の要求を受ける。

`acceptFn`・`acceptDef` は At の全出現の成功と従来の本体の成功の両方を要求する。`Accepted` の表面の形（全定義と全メソッドで各受理関数が成功すること）は保つ。`Accepted.def_body`・`method_body` は成功の後半から従前の結論を得る。At の保証は新しい `Accepted.at_body` から得る。旧の接続定理の適用先を At へ無言で拡張しない。

この分離には解析と振り分けの補題が要る。一方、`Scope.Inference` 全体を一般化すると、その評価関係・予算・到達・接続の各証明へ σ と範囲具体化が波及する。今回の主な言明と旧六規則を保つ条件の下では、At 専用の成分を加える方を推す。実装で振り分けの全件性を証明できなければ、規則なしとして通す処置はせず、設計へ戻す。

### 3.4 ScopeLower の走査との対応

旧 `ScopeLower.analyzeBody` の記録を増やさず、`AtScopeLower` の追加の記録を同じ先行順で作る。新しい記録を旧検査へ渡すと、旧検査が従来 factFree で判定した式内でも狭い契約を受けるためである。

| 流れ | 現在の Lean | 追加する At 専用の流れ |
|---|---|---|
| 通常の bind の直接 At | 規則が無く事実なし | Result の事実を新しい位置へ保存 |
| 保存 Result の一変数の Ok 腕 | `armEntry` が扱う | 同じ Result の At の由来を新しい成功値番号へ写す |
| 文の右辺の直接射影・拡大 | 旧の記録を読む | 同じ位置の At の事実を読む。拡大の bind の結果を記録 |
| 構成子・関数引数・record・list・演算・補間 | 全出現の一覧にはあるが、必要な式内記録が無い | Rust の `at_expression` の子の順序で ReadAt を記録。文字列化や演算の結果へ事実を付けない |
| 式内の match | 保存した局所以外から由来を作らない | 局所の Result と一変数の Ok だけを認定。各腕は外側から始め、腕の後は外へ戻す |
| パイプ | 左辺が契約位置0の通常の引数列には入らない | 右辺が直接の対象二宣言、明示引数なし、左辺が直接の局所の場合だけ、位置0を補う |
| try | 到達／由来走査の対象外の部分式がある | 入力と die のメッセージ内を読む。try の返す値への由来は作らない |
| ラムダ | 空の由来で本体へ入る | この境界を維持。式内のラムダの本体でも直接 At／その拡大の bind だけを記録する |
| Lazy・handle の保護本体・節・失敗節 | `Run.enter` で由来を忘れる | 同じ境界。節内で新しく At を呼べばそこから事実を得る。節引数の型からは得ない |
| 式内の一般の block／条件の本体 | 文として解析する形と、部分式だけ辿る形が異なる | Rust の `at_block(bind_at := false)` と `true` を区別する。式内の一般の本体で bind の転送を一律に増やさない |

各 traverser は `Identity.surfacePreorder` の長さに従って番号を進める。パイプの左辺を契約位置へ補っても、元の先行順の番号を再採番しない。無効な引数数、重複した契約位置、解決できない宣言、不完全な記録は失敗にする。定数の埋め込み本体へ由来を作らない。

予算超過後は全ての At の事実を忘れ、後続の bind で事実を再生しない。本体／全体の区別と Enter/Leave の回復を既存の `Run` と同じにする。保持数は事実を持つ位置数であり、拡大後の位置も一項である。At の予算は旧解析とは別の成分として同じ `Limits` で検査する。At の bind は呼び出し一回・各引数の読み取り・事実の書き込み、Ok の導入は読み取りと書き込み、忘却は保持していた事実数を数える。使用地点の記録だけでは追加の転送費用を課さない。At を生成しない一般の bind には、番号の位置だけを加えて At の操作数は加えない。

この分離では、Rust の一つの Scope 予算と Lean の費用が完全に等しいとは主張しない。旧六規則だけの本体では旧費用・受理が一致する補題を置き、混在する本体では各成分の計上が Rust の全 Scope の計上を超えないことを対応表で確認する。Lean が予算の点で広いことは P1 に反しないが、Rust が上限内なのに Lean だけが超過する対応は許さない。限界値付近のこの対応は有限の通常例の成功だけでは結論せず、D5 の取りまとめの照合対象に残す。

関数の元の引数を選ぶ `OpenScopeAccept.selectExpr`・`contextsExpr`・`contextsBlock`・`acceptSelection` の規則は変えない。At 専用の出現を振り分けた後の旧表で、従来の選択を行う。At の成功値を「元の関数パラメータ」と見なして選択を拡張しない。これにより TODO-341 を L1 に取り込まない。

### 3.5 実入口へ達するための標準表の接続（要判断）

最小の案は、既存の表層の `.call (.primName …)` と開いた呼び出しの型検査を使い、`ScopeSignatures.entries` に次の純粋な一行を加えることである。

```text
name      = Scope.checkPathInAt
names     = [bases, pattern, path]
params    = [PathBases, String, String]
result    = Result[Scope.PathIn[rvar 0], Scope.ScopeError]
rkinds    = [path]
kind      = pure
effect    = empty
admission = 一つの適格な path の具体化
```

PathBases の発行の効果をこの検査の効果へ重ねない。追加する δ は、実行の σ を引数に取らず、渡された三つの閉じた値と一つの固定の範囲の式を `AtPrepare` に渡し、その成功時に `checkAt` を呼ぶ。成功は既存の `E_AtOk` と同じ `.checkedAt bound snapshot target none` の Ok、失敗は同じ `.atError detail` を持つ Error とする。`AtPrepare` の失敗と `AtError.fromCheck` の失敗を区別し、公開の九欄を保つ。新しい失敗種別を作らない。

`AtDelta.run` の具体化前の引数は `RangeIx` であり、実際の δ の引数は `RangeExpr` である。範囲変数を実行時に未具体化のまま `AtPrepare` へ渡すことは無い。表層の `CheckOpenArguments` と通常の範囲具体化がその間を接続する。型検査成功後の `PathEnv.Required` の参照も、`prim` の範囲列へ進む既存の準備の枝で集める。リテラル由来の非 Top の添字を削らない。

`PublicNames.checkPathInAt` が作る専用の核の `.checkAt` は残す。新しい δ とこの計算との対応は、型付き・閉じた入力と既存の適格性の下で、同じ準備・成否・保持対象・九欄を持つという補題で示す。`Step` の専用の At は snapshot と σ の一致を検査する一方、純粋 δ 自体は σ を読まない。この違いは `pathBases.Adequate σ` が含む snapshot = σ から解消する。任意の不適格な手作り値について両者が同じ遷移をするとは述べない。

この案なら表層の構文・通常の呼び出しの脱糖・主定理の規則を増やさずに済む。ただし純粋な標準表の追加なので、署名、許容表、`ScopeResponse`／合成した本番の表の lookup、全入力での型付き応答・非 exit・Ground・適格性・正常値の範囲閉性、表の比較用の期待行を一緒に更新する必要がある。任意の B が新しい条件を満たすと仮定せず、本番の応答の補題として証明する。

代替は、表層に At 専用の構文と検査・脱糖を足して直接 `.checkAt` へ写す案である。標準表は変えずに済むが、表層の相互帰納、型保存、式の先行順、交換の読者、両検査器と多数の構造補題に新しい場合が要る。必須の受理表だけを足して、At を存在しない通常の組み込みとして置く案は、実入口の完了条件を満たさない。標準表への一行追加を推すが、選択は設計者に委ねる。

## 4. 健全性、言明、公理の保存

### 4.1 At の規則の健全性

`AtScopeRule.Sound` は、同じ出現の選択添字 ix と、`close θ ix = some r` を結び、**その r** を具体化として実行した結果だけを量化する。任意の r で実行した結果へ ix の事実を付けない。全ての適格な θ、実引数、成功する run に対して、Result の事実が具体値に対応することを示す。

証明は既存の `AtPrepared.fixed_index`・`formed`・`origins`・`snapshot_source` と `checkAt.sound` を使う。準備が返した有効な snapshot と、checkAt の静的上限への所属から `AtCheckedModels` を得る。Error には Ok の payload が無いので Result の条件は空に成り立つ。Ok の構成子名は旧規則と同じく `ok ≠ "Result.Error"` の条件で扱い、本番では `"Result.Ok"` に具体化する。

Ok の一変数束縛は Result の条件を payload に適用し、新しい番号へ Checked を作る。拡大は、受理で得た `s.Covers r` と同じ snapshot の下での所属の単調性から、同じ値に s の事実を付ける。射影は事実を作らず、保存した絶対対象の文字列を返す。secrets は一覧内のどれか一原子への所属であり、空一覧なら成功の事実を得る実行は無い。推測で一覧の一部を静的に選ばない。

追加の到達関係は、At の実行・Ok の腕・同じ値の拡大と、各部分式の使用地点を持つ `AtScopeReach` とする。旧の `ReachAtBlock` を定義し直さない。ラムダと節の入口の具体の値は任意、事実は空という条件を保ち、構造帰納で `AtScopeLower.analyzeBody_sound` を示す。これは旧 Scope の到達関係と同じく、核の全実行との一般の一致定理ではない。各 At の実行葉を `AtDelta` と専用の核の At へ結ぶ局所の対応と区別する。

### 4.2 旧と新の定理の言明案

**既存の定理の型を変更する件数は0とする。** 証明の本体の追随と、新しい名前の補題の追加で行う。`Rules.Sound` に七つ目の証明義務を追加し、`Accepted` が呼ぶ関数へ At の検査を追加するので、識別子の字面だけでなく展開後の命題もレビューする。

| 既存の定理 | 旧の言明の要点 | 新の言明案 |
|---|---|---|
| `Rules.lookup_sound` | `R.Sound M → TableSound M (standardTable resolve R.lookup)` | 同じ。強めた Sound の旧六条件への射影を使う |
| `productionRules_sound` | `ok ≠ Result.Error → (productionRules pattern host).Sound (models ok facts)` | 同じ。Sound の新しい At の義務も実際の run から証明する。`models` は旧の値対応を保つ |
| `acceptDef_no_ranges`、`acceptDef_no_ranges_of_closed` | 空の範囲文脈で acceptDef と acceptFn が一致／後者の成功から前者が成功 | 同じ。両者に同じ At の検査を置く |
| `Accepted.def_body`、`Accepted.def_body_no_ranges`、`Accepted.method_body` | Accepted から旧の Scope／OpenScope の本体の成功 | 同じ。振り分けた表での旧成功を全体の成功から取り出す |
| `Accepted.of_no_ranges`、`acceptProgram_sound` | 全本体の成功から Accepted | 同じ。各本体の At の義務を含む成功を使う |
| `checkProgramAccepted_sound`、`checkProgramAccepted_empty` | 型付けの成功と Accepted | 前提・結論とも同じ。At だけを型検査前の別入口で受理しない |

上表の11定理を証明部の明示的な追随対象とする。ほかの標準表の証明のケース追加も、型を変えずに行う。実装前に対象定理の完全な型を保存して比較し、違いが必要になった時点で件数を黙って増やさず設計へ戻す。

追加する主要な補題の案は次の12件である。補助の構造帰納の局所補題はこの12件とは別に置いてよい。

| 新規の定理名案 | 前提 → 結論 |
|---|---|
| `AtDelta.run_ok` | 同じ固定添字で run = Ok(w) → snapshot・対象・上限への所属・w の形 |
| `AtDelta.response` | 実際の署名での全 BuiltinArgs → 型付き応答、非 exit、適格性、Ground |
| `AtDelta.core_agrees` | 閉じた型付き入力、σ.Valid と入力の適格性 → 専用の核の At と同じ結果 |
| `AtScopeRule.production_sound` | 選択添字を同じ θ で閉じて実行 → Result の事実との対応 |
| `AtScopeAccept.covers_close` | 記号的な被覆と inner の具体化成功 → outer の具体化と式の被覆 |
| `AtScopeState.ok_models` | Result の対応と実際の Ok → 新しい番号の Checked の対応 |
| `AtScopeState.widen_models` | Checked の対応、拡大の被覆、同じ値の返却 → 拡大先の Checked の対応 |
| `AtScopeLower.analyzeBody_sound` | AtScopeReach の到達、規則の健全性 → 同じ使用地点の記録と具体の局所の対応 |
| `AtScopeAccept.acceptCall_sound` | 全状態の受理 → 全適格 θ で各要求を契約が覆う。未知／超過は Top |
| `AtScopeAccept.at_dispatch_total` | 旧表から振り分けた出現 → At の検査対象であり、その成功なしには全体が成功しない |
| `AtScopeAccept.no_at_legacy` | At の生成・使用を含まない本体 → 費用・旧表・受理が従前と一致 |
| `CheckAccept.Accepted.at_body` | Accepted → 全定義・メソッドの At の使用地点で全具体化の被覆。実際の成功の到達では保持対象がその契約に属する |

最後の所属の結論は、AtScopeReach と事実の具体値との対応を伴う系として分けて証明する。単に `checkProgramAccepted = ok` から Rust の全実行の値の所属を結論する新しい主張にはしない。

### 4.3 保存する主な言明と信頼条件

[07-04「証明する性質」「01-12 との対応」](../../../../design/07-quality/07-04-formal-semantics.md)と[01-12「確かめる性質」](../../../../design/01-spec/01-12-core-calculus.md)の言明を保つ。`MainStatements` の進行・保存・複数歩の保存・実行関数の一歩・開始の型付け・エフェクトの健全性・一歩と到達先の対象健全性と事象版、表層の脱糖の型保存・エフェクト／対象健全性、標準のプログラムの保証を変えない。

`ScopeReach.analyzeBody_sound`・`analyzeBody_requiredIndex`、`ScopeConnection` の検査・局所・型付け・核・Http の接続と系も旧の対象のまま残す。`OpenScopeAccept.acceptBody_sound` と `BodyRanges`、`CheckAccept.checkProgramAccepted_sound` の前提・結論も保つ。At の範囲を示すために、旧の絶対範囲の存在の結論を Top の存在へ弱めない。

`Builtins.ValueAssumptions`・`CoreAssumptions`・`ResponseAssumptions`・`NormalRangeAssumptions`・`TargetAgreement` と、その展開先の条件を追加・削除・強化しない。新しい標準行について、それらが求める条件の証明を追加する。`Input.Sound`・`CheckedUnder`・`DefSupport`・`ImplSupport` を、At があるときだけ未検査で成立させない。現在の31信頼条件の数と内容を保つ。

新しい `axiom`、`sorry`、`admit` を残さない。依存先を隠して追加の仮定を入れない。証明の公理一覧は `#print axioms` で主要定理と追加の12定理について比較し、既存の標準的な公理への依存と新しいプロジェクト固有の公理を区別する。全ファイルの字面の検索だけを公理監査の代わりにしない。

## 5. 処理系との対応と比較入力

### 5.1 対応表

| 実装した Lean の定義・補題 | 処理系の対応 |
|---|---|
| `ScopeSignatures.checkPathInAt`・`AtDelta.delta`・`core_agrees` | `ScopeDeclaration::CheckPathAt`、公開の At の署名と実行本体 |
| `AtOrigin.index` | `ScopeBound::Selected` と `ScopeAnalysis::selected_indices` |
| `AtScopeLower.head?`・`call?`・`bindAction` | `at_literal` → `resolve_at` → `select_index`。選択のアルゴリズムそのものを Lean が証明するわけではない |
| `AtScopeLower.transfer` の `.check`・`.okArm`、`AtScopeRule.production_sound` | `local::transfer` の CheckPathAt |
| `State.checked?`・`AtScopeAccept.source?`・`source_local` | `arg_index`、`local::at_arguments` の id と success_id の一致 |
| `transfer` の `.widen`・`widen_models`・`widen_run_models` | `local::transfer` の Selected に限る WidenPath |
| `lowerExpr`・`lowerBlock`・`Site.pipe`・`analyzeBody`・`analyzeBody_occurrences` | `lower::read_at_call`・`at_expression`・`at_block`・`Work::AtPipeRight` |
| `AtCovers`・`covers_close`・`acceptCall_sound`・`acceptCall_widen` | `scope_value_covers`、`scope_value_ranges_admitted` |
| `dispatched`・`legacyTable`・`tableFor`・`at_dispatch_total`・`dispatch_cases` | `local::analyze_input` の文の記録優先、無記録時の at_reads の認定。一般の旧事実を増やさない点を照合 |
| `acceptRecords`・`CheckAccept.acceptAt`・`Accepted.at_body`・`at_ranges`・`acceptBody_target` | `required_ranges`・`selected_ranges`・`accept_call`、`resolve_selected` |
| `Plan.enter`・`Run.enter`・`Eval.enter`・`Reach.enter`・`close_checkRangeShift` | Enter/Leave と epoch による忘却。節の範囲文脈は型検査側から得る |

この案で判明している、85受理入力のうち Rust を狭める必要のある形は0件である。ただしこれは読んだ規則と試験の対応であり、新 Lean の実行による P1 の確認ではない。取りまとめは、全状態の再照合、予算超過、節の範囲変数のシフト、部分式の番号、標準の所有元を優先して照合する。そこで Rust が越える形を再現した場合は、由来の認定を狭める案を具体的な入力とともに提示する。Top への丸め、Lean の検査対象からの除外、期待値の緩和で埋めない。

### 5.2 check-formal の入力案

Lean の規則を先に完成させ、その後、Rust の交換入力の読者・書き出しの対応を取りまとめへ渡す。`scripts/check-formal.sh` の全比較は、その接続を閉じる区切りと最終の関係状態で実行又は同一状態の証拠を引用する。既定の `lake build` の成功を、Rust との受理の全比較の成功としない。

比較入力は次の一つの表にまとめる。単に同じテストを各層へ複製せず、型検査では届かない、実入口・交換・脱糖・具体化と実行結果の食い違いを検出する。

| 入力群 | 受理の比較に必要な観測 |
|---|---|
| 絶対形・based・secrets・R | At → bind Result → Ok → 直接射影の四入力。At の選択添字と射影の位置0が一致し、実入口が成功 |
| based の拡大列 | exact → 同じ起点の tree → Top → 各射影。元・先の範囲列と保持対象 |
| R の拡大列 | R → R／Top。別の S と固定非 Top は拒否 |
| 式内の使用 | 構成子内の match、list、record、補間、演算、パイプ、try、式内のラムダ。先行順の番号と契約位置0を検査 |
| 節と境界 | 節の witness で At の R を制約し、節内の新しい At の成功値を射影する受理。非 Top の節引数自体の射影と外の事実の捕捉を対照にする |
| 未知と予算 | 由来なしの非 Top、成功値番号不一致、別名、上限の直前／超過後、全体超過後の内側の本体。拒否の理由と Top の扱い |
| 実行時上限 | 同じ動的 pattern と対象を R=A／R=B で具体化し、Ok／StaticIndex が分かれる。新 δ と専用 At の同じ結果 |
| 旧六規則 | 旧検査の動的 pattern、非絶対形、旧拡大の結果、式内の factFree。受理・拒否と既存の範囲列を維持 |

新 At の行を `excluded`・`outOfScope`・常に Top の入力にして通すことは、上の受理の比較の達成と数えない。新しい純粋 δ を使う表層と、Rust が書き出す専用の核の At は構文が異なるため、両者を直接の JSON 同値とせず、`AtDelta.core_agrees` が定める At の対応を比較器に明示する。この対応を未実装なら比較の未接続として報告する。既存の全関係定義・各入口の集計も維持する。

追加試験の作成時の関門は、(1) P1 と実入口の全出現の被覆、(2) 旧表だけ／型付けだけで成功する退行、(3) 既存の Rust の表は Lean の実入口を実行しないという不足、(4) 試験専用の信頼条件やフラグは不要、の四点である。`#guard` は入口の正例と負例の対に使い、定義の一覧を写すだけの試験にしない。

## 6. 段の分け方、検査、見込み

実装は五段に分ける。表の時間は設計からの見込みであり実測ではない。最初の既定の全体ビルド約25分を含む。後続の増分ビルドの所要時間は不明なので、各段に25分の検査枠を見込む。各段の途中は依存が揃った対象だけを確認し、完了時には既定の `lake build` を `sorry` なしで通す。単体検査にも `lakefile.toml` と同じ `-M 12288` を付け、共有のロック付き入口を使う。大きな具体値の評価はしない。

| 段／担当 | 作業と完了条件 | 見込み（検査込み） |
|---|---|---|
| D1・形式化担当 | At の run・応答・専用 At との対応。了承された標準表の一行を、全応答と正常値の範囲閉性の証明と同じ区切りで接続する。既定 build、標準表の全行の監査、閉じた絶対形の小さな Ok／StaticIndex の `#guard` | 150〜240分（最初の全体 build 約25分を含む） |
| D2・形式化担当 | AtOrigin／事実／値対応、AtScopeRule と Rules の七つ目の健全性。記号的な被覆の再利用。既定 build、既存定理の型と公理の比較、based・secrets・R の局所の正負例 | 120〜180分 |
| D3・形式化担当 | AtScopeLower・追加の到達関係・全記録の健全性と予算の忘却。既定 build、番号と範囲の束縛の監査、パイプ／try／ラムダ／節の小さな `#guard`。旧費用の保存 | 180〜300分 |
| D4・形式化担当 | AtScopeAccept・振り分けの全件性・CheckAccept の実入口へ接続。85対象入力の代表の表と55拒否入力の分類を再確認。既定 build、実入口の正負の `#guard`、主な言明と展開先・公理の全監査、01-12 と07-04の写し | 150〜240分 |
| D5・取りまとめと形式化担当 | 独立レビュー・指摘処置・受け入れ。Rust の書き出し／比較器に At の対応を接続し、関係状態で `scripts/check-formal.sh` の全比較を実行又は有効な証拠を引用。P1 を越える Rust の残りがあれば具体例を再現して処置を判断 | レビュー・処置90〜150分。全比較・Rust の接続時間は不明 |
| 合計 | 実装D1〜D4、レビュー・受け入れD5 | 690〜1110分（11時間30分〜18時間30分）＋全比較・Rust の接続の未見積分 |

D1 の最初の応答の葉とビルドを短い試行とし、実績から残りの見込みを更新して、長い実装の続行の了承を得る。見込みの2倍を超えたら原因を調べて報告する。標準表の一行を、後の段まで `sorry` や仮の応答の契約でつないだ状態を段の完了としない。

本書の段では検査コマンドを実行しない。実装依頼時には上表を検査の割り当てとし、作業末の `scripts/check.sh --level work --base <その段の基準版>` を一度割り当てる。Lean／文書だけの段へ Rust の全 lib を追加しない。新しい標準表の接続と At の受理の接続には stage の形式化対象を名指しし、既定 build との重複は有効な証拠の引用で避ける。全比較は work の形式化ビルドとは独立に D5 と最終の関係状態へ割り当てる。依存・ツールチェーンの変更は本案に無く、改造全体の勧告照合の記録を継承する。新しい照合をしたとは扱わない。

## 7. 止める条件と設計者に求める判断

| 条件 | 本案の該当と処置 |
|---|---|
| 公理の追加 | 不要。必要となったら止める |
| 主な言明の前提・結論の変更 | 不要。既存の定理の型の変更予定は0件。展開先を含む弱化が要る場合も止める |
| 既存の六規則の意味の変更 | 不要。旧の事実・費用・受理の対照を保ち、At の出現を証明付きで振り分ける。旧の規則を広げる必要が出たら止める |
| 書ける形の制限 | 現在の受理対象を移す案は0件。実装で覆えない流れが判明したら、具体例と、Lean の拡張／Rust の制限の費用を添えて止める |
| 信頼条件の追加 | 不要。snapshot と σ の一致を独立の仮定へ足さず、既存の適格性から導く |
| 標準表の変更 | **該当する。第3.5節の一行と応答の追加を実装範囲に含めるか、設計者の判断を要する** |

求める判断は「標準表への At の一行追加と、その δ を専用の核の At に結ぶ証明までを L1 に含める」である。含めない場合は、表層の At 専用構文を足す代替案について再見積もりする。必須の規則表だけを加えて L1 完了とする選択は、実入口を受理させる目的を満たさない。

## 8. D1 の実装時の追記

2026-11-18、取りまとめの点検と設計者の了承を受け、第3.5節の標準表への一行追加を選択した。了承の範囲は、この一行と、その応答・許容表・lookup・全応答の性質・表の比較用の期待行の更新に限る。表層の At 専用構文は追加しない。本書の第1・3.5・7節の判断待ちの記述は、了承前の設計案の記録である。

δ は署名どおりの三つの値の形を照合してから、閉じた入力と固定添字を既存の準備へ渡す。型に合わない内部入力には `InvalidArguments` を返す。型付き入力の準備の失敗は `AtError.save`、検査の失敗は `AtError.fromCheck` をそのまま保持する。この区別により、型に合わない入力も量化する既存の応答の対応定理を保ち、型付き入力の九欄を変えずに接続する。

本番の合成表の新行は、共通署名表の行を参照する専用の出典へ接続する。旧 `ModelTargets.entries` の列挙は変えない。理由: 旧モデルには lookup で成功する名前を列挙した定理があり、その言明を変えずに新しい本番の行を追加できるためである。

既存の `AtPrepare` と `closeVal` は非計算的な定義である。D1 では両定義を変更せず、`AtDelta.run` を既存の準備を読む論理上の定義として残し、閉じた `PathBases, String, String` に特殊化した `prepareClosed` と `runClosed` を評価器用に置く。`prepareClosed_eq` と `runClosed_eq` は、成否と診断全体を含む等号で既存の準備・run へ結ぶ。実際の δ は、引数の形の照合後にこの計算可能な形を呼ぶ。型付き応答・適格性・Ground・範囲閉性は、等号で既存の準備を使う証明へ戻す。評価器のための公理や、意味の一致を仮定する条件は追加しない。

`AtDelta.core_agrees` は、同じ構成子名と同一の payload を、δ の応答と専用の核の一歩に結ぶ。公開署名の Result の注釈は `opaque`、既存の核の At の注釈は `scoped` であるため、注釈の違いを言明に明示する。成功値の保持対象と snapshot、失敗時の九欄は payload 全体の同一性で保つ。


## 段 D2 での具体化（2026-11-18）

第3.1節の七つ目は、構造体の新しい格納欄ではなく、`Rules.checkPathAt : Rules → AtScopeRule` として唯一の `.checkPath` を返す固定の項目にした。構造体の格納欄を増やすと、`Rules.mk.inj`・`Rules.mk.injEq`・`Rules.mk.sizeOf_spec` の自動生成の定理の型も変わるためである。有限の At の規則は構成子が一つだけであり、交換入力が選べる情報を保持する必要はない。`productionRules_checkPathAt` で本番の七つ目を明示し、`Rules.Sound` に七つ目の健全性を加えた。旧六項目の格納・lookup・実行・転送を保つ。この具体化は、既存の定理の型を保存する条件に合わせたものである。

第3.2節の `OpenScopeAccept.close`・`covers` と旧 `okPayload` は、元のモジュールに同じ定義で残した。移すと Lean が自動生成する match の補助定理の名前と型が変わるためである。At の下位の状態は、循環参照を避けるため、同一定義の `AtScopeState.close`・`okPayload` を持つ。上位の `AtScopeSound.lean` で、それぞれを旧の関数へ `rfl` の等号で結ぶ。被覆そのものは複製せず、`AtCovers` が既存の `OpenScopeAccept.covers` を呼ぶ。旧の private の `covers_sound` はそのまま残し、末尾に追加した公開補題 `OpenScopeAccept.covers_close` から再利用する。`RangeExpr.Covers`・`RangeIx.Covers`・`Atom.Covers` は変えていない。D3 で被覆・拡大の補題を使う側は `AtScopeSound` を import する。

`AtScopeRule.Sound` は、全ての θ について、選択添字を同じ θ で閉じた r による実行を量化する。適格な θ に限定しなくても、成功した準備と `checkAt.sound` が値に保存した有効な snapshot と所属を与えるため、追加の信頼条件を必要としない。現在の環境との一致は、`checked_current` が既存の `Val.Adequate` から導く。専用の核との対応は `AtScopeRule.core_agrees`、実際の射影と拡大の応答との対応は `project_models`・`widen_run_models` として分けた。到達・走査・受理への接続は D3・D4 に残す。

## 段 D3 での具体化（2026-11-18）

第3.4節の At 専用の走査は、表層の構文から `Plan` を作り、その木を解析する二段にした。木は使用地点の記録、局所の転送、逐次の走査、外側への復帰、本体への出入りを表す。交換入力から木や At 由来の印を受け取る入口は設けない。`call?` は同じ出現の標準の所有元・宣言名・直接の頭・全引数と契約位置を照合する。パイプでは左辺が直接の局所で、右辺が対象二宣言の明示引数なしの呼出しの場合に限り位置0を補う。

通常の文からの走査は `Mode.normal`、式内の一般の本体は `Mode.at`、式内ラムダ自身の本体は `Mode.atBind` とした。後二者の式は At の部分式の走査を行い、`atBind` だけが直接の At と拡大の bind を転送する。通常の文から入った腕の本体は通常の転送を保つ。式内の腕は Ok の導入を行うが、一般の bind の転送を増やさない。別名・try の返す値・一般の呼出しの結果には事実を付けない。

追加の具体の評価 `Eval` と到達 `Reach` は、この木の上に置いた。両者は抽象状態・予算を引数に取らず、At の実行葉は D2 の同じ θ で閉じた添字と本番の run を使う。`AtScopeReach` は本体を走査した木に `Reach` を適用する別名である。`analyzeBody_sound` は到達した使用地点の記録と具体の局所の対応を示す。核の全実行との一般の一致や、Rust の受理の全比較の代わりにはしない。

記録の番号は `Identity` の元の出現列の同じ番号を使い、その順序を保つことを部分列の定理で示した。定数の埋め込み本体だけは由来を作らず、番号の幅には元の全サイズを使う。節の入口では外側の事実を消し、具体化の列は新しい prefix を外側の θ へ前置する。`close_checkRangeShift` は `CheckRangeShift` と同じ `shiftIndex n 0` で外側の番号を移すことを示す。

旧解析は変更せず、`analyzeBoth` の旧成分が同じ入力の `ScopeLower.analyzeBody` と等しいことを `legacy_preserved` で示した。At の費用と保持数は別の成分である。本体／全体の超過と Enter/Leave の回復は旧の `Budget` の規則を使い、全ての超過記録の忘却を証明した。混在した本体の二成分の費用と Rust の一つの Scope 予算の限界値付近の対応は、当初の割り当てどおり D5 で照合する。受理と実入口への振り分けは D4 に残る。


## 段 D4 での具体化（2026-11-18）

`AtScopeAccept` は `source?`・`dispatched`・`acceptRecords`・`legacyTable` に分けた。振り分けには同じ出現の記録の非空性と全記録の認定を要求し、被覆は振り分けの後の全記録で別に検査する。`at_dispatch_total`・`dispatch_cases` はこの区別を保つ。`record_ranges` と `acceptCall_widen` は位置0と拡大先を記号的に扱い、`acceptBody_target` は D3 の追加の到達と同じ値の所属を結ぶ。`Accepted.at_body`・`at_method`・`at_ranges`・`at_method_ranges` を実入口へ接続した。

`tableFor` の既存の型は局所の引数数を受け取らないため、At の `bodyRecords` は空の局所番号から始める。外側の未知の引数の位置を事実として保存せず、新しい bind の位置と成功値番号だけを保持する。同じ成分内で番号を比較し、旧成分との照合は元の出現の Key で行う。`State.empty_models` は任意の具体の局所列についてこの入口を正当化し、旧解析の `entryScope` と番号は変えない。既存の定理の型を変更して引数数を足す処置はしない。

D1 の標準の一行に対して、開いた範囲引数の有限な許容 `RangeStandard.RangeCheck` と `CheckOpenArguments.standardRanges` の名前の列にも At を接続した。標準表・応答・許容表の行そのものは開始版と同じであり、ほかの行は追加・変更していない。既存の二つの許容の定理の型も保つ。

D4 の作業末は `scripts/check.sh --level work --base 7a0f60de6dee55218464b2064ee2e5945199aad0 --only formal_build` を一度実行する。`lake` の shim は指定された J に全ての引数を渡し、既定の `lake build` と未証明の宣言の拒否を実行する。`/usr/bin/time -l` と子プロセスの資源統計を記録する。01-12 の写しは prose だけであり、入力例の text ブロックが開始版と同じことを別に照合する。この段で Rust の検査を重ねない。stage の新しい受理の接続の確認には、同じ最終状態のこの既定ビルドと実入口の guard を引用する。全比較と独立レビューは D5 の割り当てのままである。

評価用の `expressionCovers` は既存の有限なパス・絶対範囲の判定を使い、その全入力での同値を `expressionCovers_spec` で証明する。At の被覆も `indexCovers_eval` で既存の関数と等しいことを示してから局所の cbv の評価に使う。noncomputable の実入口を cbv の評価器で評価し、その結果を `#guard` に渡す。処理系の判断・信頼条件・検査の flags を差し替えない。入力の表の再分類は [記録](audits/d4-input-classification.md) に置く。
