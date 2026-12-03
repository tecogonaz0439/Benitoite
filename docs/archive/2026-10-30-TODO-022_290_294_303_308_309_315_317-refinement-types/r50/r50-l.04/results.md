# R50-L.04 の結果

2026-11-21。基準 B_WORK は `b347a5c8a9f7bc81560efe31a8e15c4fd6e7f14f`。ブランチは `m014/r50-l.04`。

## 変更と完了条件

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/CheckInput.lean` | 交換の宣言材料から作った入力で `CheckVariance.check` を実行し、照合用の閉包を作る前に全宣言と全構成子の形成・変性を検査する。成功の証拠を `prepare_variance` で取り出せるようにした |
| `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean` | `CheckedInteger` を使う既存の本体に標準の `CheckedLength` 一件を加え、閉包外の変性違反、閉包外の欄の型の差、制約・公開境界から到達する同じ欄の差を検査した |
| `r50/r50-l.04/results.md` | 局所検査、公理、L.06 への申し送りを記録した |

- 全表の証拠を取り出した。構成子の欄と組込みの署名の原子の支持は `Benitoite.Exchange.CheckInput.prepare_sound`、構成子の欄の形成・kind・変性と data の `requirements`・`publicBoundary` の変性は `Benitoite.Exchange.CheckInput.prepare_variance` で得る。後者の前提は `prepare input b s operators = .ok p`、結論は `p.input.D.core.VarianceValid` である。名前の全件性は `Benitoite.Release.Refinement.Surface.CheckTables.Materials.names_complete` の `dataNames` と `ctorNames` から得る。
- 閉包外の反変宣言を準備で拒否した。変性を満たす閉包外の欄型の差は実入口を通り、同じ差は `requirements` または `publicBoundary` によって閉包に入ると標準表との照合で拒否された。閉包の期待は入力に指定した型名から固定した。
- 局所例と既定ビルドが成功した。公理の照合と、L.06 が使う定義・定理の対応を以下に記す。L70 段末の義務19のうち交換の表の全件検査に当たる。完成表との接続と本体検査の対応は L.06 の担当である。

## 局所検査と既定ビルド

Lean のコマンドは作業木の `formal/` で実行した。下記の `R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼で指定された共有ロックと包みである。一時ファイル名は作業中のパスを省いて記す。既定ビルドは `lakefile.toml` の `-M 12288` を使った。最大常駐量は未取得（計画上の非採取）。

```sh
lake_r50() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" \
    "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| コマンド | 終了・出力 |
|---|---|
| `lake_r50 env lean -M 12288 Benitoite/Exchange/CheckInput.lean` | 終了 0。 `[lake-locked] wait=0s run=2s rc=0` |
| `lake_r50 build` | 終了 0。 `[2561/2580] Built Benitoite.Exchange.CheckInput (1.8s)`、`[2568/2580] Built Benitoite.Exchange.CheckedDataEntryExamples (2.3s)`、`Build completed successfully (2580 jobs).`、`[lake-locked] wait=0s run=9s rc=0`。既存の lint 警告あり。ビルドの trace で `sorry` の宣言警告と `sorryAx` は各 0 件 |
| `lake_r50 env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean` | 終了 0。既存の13ガードと追加の3ガード（4ケース）が成功。 `[lake-locked] wait=0s run=1s rc=0` |
| `lake_r50 env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean` | 終了 0。既存の10ガードが成功。 `[lake-locked] wait=0s run=1s rc=0` |
| `lake_r50 env lean -M 12288 <一時ディレクトリ>/CheckedDataEntryAudit.lean` | 基準の `CheckInput.olean` では終了 1、変更後は終了 0。いずれも待ち0秒、実行2秒。下記に出力を記す |
| `lake_r50 env lean -M 12288 <一時ディレクトリ>/Axioms.lean` | 終了 0。 `[lake-locked] wait=0s run=1s rc=0`。下記に出力を記す |
| `git diff --check b347a5c8a9f7bc81560efe31a8e15c4fd6e7f14f` | 終了 0、出力なし |
| `rg --no-ignore -l 'declaration uses .sorry.\|sorryAx' formal/.lake/build/lib/lean --glob '*.trace'`（作業木の根） | 終了 1、該当 0 件 |

監査用の例は `CheckedDataEntryExamples.lean` の名前空間の末尾に、`fullDataTable .unused (.base "Integer") .contravariant`、`fullDataTable .unused (.base "String") .invariant`、`fullDataTable .requirement (.base "String") .invariant`、`fullDataTable .publicBoundary (.base "String") .invariant` の `#eval` を順に加えた写しである。基準では閉包外の変性違反を準備で拒否するガード1件が ``did not evaluate to `true` `` で失敗した。その行の評価結果は次のとおりである。

```text
Except.ok (["Benitoite.Range.CheckedInteger"], Except.error "typing: invalid data variance")
```

