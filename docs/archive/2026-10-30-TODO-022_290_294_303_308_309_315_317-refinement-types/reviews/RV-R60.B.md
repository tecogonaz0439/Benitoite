# RV-R60.B R60 の群 B（範囲と σ の診断）の独立レビュー

2026-11-27。対象は統合の枝 `m014/r60-int` の `71a6fec24183f41fa9c1667b340251ab49698f15` と、`3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`（R60 の詳細の了承の取り込み）からの差分である。単位は R60.09（W0405）、R60.10（W0406。設計者の答えによる追加を含む）、R60.11a（E0519 の人向けの文と公開の診断 JSON の `data`）、R60.12（E0519 の残りと At・外部の結果の文言）。取り込みの merge commit は `27dd0c986`（.09）、`626b23278`・`f20168e5c`（.10 と追加）、`b8b4b6fdf`（.11a）、`d678b638f`（.12）である。R60.11b（台本の読者）はまだ起動していない。計画の正は [r60/detail.md](../r60/detail.md)・[units.md](../r60/units.md)・[signatures.md](../r60/signatures.md)・[checks.md](../r60/checks.md)・[obligations.md](../r60/obligations.md)、各単位と集約の記録は [r60/results.md](../r60/results.md) である。レビューアは Claude（群のレビュー、J-R60-8）。リポジトリのコードは変えていない。

所見は重 0・中 2・軽 8・情報 7。受理と拒否の変化は、基準と HEAD の処理系を同じ入力で比べて確かめた（「確かめたこと」の 1）。

## 結論

- 受理と拒否: 変化を見つけていない。基準と HEAD の処理系に 1,228 本の `.bnt` を既定と `--deny-warnings` の両方で通し、終了状態か（符号・重さ・主位置）の列が違ったのは 12 本だった。10 本は W0405・W0406 の追加だけ（既定は終了状態が同じ、昇格は警告が誤りになり終了 2）で、全て群 B が新しく足した入力である。残る 2 本は群 A の許された変化（J-R60-2 の E0481、`@proofSteps(n)` の溢れの終了 3 → E0201）である。開始版にあった入力で W0405・W0406 が増えたものは 0 本である。
- 警告の扱い: W0405・W0406 は `Diagnostic` の重さが警告のまま段を進み（02-01「誤りが見つかったときの段の進め方」。名前解決の後も `is_error` だけで次の段を決める）、`--deny-warnings` の昇格は `pipeline` の既存の `deny_warning`（標準と依存の警告を除いた後）で行われる。型検査が診断の件数で「成功」を判定する区間（`consts.rs` 64〜102 行、`generate.rs` 339〜449 行の `valid`）は、本体の後の検査（`checked_args::check`）より前に閉じるので、新しい警告が定数の評価や区間解析の有効さを変えることはない。名前解決の W0405 は別の一覧（`resolved.diagnostics`）に入り、型検査の件数の判定に入らない。
- Lean との対応: W0405 の `mapped_only` は `IPPattern.MappedOnly`（`WF ∧ Canonical ∧ mappedBlock.Covers p`）と同じ意味である。`WF`・`Canonical` は `IpPattern` の構築子が保ち、残る `Covers` を解析済みの数値の区間（`IpPattern::covers` の族の一致と閉区間の包含）で判定する。文字列の接頭辞では判定していない（`::ffff:0:0:0/96` の試験が接頭辞の判定を捕まえる）。W0406 の起点の判定は `PathBasesDiffer`（`RangeExpr.base?`・`TargetInput.base?` と Rust の `base()` の腕が一致）、注記 `outside` は `outsideAllEnvs_based_iff` の右辺（同じ起点なら不一致、違う起点なら完全一致の pattern で要素の列と幹のどちらも他方の接尾辞でない）と同じ式で計算する。Rust の `parts.ends_with(stem)` は Lean の `s <:+ w` に、`stem.ends_with(parts)` は `w <:+ s` に当たる。
- 公開の JSON: `schemaVersion` と `--version=json` の `formats` は変えていない（J-R60-3 の案 B どおり）。`data` は E0519 だけが持ち、`DiagData::Scope(Box<ScopeData>)` で `Option<DiagData>` を一語に保つ。ただし `data` の値の形が signatures.md 第4節と違い、設計者の確認を経ていない（中-2）。
- 修正案（help）: W0406 の `explicit` を対象の側に当てると、誤りにならずに別のパスを指す（中-1、再現した）。W0405 の `ipv4`、E0519・E0459・E0460・E0520 の At への案内は、案内どおりに書き換えた入力が受理されることを確かめた。
- 義務: 群 B の行は R60 の部分をおおむね満たす。欠けは O117 の .11b の部分（未起動）、O141 の (2) の判定の記録、O122 の群 B の short（群の締めで行う）である（下の対応表）。

