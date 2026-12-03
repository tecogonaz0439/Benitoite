# RV-R10a-plan: R10a の詳細の下書きの独立レビュー

2026-11-09。レビュー担当 Claude（Opus 5.5）。基準 `75bae762c2af183357b9fb5da6429120068c0338`（ブランチ `m014/r10a-plan`）の作業木にある未コミットの下書き `r10a/` の 5 つのファイル（detail.md・signatures.md・u07.md・doc-default.md・results.md）を読んだ。ファイルは直していない。ビルド（`cargo`・`lake`）は行っておらず、確かめたのはソースと Lean を読み、`grep` で数えた範囲である。各所見には、「読めば確定」（文書の食い違い・誤った前提・件数の誤り）か「実行しないと分からない」かを書いた。

## 重大

### 重1: J-R10a-2 の前提が Lean の現状と食い違う（範囲変数を別名へ渡す展開は Lean で示してある）

- 箇所: detail.md 第7節 J-R10a-2、第5.1節「別名の展開の順と範囲」の行、第7節「無いもの」。signatures.md 第8節「別名の範囲の実引数」の行（確度「確かめた（Lean の範囲）」）。
- 問題点（読めば確定）: 下書きは `Surface/Aliases.lean` の冒頭の注記「範囲の引数は閉じた範囲に限る」だけを根拠に、「関数の範囲パラメータを別名へ渡す形は Lean の展開の健全性の外」とし、案 A（処理系も断る）を推している。しかし `formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean`（冒頭「範囲変数を実引数とする別名の展開。別名の範囲パラメータは、呼出し元の範囲文脈の変数又は閉じた範囲で具体化する」）に、`AliasDecl.expandOpen`（`(a.body.subst ts []).mapRanges (aliasRangeEnv xs)` の後に値引数の置換）、実引数の条件 `RangeArguments`（`RangeIx.rvar i` は呼出し元の範囲文脈の種類が一致すること）、定理 `AliasDecl.expandOpen_annotation`（`sorry` なし）、適用例 `pathAlias_expandOpen_annotation` と `example : pathAlias.expandOpen [] [] [.rvar 0] = .scoped "Scope.PathIn" .path (.rvar 0)` がある。このファイルは `Surface/OpenBody.lean` と `Surface/Examples.lean` が import している。u02/decisions.md の R5 も「L70 の別名の展開に範囲の置換を足す」と決めており、それが実装された形である。
- 影響: 誤った前提で設計者に「書ける形を狭める決定」を問うことになる。案 A を採れば、Lean が示した受理を処理系が断る差が残り、R5 の決定の実用の範囲（`function f[range R: path](p: MyPath[R])`）を正当な理由なく削る。
- 修正案: J-R10a-2 を分岐する判断から外す。R10a.16 の手順を「Lean の `AliasDecl.expandOpen` の順（型引数の置換、範囲の写像 `aliasRangeEnv`、値引数の置換）。範囲の実引数は閉じた範囲か、呼出し元の宣言した同じ種類の範囲パラメータ（`RangeArguments`）」に改め、単体テストに `pathAlias` の例（`MyPath[R]` が `Scope.PathIn[R]` へ展開される）を足す。第5.1節・signatures.md 第8節・R10a.22 の対応表の Lean の名前に `expandOpen`・`expandOpen_annotation`・`RangeArguments` を加え、第7節「無いもの」の「Lean との食い違いは二つ」を一つ（J-R10a-3）に直す。Aliases.lean の冒頭の注記が RangeAliases.lean を指していないことは、Lean 側の注記の不足として取りまとめへ申し送る（形式化の変更ではない）。

## 中

### 中1: `Ty::Rigid {` の件数 105 箇所・30 ファイルは `ITy::Rigid {` を含む

- 箇所: detail.md 第1.2節に続く R10a.02 の手順と完了条件、第5.1節「篩の持ち方」の行。signatures.md 第2節の末尾（`typeck` 16・`ir` 7 などの内訳）。
- 問題点（読めば確定）: `grep -rnF 'Ty::Rigid {'` は部分文字列として `ITy::Rigid {` にも一致する。数え直すと、105 箇所・30 ファイルは正しいが、`ITy` を除いた `Ty::Rigid {`（正規表現 `(^|[^I])Ty::Rigid \{`）は 61 箇所・23 ファイルである。R10a.02 の完了条件「表の行数が `grep -rnF 'Ty::Rigid {' src` の行数と一致する」に従うと、`ITy` の箇所が `Ty::Refined` の振り分けの表に混ざり、R10a.03 が `ITy` の `match` に `Ty::Refined` の腕を足そうとしてコンパイルの誤りになるか、R10a.04 と作業が重なる。
- 修正案: R10a.02 の表を `Ty`（61 箇所）と `ITy`（`ITy::Rigid` 49 箇所・10 ファイル）の二つに分け、完了条件の grep を `grep -rnE '(^|[^I])Ty::Rigid \{' src` と `grep -rnF 'ITy::Rigid' src` にする。signatures.md 第2節の内訳を数え直す。

### 中2: `TypeckOutput` に置く義務が推論の型 `ITy` を持つ

