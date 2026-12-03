# R60 の検査

コマンドはリポジトリの根で実行する。`B_WORK`・`B_STAGE` は取りまとめが `git rev-parse` の出力で渡す完全 ID である。検査の前に同じ基準と指定へ `--dry-run` を付けて選択と理由を確かめる。ビルドと試験は別機（m1macmini・intelmacmini・mpgz690edgew。容量の要る作業は mpgz690edgew）で行い、手元の m4macmini では走らせない。各機械に作業用のディレクトリを作り、証拠を回収した後に消す。

## 1. 作業末の work と群の short

各単位の途中は [units.md](units.md) の局所の試験だけを走らせる。Rust を変えた単位の作業末に次を一度実行する。

```sh
scripts/check.sh --level work --base "$B_WORK" --test golden --test cli_process
```

`--test` は例で、単位の「検査」の欄の全ての統合テストを繰り返して名指しする。既定 lib 全件・関係する統合テスト・clippy（examples を含む）・fmt・source_rules・skill_generated・spec_tally はこの入口が選ぶ。途中の局所だけで work を済ませない。

| 種類 | 単位 | work の中身 |
|---|---|---|
| W-R（Rust） | .01〜.19（.01b・.01c を含み、.11b を除く） | 上のとおり。`diag::codes` や型の表示を変えた単位は skill_generated を含むことを dry-run で確かめる。.01b は参照インタプリタと VM の比較（`random_programs`）を名指しする |
| W-R＋derive の自己検査 | .01c | Rust の work に、`cargo build -p benitoite --example derive_inventory` と `cargo build -p benitoite --bin benitoite` の後の `python3 -B tools/derive/test_derive.py` を足す（plan の W-P の行。同じ二つのバイナリを work が作っていれば引用し、重ねない） |
| W-P（台本） | .11b・.23 | `scripts/check.sh --level work --base "$B_WORK"` で python_syntax が選ばれることを dry-run で確かめ、`python3 -B scripts/check/formal_plan.py --self-test` と変えた `formal/tests/*.py` の自己検査を足す |
| W-R＋W-P | .20・.21 | Rust の work に W-P の自己検査を足す |
| W-D（文書と生成物） | .22 | `scripts/check.sh --level work --base "$B_WORK"`。spec の text 例を変えたら spec_examples、生成 Skill を変えたら skill_docs・reference_examples が選ばれることを dry-run で確かめる |
| W-L（Lean） | R60-L.01 | `scripts/check.sh --level work --base "$B_WORK" --only formal_build`。コメントだけの変更なので Rust の lib 全件を足さない。Lean は `-M 12288`（m1macmini は 6144 程度） |

R50 の取り込みの記録では、Rust の work の外側の時間は約 14〜18 分（825 秒・1,104 秒）だった。`random_programs::random_differential` の予算は 180 秒（2026-11-26 の決定）であり、超えたら反例の有無と実測を残す。

short は、各群（A〜E）の取り込みの後と段末に置く。plan の short の行（処理系を変えた全取り込み、少なくとも段末）と O122、R30〜R50 の全群の例に従う。群 E は製品の検査と実行の経路を変えないなら（コメントと文書だけなら）理由を書いて対象外とし、段末の一回で兼ねる。

```sh
python3 tools/bench/compare/run.py --tier short --state before="$B_STAGE" --state after=<取り込み後の完全 ID>
```

標本採取は 15 分以内、二版のビルドは別に計る。benchmark のスキルの手順に従う。退行の疑いはその群のうちに原因を調べ、直すか docs/todo に回すかを設計者に尋ねる。性能の増減を CHANGELOG とリリースの文書に書かない。

## 2. ゴールデンの作り直し

文言を変えた単位は、次で作り直す。

```sh
BENITOITE_BLESS=1 cargo test -p benitoite --test golden
git diff --stat -- crates/benitoite/testdata
```