## 所見

### 中

**中-1 W0406 の修正案 `explicit` を対象の側に当てると、`{root}` が普通のディレクトリ名として読まれ、誤りにならずに別のパスを指す（再現した）**

- 場所: `crates/benitoite/src/diag/codes.rs` 1526 行（W0406 の `explicit`: ``write the intended base explicitly, such as `{root}/data/a` or `{cwd}/data/a` ``）。対象の解析は `crates/benitoite/src/types/scope/text.rs` 82〜107 行の `parse_path_target_text`（対象は絶対形・`~/`・`./`・裸の相対形だけを持ち、`{root}/…` は裸の相対形として `["{root}", "data", "a"]` になる。`Path::from_parts` は `{` を拒まない）。
- 問題: W0406 の主位置は対象で、ラベルは `different path base` なので、読み手は修正案を対象に当てやすい。対象を `{root}/data/in.txt` に書き換えると、E0460 にならずに受理され、対象は cwd からの `{root}/data/in.txt` という別のパスになる。同じ W0406（`the target from `{cwd}``）が出続けるので、利用者と LLM は修正が効かない理由を読み取れない。設計原則 3（直接編集する箇所を壊しにくくする）と、案内どおりに書き換えた入力が意図を表すことの観点で誤りである。
- 再現（mpgz690edgew、HEAD の処理系の `check`）:

  ```text
  bind original <- Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "data/in.txt")
  bind rootTarget <- Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "{root}/data/in.txt")
  bind cwdPattern <- Scope.checkPathInAt(bases: bases, pattern: "{cwd}/data/**", path: "data/in.txt")
  bind rootBoth <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: "{root}/data/in.txt")
  ```

  終了 0。`original`・`rootTarget`・`rootBoth` の三つに W0406（どれも `the pattern is resolved from `{root}` and the target from `{cwd}``）が出て、pattern の側を直した `cwdPattern` だけが警告なしになる。基準の処理系はどれにも診断を出さない（終了 0）。
- 修正案: 修正案の文を pattern の側の書き換えに限る。例: ``write the pattern with the base you intend, such as `{cwd}/data/**` to match targets relative to the working directory, or make the target absolute`` のように、対象には起点の名前を書けないことが分かる文にする。あわせて、対象の文字列が `{名前}` で始まる形（今は普通のディレクトリ名として受理される。基準からの振る舞い）を診断するかを docs/todo の候補として設計者に問う（受理を変えるので R60 では扱わない。情報 3）。golden に「pattern を直すと消える」形を一件足す。

**中-2 公開の診断 JSON の `data` の形が signatures.md 第4節と違い、設計者の確認を経ずに確定している（読めば確定）**

- 場所: `crates/benitoite/src/diag/render.rs` 1037〜1106 行（`append_json_data`・`append_json_ranges`）、`crates/benitoite/src/diag/data.rs` 30〜41 行、`crates/benitoite/src/typeck/text.rs` 165 行（`scope_index` が範囲の表示の字面を返す）・188 行（`scope_definition_key`）。計画は [signatures.md](../r60/signatures.md) 第4節（194〜202 行）。
- 問題: J-R60-3 の案 B で設計者が決めたのは「公開の診断 JSON に任意の欄 `data`」であり、欄の形は signatures.md 第4節の案（`"required": ["/data/in/**"]`、`budget` は一つのオブジェクト）だった。実装は次の点で違い、R60.11a の記録（第6節の 3〜6）が理由を書いて決めたが、取りまとめの受け入れの記録（[r60/results.md](../r60/results.md) の R60.11a の節）にも設計者の答えにも出てこない。
  1. `required`・`known` の要素が、範囲の表層の表示の字面（角括弧と引用符を含む `"[\"/data/a\"]"`、範囲変数は `"[R]"`、端点は `"[\"api.example.com\", 443]"`）である。読み手は JSON を読んだ後に表層の構文をもう一度解析する必要がある。`[R]` や端点の群は JSON として解析できないので、R60.11a が推す「`json.loads(要素)`」は範囲変数を含む入力で失敗する。
  2. `budget` が配列で、`analysis: "numbering"`・`resource: "events"` を足した。
  3. `role` に `effect`・`admission`、`source` に七つの値を決めた。
  4. 実装のメソッドの `definition` が内部の鍵（`%impl:1:0:project`。番号を含む）のまま公開の JSON に出る。
  
  確かめた出力（HEAD、`tests/desugar_export/range-sources/report-inputs/unknown-source.bnt`）: `"data": {"scope": {"role": "projection", "reason": "unknownSource", "definition": "sample", "surfacePreorder": 0, "required": ["[\"/data/a\"]"], "known": [null], "uncoveredAtom": null, "source": "noProvenance", "budget": null}}`。
  
  公開の形は、0.0.14 の公開の後は互換の対象になり（06-01 の版の規則）、ハーネスと同梱 Skill の読み手がこの形に依存する。名前の付いた欄の追加は同じ版でよいが、要素の書き方を後から構造に変えると版を上げることになる。
