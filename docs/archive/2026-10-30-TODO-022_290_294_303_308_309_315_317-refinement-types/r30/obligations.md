# R30 の義務と申し送りの対応

2026-11-17。[detail.md](detail.md) の第3.5節・第3.6節を、再開1で detail.md が 100 KB を超えたため、このファイルへ分けた。内容は再開1の時点のものである。

## 1. 義務の対応（detail.md 第3.5節）

plan の義務の対応表で受け持ちに R30 を含む行は **15行**である（`sed -n '208,389p' plan.md | grep -c R30` が 15。O073・O074・O081・O082・O092・O093・O094・O096・O097・O113・O141・O164・O165・O166・O168）。各行の R30 の分だけを閉じる。全体の閉鎖は受け持つ全ての段が閉じたときである。取りまとめは起動の前に、各行の「状態と証拠」へ R30 の完了条件と保存先を追記し、独立レビューを受ける（plan「義務の対応表」の前文）。

| 義務 | R30 の分 | 受け持つ単位 | 完了の判定（R30） | 残る段 |
|---|---|---|---|---|
| O073 | 構築経路と範囲位置のある組込みの棚卸しを根拠付きで列挙し未確認を残さない | 本書第2節、.28 | 第2.1節の14行・第2.2節の14項目・第2.3節の6行の各行に、R30 の後の入口（関数名）と試験の完全名を書いた表 `r30/r30.28/inventory.md`。`builtin_range_positions` の項目数を数える試験 `builtins::table::tests::range_positioned_builtins_are_inventoried`（14項目の名前の一覧と一致） | — |
| O074 | IO 添字の拡大前推論型と一度の具体化（直接・明示拡大・関数値・無制約 Top・比較不能注釈） | .21 | runtime-cases I1〜I7 の行を `tests/scoped_calls/` の試験にした表（期待は Lean の `ScopedCallContracts.single_inputs` で読む）。起点付きの添字の行（I1 の `"data/a"` 版）を足す | R50 |
| O081 | 中核から OS/Http/Wasmtime への依存なし、除外 measure の拒否、実ビルドと未確認の区別 | .29 | `grep -rnE 'crate::(runtime\|external\|builtins\|cli\|vm\|bytecode\|refinterp)' src/types src/proof` が0行（`src/typeck` は `crate::builtins::table` の署名の表を読む既存の依存を除き、新しい依存の行が0）。範囲の表の番号を `u32` で持ち、`usize` へは `try_from`。32 ビットの実行は未確認と記録 | V10 |
| O082 | パターンの root と動的対象の cwd を分ける | .14・.18 | root と cwd が違う σ の試験（`scripts/` の下の入口を模した root、別の cwd）で、`"data/a"` の pattern は root から、`"data/a"` の対象は cwd から解く。旧 File の相対の起点（`working_directory`）を変えない試験 | R70（`run .`・scripts 下の CLI 照合）、D10 |
| O092 | secrets を明示一覧として導入 | .01・.02・.14・.17 | σ の `secrets: Option<Vec<PathPattern>>`、`{secrets}` の解析、未指定（None）と空一覧の区別、`{secrets}` の At の成功・未束縛（`SecretsUnbound`）、接尾辞（`{secrets}/x`）の拒否（DET-R10）。篩の成功を許可・分類の解除に使う経路が無いことを第2.3節に記す | R70（CLI の登録・空/非空の混在の拒否） |
| O093 | パターン・対象それぞれの字句制限 | .02 | `types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text`・`target_text_follows_lean_parse_target_input`（先頭 `./` と `.`、root 自身は受理、`..`・途中の `.`・空の要素・余分な末尾 `/` は拒否。行ごとに Lean の例 `L/AtPatternText.lean` の名前）。旧 File の受理を変えない試験 `builtins::funcs::file::tests` の既存の行が通る | R70 |
| O094 | At の `~` と旧 File の `~`、絶対の射影の互換 | .14・.18 | At の `~/notes` は σ の home から解く。旧 File の `~` の意味（今の実装）を変えない。At の成功値の `pathInValue` は解決済みの絶対パスを返し、元の文字列と同じとは約束しない試験 | D10・V10 |
| O096 | PathBases の発行と同じ σ・At・保持値・IO | .04・.05・.14・.17・.18 | 偽造不可（.22）、必要な基準の束縛（.17）、`work`・`tmp` の存在と起動側の管理（R30 は None。R70 が供給）、At の成功と File の6本・Http.sendIn が同じ絶対対象（.18・.19）。heap/stress の構成で照合（第6節） | R70 |
| O097 | ScopeError の At 用の公開構成子 | .09・.14 | 元・解決後の両入力と起点・失敗の種類、複数原子の列、保存値、Show の制限（D61）。旧6構成子の意味を保つ（旧 API は旧構成子だけを返す試験） | R60（文言・JSON） |
| O113 | 旧位置制限の拒否を新しい契約の期待へ | .21 | R10b.37 の対応表の残り（IO の節・保持値の行。`tests/scoped_calls/file_io.rs`・`http_io.rs` の unknownSource の期待、runtime-cases L1・R1）を直した表。未知の注釈・誤った拡大の拒否は保つ。test-audit で所有する境界を決める | R50 |
| O141 | 権限用途と対象所属（Rust: 同じ契約の型付け/標準本体を独立期待で確認） | .14・.18・.19・.21 | 同じ保持対象・要求・σ と拡大前の IO 添字を、独立の期待（Lean の定義で読んだ表）で確かめた試験の一覧 | R50・R60・V10 |
| O164 | 祖先の package.bnt 探索と root 上書き引数を追加しない | .04 | R30: root を入口から固定（`run_input` が入口のパスの親を一度解決）。祖先探索・上書きの引数を足さない（`git grep -n 'ancestor\|--root'` で新しい行0） | R70・D10・V10 |
| O165 | 異なる起点をまたぐ静的被覆を認めない | .01・.12 | `types::scope::expr::tests::covers_never_crosses_bases`（root と cwd、home と root の全組）と、型検査の試験 `typeck::scoped_calls_tests::different_bases_are_not_identified_even_when_equal`（σ で同じ実体に解決される root と cwd の範囲を、効果の被覆と PathIn の部分型で同一視しない） | R50・V10 |
| O166 | 旧 checkPath/checkPathIn を絶対形だけの純粋 API として残す | .15 | 旧 API の絶対形の成功、相対形の pattern のリテラルの静的な拒否、相対形の動的な入力の `ScopeError.InvalidTarget`、効果が純粋のまま。At の相対形の成功（.14） | R40・D10・V10 |
| O168 | パス・実行形・外部境界の否定の制限 | .02・.12・.14・.15・.22 | Rust の分の行（`..`・途中の dot・空要素・余分な末尾 `/`・一般の glob・`~user`・任意の変数の展開・不正な文字・起点差・分割被覆・secrets の接尾辞・PathBases と外部の値の偽造・未束縛の代用）を `r30/r30.28/denials.md` に、DET-R の番号と試験の完全名で並べる。secrets の混在・相対の CLI 登録・重複設定は R70 | R50・R60・R70・D10・V10 |

