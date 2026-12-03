# RV-R30.C R30 の群 C（R30.18〜.22）の独立レビュー

2026-11-18。Claude（独立レビュー担当）。対象は `21bdff9ff86e4ea2342b6759b197a9b4df4e21ef..m014/r30.21`（群 B の締めのコミットから、ブランチ `m014/r30.21` の HEAD `8d379c416` まで。R30.22 は R30.20 の枝へ合わせた後に積まれている）。単位の並び（`git log --first-parent`）は .18 → .19 → .22 の取り込み → .20 → .21 である。計画（`r30/` の units.md・detail.md・obligations.md）、各単位の results.md と .21 の expectations.md、試験の差分、Lean の定義（`L/Surface/OpenScopeAccept.lean`・`ScopeAccept.lean`・`ScopeLower.lean`・`ScopeState.lean`・`ScopeSound.lean`・`CheckAcceptBase.lean`、`L/ScopeSignatures.lean`、`L/PublicNames.lean` ほか）を読んだ。git の書き込み、Lean のビルド、cargo の全件の実行はしていない。確かめたい形だけを `target/debug/benitoite check` と一件の試験で走らせた（一時の入力は作業用の一時ディレクトリに置いた）。サブエージェントは使っていない。

以下、改造のディレクトリを「改造」、`crates/benitoite/src/` を `src/`、`crates/benitoite/tests/` を `tests/`、`formal/Benitoite/Release/Refinement/` を `L/`、`L/Surface/` を `S/` と書く。

## 結論

**条件付き可**。群 C の単位は本番のコードを変えておらず（.22 も `src/external/types.rs` の既存の許可の一覧で足りた）、四つの単位の完了条件の試験は全て定義があり、results.md と取りまとめの work の記録で成功している。File の6本と Http.sendIn は保持した対象を読み、IO の時点で σ を読み直さない（.18・.19）。偽造の拒否（.22）は本物の入口（公開の型検査、`pipeline::check` と実の Wasm、derive の実 CLI）で確かめている。.21 の expectations.md の55行は、抜き取った行の全てで Lean の定義名が実在し、判定もその定義で支えられていた（所見2・6 の二点を除く）。

ただし、重の所見が一つある。

1. 所見1（重）: At の成功値を、添字が範囲変数又は起点付き（非 Top かつ絶対形でない）のまま射影・拡大する形を、処理系は At の由来で受理する。Lean の実入口の必須の判定（`CheckAccept.acceptDef` → `OpenScopeAccept.acceptBody` → `ScopeAccept.acceptOccurrence`）は、引数の選択の無い出現の範囲が閉じた絶対形でなければ `unknownSource` で断り、At は本番の規則の表（`ScopeSound.productionRules` の六項目）に無いので由来を作らない。群 C では R30.20 の `range_value_survives_gc_in_closure` がこの形を受理の期待として固定した。根は群 B の .14・.17a・.17d であり、RV-R30.B の所見2で「Lean はこの形を受理する」と書いたのは、核の型付けだけを読み、実入口の必須の判定を読み落とした誤りである。

可とする条件は次の二つである。

