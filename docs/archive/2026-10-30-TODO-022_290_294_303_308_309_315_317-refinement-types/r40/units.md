# R40 の作業単位（下書き）

2026-11-18。[detail.md](detail.md) の第6節の単位の一覧を、大きさのためにこのファイルへ分けた。`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。完全署名は [signatures.md](signatures.md)、検査の固定集合は [checks.md](checks.md)。再開3（RV-R40-plan-3 の処置）で、群 X の範囲を改めて R40.35 を .35a〜.35c に分け、R40.03 の取り込みの時期を R40.06b と R40.35a〜.35c の後に揃え、既存の交換試験を各単位の完了条件に名指しした。再開4（RV-R40-plan-claude の処置）で、群 X の冒頭に変数の写し（J-R40-19）・正の向き・分解の箇所・Checked* の型・試験の方式（J-R40-20）を置き、R40.34〜.36 を書き直し、R40.01b・.14 に既存の門の試験、標準を変える単位に生成物と文書の例の件数表、R40.07〜.12 に第10節の行を足した。再開5（処置の確認の C3・C4）で、行18 を R40.02・.07・.01b の完了条件に足し、R40.17 の取り込みの条件と R40.27・.28 の依存の欄を明記した。RV-R40.A の処置で、R40.05b の依存と手順、R40.01b の本体の形・import・弱め方・所見8 の行、R40.20・.21 の明示の拒否、R40.18 の再開の手順を足した。J-R40-22（設計者の決定）で、群 V（R40.38〜.41）を足し、R40.01b・.12・.14・.15・.18 の依存を更新した。

## 共通の指示（各単位の依頼文に全文を写す）

取りまとめは、単位ごとに新しいセッションで担当を起動し、依頼文にこの節の全文と当該の単位の節を写す。長いセッションの続きでは進まなくなることがあるので、処置で再開するときも新しいセッションで、処置の内容だけで読める依頼文に書き直す。

1. **読むもの**: AGENTS.md「実装の規約」「テストの運用」、この節、当該の単位の節、そこに挙げた signatures.md の節と Lean のファイル。他の単位の節は読まなくてよい。
2. **触るファイル**: 単位の節の「触るファイル」に限る。他のファイルを直す必要が生じたら、直さずに報告する。signatures.md の型の欄・構成子・関数の引数と戻り値を変える必要が生じたら（「未確定」の形を確かめて違う形が要る場合を含む）、実装を進めずに報告する。非公開の補助の関数と型は自由に足してよい。git の書き込み操作をしない。 標準のソースを変えた単位は、共通の指示7 の `gen_skill` の生成物（`crates/benitoite/skill/references/` の下の生成のファイル）を触るファイルに含める（手で直さない。RV-R40-plan-claude の N4）。
3. **黙って弱める形を書かない**。次のどれかに当たる変更は、どの理由でも書かない。必要に見えたら、その時点で止めて報告する。R10b の段末と R30 の群のレビューの所見の多くはこの形だった。
   - 失敗を真として返す: 評価不能・解析の失敗・`Refinement.check` の失敗・述語の写しの失敗を、成功・所属・`Ok`・`true` として返す。
   - 検査を外す: 篩の検査・大きさの上限の検査・長さの一致の検査を、「届かない」「型検査が守る」を理由に省く（届かないなら `Stop::Internal`・`InternalError`）。
   - 層や義務を捨てて受理する: 篩の層を消して受ける、署名の篩を外して本体を通す、標準の本体の検査を `StdlibBodies::Reachable` の外へ逃がす。
   - 篩や範囲を Top・空・既定値に落とす: 写せない述語を `Pred::True` にする、観測できない値を既定の整数にする。
   - 型の外形が想定と違うと検査を正常に抜ける: 値の構成子の欄の数・タグが想定と違うときに `Ok(true)`・`continue`・既定値で抜ける（`Stop::Internal` にする）。
   - `unwrap_or`・`=> true`・`continue`・`filter_map` で事実や義務を落とす: 事実を落とすと受理が狭まるだけに見えても、義務（篩の検査）を落とすと受理が広がる。どちらかを results.md に書く。
   - 試験を弱める: 試験を消す、`#[ignore]` を後から付ける、期待を実装の出力に合わせて書き換える、拒否の行を減らす、gc-stress の構成で落ちる試験を除く、golden の期待を理由の説明なしに書き換える。
4. **原則 P1（受理の範囲）**: （再開1で補う）契約の定義・証明が Lean にあることと、実入口がその契約を使うこと（`Primitive.provider`・`Primitive.signature`・`Body` の参照先）を分けて確かめる。P3 の対照例（checks.md 第10節）のうち当該の単位の行を完了条件に入れる。 どの単位の後も、処理系の受理は Lean の実入口 `S/CheckAccept.lean` の `checkProgramAccepted` の受理の範囲に収まる。「Lean が受理する」は、核の型付け（`HasTypeVQ`・`HasTypeCQ`）でなく、`checkProgram` が読む標準表（`L/StandardModelSignatures.lean` の `Primitive.signature`・`precisionProvider`・`predicateProvider`、`L/StandardModelDeclarations.lean` の本体の行、`L/PublicNames.lean` の公開名の対応）と `acceptProgram` の判定である。各単位の節の「P1」に、どの定義まで辿るかを名指しした。受理を広げる単位は、スロットを参照する篩を引数の位置（逆変の位置）に置く形を探りに必ず入れる（RV-R10b.C の見落とし）。
5. **報告と実装を一致させる**。results.md の「済み」は、完了条件の各項目について、実行したコマンドと出力の行を写したものだけとする。走らせていない項目は「未実施」、sandbox で落ちる既知の項目は「sandbox の既知の失敗」と書く。取りまとめは取り込みの前に、完全名を自分で実行し直し、grep の条件を数え直す。
6. **実装の規約**（AGENTS.md の写し）: 言語の規則の失敗を panic で表さない。`unwrap`・`expect`・添字を使わない（試験のモジュールを除く）。`as` の数値の変換は値が収まることが明らかな箇所に限る。実行時の値を辿る処理は明示の積み重ね（`Vec`）で書く。再帰の関数（式・型・値・構文を辿る関数）に局所や欄を足さない。足す必要があれば補助の関数へ出す（R30.32 の後に型の構文解析の枠が 800 から 1,328 バイトに増えた）。英語の文は `diag::codes` と各モジュールの `text` にまとめる。コメントは日本語で「なぜ」を書き、根拠は今の設計書の節で示す。作業 ID（R40.nn）を本番のコードへ残さない。`unsafe`・大域の可変状態・`todo!()` を使わない。組込みは `builtin!` の宣言で書き、値を作る本体は確保の前に大きさを確かめる。
7. **標準のソースを変えた単位**: `cargo run -p benitoite --example gen_skill` で生成の Skill を作り直す（手で直さない）。標準のソースの文書の例（`//!` の ` ```benitoite test `）を変えたら `stdlib_doc_examples` を名指しする。 `tests/stdlib_doc_examples.rs` はモジュールごとの文書の例の件数（83〜96行の `expected`）を固定しているので、例の数を変える単位はこのファイルを触るファイルに含め、件数を変えた理由を results.md に書く（N4）。
8. **試験**: test-audit（`.claude/skills/test-audit/SKILL.md`）の作成時の関門の四つの問いに答え、results.md に書く（SKILL.md の文のまま）。Lean の定義を行にした表の形の試験では、行ごとに Lean の定義名をコメントに書き、期待は Lean の定義を読んで書き、実装の出力から写さない。受理の行を足したら、同じ表に拒否の行を少なくとも一つ足す。深い入れ子・長いリストの試験は `cfg!(feature = "gc-stress")` で大きさを下げ、gc-stress の構成で一件が数十秒以内であることを確かめる。10 秒を超える試験を足すときは長い試験にするかを results.md で判断する。
9. **完了条件の確かめ方**: 各完全名について `cargo test -p benitoite --lib -- --exact <名前>`（統合試験は `--test <ターゲット> -- --exact <名前>`）を実行し、出力の `test result: ok. 1 passed` を results.md に写す。標準のソースを変えた単位は、次の四件を必ず名指しする（`StdlibBodies::All` で全ての標準の本体を検査する試験）: `typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`、`ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`、`resolve::tests::all_stdlib_sources_resolve`、`pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`。
10. **作業末の記録**: `git diff <B_WORK> -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'` の各行を results.md に写し、試験のモジュールの外の行には、事実を落とすのか義務を落とすのかと、なぜ弱めないのかを書く。
11. **検査**: 途中は単位の節の「途中の検査」だけを実行し、作業末に checks.md 第2節の work を一度実行する。結果は `r40/<小文字作業ID>/results.md` に書く。work が途中の単位で止まったら、走った単位と走らなかった単位を名前で分けて書く（「失敗は一件だけ」と書かない）。
12. **sandbox の制約**: 担当の sandbox はソケットの操作を断るので、`runtime::io::http::tests` の6件と golden の `network/` の10入力は担当の環境で落ちる（既知）。担当はこれらを「sandbox の既知の失敗」と書き、他の失敗と混ぜない。
13. 見込みの上端の 2 倍を超えたら、ビルドと関係する検査が通る区切りで止め、済んだ範囲・原因・残り・再見込みを報告する。
14. **取り込みの条件**: 途中の成果を P1 を満たさない状態で取り込まない。Lean の行に依る単位は、Lean の単位の四条件（units-lean.md の冒頭）がそろった取り込みの後にだけ起動する。標準の宣言に篩を置く単位（R40.03 の取り込みを含む）は、在庫の篩型の対応（R40.06b）と交換の書き出しの篩型の対応（R40.35a〜.35c）の全ての取り込みの後にだけ取り込む（R40.03 の work で在庫の試験が落ち、RV-R40-plan-2 の所見1 で交換の書き出しの試験が落ちると分かったため）。 標準の宣言（組込みの表の精密な型を含む）に篩を置く全ての単位は、完了条件に `cargo test -p benitoite --test desugar_export` の全件と、detail.md 第7.2節でその変更に当たる既存の交換試験の完全名を含める。既存の交換試験の維持は、その単位の作業木の実際の標準のソースで確かめる（J-R40-20 の案 A。試験用の標準の写しは置かない）。R40.01b と R40.36 は一回の取り込みにまとめる（R40.01b だけを先に取り込まない。N5）。
15. **完全名の確かめ方**: 存在の確認（`cargo test -p benitoite --lib -- --list` と各統合ターゲットの `-- --list` の出力）と、成功の確認（`--exact` の実行）を分けて results.md に写す。

## 群 A: 方式の確認

### R40.01a Checked* の宣言形を試験で確かめる（A1。標準のソースを変えない）