- 修正案: 次のどちらかを群 B の締めで設計者に問い、答えを signatures.md 第4節と .22 の 02-10「JSON の形式」に写す。(a) 今の形を採り、要素が範囲の表示の字面であること・`budget` が配列であること・`role`・`source` の値の集合・実装のメソッドの鍵の形を 02-10 に書く。(b) 範囲を構造で書く（検査報告の `contracts` の `scope` と同じ七種の `kind`。R60.14 が既に作った表し方）に改め、範囲変数は `{"kind": "variable", "name": "R"}` のように書く。(b) を推す。`contracts.atoms[].scope` と `data.scope.required[]` が同じ範囲を別の書き方で示すと、読み手が二つの解析器を持つことになるためである。どちらでも .11b の読者の移し替えの前に決める。

### 軽

**軽-1 範囲の決まらない形の `data.scope.reason` を `unknownSource` にしたので、Scope の規則の由来の未知と同じ値になる**

- 場所: `crates/benitoite/src/typeck/text.rs` 255〜285 行（`scope_undetermined_diagnostic` の `ScopeReason::UnknownSource`）。R60.12 の記録の第6節の 1。
- 問題（読めば確定する点）: `unknownSource` は Scope の必須の判定の理由（由来が分からず Top を選ぶ。Lean の受理の段の理由と同じ名前）であり、R60.12 は範囲パラメータの範囲を決められない型付けの失敗（Top で補わずに断る。Lean の受理の段に対応が無い）にも同じ値を付けた。区別は `role: admission` だけに残る。signatures.md 第5節の対応表は `rustReason` に `reason` だけを使うので、.21 が `E0519`・`unknownSource` を Lean の `unknownSource` と `same` に結ぶと、決まらない形を誤って覆う。開始版の主文の理由は `notCovered` だったので、値の変更でもある（承認済みの期待と比較の表にこの形の行が無いことは R60.12 が確かめた）。
- 修正案: 決まらない形に別の理由の値（例 `undeterminedRange`）を足すか、今の値を保つなら .21 の対応表の鍵を `role` と `reason` の組にし、`admission` の行を `noLeanCounterpart` にすることを .21 の依頼に書く。02-10（.22）に `role: admission` の `reason` の意味を書く。

**軽-2 E0519 の主文の末尾に理由の内部の名前（`(notCovered)`・`(unknownSource)` など）が残る**

- 場所: `crates/benitoite/src/diag/codes.rs` の E0519 の主文と `scope_check`・`scope_projection`・`scope_widen`・`*_undetermined`・`undetermined` の型板（末尾の `({reason})`）。
- 問題: detail.md 第7節の 5 が挙げる四語（`requiredUpperBound`・`knownUpperBound`・`surface preorder`・先頭の点）は 0 件で、完了条件は満たす。ただし TODO-315 の方針（人向けの注記を普通の語で書き、機械の値は JSON に残す）から見ると、キャメルケースの理由の名前が人向けの主文に残り、同じ意味の文（`reason_not_covered` など）が注記にも出る。R60.11a は 02-10 の決定と読者（`tests/desugar_export/at_entry.rs` と lib の試験）を理由に残し、.22 か設計者に回すとした（記録の第6節の 1）が、集約の results.md の「見てほしい点」に問いとして立っていない。
- 修正案: 群 B の締めの問いに入れる。主文から外すなら、主文の理由を読む読者（`at_entry.rs` と lib の試験）を `data.scope.reason` に移す作業を .11b に足す。

**軽-3 名前解決が型検査のモジュールを呼ぶ依存が増えた（段の依存の向き）**

