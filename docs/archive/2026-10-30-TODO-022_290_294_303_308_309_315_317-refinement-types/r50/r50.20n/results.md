# R50.20n 型検査の三つの線形探索を表の参照に置き換える

2026-11-25。基準は `00afbf01e334c946b10ac6c6810338078ff770fc`、作業のブランチは `m014/r50.20n` である。実装・ビルド・試験・作業末の検査は mpgz690edgew で、性能の測定は基準の値を測った m4macmini で行った。

設計者の決定（2026-11-25）に従い、統合試験 `random_differential` の遅れ（m4macmini の debug ビルドで 0.0.13 の 45 秒から 54.5 秒）の大半を占める型検査の三つの線形探索を、型検査の入口で一度だけ作る表の参照に置き換えた。調査 R50.20m の見立てでは、三つは debug で検査 1 回あたり約 6.1 ms、試験全体で約 3.6 秒を使っていた。試験の構造（2 方式で検査を共有する案）は変えていない。型検査の判定（受理・拒否・診断）、交換の書き出し、公開の型とシグネチャは変えていない。

## 他の処理系の方式

束縛の番号から名前・定義を引く向きを、番号で引ける表に持つ処理系と、名前そのものを鍵にする処理系がある。2026-11-25 に一次資料を読んで確かめた。