1. 所見1を設計者に諮る。案は二つある。(A) Lean 先行で At の規則を `productionRules`（又は `OpenScopeAccept` の規則）へ足し、At の成功値が静的な添字に属すること（`checkAt` の `StaticIndex` の検査）から健全性を示す。(B) 処理系の At の由来を、Lean と同じく Top の射影・拡大だけに限る。どちらにするかが決まるまで、docs/todo に P1 の未解消の行として登録し、`range_value_survives_gc_in_closure` と群 B の該当の試験の行に「Lean の実入口では拒否」の注記を付ける。段末のレビューの前に処置を決める。
2. 所見2（軽）・所見5（軽）を直す。`based_effect_covers_at_value` の拒否の行の根拠の書き方（Lean は At の添字を自由に選べるので、注釈の無いこの入力は受理しうる）と、義務の対応の欠け（H15・O094、群 C の完了条件の golden `network/` の引用）である。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 重 | `tests/scoped_calls/at.rs` の `range_value_survives_gc_in_closure`、根は `src/typeck/scope/local.rs`・`lower.rs`・`src/typeck/scoped_calls.rs` の At の由来（.14・.17a・.17d） | 範囲変数・起点付きの添字の At の成功値の射影・拡大を受理する。Lean の実入口の `ScopeAccept.acceptOccurrence` は、選択の無い出現の範囲が閉じた絶対形でなければ `unknownSource`、At は `productionRules` に無く由来を作らない。P1 を越える。RV-R30.B 所見2の Lean の読みは誤り | Lean の定義を読めば確定。処理系の受理は実行で確認。At が Lean の表層に無いので、At を規則の無い組込みとして表層に置く読みを前提にする |
| 2 | 軽 | `tests/scoped_calls/file_io.rs` の `based_effect_covers_at_value`（.18）、expectations.md の「起点を変えた許容効果の拒否」「起点の異なる比較不能」の行 | `{cwd}/data/**` の行の拒否の根拠を `RangeExpr.Covers` の異なる起点の腕としている。注釈の無い At では、Lean の `AtCallAdmissible` は添字を自由に選べるので、`{root}/data/**` を選べば受理する。拒否は J-R30-8 の案 A による処理系の狭さ（RV-R30.B 所見3）であり、Lean の判定ではない | Lean 側は読めば確定。処理系の振る舞いは実行で確認 |
| 3 | 軽 | `tests/vm_handlers.rs` の `at_value_through_handler_clause_is_same`（.20） | 受理の行は一つの PathIn だけを使い、保護本体が保持する `path` と節の `captured` が同じ値である。節の引数と継続のレジスタの取り違えを観測できない。拒否だけの行（非 Top の三行）は `file_io` の節の表と同じ規則を別の起点で重ねている | 読めば確定 |
| 4 | 軽 | `tests/scoped_calls/file_io.rs` の `u1_parameter_projection_follows_lean_entry`・`u1_expression_positions_follow_lean_entry`（.21）、`tests/vm_reference_cells.rs` の `path_in_in_reference_is_same_path`（.20） | 前の二つは受理の期待の行を持たず、受理の分岐が通らない。S1 の絶対形の行は既存の `scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening` と重なる。Reference の試験は一時ディレクトリを panic のときに消さない | 読めば確定 |
| 5 | 軽 | obligations.md 第2節の H15、第1節の O094、units.md の群 C の完了条件 | H15（.21 の受け持ち）と O094 の「旧 File の `~` の意味を変えない」に試験の完全名の対応が無い。群 C の完了条件の golden `network/` の実行は、どの work が含んだかの記録がまだ無い | 読めば確定 |
| 6 | 情報 | expectations.md の R2・L3 の行、`http_io::http_handler_clause_sees_same_request` の拒否の行 | Top から非 Top への明示拡大の拒否を、Lean の根拠では `ScopeAccept.acceptRange` としている。Lean の `ScopeAccept` は拡大の行き先の位置に制約を置かず（`acceptHead` の `none`）、拒否するのは型付けの `ScopeSignatures.admitsR`（行き先が元を覆う）である。どちらも拒否なので期待は正しい | 読めば確定 |
| 7 | 情報 | .22 の偽造の経路 | record・定数・JSON・Codec・derive（直接・欄）・外部の結果（直接・入れ子）を本物の入口で確かめた。外部の型の検証は許可の一覧であり、組込みの対象型は一覧に無い。抜けている経路は見つからなかった。`Refinement.check`（.23）の型引数 `U` に PathBases・PathIn を置く形は群 D で同じ表に足すとよい | 読めば確定 |
| 8 | 情報 | 取りまとめが確かめた事実 (1)〜(3) | 三つとも Lean の定義の読みと一致した。(2) について、`ScopeLower.analyzeExpr` は閉じた由来の解析では `.returnE` の内側へ下りる（記録は文の始まりだけ）。選択（`contextsExpr`）だけが下りない | 読めば確定 |

## 所見の詳細

