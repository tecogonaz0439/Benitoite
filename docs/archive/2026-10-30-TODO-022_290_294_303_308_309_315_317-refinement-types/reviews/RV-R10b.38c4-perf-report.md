# RV-R10b.38c4-perf 本レビュー

対象は `1720806e2b111ad4c4cdd8d73cbb31473ac9729e`、比較元は指定親の `5871f4c75d97095467d8206bb4dd4396d9b26716` である。2026-11-16 にレビューした。設計案の第3.3節、第4.2節の6、L1〜L3・L5・L6 と、結果記録の「取りまとめの性能の対策」を照合した。

所見は2件である。型クラスの選択を演算子の層の参照先から除いているため、受理・拒否と診断の不変条件を満たさない。ソースと試験の修正、git の書き込み操作は行っていない。

| 番号 | 重さ | 内容 | 証拠の区分 |
|---|---|---|---|
| F1 | 受理・拒否が変わる | 演算子の層の省略で型クラスの探索予算と診断が変わる | コードの読解と指定親との実行比較で確認 |
| F2 | 保守性 | `layers_follow_sources_after_cores` の `u05` 行で出力の層の確認が抜ける | 試験の分岐の読解で確定 |

## F1: 型クラスの選択も演算子の層を読む

**場所:** `crates/benitoite/src/typeck/solve.rs:2302`、`crates/benitoite/src/typeck/solve/layers.rs:248`。重さは「受理・拒否が変わる」である。同じ原因による診断だけの差もあるため、本所見にまとめる。

### コードから確定する問題

`solve` は、明示された篩の材料が無く、`Body::matches` と `Body::bindings` が空なら、演算子の規則を捨てる。`constraint_has_layers` は `Constraint::Class` を材料に数えない（`solve/layers.rs:140`）。しかし第二相には型クラスの選択のための処理があり、層を捨ててよいかを既に別の条件で判断している。

- `LayerState::decide` と `select_class_cores`（`solve/layers.rs:1240`、`:1306`）は、型クラスの引数となる変数について層付きの型と芯を比べる。
- `traits::can_infer_core`（`traits/mod.rs:101`）は、層付きの型の解決が **`Missing` の場合だけ** 芯の解決を試す。`Limit` や未確定を `Missing` と見なさない。
- 辞書の選択は、辞書の節と型の節の合計に `MAX_DICT_WORK = 32_768` の上限を置く（`typeck/limits.rs:96`、`traits/solve.rs:139`、`:235`、`:298`）。`charge_type`（`:306`）は篩の包みも一節として数えた後、基の型へ進む。
- `Failure::Missing` は失敗した引数の型を保持し（`traits/solve.rs:200`）、E0705 はその型を表示する（`:627`）。

したがって、`drop_unread_operators` のコメントにある「関係を読むのは義務と網羅性だけ」「受理・拒否・診断に届かない」は成立しない。入口での省略により、第二相の型クラスに対する条件付きの層の選択と、後続の辞書の解決で読む型が変わる。

### 実行確認: 辞書の上限で拒否から受理へ変わる

次の生成器が作る `class-budget-254.bnt` で差を確認した。入力は840バイトであり、篩の記法、照合、分解する束縛を含まない。通常の型クラスとリストだけで再現する。

```python
from pathlib import Path

root = Path('/tmp/rv-r10b38c4-perf-evidence')
root.mkdir(exist_ok=True)
template = '''trait Tag[T]
 function tag(x: T) -> Unit
end trait
implement Tag[Integer]
 function tag(x: Integer) -> Unit
  ()
 end function
end implement
implement[T: Tag] Tag[List[T]]
 function tag(x: List[T]) -> Unit
  ()
 end function
end implement
function f() -> Unit
 Tag.tag(VALUE)
end function
function main() -> Unit
 ()
end function
'''
for depth in (253, 254, 255):
    value = '[' * depth + '(1 + 2)' + ']' * depth
    (root / f'class-budget-{depth}.bnt').write_text(
        template.replace('VALUE', value))
```

比較元のソースは、`git archive 5871f4c75d97095467d8206bb4dd4396d9b26716` を `/tmp/rv-r10b38c4-perf-baseline` へ展開したものである。既存の一時コピーは比較元とのソースの差があったため、そのまま根拠には使わなかった。指定親を次のコマンドでビルドした。