| 処理系 | 名前と束縛の対応の持ち方 | 出典 |
|---|---|---|
| rustc | 定義の番号 `DefId`（クレートの番号と `DefIndex` の組）で定義を指す。手元のクレートの `Definitions` は、`LocalDefId` を添字とする配列（`IndexVec<LocalDefId, DefKey>` と、定義の道のハッシュの配列）を持ち、逆向き（道のハッシュ → `LocalDefId`）はハッシュ表で引く。名前（道）から番号への表は載っていない。lang item は `tcx.lang_items()` で項目から `DefId` を引く | [rustc dev guide「The HIR」の Identifiers](https://rustc-dev-guide.rust-lang.org/hir.html)、[`rustc_hir::definitions::Definitions`](https://doc.rust-lang.org/nightly/nightly-rustc/rustc_hir/definitions/struct.Definitions.html)、[rustc dev guide「Lang items」](https://rustc-dev-guide.rust-lang.org/lang-items.html) |
| GHC | `Name` は `OccName` と `Unique` を持ち、名前の比較は `Unique` で行う。環境 `NameEnv a` は `UniqFM Name a`、すなわち `Unique` を鍵とする表である。既知の名前（known-key names）は `lookupKnownKeyName :: Unique -> Maybe Name` で番号から名前を引く | [GHC.Types.Name](https://hackage-content.haskell.org/package/ghc-9.14.1/docs/GHC-Types-Name.html)、[GHC.Types.Name.Env](https://hackage-content.haskell.org/package/ghc-9.14.1/docs/GHC-Types-Name-Env.html)、[GHC.Builtin.Utils](https://hackage-content.haskell.org/package/ghc-9.14.1/docs/GHC-Builtin-Utils.html) |
| Lean 4 | `Environment` の `constants : ConstMap` は、定数の名前から `ConstantInfo` への表である。番号を介さず名前を鍵にするので、番号から名前への逆引きは要らない | [src/Lean/Environment.lean](https://github.com/leanprover/lean4/blob/master/src/Lean/Environment.lean) |
| OCaml | 識別子 `Ident.t` は名前と一意の印（stamp）を持つ。`Ident.tbl` は識別子での検索（`find_same`）と名前での検索（`find_name`）を持つ。資料は、一意の識別子だけで引く場合に `Map.Make(Ident)` を勧めている | [typing/ident.mli](https://github.com/ocaml/ocaml/blob/trunk/typing/ident.mli) |

Benitoite の名前解決は、完全名から束縛への表（`stdlib_names`）と、束縛の番号を添字とする表（`bindings`）を持つ。今回の三箇所は、束縛の番号から完全名や判定子を引くのに、表の全件を値で走査していた。GHC の既知の名前の逆引きや rustc の番号を添字とする配列と同じく、番号を鍵とする表を一度だけ作り、その参照に置き換える。

## 変えた箇所

表は型検査の非公開のモジュール `typeck::resolved_index` の `ResolvedIndex` に置き、`Decls::new`（型検査の入口）で一度だけ作る。名前解決の出力（`ResolveOutput`）の型は変えていない。

| 表 | 形 | 同じ値に複数の項目がある場合 |
|---|---|---|
| 束縛 → 標準の完全名 | `BTreeMap<BindingId, Vec<&str>>`。`stdlib_names` を完全名の昇順に走査して積む | 列を完全名の昇順に保つ。置き換える前の逆引きは `stdlib_names` を前から走査して最初の一致を返していたので、列の先頭が同じものになる |
| 構築子 → 判定子 | `BindingMap<BindingId>`。`bindings` を番号の昇順に走査する | 番号の最も小さい判定子を残す。置き換える前の検索は番号の昇順の走査で最初の判定子を返していた |
| 標準の `raise` の束縛 | `Option<BindingId>`。完全名で一度だけ引く | — |

置き換えた箇所は次のとおりである。

- `typeck/calls.rs` の `float_call_predicate`: 直接の呼び出しごとの `stdlib_names` の全件の走査を、束縛 → 完全名の表の先頭に置き換えた。
- `typeck/decls.rs` の `Decls::tester_binding`（`check_data` と `invalidate_adt` が構築子ごとに呼ぶ）: `bindings` の全件の走査を、構築子 → 判定子の表に置き換えた。
- `typeck/refine_lower.rs` の `standard_name` と `measure_of`: 同じ逆引きを表に置き換えた。`measure_of` は、置き換える前と同じく、束縛を指す完全名を昇順に見て最初の measure の名前を使う。篩の述語の写しの関数は、`&ResolveOutput` の代わりに `&ResolvedIndex` を受け取る（型検査の非公開の関数であり、名前解決の出力は `output` の欄で読む）。
- `typeck/refine_lower.rs` の `projection_field_binding`: 公開の射影の表の行ごとに完全名を文字列で引いていたのを、束縛 → 完全名の表の列に射影の関数の名前が含まれるかの照合に置き換えた。
- 同種の箇所（後述の grep）のうち、式や呼び出しの数に比例して回るもの:
  - `typeck/generate.rs` の `finish_expr`: 式ごとの `Benitoite.Failure.raise` の文字列での検索を、表の `failure_raise` に置き換えた。
  - `typeck/consts.rs` の `std_call`: 完全名の文字列での検索を、束縛 → 完全名の表の列の照合に置き換えた。参照の無い名前は前と同じく先に偽を返す。
  - `ir/desugar/refinement_check.rs` の `is_refinement_check` と `ir/desugar/exprs.rs` の呼び出し先の判定: 名前の式と呼び出しのたびの `Benitoite.Refinement.check` と `Benitoite.Failure.raise` の文字列での検索を、定義の脱糖を始めるとき（`State::new`）に一度だけ引いた束縛の照合に置き換えた。R50.20m が挙げた脱糖の `ResolveOutput::stdlib` の検索（約 0.9 秒）のうち、標本で最も多かった箇所である。
  - `ir/desugar/decls.rs` の `program`: 判定の関数ごとに参照の表（`refs`）の全件を走査していたのを、参照された判定の関数の集合を一度だけ作る形に置き換えた。出力の順は `types.testers` の反復の順のままである。

## 直さなかった箇所

`typeck/`・`ir/desugar/`・`resolve/`・`ir/` で、`stdlib_names`・`bindings`・`refs`・`exports`・`decls` の `.iter()` と、値による `find`・`find_map`・`any` を grep で探した。次のものは直さなかった。

| 箇所 | 中身 | 直さなかった理由 |
|---|---|---|
| `typeck/effects/declarations.rs` の `effect_base_name` | 全束縛を走査して、組み込みのエフェクトの名前が隠されているかを調べる | 修正案の文言を作るときだけ走る診断の経路である |
| `resolve/lookup.rs`（取り込みの別名の `find_map`） | 取り込みの表から、モジュールを指す別名を探す | 修正案を作る診断の経路であり、表はモジュールの取り込みの数に比例する |
| `resolve/scope.rs`（`decls.iter().find`） | モジュールの宣言の列から、ノードの宣言を探す | 型引数を持つかの判定で、値による束縛の逆引きではない。宣言の数に比例する検索として、別に測ってから扱う |
| `typeck/refine_lower.rs` の `projection_field_binding` の欄の探索 | 全束縛から、名前と持ち主の一致する欄を探す | 公開の射影の関数を篩の述語に書いたときだけ走る |
| `typeck/consts.rs` の `Benitoite.Pair.Pair` との照合 | 参照と標準の束縛がともに無いときに真になる比較である | 定数の検査だけで走る。表の照合に置き換えると、両方が無い場合の結果が変わる |
| `ir/desugar.rs` の `table_builtin` | 組み込みの関数の参照ごとに `format!("Benitoite.{}")` で完全名を作り、文字列で引く | 全件の走査ではない（順序付きの表の検索）。直すには組み込みの関数の番号から束縛への表が要り、名前の逆引きの表とは別の形になる |
| `ir/decision.rs`（`bindings.iter().any`）、`typeck/decls.rs` の `ValueContext` | パターンの変数の列、篩の束縛子の列 | 局所の短い列であり、全体の表ではない |

## 試験

置き換えの前後で結果が変わらないことは、既存の試験（lib の全件、`golden`、`random_programs`、`desugar_export`）で守る。実際に読み込む標準ライブラリには、同じ束縛を指す完全名の重なりも、同じ構築子の判定子の重なりも無い（一時の探りの試験で、空の利用者のプログラムの名前解決の出力の 505 件を数えて確かめた。探りは残していない）。重なりがある場合の振る舞いは既存の試験では届かないので、スキル test-audit の作成時の関門を通して一つ足した。

- `typeck::tests::refinement::measure_is_found_among_several_standard_names`: 利用者の関数に `Benitoite.Aaa.count` と `Benitoite.List.length` の二つの完全名を付け、昇順で先の名前が measure でなくても、篩の述語の項が `List.length` の measure に写ることを確かめる。束縛 → 完全名の表が名前を一つしか持たない退行（先頭の名前だけで measure を判定する版）で失敗することを、作業木で一時に `measure_of` を書き換えて確かめた。

## 検査

測った機械は mpgz690edgew である。処理系の変更は `b74e0dc6918890b5867955f1cd7a459a6451b916` にあり、検査はコミット前の同じ内容の作業木で走らせた。

- 先に `scripts/check.sh --level work --base 00afbf01e334c946b10ac6c6810338078ff770fc --test golden --test random_programs --test desugar_export --dry-run` を走らせ、`== stop:` が出ないことを確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally が選ばれた）。
- 同じ指定の本実行は終了 1、外側の時間 426 秒だった。fmt・lint_default は通り、lib_default は 2,144 件が通った（34 件は ignored）。tests_related は `desugar_export`（98 件）と `golden`（2 件）が通り、`random_programs` は `random_differential` だけが、反例 0 件のまま 60 秒の時間の上限を超えて（75.2 秒）止まった。残りの 6 件は通った。ログは 207,126 バイト、SHA-256 `d6f967cbf2457bf4c423d88218394c838139069697a1d2a49a495fcdd37ed546`。
- 止まった後の単位を `scripts/check.sh --level work --base 00afbf01e334c946b10ac6c6810338078ff770fc --only source_rules,skill_generated,spec_tally` で走らせ、終了 0、外側の時間 26 秒だった。ログは 6,089 バイト、SHA-256 `a2a725a3e427b0f6a201d22b70bc792e72e6b49287159fc10ae1dfd4487891dc`。走らせ終えた時点の mpgz690edgew の負荷平均は 1.40・4.18・4.67 である。

記録（この文書と short の結果）を足した後に、`scripts/check.sh --level work --base b74e0dc6918890b5867955f1cd7a459a6451b916` を走らせた。short の結果の JSON によって python_syntax と migrate_selftests が選ばれ、終了 0、外側の時間 31 秒だった。ログは 1,372 バイト、SHA-256 `d50db145c13c097ea8045d59a476d7775d2dbbd2bd77267b8d4295fd7367c08f`。

`random_differential` の 60 秒の上限は、R50.20h の記録のとおり、この機械では基準の版でも超える。この作業の後の版は m4macmini で基準より速い（次節）。

## 性能

測った機械は m4macmini である。基準の版（`00afbf01e`）と修正後の版（`b74e0dc69`）の作業木を別に作り、debug ビルドで測った。測定の間、この機械で他の重い作業は動かしていない。

### random_differential

`cargo test --locked --offline -q -p benitoite --test random_programs random_differential -- --exact --nocapture` を、基準 → 修正後 → 基準 → 修正後の順に交互に走らせた。所要は試験が表示する `elapsed` である。負荷平均は各回の開始の時点の 1 分・5 分・15 分の値である。

| 順 | 版 | elapsed（秒） | 開始の負荷平均 |
|---|---|---|---|
| 1 | 基準 | 54.06 | 2.82・7.39・6.38 |
| 2 | 修正後 | 50.97 | 2.52・6.54・6.13 |
| 3 | 基準 | 54.66 | 2.55・5.93・5.92 |
| 4 | 修正後 | 51.47 | 2.44・5.31・5.69 |

平均は基準 54.36 秒、修正後 51.22 秒で、3.14 秒（5.8%）短くなった。四回とも試験は成功し（終了 0）、60 秒の上限の内だった。300 プログラム、反例 0 件、網羅の数は四回とも同じである。四回の記録の SHA-256 は、順に `d6b003aa015919d27e3b3bc7cac7220da43514f3133a77046c50ac477809acc9`、`73e33905c05952b8ec23dab38d549a986e89fffc23e476372f1aef0623505825`、`5d96be6f467a66f1ddf8192c207d63659740f4223faf3eac8245eab79802f7c1`、`2963c1ffcf64474d7a166a6160fb3fa6c58ad5f0a993236de540fdc555f1bc42` である。

### 段ごとの時間

R50.20m の一時の計測の台本（`random_differential` と同じ 300 プログラムを、同じ流れで段ごとに時間を測る統合試験）を両方の作業木に追跡しないまま置き、基準 → 修正後の順に一回ずつ走らせた。台本は測り終えた後に作業木ごと消した。

| 段 | 基準（秒） | 修正後（秒） | 差（秒） |
|---|---|---|---|
| 読み込み・字句・構文 | 8.006 | 8.064 | +0.058 |
| 名前解決 | 4.836 | 4.901 | +0.065 |
| 型検査 | 27.857 | 24.646 | −3.211 |
| 検査の全体 | 40.993 | 37.921 | −3.072 |
| 脱糖 | 2.563 | 2.482 | −0.081 |
| IR の検査 | 2.749 | 2.757 | +0.008 |
| 判定の木への変換 | 0.854 | 0.860 | +0.006 |
| コード生成 | 6.514 | 6.595 | +0.081 |
| 全体 | 95.990 | 89.844 | −6.146 |

型検査は 3.2 秒短くなり、R50.20m の見立て（三つの線形探索で約 3.6 秒）に近い。脱糖は 0.08 秒しか短くならず、R50.20m が挙げた脱糖の文字列の検索の約 0.9 秒には届かなかった（申し送り）。台本はプログラムごとに、検査を段に分けて測る回と、分けずに一度に測る回（表の「検査の全体」）の両方を走らせるので、表の「全体」は検査の時間を二度含み、差も型検査の約二倍になる。表に無い段（生成・後片付け・VM と参照インタプリタの実行）の差は 0.01 秒以下である。一回ずつの測定なので、0.1 秒程度の差はぶれの内である。二回の記録の SHA-256 は、`6004d7ba20d24177500b9700885109a44f3b87097f45984f5a30d03189e35668`（基準）、`6a90f5157a82c8e3288ebac106fc2d8c29ff1429d1f91cbf1d97579bf0528899`（修正後）である。

### short

スキル benchmark の「版どうしの比較」の short を、基準 `00afbf01e334c946b10ac6c6810338078ff770fc` と修正後 `b74e0dc6918890b5867955f1cd7a459a6451b916` の 2 状態で一回行った（m4macmini、release ビルド、既定 5 標本）。記録は [tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/](../../../../../tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/results.md) にある。標本の採取は 30 秒で、開始の負荷平均は 3.34・4.31・6.08、終わりは 3.91・4.34・6.03 だった（システムの `mediaanalysisd` が約 1 コアを使い続けており、1 分の負荷平均は 3 を下回らなかった）。

- 先に `--quick` で全族を試走したところ、節 16.5（構築器）の `build-list-repeat-4-0-r64-concatenate` で、基準の版の検査が E0475（篩の条件を証明の手数の内で決められない）で失敗し、出力の照合が止まった。修正後の版も同じ入力を同じ診断で拒否する（release の CLI の `check` で両方を確かめた）ので、この作業の変更によるものではない。short は 16.5 を除く節（`--section runtime --section 16.2 --section 16.3 --section 16.4 --section 16.6 --section 16.7 --section 16.8 --section 16.9`）で行った。
- 91 の判定はすべて判定不能（差が計時のぶれ以下）であり、退行の疑いは無かった。両方の状態の中央値を持つ 82 点の変化は −6.2%（`f1-nofail-call`）から +3.2%（`interval-add-64`）の間で、多くは数 ms の CLI の起動の時間であるので、性能の向上の根拠にはしない。
- `bridge-shared-8` は両方の状態で `timing_probe` の機能が無く測っていない。段別の補助の probe は両方の状態でビルドに失敗した（公開の API との不一致）。short は段別の補助を使わないので、結果には影響しない。

## 申し送り

- `random_differential` は mpgz690edgew の作業末の検査で、今回も 60 秒の上限を超えた（75.2 秒）。m4macmini の debug では基準 54.4 秒から 51.2 秒になったが、0.0.13 の 45 秒には戻っていない。調査 R50.20m の結論では遅れの大半は標準ライブラリの全本体の型検査であり、今回の三つの線形探索の他の部分が残っている。
- R50.20m が挙げた脱糖の文字列の検索（約 0.9 秒）は、標本で最も多かった二つ（`is_refinement_check` と呼び出し先の `raise` の判定）を直したが、段ごとの時間の差は 0.08 秒にとどまった。`table_builtin` の組み込みの関数ごとの完全名の組み立てと検索など、残りは直していない（「直さなかった箇所」）。
- short の節 16.5（構築器）の `build-list-repeat-4-0-r64-concatenate` は、基準の版で既に E0475 で拒否される。比較の入力が R50 の篩の検査に合っていないので、次の short の前に入力か検査のどちらを直すかを決める必要がある。
- 段別の補助の probe（`tools/bench/compare/`）は、基準と修正後の両方でビルドに失敗する（公開の API との不一致）。targets・full で段別の時間を取る前に直す必要がある。