- **経緯**: 最初の R40.01 は読みの段で止めた（[r40.01/results.md](r40.01/results.md)）。Lean の公開の検査関数の結果は篩の無い data で、R40-L.01 が要る。三つの宣言案は Lean の述語へ同じ形で写るとソースで読んだが、試験は未実施である。RV-R40-plan の所見2 により、宣言の変更（R40.01b、群 B）と分けた。
- **目的**: signatures.md 第1.1節の三つの宣言案を、試験用のソース（標準のソースでなく試験の入力の文字列）に置き、型検査の出力 `TypeckOutput::record_refinements` の述語が Lean の `checkedIntegerType`・`checkedLengthType`・`checkedIndexType` の述語と連言の入れ子・等号の向きまで一致することを確かめる。
- **触るファイル**: `src/typeck/tests/refinement.rs`。
- **完了条件**: `typeck::tests::refinement::range_checked_records_match_lean_predicates`（三行。各行のコメントに `InternalContracts.checkedIntegerType` 等の名前。期待は Lean の定義を読んで `Pred` で組む）。同じ試験に拒否の行として、試験用の宣言の同じモジュールで端点を逆にした構築 `CheckedInteger(minimum: 1, maximum: 0, value: 0)` が E0474 になる行。一致しなければ止めて、J-R40-3 の案 A を取りまとめへ返す。
- **起こりやすい弱め方**: 期待を実装の出力から写す。連言の順が違うのを「意味は同じ」として通す（交換の比較で差になる）。
- **P1**: 標準のソースを変えないので受理は変わらない。
- **依存**: なし。
- **見込み**: 30〜45 分。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::refinement`。

### R40.02 構成子の判定と data の欄を含む精密な署名を組込みの表で与える（A2、J-R40-14 案 a）

- **経緯**: 最初の R40.02 は止めた（[r40.02/results.md](r40.02/results.md)）。data の `Option.Some` の欄を射影する表層の綴りが処理系に無く、Lean の `someField` も内部の欄参照だけである。J-R40-14 の推す案 a で決め直した（回答が案 b なら、この節を書き直してから起動する）。
- **目的**: `List.head`・`List.tail` の精密な型を、処理系の組込みの表で `Pred::ConstructorIs`・`Term::Field` を組んで与える。`std/List.bnt` の二つの宣言は基の型のままにする。表層で書ける精密な署名（append・toList・fromList・`replaceValues`）はこの表に入れず、`.bnt` に書く（R40.03 と同じ）。
- **触るファイル**: `src/builtins/table.rs`（精密な型の表と照合）、精密な型を型検査の組込みの scheme の作成に使う `src/typeck/` の一ファイル（`git grep -n 'builtin_scheme\|decl_types' src/typeck` で、組込みの宣言から scheme を作る箇所を数えて results.md に写し、一つに限る。二つ以上の経路があれば止める）、`src/typeck/tests/refinement.rs`。
- **署名**: signatures.md 第3.2節の `builtin_precise_scheme(id, names: &StandardNames)` と `StandardNames`（RV-R40-plan-2 の所見4）。
- **手順**: (1) `StandardNames::from_resolved(resolved: &ResolveOutput) -> Option<StandardNames>`（`ResolveOutput::stdlib` で `Benitoite.Option.Option`・`Benitoite.Option.Some`・`Benitoite.Option.None` を引く）と `builtin_precise_scheme(id, names) -> Option<Scheme>` を置き、`List.head`・`List.tail` の二行だけを返す。束縛を引けなければ型検査は `InternalError` にする（黙って通常の型へ落とさない）。(2) 型検査は、組込みの宣言の scheme を作るときに表の行があれば、表の型の篩を外した基が宣言の型と構造で等しいことを確かめ、等しければ表の型を使う。等しくなければ処理系の不具合（`InternalError`）にする。(3) 利用者の篩の `Option.isNone` は今と同じ E0469。
- **完了条件**: `typeck::tests::refinement::precise_builtin_schemes_match_lean`（二行。述語を Lean の `headPredicate`・`tailPredicate`（`someField = ⟨"Option","Option.Some",0,.list⟩`）を読んで組み、構造の等号で比べる）。`builtins::table::tests::precise_scheme_bases_match_declarations`（表の全行で、篩を外した基が `.bnt` の宣言と一致）。利用者のファイルの `Option.isNone(o)` が E0469 のままの行（`typeck::tests::refinement` の既存の試験か新しい一行）。共通の指示 9 の四件。 checks.md 第10節の行18（この単位の関数で書いた形: `List.tail` か `List.head` を値でない引数で呼んだ結果の事実を使う形。R40-L.11c の (4) の `#guard` と同じ入力。RV-R40-plan-claude の処置の確認の C3）。
- **起こりやすい弱め方**: 基の照合が合わないときに表の型を黙って捨てる（精密な事実が消えて受理が狭まるだけに見えるが、宣言と表の食い違いを隠す）。照合を省く。
- **P1**: Lean の p260・p267 の参照先 `source0 = StandardHeadTail.builtins` の `headSignature`・`tailSignature` と同じ述語。利用者には綴りを開けない。
- **依存**: R40.06b（在庫の篩型の対応。組込みの表の精密な型も在庫の関数の署名に出る）、R40.35a〜.35c（取り込みの条件。組込みの表の精密な型も交換の書き出しに出る）。
- **見込み**: 75〜120 分（第10節の行18 を含む）。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::refinement builtins::table`。

### R40.03 非公開の組込み `Map.replaceValues`（A4。済み）

- **状態**: 済み。別の作業木の `m014/r40.03`（`f9e5c5139`）。最初は触るファイルに `src/typeck/tests/refinement.rs` が無く止まり（RV-R40-plan の所見14 と同じ）、取りまとめが足して再開した。完了条件は全て成功と報告された（取り込みの前に取りまとめが完全名を実行し直す）。
- **置いた形**: `src/builtins/funcs/map.rs` の純粋な組込み `replace_values`（確保の前に上限と同長性を確かめ、長さの不一致は `Stop::Internal`、元の鍵の表現と鍵の順を保つ）。`std/Map.bnt` に非公開の `@builtin("Map.replaceValues") function replaceValues[K: key, V, U](m: Map[K, V], values: List[U]{vs | List.length(vs) = Map.size(m)}) -> Map[K, U]{r | Map.size(r) = Map.size(m)}`。利用者からの名前の呼び出しは E0330。宣言の署名と Lean の `StandardMapReplaceValues.signature` の一致の試験。
- **触るファイル（済みの単位の記録）**: `src/builtins/funcs/map.rs`、`std/Map.bnt`、`src/builtins/table.rs` の試験、`src/typeck/tests/refinement.rs`。
- **取り込みの条件**: 取りまとめの work で `tests/declarations.rs` の在庫の試験4件が落ちた（篩付きの標準の宣言を在庫が表せない。R40.06b の経緯）。R40.03 のコミットは、R40.06b と R40.35a〜.35c の全ての取り込みの後に取り込む（RV-R40-plan-3 の所見5）。R40.06b の先行の検査で R40.03 の標準の宣言を試験用に使うこと（R40.03 の変更をその作業木へ写して在庫の試験を走らせる）と、R40.03 のコミットを計画の枝へ取り込むことは別の行為である。
- **申し送り**: 交換の名前 `%Map.replaceValues` との対応は R50。R40.10（Map.map の本体）はこの宣言を使う。R40.15a は同じ方式（`%` の無い名前の非公開の `@builtin` 宣言）を使う。

### R40.04 Codec の後処理の代表（A3。三条件と篩付きの別名の target）

- **目的**: 欄の条件・欄の依存・record 全体の条件を持つ代表の decode を、通常の decode の後に `Refinement.check` で検査する形で手書きし、derive の生成（R40.21）が写す形を固定する（RV-R40-plan の所見9）。
- **代表**（detail.md 第2.3節）: 基の record `record Span low: Integer{l | 0 <= l} high: Integer{h | low <= h} end record`、篩付きの別名の target `type Window = Span{s | Span.high(s) - Span.low(s) <= 10}`、構築子 `Span(low:, high:)`、検査後の結果型 `Result[Window, Codec.ConversionError]`、通常の decode の型 `SpanRaw`（欄の篩を外した同じ欄の並びの非公開の record）。
- **触るファイル**: `src/typeck/tests/trust_boundary.rs`（手書きの生成物の型検査）、`tests/l21_json.rs`（実行の試験）。標準のソースは変えない。
- **署名**: signatures.md 第4節。
- **完了条件**: `typeck::tests::trust_boundary::refined_record_decode_postprocess_checks`（型検査が通る）。`l21_json` の新しい試験 `refined_record_decode_checks_in_order` の6行。期待は L40 の `checksBody`・`decodeThen_firstReturn` の順（通常の decode の失敗が先、次に欄を宣言順、最後に全体）を読んで書く。(a) `low = 0, high = 3` は `Ok`。(b) `low = -1` は経路 `[Field("low")]`。(c) `low = 5, high = 3` は `[Field("high")]`。(d) `low = 0, high = 11` は全体だけで失敗し、経路 `[]`。(e) 型違い（`low` が文字列）は通常の decode の失敗をそのまま返す。(f) 余分な鍵と `low = -1` が同時なら、通常の decode の余分な鍵の失敗が先（J-R40-6 (2)）。失敗の `ConversionError` の四欄は J-R40-6 の回答（未回答なら推す案 A）で書く。
- **起こりやすい弱め方**: 後処理の失敗を `Ok` に包む。最後の全体の検査を書き忘れる（(d) が捕まえる）。篩の検査を通常の decode の前に混ぜて最初の失敗の順を変える。
- **P1**: 後処理は通常の言語の本体で、使う組込みは `Refinement.check`（p392）だけである。新しい組込みを足さない。
- **依存**: なし。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::trust_boundary`、`cargo test -p benitoite --test l21_json`。

### R40.05a Property の篩付きの生成器と縮小器の最小本体と完全署名（A5・A6）

- **目的**: 篩付きの値を作る根拠と依存の順を、試験用の最小の本体で固める（RV-R40-plan の所見7）。標準のソースは変えず、試験の入力として次の四つを書き、型検査が通るかを確かめる。
  1. 区間の整数: `Random.nextInteger(generator, low, high + 1)` の結果（上端を含まない）を `if r < low then low else if high < r then high else r` で端点の中へ収める。比較の枝の事実で `Integer{x | low <= x and x <= high}` を示す。`high + 1` のあふれ（`high` が Integer の最大値）は `if low = high` の分岐と同じく先に分ける。
  2. 長さの List: 長さ `n` を区間の生成で決め、累積 `acc: List[T]{a | List.length(a) = k}` へ精密な `List.append`（R40.07）で一つずつ足す再帰。R40.07 の前は、精密な `append` を宣言した試験用のモジュールで型だけ確かめる。
  3. 文字数の String（J-R40-18 の案 A のときだけ）: 文字の List を作り `String.fromCharacters` で文字列にする。型付けには `characterCount(fromCharacters(cs)) = List.length(cs)` の変換の関係が要り、今の `fromCharacters` は通常の署名（Lean の参照先も `source5` の通常の署名）なので、この単位では R40.37 の精密な署名を宣言した試験用のモジュールで型だけを確かめる（RV-R40-plan-2 の所見3）。案 B なら書かない。
  4. 篩付きの縮小器のアダプタ: signatures.md 第2.6節の `refineShrinker`。候補を `narrow`（`Refinement.check` で篩付きの型へ移す関数）で調べ、`Ok` だけを Yield し、`Error` は Skip にする。
- **触るファイル**: `tests/property_library.rs`（試験の入力と型検査の結果）。
- **完了条件**: `property_library` の新しい試験 `refined_generator_shapes_typecheck`（1〜4 の型検査の成否。成立しない形は理由と要る契約を results.md に写す）。`Gen` の共変を確かめる行（篩付きの生成器を旧の `Gen[Integer]` を受ける関数へ渡して受理）。`Shrinker` が共変でないこと（篩付きの縮小器を通常の縮小器として渡す形の受理・拒否を変性の推論の結果のとおりに書く）。
- **起こりやすい弱め方**: 生成した値を `Refinement.check` で調べ、失敗なら引き直す（捨てる繰り返し）。篩を満たさない値を返して後で検査する。
- **P1**: Property は合成表に行を持たない通常の本体である。乱数の結果に精密な契約を足さない（Lean の合成表に乱数の行が無い）。比較の枝の事実（R10b）と変性の推論（D14）の既存の規則だけで型検査が通ること。
- **依存**: J-R40-7 の回答。2 の本実装は R40.07 の後（R40.05b）。
- **見込み**: 45〜60 分。
- **途中の検査**: `cargo test -p benitoite --test property_library`。

