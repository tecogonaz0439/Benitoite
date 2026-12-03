# R40 の義務と申し送りの対応

2026-11-18。[detail.md](detail.md) の第3.5節・第3.6節の本体である。再開2で、O119・O130 の String の分を J-R40-18 に従う形にし、申し送り14 に群 X を足した。再開1で、RV-R40-plan の所見11 に従い完了の証拠を分け（O124・O125・O129・O137 の三区分、O130〜O134 の J-R40-2 案 B の延期、O119 の手書きの経路）、先行の単位の結果と新しい単位を反映した。各行の R40 の分だけを閉じる。全体の閉鎖は受け持つ全ての段が閉じたときに判定する（plan「義務の対応表」の冒頭）。取りまとめは R40 の起動前に、この表の「完了の判定（R40）」と「証拠の保存先」を plan の各行の「状態と証拠」へ追記し、独立レビューを受ける（共通依頼文「検査・測定・結果」）。再開3（RV-R40-plan-3 の処置）で、O080 の Lean の単位と証拠のパスを分割後の完全な ID にし、申し送り1 の R40.03 の取り込みの時期と申し送り14 の群 X の範囲を改めた。RV-R40.A の処置で、58行に R40 の差の登録先（denials.md）を足した。J-R40-22（設計者の決定）で、O142・O143 の受け持ちと完了の判定に R40-L.13b〜.13d と R40.38〜.40 を足した。

## 1. 義務の対応

plan の義務の対応表（`plan.md` の208〜389行目）で、行のどこかの欄に R40 を含む行は **22行**である（`sed -n '208,389p' plan.md | grep '^| O' | grep -c R40` が 22）。O067・O080・O119・O124・O125・O126・O127・O128・O129・O130・O131・O132・O133・O134・O135・O137・O140・O142・O143・O144・O166・O167。全て「受け持つ段・作業」の欄に R40 を含み、状態の欄だけに R40 を含む行は無い。

