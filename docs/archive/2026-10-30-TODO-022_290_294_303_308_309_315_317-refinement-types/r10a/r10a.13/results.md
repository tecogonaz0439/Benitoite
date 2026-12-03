# R10a.13 の結果

2026-11-09。関数の引数・結果型・`uses` の篩を名前解決が辿るようにし、篩の束縛名を `BindingKind::RefinementBinder` として、その述語の中だけで見える値の名前にした。引数の型からは前の引数だけを、結果型と `uses` からは全ての引数を引く。R1（束縛名と引数名の同名）と DET-L06（後の引数・自分自身の参照）を新しい符号で拒む。

## 1. 基準と変えたファイル

- B_WORK: `96ed3a9324d9e5bcf8b7484e13b53a7d5aac1074`
- ブランチ: `m014/r10a.13`
- 追跡しているファイルの変更: 18。ほかに `testdata/names/` の新しいゴールデン 2 ケース（8 ファイル）と、この `results.md` を新規に作った。
- `git diff <B_WORK> --stat` は 18 ファイル・290 行の追加・33 行の削除である（新しいゴールデンと `results.md` は未追跡なので含まない）。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/resolve/mod.rs` | `BindingKind::RefinementBinder` を足した（束縛の種類の定義） |
| `crates/benitoite/src/resolve/lookup.rs` | `Ctx` に `refinements` と `type_names` を足した。`TypeNames`・`ParamBinding` を足した。`Position`・`kind_label`・`kind_name`・`reject_opaque` の腕を足した。`record_ref` から DET-L06 の検査を呼ぶ |
| `crates/benitoite/src/resolve/walk.rs` | 篩の基と述語を辿る。束縛名の束縛を作る。`signature` とラムダで引数の束縛を先に作り、引数の位置に応じて値の名前を見せる。R1 の検査を足した。断りを残す位置に印を付けた |
| `crates/benitoite/src/resolve/tests.rs` | 完了条件の単体テスト 3 件を足した |
| `crates/benitoite/src/diag/codes.rs` | E0469・E0470 の行を足した（ほかの行は変えていない） |
| `crates/benitoite/skill/references/diagnostics.md` | `cargo run -p benitoite --example gen_skill` で作り直した（E0469・E0470 の 18 行の追加だけ） |

`resolve/scope.rs` と `resolve/text.rs` は変えていない。範囲の名前空間と `text` の定数はこの単位では要らなかった。

### 1.1 束縛の種類の追加に伴う腕（計画からのずれ）

`BindingKind` に構成子を一つ足すと、`BindingKind` を網羅する `match` がクレート全体でコンパイルの誤りになる。単位の行の「触るファイル」は `resolve/` の 5 ファイルと符号の行だけであり、次の腕はその外にある。クレートをコンパイルできる状態に保つため、**構成子を分類する腕だけ**を足した。処理の意味は変えていない。ほかの変更はしていない。

| ファイル | 足した腕の内容 |
|---|---|
| `crates/benitoite/src/resolve/checks.rs` | `declaration_kind` で `Local` と同じ「値」に分類 |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 本体の式に現れない値として、既存の「不正な束縛」の腕に加えた（3 箇所） |
| `crates/benitoite/src/ir/desugar/effects.rs` | 標準の構成子でない束縛の誤りの腕に加えた |
| `crates/benitoite/src/typeck/decls.rs` | 型の名前でない束縛の `unit()` の腕に加えた |
| `crates/benitoite/src/typeck/generate.rs` | 既存の値の名前の腕に加えた |
| `crates/benitoite/src/typeck/interval/flow.rs` | 区間解析の対象外の腕に加えた |
| `crates/benitoite/src/typeck/interval/identity.rs` | `Unmapped` の腕に加えた |
| `crates/benitoite/src/typeck/scope/lower.rs` | `Argument::Other` の腕に加えた |
| `crates/benitoite/examples/derive_inventory/mod.rs` | 宣言の一覧から除く条件と、`"refinementBinder"` の分類を足した |
| `crates/benitoite/examples/derive_inventory/schema.rs` | 型の表に載せない `continue` の腕に加えた |
| `crates/benitoite/tests/desugar_export/exchange.rs`・`interval.rs` | 検査済みの式に現れない値の `unreachable!`・`panic!` の腕に加えた |

`derive_inventory` は束縛を JSON に書き出す道具であり、`RefinementBinder` は宣言ではないので一覧から除いた。除かないと道具の出力に新しい項目が増え、管理領域の照合を変えてしまう。

## 2. 名前を引く順の実装

### 2.1 篩の型式

`walk::ty_in_list` の `TypeExpr::Refined` の腕で、次の順に処理する。

1. 基の型を、同じ並びの位置として辿る（`in_list` を渡す）。
2. 篩の束縛名が同じ関数の引数の名前と同じでないか検査する（R1。2.3）。
3. 束縛名の束縛を `BindingKind::RefinementBinder` として作り、その篩だけの段に置く。
4. 述語を通常の式として辿り、段を降ろす。

束縛名の段は述語の中だけに積むので、基の型からは見えない。入れ子の篩は内側の段が先に引かれ、外側の束縛名はその下に見える。束縛の宣言のノードは、その篩の型式のノード（`RefinedType.id`）にした。型検査がこの束縛を de Bruijn の番号へ写すとき、篩の型式のノードから引けるようにするためである。

### 2.2 値の名前の引き方

関数とラムダの署名、およびファイル単位の `uses` を解いている間だけ `Ctx::refinements` を真にし、型を辿る前に宣言順の引数の束縛を作って、`Ctx::type_names` に引数の一覧と「今どの引数の型を解いているか」を置く。段の積み重ねには引数の束縛を一つ置き、篩の束縛名の段をその上に積む。したがって小文字の名前は、内側から外側への篩の束縛名、引数、同じモジュールのトップレベルの定数・関数の順に引かれる（`lookup::raw_name` の小文字の腕）。本体の中の注釈（`bind` の型と builder の注釈）は署名ではないので、`refinements` を偽のままにして断りを保つ。

- **引数の型の中**では `current` をその引数の位置にし、全ての引数を見せる。名前が後ろの引数（または自分自身）の束縛に解けたら、その場で DET-L06 の誤りを報告する。前の引数に解けたら何もしない。
- **結果型と `uses` の中**では `current` を `None` にし、全ての引数をそのまま引ける。
- **定数・関数**は、篩の束縛名にも引数にも解けないとき、`raw_name` の既存の経路で引く。

後の引数を「見せてから拒む」のは、後ろの引数の名前を書いた利用者に「見つからない名前」ではなく DET-L06 の符号を示すためである。解けた参照は参照の表に載せたうえで誤りにするので、名前を捨てて受理する形にはしていない。

引数の型の中の値の参照は、`lookup::record_ref` が参照を記録する直前に `check_later_parameter` で調べる。引数の束縛の番号と `type_names.params` の位置を照合するので、篩の束縛名・定数・関数への参照では発火しない。

### 2.3 R1

`walk::refinement_binder` が、篩の束縛名をその関数の引数の名前（`type_names.params`）と照合し、同じなら E0469 を報告する。引数は、宣言した関数・メソッド・操作・実装の関数・ラムダの引数である。入れ子の関数型の契約名は、型の式の中の値の束縛ではないので照合しない（その名前は型の契約の表示にだけ使われ、述語から値として引けない）。

## 3. 割り当てた符号と理由

`diag/codes.rs` の名前の章（E04xx）の空き番号のうち、最も小さい二つを割り当てた。行の追加だけを行い、ほかの符号の行は変えていない。

| 符号 | 文言 | 理由 |
|---|---|---|
| E0469 | the refinement binder `{name}` has the same name as a parameter | R1。束縛名と引数名が同じなら、述語の中のその名前が引数でなく束縛名を指す。新しい拒否であり、名前の章の符号が要る |
| E0470 | the type of a parameter cannot refer to `{name}` here | DET-L06。引数の型は前の引数だけを参照でき、後ろの引数と自分自身は参照できない。同じく名前の解決の誤りである |

どちらも主な位置のラベルと、引数の宣言の位置を示す補助のラベル `declared` を持つ。文言は既存の書き方に揃えた最小のものであり、R60 で見直す。E0469・E0470 は空いていた（E0469 は E0468 の次、E0470 はその次）。

## 4. 外した断りと残した断り

| 位置 | この単位の扱い | 根拠 |
|---|---|---|
| 関数・メソッド・操作・実装の関数の引数の型 | **断りを外した**。基と述語を辿り、前の引数だけを値として引く | 依頼の「関数の引数」 |
| 関数・メソッド・操作・実装の関数の結果型 | **断りを外した**。全ての引数を値として引く | 依頼の「結果型」 |
| `uses` とその中の型引数 | **断りを外した**。全ての引数を値として引く | 依頼の「`uses` の中では全ての引数」 |
| ファイル単位の `uses` とその型引数 | **断りを外した**。引数は無く、定数・関数だけを引く | 関数の署名の `uses` と同じ位置の型の式だから |
| ラムダの引数の型・結果型・`uses` | **断りを外した**（関数と同じ規則） | 関数と同じ値の束縛を持つため。依頼の列挙には無いので 9 節に書く |
| 型の別名の右辺 | **残した**（処理系の不具合の報告） | 値引数の展開と合わせて次の単位で扱う |
| record の欄の型 | **残した**（同上） | 前の欄の名前を引く規則と合わせて次の単位で扱う |
| data の構成子の欄の型 | **残した**（同上） | 同上（record と同じ段で扱う） |
| 定数の型 | **残した**（同上） | 依頼の列挙に無く、値の名前を引く文脈を持たないため |
| `implement` の対象の型 | **残した**（同上） | 同上 |
| 本体の中の注釈（`bind` の型・builder の注釈）とその入れ子 | **残した**（同上） | 関数の署名ではなく、値の名前を引く文脈を作らないため |
| 別名の値引数の宣言・型の値引数の適用 | **残した**（別の既存の断り） | 次の単位で扱う |

「残した」位置では、篩に出会うと基も述語も解かずに、従来どおりの処理系の不具合の報告（`refined type reached name resolution`）を返す。述語を落として基だけを受理する形にはしていない。名前解決を通った関数の篩は、型検査がまだ篩を断るので、その段で `refined type reached type checking` の処理系の不具合の報告になる。これは依頼のとおり正しい。

## 5. Lean と照らした点

読んだのは `formal/Benitoite/Release/Refinement/Surface/` の `Syntax.lean`・`Basic.lean`・`Check.lean`・`CheckFormation.lean`・`CheckFormationBase.lean` と、`formal/Benitoite/Release/Refinement/Types.lean` である（ビルドはしていない）。

- `Types.lean` の `Tel.param (name) (argument) (rest)` は、`rest` の中で番号 0 がその引数である。`Surface/Syntax.lean` の `FunDecl` の注記も「最後の引数が番号 0」とする。引数の型が前の引数だけを見ることは、`CheckFormation.lean` の `declaredTel` が `.param _ a t` を `declaredTy ... a` の後で `Γ.extend a` を渡して `t` を調べる形に対応する。結果型は `.done r e` が全ての引数を足した `Γ` で調べられる。実装の「前の引数だけ」「結果型と `uses` は全て」はこれと同じ向きである。
- `CheckFormationBase.lean` の `wfTy` は `.refined a p` に `p.WF (nv + 1)` を要求する。束縛名が値の変数を一つ増やし、その述語の中だけで見えることに対応する。実装では篩の段を述語の間だけ積み、基の型では積まない。
- `CheckFormation.lean` の `declaredPred` は `.refined a p` で `(some a)` を述語の宣言自身として渡す。述語の中の束縛名がその基の型の値として引けることに対応する。実装でも束縛名を `RefinementBinder` の値として述語から引ける。
- Lean の `Ty.refined` は束縛名を持たず、述語の中の値の変数は de Bruijn の番号で表す。R1 はソースの名前の規則であり、Lean の型の表現には対応する条件が無い。実装でも `RefinementBinder` の束縛は名前解決の表だけに置き、型の表現には持ち込まない。
- `NamesWF` は引数の名前の重複を禁じる。これは既存の `parameters` と E0310 が担っており、R1 とは別の条件である。両方を一つの符号にまとめていない。

Lean と食い違う点は見つからなかった。実装を止める必要は無かった。

## 6. ゴールデンの作り方

`crates/benitoite/testdata/names/` に拒否の 2 ケースを置いた。ファイル名は依頼のとおり `refinement-r1-…`・`refinement-det-l06-…` とした。

| ファイル | 内容 |
|---|---|
| `refinement-r1-binder-reuses-parameter.bnt` | `function f(x: Integer{x \| 0 < x}) -> Integer`。束縛名が引数名と同じ |
| `refinement-det-l06-later-parameter.bnt` | `function f(n: Integer{k \| k <= m}, m: Integer) -> Integer`。前の引数の型が後の引数 `m` を参照する |

どちらも `.mode` は `check`、`.exit` は `2`、`.diag.json` は 1 件の診断である。期待のファイルは、ケースを置いた後に `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=<ファイル名>` を付けて `cargo test -p benitoite --test golden` を実行して作り、その後に `.diag.json` を読んで、符号・主な位置・補助の位置・文言が意図どおりであることを確かめた。R1 は束縛名 `x` と引数 `x`、DET-L06 は参照 `m` と引数 `m` を指し、どちらも 1 件だけである。

**受理の対照のゴールデンは置いていない。** ゴールデンの方式は `check`・`run`・`fmt`・`fmt-check`・`test` だけで、名前解決だけで止める方式が無い。`check` は型検査まで進み、型検査がまだ篩を断るので受理にならない。`fmt-check` は名前解決を通らない。そこで、依頼の「無ければ」のとおり、受理の対照は単体テスト（`resolve::tests::…` の 3 件のうち R1 と DET-L06 の受理の側、および `result_type_sees_all_parameters`）に置き、ゴールデンは拒否の例だけにした。依頼の「構文解析と名前解決だけを確かめるテストを単体テストに置く」に対応する。

## 7. 途中の検査

すべて作業ディレクトリの根で実行した。作業末の `scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（19.24 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::refinement_binder_rejects_same_parameter_name` | 0 | `test result: ok. 1 passed; 0 failed`（0.04 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::later_parameter_reference_is_rejected` | 0 | `test result: ok. 1 passed; 0 failed`（0.04 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::result_type_sees_all_parameters` | 0 | `test result: ok. 1 passed; 0 failed`（0.02 秒） |
| `cargo test -p benitoite --lib resolve::` | 0 | `45 passed; 0 failed; 0 ignored`（1.25 秒） |
| `cargo test -p benitoite --lib syntax::` | 0 | `137 passed; 0 failed; 0 ignored`（2.99 秒） |
| `cargo test -p benitoite --test golden` | 0 | `2 passed; 0 failed`（58.23 秒。全ケース） |
| `cargo test -p benitoite --test spec_examples` | 0 | `7 passed; 0 failed`（3.73 秒） |
| `cargo run -p benitoite --example gen_skill` | 0 | 生成物を書き出した。`git status --short crates/benitoite/skill` は `M crates/benitoite/skill/references/diagnostics.md` の 1 行だけ（18 行の追加） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（14.81 秒） |
| `cargo fmt --all -- --check` | 0 | 差なし（先に `cargo fmt --all` を実行） |
| `git diff <B_WORK> -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（`grep` が一致なしで終了 1） |
| （確かめ）`cargo run -q -p benitoite -- check <一時ファイル>` | 3 | `refined type reached type checking`（名前解決を通った後、型検査が篩を断る） |

