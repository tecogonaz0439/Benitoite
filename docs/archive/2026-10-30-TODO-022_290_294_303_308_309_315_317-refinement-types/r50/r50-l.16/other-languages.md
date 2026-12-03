# 他の処理系の、型検査・検証の資源の上限（調査）

調べた日: 2026-11-25

調べた処理系は 9 つである（GHC・Lean 4・F*・Dafny・Liquid Haskell・Rust・Scala 3・Agda・Idris 2）。Rocq は一部だけ確かめ、OCaml は確かめられなかった。事実は公式の文書か、処理系の master のソースで確かめた（2026-11-25 に取得）。ソースのコードから私が読み取ったことには「（ソースから推定）」と付けた。誤りの文言は、ソースの文字列のうち見出しの数語だけを示す。

## 処理系ごとの表

### GHC
| 点 | 内容 |
|---|---|
| 1 予算の形 | 解析ごとに別のフラグと別の数え方である。型の簡約・インスタンス解決の深さは `-freduction-depth`（既定 200）、制約の解決器の反復は `-fconstraint-solver-iterations`（既定 4）である。上位クラスの展開の燃料は given 3・wanted 1・量化制約 3 で、利用者のガイドにはない（ソースの定数だけで確かめた）。パターン照合の検査は `-fmax-pmcheck-models`（既定 30）、単純化器は `-fsimpl-tick-factor`（既定 100。プログラムの大きさに掛ける百分率）と `-fmax-simplifier-iterations`（既定 4）である |
| 2 超えたとき | 簡約の深さと解決器の反復は誤り（`ErrorWithoutFlag`）になる。パターン照合の検査は警告（`WarningWithoutFlag`）を出し、細かい情報を忘れた粗いモデルで検査を続ける。その結果、冗長な節を見落とすことや、照合される節を未照合と報告することがあると、警告自身が述べる。単純化器はティックが尽きると "Simplifier ticks exhausted" でコンパイルを止める |
| 3 診断の理由 | どれも上限専用の診断で、他の型の誤りと区別する。簡約の深さは "Reduction stack overflow; size = …" に、`-freduction-depth=0` で検査を外すよう勧める案内を付ける。どの上限を選んでも GHC の小さな更新で予測なく失敗しうる、というのがその理由である。反復は "solveWanteds: too many iterations" に、`-fconstraint-solver-iterations=n` の案内を付ける。パターン照合の検査は「上限を上げるか、警告を解消せよ」と案内する。単純化器は `-fsimpl-tick-factor` の案内と、無限展開を断つ別のフラグの調整を示す |
| 4 利用者が変えられるか | 変えられる。どれも動的なフラグなので、コマンドラインに加えて、モジュールごとに `{-# OPTIONS_GHC … #-}` でも指定できる。定義ごとの指定はない（ソースから推定）。既定値の根拠は、深さが「#5395 を参照」、反復が「普通はごく少ない」という注釈だけである |
| 出典 | https://github.com/ghc/ghc/blob/master/compiler/GHC/Settings/Constants.hs ・ https://github.com/ghc/ghc/blob/master/compiler/GHC/Driver/DynFlags.hs ・ https://github.com/ghc/ghc/blob/master/compiler/GHC/Tc/Errors/Ppr.hs ・ https://github.com/ghc/ghc/blob/master/compiler/GHC/Types/Hint/Ppr.hs ・ https://github.com/ghc/ghc/blob/master/compiler/GHC/HsToCore/Errors/Ppr.hs ・ https://github.com/ghc/ghc/blob/master/compiler/GHC/Core/Opt/Simplify/Monad.hs ・ https://downloads.haskell.org/ghc/latest/docs/users_guide/using-warnings.html （`-fmax-pmcheck-models`）・ https://downloads.haskell.org/ghc/latest/docs/users_guide/using-optimisation.html |