| 義務 | R40 の分 | 受け持つ単位 | 完了の判定（R40） | 証拠の保存先 | 残る段 |
|---|---|---|---|---|---|
| O067 | tools/derive と Json.Codec の全読者表（欄と record 全体の decode、inventory・hash・manifest・管理領域・生成と縮小） | .06b〜.06d・.20〜.24・.27 | [inventory.md](inventory.md) 第4節の36読者の各行に、R40 の後の入口と試験の完全名（`declarations::inventory_writes_refined_signatures`・`inventory_reads_refined_fields_and_aliases`、`test_derive.py` の新しい行、`l21_json::refined_record_decode_checks_in_order` 等）を書いた `r40.27/inventory-final.md`。`test_derive.py` の全件と例の三コマンドの成功。標準の宣言に篩を置いた後も在庫の既存の試験が通ること（R40.03 の work で落ちた4件） | `r40/r40.06b/`・`r40.27/`・`r40.24/results.md` | なし（R40 だけ） |
| O080 | Checked の元データ・element の保持、NonEmpty の意味と名目・表示の差、map 本体の検査、旧 Range Error の保持 | .01a・.01b・.12・.14・.08、Lean .01a1〜.02b2 | Checked* の宣言形の試験（`range_checked_records_match_lean_predicates`）、射影の表の試験、detail.md 第3.7節の Checked* と NonEmptyList の対応表の全行に「型で保証」か「実行の試験」の完全名（element と添字の一致、元の List の要素・順序・共有は実行の試験）。旧の `RangeError`・`LengthError`・`IndexError` の値と Show が既存の試験で変わらないこと。Lean 側は R40-L.01c・.02b2 の `#guard` | `r40/r40.01b/`・`r40.12/`・`r40.14/results.md`、`r40/r40-l.01c/`・`r40-l.02b2/results.md` | D10（名目・表示の差の案内） |
| O119 | 空・生成不能・縮小後の篩の維持・試行の上限、関係のある record の全体の再検査 | .05a・.05b・.06d・.22・.23・.25 | (1) 空の区間・満たせない長さが構築時の `Result.Error` になり 0 件の成功にならない（`bounded_generators_meet_their_refinements`）。(2) 生成した全ての値の篩を型付けで示す（R40.05a の型検査、捨てる繰り返しなし）。(3) 縮小の候補が篩を満たし、落ちた候補は Skip として `shrinkWork` に数えられ `maxShrinkWork` で止まる（`refine_shrinker_skips_failing_candidates`・`bounded_shrinkers_keep_refinements`）。(4) 自動化できない関係は derive が断り、手書きの経路では全体の条件を通った候補だけが結果になる（`handwritten_whole_condition_generator_rechecks`）。(5) 有限基底の無い篩付きの再帰の容器を生成の前に断る（R40.06d）。`size = 0` でも長さの下限の個数を作る（R40.22）。(6) String の文字数の篩の生成は J-R40-18 に従い、案 B なら O119 の String の分を未完として残す | `r40/r40.05b/`・`r40.06d/`・`r40.23/results.md` | なし |
| O124 | 整数の全幅と符号の、標準本体の型付け | .29（確認） | 三つに分けて記す。(a) 今回変更しない契約: 幅ごとの標準のモジュール（Integer8〜UnsignedInteger64）の署名と本体。(b) 継承する証拠と再実行する領域別の試験: `refinement_domains::o124_integer_widths_and_signs` を段の work で再実行し成功を写す。(c) 全標準本体の回帰の検査: 共通の指示9の四件。(c) だけを契約維持の証拠にしない | `r40/results.md` | R50・V10 |
| O125 | Byte の値域の、標準本体の型付け | .29（確認） | (a) 変更しない契約: `Byte.bnt` と Bytes の Byte の要素の契約（J-R40-2 案 A なら .31 の Bytes の長さの行は別に記す）。(b) `refinement_domains::o125_byte_value_range` の再実行。(c) 四件の回帰 | `r40/results.md` | R50・V10 |
| O126 | Character の値域 | .18 | `String.charactersIn` の本体の試験（`characters_in_follows_lean_run`）が scalar 値の範囲で比べる | `r40/r40.18/results.md` | R50・V10 |
| O127 | String の文字範囲 | .18 | `charactersIn` の宣言・δ・結果の篩と篩の中の写しが Lean の `API.characters`・`charactersInPredicate` と一致。任意の正規表現・前方一致を判定へ足さない（`String.startsWith` 等は通常の署名のまま） | `r40/r40.18/results.md` | R50・V10 |
| O128 | Float・Float32 の所属・分類・比較 | .17 | 分類11関数の本体の試験（±0・±∞・NaN）と結果の篩の試験。一般の算術を実数の線形理論へ写さない（Float の算術の署名を変えない） | `r40/r40.17/results.md` | R50・V10 |
| O129 | Decimal の値域・比較・正常結果 | .29（確認） | (a) 変更しない契約: Decimal の標準の本体。(b) `refinement_domains::o129_decimal_range_and_comparison` の再実行。(c) 四件の回帰 | `r40/results.md` | R50・V10 |
| O130 | String の長さ（byteLength・characterCount の区別） | .31（J-R40-2 案 A）、.05a・.22 | 案 A: 二つの関数の結果と measure の等号の行（R40-L.04x2 の四条件の後）。案 B: 処理系も通常のまま。D34 の契約の提供は延期し、延期する契約（`String.byteLength`・`characterCount` の結果の等号）・未完の義務（O130 の R40 の分）・後で行う作業（docs/todo に登録する Lean の行と処理系の署名）を results.md に書く。Property の文字数の生成は J-R40-18 に従う。案 A なら `fromCharacters` の変換の関係（R40-L.12a・.12b・R40.37）の後に `characterCount` の篩の生成を置き、案 B なら `characterCount` の篩を持つ欄を `derive.unsupported_refinement` で断り、延期する作業（`fromCharacters` の行と生成）を results.md に書いて docs/todo に回す。どちらでも `byteLength` の篩は断る（`test_derive.py` の行） | `r40/r40.31/`・`r40.37/`・`r40.22/results.md` | R50・V10（案 B なら延期した作業） |
| O131 | List の長さ（構築・map・reverse・append・filter） | .01b（`length`）・.07・.08・.30 | head・tail・append・map・filter・length の精密な署名の表の試験と受理・拒否の行。案 A なら reverse・prepend・concatenate・isEmpty の行。案 B なら O130 と同じく延期を記す | `r40/r40.07/`・`r40.08/`・`r40.30/results.md` | R50・V10 |
| O132 | Bytes の長さ | .31（案 A） | 案 A: fromList・toList・length の行。案 B: O130 と同じく延期を記す | `r40/r40.31/results.md` | R50・V10 |
| O133 | Map の大きさ、値の共変・鍵の不変 | .09・.10・.32 | toList・fromList・map・filter の精密な署名と受理・拒否の行。checks.md 第10節の P3 の行7・8（鍵の不変・値の共変）。案 A なら size・set・remove・keys・values、案 B なら延期を記す | `r40/r40.09/`・`r40.10/results.md` | R50・V10 |
| O134 | Set の大きさと不変位置 | .09・.10・.33 | 同上（Set。P3 の行9） | 同上 | R50・V10 |
| O135 | 不変な record の欄と全体条件（構築・decode の欄と全体条件の検査） | .01a・.01b・.04・.06c・.21・.25 | Checked* の欄の依存の構築の試験、Codec の後処理の代表（三条件）の6行（全体だけの失敗の経路 `[]` を含む）、生成した後処理の独立の期待の試験、在庫が欄と全体の篩を読む試験 | `r40/r40.01b/`・`r40.04/`・`r40.21/results.md` | R50・V10 |
| O137 | 算術から得る契約の、標準本体の型付け | .29（確認） | (a) 変更しない契約: 算術の署名と標準の算術の本体（Range の検査の本体は比較だけを使う）。(b) `refinement_domains::o137_arithmetic_contracts` の再実行。(c) 四件の回帰 | `r40/results.md` | R50・V10 |
| O140 | 高階関数の契約（callback・結果中・List 内の関数） | .08・.10 | `List.map`・`filter`、`Map.map`・`filter`、`Set.map`・`filter` の callback の順・回数・効果・失敗の実行の試験と、引数の篩を持つ callback を渡す逆変の探りの受理・拒否の行 | `r40/r40.08/`・`r40.10/results.md` | R50・V10 |
| O142 | 非空リストを実際に使えること | .06a（済み）・.14・.15・.30・.38〜.40、Lean .02a・.02b・.13b〜.13d | 実際に受理される非空の取り方の行（`NonEmptyList.fromList` の `Ok` の値、精密な `List.append` の結果、引数の篩で受けた値、J-R40-5 案 A ならリテラル、J-R40-2 案 A なら `prepend`）と、空かもしれない List の拒否。`NonEmptyList.fromList` の `Ok` の値を渡す行は R40-L.13b・R40.38 の後に完了とする（J-R40-22）。外側の変数の非空を `match` の腕で使う形の拒否を残す（Lean も断る。J-R40-12） | `r40/r40.14/`・`r40.15/results.md`、`r40/r40-l.02b2/` | R50・V10 |
| O143 | 同じ長さに対する添字を実際に使えること | .12・.15・.38〜.40、Lean .01c・.13b〜.13d | `Range.getFrom` の受理と違う長さの拒否、`List.at` の受理と確かめない呼び出しの拒否。検査済みの値の本来の使い方（`Range.getFrom(checked: c, ys: Range.indexValues(c))` の直接の形と局所束縛の形、`Range.lengthValues(c)` を長さの篩付きの引数へ渡す形）の受理は、R40-L.13b〜.13d の実入口の `#guard` と R40.38〜.40・R40.12 の同じ入力の行がそろったときに完了とする（J-R40-22。R40-L.01c の拒否の `#guard` を受理へ置き換えた記録を含む） | `r40/r40.12/`・`r40.15/`・`r40.40/results.md`、`r40/r40-l.13d/results.md` | R50・V10 |
| O144 | 論理・組込み measure・対象所属と除外境界 | .17〜.19、J-R40-13 案 A なら .13 | 判定14関数の篩の中の写しがリテラルの引数のときだけ述語になる。利用者の measure・一般の未解釈関数を足さない（`Option.isNone` を利用者に開かない。R40.02 の拒否の行）。R11 は J-R40-13 案 A なら R40-L.08a の9名の表と同じ行の集合、案 B なら `Range.minimum(c)` の拒否を残し延期を記す | `r40/r40.13/`・`r40.17/`〜`r40.19/results.md` | R50・V10 |
| O166 | 旧 checkPath・checkPathIn を絶対形だけの純粋 API として残す | .19 | `Scope.bnt` に `pathMatches`・`hostMatches` を足した後も、R30.15 の旧 API の試験（`typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound` ほか、[r30/r30.28/denials.md](../r30/r30.28/denials.md) の DET-R13 の行の完全名）が通る。`pathMatches` は旧 API の代わりにならない（所属の判定だけで保持値を作らない） | `r40/r40.19/results.md` | D10・V10 |
| O167 | 篩・推論・構文の否定の制限を拒否例と対照の受理例で閉じる | .02・.07〜.15・.22・.27 | R40 が受け持つ DET-L の行の拒否例と受理の対照: DET-L21（旧 Range の失敗の保持、.12）、DET-L26（単純区間・長さ・非空の生成縮小だけ、関係は断る、.22）、DET-L15（文字列の長さから所属を導かない。`pathMatches` は所属の判定であり長さから導かない、.19）、DET-L12（Map の鍵・Set の要素の不変、.10）、利用者の measure・一般の未解釈関数の拒否（.02 の `Option.isNone` の行）。行と完全名の表を `r40.27/inventory-final.md` に置く | `r40/r40.27/` | R60・V10 |