### 所見1（重）: 範囲変数・起点付きの添字の At の成功値の射影・拡大は、Lean の実入口では拒否される

- 場所: `tests/scoped_calls/at.rs` の `range_value_survives_gc_in_closure`（.20）。根は群 B の At の由来の解析（`src/typeck/scope/local.rs`・`lower.rs`・`src/typeck/scoped_calls.rs`。.14 で At の成功値に静的な添字の由来を付け、.17a で範囲変数の添字へ、.17d で式とラムダの内側へ広げた）。群 B の試験では `typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening`（受理の三行）、`at_projection_and_widening_preserve_provenance_and_base`、`at_value_projected_inside_expression` が同じ受理を固定している。
- Lean の実入口の判定:
  1. `S/CheckAcceptBase.lean` の `acceptDef` は全ての定義で `OpenScopeAccept.acceptBody A.openRules d.rangeParams d.coreParams ..` を呼ぶ。
  2. `S/OpenScopeAccept.lean` の `acceptBody` は、規則を持つ各出現について、`selections` の選択があれば `acceptSelection`、無ければ `ScopeAccept.acceptOccurrence` で判定する。選択は `selectExpr` が位置0の引数を関数パラメータの局所として読める場合だけで、`contextsBlock` は新しい束縛を `none` とし、`contextsExpr` はラムダ・`return`・分岐の内側に空の文脈を渡す。At の成功値（`case Result.Ok(value)` の束縛）は関数パラメータではないので、選択は常に無い。
  3. `S/ScopeAccept.lean` の `acceptOccurrence` は、`.call (.primName b ts es ix) ..` の `ix` が `absoluteRanges` で閉じた絶対形の列にならないとき、規則を持つ出現（`T.ruleAt k = some _`）を `.error .unknownSource` にする。`Scope.pathInValue`・`Scope.widenPathIn` は `ScopeSound.productionRules` の六項目に含まれる。範囲変数（`.rvar`）と起点付き（`.fixed (.based ..)`）の添字はここで断られる。
  4. 閉じた絶対形の非 Top の添字でも、由来は `ScopeState.absStep` の `okArm` が読む Result の事実からしか来ない。At（`Scope.checkPathInAt`）は `productionRules` に無く（`ScopeSignatures.entries` にも無い。At は `L/PublicNames.lean` の `checkPathInAt` で核の `Comp.checkAt` へ写るだけ）、その呼び出しの段は事実を作らない。したがって `acceptRange` は非 Top の契約を `unknownSource` で断る。
- 処理系の受理（実行で確かめた）:

  ```console
  $ target/debug/benitoite check p1_rvar_at.bnt      # capture[range R: path] の中で At の結果を Result[Scope.PathIn[R], ..] で束縛し、Ok の腕で Scope.pathInValue
  （出力なし、終了0）
  $ target/debug/benitoite check p1_rvar_at_widen.bnt  # 同じ値を Scope.widenPathIn で Top へ拡大してから射影
  （出力なし、終了0）
  $ target/debug/benitoite check p1_annot_at.bnt     # 動的な pattern、Result[Scope.PathIn["/data/**"], ..] の注釈、Ok の腕で射影
  （出力なし、終了0）
  $ target/debug/benitoite check p1_annot_legacy.bnt # 同じ形を旧 Scope.checkPathIn で
  error[E0519]: the scope arguments of the annotated contract for check `Scope.checkPathIn` ... (unknownSource)
  $ cargo test -p benitoite --test scoped_calls -- --exact range_value_survives_gc_in_closure
  test range_value_survives_gc_in_closure ... ok
  ```

  Lean は四つの入力のうち `p1_rvar_at`・`p1_rvar_at_widen`・`p1_annot_at` の射影・拡大の出現を上の 2〜4 で断る。注釈の無いリテラルの At の射影（例: pattern `"data/**"` の成功値の `Scope.pathInValue`）は、Lean が At の添字に Top を選べば受理するので、プログラムの受理は一致する。差が出るのは、注釈・期待型・File の効果などで At の添字が非 Top に決まり、その値を射影・拡大する形である。
