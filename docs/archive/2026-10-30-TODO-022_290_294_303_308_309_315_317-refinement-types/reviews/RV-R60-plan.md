# RV-R60-plan R60 の詳細化の独立レビューと処置

2026-11-26。対象は `r60/` の下書き（`0709f7039f13cd868cdb17e7e2ec727b0ea88e3e`）である。所見は重 4・中 13・軽 13。所見は取りまとめから受け取った文の写しであり、処置は R60 の詳細化の担当が行った。処置の後の文書は [r60/detail.md](../r60/detail.md)・[units.md](../r60/units.md)・[signatures.md](../r60/signatures.md)・[checks.md](../r60/checks.md)・[obligations.md](../r60/obligations.md) にある。処置した事実の主なものは、担当が開始版のコードと文書で確かめた（下の「確かめた事実」）。

## 所見の写し

### 重

1. ゴールデンの文言を変えると、F-CONN の承認済みの期待（`r50/r50.20c/expected.json` 443 行のうち 389 行が `.diag.json` を大きさと SHA-256 で証拠に固定。`formal_plan.py` 390〜392 行と 3913〜3938 行の `_require_independent_surface_expectations` が照合）の証拠が変わる。R60 が見直す符号を含む証拠は 44、.01 の型表示が及ぶ E0401 がさらに 41〜45。detail 3.3 の「文言は比較に入らない」を改め、checks 第 5 節に行を足し、期待の再起草（`draft-surface-expectations`）と証拠の再承認の担当（.21 か K10）・見込み・設計者の承認の要否を計画に書き、各単位の results.md に作り直した `.diag.json` の一覧と新旧の SHA-256 を残させる。
2. 起点付きの範囲での内部エラー（`cli/inspection.rs` 155〜156 行の `function_contract` が `absolute_range()` の None を内部エラーにする）は check 以外にも、`run --allow-effects`（`cli/mod.rs` 764 行）・`test --allow-effects`（`test_runner/mod.rs` 975 行）・doc の例の準備（`test_runner/docs/prepare.rs` 157 行）に出る。.13 の目的と完了条件に、これらの経路で `{root}`・`{secrets}` を持つ入力が終了 3 にならない試験を足し、修正は共有の `function_contract` で行うと書く。
3. J-R60-3 の案 A は TODO-315 の方針（先行順の番号は JSON の報告だけに残す）から外れる（方針に近いのは案 B）。`formal/tests/test_range_sources.py` 217 行は公開の CLI の check・test --report=json の notes から `reason: ` を読むので、案 A ではこの読者の入力源の作り替えが要る。読者は 3 か所より多い（`scoped_calls_tests.rs` 2178・2287、`cli_process/scoped_diagnostics.rs` 166・197・229・235、`scope_annotations.rs` 849〜857、生成 Skill の `diagnostics.md`、E0519 の注記の鍵 `scope_check`・`scope_projection`・`scope_widen`・`scope_rule`・`atomic`・`uncovered`・`unknown` と `uncoveredAtom`）。問いの各案に「TODO-315 の方針との関係」と「`test_range_sources.py` の入力源の変更」を書き、見込みを直し、signatures 1.5 に E0519 の全注記の鍵の対応を、.11 の work に `scope_annotations` を足し、02-10 の 70 行（補足欄の順序）を .22 の対象として名指しする。
4. .01 の型表示の変更は、実行時の値（`Refinement.check` の失敗の `CheckError.expected`。`ir/desugar/refinement_check.rs` 60〜65 行の `target.show(&names)` を `builtins/funcs/refinement.rs` 22・66 行が値にする）と生成物（生成 Skill の標準の署名 `cli/tools/skill/generate.rs` 468 行、derive の在庫 `examples/derive_inventory/mod.rs` 184・337 行の `metadata.resolved`、`external/check.rs` 525 行）を変える。L70 の申し送り #17 と .12 にかかる。.01 の最初に `Ty::show` の全読者を棚卸しさせ、「実行時の値に入る経路は今の表示を保つ／変えて 01-spec・03 と実行の golden・refinterp と VM の比較に割り当てる」を設計者に問う（新しい問い）。

### 中

