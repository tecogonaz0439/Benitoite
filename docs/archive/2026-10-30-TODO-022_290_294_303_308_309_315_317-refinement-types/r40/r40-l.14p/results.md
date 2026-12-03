# R40-L.14p 非空の篩が `try`・`|>`・`Result.mapError` を通ると失われる原因の切り分け

2026-11-20。担当は Claude（Opus 5.5 のサブエージェント）。`<repo-r40b>` は処理系の作業木（ブランチ `m014/r40.14`、HEAD `6dbaf0cf99a373753a2f4ed19eee51d3224199a1` に R40.14 の未コミットの変更を載せた状態。読むだけ）、`<repo>` は Lean の作業木（ブランチ `m014/r40-lean-x`、基準 `4ac109f13a02c0b07f3599de4da9c4fcb9790859`）を表す。`<shared>` は指定された控え・ロック・記録の保存先、`<main-repo>` は取りまとめのリポジトリ、`S/` は `<repo>/formal/Benitoite/Release/Refinement/Surface/` である。

## 1. 結論

**(a)**。J-R40-23 の案 (d) の帰結で処理系が断る。Lean も、処理系が選ぶ型引数（基の List）を書き出した形を断る。

- 穴の部分適用 `Result.mapError(r: _, f: ...)` は、展開後のラムダ `function(r: Result[T, X]) -> Result[T, String]` を作る。このラムダの型は「生成する型」であり、未固定の型引数 `T` がその引数の位置（負の位置）に現れる。処理系は (d) に従い、`T` の頂上の篩を採らずに基の型 `List[Integer]` に決める。結果は `Result[List[Integer], String]` になり、`try` の後の値は非空の篩を持たない。
- パイプは左辺をこのラムダに一引数で渡すだけであり、篩を落とす原因ではない。穴の部分適用をパイプなしで直接呼ぶ形（w6）でも、同じく断られる。
- Lean は、型引数を書き出したとおりに判定する。`T = List[Integer]` の形は断り、`T = NonEmptyList[Integer]` の形は受理する（第3節）。したがって、Lean の規則にも処理系の推論の手順にも欠けはない。断る理由は、(d) の既定が穴の部分適用にも及ぶことだけである。処理系の既存の試験「partial call creates a negative position」は、この適用範囲を意図して固定している（第4節）。

利用者が書き換えれば通る形は三つある（処理系ではどれも受理。第2節）。

1. 穴を使わない位置 0 のパイプ: `try nonempty([3, 4]) |> Result.mapError(f: lambda(error) return Trait.Show.show(error)) or return`（w7。Lean も受理）。
2. 直接の呼び出し: `try Result.mapError(r: nonempty([3, 4]), f: ...) or return`（w9。Lean の (2) と同じ形）。
3. 束縛に注釈を書く: `bind r: Result[NonEmptyList.NonEmptyList[Integer], String] <- nonempty([3, 4]) |> Result.mapError(r: _, f: ...)` の後に `try r or return`（w8）。注釈から固定の層が流れ込む類は、既定の対象から外れる（第4節）。

交換試験の入力 `checked-lists.bnt` を変えずに受理させるには、(d) の適用範囲を狭める処理系の変更が要る（第5節）。Lean の変更は要らない。

## 2. 処理系の探り

`<repo-r40b>/target/debug/benitoite check <file>` で判定した。入力と出力は [probe/](probe/) に置いた（`<名前>.bnt` と `<名前>.bnt.out`。出力の最後の行が終了状態）。各ファイルは次の二つの源を持ち、得た値を `NonEmptyList.head` へ渡す。

- `nonempty(values)`: `Result[NonEmptyList.NonEmptyList[Integer], NonEmptyList.EmptyListError]` を返す（交換試験の入力と同じ本体 `NonEmptyList.fromList(values)`）。
- `refined(values)`: `Result[List[Integer]{v | 0 < List.length(v)}, String]` を返す利用者の関数。本体は `case [first, ..rest]` の腕で `List.append(xs: rest, x: first)` を束縛して返す（第6節の補足のとおり、他の書き方は処理系が断る）。

