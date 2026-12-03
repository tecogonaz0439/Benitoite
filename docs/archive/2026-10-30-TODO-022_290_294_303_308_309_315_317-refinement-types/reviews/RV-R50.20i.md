# RV-R50.20i レビュー（等値の型実引数の篩）

- 対象: `m014/r50.20i`（`5a2f4b22a49517c55815bdd1956f14a404fe0d09`）、基 `f5f0e61aa0bd975001b8ad084e953a9cddadfd8f`
- 差分: 5 ファイル（`ir/desugar/exprs.rs`、`ir/desugar/tests.rs`、`tests/desugar_export.rs`、02-06、`r50.20i/results.md`）
- 方法: 読んで判定した。ビルド・試験は走らせていない。

## 受け入れ

**可**。実装の変更は一行で、型検査・書き出し・Lean・下位 IR 以降に影響しないことを読んで確かめた。指摘は軽 4 件と情報 2 件で、どれも正しさに関わらない。取り込みの前に直しても、後で直してもよい。

## 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| 1 | 軽 | `crates/benitoite/src/ir/desugar/exprs.rs` 949〜951 行のコメント | 決定の根拠を「（設計書 02-06「脱糖」）」で引いているが、今回改めた【決定】があるのは 02-06「コア IR」（40 行）である。また「同「型の引数の芯」」は見出しではない。02-06「下位 IR からコード生成へ渡すもの」の中の箇条の名前である。AGENTS.md「コメントと名前」は、根拠を章と節で示すよう定めている。 | 「（設計書 02-06「コア IR」）」と「（同「下位 IR からコード生成へ渡すもの」）」に直す（decision.rs 239 行の引き方と揃う）。 |
| 2 | 軽 | `crates/benitoite/tests/desugar_export.rs` の `equality_selection_type_matches_core_type_argument` の前のコメント | 「（P1。改造の R50.20i の記録）」と作業の ID を引いている。AGENTS.md「コメントと名前」は、コメントに作業の ID を引かないよう定めている（既存の試験にも先例はあるが、規約の側を正とする）。 | 「処理系の受理を超える（P1。設計書 02-06「コア IR」の理由）」のように、今の設計書の節を引く。 |
| 3 | 軽 | `r50.20i/results.md`「書き出しで t を芯にする案が P1 を壊すこと」と「計画からのずれ・申し送り」 | 不採用の案が P1 を破るという主張は、設計者の判断の根拠である。しかし、その根拠になった探りの 8 入力（p1〜p7）、一時の試験、`surfaceCheck` の出力は作業木の `target/` に残っているだけで、改造のディレクトリにない。足した書き出しの試験は書き出しの退行を捕まえるが、Lean が拒むことまでは再現しない。AGENTS.md「ディレクトリ構成」の `work/` の行は、結果の根拠になる入力・出力・台本を改造のディレクトリへ写すよう定めている。 | 8 入力の `.bnt`（小さい）と、`surfaceCheck`・`surfaceCheckAll` の要約の出力（または大きさと SHA-256）を `r50.20i/` に写し、相対リンクで引く。 |
| 4 | 軽 | `crates/benitoite/src/ir/desugar/tests.rs` の `equality_type_arguments_keep_refinements_until_lowering` | 下位 IR に篩が残らないことを、`format!("{:?}")` の文字列に `Refined(` が含まれないかで確かめている。これは Debug の出力の形に依る（既存の `call_type_arguments_keep_refinements_until_lowering` と同じ書き方ではある）。また、既存の試験と違い、`%eq` の値の型（`call.ty`）が芯の関数型であることは確かめていない。 | 任意。下位 IR の本体から `ValKind::Builtin` の `targs` を取り出して `!has_refinement()` を断言する。値の型が `Fn(Integer, Integer) -> Boolean` などの芯であることも一行足す。 |
| 5 | 情報 | `tests/desugar_export.rs` の同じ試験の期待値 `10` | golden の `opaque-wrapper-equality.bnt` に篩付きの等値が 10 か所あることに依る。golden を直すと、関係のない理由で失敗する。篩が実際に残ることを確かめる意図があるので、今の形でもよい。 | 直すなら、コメントに「golden の篩付きの等値の数」と書き添える。 |
| 6 | 情報 | 02-06「コア IR」の【決定】の新しい理由の文 | 「集合の要素・マップのキー・不変の型の引数の位置で部分型にならない」の出典として 01-12「演算子」を引いている。01-12「演算子」が述べるのは `ValsTel` による部分型での適合までで、Set・Map のキーが不変であることは 01-12「篩の正規形と制約の読み方」の変性の段落（`TypeArgsLe`、`Program.VarianceValid`）にある。 | 任意。この節も引く（例:「…適合しない（01-12「演算子」「篩の正規形と制約の読み方」）」）。 |

## 問題なしを確かめた点

### 1. 正しさ