- 箇所: signatures.md 第5節 `RefineObligation`（`from: ITy`・`to: ITy`）、`ValueCtxEntry`（`ty: ITy`）、`RefineOutcome`（`obligation: RefineObligation`・`ctx: Vec<ValueCtx>`）と `TypeckOutput.refine_obligations`。
- 問題点（読めば確定）: `typeck/mod.rs` の `TypeckOutput` の文書コメントは「表に書く型は型変数を含まない」と定めており、既存の欄は全て確定した `Ty` を持つ（`expr_types: NodeMap<Ty>` など）。義務を `ITy` のまま出力へ置くと、この不変条件に反し、R20・R10b が型変数の解（推論の表）を出力の外から引く必要が生じる。R10b・R20 が読む形を先に固定するという R10a の目的に照らすと、ここが最も後で作り直しにくい形である。なお `Reason` が推論の中の型を含むかは確かめていない。
- 修正案: 推論の中の `RefineObligation`（`ITy`）と、出力の `RefineOutcome`（確定した `Ty` の `from`・`to`、確定した型を持つ文脈の節、理由の位置）を別の型にし、R10a.20 で確定（zonk）してから出力へ写すと signatures.md に書く。`Reason` を出力へ写すなら、型変数を含まないことを R10a.04 で確かめる。

### 中3: 既存の範囲の署名 `RangeSignature` と、範囲変数を標準署名の内部に限る不変条件を棚卸ししていない

- 箇所: detail.md 第1.2節「範囲の添字」の行、signatures.md 第4節 `Scheme.range_params`、R10a.05・R10a.19。
- 問題点（読めば確定）: 処理系には既に、標準署名の範囲変数の個数と種類を持つ `types::signature::RangeSignature`（`kinds: Vec<Kind>`・`admission`・`shape`）と `TypeckOutput.range_signatures: BindingMap<RangeSignature>`、組み込みの頭ごとの具体化の結果 `TypeckOutput.call_ranges` がある。また `types/builtin.rs` の `RangeIndex` の文書コメント「範囲の変数は標準署名の内部だけで使う」、`Ty` の文書コメント「確定したプログラムの添字に範囲変数は置かない」、`RangeIndex::vars_in` の「確定したプログラムには個数 0 を用いる」という不変条件がある。下書きはこれらに触れずに `Scheme.range_params`（種類を重ねて持つ）を足すので、範囲の種類の表が二つになり、利用者の範囲パラメータを持つスキームが `vars_in(0)` の検査に掛かる経路が未整理のまま残る。
- 修正案: 第1.2節に `RangeSignature`・`range_signatures`・`call_ranges`・`vars_in(0)` を呼ぶ箇所を加え、利用者の範囲パラメータを (a) `RangeSignature.kinds` に載せる、(b) `Scheme.range_params` に載せて標準も移す、のどちらにするかを signatures.md で一つに決める（推すなら (a) は既存の具体化の経路を使える）。上の三つの文書コメントと 02-05「型とエフェクトの表現」の該当の記述を変える箇所として R10a.05 の触るファイルに挙げる。

### 中4: signatures.md が参照する単位の番号が detail.md の単位と合わない。未確定の点の数も三通りある

- 箇所: signatures.md 第1節末（「R10a.02 で Lean の `Ty.shiftV` と照らす」）、第2節（番号の付け方「R10a.02」、腕の表「R10a.04 の最初の 30 分」）、第4節（「R10a.06 で標準の署名の範囲の変数」）、第5節（「R10a.09 で数える」「R10a.10。R10b の同時代入」）、第6節（「R10a.07 で修正案の診断」）、第7節（「R10a.08 で `resolve/walk.rs`」「R10a.12 で確かめる」（IR の扱い））、第9節（「R10a.13 で `ir/check.rs`」）。detail.md 第4節群 A の完了条件「5 点」、第4.1節「未確定 6 点」、signatures.md 第10節「10 点」。
- 問題点（読めば確定）: detail.md 第4節では、shift の署名は R10a.01、腕の表は R10a.02、`range_params` は R10a.05、`[R: path]` の修正案は R10a.08、名前解決は R10a.10、依存する引数は R10a.19、生成判定関数の IR と `ir/check.rs` は R10a.21 である。実装担当は「本書の当該の単位の節と signatures.md の指定の節」だけを読むので、別の単位の作業を自分の受け持ちと読むおそれがある。
- 修正案: signatures.md の単位の番号を detail.md 第4節に揃え、未確定の点の数を一つ（10 点のうち群 A で確かめるものを名指し）にする。

### 中5: 完了条件の `cargo test` の絞り込みは、0 件でも成功する