### R40.06b 在庫が篩型を表す（篩型の行と版の切り替え。標準の宣言に篩を置く全ての単位より前）

- **経緯**: R40.03 の版で取りまとめが work を走らせたところ、`tests/declarations.rs` の在庫の試験4件（`inventory_json_keeps_user_key_mappings_as_strings` ほか）が `invalid declaration inventory type, kind, or signature` で落ちた（記録は別の作業木 `m014/r40.03` の `r40/r40.03/results.md`「取りまとめの work」）。`examples/derive_inventory/mod.rs` は読み込んだ全てのモジュールの関数（標準の非公開の関数を含む）を `functions` の表にし、`schema.rs` の `Ty::Refined(_) => Err(text::INVALID_SCHEMA)` が篩型を断る。標準の宣言に篩付きの署名を一つでも置くと、そのモジュールを読み込む在庫が全て失敗する。したがって、標準の宣言に篩を置く全ての単位（R40.03 の取り込み、.02・.07・.09・.01b・.05b・.12・.14・.15a・.15・群 F）は、この単位の取り込みの後にだけ取り込む。
- **目的**: 在庫の型の木に篩型の行を足し、在庫の版と意味ハッシュの版を上げ、`derive.py` が新しい版を読めるようにする。篩付きの欄を持つ target の生成は、この単位ではまだ行わず、`derive.unsupported_refinement` で明示に断る（R40.21・.22 で生成を足す）。
- **触るファイル**: `crates/benitoite/examples/derive_inventory/schema.rs`・`mod.rs`（503行の出力の `"version":4` を変える。RV-R40-plan-2 の所見6）・`README.md`、`crates/benitoite/tests/declarations.rs`、`tools/derive/derive.py`（`INVENTORY_VERSION`・`HASH_VERSION`・在庫の検査 `validate_inventory`・意味ハッシュ）、`tools/derive/test_derive.py`、`tools/derive/README.md`（在庫と版の節）。
- **署名**: signatures.md 第3.4節の篩型の行 `{"tag":"refined","base":<型>,"binder":<束縛名>,"predicate":<述語の項>}` と述語の項の形（自己の束縛・前の欄・record 全体の参照を区別する）。版の番号は J-R40-8 の回答。在庫が標準の非公開の関数を `functions` の表に入れ続けるかは J-R40-17 の回答に従う。
- **完了条件**: (a) R40.03 の `Map.replaceValues` の宣言（篩付きの署名）を含む標準のソースで、`declarations` の既存の全件が通る（R40.03 の work で落ちた4件を名指しする）。(b) 新しい試験 `inventory_writes_refined_signatures`（篩付きの引数・結果・依存する引数の関数の署名が篩型の行で書かれ、読み戻して元の型と構造で等しい）。(c) `python3 -B tools/derive/test_derive.py` の全件と新しい行（新しい版の在庫を読む、旧の版の在庫・manifest を断る、篩型の行の述語を意味ハッシュに含める〔述語だけが違う二つの関数の署名でハッシュが違う〕、篩付きの欄を持つ target を `derive.unsupported_refinement` で断る、篩の無い target の生成した字面と意味ハッシュ以外の記録が旧と同じ）。(d) `cargo build -p benitoite --example derive_inventory`。
- **起こりやすい弱め方**: 篩型の行を基の型だけで書く（篩を落とす）。篩付きの署名の関数を `functions` の表から黙って除く（除くなら J-R40-17 の回答として行う）。述語を書けないときに空や `true` にする。
- **P1**: 道具の在庫は処理系の受理に影響しない。
- **依存**: J-R40-8・J-R40-17 の回答。R40.03 の作業木と同じ標準のソースで (a) を確かめるため、取りまとめは R40.03 の変更をこの単位の作業木に写して渡す（試験用の使用）。R40.06b は先に取り込み、R40.03 の取り込みは R40.35a〜.35c の後にする（RV-R40-plan-3 の所見5）。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --test declarations`、`python3 -B tools/derive/test_derive.py`。

### R40.06c 欄の篩・record 全体の篩・別名の target の読み出し元（A7・A9）

- **目的**: 在庫が record の欄の篩と全体の述語を失わずに読むようにする（RV-R40-plan の所見8・9）。今は欄の型を `adt.ctors.first().fields`（篩を除いた型）から読む（`examples/derive_inventory/mod.rs:149`）。篩は `TypeckOutput::record_field_types`（元の欄の型）と `record_refinements`（全体へ移した述語）にある（`src/typeck/decls.rs:2491` 以降）。篩付きの別名（`Item::Alias` で基が record の篩付きの型）を target の収集に足す。交換の書き出しとは共有しない（J-R40-15）。
- **触るファイル**: `crates/benitoite/examples/derive_inventory/mod.rs`・`schema.rs`・`README.md`、`crates/benitoite/tests/declarations.rs`。
- **完了条件**: `declarations` の新しい試験 `inventory_reads_refined_fields_and_aliases`（R40.04 の `Span`・`Window` から、欄の篩・欄の依存・別名の全体の述語を全て読み、自己・前の欄・record 全体の参照を区別した述語の項として読み戻せる。篩の無い record の在庫が旧と同じ。PathBases の欄を断る〔DET-R12〕）。既存の `declarations` の全件。
- **起こりやすい弱め方**: 篩を読めないときに基の型だけを書く（生成器が篩を知らずに通る）。前の欄の参照を文字列のまま埋め、読み戻せない形にする。
- **P1**: なし。
- **依存**: R40.06b、R40.04（代表）。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --test declarations`。

### R40.06d 篩を持つ再帰の容器の有限基底（A10、J-R40-16）

- **目的**: 長さの下限を最小の費用へ反映し、有限基底の有無・最小費用・`derive.no_finite_base` の判定までを置く（J-R40-16 の推す案 a。RV-R40-plan-2 の所見5）。今の `tools/derive/type_graph.py:116` の `cost` は List・Option・Map を 0 とする。篩の基の型を辿る処理（篩型の行の `base` を型の辺に入れる）は、R40.20 から前倒ししてこの単位で置く。実際の生成はこの単位では行わない（R40.22）。
- **触るファイル**: `tools/derive/type_graph.py`、`tools/derive/test_derive.py`。
- **完了条件**: `python3 -B tools/derive/test_derive.py` の全件と新しい行。試験は型の木（在庫の行を模した辞書）を直接 `type_graph.py` に渡して判定を確かめる。(a) `record Node children: List[Node]{xs | 0 < List.length(xs)} end record` を `derive.no_finite_base` で断る。(b) 有限基底を持つ対照（`record Tree children: List[Tree] end record` は最小 1、`record Pair2 items: List[Leaf]{xs | 2 <= List.length(xs)} end record` は最小が葉2つ分）。(c) 下限の無い篩（`List[T]{xs | List.length(xs) <= 3}`）は費用 0 のまま。J-R40-16 が案 b なら、篩を持つ再帰の容器を `derive.unsupported_refinement` で断る行に置き換える。
- **起こりやすい弱め方**: 下限を無視して 0 のままにし、生成の実行時に篩の検査で落とす。
- **P1**: なし。
- **依存**: R40.06c（欄の篩の読み）。
- **見込み**: 45〜60 分。
- **途中の検査**: `python3 -B tools/derive/test_derive.py`。

### R40.06a リストのパターンの非空の事実（A8。済み、止めた形）

- **状態**: 済み（止めた形）。[r40.06a/results.md](r40.06a/results.md)。Lean の `.matchE` は照合の対象を新しい変数へ束縛し、非空の事実はその新しい変数にだけ付く。外側の `xs` の非空は Lean でも導けないので、今の拒否は P1 に合う。処理系と試験は変えていない。
- **申し送り**: 外側の変数の非空を使えるようにするかは J-R40-12。R40.14 と O142 は、実際に受理される非空の取り方で完了条件を書く（R40.14）。

### R40.15a `List.at`・`Range.getFrom` の本体の方式（A11）

- **目的**: 二つの新しい安全な入口の本体を、Lean の `safeGetBody`・`sameLengthBody`（`L/StandardSafeBodies.lean:116`）と同じく、要素を直接取り出す非公開の組込みを呼ぶ形に固める（RV-R40-plan の所見6）。`List.get` を呼んで `None` を到達不能にする形は、`List.get` の戻り値と入力を結ぶ契約が無いので型付けできない。`List.get` に精密な署名を足さない（K09）。
- **最初の 15 分（読むだけ）**: R40.03 の非公開の `@builtin` 宣言の方式（`std/Map.bnt` の `replaceValues`）と、既存の `%List.getFront`（`src/builtins/funcs/list.rs:178`、`builtins::table` の `ListPatternOp::Get(ListEnd::Front)`、内部の型は `function[T](List[T], Integer) -> T`）を読む。`%` の名前は `.bnt` に宣言しない今の不変条件（`table.rs` の試験）を保つため、同じ本体を `%` の無い名前の非公開の組込み（例 `List.getFront`）として足すか、既存の項目を共有するかを決め、results.md に書く。
- **触るファイル**: `src/builtins/funcs/list.rs`、`std/List.bnt`（非公開の宣言を一つ足すだけ）、`src/builtins/table.rs` の試験、`src/typeck/tests/refinement.rs`。
- **完了条件**: 非公開の組込みの宣言の型が Lean の `StandardSafe.frontSig`（`(xs: List[T], index: Integer) -> T`、篩なし）と同じことの試験 `typeck::tests::refinement::front_getter_signature_matches_lean`。範囲外の添字は `%List.getFront` と同じ停止（Lean の `frontReply` の `.err`。処理系では今の `%List.getFront` の範囲外の扱いを読んで同じにする）の lib の試験。利用者のファイルから名前で呼ぶと E0330。共通の指示 9 の四件。
- **起こりやすい弱め方**: 範囲外で既定値や最後の要素を返す。
- **P1**: p377 の参照先 `source25 = StandardSafe.builtins`、`safeEntries` の fresh の2行。交換の名前の差は R50 へ申し送る。
- **依存**: R40.03（済み）、R40.06b（在庫の篩型の対応）、R40.35a〜.35c（取り込みの条件）。
- **見込み**: 30〜45 分。
- **途中の検査**: `cargo test -p benitoite --lib -- builtins::funcs::list typeck::tests::refinement`。

群 A の完了条件: detail.md 第7節の A1〜A12 の各行を「確かめた形」か「止めた形」に判定し、signatures.md の未確定の欄を閉じた差分を取りまとめが signatures.md へ写す。Lean の R40-L.00 で `checkLength` の本体の方式が決まる。

## 群 X: 交換の書き出しの篩型

[units-x.md](units-x.md) に分けた（再開4）。R40.34・.35a・.35b・.35c・.36 の5単位である。

## 群 B: 精密な署名と本体

### R40.01b Range の Checked* の宣言と検査関数の本体を変える（A1）