`<一時ファイル>` は受理の例を書いたリポジトリの外の一時ファイルであり、リポジトリには残していない。

## 8. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 8.1 `refinement_binder_rejects_same_parameter_name`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。R1。篩の束縛名が同じ関数の引数の名前と同じなら E0469 になり、束縛名を別の名前にした形は名前解決を通る。診断の主な位置は束縛名、補助の位置は引数の宣言である。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。R1 の検査を落とす、引数の一覧を型の解決の前に作らない、束縛名の比較を前の引数だけに限る、束縛名を引数と同じ名前にした形を受理する、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。篩を含む名前解決の単体テストが無く、構文のゴールデンは `fmt-check` で名前解決を通らない。引数名の重複（E0310）のテストはあるが、束縛名との同名を見ない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `resolve` と本物の読み込み・構文解析だけを使う。

### 8.2 `later_parameter_reference_is_rejected`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。DET-L06。引数の型が後の引数を参照すると E0470 になり、前の引数を参照する形は通る。診断の主な位置は参照、補助の位置は引数の宣言である。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。後の引数を最初から見せずに「見つからない名前」にする、検査の向きを逆にして前の引数を拒む、自分自身の参照を受理する、検査を本体の式にも当てる、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。引数の型がほかの引数を値として参照する形のテストが無い。型パラメータの番号のテストは値の引数の参照を見ない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。8.1 と同じ入口だけを使う。

