# RV-R40-plan-claude: R40 の詳細の独立レビュー（Claude、四回目）

2026-11-19。依頼は [RV-R40-plan-claude-request.md](RV-R40-plan-claude-request.md)。担当は文脈を持たない Claude Opus 5.5 のサブエージェントで、計画の作者でも前の三回のレビューの担当でもない。

## 対象と方法

- 対象のコミット: `acb4d9675d94829d788b81bfbb9289f14e356de5`（作業木 `Benitoite-r40plan`、ブランチ `m014/r40-plan`。`git rev-parse HEAD` の出力）。
- 読んだ範囲: AGENTS.md、`r40/` の units.md・units-lean.md・detail.md（第3.7節・第4節〜第7節・第11節）・judgments.md・signatures.md 第3.6節・checks.md 第1節〜第4節・第8節〜第10節・obligations.md の該当行・results.md 第10節、reviews の三回目のレビューと処置の全文と一回目・二回目の処置の要約。Rust は `tests/desugar_export/exchange.rs`（`Surface::ty`・`expression_ty`・`located`・`bind`・リストの展開・`getter_definition`・`named_stdlib_declarations`）・`builtins.rs`（`complete_stdlib`・dataDecls）・`batch3.rs`・`batch4/checked-lists.bnt`・`tests/declarations.rs`・`src/typeck/tests/variance.rs`・`tests/stdlib_doc_examples.rs`・`src/types/refine.rs`（`TermVar`）・`src/typeck/calls.rs`（`bind_result`・`strip_refined`）・`src/prelude/mod.rs`・`std/NonEmptyList.bnt`。Lean は `Exchange/Syntax.lean`（`encodeTy`・`decodeTy`）・`Exchange/RefinedJson.lean`・`Exchange/CheckInput.lean`（`trustedFuns`）・`Release/Refinement/TermSyntax.lean`（`Term`・`Pred`）・`StandardSafeContracts.lean`・`PublicNames.lean`・`StandardModelSignatures.lean`・`StandardModelCollectionRows.lean`・`StandardModelDeclarations.lean`。
- 確かめた方法: 読むだけ。`git grep`・`grep`・`sed` と、計画の台本 `ids.py`・`positions.py` の `python3 -I` の実行。処理系と Lean のビルド、試験の実行、git の書き込みはしていない。サブエージェントは起動していない。経過は約2時間で、区切りの3時間の内である。
- 所見の「確定の種類」は、読めば確定する誤り（文書の食い違い・誤った対応・字面で決まる失敗）と、実行しないと分からない振る舞い（「実行で確かめる」）を分けた。

## 1. 前の三回の所見の処置の判定

### 三回目（RV-R40-plan-3）

| 所見 | 判定 | 根拠 |
|---|---|---|
| 1【重】標準の型の変更が利用者の型へ波及 | **一部** | 範囲の定め直し（units 群 X の冒頭）、.35a〜.35c の分割、R40.14 ほかの完了条件への既存の交換試験の名指し、R40-L.11c の追加は入った。しかし (a) R40.35c の「試験用の写し」を、今の試験の基盤と触るファイルの範囲で作る方法が無い（新所見 N1）。(b) 群 X が新しく扱う「式の型・型引数・区間の材料」の篩は、述語の中に呼び出しの引数のスロット（`ArgSlot`）と局所の束縛（`Local`）を持つが、その Lean の項への写しが計画のどこにも無い（新所見 N2）。どちらも群 X の中心で、標準の宣言に篩を置く全ての単位の取り込みの条件（共通の指示14）に効く |
| 2【中】L.11b の一続き | **閉じた** | units-lean の R40-L.11b に、復号 → `CheckInput.prepare` → `outside` 空と表の検査 → その `Prepared` を `checkProgramAccepted` へ → 受理と拒否、の5段が同じ入力で書かれた。`trustedFuns`（`CheckInput.lean:393`）と `standardCheck` の違いも反映された。JSON の正の向きが循環している点は新所見 N6 に分けた |
| 3【中】reach.py の上界の主張 | **閉じた** | detail 第7.1節・results 第8.1節が「字面による参照候補の棚卸し」に改まり、入力源を種類ごとに数える `positions.py` が足された。実行して記録の数（直接の文字列20・同梱139・同梱の外5・パス4・生成器1）を再現した。数え方の残る限界は新所見 N10（軽） |
| 4【中】L.12b の触るファイル | **閉じた** | `git grep -l "case p309 =>" formal/` と `"case p262 =>"` が、冒頭の表の4ファイル（`StandardModelCollectionInputs`・`CollectionRows`・`Scoped`・`SurfaceStandardSupport`）を返すことを確かめた。L.12b と参照先を切り替える全ての単位の触るファイルに入っている |
| 5【軽】R40.03 の取り込みの時期 | **閉じた** | units の共通の指示14・R40.03・R40.06b、detail 第6.2節の第1段と第2段、obligations の申し送り1 が「R40.06b と R40.35a〜.35c の全ての取り込みの後」で揃った。「まとめてよい」の字面は残っていない |
| 6【情報】ids.py の範囲 | **閉じた** | 実行して、定義74・定義に無い参照4（R40-L.01・R40-L.08・R40.01・R40.35。いずれも群名か経緯）を再現した。説明は対象の表記の存在照合に限られた |

### 二回目（RV-R40-plan-2）

| 所見 | 判定 | 根拠 |
|---|---|---|
| 1【重】標準関数の精密化と既存の交換試験 | **一部**（三回目の所見1と同じ） | 上の表のとおり |
| 2【中】R11 の検査経路 | 閉じた | R40-L.08a〜.08c と R40.13 の依存が残っている |
| 3【中】String の変換関係 | 閉じた | J-R40-18、R40-L.12a・.12b、R40.37、.05b・.22 の String の部分の依存が揃っている |
| 4【中】`builtin_precise_scheme` の束縛 | 閉じた | R40.02 の手順と signatures 第3.2節に `StandardNames` がある |
| 5【中】有限基底の逆依存 | 閉じた | R40.06d は判定まで、`size = 0` の実生成は R40.22 |
| 6【中】同期漏れ | 閉じた | 読んだ範囲で再発なし |
| 7【軽】見込みの混在 | 閉じた | 第11.1節を積み直して一致を確かめた（第5節） |

### 一回目（RV-R40-plan）の閉じたとされた所見の後退の確認

所見1〜3（Lean を先に、四条件）、7・8（.05・.06 の分割と .06b を先に）、14（完全名の存在と成功の分離）は、units・units-lean・detail 第4節・第6.2節で維持されている。`PublicNames.lean:53〜57` の NonEmptyList の5行と `NonEmptyList.tail` の `composed = none`、`StandardModelSignatures.lean` の p255・p260・p267 が `source0`、p262 が `source9`、p309 が `source5` であることを Lean のソースで確かめ、計画の主張と一致した。

所見12（保証の対応表）と所見13（P3 の対照例）は、表そのものは残っているが、R40.14 の変性の変化と既存の門の試験（新所見 N3）、推論で不変な型引数へ篩が入る形（新所見 N9）が欠けている。後退ではなく、表の欠けとして新所見に分けた。その他の一回目の所見は個別に再検証していないが、読んだ範囲で後退は見つからなかった。

## 2. 新しい所見

### N1【重】R40.35c の「試験用の写し」は、今の試験の基盤と触るファイルの範囲で作れない