### Lean 4
| 点 | 内容 |
|---|---|
| 1 予算の形 | 別の選択肢である。`maxHeartbeats` はコマンドごとで、既定は 200000（千回単位の小さな確保を数える）。`synthInstance.maxHeartbeats` は型クラス解決の問題ごとで、既定は 20000。`maxRecDepth` は既定 512、`synthInstance.maxSize` は既定 128 である。型クラス解決は `withCurrHeartbeats` で起点を取り直すので、その中では専用の予算で測る。心拍の計数器は大域で増え続けるので、解決に使った分は外側のコマンドの `maxHeartbeats` にも数えられる（入れ子。ソースから推定） |
| 2 超えたとき | 誤りになる。上限の例外は `runtime.maxHeartbeats` などの印を付けた「実行時の例外」として扱う。普通の `try-catch` では捕らえず、普通の失敗に紛れないようにしている（`Exception.isRuntime` の注釈）。型クラス解決は "failed to synthesize …" で包むが、上限の文言はそのまま残す |
| 3 診断の理由 | 区別する。"(deterministic) timeout at `<部位>`, maximum number of heartbeats (N) has been reached" と出し、超えた選択肢の名前を入れた `set_option <名前> <num>` を案内する。型クラス解決なら `synthInstance.maxHeartbeats` を案内する。再帰の深さは "maximum recursion depth has been reached" と `set_option maxRecDepth` を案内する |
| 4 利用者が変えられるか | 変えられる。`set_option … in` で一つのコマンド（定義）だけに指定できる。0 で上限をなくせる。既定値の根拠はソースにない |
| 出典 | https://github.com/leanprover/lean4/blob/master/src/Lean/CoreM.lean ・ https://github.com/leanprover/lean4/blob/master/src/Lean/Meta/SynthInstance.lean ・ https://github.com/leanprover/lean4/blob/master/src/Lean/Exception.lean ・ https://github.com/leanprover/lean4/blob/master/src/Init/Prelude.lean （`defaultMaxRecDepth`）・ https://github.com/leanprover/lean4/blob/master/src/Lean/Parser/Command.lean |

### F*
| 点 | 内容 |
|---|---|
| 1 予算の形 | 三つは別である。fuel は再帰の関数の展開で、既定は initial 2・max 8。ifuel は帰納型の反転で、既定は initial 1・max 2。z3rlimit は SMT の問い合わせごとの資源で、既定は 5 単位（約 5 秒）、`z3rlimit_factor` で倍率を掛ける。失敗すると、F* は fuel を増やして問い合わせを自動で再試行する |
| 2 超えたとき | 証明の失敗（誤り）になる |
| 3 診断の理由 | 一部だけ区別する。rlimit を超えると Z3 の理由が canceled になり、F* は「問い合わせが時間切れになった。rlimit を上げるとよい」と報告する。fuel・ifuel の不足は、証明できない場合と同じ "incomplete quantifiers" になり区別できない。注記は「証明を詳しく書くか、fuel か ifuel を増やせ」と、両方の可能性を併記する |
| 4 利用者が変えられるか | 変えられる。コマンドライン、`#set-options`（モジュール）、`#push-options`/`#pop-options`（範囲）で指定する |
| 出典 | https://github.com/FStarLang/FStar/blob/master/src/basic/FStarC.Options.fst ・ https://github.com/FStarLang/FStar/blob/master/src/smtencoding/FStarC.SMTEncoding.Solver.fst ・ https://fstar-lang.org/tutorial/book/under_the_hood/uth_smt.html |

### Dafny
| 点 | 内容 |
|---|---|
| 1 予算の形 | 別である。fuel は関数ごとの展開の回数で、既定は 1,2。資源の上限（`--resource-limit`）と時間の上限（`--verification-time-limit`、既定 30 秒）は、検証の単位ごとにかかる |
| 2 超えたとき | 誤りになる |
| 3 診断の理由 | 資源の上限は区別する。"Verification out of resource (f)" と出し、集計にも "out of resource" の件数を分けて数える。fuel の不足に専用の診断があるとは文書に書かれていない（未確認） |
| 4 利用者が変えられるか | 変えられる。`{:fuel f,lo,hi}` は関数・モジュール・メソッド・assert などの範囲に付けられる。`{:resource_limit N}` はメソッドか関数ごとに付けられ、コマンドラインの選択肢もある。`--resource-limit` には既定値の指定がない（ソースから推定） |
| 出典 | https://github.com/dafny-lang/dafny/blob/master/docs/DafnyRef/Attributes.md （11.2.8、11.2.15）・ https://github.com/dafny-lang/dafny/blob/master/docs/DafnyRef/Attributes.4.expect ・ https://github.com/dafny-lang/dafny/blob/master/Source/DafnyCore/Options/BoogieOptionBag.cs |