mapError の `f` はどれも `lambda(error) return Trait.Show.show(error)` である。

| 変種 | 形 | `nonempty` | `refined`（変種 (5)） |
|---|---|---|---|
| (1) v1 | `bind x <- try src([3, 4]) or return` | 受理 | 受理 |
| (2) v2 | `bind r <- Result.mapError(r: src([3, 4]), f: ...)`・`bind x <- try r or return` | 受理 | 受理 |
| (3) v3 | `bind r <- src([3, 4]) \|> Result.mapError(r: _, f: ...)`・`bind x <- try r or return` | E0474（`head(x)` の `x`） | E0474（同） |
| (4) v4 | `bind x <- try src([3, 4]) \|> Result.mapError(r: _, f: ...) or return`（元の一行の形） | E0474（同） | E0474（同） |
| w6 | `bind x <- try Result.mapError(r: _, f: ...)(src([3, 4])) or return`（穴をパイプなしで適用） | E0474（同） | E0474（同） |
| w7 | `bind x <- try src([3, 4]) \|> Result.mapError(f: ...) or return`（穴なし、位置 0） | 受理 | 受理 |
| w8 | (3) の `bind r` に `Result[List[Integer]{v \| 0 < List.length(v)}, String]` の注釈 | 受理 | 受理 |
| w9 | `bind x <- try Result.mapError(r: src([3, 4]), f: ...) or return`（直接の呼び出しの一行） | 受理 | 受理 |

断られた行の診断は、どれも E0474「the refinement condition is not satisfied」で、`NonEmptyList.head(x)` の引数 `x` を指す。`try`・`|>`・`mapError` の式そのものは断られない。篩の有無は、穴の部分適用の有無だけで決まる。`nonempty` と `refined` の差（標準の別名か、篩付きの型を直接書いたか、エラーの型が何か）は判定に影響しない。

## 3. Lean の判断

新しい例のモジュール `S/NonEmptyPipeEntryExamples.lean` を置き、`formal/Benitoite.lean` の末尾で import した。実入口 `CheckAccept.checkProgramAccepted` に、利用者の関数 `mapError`・`source`・`needs`・`probe` からなるプログラムを渡す。

- `mapError[T, X, Y](r: Result[T, X], f: function(error: X) -> Y) -> Result[T, Y]`: 標準の `Result.mapError` と同じ署名と本体の照合である（Lean の標準の表に `Result.mapError` が無いため利用者の関数として置いた）。
- `source(xs: NonEmptyList[Integer]) -> Result[NonEmptyList[Integer], String]`: `Result.Ok(xs)` を返す（処理系の探りの源の代わり）。
- `needs(value: NonEmptyList[Integer]) -> Integer`: 非空を要求する受け手（`NonEmptyList.head` の代わり。この作業木の Lean には NonEmptyList の公開名の表がまだ無い）。
- `probe(xs: NonEmptyList[Integer]) -> Result[Integer, String]`: 各変種の本体で、末尾は `return Result.Ok(needs(value: x))`。

型の名前 `NonEmptyList[Integer]` は展開済みの `nonemptyType int` で書いた。表層の入力は型検査器が選んだ型引数を書き出した形なので、各形を `T = NonEmptyList[Integer]` と `T = List[Integer]` の二通りで置いた。穴の部分適用は `.partialCall`（穴の型 `Result[T, String]`、展開後の結果型 `Result[T, String]`）を `.pipe` の右辺に置いた。検査器はこの形を `E_PartialCallDirect` でラムダの型にし、`E_PipeApply` で左辺を渡す（`CheckInfer.lean` の `inferPartialFuel`・`inferPipeFuel` の最後の場合）。