- **ファイルと節**: units.md R40.35c（「手順」「触るファイル」）、共通の指示14、R40.01b・.07・.05b・.24・.37 の依存（R40.35c）。
- **問題点**: R40.35c は「R40 の変更後の標準の宣言を試験用のモジュールとして与えた写しの入力を作り（標準のソースは変えない）」とし、触るファイルを `tests/desugar_export.rs` と `tests/desugar_export/` の下の入力に限る。しかし標準のソースは `src/prelude/mod.rs:9` の `pub const STDLIB` に埋め込まれ、統合試験から標準のモジュールを差し替える口は無い（`complete_stdlib`〔`builtins.rs:213`〕も `STDLIB` を読む）。残る道は利用者のモジュールに写しを書く形だが、(1) `List.length`・`Map.fromList` などの組込みは利用者のモジュールで `@builtin` として宣言できない、(2) 通常の関数で精密な結果を書くと、今の規則では本体が篩を示せない（試行 t9: `List.length` の結果と measure の等号が無い。R40.06a: パターンの非空の事実は外側の変数に付かない）、(3) `Refinement.check` で示すと R50 に残す `RefineCheck` に当たる、(4) Range の射影の写しは opaque の欄を Range.bnt の外で取り出せない。したがって、名指しした入力（`interval/` の8入力、生成器の seed 0・965、`named.rs` の `List.map`、derive の例）のほとんどで写しが作れない。作れるのは NonEmptyList の別名（利用者の別名として書ける）程度である。共通の指示14 と五つの単位の依存が R40.35c を待つので、ここで止まると標準を変える単位の全てが取り込めない。
- **修正案**: 次のどちらかを選び、群 X の依頼文と依存を書き直す。(a) R40.35c の目的を「篩が現れる出力の位置（H・S・B・E・T・区間の材料）の網羅」に改め、標準の写しではなく、今の規則で型付けできる利用者の篩付きの関数（引数の篩で受けた値を返す、比較の枝の事実で示す等）で各位置を一度ずつ通す。実際の標準の変更の影響は、すでに各単位の完了条件に名指しした既存の交換試験（R40.14 の `export_batch4_checked_lists` 等）で確かめる。(b) 試験の構成でだけ標準のモジュールの字面を差し替える口を `src/prelude/` に足す。これは本番の API を試験のために増やすことになり（test-audit の「テスト専用の本番 API は増やさない」）、触るファイルも `src/` に広がるので、設計者の判断を要する。推すのは (a) である。
- **確定の種類**: 差し替えの口が無いことは読めば確定。利用者の写しで型付けできない形の範囲は実行で確かめる。

### N2【重】式の型・型引数・区間の材料の篩が持つ `ArgSlot`・`Local` の、Lean の項への写しが決まっていない

- **ファイルと節**: units.md 群 X の冒頭・R40.34・R40.35b、signatures.md 第3.6節、units-lean.md R40-L.11a・.11c、judgments.md J-R40-15。
- **問題点**: 処理系の項の変数は `TermVar::Bound(u32)`・`Local(BindingId)`・`ArgSlot { call: NodeId, index: u32 }` の三種である（`src/types/refine.rs:266`）。呼び出しの結果型は、署名の結果の篩の `Bound` を呼び出しの引数のスロット `ArgSlot` へ写した形で `expr_types` に入る（`src/typeck/calls.rs:3196` の `bind_result`）。一方、Lean の交換の述語の項の変数は de Bruijn の `Term.var (index : Nat)` だけである（`Release/Refinement/TermSyntax.lean:11`）。群 X は「式の型」「型引数」「区間の材料」を新しく扱うので、R40 で精密にする関数の呼び出しの結果を束縛する `bind`（`exchange.rs:2216` の `let ty = self.node_ty(b.id)`）、区間の書き出しで全ての式に付く型（`exchange.rs:1478〜1488` の `located` が `node_ty` を付ける）、型引数に、`ArgSlot` か `Local` を持つ篩が現れる。たとえば `List.length` を精密にした後（R40.01b の (i)）の生成器の入力 `List.length(rest)` と、R40-L.11c の代表「Range の射影の精密な結果を let に束縛する入力」がそれに当たる。ところが、
  - signatures 第3.6節の `fn predicate(&mut self, pred: &Pred) -> Value` と `fn term(&mut self, term: &Term) -> Value` は文脈（`SurfaceSlot` の並び）を受け取らず、`Surface::ty`・`node_ty` も文脈を持たない。`Local` を de Bruijn の番号へ写せない。
  - `ArgSlot` に当たる Lean の項は無い。引数が変数でない呼び出しの結果型を、どの Lean の型として書くかが決まっていない。
  - R40.34 の完了条件「`Term` の全ての構成子を一つずつ出し」は、`Term::Var` の `Local`・`ArgSlot` について満たせず、「書けない構成子が出たら処理系の不具合として止める行」に当たる。
  - 既存の演算子の例外（`exchange.rs:907〜915`。「演算子の結果の関係は、R50 まで交換の版に無い。式の型の位置では基の型で読む」）は、式の位置の関係の篩を基の型で読んで避けている。群 X の「篩を出力時に消す案は置かない」と、この既存の扱いを呼び出しの結果に広げる案とが、どう両立するかが書かれていない。R40.35b はこの例外の扱いを L.11c の結果に委ねているが、問題は演算子に限らない。
- **修正案**: R40.34 の起動前に、写しの方式を独立の判断として決める。候補は、(i) `Local` は文脈で de Bruijn へ写し（`Surface` の型の出力に文脈を渡す。完全署名の変更）、`ArgSlot` は引数が変数ならその変数へ置き換え、そうでなければ Lean の交換の形を広げる（Lean の単位を足す）、(ii) 式の型の位置では、Lean が型の注釈をどう使うか（`bind` の `ty` を束縛の型として使うのか、包含で検査するだけか）を R40-L.11c で先に読み、使い方に合う形にする（基の型で読むなら、Lean が呼び出しの型を tel から計算し直すことの根拠を書き、「篩を消す」の禁止の例外として明示する）、の二つである。どちらでも、R40.34 の依存に R40-L.11c の判断を加え、signatures 第3.6節の署名を決めた形に直す。見込みも直す（Lean の交換の形を広げるなら、R40-L.11 の上端を超える）。
- **確定の種類**: 写しが計画に無いこと、署名に文脈が無いこと、呼び出しの結果型が `ArgSlot` を持つことは読めば確定。Lean がどの形を受理するかは実行で確かめる。

### N3【中】R40.14 の後に落ちる既存の試験2件が、触るファイル・完了条件・保証の対応表に無い

- **ファイルと節**: units.md R40.14、detail.md 第3.7節（NonEmptyList の表）、judgments.md J-R40-4。
- **問題点**: 次の二件は NonEmptyList が名目の opaque record であることを直接確かめている。
  - `tests/declarations.rs` の `checked_lists_hide_representation_and_bind_indices_to_their_list`（約201行）: NonEmptyList の行で、`NonEmptyList.NonEmptyList(first: 7, rest: [])` の構築・更新・表現パターン・自動アクセサの誤りがちょうど `[E0340]` であることを求める。別名化の後は構成子と欄が無くなるので、別の診断になる。
  - `src/typeck/tests/variance.rs` の `inferred_variances_verify`（約442行）: `["NonEmptyList", "CheckedLength", "CheckedIndex"]` を `out.adts` から引いて `opaque.len() == 3` を求め、その型引数が不変であることを確かめる。別名化の後は NonEmptyList が ADT でなくなり、型引数は List と同じく共変になる。
  
  共通の指示2 は触るファイルの外を直さず、共通の指示3 は「拒否の行を減らす」「期待を出力に合わせる」を禁じるので、担当は止まる。また第3.7節の表は名目の境界の消失を書くが、型引数の変性が不変から共変に変わることと、この二件の試験を書いていない。
