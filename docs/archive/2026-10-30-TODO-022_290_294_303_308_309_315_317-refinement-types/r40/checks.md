# R40 の検査の割り当て

2026-11-18。[detail.md](detail.md) の第9節の本体である。再開2で、交換の書き出しの読者の理由、.05a・.05b と群 X の単位の名指し、Lean の読むだけの単位の例外（R40-L.00）を直した。再開1で、在庫の試験の読者の理由（R40.03 の work の結果）、単位の一覧、Lean の四条件、P3 の対照例（第10節）を足した。plan「検査の割り当て」の W-R・W-P・S-G・局所 heap/stress・doc_default・release_stack・short の行を R40 へ具体化する。B_WORK は各単位の起動時に取りまとめが直前の取り込みの完全 ID（`git rev-parse` の出力）へ置き換える。手で打たない。再開3（RV-R40-plan-3 の処置）で、交換の書き出しの読者の行を群 X の新しい範囲（.35a〜.35c）に合わせ、R40-L.11a〜.11c の完了条件を第8節に足した。再開4（RV-R40-plan-claude の処置）で、第10節に行13〜18（推論で不変な位置の型引数と、呼び出しの引数のスロットの事実）を足し、第8節に R40-L.11d と正の向きを足した。再開5（処置の確認の C3）で、第10節の行18 の処理系の側を R40.02・R40.07・R40.01b にも割り当てた。RV-R40.A の処置で、第2.1節に作業末の検査の記録の置き場を足した。

## 1. 関係する統合試験の読者の棚卸し

`crates/benitoite/tests/` で、R40 が変える標準のモジュール・組込み・道具を読むターゲットを `git grep -l -e 'NonEmptyList' -e 'Range\.' -e 'Codec\.' -e 'Property\.' -- crates/benitoite/tests` と各ターゲットの中身で数えた。

| 統合試験 | 読む入力と理由 | 名指しする単位 |
|---|---|---|
| `refinement_domains` | 篩の領域の表（O124〜O144 の行）。精密な署名の受理と拒否の行を足す先 | 全ての Rust の単位 |
| `runtime_builtins` | 組込みの本体と標準の本体の実行（List・Map・Set の callback の順） | 全ての Rust の単位 |
| `golden` | 診断と実行の期待（`testdata/` の全て。`test/opaque-wrapper-*` は NonEmptyList、`packages/json-wasm-same` は Codec、List.map・filter を使う入力が50ファイル） | 全ての Rust の単位 |
| `stdlib_doc_examples` | 標準のソースの文書の例（Range・NonEmptyList・List・Map・Set・Codec・Property の ` ```benitoite test `） | 標準のソースを変える全ての単位 |
| `skill_docs`・`skill_examples` | 生成の Skill の参照（標準ライブラリの文書は `gen_skill` の生成物） | 標準のソースを変える全ての単位 |
| `declarations` | 宣言の型と derive の在庫（`#[path = "../examples/derive_inventory/mod.rs"]`）。在庫は読み込んだ全てのモジュールの関数（標準の非公開の関数を含む）を表にするので、標準の宣言のどこかに篩型を置くと、そのモジュールを読み込む在庫の試験が落ちうる（R40.03 の work で4件が落ちた） | 標準のソースを変える全ての単位と .06b・.06c |
| `desugar_export`・`coverage_export` | 交換の書き出し。`named_stdlib_declarations`（`exchange.rs:3454`）は書き出す入力が参照する標準の関数の宣言の型を、`named_builtin_tables`（`builtins.rs:323`）は使われた組込みの型を出し、篩型があれば止まる（R40.35a〜.35c の前）。R40.35b の後は利用者の header・式の型・型引数・区間の材料の篩も `refined` の行で出す。標準の宣言に篩を置く全ての単位が読者になる（detail.md 第7.1節の参照候補の棚卸しと第7.2節の篩の現れる位置。RV-R40-plan-2 の所見1、RV-R40-plan-3 の所見1） | 全ての Rust の単位。群 X（.34・.35a〜.35c・.36）は主な対象 |
| `property_library` | Property の実行 | .05a・.05b・.22〜.25 |
| `l21_json` | JSON と Codec の実行 | .04・.21・.24・.25 |
| `checked_args`・`named_arguments` | 依存する引数（`List.at` の添字、`replaceValues` の `values`、Range の射影） | .03・.07〜.15 |
| `scoped_calls` | Scope の組込み（`pathMatches` の対象の読み） | .19 |
| `test_command` | `test` の実行（NonEmptyList の Assert の表示を読むかは .14 で確かめる） | .14 |
| `random_programs` | 生成したプログラムの型検査と実行（標準の関数を呼ぶ） | 全ての Rust の単位 |
| `spec_examples`・`reference_examples` | 01-spec と参考文書の例 | .28（例を変えたときだけ） |