- RV-R30.B との関係: RV-R30.B の所見2は、核の `ScopeSignatures.pathInValue` の型付けと `AtCallAdmissibleR` だけを根拠に「Lean はこの形を受理する」と書いた。実入口 `checkProgramAccepted` は型付けと必須の判定の両方の成功を要求するので、この読みは誤りである。.17a はこの読みに沿って受理を広げた。
- 群 C の試験への影響: `range_value_survives_gc_in_closure` の `capture` の本体（ラムダの中の `case Result.Ok(value) -> Scope.pathInValue(path: value)`、添字は範囲変数 R）は、Lean の実入口では受理されない。他の群 C の受理の試験は、At の添字に Top を選ぶ読みで Lean も受理する（`vm_handlers` の受理の行の Top への拡大、`vm_lazy` の Top の射影、`vm_reference_cells` の File だけの使用、R30.18 の File だけの使用）。
- 修正案:
  1. 設計者に (A)・(B) を諮る（結論の条件1）。(A) は Lean の `Rules` に At の項目を足し、`productionRules_sound` と同じ形で、At の Ok が静的な添字への所属を持つこと（`L/PathResolution.lean` の `checkAt`、`AtPrepare` の `StaticIndex`）を示す。範囲変数の添字には、`OpenScopeAccept` の記号側の規則（`acceptSelection` の `covers` の同一の記号）を At の結果へ広げる定義が要る。(B) は .14・.17a・.17d の At の由来を、Top の射影・拡大と、File・sendIn への受け渡しだけに戻す。書ける形を狭めるので、実用への影響（範囲パラメータを持つ汎用の検査関数の結果を射影できない）を添えて問う。
  2. 決まるまで、docs/todo に P1 の未解消の項目を立て、detail.md 第3.3節の表に「処理系が Lean より広い点（未解消）」として書く。
  3. 群 C の `range_value_survives_gc_in_closure` は、範囲の値の保持（閉包・GC・`StaticIndex`）を観測することが目的なので、射影を使わずに観測できる。成功の側は、`vm_reference_cells` の `view` と同じく `File.readTextIn`（`uses File.Read[R]`。File は必須の規則を持たない）で、パス自身を書いた実ファイルを読んで観測する。失敗の側は今のまま `AtFailure.StaticIndex` を観測する。こうすれば (A)・(B) のどちらを選んでも試験を保てる。
- 確度: Lean の定義を読めば確定する。At が Lean の表層の型検査器に無い（`ScopeSignatures.entries` に無い）ので、「At を規則の無い組込みとして表層に置いた場合」の読みを前提にした。処理系の受理は実行で確かめた。

### 所見2（軽）: `based_effect_covers_at_value` の拒否の行の根拠は Lean の判定ではない

- 場所: `tests/scoped_calls/file_io.rs` の `based_effect_covers_at_value` の `{cwd}/data/**` の行と、そのコメント「RangeExpr.Covers: 異なる起点の腕は偽」。r30.18/results.md の表、expectations.md の「起点を変えた許容効果の拒否」「起点の異なる比較不能」の行。
- 内容: 入力は注釈の無い `bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{cwd}/data/**", path: target)` の後に `File.readTextIn(path: path)` を `uses File.Read["data/**"]` の中で呼ぶ。Lean の `AtCallAdmissible`（`text`）は添字を `index.WF 0` と種類の条件だけで選ばせ、所属は実行時に `StaticIndex` で確かめる。したがって Lean は添字に `{root}/data/**` を選べば型が付き、File の効果も覆われる。処理系は J-R30-8 の案 A でリテラルから添字を `{cwd}/data/**` に固定するので、`RangeExpr.Covers` の異なる起点の腕で断る。拒否は処理系の狭さ（RV-R30.B 所見3、P1 に反しない）であり、試験が主張する Lean の判定ではない。
- 処理系の確かめ（実行）: 同じ入力の At の結果に注釈 `Result[Scope.PathIn["{cwd}/data/**"], Scope.ScopeError]` を付けると `E0519 ... File.Read["{cwd}/data/**"] ... (notCovered)`、注釈を `Scope.PathIn["data/**"]` にすると `E0401 mismatched types` だった。
- 修正案: 拒否の行の At の束縛に `Result[Scope.PathIn["{cwd}/data/**"], Scope.ScopeError]` の注釈を付ける。これで Lean も添字を選べず、`RangeExpr.Covers` の異なる起点の腕で断る入力になる。受理の行（`data/**`）はそのままでよい。注釈の無い元の入力は、J-R30-8 の狭さを示す行として別に残すなら、根拠を「J-R30-8 の案 A（Lean は受理しうる）」と書く。
- 確度: Lean 側は読めば確定する。処理系の振る舞いは実行で確かめた。