変更後の評価結果は次のとおりである。後の3ケースは基準でも同じ結果だった。

```text
Except.ok (["Benitoite.Range.CheckedInteger"], Except.error "preparation: invalid data variance")
Except.ok (["Benitoite.Range.CheckedInteger"], Except.ok ())
Except.ok (["Benitoite.Range.CheckedInteger", "Benitoite.Range.CheckedLength"],
 Except.error "preparation: data declaration disagrees with the standard table: [Benitoite.Range.CheckedLength]")
Except.ok (["Benitoite.Range.CheckedInteger", "Benitoite.Range.CheckedLength"],
 Except.error "preparation: data declaration disagrees with the standard table: [Benitoite.Range.CheckedLength]")
```

Rust の追加行の指定検査は終了 1（0件、出力なし）。

```sh
git diff b347a5c8a9f7bc81560efe31a8e15c4fd6e7f14f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューはいずれも未実施（取りまとめの担当）。実行した局所検査に sandbox の既知の失敗は出なかった。

## 公理

`Axioms.lean` は `Benitoite.Exchange.CheckedDataEntryExamples` を import し、下記の宣言に `#print axioms` を実行した。非公開名は数値成分を `Name.num` で組み立て、`run_cmd` から完全名を渡した。出力の継続行は一行にまとめた。許された三つの公理の範囲内であり、`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.CheckInput.prepareParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_variance' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_agrees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_constraints' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckSupport.formedConstructors' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckSupport.formedMaterials' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BuiltinAgreement.standardCheck_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BuiltinAgreement.dataDisagreements_nil' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BuiltinAgreement.admits_normKey' depends on axioms: [propext, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckVariance.check_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckSupport.Materials.fieldsSupport' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckedDataEntryExamples.0.Benitoite.Exchange.CheckedDataEntryExamples.DataDependency' does not depend on any axioms
'_private.Benitoite.Exchange.CheckedDataEntryExamples.0.Benitoite.Exchange.CheckedDataEntryExamples.fullDataTable' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 例 | 観察可能な境界 | 捕まえる退行 | 既存例で捕まらない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `fullDataTable`、未参照・反変 | `prepare` の失敗段階と理由 | 未参照の行を変性の全件検査から省く、または全プログラムの本体検査まで検査を遅らせる | 既存の checked 型の例は本体や署名が参照する data を使う。核の変性の例は交換の準備を通らない | 不要。交換の準備と全プログラム入口を呼ぶ |
| `fullDataTable`、未参照・欄型の差 | 正常に形成した閉包外の行を含む入力の受理 | 標準表との照合を全件に広げ、変性に適合する未参照の行まで拒否する | 既存例は使用した構成子の引数型を照合する | 不要。同上 |
| `fullDataTable`、制約・公開境界から到達（2ケース） | 直接使われない型が標準表との照合で拒否される段階と理由 | 型の依存を辿るときに `requirements` または `publicBoundary` を読み落とす | 既存例は本体・署名からの参照を使うため、各欄を単独の参照元とした差を区別できない | 不要。同上 |

本番の差分は追加39行・削除15行、例は追加45行。既存のガードは全件を実行した。

## 計画からのずれと申し送り

追加した変性の検査は個別定義を検査する読者にも届くように交換の準備に置いた。変性違反の段階は「本体側の型検査」から「準備」へ移る。L.11 の報告では準備の失敗として扱う。共通の全プログラム入口も同じ検査を実行するため、交換の全プログラム検査では変性の検査を準備と入口で各一回行う。性能の測定は未実施（群 B の割り当て）。

L.06 では `Benitoite.Exchange.CheckInput.prepare_entry` で使用する入力を固定し、全表の形成・変性は `Benitoite.Exchange.CheckInput.prepare_sound` と `Benitoite.Exchange.CheckInput.prepare_variance` から得られる。欄名は `Materials.conFields` に入り、`Benitoite.Exchange.CheckSupport.formedConstructors` が引数型を支持とともに形成し、欄名がある行の名前と引数の数を検査する。 `Benitoite.Release.Refinement.Program.VarianceValid` の第1成分が `requirements`・`publicBoundary`、第2成分が構成子の欄の形成・kind・変性を与える。

照合用の構成子の数・名前・型引数の数・引数の型は `Benitoite.Exchange.CheckInput.prepare_agrees` の第2成分と `Benitoite.Exchange.BuiltinAgreement.DataAgrees` を使う。引数型の判定を型の等号に戻すときは比較する両列の原子の支持が要る。組込み署名の欄は `prepare_agrees` の第1成分、型パラメータの鍵の印と `admits` の同値は `Benitoite.Exchange.CheckInput.prepare_constraints` を使う。制約と公開境界からの参照は `Benitoite.Exchange.CheckInput.dataDeclStrings` と `closureOf` の対象である。完成表側の支持、名前の写しと実 lookup の対応、仮定側と未知名の扱いは L.06 の接続範囲である。
