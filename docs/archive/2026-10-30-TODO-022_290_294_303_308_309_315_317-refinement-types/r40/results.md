# R40-plan の試行と検査の記録

2026-11-18。R40 の詳細の下書き（[detail.md](detail.md)）を作る間に行った試行と検査を記す。基準は `922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0`（`git rev-parse HEAD` の出力。R30 を閉じた取り込み）。作業ディレクトリは `<repo>`（ブランチ `m014/r40-plan`）、一時の作業場所は `<tmp>`。git の書き込み操作、Lean のビルド、サブエージェントの起動はしていない。書いたのは本改造の `r40/` の下だけである。

## 1. ビルド

| コマンド | 終了状態 | 外側の時間 |
|---|---|---|
| `CARGO_TARGET_DIR=<tmp>/target cargo build -p benitoite --bin benitoite`（`<repo>` で実行） | 0 | 65 秒（cargo の表示 `Finished dev profile ... in 1m 05s`） |

ビルド先は `<tmp>/target` で、`<repo>/target` を作っていない。開始前のディスクの空きは 37 GiB（`df -h /`）。

## 2. 方式の確認の試行

`<tmp>/trials/` に置いた入力を、上のビルドの `benitoite check <file>` で検査した。入力は本書に要点を写し、`<tmp>` を出どころにしない。結果は detail.md 第7節の「確かめた形」の根拠にする。

| 入力 | 内容 | 結果 | 読み |
|---|---|---|---|
| t1 | `type NE[T] = List[T]{xs \| 0 < List.length(xs)}` の別名、`first[T](xs: NE[T]) -> T` を `match xs with case [h, ..rest] -> h`、`bind ys: NE[Integer] <- [1, 2]` | 別名と `first` の本体は受理。`[1, 2]` を `NE[Integer]` へ束縛する行が E0474（the refinement condition is not satisfied） | 篩付きの別名と型引数の組合せは書ける。リストのリテラルの長さの事実が処理系に無い（t7 で確認） |
| t2 | `record Span low: Integer high: Integer{h \| low <= h} end record` と、`if a <= b then Result.Ok(Span(low: a, high: b))` | 受理（診断なし） | R10 の欄の依存する record を、比較の枝の事実で構築できる |
| t3 | t2 の Span を、`Refinement.check(value: b)` に期待型 `Result[Integer{h \| a <= h}, Refinement.CheckError]` を付けて検査し、`Ok(h)` の枝で `Span(low: a, high: h)` を作る | 受理（診断なし） | Codec の decode の後処理を `Refinement.check` で書く形（第7節 A3）が、局所の値 `a` を参照する期待型で書ける |
| t4 | `function h[T](xs: List[T]) -> Option[T]{o \| not Option.isNone(o) or List.length(xs) = 0}` | E0469（a function call）。`Option.isNone(o)` を篩の中で使えない | 標準の data の構成子の判定（Lean の `Pred.constructorIs`）を、標準の署名の中に書く綴りが無い（第7節 A2） |
| t5 | 利用者の `data Shape Circle(Integer) Square(Integer)` と `s: Shape{v \| Shape.isCircle(v)}`、同じファイルの `Option[T]{o \| not Option.isNone(o)}` | `Shape.isCircle` の行は受理。`Option.isNone` の行は E0469 | 生成する構成子の判定（U02 R9(a)）は利用者の data にだけある。Option の既存の手書きの `isNone`・`isSome` は判定へ写らない |
| t6 | `List[T]{v \| 0 < List.length(v)}` を受けて `List.tail` の `Some(ys)` を `List[T]{r \| List.length(r) = List.length(xs) - 1}` で返す | 両方の腕が E0474 | 今の `List.tail` の署名に長さの関係が無い（R40 で精密な署名へ変える前の状態） |
| t7 | `bind a: List[Integer]{v \| List.length(v) = 2} <- [1, 2]`、`String{v \| String.byteLength(v) = 3} <- "abc"`、`Integer{v \| 0 <= v and v <= 10} <- 3` | リストの行だけ E0474。String と Integer の行は受理 | 文字列と整数のリテラルの事実はあるが、リストのリテラルの長さの事実は無い（分岐する判断 J-R40-5） |
| t8 | `List.prepend(xs: xs, x: 1)` を `List[Integer]{v \| 0 < List.length(v)}` で返す | E0474 | `List.prepend` に長さの契約が無い。Lean の合成表にも精密な署名の行が無い（第4節、J-R40-2） |
| t9 | `function n[T](xs: List[T]) -> Integer{r \| r = List.length(xs)}` が `List.length(xs)` を返す | E0474 | 関数の結果と measure の等号が事実にならない。Lean の p262 も通常の署名（J-R40-2） |
| t10 | 利用者のファイルで `Integer{r \| Range.minimum(c) <= r}` を結果型に書く | E0469（a function call） | R11 の公開の射影が処理系に無い（R40.13） |
| t11 | 別のモジュール `NE.bnt` の `public type NonEmpty[T] = List[T]{xs \| 0 < List.length(xs)}` と `first[T](value: NonEmpty[T]) -> T`（本体は `case [h, ..rest] -> h`）。`main.bnt` で `match xs with case [] -> 0 case [h, ..rest] -> NE.first(xs)` | `NE.bnt` は受理。`main.bnt` の cons の腕の呼び出しが E0474。腕の外の `NE.first(xs)` も E0474（期待どおりの拒否） | 篩付きの公開の別名をモジュールをまたいで使える。cons のパターンの非空を義務の判定に使えない |
| t12 | 同じファイルで `need(xs: List[Integer]{v \| 0 < List.length(v)})` と総称の `needG[T]` を、`case [h, ..rest] ->` の腕で `xs` に呼ぶ | 両方 E0474 | 総称・モジュールの境に依らず、cons のパターンの非空を義務の判定に使えない（detail.md 第3.3節・第7節 A8、R40.06a） |

## 3. 数え直しの台本

第2節の件数は、`crates/benitoite/src/prelude/stdlib/` の各ファイルに `grep -cE '^public function'`・`'^function'`・`'^(public )?(data|record)'`・`'^implement'` と、`@builtin` の行の直後の `public function` を数えたものである（[inventory.md](inventory.md) の冒頭）。Lean の合成表の行は `formal/Benitoite/Release/Refinement/StandardModelSignatures.lean` の `Primitive.name` の腕（p001〜p459）と `StandardModelDeclarations.lean` の `Body` の名前の腕（`.b001`〜`.b130`。名前の腕は二つの関数にあり、計260行）を読んだ。義務の行は `sed -n '208,389p' plan.md | grep '^| O' | grep -c R40` で 22、そのうち「受け持つ段・作業」の欄に R40 を含む行も 22 と数えた。

## 4. 走らせていない検査

work・stage の検査、Lean のビルド、全比較、性能の測定は行っていない。本書は下書きであり、実装の完了や検査の成功を表さない。

## 5. 外側の時間

開始 2026-11-18 21:19、終わり 21:53（JST）。外側の時間は約34分（読み・試行・書き出しを含む。待ちはビルドの65秒だけ）。一時のビルド先（`<tmp>/target`、3.1 GiB）は終わりに消した。作業木の変更は `r40/` の下の7ファイルだけである（`git status --short` の出力は `?? docs/…/r40/` の一行）。

## 6. 再開1（RV-R40-plan の処置）の確かめ

2026-11-18 22:18〜22:45（JST）。基準は `752caf7dd76d8edd59c87e6aadf55bb8b4023cc4`（`git rev-parse HEAD`）。処置の表は [RV-R40-plan-handling](../reviews/RV-R40-plan-handling.md)。git の書き込み操作、Lean のビルド、処理系のビルドはしていない（最初の下書きのビルド先は消してある）。この節の確かめは全てファイルを読んだ結果で、プログラムを実行した結果ではない。

### 6.1 読み直した定義

| 確かめた主張 | 読んだ場所 | 結果 |
|---|---|---|
| `unified_same_tel` は二つの契約の依存列の等号だけを示す | `L/PublicNames.lean:78` | そのとおり |
| `.b032`（`NonEmptyList.tail`）は通常側の本体 | `L/StandardModelDeclarations.lean` の176・308・441行 | 本体は `StandardOrdinaryCoreProgram.program.defs "NonEmptyList.tail"`、精密側の印は `false` |
| 精密側の印が `true` の本体 | 同ファイル277行からの表 | b092〜b111 だけ。b086〜b091（`Internal.*`）と b129・b130 は `false` |
| 組込みの参照先 | `L/StandardModelSignatures.lean:1071`（`Primitive.provider`）と1003〜1068行（`source*`） | p255・p260・p267 は `source0`、p271・p277・p288・p292・p076 は `source1`、p256・p261〜p263・p265 は `source9`、p273〜p276・p278・p284・p290・p291・p293 は `source22`、p295・p298・p125・p129・p135 は `source7`、p377 は `source25` |
| `Row.projected` は Boolean の判定の行 | `S/PredicateProjectionSpec.lean` の `Projection.result` | そのとおり |
| 篩の中の関数の写し | `S/Basic.lean:509` の `Program.lookupFun`、`S/PredicateAccessorTargets.lean:30`、`S/Predicates.lean:55` の `fieldTermOf` | 通常の定義を先に引き、定義の無い欄の取り出しだけを欄へ写す。`fieldTermOf` の呼び手は定義と `example` だけ（`grep -rln fieldTermOf L/` は `S/Predicates.lean` の一件） |
| 安全な入口の本体 | `L/StandardSafeBodies.lean:116`、`L/StandardSafeAccess.lean:11` | `safeGetBody`・`sameLengthBody` は `%List.getFront` を呼ぶ。`frontSig` は篩の無い `(xs: List[T], index: Integer) -> T` |
| リストのリテラル | `S/CheckInfer.lean:499` | `.list` は篩付きの List の期待型に `E_ListRefined` を作る |
| 乱数の契約 | `std/IO/Random.bnt:21`、`grep -c Random L/StandardModelSignatures.lean` | `nextInteger` は上端を含まない篩の無い `Pair`。合成表に Random の語は0件 |
| 在庫の欄の読み出し元 | `examples/derive_inventory/mod.rs:149`・`343` 以降、`src/typeck/decls.rs:2491` 以降 | 欄の型は `adt.ctors.first().fields`、篩は `record_field_types`・`record_refinements`。target は `Item::Record` だけ |
| 交換の書き出しの篩 | `tests/desugar_export/exchange.rs` の961・2422・2924〜2928行、`tests/desugar_export/named.rs:463` | 篩付きの型・`RefineCheck` を断り、record の篩で panic。`export_generated_record_property` は `People.bnt` を書き出す |
| 有限基底の費用 | `tools/derive/type_graph.py:116`〜 | Option・List・Map の費用は0 |
| 縮小の組立て | `tools/derive/derive.py:1043` 付近 | `generate_property` の中 |
| 領域別の試験の名前 | `grep -n '^fn o' tests/refinement_domains.rs` | `o124_integer_widths_and_signs` 等が存在する |
| 腕の事実の対象 | `src/typeck/refine_ctx.rs:1133` | `TermVar::ArgSlot` で、外側の束縛と同一視しない |

### 6.2 実績の数え直し

effort-ledger.md の `| 2026` で始まる行を、二列目に段の名前（`R30`・`R10b`）を含み、三列目の担当が Codex（又は DeepSeek）の行に絞り、五列目の外側の時間を「N 秒」「約N時間M分」「約N分」の順に読んで合計した。

```text
python3 -I -c '<台本。re で「([\d,]+)\s*秒」、次に「約?(\d+)時間(\d+)?分?」、次に「約?(\d+)分」を読む>'
R30  Codex 66 行 計 60054 秒（16.68 時間、平均 910 秒）。種類で分けると 実装・処置 63 行 57535 秒、Lean 2 行 2135 秒、レビュー 1 行 384 秒（再開2で訂正: 「Lean 2 行」は二列目に Lean の語を含む Rust の作業 R30.33 の一回目 888 秒と R30.35 の 1,247 秒で、実装担当は 65 行 59,670 秒。第8.4節）
R10b Codex 37 行（約 29.4 時間）、DeepSeek 74 行（約 34.8 時間）
R30 の Lean L1（設計と D1〜D4f、Codex、10 行）: 883+4625+1912+1985+4744+1132+695+1318+1671+2294 = 21259 秒
```

種類の分け方（実装・処置、Lean、レビュー）は二列目の語による機械的な分類で、行の中身を一つずつ確かめたものではない。最初の下書きの 41,713 秒は、時間の欄を「秒」で終わる形だけ読んだ awk の集計の誤りであった。

### 6.3 文書の検査

| 検査 | 結果 |
|---|---|
| r40/ と reviews/RV-R40-plan-handling.md の相対リンクの存在（Python で Markdown のリンクの行き先を抜き出して `os.path.exists`） | 下の第7節 |
| 手元の絶対パス・`work/`・`private/`・機械の名前の混入（grep） | 下の第7節 |
| 古い単位の番号（R40.01・.05・.06、R40-L の旧の番号）の残り（grep） | 経緯の説明の行を除き0件 |

## 7. 再開1の終わりの検査と時間

| 検査 | 結果 |
|---|---|
| 相対リンクの存在（r40/ の全 `.md` と `reviews/RV-R40-plan-handling.md`） | 切れ 0 件 |
| 手元の絶対パス・一時の場所・機械の名前・`work/`・`private/`・docs/todo へのリンク（grep） | 0 件 |
| 大きさ | detail.md 約84 KB、units.md 約82 KB（どちらも 100 KB 未満） |
| 作業木の変更 | `r40/` の7ファイルの変更と `reviews/RV-R40-plan-handling.md` の新規だけ（`git status --short`） |

外側の時間は 22:18〜22:45（JST）、約27分（読み直し・数え直し・書き直しを含む。ビルドの待ちは無い）。

## 8. 再開2（RV-R40-plan-2 の処置）の確かめ

2026-11-18 23:20〜23:36（JST）。基準は `18c3237cfdabe275540947f96ce45047720d910a`（`git rev-parse HEAD`）。処置の表は [RV-R40-plan-handling-2](../reviews/RV-R40-plan-handling-2.md)。git の書き込み操作、Lean のビルド、処理系のビルドはしていない。

### 8.1 精密にする標準の関数の参照候補（字面による棚卸し）