### 8.3 `result_type_sees_all_parameters`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。結果型の篩が全ての引数を参照でき、その参照が引数の `Local(Param)` の束縛に解けること。束縛名 `r` は `RefinementBinder` になり、引数の束縛とは別であること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。結果型を引数の束縛より前に解く、結果型でも「今の引数」の制限を掛ける、束縛名の段を積み忘れる、束縛名を引数の束縛に混ぜる、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。結果型の篩を持つ関数の名前解決のテストが無い。引数の束縛の番号を見るテストは本体の中だけを見る。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。8.1 と同じ入口だけを使う。

### 8.4 拒否のゴールデン（2 件）

| ファイル | Q1 守るもの | Q2 現実的な退行 |
|---|---|---|
| `refinement-r1-binder-reuses-parameter.bnt` | CLI の `check` が E0469 を 1 件出して終了 2 になる。束縛名と引数の位置が診断 JSON に出る | 符号・位置・終了状態のいずれかが変わる。別の診断が先に出て隠れる |
| `refinement-det-l06-later-parameter.bnt` | CLI の `check` が E0470 を 1 件出して終了 2 になる。参照と引数の位置が診断 JSON に出る | 符号・位置・終了状態のいずれかが変わる。前の引数の参照まで拒む |

3. 既存のテストがその失敗を捕まえないのはなぜか。単体テストは `ResolveOutput` の診断を見るが、CLI の終了状態・診断 JSON・位置の表示は見ない。`testdata/names/` に篩を含むケースが無かった。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。既存の `check` の方式と `BENITOITE_BLESS`（テストの実行器だけが読む）をそのまま使う。