作り直した差分を全件読み、(1) 文言・注記・修正案だけが変わった行、(2) 符号が変わった行、(3) 診断の件数・位置が変わった行に分けて数える。(2) は J-R60-2 の E0481、新しい警告、.08 の再現で E0201 を E0212 に揃えると決めた行だけが許され、(3) は新しい警告の追加だけが許される。それ以外があれば受理が変わった疑いとして止める。.01b が作り直す実行のゴールデン（`.stdout` と実行時の報告）は、`CheckError.expected` の型の表示の文字列だけが変わることを確かめ、終了状態と出力の行数が変わる行があれば止める。

作り直した `.diag.json` ごとに、パス・旧と新の大きさ・旧と新の SHA-256 を results.md の表に残す。F-CONN の承認済みの期待（R50.20c の 443 行のうち 389 行）がこれらを証拠として固定しているので、.23 がこの表を使って期待の証拠を再固定する。

## 3. 段末の stage

plan の S-C は R60・R70 の接続の検査であり、保存先は `r70/results.md` である。R60 の段末は、同じ形で R60 の読者だけを名指しして一度実行し、`r60/results.md` に置く。R70 の S-C は、R60 の後に変わった読者だけを再確認する。

```sh
scripts/check.sh --level stage --base "$B_STAGE" --only tests_related \
  --test cli_process --test test_command --test fmt_command --test package_command --test golden \
  --test scoped_calls --test desugar_export \
  --test spec_examples --test reference_examples --test skill_examples --test skill_docs --test stdlib_doc_examples
```

最後の work が同じ状態・構成・入力でこれらを全て含めていれば、07-03 の引用の欄を満たして実行を省く。

## 4. 範囲の比較の局所の確認（.11b）