1. obligations の表に O122（担当「全R/K/D/Vの製品変更」）を足し、short と結ぶ。
2. short を群 A・B と段末に限るのは plan と前段の例（R30〜R50 は全群）と合わない。全群の後に short を置くか、例外を独立の問い（J-R60-10）にする（推すのは全群の後）。
3. O025 が「出すかを決める」に弱まっている。`ProofMeasures` の 5 欄の載せ方（入力の制約・生成した制約・累計の追記・最終の証明書、量ごとの単位・累計・現在値）を signatures に固定する。
4. O069 の「E・行・Fail・旧受理の表と、署名・JSON が一致」の JSON と効果の行を .05 に足す。
5. 申し送りの落ち: `RuntimeError::ExternalRefinement` の文言の照合（`r30/units-de.md` 53 行、`r30/detail.md` 218 行）、「上限が問い合わせ一つあたりであることを診断で同じ語で示す」（`r20/detail.md` 463 行、E0475 の文にも）。.12 と .04 に足す。
6. R50.19 の引き渡し（診断の元 JSON・ソースと C16 の位置・理由の付き合わせ。C16 の全件の拒否は `rust.code`・`location` が null）と r50-l.12 の採否・前提・理由・比較不能の台帳を .21 に入れ、C16 の拒否の行を元診断 JSON と照合することを完了条件に足す（K10 と分けるなら境界を書く）。
7. E0474 の出し方 5 か所（`typeck/context.rs` 2506・3224・3247・3402・3643）を列挙し、それぞれの注記を決める。3247・3402 は ProofOutcome が無いので `unproved` を付けない。3224 は既存の注記を持つ。
8. `check` も `--max-call-stack` を受け付ける（`cli/mod.rs` 384〜386 行、161 行）。signatures 2.4 の文を直し、`commandLine` の試験を足す。
9. `proofSteps.limit` を入口の値と定め、依存の自分の設定（O151、D45・D46）を表すパッケージごとの項目の形、依存の関数を数える範囲、`bytes` の欄の有無を起動前に固定する。
10. J-R60-4 の案 A も D36（宣言・拡大前の型・渡し先・入れ子の効果を区別して出す）の再解釈であることと理由を書く。
11. obligations の O141 の R60 の部分を plan の原文（同じ契約の型付け・標準本体を独立の期待で確かめる）と R50 の申し送り（拡大前の IO 添字、範囲を版の外にしない）に合わせ、独立の期待の出どころを示す。
12. O167 の DET-L22（比較の連鎖と区間の略記を構文で拒否する文言）の対照を .08 の手順に足す。
13. .08 (1) の符号（r10a の detail は E0201、r10a-b-fix の results は E0212、`c11-braces` は E0212）を最初に再現させ、符号を変えるなら checks 第 2 節の許可の範囲を直す。(5) の `pathMatches` の相対形は篩の中は既に拒否（`refine_lower.rs` の `REFINEMENT_RELATIVE_PATTERN`）なので、式の位置で新しく拒否しないことを明記する。

### 軽

1. S-C に `package_command` を足す。
2. K10 への一覧に `_TIMEOUTS` の `source` の文字列（.20）を足す。
3. 作業 ID の件数を下限と明記し直し、R60-L.01 の見込みに注意を書く（レビューアの数えは `formal/` 144 行・40 ファイル、`src` 181 行・26 ファイル）。
4. ゴールデンの件数の表に E0401（41 ファイル）を足す。
5. J-R60-1 の案 C を推さない理由を 06-01 の 93 行（新しい解釈が要る分類を足したら版を上げる）を根拠に書く。
6. `aggregateEffects` に `contracts`・`proofSteps` を置くかを書く。
7. E0474・E0475 の区別に「未対応」を足す。
8. R60 の詳細化で照らすとされた項目（r10b signatures 第 14 節の 8、r20 signatures の 18、r20-a-fix の所見 9、r20-g-fix の申し送り 4、u07、r10a-g-fix の I-5、L50-H21）を扱うか、扱わない理由を書く。
9. 篩の判定の文言の置き場所は、今のコードで定数が置かれている場所に揃え（r20.06 の `proof::text` と下書きの `typeck/text.rs` のどちらが実在するかを確かめ）、理由を一文書く。
10. `r30/r30.28/denials.md` の DET-R16 の呼び名を V10 の入力表で正すよう申し送る。
11. 起点差の警告などの新しい語を 00-04 に足すか D10 へ渡すと明記する。
12. LSP の出典を Diagnostic の節のアンカーにし、rustc の「欄を足しうる」は一次資料の該当文を確かめて引く（確かめられなければ書かない）。
13. 見込みに重-1〜4 と中-3・中-9 の追加分を入れる。

