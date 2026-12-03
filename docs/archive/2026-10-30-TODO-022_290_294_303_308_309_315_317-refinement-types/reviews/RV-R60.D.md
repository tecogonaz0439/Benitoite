# RV-R60.D R60 の群 D（整形と構文）の独立レビュー

2026-11-27。対象は統合の枝 `m014/r60-int` の `e33787264a5900c93ba8607637a927ddd5d777ed` である。単位は R60.17（取り込み `a7a615ee4`）と R60.18（取り込み `e2f61cdec`）で、差分は各取り込みの `^1` との差で読んだ。計画の正は [r60/detail.md](../r60/detail.md)（第4節、J-R60-5・J-R60-6、第6・7・10節）・[units.md](../r60/units.md)・[signatures.md](../r60/signatures.md)・[checks.md](../r60/checks.md)・[obligations.md](../r60/obligations.md)、単位と集約の記録は [r60.17](../r60/r60.17/results.md)・[r60.18](../r60/r60.18/results.md)・[r60/results.md](../r60/results.md) である。レビューアは Claude（群のレビュー、J-R60-8）。リポジトリのコードは変えていない。

所見は重 0・中 3・軽 6・情報 4。

## 結論

- R60.18 の受理の広がり: J-R60-5 の案 A の形（範囲パラメータだけを二つ以上持ち値引数の無い別名へ、宣言順に path・host は 1 要素、endpoint は 2 要素、範囲変数は 1 要素で分けた閉じた範囲の群）に限られている。型引数・値引数も持つ別名の群、数の合わない群（E0520）、単一の host の別名の閉じた範囲（E0520）、単一の endpoint の別名の閉じた範囲（E0410）は今も断る。範囲の正規化（`closed_range`・`parse_pattern_text`）、所属・被覆、別名の展開（`map_ranges_ty`）、効果の検査は変えていない。群の要素は既存の正規化の関数で範囲にし、展開は単一の範囲パラメータの別名と同じ `map_ranges_ty` に渡す。
- P1: Lean の実入口は別名の適用を自分で分けない（情報-1）。別名の宣言は種類の列 `rangeParams` として、使う側は展開済みの型と効果の原子として届く。群の分け方は Rust の責任であり、Lean は展開の結果を検査する。Rust が受理した群の形 20 件（計画の 3 件と別に、逆変の位置・入れ子の別名・範囲変数と閉じた範囲の混在・端点の型を含む）を Lean の実入口に一件ずつ掛け、全て `{"ok": true}` だった（「確かめたこと」）。P1 違反の形は作れなかった。ただし、効果の行に範囲変数の原子を二つ以上含む関数型の形は、比較の書き出しが panic するので Lean に掛けられない（中-3。既存の不具合）。
- R60.17: 変更は `Walker::ty` の篩の腕に `}` の閉じと中身の記録を足しただけで、構文解析・改行の判定・受理は変えていない。整形後の検証（`verify::verify`）を迂回して元を写す経路は無い。端の形（篩の中の空の行とコメント、`|` の行、結果型の篩、別名への群の複数行の適用）も別機で整形し、終了 0・冪等・`fmt --check` 0 だった。
- 義務: O170 は満たす。欠けは、群 D の short（O122、軽-5）、J-R60-5 の設計書への反映の受け手（中-1）、.18 の形の fmt の期待の出力（軽-4）である。

## 所見

### 中

**中-1 J-R60-5 の設計書への反映が、.18 の申し送りにも .22 の範囲にも無い（読めば確定）**