- 箇所: detail.md 第4節の各単位の完了条件（例: R10a.15・.16・.17 の `cargo test -p benitoite --lib typeck::decls`、R10a.20 の対象の指定なし）。
- 問題点（読めば確定）: `cargo test` の名前の絞り込みは、一致するテストが 0 件でも終了 0 になる。`src/typeck/decls.rs`・`src/typeck/solve.rs`・`src/typeck/calls.rs` には今 `mod tests` が無く、`typeck` の単体テストは `typeck/tests.rs`・`typeck/tests/` の下（パスは `typeck::tests::…`）にある。担当がテストを既存の `typeck::tests` に置けば、`typeck::decls` の絞り込みは 0 件で「通る」。「…を含む」はテストの名前を読む人が確かめる条件であり、機械では確かめられない。
- 修正案: 単位ごとにテストを置くモジュールのパスを指定し（新しく `#[cfg(test)] mod tests` を置くか、既存の `typeck::tests` の子に置くか）、完了条件を「`cargo test -p benitoite --lib -- --exact <パス>::<名前>` を名前ごとに実行し、それぞれの出力に `1 passed` がある」か「`cargo test -p benitoite --lib -- --list` の出力に指定の名前が全てある」の形にする。

### 中6: 依存する関数型の番号の付け方が、引数の型が篩でない位置と篩の入れ子で誤る

- 箇所: signatures.md 第2節「番号の付け方」（「関数型の引数 i の型の中で、番号 `1..=i` は前の引数（直前が 1。0 は篩の値）」）。
- 問題点（読めば確定）: Lean の `Tel.param (name) (argument) (rest)`（`Types.lean`）では、引数の型の中の番号は束縛の深さに相対であり、篩の外では番号 0 が直前の引数、`Integer{x | …}` の中では 0 が篩の値で 1 が直前の引数、`List[Integer{x | x <= n}]` のように入れ子の篩の中では入れ子の深さだけずれる。下書きの規則は、引数の型の一番外側が篩である場合だけに当たる。値引数を持つ別名を引数の型に書いた形（`p: Bounded(n)` の値引数 `n` は篩の外にある）では、下書きの規則に従うと一つずれる。R10b・R20・R50 が読む形なので、群 A で直すと波及が小さい。
- 修正案: 規則を「番号は型の中の値の束縛の深さに相対の de Bruijn 番号。引数 i の型の外側には前の引数が直前を 0 として並び、篩の束縛を一つ越えるごとに 1 ずれる」と書き、R10a.15 の単体テストに、篩でない位置（別名の値引数）と入れ子の篩の位置の二つを足す。

### 中7: J-R10a-1 の案 A と「受理の対照」の関係が書かれていない

- 箇所: detail.md 第2.3節 O167・O170 の行（拒否の例と受理の対照のゴールデンテスト）、第7節 J-R10a-1、R10a.21（篩の外で `Shape.isCircle(v)` を呼ぶ eval のゴールデンテスト）。
- 問題点（読めば確定）: 案 A では、`Refine` の義務が一つでも残る定義を新しい符号で断る。篩の付いた注釈へ値を渡す受理の対照（S7 の値引数の適用、R10 の欄の参照など）の多くは義務を作るので、R10a の間は J-R10a-1 の符号で断られる。下書きは R10a の「受理」が何を指すか（全ての診断が無いことか、J-R10a-1 の符号以外の診断が無いことか）を定めていないので、担当が対照の例を作れずに止まるか、期待を J-R10a-1 の拒否で書いて対照の意味が失われる。また、仮の符号を R10b で消すことの確かめが R10b の完了条件に無い。
- 修正案: 第6.5節に「R10a の受理の対照は、義務を作らない形（篩を持つ引数を受けるだけの定義、`forget` の向きの Flow、生成判定関数を篩の外で呼ぶ形）で書く。義務を作る形の対照は、J-R10a-1 の符号だけが出ることを期待とし、R10b で受理へ書き換える一覧を `r10a/<作業ID>/results.md` に残す」と書く。J-R10a-1 の案 A に「R10b の完了条件に、仮の符号が `diag/codes.rs` と testdata から消えていること（grep で 0 件）を加える」と添える。

### 中8: `Ty` の構造の等号・`Hash`・`Ord` と D07 の等号の差を棚卸ししていない

- 箇所: detail.md 第1.2節、R10a.02・.03・.20・.21、signatures.md 第2節。
- 問題点（読めば確定の部分）: `Ty` は `PartialEq, Eq, Hash, PartialOrd, Ord` を導出しており、R10a.02 の表は `match` の箇所だけを数える。下書きは D07 の等号（`norm` の後の比較）を solve.rs と ir/check.rs の二か所にだけ入れるので、`Integer{x | true}` と `Integer`、入れ子の篩と平坦化した篩が、他の `==`・表の鍵・集合では別の型として扱われる。どの箇所が `Ty` の `==` や鍵を使うかは数えていない（実行しないと分からない部分: その差が観測できる誤りになるか）。
- 修正案: 推すのは、`Ty::Refined` を正規化する構築の関数（例: `Ty::refined(base, binder, pred)`）だけで作ると決め、`RefinedTy` を直接組み立てる箇所を `grep` で 0 件にする完了条件を R10a.03 に置くことである。これで構造の等号が D07 の等号と一致し、`==` の箇所を棚卸ししなくて済む。採らないなら、R10a.02 に `Ty` の `==`・`BTreeMap`/`HashMap` の鍵の箇所の棚卸しを加える。

### 中9: 見込みの改めた案が、本文の「枠は今は改めない」と食い違い、根拠が台帳から出ていない

