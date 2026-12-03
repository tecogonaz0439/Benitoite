# R40-L.04x1 の実装の結果

2026-11-19。基準 B_WORK は `4b4c00e52512463dc49eb94a97729abfa8423f1c`、作業末の HEAD も同じである（git の書き込み操作をしていない）。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`L/` は `<repo>/formal/Benitoite/Release/Refinement/` の略である。担当は Claude（Opus 5.5 のサブエージェント）。外側の所要は約12分（17:21〜17:33。共有ロックの待ちは合計約1分）。

J-R40-2 の案 A に従い、`String.byteLength`・`String.characterCount`・`Bytes.length`・`Bytes.fromList`・`Bytes.toList` の下層の精密な署名と、全ての型付き入力に対する応答の定理を新しい下層のモジュールに置いた（「1」の側）。合成表の p125・p129・p135・p295・p298 は `source7` のまま変えていない。参照先の切り替え・5ファイルの行ごとの場合の接続・実表と実入口の確認は R40-L.04x2 で行う。この単位だけで Rust の R40.31 を起動しない。

## 1. 変更したファイル

| ファイル | 内容 |
|---|---|
| `L/StandardBytesPreciseResponse.lean`（新規、362行） | 5名の精密な述語・署名・依存列の具体化、全入力の応答 `response`、δ を通常の行と共有する表 `table`、`table_response`、下層の表の依存列の `example … := rfl`（5名と、他の名前が `none` の1件） |
| `<repo>/formal/Benitoite.lean`（1行追加） | 新しいモジュールを既定 build に含めるための import。合成表から参照されるのは 04x2 の後なので、それまでは根から import しないと既定 build が検査しない |
| [axioms.lean](axioms.lean)（新規） | A-L の24件 |
| 本書 | 実装・検査・監査と申し送りの記録 |

既存のファイルの定義・定理は変えていない（`git diff --stat` は `formal/Benitoite.lean | 1 +` だけ）。`Surface/` の規則のファイル、合成表のファイル、既存の通常の行の照合（`StandardCollectionModel`）は触っていない。

### 1.1 5名の精密な署名

`.var 0` は結果、`.var 1` は唯一の引数である。引数の名前と型は通常の行（`StandardBytesResponse.API.names`・`API.inputs`）と同じで、`names_eq`・`inputs_eq` で示した。宣言（`crates/benitoite/src/prelude/stdlib/Bytes.bnt`・`String.bnt`）の引数名 `bs`・`b`・`s` とも一致する。

| 名前 | 表層の字面 | Lean の述語（`predicate`） |
|---|---|---|
| `String.byteLength` | `(s: String) -> Integer{r \| r = String.byteLength(s)}` | `.eq (.var 0) (.measure .stringBytes (.var 1))` |
| `String.characterCount` | `(s: String) -> Integer{r \| r = String.characterCount(s)}` | `.eq (.var 0) (.measure .stringCharacters (.var 1))` |
| `Bytes.length` | `(b: Bytes) -> Integer{r \| r = Bytes.length(b)}` | `.eq (.var 0) (.measure .bytesLength (.var 1))` |
| `Bytes.fromList` | `(bs: List[Byte]) -> Bytes{r \| Bytes.length(r) = List.length(bs)}` | `.eq (.measure .bytesLength (.var 0)) (.measure .listLength (.var 1))` |
| `Bytes.toList` | `(b: Bytes) -> List[Byte]{r \| List.length(r) = Bytes.length(b)}` | `.eq (.measure .listLength (.var 0)) (.measure .bytesLength (.var 1))` |

等号の向きは前例に揃えた。三つの長さは `List.length`（R40-L.03a の `r = L(xs)`）、二つの変換は `String.fromCharacters`（R40-L.12a の、結果の測度を左に置く形）と `Map.toList`（signatures.md の `List.length(r) = Map.size(m)`）である。Rust の R40.31 はこの表の述語を読んで宣言を書く（units.md 群 F の「署名は群 L の Lean の行の述語を読んで書く」）。

### 1.2 応答の証明の要点