- 場所: [r60.18 の results.md](../r60/r60.18/results.md) の「Lean の実入口と F-CLOSE への申し送り」「計画との違いと取り込み条件」、[units.md](../r60/units.md) の R60.22 の行、`docs/design/01-spec/01-06-type-system.md` の「型の別名（初回リリース版）」、`docs/design/02-impl/02-04-resolver.md` の「範囲引数の解決」。
- 問題: .18 の申し送りは .21・.23・K10 だけで、.22（設計書の反映）が無い。.22 の行も 06-03・01-07 の J-R60-6 などを列挙するが、J-R60-5 を挙げていない。一方、.18 のコードのコメント（`resolve/scope.rs` の `type_scope`・`take_alias_argument`・`normalize_alias_argument`、`typeck/decls.rs` の `alias_type`）は根拠に 02-04「範囲引数の解決」を引くが、その節に群の分け方の記述は無い。01-06「型の別名」は「別名に与えた型引数の数が、型パラメータの数と違う場合」を誤りとし、群の要素の数（`Api["/data/**", "api.example.com", 443]` は 3 要素、パラメータは 2）をどう数えるかを書いていない。R60.17 は .22 への申し送りを第7節に書いており、.18 だけ抜けている。
- 修正案: r60.18 の results.md に「.22 へ」の項を足し、取りまとめが r60/results.md の R60.18 の節にも写す。書く内容は、(1) 02-04「範囲引数の解決」に、範囲パラメータだけを二つ以上持つ別名の群を宣言順に種類の幅（path・host 1、endpoint 2、範囲変数 1）で分け、余り・不足を E0520 の注記 `alias_argument`・`alias_extra` で断ること、型引数・値引数も持つ別名の群は断ること、(2) 01-06「型の別名」に、範囲パラメータの実引数は群を分けた後の数で数えること、(3) 02-10 の E0520 の注記の一覧（あれば）。

**中-2 範囲パラメータを一つ持つ別名と二つ以上持つ別名で、同じ閉じた範囲の受理が食い違い、単一の側の文が誤る（再現した）**

- 場所: `crates/benitoite/src/resolve/scope.rs` の `type_scope`（単一の範囲パラメータの経路は `normalize` → `closed_range` で、`closed_range` に `Kind::Host` の腕が無い）、`crates/benitoite/src/typeck/decls.rs` の `alias_type`（範囲パラメータが一つのときは `scope_count = t.scope.selected().len()` で字句の数を型引数の数に数える）。
- 問題: R60.18 の後、二つ以上の範囲パラメータを持つ別名には host の文字列と endpoint の組を閉じた範囲で渡せるが、一つだけ持つ別名には渡せない。単一の側の診断は入力と食い違う。
  - `type H1[range H: host] = function(x: Integer) -> Unit` に `H1["api.example.com"]` → `E0520 invalid scope arguments for `H1` (expected exactly one host string literal)`。ちょうど一つの host の文字列を書いているのに、それを求める文で断る。
  - `type Ep[range E: endpoint] = function(request: Http.RequestIn[E]) -> Unit` に `Ep["api.example.com", 443]` → `E0410 `Ep` expects 1 type argument(s) but 2 were given`。字句の数を型引数の数に数えている（.18 が複数の側だけ直した数え方）。
  - 一方 `type H2[range H: host, range G: host] = …` に `H2["a.example.com", "b.example.com"]`、`type HE[range H: host, range E: endpoint] = …` に `HE["a.example.com", "api.example.com", 443]` は受理し、Lean の実入口も受理する。
- 再現: mpgz690edgew の作業木 `rvd`（R60.18 の HEAD `a6224b9f`）の `benitoite check` と書き出しの探り（`rvd-probes/p02-single-host`・`p02c-single-endpoint`・`p02b-two-hosts`・`p02d-host-endpoint`）。
- 判断: 単一の側を直すと受理が広がり、J-R60-5 の範囲（と、このレビューの依頼の「単一の endpoint の別名の E0410 が変わらないこと」）を超えるので、R60 の中で黙って直さない。書ける形の決定なので、設計者に独立の問いとして諮る。
- 修正案: 問い「範囲パラメータを一つだけ持つ別名にも、同じ幅の規則で閉じた host と endpoint を渡せるようにするか」。案 A（推す）: 同じ `take_alias_argument` の規則を一つの場合にも使い、型検査の数え方も範囲の数にする（設計原則5。書き方が範囲パラメータの数で変わらない）。案 B: 今のまま断り、E0520・E0410 の文を「範囲パラメータを一つ持つ別名には範囲変数だけを渡せる」などの正しい案内に直す（少なくとも文の誤りは直す）。どちらも R60 の後に回すなら docs/todo に登録する。