`vm_handlers`・`vm_lazy`・`vm_reference_cells`・`io_modes`・`l32_http_client` は R40 の変更の読者ではない（VM の命令・節・IO を変えない）。dry-run の自動の選択がこれらを足したら、その理由を results.md に書いて従う。

## 2. work のコマンド

各単位の作業末に、まず `scripts/check.sh --level work --base <B_WORK> --dry-run`（`--only` なし）で自動の選択を見る。下の固定集合と比べ、自動の選択にあって固定集合に無い検査の単位があれば固定集合へ足し、理由を results.md に書く。その後に固定集合で一度実行する。

| 単位 | 固定集合 |
|---|---|
| Rust と標準のソースの単位（.01a・.01b・.02・.04・.05a・.05b・.07〜.12・.13（条件付き）・.14〜.19・.15a・.26・.30〜.33・.34〜.37。.06a・.03 は済み） | `scripts/check.sh --level work --base <B_WORK> --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test refinement_domains --test runtime_builtins --test golden --test stdlib_doc_examples --test skill_docs --test skill_examples --test declarations --test desugar_export --test coverage_export --test checked_args --test named_arguments --test random_programs`（.05a・.05b は `--test property_library`、.04 は `--test l21_json`、.14 は `--test test_command`、.19 は `--test scoped_calls` を足す） |
| .11・.16 | 一行目の `--only` に `release_stack` を足す。第4節の stack_probe を測る |
| derive の単位（.06b〜.06d・.20〜.24） | W-P: `scripts/check.sh --level work --base <B_WORK>` の自動の選択（python_syntax・migrate_selftests・policy_selftest）に加え、`cargo build -p benitoite --example derive_inventory`・`cargo build -p benitoite --bin benitoite` の後に `python3 -B tools/derive/test_derive.py`。Rust の example や標準のソースも変えた単位（.06b・.06c・.22・.23・.24）は一行目の固定集合も実行し、`--test property_library --test l21_json` を足す（同じ二バイナリのビルドは一度にまとめる） |
| .25 | 一行目に `--test property_library --test l21_json` を足す |
| .27（表だけ） | 自動の選択に従う |
| .28（文書だけ） | W-D: 自動の選択。text の例を変えたら `cargo test --test spec_examples` |
| .29（段の最後の work） | 一行目の全てと上の追加の全てと `release_stack`。取りまとめが最大常駐量の計測を付ける |

lib の全件（`lib_default`）は全ての Rust の単位の work に入れる。理由: R30 で、担当の局所の検査が `typeck::` などの lib の一部だけで閉じ、全件の lib と統合試験で初めて落ちた。標準のソースは全ての型検査の試験の入力なので、局所の検査だけでは影響を数えられない。

標準の本体の全件の検査（`StdlibBodies::All`）を通す試験は lib の全件に含まれるが、標準のソースを変えた単位は、次の四件を完了条件として名指しし、results.md に一件ずつ写す: `typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`、`ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`、`resolve::tests::all_stdlib_sources_resolve`、`pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`。CLI の `check`・`run` は届く本体だけを検査する（`StdlibBodies::Reachable`）ので、標準の本体の誤りは CLI の試験や golden では見つからない。この四件が見つける。

sandbox で落ちる `runtime::io::http::tests` の6件と golden の `network/` の10入力は、担当の work で失敗として出る。担当は他の失敗と分けて書き、取りまとめが取り込みの前に sandbox の外で同じ work を一度走らせて全件の成功を確かめる（担当の work の結果を成功の証拠に数えない）。

