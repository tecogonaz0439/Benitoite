# R40-L.10g の結果（Map・Set の map・filter の実入口の局所確認）

2026-11-20。基準 B_WORK は `31f622883a78f944a31ec6cc616ff559bad36d94`、作業末の HEAD も同じである（git の書き込み操作をしていない）。`<repo>` は依頼された作業木、`L/` は `<repo>/formal/Benitoite/Release/Refinement/` の略である。担当は Claude（Opus 5.5 のサブエージェント）。外側の所要は約20分で、共有ロックの待ちは合計約10秒である。

処理系の単位 R40.10 が止まった理由（新しく受理する形について、実入口 `CheckAccept.checkProgramAccepted` の同じ入力の `#guard` が無い）に対し、その局所の証拠を置いた。Lean の契約（`StandardCollectionRefinedBodies.higherTel`）・本体・合成表の行は変えていない。

## 1. 変更したファイル

| ファイル | 内容 |
|---|---|
| `L/Surface/MapSetHigherEntryExamples.lean`（新規、347行） | 宣言表の4件と受理・拒否の11件、計15件の `#guard`、補題5件。第2節・第3節 |
| `<repo>/formal/Benitoite.lean` | 例のモジュールの import を末尾に加えた（`CheckedRangeEntryExamples` と同じ登録の仕方） |
| [axioms.lean](axioms.lean)（新規） | A-L の5件 |
| 本書 | 結果の記録 |

公理・信頼条件、既存の定理の結論、既存の `#guard` の期待は変えていない。

## 2. 入力と Lean の判断

処理系の `refinement_domains` の行へそのまま写せるように、表層の字面で書く。型引数は処理系が推論する形であり、Lean の入力では `Map.map` に `[Integer, Integer, Integer]`、`Map.filter`・`Set.map` に `[Integer, Integer]`、`Set.filter` に `[Integer]` を明示し、効果の引数は空である。実引数は全て局所の名前で、ラベルは標準のソース（`Map.bnt`・`Set.bnt`）と同じ `m`・`s`・`f`・`p` である。

全ての行の関数は次の形である（`<params>`・`<ret>`・`<call>` を表の欄で置き換える）。

```benitoite
function probe(<params>) -> <ret>
  return <call>
end function
```

| 行 | `<params>` | `<ret>` | `<call>` | 期待 | Lean の判断 | 根拠の定義名 |
|---|---|---|---|---|---|---|
| (a) | `m: Map[Integer, Integer], f: function(key: Integer, value: Integer) -> Integer` | `Map[Integer, Integer]{r \| Map.size(r) = Map.size(m)}` | `Map.map(m: m, f: f)` | 受理 | 受理 | `higherTel true false`（b108）、`StandardModel.collisionBody`、`FunctionNames.publicTarget` |
| (a 上限) | (a) と同じ | `Map[Integer, Integer]{r \| Map.size(r) <= Map.size(m)}` | (a) と同じ | 受理 | 受理 | 同上 |
| (b) | `m: Map[Integer, Integer], p: function(key: Integer, value: Integer) -> Boolean` | `Map[Integer, Integer]{r \| Map.size(r) <= Map.size(m)}` | `Map.filter(m: m, p: p)` | 受理 | 受理 | `higherTel true true`（b109） |
| (b 対照) | (b) と同じ | `Map[Integer, Integer]{r \| Map.size(r) = Map.size(m)}` | (b) と同じ | 拒否 | 拒否（義務の証明の失敗） | 同上 |
| (c) | `s: Set[Integer], f: function(value: Integer) -> Integer` | `Set[Integer]{r \| Set.size(r) <= Set.size(s)}` | `Set.map(s: s, f: f)` | 受理 | 受理 | `higherTel false false`（b110） |
| (c 対照) | (c) と同じ | `Set[Integer]{r \| Set.size(r) = Set.size(s)}` | (c) と同じ | 拒否 | 拒否（義務の証明の失敗） | 同上 |
| (d) | `s: Set[Integer], p: function(value: Integer) -> Boolean` | `Set[Integer]{r \| Set.size(r) <= Set.size(s)}` | `Set.filter(s: s, p: p)` | 受理 | 受理 | `higherTel false true`（b111） |
| (d 対照) | (d) と同じ | `Set[Integer]{r \| Set.size(r) = Set.size(s)}` | (d) と同じ | 拒否 | 拒否（義務の証明の失敗） | 同上 |
| (e 対照) | `m: Map[Integer, Integer], f: function(key: Integer, value: Integer) -> Integer` | `Map[Integer, Integer]` | `Map.map(m: m, f: f)` | 受理 | 受理 | b108、`TelLe.param` |
| (e) | `m: Map[Integer, Integer], f: function(key: Integer, value: Integer{v \| 0 <= v}) -> Integer` | `Map[Integer, Integer]` | `Map.map(m: m, f: f)` | 探り | 拒否（義務の証明の失敗） | `TelLe.param`・`TelClosure.apply`（`L/Le.lean`・`L/TelApplication.lean`） |
| (e2) | `m: Map[Integer, Integer], f: function(key: Integer, value: Integer{v \| v <= Map.size(m)}) -> Integer` | `Map[Integer, Integer]` | `Map.map(m: m, f: f)` | 探り | 拒否（義務の証明の失敗） | 同上 |