- **修正案**: R40.14 の触るファイルに二つのファイルを足し、それぞれの NonEmptyList の行を何に置き換えるか（例: 別名の構成子の名前を書くと名前解決の誤りになる行、変性の試験から除き共変を確かめる行）を完了条件に書く。第3.7節に「型引数は不変（`@opaque`）→ 共変（List の別名）」の行を足し、J-R40-4 の BREAKING_CHANGES の項目に含める。R40.01b についても、同じ門の試験の Checked* の行が欄の篩の後もちょうど `[E0340]` になるかを確かめる必要があるので、`tests/declarations.rs` を R40.01b の完了条件に名指しする。
- **確定の種類**: 試験の字面と依存は読めば確定。別名化の後の診断の符号と、Checked* の行で E0474 が加わるかは実行で確かめる。

### N4【中】生成の Skill の出力と文書の例の件数表が、どの単位の触るファイルにも無い

- **ファイルと節**: units.md 共通の指示2・7、checks.md 第2節（`skill_generated`・`--test skill_docs`）。
- **問題点**: 共通の指示7 は標準のソースを変えた単位に `gen_skill` の実行を求め、その出力は `crates/benitoite/skill/references/stdlib/` の下（NonEmptyList.md・index.md など）に書かれ、`skill_generated`・`skill_docs` が検査する。しかし共通の指示2 は触るファイルを単位の節に限り、どの単位の節にもこのディレクトリが無い。また `tests/stdlib_doc_examples.rs:83〜96` はモジュールごとの文書の例の件数（`("Range", [2, 0, 1, 1])`・`("NonEmptyList", [1, 0, 0, 0])` など）を固定しているので、例の数を変える単位はこの表も直す必要があるが、触るファイルに無い。
- **修正案**: 共通の指示2 に「標準のソースを変えた単位は、`gen_skill` の生成物（`crates/benitoite/skill/references/` の生成のファイル）を触るファイルに含める（手で直さない）」と書く。文書の例の数を変えうる単位（.01b・.12・.14・.15・.05b）の触るファイルに `tests/stdlib_doc_examples.rs` を足し、件数を変えたら理由を書くとする。
- **確定の種類**: 読めば確定。

### N5【中】R40.36 の順・範囲・決める担当が食い違う

- **ファイルと節**: units.md R40.36・R40.01b、detail.md 第6.2節・第7.2節（Checked* の行）。
- **問題点**:
  1. R40.01b が R40.36 に依る（R40.36 が先）のに、R40.36 の完了条件 `export_checked_records_match_lean_types`（`Range.minimum` の header の引数の型が Lean の対応と同じ）と `export_corpus_sample_with_refined_stdlib` は、R40.01b の後の篩付きの Checked* を前提にする。R40.36 の時点の標準には篩が無いので、写しの方法（N1 と同じく今は無い）を書かない限り、試験は空振りになる。
  2. Lean の `checkedIntegerType`・`checkedLengthType`・`checkedIndexType` は record 全体の述語を持つ篩付きの data である（`StandardSafeContracts.lean:32〜41`）。処理系は record の篩を `record_refinements` に置き、型には `Ty::Refined` を出さない（detail 第7.2節の記述どおり）。したがって Lean と同じ型を出すには、標準の header だけでなく、利用者の header（`batch4/checked-lists.bnt` の `lengthSummary(value: Range.CheckedLength[Integer])` など）・式の型・型引数の Checked* も同じ形へ写す必要がある。群 X の原則「出どころで出力を分けない」に照らすと、R40.36 の範囲が標準の header に限られているのは狭い。
  3. 形の決定を R40.36 に置いているが、Lean の担当は第2段で R40-L.11c（Range の射影の精密な結果を let に束縛する代表。引数は Checked*）を R40.36 より前に行い、その JSON で形を先に選ぶことになる。
- **修正案**: Checked* の写しの形を R40-L.11c（又は新しい Lean の局所例）で決め、R40.36 はそれに従うとする。R40.36 を R40.01b の後へ移すか、R40.36 の試験を R40.01b の完了条件へ移す。範囲を「Checked* の型が現れる全ての位置」にする。
- **確定の種類**: 読めば確定。

### N6【中】Lean の局所確認と Rust の出力の JSON が、互いに「相手と同じ」を求めて循環している

- **ファイルと節**: units-lean.md R40-L.11a・.11b（完了条件1）・.11c、units.md R40.34・.35a・.35b。
- **問題点**: R40-L.11b の完了条件1 は「R40.34・.35a が出す JSON と同じ字面の入力」を求め、R40.35a は R40-L.11b に依り「R40-L.11b の `#guard` と同じ JSON」を求める。R40-L.11a と R40.34、R40-L.11c と R40.35b も同じ形である。どちらを正にするかが書かれていないので、先に動く Lean の担当は Rust の出力を見ずに字面を作ることになり、後の Rust の担当が食い違いに出会ったときにどちらを直すかが決まらない。共通の指示8 の「期待は Lean の定義を読んで書き、実装の出力から写さない」とも関係する。
- **修正案**: 正を Lean の側（`#guard` の入力の字面。signatures 第3.6節に例として写す）とし、Rust の試験はその字面を期待として読む、と書く。食い違ったら Rust を直し、Lean の形が `decodeTy` と矛盾するなら止める。
- **確定の種類**: 読めば確定。

### N7【中】（J-R40-2 案 A のとき）群 F の `List.concatenate` は、交換の書き出し自身が篩の無い型で合成している

- **ファイルと節**: units.md 群 F の R40.30、detail.md 第7.1節（群 F の「concatenate（1）」）。
- **問題点**: リストのリテラルの展開（`[a, ..rest, b]`）の書き出しは、`Benitoite.List.concatenate` の束縛を引き、型を `{"fn":{"params":[list_ty,list_ty],"ret":list_ty,"eff":[]}}` と篩の無い形で合成する（`exchange.rs:1638〜1664` の `concat_ty`）。R40.30 で `concatenate` を `L(r) = L(xs) + L(ys)` に精密にすると、合成した型が Lean の p256 の署名とずれる。R40.30 の触るファイルに `exchange.rs` は無い。また第7.1節の通常の試験の「concatenate（1）」は、この書き出しのソースの字面を数えたもので、入力からの参照ではない。
- **修正案**: R40.30 に、展開の `concat` の型を scheme から群 X の写しで出す変更と、展開を持つ入力の交換試験を名指しで足す。第7.1節の注に、この1件が書き出しの側の参照であることを書く。
- **確定の種類**: 合成の字面は読めば確定。Lean 側との食い違いの出方は実行で確かめる。

### N8【中】（J-R40-5 案 A のとき）リテラルの長さの事実の実装の形によっては、交換の書き出しが panic する