- `finish_strict_binary` の T は `self.types.operand_types[e.id]` である。これは型検査の `binary_constraints`（`typeck/generate.rs`）が、両辺を `argument_flow` で変性に従って流し込んだ共通の型 `t` を記録したものである。書き出し（`tests/desugar_export/exchange.rs` 3413〜3423 行）は、`=`・`<>` に限り同じ `operand_types` を篩とともに `binary.operand` へ書く。したがって、表層の選択の型とコアの型実引数は、同じ記録から作られて一致する。
- Lean の脱糖（`formal/.../Surface/Desugar.lean` 518〜521 行）は `opPrim (.binary o) t` の `ts` をそのまま型実引数にする。`E_Binary` は `ts = Operator.typeArgs t = [t]`（`Surface/Basic.lean` 17〜20 行）を求める。修正後の Rust のコアは、これと同じ `[t]` になる。
- 比較演算子と算術: `basic_id(operand)` で項目を引き、型の引数は空のままである。変更はない。
- `List.concatenate`・`escape`・`die`: 別の経路で合成していて、変更はない。results.md の全件の集計（どれも篩なしで、基準と同数）とも合う。
- `equality_builtin` を使って脱糖が `%eq`・`%ne` を作る箇所は、`finish_strict_binary` だけである（ほかは `ir/check.rs` の試験と `builtins/table.rs` の表の検査）。

### 2. 下位の段

- 値の型: `State::builtin`（`ir/desugar.rs` 327〜328 行）は `targs.erase_refinements()` で型を代入する。ノードの型は芯のままである。
- コア IR の検査器: `instantiate`（`ir/check.rs` 490 行）が型の引数を芯にしてから、数・カインド・組み込みの制約・範囲を検査する。`rigid_scope` などの「篩型が届いた」報告は、芯にした後の型にだけ働く。篩付きの T は許される。
- 下位 IR: `decision.rs` の `val`（245〜271 行）が `ValKind::Builtin` の `targs` を `erase_refinements()` で写す。関数の値は全て `self.val(func, …)`（424 行）を通る。判定の木が新しく作る `ValKind::Builtin`（3108・3787 行）は `TypeArgs::default()` である。
- コード生成: `codegen/emit.rs` の等値の命令の選択（720〜750 行）は、`Ty::Refined` を受け取ると処理系の不具合にする。入力は下位 IR の芯の型の引数なので、この経路には届かない。`RequiredBases`（`ir/required.rs`）は下位 IR を読む。
- 参照インタプリタ: コア IR の上で動くが、`ValKind::Builtin` の評価（`refinterp/eval.rs` 282〜288 行）は `targs` を読まない。等値は `values_equal` で値だけを見る。
- 実行時の等値の振る舞いを篩で分ける箇所は見つからなかった。篩は実行時の表現を変えないという前提は保たれる。

### 3. P1 と Lean

- 差分は型検査（`typeck/`）、書き出し、`formal/` に触れていない。処理系の受理は型検査が決め、コア IR の検査器も T を芯にして検査するので、処理系の受理は変わらない。
- Lean の実入口が読む表層の交換文書は変わらない。results.md の全件の比較でも、corpus の差は `structuralEquality` の核の `%eq` の型実引数だけだった。したがって Lean の受理も変わらず、P1 の包含は保たれる。
- 不採用の案（書き出しで t を芯にする）が P1 を破るという論証は、`Ty.LeQ` の不変の位置と 01-12 の変性の段落（Set・Map のキーは不変）で裏付けられる。

### 4. 試験

- 単体の試験: 修正前は T が芯なので、`has_refinement()` の断言で失敗する。`has_refinement` は入れ子まで辿る（`types/mod.rs` 1215 行）ので、`Set[Pos]`・`Map[Pos, Integer]` でも篩を検出する。修正後は、コア IR の検査が通り、下位 IR で篩が消えることも確かめる。
- 書き出しの試験: 修正前は、選択の型（篩付き）と核の型実引数（芯）の列が一致せず失敗する。書き出しで t を芯にした版では、列は一致するが篩の数（期待 10・4、実際 0）で失敗する。どちらの退行も捕まえる。定義ごとに並べ替えた多重集合で比べるので、走査の順にも依らない。
- test-audit の作成時の関門の表（守る契約・捕まえる退行・既存の試験で捕まらない理由・差し込み口）が results.md にそろっている。本番のコードに試験用の差し込み口は加えていない。

### 5. 文書

- 02-06「コア IR」の【決定】で、`eq[T]`・`ne[T]` の T を「式の型から合成する型の引数（芯）」の列から「型検査が記録した型を篩とともに写す」側へ移した。この記述は実装と一致する。02-06 の演算子の項（48 行）、「下位 IR からコード生成へ渡すもの」の「型の引数の芯」（290 行。`eq[T]` の T を篩のない型の引数として読む）、01-12「演算子」（583 行）、02-07「演算子の移し方」とも矛盾しない。設計書の中に「等値の T を芯で持つ」という古い記述は残っていない（`git grep` で確かめた）。
- results.md に、ローカルの絶対パス、機械の名前、`private/`・`work/`・`reference/` への言及はない（「Linux・x86_64 の別機」「作業木の `target/`」「`<dir>`」と抽象的に書いている）。全件の corpus と報告は、大きさと SHA-256 で記録している。
- 作業末の `check.sh --level work` の 2 回目は、`random_differential` の時間の上限（既知の事象。基準でも超える）で止まった。止まった後の 14 対象は名指しで実行して通り、results.md にずれとして記録してある。

## 処置（取りまとめ、2026-11-25）

軽1〜軽4・情報5・情報6 を作業者が `6f18ecd0e79b789dad5474e7e6f55a008a7d605b` で処置した（[R50.20i の記録](../r50/r50.20i/results.md)の「レビューの処置」）。不採用の案の探りの入力と要約は `r50/r50.20i/` に写した。取りまとめが差分を読み、処置が修正案に合うことを確かめて取り込んだ。