## 9. 計画からのずれと申し送り

- **`BindingKind` の追加に伴う腕を、単位の行の外の 12 ファイルに足した。** 1.1 の表のとおりで、構成子を分類する腕だけであり、処理の意味は変えていない。触るファイルを 5 ファイルに限る指示と合わないので、ここに記録する。腕を足さないと `cargo build -p benitoite --all-targets` が通らない。
- **ラムダの引数の型・結果型・`uses` も関数と同じ規則で辿るようにした。** 依頼は「関数の引数と結果型」を挙げる。ラムダを対象外にすると、ラムダの型の篩は処理系の不具合の報告になり、DET-L06 の符号にならない。受理の対照はゴールデンにできず、単体テストでもラムダは確かめていない。ラムダをこの単位の対象に含めるかは取りまとめが決める。
- **定数の型と `implement` の対象の型は、断りを残した。** 依頼が残すと列挙したのは別名の右辺・record の欄・data の構成子の欄である。この二つは列挙に無いが、関数の署名ではないので、値の名前を引く文脈を作らずに従来の断りを保った。受理したい場合は次の単位で、値引数・前の欄と同じ規則を当てる。
- **R1 は宣言した関数とラムダの引数だけを照合する。** 入れ子の関数型の契約名は型の式の中の値の束縛ではないため照合しない。Lean の `Ty.refined` も束縛名を持たない。この範囲でよいかはレビューで確かめてほしい。
- **後の引数を見せてから拒む。** 仕様の「前の引数だけを解く」を、解決の順序ではなく DET-L06 の誤りとして表している。前の引数と同じ名前のトップレベルの定数がある場合、その名前は引数に解けて誤りになる。名前を捨てて定数へ落とすより、引数の参照として報告する方が取り違えを防ぐと判断した。
- **受理のゴールデンは無い。** 6 節の理由のとおり、名前解決だけで止める方式が無い。R10a.14 以降で名前解決の段だけを通す入口を足すか、型検査が篩を受理する段（群 D・E）で `check` の受理のゴールデンを足すかを取りまとめが決める。
- **期待のファイルは `BENITOITE_BLESS` で作り、読んで確かめた。** 出力を写すだけで済ませていない。診断は 1 件ずつで、符号・主な位置・補助の位置・文言が 3 節の決定と一致することを確かめた。
- **`resolve/scope.rs` と `resolve/text.rs` は変えていない。** 単位の行には挙がっているが、範囲の名前空間（R10a.15）と `text` の定数はこの単位で要らなかった。
- **型検査の篩の断りは残っている。** 名前解決を通った関数の篩は、型検査で `refined type reached type checking` の処理系の不具合になる（7 節の確かめ）。依頼のとおりであり、群 D・E で外す。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 96ed3a9324d9e5bcf8b7484e13b53a7d5aac1074 --test golden --test spec_examples --test desugar_export`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed）。lib 1,423 件成功・22 件 ignored。統合テストは 49・2・7 件成功 |
| 外側の時間・最大常駐量 | 186.45 秒・2,585,526,272 バイト |
| ヒープの検査 | 対象外。名前解決と束縛の種類の腕だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検: `BindingKind::RefinementBinder` の腕は、型検査・脱糖・区間解析の既存の「その位置に来ない束縛の種類」の腕の並びに足したもので、篩の束縛名を普通の値として黙って受ける経路は無い。