- δ は通常の行と同じ（`table_delta : (table base).delta = (StandardBytesResponse.table base).delta := rfl`）。署名だけを精密にする。
- 三つの長さは `countReply` の実際の整数の変換から等号を示す。Integer に収まらない長さの停止（`.err "length does not fit Integer"`）は停止のまま残し、正常値へ変えていない。入力へ新しい長さの上限を仮定していない。
- `Bytes.length`・`Bytes.toList` の観測は `Observation.measure .bytesLength` が要求する「全ての byte が255以下」を、型付けの反転 `inv_bytesV` から得る（通常の行と同じ根拠）。仮定として足していない。
- `Bytes.fromList` の δ が使う byte 列の読み取り（`StandardBytesResponse` の非公開の `byteValues`）は、別のモジュールから名指しできない。Lean 4.34.1 は `open private … from …` の構文を受けず（`unexpected token 'private'`）、同じ字面の写しと `bytesListDelta` の定義上の一致も記号の列の上では `rfl` で示せなかった。そこで `fromList_reader`（読み取りの関数を存在の証人として取り出し、δ との関係を単一化で、nil と cons の等式を構成子の上の定義の展開で示す）を置いた。既存のファイルは変えていない。
- 正常値の篩は `StandardHeadTail.refine_value` と、閉じた観測の等号を真にする補助 `eq_true` で示した。評価不能・失敗を真として返す形は無い（`evalWith` が `some true` を返すことを両辺の観測から示している）。

## 2. 完了条件と検査

`<locked-lake>` は `LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks <main-repo>/private/tools/lean/lake-locked.sh claude` の略である。全て `<repo>/formal/` で実行した。

| 検査 | `<locked-lake>` の引数 | 結果 |
|---|---|---|
| 最初の build | `build` | 終了0、`[lake-locked] wait=0s run=0s rc=0`。依頼文では `.lake` が無いとされていたが、R40-L.12a・.12b の生成物が既にあった |
| 単独（途中） | `env lean -M 12288 Benitoite/Release/Refinement/StandardBytesPreciseResponse.lean` | 計11回（ロックの記録で数えた）。終了1は5回で、`open private` の構文（2回。2回目は誤りの行を読み直すための再実行）、写しの `rfl`、`rename_i` の取り違え、下記の意図した誤りである。各回で直した。最終の成功は `[lake-locked] wait=0s run=1s rc=0` |
| 例が検査されていることの確認 | 同上（一時的に `String.byteLength` の依存列を文字数の測度にした誤った `example` を足した） | 期待どおり終了1、`StandardBytesPreciseResponse.lean:364:2: error: Type mismatch`。足した行を外して元に戻した |
| 作業末の既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。lake 終了0。下記 |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.04x1/axioms.lean` | 済み。終了0、`[lake-locked] wait=0s run=1s rc=0`。第3節 |

作業末の既定 build の出力（抜粋）:

```text
✔ [2551/2553] Built Benitoite.Release.Refinement.StandardBytesPreciseResponse (1.1s)
Build completed successfully (2553 jobs).
[lake-locked] wait=0s run=5s rc=0
        5.53 real         2.85 user         1.54 sys
          2558623744  maximum resident set size
```

| build | lake の終了 | 外側の所要 | ロックの待ち | 最大常駐量 |
|---|---:|---:|---:|---:|
| 作業末 | 0 | 5.53秒（`time` の real） | 0秒 | 2,558,623,744 バイト（2.383 GiB。`/usr/bin/time -l` の `maximum resident set size`） |

新しいモジュールは合成表から参照されないので、build は新しいモジュールと根だけを作り直す増分の build である。ログに `: error` の診断は0件（`grep -c` で確認）。`error` の語を含む行は、既存のファイルの未使用の simp の引数の警告の本文だけである。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 作業末の build | 281,194 | `e225468f57b20a3734e9a8780176dd15ad70e61f60fed275a10006d8720a8f4e` |
| A-L | 2,732 | `5bd79b2a4b5a8838ccd7964d20b31f951c9872fce4c3023cc2a5ae4406cc653e` |

## 3. 公理と言明の監査

[axioms.lean](axioms.lean) の24件（新しい定義・定理13件、主な定理10件、`checkProgramAccepted_sound`）について、監査ファイルの `#print axioms` の名前の列と出力の名前の列を Python で照合し、24/24 で一致した。出力中の公理は `propext`・`Classical.choice`・`Quot.sound` だけである（`predicate` は公理に依らない。`argName`・`input`・`signature`・`lookup` などは `propext` だけ）。

```text
'Benitoite.Release.Refinement.StandardBytesPreciseResponse.response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardBytesPreciseResponse.table_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```

- `Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` は B_WORK と差が無い（`git diff --quiet` が終了0）。
- 新しいファイルに `sorry`・`axiom`・`unsafe`・`open private` は無い（`grep` が一致なしで終了1）。`git diff --check` は終了0。
- 新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。既存の定理を変えていない。
- 共通の指示10の対象である Rust のソースと examples は差分が無く、写す行は0件である。