### 2.1 作業末の検査の記録の置き場（RV-R40.A の所見5）

各単位の担当は、自分の作業の記録を `r40/<小文字作業ID>/results.md` に書く（単位の担当の記録のまま）。取りまとめが実行する作業末の work（第2節の固定集合）の結果は、取りまとめが群の締めで、改造の `r40/results.md` の群ごとの節（群 A なら「群 A の締め」）にまとめて書く。各行は、単位の ID、基準（`B_WORK`。`git rev-parse` の出力）、コマンド、終了状態、外側の時間、名指しした残り（sandbox の既知の失敗を含む）とする。各単位の results.md の「取りまとめの work」の節はその行を指す一行だけにする（無い単位は、群の節の行が正）。外側の時間とトークンの台帳（改造の `effort-ledger.md`）への移しは、R30 と同じく段の締めで行う。

## 3. 台本の止まり方と残りの確かめ方

`scripts/check.sh` は最初に失敗した単位で止まり、cargo は失敗した試験のバイナリより後のバイナリを走らせない。R30 では、work の後半の単位が走っていないのに「失敗は一件だけ」と記録したことがある。

1. work が終了 1 で止まったら、出力の `== unit:` の行から、走った単位・失敗した単位・走らなかった単位を名前で列挙して results.md に書く。
2. `tests_related` が途中で止まったら、`test result:` の行が出たターゲットと出なかったターゲットを列挙する。
3. 失敗を直した後、走らなかった単位とターゲットを `--only` と `--test` で名指しして走らせる。直した単位の古くなった検査も走らせ直す。
4. lib の全件の件数（`test result: ok. N passed` の N）を前の取り込みの results.md の値と比べ、減っていれば理由を書く。
5. 別機では `random_programs::random_differential` が 60 秒の予算を超えて失敗する（反例 0 件、既知）。取りまとめは反例 0 と前の版との時間の差で判断し、開発機が空いたときに確かめ直す（plan 2026-11-18 の項）。この失敗で止まった後の単位は 3 の手順で走らせる。

## 4. release_stack と stack_probe

release_stack は `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release`（10 件）である。R40 は対象と件数を変えない。

.11（match の腕の事実を作る関数）、.16（群 B の最後）、.29（段の最後）の work で release_stack を走らせ、あわせて次を実行する。R30 の段の終わりの13形の値（[r30/r30.31/results.md](../r30/r30.31/results.md)・[r30/r30.36/results.md](../r30/r30.36/results.md)）と比べ、刻み三つ（約5%）以内なら記録だけとする（2026-11-17 の設計者の決定）。超えた形は原因の関数の枠を調べて直すか、理由を書いて取りまとめへ返す。

```
cargo run --release -p benitoite --example stack_probe -- measure <形> max all
```

`<形>` は call・binary-right・binary-left・pipe・unary・parentheses・list-type・function-type・refined-type・refinement-predicate・refinement-decomposition・named-refinement-arguments・mutual-data-variance の13形。lib の `pipeline::tests::stages_fit_the_measured_stack_` で始まる試験は lib の全件に含まれる。R40 は stack_probe に形を足さない。

R40 の単位のうち、再帰の関数に触れうるのは .13（述語の写し `refine_lower.rs` の `lower_predicate_call`・`lower_call`）、.02（組込みの scheme の作成）、.06a・.11（`facts_for`・`collect_field_links`）、.17（呼び出しの結果の型）である。これらの単位では、再帰の関数に局所や欄を足さない（共通の指示 6）。足した場合は、その単位の work にも release_stack を足して stack_probe を測る。クレートのほかの変更でインライン化が変わり、一段の枠が増えることもある（R30.32 の後に型の構文解析の枠が 800 から 1,328 バイトに増えた）ので、群 B の最後の .16 で必ず測る。

## 5. gc-stress・長い試験・ヒープ