## 2. 申し送りの対応

前段の記録で R40 を名指しする申し送りは **17項目**である。

| # | 出どころ | 内容 | 受け持つ単位 | 閉じる条件 |
|---:|---|---|---|---|
| 1 | L40 段末「後段への実署名と申し送り」R40 の一行目、[l40/e/results.md](../l40/e/results.md) 再開6 | 精密 tel の17行、十一 core 定義と八純粋署名、`StandardMapReplaceValues` の署名・δ・応答・`delta_aligned`。非公開の `@builtin` 宣言の読込みと利用者からの名前呼び出しの禁止を最初に確認 | .03（済み、取り込みは R40.06b と R40.35a〜.35c の全ての取り込みの後）・.02（head・tail の表）・.07〜.10・.14 | 17行の全てに処理系の宣言か組込みの表の試験の完全名。`Map.replaceValues` は R40.03 の試験（利用者の呼び出しが E0330）。`NonEmptyList.tail` の宣言表は R40-L.02a |
| 2 | 同 二行目 | 欄の等号の検査（FieldLink・fieldFacts・LinksValid・FactsWF、plain/guarded）の8条件 | .11 | 8条件の表の全行に試験の完全名 |
| 3 | 同 三行目、L40 の設計者の見直しの対象「core の正常関係」 | head/tail による mapFrom・filterFrom と Map.map の内部補助の callback の順・回数・効果・失敗・結果値の実行検査。tail の部分列の生成を含む性能と確保の回数の測定、退行の報告。篩付きの List.get・加算の不採用案を復活させない | .08・.10、取りまとめの short | 実行の試験と short・確保の回数の記録。`List.get` の署名が変わらないこと |
| 4 | 同 四行目、L40 の O135 の節 | `StandardDecode.decodeThen` の後処理を生成器が lo → hi → 全体の順に置く。任意の record への一般化は生成器が担う | .04・.21 | 後処理の順の試験と生成器の試験 |
| 5 | L40 J40-1 | 生成器全体は R40 | .20〜.24 | 群 D の完了条件 |
| 6 | L40 J40-3 | NonEmpty の別名・名目性・表示・実 ID は R40/D10 | .14 | 保証の対応表の全行（D10 は案内） |
| 7 | L40 detail 第3節の末尾 | Codec・Property・derive の全生成物・Rust 本体は R40 | 群 D | 群 D の完了条件 |
| 8 | L70 #15、J70-3 | 衝突18名の公開名を精密側へ切り替える（今の処理系の公開名は通常側を呼ぶ） | .08・.10・.12・.14・.16 | `collision_names_point_to_refined_definitions` の18行 |
| 9 | L70 #16 | 合成表の発行の内部名 `Example.pathBases` の改名を決める | J-R40-9 | 設計者の回答と、案 A なら R40-L.10 |
| 10 | L70 #17 | 合成表の `CheckError.expected` の比べ方を決める | J-R40-9 | 設計者の回答。案 A なら R50 の比較の指定へ申し送る |
| 11 | L70 第8.4節 | 第2.9節の新しい関数の δ の行 | .17〜.19 | 群 C の完了条件 |
| 12 | L70 第8.4節 | `StandardModel.Completion` の合成済みの名前の一覧 | .16 | `composed_names_cover_standard_registrations` |
| 13 | R10a 境界の表（[r10a/detail.md](../r10a/detail.md) 79行目） | 標準本体の篩、Float の分類・`charactersIn`・`pathMatches`・`hostMatches`・`Refinement.check`・安全な入口の宣言と本体、衝突18名（`Refinement.check` は R30 が受け持った） | 群 B・C | 群 B・C の完了条件 |
| 14 | R10b 第2節（[r10b/detail.md](../r10b/detail.md) 116行目）、L70 #8 | 標準本体と標準の署名の篩、結果型の篩で準備の段に断った23入力 | .07〜.16・.34・.35a〜.35c・.36、R50 | R40 は標準の署名を Lean と揃え、R40 の標準の変更で既存の交換の入力の header・式の型・型引数・組込みの表・区間の材料に現れる篩型を書き出す（群 X）。23入力の準備の失敗が0件になることの確認は R50 の F-CONN（R40.29 は書き出しの件数を記録する） |
| 15 | R10b N-9 | 型引数を持つ単一対象の組込み | — | R40 は範囲を持つ新しい組込みを足さない。`Map.replaceValues` は範囲を持たない（記録だけ） |
| 16 | R20 境界の表（[r20/detail.md](../r20/detail.md) 112行目） | 標準本体の篩（長さの関係など）、衝突18名 | 群 B・F | 群 B の完了条件（J-R40-2 の案 A なら群 F） |
| 17 | R30 境界の表（[r30/detail.md](../r30/detail.md) 第3.2節） | `Scope.pathMatches`・`hostMatches` の宣言と δ。R30 は解析と所属を公開の関数として置いた | .19 | `path_and_host_matches_follow_lean_run` |