- **ファイルと節**: units.md R40.15、群 X の冒頭。
- **問題点**: 交換の書き出しは、リストのリテラルの式の型を `let Ty::Con(_, ts, _) = …expr_types.get(v.id)… else { panic!("list type") }` で分解する（`exchange.rs:1615`）。同じく篩の無い型を前提に分解する箇所が、関数名の辞書（1401行）・ラムダ（1675行）・補間（1778行）・record の更新の基（1861行）・try の戻り（1894行）にある。リテラルの長さの事実を式の型の篩として入れると、リストのリテラルを持つほぼ全ての交換の入力が panic する。R40.15 の完了条件には他の標準の単位と違って `desugar_export` の全件が無く、依存にも R40.35c が無い。
- **修正案**: R40.15 の完了条件に `desugar_export` の全件を足す。事実を式の型でなく篩の文脈（`refine_ctx`）で持つか、式の型にするなら群 X の依頼文に上の分解の箇所を列挙し、篩の基で読む変更を R40.35b に含める。
- **確定の種類**: 分解の字面は読めば確定。R40.15 の実装の形は実行で確かめる。

### N9【中】精密な結果の篩が、推論で不変な位置の型引数へ入る形の確認が無い

- **ファイルと節**: checks.md 第10節（P3 の対照例）、judgments.md J-R40-11。
- **問題点**: 第10節の行7・9は、書いた篩付きの型を Map の鍵・Set の要素へ渡す形である。R40 で精密にする関数の結果（`List.map`・`List.length`・`Map.fromList`・Range の射影など）を、不変な位置を持つ型（`Reference`・Map の鍵・Set の要素）の構築へ直接渡し、後で別の値を書く形（例: `bind r <- Reference.new(value: List.map(xs: xs, f: g))` の後に `Reference.set(r, [])`、`Set.fromList([List.length(a)])` を `Set[Integer]` の引数へ渡す）は無い。型引数の解が結果の篩を取り込むと、今受理される既存のプログラムを断ることになり、J-R40-11 の「既存のプログラムの受理を狭める」に当たる。`strip_refined`（`calls.rs:2350`）は結果の形の単一化で篩を外すが、型引数の解に篩が入らないことは読んだ範囲では確かめられなかった。
- **修正案**: 第10節に上の形の行を足し、R40.07・.08・.09・.12 の完了条件に入れる（期待は Lean の型引数の推論の規則を読んで決める）。狭まると分かったら J-R40-11 に行を足す。
- **確定の種類**: 表に行が無いことは読めば確定。振る舞いは実行で確かめる。

### N10【軽】positions.py の数え方の限界

- **ファイルと節**: `r40/plan-scripts/positions.py`、results.md 第10.1節。
- **問題点**: 呼び出しは `名前(` の字面だけを数え、括弧の無い関数の値・パイプの形を数えない。利用者の header は NonEmptyList だけを数え、Checked*（N5）を数えない。今回 grep で、交換の試験の入力の160ファイルに括弧の無い参照が0件であることを確かめたので、表の結論への実害は無い。
- **修正案**: 台本の冒頭の説明に上の限界を書く。Checked* の型を持つ利用者の header の列を足す。
- **確定の種類**: 読めば確定。

### N11【軽】利用者向けの文書の更新を受け持つ単位が無い

- **ファイルと節**: units.md R40.14・R40.28。
- **問題点**: `docs/reference/benitoite.md:2504` は NonEmptyList と Range の包みを「opaque」で E0340 と書き、2539行は NonEmptyList の説明である。R40.14 の後は NonEmptyList について誤りになる。R40.28 の触るファイルは `docs/design/` と用語集だけである。
- **修正案**: R40.28 の触るファイルに `docs/reference/benitoite.md` の該当の節を足す（日本語の訳はリリースのときの決まりのまま）。
- **確定の種類**: 読めば確定。

### N12【情報】通常の標準の関数の header は、Lean の実入口で信頼される

- **ファイルと節**: units.md R40.05b・R40.08 の P1、units-lean.md R40-L.11b。
- **内容**: `CheckInput.lean:393` は交換で渡された標準の関数の header を `trustedFuns` としてそのまま使う。合成表に宣言を持つ関数（`List.map` の b103 など）では、処理系の header が Lean の宣言と一致することは、各単位の「署名が Lean と一致する」試験（例 `list_map_filter_signatures_match_lean`）と、R40-L.11b の一つの対応の例でだけ確かめられる。合成表に行の無い Property の新しい関数（R40.05b）は、header も本体も Lean で照合されず、P1 は処理系の型検査が本体から header を示すこと（共通の指示9 の四件）に依る。R40.05b の P1 の欄にこの経路を書くと、レビューで「Lean が Property を検査する」と誤読されにくい。

### N13【軽】局所の不整合

- detail.md 第11.3節の最初の行が「再開2の処置の確認」のままである（今は再開3の後のこのレビュー）。
- R40.02・.09・.15a・.15・群 F の「依存」に R40.35c が無い一方、R40.07・.01b・.05b・.37 には有る。取り込みは共通の指示14 が縛るので実害は無いが、依存の欄の書き方を揃えると取りまとめの起動表が読みやすい。

## 3. J-R40-1〜18 の評価

| 判断 | 推す案 | 評価 |
|---|---|---|
| J-R40-1 | A | 妥当。依頼文に「実入口と表の定義を独立に照合する」観点を書く条件も妥当 |
| J-R40-2 | A | 妥当。N7 を R40.30 に加えること |
| J-R40-3 | B | 妥当。R40.01a の試験で確かめ、合わなければ問い直す構成でよい |
| J-R40-4 | A | 妥当。BREAKING_CHANGES に型引数の変性の変化（N3）を含めること |
| J-R40-5 | A | 妥当。ただし N8 の条件（交換の書き出しの扱い）を R40.15 に入れること |
| J-R40-6 | A・推す順 | 妥当 |
| J-R40-7 | B | 妥当。書ける形を狭める案 A を J-R40-11 で独立に示している |
| J-R40-8 | 上の案 | 妥当。番号は R40.06b の起動前に固める構成でよい |
| J-R40-9 | #16 B・#17 A | 妥当。#17 の「値全体の一致と呼ばない」の条件もよい |
| J-R40-10 | このとおり | 妥当 |
| J-R40-11 | 一覧 | 三区分の分け方は妥当で、書ける形を狭める判断は独立の問いになっている。N9 で狭まると分かった場合の行と、NonEmptyList の名目の境界の撤廃に伴う変性の変化の行を足すとよい |
| J-R40-12 | B | 妥当。主な定理の規則を変えるので独立に問う構成でよい |
| J-R40-13 | A | 妥当。今の入口を先に確かめてから規則を変える順でよい |
| J-R40-14 | a | 妥当 |
| J-R40-15 | A | 方向は妥当（案 B・C の却下の理由もよい）。ただし N1（写しの方式）と N2（`ArgSlot`・`Local` の写し）を決めるまで、案 A の範囲と見込みは確定しない。とくに「篩を出力時に消す案は置かない」と既存の演算子の例外の関係を、独立の問いとして設計者に示すべきである |
| J-R40-16 | a | 妥当 |
| J-R40-17 | a | 妥当 |
| J-R40-18 | A | 妥当。L.12a・.12b の分け方と触るファイルも合っている |

## 4. 実装できる粒度

- 群 A（.01a・.04・.05a・.06b・.06c・.06d）と Lean の第1段（R40-L.00・.03a・.01a1〜.01c）、R40.11・.17〜.19 は、依頼文と詳細だけで実装でき、完了条件は完全名と `--exact` で機械的に確かめられる。
- 群 X は N1・N2 のため、今の依頼文では担当が R40.34 の `Term::Var` か R40.35c の写しで止まる見込みが高い。
- R40.14 は N3、標準を変える全ての単位は N4 のため、触るファイルの外の変更で止まる。
- R40.36 は N5 のため、試験が空振りになるか、Lean の担当と形の決定が二重になる。