- 場所: `crates/benitoite/src/resolve/scope.rs` 9 行（`use crate::typeck::scope_warnings;`）、`crates/benitoite/src/typeck/mod.rs` の `pub(crate) use scope::warnings as scope_warnings;`。
- 問題: 02-01「段と段の間のデータ」は段を順に並べ、後の段（型検査）が前の段（名前解決）の出力を読む形にしている。開始版で `resolve` から `typeck` への参照は試験（`resolve/tests.rs`）だけだった。今回、本番のコードで前の段が後の段のモジュールを呼ぶ（モジュールの相互依存）。呼ぶ関数（`mapped_host_elements`・`mapped_host_only`・`mapped_only`）は `types::scope` と `syntax::ast` だけに依存する純粋な判定で、型検査の状態を使わない。
- 修正案: 判定の三つの関数を、両方の段が既に依存する `types::scope`（例 `types/scope/warnings.rs`）へ移し、診断の組み立て（`mapped_host_warning`・`push_mapped_host_warning`）は `resolve` と `typeck` のそれぞれ、または `diag` の側に置く。設計書には書かれていない規則なので、直さないなら .22 で 02-01 か 02-04 に「範囲の警告の判定は段の間で共有する」旨を一文書く。

**軽-4 W0406 の設計者の答えが、計画の署名と義務の行に反映されていない**

- 場所: [signatures.md](../r60/signatures.md) 第1.3節（56 行「W0406 は、全ての有効な σ で不所属と示せる場合（`OutsideAllEnvs`）には出さず、既存の E0462 だけを出す」）、[obligations.md](../r60/obligations.md) の O098 の行（「全 σ の不所属だけ E0462」）。署名の関数名 `bases_differ(pattern: &RangeExpr, target: &TargetInput)` は、実装では非公開の `path_bases_differ` と、文字列を受け取る `path_base_difference(&str, &str)` になった（signatures.md 第3節）。
- 問題: 2026-11-27 の設計者の答え（起点が違い全 σ で不所属の組にも注記 `outside` で W0406 を出す。E0462 の拡大は docs/todo の TODO-373）は results.md にだけあり、段末に義務の行を判定するときに、署名と義務の行の文が実装と食い違う。関数名の変更は「型と関数の名前を変える必要が出たら取りまとめへ報告する」（signatures.md の冒頭）の対象だが、R60.10 の記録の「計画からのずれ」に無い。
- 修正案: signatures.md 第1.3節と O098 の行に設計者の答えの日付と TODO-373 を一文で足すか、段末の義務の判定で「答えにより変更」と明記する。関数名のずれを R60.10 の記録の第6節に一行足す。

**軽-5 群 B が足した試験のコメントに作業の ID が一つ入った**

- 場所: `crates/benitoite/src/typeck/scope/warnings_mapped_tests.rs` 251 行（「（D69 の範囲を広げない）」）。
- 問題: AGENTS.md「コメントと名前」は作業の ID を引かない。`D69` は改造の決定の番号で、detail.md 第3.4節の検索の形には入らない（RV-R60.A の軽-5 と同じ種類）。群 B のほかの追加・変更の行には作業の ID が無い（R60.10 の取り込みで `checked_args.rs` の `D62` を直したことも確かめた）。
- 修正案: 「設計書 02-10「警告の扱い」の範囲を広げない」など今の設計書の節で言い換える。.19 の検索の形に `D[0-9]{2}` を足す。

**軽-6 組み立ての後の注記の型板が見つからないとき、鍵の名前をそのまま文にする**

- 場所: `crates/benitoite/src/diag/mod.rs` 309〜317 行（`extra_text` の `.map_or(key, …)`）。`typeck/text.rs` の `scope_note`・`scope_definition_text` が使う。
- 問題: RV-R60.A の軽-3 と同じ形を、群 B が `diag` の層に新しく足した。鍵を書き誤ると `call_definition` のような内部の名前が E0519 の注記に出る。今は全ての鍵（`call_definition`・`success_source`・`required`・`required_widen`・`known`・`impl_method`）が表にあり、lib の試験が文を確かめるので出ない。
- 修正案: RV-R60.A の軽-3 の処置と同じ扱いにする（全ての鍵が表にあることを lib の試験で列挙して確かめる）。

**軽-7 集約の results.md の申し送りに、単位の記録にある受け手が一部載っていない**