- **目的**: R40.01a で確かめた宣言の形を `std/Range.bnt` に置き、`checkInteger`・`checkLength`・`checkIndex` の本体を Lean の R40-L.01a2 の本体の写しにする。本体は R40-L.01a2 の形（`r40/r40-l.01a2/results.md` 第4節。R40-L.00 の判断の後、比較の事実から record を直接構築する案が Lean で導けないので案2に改めた）とする。三本とも、比較の後に構築した record を、結果型を明示した `Refinement.check` へ渡し、`Result.Ok(c)` の値を Range の `Result.Ok` に包んで返す。`Result.Error(_)` の腕は、比較の範囲外の失敗と同じ構成子・同じ引数の Range の誤りを返す。`checkLength` と `checkIndex` は `List.length(values)` を先に束縛する（`checkIndex` は関数の先頭で束縛する）。
- **触るファイル**: `std/Range.bnt`（三つの record の宣言、三つの検査関数の本体、`import Benitoite.Unofficial.Refinement` の一行）、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`、`tests/declarations.rs`（Checked* の行の期待を確かめるだけ。変えるなら止めて報告）、`tests/stdlib_doc_examples.rs`（例の数を変えるとき）、`gen_skill` の生成物。
- **完了条件**: 共通の指示 9 の四件。`std/Range.bnt` の文書の例が `stdlib_doc_examples` で通る。`refinement_domains` の Range の行（R40-L.01c の局所確認と同じ入力: 三つの検査関数の成功値を精密な射影へ渡す受理と、契約を越える主張の拒否。射影の精密化は R40.12 なので、この単位では成功値の欄の取り出しが篩の事実を持つことまで）。旧の `RangeError`・`LengthError`・`IndexError` の値と Show が変わらないことを既存の Range の試験で確かめる。 `desugar_export` の既存の交換試験 `export_interval_identity`・`export_interval_manifest`（生成器の入力の `List.length`）と `batch3::export_batch4_checked_lists`（`List.length`・Range の検査関数）が通る（RV-R40-plan-3 の所見1）。 `tests/declarations.rs` の `checked_lists_hide_representation_and_bind_indices_to_their_list` の Checked* の行が、欄の篩の後もちょうど `[E0340]` で通る（E0474 等が加わるなら期待を変えずに止めて報告。RV-R40-plan-claude の N3）。`src/typeck/tests/variance.rs` の `inferred_variances_verify` が通る（Checked* は `@opaque` のまま不変）。checks.md 第10節の行17。 checks.md 第10節の行18（この単位の関数で書いた形: `List.length` を値でない引数で呼んだ結果の事実を使う形。A1b の推す案 (i) のとき。R40-L.11c の (4) と同じ入力。C3）。 Lean が新しく断る向きの確認として、精密にした `List.length` を関数の値として渡す形（`List.map(xs: xss, f: List.length)`）の処理系の受理を `refinement_domains` の行で確かめ、R40-L.01c の同じ形の `#guard` の結果と results.md に並べる。処理系だけが受理するなら止めて報告する（RV-R40.A の所見8）。
- **起こりやすい弱め方**: 本体が構築の義務を満たせないときに欄の篩を外す。`Refinement.check` の `Error` の腕で `Ok` を返す、`Error` の腕を落とす、比較の範囲外の失敗と違う誤りを返す。（`Refinement.check` を通す包み方そのものは R40-L.01a2 の本体の写しであり、弱め方ではない。RV-R40.A の所見4）
- **P1**: R40-L.01c の取り込みの後にだけ起動する。処理系の検査関数の結果の型は、Lean の R40-L.01b で切り替えた公開名の本体の型と同じ。
- **依存**: R40.01a、R40.06b（在庫の篩型の対応）、R40.35a〜.35c（取り込みの条件。共通の指示14）、R40-L.01c（と A1b の推す案 (i) なら R40-L.03a と、それに対応する処理系の `List.length` の精密な署名。R40.01b の触るファイルに `std/List.bnt` の `length` の宣言の一行を足す）、R40-L.13b と R40.38（検査済みの値を射影・検査関数へ渡す受理の行。J-R40-22）。取り込みは R40.36 と一回にまとめる。
- **見込み**: 75〜120 分（第10節の行17・18 と RV-R40.A の所見8 の行を含む）。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::refinement`、`cargo test -p benitoite --test refinement_domains`。

### R40.07 List.append の精密な署名と head・tail の組込みの表の統合確認

- **目的**: `List.append` の `.bnt` の宣言の結果型を Lean の `appendSignature` と同じ篩にする。`List.head`・`List.tail` は R40.02 の組込みの表で精密な型を持つので、宣言の字面を変えず、表の型が型検査の結果として使われ、正常な結果の篩を呼び出し側が事実として使えることを統合の試験で確かめる（RV-R40-plan-2 の所見4・6）。三つとも Lean の参照先は `source0 = StandardHeadTail.builtins`（p255・p260・p267）である。
- **触るファイル**: `std/List.bnt`（`append` の宣言の一行）、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`。
- **完了条件**: `typeck::tests::refinement::list_append_signature_matches_lean`（`appendSignature` の述語と構造の等号）。`refinement_domains` の新しい行: (a) `match List.head(xs) with case Option.None -> …` の枝で `List.length(xs) = 0` が使える受理、(b) `List.tail` の `Some(ys)` で `List.length(ys) = List.length(xs) - 1` が使える受理、(c) `List.append` の結果が非空として渡せる受理、(d) 拒否の行として `None` の枝で `0 < List.length(xs)` を要求する関数へ `xs` を渡す形が E0474、(e) 逆変の探りとして `function(xs: List[Integer]{v \| 0 < List.length(v)}) -> Integer` を `List.head` の結果の分岐の中で引数に取る関数値の形。共通の指示 9 の四件。交換の書き出しの試験（`desugar_export` の全件）が通る。 checks.md 第10節の行13（RV-R40-plan-claude の N9）。 checks.md 第10節の行18（この単位の関数で書いた形: `bind t <- List.tail(xs: List.append(xs: xs, x: 1))` の後に `List.length(xs)` との等号を要する呼び出し。R40-L.11c の (4) と同じ入力。C3）。
- **起こりやすい弱め方**: head・tail の精密な型を `.bnt` に書こうとして写せない綴りを `True` にする。`List.get` にも篩を足す（K09 で不採用）。
- **P1**: Lean の `source0` の `headSignature`・`tailSignature`・`appendSignature` と同じ述語。`List.get`・`prepend` 等に篩を足さない。
- **依存**: R40.02、R40.06b、R40.35a〜.35c（取り込みの条件）。
- **見込み**: 60〜105 分（第10節の行13・18 を含む）。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::refinement`、`cargo test -p benitoite --test refinement_domains`。

### R40.08 List.map・filter の本体と精密な署名

- **目的**: `map`・`filter` と非公開の `mapFrom`・`filterFrom` を、L40 の本体の字面（`l40/e/results.md`「R段への申し送り: 本体の字面」）と精密な署名にする。
- **触るファイル**: `std/List.bnt`、`tests/runtime_builtins.rs`（実行の順・回数）、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`（受理・拒否の行）。
- **署名**: signatures.md 第2.1節の map・mapFrom・filter・filterFrom。
- **完了条件**: 本体が型検査を通る（共通の指示 9 の四件）。`runtime_builtins` の新しい試験 `list_map_filter_callbacks_run_once_in_order`（callback の呼び出しを Reference で記録し、順・回数・途中の Fail の後に進まないこと、`filter` の keep が偽の要素を落とすこと、長さ 0・1・3 の入力）。`typeck::tests::refinement::list_map_filter_signatures_match_lean`（Lean の b103・b104・b101・b102 の tel の述語と構造の等号）。`refinement_domains` に `List.map(xs, f)` の結果の長さを `List.length(xs)` と等しいとして使う受理と、`filter` の結果を同じ長さとして要求する拒否の行。逆変の探り: `f` に引数の篩を持つ関数値（`function(value: Integer{v \| 0 <= v}) -> Integer`）を渡す形の受理と拒否を Lean の F3 の規則（`TelClosure.apply`）と同じに。gc-stress の構成で長さ 1,000 の `map` を一度走らせる（`cfg!(feature = "gc-stress")` で 100）。 既存の交換試験 `named::standard_library_calls_require_named_arguments`（`List.map` の宣言の書き出し）と `export_interval_identity`・`export_interval_manifest`（生成器の入力の `List.map`）が通る。 checks.md 第10節の行14と行18（処理系の側）。
- **起こりやすい弱め方**: `tail` の `None` の枝で例外を投げる（型検査の上で届かないなら `acc` を返す字面のまま）。callback の結果を捨てて長さだけ合わせる。
- **P1**: 合成表の精密側の本体（`FunctionNames.rename true "List.map"` が指す b103 等）と同じ本体と tel。交換の入口は header を `trustedFuns` として信頼するので、処理系の header と Lean の宣言の一致は `list_map_filter_signatures_match_lean` と R40-L.11b の対応の例で確かめる（N12）。
- **依存**: R40.07。
- **見込み**: 60〜105 分（第10節の行を含む）。
- **途中の検査**: `cargo test -p benitoite --test runtime_builtins`、`cargo test -p benitoite --lib -- typeck::tests::refinement`。性能の short は取りまとめが群 B の後に行い、確保の回数も見る。

### R40.09 Map・Set の toList・fromList の精密な署名

- **目的**: 四つの組込みの宣言を `StandardCollectionPrecision.signature` と同じ篩にする。
- **触るファイル**: `std/Map.bnt`・`std/Set.bnt`（四つの宣言の行）、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`。
- **完了条件**: `typeck::tests::refinement::map_set_list_conversions_match_lean`（四行）。`refinement_domains` に、`Map.toList(m)` の長さを `Map.size(m)` として使う受理、`Map.fromList(pairs)` の大きさを `List.length(pairs)` と等しいとして要求する拒否（上限 ≤ だけが分かる）、Set の同じ二行。共通の指示 9 の四件。 既存の交換試験 `named::export_generated_record_property`（derive の例の `Map.fromList`）が通る。 checks.md 第10節の行15。
- **起こりやすい弱め方**: `fromList` に等号を付ける（重複の鍵で偽。L40 の `StandardMapHigherPrecisionGap`）。
- **P1**: `precisionProvider` の四名。`Map.keys`・`values`・`size` に篩を足さない。
- **依存**: R40.06b（在庫の篩型の対応）、R40.35a〜.35c（取り込みの条件）。R40.07 と並べてよい。
- **見込み**: 30〜60 分（第10節の行を含む）。
- **途中の検査**: `cargo test -p benitoite --test refinement_domains`。

### R40.10 Map・Set の map・filter の本体と精密な署名

- **目的**: L40 の Map.bnt・Set.bnt の本体の字面と精密な署名にする。`Map.map` は `replaceValues` を使う。
- **触るファイル**: `std/Map.bnt`・`std/Set.bnt`、`tests/runtime_builtins.rs`、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`（受理・拒否の行）。
- **完了条件**: 本体が型検査を通る（四件）。`runtime_builtins` の新しい試験 `map_set_map_filter_callbacks_keep_key_order`（Map の callback が鍵の順に key・value を一度ずつ受けること、Map.map の結果の鍵の表現と順が元と同じこと、Set.map が等しい結果を縮約すること、途中の Fail の後に進まないこと）。`typeck::tests::refinement::map_set_higher_signatures_match_lean`（b108〜b111）。`refinement_domains` に `Map.map` の大きさの等号の受理と `Set.map` に等号を要求する拒否の行。 既存の交換試験 `named::export_generated_record_property` が通る。
- **起こりやすい弱め方**: `Set.map` に大きさの等号を付ける（異なる元が同じ鍵へ写る）。
- **P1**: 精密側の本体 b108〜b111。
- **依存**: R40.03（済み。`Map.replaceValues` の宣言を使う）・R40.08・R40.09。
- **見込み**: 45〜60 分。
- **途中の検査**: `cargo test -p benitoite --test runtime_builtins`。