台本は [plan-scripts/reach.py](plan-scripts/reach.py)（Python。`python3 -I docs/…/r40/plan-scripts/reach.py <repo>`、終了0）。四つの入力の集合のソースで、各関数の完全な綴り（`List.map` など。正規表現 `\bModule\.name\b`）を含むファイルの数を数えた。

- corpus: `crates/benitoite/testdata/**/*.bnt`（`.formatted` を除く）。ignored の `export_desugar_corpus` が書き出し、`scripts/check-formal.sh`（R50 の F-CONN）が走らせる。
- desugar_export の通常の試験: `tests/desugar_export.rs`、`tests/desugar_export/**/*.rs`・`*.bnt`。
- `tests/coverage_export.rs`。
- derive の例: `tools/derive/examples/*.bnt`（`export_generated_record_property` が `People.bnt` を書き出す）。

字面による参照候補の棚卸しであり、到達の上限ではない（再開3で訂正。RV-R40-plan-3 の所見3）。この集合は生成器の入力（`generate_formal` の型板）を含まず、別名の展開や型推論で型に現れる篩も数えない。通常の交換試験の入力源の列挙は第10.1節、篩の現れる出力の位置の確認は R40.35c・.36 の試験で行う。

| 関数 | corpus（testdata、ignored の export_desugar_corpus。F-CONN） | desugar_export の通常の試験（*.rs の入力と同梱の .bnt） | coverage_export | derive の例（export_generated_record_property が書き出す） |
|---|---:|---:|---:|---:|
| List.head | 4 | 0 | 0 | 0 |
| List.tail | 3 | 0 | 0 | 0 |
| List.append | 6 | 0 | 0 | 0 |
| List.length | 42 | 1 | 0 | 0 |
| List.map | 31 | 1 | 0 | 0 |
| List.filter | 16 | 0 | 0 | 0 |
| List.at | 1 | 0 | 0 | 0 |
| Map.toList | 5 | 0 | 0 | 0 |
| Map.fromList | 16 | 0 | 0 | 2 |
| Map.map | 1 | 0 | 0 | 0 |
| Map.filter | 1 | 0 | 0 | 0 |
| Set.toList | 3 | 0 | 0 | 0 |
| Set.fromList | 11 | 0 | 0 | 0 |
| Set.map | 1 | 0 | 0 | 0 |
| Set.filter | 1 | 0 | 0 | 0 |
| Range.checkInteger | 1 | 9 | 0 | 0 |
| Range.checkLength | 2 | 1 | 0 | 0 |
| Range.checkIndex | 2 | 1 | 0 | 0 |
| Range.minimum | 1 | 2 | 0 | 0 |
| Range.maximum | 1 | 2 | 0 | 0 |
| Range.value | 1 | 9 | 0 | 0 |
| Range.lengthMinimum | 0 | 1 | 0 | 0 |
| Range.lengthMaximum | 0 | 1 | 0 | 0 |
| Range.checkedLength | 0 | 1 | 0 | 0 |
| Range.lengthValues | 0 | 1 | 0 | 0 |
| Range.indexValue | 0 | 1 | 0 | 0 |
| Range.indexValues | 0 | 1 | 0 | 0 |
| Range.get | 0 | 1 | 0 | 0 |
| Range.getFrom | 0 | 0 | 0 | 0 |
| NonEmptyList.fromList | 2 | 1 | 0 | 0 |
| NonEmptyList.toList | 0 | 1 | 0 | 0 |
| NonEmptyList.head | 0 | 1 | 0 | 0 |
| NonEmptyList.tail | 0 | 1 | 0 | 0 |
| NonEmptyList.map | 0 | 1 | 0 | 0 |
| Property.integer | 0 | 1 | 0 | 1 |
| Property.listOfLength | 0 | 0 | 0 | 0 |
| Property.stringOfLength | 0 | 0 | 0 | 0 |
| Property.refineShrinker | 0 | 0 | 0 | 0 |
| List.isEmpty（群F） | 2 | 0 | 0 | 0 |
| List.prepend（群F） | 3 | 0 | 0 | 0 |
| List.concatenate（群F） | 2 | 1 | 0 | 0 |
| List.reverse（群F） | 4 | 0 | 0 | 0 |
| Bytes.fromList（群F） | 4 | 1 | 0 | 0 |
| Bytes.toList（群F） | 2 | 0 | 0 | 0 |
| Bytes.length（群F） | 4 | 0 | 0 | 0 |
| String.byteLength（群F） | 9 | 0 | 0 | 0 |
| String.characterCount（群F） | 18 | 1 | 0 | 0 |
| String.fromCharacters（群F） | 1 | 0 | 0 | 0 |
| Map.size（群F） | 5 | 0 | 0 | 0 |
| Map.set（群F） | 5 | 0 | 0 | 0 |
| Map.remove（群F） | 1 | 0 | 0 | 0 |
| Map.keys（群F） | 4 | 0 | 0 | 0 |
| Map.values（群F） | 4 | 0 | 0 | 0 |
| Set.size（群F） | 3 | 0 | 0 | 0 |
| Set.add（群F） | 1 | 0 | 0 | 0 |
| Set.remove（群F） | 1 | 0 | 0 | 0 |
| Set.union（群F） | 1 | 0 | 0 | 0 |
| Set.intersection（群F） | 1 | 0 | 0 | 0 |
| Set.difference（群F） | 1 | 0 | 0 | 0 |

### 8.2 読み直した定義

| 確かめた主張 | 読んだ場所 | 結果 |
|---|---|---|
| 標準の宣言の書き出し | `tests/desugar_export/exchange.rs:3454` の `named_stdlib_declarations`、3525行の `assert!(s.outside.is_empty(), "unsupported stdlib signature …")` | 参照された標準の関数の `decl_types` の Scheme を `s.header` で出し、版の外があれば止まる |
| 篩型の扱い | 同ファイル 905〜916・961行 | 演算子の結果の関係だけを基の型で読み、他の `Ty::Refined` は版の外 |
| 組込みの表の書き出し | `tests/desugar_export/builtins.rs:323`・`540` | 使われた組込みの型を出し、版の外があれば止まる |
| `List.map` の宣言の書き出しの試験 | `tests/desugar_export/named.rs:351` | `named_stdlib_declarations` の結果の header の欄を確かめる |
| 全 corpus の書き出し | `tests/desugar_export.rs:658`（`#[ignore = "formal: …"]`） | `testdata/` の全てを書き出す |
| Lean の交換の層の篩型 | `formal/Benitoite/Exchange/Syntax.lean:70`・`110`、`Exchange/Refined.lean`・`RefinedJson.lean` | `{"refined":{"base","predicate"}}` を符号化・復号する |
| 篩の注釈の検査の経路 | `S/Syntax.lean:8`、`S/CheckFormation.lean:34` の `declaredTerm` | `.field` は `declaredTerm` と `fieldCheck` で検査し、`Program.lookupFun` を通らない |
| `fromCharacters` | `std/String.bnt:83`、`L/StandardModelSignatures.lean` の p309 | 通常の `List[Character] -> String`、参照先は `source5` |
| 標準の束縛の取得 | `src/resolve/mod.rs:244` の `ResolveOutput::stdlib` | 完全名から `BindingId` を引く |
| 既存の組込みの型 | `src/builtins/table.rs:1061` の `builtin_scheme` | ソースに宣言の無い項目だけを文脈なしで作る |
| 在庫の版の行 | `crates/benitoite/examples/derive_inventory/mod.rs:503` | `json!({"version":4,…})` |
| 台帳の Lean の語の行 | `effort-ledger.md` の1143行（R30.33 の一回目 888 秒）・1162行（R30.35 の 1,247 秒） | どちらも Rust の作業 |

### 8.3 単位 ID の突き合わせ

台本は [plan-scripts/ids.py](plan-scripts/ids.py)（`python3 -I docs/…/r40/plan-scripts/ids.py docs/…/r40`、終了0）。この台本が確かめるのは、対象の表記（`R40.nn…`・`R40-L.nn…` と `・.nn` で続く省略形）についての ID の存在照合だけであり、依存の向き・取り込みの順・証拠のパスの正しさは確かめない（再開3で限定した。RV-R40-plan-3 の所見6）。units.md の `###` の見出しと、群 F・群 L の表の行の先頭で定義した単位 ID（71）を集め、units・detail・checks・obligations・signatures・inventory の全ての行から `R40.nn…`・`R40-L.nn…`（`・.nn` で続く省略形も展開）を抜き出し、定義に無いものを数えた。

| 回 | 定義に無い参照 | 処置 |
|---|---|---|
| 1回目 | 8種類（R40-L.01a・.02b・.03・.04・.08・R40.06 と、群名・経緯の R40-L.01・R40.01） | 分割後の名前（.01a1・.01a2、.02b1・.02b2、.03b1〜.06x2、.04x2、.08a〜.08c、.06b・.06c）へ直した |
| 2回目 | 5種類 | 残りの R40-L.01a・.02b・.08 を直した |
| 最終 | 3種類: R40-L.01（群の名前として「R40-L.01 は必須」など8行）、R40-L.08（再開2の説明の段落の群の名前1行）、R40.01（読みの段で止めた単位の経緯7行） | 群の名前と経緯の参照なので残した。どれも起動する単位の依存の指定ではない |

必須の単位の数を見出しから数え直した。Rust は見出し39のうち、済みの .03・.06a、条件付きの .13・.37、取りまとめの .29 を除く34、Lean は R40-L.00・.03a・.01a1・.01a2・.01b・.01c・.02a・.02b1・.02b2・.11a・.11b の11。detail.md 第6.1節と一致する。

### 8.4 実績の分類の訂正

第6.2節の「Lean 2 行・2,135 秒」は、二列目に Lean の語を含む行を Lean に分けた機械的な分類の誤りで、該当の2行（R30.33 の一回目 888 秒、R30.35 の 1,247 秒）は Rust の作業である。R30 の Codex の 66 行・60,054 秒は、実装担当 65 行・59,670 秒とレビュー 1 行（RV-R30.32）・384 秒に分ける。R30 の Lean L1 は別の 10 行・21,259 秒である（detail.md 第11.2節）。

### 8.5 文書の検査

最後の検査の結果は第9節に書く。

## 9. 再開2の終わりの検査と時間

| 検査 | 結果 |
|---|---|
| 相対リンクの存在（r40/ の全 `.md` と `reviews/RV-R40-plan-handling-2.md`） | 切れ 0 件 |
| 手元の絶対パス・一時の場所・機械の名前・`work/`・`private/`・docs/todo へのリンク（grep、`plan-scripts/` を含む） | 0 件（grep の終了1） |
| 大きさ | detail.md 99,168 バイト、units.md 97,985 バイト（どちらも 100 KB 未満だが近い。次に節を足すときは分ける） |
| 作業木の変更 | `r40/` の6ファイルの変更、`r40/plan-scripts/` と `reviews/RV-R40-plan-handling-2.md` の新規だけ（`git status --short`） |

外側の時間は 23:20〜23:36（JST）、約16分（読み直し・数え直し・書き直しを含む。ビルドの待ちは無い）。



## 10. 再開3（RV-R40-plan-3 の処置）の確かめ

2026-11-19（JST）。基準は `4dd1aebfbdab91ca438b925dedb2de15ea3b8b5d`（`git rev-parse HEAD`）。処置の表は [RV-R40-plan-handling-3](../reviews/RV-R40-plan-handling-3.md)。git の書き込み操作、Lean のビルド、処理系のビルドはしていない。

### 10.1 通常の交換試験の入力源と、R40 が変える型・関数の使用

台本は [plan-scripts/positions.py](plan-scripts/positions.py)（`python3 -I docs/…/r40/plan-scripts/positions.py <repo>`、終了0、外側の時間 0.4 秒）。`tests/desugar_export.rs`・`tests/coverage_export.rs`・`tests/desugar_export/**/*.rs` の中の直接の文字列、`include_str!` で読むファイル（同梱と同梱の外）、`tests/desugar_export/` の同梱の `.bnt`、パスで読むファイル（derive の例と `coverage_export` の package）、生成器の型板（`tests/random_programs/generator.rs`。`export_interval_identity`・`export_interval_manifest` が `generate_formal` の固定の seed で使う）を種類に分け、利用者の header の `NonEmptyList`（位置 H）と、精密にする関数・群 F の関数の呼び出し（位置 E・T の候補）を字面で数えた。字面による候補の棚卸しであり、到達の上限ではない。型検査の後に出る位置の分類は detail.md 第7.2節、確認は R40.35c の試験で行う。

一回目は、根を `.` で渡したとき `os.path.normpath` が `./` を落として前置きの比較が外れ、同梱の `.bnt` を「同梱の外の `include_str!`」に誤って分けた。根を絶対パスにして直し、走らせ直した（終了0）。下は直した後の出力である（候補の無い入力源は行を出さない）。

| 入力源の種類 | ファイル | 利用者の header に NonEmptyList（位置 H） | 精密にする関数の呼び出し（位置 E・T の候補） | 群 F の関数の呼び出し |
|---|---|---|---|---|
| 直接の文字列（.rs の中のソース） | `tests/desugar_export.rs` | 0 | — | String.characterCount 1 |
| 直接の文字列（.rs の中のソース） | `tests/desugar_export/named.rs` | 0 | List.map 2 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/batch3/control.bnt` | 0 | — | Bytes.fromList 1 |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/batch3/range.bnt` | 0 | Range.minimum 1、Range.maximum 1、Range.value 2 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/batch4/checked-lists.bnt` | 3 | List.length 4、Range.lengthMinimum 1、Range.lengthMaximum 1、Range.checkedLength 1、Range.lengthValues 1、Range.indexValue 1、Range.indexValues 1、Range.get 1、NonEmptyList.fromList 1、NonEmptyList.toList 2、NonEmptyList.head 1、NonEmptyList.tail 1、NonEmptyList.map 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/range.bnt` | 0 | Range.minimum 6、Range.maximum 6、Range.value 30 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeAllArms.bnt` | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeDynamic.bnt` | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeIncrement.bnt` | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeSaved.bnt` | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeValue.bnt` | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/vm-range.bnt` | 0 | Range.value 1 | — |
| パスで読むファイル | `tools/derive/examples/Address.bnt` | 0 | Map.fromList 1 | — |
| パスで読むファイル | `tools/derive/examples/People.bnt` | 0 | Map.fromList 5、Property.integer 1 | — |
| 生成器（固定 seed の生成入力の型板） | `tests/random_programs/generator.rs` | 0 | List.length 6、List.map 1 | — |

