# R50.20h 全プログラムの三段から P1 の対象外の入力を除く

基準は R50.20f の処置のコミット `7db0f5ae9ddcb757a10e7311f2c08f6c4f911015` であり、作業の前に `m014/r50-f-int`（`6b656c9c81372ea334dff7e1f5fd3095886aff67`。R50.20e・R50.20g を含む）を merge した（`ec7862e5d7eb15f9279c2a3bb3f8791d0283e3ad`、衝突なし）。設計者の決定（2026-11-25、案 A）に従い、全件の文書を読む全プログラムの三段（`program-desugar`・`program-builtins`・`program-coverage`）に、承認済みの P1 の対象外の 24 入力を除いた文書を渡し、対象外として数えるようにした。Lean の規則（表 10 の読み手の拒否、J70-8）、交換の契約、承認済みの期待、処理系は変えていない。 [R50.20g の観測](../r50.20g/results.md#4-program-coverage-と残る原因-カタログ対象外の鍵) [承認済みの期待](../r50.20c/results.md)

## 除く判定と記録

除く判定は、表層の比較の部分が入力ごとに Lean を起動しない入力を決める判定と同じ関数である。

| 箇所 | 変更 |
|---|---|
| `formal/tests/p1_scope.py` | 一入力の対象外の名前を求める `outside_references` を置き、全件から対象外の入力を求める `outside_inputs` と、corpus・builtins・stdlib・coverage から除いた文書を作る `scoped_documents` をこの関数の上に作った。corpus の注釈の合計は、入力ごとの切り出しと同じく残した定義から数え直す |
| `scripts/check/formal_plan.py` | 表層の部分の判定（`_scope`）を `outside_references` に替えた。三段の起動の前に `_program_scope` が除いた文書と一覧（`data/desugar/p1-scope/`）を作り、三段はそれを読む。作るときに、全件の入力ごとに `_scope` の判定と照らし合わせ、食い違えば止める |
| 段の結果と照合 | 一覧 `p1-scope/outside-inputs.json` は入力ごとの群・名前・対象外の名前・定義の数を持つ。段の実行の終わりに、一覧が表層の部分の承認済みの対象外（`outOfScope` の 24 行）と一致することを確かめる。合成と再読（`_part`）はそれに加え、段の入力（束の資料と照合済み）から除いた文書と一覧を作り直し、保存した文書と一致することを求める |
| `crates/benitoite/tests/desugar_export/check_named.py` | `check_program_desugar` は除いた入力を受け、固定入力表の `p1Outside` と一致することを求め、除いた入力と定義を対象外として数える。`check_programs`（`named-final`）は、段の除いた文書と一覧を全件の文書から作り直して照合し、builtins と網羅性の件数から除いた入力を引く。表層の部分の対象外の入力と三段の除いた入力が一致することも求める |
| [07-04](../../../../design/07-quality/07-04-formal-semantics.md#道具と置き場所) | 三段に除いた文書を渡す決定と理由を書いた |

`named-final` には、`program-desugar` の除いた文書と一覧を段の報告より先に重ねる。最終読者は、段の報告の新しさを従来どおり先に置いた全件の文書と比べる。

## レビューの処置

レビュー（RV-R50.20h、可）の指摘を処置した。

| 指摘 | 処置 |
|---|---|
| 軽1（除いた四文書のうち corpus しか確かめていない） | 自己検査で四文書すべての入力の鍵を確かめる |
| 軽2（`check_program_desugar` が群の既定を受けない） | `p1OutsideByGroup` を受け、最終読者と段の確かめの両方から渡す |
| 軽3（`ScopeReport.add_exports` に判定の写しが残る） | `outside_references` を呼ぶように揃えた |
| 軽4（docstring の節名） | `p1_scope.py` と `check_named.py` の参照を 07-04「道具と置き場所」に直した |
| 軽5（07-04 の判断の番号） | 番号を外し、表 10 の読み手が署名を持たないカタログの対象外の名前を組み込みの鍵として拒否する、という規則を書いた |
| 情報（網羅性への影響） | 07-04 の理由に、`coverageProgramDiff` も表 10 の builtins を読むので網羅性の比較（今の全件で 13 件）からも外れることを書いた |
| 情報（失敗の記録） | `_program_scope` の失敗を段の失敗として `stage-failure.json` に記録し、その部分を失敗で終える |
| 情報（判定の照合の書き方） | 照らし合わせのコメントを、同じ関数の判定であることとカタログの同一性の確かめに改めた |

## 試験

`formal_plan.py --self-test` に `_test_program_scope` を足した。

| 対照 | 観察可能な契約 | 捕まえる退行 | 既存の試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `_test_program_scope` | カタログの対象外の名前を参照する入力だけを除き、それが表層の部分の `_scope` の判定と同じ入力であり、注釈の合計を数え直す。一覧が承認済みの対象外と違う、一覧の名前の改ざん、除いていない corpus を合成の照合が断る。固定入力表の集計は除いた入力を対象外として数え、除かなかった入力、除いた入力を比較にも数えた報告を断る（5 件） | 表層と三段の判定の食い違い、承認の無い入力の除外、除いた入力の数え漏れ | 三段の除外が新しい | 不要。実際のカタログと最終読者の関数を使う |

## 局所の確かめ

mpgz690edgew で、merge 後の作業木から全件を書き出した（`desugar-export-programs` と同じ試験、試験の最適化レベル 1、14 分 27 秒、終了 0）。Lean の七つの実行ファイルは同じ作業木で組み立て直した。書き出した四文書から `_program_scope` で除いた文書を作り、三つの読み手に渡した。

| 項目 | 結果 |
|---|---|
| 除いた入力 | 24 入力・42 定義。対象外の名前は `TaskGroup.open`・`TaskGroup.spawn` 各 16、`Task.await` 13、`Task.all` 4、`Task.race`・`Task.withTimeout` 各 2、`Task.allOk`・`Benitoite.Network.Http.serve` 各 1（入力ごとの重複を含む）。承認済みの `outOfScope` の 24 行と一致した。一覧の SHA-256 は `fcb3745a41a1e3a2b3b91763c290bcf18ebb0e50d532ea5b89e38e8bf3795d1d`。作るのに 47.1 秒 |
| `desugarDiff` | 終了 1、292.8 秒。golden はプログラム 389 一致・1 不一致・418 除外、定義 1,190 一致・1 不一致。random はプログラム 1,000、定義 72,778 がすべて一致 |
| 残る不一致 | `testdata/test/opaque-wrapper-equality.bnt` の 1 件（組み込みの呼び出しの型実引数の篩）。R50.20i の扱う等値の型実引数の篩の件である。この 1 件を一致に数えると、`check_program_desugar` の件数は固定入力表と一致した |
| `builtinCheck` | 終了 0、255.4 秒。1,390 入力を検査し、要約の不一致・未収束・誤りは 0 |
| `coverageProgramDiff` | 終了 0、2.6 秒。1,808 入力・22,518 件がすべて一致 |

`named-final` の全体と、計画の三段の部分の実行は走らせていない。

## 検査

測った機械は mpgz690edgew である。

| コマンド | 終了 | 外側の時間 |
|---|---:|---:|
| `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 約 6 秒 |
| `scripts/check.sh --level work --base 7db0f5ae9ddcb757a10e7311f2c08f6c4f911015 --dry-run` | 0 | — |
| `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<作業木の target> scripts/check.sh --level work --base 7db0f5ae9ddcb757a10e7311f2c08f6c4f911015` | 1 | 775 秒 |
| 同じ基準の `--only source_rules,skill_generated,spec_tally,policy_selftest,formal_build` | 0 | 45 秒 |
| `cargo test -p benitoite --test "*" --no-fail-fast` | 101 | 614 秒 |

基準からの差分は merge した R50.20e・R50.20g の処理系の変更を含むので、work は Rust の検査も選んだ。fmt・lint_default・lib_default（2,142 件）は通った。tests_related は `random_programs` の `random_differential` が、反例 0 件のまま 60 秒の時間の上限を超えて（127.9 秒）止まり、以後の単位は走らなかった。ログは 236,619 バイト、SHA-256 `755002f088b9ed27e4ab48c7020ddf8f7698bfcc93a8289f724c9b280d372790`。

原因を確かめるため、merge の前の `7db0f5ae9` の作業木と今の作業木で、この試験を同じ時期に二回ずつ交互に走らせた。前の版は 115.6 秒・83.4 秒、今の版は 90.7 秒・86.8 秒で、どちらも上限を超えた。そのときの mpgz690edgew の負荷平均は 4.9〜14.7 で、並行する R50.20i の作業が走っていた。この版の変更による遅れではないが、負荷の無い状態でも上限を超えるかは確かめていない。取りまとめはこの事象を既知の例外と判断し、改造全体の change の水準で通すことにした。止まった後の単位は `--only` で走らせて通った（ログ 6,564 バイト、SHA-256 `7787190c1a475eff76c13f81798367de76b020222d9a6f551bf8f9eb6cc3a73c`）。統合試験を最後まで走らせると、`random_differential`（80.2 秒）の 1 件だけが失敗し、残りの 42 対象は通った（ログの SHA-256 `15666b6c7768bd7f6324b4b4e5235beec7b7075fa82f1f56cce27b2d8cb9b846`）。

## 処置の作業末の検査

二つのレビュー（RV-R50.20f-fix・RV-R50.20h）の処置の検査である。基準は `1a85ef995adc3895a7e61a763cdc71289871a4c4`、測った機械は mpgz690edgew である。`check_named.py` が処理系のクレートの試験の置き場にあるので、work は Rust の単位も選んだ。

| コマンド | 終了 | 外側の時間 |
|---|---:|---:|
| `python3 -B scripts/check/formal_plan.py --self-test` | 0 | 4.85 秒 |
| `scripts/check.sh --level work --base 1a85ef995adc3895a7e61a763cdc71289871a4c4 --dry-run` | 0 | — |
| `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<作業木の target> scripts/check.sh --level work --base 1a85ef995adc3895a7e61a763cdc71289871a4c4` | 1 | 615 秒 |
| 同じ基準の `--only source_rules,skill_generated,spec_tally,policy_selftest,formal_build` | 0 | 39 秒 |
| `cargo test -p benitoite --test "*" --no-fail-fast` | 101 | 580 秒 |

work の fmt・lint_default・lib_default は通り、tests_related は既知の `random_differential` の時間の上限（反例 0 件、77.5 秒）で止まった（ログ 232,691 バイト、SHA-256 `cb219e51342bb12c4883c59b06224e47d44ef6087f3d5483a110f3b0e2191c94`）。取りまとめの判断どおり、残りの単位を名指しで走らせて通した（ログ 6,564 バイト、SHA-256 `38a042578aa9f35c60d4a2695950a34406f01efe5fdead570af1b10f14bb0aa8`）。統合試験を最後まで走らせると、失敗は `random_differential` の 1 件だけで、残りの 42 対象は通った（ログの SHA-256 `cf219025f4fe01134dbb957b7933537e34b666826eac2667cf2aa2cfcd891d63`）。

## 残った懸念

- 除いた 24 入力の脱糖・組み込み・網羅性は、全プログラムの比較では確かめない。これらの入力の P1 は従来どおり表層の比較の対象外である。
- `desugarDiff` の 1 件の不一致は R50.20i の取り込みまで残る。
- `random_differential` の 60 秒の上限は、mpgz690edgew では merge の前の版でも超える。上限か測る機械を取りまとめが判断する必要がある。
- `named-final` が三段の除いた文書を読む経路は、最終読者の関数の自己検査と三段の局所の実行で確かめただけで、全比較では走らせていない。
