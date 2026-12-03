# RV-V10.04 英語版と日本語訳・生成物のレビュー

対象は作業木 `/Users/tecogonaz/src/Benitoite-v10`（`m014/v10`）の `git diff 20301c4ac409a038532d827a99d16b1302d145be f1b41c05c59e9f6700c7e27ec95d78c021aff81a` と、記録 [v10/v10.04/results.md](../v10/v10.04/results.md) である。割り当ては [units.md の V10.04](../v10/units.md#v1004-英語版と日本語訳生成物)、入れる内容の出どころは [v10.02/design-gaps.md](../v10/v10.02/design-gaps.md) と [v10.03/results.md](../v10/v10.03/results.md) の申し送りである。読むだけとし、ビルド・試験・ネットワーク・ssh は使っていない。実行したのは git の読み取りと、cargo を呼ばない Python の静的な照合だけである。

## 結論

重 0 件、中 1 件、軽 9 件である。design-gaps の 6 項目、σ の記述、07-03 の保管の規定、Skill の手順の変更は、いずれも処理系の今の実装と一致した。まだ実装していない機能の記述は見つからなかった。中の 1 件は、07-03 の追記の位置が、再利用の鍵の表をその導入から切り離していることである。ただし units.md の「直後」の指定どおりに置いた結果であり、作業の誤りではない。

## 静的に確かめたこと（問題なし）

- 訳元: 日本語版 13 章の先頭の blob SHA-1 は、すべて `f1b41c05c` の英語版の `git rev-parse <rev>:<path>`（= `git hash-object`）と一致した。
- 見出し: 13 組とも、英日の見出しの数・水準・順が一致した（コードブロックの中は除いた）。`python3 -I scripts/check/check_headings.py --include-lean` は 6,024 件を検査し、無効 0 件だった。`git diff --check` の指摘はない。
- リンク: 変更した `.md` の相対リンクとアンカーを照合し、切れたリンクはなかった（`01-03`・`00-04` の `](...)` は変更前からあるコード片の中の偽陽性）。Skill と日本語 Skill の `blob/v0.0.14/` のアンカー（`#scoped-effects`、`#scoped-values-and-io`、`#complete-and-partial-handlers`、`#scope`、`#checked-http-requests`、`#declared-target-bounds`、`#21-experimental-packages-and-external-functions`）は、現行の `docs/reference/benitoite.md` の見出しから GitHub 方式で求めた名前に一致し、重複もない。導入の `#migrating-to-0014` と `#0014-への移行` も存在する。旧 v0.0.12 の固定参照は、既存の欄と受理条件にだけ残っている。
- 07-03: 英日の追記は、units.md「07-03 に加える文案」と一字一句一致した。既存の見出し、最終の関係状態で全部分を新しく実行する条件、`--final` の要件の段落は変わっていない。
- docs/todo へのリンク、`work/`・`reference/` への参照、造語、確かめていない外部の事実は、差分に見つからなかった。AGENTS.md の変更は「保証の範囲」の要約の更新だけであり、設計原則には触れていない。

### 実装と照合した項目

| 記述 | 実装の根拠 | 判定 |
|---|---|---|
| 01-07・00-04 の入口のルートディレクトリ（単体はリンク解決後のファイルの親、プロジェクトはリンク解決後の選択ディレクトリ。入口のファイルがリンクでも変わらない） | `runtime/run.rs` `run_input_at` の `canonicalize(&entry.path).parent()` と、`EntryForm::Project` での `canonicalize(&entry.root)` | 一致 |
| 00-04・01-03・06-01 のモジュール読込の根（単体は指定したファイルの親、プロジェクトは指定したディレクトリ。test のディレクトリ指定は共通の根） | `pipeline.rs` `entry_spec`、`cli/tools/test_runner/mod.rs` `select_test_entries`（`root: path.clone()`、`EntryForm::Project`）、`modules/find.rs`・`load.rs` の `canonicalize(&entry.root)` | 一致。入口のルートディレクトリと異なり、リンク先の親ではなく指定のパスの親を正規化する点も、用語集の二項目の区別と合う |
| O124（直接の負号は負号から接尾辞の末尾まで、括弧があれば正のリテラル。接尾辞なしと `s64` は E0408、`s8`・`s16`・`s32` は E0447） | `syntax/parser/exprs.rs` `parse_unary`（`span_from(start)`）と `parse_paren`（`Expr::Paren` を作る）、`typeck/generate.rs` `unary`（`Expr::Lit` のときだけ `literal(.., e.span, .., true)`）と `literal` | 一致（ただし軽-1） |
| O167 の 03・05（E0469 は観測できない被演算子、構成子の判定関数の受け手違いは呼び出し全体） | `typeck/refine_lower.rs` `lower_comparison` の `unsupported(binary.lhs/rhs.span())`、`lower_predicate_call` の `constructor_receiver_ok` 失敗時の `unsupported(call.span, ..)` | 一致 |
| DET-L13（E0402 は関数値を渡した式） | `typeck/solve.rs` の引数個数の比較と `render_failure`、`typeck/calls.rs` の `reason(value.span(), ReasonKind::CallArg ..)` | 通常の引数は一致（パイプと部分適用は下記の机上の点 D1） |
| DET-L23（E0407 は `try` 全体、`or die` の辞書では `or die`） | `typeck/effects/mod.rs` `try_expr` の `reason(e.span, ReasonKind::Try)`、`typeck/effects/special.rs` の `Constraint::Class { .., reason: reason(*span, Try) }`（`span` は `TryAction::Die` の `or die`。説明の位置は `span.end` 以降として別に扱う） | 一致（D2） |
| DET-R12（E1010 は範囲引数を含む戻り値の型注釈全体） | `external/check.rs` の `unsupported(ty, names, sources, f.ret.span())`。予算超過の `exhausted_declaration` は別の位置 | 一致 |
| DET-R14（`[secretPath]` を内側の角括弧ごと一要素とし、E0520 はその要素を指す） | `syntax/parser/scope.rs` `parse` の括弧の積み重ねと `ScopeArg { span: p.span_from(from) }`、`ScopeArgs::element_span` | 一致 |
| 00-01・07-01・AGENTS.md の σ による解釈 | 02-09「Fixing path bases and preparing execution」の `PathEnv` σ、07-01 の At の段落、07-04 の `σ` | 一致（用語の扱いは軽-2） |
| reference・Skill の `contracts` 版 1（原子の `scope` が起点を保ち、`observed` が検査時の解決。集計に `contracts` はない） | `cli/check_report.rs` `RenderedContract::value`（`"version": 1`、`"atoms"`、`"observed"`）、main の `"contracts"`、`cli/tools/test_runner/check_report.rs` のテストごとの `contracts` | 一致 |
| `bounds` で起点付きと `{secrets}` は `all` | `cli/inspection.rs` の `RangeExpr::Based(..) \| RangeExpr::Secrets => Range::Top`、`diag/scope_json.rs` の `Range::Top => {"kind": "all"}` | 一致 |
| `--preflight=json` は必要な起点の確認後・対象の開始前に標準エラーへ書き、待たない。`formats` に載らない | `cli/mod.rs` の `check_run_bases` 成功後の `write_plain(&env.stderr, ..)`、`--version=json` の `formats` の一覧、06-01 の `--preflight` の規定 | 一致 |
| `Process.pathBases` は `Process.Environment` を要求、At の失敗は `ScopeError.At`、裸の相対の対象は `cwd`・パターンは `root` | `prelude/stdlib/IO/Process.bnt` `pathBases() -> Scope.PathBases uses Environment`、`Scope.bnt` の `At(AtDetail)`、03-06 の At の手順、`builtins/funcs/scope/at.rs` のテストの注記 | 一致 |
| `limits` は `package.bnt` にだけ一つ、プロジェクトは五つの鍵、依存は `proof-steps` だけ | `modules/settings.rs` `ConfigRole::allowed_fields` と E0931、01-02 の Limits の行、06-09 | 一致 |

## 中

### 中-1 07-03 の追記が、再利用の鍵の表を導入から切り離している

- 箇所: [07-03](../../../design/07-quality/07-03-compiler-testing.md#recording-and-citing-results)「Recording and citing results」の 482〜484 行（追記）と 486 行の表 `| Target | Key components |`。日本語版の同じ位置も同じ。
- 問題: 486 行の表は、478 行の「Full comparison ... copies raw evidence ... only for surface inputs and stages whose keys match」と 480 行の途中の区切りの決定に続く、再利用の判定の鍵の表である。その後の 491〜518 行も再利用の説明が続く。追記を 480 行の直後に置いたため、表の直前の文が保管の移動の `Rationale:` になった。読み手は、この表を移動の確認で照合する鍵の一覧と読み違えうる。units.md の「`Final-state merging` の決定の直後」の指定どおりであり、担当の誤りではない。
- 修正案: 設計者の了承を得て、追記の二段落を再利用の一連の記述の後（518 行「The change's `results.md` also records counts of copied inputs ...」の段落の後、520 行の range-exchange の段落の前）へ移す。両版を同じ位置へ動かし、英語版の blob SHA-1 を日本語版の訳元に記し直す。位置を変えない場合は、units.md の指定を正とした旨を処置の記録に残す。文案の本文は変えない。

## 軽

### 軽-1 02-10「Diagnostic codes」の新しい一覧の位置と E0447 の範囲

- 箇所: [02-10](../../../design/02-impl/02-10-diagnostics.md#diagnostic-codes)「Diagnostic codes」153〜158 行。日本語版の同じ位置。
- 問題: (a) この節は符号の形式（160 行）と区分の表を定める節であり、その前に主位置の一覧が入っている。主位置の規則は「Internal representation of diagnostics」（E0520 など）か 02-05 の表に置かれている。(b) 「E0447 covers out-of-range `s8`, `s16`, and `s32` literals」は、`typeck/generate.rs` `literal` で `u16`・`u32`・`u64` も E0447、`u8` は E0446 である点を書いていない。「covers」は網羅の意味に読める。
- 修正案: (a) 一覧を区分の表の後か「Internal representation of diagnostics」の E0520 の段落の近くへ移す。(b) 「signed」に限ることを明記するか（例「Among signed widths, E0447 covers ...」）、「`u16`・`u32`・`u64` も E0447、`u8` は E0446」と補う。02-05 の追記は「signed」に限っているので、そのままでよい。

### 軽-2 σ の表記が上位の文書で定義なしに現れる

- 箇所: [00-01](../../../design/00-overview/00-01-goals.md#scope-of-guarantees)「Scope of guarantees」の「Scoped effects express ...」の段落、AGENTS.md「コンセプト」の「保証の範囲」、[07-01](../../../design/07-quality/07-01-security-model.md#what-each-mechanism-guarantees) の表。
- 問題: σ は 01-12 では代入（`match` の結果）とストア（02-08 467 行「Store `σ`」）にも使う。00-01 と AGENTS.md は括弧の中で略記として置くだけで、定義（02-09 の `PathEnv` σ）を示さない。用語集にも σ の行はない。また AGENTS.md と 07-01 は「固定した」「fixed」と書くが、00-01 の英語版は「per-run」だけである。
- 修正案: 00-01 の文を「the fixed per-run path bases and secret ranges (σ; `PathEnv` in [Runtime](../02-impl/02-09-runtime.md#fixing-path-bases-and-preparing-execution))」の形にし、AGENTS.md の要約と語を揃える。00-01 を変えるなら日本語版も同時に直す。

### 軽-3 reference で「root directory」の定義が消えた

- 箇所: [英語 reference](../../../reference/benitoite.md) §2 の 139 行、日本語 reference の §2。
- 問題: 旧版は「*root directory*」と斜体で定義していたが、新しい文は「module-loading root」と書き、定義を外した。§21 では「the starting script's root directory」（2164 行）、「in the root directory itself」（2170 行）と使い続けている。日本語版も「根のディレクトリ」を 3 箇所で使う。
- 修正案: 英語版を「The module-loading root, the *root directory*, is ...」とし、日本語版も「モジュールを探す根（*根のディレクトリ*）は ...」とする。

### 軽-4 日本語 reference §2 からモジュールの節へのリンクが落ちた

- 箇所: 日本語 reference §2（差分の 10 行目）。
- 問題: 英語版は「([Modules](#12-modules))」を保つが、日本語版は「根の下と標準ライブラリからモジュールを取り込める。」とし、[モジュール](#12-モジュール) へのリンクを外した。
- 修正案: 日本語版の同じ文の末尾に「（[モジュール](#12-モジュール)）」を戻す。

### 軽-5 日本語 reference の ScopeError の段落に、英語版にない文がある

- 箇所: 日本語 reference「Scope」の Endpoint の段落の末尾（「`Scope.checkPathInAt` が返す `ScopeError.At` は[範囲付きの値と IO](#範囲付きの値と-io)で説明する。」）。英語版の対応箇所は 2588 行。
- 問題: 英語版を正とする訳に、英語版にない参照が足された。英語版は `ScopeError` が `At` を含む七つの構成子を持つことに、この節で触れていない。
- 修正案: 英語版の 2588 行の末尾に同じ参照の一文（例「`Scope.checkPathInAt` returns `ScopeError.At`, described under [Scoped values and IO](#scoped-values-and-io).」）を加えて揃える。英語版を変えないなら、日本語版からこの文を外す。

### 軽-6 「These declarations are pure」と表の間に、純粋でない `Process.pathBases` の段落がある

- 箇所: 英語 reference「Scoped values and IO」2636〜2640 行、日本語版の同じ位置。
- 問題: 「These declarations are pure. The signatures below show bare types ...」の直後に、`Process.Environment` を要求する `Process.pathBases()` の段落が入り、その後に表が続く。段落は Environment を明記しているので矛盾はないが、「The signatures below」が指す表との間を切っている。
- 修正案: `Process.pathBases` と At の段落を表の後へ移すか、「These declarations are pure.」の段落の前に置く。

### 軽-7 曲がった引用符が混じった

- 箇所: `crates/benitoite/skill/SKILL.md`（「processor’s」）、`crates/benitoite/skill/references/inspection.md`（「entry’s」）、英語 reference の追記（「entry’s」「atom’s」「dependency’s」。変更前 3 箇所から 5 箇所）。
- 問題: 周りの文は ASCII の `'` を使う。Skill の文書は同梱されて LLM が読む。
- 修正案: 追記の `’` を `'` に揃える。同梱の手書きの文書を変えるので、O120 の指紋の再固定（V10.08）に含める。

### 軽-8 日本語版の用語の併記

- 箇所: 日本語 [06-01](../../../ja/design/06-tooling/06-01-cli.md)「ディレクトリの指定（初回リリース版）」の最後の項目、日本語 [01-07](../../../ja/design/01-spec/01-07-effects.md)「閉じた範囲引数」の追記。
- 問題: 06-01 の「Agent Skills のハーネスから」には「（harness）」がない。同じ章のほかの箇所は「ハーネス（harness）」と併記している。01-07 は「単体の入口（single-file entry）のルートディレクトリ（entry root directory）」と書き、用語集の語「入口のルートディレクトリ」を分けている。
- 修正案: 06-01 を「Agent Skills のハーネス（harness）から」とする。01-07 を「単体の入口（single-file entry）では、入口のルートディレクトリ（entry root directory）は、…である。」とする。

### 軽-9 日本語 06-06 が英語版の許容を規範に変えている

- 箇所: 日本語 [06-06](../../../ja/design/06-tooling/06-06-agent-skills.md)「前提」の最後から二つ目の段落。
- 問題: 英語版は「the harness can pass the script file or a project directory」（できる）だが、日本語版は「ハーネス（harness）からファイルまたはプロジェクトのディレクトリを渡す」と言い切っている。
- 修正案: 「ハーネス（harness）は、ファイルかプロジェクトのディレクトリを渡せる。」とする。

## 実行しないと分からない点（机上の反例と確認の依頼）

規則を変える前に、V10.08 の候補 CLI か .04 の work で再現を確かめる。

- D1 E0402 の主位置の一般化: 02-10 は「an argument whose function arity differs ... points to the expression supplying the function value」と一般に書く。通常の引数は `reason(value.span(), CallArg)` で確かめた。一方、部分適用の出力と戻り値の制約は `reason(call.span, CallArg { index: 0 })`（`typeck/calls.rs` 2259〜2281 行）を使う。パイプの左辺や穴 `_` を含む部分適用を通して引数個数が食い違う場合、主位置が呼び出し全体になる可能性がある。DET-L13 の固定票に加えて、`xs |> List.map(f)` 形と `List.map(_, f)` 形を一度観測し、違えば文言を「ordinary call argument」に狭めるか、docs/todo に回す。
- D2 DET-L23 の二つの経路: 対象の型が未確定のとき、`solve_try` の `ITy::Var(_)` は E0440 を作る分岐に入る。特殊な制約の再試行を経て最終的に `context.rs` の E0407（`try` 全体）になることは、コードからは追い切れていない。DET-L23 の二例（未確定の対象と、`or die` の Show の辞書）で、符号と主位置を V10.08 で観測する。
- D3 生成物: `references/grammar.md`・`diagnostics.md`・`stdlib/` と `bundle.rs` が差分なしであることは、記録のとおり work .04 の `skill_generated` で確かめる。軽-7 を直す場合は、手書きの文書の指紋も変わる。
- D4 reference §21 の `// spec:` を英語の見出しに直した 2 例は、`reference_examples` と `spec_tally` で一度確かめる（記録の割り当てどおり）。

## 記録（results.md）について

- 訳元の 40 桁、照合して変えなかった範囲、TODO-376 に V10.10 で加える 13 章の一覧、実行していない検査の明記は、差分と一致した。
- 「候補 CLI の 6 項目はすべて実装と一致」は、上の表の範囲で同意する。ただし D1・D2 の経路は実装を読んだだけでは閉じないので、V10.08 の観測が要る旨を記録に一行足すとよい。