### 所見3（軽）: 節の保持値の試験は、取り違えを観測できない一つの値を使う

- 場所: `tests/vm_handlers.rs` の `at_value_through_handler_clause_is_same`。
- 内容: 受理の行では、保護本体が保持する `path`、操作へ渡す引数、節の `captured` が全て同じ At の成功値（`/project/data/a`）である。節の枠への引数の写しや、再開後の継続のレジスタで値を取り違えても、観測する文字列は変わらない。GC の後の破損は heap-verify と比較で捕まえられるが、取り違えは捕まえない。閉包（`range_value_survives_gc_in_closure` の二つの範囲）と Reference（二つのファイル）の試験は異なる値を使っている。
- あわせて、非 Top の拒否の三行（L1・L2・L4、起点付きの添字）は、型検査だけの行であり、`file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top`（絶対形の添字）と同じ規則（`analyzeClauses`・`Run.enter`）を守る。VM のターゲットに置く固有の理由は無い（test-audit の持ち主の境界）。
- 修正案: 保護本体で別の At の成功値（例: `{root}/data/b`）を保持し、操作へ渡す値と節で観測する値を `/project/data/a`、本体の保持値を `/project/data/b` として両方を照合する。拒否の三行は `file_io` の節の表へ、起点付きの添字の行として移す。
- 確度: 読めば確定する。

### 所見4（軽）: 試験の書き方の小さな点

- `file_io::u1_parameter_projection_follows_lean_entry` は全ての行が `Some(..)` で、`expected.is_none()` の受理の分岐（脱糖と IR の検査）が通らない。`u1_expression_positions_follow_lean_entry` の `else { accepted(&source); }` も同じである。行の型を拒否だけにするか、受理の行（TODO-341 が決まった後の S5 など）を置くまで分岐を除く。
- S1 の絶対形の行は既存の `scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening` の入力と重なる（r30.21/results.md も認めている）。起点付きの行と同じ表に置く理由は書いてあるので、既存の側の重なる行を指すコメントを足せば足りる。
- `vm_reference_cells::path_in_in_reference_is_same_path` は一時ディレクトリを試験の末尾の `remove_dir_all` で消すので、途中で panic すると残る。`file_io` の `FileTargets` と同じく `Drop` で消す。
- 確度: 読めば確定する。

### 所見5（軽）: 義務と完了条件の対応の欠け

- H15（obligations.md 第2節、受け持ち .21）: 「非 Top→Top→opaque の PathIn の受理と、要求なしの RequestIn の拒否」。後半は `http_io::request_in_without_request_is_rejected`（.19）が持つ。前半は `vm_handlers::at_value_through_handler_clause_is_same` の受理の行（main で非 Top の At の値を Top へ明示拡大し、opaque の `Scope.PathIn` のパラメータへ渡す）が当たるが、expectations.md にも results.md にも H15 の行が無い。expectations.md に H15 の行を足し、二つの完全名を書く。
- O094（obligations.md 第1節、受け持ち .14・.18）: 「旧 File の `~` の意味（今の実装）を変えない」の試験が見つからない（`tests/` と `src/` を `File.<関数>(..~..)` の形で探して0件）。.18 の `legacy_file_relative_meaning_is_unchanged` に `File.readText("~/a")` の行（作業ディレクトリの `~` という名前のディレクトリを読む、今の実装）を足すか、O094 の行の受け持ちを直す。
- 群 C の完了条件の「取りまとめが sandbox の外で `--test l32_http_client` と golden の `network/` を走らせた結果」: `l32_http_client` は .19 と .21 の取りまとめの節にある。golden の `network/` は、.18・.19・.22 の自動の選択の work（統合テストの全て）が含んだはずだが、どの work の何件かの記録が無い。群 C の締めの節（`r30/results.md`）に、golden のターゲット名と件数を引く。
- 確度: 読めば確定する。