## 5. 見込み

detail 第11.1節を単位の欄から積み直した。Rust 36単位（A 390〜570分、X 255〜360分、B 450〜660分、C 135〜195分、D 345〜495分、E 120〜195分）は 28時間15分〜41時間15分、Lean の必須12単位は 9時間〜14時間45分、レビューの処置 6〜15時間を足して必ず行う分は 43時間15分〜71時間で、記載と一致する。推す案の組合せ 56時間30分〜93時間15分（.08c を含めて上端 95時間15分）と全て案 A 61時間〜102時間15分も一致する。済み・残り・判断の三欄は分かれている。

ただし N1・N2・N3・N5・N7 の処置で、群 X（写しの方式の変更、文脈を渡す署名の変更、Lean の交換の形を広げるなら Lean の単位の追加）と R40.14・R40.36 の作業が増える。Lean の交換の形を広げない場合でも、群 X と R40.14 で数時間の増加を見込み、広げる場合の増加は R40-L.11c の読みの結果が出るまで不明とするのが正確である。

## 6. 総合の判定

**条件付き可**。群 A のうち標準のソースを変えない単位（R40.01a・.04・.05a・.06b・.06c・.06d）、R40.11、Lean の第1段（R40-L.00・.03a・.01a1・.01a2・.01b・.01c）と R40-L.11a は、今の依頼文のまま起動してよい。群 X とそれに依る単位（標準の宣言に篩を置く全ての単位を含む）は、次の条件を満たすまで起動しない。

着手の前に直す条件:

1. N1: R40.35c の方式を、今の試験の基盤で作れる形に改める（推す案 (a)）か、設計者の判断で差し替えの口を足す。依存と共通の指示14 をそれに合わせる。
2. N2: `TermVar::Local`・`ArgSlot` を Lean の項へ写す方式を、R40-L.11c の読みを先に置いて独立の判断として決め、signatures 第3.6節の署名と R40.34 の依存・完了条件を直す。既存の演算子の例外との関係を書く。
3. N3: R40.14（と R40.01b）の触るファイル・完了条件・第3.7節に、二件の既存の試験と変性の変化を入れる。
4. N4: 生成の Skill の出力と `tests/stdlib_doc_examples.rs` を、標準を変える単位の触るファイルに含める。
5. N5・N6: R40.36 の順と範囲、Checked* の写しの形の決定の担当、Lean と Rust の JSON の正の向きを決める。

N7〜N9 は、該当する単位（R40.30・R40.15・R40.07〜.12）の起動までに直せばよい。N10〜N13 は進めながら直してよい。

## 処置の確認（2026-11-19）

### 対象と方法

- 対象のコミット: `bdd0c1ce86991e3f89a051eec4794dcd01bf6962`（`git rev-parse HEAD`）。前回の対象は `4c9549bee`。処置は [RV-R40-plan-handling-4.md](RV-R40-plan-handling-4.md)。
- 読んだ範囲: 処置の文書の全文、`git diff 4c9549bee HEAD -- r40` の units.md・units-lean.md の追加行、新しい units-x.md の全文、judgments.md の J-R40-19・20、signatures.md 第3.6節、checks.md 第10節の行13〜18、detail.md 第7.3節と第11.1節の見込みの行。Lean は `S/CheckInfer.lean` の `dropBound`・`outerType`・`closeCallResult`（64〜87行）、`bindValue`（117〜122行）、`coerceExpr`、`inferExprsFuel`（644〜655行）、束縛の検査 `.bind _ t e rest`（778〜783行）、候補の `inferExprCandidates`・`inferBlockCandidates`・`inferBlockExpectedCandidates`（1083〜1170行）、`S/CheckOuterValues.lean` の `Slot.retainable`・`retainableLayer`・`slots`・`valueSlotsFree`・`closeLayers`・`eligible`・`outerValues?`、`ValueBindingRelation.lean` の `bindingRelationEnabled`。Rust は `CheckedProgram`（`src/pipeline.rs:40`）・`TypeckOutput` の公開の欄・`core_ir::Program::schemes`（`src/ir/core_ir.rs:575`）、`exchange.rs` の `assert_eq!(core.schemes…)`（3285・3486行）。
- 確かめた方法: 前回と同じく読むだけ（git の書き込み、ビルド、サブエージェントの起動はしていない）。

### N1〜N13 の判定

| 所見 | 判定 | 根拠 |
|---|---|---|
| N1【重】R40.35c の写し | **閉じた** | J-R40-20 の案 A は今の基盤で実装できる。`CheckedProgram` の `types`、`TypeckOutput` の `decl_types`・`expr_types`・`type_args`、`core_ir::Program` の `schemes` はどれも公開の欄で、検査済みのプログラムは所有の値として得られる。標準の写しを捨て、位置の網羅と各単位の作業木の名指しの試験に分けた構成は筋が通る。残る細部は新所見 C1 |
| N2【重】`ArgSlot`・`Local` の写し | **一部** | 写しの方針（文脈を渡す署名、`Local` を de Bruijn へ、Lean の閉じ方に合わせる、R40-L.11c で先に読む、R40.34 が L.11c に依る）と、案 B の却下の理由は正しい。しかし、写しの規則の字面と推す理由が Lean の定義と合っていない（新所見 C2）。行18 の置き場所も遅い（新所見 C3） |
| N3【中】R40.14 の後に落ちる二件 | 閉じた | R40.14 の触るファイルと完了条件 (g)・(h)、R40.01b の止める条件、第3.7節の変性の行、J-R40-4 が揃った |
| N4【中】生成物と件数表 | 閉じた | 共通の指示2・7 と五つの単位の触るファイルに入った |
| N5【中】R40.36 | 閉じた | R40.36 を R40.01b の作業木で続けて一回で取り込む形にし、範囲を全ての位置に広げ、形の決定を R40-L.11d（依存 R40-L.11c・R40-L.01c）へ移した。共通の指示14 にも書かれた |
| N6【中】JSON の正の向き | 閉じた | 群 X の冒頭、R40-L.11a〜.11d、signatures 第3.6節で Lean の `#guard` の字面を正とした |
| N7【中】`concat_ty` | 閉じた | `concat_ty` は `located_type`（1490行）を通り、`record_origins` が偽なら捨てられるので、影響が区間の材料に限られるという処置の読みは字面と一致する |
| N8【中】分解の6か所 | 閉じた | 群 X の冒頭に列挙され、R40.35b の (d) と R40.15 の完了条件・依存に入った |
| N9【中】不変な型引数 | 閉じた | checks 第10節の行13〜17 と、R40.07・.08・.09・.12・.01b の完了条件に入った |
| N10〜N13 | 閉じた | positions.py の説明と列、R40.28 の触るファイル、第4節・R40.05b・R40.08 の P1、第11.3節と依存の欄が直った。ただし第7.3節に新しい不整合がある（新所見 C4） |

### J-R40-19 の案 A の「Lean と同じ位置で落とす」は Lean の定義と同じか

結論: 方向は正しいが、群 X の冒頭の規則の字面（「Lean が項を作る形の引数ならその項へ置き換え、それ以外の `ArgSlot` を参照する層は落とす」）と、推す理由（「Lean 自身が同じ位置で同じ層を落とすので、写した型は Lean の推論した型の上界になる」）は、Lean の定義をそのまま言い表していない。読み違えたまま実装すると、層を黙って落とすか、逆に Lean が持たない層を残す。