| 変種 | Lean の定義 | `T = NonEmptyList[Integer]` | `T = List[Integer]` |
|---|---|---|---|
| (1) try だけ | `tryOnlyDef` | 受理（T なし） | — |
| (2) 直接の呼び出し | `directDef` | 受理 | 拒否 |
| (3) 穴とパイプを束縛してから try | `pipeBoundDef` | 受理 | 拒否 |
| (4) 元の一行の形 | `pipeTryDef` | 受理 | 拒否 |
| 書き換え 1（穴なし、位置 0） | `pipePositionDef` | 受理 | 拒否 |

拒否は、どれも段 `typing`、`kind = rejected`（打ち切りの `unknown` でない）、`path = [0, 3, 1]`（`probe` の本体）、理由 `type or certificate check failed` である。`T = List[Integer]` では `x` が空でありうるので、`needs` の引数の篩の含意 `⊢ 0 < List.length(x)` が成り立たない。

線形の義務は前提の原子を閉じるだけである。`CheckedRangeEntryExamples` と同じ探索で検査する証明書を渡した版（`entry`）と、証明書を渡さない版（`entryPlain`）の両方で、(3)・(4) の受理を確かめた（後者は検査器の既定の候補で通る）。`lengthMapLocalCertJson` に倣う交換の証明書の版は不要と判断して置かなかった。

B2 の出力の該当行（`info: S/NonEmptyPipeEntryExamples.lean:<行>:<列>:` を省いた）:

```text
(1) try だけの受理: true
(2) 直接の呼び出し T=NonEmptyList の受理: true
(2 対照) 直接の呼び出し T=List の拒否: true
(3) 穴とパイプ T=NonEmptyList の受理: true
(3 対照) 穴とパイプ T=List の拒否: true
(4) 一行の形 T=NonEmptyList の受理: true
(4 対照) 一行の形 T=List の拒否: true
(書き換え) 位置 0 のパイプ T=NonEmptyList の受理: true
(書き換え 対照) 位置 0 のパイプ T=List の拒否: true
(2 対照) 実入口の結果: Except.error
  (CheckAccept.EntryError.typing { path := [0, 3, 1], reason := "type or certificate check failed" })
(3 対照) 実入口の結果: Except.error（同上）
(4 対照) 実入口の結果: Except.error（同上）
(3) 証明書なしの受理: true
(4) 証明書なしの受理: true
```

処理系と Lean の対応:

| 変種 | 処理系の選ぶ T | 処理系 | Lean（同じ T） | Lean（T = NonEmptyList） |
|---|---|---|---|---|
| (1) | — | 受理 | 受理 | — |
| (2) | NonEmptyList（正の位置だけ） | 受理 | 受理 | 受理 |
| (3) | List（(d) の既定） | E0474 | 拒否 | 受理 |
| (4) | List（(d) の既定） | E0474 | 拒否 | 受理 |
| 書き換え 1 | NonEmptyList | 受理 | 受理 | 受理 |

処理系の選ぶ T の列は、次節のソースを読んで得た。処理系の書き出しを直接見てはいない（`check` は型引数を出さない）。w8 で注釈を書くと受理されることが、(3)・(4) の T が基の型であることの傍証である。

## 4. 篩を落とす箇所

### 脱糖と型検査の形

- 01-02「パイプ」の【決定】は、直接の穴がある右辺について「先に作る関数へ一引数で適用する」と定める。01-02「部分適用のプレースホルダ」は、穴を含む呼び出しをラムダへ展開する。01-12 の脱糖の表のパイプの行は `let t ⇐ ⟦e1⟧ in ⟦e'⟧` であり、`e'` は 01-02 の規則で `t |> e2` を展開した式である。元の一行は `try (λ(r). Result.mapError(r: r, f: g))(nonempty([3, 4]))` に当たる。
- 脱糖 `crates/benitoite/src/ir/desugar/exprs.rs` の `pipe` は、右辺が穴のない呼び出しなら `call(c, Some(left))`（位置 0 への挿入）、それ以外は `prepare`（穴の呼び出しからラムダを作る）と `invoke` で左辺を渡す。
- 型検査 `crates/benitoite/src/typeck/generate.rs` の `pipe` も同じく分かれる。穴のある右辺は `ctx.expr(&p.rhs)` で部分適用の関数の値を作り、`apply` で左辺を渡す。このとき、篩の層の規則に `LayerRule::CallSignature { partial: Some(..) }`（射影は `PartialProjection::Function`）が積まれる。

