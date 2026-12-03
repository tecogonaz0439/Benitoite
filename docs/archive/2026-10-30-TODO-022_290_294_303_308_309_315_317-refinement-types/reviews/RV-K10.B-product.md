# RV-K10.B-product のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 統合の枝 `m014/k10-int` の `14f5f6dcf06dc342f792a73ce22fe2c17ef24fc9`（K10.14 を取り込んだ版）。群 B の製品の差分 `git diff eb72f703e 14f5f6dcf -- crates/benitoite/src` と、共通の書き出し `crates/benitoite/tests/desugar_export/{exchange,program}.rs`。応答器 `proof_queries.rs` は `formal-exchange` の実入口（`cli/formal_check/cycle.rs`）が取り込むので、`body_limits`・`Bundle::body_limit`・上限の照合の部分だけを読んだ。開発用の `examples/binding_relation_inventory.rs` は、通常の出力に漏れないかを確かめる範囲で読んだ。
- 基準: `eb72f703e485850f7349343a6f80359c2ae0e9bb`（群 A の処置を取り込んだ版）
- 方法: 読むだけである。`git diff/show/grep` と、ソース、署名（S01〜S15）、units.md の群 B の各節、detail.md、各単位の results.md を読んだ。cargo・lake は走らせていない。「確かめた」は、読んで確かめたことだけを指す。実行しないと分からない振る舞いには「要確認」と書いた。

## 確かめたこと

- **署名 S01・S12・S13・S15 と S01 の追記のとおりである。**
  - `TypeckOutput` には次の欄と読取りがある。
    - `pub(crate) selected_body_proof_steps: BindingMap<StepLimit>` と `pub fn selected_body_proof_steps(&self, BindingId) -> Option<StepLimit>`
    - 非公開の `used_proof_limit_table: bool` と `pub fn used_proof_limit_table(&self) -> bool`
    - `pub(crate) related_binding_types: NodeMap<Ty>` と `pub fn related_binding_type(&self, NodeId) -> Option<&Ty>`
  - `BindingValue.node: pub(super) NodeId` を置き、`bind_stmt` が `bind.id` を渡す。`ImplFn { id, doc, attrs, decl }` の形も署名どおりである。
  - `TraitDecl`・`MethodSig`・`Body::for_definition`・`check_function`・`function_limit`・`StepLimit`・`program::typed_input`・`exchange_material`・`headers` の署名は変わっていない。
  - `refine_check`・`RefineOutcome`・`OutCtxEntry` は基準でも公開であり、群 B で公開を広げてはいない。
- **選んだ上限の保存（K10.01）は、再試行で黙って上書きしない。**
  - `generate.rs::check_function`（351〜375 行）は、ハンドラの再推論の各巡で `ctx.proof_limit()` を読む。同じ束縛への再記録は等値のときだけ許し、値が違えば `InternalError` を返す。
  - `for_definition` は常に `BodyProof` を作るので、`None` の分岐は不具合のときにしか通らない。
  - 実装メソッドの束縛は `f.decl.id`（`reachable.rs` から渡る）で引く。`register_proof_steps` も `method.decl.id` で登録する。二つの鍵は一致し、同名の別実装を取り違えない。pipeline の試験は、コアの `CoreDef.binding` から引いた値（9,000、9,100、17,000、23,000、100,000、出どころ）を照合している。
  - `used_proof_limit_table` は `check_recorded` が `limits.is_some()` で設定する。低水準の `declarations()` では偽である。
- **実装メソッドの構文・診断・整形（K10.10）は S12 の表と一致する。**
  - `parse_attributes_at` は、名前の診断（E0801・E0807）、重複（E0803）、値の診断（E0201）を出した属性に E0802 を重ねない。
  - 閉じ括弧が欠けた場合にも E0802 を出さない。最初の属性自体が禁止の位置にあれば、その E0802 は残る（型クラスのメソッドの宣言での E0802 と E0803 の組）。
  - トップレベルの経路は振る舞いが変わらない。`missing_close` への書き換えは同値であり、外来の属性の扱いもトップレベルだけに残る。
  - 本体の規則は `BodyRule::Required` のままである。文書コメントは属性の前で取る。
  - 整形は、属性を同じ段に置き、属性と関数の間の空の行を除く。冪等であることを試験が確かめている。
  - E0802 と E0475 の文言（`no_attribute` を含む）は `diag/codes.rs` にあり、Skill の `references/diagnostics.md` は同じ変更で作り直されている。