### Liquid Haskell
| 点 | 内容 |
|---|---|
| 1 予算の形 | PLE の `--fuel` は関数ごとの展開の回数の上限で、関数ごとに数える。`--smt-timeout` は SMT の問い合わせの時間である。どちらも既定は指定なし |
| 2 超えたとき | 燃料が尽きると、その関数を展開しないだけで、黙って近似する（`checkFuel` が展開を止める。ソースから推定）。その結果、精緻型の検査の普通の失敗になる |
| 3 診断の理由 | 燃料の切れに専用の診断は見つからなかった（ソースから推定。未確認） |
| 4 利用者が変えられるか | 変えられる。コマンドライン、ファイルの `{-@ LIQUID "--…" @-}`、GHC のプラグインの選択肢で指定する。関数ごとの指定は文書にない |
| 出典 | https://github.com/ucsd-progsys/liquidhaskell/blob/develop/liquidhaskell-boot/src/Language/Haskell/Liquid/UX/CmdLine.hs ・ https://github.com/ucsd-progsys/liquid-fixpoint/blob/develop/src/Language/Fixpoint/Solver/PLE.hs ・ https://ucsd-progsys.github.io/liquidhaskell/options/ |

### Rust
| 点 | 内容 |
|---|---|
| 1 予算の形 | 一つの `recursion_limit`（既定 128）を、マクロの展開・自動の参照外し・トレイトの解決などが共有する。共有するのは上限の値で、深さはそれぞれの処理が数える（ソースから推定）。`type_length_limit`（既定 1048576）は単相化を制限するが、nightly の `-Zenforce-type-length-limit` のときだけ課す |
| 2 超えたとき | 誤りになる |
| 3 診断の理由 | 区別する。E0275「要件の評価があふれた」、「マクロの展開中に再帰の上限に達した」などと出し、help で `#![recursion_limit = "<倍の値>"]` を付けるよう具体的な値で案内する。E0275 の解説の文書は、トレイトの境界を自己参照しにくく直すことだけを勧める |
| 4 利用者が変えられるか | 変えられるが、クレートの単位だけである（属性）。既定値の根拠は文書にない |
| 出典 | https://doc.rust-lang.org/reference/attributes/limits.html ・ https://doc.rust-lang.org/error_codes/E0275.html ・ https://github.com/rust-lang/rust/blob/master/tests/ui/did_you_mean/recursion_limit.stderr （同じディレクトリの `_macro`・`_deref` の stderr も） |

### Scala 3
| 点 | 内容 |
|---|---|
| 1 予算の形 | 別である。`-Xmax-inlines`（連続する inline の数、既定 32）、`-Xmax-inlined-trees`（既定 2000000）、`-Ximplicit-search-limit`（暗黙の探索で作る式の数、既定 50000）。発散の検出は数の上限とは別に行う |
| 2 超えたとき | inline は誤りになる。暗黙の探索は警告を出し、探索を「一致なし」の失敗として扱う |
| 3 診断の理由 | 区別する。inline は "Maximal number of successive inlines (32) exceeded" と、再帰の inline の可能性と設定の名前を示す。暗黙の探索は "Implicit search problem too large." と、設定の効果（小さければ速く失敗し、大きければ通ることがある）を示す。発散は別の文言で報告する |
| 4 利用者が変えられるか | コマンドラインの設定で変えられる |
| 出典 | https://github.com/scala/scala3/blob/main/compiler/src/dotty/tools/dotc/config/ScalaSettings.scala ・ https://github.com/scala/scala3/blob/main/compiler/src/dotty/tools/dotc/inlines/Inlines.scala ・ https://github.com/scala/scala3/blob/main/compiler/src/dotty/tools/dotc/typer/Implicits.scala ・ https://github.com/scala/scala3/blob/main/compiler/src/dotty/tools/dotc/reporting/messages.scala |