### R40.11 欄の等号の照合

- **目的**: L40 の申し送り「欄の等号の検査」の8条件（l40/e/results.md の同名の節）を、既存の実装（R10b.31 が置いた `src/typeck/refine_ctx.rs` の `field_facts`・`collect_field_links`・`field_relation_pred`・`relation_enabled`）と一行ずつ照合し、欠けを足す。
- **触るファイル**: `src/typeck/refine_ctx.rs`、`src/typeck/tests/refine_check.rs`。
- **手順**: (1) 8条件の表を results.md に作り、各条件について既存の試験の完全名か「欠け」を書く。(2) 欠けだけを足す。再帰の関数（`collect_field_links` が再帰なら）に局所を足さない。
- **完了条件**: 表の8行に試験の完全名が並ぶ。足した試験は `typeck::tests::refine_check::` の下に置き、期待は `L/FieldFacts.lean` の `FieldLink.Valid` と `HasTypeArmsQ.plain/guarded` を読んで書く。`pipeline` の `stages_fit_the_measured_stack_` で始まる lib の試験の全件。stack_probe で型検査の再帰を測り直す（`cargo run -p benitoite --example stack_probe`、引数は checks.md 第4節）。
- **起こりやすい弱め方**: or の選択肢や guard の失敗の後続の腕へ等号を渡す（L40 の条件で禁止）。型パラメータの sort が不明な欄を整数とみなす。観測できない値を既定の整数にする。
- **P1**: L40 の `CaptureOk.field_facts`・`MatchFacts.field_equality_true`。処理系の事実は Lean の `fieldFacts n obs links` の部分集合（等しいか少ない）であること。
- **依存**: なし。
- **見込み**: 30〜60 分。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::refine_check`。

### R40.12 Range の射影・get と検査の結果

- **目的**: Range の9射影と `get` を、安全な入口19行の精密な署名と Lean の getter の本体（`L/StandardSafeBodies.lean`）にする。
- **触るファイル**: `std/Range.bnt`、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`、`tests/stdlib_doc_examples.rs`（例の数を変えるとき）。
- **署名**: signatures.md 第2.3節。
- **完了条件**: `typeck::tests::refinement::range_projection_signatures_match_lean`（10行。コメントに `checkedIntegerProjection n 0` 等）。`refinement_domains` に、`match Range.checkInteger(..) with case Result.Ok(c) -> …` で `Range.minimum(c) <= Range.value(c)` を使う受理、`Range.lengthValues(c)` を長さの篩付きの引数へ渡す受理、拒否の行として別の `CheckedInteger` の端点を混ぜる形。旧の `RangeError`・`LengthError`・`IndexError` の値と Show が変わらないことを `stdlib_doc_examples` と既存の Range の試験で確かめる。区間解析の既存の試験（`git grep -ln 'checkInteger' src/typeck/interval` で数えた試験の完全名）が通る。共通の指示 9 の四件。 detail.md 第3.7節の Checked* の対応表の「実行の試験」の行を lib か `runtime_builtins` の試験で置く: `Range.lengthValues(c)` が検査に渡した元の List と構造で等しい、`Range.get(c)` が `List.get(xs: Range.indexValues(c), i: Range.indexValue(c))` の `Some` の値と同じ、要素内の Reference の共有、Checked* の等値と鍵の順が旧と同じ（既存の試験があればその完全名を結ぶ）。 既存の交換試験 `batch3::export_batch3_range`、`export_interval_identity`・`export_interval_manifest`（`interval/` の8入力の Range の射影）、`batch3::export_batch4_checked_lists` が通る。 checks.md 第10節の行16。 R40-L.13b・.13d の `#guard` と同じ入力の Range の行（`bind ys <- Range.indexValues(c)` の後の `Range.getFrom(checked: c, ys: ys)` と、`Range.getFrom(checked: c, ys: Range.indexValues(c))` の直接の形、`requireLength(c: c, xs: Range.lengthValues(c))`）の受理と過剰な篩の拒否（J-R40-22）。
- **起こりやすい弱め方**: 射影の本体が義務を満たせないとき、結果の篩を外す。`get` の引数の篩を外して受ける。
- **P1**: `PublicNames.safeEntries` の `%Range.minimum.refined` 等の精密側の本体と、R40-L.01c の局所確認（R40-L.01 は必須（r40.01/results.md）。その取り込みの後）。
- **依存**: R40.01b、R40.11、R40-L.01c、R40-L.13b〜.13d と R40.38〜.40（`Range.lengthValues(c)` を長さの篩付きの引数へ渡す形と `getFrom` の局所束縛と直接の形の受理。J-R40-22）。
- **見込み**: 60〜105 分（第10節の行を含む）。
- **途中の検査**: `cargo test -p benitoite --test refinement_domains`、`cargo test -p benitoite --lib -- typeck::interval`。

### R40.13 R11 の公開の射影を篩の中で（J-R40-13 の案 A のときだけ）

- **目的**: 利用者のモジュールで `Range.minimum(c)` 等を篩に書けるようにする（U02 R11）。今は E0469（試行 t10）。Lean の入力の篩の注釈は名前解決の後の `Term.field` を持ち、`S/CheckFormation.lean` の `declaredTerm`→`fieldCheck` で検査されるので、受理は「公開名をどの `FieldRef` と観測の項へ写すか」と、その項を今の実入口が受けるかで決まる（RV-R40-plan-2 の所見2。前回の「Lean は断る」は誤り）。R40-L.08a・.08b でそれを確かめた後にだけ起動する。案 B なら起動せず、今の拒否を残す。
- **触るファイル**: `src/typeck/refine_lower.rs`、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`。
- **署名**: signatures.md 第3.2節の `PublicProjection`・`PUBLIC_PROJECTIONS`。行の集合は R40-L.08a で固定した9名の表と同じにする。
- **完了条件**: `typeck::tests::refinement::public_projections_follow_lean_rows`（R40-L.08a の表の名前と数が一致し、各行が R40-L.08a の `FieldRef` と観測の項と同じ `Term::Field` になる）。`refinement_domains` に、9行それぞれについて実際の篩の注釈を含む入力（例 `function v(c: Range.CheckedInteger) -> Integer{r | Range.minimum(c) <= r}`）の受理と、表に無い公開の関数（`Range.get(c)`）を篩に書く形の E0469、逆変の探りとして `c: Range.CheckedInteger` の後の引数に `x: Integer{v | Range.minimum(c) <= v}` を置く関数への呼び出しの受理と拒否。各行の入力が R40-L.08a の `#guard` の入力と同じことを results.md に表で書く。
- **起こりやすい弱め方**: 全ての一引数の公開の関数を欄へ写す。Lean の行に無い名前を足す（P1 違反）。
- **P1**: R40-L.08a の局所例と .08b の分類（.08c を置いたならその四条件）。処理系の表はその行の集合と同じか部分集合。
- **依存**: R40.12、R40-L.08a・.08b（.08b が規則の変更を要すると分類したときは R40-L.08c）。
- **見込み**: 45〜60 分。
- **途中の検査**: `cargo test -p benitoite --lib -- typeck::tests::refinement`。

### R40.14 NonEmptyList を篩付きの List の別名へ

- **目的**: D33 の移行を行う。detail.md 第3.7節の保証の対応表の全行を試験で確かめる。Lean の宣言表が `NonEmptyList.tail` の精密な本体と `NonEmptyList` の別名を持った後（R40-L.02a・.02b1・.02b2）にだけ起動する（RV-R40-plan の所見1）。
- **触るファイル**: `std/NonEmptyList.bnt`、`testdata/test/opaque-wrapper-equality.bnt`・`.stdout`・`opaque-wrapper-key.bnt`（期待の更新は対応表の行を理由に書く）、`tests/refinement_domains.rs`、`tests/test_command.rs`（読むなら）、`tests/declarations.rs`（NonEmptyList の行）、`src/typeck/tests/variance.rs`（`inferred_variances_verify` の `@opaque` の表）、`tests/stdlib_doc_examples.rs`（例の数を変えるとき）、`gen_skill` の生成物。
- **署名**: signatures.md 第1.2節・第2.4節。本体は R40-L.02a・.02b1・.02b2 で Lean に置いた本体の写しにする。
- **完了条件**: 共通の指示 9 の四件。`std/NonEmptyList.bnt` の文書の例が `stdlib_doc_examples` で通る。golden の二入力の新しい期待（等値の真偽と鍵の順は旧と同じ、表示だけが変わる）。`refinement_domains` の `o142_nonempty_list_is_usable` に、実際に受理される非空の取り方の行を足す（RV-R40-plan の所見4、r40.06a/results.md）。受理: (a) `NonEmptyList.fromList(xs)` の `Ok(ne)` の `ne` を `NonEmptyList.head`・`tail` へ渡す。(b) 精密な `List.append(xs: rest, x: h)` の結果を `NonEmptyList.head` へ渡す。(c) 引数の篩 `List[T]{v \| 0 < List.length(v)}` で受けた値を渡す。(d) `NonEmptyList.map` の結果を `NonEmptyList` として受ける。拒否: (e) 空かもしれない `List` を渡す。(f) `match xs with case [h, ..rest] -> NonEmptyList.head(xs)` の外側の `xs`（J-R40-12 の案 B のとき。Lean も断る）。各行のコメントに Lean の実入口の判断（R40-L.02b2 の `#guard` の入力と同じ形）を書く。対応表の各行の試験の完全名を results.md に表で書く。 既存の交換試験 `batch3::export_batch4_checked_lists`（`batch4/checked-lists.bnt` の `nonempty`・`mapped`・`nonemptySummary` の header に、別名の展開で篩が現れる。RV-R40-plan-3 の所見1）が、篩を保った header で通る。 名目の境界の撤廃に伴う既存の試験の置き換え（RV-R40-plan-claude の N3。detail.md 第3.7節の対応表の行を理由に書く）: (g) `tests/declarations.rs` の `checked_lists_hide_representation_and_bind_indices_to_their_list` の NonEmptyList の行（`NonEmptyList.NonEmptyList(first: 7, rest: [])` の構築・更新・表現パターン・自動アクセサがちょうど `[E0340]`）を、別名の後に構成子と欄の名前が無いことを確かめる行へ置き換える。期待の符号は、実行の前に `diag::codes` の表と名前解決の診断を読んで決め、results.md に書く。Checked* の行は変えない。(h) `src/typeck/tests/variance.rs` の `inferred_variances_verify` の `@opaque` の表から NonEmptyList を除き（`opaque.len()` は 2）、NonEmptyList の別名の型引数が List と同じく共変であることを確かめる行を足す。置き換えの前と後の試験の名前を results.md に書く。
- **起こりやすい弱め方**: golden の期待を理由なしに書き換える。`head` の本体で空の場合に既定値を返す。(f) を受理する変更を足す（P1 違反）。
- **P1**: R40-L.02a・.02b1・.02b2 の四条件。`safeEntries` の NonEmptyList の5行と `unified` の2行。`map` は `%NonEmptyList.map.refined`。
- **依存**: R40.06a（済み）、R40.07、R40.08、R40-L.02b2、R40-L.13b と R40.38（`NonEmptyList.fromList` の `Ok` の値を `head`・`tail` へ渡す受理の行が値の引数の依存列に依るため。J-R40-22）。
- **見込み**: 75〜105 分。
- **途中の検査**: `cargo test -p benitoite --test golden -- test/opaque-wrapper`、`cargo test -p benitoite --test stdlib_doc_examples`、`cargo test -p benitoite --test refinement_domains`。