## 2. 申し送りの処分（detail.md 第3.6節）

| 申し送り | 出どころ | R30 の処分 | 単位 |
|---|---|---|---|
| J-R10a-5 の案 A（実行時に呼出し元の具体化を受け渡して閉じる表現） | [r10a/detail.md](../r10a/detail.md) | 作る。見込み 6〜12時間（r10a/detail.md の見込み） | .06〜.08 |
| R10a.31 の対応表「範囲パラメータを持つ利用者の関数を値として使う・名前だけのパイプ」（R10b・R30） | [r10a/r10a.31/correspondence.md](../r10a/r10a.31/correspondence.md) | 型付けは R10b.19 で済み。実行を R30 で確かめる | .06 |
| R10a.31 の対応表「範囲パラメータを持つ関数の本体に開いた範囲の列を持つ利用者の関数の参照が残るプログラムを閉じた範囲で呼んで実行する」 | 同 | 実行する（終了状態 3 を0に） | .06 |
| R10a の署名の未確定 #2・#3（`Term::TargetValue` の基準の表、`Pred::Member` の基準付きの範囲） | [r10a/signatures.md](../r10a/signatures.md) 第11節 | 起点を持たない形で閉じる（第3.3節）。R30.10 の値から項への変換は `TargetValue(target)` を作る | .10 |
| J-R10b-6 の案 A（`@external` の結果型の篩の実行時の検査と E0821 の撤去） | [r10b/detail.md](../r10b/detail.md) 第8節 | 作る | .26 |
| `Refinement.check` の δ、範囲の列の実行時の表現 | r10b/detail.md 第2.3節 | 作る | .06〜.08・.24・.25 |
| N-9（型引数を持つ単一対象の組込み） | r10b/detail.md 第2.5節 | 差は出ない。試験で型引数0を固定（第2.2節） | .28 |
| R10b.39 の対応表第3.1節「外部関数の結果に篩」 | [r10b/r10b.39/correspondence.md](../r10b/r10b.39/correspondence.md) | 閉じる（R50 へ途中の既知差としての通知を取り下げる） | .26 |
| R20 の閉じた評価を R30 が読める形にする | [r20/detail.md](../r20/detail.md) | `proof::closed::eval_pred_with`・`closed_true` を読む。`proof` を変えない | .10 |
| L70 #12（動的な pattern の解析、`Process.pathBases`・`checkPathInAt` の公開名、`Refinement.check` の δ を組込みと実行ごとの σ で同じに） | [l70/stage-results.md](../l70/stage-results.md) | 作る | .02・.05・.13・.14・.24 |
| L70 #13（`Scope.ScopeError.At` で準備の段に断った22入力） | 同 | 処理系の標準の宣言に At を置く（.09）。0件の確認は R50 の F-CONN | .09 |
| L70 #14（公開形の値 `Detail.publicTree` を処理系の値・Show・JSON と照合、旧 API の静的拒否は旧構成子、要求の At の診断の固定値 `unreachableTree`） | 同 | 値と Show は R30、JSON は R60。要求の At は公開しない（U02 Q1）ので `unreachableTree` は処理系に現れないことを .09 の試験で固定 | .09 |
| L70 #36（07-04 の範囲を R 段で反映） | 同 | R30 の分を反映 | .30 |
| L50 H04・H05（要求の二保持形と同じ端点を全位置の実応答へ。At→射影→Http.sendIn） | [l50/stage-results.md](../l50/stage-results.md) | 要求の At は公開しない（U02 Q1）ので、checkRequestIn→拡大→射影→sendIn の同じ要求の試験 | .19 |
| L50 H11（発行八欄と同じ Process.Environment の所属） | 同 | `Process.pathBases` の効果と、ハンドラが Environment の操作を全て扱っても pathBases の効果が残ること（S13 の案 A） | .05 |
| L50 H15（非 Top→Top→opaque の PathIn の受理と、要求なしの RequestIn の拒否） | 同 | 試験 | .21 |
| L50 H16（PathIn/path・RequestIn/endpoint、内容型の同じ分類） | 同 | `typeck/decls.rs` の `PATH_IN`→`Sort::Target(Path)`・`REQUEST_IN`→`Endpoint` を保ち、PathBases は sort を持たないことを試験で固定 | .05 |
| L50 H20（Detail 九欄から公開 shape へ。未解析の元入力を保持し、Show と保存値を分ける） | 同 | 作る | .09 |
| L50 H23（record/JSON/外部から PathBases を偽造する入力の拒否と、正規の発行→同じ σ の At） | 同 | 作る | .05・.14・.22 |
| L50 H29（File6本と sendIn の実 IO と At へ同じ固定 σ） | 同 | 作る | .18 |
| L50 O035・O048・O049 の R30 の分（保持 req・reqTarget・endpoint、widenPathIn/widenRequestIn の同じ保持値、checkRequestIn→requestInValue→Http.sendIn の同じ要求） | 同「33義務の段別の証拠と残る段」 | 試験 | .19・.20 |
| L50 O082・O092・O096・O165・O166・O168 の R30 の分 | 同 | 第3.5節の各行 | — |
| plan の段の表の R30 の完了条件「局所 heap/stress を次の依存前に閉じる」 | plan | 第6節 | — |