**中-3 比較の書き出しの区間の材料が、範囲変数を含む効果の原子を二つ以上持つ関数型で panic する（再現した。既存）**

- 場所: `crates/benitoite/tests/desugar_export/exchange.rs` 6151 行の `interval_definitions`（`Surface::new` の後に範囲文脈 `range_bound` を設定せず、6188 行で `surface.ty(ty).expect("exchange ty")`）、1636 行の `eff_mode` の `atom_order::sort`、`tests/desugar_export/atom_order.rs` 210 行の `index`（`fixed` か `rvar` だけを読む）。
- 問題: 範囲文脈の無い `Surface` では、範囲変数の添字は `outside` の印 `"unit"` になる。原子が一つなら並べ替えを通るが、二つ以上だと `index` が `"unit"` を読めず `missing atom field rvar` を返し、`expect` が panic する。Rust が受理する次の形で、`CorpusStream::export` が落ちる。
  - 既存の形: `function run[range R: path](f: function() -> Unit uses File.Read[R], Http.Connect["api.example.com", 443]) -> Unit uses …`（別名なし）、`type Eff[range P: path, range E: endpoint] = function() -> Unit uses File.Read[P], Http.Connect[E]` を `Eff[R, S]`（名前だけ）で使う形。
  - .18 で受理した形: 同じ `Eff` を `Eff[R, "api.example.com", 443]` で使う形。
  - 原子が一つの形（`File.Read[R]` だけ）は落ちず、`excluded: []` で書き出される。
- 影響: 群 D の範囲外の既存の不具合だが、.18 の広げた形のうち効果の行に範囲変数と閉じた範囲が並ぶものは F-CLOSE に入れられず、P1 を Lean で確かめられない。今の corpus にこの形の golden が無いので、F-CONN の 6 回目までは表に出ていない。
- 再現: mpgz690edgew の `rvd`。`rvd-probes/p11b-effects-var`、`rvd-probes3/q01-direct-mixed-row`、`rvd-probes5/` の `q02b-single-alias-var-mixed-row`・`q03-multi-alias-names`・`q05-group-mixed-header-only`（いずれも `RVD … accepted=true` の後に `exchange ty: "order effect atoms: \"missing atom field rvar\""`）。対照の `q01b-direct-var-row`・`q02-single-alias-var`（原子一つ）は書き出せた。
- 修正案: `interval_definitions` で定義ごとに範囲文脈を設定する（主の書き出しの `ranged_header` と同じく `range_signatures` から `range_bound` を置く）か、`outside` の印を並べ替えの前に除外の理由として扱う。直す単位は取りまとめが決める（比較の道具を扱う .21 か K10 の準備、または docs/todo への登録）。直した後に上の 5 入力を F-CLOSE の入力の候補に足す。

### 軽

**軽-1 群の誤りの主文が、最後に読んだ範囲パラメータの種類を「期待」と書く（再現した）**

- 場所: `crates/benitoite/src/resolve/scope.rs` の `alias_scope_group_error`（`scope_error_builder(name, kind, …)` の `kind` に、余りでは `checked.last()` の種類を渡す）、golden `types/alias-range-group-too-many.diag.json`。
- 問題: 余りの場合、主文は `invalid scope arguments for `Api` (expected exactly one host string and port literal pair)` で、endpoint の組は正しく書けている。誤りは余りの `"/extra"` であり、主文の期待が注記と食い違う。`function probe[range R: host](f: Api["/data/**", R, 443])` では、host の範囲変数 `R` が endpoint 全体として読まれ、`443` が余りとして報告される。範囲変数が組の全体を表すこと（host の変数とポートで endpoint を作れないこと）が分からない。
- 修正案: `alias_extra` の主文の期待を「範囲パラメータごとに一つの実引数」の文（`resolve::text` の定数）にする。endpoint の位置に範囲変数を読んだ直後にポートが続く形では、範囲変数が組の全体を表す旨の注記を足す。golden の再固定は .23 の一覧に足す。