### R40.15 List.at・Range.getFrom（と J-R40-5 案 A のリテラルの長さ）

- **目的**: 新しい公開の安全な入口2本を、R40.15a で決めた非公開の組込みを呼ぶ本体で足す。J-R40-5 が案 A なら、R40-L.07 の局所確認の後にリストのリテラルの長さの事実も足す。
- **触るファイル**: `std/List.bnt`・`std/Range.bnt`、`tests/refinement_domains.rs`。案 A ならリテラルの事実を作る `src/typeck/` のファイル（`E_ListRefined` に当たる処理。取りまとめが R40-L.07 の結果を受けて名指しする）、`tests/stdlib_doc_examples.rs`（例の数を変えるとき）。
- **署名**: signatures.md 第2.1節の `at`、第2.3節の `getFrom`。
- **完了条件**: `refinement_domains` に、`0 <= i and i < List.length(xs)` を `if` で確かめた後の `List.at(xs, i)` の受理、確かめない呼び出しの拒否、負の添字のリテラル（`List.at(xs: xs, i: -1)`）の拒否、`Range.getFrom` に同じ長さの別の List を渡す受理と違う長さの拒否。逆変の探り: `List.at` を関数値として `function(xs: List[Integer], i: Integer) -> Integer` の位置へ渡す形の拒否。案 A なら `bind a: List[Integer]{v \| List.length(v) = 2} <- [1, 2]` の受理と `= 3` の拒否（R40-L.07 の `#guard` と同じ入力）。共通の指示 9 の四件。 `desugar_export` の全件（RV-R40-plan-claude の N8。J-R40-5 の案 A でリテラルの長さの事実を式の型の篩にするなら、群 X の冒頭の分解の6か所を R40.35b が篩の基で読む形にしたことを前提にし、事実を篩の文脈（`refine_ctx`）に持つか式の型に持つかを results.md に書く）。
- **起こりやすい弱め方**: 範囲外で既定値を返す本体にする。リテラルの事実を、要素が値でない式のときにも足す（Lean の `E_ListRefined` の条件を読んで同じにする）。
- **P1**: `Internal.safeGet`・`Internal.sameLengthGet`、R40.15a の署名の試験。リテラルは R40-L.07 で受理を確かめた形だけ。
- **依存**: R40.15a、R40.07、R40.12、R40-L.13b〜.13d と R40.38〜.40（`Range.getFrom` に同じ長さの List を渡す受理。J-R40-22）、R40.35a〜.35c（取り込みの条件）、（案 A なら）R40-L.07。
- **見込み**: 45〜60 分（案 A なら +30〜60 分）。
- **途中の検査**: `cargo test -p benitoite --test refinement_domains`。

### R40.16 衝突18名と合成済みの名前の一覧の照合

- **目的**: L70 の申し送り #15 と第8.4節の R40 の行を閉じる。処理系の標準の定義のうち衝突18名が精密側（`FunctionNames.rename true` の指す本体）と同じ tel と本体を持つこと、`StandardModel.Completion` の合成済みの名前の一覧と処理系の登録名が一致すること（実登録との全比較は R50）を表の試験で固定する。
- **触るファイル**: `src/typeck/tests/refinement.rs`（又は `src/prelude/` の試験）。
- **完了条件**: `typeck::tests::refinement::collision_names_point_to_refined_definitions`（18行。各行のコメントに `collisionNames` の名前と精密側の b 番号）。`prelude::tests::composed_names_cover_standard_registrations`（Lean の `StandardModelCompletion.lean` の合成済みの名前の一覧を読んで写した名前の集合と、処理系の標準のモジュールの関数・組込みの名前の集合の差を、既知の差の表〔理由付き〕と比べる）。`release_stack`（checks.md 第4節）と stack_probe。
- **起こりやすい弱め方**: 差を「既知」に足して試験を通す（足すなら理由と出どころを行ごとに書き、取りまとめのレビューに回す）。
- **P1**: 一覧の照合だけで受理を変えない。
- **依存**: R40.08・R40.10・R40.12・R40.14。
- **見込み**: 30〜45 分。
- **途中の検査**: 上の二件。

群 B の完了条件: L40 の精密 tel の17行と安全な入口19行の全行に、処理系の試験の完全名が並ぶ表（R40.16 の results.md）。共通の指示 9 の四件。取りまとめの short（確保の回数を含む）。

## 群 V: 値の引数で依存列を具体化する呼び出し

[units-v.md](units-v.md) に置いた（J-R40-22）。R40.38〜.41 の4単位である。

## 群 C: 新しい判定の関数

### R40.17 Float・Float32 の分類と結果の一致の篩

- **目的**: 分類の11関数（Float 6・Float32 5）を宣言し、Rust の組込みを足し、リテラルでない引数でも呼び出しの結果を `if` の枝の事実として使えるようにする（J70-9）。
- **最初の 20 分（読むだけ）**: `S/PredicateRows.lean` の `Entry.result`、`S/PredicateRowsTable.lean`、`L/BooleanResult.lean` の `accepts`・`typed`、`S/PredicateCalls.lean`。利用者の data の判定（`BindingKind::Tester`）の呼び出しの結果に同じ一致の篩を付ける既存の実装を `src/typeck/` で探す（`git grep -n 'Tester' src/typeck`）。結果を results.md に写す。Lean の結果の型がリテラルの引数のときだけ篩を持つなら、処理系もリテラルのときだけにする。
- **触るファイル**: `std/Float.bnt`・`std/Float32.bnt`（`Float64.bnt` は R40 では足さない。`Float64.isNaN` の別名の扱いは results.md に書く）、`src/builtins/funcs/float.rs`・`float32.rs`、上の読みで決めた `src/typeck/` の一ファイル、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`。
- **署名**: signatures.md 第2.5節・第3.1節・第3.3節。
- **完了条件**: `builtins::funcs::float::tests::classification_follows_ieee_class`（±0・±∞・NaN・最小の非正規数・最大の有限数の各行で6関数の真偽。期待は Lean の `FloatTest.test` を読んで書く）と Float32 の同じ試験。`typeck::tests::refinement::float_classification_results_follow_lean_rows`（結果の型が Lean の `Entry.result` と同じ）。`refinement_domains` に `if Float.isFinite(x) then <x を Float{v \| Float.isFinite(v)} として渡す>` の受理と、偽の枝で同じ要求をする拒否。共通の指示 9 の四件。
- **起こりやすい弱め方**: ±0 を `==` で区別する（`0.0 == -0.0`）。NaN の分類を payload で変える。結果の篩を全ての呼び出しに付ける（Lean がリテラルに限るなら広い）。
- **P1**: p381〜p391 の `predicateProvider` と `S/PredicateRows.lean`。
- **依存**: なし。取り込みは R40.35a〜.35c の後（取り込みの条件。宣言の結果は篩の無い `Boolean` だが、結果の一致の篩が式の型に現れ、交換の書き出しに出るため）。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --lib -- builtins::funcs::float builtins::funcs::float32 typeck::tests::refinement`。

### R40.18 String.charactersIn

- **目的**: `charactersIn` を宣言し、組込みを足す。結果の一致の篩は R40.17 の口を使う。
- **触るファイル**: `std/String.bnt`、`src/builtins/funcs/string.rs`、R40.17 の `src/typeck/` の表（行を足すだけ）、`tests/refinement_domains.rs`。
- **完了条件**: `builtins::funcs::string::tests::characters_in_follows_lean_run`（空文字列が true、端点を含む、`é` のような複数バイトの文字、`minimum > maximum` は空でなければ false）。`refinement_domains` に `if String.charactersIn(text: s, minimum: 'a', maximum: 'z')` の枝の受理と拒否。共通の指示 9 の四件。
- **起こりやすい弱め方**: バイトの範囲で比べる（文字の scalar 値で比べる）。
- **P1**: p380、`API.characters`、`charactersInPredicate`（端がリテラルのときだけ述語）。
- **依存**: R40.17、R40.38（停止の原因の直し。R40.38 の取り込みの後に、R40.18 の作業木をその上へ移して `characters_in_branches_follow_lean_rows` を走らせ直す）。R40.17 の作業木の上で続けて行い、B_WORK は R40.17 の作業木の枝の先頭（R40.17 の最後のコミット。`git rev-parse` の出力）とする。取り込みは R40.35a〜.35c の後に R40.17 → R40.18 → R40.19 の順（取り込みの条件。RV-R40-plan-claude の二回目の処置の確認の D1）。
- **見込み**: 30〜45 分。
- **途中の検査**: `cargo test -p benitoite --lib -- builtins::funcs::string`。

- **再開の手順**（2026-11-19。枝 `m014/r40.18` の `r40/r40.18/results.md`。未完）: 停止の形は、`if String.charactersIn(text: s, minimum: 'a', maximum: 'z') then need(text: s)` の真の枝で、篩付きの引数 `need(text: String{v | String.charactersIn(text: v, minimum: 'a', maximum: 'z')})` へ `s` を渡す受理の行が E0474 になることである（`@proofSteps(1000000)` でも同じ）。同じ枝で `bind narrowed: String{v | …} <- s` は受理され、始めから篩付きの `s` を渡す形も受理される。R40.17 の口（`predicate_callee`、`ArgSlot { call, index: 0 }` で結果の一致の篩を付ける）では、Float の分類の真の枝で一引数の判定の後に `need(x)` を位置引数で渡す形が受理されている（枝 `m014/r40.17` の `tests/refinement_domains.rs` の `float_classification_branches_follow_lean_rows`。成功の記録は `r40/r40.17/results.md`）。原因の切り分けは次の順で行う。(1) R40.18 の作業木で `float_classification_branches_follow_lean_rows` を走らせ、R40.18 の変更が R40.17 の受理を退行させていないかを確かめる。(2) R40.17 の Float の行と一つずつ違いを減らした対照を作る。判定の引数の数（Float は一引数、`charactersIn` は三引数で文字の定数を持つ）、`need` への渡し方（位置引数と名前付き引数）、`need` の引数の篩の書き方（名前付きと位置）、枝の事実を使う先（束縛の注釈は受理、呼び出しの引数の義務は拒否）。(3) 受理される束縛の注釈と、断られる呼び出しの引数の義務について、型検査が義務の問い合わせへ渡す事実と目標を、試験のモジュールの中の一時の出力で比べる（本番に残さない）。見る箇所は、引数の義務を作る `src/typeck/calls.rs` の `bind_parameter` の周り（1899〜1917行の `ArgSlot` の扱い）と、`src/typeck/refine_query.rs` の `ArgSlot` を開く箇所（138〜380行、`SortCtx::arg_slot`）である。判定の呼び出しの `ArgSlot(call, 0)` と `need` の呼び出しの `ArgSlot` が、同じ局所の `s` の値として結ばれているかを見る。(4) 原因が R40.18 の触るファイルの外（一般の引数の義務の作り方）にあるなら、直さずに原因と再現を取りまとめへ報告する。取りまとめが担当の範囲を決め、直す単位では R40.17 の `float_classification_branches_follow_lean_rows` も走らせ直す。期待は Lean の `S/CheckPredicateExamples.lean` の `characters_branches`（真の枝の受理と偽の枝の拒否）で、受理の期待を拒否へ変えない。所要は原因が分かるまで不明で、(1)〜(3) の切り分けは 30〜60 分を見込む。