入力源の数: {'直接の文字列（.rs の中のソース）': 20, '同梱のファイル（tests/desugar_export の .bnt）': 139, 'include_str! で読む同梱の外のファイル': 5, 'パスで読むファイル': 4, '生成器（固定 seed の生成入力の型板）': 1}
include_str! で読む別のファイル: 33 （うち同梱の外: 5 ）

`include_str!` で読む同梱の外の5ファイル（`testdata/syntax/f02_block_expression.bnt`、`testdata/traits/monad2-minimal.bnt`・`monad2-result.bnt`・`monad2-user.bnt`、`testdata/patterns/p1-character-domain.bnt`）は、R40 が変える型・関数を使わない（表に行が無い）。利用者の header に `NonEmptyList` を書く入力は `batch4/checked-lists.bnt` の3定義だけで、R40.14 の別名の展開で篩付きの header になる（RV-R40-plan-3 の所見1）。

### 10.2 参照候補の台本と ID の存在照合

| 台本 | コマンド | 終了 | 変えたこと |
|---|---|---|---|
| [plan-scripts/reach.py](plan-scripts/reach.py) | `python3 -I docs/…/r40/plan-scripts/reach.py <repo>` | 0 | 冒頭の説明を「字面による参照候補の棚卸し。到達の上限を主張しない」に改めた（数える処理は変えていない。第8.1節の表は同じ） |
| [plan-scripts/ids.py](plan-scripts/ids.py) | `python3 -I docs/…/r40/plan-scripts/ids.py docs/…/r40` | 0 | 群 L を units-lean.md へ、第10節を judgments.md へ分けたので、定義を units.md と units-lean.md から、参照を両者と judgments.md からも集める形にした。説明を「対象の表記についての ID の存在照合だけ」に限った |

ids.py の一回目（直す前）は、群 L の定義を読めず「定義に無い参照」が31種類になった。直した後は、定義した ID が74、定義に無い参照が4種類である。R40-L.01（群の名前、8行）・R40-L.08（群の名前、1行）・R40.01（読みの段で止めた単位の経緯、7行）・R40.35（分割の経緯を書いた再開3の注記、units.md の3行目と detail.md の13行目）で、どれも起動する単位の依存の指定ではない。単位と証拠のパスは分割後の完全な ID で書いた（obligations.md の O080 の `R40-L.01a1〜.02b2`・`r40-l.02b2/results.md`）。

### 10.3 見込みの積み上げ直し

detail.md 第11.1節。Rust は36単位（A8、X5、B10、C3、D7、E3）で 28時間15分〜41時間15分、Lean の必須は12単位で 9時間〜14時間45分、レビューを含めた必ず行う分は 43時間15分〜71時間、推す案の組合せは 56時間30分〜93時間15分（R40-L.08c を含めると上端は 95時間15分）、全て案 A は 61時間〜102時間15分（同 104時間15分）である。済み・残り・判断の三欄は第11節の表のとおり保った。

### 10.4 再開3の終わりの検査と時間

| 検査 | 結果 |
|---|---|
| 相対リンクの存在（r40/ の全 `.md` と `reviews/RV-R40-plan-handling-3.md`、コードのブロックを除く） | 10ファイル、切れ 0 件 |
| 手元の絶対パス・一時の場所・機械の名前・`work/`・`private/`・docs/todo へのリンク（grep、`plan-scripts/` を含む） | 当たりは本書の検査の名前を書いた3行（86・94・219行）だけで、参照は 0 件 |
| 大きさ | detail.md 85,118 バイト、units.md 88,912 バイト（第10節を judgments.md へ、群 L を units-lean.md へ分けた後。どちらも 100 KB 未満） |
| 作業木の変更 | `r40/` の6文書と `plan-scripts/` の2台本の変更、`r40/judgments.md`・`r40/units-lean.md`・`r40/plan-scripts/positions.py`・`reviews/RV-R40-plan-handling-3.md` の新規だけ（`git status --short`） |

この節で時刻を記録したのは 00:26〜00:40（JST）の約14分（見込みの書き直し・台本の直しと実行・検査）である。それより前の処置（処置の文書・群 X と群 L の書き直し・文書の分割）の時間は記録していないので、再開3の全体の外側の時間は取りまとめの台帳の起動と受け取りの時刻を正とする（ビルドの待ちは無い）。


## 11. 再開4（RV-R40-plan-claude の処置）の確かめ

2026-11-19（JST）。基準は `4c9549bee5c61352e459982beffc6eabdcb8a462`（`git rev-parse HEAD`）。処置の表は [RV-R40-plan-handling-4](../reviews/RV-R40-plan-handling-4.md)。git の書き込み操作、Lean のビルド、処理系のビルドはしていない。

### 11.1 positions.py の Checked* の列（N10）

台本 [plan-scripts/positions.py](plan-scripts/positions.py) の冒頭に数え方の限界を書き、利用者の header の `Range.Checked*` の列を足した。`python3 -I docs/…/r40/plan-scripts/positions.py <repo>` は終了0、外側の時間は1秒未満だった。出力は次のとおりである（候補の無い入力源は行を出さない）。

| 入力源の種類 | ファイル | 利用者の header に NonEmptyList（位置 H） | 利用者の header に Range.Checked*（位置 H） | 精密にする関数の呼び出し（位置 E・T の候補） | 群 F の関数の呼び出し |
|---|---|---|---|---|---|
| 直接の文字列（.rs の中のソース） | `tests/desugar_export.rs` | 0 | 0 | — | String.characterCount 1 |
| 直接の文字列（.rs の中のソース） | `tests/desugar_export/named.rs` | 0 | 0 | List.map 2 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/batch3/control.bnt` | 0 | 0 | — | Bytes.fromList 1 |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/batch3/range.bnt` | 0 | 7 | Range.minimum 1、Range.maximum 1、Range.value 2 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/batch4/checked-lists.bnt` | 3 | 4 | List.length 4、Range.lengthMinimum 1、Range.lengthMaximum 1、Range.checkedLength 1、Range.lengthValues 1、Range.indexValue 1、Range.indexValues 1、Range.get 1、NonEmptyList.fromList 1、NonEmptyList.toList 2、NonEmptyList.head 1、NonEmptyList.tail 1、NonEmptyList.map 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/range.bnt` | 0 | 12 | Range.minimum 6、Range.maximum 6、Range.value 30 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeAllArms.bnt` | 0 | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeCall.bnt` | 0 | 1 | — | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeDynamic.bnt` | 0 | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeIncrement.bnt` | 0 | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeSaved.bnt` | 0 | 0 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/rangeValue.bnt` | 0 | 1 | Range.value 1 | — |
| 同梱のファイル（tests/desugar_export の .bnt） | `tests/desugar_export/interval/vm-range.bnt` | 0 | 3 | Range.value 1 | — |
| パスで読むファイル | `tools/derive/examples/Address.bnt` | 0 | 0 | Map.fromList 1 | — |
| パスで読むファイル | `tools/derive/examples/People.bnt` | 0 | 0 | Map.fromList 5、Property.integer 1 | — |
| 生成器（固定 seed の生成入力の型板） | `tests/random_programs/generator.rs` | 0 | 0 | List.length 6、List.map 1 | — |

入力源の数: {'直接の文字列（.rs の中のソース）': 20, '同梱のファイル（tests/desugar_export の .bnt）': 139, 'include_str! で読む同梱の外のファイル': 5, 'パスで読むファイル': 4, '生成器（固定 seed の生成入力の型板）': 1}
include_str! で読む別のファイル: 33 （うち同梱の外: 5 ）

利用者の header に Checked* を書く入力は、`batch3/range.bnt`・`batch4/checked-lists.bnt`・`interval/range.bnt`・`rangeCall.bnt`・`rangeValue.bnt`・`vm-range.bnt` の6ファイルである。これらを書き出す既存の交換試験を R40.36 の完了条件に名指しした（N5）。

### 11.2 読み直した定義（N1・N2・N3・N5・N7・N8）

| 対象 | 場所 | 読んだこと |
|---|---|---|
| 標準のソースの埋め込み | `src/prelude/mod.rs:9`、`tests/desugar_export/builtins.rs` の `complete_stdlib` | `STDLIB` の定数で、試験から差し替える口は無い。今の標準のソースに篩付きの宣言は無い |
| 検査済みのプログラムの公開の欄 | `src/pipeline.rs:40〜48`、`src/typeck/mod.rs:212` 以降 | `types.decl_types`・`expr_types`・`type_args` は公開の欄（J-R40-20 の案 A の (2)） |
| 項の変数 | `src/types/refine.rs:266`、`src/typeck/calls.rs:1322`・`3193` | `Bound`・`Local`・`ArgSlot` の三種。呼び出しの結果型は `ArgSlot` を持つ |
| Lean の項の変数 | `L/TermSyntax.lean:11` | `var (index : Nat)` だけ |
| Lean の束縛と呼び出しの閉じ方 | `S/CheckInfer.lean:70〜87`・`644〜655`・`778〜783`・`1088`・`1106`・`1160` | 束縛の型で文脈を広げる。結果型は `closeCallResult` で項へ置き換えるか層を落とす。引数の項は `bindValue` が作る。候補へ後戻りする |
| 交換の書き出しの型の出力 | `tests/desugar_export/exchange.rs:907〜1045`・`1281`・`1490`・`1638〜1664` | `ty` は文脈を受けない。演算子の例外。局所の番号は `env` で数える。`located_type` は区間の材料のときだけ型を付ける |
| 分解の箇所 | 同 `1401`・`1615`・`1675`・`1778`・`1861`・`1894` | 篩の無い型を前提に `let … else` で分解する |
| Lean の展開 | `S/CheckInfer.lean` の `inferSpreadFuel` | `concat` の署名を `headInfo` で表から取る |
| 標準の取り出しの定義 | `exchange.rs:2916`・`3122〜3130` | `getter_definition` は利用者の定義だけに呼ばれる |
| 既存の門の試験 | `tests/declarations.rs:204`、`src/typeck/tests/variance.rs:436〜455`、`tests/stdlib_doc_examples.rs:83〜96` | NonEmptyList の E0340 の行、`@opaque` の3名、例の件数表 |
| Lean の Checked* | `L/StandardSafeContracts.lean:32〜41` | record 全体の述語を持つ篩付きの data |

### 11.3 ID の存在照合

[plan-scripts/ids.py](plan-scripts/ids.py) は、群 X を units-x.md へ分けたので、定義と参照の対象に units-x.md を足した。`python3 -I docs/…/r40/plan-scripts/ids.py docs/…/r40` は終了0。定義した ID は75（R40-L.11d を足して1増えた）、定義に無い参照は前回と同じ4種類（R40-L.01・R40-L.08 の群の名前、R40.01 と R40.35 の経緯の注記）だった。

### 11.4 文書の検査と時間

| 検査 | 結果 |
|---|---|
| 相対リンクの存在（r40/ の全 `.md` と `reviews/RV-R40-plan-handling-4.md`、コードのブロックを除く） | 11ファイル、切れ 0 件 |
| 手元の絶対パス・一時の場所・機械の名前・`work/`・`private/`・docs/todo へのリンク（grep、`plan-scripts/` を含む） | 当たりは本書の検査の名前を書いた行だけで、参照は 0 件 |
| 大きさ | detail.md 91,650 バイト、units.md 84,610 バイト（群 X を units-x.md へ分けた後）。どちらも 100 KB 未満 |
| 作業木の変更 | `r40/` の7文書（checks・detail・judgments・results・signatures・units・units-lean）と `plan-scripts/` の2台本の変更、`r40/units-x.md` と `reviews/RV-R40-plan-handling-4.md` の新規だけ（`git status --short`） |

外側の時間は 00:57〜01:13（JST）の約16分である（読み・書き直し・台本の実行・検査。ビルドの待ちは無い）。


## 12. 再開5（処置の確認の C1〜C4）の確かめ

2026-11-19（JST）。基準は `12d8cfd1aabbbfa8505f37250ce9dfea3a3d1359`（`git rev-parse HEAD`）。処置は [RV-R40-plan-handling-4](../reviews/RV-R40-plan-handling-4.md) の「処置の確認への対応」。git の書き込み操作、Lean のビルド、処理系のビルドはしていない。

### 12.1 起動できる単位の機械的な確かめ（C4）

台本 [plan-scripts/startable.py](plan-scripts/startable.py)（`python3 -I docs/…/r40/plan-scripts/startable.py docs/…/r40`、終了0、外側の時間1秒未満）。units.md・units-x.md・units-lean.md の「###」の単位の見出しと「依存」の欄を読み、判断を待つ単位（見出しか依存の欄に J-R40-n、本文に「J-R40-n の回答」。「未回答なら推す案」と書いたものは除く）と、その単位に依る単位を除いた推移の閉包を求める。依存の欄は括弧の外の最初の「。」までを読み、「（取り込みの条件」を付けた依存と済みの単位（R40.03・R40.06a・R40.29）は起動を妨げない。「群 B〜D」の群の依存は妨げる。表の行で定義した単位（群 F、R40-L.03b〜.06 の x1・x2）は J-R40-2 の案 A の条件の節なので対象に含めない。

一回目は、R40.04 の本文の「J-R40-6 の回答（未回答なら推す案 A）」を待ちに数え、R40.06b・R40.01b の依存の欄の後ろの文（取り込みの時期の説明）の ID を依存に数え、依存の欄の無い R40.27・R40.28 と「群 B〜D」の R40.26 を起動できるとした。台本の規則を上のとおり直し、R40.27・R40.28 に依存の欄（群 B〜D）を足し、R40.17 の依存の欄に取り込みの条件を明記して、走らせ直した。最後の出力は次のとおりである。