- **上限の選択と報告（K10.11）は関数と同じ優先順である。**
  - 実装メソッドの属性は、本体の検査の前（`declaration_context` の中）に `proof_steps` へ入り、`function_limit` を通る。そのため、明示の属性が設定と既定に勝つ。
  - 報告の行は `pipeline/proof_steps.rs` の `types.proof_steps` の走査から、そのまま一行ずつ出る。欄の形、`symbol`、名前の位置の `location`、`source: function` は変わらない。
  - E0475 の `attribute_allowed` は、上限を選んだ本体の束縛が `Fn` または `ImplFn` かで分ける。定数などでは偽になる。
- **書き出し（K10.02）は署名どおりである。倍率は書き出しで掛けない。**
  - `selected_surface_limit` は、束縛の種類（関数かメソッドか）、欠落、0、属性と実効値の不一致（`LimitSource::Function(attr.span)` の一致まで見る）を拒む。
  - 利用者の本体（`DefOrigin::User`）にだけ `header.proofSteps`（明示の値）と `effectiveProofSteps` を書く。outOfScope の行には書かない。上位辞書の単位には `null` を書く（RV-K10.A の情報-2 に合う）。
  - `typed_input` は設定表のない検査からの書き出しを拒む。`definitions_recorded` も、設定のモジュールがあれば拒む。
  - 版の数は `program::CORPUS_VERSION = 20` である。
  - `require_eq!` を二つ（メソッドの数）`cfg(test)` の外へ出した。これにより、後の `zip` での取りこぼしを製品でも断る。
  - 応答器は、`Selected`・`Inherited`・`Fixed`（40,960、倍率 1）を分ける。そのうえで `productionLimit` と `comparisonLimit` を一度ずつ照合する。読んだ範囲には、誤りを `continue`・`filter_map`・`unwrap_or` で捨てる形はなかった。
- **束縛型（K10.13・S15）は署名どおりである。**
  - `finish_binding_values` は、新しく関係を作り、しかも元の型にその関係がない場合（`contains_relation` が偽）にだけ、束縛文のノードへ型を保存する。
  - 再記録は等値だけを許し、保存の失敗と不一致は内部の診断にする。`insert` の後の `get` は、`usize` へ変換できない場合の取りこぼしを捉える。
  - `expr_types` には手を触れない。
  - 保存する型は、局所の文脈と義務の `from` に入れる型 `lift(&related)` と同じ値である。
  - `bind_stmt` で注釈のない束縛は `target = t` であり、`a = finalize(t)` は `expr_types[b.id]` と同じである。したがって、関係付きの型は算術の分岐が書いていた型を含む（関係を捨てない）。
  - `collection_binding_type` は注釈付きの束縛だけを扱うので、新しい分岐と重ならない。
  - `Surface::statements_in` の新しい分岐は、`!record_origins`・注釈がない・`Pattern::Var` のときだけ通る。
  - 型は、左辺を積む前の `env` と `refinement_context` で書く。変換の失敗は位置を付けた `Err` にし、元の型で代用しない。
  - `_`・分解パターン・注釈付きの束縛・独立区間の交換は、元の分岐を通る。
- **K10.14 の製品の変更は、振る舞いを変えない。開発用の欄は通常の出力に出ない。**
  - 基準の `check_reachable` は `check_reachable_with_details(entry, fs, CheckRequest::without_overrides(opts)).0` そのものだった。`formal_check.rs` の呼び方の変更は、これと同値である。
  - `binding_inventory` は `CoverageExport` の既定で `None` になり、`Some` にするのは example の `typed_input_with_coverage` だけである。
  - 目印（`$bindingInventory`・`$bindingInventoryExpression`）は `binding_inventory.is_some()` のときだけ入る。それも本体の `s.block` の間だけであり、定数の Surface では入らない。`take_origins` は本体を返す前に、明示の積み重ねで目印を取り除く。
  - typeck には K10.14 の変更がない。`BINDING_INVENTORY_TRACE` は example と、`git archive` の展開先に施す採取用の変更だけにある。
- **規約。**
  - 製品の差分に `unwrap`・`expect`・添字・`as`・`#[allow]`・大域の状態はない。
  - 再帰の深さに関わる新しい走査（`take_origins`）は、明示の積み重ねで書いてある。
  - 処理系の不具合の説明は `text` の外にあるが、これは規約が許す例外である。
  - コメントは日本語で、作業 ID を引いていない。引いた節（02-05「判定の上限と steps の計上」「値の項と束縛の関係」「宣言の検査」「制約の生成」、07-04「交換の形式の版」、01-02「属性（初回リリース版）」「型クラス（初回リリース版）」、02-03「誤りからの回復」、06-03「字下げ」「空の行」、02-06「コア IR」、01-12「型の情報を付けた表層の構文と型付け」）は、すべて設計書に実在する。

## 所見

件数は重 0、中 1、軽 4、情報 4。

### 中