E0519 の機械向けの値を読む読者を変えた後、全比較の前に変えた段を局所に走らせる。範囲の比較の段は、範囲の書き出しと `formal/tests/test_range_sources.py`（内部で `test_range_rejections.py` を呼ぶ）である。正確なコマンドと入力は、R50 の F-LOCAL の「区間と VM」の束（[R50 の検査](../r50/checks.md#2-f-local群-e全比較より前)）と `formal_plan.py` の範囲の部分の引数から .11b の起動時に取りまとめが抜き出して依頼に書く。架空の `--only` を `check-formal.sh` に渡さない。

| 確認 | 合格の条件 | 目安 |
|---|---|---|
| 範囲の書き出し（Rust） | 開始版と同じ入力で、E0519 の行の `data.scope.reason`・`surfacePreorder`・`known` が、開始版の注記から読んだ値と全件一致 | 10 分以内 |
| `test_range_sources.py` | 終了 0。拒否の行の件数が開始版と同じ | 10 分以内 |
| `formal_plan.py --self-test` と `_whole_budget_diagnostic` の対照 | 終了 0。`budget-whole-inner` の固定の観測を `data.scope.budget` で読む | 1 分以内 |

局所の成功を全比較の成功に数えない。全比較は K10 の F-CLOSE で行う（第5節）。

## 5. K10 へ渡す F-CONN の影響の一覧

R60 は全比較を走らせない。R60 の変更が触れる F-CONN の入力・道具を、.21 の results.md に次の形で確定し、K10 の F-CLOSE の影響段に渡す。

| 変更 | 触れる F-CONN の部分 | 見込み |
|---|---|---|
| ゴールデンの文言の変更（.01〜.12） | 承認済みの期待の証拠の `.diag.json`（389 行が大きさと SHA-256 で固定。準備の `_require_independent_surface_expectations` と期待の照合） | .23 が再固定した期待のファイル（`r60/r60.23/expected.json`）を K10 の準備に渡す。見直す符号を含む証拠 44、E0401 を含む証拠 40〜45、合わせて約 85〜90 行の見込み |
| 型の表示の変更が実行時の値と生成物に及ぶこと（.01b・.01c、J-R60-10 の案 B） | 区間と VM の段（実行の観測に `CheckError.expected` の文字列が入る入力があれば）、組込みの表・標準の宣言の書き出しで型の表示の文字列を使う欄、derive の在庫 | .01b・.01c が、F-CONN の書き出しと照合が型の表示の文字列を読む箇所を `git grep` で数え、.21 の一覧に件数と段を書く。読む箇所が無ければ影響なしと記録する |
| 符号の変更（J-R60-2 の案 A の E0481、.08 の E0201→E0212） | 承認済みの期待の `rustDiagnostic` と判定の欄 | .04 と .08 の最初に件数を数える。判定の欄が変わる行は J-R60-11 により設計者の承認に回す |
| 新しい警告（W0405・W0406） | 既定の設定では受理・拒否・期待に影響しない見込み。ゴールデンの `.diag.json` には警告が加わるので証拠は変わる（上の行に含む）。`--deny-warnings` を使う入力が F-CONN にあるかを .21 で数える | 判定への影響なしの見込み（確かめる） |
| E0519 の機械向けの値の置き場所（.11a・.11b） | 範囲の比較の段と `formal_plan.py` の `budget-whole-inner` の読み | 範囲の段の再実行 |
| `formal_plan.py` の `_TIMEOUTS` の設定の `source` の文字列（.20） | 計画の `planSha256` と再利用の指紋 | 計画の作り直し |
| Lean のコメント（R60-L.01） | Lean のビルドと再利用の指紋。全段の写しがやり直しになる | F-CLOSE の時に全体の再実行の要否を判断（R50.20w の軽-3 と同じく、写しの判断の定義が変わった後の初回は写しがやり直しになる見込み） |
| 閉じた範囲の群の受理（.18） | 表層の比較の入力に正・負の形を足す | 一入力ずつの比較 |
| 検査報告の欄（.13〜.16） | `tests/desugar_export/range-sources/report-expected.json` の読者 | 範囲の段 |

## 6. 長い実行の見込みと受け入れ

| 手順 | 見込み（実測ではない） | 担当・受け入れ |
|---|---|---|
| 単位の work | 約 27 回。一回 約 14〜18 分（外側）を目安に、最初の単位で測って更新 | 実装担当が実行、取りまとめが確認 |
| ゴールデンの作り直しと差分の読み | 文言の単位ごとに数分〜20 分（差分の件数による。E0401 41・E0514 12・E0201 9 などの符号の数から推した値） | 実装担当の能動時間に含める |
| short | 5 回（群 A〜D の後、段末。群 E が製品を変えれば 6 回）。各回の標本採取 15 分以内＋二版のビルド | 取りまとめ |
| 範囲の比較の局所の確認 | 30 分以内＋ビルド | 取りまとめ |
| 期待の再固定の案の作成（.23 の `draft-surface-expectations`） | 不明。最初の実行で測る | 実装担当、取りまとめが確認 |
| 段末の stage | 不明。最初の実行で測る | 取りまとめ |
| 群のレビュー（5 回）と段末のレビュー | 不明 | レビュー担当と設計者 |

見込みの上端の 2 倍に達したら、その時点で原因と残りを調べて報告する。段全体の能動時間が見込み（28〜40時間45分）の 2 倍を超えそうなら、気付いた時点で設計者に報告する（2026-11-26 の了承の条件）。

## 7. 検査の停止と再確認

- `scripts/check.sh` が分類不能のファイルで止まったら（`== stop:`）、該当箇所と停止までに選んだ単位を示し、設計者に当該水準の `--only` などの指定を尋ねる。新しく足す Rust のモジュール（`typeck/scope/warnings.rs`）と golden、`r60/r60.23/` の台本の分類は、取り込みの前に `--dry-run` で `stop` が無いことを確かめる。
- 最初の失敗で後ろの単位が走らなかった場合は、dry-run の一覧から残りを `--only` で、cargo の残りのテストバイナリを `--test` で名指しして走らせ、実行・成功・失敗・ignored の件数を比べる。
- 値の確保・回収・寿命・根・書き込みの障壁は変えない。変える必要が出たら 07-03 の例外の表に従って heap の検査を割り当て、依存する作業の前に通す。ここで走らせる予定は 0 件である。
- 深い再帰の形（構文解析の回復、型の表示の再帰）を変えた単位は、`cargo test -p benitoite --lib stages_fit_the_measured_stack_` を work の指定に加える。