| 単位 | 今起動できるか | 待つ判断（自身） | 妨げる依存（取り込みの条件と済みを除く） |
|---|---|---|---|
| R40.01a | 起動できる | — | — |
| R40.02 | 待つ | J-R40-14 | R40.06b |
| R40.04 | 起動できる | — | — |
| R40.05a | 待つ | J-R40-7 | — |
| R40.06b | 待つ | J-R40-8・J-R40-17 | — |
| R40.06c | 待つ | — | R40.06b |
| R40.06d | 待つ | J-R40-16 | R40.06c |
| R40.15a | 待つ | — | R40.06b |
| R40.01b | 待つ | — | R40.06b |
| R40.07 | 待つ | — | R40.02・R40.06b |
| R40.08 | 待つ | — | R40.07 |
| R40.09 | 待つ | — | R40.06b |
| R40.10 | 待つ | — | R40.08・R40.09 |
| R40.11 | 起動できる | — | — |
| R40.12 | 待つ | — | R40.01b |
| R40.13 | 待つ | J-R40-13 | R40.12・R40-L.08a・R40-L.08b・R40-L.08c |
| R40.14 | 待つ | — | R40.07・R40.08 |
| R40.15 | 待つ | J-R40-5 | R40.15a・R40.07・R40.12・R40-L.07 |
| R40.16 | 待つ | — | R40.08・R40.10・R40.12・R40.14 |
| R40.17 | 起動できる | — | — |
| R40.18 | 起動できる | — | — |
| R40.19 | 起動できる | — | — |
| R40.37 | 待つ | J-R40-18 | R40-L.12b・R40.06b |
| R40.05b | 待つ | J-R40-7・J-R40-18 | R40.05a・R40.07・R40.06b・R40.37 |
| R40.20 | 待つ | — | R40.06c・R40.06d |
| R40.21 | 待つ | — | R40.20 |
| R40.22 | 待つ | — | R40.05b・R40.06d・R40.20 |
| R40.23 | 待つ | — | R40.22 |
| R40.24 | 待つ | J-R40-15 | R40.21・R40.22・R40.23 |
| R40.25 | 待つ | — | R40.24 |
| R40.26 | 待つ | — | 群 B〜D |
| R40.27 | 待つ | — | R40.26・群 B〜D |
| R40.28 | 待つ | — | 群 B〜D |
| R40.34 | 待つ | J-R40-19・J-R40-20 | R40-L.11a・R40-L.11c |
| R40.35a | 待つ | — | R40.34・R40-L.11b |
| R40.35b | 待つ | — | R40.34・R40.35a・R40-L.11c |
| R40.35c | 待つ | J-R40-20 | R40.35b |
| R40.36 | 待つ | — | R40.01b・R40.35a・R40.35b・R40.35c・R40-L.11d |
| R40-L.00 | 起動できる | — | — |
| R40-L.03a | 起動できる | — | — |
| R40-L.01a1 | 起動できる | — | — |
| R40-L.01a2 | 起動できる | — | — |
| R40-L.01b | 起動できる | — | — |
| R40-L.01c | 起動できる | — | — |
| R40-L.02a | 起動できる | — | — |
| R40-L.02b1 | 起動できる | — | — |
| R40-L.02b2 | 起動できる | — | — |
| R40-L.03b | 待つ | J-R40-2 | — |
| R40-L.07 | 待つ | J-R40-5 | — |
| R40-L.08a | 待つ | J-R40-13 | — |
| R40-L.08b | 待つ | J-R40-13 | R40-L.08a |
| R40-L.08c | 待つ | — | R40-L.08b |
| R40-L.09 | 待つ | J-R40-12 | — |
| R40-L.11a | 待つ | J-R40-15 | — |
| R40-L.11b | 待つ | J-R40-15 | R40-L.11a |
| R40-L.11c | 待つ | J-R40-15・J-R40-19 | R40-L.11b |
| R40-L.11d | 待つ | J-R40-15 | R40-L.11c |
| R40-L.12a | 待つ | J-R40-18 | — |
| R40-L.12b | 待つ | J-R40-18 | R40-L.12a |
| R40-L.10 | 待つ | J-R40-9 | — |

今起動できる単位: R40.01a・R40.04・R40.11・R40.17・R40.18・R40.19・R40-L.00・R40-L.03a・R40-L.01a1・R40-L.01a2・R40-L.01b・R40-L.01c・R40-L.02a・R40-L.02b1・R40-L.02b2

detail.md 第7.3節の表は、この出力と一致する。処置の確認が今のまま起動してよいとした単位（R40.01a・R40.04・R40.11、R40-L.00 → .03a → .01a1 → .01a2 → .01b → .01c、R40-L.02a → .02b1 → .02b2）に加え、R40.17〜.19 が起動できる（宣言の結果は篩の無い `Boolean`。取り込みは R40.35a〜.35c の後）。

### 12.2 読み直した定義（C1・C2）

| 対象 | 場所 | 読んだこと |
|---|---|---|
| `core.schemes` の一致の確かめ | `tests/desugar_export/exchange.rs:3285`・`3368`・`3486` | 演算子・メソッド・標準の宣言の書き出しで `decl_types` と `core.schemes` の一致を `assert_eq!` で確かめる |
| 層を残す条件 | `S/CheckOuterValues.lean` の19〜30行（`Slot.retainable`・`retainableLayer`）、31行（`slots`）、38行（`valueSlotsFree`）、`closeLayers`・`eligible`・`outerValues?`（100〜128行） | `eligible` が偽なら全て落とす。真なら層ごとに `retainableLayer` |
| sort ごとの関係の可否 | `L/ValueBindingRelation.lean:10〜14` | `target` は偽、data は構成子が要る、その他は真 |
| 位置の条件 | `L/ValueSlotSyntax.lean:12`（`predFree`）・`39`（`retainableAt`） | — |
| 引数の項 | `S/CheckInfer.lean:117`（`bindValue`）、`S/CheckValueBinding.lean:128`（`bindingAt?`） | — |
| 候補の後戻り | `S/CheckInfer.lean:1082`・`1100`・`1154` | `closeValues := false`・`ordinary` へ推論し直す |

### 12.3 ID の存在照合と見込み

[plan-scripts/ids.py](plan-scripts/ids.py) は終了0。定義した ID は75、定義に無い参照は前回と同じ4種類（群の名前と経緯の注記）だった。見込みは detail.md 第11.1節で、C2・C3 の分（R40-L.11c と R40.02・.07・.01b に各 15〜30 分）を足して積み直した。Rust の36単位は31時間〜46時間45分、Lean の必須の13単位は10時間〜16時間30分、必ず行う分は47時間〜78時間15分、推す案の組合せは60時間45分〜101時間15分（.08c を含めると上端は103時間15分）である。

### 12.4 文書の検査と時間

| 検査 | 結果 |
|---|---|
| 相対リンクの存在（r40/ の全 `.md` と `reviews/RV-R40-plan-handling-4.md`、コードのブロックを除く） | 11ファイル、切れ 0 件 |
| 手元の絶対パス・一時の場所・機械の名前・docs/todo へのリンク（grep、`plan-scripts/` を含む） | 0 件 |
| 大きさ | detail.md 92,671 バイト、units.md 85,850 バイト（どちらも 100 KB 未満） |
| 作業木の変更 | `r40/` の8文書と `reviews/RV-R40-plan-handling-4.md` の変更、`r40/plan-scripts/startable.py` の新規だけ（`git status --short`） |

外側の時間は 01:20〜01:26（JST）の約6分である（ビルドの待ちは無い）。


## 13. 群 A のレビュー（RV-R40.A）の計画への反映の確かめ

2026-11-19（JST）。基準は `58d6d5afd839c4daaf27a363748af1bb0456718a`（`git rev-parse HEAD`）。処置は [RV-R40.A-handling](../reviews/RV-R40.A-handling.md)。git の書き込み操作、Lean のビルド、処理系のビルドはしていない。

### 13.1 読んだ記録（別の作業木の枝。`git -C <repo> show <枝>:<パス>`）

| 枝 | パス | 読んだこと |
|---|---|---|
| `m014/r40.05a` | `r40/r40.05a/results.md` | 完了条件 (a)〜(f)、「比較の精密な行を実際に使う条件」の表（if の式・else if の式・論理積・早い return の後の否定・scalar clamp） |
| `m014/r40-lean` | `r40/r40-l.01a2/results.md` 第2節・第4節 | 案1が導けず案2で三本を型付けしたこと、三本の本体の形と import |
| `m014/r40.17` | `r40/r40.17/results.md`、`crates/benitoite/tests/refinement_domains.rs` 2361行 | `float_classification_branches_follow_lean_rows` の真の枝の `need(x)` の受理 |
| `m014/r40.18` | `r40/r40.18/results.md` | 停止の形と対照（束縛の注釈は受理、引数は E0474） |

### 13.2 台本

| 台本 | コマンド | 終了 | 結果 |
|---|---|---|---|
| [plan-scripts/startable.py](plan-scripts/startable.py) | `python3 -I docs/…/r40/plan-scripts/startable.py docs/…/r40` | 0 | 今起動できる単位は第12.1節と同じ。R40.05b は R40.15・R40-L.07 も待つ（所見3）。台本の済みの単位の集合は計画の時点のまま（R40.03・.06a・.29）で、群 A の実装の済みは反映していない |
| [plan-scripts/ids.py](plan-scripts/ids.py) | `python3 -I docs/…/r40/plan-scripts/ids.py docs/…/r40` | 0 | 定義した ID は75、定義に無い参照は前回と同じ4種類 |

### 13.3 文書の検査

| 検査 | 結果 |
|---|---|
| 大きさ | detail.md 95,584 バイト、units.md 93,022 バイト（どちらも 100 KB 未満。次に節を足すときは分ける） |
| 相対リンクの存在（r40/ の全 `.md` と `reviews/RV-R40.A-handling.md`） | 12ファイル、切れ 0 件 |
| 手元の絶対パス・一時の場所・機械の名前・docs/todo へのリンク（grep、`plan-scripts/` を含む） | 0 件 |
| 作業木の変更 | `r40/` の8文書の変更、`r40/denials.md` と `reviews/RV-R40.A-handling.md` の新規だけ（`git status --short`） |

外側の時間は 07:27〜07:34（JST）の約7分である（ビルドの待ちは無い）。


## 14. J-R40-22（設計者の決定）の計画への追加の確かめ

2026-11-19（JST）。基準は `89b031115303961d6420447e2e89162813a51a29`（`git rev-parse HEAD`）。処置は [RV-R40-plan-handling-5](../reviews/RV-R40-plan-handling-5.md)。git の書き込み操作、Lean のビルド、処理系のビルドはしていない。

### 14.1 読んだ記録と処理系のソース

| 対象 | 場所 | 読んだこと |
|---|---|---|
| R40-L.01c の第8節 | 枝 `m014/r40-lean` の `r40/r40-l.01c/results.md` | (b)・(c) の直接と局所束縛の四つの形を Lean の実入口が断る。呼び出しで受け手を新しいスロットへ束縛し、data の束縛の関係が欄の等号を含まないため |
| R40-L.13a | 同じ枝の `r40/r40-l.13a/results.md` | 全値の直接の呼び出しの脱糖の候補の証明、変える定義の表、形ごとの対象、混在の計画、分割案（第9節） |
| R40.18 の続き | 枝 `m014/r40.18` の `r40/r40.18/results.md`（「続き」）と `resume-diagnosis/` | 通常の引数の義務の value が `None`（`calls.rs` の `argument_flow`、`context.rs` の `finish_slot_values`）。value を元の項にすると既存の判定で受理 |
| 処理系の IR の脱糖 | `crates/benitoite/src/ir/desugar/exprs.rs` の `call`（536行）、`src/ir/desugar.rs` の `eval`（299行）・`bind`（130行）・`finish` | 全ての引数を let で束縛する。Lean の新しい脱糖と揃えるため R40.41 を置いた |

### 14.2 台本

[plan-scripts/startable.py](plan-scripts/startable.py) は、units-v.md を読む形にし、judgments.md の「設計者の回答」の表に行のある判断を回答済みとして待ちに数えない形と、回答で行わない単位（R40-L.09・R40-L.10）を外す形に直した。一回目は回答の表を読まず、回答済みの J-R40-22 を待ちに数えた。`python3 -I docs/…/r40/plan-scripts/startable.py docs/…/r40` は終了0で、最後の行は次のとおりである。

今起動できる単位: R40.01a・R40.02・R40.04・R40.05a・R40.06b・R40.06c・R40.06d・R40.15a・R40.01b・R40.07・R40.08・R40.09・R40.10・R40.11・R40.12・R40.13・R40.14・R40.15・R40.16・R40.17・R40.18・R40.19・R40.37・R40.05b・R40.20・R40.21・R40.22・R40.23・R40.24・R40.25・R40.34・R40.35a・R40.35b・R40.35c・R40.36・R40.38・R40.39・R40.40・R40.41・R40-L.00・R40-L.03a・R40-L.01a1・R40-L.01a2・R40-L.01b・R40-L.01c・R40-L.02a・R40-L.02b1・R40-L.02b2・R40-L.13b・R40-L.13c・R40-L.13d・R40-L.03b・R40-L.07・R40-L.08a・R40-L.08b・R40-L.08c・R40-L.11a・R40-L.11b・R40-L.11c・R40-L.11d・R40-L.12a・R40-L.12b
回答済みとして数えた判断: J-R40-1・J-R40-2・J-R40-3・J-R40-4・J-R40-5・J-R40-6・J-R40-7・J-R40-8・J-R40-9・J-R40-10・J-R40-12・J-R40-13・J-R40-14・J-R40-15・J-R40-16・J-R40-17・J-R40-18・J-R40-19・J-R40-20・J-R40-21・J-R40-22
回答で行わない単位: R40-L.09・R40-L.10

[plan-scripts/ids.py](plan-scripts/ids.py) も units-v.md を読む形にした。終了0。定義した ID は83（R40.38〜.41 と R40-L.13a〜.13d を足して8増えた）、定義に無い参照は前回と同じ4種類だった。


## 15. R40 の段の締め（2026-11-20）

本節は R40 の段の締めの記録である。単位の一覧、群のレビューと処置、設計者の決定、段の検査（R40.29）の結果、R50 と docs/todo へ送った項目、残りを記す。書いたのは記録の担当（Claude Opus 5.5 のサブエージェント）で、取りまとめの作業の置き場に残った記録と、各単位の results.md、改造の plan.md・obligations.md を読んで書いた。作業木は `<repo>`（枝 `m014/r40.final`）、書いた時点の HEAD は `d02b013967d33f047e1fdf47d18fb071a9ef9bad`（`git rev-parse HEAD`）である。git の書き込み操作、処理系と Lean のビルド、検査の実行はしていない。