R30.28 の否定の制限の表（[r30/r30.28/denials.md](../r30/r30.28/denials.md)）で R40 を名指しする行は無い。R40 が触る形に当たるのは DET-R12（PathBases を record・JSON・Codec・decoder から偽造できない）で、R40.06b・.06c・.20 の derive の在庫と生成で PathBases の欄を断る行を試験に足す。同表の「処理系が Lean より少なく受理する行」（At の射影・拡大の位置の差、関数値を返す呼び出しの直接の適用）は R40 の変更の範囲に無い。R40 で新しく見つかった「処理系が Lean より少なく受理する」差（if の式・else if の式で比較の枝の事実を結果の篩へ流す形。R40.05a）は、R40 の否定の制限の表 [denials.md](denials.md) に登録した（RV-R40.A の所見6）。

## R40 で R50 へ送った義務（2026-11-20 の追加）

| 義務 | 出どころ | 閉じる段 | 閉じる条件 |
|---|---|---|---|
| 区間の比較の除外を戻す | R40.12（設計者の決定 2026-11-20。Range の9射影が依存する関数の型になり交換の書き出しが出せない）。R40.01b・.07・.09・.31 の精密な署名による `outsideDependentFunction` の除外（RV-R40.DF 軽-2、R40.27 で追記） | R50 | `export_interval_identity` の range の30定義と `interval::vm::export_interval_vm` の32定義、`export_interval_manifest` が数える除外（2026-11-20 の合計30。外部型などの別の理由を含む）のうち `outsideDependentFunction` の全件（PureJson の `Parser.ident`・`Scan.input`・`Numbers.written`・`Numbers.trimZeros` を含む）を除外の一覧から外し、依存する関数の型（Lean の `dependentFn`）を書き出して比較が通る |
| 解き手の含意の証明書の書き出し | R40.01b・.12・.13・.15・.15b、群 F の R40.30〜.33（Lean は証明書付きでだけ受理する形。群 F は RV-R40.DF 軽-1、R40.27 で追記） | R50 | 処理系の交換の書き出しが解き手の証明書を Lean の鍵（R40-L.13f の規則）で `logicCertificates` に載せ、F-CONN の `surfaceCheckAll` で mismatched にならない |
| 交換の関門の依存する関数の型の除外を戻す | R40.all-fix（取りまとめの判断 2026-11-20。R40.32 の精密な `Map.remove` の部分適用が依存する関数の型になり、`export_corpus_sample_with_refined_stdlib` の関門で版の外。区間の比較の除外と同じ扱い） | R50 | 関門の試験の依存する関数の型の除外の一覧（r40-all-fix/results.md）を空にし、依存する関数の型を表層と核の両方で書き出して比較が通る |
| 混在の呼び出しのラムダの引数の型を全比較の入力に入れる | 段末のレビュー RV-R40-stage の情報-1（R40 の前からの振る舞い。混在の呼び出しで、ラムダの引数の型が引数のスロットを含む期待型 `Integer{v \| v < ArgSlot(n)}` になる。Lean の `.lam` は引数の型を Γ で書く） | R50 | 情報-1 の入力（`apply(n: zeroE(), g: lambda(x) need(n: 0, k: x) end lambda)` の形）を全比較の入力に入れ、Lean の実入口と処理系の判断の一致を確かめる。食い違えば R40.14c の match と同じく、スロットを含む期待型をラムダの引数へ渡さない |