1. **束縛の型は Lean が計算しない。** `.bind _ t e rest`（`CheckInfer.lean:778〜783`）は、書き出した型 `t` を後の文脈に入れ（`Γ.extend t`）、e の推論した型 `se.type` を `coerceExpr … se t` で `t` へ寄せる。`closeCallResult` が決めるのは `se.type` だけである。したがって「Lean が同じ位置で落とす」は、束縛の型については「書き出す `t` を、Lean の優先の候補（`bindingMode = related`・`closeValues = true`）の `closeCallResult` の結果と同じ型にする」と言うのが正確である。同じなら `coerceExpr` は最初の分岐（`rawTyEq`）で成り立つ。
2. **層を残す条件は「項があるか」だけではない。** 優先の候補の `outerValues?`（`CheckOuterValues.lean:119〜125`）は、まず型全体で `eligible`（引数の数の一致と、基の型の中に引数のスロットが無いこと〔`valueSlotsFree`〕）を求め、満たさなければ `outerType` で引数を参照する全ての層を落とす。満たすときは層ごとに `retainableLayer`（同27行）を判定する。`Slot.retainable`（同19〜26行）は、引数の型に sort があり項がある場合でも、`bindingRelationEnabled`（`ValueBindingRelation.lean:10`。`target` の sort は常に偽、data は構成子が要る）が偽なら、その層がその引数を参照しないことを求める。真なら `ValueSlot.retainableAt` の位置の条件を求める。関数の型のように sort を持たない引数を参照する層は落ちる。項は `bindValue` が `bindingAt?` で作る（同117〜122行）。
3. **実入口は候補を後戻りする。** `inferExprCandidates`・`inferBlockCandidates`・`inferBlockExpectedCandidates`（1083〜1170行）は、優先の候補が検査に通らなければ、式やブロック全体を `closeValues := false`（`outerType` で全て落とす）、さらに `ordinary`（項を作らない）で推論し直す。演算子の関係も `operatorRelations := false` で後戻りする。書き出した `t` が優先の候補の閉じ方で強いと、後戻りした候補の `se.type` は `t` より弱く、`coerceExpr` は値でない呼び出しについて包含を示せない。R40 の前は束縛の型に呼び出しの篩が無かったので、後戻りの候補で受理されていたプログラムを、R40 の後の書き出しで Lean が断る形がありうる。

この食い違いは、処理系の受理を広げる誤り（P1 の違反）ではない。処理系の受理は書き出しに依らないからである。食い違いは Lean が断る形で現れるが、R40 の通常の交換試験は Lean を走らせないので、R40 の中で見つけられるのは R40-L.11c の `#guard` だけであり、残りは R50 の F-CONN まで見えない。そのため、写しの規則を Lean の定義の名前で固定し、試験で落とす層を一行ずつ期待として確かめることが要る（C2 の修正案）。

### 新しい所見

#### C1【軽】R40.35a の写しは `core.schemes` も書き換える必要がある

- **ファイルと節**: units-x.md R40.35a の完了条件、群 X の冒頭「試験の方式」の (2)。
- **問題点**: `named_stdlib_declarations` は `assert_eq!(core.schemes.get(d.binding), Some(scheme))`（`exchange.rs:3486`）で、`decl_types` と脱糖の後の `schemes` の一致を確かめる。演算子の書き出しにも同じ確かめがある（3285行）。R40.35a の手順は `types.decl_types` だけを書き換えるので、このままでは assert で止まる。
- **修正案**: 書き換えの写しを「`types.decl_types` と `core.schemes` の同じ束縛の両方」と書く。片方だけを変えて assert を外す形は置かない。
- **確定の種類**: 読めば確定。

#### C2【中】J-R40-19 の写しの規則と推す理由を Lean の定義の名前で書き直す

- **ファイルと節**: units-x.md 群 X の冒頭「変数の写し」、judgments.md J-R40-19 の案 A と推す理由、signatures.md 第3.6節の `predicate`・`term` の戻り値、units-lean.md R40-L.11c の読むもの、units-x.md R40.34 の完了条件 (b)。
- **問題点**: 上の節の 1〜3 のとおり。加えて、signatures 第3.6節の `predicate`・`term` は、写せない理由を区別せず `None` を返し、呼び出し側は層を落として数える。束縛の引き違いのような写しの不具合でも `None` になり、層が黙って落ちる。R40.34 の (b) の行は落ちる形を一つずつ持つが、落ちた層の数を期待として固定するとは書かれていない。
- **修正案**:
  1. 群 X の冒頭の規則を「書き出す型は、Lean の優先の候補の `closeCallResult` が返す型と同じにする。すなわち `eligible` が偽なら `outerType` と同じく引数を参照する全ての層を落とし、真なら層ごとに `retainableLayer`（`Slot.retainable`・`bindingRelationEnabled`・`ValueSlot.retainableAt`・`predFree`）で残すかを決め、残す層の引数のスロットを `bindValue` の項へ置き換える」と書く。J-R40-19 の推す理由も、「束縛の型は書き出した型を Lean が文脈に使い、優先の候補の推論した型と同じなら包含が反射で成り立つ」に改める。
  2. R40-L.11c の読むものに `eligible`・`valueSlotsFree`・`closeLayers`・`retainableLayer`・`Slot.retainable`・`bindingRelationEnabled`・`ValueSlot.retainableAt`・`bindingAt?` を名指しし、表の行に引数の sort（整数・List・構成子のある data・`target`・関数）と、基の型がスロットを参照する形（`eligible` が偽）を入れる。
  3. R40-L.11c の `#guard` に、優先の候補が検査に通らず `closeValues := false` か `ordinary` へ後戻りするブロックの中に精密な呼び出しの束縛を置く形を一つ足し、書き出した型で受理されるかを確かめる。断られるなら、その形の書き出しの規則（後戻りの候補の閉じ方に合わせるか）を J-R40-19 の問いとして返す。
  4. signatures 第3.6節の戻り値を、落とす理由を区別する形（例: 「Lean の規則で落とす層」と「写しの失敗」）にし、前者だけを落として数え、後者は処理系の不具合として止める。R40.34 の (b) と R40.35b の試験は、入力ごとに落ちる層の数を R40-L.11c の表から期待として書く。
- **確定の種類**: Lean の定義と計画の字面の食い違いは読めば確定。後戻りの候補の下で書き出した型が受理されるかは実行で確かめる。

#### C3【中】行18 の処理系の側を、精密な呼び出しの結果が最初に現れる単位へ移す

- **ファイルと節**: checks.md 第10節の行18、units.md R40.02・R40.07・R40.01b・R40.08。
- **問題点**: 行18 は、処理系が値でない引数の `ArgSlot` の事実で受理し、Lean が層を落として断る形（P1 の差）を探る行で、処理系の側を R40.08 に置いている。しかし、引数を参照する精密な結果は R40.02（`List.head`・`tail` の組込みの表）、R40.07（`append`）、R40.01b（A1b の (i) の `List.length`）で先に現れる。共通の指示14 と P1 の原則は「どの単位の後も」なので、R40.08 まで待つと、その前の三つの取り込みの後に差が残りうる。
- **修正案**: 行18 の処理系の側を、R40.02・R40.07・R40.01b の各完了条件に、その単位の関数で書いた形として入れる（例: `bind t <- List.tail(List.append(xs: xs, x: 1))` の後に `List.length(xs)` との等号を要する呼び出し）。R40.08 の行はそのまま残す。R40-L.11c の `#guard` の入力も同じ形にそろえる。
- **確定の種類**: 割り当ての食い違いは読めば確定。差があるかは実行で確かめる。

