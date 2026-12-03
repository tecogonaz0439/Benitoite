# R50.20o named-final の段へ集めた証明の回の参照を直す

2026-11-25。基準は `fe9e6dd58f35ddf30814ec220ea095096cf21410`、作業のブランチは `m014/r50.20o` である。調査・修正・検査はすべて m4macmini で行った。Rust と Lean のビルドはしていない。

## 原因

F-CONN の 3 回目（計画の版 `cff690272`）で、最後の部分 `named-final-0000` が終了 2 で止まった。ログの最後の行は `formal plan: missing or misplaced artifact: input-0000/program/report-0.json` である。

- `named-final` の段の準備は、各 surface-all の部分の出力を段の置き場 `desugar/surface-check/<部分ID>/` へ写す。そのうえで、報告の中の参照の前に部分 ID を付ける（`_publish_surface_reports`）。
- 証明の実行の各回は、`issued`・`queries`・`responses`・`certificates`・`recheck` の五つの参照を持つ。部分の中で入力の置き場を付ける `_surface_part` は、五つを付け替えていた。段の準備の側は `issued` を漏らし、四つだけを付け替えていた。
- 公開した報告の参照の欄を数えると、前置きを欠いたのは `issued` の 1,018 件だけだった。ほかの七種類の欄（`final`・`recheck` の各 53,252 件など）は、すべて前置き付きだった。
- 部分ごとの読み手は部分のディレクトリを根に読むので、前置きのない `issued` でも開ける。全部分を一つの根に集める `named-final` は、3 回目で初めて走った。そのため、ここで初めて表に出た。
- 最初に引っかかったのは、照会の回（回 1 以上）を持つ最初の入力 `golden/testdata/eval/f15_list_functions.bnt` である。

計画（`execution-plan.json`）・読み手（`check_named.py`）・P1 の対象外の扱いには誤りがなかった。

## 変えた箇所

`scripts/check/formal_plan.py` だけを変えた。

- 回の参照の欄を定数 `_ROUND_REFS` にまとめた。最終報告と各回の参照を付け替える関数 `_relocate_run` を足し、`_surface_part` と `_publish_surface_reports` の両方から使う。
- 自己検査 `_test_publish_surface_reports` を足し、`--self-test` から呼ぶ。
  - 回 1 の `issued` を持つ偽の surface-all の部分を二つ作る。部分ごとに中身を変え、本番の入口の子も一つ置く。それを公開し、公開後の報告のすべての参照（16 件）が段の置き場から大きさと SHA-256 の一致で開けることを確かめる。
  - 部分 ID を欠く `issued` と、別の部分を指す `issued` を断ることも確かめる。
  - 付け替えを修正前の四つの欄に戻すと、この自己検査は F-CONN と同じ文言（`missing or misplaced artifact: input-0000/program/report-0.json`）で失敗する。作業木で `_relocate_run` を一時に差し替えて確かめた。

再利用の鍵への影響: `_relocate_run` と `_ROUND_REFS` は surface-all の部分の実行の経路にあるので、再利用の鍵 `driver` に入る。したがって、この修正の後の計画では、3 回目の surface-all の入力は写せない（「key differs: driver」）。`repository` の鍵も変わるので、再利用の対象の段も走らせ直しになる。

## 計画の外の診断

4 回目の F-CONN の前に、`named-final` のほかの失敗を探すために行った。結果は正式な比較の結果として引用しない。

- 3 回目の段の置き場を APFS の複製で写し、複製の報告の `issued` 1,018 件に部分 ID を付けた。
- 修正前の作業木（`e9c67063c`。台本は計画の版 `cff690272` と同じ）の `formal_plan.py _named` を、段と同じ三つの引数で走らせた。
- Lean の実行ファイルは 3 回目と同じビルドを使った。`desugarDiff`・`builtinCheck`・`coverageDiff`・`coverageProgramDiff`・`surfaceCheck`・`surfaceCheckAll` の SHA-256 が、3 回目の部分の記録と一致することを確かめた。
- 結果は終了 0、外側の時間 373 秒だった。`/usr/bin/time -l` の最大常駐量は 16,216,686,592 バイト、peak memory footprint は 24,343,938,568 バイトである。ログは 1,567 バイト、SHA-256 `d032d9360f9ba04a0acc0bc99e1060e26801706f5586f4778a50b91f2a365dbf`。
- 段の判定（`_check_gate`）が求める二つもそろった。最後の行 `... match all six entries` と、`surface-preparation-rejections.json`（準備の段の拒否 0 件）である。
- 通った検査は次のとおりである。
  - 最終の入力の振り分け（1,832 入力）
  - 幅の書き出し
  - 全プログラム（1,832 入力、74,011 定義、網羅性 22,531 件。比較した 1,390 入力と P1 の対象外の 24 入力を含む）
  - 名前の契約の三つの変異
  - 穴と pipe の六つの変異
  - 外部パッケージの IOErrorKind
  - 名前付きの呼び出しの六つの変異
  - 独立の網羅性の全件と view 付きの全件の固定記録

`issued` のほかに、`named-final` の失敗は見つからなかった。

## 検査

- `python3 -B scripts/check/formal_plan.py --self-test`: 終了 0、外側の時間 6 秒。最後の行は `published surface reports: 16 references open under the named-final directory`。
- `python3 -B scripts/check/test_policy.py -k formal`: 10 件が通過し、終了 0、外側の時間 31 秒。
- `scripts/check.sh --level work --base fe9e6dd58f35ddf30814ec220ea095096cf21410 --dry-run`: `== stop:` は出ず、選ばれたのは `policy_selftest`（`scripts/check/test_policy.py`）だけだった。`formal_build` は選ばれなかった。
- この記録を足した状態で、同じ指定の dry-run を走らせ直した。選択は同じだった。
- その本実行 `scripts/check.sh --level work --base fe9e6dd58f35ddf30814ec220ea095096cf21410` は、`policy_selftest` の 36 件が通過し、終了 0、外側の時間 44 秒だった。ログは 514 バイト、SHA-256 `716bd6653b53023fef6f7a07d053138dc5fc2e11004d81313a4d2fde9734e737`。

## 申し送り

- F-CONN の 4 回目は、この修正を含む版で計画を作り直して走らせる。3 回目の部分の結果は、上の理由で写せない。
- 診断の `named-final` の最大常駐量は約 16 GB、peak memory footprint は約 24 GB だった。手元の機械（メモリ 32 GiB）で走らせるときは、ほかの重い作業と重ねない。