- 箇所: detail.md 第8.1節（「枠は今は改めず、群 A の実績で更新する」）と第8.3節の表（R10a を 40 から 32 へ、R50 を 23 から 40 へ、R60 を 24 から 30 へ）。第4節の単位の見込み。
- 問題点（読めば確定）: 第8.1節は枠を改めないと書きながら、第8.3節は R10a の中心を 8 下げている。根拠は単位の積上げだけで、新しい担当（DeepSeek V4.1 Flash）の Rust の実績は無く、第8.1節の表では L70 が見込みの中心の約 1.5 倍であった。R50 の +17 と R60 の +6 は台帳（effort-ledger.md）の数値から導いておらず、比も示していない。また、依頼は 30〜60 分の起動単位を求めたが、22 単位のうち 16 単位の見込みが 60〜90 分である。
- 修正案: R10a は plan の中心 40 を保ち、群 A の実績（第8.2節の手順）で改める。R50・R60 の増額は、根拠の数（F-REG の 7.5 時間のうち R50 の能動時間に当たる分、義務 #18〜#31 の行ごとの見込み）を示した別の案として設計者へ出す。60〜90 分の単位は、ビルドが通る区切りで二つに分けるか、分けない理由（触るファイルが一つで分けると中間の状態がコンパイルできない、など）を単位ごとに書く。

## 軽

### 軽1: test-audit の作成時の関門の四つ目の問いの要約が違う

- 箇所: detail.md 第4節の共通の指示、第6.5節。
- 問題点（読めば確定）: `.claude/skills/test-audit/SKILL.md` の四つ目の問いは「本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか」であり、下書きの「実装の詳細に結び付かないこと」とは違う（後者は関門の後の「価値の低いテストの型」の確認に当たる）。また、各単位がテストの名前を 3〜5 個固定しているので、問い 3（一つの契約には主のテストを一つ、似たテストは表の形の行に）と衝突しうる。
- 修正案: 四つの問いを SKILL.md の文のまま写す。完了条件の名前は「表の形のテストの行の名前でもよい」と書く。

### 軽2: 共通の指示に「実装の規約」の要点を名指していない

- 箇所: detail.md 第4節の共通の指示。
- 問題点: 依頼の要点は、panic を使わない、`unwrap`・`expect`・添字の禁止、`as` の変換、再帰の深さ、文言を `diag::codes` と各モジュールの `text` へ、コメントの書き方、を依頼に入れることを求めている。下書きは「AGENTS.md（特に「実装の規約」「テストの運用」）を読む」とだけ書く。初めて Rust のビルドを伴う作業を任せる担当には、読む節の指定だけでは抜けやすい。
- 修正案: 共通の指示に上の六つを一行ずつ写し、u07.md 第7節の新しい `as` の grep と、`unwrap`・`expect` の追加の grep を各単位の完了条件へ加える。

### 軽3: 触るファイルの一覧に漏れの疑い

- 箇所: R10a.11（範囲の角括弧の構文は `src/syntax/parser/scope.rs` にある可能性）、R10a.12（新しい診断の文言の `src/resolve/text.rs` が無い）、R10a.17（`src/typeck/records.rs` が record の型付けを持つ可能性）、R10a.11 の範囲の型の検査（`src/typeck/scope/`）。
- 問題点（中身は確かめていない）: ファイルの存在だけを確かめた。共通の指示は「直す必要が生じたら直さずに報告」なので、漏れは止まって再開する回数を増やす。
- 修正案: 起動の前に取りまとめが各ファイルの関数を読み、要るものを触るファイルへ足す。

### 軽4: 述語の `and`・`or` の長い連なりを再帰で辿る

- 箇所: R10a.01 の手順（`shift`・`bind`・`check_sorts` を再帰で書く）。
- 問題点: AGENTS.md「再帰の深さ」は、AST から作る中間表現の再帰を許す一方、長さで積み重なるもの（文の並び、`Let` の連なり）はループで下りると定める。`a and b and c …` の連なりは長さで積み重なる形である。構文解析器の既存の入れ子の上限がこの連なりを数えるかは確かめていない（実行しないと分からない）。
- 修正案: R10a.01 に「`And`・`Or` の同じ演算子の連なりはループで下りる」と書くか、R10a.09 の `refinement-predicate` の測定の結果で再帰のままでよいかを決めると書く。

### 軽5: `Pred::Member` の範囲と、公開の射影の経路

- 箇所: signatures.md 第1節 `Pred::Member`（確度「確かめた」）、detail.md 第2.1節 #13（R11）。
- 問題点（読めば確定）: Lean の `Pred.member` の範囲は `RangeExpr`（`absolute`・`based`・`secrets`）である。R10a は J70-10 で相対形を断るので閉じた範囲で足りるが、R30 で基準付きの範囲が要るなら構成子の欄が変わる。`TargetValue` と同じく「R30 で見直す」と書くのが正確である。また Lean の公開の射影は欄の経路 `Projection.route : List FieldRef` を持つので、`Term::Field` の入れ子になる。R10a.13 の「measure の入れ子の拒否（DET-L31）」がこの入れ子を断らないことを手順に書く。
- 修正案: 上の二点を signatures.md 第1節と R10a.13・.14 の手順へ書く。