### R40.19 Scope.pathMatches・hostMatches

- **目的**: 二つを宣言し、組込みを足す。R30 の `parse_pattern_text`・所属の部品を使う。
- **最初の 15 分（読むだけ）**: `L/PredicateResponse.lean` の `matchString`（相対形・解析の失敗は false）と `L/StringMembership.lean` の `stringMember`。動的な相対形の pattern の結果は false と読めることを results.md に写す。読めなければ止める。
- **触るファイル**: `std/Scope.bnt`、`src/builtins/funcs/scope.rs`、R40.17 の `src/typeck/` の表、`tests/scoped_calls.rs` 又は `tests/refinement_domains.rs`。
- **完了条件**: `builtins::funcs::scope::tests::path_and_host_matches_follow_lean_run`（絶対形の一致と不一致、相対形の pattern が false、`{secrets}` が false、`..` を含む対象の扱いが `stringMember` と同じ）。篩の中の写しの既存の試験 `typeck::tests::refinement` の `pathMatches`・`hostMatches` の行が宣言の追加の後も通る。`refinement_domains` に `if Scope.pathMatches(pattern: "/data/**", path: p)` の枝の受理と拒否。共通の指示 9 の四件。
- **起こりやすい弱め方**: 相対形を入口の root で解決して所属を調べる（Lean は false）。解析の失敗を true にする。
- **P1**: p378・p379、`API.path`・`API.host`、`memberPredicate`（pattern がリテラルの絶対形のときだけ述語）。
- **依存**: R40.17。R40.17 の作業木の上で続けて行い、B_WORK は R40.17 の作業木の枝の先頭（R40.17 の最後のコミット。`git rev-parse` の出力）とする。取り込みは R40.35a〜.35c の後に R40.17 → R40.18 → R40.19 の順（取り込みの条件。RV-R40-plan-claude の二回目の処置の確認の D1）。
- **見込み**: 45〜60 分。
- **途中の検査**: `cargo test -p benitoite --lib -- builtins::funcs::scope`。

群 C の完了条件: 14関数の宣言・δ・結果の篩・篩の中の写しが Lean の p378〜p391 と一致する表（R40.19 の results.md）。

### R40.37 String.fromCharacters の変換の関係（J-R40-18 の案 A のとき）

- **目的**: `String.fromCharacters` の宣言の結果型を `String{r | String.characterCount(r) = List.length(cs)}` にする（RV-R40-plan-2 の所見3）。R40-L.12a・.12b の四条件がそろった取り込みの後にだけ起動する。
- **触るファイル**: `std/String.bnt`（`fromCharacters` の宣言の一行）、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`。
- **完了条件**: `typeck::tests::refinement::from_characters_signature_matches_lean`（R40-L.12a の行と同じ述語）。`refinement_domains` に、長さ3の文字の List から作った文字列を `String{s \| String.characterCount(s) = 3}` へ渡す受理と、`String.byteLength(s) = 3` を要求する拒否（`é` を含む入力で byte 数と文字数が違う）。R40-L.12b の `#guard` と同じ入力。共通の指示 9 の四件。交換の書き出しの試験（`desugar_export` の全件）。
- **起こりやすい弱め方**: `byteLength` の等号を付ける（UTF-8 で違う）。
- **P1**: R40-L.12a・.12b で参照先を切り替えた p309 の行。
- **依存**: R40-L.12b、R40.06b、R40.35a〜.35c（取り込みの条件）。
- **見込み**: 30〜45 分。
- **途中の検査**: `cargo test -p benitoite --test refinement_domains`。

## 群 D: Codec・derive・Property

### R40.05b Property の篩付きの生成器と縮小器の本体