```sh
cargo build --offline --release -p benitoite --bin benitoite \
  --manifest-path /tmp/rv-r10b38c4-perf-baseline/Cargo.toml \
  --target-dir <repo>/target/r10b38c4/base/target
```

変更後も、この worktree の HEAD が対象コミットであることを確認して `cargo build --offline -p benitoite --bin benitoite` と、その `--release` を付けたビルドを実行した。比較はリポジトリの根で、両方に同じ入力を渡した。

```sh
target/r10b38c4/base/target/release/benitoite check --diagnostics=json \
  /tmp/rv-r10b38c4-perf-evidence/class-budget-254.bnt
target/debug/benitoite check --diagnostics=json \
  /tmp/rv-r10b38c4-perf-evidence/class-budget-254.bnt
```

| リストの深さ | 指定親の終了・診断 | 変更後の終了・診断 |
|---|---|---|
| 253 | 0、無し | 0、無し |
| 254 | 2、E0715 | 0、無し |
| 255 | 2、E0715 | 2、E0715 |

全行で標準出力は空だった。深さ254の指定親の標準エラーには、E0715が1件あり、位置は15行2列の `Tag.tag`、ラベルは `more than 32768 dictionary and type nodes are needed here` だった。メッセージは `the dictionary for` で始まり、254重の `List` の葉を `Integer{value | value = 1 + 2}` と表示して `is too large` で終わる。変更後の標準エラーは空だった。変更後を今回ビルドした `target/release/benitoite` へ替えても同じ受理を確認した。

この境界は読んだコードの計数とも一致する。深さを `n` とすると、芯では辞書の `n + 1` 節と型の `n(n + 1)/2` 節を数え、層付きの葉ではさらに `n` 節を数える。`n = 254` では芯が32,640、層付きが32,894となり、上限32,768を挟む。指定親では層付きの探索が `Limit` に達するため `can_infer_core` が層を残す。変更後は入口で演算子の規則を捨てた芯から選ぶため、上限内で受理する。

この再現が示すのは受理・拒否の不変条件の破れである。変更後に受理するこの入力をLeanが拒否することまでは確認しておらず、P1そのものの違反と断定しない。

### 実行確認: 小さい入力でも診断の型が変わる

`class-missing.bnt` は次の全文である。

```text
trait Show[T]
 function show(x: T) -> String
end trait
function f() -> String
 return Show.show(1 + 2)
end function
function main() -> Unit
 ()
end function
```

前節と同じ二つの実行ファイルへ `check --diagnostics=json /tmp/rv-r10b38c4-perf-evidence/class-missing.bnt` を渡した結果は次のとおりだった。

| 版 | 終了 | E0705の `message` |
|---|---:|---|
| 指定親 | 2 | `` `Integer{value \| value = 1 + 2}` does not implement `Show` `` |
| 変更後 | 2 | `` `Integer` does not implement `Show` `` |

標準出力は空で、標準エラーは双方ともE0705のJSONが1件だった。`message` 以外のJSONの値は同じだった。さらに `f` の先頭に `match 0 with case _ -> () end match` を改行して置いた対照入力では、双方とも篩付きの `Integer` を表示した。これは網羅性の後検査を置くと入口の省略が止まり、診断の差も消えることを示す。

### 修正案

型クラスを層の参照先として扱い、型クラスの選択に届く可能性がある本体では、従来の `select_class_cores` まで演算子の規則を残す。入口で生成済みの `Constraint::Class` の確認に加え、解決中に生成する制約（例: `effects/special.rs:210`）も検討する必要がある。

型クラスを含む本体でも省略を維持するなら、成功する辞書の選択だけでなく、`Missing`・`Limit` と表示する型まで同値となる条件が必要である。今回の性能対策と別の規則変更として探索の計数や診断表示を変える場合は、受理・拒否・診断を変えないという前提を改めて判断する必要がある。退行の確認には、上の小さいE0705の入力と、253・254・255の境界の表を使える。

## F2: 判定関数の結果を含む `u05` 行で層の確認が抜ける

**場所:** `crates/benitoite/src/typeck/tests/refine_check.rs:10973`。該当する入力は同ファイル`:10806` の `rv-d-probes/u05.bnt` である。重さは「保守性」である。