### 既定を付ける関数

`crates/benitoite/src/typeck/solve/layers.rs` の `mark_default_arguments`（02-05「篩の層の決定」）が `non_positive_result_arguments` を呼び、返った型引数の類に `default_base` を付ける。`non_positive_result_arguments` は二つの源から非正の位置を集める。

1. 呼び出しの関数の型の戻り値（`function.ret`）。`Result.mapError` の戻り値 `Result[T, Y]` では `T` は正の位置なので、(2) の直接の呼び出しでは既定が付かない。
2. 穴から作る関数の型（コメント「穴から作る関数も生成する型である。元の関数の戻り値だけでは負の位置を見落とす」）。`partial.project(function, call)` が作る `function(r: Result[T, X]) -> Result[T, Y]` では、`T` は引数の中にあり、`collect_non_positive_arguments` の `ITy::Fn` の場合で極性が反転して負になる。ここで `T` が既定の対象に入る。

この経路は J-R40-23 の (d) の「未固定の型引数が生成する型の負の位置に現れる」場合に当たる。`mark_default_arguments` は、固定の層（注釈など）から流れ込む類を `annotated` として既定の対象から外す。w8 の注釈が効くのはこのためである。

この適用範囲は既存の試験 `crates/benitoite/src/typeck/tests/refinement.rs` の行「partial call creates a negative position」（Lean の対応は `E_Partial`・`TelLe.param`）が固定している。その行は、`choose(left: Set.fromList(xs: xs), right: _)` の部分適用を `bind f` で名前に束縛し、後で別の値 `Set.empty()` を渡す。頂上の篩を採ると、その後の呼び出しが断られる。(d) が守るのはこの形である。

## 5. 直すなら（設計者の判断が要る）

J-R40-23 の決定の範囲を変えるので、処理系だけの判断では直さない。直す場合の候補を示す。

- 箇所: `layers.rs` の `non_positive_result_arguments` の二つ目の源。穴から作る関数が、パイプの右辺として作られてその場で一度だけ適用される場合（`generate.rs` の `pipe` の else の枝。必要なら `f(_)(x)` の直接の適用も）に限り、その関数の型を非正の位置の源に数えない。規則として作る印（例えば `partial` に「直ちに適用」の印を足す）が要る。名前に束縛する・引数に渡すなど関数の値が外へ出る場合は、今の (d) をそのまま保つ。
- 理由の候補: その場で適用する関数は外へ出ない。引数の型 `Result[T, X]` に入る値は左辺の一つだけであり、`T` を左辺の頂上の篩にしても、後の呼び出しと衝突しない。戻り値の位置の既定（一つ目の源）は変えない。
- Lean: 変更は要らない。Lean は書き出された型引数をそのまま判定し、`T = NonEmptyList[Integer]` の (3)・(4) を受理する（第3節）。J-R40-23 の「処理系だけの変更で判定は一致する」という性質は保たれる。
- 試験: 「partial call creates a negative position」の行は残す。パイプで直ちに適用する形の行（`ArgumentShape::Refined`）と、`checked-lists.bnt` の交換試験を受け入れの確かめに使う。受理を広げる変更なので、逆変の位置の探り（スロットを参照する篩を引数の位置に置く形。例えば `x |> f(callback: _)` で `T` が関数の引数の中にある場合）を必ず入れる。

直さない場合は、`checked-lists.bnt` の一行を第1節の書き換えのどれか（例えば穴なしの位置 0 のパイプ）にし、J-R40-11 の「書ける形を狭める」一覧へ「穴の部分適用を通った精密な型引数は基の型になる」を実用への影響とともに足す必要がある。交換試験の入力を変えるので、これも設計者の判断になる。

## 6. 補足（本単位では調べていない）

変種 (5) の源を書く途中で、利用者の関数で篩付きの List を返す次の書き方を処理系が断った（[probe/](probe/) の `refined-*`）。どれも E0474 である。

