# R40-L.08a・R40-L.08b: 結果

2026-11-20。Claude（Opus 5.5 のサブエージェント）が行った。R40-L.08a と R40-L.08b を続けて行い、本書に両方の検査をまとめた。最初の起動では推論サーバへの ssh が `Permission denied (publickey)` で断られ、lake を実行できずに止めた（読みと例のモジュールの下書きまで）。取りまとめが鍵を ssh-agent に入れた後、同じ作業木で再開した。読みと表と実入口の結果は [reading.md](reading.md)、分類は [../r40-l.08b/classification.md](../r40-l.08b/classification.md) にある。

## 状態

| 完了条件 | 状態 |
|---|---|
| 9行の `FieldRef` と観測の項の表（.08a） | 済み。reading.md「9行の表」。例のモジュールの `rows_refs`・`rows_measures`・`rows_names`（`rfl`）、`rows_composed`（`decide`）、`fieldTermOf` との一致9件（`rfl`）が既定の build で通った |
| `#guard` の結果（.08a） | 済み。46個の `#guard` が全て成功（既定の build のモジュールの行は下）。受理と拒否の一覧は reading.md「9行の結果」以下 |
| 分類と根拠（.08b） | 済み。「名前から項への対応の形式化」。定義と補題を置いた |
| 既定の `lake build` | 済み（下） |
| A-L | 済み（下） |
| 主な言明の照合 | 済み（下） |

## 実行したコマンド

コマンド中の `<remote-lake>` は `<repo>/private/tools/lean/remote-lake.sh`、`<locks>` は依頼で指定した共有ロックの置き場、`<change>` は改造のディレクトリである。作業場所は作業木の `formal/`。

| 確認 | コマンド | 結果 |
|---|---|---|
| 開始時の既定 build（停止前） | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <remote-lake> claude build` | 失敗。`Permission denied (publickey).`。lake は走っていない |
| 例のモジュールの単一ファイルの検査（再開1回目） | `env LAKE_LOCK_DIR=<locks> <remote-lake> claude env lean -M 12288 Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean` | 終了1。`rfl`・`decide` の言明は全て成功。`Range.minimum(c) <= r` の形を直接の `return` で受理するとした `#guard` 8件と `within`・`counted` の受理が偽。`[remote-lake] sync=0s run=99s rc=1` |
| 同（2〜4回目。調査用の表示を一時的に加えた） | 同上 | 終了1。拒否の位置は `[0,0,1]`。row 0 の問い合わせ3件のうち2件が同じ位置 `[0,0,1,0]` に出て、個々には核の検査を通る証明書が3件ともある。局所へ束縛した形と等号の形は受理（reading.md「結論」） |
| 同（5回目。形 E・B・D に組み直した後） | 同上 | 終了1。`checkedLength`・`indexValue` の形 E の受理2件が偽。形 D と同じ拒否（位置 `[0,0,1]`）として記録する `#guard` に直した。`run=454s` |
| 同（6回目。.08b の定義と補題を足した後） | 同上 | 終了1。サーバの `Predicates` の olean が古いので `projectionTermOf` が未知。他の `#guard` は全て成功。`run=342s` |
| `Predicates` の build | `env LAKE_LOCK_DIR=<locks> <remote-lake> claude build Benitoite.Release.Refinement.Surface.Predicates` | 済み。`✔ [153/153] Built Benitoite.Release.Refinement.Surface.Predicates (365ms)`、`Build completed successfully (153 jobs).`、`rc=0` |
| 作業末の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <remote-lake> claude build` | 済み。終了0。`ℹ [2570/2572] Built Benitoite.Release.Refinement.Surface.RangeProjectionEntryExamples (343s)`、`Build completed successfully (2572 jobs).`、`[remote-lake] sync=1s run=345s rc=0`。外側の時間 345.40 秒（`/usr/bin/time -l` の real）。最大の常駐量 11,534,336 バイトは手元の ssh の包みのもので、サーバの Lean のプロセスの常駐量はこの包みでは測っていない（Lean のプロセスは `lakefile.toml` の `-M 12288` で制限） |
| A-L | `/usr/bin/time env LAKE_LOCK_DIR=<locks> <remote-lake> claude env lean -M 12288 <作業木>/<change>/r40/r40-l.08b/axioms.lean` | 済み。終了0、`A-L PASS: 3 modules, 1581 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。表示した15件も同じ三つ以下（`projectionTermOf`・`projectionTermOf_rows` は `[propext]`、`rows_refs` は公理なし）。外側 2.17 秒。[記録](../r40-l.08b/axioms.log) |
| 主な言明の照合 | `python3 <change>/r40/r40-l.08b/statements.py`（`r40-l.merge/statements.py` の写しで BASE を `8a838aedfb023cd3bd77144202d8195c56784c2c` に替えた） | 済み。終了0、`PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound`。[記録](../r40-l.08b/statements.log) |

