# RV-R50.20n レビュー（型検査の線形探索を表の参照に置き換える）

- 対象: ブランチ `m014/r50.20n`（先頭 `8c6528731`、処理系の変更 `b74e0dc6918890b5867955f1cd7a459a6451b916`）、基 `00afbf01e334c946b10ac6c6810338078ff770fc`
- 方法: `git diff` と `git show` で読んで判定した。ビルド・試験は手元で走らせていない。
- レビューア: Claude（2026-11-25）

## 受け入れ

**可**。判定と書き出しを変える置き換えは見つからなかった。指摘は軽 3 件と情報 4 件で、どれも受け入れを止めない。

## 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| 1 | 軽 | `crates/benitoite/src/typeck/resolved_index.rs` の `ResolvedIndex::new` の二つのコメント（「置き換える前の逆引きは〜」「置き換える前の検索は〜」） | 消したコードの来歴を書いている。表が昇順を保つ理由は、今のコードの中にある利用者側の要求で示すほうがよい。来歴は差分を見ないと確かめられない | 例:「`standard_name` は完全名の昇順の最初を、`measure_of` は昇順で最初の measure の名前を使うので、`stdlib_names` の反復の順（昇順）のまま積む」「判定子が重なるときは番号の最も小さいものを使う決まりなので、番号の昇順に走査して最初のものを残す」 |
| 2 | 軽 | `crates/benitoite/src/ir/desugar.rs` の `State` の `refinement_check_binding`・`failure_raise_binding` | 一つの `///` で二つの欄を説明しているが、rustdoc はこれを最初の欄だけに付ける。`failure_raise_binding` に説明が無い（非公開の欄なので規約の違反ではない） | 欄ごとに `///` を置く。あるいは共通の説明を `//` にし、欄ごとに一行の `///` を付ける |
| 3 | 軽 | results.md の「検査」と「性能」の `random_differential` | mpgz690edgew の作業末の検査は、`random_differential` が 60 秒の上限を超えて終了 1 だった。代わりの証拠は m4macmini の 4 回の実行だが、記録はその終了状態（試験が通ったこと）を書いていない。「反例 0 件」と elapsed から通ったと読めるだけである | 「4 回とも試験は成功（終了 0）。60 秒の上限の内」と一文を足す。`random_programs` の 7 件がどの機械で通ったかを、検査の節からも追えるようにする |
| 4 | 情報 | `tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/`（`manifest.json`・`partial-*.json`・`section-*.json`・`verification-*.json`・`profile.sh`・`results.md` の 217・218 行） | 手元の絶対パス（`<手元>/Benitoite-perf-fix/…`）が残っている。ただし道具の出力であり、既に取り込んだ記録（例: `2026-11-24-551db9c4-r50-groupE-vs-D`）にも同じ量の絶対パスがある。この作業に固有の欠陥ではない | この作業では直さない。公開の前に消すなら、道具の出力で道を相対にするか伏せる形にし、全記録をまとめて直す（扱いは設計者が決める） |
| 5 | 情報 | `crates/benitoite/src/typeck/refine_lower.rs` の `standard_name` | `resolved.standard_name(binding)` へそのまま渡すだけの関数になった | 呼び出し側（`lower_predicate_call` の一箇所）で `resolved.standard_name(binding)` を直接呼び、関数を消してよい。残しても害はない |
| 6 | 情報 | 試験 `measure_is_found_among_several_standard_names` | 「束縛 → 完全名の列がすべての名前を持つこと」の契約（`measure_of`・`std_call`・`projection_field_binding` が頼る）は守る。一方、「`standard_name` が昇順の最初を返すこと」の契約（`float_call_predicate`・`lower_predicate_call` が頼る）は守らない。実際の標準ライブラリに重なりが無い（505 件を数えて確かめた）ので、今は振る舞いに差が出ない | 足さなくてよい。名前の重なりが生じる変更（再公開など）を入れるときに、その形の試験を加える |
| 7 | 情報 | results.md「他の処理系の方式」の rustc の行 | 手元の記憶では、`Definitions` が持つ `DefPathTable` の配列（`index_to_key`・`def_path_hashes`）は、添字が `DefIndex` である（`LocalDefId` は `DefIndex` を包む型）。記述の趣旨は変わらない。一次資料での再確認はしていない | 気になれば `IndexVec<DefIndex, DefKey>`（`DefPathTable` の欄）と書き直す。直さなくてもよい |

## 問題なしを確かめた点

### 1. 意味の保存

- **束縛 → 完全名の表**: `stdlib_names` は `BTreeMap<String, BindingId>` である（`resolve/mod.rs`）。`ResolvedIndex::new` は、これを反復の順（完全名の昇順）に走査して `Vec` に積む。そのため列の先頭は、旧の `find_map` が返した最初の一致と同じである。
  - `float_call_predicate`（`calls.rs`）と `lower_predicate_call` の `standard_name` は、列の先頭を使う。旧と同じである。
  - `measure_of` は、列を昇順に見て `measure_name` が `Some` になる最初の名前を返す。旧の `find_map` も、`measure_name` が `None` の名前を飛ばしていた。したがって「昇順で最初の measure の名前」の意味が保たれる。