### Agda
| 点 | 内容 |
|---|---|
| 1 予算の形 | 別である。`--instance-search-depth`（既定 500）、`--inversion-max-depth`（既定 50）、`--termination-depth`（既定 3）。`--syntactic-equality=N` は燃料で、既定は制限なし |
| 2 超えたとき | インスタンス探索の深さは誤りになる。しかも「硬い失敗」として扱い、候補の不成立には落とさない |
| 3 診断の理由 | 区別する。"Instance search depth exhausted (max depth: N)" と出す。ただし、この文言はフラグの名前を案内しない（ソースから推定） |
| 4 利用者が変えられるか | 変えられる。コマンドラインに加えて、ファイルの `{-# OPTIONS … #-}` でも指定できる |
| 出典 | https://agda.readthedocs.io/en/latest/tools/command-line-options.html ・ https://github.com/agda/agda/blob/master/src/full/Agda/TypeChecking/InstanceArguments.hs ・ https://github.com/agda/agda/blob/master/src/full/Agda/TypeChecking/Errors.hs |

### Idris 2
| 点 | 内容 |
|---|---|
| 1 予算の形 | 別である。`%auto_implicit_depth`（既定 50）、`%search_timeout`（既定 1000 ms）、`%ambiguity_depth`（既定 3）、`%totality_depth`（既定 5）、`%nf_metavar_threshold`（既定 25） |
| 2 超えたとき | auto の探索の深さが尽きると、普通の「ゴールを解けない」の誤り（`CantSolveGoal`）になる |
| 3 診断の理由 | 区別しない。深さの切れも解けない場合と同じ誤りを投げ、ソースのその行には、深さの上限に達したと言うべきかもしれない、という趣旨の注釈が残っている（`src/Core/AutoSearch.idr` の 102 行） |
| 4 利用者が変えられるか | 変えられる。ソースのプラグマで指定する（文書は大域のプラグマとして載せる。及ぶ範囲は未確認） |
| 出典 | https://idris2.readthedocs.io/en/latest/reference/pragmas.html ・ https://github.com/idris-lang/Idris2/blob/main/src/Core/AutoSearch.idr |

### Rocq（一部）
`Typeclasses Depth` の既定は上限なしで、`Typeclasses Iterative Deepening` で幅優先の探索に切り替える。深さの上限に達したときの扱いと文言は、文書に書かれていない（未確認）。出典: https://rocq-prover.org/doc/master/refman/addendum/type-classes.html

### OCaml
型検査の資源の上限を、一次資料で確かめられなかった（未確認）。

## まとめ

**決定 1（解析ごとに別の予算にする）は、多数と同じ向きである。** GHC・Lean 4・F*・Dafny・Scala 3・Agda・Idris 2 は、解析ごとに別の上限の設定を持ち、別に数える。Rust は一つの上限の値を複数の処理で共有するが、深さはそれぞれの処理が数える。これは「別々の予算で同じ上限」という Benitoite の形にもっとも近い。注意する点が一つある。Lean は、型クラス解決が専用の予算を持つうえに、その消費を外側のコマンドの予算にも数える（入れ子）。Benitoite で二つの解析を同じ本体に続けて走らせると、最悪では合計が上限の 2 倍まで伸びる。外側の上限で全体を抑えるか、2 倍を許すかを、決めて明記しておくとよい。Benitoite には一つの本体と定義全体の二段の上限があるので、それが全体の天井を兼ねるのかを確かめておく必要がある。