### 所見6（情報）: Top から非 Top への明示拡大の拒否の Lean の根拠

- 場所: expectations.md の L3・R2（Top の行）・R5 の拒否の行、`http_io::http_handler_clause_sees_same_request` の三行目、`vm_handlers` の L3。
- 内容: これらの根拠を `ScopeAccept.acceptRange`（未知の Top を狭く認定しない）としている。`S/ScopeAccept.lean` の `acceptHead` は、規則が範囲を選ばない位置（明示拡大の行き先）に制約を置かない。行き先が元を覆うかは型付けの `ScopeSignatures.admitsR`（`"Scope.widenPathIn"`・`"Http.widenRequestIn"` は `s.Covers r`）が確かめる。元が Top なら、非 Top の行き先は覆わないので型付けで断る。拒否という期待は正しく、処理系の符号（E0519 unknownSource）と Lean の失敗の段が違うだけである。R50 の比較で失敗の種類を照らすときに区別する。
- 確度: 読めば確定する。

### 所見7（情報）: 偽造の経路の点検（観点4）

- 確かめた経路: record の式・record の定数・文字列の定数・`Json.parse`・`Codec.decodeString`・derive の形の decoder（`typeck::tests::path_bases_cannot_be_forged`。三型で18行の E0401、検査の関数を定数から呼ぶ2行の E0433）、外部の結果（`declarations::external_cannot_return_path_bases_or_path_in`。直接・添字付き・record の欄・List・Option・Result の入れ子の10行の E1010）、derive の直接の対象と欄（`tools/derive/test_derive.py` の12行）、AtDetail を At の三引数へ渡す拒否。
- 抜けの点検: `src/external/types.rs` の `validate` は許可の一覧（スカラー・外部の handle・List・Set・Map・ADT）であり、組込みの対象型は一覧に無いので、型の別名や型引数の入れ子でも拒否される。`Json.Codec` は組み合わせの関数だけで、型から値を作る反射の組込みは無い。`Process.pathBases` は操作ではない組込み（S13 の案 A）なので、`handle` で差し替えられない。利用者の効果の操作の結果型を PathBases にしても、`resume` に渡す値を作る入口が無い。抜けている経路は見つからなかった。
- 申し送り: `Refinement.check`（.23）は型引数 `[T, U]` を持つので、`U` に PathBases・PathIn・RequestIn を置く形が偽造にならないこと（芯の一致の条件で断る）を、群 D で `path_bases_cannot_be_forged` の表に足すとよい。
- 「AtDetail 等の19型は Codec の対象になってよい」は、手書きの decoder を `Codec.decodeField` へ渡す形で確かめた。derive は標準の data の欄を生成しない（`unsupported JSON field type`）ので、derive の対象にできることは主張していない。S16 の文の範囲（許可）と矛盾しない。
- 確度: 読めば確定する。

### 所見8（情報）: 取りまとめが確かめた事実の点検

- (1) 節の引数の非 Top の射影・拡大: `S/ScopeLower.lean` の `analyzeClauses` は `r.enter` で始め、`S/ScopeState.lean` の `Run.enter` は `ScopeState.empty` を作る。`OpenScopeAccept.contextsExpr` は `.handleE` を `List.replicate .. []` にする。一致する。
- (2) `return e`: 選択（`contextsExpr`）は `.block`・`.paren` だけに下りるので、`return Scope.pathInValue(path: path)` は選択されない。閉じた由来の解析（`analyzeExpr`）は `.returnE` の内側へ下りるが、記録は文の始まりだけであり、関数パラメータは由来を持たないので結論は変わらない。一致する。
- (3) 文の位置の直接の呼び出し: `contextsBlock` の `.bind` は右辺の式の最初の文脈に `locals` を渡すので、`selectExpr` が関数パラメータの型から選ぶ。Lean が受理し処理系が断る差（TODO-341）という読みと一致する。
- 確度: 読めば確定する。