- **目的**: R40.05a で型検査が通った形を `std/Test/Property.bnt` の公開の関数として置く。名前と署名は signatures.md 第2.6節（J-R40-7 の回答に従う）。
- **手順**（R40.05a の結論。`r40/r40.05a/results.md` の「完了条件 (a)〜(f)」）: 整数の生成器は第2.6節の完全署名で成立した形を写す。条件の比較を一つずつにし、文の `if` と `return` で書き（if の式・else if の式・論理積の条件・早い return の後の否定の事実には頼らない。r40/denials.md）、ラムダの戻り値を明示し、`Result` の各腕でも `return` を明示し、Gen と Pair の取り出しは構成子のパターンで行う。長さの List と文字数の String は、`bind empty: List[T]{xs | List.length(xs) = 0} <- []` の `[]` の長さの義務（E0474 の1件）だけが残ったので、R40.15 と R40-L.07 の後に完全署名で置く（R40.05a の補助の形 `listOfLengthFromEmpty`・`stringOfLengthFromEmpty` は完全署名の代わりにしない）。累積は `acc: List[T]{a | List.length(a) = k}` を保ち、`k <= n` と `n <= k` の入れ子で終了を示し、精密な `List.append` で `k + 1` へ進む。
- **触るファイル**: `std/Test/Property.bnt`、`tests/property_library.rs`、`tests/stdlib_doc_examples.rs`（例の数を変えるとき）。
- **完了条件**: `property_library` の新しい試験 `bounded_generators_meet_their_refinements`（区間・長さ〔と、J-R40-18 の案 A のとき R40.37 の後に文字数〕の生成器を `Property.check` で試行し、全ての値が篩を満たす。`low > high`・`maximum < minimum` は `check` を呼ぶ前の `Result.Error`）と `refine_shrinker_skips_failing_candidates`（篩を満たさない候補が Yield されず、Skip として `shrinkWork` に数えられ、`maxShrinkWork` で止まり `limitReached` が真になる）。共通の指示 9 の四件。`Property.libraryVersion` の字面を変えるかは J-R40-7 の回答に従う。 既存の交換試験 `named::export_generated_record_property`（`People.bnt` の `Property.integer`）が通る。
- **起こりやすい弱め方**: 生成した値を引き直す繰り返し。篩を満たさない候補を Yield して property 側で捨てる。
- **P1**: 通常の本体。乱数に精密な契約を足さない。`Property` の新しい関数は合成表に行を持たないので、header も本体も Lean で照合されない。交換の入口は標準の関数の header を `trustedFuns`（`Exchange/CheckInput.lean:393`）としてそのまま使うので、P1 は処理系の型検査が本体から header を示すこと（共通の指示9 の四件）に依る（RV-R40-plan-claude の N12）。
- **依存**: R40.05a、R40.07、R40.15 と R40-L.07（空のリテラル `[]` の長さの義務。J-R40-5 の案 A。RV-R40.A の所見3）、R40.06b（在庫の篩型の対応）、R40.35a〜.35c（取り込みの条件。`Property.integer` は `export_generated_record_property` が書き出す）、（J-R40-18 の案 A なら文字数の生成器について）R40.37。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --test property_library`。

### R40.20 derive.py の欄の篩の行の検査と型の辺

- **目的**: R40.06c の欄の篩・record 全体・別名の target の行を `derive.py`・`type_graph.py` が検査し、型の辺と意味ハッシュに含める。版の切り替えと篩型の行の読みは R40.06b で済んでいる。
- **触るファイル**: `tools/derive/derive.py`・`type_graph.py`、`tools/derive/test_derive.py`、`tools/derive/README.md`。
- **完了条件**: `cargo build -p benitoite --example derive_inventory` と `cargo build -p benitoite --bin benitoite` の後の `python3 -B tools/derive/test_derive.py` の全件。新しい試験の行: 欄の篩の述語だけが違う二つの record の意味ハッシュが違う、別名の target の全体の述語がハッシュに入る、篩の無い record の生成した字面と記録が R40.06b の後と同じ、PathBases の欄を断る（DET-R12）。 `tools/derive/derive.py` の `reject_refined_target` が、record 全体の述語（在庫の `recordPredicate`）と別名の target（記述子の `kind: "alias"`）を、欄の篩の副作用でなく明示に `derive.unsupported_refinement` で断る。`test_derive.py` に、欄に篩の無い record に全体の述語が付く形と、基の欄に篩の無い別名の target（`type W = SpanRaw{s | …}`）の拒否の行を足す（RV-R40.A の所見7。R40.21 が生成で扱う形に変えるまで）。
- **起こりやすい弱め方**: 篩を意味ハッシュから外す（述語を変えても再生成が要らないと誤る）。
- **P1**: 道具は処理系の受理を変えない。
- **依存**: R40.06c・R40.06d。
- **見込み**: 60〜75 分（所見7 の拒否の行を含む）。
- **途中の検査**: `python3 -B tools/derive/test_derive.py`。

### R40.21 JSON の後処理の生成

- **目的**: 篩付きの欄と record 全体の条件を持つ target に、R40.04 の形の後処理を生成する。
- **触るファイル**: `tools/derive/derive.py`（`generate_json`）、`tools/derive/test_derive.py`、`tools/derive/README.md`（「JSON conversion contracts」）。
- **完了条件**: `test_derive.py` の全件。新しい試験の行: 生成物が `benitoite check` を通る。生成物の実行が、R40.04 の6行と同じ入力に対し独立の期待（各失敗の経路と順。手書きの出力からは写さない）を満たす（全体だけの失敗 `low = 0, high = 11` が経路 `[]` を返す行を含む。最後の全体の検査の生成し忘れを捕まえる）。篩付きの別名の target（`Window`）から生成できる。篩の無い target の生成した字面が旧と同じ。手書きとの字面の一致は補助の比較とし、完了の判定に使わない（RV-R40-plan の所見9）。 R40.20 の明示の拒否のうち、record 全体の述語（`recordPredicate`）を後処理の生成で読む形に変える。拒否の行を受理の行へ置き換えるときは、置き換えの前と後の試験の名前と理由を results.md に書く。別名の target を扱うか明示に断るままにするかを results.md に書き、断るままなら R40.20 の拒否の行を残す（RV-R40.A の所見7）。
- **起こりやすい弱め方**: `Refinement.check` が型検査を通らない述語（Lean の述語の言語の外）を黙って省く。省かずに `derive.unsupported_refinement` で断る。
- **P1**: 生成物は通常の本体で、`Refinement.check` だけを使う。
- **依存**: R40.04・R40.20。
- **見込み**: 75〜105 分（所見7 を含む）。
- **途中の検査**: `python3 -B tools/derive/test_derive.py`。

### R40.22 Property の区間・長さ・非空の生成

- **目的**: 単純区間（Integer）・長さ（List）・非空の篩を持つ欄に、R40.05b の生成器を使う生成を足す。String の文字数の篩は J-R40-18 の案 A のときだけ生成し、案 B なら `derive.unsupported_refinement` で断る（RV-R40-plan-2 の所見3）。関係（record 全体の条件、前の欄を参照する欄の篩）は断る。
- **触るファイル**: `tools/derive/property_gen.py`・`derive.py`（`generate_property`）、`tools/derive/test_derive.py`、`tools/derive/README.md`（「Property generation contracts」）。
- **完了条件**: `test_derive.py` の全件。新しい試験の行: 区間の欄・長さの欄・非空の欄の生成物が `benitoite check` を通る、生成した値が篩を満たす（`benitoite test` で Property.check を回す）、`size = 0` でも長さの下限の個数を作って篩を満たす（R40.06d の最小費用に従う。RV-R40-plan-2 の所見5 で .06d から移した）、空の区間を `derive.empty_refinement` で断る、関係を `derive.unsupported_refinement` で断る（README の「手書きの関数を求める」）、`String.byteLength` の篩を断る。
- **起こりやすい弱め方**: 関係を持つ target に通常の生成器を出して後で `Refinement.check` で捨てる（無限の捨てループ）。
- **P1**: 生成物は通常の本体。
- **依存**: R40.05b・R40.06d・R40.20。
- **見込み**: 60〜90 分。
- **途中の検査**: `python3 -B tools/derive/test_derive.py`。

### R40.23 Property の縮小の篩の維持

- **目的**: 篩付きの欄の縮小の候補が篩を満たすようにする。区間は端点の中だけへ縮め、長さは下限より短くしない。
- **触るファイル**: `tools/derive/property_shrink.py`、`tools/derive/derive.py`（`generate_property` の非再帰の record の縮小の組立て。1043行付近。RV-R40-plan の所見14）、`tools/derive/test_derive.py`、`tests/property_library.rs`。縮小器のアダプタの本体は R40.05b が置いたものを使い、`std/Test/Property.bnt` は変えない。
- **完了条件**: `property_library` の新しい試験 `bounded_shrinkers_keep_refinements`（区間の縮小の全ての候補が端点の中、長さの縮小の全ての候補が下限以上、`maxShrinkWork` で止まり `limitReached` が真になる行）と、手書きの経路の試験 `handwritten_whole_condition_generator_rechecks`（record 全体の条件を持つ型に手書きの生成器と縮小器を与え、全体の条件を通った候補だけが結果になり、落ちた縮小の候補が Skip として `shrinkWork` に数えられる。O119）。`test_derive.py` の全件。
- **起こりやすい弱め方**: 篩を満たさない候補を Yield して property 側で捨てる（`shrinks` が増え、縮小後の値が篩を満たさない）。
- **P1**: 通常の本体。
- **依存**: R40.22。
- **見込み**: 45〜60 分。
- **途中の検査**: `cargo test -p benitoite --test property_library`、`python3 -B tools/derive/test_derive.py`。

### R40.24 例の再生成と記録の移行（J-R40-15 案 a）

- **目的**: 篩付きの欄と篩付きの別名の target を持つ例を、交換の書き出しが読まない別のファイル（`tools/derive/examples/Bounded.bnt`）に足し、新しい版で再生成し、生成記録を移行する。`People.bnt` には篩付きの欄を足さない（利用者の record の欄の篩の交換は R50。`tests/desugar_export/named.rs:463` の `export_generated_record_property` は `People.bnt` を書き出し、交換の getter は record の篩で止まる）。`People.bnt` が参照する標準の関数（`Property.integer` など）の精密な署名は、R40.35a〜.35c の後は交換の書き出しが篩型として出すので、`export_generated_record_property` は版の移行と標準の宣言の篩型の行の増加だけで変わる（RV-R40-plan-2 の所見1、J-R40-15 の案 A）。
- **触るファイル**: `tools/derive/examples/Bounded.bnt`（新規）・`derive.json`・`derive.generated.json`、`tools/derive/README.md`（例の節）。`People.bnt`・`Address.bnt` は版の移行による生成記録の更新だけ。
- **完了条件**: README の手順どおり `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json`・`benitoite check tools/derive/examples/People.bnt`・`benitoite test tools/derive/examples/People.bnt` と、`Bounded.bnt` の同じ二コマンドが通る。`desugar_export` の全件（`export_generated_record_property` の標準の宣言の篩型の行が、R40.34・.35a の述語の出力のとおりであること）。記録の移行の手順と manifest の SHA-256 を results.md に書く。
- **起こりやすい弱め方**: 記録を手で書き換える（README の認証付きの移行を使う）。`export_generated_record_property` の入力から篩を落として通す。
- **P1**: 例は通常の本体。
- **依存**: R40.21〜.23、R40.35a〜.35c（取り込みの条件）。
- **見込み**: 45〜60 分。
- **途中の検査**: 上のコマンド、`cargo test -p benitoite --test desugar_export`。

### R40.25 Codec と Property の往復の統合試験

- **目的**: 生成した JSON と Property を一緒に使う往復の試験で、生成した値の decode(encode(x)) = Ok(x) が篩付きの欄でも成り立つこと、篩を満たさない JSON が最初の欄で失敗することを確かめる。
- **触るファイル**: `tests/l21_json.rs`・`tests/property_library.rs`。
- **完了条件**: 二つの新しい試験（`refined_roundtrip_holds_for_generated_values`、`refined_decode_rejects_first_failing_field`）。
- **起こりやすい弱め方**: 往復の失敗を試行の失敗として数えず飛ばす。
- **P1**: なし（実行の試験）。
- **依存**: R40.24。
- **見込み**: 30〜45 分。
- **途中の検査**: 二つのターゲット。

群 D の完了条件: `test_derive.py` の全件、`declarations`・`property_library`・`l21_json`・`desugar_export` の全件、例の三コマンド。

## 群 E: 段の締め

### R40.26 届く範囲の計算の確認

- **目的**: R40 が足した本体と組込み（`List.at`・`Range.getFrom`・`replaceValues`・14の判定・NonEmptyList の別名・Property の新しい生成器）と、型クラスの辞書の経路が、`StdlibBodies::Reachable` で落ちないことを確かめる。
- **触るファイル**: `src/pipeline.rs` の試験、`src/typeck/reachable.rs`（欠けがあれば `DESUGAR_ROOTS` か `collect` を直す）。
- **完了条件**: `pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` に、`Map.map` を呼ぶ利用者のコードで `replaceValues` の宣言と `List.map`・`mapFrom` が飛ばされないこと、`NonEmptyList.map` を呼ぶと `List.map` が届くこと、`Range.getFrom` を呼ぶと Range の射影の本体が届くことの行を足す。各行で `check_reachable` の後の脱糖・IR の検査・コード生成が通る。
- **起こりやすい弱め方**: 届かない本体を見つけたとき、全てを検査する `All` へ切り替えて試験を通す（CLI の性能の対策 R30.32 を戻すことになる）。`DESUGAR_ROOTS` に足す理由を書かずに足す。
- **P1**: なし。
- **依存**: 群 B〜D。
- **見込み**: 30〜45 分。
- **途中の検査**: `cargo test -p benitoite --lib -- pipeline::tests`。

### R40.27 再棚卸しの表と義務の閉鎖

- **目的**: inventory.md の全行と obligations.md の22義務・17申し送りの各行に、R40 の後の入口と試験の完全名を書いた表を `r40/r40.27/inventory-final.md` に作る。
- **触るファイル**: `r40/r40.27/` の下だけ。
- **完了条件**: 表の全行に完全名か「R50/V10 に残す」と残る段が入る。完全名の存在は、`cargo test -p benitoite --lib -- --list` と各統合ターゲットの `cargo test -p benitoite --test <ターゲット> -- --list` の出力に対して確かめ（`git grep` は使わない。Rust の模塊の経路と関数名から組み立てる完全名には合わないため）、成功は `--exact` の実行で別に確かめる。二つの出力を results.md に写す（RV-R40-plan の所見14）。
- **依存**: 群 B〜D と R40.26。
- **見込み**: 30〜60 分。

### R40.28 設計書への反映

- **目的**: R40 で実装した内容だけを設計書へ反映する（AGENTS.md「設計書の規約」）。
- **触るファイル**: `docs/design/03-interop/03-06-stdlib.md`（Range・NonEmptyList・List・Map と Set・Scope・String・Float・外部生成の宣言情報・外部生成の管理と照合・Propertyの候補の合成）、`03-08-text-and-data.md`（Codec）、`06-tooling/06-04-test-runner.md`（Property）、`07-quality/07-04-formal-semantics.md`（derive の行、処理系が形式化より狭く受理する点の節に R40 の分を足すかは D10 の担当の決定に従う）、`00-overview/00-04-glossary.md`（新しい術語があれば）、`docs/reference/benitoite.md` の NonEmptyList と Range の包みの節（2504行の「opaque」と E0340 の記述、2539行の NonEmptyList の説明。R40.14 の後の形に直す。日本語の訳はリリースのときの決まりのまま。RV-R40-plan-claude の N11）。
- **完了条件**: `scripts/check.sh --level work --base <B_WORK>` の文書の検査（spec_examples・reference_examples・skill_docs の選択を dry-run で確かめる）。見出しを改名したら `git grep` で参照を直す。
- **依存**: 群 B〜D。
- **見込み**: 75〜105 分。

### R40.29 段の検査（取りまとめ）

checks.md 第3節。担当を起動しない。

## 群 F: 長さ・大きさの関係（J-R40-2 の案 A のとき）

各単位は、対応する群 L の単位の四条件（参照先の切り替え、実際の `builtins.sig` の確認、応答の証明の接続、`checkProgramAccepted` の局所確認）がそろった取り込みの後にだけ起動する（RV-R40-plan の所見3）。署名は群 L の Lean の行の述語を読んで書き、表層で書ける述語は `.bnt` の宣言に書く（J-R40-14 案 a）。

| 単位 | 対象 | 触るファイル | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|
| R40.30 | List.isEmpty・prepend・concatenate・reverse（`length` は R40.01b で済み） | `std/List.bnt`、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`、`tests/desugar_export/exchange.rs`（リストの展開の `concat_ty`） | `desugar_export` の全件。署名の表の試験（4行、Lean の定義名）、`List.prepend` の結果を NonEmptyList へ渡す受理、`reverse` の長さの等号の受理、拒否の行。各行の入力は R40-L.03b2 の `#guard` と同じ。リストの展開の書き出し（`exchange.rs:1638〜1664`）が区間の材料に付ける `concat` の型を、篩の無い合成でなく `concatenate` の Scheme から群 X の写しで出す。区間の読み手がこの型をどう使うかを読み、依存する関数型（R50）を要するなら止めて報告する。展開を持つ入力の区間の交換試験の完全名を results.md に書く（RV-R40-plan-claude の N7） | R40-L.03b2、R40.14、R40.35a〜.35c（取り込みの条件） | 60〜90 分 |
| R40.31 | Bytes.fromList・toList・length、String.byteLength・characterCount | `std/Bytes.bnt`・`String.bnt`、同上 | 同じ形（5行）。既存の交換試験 `batch3::export_batch3_builders`（`control.bnt` の `Bytes.fromList`）と `export_batch2_failure`（`String.characterCount`）が通る | R40-L.04x2、R40.35a〜.35c（取り込みの条件） | 30〜45 分 |
| R40.32 | Map.size・set・remove・keys・values | `std/Map.bnt`、同上 | 同じ形（5行）。`set` は n か n+1 の二枝、`remove` は n か n−1 | R40-L.05x2、R40.10、R40.35a〜.35c（取り込みの条件） | 45〜60 分 |
| R40.33 | Set.size・add・remove・union・intersection・difference | `std/Set.bnt`、同上 | 同じ形（6行）。上下限だけ（union ≤ n+k 等） | R40-L.06x2、R40.10、R40.35a〜.35c（取り込みの条件） | 45〜60 分 |

起こりやすい弱め方: Lean の行より強い等号を付ける（`Map.set` を常に n+1 にする等）。P1: 群 L で参照先を切り替えた行。

## 群 L: Lean

[units-lean.md](units-lean.md) にある（再開3で分けた）。全ての Lean の単位の完了条件（四条件）と、R40-L.00〜.12b の各節を置いた。