**決定 2（予算の超過を由来の不明と区別して報告する）も、多数と同じ向きである。** GHC・Lean 4・Rust・Scala 3・Dafny（資源の上限）・F*（rlimit）・Agda は、上限専用の診断を出す。Agda を除くこれらは、上げる設定の名前も案内する。Lean は、上限の例外を普通の失敗に紛れないよう仕組みで分けている。区別しない側は、F*・Dafny・Liquid Haskell の fuel と、Idris 2 の auto の深さである。これらは燃料を「精度の調整」として扱い、尽きたら黙って近似するので、利用者には普通の証明失敗に見える。Idris 2 のソースには、区別すべきかもしれないという注釈まで残っている。

Benitoite の方式は、二つの型の組み合わせである。超過の後に事実を忘れて安全側に倒す点は、GHC のパターン照合の検査や Liquid Haskell の燃料と同じ「近似」の型にあたる。一方、理由を「予算の超過」と報告する点は、資源の上限の型にあたる。近似の型の処理系で区別しないことが利用者の混乱を招いている（F* の注記が二つの可能性を併記するしかない、Idris 2 の注釈）ので、近似したうえで理由を区別するという選択は筋がよい。ただし、GHC のパターン照合の検査は警告だけの解析なので、近似しても検査を通る。Benitoite は近似の結果として拒否するので、E0519 で「予算のせいで拒否した」と分かることが、利用者には特に重要になる。

**利用者が上限を変えられない点は、調べた全処理系と違う。** 9 つすべてが、コマンドライン、ファイルやモジュールのプラグマ、定義ごとの指定（Lean の `set_option … in`、Dafny の `{:resource_limit}`・`{:fuel}`、F* の `#push-options`）のどれかで上限を変えさせる。この違いから、Benitoite には次の含意がある。

- **得るもの:** 再現性と単純さである。GHC は、どんな上限も GHC の小さな更新で予測なく失敗しうると述べ、深さの上限を外すことを勧めている。Benitoite の上限は時間でなく操作の数で決まり（Lean の心拍や Dafny の資源の単位と同じ決定的な数え方）、利用者が変えないので、同じ処理系の版なら結果が一致する。調整のつまみを LLM や利用者が学ばずに済む点は、コンセプトの「怠惰」と合う。
- **失うもの:** 正当な大きな定義を通すための逃げ道が「定義を分ける」しかない。他の処理系が「上限を上げる」案内を第一に出すのに対し、Benitoite の E0519 は直し方を分割に限る。この案内を実際に実行できるかは、分割で予算の超過が確実に消えるか（予算が定義の大きさに対して局所的に効くか）にかかる。
- **処理系の版の更新:** 処理系の更新で解析の操作の数が変わると、前の版で通ったスクリプトが E0519 になりうる。これは GHC が警告している問題と同じである。利用者が上限を上げて回避できないので、予算の消費が版の間で変わらないかを、処理系の回帰テストで見張る価値がある。

## 未確認の点

- GHC の利用者のガイドに `-freduction-depth` と `-fconstraint-solver-iterations` の説明があるか（master の rst の原稿には見当たらなかった。値と文言はソースだけで確かめた）。
- GHC の上限を定義ごとに指定できるか（モジュールの `OPTIONS_GHC` までは確かめた）。
- Lean の型クラス解決の心拍が外側の `maxHeartbeats` にも数えられること（ソースの読み取りで、文書では確かめていない）。
- Dafny の fuel の不足に専用の診断があるか。`--resource-limit` の既定（ソースに既定値の指定がないことだけを確かめた）。
- Liquid Haskell の燃料の切れに専用の診断が本当にないか（PLE.hs を部分的に読んだだけである）。
- Rust の新しいトレイトの解決器で、上限のあふれをどう分類するか（rustc の開発のガイドに「扱いが不明確」とあるだけである）。
- Rocq の深さの上限に達したときの扱いと文言。Idris 2 のプラグマが及ぶ範囲。OCaml 全般。
- 既定値の根拠は、GHC のソースの短い注釈を除き、どの処理系の一次資料にも見つからなかった。