**中-1 篩型の定数の書き出し（K10.03c）を実入口で照合した記録がない。定数の本体の上限も、Rust と Lean で出どころが違う**

- 場所:
  - `crates/benitoite/tests/desugar_export/exchange.rs` の `constant_table_recorded`（6279〜6298 行。`erase_refinements` で照合し、`signature_ty(declared_ty)` で篩付きの型を書く）
  - `crates/benitoite/src/typeck/consts.rs` 65 行（定数の本体は `Body::for_definition` で、所属のモジュールの上限を使う）
  - `crates/benitoite/src/cli/formal_check.rs` 192 行（Lean へ渡す継承値は `DEFAULT_PROOF_STEPS`）
- 問題:
  - K10.03c までは、篩型の定数があると書き出しが `require_eq!` で止まっていた。そのため、こうした入力は Lean に届かなかった。今は篩付きの宣言型が交換に入り、Lean がその本体を篩の型に対して検査する。
  - k10.03b/results.md の「mpgz690edgew への申し送り」は二つの `formal-check` を求めている。対象は `refinement-e0475-steps-exhausted-constant.bnt` と `refined-constant.bnt` である。しかし K10.04・.12・.13・.14 の結果には、その実行の記録がない（`grep` で確かめた。読めば確定する）。
  - さらに、定数は S02 のとおり本体別の上限の鍵を持たない。Rust は入口または依存の設定（たとえば 17,000 や 1,000,000）で定数の本体を検査する。Lean は `formal-check` の一つの継承値（倍率 1 なら 100,000、比較では 1,000,000）で検査する。
  - その結果、設定の上限が 100,000 と異なる篩型の定数で、倍率 1 の終端や比較の上限の採否が Rust と食い違う可能性がある（要確認）。RV-K10.A の情報-3 で「現れたときに扱う」とした状況が、K10.03c によって到達可能になった。S02 は、この場合に同じ設計判断へ戻ると定めている。
- 修正案:
  - 群 C の K10.05 で期待を確定する前に、取りまとめが二つの `formal-check` を実行し、両側の採否・上限・照会を記録する。
  - あわせて、入口の設定に `proof-steps` を書いた project の篩型の定数を一組、局所の対照として走らせる。設定は、100,000 を下回る値と、100,000 では足りず設定では足りる値の二通りとする。
  - 差が出たら、S02 のとおり設計者に諮る。

### 軽

**軽-1 開発用の採取で、本体の書き出しの誤りが「binding inventory」に置き換わる**

- 場所: `exchange.rs` の `definition` の 6011〜6020 行と、`definitions_for_inventory`（6444 行から）。
- 問題:
  - 採取の表は、`s.coverage.binding_inventory` へ移した後に `s.block(...)?` を呼ぶ。この `?` で失敗すると、表は `s` とともに捨てられる。
  - そのため `definitions_for_inventory` の `coverage.binding_inventory.take().required("binding inventory")?` が先に失敗し、`selected_definitions` の本当の誤りを返さない。
  - 読めば確定する。通常の書き出しには影響しない。ただし K10.14 の数え上げの `unconfirmed` の理由が失われる。
- 修正案: `let body = s.block(...);` で一度受け、表を `coverage` へ戻してから `let mut body = body?;` とする。`definitions_for_inventory` でも、表を戻した後に `result?` を評価する。

**軽-2 開発用の採取で、期待の型を書き出すと Surface の状態を変えうる**

- 場所: `exchange.rs` の 4675〜4697 行（`expected.map(|ty| self.annotation_ty(&ty))`）と、`expr_at` の式の目印。
- 問題:
  - 通常の書き出しが書かない型（義務から取った期待の型）を、同じ `Surface` の `annotation_ty` で書いている。`ty_mode` → `range_index` は、文脈の外の範囲変数を版の外として記録する。篩の写像も `&mut self` で状態を持つ。
  - そのため、採取を有効にした場合だけ定義が outOfScope に変わるなど、通常の出力と食い違う可能性がある（要確認）。
  - example には `verifyWriter` で両方の出力を比べる手段がある。しかし results.md で比べたと読めるのは、固定の 8 入力だけである。
- 修正案: 期待の型は、使い捨ての `Surface` か、状態を変えない変換で書く。または、母集団の走査に `verifyWriter: true` を付け、比べた件数を K10.14 の結果に記す。

**軽-3 `TypeckOutput.proof_steps` の文書コメントが古い**

- 場所: `crates/benitoite/src/typeck/mod.rs` 303 行（「関数の束縛ごとの `@proofSteps(n)` の値と元位置。」）。
- 問題: 実装メソッドの束縛も入るようになった。読めば確定する。
- 修正案: 「関数と実装メソッドの束縛ごとの…」に直す。