- gc-stress の構成で大きさを下げる試験は、.03 の `replace_values_keeps_keys_and_order` と .08 の長い List の `map` である。加えた試験を `--features gc-stress` で一度走らせ、一件が数十秒以内であることを results.md に書く。
- 長い試験（`#[ignore = "long: ..."]`）を R40 は足さない計画である。10 秒を超える試験を足すときは、その単位で長い試験にするかを判断する。
- ヒープの検査（`heap_local`・`stress_local`・`heap_checks`・`doc_default`）は割り当てない（detail.md 第8節）。新しい組込みは既存の公開の層の関数だけで値を作り、確保・回収・根・障壁の不変条件と、安全点を越える値の保存を変えない。全件の特殊構成は V10 の change に任せる。

## 6. 性能 short

R40 は List・Map・Set の高階の関数の本体（全ての利用者のプログラムが通る標準の経路）と、型検査の述語の写しを変える。比べる状態は R40 の開始（`922bfdd7b`）と取り込みの後とする。

| 時期 | コマンド | 期待 |
|---|---|---|
| 群 A〜D の各取り込みの後（4回） | `python3 tools/bench/compare/run.py --tier short --state before=922bfdd7b --state after=<取り込み後の ID>` | 退行の疑い 0 件。疑いがあれば、その群のうちに原因を調べ、直すか docs/todo に回すかを設計者に尋ねる（AGENTS.md「性能の測定」） |
| 群 B の取り込みの後 | 上と同じ short に加え、`List.map`・`filter`・`Map.map` の確保の回数（L40 の申し送り） | 確保の回数の増加を記録し、退行は設計者へ報告する |
| 段の終わり | 同じ before で一回、`--state before=B0` で一回 | 退行の疑い 0 件 |

一回の採取は 15 分以内を目安とし、二版のビルドは別に数える。確保の回数は benchmark の手順の既存の計測（`tools/bench/run.py` が `alloc-stats` の機能のビルドで別に数える `alloc-stats: allocations=…` の行）を使い、新しい計測の道具を足さない。

## 7. 段の検査

plan の S-G の行（R40/R50 接続、保存先 `r50/results.md`）は R50 の段の検査である。R40 の段の終わりには、S-G のうち R40 の読者の部分を R40.29 で実行し、`r40/results.md` に保存する。同じ状態・構成・入力で R50 が引用できるよう、07-03「結果の保存と引用」の欄を書く。

```
scripts/check.sh --level stage --base <B_STAGE> --only tests_related --test property_library --test declarations --test desugar_export --test coverage_export --test refinement_domains --test l21_json --test stdlib_doc_examples
```

あわせて R40.29 で、段の最後の work（第2節の .29 の行）、release_stack・stack_probe（第4節）、段の終わりの short（第6節）、`python3 -B tools/derive/test_derive.py` と例の三コマンド（units.md R40.24）を行う。

## 8. Lean の作業

| 水準 | コマンド | 担当 | 時期 |
|---|---|---|---|
| 途中 | `formal/` で `lake env lean -M 12288 <file>`（同時に二つまで） | Lean の担当 | 各単位の途中 |
| W-L | `scripts/check.sh --level work --base <B_WORK>`（`formal_build` を選ぶ。Lean だけの単位に Rust の lib の全件を足さない） | 取りまとめが単位末に一度 | ビルドする全ての Lean の単位の末（R40-L.00 は読むだけなので除く） |
| A-L | `r40/<id>/axioms.lean` に主な定義の `#print axioms` を置き、`formal/` で `lake env lean -M 12288 <相対パス>`。許す公理は propext・Quot.sound・Classical.choice だけ | Lean の担当が実行、取りまとめがレビュー | ビルドする全ての Lean の単位の末 |
| 四条件 | 参照先の切り替え、`builtins.sig name`（又は `defs name`）の `example … := rfl`・`#guard`、応答の証明の接続、`checkProgramAccepted` の `#guard`（受理と拒否）。`#guard` は既定の `lake build` に含まれるモジュールに置く | Lean の担当、取りまとめが取り込みの前に該当の `#guard` の行を数える | 全ての Lean の単位（units.md units-lean.md の冒頭） |