### 軽6: 計画の「Rust の詳細化では別々に点検する」項目と R10a.18 の境界

- 箇所: detail.md 第2.2節（未解決の Flow を Equal へ戻す二箇所などを R10b へ）、R10a.18。
- 問題点: plan「後段を作業単位へ具体化するときの条件」は、この二箇所・Fn/Var の共有・ラムダ自己契約・try/mapError・named argument の同時代入・独立コア検査を別々に点検することを求める。R10a.18 は「`Flow` を作る全ての箇所」に `Refine` を添えるので、この二箇所と重なる。
- 修正案: 二箇所の関数の名前を R10a.18 の手順に挙げ、「R10a では変えない（`Refine` の添え方だけ）」と書く。

### 軽7: 統合テストの読者に `checked_args` が無い

- 箇所: detail.md 第6.1節。
- 問題点: plan の S-T の行は `checked_args` を名指しし、`tests/checked_args.rs` は呼び出しの引数の検査（02-05「本体の後の検査」）を確かめる。R10a.19 は `typeck/calls.rs` を変える。
- 修正案: `checked_args` を R10a.19 の `--test` に加えるか、省く理由を書く。

### 軽8: u07.md 第6節の数えた範囲が R10a の触るファイルより狭い

- 箇所: u07.md 第6節。
- 問題点（読めば確定）: 数えたのは 7 つのパスで、R10a が触る `resolve/`・`syntax/parser/items.rs`・`decls.rs`・`typeck/calls.rs`・`generate.rs`・`ir/desugar/` を含まない。`typeck`・`types`・`resolve`・`syntax`・`ir` の全体では、`as` の数値の変換が 103 行ある（コメントの行を除く粗い数）。「本番のコードには無い」は数えた 7 つのパスについてだけ言える。
- 修正案: 文を「数えた 7 つのパスの本番のコードには無い」に改める。新しく増えるものは第7節の差分の grep で捕まえるので、検査の案は変えなくてよい。

## 情報

### 情1: u07.md の三分類と依存の向き

`[features]` の 6 つと `default`、`optional = true` の依存が 0 であること、`types/mod.rs` が `crate::base` から `BindingId`・`NodeId` を引くこと（`types/refine.rs` が `base` と `types` だけで書けること）を確かめた。試していない 32 ビットの対象と処理系のコードの 32 ビットでの型検査を「未確認」にしており、三分類は正しい。「次の 7 つ」は `default` を含めた数なので、「6 つの機能と既定の集合」と書くとよい。

### 情2: doc-default.md の推す案

`compile_fail` が `runtime/heap/ctx.rs` の 11 個と `builtins/iface.rs` の 6 個だけであること、`scripts/check.sh` の分類（`runtime/heap/*` は `heap`、`runtime/*`・`vm/*` は `rust`）を確かめた。安全点を越える値の保存の変更は公開の層の型の宣言を変えないので `compile_fail` の結果を変えない、という推す案の理由はソースと合う。ただし、(2) の新しい行（iface.rs を変える作業に doc_default）は、二つの文書の食い違いを解く処置ではなく新しい規則の追加なので、設計者へは食い違いの処置と別の問いとして示すとよい。`cargo test --workspace --doc` は `compile_fail` 以外の文書テストも走らせるが、change の水準が既定の doctest を含むので、推す案の結論は変わらない。

### 情3: 抜き取りで一致を確かめた事実

`ITy::Rigid` 49 箇所・10 ファイル、`Ty::Con(` 310 箇所・54 ファイル、`Scheme {` 21 箇所・8 ファイル、`Constraint::Flow` 26 箇所・6 ファイル、`Constraint::` 193 箇所・20 ファイル、`TypeExpr::Paren` 12、`TypeParamKind::` 25 箇所・10 ファイル、`NamedType {`・`AliasDecl {`・`Attribute {` 各 2、`stages_fit_the_measured_stack_` 10 件、`stack_probe` の形 `list-type`・`function-type` と `measure <shape> <depth|max> <stage>` の書き方、`wildcard_enum_match_arm = "deny"`、`||` が `BadSymbol` であること。Lean の `Term`・`Pred`・`«Sort»`・`Measure`・`FieldRef`・`Comparison`・`FloatClass`・`FloatWidth` の構成子は signatures.md 第1節と一致し、`testerPred`・`testerDecl`・`Program.lookupFun`・`RecordDecl` の注記（直前の欄が番号 0）・`FunDecl.rangeParams`・`FunDecl.proofSteps` も下書きの記述と合う。下書きが引く Lean の名前（`termBind`・`predBind`・`Ty.shiftV`・`Ty.foldFn`・`refineNorm`・`bindParams`・`AliasDecl.expand`・`expand_annotation`・`window_expand_annotation`・`SubstEnv.valuesOnly`（`ValueSubst.lean`）・`Ty.instR`・`AliasArgs`）は、どれも定義か定理として在る。

### 情4: 文書の規約