- **`std_call`（`consts.rs`）**: 旧は `Some(id) == stdlib(name)`、新は `standard_names(id).contains(&name)` である。`stdlib(name)` は `stdlib_names.get(name)` そのものである。どちらも「`(name, id)` の組が表にある」と同値なので、`stdlib(name)` が `None` の場合も含めて同じ結果になる（どちらも偽）。参照が無い名前で先に偽を返す経路も変わらない。`Benitoite.Pair.Pair` の照合を残したことも正しい。これは `None == None` で真になる比較なので、表の照合に置き換えると結果が変わる。
- **`projection_field_binding`**: 旧の `stdlib(projection.function) == Some(binding)` と、新の列への包含の照合は同値である。`PUBLIC_PROJECTIONS` を前から見る順も変わらない。
- **判定子の表**: `BindingMap::iter` は添字の昇順に返す（`base/mod.rs`）。`testers.get(constructor).is_none()` のときだけ入れるので、最初の判定子、すなわち番号の最も小さい判定子が残る。旧の `bindings.iter().find_map` と同じである。
- **`raise`**: `generate.rs` の `finish_expr` は、`failure_raise().is_some()` だけを見る。`ResolvedIndex::new` の `output.stdlib("Benitoite.Failure.raise")` と同値である。
- **脱糖**:
  - `State::new` で一度引いた `refinement_check_binding`・`failure_raise_binding` は、式ごとに引いていた旧の値と同じである。`resolved` は不変の参照だからである。`exprs.rs` の `refs.get(n.id).copied() != self.failure_raise_binding` は、`raise` が無く参照も無い場合（`None == None`）の扱いを含めて旧と同じである。
  - `decls.rs` の `referenced_testers` は、`refs` の値のうち `types.testers` にあるものの集合である。`contains(&tester)` は旧の `refs.iter().any(|(_, b)| *b == tester)` と同値である。出力の順は、変えていない `types.testers.iter()` の順のままである。

### 2. 表を作る時点と寿命

- `Decls<'a>` は `resolved: &'a ResolveOutput` を不変の参照で持つ。そのため `'a` の間は名前解決の出力を変更できない。
  - `ResolveOutput` を `&mut` で受け取るのは、外部の関数の照合（`external/check.rs`）と `SourceLocation.here` の展開（`pipeline/source_location.rs`）である。どちらも借用の規則により、`Decls` が生きている間には呼べない。
  - 内部の可変性（`RefCell` など）は無い。
- 型検査が束縛を足す経路は無い。局所の宣言・試験の関数・パッケージの束縛は、名前解決の段で `bindings` と `stdlib_names` に載る。
- `Decls::new` の本番の呼び出しは `declaration_context` の一箇所である。ほかは試験の中にある。
- 大域の状態は使っていない。表は `Decls` の欄と脱糖の `State` の欄に置いた。

### 3. 規約

- 足したコードに `unwrap`・`expect`・添字・`#[allow]`・`todo!()` は無い。試験のコードの `panic!` は許されている。
- `resolved_index.rs` には `//!` があり、設計書 02-04「標準ライブラリのソースの持ち方」を引く。この節は実在し、`stdlib_names` を定める節である。
- 公開の型・関数・欄（`pub(super)`）には `///` がある。
- コメントは日本語で理由を書いている。作業の ID・保管した計画の節をコメントで引いていない。

### 4. 試験

- 足した試験は、標準ライブラリの実在する完全名 `Benitoite.List.length` と、それより昇順で先の `Benitoite.Aaa.count`（`measure_name` が `None`）を、同じ束縛に付ける。
  - 表が名前を一つしか持たない退行では、`measure_of` が `None` になる。その後は `projection_field_binding` も `None` を返し、束縛は欄でもないので `E0469` になって試験が失敗する。否定は意味を持つ。作業者も一時の書き換えで失敗を確かめている。
  - 旧のコードでもこの試験は通る。置き換えの前後の同値を守る門として妥当である。
- 既存の試験で守る範囲の説明（lib の全件・`golden`・`random_programs`・`desugar_export`）は妥当である。実際の標準ライブラリに重なりが無いことの確かめ（505 件）も記録されている。

### 5. 記録

- 性能の数値を検算した。
  - 平均は 54.36 秒と 51.22 秒、差は 3.14 秒（5.8%）で合う。
  - 段ごとの差（型検査 −3.211、検査の全体 −3.072、全体 −6.146）も合う。
  - 表に無い段は、基準・修正後とも約 1.618 秒で、差は 0.01 秒以下という記述と合う。
- results.md に、手元の絶対パス・`private/`・`work/`・docs/todo へのリンクは無い。機械はホスト名で書いている。
- tools/bench/results への相対リンク（`../../../../`）の深さは正しい。
- 直さなかった箇所の表と申し送り（脱糖の効果が 0.08 秒にとどまったこと、16.5 の入力が E0475 で拒否されること、段別の補助のビルドの失敗）は、根拠とともに書かれている。

## 処置（取りまとめ、2026-11-25）

| # | 処置 |
|---|---|
| 1 | `ResolvedIndex::new` の二つのコメントを、来歴ではなく利用者の側の要求で書き直した |
| 2 | `ir/desugar.rs` の `State` の二つの欄に、それぞれ `///` を置いた |
| 3 | results.md に、m4macmini の四回とも試験が成功し 60 秒の上限の内だったことを書き足した |
| 4 | 直さない。性能の記録の絶対パスは道具の出力で、既存の記録にもある。扱いは公開の前の相談（ホスト名を含む文書の扱い）とあわせて設計者が決める |
| 5〜7 | 直さない（レビューの判断のとおり） |

処置はコメントと記録だけで、処理系の動きは変わらない。`cargo fmt --all --check` を通した。
