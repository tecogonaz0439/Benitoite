# V10.07 篩の義務の参照検査のレビュー

判定は**条件付き可**。Rust の問い合わせで、通常の値を参照できることと、その値が sort を持つことを分ける直しは妥当である。取り込みの条件は、Lean の交換で参照できないスロットを `null` として送らないこと（中-1）である。Rust と Lean の実入口で受理が分かれる二例は、参照検査とは別の課題として扱う（中-2）。

対象は `m014/v10-readable` の `3a7acf609707011d5998b698578ecb66fbe8d038..c3c284abf`（実装 `b777e6b64`、記録 `c3c284abf`）。以下の行番号はこの版を指す。`v10/` で始まるパスは改造のディレクトリからの相対パスである。ビルド、テスト、Lean の実行は行っていない。実行結果は[担当の記録](../v10/v10.07/readable-fix.md)による。

## 静的に確定する指摘

### 重

なし。今回の差分から、Rust が継続を値として参照する経路や、sort が必要な位置で sort のない変数を通す経路は見つからなかった。交換の検査不足（中-1）から、Lean の最終受理や証明の健全性が破れるとは判断していない。

### 中-1　送信側が、参照できるだけの値と参照できないスロットを区別していない

- **箇所** `formal/Benitoite/Release/Refinement/Surface/CertificateScanBase.lean:170–195`、`formal/Benitoite/Exchange/ProofQueries.lean:104–121, 214–235`、`formal/Benitoite/Exchange/ProofAnswerData.lean:82–101`、`crates/benitoite/tests/desugar_export/proof_queries.rs:749–769`。
- **問題と根拠** 照会の `sorts` を作る `Γ.map (·.bind Ty.sort?)` は、普通の型パラメータの値、継続、型のない文脈の位置を同じ `none` にする。`queryJson` の `WF` は番号の範囲を調べ、`slotOnlyPred` は出現位置を調べるが、どちらも `Ctx.Readable` を調べない。たとえば `Γ = [none]` と `Γ = [some (.tvar 0)]` は、結論 `List.length(listValue [some (var 0)]) = 1` を持つ照会に同じ `[none]` を与える。前者の `var 0` は `Ctx.Readable` を満たさないが、どちらの照会も交換の検査では `[null]` になる。応答器はそれを読める値として登録し、`replay` の照合は元の `Query` に残る同じ sort の情報しか使わない。正しく形成された照会の参照は上流の検査で制限される。一方、`scanBody` は形成に失敗した場合でも証明書の拒否・停止を報告する行を直列化する。したがって、交換自体が「`null` は `Ctx.Readable` を満たす」という契約を守るわけではない。反例は照会の表現に対するもので、有効なソースからその照会が生成されるという主張ではない。
- **修正案** 照会の収集時に `Ctx.Readable` の判定も保持し、参照が残る `none` は「参照可」かつ `slotOnlyPred` のときだけ `null` にする。参照されない `none` の省略は維持する。送信と `replay` で残す位置と sort の計算を共有し、同じ述語について通常の sort なしの値は送り、`Ctx.extendNone` で空けた位置または継続は送らない行を既存の交換テストに足す。公開する JSON や Lean の核の規則をさらに変える必要はない。

### 軽-1　射影の除外は、集まりの値に入るまでに現れる射影に限られる