## 4. 試験の作成時の関門

共通の指示8に従い、test-audit の四つの問いを文のまま写す。Rust の試験は加えていない。Lean の `example … := rfl`（下層の表の依存列）を5件と、他の名前が `none` の1件を加えた。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 5名の正常な結果が入力との長さの関係（三つの長さは入力の測度に等しい、`fromList` の byte 数は元の列の長さ、`toList` の長さは元の byte 数）を満たす契約を、全入力の応答の証明で守る。`example` は、下層の表がその述語の依存列を返すことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** バイト数と文字数の測度を取り違える、`Bytes.length` と `List.length` の向きを逆にする、δ が要素を落とす・加える、表が別の署名を返す場合に、証明か `example` が成立しなくなる。取り違えは第2節の意図した誤りで実際に失敗することを確かめた。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の `StandardBytesResponse.response` は基の型だけを、`relation` は値の関係を篩でなく別の命題として保証する。精密な篩の型付けは今回の `response` だけが示す。実表と実入口の例は 04x2 に置き、ここでは重ねていない。5名は一つの `API` の型で場合分けし、準備（引数の取り出し・依存列の具体化）を共有した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。`StandardBytesResponse` の非公開の `byteValues` を公開へ広げず、`fromList_reader` で δ の展開から読んだ。追加した署名・定理・表は 04x2 が合成表へ接続するための定義である。

## 5. 計画との対応と申し送り（R40-L.04x2 へ）

- 依頼文の写しと `units-lean.md` の当該の節は一致した。signatures.md と judgments.md に5名の述語の字面は無かったので、第1.1節の表を前例に揃えて決めた。R40.31 と 04x2 はこの表を正として読む。
- 「触るファイル」は単位の節に明記が無い。R40-L.12a の節（「`L/StandardStringOrdinaryResponse.lean`（又は新しい下層のモジュール）」）に倣い新しい下層のモジュールにし、既定 build に含めるため根の `Benitoite.lean` に import を1行足した。04x2 で `StandardModelSignatures.lean` が import した後は、根の import を残しても外してもよい（取りまとめが決める）。
- 04x2 の接続先: `Primitive.provider` の p125・p129・p135・p295・p298 を `source7`（`StandardBytesResponse.table signatureBase`）から `StandardBytesPreciseResponse.table signatureBase` へ、`Primitive.signature` を `StandardBytesPreciseResponse.signature .bytesFromList` などへ切り替える。`source7` を使う行はこの5つだけなので、切り替えの後は `source7` の定義が使われなくなる。δ の一致は `table_delta`（`rfl`）で示せる。
- 応答の接続: `StandardModelCollectionRows.lean:70` は今 `StandardBytesResponse.related_response` を使っている。新しい行は `StandardBytesPreciseResponse.response`（又は `table_response`）へ接続する。R40-L.12b と R40-L.03a では、`Surface/PredicateSimulationFixedProviders.lean` の該当の枝と `StandardModelCoreBodies.lean`（通常の本体が通常の署名との完全一致を要する箇所）にも追随が要った。04x2 で build-01 の失敗に備えて見込みに入れる。
- 実入口の例（四条件の (4)）: 5名はどれも型引数を持たず、`PredicateCalls.apiOfName` の対象外（`none`）である。R40-L.12b の知見どおり、例では5名それぞれの `PredicateCalls.apiOfName "<名前>" = none` の `rfl` の補題を `cbv_eval` に登録する。リテラルの列（`Bytes.fromList(bs: [...])`）の長さの事実は呼び出しの結果を閉じるときに渡らない（R40-L.12b 第9.3節）ので、受理の例は引数の篩の形（`bs: List[Byte]{v | List.length(v) = 3}`）にし、リテラルの列は拒否の例にだけ使うと Rust の R40.31 と同じ入力にできる。逆変の位置の組（callback の引数の篩が先行する引数のスロットを参照する形）も置く。入力は R40.31 の `refinement_domains` の行と同じにし、両方の results.md に書く。
- 控え: `<main-repo>/work/m014/r40-lean/checkpoints/R40-L.04x1-01.patch`・`-02.patch`（新規ファイルを `git diff --no-index` で追記。同じ内容、21,024バイト、SHA-256 `12a1ca736b395cdf6019cdbac83b066b71fe0da3a5da1801d3288ac16c39a2ac`）。改造の記録は控えに依存しない。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L だけとした。共通の指示の `check.sh --level work`、Rust の試験、全比較は実行していない。標準のソースを変えていないので `gen_skill` は対象外である。