## 処置

| 所見 | 処置 | 変えた箇所 |
|---|---|---|
| 重-1 | 直した。承認済みの期待の証拠の固定を第3.2節の欠けと第3.3節の読者に足し、「文言は比較に入らない」を「判定の欄に入らないが証拠として固定されている」に改めた。再固定の単位 R60.23 を足し（全ゴールデンの確定後に `draft-surface-expectations` で案を作り、判定の欄が変わらず証拠だけが変わったことを自己検査で示し、`r60/r60.23/expected.json` に置く）、担当・見込み（45〜60 分）・承認の要否を新しい問い J-R60-11 にした（推す案は取りまとめの確認と設計者への報告、判定の欄が変われば設計者の承認）。各単位の results.md に作り直した `.diag.json` のパス・新旧の大きさ・SHA-256 を残す決まりを units 第1節と checks 第2節に書き、checks 第5節に行を足した | detail 第2・3.1（#23）・3.2・3.3・5（J-R60-11）・7（9）、units 第1節と R60.23、checks 第2・5・6節 |
| 重-2 | 直した。第3.2節の欠けに四経路を書き、.13 の目的・手順・完了条件に、共有の `function_contract` で直すこと、`run --allow-effects`・`test --allow-effects`・doc の例の準備で `{root}`・`{secrets}` を持つ入力が終了 3 にならない試験、`--allow-effects` の判定が名前だけで変わらない試験を足した。見込みを 60〜75 分に改めた | detail 第2・3.1（#12）・3.2・7（6）、units R60.13、signatures 第3節 |
| 重-3 | 直した。J-R60-3 の各案に「TODO-315 の方針との関係」と「`test_range_sources.py` の入力源の変更」を書き、推す案を方針に最も近い案 B（公開の診断 JSON の任意の欄 `data`）へ改めた。読者を第3.2節に 10 か所列挙し、.11 を .11a（Rust の文と欄、Rust の試験の読者、生成 Skill）と .11b（台本の読者 3 か所と局所の確認）に分け、見込みを直した。signatures 第1.5節に E0519 の全ての注記の鍵（20 個と `uncoveredAtom`、`scope call` の文）の人向けの文と `data` の欄の対応を置き、第4節を `data` の形と読者の移し替えの表にした。.11a の work に `scope_annotations` を足した。.22 の対象に 02-10 の E0519 の【決定】の段落・欄の表・70 行の補足欄の順序の文を名指しした | detail 第3.1（#10）・3.2・3.3・5（J-R60-3）、units R60.11a・.11b・.22、signatures 第1.5・3・4節、checks 第4節 |
| 重-4 | 直した。第3.2節に `Ty::show` の読者（実行時の値と生成物）を足し、新しい問い J-R60-10（推す案: 診断だけに新しい表示を使い、実行時の値と生成物は今の表示を保つ）を置いた。.01 の最初に全読者の棚卸しを置き、案 A なら実行のゴールデン・生成 Skill・derive の在庫の差分 0 を完了条件にした。.12 の `CheckError.expected` の表示を J-R60-10 の答えに従わせた | detail 第3.1（#6・#22）・3.2・5（J-R60-10）、units R60.01・.12、signatures 第1.4・3節 |
| 中-1 | 直した。O122 の行を足し、各群の後と段末の short に結んだ | obligations 第1節 |
| 中-2 | 直した。推す案（全群の後）を採り、short を各群の取り込みの後と段末に置いた。群 E がコメントと文書だけなら理由を書いて段末の一回で兼ねる。問いは立てなかった | detail 第8節、checks 第1・6節、units 第2節 |
| 中-3 | 直した。`ProofMeasures` の 5 欄を、量ごとの単位・累計（`total`）・現在値（一つの問い合わせの最大 `maxPerQuery`）で出す形を signatures 第2.3節に固定し、.15 と O025 の行の「決める」を除いた | signatures 第2.3節、units R60.15、obligations O025 |
| 中-4 | 直した。.05 に効果の行（`uses E` の位置）、Fail、旧受理の拡大の行と、診断の JSON の `notes` と生成 Skill の署名の表示の照合を足し、位置の語に効果の行を足した | units R60.05、signatures 第1.2・3節、obligations O069 |
| 中-5 | 直した。.12 に `RuntimeError::ExternalRefinement` の終了状態と文言の照合（J-R30-3）を足し、.04 と E0475 の注記に上限が問い合わせ一つあたりであること（`per_query`）を足した | detail 第3.1（#2・#11）、units R60.04・.12、signatures 第1.1節、obligations O152 |
| 中-6 | 直した。.21 に C16 の Rust の拒否の行（`rust.code`・`location` が null の行を含む）を元の診断 JSON の符号と一次位置に結び付ける表と、R50-L.12 の台帳の結び付けを入れ、段の完了条件に足した。境界は、R60 が開始版と R60 末の関係状態で表を作り、K10 が最終の関係状態で照合する | detail 第3.1（#21）・7（10）、units R60.21、signatures 第5節 |
| 中-7 | 直した。E0474 を作る場所は開始版で 6 か所（所見の 5 か所と `typeck/solve/layers.rs` 822 行）だったので、6 か所の表を signatures 第1.1節に置き、それぞれの注記を決めた（3247・3402 は `unproved` を付けず `absent_local`、2506・3224・`layers.rs` は既存の注記を保つ） | detail 第3.1（#1）・3.2、units R60.02、signatures 第1.1・3節 |
| 中-8 | 直した。signatures 第2.4節の文を「check は `--max-call-stack` を受け付ける」に改め、`maxCallStack` の出どころに `commandLine` を足した。.15 に `check --max-call-stack=512MiB` の報告の試験を足した | signatures 第2.4節、units R60.15、obligations O153 |
| 中-9 | 直した。`proofSteps.limit` を入口の値とし、パッケージごとの項目 `packages`（上限・出どころ・条件の件数。U09 の案 A の写し方）、依存の関数を `functions` に `package` 付きで並べること、`conditions` は入口のパッケージのモジュールだけを数えること（標準ライブラリは数えない）、`limits` に `bytes` を置くことを signatures に固定した | signatures 第2.3・2.4節、units R60.15 |
| 中-10 | 直した。J-R60-4 の案 A も D36 の再解釈であること（四項目のうち「宣言」だけを出す）と理由を書いた | detail J-R60-4 |
| 中-11 | 直した。O141 の R60 の部分を plan の原文と R50 の申し送りに合わせて書き直し、独立の期待の出どころ（06-01 の例、Lean の `PathBasesDiffer`・`IPPattern.MappedOnly`・`Detail.publicTree` の定義と例、R30 の at の lib の試験の期待表）を示した | obligations O141 |
| 中-12 | 直した。.08 の手順に DET-L22 の拒否の文言・修正案の見直しと、拒否と受理の対照の golden を保つことを足し、O167 の行に書いた | units R60.08、obligations O167 |
| 中-13 | 直した。.08 の最初に同じ行の `{` の符号を再現して記録する手順を置き、E0212 に揃えるなら checks 第2節の許可の範囲と K10 への一覧に入れると書いた。`pathMatches` の相対形は、篩の中の既存の拒否（`REFINEMENT_RELATIVE_PATTERN`）に At への案内を足すだけとし、式の位置で新しく拒否しないことを明記した | units R60.08、checks 第2・5節、detail 第3.3節 |
| 軽-1 | 直した | checks 第3節 |
| 軽-2 | 直した | checks 第5節、units R60.20、detail 第3.4節 |
| 軽-3 | 直した。件数が下限であることとレビューの数えを第3.4節に書き、`formal/` の幅を 99〜144 行とした。R60-L.01 の見込みを 60〜90 分に改め、144 行を超えるなら最初の 30 分で見込みを返す注意を書いた | detail 第3.4節・J-R60-9、units R60.19・R60-L.01 |
| 軽-4 | 直した。ゴールデンの件数の表に E0401（41）を足した。承認済みの期待の証拠のうち E0401 を含むものは担当の数えで 40 だったので、幅で書いた | detail 第3.3節 |
| 軽-5 | 直した。案 C を推さない理由を 06-01 の「成功の判定に新しい解釈が要る分類の追加では該当形式の版を上げる」で書いた。案 A の根拠にも同じ段落の「無視しても意味が変わらない任意欄の追加は同じ版でよい」を引いた | detail J-R60-1、signatures 第2節 |
| 軽-6 | 直した。`aggregateEffects` の `bounds` は同じ扱いにし、`contracts` は置かず、`proofSteps` は報告全体と Target に置くと書いた | signatures 第2.1・2.2・2.3節、units R60.14 |
| 軽-7 | 直した。「未対応」の扱い（篩に書けない形は既存の符号、判定の手続きが扱えない形は E0474 の `unproved` に理由の語を添える）を書いた | signatures 第1.1節、units R60.03、detail 第7節（3） |
| 軽-8 | 直した。第3.5節に七項目の扱いを書いた（L50-H21 は .12 で ScopeError の公開の構成子の網羅を照らす。R10a-g-fix の I-5 は受理を変えるので扱わず、取りまとめが docs/todo への登録を諮る） | detail 第3.1（#11・#24）・3.5節、units R60.04・.12・.15、obligations 第2節 |
| 軽-9 | 直した。`proof/text.rs`（`pub(super)` の定数と `ReportKind::text` などの読み出し）と `typeck/text.rs`（`mod text`）の両方が実在することを確かめた。型板は `diag/codes.rs`、型板に埋める値は `typeck/text.rs`、判定の結果の語は `proof/text.rs` とし、理由（判定の手続きは診断の符号を知らない）を書いた | signatures の冒頭、units 第1節 |
| 軽-10 | 直した。V10 の入力表で DET-R16 の呼び名を正す申し送りを境界の表に書いた | detail 第2節 |
| 軽-11 | 直した。新しい語は .22 が一覧にして D10 へ渡し、D10 が 00-04 に足すと書いた | detail 第2節、units R60.22 |
| 軽-12 | 直した。LSP の出典を Diagnostic の節のアンカー（`#diagnostic`）にした。rustc の JSON 出力の頁で「New fields may be added.」の文を確かめて引いた | detail J-R60-3 |
| 軽-13 | 直した。見込みを 25時間〜36時間45分（中心 約30時間50分）に改め、上端が plan の R60 の枠の上端（33.4 時間）を超えることを了承の時に示すと書いた。群 A〜E の積上げと単位の見込みを合わせた | detail 第9節 |