取りまとめの作業の置き場（改造の外）の記録は、改造の文書の引用元にしない決まりなので、段の検査の記録は [r40.29/](r40.29/) へ写した。写しでは、別機の作業木の絶対パスだけを `<repo>` に置き換えた。大きな記録（二つの m1macmini の記録）は写さず、大きさと SHA-256 だけを第15.5節に書く。群 B、群 C・X、群 D・F のレビューの依頼文と報告も同じ理由で `reviews/` へ写した（[RV-R40.B](../reviews/RV-R40.B.md)・[RV-R40.CX](../reviews/RV-R40.CX.md)・[RV-R40.DF](../reviews/RV-R40.DF.md) と、それぞれの `-request.md`）。写しでは、手元の絶対パスの接頭辞を除き、作業の置き場の報告への参照を写した先へ置き換えた（元の SHA-256 の先頭16桁: B の依頼 `dd052205c879e6e2`・報告 `304dac037a2fcbc8`、CX の依頼 `da814a4694c4db99`・報告 `41350b903f0b370b`、DF の依頼 `4517568c62d01ab9`・報告 `863588f3fe48a82d`）。

### 15.1 Rust の単位

担当の「Codex」は GPT-6.1-Sol（effort high、サブスク）、「Claude」は Opus 5.5 のサブエージェントである。所要は改造の [effort-ledger.md](../effort-ledger.md) の 2026-11-18〜20 の行にある。

群 A（方式の確認）:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.01](r40.01/results.md) | Codex | `535e821d2` | 止めた形。Lean の `Range.checkInteger` の結果が篩の無い data なので、R40-L.01 を先に置いた |
| [R40.01a](r40.01a/results.md) | Codex | `3df6b0b13` | Checked* の三つの宣言形が Lean の述語と構造で一致する。逆の端点は E0474 |
| [R40.02](r40.02/results.md) | Codex | `62ce0cfa3`・`b045a923f`・`02086d7f6` | 最初は止めた（Some の欄を射影する表層の綴りが無い）。J-R40-14 案 a で `List.head`・`tail` の精密な型を組込みの表で与え、RV-R40.A 所見1 の総称の流れの終了 3 を直した |
| [R40.03](r40.03/results.md) | Codex | `f9e5c5139`・`34105f06e` | 非公開の組込み `Map.replaceValues`。取り込みは R40.06b と R40.35a〜.35c の後 |
| [R40.04](r40.04/results.md) | Codex | `db60fa377` | Codec の後処理の形 6 行と P3 の対照例 |
| [R40.05a](r40.05a/results.md) | Codex | `5577ad96a` | Property の篩付きの生成器と縮小器の最小の形。List・String の `[]` の長さは R40.15 の後に回した |
| [R40.06a](r40.06a/results.md) | Codex | `d35bf6fa6` | 止めた形。Lean も照合の対象の外側の変数の非空を導かない。変更なし |
| [R40.06b](r40.06b/results.md)・[R40.06c](r40.06c/results.md) | Codex | `e7512ae1d` | derive の在庫が篩型・欄の篩・record 全体の篩・別名を表す（在庫の版5） |
| [R40.06d](r40.06d/results.md) | Codex | `de7a990fa` | 篩を持つ再帰の容器の有限基底 |
| [R40.15a](r40.15a/results.md) | Codex | `1fc652fc3` | 非公開の `List.getFront`（本体の共有） |

群 X（交換の書き出しの篩型）:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.34](r40.34/results.md) | Codex | `ed26c9d34`・`6772151a6` | 述語と項の交換の出力と変数の写し |
| [R40.35a](r40.35a/results.md) | Codex | `1cfd900e1` | 標準の宣言の header と組込みの表の篩型 |
| [R40.35b](r40.35b/results.md) | Codex | `c9a3a8c1c` | 利用者の header・式の型・型引数・区間の材料の篩型 |
| [R40.35c](r40.35c/results.md) | Claude | `e63376c8f` | 篩が現れる出力の位置の網羅 |
| [R40.36](r40.36/results.md) | Codex | `966f7783e` | Range の射影の引数名を `checked` に揃え（設計者の決定）、Checked* の交換の型を Lean と照合 |
| [R40 の側の枝](r40-sides/results.md) | Claude | `20f41a6ad` | 側の枝の取り込みに伴う交換の試験の追随 |

群 B（精密な署名と本体）と、群 B のレビューの処置の単位:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.01b](r40.01b/results.md) | Codex | `0940a0c81`・`e4dd7db81` | Range の検査関数の篩付きの record と本体、`List.length` の精密な結果。欄の事実の接続は R40.12 へ、交換の除外の追随は R50 へ |
| [R40.07](r40.07/results.md) | Claude | `0c5fa44b5`・`7e28e3e1c` | `List.append` の精密な署名と、head・tail の組込みの行の統合確認 |
| [R40.08](r40.08/results.md) | Claude | `91eb8dad0` | `List.map`・`filter` の精密な署名と本体。本体が head・tail で進む形になり、実行の退行の原因になった（R40.P3 で対策） |
| [R40.09](r40.09/results.md) | Codex | `27860e584`・`1104812f1` | Map・Set の toList・fromList の精密な署名、J-R40-23 案 (d)、等号の型引数の篩の消去 |
| [R40.10](r40.10/results.md) | Codex | `6dbaf0cf9` | Map・Set の map・filter の大きさの契約と本体。R40-L.10g の 11 行と一致 |
| [R40.11](r40.11/results.md) | Codex | `bfa2b4137` | 欄の等号の照合。8 条件で本番の欠けは無く、試験 11 行を足した |
| [R40.12](r40.12/results.md)（R40.12a を含む） | Codex | `6087cce51` | Range の射影の精密な署名、標準の Checked* の型の正規化、区間の比較の除外（identity 30・VM 32） |
| [R40.13](r40.13/results.md) | Codex | `b473b6059` | 9 名の公開の射影を篩の欄の項へ写す |
| [R40.14](r40.14/results.md) | Codex | `f7da63584` | NonEmptyList を非空の List の別名にし、パイプの穴で篩を保つ |
| [R40.14b](r40.14b/results.md) | Codex | `66fdae636` | 期待の型がある位置の if・match の枝を期待の型で検査する（RV-R40.B 中-2） |
| [R40.14c](r40.14c/results.md) | Claude | `e171e24c4` | 引数の位置の if には期待の型を渡さない（R40-L.14g が見つけた P1 の 2 件） |
| [R40.15](r40.15/results.md) | Codex | `706810b4b`・`ab7bc754f` | `List.at`・`Range.getFrom`、値だけのリストのリテラルと括弧を引数の値にする。22 件が Lean と一致 |
| [R40.15b](r40.15b/results.md) | Codex | `e930fc350` | `and` の両辺の事実を真の枝へ渡す |
| [R40.15c](r40.15c/results.md) | Codex | `1b6b289b3` | 篩の義務に残る未解決の型を E0407 で断る（終了状態 3 から 2 へ。TODO-337 を閉じた） |
| [R40.16](r40.16/results.md) | Codex | `0aaa0153a` | 衝突 18 名と合成済みの名前の照合、`NonEmptyList.map` を Lean の b105 の契約に揃えた |
| R40.bm | 取りまとめ | `dc87e1520` | 群 B を合わせた枝で、golden の隠れた名前の診断の位置を追随 |
| [R40.B-fix](r40-b-review/handling.md) | Codex | `db5edc9d0` | RV-R40.B の中-5・軽-1〜3・軽-5 の処置 |

群 V（値の引数で依存列を具体化する呼び出し。J-R40-22 案 B）:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.38](r40.38/results.md) | Codex | `e289ef429` | 全ての引数が値の直接の呼び出しを、元の値の項で具体化する。既存の試験 11 件を Lean の根拠付きで見直した |
| [R40.39](r40.39/results.md) | Claude | `f2917caae` | メソッド・外部・名前付き引数・辞書・範囲の値の経路 |
| [R40.40](r40.40/results.md) | Claude | `1b22160d8` | 値と値でない引数が混ざる呼び出しで、値の引数を束縛しない |
| [R40.41](r40.41/results.md) | Claude | `d50cf19be`・`c9a1205cf` | IR の脱糖を Lean の新しい呼び出しの脱糖に揃える |

群 C（新しい判定の関数）:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.17](r40.17/results.md) | Codex | `5bd52dd28` | Float・Float32 の分類の判定 |
| [R40.18](r40.18/results.md) | Codex | `26fc95fb2` | `String.charactersIn` と結果の篩。最初に止まった形は群 V の後に受理した |
| [R40.19](r40.19/results.md) | Codex | `db72757f0` | `Scope.pathMatches`・`hostMatches` と所属の事実。群 C の 14 関数の表 |
| [R40.37](r40.37/results.md) | Codex | `a834167d4` | `String.fromCharacters` の文字数の関係 |
| [R40.CX-fix](r40-cx-review/handling.md) | Claude | `6ba262229` | RV-R40.CX の中-2・軽-2・軽-5・軽-6 の処置（リファレンスの Range の表、依存する関数値の行、スタックの測り直し、処置の一覧） |

群 D（Codec・derive・Property）:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.05b](r40.05b/results.md) | Codex | `3300d5184` | Property の篩付きの生成器と縮小器の本体 |
| [R40.20](r40.20/results.md) | Codex | `c00904139` | derive.py の欄の篩の行の検査と型の辺 |
| [R40.21](r40.21/results.md) | Codex | `173213271` | JSON の後処理の生成（通常の decode、欄、record 全体、別名の順） |
| [R40.22](r40.22/results.md) | Codex | `8451caa5e` | Property の区間・長さ・非空・文字数の生成 |
| [R40.23](r40.23/results.md) | Codex | `1faddf02a` | 縮小で篩を保つ |
| [R40.24](r40.24/results.md) | Codex | `9be268c59` | 例 `Bounded.bnt` の生成と記録の移行 |
| [R40.24b](r40.24/results.md#続きr4027-の後) | Claude | `173f9c7b4` | derive の二つのモジュールの試験を R40.24 の例に追随 |
| [R40.25](r40.25/results.md) | Codex | `c2e31f26b` | Codec と Property の往復の統合試験 |

群 F（長さ・大きさの関係）:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.30](r40.30/results.md) | Codex | `ea1cdbdc3` | `List.isEmpty`・`prepend`・`concatenate`・`reverse` の精密な結果 |
| [R40.31](r40.31/results.md) | Codex の後に Claude | `45f8e1bb5` | Bytes・String の長さの関係。効果の型引数を基の型に決める（J-R40-23 案 (d) の適用） |
| [R40.31b](r40.31b/results.md) | Claude | `68f585263` | 取り下げ。効果の型引数の既定化を絞る二つの版がどちらも golden を壊し、設計者が R40.31 のままと決めた。記録だけを残した |
| [R40.32](r40.32/results.md) | Codex | `c1997c92b` | Map の大きさの関係。19 入力が Lean と一致 |
| [R40.33](r40.33/results.md) | Codex の後に Claude | `5b5937316` | Set の大きさの関係。24 入力が Lean と一致 |

群 E（段の締め）と、段の終わりに足した単位:

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40.all-fix](r40-all-fix/results.md) | Claude | `bda155e9a` | 合わせた枝の交換試験の退行の直し（パイプの呼び出しの結果を閉じる、依存する関数の型の除外を名前で許す案 C） |
| [R40.26](r40.26/results.md) | Claude | `c12350057` | 届く範囲の計算が R40 の追加を落とさない。表の試験 6 行 |
| [R40.27](r40.27/results.md) | Claude | `ee5e425dc` | 再棚卸しの表（[inventory-final.md](r40.27/inventory-final.md)。176 名すべてが存在し成功）と、群 D・F のレビューの処置 |
| [R40.28](r40.28/results.md) | Claude | `3cc45e363`・`9fa2dc5fe` | 設計書・リファレンス・CHANGELOG への反映 |
| R40.29 | 取りまとめ | — | 段の検査（第15.5節） |
| 性能の調べ | Claude | `7ca3d39e0` | short の退行の疑いの原因（[perf-r40-findings.md](perf-r40-findings.md)） |
| [R40.P12](r40.p12/results.md) | Claude | `1525e3c39` | 型検査の対策二つ（値の項を持つ義務にも自明な義務の近道を広げる、篩型の述語を `Arc` で共有する） |
| [R40.P3](r40.p3/results.md) | Claude | `f3508e5b5` | リストの頭に先頭の葉の中のずれを持たせ、`List.tail` を定数時間にする。`check-heap.sh` は成功 |

R40.P12 と R40.P3 は `d02b01396` で `m014/r40.final` に合わせた。R40.13 は J-R40-13 の案 A の条件付きの単位で、案 A に従って行った。

### 15.2 Lean の単位

Lean の単位は Lean の作業木（枝 `m014/r40-lean-merge`、HEAD `10a13fad8`）で行い、何度かに分けて R の線に合わせた（最後は `844b55649`）。results.md は本改造の `r40/r40-l.*/` にある。担当の表記は第15.1節と同じである。R40-L.09・R40-L.10 は判断の回答により行わない単位である。