この行は `Shape.isCircle(c)` の結果を通常の `bind b` を経て `return b` へ流す。変更前は、他の行と同じく `TypeckOutput.expr_types` に層が残ることを確かめていた。変更後のコメントも「判定関数の結果（`u05` など）は篩を書かなくても層を持つ」としている。

しかし入力には篩の記法が無いので `writes_refinement` は偽であり、名前も `r10b.34b/` で始まらない。このため、新しい二つの分岐のどちらにも入らず、出力の層の確認を丸ごと通らなくなる。表の43行を照合すると、両分岐から外れるのはこの1行である。受理と内部診断の不存在の確認は残るが、この入力から層が失われても、それだけでは試験が失敗しない。

`tests/refinement.rs:2105` の `tester_scheme_has_lean_tester_pred` は判定関数の宣言型を確認する。`typeck/tests/refine_check.rs:7690` 付近の `tester_value_and_results_are_typed` は受理・拒否を確認する。いずれも、直接呼び出しから通常束縛を経た出力の層について失われたアサーションを代替しない。

これは試験の分岐から読めば確定する確認範囲の縮小であり、現行実装が `u05` の層を実際に失うという所見ではない。`layers_follow_sources_after_cores` 自体は実行して成功した。

**修正案:** 層を持たないことを期待する `.34b` の行だけを無層の分岐へ分け、それ以外は従来の有層の確認を維持する。又は各行に層の期待を明示し、どの行も存在・不存在のどちらかを確認する。

## 観点ごとの確認範囲と所見の無い部分

### 1. 後段の参照先とP1

F1以外の追加所見は無し。次の範囲を読んだ。

- `solve` の入口の材料判定、第一相、第二相への書き戻しと型クラスの解決まで（`solve.rs:2286`〜`:2899`）、`LayerState::seed`・`finish`・`decide`、演算子の規則の生成を照合した。L1〜L3・L5のための芯と層の分離や流れの向きを変える処理は今回の差分に増えていない。ただしL6の省略に伴う観察可能な結果の不変はF1で成立しない。
- `pattern_ext::check_body` は `matches` と `bindings` を処理し、領域の絞り込みに応じて `narrowed` を書く（`pattern_ext.rs:386`、`:481`）。この二つの後検査を省略条件が考慮していることを確認した。
- 区間解析の `BodyInput::collect` は `collect_interval` が `solver.interval_input = true` にした区間で型を読む（`context.rs:1034`）。`finalize`・`finalize_valid` はその区間では篩を消す（`solve.rs:1029`、`:1040`）。区間解析が演算子の述語を新しく根拠として使う経路は見つからなかった。
- `Body::finish` は第二相の後の型を `expr_types`・`operand_types`・`type_args` 等へ書き出す（`context.rs:1070`以降）。層を省くとこれらの型が変わること自体は、変更した `.34b` の行の試験と結果記録が明示している。出力まで一切不変とは評価していない。
- Leanへの交換用の書き出しは、演算子の関係を識別した篩を基の型へ写す（`tests/desugar_export/exchange.rs:846`）。`export_operator_reference_core_arguments` の表層・コアの型引数の確認も読んで実行した。篩を含む定義は交換の対象外となる場合があり、今回新たに全入力をLeanへ渡したものではない。
- `check_type_limits`、解決末尾の境界検査、エフェクトの後検査と型の表示も読んだ。全ての資源上限の境界を実行で網羅したとはしない。

### 2. 逆向きの依存探索

所見は無し。`binding_dependents` への辺の追加は `solve/provenance.rs:234` と`:310` の2箇所であり、それぞれ`:240` と`:316` に逆辺の追加がある。片方だけの削除・再代入は無い。問い合わせ前の `build_values`（`:611`）が未処理の値の記録を追加し、`pending_result`・`resolved_result` の現在の集合を読む。

前向きの `pending_closure`（`:565`）と逆向きの探索（`:607`）は、契約を持つ変数を、訪問の印付けと根の照合より前に除外する。同じグラフから契約頂点を除き、「未確定の根から照会変数に届くか」と「照会変数から逆辺で未確定の根に届くか」を判定するため同値である。`type_variables`（`:638`）と `uses_marked`（`:584`）も全 `ITy` 分岐で同じ範囲を辿る。

旧キャッシュの契約挿入時の無効化も調べた。`record_binding` に契約を渡す生成側（`generate.rs:3202`）では、注釈付きパターンの新しい変数を作ってから記録する（`:1931`）。既存の依存頂点に契約を後付けして新旧を違わせる経路は見つからなかった。