全比較（`scripts/check-formal.sh`）は R40 で行わない。R50 の F-CONN に残す（2026-11-18 の設計者の指示「長時間の作業を計画に無く足さない」）。R40-L.00（と J-R40-13 案 A の .08b の分類だけのとき）は読むだけで、ビルドを要さない。R40-L.06x1・.06x2（Set の精密な行）を含む他の全ての Lean の単位には、通常の既定ビルド・公理の確認・四条件を適用する（RV-R40-plan-2 の所見6）。交換の入口の局所確認 R40-L.11a〜.11d は、参照先を切り替えないので、四条件のうち実入口の `#guard` と units-lean.md の各節の手順（.11b〜.11d は JSON の復号から `checkProgramAccepted` までの全ての段、.11c は閉じ方の読みの表）を完了条件とする（RV-R40-plan-3 の所見2）。これらの `#guard` の入力の字面を正とし、Rust の群 X の試験はそれを期待として読む（RV-R40-plan-claude の N6）。

## 9. 反例の台本と終了状態 3

各群の終わりに、取りまとめが `benitoite check` を `crates/benitoite/testdata/` と R10b の台本（[r10b/sweep/](../r10b/sweep/README.md) の `run.sh` と `final` の列）の全件に走らせ、終了状態 3 の件数が増えていないことを確かめる。R40 は受理を広げる単位（.07〜.15・.17〜.19・.30〜.33）を持つので、台本の行の期待が変わる単位は、同じ単位で `expected.tsv` の該当行を直し、直した行と Lean の根拠を results.md に書く（期待は Lean の規則で読んで決め、実装の出力に合わせない）。

## 10. P3 の対照例

逆変の位置の探りを、値の出どころの型と期待する受理・拒否まで固定した表である（RV-R40-plan の所見13）。各行を、受け持つ単位の `refinement_domains`（又は名指しの試験）の行として書き、行のコメントに Lean の実入口の判断の根拠を書く。期待は Lean の規則を読んで決め、実装の出力に合わせない。P3 は「期待型から値の出どころへ篩を入れない」ことであり、処理系が期待型の篩を出どころの値の事実として推論しないことを、拒否の行で確かめる。