受理が得られなかった行は無い。

### 2.1 拒否の段

拒否の `#guard` は補助 `proofRejected` で確かめる。次の二つが共に真のときだけ真である。

1. 実入口の結果が `.error (.typing e)` で、`e.kind == .rejected` かつ `e.reason == "type or certificate check failed"` である。この理由の文字列は、推論が成功した後の案内の再検査（型と証明書の再検査）の失敗（`Check.proofFailure`、`L/Surface/CheckEntrypoints.lean`）だけが出す。推論の段の型の不一致（`"argument type mismatch"` 等）・名前解決の失敗（`"call head cannot be resolved"` 等）・定義の形成と照合の失敗（`CheckDeclarationBase.checkDefWith` の `"function declaration or body is invalid"`）は別の文字列であり、打ち切りは `unknown` である。
2. 推論が求めた論理の問い合わせの中に、核の検査（`Certificate.check`）を通る証明書を持たないものがある。

再検査の失敗には型の再検査の失敗も含まれるので、条件1だけでは義務の失敗と決まらない。条件2と、各拒否の行に並べた篩だけが異なり受理される行（(b)・(c)・(d)・(e 対照)）とを合わせて、型の形ではなく篩の義務で断ることを示した。

実際に失敗した問い合わせ（作業中に表示して確かめた。(e)・(e2) はモジュールに表示を残した）:

| 行 | 前提 | 目標 |
|---|---|---|
| (b 対照) | `M(r) <= M(m)`（署名の結果の篩） | `M(r) = M(m)` |
| (c 対照)・(d 対照) | `S(r) <= S(s)` | `S(r) = S(s)` |
| (e) | v と key の整数の範囲だけ | `0 <= v` |
| (e2) | v と key の整数の範囲だけ | `v <= M(m)` |

(a) の等号は署名の述語と同じであり、論理の問い合わせを生じずに受理される。

### 2.2 逆変の探り（(e)・(e2)）の説明

`Map.map` の callback の期待の型は `function(key: K, value: V) -> U uses E` で、型引数を Integer にすると引数の篩を持たない。実引数 `f` の型がこれに含まれることは、依存列の関係 `TelClosure`（`L/Le.lean`）の `TelLe.param` で判断する。この規則は引数を逆向きに比べ、`TelLe (.param n a t) (.param n b u)` に `b ≤ a`（期待の引数の型 ≤ 渡す関数の引数の型）を要求する。(e) では `Integer ≤ Integer{v | 0 <= v}` であり、`Ty.LeQ.introduce` の含意 `0 <= v` を前提（v の整数の範囲）から導けないので断る。`TelClosure.apply`（`L/TelApplication.lean`）は、この関係が成り立つときに限って、期待の依存列での実引数の型付けを元の依存列へ移す規則であり、逆向きの関係を持たない (e) には使えない。

(e2) の篩は先行するコレクションのスロット m を参照する。篩の無い関数型の引数の型は互いに依存せず、外側の文脈で読む（`Ty.toTel` は後の引数を一つずつずらす）ので、`v <= Map.size(m)` の m は外側の引数 m を指す。前提に m の大きさと v の関係は無いので、(e) と同じく義務の証明で断る。どちらの行も、型の形の不一致や形成の失敗ではなく、callback の値の引数の位置の一つの義務の失敗である。