**軽-2 群の中の範囲変数の種類の誤りを確かめる試験が無い（読めば確定。振る舞いは正しいことを確かめた）**

- 場所: `crates/benitoite/src/typeck/decls.rs` の `alias_type` の群の腕（`grouped_alias_index` の後の `check_range_variable_kind`）。
- 問題: この検査は .18 で足した経路で、退けると path の範囲変数が endpoint の位置に入った型を Rust が受理する。Lean はその型を断る見込みで、P1 違反になる。golden の負の 2 形は数の誤りだけで、交換の試験も種類を確かめない。今の振る舞いは正しい（`Api["/data/**", R]`（R: path）と `Api[R, "api.example.com", 443]`（R: endpoint）はどちらも E0520 の種類の文と宣言の位置の注記）。
- 修正案: 負の golden を一件（path の変数を endpoint の位置に置く形）足し、F-CLOSE の負の入力にも足す。

**軽-3 群の経路を選ぶ条件が、名前解決と型検査で別の式になっている（読めば確定）**

- 場所: `resolve/scope.rs` の `type_scope`（`type_params.len() > 1 && value_params.is_empty() && 全て Range`）、`typeck/decls.rs` の `alias_type`（`range_count > 1`）。
- 問題: 範囲パラメータを二つ持ち型引数か値引数も持つ別名では、名前解決が E0520 で断るので型検査に届かず、今は害が無い。名前解決の誤りの後も型検査を続ける変更が入ると、型検査は群の経路へ進んで `invalid alias scope group reached type checking` の内部エラー（終了 3）になる。
- 修正案: 判定を `AliasDecl` の一つの関数にまとめ、両方から呼ぶ。

**軽-4 O170 の .18 の部分（整形）に期待の出力が無い（読めば確定）**

- 場所: `crates/benitoite/testdata/fmt/range-parameters.bnt`、[obligations.md](../r60/obligations.md) の O170。
- 問題: O170 は「閉じた範囲の群を渡す別名の形を構文と整形に反映する」とする。.18 の 5 件の golden は check の方式で、ゴールデンの実行器が整形の性質（冪等と診断の一致）を確かめるが、整形の結果の期待（`.formatted`）は無い。別機で `Api[` の後に改行した群を整形し、終了 0・冪等・`fmt --check` 0 を確かめたので、振る舞いの欠けは見つけていない。
- 修正案: `range-parameters` の fmt golden に、範囲パラメータを二つ持つ別名への群の適用（一行と複数行）を一つずつ足す。足さないなら、ゴールデンの実行器の性質で足りる理由を r60/results.md の群 D の節に書く。

**軽-5 群 D の取り込みの後の short の記録が無い（O122。読めば確定）**

- 場所: [r60/results.md](../r60/results.md) の R60.17・R60.18 の取り込みの節、[checks.md](../r60/checks.md) 第1節。
- 問題: 群 D はフォーマッタと名前解決・型検査の別名の展開を変えた。checks.md は群 A〜D の後ごとに short を置くが、記録も対象外の理由も無い。
- 修正案: 群 D の締めに `python3 tools/bench/compare/run.py --tier short --state before=<群 C の後の取り込み> --state after=e2f61cdecec0611061508c3e3f43e420e9fd982f` を実行して記す（RV-R60.A の中-4 と同じ扱い）。

**軽-6 .09 から .18 への申し送り（別名への endpoint の W0405）の閉じが集約に無い（読めば確定）**