独立した補助確認として、3頂点の全512有向グラフに対し、契約集合・未確定の根集合・照会変数集合を各8通りとして比較した。自己辺と循環を含む262,144通りで相違は0だった。これはPythonによる到達可能性のモデルの確認であり、Rust実装の全状態を実行した結果ではない。

```text
python3 /tmp/rv-r10b38c4-perf-evidence/provenance_model.py
graph reachability comparison: 262144 cases, 0 mismatches
```

### 3. 自明な流れの義務の省略

所見は無し。`context.rs:2592` は確定前の行き先が `ITy::Var` かを保存し、`:2693` の省略には値の項が無いこと、行き先に篩が無いこと、型引数の無い `Ty::Con` であること、`from.base() == &to` を全て要求する。

`Ty::base`（`types/mod.rs:1078`）は頂上の篩を除く。型の構造同値には `RangeIndex` も含まれるため、範囲の添字が違う行き先は省略されない。型の別名は `decls::alias_type`（`decls.rs:1538`、`:1713`）で型・範囲・値引数を置換して展開され、この比較で別名の名前だけを比べることもない。

この形を判定へ渡しても、`refine_check::Decomposer::decompose`（`typeck/refine_check.rs:160`、`:170`）で頂上の篩を忘れた後に構造同値となり、証明する葉は0件になる。`formal/Benitoite/Release/Refinement/Le.lean:35` の `Ty.LeQ.forget` に対応する。値の項も無いので、文脈や証明の手数を理由に失敗する葉は生じない。

宣言の型への義務を残す限定理由も妥当である。`named_reordered_dependent_call_is_decided`（`typeck/tests/refine_check.rs:1197`）は、宣言の `n: Integer` への義務も `call_argument_outcome` から引けることを確認する。今回の条件はこの記録を残し、推論変数への自明な流れだけを省略している。同試験を実行して成功した。

### 4. 試験の変更

F2以外の追加所見は無し。

- `effects/tests.rs:435` の `lazy_resources_and_taskgroup_placement` は戻り型に篩を置き、関係を読む後段を持つ入力になった。Lazyの要素の層と基の型、後続のエフェクト・リソース・TaskGroupの期待は維持されている。
- `tests/desugar_export.rs:1746` の `export_operator_reference_core_arguments` は無条件の照合を置き、式自身の頂上の層を観察する経路を残す。`Reference.new`・`Reference.get` の型引数と、表層・コアの4箇所の確認は維持されている。

### 5. 実装の規約

所見は無し。追加された逆探索と型変数の収集は `Vec` と訪問集合による反復である。変更箇所に再帰の枠の増加、入力に先行する巨大な固定確保、大域の可変状態、`unsafe`、新しい `panic`、禁止されたlintの許可は無い。`binding_sources` はSolverごとの状態であり、辺を追加する時点で必要な分を確保する。確保量とスタックの測定値は結果記録を読んだが、本レビューでは測り直していない。

## 実行した局所の検査

次の試験は全て終了0、各1件成功だった。コマンドは `rtk` 経由で実行した。

| コマンド | 確認した内容 |
|---|---|
| `cargo test -p benitoite --lib layers_follow_sources_after_cores` | 変更した第二相の出力の表 |
| `cargo test -p benitoite --lib lazy_resources_and_taskgroup_placement` | 変更したLazyの要素型と効果等の試験 |
| `cargo test -p benitoite --test desugar_export export_operator_reference_core_arguments` | 変更した演算子の層と不変の型引数の書き出し |
| `cargo test --offline -p benitoite --lib named_reordered_dependent_call_is_decided` | 宣言の引数への義務の記録 |
| `cargo test --offline -p benitoite --lib implement_target_refinement_follows_j_r10b_7` | 篩を含む実装対象の拒否と型クラスの選択 |
| `cargo test --offline -p benitoite --lib operator_relations_follow_solved_cores` | 確定した芯による演算子の関係と枝の事実 |

前後のCLI比較は前述の5入力（E0705の最小入力・照合を置く対照入力・深さ253/254/255）で行った。HTTPの試験、goldenの `network/`、全2,678入力の再収集、work全件、全体のLean比較は実行していない。結果記録にある全入力の差0は既存の入力集合についての記録として読み、今回の新しい入力への同値性の根拠にはしなかった。