| 単位 | 担当 | コミット | 結果の要点 |
|---|---|---|---|
| [R40-L.00](r40-l.00/results.md) | Codex | `9b569cb5b` | Range の検査関数の本体の方式。checkIndex は取りまとめが「先に `List.length` で範囲を比べる」に決めた |
| [R40-L.01a1](r40-l.01a1/results.md) | Codex | `9594917bd` | Checked* の検査関数の篩付きの依存列と形成の六定理 |
| [R40-L.01a2](r40-l.01a2/results.md) | Codex | `aafcdb968` | 三本の本体を `Refinement.check` の形で型付け |
| [R40-L.01b](r40-l.01b/results.md) | Codex | `4fd584894` | 宣言表と公開名の切り替え。既存の定理 160 件の言明を維持 |
| [R40-L.01c](r40-l.01c/results.md) | Codex | `b23234232` | 実入口の局所確認。長さの篩付きの引数と getFrom を断ることを確かめ、J-R40-22 の材料になった |
| [R40-L.02a](r40-l.02a/results.md) | Claude | `e5be75529` | `NonEmptyList.tail` の精密な本体と宣言表 |
| [R40-L.02b1](r40-l.02b1/results.md) | Claude | `8218a0607` | NonEmptyList の公開名を精密な行へ |
| [R40-L.02b2](r40-l.02b2/results.md) | Claude | `f947bfbb0` | NonEmptyList の行の実入口の確認 |
| [R40-L.03a](r40-l.03a/results.md) | Codex | `ff864d7e8` | `List.length` の精密な行と実入口 |
| [R40-L.03b1](r40-l.03b1/results.md)・[R40-L.03b2](r40-l.03b2/results.md) | Claude | `b0632f385`・`f7b1c9bac` | List の長さの関係の行、応答の定理、行の切り替えと実入口 |
| [R40-L.04x1](r40-l.04x1/results.md)・[R40-L.04x2](r40-l.04x2/results.md) | Claude | `d62c5e4d1`・`31f622883` | Bytes・String の長さの行と応答の定理、切り替えと実入口 |
| [R40-L.05x1](r40-l.05x1/results.md)・[R40-L.05x2](r40-l.05x2/results.md) | Claude | `1c8f38e4f`・`934fc31d3` | Map の大きさの関係の行（括弧で囲んだ引数の実入口を含む）、切り替えと実入口 |
| [R40-L.06x1](r40-l.06x1/results.md)・[R40-L.06x2](r40-l.06x2/results.md) | Claude | `bd9836d45`・`752be8c41` | Set の大きさの関係の行と応答の定理、切り替えと実入口 |
| [R40-L.07](r40-l.07/results.md) | Claude | `6d06ef8d8` | リストのリテラルと、束縛した append の tail の実入口 |
| [R40-L.07b](r40-l.07b/results.md) | Claude | `9f0e911f4` | リストの値の長さの補題 `listValueLength`。束縛の位置の非空のリテラルを受理 |
| [R40-L.07c](r40-l.07c/results.md) | Claude | `10648043c` | 値だけのリストのリテラルと括弧の値を、呼び出しの引数の値にする |
| [R40-L.08a・.08b](r40-l.08a/results.md) | Claude | `9816b89d4` | Range の射影の欄の項を直し、実入口で確かめた |
| [R40-L.08g](r40-l.08g/results.md) | Claude | `fc7dbb39f` | 局所に束縛した `List.map` の結果の実入口 |
| [R40-L.10g](r40-l.10g/results.md) | Claude | `1e7d7acb9` | Map・Set の map・filter の大きさの行の実入口 |
| [R40-L.11a](r40-l.11a/results.md) | Codex | `8423641d7` | 交換の入口が篩型の述語と項を復号する |
| [R40-L.11b](r40-l.11b/results.md) | Codex | `7db326336` | 篩付きの標準の宣言と組込みの型を交換から実入口まで |
| [R40-L.11c](r40-l.11c/results.md) | Codex | `84deb5c73` | 利用者の位置の篩型と、呼び出しの結果の閉じ方 |
| [R40-L.11d](r40-l.11d/results.md) | Codex | `586a89a57`・`864360fe7` | Checked* の篩付きの data の型の交換と、値の呼び出しの経路を合わせた後の証明書の更新 |
| [R40-L.11e](r40-l.11e/results.md) | Claude | `4ac109f13` | 局所の長さの拒否は証明書の欠けによる。証明書付きなら受理 |
| [R40-L.12a](r40-l.12a/results.md) | Codex | `4f129f78f` | `String.fromCharacters` の精密な署名と応答の定理 |
| [R40-L.12b](r40-l.12b/results.md) | Claude | `9be8d53a3`・`4b4c00e52` | 精密な `fromCharacters` の行を合成済みの表へつなぎ、実入口で確かめた |
| [R40-L.13a](r40-l.13a/results.md) | Codex | `ec70cba7b` | 全ての引数が値の直接の呼び出しで、束縛し直さない経路の試行 |
| [R40-L.13b](r40-l.13b/results.md) | Codex | `1eb5268a8` | 全値の直接の呼び出しの経路 `E_CallDirectValues`。主な言明は同一 |
| [R40-L.13c](r40-l.13c/results.md) | Codex | `66181d52b` | メソッド・外部・名前付き引数・辞書の値の経路 |
| [R40-L.13d](r40-l.13d/results.md) | Codex の後に Claude | `8f308798c` | 値と値でない引数が混ざる呼び出しで、値でない引数だけを束縛する |
| [R40-L.13e](r40-l.13e/results.md) | Claude | `f61406d6d` | 局所に束縛した Range の射影を、証明書の有無ごとに実入口で判定 |
| [R40-L.13f](r40-l.13f/results.md) | Claude | `1a53b0200` | 実引数の義務を証明書の固有の鍵へ移す |
| [R40-L.14g](r40-l.14g/results.md) | Claude | `4a50127f2` | 期待の型の枝と and の条件の行の実入口。P1 の 3 件を見つけた（R40-L.16b と R40.14c へ） |
| [R40-L.14p](r40-l.14p/results.md) | Claude | `80c45f535` | パイプの穴から `Result.mapError` へ渡す形の実入口（J-R40-23 案 (d) の帰結） |
| [R40-L.15g](r40-l.15g/results.md) | Claude | `e97a530fe` | `List.at`・`Range.getFrom`・`NonEmptyList.map` の長さの実入口 |
| [R40-L.16](r40-l.16/results.md) | Claude | `c8104bd4c` | and の条件の両辺の事実を真の枝へ。核と主な言明は不変 |
| [R40-L.16b](r40-l.16b/results.md) | Claude | `a13d3a0fa` | 偽の枝の事実に固有の証明書の番号を与える |
| [R40-L.18g](r40-l.18g/results.md) | Claude | `0dd477516` | 群 C の判定の枝・fromCharacters・依存する関数値・合流の実入口 |
| [R40-L.31g](r40-l.31g/results.md) | Claude | `a4eb6cab7` | `Failure.raise` へ渡す精密な値の実入口 |
| [R40-L.31h](r40-l.31h/results.md) | Claude | `10a13fad8` | 篩付きの失敗を送って handle で受ける形の実入口 |
| [R40-L.merge](r40-l.merge/results.md) | 取りまとめ | `2bff2b63a` | Lean の三つの枝を合わせた版のビルド・言明・公理の確かめ |

### 15.3 群のレビューと処置

群のレビューは全て Claude Opus 5.5 のサブエージェント（文脈なし）が行った。どれも P1 の違反（Lean の実入口が断る形を処理系だけが受理する）を確定させなかった。

| レビュー | 対象 | 判定と所見の数 | 処置 |
|---|---|---|---|
| [RV-R40.A](../reviews/RV-R40.A.md)（依頼は [-request](../reviews/RV-R40.A-request.md)） | 群 A と、先に起動した R40.11・R40.17、Lean の R40-L.00・.03a・.01a1・.01a2 | 条件付き可。中5・軽3（所見1 は別機で再現して重へ） | [RV-R40.A-handling](../reviews/RV-R40.A-handling.md)（計画への反映、J-R40-21、[denials.md](denials.md)、docs/todo の TODO-348）。所見1 は R40.02 の続き2（`02086d7f6`） |
| [RV-R40.B](../reviews/RV-R40.B.md)（[-request](../reviews/RV-R40.B-request.md)） | 群 B（`m014/r40.15`、HEAD `706810b4b`） | 条件付き可。中6・軽5・情報5 | [r40-b-review/handling.md](r40-b-review/handling.md)（R40.B-fix）と、[r40-cx-review/handling.md](r40-cx-review/handling.md) 第1節の一覧（中-1 は Lean の枝の取り込み、中-2 は R40.14b、中-6 は R40.15c） |
| [RV-R40.CX](../reviews/RV-R40.CX.md)（[-request](../reviews/RV-R40.CX-request.md)） | 群 C・群 X（R40.36 を中心に）と群 B の処置の確認 | 条件付き可。中2・軽6・情報6 | [r40-cx-review/handling.md](r40-cx-review/handling.md)（R40.CX-fix、R40-L.14g、R40.14c、R40-L.16b、R40.28） |
| [RV-R40.DF](../reviews/RV-R40.DF.md)（[-request](../reviews/RV-R40.DF-request.md)） | 群 D・群 F（`m014/r40.all`、HEAD `76cb14917`） | 条件付き可。中1・軽5・情報5 | [r40-cx-review/handling.md](r40-cx-review/handling.md) 第1節・第7節（軽-1〜5 は R40.27）。中-1 は R40.31b で調べ、設計者が R40.31 のままと決めた |

処置の一覧で「未割り当て」とした所見は、段の締めで docs/todo へ回した（第15.6節）: RV-R40.CX 軽-3 は TODO-352、軽-4 は TODO-353、RV-R40.DF 中-1 は TODO-355、軽-5 は TODO-356、情報-1 は TODO-354。RV-R40.CX 情報-6（CHANGELOG の群 C の行）は R40.28 が CHANGELOG を書いたときに扱った（[R40.28 の results.md](r40.28/results.md)）。

群 V（R40.38〜.41）を対象として名指しした群のレビューの記録は無い。群 V の変更は、RV-R40.B の後に取り込まれた型検査器の変更として段末のレビューの対象に含める必要がある。

### 15.4 設計者の決定と取りまとめの判断（plan.md の 2026-11-19〜20 の行）

本文は [plan.md](../plan.md) の「計画の変更と取りまとめへの確認点」にある。ここでは一覧だけを書く。

| 日付 | 区分 | 内容 | 関係する単位 |
|---|---|---|---|
| 11-19 | 設計者の決定 | R40 の詳細の了承。判断 J-R40-1〜20 の回答のうち、推す案と違うのは J-R40-1（段末は ChatGPT Pro）と J-R40-4（CHANGELOG の通常の一覧に書く） | 全体 |
| 11-19 | 設計者の決定 | J-R40-22 案 B（呼び出しで値の引数を束縛し直さず、元の値で依存列を具体化する）。同日、J-R40-21 は推す案 A | R40-L.13a〜.13d、群 V |
| 11-19 | 設計者の決定 | J-R40-23 案 (d)（未固定の型引数のうち不変・負の位置のものは、頂上の篩を採らず基の型に決める） | R40.09 |
| 11-19 | 設計者の指示・決定 | 担当の変更。残りの Lean の単位を Claude に、15:45 からは Rust の単位も R40.35c から Claude に | 全体 |
| 11-19 | 設計者の決定 | 括弧で囲んだ引数。Lean の値の取り出しに括弧を足す（処理系は変えない） | R40-L.07c |
| 11-19 | 設計者の決定 | J-R40-5 の見直し。案 A を保ち、リストの長さの補題を Lean と証明書の検査器に足す | R40-L.07b、R40.15 |
| 11-19 | 設計者の決定 | J-R40-5 の範囲。値だけのリストのリテラルを引数の位置でも値にする | R40-L.07c、R40.15 |
| 11-20 | 設計者の決定 | J-R40-23 の補い。パイプの右辺でその場で一度だけ適用する穴の部分適用は篩を保つ | R40.14 |
| 11-20 | 取りまとめの判断 | R40.12 の停止の処置。案 (i)（標準の三つの Checked* だけを record 全体の述語を篩にした型へ正規化）、R40.12a と R40-L.13e を足す | R40.12、R40-L.13e |
| 11-20 | 設計者の決定 | 区間の比較の除外。Range の射影を使う 30 か所と VM の 1 か所を試験の一覧に固定し、R50 で戻す | R40.12、R50 |
| 11-20 | 設計者の決定 | and の条件の事実。真の枝で `a and b` の両方の比較の事実を使う（偽の枝は今のまま） | R40-L.16、R40.15b |
| 11-20 | 設計者の決定 | RV-R40.B 中-2（枝の合流で篩を落とす）と中-6（空のリストで終了状態 3）を R40 で直す | R40.14b、R40.15c |
| 11-20 | 設計者の決定 | Range の射影の引数名を処理系の側で `checked` に揃える。名前を書く既存のスクリプトの書き換えを CHANGELOG に書く | R40.36、R40.28 |
| 11-20 | 取りまとめの判断 | 群 B〜D の途中の判断 (1)〜(6)（RV-R40.CX の軽-1）。証明書付きでだけ Lean が受理する形の扱い、Lean の `#guard` を先に足す規則を含む | 群 B〜D |

次の決定と判断は、他の記録にはあるが plan.md の行に無い。

- R40.31b の取り下げ（設計者の決定、R40.31 のままとする）: [R40.31b の results.md](r40.31b/results.md) と effort-ledger.md の行。
- 性能の対策 R40.P12・R40.P3 を R40 で行う決定: [R40.P3 の results.md](r40.p3/results.md) は「設計者の決定（2026-11-20、改造の plan.md）」を根拠に書くが、plan.md に該当する行が無い。
- R40.all-fix の案 C（取りまとめの判断）: [R40.all-fix の results.md](r40-all-fix/results.md)。
- R40-L.13f で Lean の証明書の鍵を振り直すこと（取りまとめの判断、2026-11-20）: [R40-L.13f の results.md](r40-l.13f/results.md)。

### 15.5 段の検査（R40.29）

[checks.md](checks.md) 第7節の割り当てのとおり、段の検査（stage）、段の最後の work、release_stack・stack_probe、段の終わりの short、derive の試験と例の三コマンドを行った。実行は取りまとめ（Claude）で、別機は m1macmini（macOS arm64）・intelmacmini（Linux x86-64）・mpgz690edgew（推論サーバ、Linux）である。ツールチェーンは `rust-toolchain.toml` の Rust 1.98.1 と `formal/lean-toolchain` の Lean 4.34.1 である。別機の検査は非公開の台本が行う。台本は手元の枝の新しいコミットを bundle で別機へ送り、`git checkout -f` と `git clean -fdq -e target` の後に HEAD が送った tip と一致することを確かめてから `scripts/check.sh` を走らせ、記録の最初の行に tip と引数を出す。したがって、どの記録も未コミットの差分と未追跡の入力（`target` を除く）の無いコミットの状態で走っている。

結果の判断者と日付は、全ての節で取りまとめ（Claude）、2026-11-20 である。本節の「関係状態が一致する理由」は記録の担当が記録から書いた案であり、取りまとめが確かめる。

#### 15.5.1 段の検査（stage）