- 場所: [r60/results.md](../r60/results.md) の R60.09・R60.10・R60.11a・R60.12 の節。
- 問題: 段末に申し送りを集めるとき、集約の節だけを読むと次が落ちる。
  1. R60.09 → .23・K10: 新しい `.diag.json` 7 件（r60.09 の記録の第6節）。集約の節は deny の 3 件が比較の corpus で除外されることだけを書く。
  2. R60.10 → V10: 実 CLI の入力と期待の候補（r60.10 の記録の第7節）。
  3. V10 の CHANGELOG・BREAKING_CHANGES の候補: 新しい警告 W0405・W0406、公開の診断 JSON の任意の欄 `data`、E0519 の主文と注記の文の変更、E0459・E0460・E0520・E0519 の At への案内。単位の記録にも集約にも V10 の候補として挙がっていない（R60.08 の溢れの診断は集約に CHANGELOG の候補として書かれている）。
  4. R60.09 → R60.18: 範囲パラメータを一つ持つ別名への endpoint の閉じた範囲で W0405 が出るかを、.18 の後に確かめる（集約の「見てほしい点」にはあるが、.18 の依頼に写す申し送りとしては書かれていない）。
- 修正案: 群 B の締めで、集約の各節の申し送りに上の四つを足す。

**軽-8 単位の順（.11a → .11b → .12）から外れて .12 を先に取り込み、HEAD の範囲の比較の台本が今の出力を読めない**

- 場所: [units.md](../r60/units.md) 第2節の群 B の並び、`formal/tests/test_range_sources.py` 217 行と `formal/tests/test_range_rejections.py` 275・276・333・338・341 行（注記の `reason: `・`knownUpperBound: `・`scope call: … surface preorder` を読む）。
- 問題（読めば確定する点）: R60.11a が注記から `reason: …` などを除いたので、HEAD の処理系に対してこれらの台本は失敗する（`report-expected.json` の E0519 の 4 件が `label: reason` で止まる）。R60.11a の記録は .11b がこれを直すとしている。計画の順では .11b が .12 の前にあり、.12 の取り込みでこの状態が続いた。work の検査はこれらの台本を走らせないので、検査の結果には現れない。集約の results.md に順の変更と、この間の状態の記録が無い。
- 修正案: .11b を群 B の締めの前に行い、.11b の局所の確認（checks.md 第4節）を通すまで、`check-formal.sh` や範囲の比較を含む F-LOCAL を HEAD で走らせないことを集約に一行書く。.11b の依頼に、R60.12 の `role: admission` の `unknownSource`（軽-1）が読者の数え方に入らないことを確かめる項目を足す。

### 情報

1. **受理と拒否の比較の結果**: 「確かめたこと」の 1 と下の表。群 B の警告が受理を変えず、`--deny-warnings` だけで拒否（終了 2、`status: checkError` は R60.09 の `cli_process` の試験が確かめる）に変わることを、開始版にあった全ての入力で確かめた。
2. **W0405 の動的な条件の「元指定」**: 同じ定数を二つの呼び出しの pattern に渡すと、呼び出しごとに一件になる（R60.09 の記録の第5節の 3。主位置は呼び出しの引数、定数の宣言は補助の位置）。D69 の「元指定に一度」を呼び出しの引数と読んだ選択であり、範囲の角括弧（要素ごとに一件、型の展開での重複は除く）と揃っている。.22 で 02-10「警告の扱い」に書くとよい。
3. **At の対象に `{名前}` で始まる文字列を書ける（基準からの振る舞い）**: 中-1 の再現のとおり、`"{root}/data/in.txt"` は対象として誤りにならず、cwd からの `{root}` というディレクトリ名として読まれる。pattern では起点の名前になるので、同じ字面が pattern と対象で別の意味になる。Lean の `parseTargetInput` が同じ字面をどう読むかは確かめていない。受理を変えるので R60 の外であり、docs/todo の候補として設計者に問う。
4. **標準ライブラリでの抑制**: 依存の中の抑制は golden `packages/mapped-host-dependency` が確かめる。標準ライブラリには射影形だけの pattern が無いので、W0405・W0406 に固有の試験は無く、既存の `pipeline::append_stage`（主な位置が `SourceKind::Prelude` のソースにある警告を除く。標準のモジュールは全て Prelude の種類で読まれる）の試験に依る。受け入れてよい。
5. **DET-R22（O168）の証拠**: `ScopeError.At` の Show の照合（R60.12 の記録の第3.1節）は、既存の lib `builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree` と統合 `runtime_builtins::scope_at_show_preserves_quotes_bounds_and_secrets_summary` に依り、golden は無い。obligations.md の O168 の「証拠の保存先 golden」とは違うが、文言を変えていない照合なので受け入れてよい。
6. **群 B の short（O122）**: 群 B は名前解決と本体の後の検査に処理を足した（範囲の角括弧ごとの host の解析、At の呼び出しごとの判定）。checks.md 第1節のとおり、.11b の後の群 B の締めで short を置く。
7. **R60.12 の注記の重なり**: 由来の未知の主文（`… cannot be determined here, so Top (all targets) is used …`）と注記 `reason_unknown_source`（`the scope of this value is not known here, so this call selects Top (all targets)`）が同じ事柄を二度述べる。R60.12 が申し送りの 3 で認めており、文言の改善であって誤りではない。

