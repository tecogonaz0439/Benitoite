# R60.12 の結果（E0519 の残りと At・外部の結果の文言）

2026-11-27。ブランチ `m014/r60.12`、基準 `9dae25e712b35524521d0c607b80fca0a31bade1`（`m014/r60-int` の先頭）。実装のコミットは `3a0d83980a5839201c98f9c4b4dae97cd75cbbd9`。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r612`（`r611a` の target を写して使った。`CARGO_TARGET_DIR` なし、`MemoryMax=24G`、`CARGO_BUILD_JOBS=4`）で行った。

## 1. 検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 基準の版の CLI（比べるための入力の採取用） | `cargo build -p benitoite --bin benitoite` | 0 | 70 秒 |
| ゴールデンの作り直し（1 回目。拡大の行を分ける前） | `BENITOITE_BLESS=1 cargo test -p benitoite --test golden` | 0 | 133 秒 |
| ゴールデンの作り直し（2 回目。採った版） | 同上 | 0 | 122 秒 |
| 生成 Skill | `cargo run -p benitoite --example gen_skill` | 0 | 数秒 |
| 局所の lib | `cargo test -p benitoite --lib -- builtins::funcs::scope::at::tests typeck::scoped_calls_tests typeck::tests::refinement typeck::checked_args typeck::scope` | 0（214 件成功、1 件 ignored） | 127 秒（ビルドを含む） |
| 整形と clippy（作業末の前の確かめ） | `cargo fmt --all -- --check`、`cargo clippy -p benitoite --all-targets -- -D warnings` | fmt 1（`checked_args.rs` の改行 1 か所。直した）、clippy 0 | 36 秒 |
| 作業末の検査（同じ指定の `--dry-run` で fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally が選ばれることを確かめた） | `bash scripts/check.sh --level work --base 9dae25e712b35524521d0c607b80fca0a31bade1 --test golden --test runtime_builtins --test scoped_calls --test external_signals` | （第8節） | （第8節） |

`BENITOITE_BLESS=1` の作り直しは、二回とも環境に依存する 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した。採らずに `git checkout` で戻した。既存の `.diag.json` で変わったものは 0 件だった（E0459・E0460・E0462・E0520 を含む既存の 4 件は At の形か型の範囲の E0520 で、案内の条件に当たらない）。

### 1.1 受理と拒否が変わらないことの確かめ

基準の版と新しい版の CLI を、`crates/benitoite/{tests,testdata,examples}` の全ての `.bnt`（1,222 本。足したゴールデン 6 本を含む）に `check --diagnostics=json` で掛け、終了状態・符号・重さ・主位置（ファイルと開始・終了のバイト位置）の並びを比べた（台本 [sweep.py](sweep.py)、結果 [sweep.out](sweep.out)。958 バイト、SHA-256 `4b38aa85d99ef60eefbb7705e99fe820a01ce57698151b88c6b4d745ebcdfeee`。走らせた後に、別機の固定の場所に書いていた二つの CLI を引数に替えた。比べ方は変えていない）。不一致は 0 件、文だけが変わったものは 13 本だった。

| 文が変わった入力 | 変わった診断 |
|---|---|
| 足したゴールデン 6 本（第4節） | E0519・E0459・E0460・E0520 |
| `tests/desugar_export/at-entry/clause-argument.bnt`・`ctor-lambda-in-with.bnt`・`range-param-var.bnt`、`tests/desugar_export/range-sources/report-inputs/unknown-source.bnt` | E0519 の主文（射影の由来の未知） |
| `tests/desugar_export/at-entry/legacy-relative.bnt`、`tests/desugar_export/range-sources/new-invalid-pattern.bnt`・`new-invalid-target.bnt` | E0459・E0460 に At への案内 |

再現の入力 20 本（[probes/](probes/)。旧の入口の相対形・起点付き・secrets、絶対形どうしの不所属、`checkPath`、効果の被覆、関数の値・パイプ・効果だけの範囲、由来の未知の検査と拡大、At に書き換えた形 3 本、必須の判定の拒否を二つ持つ形 1 本）でも、符号と主位置は全て基準と同じだった。At に書き換えた 3 本（`Scope.checkPathInAt` の起点付きの pattern と `{root}`・`{secrets}` の上限、相対形の pattern・対象）は基準・新しい版とも終了 0 で、案内した形が受理されることを確かめた。

## 2. 確定した英語の文

`diag/codes.rs` の表に置いた（逆引用符は表の字面のとおり）。

### 2.1 範囲が決まらない形（E0519）

| 鍵 | 文 | 使う場所 |
|---|---|---|
| `undetermined`（主文） | ``the scope arguments of `{effect}` cannot be determined here ({reason})`` | `typeck::text::scope_undetermined_diagnostic` |
| `undetermined_label`（主位置のラベル） | `scope arguments not determined` | 同上 |
| `undetermined_value`（注記） | `the expected type at this position does not give every scope argument of this function value, and Top (all targets) is not used in their place` | 範囲パラメータを持つ関数の値（`scoped_calls.rs` の `signature_at_call`）。束縛・名前だけのパイプ・Top の期待型 |
| `undetermined_call`（注記） | `neither the argument types nor the expected result type of this call give every scope argument, and they are not inferred from the effects` | 呼び出し（`calls.rs` の `RangeFailure::Undetermined` と、パイプ・部分適用で範囲の決まらない頭） |
| `undetermined_value_help` | `pass the function where the expected function type gives every scope argument, such as an argument whose parameter type has closed scope arguments, or call the function directly with arguments that carry the scope` | 関数の値 |
| `undetermined_call_help` | ``declare each scope parameter in a parameter type, such as `Scope.PathIn[R]`, so that every call gives the scope through its arguments`` | 呼び出し |

`data` は `role: admission`、`reason: unknownSource`（開始版は `notCovered`）、ほかは null。期待型から候補が衝突した形と、決めた範囲の種類が宣言と合わない形は、開始版と同じ範囲の許容の誤り（`scope_label`・`scope_rule`、`reason: notCovered`）のまま残した。

### 2.2 必須の判定の由来の未知（E0519）

理由が `unknownSource` のときだけ、主文を次に替える。注記・修正案・`data` は .11a のまま。

| 鍵 | 文 |
|---|---|
| `scope_check_undetermined` | ``the scope checked by `{effect}` cannot be determined here, so Top (all targets) is used, and the annotated scope does not cover it ({reason})`` |
| `scope_projection_undetermined` | ``the scope of the value given to `{effect}` cannot be determined here, so Top (all targets) is used, and the annotated scope does not cover it ({reason})`` |
| `scope_widen_undetermined` | ``the scope of the value given to `{effect}` cannot be determined here, so Top (all targets) is used, and the annotated destination scope does not cover it ({reason})`` |

効果の被覆の E0519 の `unknown`（流入する範囲が Top）は変えていない。宣言が範囲を持たない Top（既知の全対象）と由来の未知が同じ理由に入るので、「決まらない」とは書けない。

### 2.3 At への案内（help。符号・件数・主位置は変えない）

| 符号・鍵 | 文 | 付ける条件 |
|---|---|---|
| E0459・E0460 の `at` | ``\`Scope.checkPathIn\` takes only absolute paths; to resolve a relative or based path from the path bases of this run, use \`Scope.checkPathInAt\` with the bases from \`Process.pathBases()\` `` | `Scope.checkPathIn` の既知の pattern か対象の形式不良で、同じ既知の字面を At の検査（`typeck::scope::check_at_path`）が受けるとき。`Scope.checkPath`（PathIn を返さない）と、At も断る字面（`/data/../**` など）には付けない |
| E0520 の `at` | ``\`Scope.checkPathIn\` takes only absolute scopes; to check against a scope with a path base or \`{secrets}\`, use \`Scope.checkPathInAt\` with the bases from \`Process.pathBases()\` `` | 旧の入口の確定した上限が起点付きか secrets（`legacy_path_scope_error`。J-R30-2 の表の一行目） |
| E0519 の `at` | ``if the path comes from \`Scope.checkPathIn\`, check it with \`Scope.checkPathInAt\` and a pattern written with the same path base as the surrounding atom, so that the checked scope keeps that base`` | 効果の被覆で、流入する原子の範囲が絶対形、同じ名前の周囲の原子のどれかが起点付きか secrets のとき（既存の help の後に足す） |
| E0462 | 変えない | 旧の入口の不所属は絶対形どうしで、At でも同じく断る（`check_at_path` が全ての有効な σ で不所属と判定する形と同じ） |

## 3. 照合

### 3.1 `ScopeError.At` の Show と Lean の `Detail.publicTree`（L70 #14）

公開の値の木（`alloc_at_error`）と Lean の `ScopePublic.detailTree?` の九欄・構成子・順序の一致は、既存の lib の試験 `builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree` が確かめている（局所の lib で成功）。Show（`Trait.bnt` の `renderAt`）が各欄をどう示すかを次に照らした。

| 九欄（Lean の順） | Lean の公開形 | Show の表示 | 判定 |
|---|---|---|---|
| 1 `failure` | `atFailureTree?` の六構成子（`outsideScope` は公開の構成子なし） | 先頭に `Unbound(Root)`・`SecretsUnbound`・`InvalidPattern`・`InvalidTarget`・`DynamicCondition`・`StaticIndex`。六つを区別し、`Unbound` は起点を示す | 一致 |
| 2 `originalPattern` | `inputText`／`inputPattern`（`rangeExpressionTree`） | `originalPattern=Text("…")`／`Pattern("…")`。Pattern は `Path(/a/**)`・`Based(Root, /a/**)`・`{secrets}` を引用して示す | 一致 |
| 3 `originalTarget` | 文字列は常に `inputText` | `originalTarget=Text("…")` | 一致 |
| 4 `parsedPattern` | `optionTree … rangeExpressionTree` | 示さない（secrets の要約の判定にだけ読む） | 03-06 の「失敗の種類、元のパターン・対象、解決済みのパターン・対象」の範囲の外。値は保存する |
| 5 `parsedTarget` | `optionTree … targetInputTree` | 示さない（`TargetInput` の三構成子は Show の腕を持たない。第3.3節） | 同上 |
| 6 `resolvedPatterns` | `optionTree (list RangeAtom)`。列を切り詰めない | `resolvedPatterns=None`／`Some(["…"])`。secrets（解析後か元の入力が `{secrets}`）は `secrets(N atoms)` に要約し、原子を示さない | 一致（03-06 の件数による要約）。保存値の列は切り詰めない（既存の lib の試験が 2,000 件で確かめる） |
| 7 `resolvedTarget` | `optionTree … targetTree` | `resolvedTarget=None`／`Some("Path(/…)")` | 一致 |
| 8 `patternBase`・9 `targetBase` | `optionTree … pathBaseTree` | 示さない | 03-06 の範囲の外。値は保存する |
| 上限 | Lean の公開形は上限を持たない | 各欄を引用後 600 バイト以内、全体を 4096 バイト以内。逃がしは既存の Show の引用（`runtime_builtins::scope_at_show_preserves_quotes_bounds_and_secrets_summary`） | 変えていない |

食い違いは、Show の字面と J-R30-4 の案 A の例（`pattern: …, target: …, resolved: […], target resolved: …`、取得できない欄を並べない、secrets を `{secrets} (3 patterns)` と書く）の間にある。今の字面（`originalPattern=…`、取得できない欄は `None`、`secrets(N atoms)`）は R30.09 で確定し、03-06「Scope」の文（失敗の種類・元の入力・解決済みのものを示し、secrets は件数で要約する）と一致する。Show の文字列は公開の観測なので直していない（申し送り 1）。

### 3.2 ScopeError を JSON にする経路

無い。根拠: 標準の `Json/Codec.bnt` は基本の型・`Option`・`List`・`Map` の変換関数だけを持ち、`implement` は `Show[ConversionError]` だけで、Scope の型の変換は無い。derive の生成器（`tools/derive/derive.py` の `json_conversion_parts`）は record の欄の型を `builtin`・`list`・`map`・`option`・引数の無い `record` に限り、`Scope.ScopeError`（data）を欄に持つ record には `unsupported JSON field type` で生成を断る。診断の JSON・検査報告・テストの報告は実行時の値を JSON の木として書かない（値は Show の文字列で示す）。

### 3.3 公開の構成子の網羅（L50-H21、Lean の `ScopePublic.constructor_exhaustive`）

台本 [check_public.py](check_public.py) で、Lean の `ScopePublic.declarations`（19）と `scopeErrorDecl` を正として、`Scope.bnt` の宣言、組込みの構成子のタグの表（`builtins/table.rs`）、Show の腕（`Trait.bnt`）を照らした。結果は [check_public.json](check_public.json)（473 行）。

| 照らした項目 | 結果 |
|---|---|
| data と record の数 | 20（Lean の `all`）。全て `Scope.bnt` にある |
| 構成子の数・名前・順序 | 52（ScopeError の 7 を含む。Lean の `declarations_shape` と同じ数）。名前と順序は全て一致 |
| 欄の型 | 全て一致（Lean の `words` は `List[String]`、`.option`・`.list` は `Option[…]`・`List[…]`） |
| 構成子のタグ | 52 件全てが `builtins/table.rs` の表にある。タグの番号と Lean の構成子の順の対応は既存の lib の試験 `public_tree_follows_lean_detail_public_tree` が確かめる |
| Show の腕 | data の構成子 46 件のうち 43 件が腕を持つ。`TargetInput` の 3 件は腕を持たない（Show が `parsedTarget` を示さないため。第3.1節の 5）。record の 6 件は欄を読む |
| ScopeError の Show の網羅 | `implement Show[Scope.ScopeError]` の match は 7 構成子を全て持つ（型検査の網羅性の検査も通る） |

食い違いは無い。

### 3.4 `RuntimeError::ExternalRefinement` の報告（J-R30-3）

| 規則 | 今の実装 | 判定 |
|---|---|---|
| 種類（J-R30-3 の案 A） | `RuntimeError::ExternalRefinement { function, expected }` を R0602（`ReportKind::Runtime`）で報告し、ゲストの trap（R0601）・資源の上限（R0904〜R0906）と分ける | 一致 |
| 終了状態（02-10「実行時エラーと資源の不足の報告」の R0602 の【決定】、06-01「終了状態」） | `EndKind::Stopped`、終了状態 1。`runtime::report::tests::external_refinement_report` と golden `external/refinement-outer-failure`・`refinement-field-failure`（`.exit` は 1） | 一致 |
| 文言の場所（AGENTS.md「文言」、02-10「文言の言語」） | 主文の型板は `diag::codes` の R0602 の行、埋める値は関数の修飾名と期待型の表示。`runtime/report.rs` の `stop_diagnostic` は符号と引数だけを渡し、英語の文を持たない | 一致 |
| 位置と履歴 | 主位置は外部の関数の宣言（どの宣言の契約が破れたか）、呼び出しは履歴に出る（golden の `trace`） | 一致 |
| 文章と JSON | 同じ診断を両方で報告（`kind: runtime`、`code: R0602`） | 一致 |
| `expected` の表示 | 診断と同じ型の表示（.01c）。合成表の表示器は J-R40-9 の #17 として例外に残す（RV-R60.A の処置の設計者の答え） | この単位では変えない |

食い違いは無く、R0602 の行と `runtime/report.rs` は変えていない。

## 4. 足したゴールデン

書き直した既存のゴールデンは 0 件、足したものは 6 件（全て `crates/benitoite/testdata/types/`、`mode` は `check`、`exit` は 2）。旧は無い。

| パス | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `testdata/types/range-undetermined.diag.json` | — | — | 2,686 | `b0bf62f31f63c6ccb3378ef17e6bccace86c7a810565400348e683fc8b9b9633` |
| `testdata/types/scope-effect-at-help.diag.json` | — | — | 2,650 | `07371da1335fffdbe57d68a2ee2db3b43a82500c061b9bfe643dc752e44a558a` |
| `testdata/types/scope-legacy-at-help.diag.json` | — | — | 2,933 | `6d683a3e808a6476d728d50ae0c79608844df491322216afacf1855d585b1f17` |
| `testdata/types/scope-legacy-at-index.diag.json` | — | — | 1,104 | `aef2dcc85145fcef3a181bb9c432195b8bf9acf05470526d50d259b36ec2464d` |
| `testdata/types/scope-rule-undetermined.diag.json` | — | — | 1,557 | `3d0e090655e3813ca8bcee446ce626d2d039152b793ac8dfd8adf9f33ac294c6` |
| `testdata/types/scope-widen-undetermined.diag.json` | — | — | 2,312 | `7d1a6e8f434e1b14667d61180ef153b1dd5197efef543d16dd10f3e6ce351315` |

実行のゴールデン（`.stdout`・`.stderr`）は変えていない。

### 4.1 test-audit の作成時の関門

持ち主の境界は CLI の入口から診断までを確かめるゴールデンである。六本は、それぞれ案内を付ける行と付けない行を同じ入力に並べる（表の形）。

1. 守る振る舞い: (a) 範囲が決まらない三つの形（関数の値の束縛、名前だけのパイプ、効果だけに範囲がある呼び出し）が「決まらない」と述べ、`unknownSource` を返すこと（`range-undetermined`）。(b) 必須の判定の由来の未知が主文で Top の使用を述べること（`scope-rule-undetermined`・`scope-widen-undetermined`）。(c) At への案内が At の受ける形だけに付くこと（`scope-legacy-at-help`・`scope-legacy-at-index`・`scope-effect-at-help`）。
2. 現実的な退行: 案内の条件を `_ => true` に広げる（`checkPath`・At も断る字面・絶対形どうしの不所属・絶対形どうしの被覆の行に案内が付いて失敗する）、範囲が決まらない形を覆われない形の文に戻す、決まらない形と候補の衝突の区別を落とす、由来の未知の主文を落とす、符号や主位置を変える。
3. 既存の試験が捕まえない理由: 開始版のゴールデンに E0519 を含むものは 0 件で、旧の入口の相対形・起点付きの上限・効果だけの範囲の形もゴールデンに無かった。lib の `range_function_value_without_range_is_rejected` などは符号と内部の診断の有無だけを見る。
4. 差し込み口: 要さない。本番の CLI の経路だけを使う。

拡大の行を検査の行と同じ入力に置くと、二つ目の必須の判定の拒否が報告されない（基準の版も同じ。一つの入力で報告するのは最初の拒否だけ）ので、拡大は別の入力に分けた。

## 5. 変えた関数と行数

本番のコードは 6 ファイル、182 行追加・33 行削除（`git diff --numstat 9dae25e71 3a0d83980 -- crates/benitoite/src`）。

| ファイル | 変えた関数・型 | 追加・削除 |
|---|---|---:|
| `src/diag/codes.rs` | E0459・E0460・E0520・E0519 の行（第2節の鍵） | +16/−3 |
| `src/typeck/text.rs` | 追加: `ScopeUndetermined`、`scope_undetermined_diagnostic` | +44/−0 |
| `src/typeck/calls.rs` | `report_range_failure`（理由で分ける）、`check_call` の範囲の決まらない頭の報告 | +19/−3 |
| `src/typeck/scoped_calls.rs` | `signature_at_call` の関数の値の報告、`function_value_ranges`（非公開。戻り値を `ValueRanges` に）、追加: `ValueRanges`、`legacy_path_scope_error`（help）、`diagnostic`（由来の未知の主文） | +73/−24 |
| `src/typeck/checked_args.rs` | `Target` に非公開の `PathIn` を足す、`Target::of`・`argument`・`check_scope`、`scope_diagnostic`（help） | +12/−3 |
| `src/typeck/solve.rs` | 効果の被覆の E0519 の組み立て（help） | +18/−0 |

ほかに `skill/references/diagnostics.md`（`gen_skill` で作り直した。手で直していない）とゴールデン 6 件（各 4 ファイル）。公開の型と関数の名前は変えていない。

## 6. 計画からのずれと推す案で進めた点

1. **範囲が決まらない形の `data.reason` を `notCovered` から `unknownSource` にした。** 単位の「範囲が決まらない形（`unknownSource`）を主文と注記で述べる」に合わせた。主文の末尾の理由の名前と `data` が同じ値を示すようにするためである。この形は Lean では範囲の列 `rs` を決められない型付けの失敗であり、受理の段の理由に対応が無い（.21 の対応表では `noLeanCounterpart` か `rustNarrower` に当たる見込み）。`tests/desugar_export/` の固定期待とゴールデンにこの形の理由を固定した行は無かった。
2. **必須の判定の由来の未知の主文も「決まらない」と述べる文にした**（第2.2節）。注記 `reason_unknown_source` は .11a のまま残した（主文と一部重なる）。予算の超過（`budgetExceeded`）の主文は変えていない。
3. **効果の被覆の At への案内は「`Scope.checkPathIn` から来た path なら」と条件付きの文にした。** 効果の被覆の側では、流入する絶対形の範囲が旧の入口の検査から来たか、呼ぶ関数の宣言から来たかを区別できないためである。
4. **E0462 には案内を付けなかった**（第2.3節）。
5. 範囲の許容の誤り（`scope_admission_diagnostic`）の注記と修正案が同じ `scope_rule` の文を二度示す点は、この単位の範囲の外として変えていない（申し送り 3）。

## 7. 申し送り

1. **.22（設計書）**: 02-10 の E0519 の記述（範囲の許容の誤りの文、必須の判定の主文）に、第2.1・2.2節の範囲が決まらない形の文と `reason: unknownSource` を足す。E0459・E0460・E0520 の At への案内を 02-10 か 03-06「Scope」に書く。At の Show の書式は 03-06 の文のままでよいが、J-R30-4 の案 A の例と今の字面が違うことを、必要なら改造の判断の文書に残す（Show の字面は公開の観測なので変えていない）。
2. **R60.23・K10**: 書き直した `.diag.json` は 0 件、足したものは第4節の 6 件。F-CONN の範囲の比較の入力のうち、文が変わったのは第1.1節の 7 本（`at-entry` の 4 本と `range-sources` の 3 本）で、符号・主位置・`data.reason` は変わらない（変わったのは主文か help だけ）。範囲の比較が文を証拠に固定していれば再固定が要る。
3. 範囲の許容の誤り（候補の衝突・種類の違い・ラムダの潜在エフェクト）の主文は「effect `…` is not covered by one surrounding atom」のままで、注記と修正案が同じ文を二度示す。直すなら別の単位か docs/todo の項目にする（この単位では足していない）。
4. 一つの入力で必須の判定の拒否が二つ以上あると最初の一つしか報告されない（第4.1節の末尾）。基準の版と同じ振る舞いで、この単位では調べていない。

## 8. 作業末の検査の結果

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（基準 `9dae25e712b35524521d0c607b80fca0a31bade1`、HEAD `3a0d83980a5839201c98f9c4b4dae97cd75cbbd9`。31 ファイルの差分） | `bash scripts/check.sh --level work --base 9dae25e712b35524521d0c607b80fca0a31bade1 --test golden --test runtime_builtins --test scoped_calls --test external_signals` | 0（`selected checks passed`） | 303 秒 |
| （追加の確かめ。work の代わりではない）文が変わった入力を読む統合試験 | `cargo test -p benitoite --test desugar_export --test cli_process --test scope_annotations` | 0 | 96 秒 |

work の中身: fmt、lint_default、lib_default（2,167 件成功、34 件 ignored）、tests_related（external_signals 3 件、golden 2 件、runtime_builtins 35 件、scoped_calls 69 件）、source_rules、skill_generated、spec_tally。記録は別機の `r612-work.log`（214,384 バイト、SHA-256 `8ea6e642186ba68db2c33e76c4511781939ea7a5105e41e28193a901b392565a`）。追加の確かめは desugar_export 51 件、cli_process 100 件（4 件 ignored）、scope_annotations 20 件が成功した。

results.md と照合の台本・結果・再現の入力（文書だけ）の二つ目のコミットは、Rust を変えないので work を足していない。

## 9. mpgz690edgew に残したもの

`~/src/benitoite-m014/` の `r612`（作業木。`r611a` から写した target を含む。HEAD は実装のコミット）、`r612-base.bundle`・`r612-c1.bundle`・`r612-wip.patch`、`r612-run.sh`（`MemoryMax=24G` の下で走らせる台本）、`r612-*.log`・`.status`・`.start`・`.end`（build0・bless1・bless2・gen・lib1・clippy1・work・extra）、`r612-fmt.log`、`r612-probes/`（基準と新しい版の CLI、入力、出力、台本）。ほかのディレクトリは変えていない。