- 場所: [r60/results.md](../r60/results.md) の「群 B の申し送りの補い」の「.09 から .18 へ」、R60.18 の取り込みの節。
- 問題: R60.18 の results.md の本文は、複数の範囲の群で IPv4 射影の endpoint が W0405 一件で受理されることを局所の CLI で確かめたと書くが、集約に申し送りを閉じた記録が無く、golden も無い。単一の endpoint の別名は E0410 のままなので（中-2）、W0405 を確かめられる別名は群の形だけである。
- 修正案: R60.18 の節に「.09 から .18 への申し送りを閉じた（群の形で W0405 一件、単一の endpoint の別名は E0410 のまま）」を書く。このレビューの探り `p07-mapped`（`Api["/data/**", "::ffff:10.0.0.1", 443]`）は W0405 一件で受理し、Lean の実入口も受理した。golden にするなら .23 の一覧に足す。

### 情報

**情報-1 Lean の実入口は別名の群を分けない（コードで確かめた）**

- `formal/Benitoite/Exchange/Convert.lean` 950 行の `AliasEntry.toSurface` は、別名の宣言を型パラメータ・値引数・`rangeParams`（種類の列）・本体へ写すだけである。`program.aliases` を引くのは `Release/Refinement/Surface/CheckTablesBase.lean` 27 行の表の一致と例だけで、`AliasDecl.expand`・`AliasDecl.RangeArgs`（`Surface/Aliases.lean` 36・50 行）は定理の中でだけ使う。実入口の検査は、書き出された定義の `header` の型（`opaqueApp` の `ix`）と効果の原子を、その定義の `rangeParams` の文脈で読む。
- したがって「Lean が同じ分け方をする」ことは確かめる対象にならず、P1 は「Rust の展開の結果が Lean の受理する型になる」ことに帰着する。分け方の取り違え（path と endpoint の入れ替えなど）は、種類が違えば Lean が断り、種類が同じ（path 二つ、endpoint 二つ）なら Lean は気付かない。後者は `export_alias_range_groups`（二つの endpoint）と、このレビューの `p10-two-paths`・`p03c-nested-swapped` の書き出しの添字で、宣言順どおりであることを確かめた。

**情報-2 受理が広がった範囲**

計画の 3 形のほかに、次の形も .18 で受理になり、Lean の実入口も受理した。どれも J-R60-5 の案 A の幅の規則の中である。host の閉じた範囲（使う位置は無く、展開で消える。J-R60-6）、起点付き（`{root}/data/**`）と `{secrets}` の path、IPv4 射影の endpoint（W0405 一件）、`*.example.com` と `1..65535`、`localhost`、範囲変数（path・endpoint）と閉じた範囲の混在、入れ子の別名（外の群・内の群・両方）、関数型の引数の位置（逆変）と型引数の中、効果の行（`uses File.Read[P], Http.Connect[E]` を閉じた群で具体化した形）、型パラメータの無い別名の本体での群。空の文字列・ポートを path の位置に置く形・種類の違う範囲変数・host の範囲変数とポートで endpoint を作る形は E0520 で断る。

**情報-3 R60.17 の AST の一致の lib の試験は、整形後の検証でほぼ含意される**

- `cli::tools::formatter::tests::new_syntax_forms_keep_the_ast` は整形の前後の AST を位置を除いて比べる。`verify::verify` は改行を解いた後の字句の列・コメント・前後の構文解析・ラムダの範囲を比べ、`format_source` は書き出しの前に必ず通すので、AST の差はドキュメントコメントの結び付きなど字句の列に出ない差に限られる。units.md の完了条件（「整形後の検証（AST の一致）」）に沿った試験なので消す必要は無いが、残す理由（字句の列に出ない差を捕まえる）を試験のコメントか results.md に一文足すとよい。`assert_ne!` は入力の性質を確かめるだけで、ゴールデンの `.bnt` と `.formatted` の差でも分かる。

**情報-4 R60.17 の整形の端の形**

別機で次を整形し、終了 0・冪等・`fmt --check` 0 だった。篩の中の空の行（括弧と同じく中の空の行は残り、`{` の直後と `}` の直前だけ除く）、`{` の後の行末コメントと `}` の前の字下げの深いコメント（中身の段に揃う）、`|` だけの行、引数の並びの続きの行で開いた結果型の篩（`}` は `{` を含む行の段に置かれ、規則どおり）、別名への群の複数行の適用。`Integer{ // c` のように `{` の直後が行末コメントの形は、改行の判定が篩の開きと見なさず E0212 になる（R10a.12 の既存の規則で、整形の問題ではない）。