## 確かめたこと

1. **受理と拒否の比較**: mpgz690edgew の `~/src/benitoite-m014/` に作業木 `rvb`（HEAD、`r612` の `target/` を写した）を作り、`cargo build -p benitoite --bin benitoite`（debug、`MemoryMax=24G`、`CARGO_BUILD_JOBS=4`、56 秒）でビルドした。基準の処理系は `r60c-base`（`3c0d927c6` の作業木）の debug のバイナリを写して使い、`--version=json` の `build.commit` が `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c` であることを確かめた。HEAD の `crates/benitoite/{tests,testdata,examples}` の全ての `.bnt`（1,228 本）を、両方の処理系の `check --diagnostics=json` に既定と `--deny-warnings` で通し、終了状態と（符号・重さ・主位置のファイルとバイト位置）の列を比べた（台本 `rvb-work/sweep.py`・`classify.py`、結果 `rvb-work/sweep.json` 134,833 バイト、SHA-256 `80c5c65ce062555363797296a3ceec203f13dfd84d528e411539eda9c1578270`）。
2. **案内を当てた入力**（`rvb-work/probes/`）: W0405 の `ipv4` を当てた `Http.Connect["192.0.2.1", 443]`・`Http.RequestIn["192.0.2.0/24", 443]`・`Scope.checkHost(pattern: "192.0.2.1")` は警告も誤りも無い。正規でない字面（`::ffff:c000:201`・大文字の `::FFFF:…`・host bits の残る `::ffff:0:0/95`）は E0459 になり、W0405 を重ねない。`Scope.checkEndpoint` のポートの不良（E0461）と W0405 は独立に出る。W0406 は中-1 のとおり。ラムダの中の At は一件だけ出る。起点の木（`data/**` と `~`）・`{home}/a` と `.`・接尾辞の関係のある完全一致（`{root}/a/b` と `b`）は注記 `bases`、関係の無い完全一致（`{root}/a/b` と `c`）は注記 `outside` で、Lean の `outsideAllEnvs_based_iff` と同じ分け方だった。R60.12 の探りの入力 20 本を HEAD で検査し、At に書き換えた 3 本（`at_fixed_*`）が診断なしで受理されることを確かめた。
3. **コードの読み**: 群 B の五つの取り込みの Rust の差分（`diag/codes.rs`・`diag/data.rs`・`diag/mod.rs`・`diag/render.rs`、`resolve/scope.rs`、`typeck/scope/warnings.rs`・`warnings_mapped_tests.rs`・`checked_args.rs`・`scoped_calls.rs`・`solve.rs`・`calls.rs`・`text.rs`、試験）を全て読んだ。W0405 の判定は名前解決の正規化（`closed_range`）と同じ `parse_pattern_text(Kind::Host, …)`、動的な条件は実行時の入口と同じ `HostPattern::parse` で読む。W0406 は `check_at_path` が `Ok` を返した直接の `Scope.checkPathInAt` だけで判定するので、形式不良（E0459・E0460）と絶対形どうしの不所属（E0462）には重ならない。`origin_labels` の `CheckedArgsState.origins` は記憶だけで予算を使わない。
4. **Lean の定義**: `formal/Benitoite/Release/Refinement/MappedHostPatterns.lean`（`mappedBlock`・`IPPattern.MappedOnly`・`HostPattern.MappedOnly`・`RangeExpr.MappedHostOnly`・例）と `PathBaseDifference.lean`（`PathBasesDiffer`・`OutsideAllEnvs`・`outsideAllEnvs_based_iff`・`tree_not_outside`・例）、`PathResolution.lean` の `RangeExpr.base?`・`TargetInput.base?` を読み、Rust の関数と腕ごとに対応させた（結論の 3 つ目）。
5. **`data` の欄**: `data.rs` の型、`render.rs` の描画（`data` は `notes`・`helps` の後、`trace` の前。欄は常に全て書き、値の無い欄は `null`）、`Diagnostic.data` を持つ構造体のリテラルの追随（`external/check.rs`・`modules/mod.rs`・`resolve/collect.rs`・`runtime/report.rs`・`diag/render/tests.rs` に `data: None`）を読んだ。HEAD の出力で E0519 の三つの形（射影の由来の未知、決まらない関数の値、決まらない呼び出し）の `data` を確かめた。R60.11a の lib の試験 `scope_data_matches_the_start_version_fields`（27 入力）と新旧の CLI の比較（`compare.json`、E0519 は新旧とも 29 件、値の不一致 0）が、開始版の注記と `data` の値の一致を確かめている。人向けの文（E0519 の表の全ての型板と `typeck/text.rs` の定数）に `requiredUpperBound`・`knownUpperBound`・`uncoveredAtom`・`surface preorder` は無い。
6. **実装の規約**: 群 B の非試験の追加行に `unwrap`・`expect`・`panic!`・`todo!`・`#[allow]`・数値の `as`・添字は無い（`scope_definition_text` の `rsplit(':').next().unwrap_or(rest)` は `unwrap_or` で、禁止の対象外）。再帰で辿る処理は足していない（`push_mapped_host_warning` は一覧の線形の走査）。英語の文は `diag/codes.rs` の表と `typeck/text.rs`・`warnings.rs` の `path_base_text` の定数にあり、処理を書く関数に直に書いた文は無い。新しい公開の関数と型は `///` を持つ（`ScopeBudget` と `PathBaseDifference` の一部の欄は持たない）。作業の ID は軽-5 の一つ。
7. **符号の衝突**: W0405・W0406 は開始版の `diag/codes.rs` と `RETIRED` に無い（R60.09・.10 の記録と `diag::render::acceptance_tests::diagnostic_table_preserves_ids_keys_and_literal_braces`）。