## 観点ごとの確かめ

### 観点1: .21 の expectations.md の抜き取り

55行のうち、S1（二行）・S2・S3・S6・S7・I1（二行）・I2・I3・I5・I7・L1・L2（暗黙）・R2（暗黙）・R3・R5・U1 の callback・ADT・Reference/Lazy・起点の異なる比較不能、の約20行を Lean の定義で読み直した。

| 行 | Lean の判定の読み | 一致 |
|---|---|---|
| S1 絶対形・`{cwd}` | `returnE` の内側は選択なし。`acceptOccurrence` は絶対形なら `acceptCall`（由来なし → `Required.unknown` → `unknownSource`）、起点付きなら `absoluteRanges` の失敗で `unknownSource` | 一致 |
| S2 | `ScopeLower.argForm` は `keep(path: path)` を `.proj`、`absApply` は規則の無い利用者の関数で `none` → 未知 | 一致 |
| S3・S4・I2・L2・R2・R5 の暗黙拡大 | `ScopeSignatures.pathIn`・`requestIn` は `.opaque`。`CheckInferCertificates.leFuel` の `.opaque` どうしは `.scoped` の腕に当たらず `.convert` で、添字が違えば正規の等号が成り立たない | 一致 |
| S6・S7・S8 | 一般の引数式・パイプ・補間の内側は選択なし、由来なし | 一致 |
| I1 絶対形・`data/a` | File は `productionRules` に無く必須の判定は無い。型付けは opaque の不変で入力の添字に具体化し、`Eff.Covers`（起点付きは同じ起点の `RangeExpr.Covers`）で効果を覆う | 一致 |
| I3 | 入力 Top の具体化の効果を狭い宣言は覆わない | 一致 |
| I5 | `E_Prim` の具体化は後の呼び出しの入力で一つに決まる | 一致 |
| I7 | 二つの関数型の合流は入力の opaque の添字が比較不能で失敗 | 一致 |
| L1・R1（非 Top の節） | 所見8 (1) | 一致 |
| R3 | 射影後に更新した `ClientRequest` は `Http.RequestIn` ではない（opaque の名前の違い） | 一致 |
| U1 callback・ADT・List・Reference・Lazy | File の操作は規則が無く、型付けが同じ入力の添字を保つ。許容効果を `/other/a` にした対照は `Eff.Covers` で断る | 一致 |
| 起点の異なる比較不能（`based_effect_covers_at_value`） | 所見2 | 根拠の書き方が不一致 |
| L3・R5 の Top からの狭い明示拡大 | 所見6 | 期待は一致、段の名前が違う |

引かれた Lean の名前（`ScopeState.argIndex`・`TelClosure.apply`・`HasTypeVsQ.get`・`HasTypeEachQ.member`・`StoreOk.ref_cell`・`lazy_cell`・`HasTypeVQ.reference_cell_inputs`・`list_element_facts`・`con_field`・`ScopedTargetExamples.single_io`・`widened_input`・`incomparable`・`equal_resolution_distinct_base`・`ScopedTargetInputs.io_steps`・`OpenScopeForwardExamples.closed_entry`・`closed_extension`・`HasTypeVsQ.widen_covers`・`HasTypeCQ.inv_resumeL`・`RequestDelta.run_endpoint`・`retained_request`・`ScopeDelta.widenRun` ほか）は、全て定義があった。`CheckInfer.joinType` は `private` であり、開いた定義では `CheckOpenInfer` の同名の関数が使われる点だけ注記してよい。expectations.md が引く既存の試験の完全名（10件）も全てソースに定義があった。

### 観点2: P1 と入出力の対象