## 確かめたこと

1. 読んだもの: 両取り込みの差分の全て（`roles/walk.rs`・`formatter/tests.rs`・fmt の golden 6 件、`resolve/scope.rs`・`typeck/decls.rs`・`diag/codes.rs`・golden 5 件・`tests/desugar_export.rs` の `export_alias_range_groups`）、`verify.rs`・`formatter/mod.rs`（元を写す経路が無いこと）、`closed_range`・`parse_pattern_text`・`check_range_variable_kind`・`range_index_from_*`、Lean の `Convert.lean`・`Surface/Aliases.lean`・`CheckInput.lean` の別名の扱い、`desugar_export/exchange.rs` の `interval_definitions`・`eff_mode`・`atom_order.rs`。
2. 規約: 両差分の追加行に `unwrap`・`expect`・添字・`as`・`#[allow]` は無い（試験を除く）。作業の ID・義務の番号のコメントは無い（`R[0-9]{2}`・`J-R`・`O[0-9]{3}`・`u02`・`TODO-` の検索で 0 件）。新しい文言は `diag::codes` の E0520 の注記 `alias_argument`・`alias_extra` と説明にまとまり、生成 Skill（`skill/references/diagnostics.md`）も同じ差分で作り直されている。内部エラーの説明の文字列は規約の例外の範囲である。新しい `pub(crate)` の関数（`ScopeArgs::take_alias_argument`・`normalize_alias_argument`）には `///` がある。再帰は増えていない（群の分けはループ）。
3. 試験の関門: `export_alias_range_groups` の期待は入力から手で書いた値で、処理系の出力から作っていない。負の 2 形は注記まで golden で固定され、別の理由で通る否定ではない（`too-few` は不足、`too-many` は余りの注記）。欠けは軽-2。
4. 実行（mpgz690edgew、作業木 `~/src/benitoite-m014/rvd`。`r618` からの clone で HEAD `a6224b9f`、`target/debug` を `incremental`・`examples` を除いて写した。`desugar_export.rs` の末尾に、環境変数 `RVD_PROBE_DIR` の `.bnt` を全て検査して書き出す ignored の試験 `export_review_probes` を足した。`systemd-run --user --scope -q -p MemoryMax=24G -p MemorySwapMax=0`、`CARGO_BUILD_JOBS=4`）:
   - 探りの 36 入力を検査して書き出した。Rust の受理 27（うち 5 件は中-3 の panic で書き出せない。2 件は群を使わない対照で、Lean に掛けていない）、拒否 9（E0520 6、E0410 2、E0519 1。`p17b-call-flow-wrong` は閉じた群で具体化した効果を宣言と違う範囲で使う形で、展開した効果が正しく検査されることを確かめた）。
   - Rust が受理し書き出せた 20 件を `r618/formal/.lake/build/bin/surfaceCheck`（SHA-256 の先頭 `4c656b656a94877d`。R60.18 の取りまとめの検査と同じ実入口）に、既定と `--proof-steps 100000` で一件ずつ掛け、全て終了 0・`{"ok": true}`・`unknownBuiltins: []` だった。
   - 書き出した添字を読み、`p10-two-paths`（`/a`・`/b` の順）、`p03c-nested-swapped`（宣言順を入れ替えた外の別名）、`p03d`・`p03f`（入れ子）、`p05`・`p03e`（範囲変数の `rvar 0`）が宣言順どおりであることを確かめた。
   - 拒否の文を `benitoite check` で読んだ（中-2、軽-1、軽-2）。
   - fmt の端の形を整形した（情報-4）。
5. 走らせていないもの: 作業末の work、golden の全件、Lean のビルド（`r618` の既存の実入口を読むだけで使った）、全比較。

## 義務の対応表（群 D の行）