### 比較の結果

| 入力 | 既定（基準 → HEAD） | `--deny-warnings`（基準 → HEAD） | 分類 |
|---|---|---|---|
| `testdata/warnings/w0405-effect`・`-type`・`-dynamic` と各 `-denied`（6 本） | 終了 0 → 0、W0405 が一件増える | 終了 0 → 2（W0405 が誤り） | 群 B の新しい入力。許された変化 |
| `testdata/warnings/w0406-path-bases`・`-denied`（2 本） | 終了 0 → 0、W0406 が三件増える | 終了 0 → 2 | 同上 |
| `testdata/packages/mapped-host-dependency/main.bnt` | 終了 0 → 0、W0405 が入口の一件だけ増える（依存の三件は示さない） | 終了 0 → 2 | 同上（依存の抑制） |
| `testdata/packages/mapped-host-dependency/deps/hostkit/Hosts.bnt`（依存のファイルを入口として直に検査） | 終了 2 → 2（main が無い）、W0405 が三件増える | 同じ | 同上 |
| `testdata/types/refinement-e0481-coefficient-representation` | E0475 → E0481（件数・位置は同じ） | 同じ | 群 A の J-R60-2 |
| `testdata/syntax/refinement-syntax-r6-proof-steps-too-large-rejected` | 終了 3 → E0201 ×2（終了 2） | 同じ | 群 A の R60.08 の (6) |

ほかの 1,216 本は、既定・昇格の両方で終了状態と（符号・重さ・主位置）の列が同じだった。

## 義務の対応表（群 B の行）