手元の絶対パス、docs/todo へのリンク、`work/`・`private/` の参照、「費用」の語は見つからなかった（`grep`）。「生成判定関数」「値の文脈」「束縛名」は用語集に無いが、改造の他の文書（u02・l70）で使っている語であり、用語集への追加は設計書へ反映する段（D10）で行えばよい。

## 総評

**条件付き可**。型表現の骨格（`Ty::Refined`、依存する関数型を `FnTy` のまま表すこと、`Pred`・`Term` の Lean との一対一）と群の分け方は妥当である。起動の前に、重1（J-R10a-2 を外し R10a.16 を `expandOpen` に揃える）と、中1〜中7（件数・出力の型・範囲の署名・単位の番号・完了条件・番号の付け方・受理の対照）を直すことを条件とする。中8・中9 は群 A の起動までに方針を決めればよい。

| 重さ | 件数 |
|---|---:|
| 重大 | 1 |
| 中 | 9 |
| 軽 | 8 |
| 情報 | 4 |

## 処置の確認（再開1）

2026-11-09。レビュー担当 Claude（Opus 5.5）。[r10a/results.md](../r10a/results.md)「再開1」の処置の一覧と、直した detail.md・signatures.md・u07.md・doc-default.md を読み、必要な箇所を Lean と Rust のソースで確かめた。ビルドと git の操作はしていない。上の所見の本文は変えていない。

### 所見ごとの判定

| 所見 | 判定 | 確かめたこと |
|---|---|---|
| 重1 | 解決 | J-R10a-2 は「外したもの」に移った。R10a.15（`range_parameter_passes_to_alias`）・R10a.22（`expandOpen` の順、`RangeArguments`、`pathAlias` の例のテスト、種類の不一致の拒否）・R10a.31 の Lean の名前に反映されている。ただし、範囲変数を本体の中の呼び出しへ渡したときの値の表現は新しい所見の新重1 を見よ |
| 中1 | 解決 | `Ty` 61 箇所・23 ファイルと `ITy` 49 箇所・10 ファイルに分け、R10a.03 の二つの表、R10a.04・.06 の触るファイル、signatures.md 第2.2節の内訳（typeck 9 など）が数え直してある |
| 中2 | 解決 | 推論の中の `RefineObligation`（`ITy`）と出力の `RefineOutcome`・`OutCtxEntry`（`Ty`）を分け、R10a.28 で確定して型変数が残れば処理系の不具合とし、テスト `refine_outcomes_contain_no_type_variables` を置いた。`Reason` が型を持たないことの記述（`span`・`kind`・`related`・`priority`・`int_literal`）も添えてある |
| 中3 | 一部 | `RangeSignature`・`range_signatures`・`call_ranges`・`indices_valid`・`vars_in` を棚卸しし、J-R10a-5 として問いにした点は解決した。しかし推す案 A の「既存の具体化の経路と `call_ranges`、具体化の後の `vars_in(0)` を保つ」「実用への影響は無い」は成り立たない（新重1） |
| 中4 | 解決 | signatures.md の単位の番号は detail.md の再開1の番号（.01〜.31）と合う（抜き取りで第4節・第5節・第11節を照らした）。未確定の点は第11節の一つの一覧（残り 10 点、群 A で #1・#5・#12）にまとまった |
| 中5 | 一部 | `-- --exact <完全名>` と `1 passed` で確かめる形、テストの置き場所（`types::refine::tests`・`syntax::parser::types::tests`・`resolve::tests`・`typeck::tests::refinement`・`ir::desugar::tests`。`resolve/tests.rs` と `ir/desugar/tests.rs` は在る）が書かれた。ただし R10a.04・.05 は完了条件のテストを `types::refine::tests` に置くのに、触るファイルに `src/types/refine.rs` が無い（新軽1） |
| 中6 | 解決 | signatures.md 第2.1節の規則と例の表を Lean の `signatureTel`（`Tel.param` の `rest` で番号 0 が直前の引数）と照らし、表の 5 行の番号がすべて合うことを確かめた。Lean の `FunDecl.tel` は辞書の引数を値の引数の前に置く（`coreParams = dictTys ++ params`）ことは新情1 に書いた |
| 中7 | 解決 | 第6.5節に受理の対照の書き方（義務を作らない形は「診断なし」、作る形は仮の符号だけ、R10b で書き換える一覧を残す）、J-R10a-1 の案 A に R10b の完了条件（仮の符号が 0 件）が加わった |
| 中8 | 解決 | `RefinedTy` の欄を非公開にし `Ty::refined` だけで作る方針と、`grep -rn 'RefinedTy {'` が 2 行の完了条件が置かれた。欄が非公開でも子のモジュール `types::refine` のテストからは見える（Rust の可視性の規則）。正規形の範囲について新軽2 |
| 中9 | 解決 | R10a の枠は plan のまま（中心 40）、和は 444.5 のまま、R50・R60 は「未確定」になった。31 単位のうち 60 分を超えうるのは .04・.06 の二つで、理由（構成子を足すと全ての腕が揃うまでコンパイルできない）は妥当である。群 A の積上げ（5時間〜7時間15分）を単位の見込みの和と照らして合うことを確かめた |
| 軽1 | 解決 | 四つの問いが SKILL.md の文のまま写り、表の形のテストを認めた |
| 軽2 | 解決 | 共通の指示に規約の六つと、`unwrap`・`expect`・`as` の差分の grep が入った |
| 軽3 | 解決 | `syntax/parser/scope.rs`・`resolve/text.rs`・`typeck/records.rs` が触るファイルに入った。中身の要否は起動の前に取りまとめが確かめると書かれている |
| 軽4 | 解決 | 規則とテスト `long_conjunction_is_walked_without_recursion`、`refinement-predicate` の測定での確認が置かれた |
| 軽5 | 解決 | `Pred::Member` が未確定（第11節の 3）になり、`projection_route_is_not_a_nested_measure` が置かれた |
| 軽6 | 解決 | `Solver::solve` の二箇所を R10a.25 で変えないと書き、Equal に戻った後も `Refine` が残ることを書いた |
| 軽7 | 解決 | `checked_args` が第6.1節と R10a.26 に入った |
| 軽8 | 解決 | u07.md 第6節の文が「数えた 7 つのパスの本番のコードには無い」に改まり、数えていないパスと 103 行が書かれた |
| 情1・情2 | 反映済み | u07.md の「6 つの機能と既定の集合」、doc-default.md 第4節 (2) の【別の問い】 |
| 情3・情4 | 反映不要 | — |