全比較（`scripts/check-formal.sh`）・Rust の検査・`scripts/check.sh` は依頼どおり未実施である。この単位は標準表の参照先を切り替えないので、四条件の (1)〜(3) は該当しない。(4) の実入口の局所確認は例のモジュールの `#guard` である。

## 変えたファイル

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean`（新規、551行） | 9行の表（`ProjectionRow`・`rows`）と既存の定義との一致の言明、.08b の写しと契約の一致の補題（`projectionTermOf_rows`・`agreement`）、実入口への入力（形 E・B・D、行をまたぐ確認、逆変の探り、`Range.get`）と46個の `#guard`。実入口の環境は `CheckedRangeEntryExamples`、証明書の探索は `ListLiteralEntryExamples` の形を写した（線形の和は三つまで） |
| `formal/Benitoite/Release/Refinement/Surface/Predicates.lean` | .08b の定義 `rangeProjectionFields`・`projectionTermOf`（20行）。.08b の節が触るファイルに足すとしたもの |
| `formal/Benitoite.lean` | 新しい例のモジュールの import の一行（`ListLiteralEntryExamples` の後）。単位の「触るファイル」の外の追随で、既定の build に含めるため（前例の R40-L.07・.11d と同じ）。規則・言明・信頼条件を変えない |
| `r40/r40-l.08a/reading.md`・`results.md`、`r40/r40-l.08b/classification.md`・`axioms.lean`・`axioms.log`・`statements.py`・`statements.log`（新規） | 記録と台本 |

既存の規則・表・本体・証明は変えていない。

## 公理と言明の監査

公理・信頼条件を足していない。主な言明（07-04 の一覧）・既存の定理の前提と結論を変えていない（statements.py の照合が PASS）。変えた既存のファイルは `Predicates.lean`（定義の追加だけ。`Predicates` は `Benitoite.lean` 以外から import されていない）と `Benitoite.lean`（import の一行）である。

## 試験の作成時の関門（test-audit）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   - 9個の公開名の写し先（欄の参照と測度）が、合成表の射影の本体・既存の写し `fieldTermOf`・新しい写し `projectionTermOf` に一致すること。写した項を利用者の結果の篩・引数の篩に書いた関数を、今の実入口 `checkProgramAccepted` が契約の範囲で受理し、契約を越える主張と、事実の無い値・別の検査済みの値を逆変の位置へ渡す形を拒否すること。写しが契約の上で正しいこと（`agreement`）。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
   - 欄の位置・sort・所有の record の取り違え（例: `indexValues` を位置1にする、`lengthValues` の sort を integer にする）、射影の契約の篩の変更、形成の検査（`fieldCheck`）の変更、引数の篩の義務を落とす変更、証明書の鍵の扱いの変更（形 D の拒否の `#guard` が変化を示す）。
3. 既存のテストがその失敗を捕まえないのはなぜか。
   - `CheckedRangeEntryExamples`・`CheckedDataEntryExamples` は射影の結果を値として使うか、Checked* の篩そのものを書く形であり、9個全ての欄の観測を利用者の篩に書いた形と、表と本体の一致を確かめていない。新しい行は一つのモジュールの表の形にまとめ、各行の `#guard` の前のコメントに Lean の定義名（`PreciseGetter.*`）を書いた。期待は Lean の定義を読んで書いた。ただし、形 E の `checkedLength`・`indexValue` と形 D の拒否は、実行の結果を見て原因（証明書の鍵の共有）を読んだうえで、今の実入口の判断として記録したものである。
4. 本番のコードが必要としない差し込み口を要するか。
   - 要しない。既存の実入口・標準表・公開名の表を使い、補助は例のモジュールの中に置いた。`projectionTermOf` は処理系の写しの形式の対応物であり、試験のための差し込み口ではない。

## 計画からのずれと申し送り

- 最初の起動で ssh の鍵が agent に無く、止めて報告した。再開後に全ての完了条件を満たした。
- **直接の `return Range.NAME(c)` で証明書を要する結果の篩（例 `Range.minimum(c) <= r`）は、今の実入口が拒否する（形 D）。** 呼び出しの結果の部分型の義務と引数の篩の義務が、証明書の鍵（位置 `[0,0,1,0]` と番号）を共有するためである。R40.13 の受理の行は形 E（6行）と形 B（9行）にする必要がある。R11 に固有の規則の不足ではないので R40-L.08c には分類しなかった。処理系がこの形を受理するときに P1 とどう扱うかは取りまとめの判断が要る（classification.md「取りまとめへの申し送り」）。
- 例のモジュールの build は約343秒で、既定の build の所要がその分増える（46件の実入口の評価を cbv で行うため）。
- 控えは `R40-L.08a-1.patch`〜`-3.patch` と `R40-L.08b-1.patch` を作業用の控えの置き場に置いた。
- 見込み 1.5〜3 時間に対し、鍵の待ちを除いて約2時間30分。