- **箇所** `formal/Benitoite/Exchange/ProofQueries.lean:50–59`、`formal/tests/CertificateScan.lean:159–182`、`docs/design/07-quality/07-04-formal-semantics.md:535`、`docs/ja/design/07-quality/07-04-formal-semantics.md:537`、`v10/v10.07/readable-fix.md:34`。
- **問題と反例** `slotOnlyTerm` は `.field` に到達すると受け手全体で `termFree` を求めるが、`.listValue` などに先に到達すると中を辿らず `true` を返す。たとえば `List.length(listValue [some (field r (dataValue c [some (integer 1), some (var i)]))]) = 1` では、`var i` は射影の受け手の中にあっても、他に参照がなければ `slotOnlyPred i` を通る。英日両版の説明と既存テストが扱うのは異なる範囲である。既存テストは外側から辿る射影を扱う。また、射影の簡約が sort を調べるのは選択欄であり、選ばない欄まで一律に除く直接の理由にはならない。実際、同テストで `var 1` を含むのは選ばない欄である。
- **修正案** 現状を採るなら「集まりの値のスロットに入る前に現れる、簡約後も残る射影の受け手を除く」と英日両版とコメントに書く。これは承認されなかった射影を従来どおり交換対象外にする制限であり、`Pred.Sorted` の要件とは分けて説明する。入れ子に対しても除外する意図なら、スロット内を再帰的に調べ、外側の射影と入れ子の射影を区別する行を既存のテストに加える。

### 軽-2　02-05 の訳語と steps の記録を限定する

- **箇所** `docs/design/02-impl/02-05-typechecker.md:920`、`docs/ja/design/02-impl/02-05-typechecker.md:922`、`docs/ja/design/00-overview/00-04-glossary.md:15–23, 325–331`、`v10/v10.07/readable-fix.md:28, 69`。
- **問題と修正案** 02-05 の追記の「文脈の値」は用語集の「値の文脈（value context）にある値」とすると対象が明確になる。「このような要素を持つリストの値の問い合わせ」には「問い合わせ（proof query）」を使い、「処理系（language implementation）」も用語集に合わせる。「型パラメータ（type parameter）」と「値の項（value term）」の併記は正しい。英語版でも例は型パラメータそのものではなく、その型の値であることを明記するとよい。steps の記録は「従来の検査を通る同じ問い合わせでは計上順が変わらない」と限定する。旧版が最初の参照で `IllSorted` を返した入力は、新版では残りの節点を辿って探索に進み得るため、問い合わせ全体の処理量まで同じではない。

## 照合結果