#### C4【中】第7.3節の「起動してよい単位」の一覧が依存の欄と食い違う

- **ファイルと節**: detail.md 第7.3節、units.md R40.02・R40.15a、units-lean.md R40-L.11a・.02b1・.02b2。
- **問題点**:
  1. R40.02 と R40.15a を「起動はできるが取り込みは群 X の後」に置いているが、両者の依存の欄には R40.06b が「取り込みの条件」の注記なしに入っており、R40.06b は同じ表で J-R40-8・J-R40-17 の回答を待つ単位である。さらに R40.02 の節は「J-R40-14 の推す案 a で決め直した（回答が案 b なら、この節を書き直してから起動する）」と書いており、J-R40-14 の回答を待つ。
  2. R40-L.11a を「判断を待たない」に置いているが、同じ表は R40-L.11b〜.11d を J-R40-15 の回答待ちにしている。R40-L.11a も J-R40-15 の案 A の単位であり、扱いが揃っていない（30〜45 分の読みと `#guard` なので、案に依らず役に立つとして先に起動するなら、その理由を書けばよい）。
  3. R40-L.02b1・.02b2 は依存が R40-L.02a・.02b1 だけで判断を待たない（D33 は決定済み）のに、一覧に無い。
- **修正案**: R40.02 を「判断の回答を待つ」（J-R40-14、と R40.06b を通して J-R40-8・17）へ移す。R40.15a は、足す非公開の宣言 `List.getFront` が篩を持たないので在庫に影響しないなら依存から R40.06b を外して起動可に残し、外さないなら待つ側へ移す。R40-L.11a には先に起動する理由を書くか待つ側へ移す。R40-L.02a の行を R40-L.02a → .02b1 → .02b2 にする。
- **確定の種類**: 読めば確定。

### J-R40-19・J-R40-20 の推す案の評価

| 判断 | 推す案 | 評価 |
|---|---|---|
| J-R40-19 | A | 方向は妥当。案 B の却下の理由（束縛の型は Lean の後の文脈の型なので、基の型にすると Lean が自分で導く事実を失い、処理系の受理を Lean が断る）は Lean の定義と一致する。案 C を R40 の範囲外とし、案 D を既存の試験を外すことになるとして推さないのも妥当である。ただし推す理由の字面と写しの規則は C2 のとおり直す必要がある |
| J-R40-20 | A | 妥当。公開の欄で写しを作れることを確かめた（C1 の `core.schemes` を含める）。案 B を test-audit の原則で推さないこと、案 C の切り分けが遅れるという評価も妥当である |

### 見込み

detail 第11.1節を単位の欄から積み直した。Rust の36単位は 30時間15分〜45時間15分（群 X 330〜495分、群 B 480〜750分、群 E 135〜210分と、変わらない群 A・C・D）、Lean の必須の13単位は 9時間45分〜16時間、必ず行う分は 46時間〜76時間15分である。J-R40-2 の案 A は 8時間45分〜14時間（群 F 180〜255分）、推す案の組合せは 59時間45分〜99時間15分、全て案 A は 64時間15分〜108時間15分で、どれも記載と一致する。C2 の 3（後戻りの候補の `#guard`）と C3 の行は、R40-L.11c と三つの単位にそれぞれ 15〜30 分ほどを足す見込みである。

### 処置の確認の判定

**条件付き可**。第7.3節のうち C4 に当たらない単位（R40.01a・R40.04・R40.11、Lean の R40-L.00 → .03a → .01a1 → .01a2 → .01b → .01c、R40-L.02a → .02b1 → .02b2）は、今のまま起動してよい。群 X とそれに依る単位は、次を直してから起動する。

1. C2: 群 X の冒頭の写しの規則、J-R40-19 の推す理由、signatures 第3.6節の戻り値、R40-L.11c の読むものと `#guard`、R40.34・R40.35b の期待を、Lean の `eligible`・`retainableLayer`・`Slot.retainable`・`bindingRelationEnabled` と候補の後戻りに合わせて書き直す。
2. C3: 行18 の処理系の側を R40.02・R40.07・R40.01b の完了条件に入れる。
3. C4: 第7.3節の R40.02・R40.15a・R40-L.11a・R40-L.02b1・.02b2 の扱いを依存の欄と揃える。

C1 は R40.35a の起動までに直せばよい。

## 処置の確認（二回目、2026-11-19）

### 対象と方法

- 対象のコミット: `93171a2afb4b2e0896cc6c11e3b05ded746e5d4f`（`git rev-parse HEAD`）。前回の対象は `12d8cfd1a`。処置は [RV-R40-plan-handling-4.md](RV-R40-plan-handling-4.md) の末尾の「処置の確認への対応」。
- 読んだ範囲: `git diff 12d8cfd1a HEAD -- r40` の units-x.md・signatures.md・judgments.md の差分の全て、units-x.md 群 X の冒頭「変数の写し」の (1)〜(5)、units-lean.md R40-L.11c、checks.md 第10節の行18、units.md の R40.02・.07・.01b・.17〜.19 の該当の欄、detail.md 第7.3節と第11.1節、新しい台本 `plan-scripts/startable.py`。Lean は R40-L.11c が引く `S/CheckValueBinding.lean:128`（`bindingAt?`）、`L/ValueSlotSyntax.lean:12`（`predFree`）・`39`（`retainableAt`）、`L/ValueBindingRelation.lean:10`（`bindingRelationEnabled`）を開いて確かめた。前回読んだ `S/CheckInfer.lean`・`S/CheckOuterValues.lean` の定義と照らした。
- 確かめた方法: 読むだけ。`startable.py` は `python3 -I` で実行した。git の書き込み、ビルド、サブエージェントの起動はしていない。

### C1〜C4 の判定

| 所見 | 判定 | 根拠 |
|---|---|---|
| C1【軽】`core.schemes` | 閉じた | 群 X の冒頭「試験の方式」の (2) と R40.35a の完了条件が、`types.decl_types` と `core.schemes` の同じ束縛の両方を書き換える形になった。3285・3486行の `assert_eq!` を名指しし、assert を外す形を置かないと書かれている |
| C2【中】J-R40-19 の規則と推す理由 | 閉じた | 下の節のとおり、Lean の定義と一致する |
| C3【中】行18 の置き場所 | 閉じた | 行18 が R40.02（`List.tail`・`head`）・R40.07（`List.tail(List.append(..))`）・R40.01b（`List.length`）・R40.08 の各単位の関数で書いた形になり、R40-L.11c の (4) の入力も同じ形にそろった。R40.02 と R40.07 の見込みにも入った |
| C4【中】第7.3節 | 閉じた | `startable.py` を実行して、第7.3節と処置の文書の一覧（Rust: R40.01a・.04・.11・.17 → .18・.19、Lean: R40-L.00 → .03a → .01a1 → .01a2 → .01b → .01c と R40-L.02a → .02b1 → .02b2）を再現した。R40.02（J-R40-14 と R40.06b）、R40.15a（R40.06b）、R40-L.11a（J-R40-15）は待つ側へ、R40-L.02b1・.02b2 は起動できる側へ移った。R40.15a の依存から R40.06b を外さない理由（R40.03 の篩付きの宣言を作業木へ写して使う）も書かれた |

### C2 の書き直しは Lean の定義と合っているか

合っている。前回の確認の三点と照らした結果は次のとおりである。