集計: 解決 16（重1・中1・中2・中4・中6〜中9・軽1〜軽8）、一部 2（中3・中5）、未解決 0、処置で新しく生じた問題 1（新重1。中3 の処置の推す案から生じた）。

### 新しい所見

#### 新重1（重大）: J-R10a-5 の推す案 A は、範囲パラメータを持つ関数の本体の中の呼び出しを表せない（読めば確定）

- 箇所: detail.md 第7節 J-R10a-5（案 A と「実用への影響: 無い」）、signatures.md 第0節・第4節、R10a.07・.21・.27・.29・.30、第11節の 5。
- 問題点: 案 A は「呼び出しの具体化は既存の経路と `call_ranges` を使い、具体化の後の `vars_in(0)` を保つ。不変条件は『呼び出しの具体化の後には置かない』に改める」としている。しかし `TypeckOutput.call_ranges` は `NodeMap<Vec<scope::Range>>`（閉じた範囲だけ）であり、`ir/desugar/exprs.rs` の直接の呼び出しの脱糖が組み込みの値 `ValKind::Builtin { ranges, .. }` へこの列を写し、VM の `vm/dispatch/tasks/io.rs` の `call_ranges` がその列を IO の実行で読む。`[range R: path]` を宣言した関数の本体で `File.readTextIn(p)`（`p: Scope.PathIn[R]`）と書くと、この呼び出しの範囲は呼び出し元が決める `R` であり、具体化しても閉じない。閉じた範囲の列には置けず、`vars_in(0)` の検査にも掛かる。
- Lean の対応: plan の 2026-11-06（群 K の K.1 の停止）の取りまとめの判断は、この形のために Lean の核を広げ、`Val.fnRef` と `Val.prim` の範囲引数を `List RangeIx`（`.fixed` と `.rvar`）にし、具体化を引数の列にも当て、実行の読者を追随させた（`RangeArgumentTrial.no_closed_input_and_effect`）。同じく 2026-11-06（群 D 再開5の停止）は、範囲変数を含む型を組み込みへ渡すとき、組み込みの許容（`admits`）と関数の制約の照合を、呼出し元の範囲文脈の全ての適格な具体化について求める規則を足した（`Surface.RangeAdmissibilityExample.existing_premises_insufficient`）。R10a の下書きは、どちらの形（値が開いた範囲の列を持つこと、全ての具体化についての許容の検査）にも触れておらず、義務 #1（表層の構文と型付けの判断、新しい関数の署名を同じ形に作る）と「IR の表現」の受け持ちに欠けがある。
- 影響: J-R10a-5 を案 A のまま設計者へ出すと、「影響は文書コメントと 2 ファイル、実用への影響は無い」という誤った前提で答えを得る。R10a.27・.29 が実装の途中で止まるか、担当が閉じない範囲を黙って `Top` などへ落とす実装をするおそれがある（範囲の検査を弱める方向の誤り）。
- 修正案: 
  1. J-R10a-5 の背景と影響を書き直す。組み込み・関数の参照の値の範囲引数を、Lean の `List RangeIx` に当たる開いた形（`RangeIndex` の列）にし、呼び出しごとに呼出し元の範囲の具体化で閉じる表現（`call_ranges`・`ValKind::Builtin.ranges`・バイトコードの組み込みの参照・VM の読み手）を、どの段（R10a の IR の表現か、R30 の保持型と IO か）で作るかを、設計者に問う分岐点として示す。実行時に範囲を渡す方式は、Lean の `Val.prim` の具体化と同じ意味を保つことを条件にする。
  2. 範囲パラメータを持つ関数の本体での組み込みの許容（全ての適格な具体化についての `admits`）の検査を、R10a.21 か R10a.27 の手順と完了条件に入れる。
  3. 作るのが R10a の後の段なら、R10a の間は、範囲パラメータを持つ関数の本体で範囲変数を含む範囲を組み込み・関数の呼び出しへ渡す形を、J-R10a-1 と同じ仮の符号の扱いで断り、その段の完了条件で外すと書く。範囲パラメータを型の注釈にだけ使う形と、閉じた範囲で呼ぶ形は受けられる。
  4. 「実用への影響: 無い」を消し、所要時間（能動時間）の見込みに VM・バイトコードの読み手の変更を足すかを、上の段の選択とあわせて示す。