| 欄 | 内容 |
|---|---|
| 対象の状態 | 基準 `922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0`（R30 を閉じた取り込み、R40 の開始）、HEAD `9fa2dc5fe3a896760feab61f025ea25b88ba25fd`（枝 `m014/r40.e`）。コミットの状態で、未コミットの差分と未追跡の入力は無い。差分は 797 ファイル（改造の文書 547、`formal/` 136、`crates/benitoite/` の `src` 49・`tests` 22・`skill` 13・`testdata` 6・`examples` 3、`tools/derive` 9、`docs/design` 8、`docs/reference`・`docs/ja`・`CHANGELOG.md`・`AGENTS.md` 各 1）。一覧は `git diff --name-only 922bfdd7b 9fa2dc5fe` で再現できる |
| 検査の入力 | 処理系のソース、標準のソース（`crates/benitoite/std/`）、7 つの統合ターゲットとその入力・期待値、`formal/` の交換の例のモジュール（`desugar_export` が `include_str!` で読む） |
| 実行 | 水準 stage。`scripts/check.sh --level stage --base 922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0 --only tests_related --test property_library --test declarations --test desugar_export --test coverage_export --test refinement_domains --test l21_json --test stdlib_doc_examples`。既定の構成（`cargo test -p benitoite --test …`）、推論サーバ |
| 件数 | `coverage_export` 3・`declarations` 36・`desugar_export` 71・`l21_json` 7・`property_library` 21・`refinement_domains` 79・`stdlib_doc_examples` 1、計 218 件成功、失敗 0、無視 5（`coverage_export`・`desugar_export` の各 1 は `scripts/check-formal.sh` が走らせる試験、`declarations` の 1 と `property_library` の 2 は長い試験） |
| 終了状態と時間 | 終了 0、外側 87.72 秒 |
| 元の記録 | [r40.29/stage.log](r40.29/stage.log)（元 15,648 バイト、SHA-256 `fa4eb73b1f9f134e76440ed4444ed5944179d6fe5383bb462b3f1e2fda09fa73`。写しは別機のパスを `<repo>` に置き換えた） |
| 以後の変更と関係状態 | `9fa2dc5fe` の後に `7ca3d39e0`（性能の調べの文書）、`1525e3c39`（R40.P12、`src/typeck`・`src/types`）、`f3508e5b5`（R40.P3、`src/runtime/list`）、合わせ `d02b01396` が入った。型検査器を変えるので、本節の結果だけでは `d02b01396` の状態へ引用できない。ただし第15.5.2節の対策の後の work（HEAD `d02b01396`）が同じ 7 ターゲットを同じ既定の構成の `cargo test -p benitoite --test <名前>` で走らせ、件数が全て一致して成功した（`coverage_export` 3・`declarations` 36・`desugar_export` 71・`l21_json` 7・`property_library` 21・`refinement_domains` 79・`stdlib_doc_examples` 1）。`--level` と `--only` を併用すると分類せずに名指しだけを実行する（AGENTS.md「テストの運用」）ので、名指しした単位は水準によらず同じコマンドになる。このため、R50 は `d02b01396` の状態について、本節と第15.5.2節の二つの記録を合わせて段の検査の成功として引用できる |

R50 の S-G の残り（交換の全比較など）は R50 の段の検査であり、ここでは走らせていない（checks.md 第7節）。

#### 15.5.2 段の最後の work と、性能の対策の後の work

別機の三台に work を分けて同時に走らせた。台本は、まず m1macmini で同じ基準の `--dry-run` を走らせて work が選ぶ単位を得る。`formal_build` を推論サーバ、fmt・lint・lib などの試験でない単位を m1macmini に置き、統合試験（`tests_related`）はターゲットごとの所要の重みと機械の速さで三台へ配る。各機械では `scripts/check.sh --level work --base <基準> --only <単位> --test <名前>…` を走らせる。`--level` と `--only` の併用は分類せずに名指しだけを走らせるので、三台の和が dry-run の選んだ単位と一致する。check.sh は最初の失敗で止まるので、台本は失敗した機械について、走らなかった単位とターゲットだけを名指しして同じ機械で走らせ直す（最大 3 回。記録は `passes.txt`）。

| 欄 | 段の最後の work | 性能の対策の後の work |
|---|---|---|
| 対象の状態 | 基準 `c12350057356a5eb90f9c3b0db570250980c42c0`（R40.26。その前の work の HEAD）、HEAD `9fa2dc5fe3a896760feab61f025ea25b88ba25fd`（`m014/r40.e`）。差分 45 ファイル（改造の文書のほか `AGENTS.md`・`CHANGELOG.md`・`src/typeck/tests/` の 2・`docs/design` の 8・`docs/reference`・`docs/ja`・`formal/…/Surface/` の 5・`tools/derive/test_derive.py`）。コミットの状態 | 基準 `7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f`、HEAD `d02b013967d33f047e1fdf47d18fb071a9ef9bad`（`m014/r40.final`）。差分 25 ファイル（`src/runtime/` の 3、`src/typeck/` の 16、`src/types/` の 3、`docs/design/03-interop/03-06-stdlib.md`、改造の r40.p12・r40.p3 の results.md）。コミットの状態 |
| dry-run が選んだ単位 | fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・formal_build の 10。`spec_examples`・`reference_examples` は tests_related に含まれるので省かれた | fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally の 7 |
| 振り分け（`plan.txt`） | 推論サーバ: formal_build と 16 ターゲット。m1macmini: 試験でない 8 単位と 15 ターゲット。intelmacmini: 12 ターゲット | 推論サーバ: 27 ターゲット。m1macmini: 試験でない 6 単位と 2 ターゲット。intelmacmini: 14 ターゲット |
| 和と dry-run の照合 | 単位の和は 10 単位で一致する。ターゲットの和は 43 で、HEAD の `crates/benitoite/tests/*.rs` の 43 と一致し、重なりは無い | 単位の和は 7、ターゲットの和は 43 で、どちらも一致し重なりは無い |
| 走らせ直し（`passes.txt`） | 推論サーバの一回目が `random_programs::random_differential` の失敗で終了 1。二回目は formal_build と、走らなかった 5 ターゲット（`skill_docs`・`vm_reference_cells`・`skill_examples`・`test_command`・`spec_examples`）を名指しして終了 0。ほかの二台は一回目で終了 0 | 推論サーバの一回目が同じ失敗で終了 1。二回目は走らなかった 8 ターゲット（`runtime_builtins`・`reference_examples`・`skill_docs`・`vm_reference_cells`・`skill_examples`・`stdlib_doc_examples`・`test_command`・`verify`）を名指しして終了 0。ほかの二台は一回目で終了 0 |
| 件数 | lib 2,125 件成功・33 件無視。統合 43 ターゲットで 651 件成功・失敗 1（下の `random_differential`）・無視 10。formal_build は成功（`sorry` なし）。python_syntax と migrate_selftests（Python 6 件・10 件）は成功 | lib 2,126 件成功・33 件無視（R40.P3 が試験を 1 件足した）。統合 43 ターゲットで 651 件成功・失敗 1（同じ）・無視 10 |
| 外側の時間（`summary.txt`） | m1macmini 449 秒、intelmacmini 480 秒、推論サーバ 1,260 秒（二回の和。二回目の formal_build を含む） | m1macmini 269 秒、intelmacmini 320 秒、推論サーバ 414 秒（二回の和） |
| 元の記録 | [r40.29/work-9fa2dc5fe/](r40.29/work-9fa2dc5fe/)（dry-run・振り分け・走らせ直し・要約と、intelmacmini・推論サーバの記録）。m1macmini の記録は写していない（225,944 バイト、SHA-256 `ac3100d2344efc896744819c44fa2d77f9e235d1c15ba847a52840ef5b19d13f`） | [r40.29/work-d02b01396/](r40.29/work-d02b01396/)（同じ組）。m1macmini の記録は写していない（206,855 バイト、SHA-256 `476dc690ee1f55a0b2a52a743b15ab0d1c42c738842f15b6ce3420c38dafbe4a`） |

写した記録の元の SHA-256（写しは別機のパスを `<repo>` に置き換えたので、元とは一致しない）:

| 記録 | 段の最後の work | 性能の対策の後の work |
|---|---|---|
| `dry-run.log` | `6b321b6b1ae788373cb93d3a3dfcd93bf2db23cc6cb16edc5fdf7caf7fe9ce50` | `c88ec7df5db01d4c43d5faa1b2906139ad06827a4665467192708ab7bca3bd24` |
| `plan.txt` | `5a50d23c38204730d10fe34cb8f6bc60e8801fd8322d2fed2cdcfe0e261cfcca` | `2100db89bd6aeb5772f1ec35af23f440bcae266ee390d9269ca65498454dc83d` |
| `passes.txt` | `58663a011ac96ef7454c91218425e3da94822cefc2050d12165e25772f186b57` | `80b5c456c23ea74d19467d6a7864253a5468ecfd0368da818d39e4e477f82a5a` |
| `summary.txt` | `3bfd11a907fb81f3f47b111e03a5b1c16b43a7a15aebe64ae2c16db230a90459` | `4129454b32bb791ca4763dd3836641fdbfa14c230ad28f5bfe0fa8204958ed1b` |
| `intelmacmini.log` | `2b51a69c8d5eeff08f5394c133fccee5b1be55b2d6213b98174ee53bb4958eed` | `82589d89d46b83995735e95ce47090b8930a8d9c333a46c520bc9f9afed67bd2` |
| `mpgz690edgew.log`（推論サーバ） | `122fa63fa6ab9154d826e55a1ce3bc9def8af6bfcb7e696ea4c0fc87919bfc61` | `0547e3f35c29f35f115793dad1096a71b1c6eede3f6906d9497b9103b6382a53` |
| `mpgz690edgew.pass2.log` | `bf17ccde2630b25a497cf03843038d2698a218e3af3e9ac038d18d4a1f89e012` | `a1684ab31525f551bc33ad02b7d258da3b3ee3e1e3661fefd717752e14ba99c1` |

`random_programs::random_differential` の失敗は、どちらも 300 本の無作為のプログラムで反例 0 件のまま 60 秒の予算を超えたことによる（`9fa2dc5fe` で 79.62 秒、`d02b01396` で 77.31 秒、推論サーバ）。この試験は R30 から別機で予算を超えることが既知である（checks.md 第3節の 5）。取りまとめは `d02b01396` を手元で走らせ直し、55.59 秒で成功した。この手元の再実行の記録のファイルは残っていない（取りまとめの報告による）。`9fa2dc5fe` の手元の再実行は無い。その前の work（`c12350057`）では、手元の再実行が 60.12 秒で予算を超え（反例 0、load 約 5）、単独の再実行が 57.87 秒で成功した。

checks.md 第2節の .29 の行は「一行目の全てと上の追加の全てと release_stack」と固定集合を定める。実際は dry-run の自動の選択（統合 43 ターゲットの全て）で走らせた。固定集合の単位とターゲットは全て自動の選択に含まれ、release_stack は第15.5.3節で別に走らせた。同じ行が求める最大常駐量の計測は付けていない（未取得）。

#### 15.5.3 release_stack と gc-stress

| 欄 | release_stack | gc-stress |
|---|---|---|
| 対象の状態 | HEAD `9fa2dc5fe`（`m014/r40.e`）。台本の比較の基準は `origin/san_benito` だが、`--only release_stack` は分類せずに名指しだけを走らせるので、選択に影響しない | 取りまとめの報告に版と時間の記録が無い（未取得） |
| 実行 | `scripts/check.sh --level work --only release_stack`（`python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release`）、m1macmini | m1macmini で `--features gc-stress` の構成。checks.md 第5節の対象（R40.03 の `replace_values_keeps_keys_and_order` と R40.08 の長い List の `map`） |
| 件数 | `pipeline::tests::stages_fit_the_measured_stack_` で始まる 10 件成功、2,148 件は対象外 | `runtime_builtins` 35 件と、lib の map の 5 件が成功（取りまとめの報告） |
| 終了状態と時間 | 終了 0、外側 140.54 秒（最適化したビルドの 1 分 53 秒を含む） | 未取得 |
| 元の記録 | [r40.29/release-stack.log](r40.29/release-stack.log)（元 1,907 バイト、SHA-256 `340fa03729d8274065797b4481bcd734a6a49d769e892f6f43798df2b4c6c432`） | 記録のファイルは無い |

R40.P3 は `d02b01396` の前に、手元で gc-stress の構成の lib と関係する統合試験（lib 2,133・golden 2・random_programs 7・runtime_builtins 35）、heap-verify の構成、`scripts/check-heap.sh` を走らせて成功している（[R40.P3 の results.md](r40.p3/results.md) の「試験と検査」）。`d02b01396` の release_stack は走らせていない。R40.P12・R40.P3 は再帰の深さを変える変更を含まない見込みで、第15.5.4節の stack_probe の値は増えていない。

#### 15.5.4 stack_probe

`cargo run --release -p benitoite --example stack_probe -- measure <形> max all` を 13 の形で測った（HEAD `d02b01396`、手元）。記録は [r40.29/stack-probe-d02b01396.txt](r40.29/stack-probe-d02b01396.txt)（718 バイト、SHA-256 `162de8b9738b055f3b4fa18e9499c4bb6dc4e7757abadf8a6659b1e299e7f7cd`）。列は形、段、深さ、半分の深さの最小のバイト数、最大の深さの最小のバイト数、一段あたりのバイト数である。比べる値は R30 の終わりの値（[r30/r30.31/results.md](../r30/r30.31/results.md) の表と、`call` を一段 6,250 バイトに改めた [r30/r30.36/results.md](../r30/r30.36/results.md)）である。

| 形 | R40 の終わり（`d02b01396`） | R30 の終わりの一段 | 差 |
|---|---|---|---|
| call | 996, 3,047,424, 6,094,848, 6,119 | 6,250 | −131 |
| binary-right | 498, 573,440, 1,114,112, 2,171 | 2,171 | 0 |
| binary-left | 996, 1,114,112, 2,211,840, 2,204 | 2,204 | 0 |
| pipe | 996, 1,032,192, 2,064,384, 2,072 | 2,204 | −132 |
| unary | 996, 835,584, 1,654,784, 1,644 | 1,644 | 0 |
| parentheses | 996, 147,456, 294,912, 296 | 460 | −164 |
| list-type | 997, 589,824, 1,163,264, 1,149 | 1,149 | 0 |
| function-type | 997, 475,136, 933,888, 919 | 919 | 0 |
| refined-type | 499, 262,144, 524,288, 1,048 | 983 | +65 |
| refinement-predicate | 993, 65,536, 81,920, 32 | 32 | 0 |
| refinement-decomposition | 995, 835,584, 1,654,784, 1,644 | 1,776 | −132 |
| named-refinement-arguments | 997, 65,536, 65,536, 0 | 0 | 0 |
| mutual-data-variance | 1,000, 131,072, 262,144, 262 | 262 | 0 |