| # | 入力の形 | 期待 | 単位と試験 | Lean の実入口の判断 |
|---:|---|---|---|---|
| 1 | 元が `List[Integer]` の `xs` に、`function(value: Integer{v \| 0 <= v}) -> Integer` の callback を `List.map(xs: xs, f: g)` で渡す | 拒否（E0474 等。`f` の引数の位置は反変で、`Integer` を `Integer{v \| 0 <= v}` へ渡せない） | R40.08 `refinement_domains` の `o140_higher_order_contracts` に足す行 | F3 の `TelClosure.apply` と `Ty.LeQ` の反変 |
| 2 | 元が `List[Integer{v \| 0 <= v}]` の `xs` に同じ callback を渡す | 受理 | 同上 | 同上（要素の篩が引数の篩を含意する） |
| 3 | `bind r: Result[Integer{v \| 0 <= v}, Refinement.CheckError] <- Refinement.check(value: x)` の後、`match` の前に元の `x` を `Integer{v \| 0 <= v}` の引数へ渡す | 拒否（期待型の篩を検査前の `x` へ入れない） | R40.04 `l21_json` か `refinement_domains` の行 | `Refinement.check` の型付けは結果だけに篩を付ける（R30.23 の DET-L23） |
| 4 | 3 の `match r with case Result.Ok(y) -> need(y)` | 受理 | 同上 | 同上 |
| 5 | `Map.replaceValues(m: m, values: vs)` で `vs` が `List.map(xs: Map.toList(m), f: g)` の結果（長さが `Map.size(m)` に等しい） | 受理（標準の本体の中。R40.10 の Map.map の本体） | R40.10 の本体の型検査（全件の四件） | `StandardMapReplaceValues.signature` の `values` の篩は前の引数 `m` を参照する |
| 6 | 5 で `vs` を `List.filter` の結果にする（長さは ≤） | 拒否 | R40.10 `typeck::tests::refinement` の行（標準の模擬のモジュールで） | 同上 |
| 7 | `Map[Integer{v \| 0 <= v}, String]` を `Map[Integer, String]` を受ける引数へ渡す | 拒否（Map の鍵の位置は不変。DET-L12） | R40.09 `refinement_domains` の `o133_map_size_and_variance` に足す行 | `Ty.LeQ` の Map の鍵の不変 |
| 8 | `Map[String, Integer{v \| 0 <= v}]` を `Map[String, Integer]` へ渡す | 受理（値は共変。D14） | 同上 | 同上 |
| 9 | `Set[Integer{v \| 0 <= v}]` を `Set[Integer]` へ渡す | 拒否（Set の要素は不変） | R40.09 `o134_set_size_and_invariance` に足す行 | `Ty.LeQ` の Set の不変 |
| 10 | `List.at` を関数値として `function(xs: List[Integer], i: Integer) -> Integer` の位置へ渡す | 拒否（添字の篩が引数の位置にある） | R40.15 `refinement_domains` の行 | F3 の反変 |
| 11 | `NonEmptyList.head` を関数値として `function(value: List[Integer]) -> Integer` の位置へ渡す | 拒否 | R40.14 の行 | 同上 |
| 12 | 篩付きの縮小器 `Shrinker[Integer{v \| 0 <= v}]` を `Shrinker[Integer]` を受ける引数へ渡す | 変性の推論の結果のとおり（`Shrinker` は T を引数と結果の両方に持つので不変と見込む。R40.05a が推論の結果を読んで期待を決める） | R40.05a `property_library` の行 | D14 の変性の推論（Lean の `P.VarianceValid`） |
| 13 | `bind r <- Reference.new(value: List.append(xs: xs, x: 1))` の後に `Reference.set(reference: r, value: [])` | 受理（今受理される形。`Reference` の型引数は不変なので、型引数の解に精密な結果の篩が入ると断られる。入らないことを確かめる。RV-R40-plan-claude の N9） | R40.07 `refinement_domains` の行 | Lean の型引数は交換の `tys` で与えられる。担当が `S/CheckInfer.lean` の呼び出しの型引数の扱いを読んで期待を確かめ、断るなら止めて J-R40-11 に行を足す |
| 14 | `bind r <- Reference.new(value: List.map(xs: xs, f: g))` の後に `Reference.set(reference: r, value: [])` | 受理（行13と同じ理由） | R40.08 `refinement_domains` の行 | 同上 |
| 15 | `Set.fromList(xs)` の結果を `Reference.new` に入れて `Set.empty()` を書く形と、`Map.fromList(pairs)` の結果を `Map[String, Integer]` を受ける引数へ渡す形 | 受理（行13と同じ理由） | R40.09 `refinement_domains` の行 | 同上 |
| 16 | `Set.fromList([Range.value(c)])` を `Set[Integer]` を受ける引数へ渡す（`c` は `Range.checkInteger` の `Ok` の値） | 受理（Set の要素は不変。要素の型に射影の結果の篩が入らないこと） | R40.12 `refinement_domains` の行 | 同上 |
| 17 | `Set.fromList([List.length(a)])` を `Set[Integer]` を受ける引数へ渡す | 受理（行16と同じ理由） | R40.01b `refinement_domains` の行 | 同上 |
| 18 | 精密な呼び出しを値でない引数で呼び、その結果の事実（値でない引数の `ArgSlot` の事実）に依る呼び出しをする形と、同じことを局所の変数を挟んで書いた形。単位ごとにその単位の関数で書く: R40.02 は `List.tail`・`List.head`、R40.07 は `bind t <- List.tail(xs: List.append(xs: xs, x: 1))` の後に `List.length(xs)` との等号を要する呼び出し、R40.01b は `List.length`（A1b の (i)）、R40.08 は `bind n <- List.length(List.map(xs: xs, f: g))` の後に `List.length(xs)` との等号を要する呼び出し | 処理系と Lean の実入口の判断が一致する（RV-R40-plan-claude の N2）。処理系だけが受理するなら止めて J-R40-19・J-R40-11 の問いとして返す | R40.02・R40.07・R40.01b・R40.08 の `refinement_domains` の行（処理系の側。精密な呼び出しの結果が最初に現れる単位から。処置の確認の C3）、R40-L.11c の (4) の `#guard`（Lean の側。同じ入力） | `closeCallResult`・`dropBound`・`outerValues?`（`S/CheckInfer.lean:70〜87`） |