#### 新軽1（軽）: R10a.04・.05 の触るファイルに、テストを置く `src/types/refine.rs` が無い

- 箇所: detail.md R10a.04（`refined_drops_true_predicate`・`refined_flattens_nested_refinements`）、R10a.05（`fn_without_bound_references_is_not_dependent`・`bind_values_shifts_under_refinement_binder`）。
- 問題点（読めば確定）: 第4.0節は「`Ty` の関数のテストも `types::refine::tests`」に置くと定めるが、二つの単位の触るファイルは `src/types/mod.rs`（と腕の箇所）だけである。共通の指示に従うと、担当はテストを書けずに止まって報告する。
- 修正案: 二つの単位の触るファイルに `src/types/refine.rs`（`mod tests` だけ）を足す。

#### 新軽2（軽）: `Ty::refined` の正規形と、置換で作り直す経路

- 箇所: signatures.md 第2節・第2.2節。
- 問題点: `Ty::refined` は「pred が True なら base、base が篩型なら平坦化」を定めるが、`Pred::and` が `True` を消すこと以外の述語の正規化（Lean の `refineNorm` の場合分けの全て）と一致するかは書かれていない。また型パラメータの置換・`bind_values`・確定（zonk）など `Ty` を作り直す関数が `Ty::refined` を通ることは `grep 'RefinedTy {'` で確かめられるが、置換で `Param` が篩型になり外の篩と重なる場合（例: 篩型の基に型パラメータを書ける場合）を平坦化するかは、篩の基の sort の規則に依る（実行しないと分からない）。
- 修正案: R10a.04 の手順に「`Ty::refined` の場合分けは Lean の `refineNorm` と一つずつ照らし、照らした表を results.md に書く」と足す。R10a.05 のテストに「置換の後に入れ子の篩が平坦化される」行を一つ加える。

#### 新軽3（軽）: R10a.30 が R10a.04 と同じ腕を受け持つ

- 箇所: detail.md R10a.04（`.03` の `Ty` の表の全ファイルの腕）、R10a.30（書き出しの `Ty` の腕と `ir/check.rs` の腕）。
- 問題点（読めば確定）: 構成子を足した時点で全ての腕がないとコンパイルできないので、書き出しと `ir/check.rs` の腕は R10a.04 で既に足される。R10a.30 の「腕を足す」は、何を新しく行う単位かが曖昧である。
- 修正案: R10a.30 を「R10a.04 で置いた書き出しの腕が篩型と依存する `FnTy` に処理系の不具合を返すことを、`desugar_export`・`coverage_export`・`verify` で確かめ、必要ならテストを足す」に改めるか、R10a.04 の腕を「仮の処理系の不具合」と定めて R10a.30 で本来の形にすると書く。

#### 新情1（情報）: Lean の関数の依存列は辞書の引数を先に置く

Lean の `FunDecl.tel` は `signatureTel d.coreNames d.coreParams …`、`coreParams = dictTys ++ params` であり、値の引数の前に辞書の引数を束縛する。値の引数どうしの番号（第2.1節）は変わらないが、R50 の書き出しで `Local` や外の文脈の番号を写すときは辞書の数だけずれる。signatures.md 第11節の 1（R50 の書き出し）の確かめに含めるとよい。

#### 新情2（情報）: 処置で足された他のものの所見

J-R10a-5 の案 B、`src/typeck/tests/refinement.rs` の置き場所（`typeck/tests.rs` は `mod diagnostics_batch4;` などで子を持つので同じ形で足せる）、31 単位への分け直しと群の完了条件、`OutCtxEntry` の形は、上の新重1・新軽1〜3 のほかに問題を見つけなかった。手元の絶対パス、docs/todo へのリンク、`work/`・`private/` の参照、「費用」の語は処置後の文書にも無い。

### 総評（処置の確認）

**条件付き可**。前の所見は 16 件が解決し、2 件（中3・中5）が一部である。担当を起動する前に、新重1（J-R10a-5 の前提の誤り。開いた範囲の列の表現と全ての具体化についての許容の検査を、どの段で作るか、R10a の間どう扱うかを設計者へ問い直す）を直すことを条件とする。新軽1〜3 は起動の前に直せば足りる。群 A のうち R10a.01〜.06 は新重1 の影響を受けないので、J-R10a-5 の答えを待たずに起動してよい。R10a.07 は答えを待つ。

| 重さ | 新しい所見の件数 |
|---|---:|
| 重大 | 1 |
| 中 | 0 |
| 軽 | 3 |
| 情報 | 2 |