| 義務・条件 | 群 D の部分 | 満たした試験・golden・記録 | 判定 |
|---|---|---|---|
| O170（.17） | 確定した構文を fmt へ反映する | `testdata/fmt/` の 6 件（`refinement-single-line`・`refinement-multi-line`・`value-parameters`・`range-parameters`・`proof-steps`・`record-field-dependency`）の `.formatted` と冪等（`tests/golden/formatting.rs`）、lib の `new_syntax_forms_keep_the_ast`、`fmt --check` の終了 0（r60.17 第4節）、既存の check の golden の整形の性質 | 満たす |
| O170（.18） | 閉じた範囲の群を渡す別名の形を構文と整形に反映する | 構文は変えていない（群は既存の範囲引数の構文）。正 3・負 2 の golden（`types/alias-range-group-*`）と整形の性質 5 件、`export_alias_range_groups` | おおむね満たす。fmt の期待の出力が無い（軽-4） |
| detail 第7節 2 | 受理と拒否の変化は .18 の形だけで、Lean の実入口も受理する | .17: 構文解析・受理を変えていない（差分）。.18: r60.18 の取りまとめの検査（正 3 形）と、このレビューの探り 20 件 | 満たす。効果の行の形は中-3 のため未確認 |
| detail 第7節 7 | 新しい構文の全ての形が冪等に整形され検証を通る。.18 の正の形を Lean も受理し、F-CLOSE の入力に入っている | 冪等と検証は上の O170。Lean の受理は満たす。F-CLOSE の入力への登録（`exchange-manifest.json` など）は未実施で、.21・.23・K10 へ申し送り済み | 段末までに .21 の一覧で確定する必要がある |
| checks.md 第5節の .18 の行 | 表層の比較の入力に正・負の形を足す | r60.18 の申し送り（5 入力、負の 2 件の符号と位置） | 申し送りは済み。軽-2 の負の形と中-3 の 4 入力の追加を検討 |
| O122（群 D） | 群の取り込みの後の short | 記録なし | 欠け（軽-5） |

### 申し送りの所在

| 送り元 → 受け手 | 内容 | 記録 | 判定 |
|---|---|---|---|
| .17 → .22 | 06-03 の空白・字下げ・空の行・コメントの規則、`@proofSteps` の字面、02-03「処理の流れ」の工程 2 の篩の `{` | r60.17 第7節、r60/results.md の R60.17 の節 | ある |
| .17 → .21・.23・K10 | fmt の golden は診断の JSON を持たず、F-CONN の入力でもない | 記載なし | 不要（書くなら一文） |
| .18 → .23 | 新しい `.diag.json` 2 件の大きさと SHA-256 | r60.18 の「ゴールデン診断の差分」 | ある |
| .18 → .21・K10・F-CLOSE | 正負 5 入力、`group`・`name`、負の 2 件の符号と位置 | r60.18、r60/results.md | ある |
| .18 → .22 | 02-04・01-06（と 02-10）への群の分け方の記述 | 無い | 欠け（中-1） |
| .09 → .18 | 別名への endpoint の W0405 | r60.18 の本文だけ | 閉じの記録が欠け（軽-6） |

## 別機に残したもの

mpgz690edgew の `~/src/benitoite-m014/` に次を残した（他のディレクトリは変えていない）。

- `rvd/`（33 GB。`r618` からの clone、HEAD `a6224b9f`、`crates/benitoite/tests/desugar_export.rs` の末尾に探りの試験を追記。`target/` は `r618/target/debug` から写したもの。書き出しは `target/rvd-out6/`・`target/rvd-out-rvd-probes2/`・`target/rvd-out-q*/`、Lean の報告は `target/rvd-lean/`）。
- 探りの入力 `rvd-probes/`・`rvd-probes2/`〜`rvd-probes6/`・`rvd-fmt/`、試験の追記 `rvd-test.rs`、台本 `rvd-run.sh`・`rvd-run2.sh`、記録 `rvd-run.log`・`rvd-run2-*.log`・`rvd-build.log`・`rvd-copy.*` と各 `.status`。
- 不要になれば `rvd` から消してよい（`clean-build` の対象）。