- **Rust の参照と sort** Lean の `Ctx.Readable` は文脈に通常の型があることを求め、`Term.HasSort` はその参照条件と `Term.Shape` を併せて求める。`Term.Shape` はリスト・マップ・集合・データの値の内側に降りない。Rust の計上付きと計上なしの検査も、これらの値の内側では変数の参照だけを調べ、外側で sort が必要なら従来の `bound`・`local`・`arg_slot` を使う。整数の算術・比較、各測度の引数、形の検査が辿る射影の受け手は `readable` だけでは通らない。三つの問い合わせ生成経路が登録するのは、自分自身を表す値、型を分解するときの束縛、局所の束縛、呼び出しの引数である。`Fact` は変数を登録しない。Rust の `resume` は別の `ClauseContext` を参照し、継続の値をこれらの束縛に入れない。構築器も通常の局所変数として登録しない。`formal/Benitoite/Release/Refinement/Context.lean:14, 76–129`、`crates/benitoite/src/typeck/refine_query.rs:192–226, 300–342, 396–418, 502–508`、`crates/benitoite/src/proof/term.rs:1487–1564, 1597–1666`、`crates/benitoite/src/types/refine.rs:2548–2689`、`crates/benitoite/src/typeck/effects/handle.rs:621–670`、`crates/benitoite/src/typeck/effects/mod.rs:170–207`、`crates/benitoite/src/typeck/builders.rs:45–54`。
- **改番と steps** 送り手と `replay` はともに `encodedQuery` に対して `omittedSortSlots` を使う。削除した位置より後の番号だけを詰め、`null` の位置も残す。再検査は残した位置の sort の列・上限・復元した前提と結論を照合し、圧縮後と元の両方で証明書を検査する。Rust の計上付きの走査は今も各スロットと各項にそれぞれ同じ箇所で一節点を計上する。計上なしの走査に計上処理はなく、三つの生成経路で変わるのは表への登録である。前提・結論・長さの事実を作る処理は変わっていない。対象差分には Lean の核、型付け・受理の定理、計上規則、期待台帳の変更がない。`formal/Benitoite/Exchange/ProofQueries.lean:44–48, 109–135, 214–235`、`formal/Benitoite/Exchange/ProofAnswerData.lean:74–102`、`crates/benitoite/src/proof/term.rs:1603–1653`、`crates/benitoite/src/typeck/refine_query.rs:428–508`。
- **テストの境界** 統合テストは公開の型検査を通し、正例ではエラーがなく型付け済みであること、負例では内部エラーがなく最初のエラーが E0474 であることを要求する。型パラメータ・関数・`Reference`・`Lazy` と、結果の篩を後で読む経路を含む。旧単体テストの改名は妥当で、型検査の結果に加えて、変数に sort を与えず判定まで通すことを固定する。Rust の応答器は `null` の正例と、長さの引数に直接 `null` の変数を置いた負例を検査する。Lean の交換テストは未参照スロットの省略と `null` の保持が混ざる場合を検査する。ただし中-1 の区別は検査していない。統合テストで公開の型検査を押さえ、全比較の固定入力と台帳を変えない判断には理由がある。CLI の終了状態・診断位置を固定するゴールデンテストを追加したことにはならない。`crates/benitoite/tests/refinement_domains.rs:23–83, 377–421`、`crates/benitoite/src/typeck/tests/refine_query.rs:338–370`、`crates/benitoite/tests/desugar_export/proof_queries.rs:2484–2493, 2526–2533`、`formal/tests/CertificateScan.lean:185–208`。
- **設計書** 訳の元の blob SHA-1 は 02-05 が `ba53a60c4b697c80a6931e6fbfb599923c657db4`、07-04 が `e1409b0c17d6b481debce51686d1c7cc69b9fc44` で、どちらも `git hash-object` の結果と一致した。見出しの個数と水準の並びは英日で一致し、対象差分に見出しの変更はない。`git diff --check` に指摘はなかった。

## 実行結果に依存する指摘と未確認の範囲

### 中-2　Rust の新しい正例を、両側の実入口での受理一致とは扱えない

- **箇所** `crates/benitoite/tests/refinement_domains.rs:404–405, 416–420`、`v10/v10.07/readable-fix.md:47–49, 73–75`、`crates/benitoite/src/typeck/refine_query.rs:428–465, 493`、`crates/benitoite/tests/desugar_export/proof_queries.rs:762–786`。
- **問題と根拠** 担当の `formal-check` では、`NonEmptyList.head([seed])` と、`same(xs: [seed])` の結果の篩を後続の義務で使う例で、Rust は受理し Lean の実入口は拒否したとある。Rust は `with_list_value_lengths` でリストの長さの事実を前提に加えるが、交換の応答器は受け取った前提のまま解く。この差は参照の規則が Rust で広いという指摘ではない。担当の記録によれば `seed: Integer` でも差があり、旧版の同じ実行は未確認である。既に承認された全比較の入力で P1 が破れたとも判断しない。
- **修正案** この二例は型検査の退行テストに残し、実入口の差は別件として管理する。比較するなら旧版と新版に同じ入力を与え、照会の前提・応答・再検査の判定を保存する。修正の候補は、応答側で既存の `listValueLength` の補題を使い、元の前提のまま再生できる証明書を作ることである。長さの事実を未検証の前提として交換に足す必要はない。`formal/Benitoite/Release/Refinement/BuiltinLogic.lean:163–177`。

新旧の実行結果と担当の記録にある検査成功は、このレビューでは再確認していない。`check-formal.sh` は担当も未実行である。入力と期待台帳に差分がないことは確認したが、既存の入力から新しい `null` の照会が出ないことや、全比較の最終判定が変わらないことまでは確認していない。