1. **束縛の型**: 規則の (2) は「束縛の型 t は Lean が計算せず、書き出した型を後の文脈に使う（`Γ.extend t`）。`closeCallResult` が決めるのは `se.type` だけ」と書き、書き出す型を優先の候補（`related`・`closeValues = true`）の `closeCallResult` の結果と同じにするとした。`.bind _ t e rest`（`S/CheckInfer.lean:778〜783`）の字面と一致する。推す理由「書き出した型が優先の候補の推論した型と同じなら、`coerceExpr` の包含は最初の分岐（`rawTyEq`）で反射として成り立つ」も、`coerceExpr` の最初の分岐（`rawTyEq … s.type target && rawEffEq …` なら `s` をそのまま返す）と一致する。
2. **層を残す条件**: 規則の (3) は、`eligible`（引数の数の一致と `valueSlotsFree`）が偽なら `outerType` と同じく引数を参照する全ての層を落とし、真なら `closeLayers` が層ごとに `retainableLayer` で決め、`Slot.retainable` は sort と項があり `bindingRelationEnabled` が真なら `ValueSlot.retainableAt`、それ以外は `ValueSlot.predFree` を求める、と書く。`outerValues?`・`closeLayers`・`Slot.retainable`（`S/CheckOuterValues.lean:19〜26`・`99〜125`）と一致する。`bindingRelationEnabled` の場合分け（`target` は偽、data は構成子が要る）と、sort を持たない関数の型の引数を参照する層が落ちることも、`ValueBindingRelation.lean:10〜14` と `Slot.retainable` の最後の分岐（`| _, _ => ValueSlot.predFree slot.index p`）と一致する。残す層の置き換えを `bindValue` の項（`bindingAt?`）とする点も、`slots`（`value := (terms.reverse[i]?).join …`）と一致する。
3. **候補の後戻り**: 規則の (4) と J-R40-19 の案 A は、`closeValues := false`・`ordinary`・`operatorRelations := false` への後戻り（1083〜1170行）を名指しし、後戻りの候補の推論した型が書き出した型より弱いことがある形を R40-L.11c の (3) の `#guard` で確かめ、断られたら J-R40-19 の続きとして問う、とした。食い違いは処理系の受理を広げず、Lean が断る形で現れ、R40 の中では R40-L.11c でしか見えないことも書かれた。

`Image::Dropped`（Lean の規則で落とす層: `eligible` が偽、`retainableLayer` が偽、文脈の外の `Local`）と `MappingError`（文脈に無い束縛を指す、写せない構成子。止める）の区別は、前回の C2 の 4 の求めどおりである。文脈の外の `Local` を落とすことは、ブロックの結果の型を `outerType 1 sr.type` で閉じる Lean の扱い（`CheckInfer.lean` の束縛・ブロックの規則）と一致する。R40.34 の (b)・(d) と R40.35b の (e) は、落ちる層の数（0 を含む）を R40-L.11c の表から期待として書くので、写しの不具合が黙って層を落とす形は試験で捕まる。R40-L.11c の読むものは、前回挙げた名前を全て含み、引いた行（`bindingAt?` の128行、`predFree` の12行、`retainableAt` の39行、`bindingRelationEnabled` の10行）は実在する。

### startable.py の結果と規則

台本の規則（見出しか依存の欄に J-R40-n を含む単位と本文に「J-R40-n の回答」を含む単位は待つ、「未回答なら推す案」は待たない、依存の欄は括弧の外の最初の「。」まで、「（取り込みの条件」と書いた依存と済みの単位は妨げない、推移の閉包、「〜」の範囲の展開）を読み、出力の61行が各単位の依存の欄と一致することを確かめた。たとえば R40.06d は J-R40-16 を自身で待ち、R40.24 は J-R40-15 を自身で待ち、R40.34 は J-R40-19・20 と R40-L.11a・.11c を待つ。

R40.17〜.19 を起動してよいとした根拠は正しい。signatures 第2.5節（123〜129行）は宣言の結果を篩の無い `Boolean` とし、Lean の `API.signature` も `.base .boolean` で、リテラルの引数のときの結果の一致の篩は署名でなく型付けの規則（`S/PredicateRows.lean` の `Entry.result`）が与える。したがって在庫（R40.06b）の篩型の対応を要せず、判断にも依らない（J70-9 は決定済み）。P1 の参照先 p378〜p391 は既に `predicateProvider` を指す（detail 第4節の表）。R40.17 の依存の欄に、式の型に篩が現れるので取り込みは R40.35a〜.35c の後とする理由も書かれた。

### 新しい所見

#### D1【軽】R40.18・.19 を、未取り込みの R40.17 の上で進める作業木と基準が書かれていない

- **ファイルと節**: detail.md 第7.3節（R40.17 → R40.18・R40.19）、units.md R40.18・.19 の依存、checks.md 冒頭の B_WORK の定義。
- **問題点**: R40.17 は群 X の後まで取り込めないので、R40.18・.19 は計画の枝ではなく R40.17 の作業木の上で起動することになる。checks.md は B_WORK を「直前の取り込みの完全 ID」と定めるが、この場合の基準（R40.17 のコミット）と、取り込みの順（R40.17 → .18 → .19 を R40.35a〜.35c の後に順に、又はまとめて）が書かれていない。R40.36 と R40.01b については同じ形を明記している（共通の指示14）ので、扱いが揃っていない。
- **修正案**: 第7.3節か R40.18・.19 の依存の欄に、「R40.17 の作業木の上で続けて行い、B_WORK は R40.17 の最後のコミット。取り込みは R40.35a〜.35c の後に R40.17 → .18 → .19 の順」と書く。
- **確定の種類**: 読めば確定。

#### D2【情報】起動できる Lean の二つの列は、同じファイルを触るので直列に行う

R40-L.01a2・.01b と R40-L.02a は `L/StandardSafeBodies.lean`・`L/PublicNames.lean` と本体の行の3ファイルを共に触る。第6.2節は Lean の担当を一人で直列に動かすとしているので問題は無いが、第7.3節は二つの列を別の行に並べている。二つの担当を並べて起動すると衝突するので、第7.3節に「二つの列は同じ担当が直列に行う」と一言書くと誤読されにくい。

#### D3【情報】呼び出しの結果以外の式の型の位置

規則の (2)・(3) は呼び出しの結果型を出す位置を扱い、文脈を出る束縛の層は `outerType` と同じく落とすとしている。`if`・`match` の合流の型や、J-R40-5 の案 A のリテラルのように、呼び出しでない式の型に篩が現れる位置でも、書き出す型は Lean の優先の候補が推論する型と同じである必要がある。R40-L.11c の (1) の表に `if`・`match` の合流の行を一つ入れておくと、R40.35b と R40.15 の担当が迷わない。

### 見込み

detail 第11.1節を単位の欄から積み直した。Rust の36単位は 31時間〜46時間45分（群 A 405〜600分、群 X 330〜495分、群 B 510〜810分と、変わらない群 C・D・E）、Lean の必須の13単位は R40-L.11c を 75〜120 分として 10時間〜16時間30分、必ず行う分は 47時間〜78時間15分、推す案の組合せは 60時間45分〜101時間15分（.08c を含めて上端 103時間15分）、全て案 A は 65時間15分〜110時間15分で、どれも記載と一致する。

### 二回目の処置の確認の判定

**可**。C1〜C4 は閉じた。J-R40-19 の書き直しは Lean の定義と一致し、`startable.py` の結果と第7.3節は依存の欄と一致する。D1 は R40.18 の起動までに直せばよい。D2・D3 は進めながら書き足してよい。