- P1: 所見1が唯一の越える形である。群 C の他の受理の試験は、At の添字に Top を選ぶ読み、又は File・sendIn だけに渡す読みで Lean も受理する。
- 入出力の対象: File の6本は `retained_path` の絶対パスを読み、IO の作業ディレクトリを別に向けても σ の cwd のファイルだけが変わる（`at_value_reads_and_writes_same_target` の decoy の行）。`send_in_uses_retained_endpoint` は元の要求の wire（method・path・query・Host・二つのヘッダ・本体）を照合し、射影から作った別の要求の宛先へ接続しないことを確かめる（その宛先へ送るのは、元の要求を書き換える退行の場合だけなので、観測はその退行に向く）。Lean と違う対象へ入出力する形は見つからなかった。

### 観点3: 保持値の同一性（.18〜.20）

| 試験 | 同じ対象・同じ σ | GC の後に読む | Direct・Request | 常に真の比較 |
|---|---|---|---|---|
| `file_io::at_value_reads_and_writes_same_target` | root・cwd・IO の作業ディレクトリに違う内容を置き、返却値と三つのファイルの内容を照合 | GC は狙っていない（目的外） | 両方 | 無い |
| `request_in_survives_widen_and_projection` | `same_object` で要求・wrapper・四欄 | 対象外（直接の組込み呼び出し） | 対象外 | 無い |
| `http_io::http_handler_clause_sees_same_request` | 五欄を固定の期待値と照合、再検査の Ok/Error | `HeapConfig.stress` | 両方 | 無い（期待値は入力の値であり、取り違えれば変わる） |
| `vm_handlers::at_value_through_handler_clause_is_same` | 一つの値だけ（所見3） | stress、`collections > 0` | 両方 | 取り違えは観測できない |
| `vm_lazy::path_bases_in_lazy_is_same_env` | 六欄（secrets の二つと範囲外）を Before と Done の両方で照合 | allocate の間に、stress | 両方 | 無い |
| `vm_reference_cells::path_in_in_reference_is_same_path` | 二つのファイルに各自のパス、a → b → a | 各段の間に | 両方 | 無い |
| `range_value_survives_gc_in_closure` | 二つの範囲を逆順に呼び、成功二つと `StaticIndex` 二つ | 間に | 両方 | 無い（所見1の P1 の問題は別） |

三構成（既定・heap-verify・heap-verify + gc-stress）の実行は r30.20/results.md に完全名ごとに記録がある。detail.md 第6節の .20 の行（heap-verify の `vm::`、gc-stress の四ターゲット）も満たしている。

### 観点5: test-audit

所見3・4 のほかに、価値の低い試験・試験のためだけの本番の差し込み口は見つからなかった。`retained_support.rs` は三つのターゲットから `#[path]` で共有され、試験の準備の重複をまとめている。`src/typeck/tests.rs` の二つの親の試験は完全名を保つための呼び出しだけで、本番の公開の範囲は広げていない。

### 観点6: 完了条件と試験の完全名

units.md の .18〜.22 の完了条件の試験は全てソースに定義がある（`file_io::at_value_reads_and_writes_same_target`・`based_effect_covers_at_value`・`legacy_file_relative_meaning_is_unchanged`、`request_in_survives_widen_and_projection`、`http_io::request_in_without_request_is_rejected`・`http_handler_clause_sees_same_request`、`send_in_uses_retained_endpoint`、`at_value_through_handler_clause_is_same`、`path_bases_in_lazy_is_same_env`、`path_in_in_reference_is_same_path`、`range_value_survives_gc_in_closure`、`typeck::tests::path_bases_cannot_be_forged`・`at_detail_is_constructible_but_not_checkable`、`external_cannot_return_path_bases_or_path_in`、derive の二つ）。.22 の derive の直接の対象の診断は計画の `derive.opaque_target` と違い `target is not a record` だが、取りまとめが受け入れた記録がある。O074・O113・O141 の群 C の行は expectations.md の表で完全名へ対応している。欠けは所見5の H15・O094 と golden `network/` の記録である。