**軽-4 corpus の版の数が、書き手と応答器で別々に書いてある**

- 場所: `program.rs` の `CORPUS_VERSION = 20` と、`proof_queries.rs` 563 行の `read("corpus", "corpusSha256", 20, corpus)`。
- 問題: どちらも `formal_check` の同じビルドに入るが、版を上げるときの直し漏れを型で防げない。読めば確定する。
- 修正案: 応答器も `super::program::CORPUS_VERSION` を引く（モジュールの位置が許すなら）。そうでなければ、同値を確かめる試験を一つ置く。急がない。

### 情報

**情報-1 K10.10 と K10.02 を単独で取り込んだ中間の状態が統合の枝にある**

- 場所: `ea4f3ce61b9602063832aadad1620d013e52f5e5`（K10.10 だけ）、`d168f593608039c159f023fe8e8284d0a94dad3d`（K10.02 だけ）。
- 内容:
  - units.md の「.10 と .11 を一つの状態として取り込む」「.02 と .03 は一つの版切替として取り込み」と異なる。k10.10/results.md の「属性を解釈しない構文だけの状態を単独で取り込まない」とも異なる。
  - 前者は、構文が属性を受理しても型検査が無視する状態である。後者は、書き手が版 20 を書き、応答器が版 19 を読む状態である。
  - 最終の版には影響しない。この二つの状態の検査結果を、引用の対象にしない旨を群 B の結果に記すとよい。

**情報-2 K10.14 は、触るファイルの一覧の外にある `pipeline.rs`・`formal_check.rs` を変えた**

- 内容:
  - 振る舞いは同値であることを確かめた（「確かめたこと」の K10.14 の項）。理由は k10.14/results.md の「比較機能付きの clippy」に書いてある。
  - 計画の「触るもの」との差として、群の結果に一行残せば足りる。

**情報-3 束縛型の再記録の等値検査は、同じ本体で同じ束縛文を二度辿る形を内部の誤りに変える**

- 内容:
  - 基準では、二度の記録は害がなかった。今は型が違えば終了 3 になる。
  - 読んだ範囲では、`finish_refine_obligations` は本体ごとに一度だけ呼ばれる（`finish` から。ハンドラの再推論の巡では呼ばれない）。二度辿る経路は見つからなかった。
  - K10.14 の母集団の走査（ゴールデン 832、生成 1,000 など）は、内部の誤りを `checking input failed internally` として止める作りであり、その報告はない。このため、今の入力では起きていないと読める。

**情報-4 実装メソッドの本体の欠落の E0808 は `@external` を案内するが、実装メソッドには書けない（既存の挙動）**

- 場所: `syntax/parser/decls.rs::parse_function` → `items::report_missing_body`（`_attrs` を見ない）と、`diag/codes.rs` の E0808 の `external`。
- 内容:
  - 実装の中でメソッドの本体が欠け、次に宣言の始まりが続くと、E0808 の修正案が `@external` を勧める。それに従うと E0802 になる。
  - K10 より前からある挙動で、群 B の退行ではない。K10.10 で実装メソッドの属性を扱うようになったので、docs/todo の候補として記す。

## 判定

群 C へ進めてよい。署名 S01〜S15 のうち製品と書き出しに割り当てた部分は、名前・型・公開範囲・欄・構成子とも指定どおりである。本体ごとの上限は、型検査の保存から交換の版 20 の `effectiveProofSteps`、応答器の `productionLimit`・`comparisonLimit` の照合までつながる。倍率は一度だけ掛かり、固定の標準本体は倍率 1 で区別される。束縛型は、新しく作った関係だけを束縛文のノードで保存して書き出す。不一致・保存の失敗・変換の失敗を黙って捨てる箇所はなく、通常の `expr_types` と独立区間の交換は変わらない。K10.14 の開発用の採取は、通常の CLI・交換・型検査の出力に欄を加えていない。

先に直すものは次のとおりである。

- 中-1 は、群 C の K10.05 で期待を確定する前に片付ける。K10.03b が申し送った二つの `formal-check` を実行し、入口の設定付きの篩型の定数の対照で、Rust と Lean の上限の差の影響を確かめる。差が出れば S02 に従って設計者に諮る。
- 軽-1・軽-3 は小さな修正である。群 C の最初の単位に同梱してよい。
- 軽-2 は、K10.14 の数え上げを .05 へ引き渡す前に、`verifyWriter` を付けた全件の照合か書き出しの分離で閉じる。
- 軽-4 は急がない。
- 情報-1・情報-2 は群 B の結果への追記で足りる。情報-4 は docs/todo の候補である（足すかは取りまとめが判断する）。