| ファイル | 形 | 結果 |
|---|---|---|
| refined-a | 文の `match` の `case [] -> return Result.Error("empty")` の後の `case nonempty -> return Result.Ok(nonempty)` | 後者を断る |
| refined-b | `return match values with case [] -> Result.Error("empty") case [first, ..rest] -> Result.Ok(values)` | 両方の腕を断る |
| refined-g | `return Result.Ok([1, 2])`（リテラル） | 断る |
| refined-h | `fromList` と同じ本体を総称の利用者の関数で書く | 両方の腕を断る |
| refined-i | `Option` を返す同じ形と、腕の中の注釈付きの束縛 | 全て断る |
| refined-j・k | `List.append` の結果を束縛して `Result.Ok` で返す | 受理 |

refined-g は J-R40-5（リストのリテラルの長さ、R40.15）の前なので予想どおりである。refined-a・h・i の `case nonempty ->`（`case []` の後の変数の腕）は、標準の `NonEmptyList.fromList` の本体と同じ形だが、利用者の関数では断られる。refined-b の `Result.Error("empty")` の腕は、文の `return` の形（refined-a）では断られないのに、`return match` の形では断られる。J-R40-12 の案 B（照合の対象と外側の変数を結ばない）との関係を含め、別の単位で切り分ける必要がある。

## 7. 検査のコマンドと出力

lake は全て `env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh claude …` で、`formal/` から走らせた。build と一つのファイルは `/usr/bin/time -l` で包んだ。

| 記号 | コマンド（lake の引数） | 最終の出力 | 最大常駐量 |
|---|---|---|---|
| C1 | `env lean -M 12288 Benitoite/Release/Refinement/Surface/NonEmptyPipeEntryExamples.lean`（最初の版） | 7個の `#guard` が `true`、`rc=0` | — |
| B1 | `build`（証明書なしの `#guard` に直し、import を足した後） | `Build completed successfully (2557 jobs).`、`wait=0s run=29s rc=0` | 2,588,819,456 |
| B2 | `build`（書き換え 1 の `#guard` を足した後。最終） | `Build completed successfully (2557 jobs).`、`wait=0s run=31s rc=0` | 2,590,523,392 |
| A-L | `env lean -M 12288 ../docs/…/r40/r40-l.14p/axioms.lean` | `wait=0s run=1s rc=0` | — |

B2 の後に Lean のソースを変えていない。処理系は `<repo-r40b>` のビルド済みの `target/debug/benitoite` で `check` だけを走らせ、Rust のビルドと試験は走らせていない。

## 8. 公理・言明の監査

[axioms.lean](axioms.lean) の12名の結果:

```text
nonemptyType, StandardModel.constructors                       - does not depend on any axioms
StandardModel.program                                          - [propext]
StandardModel.builtins, CheckInfer.inferBlockExpected, CheckAccept.checkProgramAccepted,
checkProgramAccepted_ok, checkProgramAccepted_sound, preservation, steps_preservation, progress,
effect_soundness                                               - [propext, Classical.choice, Quot.sound]
```

例のモジュールの非公開の補助（`certifiedInput`・`accepted`・`rejected`）は、B2 の中の `#print axioms` で `[propext, Classical.choice, Quot.sound]` である。

- 変更したファイル: `formal/Benitoite.lean`（import を一行）。新しいファイル: `S/NonEmptyPipeEntryExamples.lean`、本書、`axioms.lean`、`probe/`。既存の規則・表・本体・例・主な言明のファイルは触っていない。
- 新しい Lean のソースに `sorry`・`axiom`・`admit`・`unsafe` は無い（`admit` の一致は欄の名前 `admitsDec` だけ）。`git diff --check` は終了0。
- 公理・信頼条件・主な言明・既存の `#guard` の期待を変えていない。新しい公開の定義は無い。
- Rust のソースと試験は変えていない（`<repo-r40b>` は読むだけ）。git の書き込み操作はしていない。