## 確かめた事実

| 事実 | 確かめ方 |
|---|---|
| R50.20c の期待 443 行のうち 389 行が `.diag.json` を証拠に持ち、389 ファイルが異なる | `r50/r50.20c/expected.json` を読み、`evidence` の `.diag.json` を数えた |
| その証拠のうち E0401 を含むものは 40 | 同じ 389 ファイルの `code` を数えた |
| E0474 を作る場所は `typeck/context.rs` の 5 か所と `typeck/solve/layers.rs` 822 行 | `git grep "DiagCode::E0474"` |
| `check` が `--max-call-stack` を受け付ける | `cli/mod.rs` の使い方の文（161 行）と読み取り（384〜386 行） |
| 四経路が共有の `function_contract` を通る | `cli/mod.rs` 764 行の `main_contract`、`cli/tools/test_runner/mod.rs` 975 行、`cli/tools/test_runner/docs/prepare.rs` 157 行 |
| `Ty::show` が実行時の値と生成物に入る | `ir/desugar/refinement_check.rs` 64 行、`cli/tools/skill/generate.rs` 468 行、`examples/derive_inventory/mod.rs` 337 行、`external/check.rs` 525 行 |
| `test_range_sources.py` 217 行が公開の CLI の報告の `notes` から `reason: ` を読む | 同じファイルを読んだ |
| rustc の JSON 出力の頁の文 | 頁の冒頭の節に「New fields may be added.」がある（2026-11-26 に取得） |