なお、作業の途中で (e2) の篩の m を callback の引数 key の次の番号（`.var 2`）で書いたときは、`checkDefWith` で断った（`"function declaration or body is invalid"`。範囲外の番号を持つ型の形成の失敗と読んだが、形成と本体の照合のどちらで落ちたかは分けていない）。これは入力の番号の誤りであり、上の `.var 1` に直した。処理系の篩の写しで同じ番号の扱いを誤ると、義務の段ではない段で断る形になる。

## 3. 合成表の行（作業3）

既存の rfl の補題は無かったので、`StandardModel.publicTarget_defs`（`L/StandardModelComposedRows.lean`）と `Program.Extends.refl` から次を示した。

| 名前 | 言明 |
|---|---|
| `public_defs` | 衝突18名の `n` について、`collisionBody n = some body` なら `(StandardModel.program []).defs (FunctionNames.publicTarget n) = some body.definition` |
| `map_map_defs` | `(StandardModel.program []).defs (FunctionNames.publicTarget "Map.map") = some StandardModel.Body.b108.definition` |
| `map_filter_defs` | 同じく `"Map.filter"` と b109 |
| `set_map_defs` | 同じく `"Set.map"` と b110 |
| `set_filter_defs` | 同じく `"Set.filter"` と b111 |

実入口の宣言表は、公開名を `publicTarget` で合成表の精密側の鍵（`%Map.map.refined` 等）へ写して引く（例の `standardDecl`）。その行が b108〜b111 の精密な依存列を返すことを、`higherTel` を字面で書き写した期待の依存列との `CheckCompare.rawTelEq`、型パラメータの鍵の制約（Map.map は `[true, false, false]`、Map.filter は `[true, false]`、Set.map は `[true, true]`、Set.filter は `[true]`）、効果の変数の数1で、4件の `#guard`（`declMatches`）として確かめた。

四つの公開名は合成表の本体（`StandardModel.Body`）であり、組込みの表 `builtins` の行ではない（`L/` の `"Map.map"` 等の字面の出現は、FunctionNameMap・StandardModelComposedRows・StandardModelDeclarations・StandardCollectionExamples だけで、組込みの署名の表には無い）。

## 4. 検査

| 検査 | 結果 |
|---|---|
| `env lean -M 12288 <例のファイル>`（lake-locked.sh 経由） | 成功。15件の `#guard` が全て通った。一回の検査は約10秒 |
| 既定の `lake build`（lake-locked.sh 経由） | 成功（2556 jobs、14秒。待ち0秒）。出力に `sorry` は無い |
| A-L（`env lean -M 12288 axioms.lean`） | 成功。`public_defs` は propext、他の4件は propext・Classical.choice・Quot.sound。許す三つの外は無い |
| モジュール内の `#print axioms`（`certifiedInput`・`accepted`・`proofRejected` 等） | propext・Classical.choice・Quot.sound のみ。`sorryAx` は無い |

全比較は走らせていない。

## 5. R40.10 への申し送り

- **再開の条件**: Map.map の大きさの等号の受理と、Map.filter・Set.map・Set.filter の上限の受理、三つの等号の拒否、逆変の位置の拒否が、同じ入力で実入口の `#guard` を持った。第2節の表の行を `refinement_domains` の行へ写す。
- **拒否の段**: 三つの等号の拒否と (e)・(e2) は、処理系でも義務の証明の失敗（篩の含意の失敗の診断）として断ることを期待にする。型の不一致・名前解決・宣言の形成の失敗で断るなら、Lean と段が食い違う。
- **Map.map の等号**: 署名の述語と同じ形なので、論理の問い合わせを生じずに受理する。処理系が同じ形を論理の問い合わせへ回しても受理の判断は変わらないが、問い合わせの数は Lean と一致しない。
- **逆変の位置**: callback の引数に篩を持つ関数値は、篩の無い期待の callback へ渡せない（`TelLe.param`）。処理系がこの形を受理するなら Lean より広い。篩が先行するコレクションを参照する形（(e2)）も同じである。篩の無い関数型の引数の型は外側の文脈で読むので、`Map.size(m)` の m は callback の key でなく外側の m を指す。
- **型の制約**: 例の `satDec` は Integer を鍵・等値の制約を満たす型とし、他は制約の無い型パラメータだけを満たすとした。処理系の型引数の推論・制約の検査はこれより広い型を扱うが、表の行は全て Integer である。