| 義務 | R60 の部分（群 B） | 満たした試験・golden・記録 | 欠け・残り |
|---|---|---|---|
| O097 | `ScopeError.At` の文言と JSON の照合、公開の構成子の網羅（L50-H21） | R60.12 の記録の第3.1〜3.3節（Show と `Detail.publicTree` の九欄の表、JSON にする経路が無いことの根拠、`check_public.py`・`check_public.json` の 20 型・52 構成子の照合）。lib `public_tree_follows_lean_detail_public_tree`、統合 `runtime_builtins::scope_at_show_preserves_quotes_bounds_and_secrets_summary` | Show の字面と J-R30-4 の案 A の例の食い違いは、公開の観測として変えずに .22 へ申し送った（受け入れてよい） |
| O098 | 起点差の警告の検出（直接の At のリテラル・定数の単一）、除外、全 σ の不所属の扱い | golden `warnings/w0406-path-bases`・`-denied`・`-not-shown`・`-bad-pattern`・`-bad-target`・`-outside`。lib `path_base_tests` の 2 件（Lean の三例、除外、接尾辞の境界）。本レビューの探り（情報の 2） | 「全 σ の不所属だけ E0462」は設計者の答えで「注記 `outside` の W0406、E0462 の拡大は TODO-373」に変わった。署名と義務の行の文が古い（軽-4）。修正案は中-1 |
| O099 | W0405 の解析・位置・通常と昇格・JSON・同じ元指定に一度・標準と依存の抑制・符号の衝突 | golden `warnings/w0405-*` 6 件、`packages/mapped-host-dependency`。統合 `cli_process::mapped_host_warning_is_reported_once_and_denied_only_on_request`（単一の報告と JSON Lines）。lib `typeck::scope::warnings::mapped_tests` 6 件（Lean の例、数値の例、三条件、元指定ごとに一件）。符号の衝突は R60.09 の記録の第1.1節 | 標準の抑制は既存の仕組みに依る（情報 4）。範囲パラメータを一つ持つ別名の endpoint は .18 の後（軽-7 の 4）。V10 の部分は残る |
| O110 | `run .` でも起点名が違うリテラルの組に警告する | 統合 `cli_process::path_base_warning_remains_when_run_observes_the_same_base`（`run .` と `run ..`） | — |
| O117 | E0519 の人向けの内部語・句の引用・先頭の点を直し、機械向けの値を保つ | lib `scope_data_matches_the_start_version_fields`（27 入力）と `assert_plain_scope_text`、R60.11a の `compare.json`（1,212 本、E0519 29 件の値の不一致 0） | .11b（台本の読者 3 か所と範囲の比較の局所の確認、checks.md 第4節）が未起動（軽-8）。主文の理由の名前（軽-2）と `data` の形（中-2）は締めの問い。D10 の部分は残る |
| O141 | (2) E0519・W0406・E0462 の文と `data` が同じ要求・保持対象を示す | E0519 の文と `data` の一致は O117 の試験が確かめる。W0406 と E0462 は `data` を持たず、文の pattern と対象は主位置と補助の位置で示す | 群 B の単位の記録に O141 の (2) の判定（独立の期待の出どころ: Lean の `PathBasesDiffer`・`IPPattern.MappedOnly`・`Detail.publicTree` の例との照合）を名指しした節が無い。段末の義務の判定で、O098・O099・O097 の行の証拠を (2) の証拠として引くことを明記する |
| O167 | DET-L30（W0405）の拒否と受理の対照 | golden `warnings/w0405-*`（既定の受理と `-denied` の拒否の組） | — |
| O168 | DET-R16（W0405 は通常受理、`--deny-warnings` だけ不合格）と DET-R22 の文言・JSON | DET-R16: golden `warnings/w0405-*-denied`、統合 `cli_process` の試験。DET-R22: O097 の行と同じ | DET-R22 は golden でなく lib と統合の試験（情報 5）。DET-R16 の呼び名を V10 の入力表で正すこと（detail.md 第2節）は V10。R70・D10 の部分は残る |
| O122 | 群 B の取り込みの後の short | — | 群 B の締めで行う（情報 6） |

### 単位の完了条件の未達の判断

| 単位 | 未達・ずれ | 判断 |
|---|---|---|
| R60.09 | 範囲パラメータを一つ持つ別名への endpoint の範囲を試験に入れていない | 受け入れてよい（開始版で E0410 になる形で、.18 の対象）。.18 の依頼に写す（軽-7 の 4） |
| R60.10 | signatures.md の「全 σ の不所属は E0462 だけ」から外れた | 設計者の答えによる変更であり受け入れてよい。文書の追随は軽-4 |
| R60.11a | signatures.md 第4節の `data` の形からのずれ、主文の理由の名前を残した | 中-2・軽-2 を群 B の締めで設計者に問う |
| R60.12 | 範囲の決まらない形の `reason` を `notCovered` から `unknownSource` に変えた | 承認済みの期待と比較の表に該当の行が無く、受理も変わらないので受け入れてよい。.21 の鍵の扱いは軽-1 |

## 作業の外側の時間

約 17 分（07:12〜07:29 JST。計画と記録の読み、差分と Lean の読み、mpgz690edgew での作業木の用意・ビルド（56 秒）・比較（1,228 本×4 回の実行）・探り、本書の作成を含む）。

## 別機に残したもの

mpgz690edgew の `~/src/benitoite-m014/` の下に、作業木 `rvb`（HEAD `71a6fec24` の detached、`r612` から写した `target/` を含む。`repo` の worktree の登録も残る）と `rvb-work/`（`bin/base`・`bin/head` の二つの処理系、`build.log`、台本 `sweep.py`・`classify.py`、結果 `sweep.json`・`sweep.log`・`sweep.{start,end,status}`、探りの入力 `probes/` の 5 本）。ほかのディレクトリは変えていない（`r60c-base` の処理系は読んで写しただけ）。回収の後に消してよい。