`refined-type` の一段の値の増えは、最大の深さのバイト数が R30 の終わりと同じ 524,288 のまま、半分の深さの値が測りの刻み一つ（16,384 バイト）下がったことによる。最大のバイト数は増えていないので、設計者の基準（刻み三つ、約 5% 以内なら記録だけ）の内とみる。ほかの形は同じか減った。`refined-type` の 1,048 は R40.16 の記録の値と同じである（[r40-cx-review/handling.md](r40-cx-review/handling.md) 第4.1節）。

#### 15.5.5 性能 short

| 比べた状態 | 記録 | 達成 | 判定不能 | 退行の疑い |
|---|---|---:|---:|---:|
| R40 の開始 `922bfdd7b` → `9fa2dc5fe`（対策の前） | [2026-11-20-9fa2dc5f-r40-stage-vs-r30](../../../../tools/bench/results/2026-11-20-9fa2dc5f-r40-stage-vs-r30/results.md) | 55 | 31 | 8 |
| 開始版 B0 `80e8127a4` → `9fa2dc5fe`（対策の前） | [2026-11-20-9fa2dc5f-r40-stage-vs-b0](../../../../tools/bench/results/2026-11-20-9fa2dc5f-r40-stage-vs-b0/results.md) | 88 | 3 | 3 |
| R40 の開始 `922bfdd7b` → `d02b01396`（対策の後） | [2026-11-20-d02b0139-r40-final-vs-r30](../../../../tools/bench/results/2026-11-20-d02b0139-r40-final-vs-r30/results.md) | 30 | 60 | 4 |
| 開始版 B0 `80e8127a4` → `d02b01396`（対策の後） | [2026-11-20-d02b0139-r40-final-vs-b0](../../../../tools/bench/results/2026-11-20-d02b0139-r40-final-vs-b0/results.md) | 88 | 5 | 1 |

コマンドは `python3 tools/bench/compare/run.py --tier short --state before=<比べる版> --state after=<版>` で、手元で走らせた。対策の前の退行の疑い 8 件（`interval-range-64`・`-256`、`runtime-list-short`、`classes-300`、`higher-0-300`、`order-string`・`order-map`・`order-record-candidates`）の原因は [perf-r40-findings.md](perf-r40-findings.md) で単位ごとに分けた。対策は R40.P12（型検査）と R40.P3（`List.tail`）である。

対策の後に残った退行の疑い（中央値、秒）:

| 行 | R40 の開始 → 対策の後 | B0 → 対策の後 | 残る理由 |
|---|---|---|---|
| interval-range-256 | 0.04149 → 0.06825 | 0.04118 → 0.06924 | R40.12 が加えた篩の検査（Checked* の篩型と精密な射影の義務）の費用。対策の前は 0.1194 だった。残りの対策の候補（同じ形の義務の判定の使い回し）は docs/todo の TODO-349 |
| interval-range-64 | 0.01990 → 0.02772 | 0.02700 → 0.02700（疑いなし） | 同じ |
| runtime-list-short | 0.02793 → 0.03268 | 0.02987 → 0.03127（疑いなし） | 約 5 ms の差は、標準の本体が要素ごとに `get` 一回の代わりに `head` と `tail` を呼び、`Option.Some` を二つと頭を一つ作る字面による（R40.P3 の「計画からのずれ」4）。設計者の決定で本体の字面は変えない。対策の前は 0.0552 だった |
| order-map-candidates | 0.02201 → 0.02448 | 0.04140 → 0.02315（速くなった） | 標準の宣言と本体の篩の付いた署名が増えたことによる検査の固定の費用とみる（perf-r40-findings.md 第4節の見立て。分けて測っていない） |

checks.md 第6節は、群 A〜D の各取り込みの後に short を一回ずつ走らせると定めていたが、群 B〜D の取り込みの後の short は走らせていなかった。退行の疑いがどの単位で入ったかは、段の終わりの調べ（perf-r40-findings.md）が単位の版を一つずつビルドして測って分けた。群 B の取り込みの後に求めた `List.map`・`filter`・`Map.map` の確保の回数も、段の終わりの調べと R40.P3 で測った（R40.08 の前の 31 万回が、R40.08 の後に 87 万回、R40.P3 の後に 52 万回。`List.map` の 10 万要素）。

#### 15.5.6 derive の試験と例の三コマンド

R40.24b（[r40.24/results.md の続き](r40.24/results.md#続きr4027-の後)）で、基準 `ee5e425dc8f89c021b3c09c4169c4f948d5e0930`（`m014/r40.e`）に R40.24b の変更（`173f9c7b4`）を足した状態で行った。

| コマンド | 終了 | 結果 |
|---|---:|---|
| `python3 -B tools/derive/test_derive.py` | 0 | 67 件、`OK`（129 秒） |
| `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | 0 | `generated regions and records match` |
| `benitoite check tools/derive/examples/People.bnt`・`benitoite test …/People.bnt` | 0・0 | test は 2 件成功 |
| `benitoite check tools/derive/examples/Bounded.bnt`・`benitoite test …/Bounded.bnt` | 0・0 | test は 4 件成功 |

`173f9c7b4` の後に入った R40.28 の `9fa2dc5fe` は文書だけを変え、R40.P12・R40.P3 は derive の道具と例を変えない。ただし R40.P12 は型検査器を変えるので、例の `check`・`test` は `d02b01396` では走らせていない。段の最後の work（`9fa2dc5fe`）の migrate_selftests と python_syntax は derive の道具の構文と移行の自己検査であり、`test_derive.py` の全件ではない。

#### 15.5.7 計画からのずれ

- 群 B〜D の取り込みごとの short を走らせていなかった（第15.5.5節）。
- 段の最後の work は固定集合でなく dry-run の自動の選択で走らせ、最大常駐量の計測を付けなかった（第15.5.2節）。
- gc-stress の結果と、`d02b01396` の手元の `random_differential` の再実行には、記録のファイルが無い（第15.5.2節・第15.5.3節）。
- checks.md 第2.1節が定める「群ごとの節に、取りまとめの work の行（単位・基準・コマンド・終了・時間・名指しした残り）をまとめる」記録は、群ごとには書いていない。単位ごとの取りまとめの work は、一部の単位の results.md の「取りまとめの work」の節と、effort-ledger.md の行にある。段の最後の work と対策の後の work は、全ての単位と全ての統合ターゲットを走らせている。
- `d02b01396` で release_stack と derive の例のコマンドを走らせていない（第15.5.3節・第15.5.6節）。

### 15.6 R50 へ送った義務と docs/todo へ回した項目

R50 へ送った義務は [obligations.md](obligations.md) の末尾の表（「R40 で R50 へ送った義務」）の二行である。

| 義務 | 閉じる条件の要点 |
|---|---|
| 区間の比較の除外を戻す | `export_interval_identity` の range の 30 定義と `interval::vm::export_interval_vm` の 32 定義、`export_interval_manifest` の `outsideDependentFunction` の全件（PureJson の 4 定義を含む）を除外の一覧から外し、依存する関数の型を書き出して比較が通る |
| 解き手の含意の証明書の書き出し | 処理系の交換の書き出しが解き手の証明書を Lean の鍵（R40-L.13f・R40-L.16b の規則）で `logicCertificates` に載せ、F-CONN の `surfaceCheckAll` で一致しない行が出ない |

docs/todo には、docs/todo の中のコミット `9fd38ec46` で次を足し、TODO-337（型の決まらない値が義務の文脈や型に残ると処理系の不具合になる）を閉じた。TODO-337 の再現の入力は、R40.15c で終了状態 3 から E0407 になった。

| 項目 | 内容 | 出どころ |
|---|---|---|
| TODO-349 | 同じ形の篩の義務の判定の結果を、同じ本体の中で使い回す（TODO-028 の子） | 性能の調べ、R40.P12 |
| TODO-350 | 篩型の束縛名 `BinderName` の文字列を、型の写しのたびに複製する（TODO-028 の子） | R40.P12 |
| TODO-351 | 型の決まらない局所が篩の義務に関係しないとき、記録する文脈から除いて受理する | R40.15c |
| TODO-352 | 篩の中の測度と射影の呼び出しで、名前付きの引数の名前を照合しない | RV-R40.CX 軽-3 |
| TODO-353 | ラムダの `return` に置いた if の式の枝へ、結果の篩の期待の型が渡らない | RV-R40.CX 軽-4、R40-L.14g |
| TODO-354 | 精密な `List.isEmpty` の結果を、if の枝の事実に使えない | RV-R40.DF 情報-1、R40.27 |
| TODO-355 | handle で受けた失敗の値の篩を使えない | R40.31b、RV-R40.DF 中-1 |
| TODO-356 | 型の表示で、篩の述語が表層に無い測度の名前と `and(…)` の形になる | RV-R40.DF 軽-5、R40.27 |
| TODO-357 | リストのリテラルを、呼び出しの引数の位置の外でも値として扱う | R40-L.12b、R40-L.07c |
| TODO-358 | Lean の表層の推論で、証明書の鍵が重なりうる箇所が残る | R40-L.13f、R40-L.16b |
| TODO-359 | 篩付きの欄を持つ利用者の record の値の篩を、Lean の実入口と照合する（`pos_effect`） | R40.27、RV-R40.DF 軽-3、R40-L.31h |

### 15.7 残り

| 残り | 状態 |
|---|---|
| 段末のレビュー | 実施した（第15.9節）。ChatGPT Pro は依頼文の二版ともセキュリティの判定で止まったので、設計者の指示で Claude に替えた |
| 段末のレビューの処置 | 済み（第15.9節） |
| 設計者の受け入れ | 済み（2026-11-20。見なかった範囲は、群 D の道具が RV-R40.DF、標準の署名と Lean の契約の一致が `refinement_exchange_contracts_match_lean` の試験、解き手の推論の強さが R50 の証明書の書き出しの義務で覆うとして、補いのレビューを置かずに受け入れた）。改造の README.md の段の表へ R40 の行を足した |
| plan.md に無い決定の記録（第15.4節の四つ） | 記録した。計画の枝 `m014/r40-plan` の決定の行（2026-11-20 の四行）を `987eb8e07` で取り込んだ |

### 15.8 最終の版の確かめ直しと公開の前の整え

R40.P3 がリストの実行時の表現を変えたので、`987eb8e07`（`d02b01396` に計画の決定の行を足しただけの版）で、次を m1macmini で走らせ直した。

| 検査 | コマンド | 結果 |
|---|---|---|
| 最適化したビルドでの深い再帰の試験（release_stack） | `scripts/check.sh --level work --only release_stack` | 終了 0、10 件成功（25.97 秒） |
| derive の生成記録の照合 | `cargo build -p benitoite --example derive_inventory` の後、`python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | 終了 0、`generated regions and records match` |
| derive の例 | `benitoite check`・`benitoite test` を `tools/derive/examples/People.bnt`・`Bounded.bnt` に | どれも終了 0（2 件・4 件成功） |

段末のレビューの枝を公開する前に、改造の文書に残っていた手元の絶対パスを `<repo>`・`../Benitoite-*`・`<tmp>` に、別機の名前を「別機A」「別機B」「別機C」に書き換えた（記録の SHA-256 を引く箇所は無いことを確かめた）。`r10a/lmr-codex/` の Python の台本の中の一時のディレクトリの文字列は、置き換えの規則そのものなので残した。2026-11-25 に、設計者の指示で、改造の文書の「別機A」「別機B」「別機C」の符号をホスト名（m1macmini・intelmacmini・mpgz690edgew）に戻した。

docs/todo の TODO-348（if の式の枝で条件の比較の事実を使わない）は、R40.14b で直っていた。最終の版で、`return if x >= 0 then x else 0 end if` を `Integer{v | v >= 0}` に寄せる形を受理し、偽の枝を `-1` にした形を E0474 で断ることを確かめ、docs/todo の中のコミット `8bd1084` で閉じた（試験は `tests/refinement_domains.rs`）。

### 15.9 段末のレビューと処置

段末のレビューは、J-R40-1 の ChatGPT Pro に、型規則と形式化の一致の学術的なレビューとして頼んだ（[依頼](../reviews/RV-R40-stage-request.md)、公開の枝 `review/r40-stage`、`9c2c2e3a1`）。依頼文の一版と、証明書・鍵などの語を言い換えた二版の両方がセキュリティの判定で止まったので、設計者の指示でレビューアを Claude Opus 5.5 のサブエージェント（文脈なし）に替えた。依頼の中身は同じである。

[RV-R40-stage](../reviews/RV-R40-stage.md) の判定は条件付きで可（重 1・軽 1・情報 4）。処置は次のとおり。

| 所見 | 処置 |
|---|---|
| 重-1 括弧で囲んだ頭の呼び出しで、リストのリテラルの長さを後続の引数の義務に使い受理する（P1 の違反。R40.15 で入った） | R40-L.13g（[results](r40-l.13g/results.md)、`10192a9c1`）で、Lean の実入口が q01・q09・q11（逆変の位置）を証明書の有無によらず断ることを確かめた（閉じない問い合わせに反例があり、証明書が存在しない）。R40.42（[results](r40.42/results.md)、`c1118e840`）で、括弧の頭を値の引数の直接の頭にしないようにし、13 行の表で受理・拒否を固定した。括弧の頭のスカラーの値は Lean も証明書付きで受理するので、処理系も受理のまま |
| 軽-1 直接の頭の判定が三か所で別々 | R40.42 で型検査の二つを `is_direct_value_callee` にまとめ、中間表現との差（欄の関数と生成判定関数。型検査が狭い側）を一か所に書いた |
| 情報-1 混在の呼び出しのラムダの引数へ、スロットを含む期待型が渡る（R40 の前から） | R50 の義務の表（`obligations.md`）に足した |
| 情報-2〜4 | 問題なし |

取り込みの後の work（`9abc59506`、基準 `4d191182b`、三台の別機に分けた）は、全ての単位が終了 0 だった。`random_programs` の `random_differential` だけが mpgz690edgew で 60 秒の予算を超えた（78.10 秒、反例 0 件。第15.5節の前の work と同じ）。手元で `cargo test --locked -p benitoite --test random_programs` を走らせ直し、7 件成功（`random_differential` は 55.24 秒）を確かめた。Lean は既定のビルドが通った（`sorry` なし）。

レビューが見なかった範囲は、群 D の生成物と道具、`inventory-final.md` の 176 名と Lean の契約の行の一行ずつの照合、解き手と `Certificate.check` の推論の強さの全面の比較である（報告の末尾）。
