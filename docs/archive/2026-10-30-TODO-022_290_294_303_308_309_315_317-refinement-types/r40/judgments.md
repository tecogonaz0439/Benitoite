# R40 の分岐する判断

2026-11-19。[detail.md](detail.md) の第10節を、再開3で detail.md が 100 KB に近づいたため、このファイルへ分けた。節の番号は detail.md のまま（第10節）とする。再開4で RV-R40-plan-claude の N1・N2 を J-R40-20・J-R40-19 として足した。再開5で、J-R40-19 の案 A と推す理由を Lean の定義の名前で書き直した（処置の確認の C2）。RV-R40.A の処置で J-R40-21 を足し、J-R40-11 に if の式の差の行を足した。

## 設計者の回答（2026-11-19）

設計者が各判断を例つきの説明を受けて決めた。以下を正とし、下の各節の「推す案」と食い違うときはこの節に従う。

| 判断 | 回答 |
|---|---|
| J-R40-1 | 群のレビューは Claude（文脈なしの Opus のサブエージェント）、段末のレビューは ChatGPT Pro（推す案と違う。専用のブランチと依頼文を用意し、push は設計者の指示で行う） |
| J-R40-2 | 案 A（Lean を先に足す） |
| J-R40-3 | 案 B（推す案） |
| J-R40-4 | 案 B（推す案と違う）。NonEmptyList の別名化は、CHANGELOG の通常の変更の一覧に書く（「Incompatible changes and migration」の節には載せない）。表示の変更・変性の変化・構成子と欄の名前が無くなることは、その一覧の文に含める。下と detail.md・units.md の「BREAKING_CHANGES に登録する」の記述は、この回答に読み替える |
| J-R40-5 | 案 A（推す案） |
| J-R40-6 | 推す案 |
| J-R40-7 | 案 B（推す案） |
| J-R40-8 | 推す案 |
| J-R40-9 | 推す案（#16 は案 B、#17 は案 A） |
| J-R40-10 | 推す案 |
| J-R40-12 | 案 B（推す案）。docs/todo へ回す |
| J-R40-13 | 案 A（推す案） |
| J-R40-14 | 案 a（推す案） |
| J-R40-15 | 案 A（推す案） |
| J-R40-16 | 案 a（推す案） |
| J-R40-17 | 案 a（推す案） |
| J-R40-18 | 案 A（推す案） |
| J-R40-19 | 案 A（推す案） |
| J-R40-20 | 案 A（推す案） |
| J-R40-21 | 案 A（推す案。2026-11-19 の追加の問い）。書き出しは精密な行のある比較を精密な行の名前で出す |
| J-R40-22 | 案 B（推す案は A だった。2026-11-19 の追加の問い）。検査済みの値の本来の使い方（`Range.getFrom(checked: c, ys: Range.indexValues(c))`、`lengthValues(c)` を長さの篩付きの引数へ渡す形）を通すため、呼び出しで値の引数を新しい変数へ束縛し直さず、元の値で依存列を具体化する経路を、Lean の表層の呼び出しの規則（`E_CallDirect`）と脱糖（`callComp`）に足す。処理系も同じ形にする。主な定理の前提と結論は保つ（保てないと分かれば止めて設計者に諮る）。根拠は `r40/r40-l.01c/results.md`（枝 m014/r40-lean）の第8節 |
| J-R40-23 | 案 (d)（推す案。2026-11-19 の追加の問い）。精密な署名の結果を総称の関数へ渡すとき、未固定の型引数のうち生成する型の不変・負の位置に現れるもの（Reference の中身、Map の鍵、Set の要素、関数を返す関数の引数など）は、推論で得た頂上の篩を採らず基の型に決める。正の位置では篩を保つ。元の値の型と義務はそのまま検査する。処理系だけの変更で、Lean は書き出された型引数をそのまま使うので判定は一致する。根拠は `r40/r40.09/results.md`（枝 m014/r40.09）の「続き」 |

J-R40-11 は一覧であり、上の回答で狭める・延期する行は採らない（J-R40-12 の案 B の行だけが、今と同じ拒否を残す）。

## 10. 分岐する判断

設計者の判断が要る点を独立の項目にした。再開1で RV-R40-plan の評価を反映し、J-R40-12〜17 を足した。再開2で RV-R40-plan-2 の評価を反映し、J-R40-13・14・15 を直し、J-R40-18 を足した。書ける形を狭めるもの・予定した提供範囲を延期するもの・道具の対象を制限するものは、J-R40-11 の一覧に分けて実用への影響を添えた。

### J-R40-1: 群と段末のレビューの担当

- 案 A: 群も段末も Claude Opus 5.5 のサブエージェント（文脈なし）。
- 案 B: 群は Claude、段末は Codex（GPT-6.1-Sol）。
- 推す案: A。理由: R30 の群と段末で Claude のレビューが P1 の違反と終了 3 の不具合を見つけ、処置の確認まで回った実績がある。どちらの案でも、レビューの依頼文に「実装担当の説明に頼らず、実入口と表の定義（`Primitive.provider`・`Body` の参照先）を独立に照合する」観点を書く（RV-R40-plan の J1 の評価）。

### J-R40-2: Lean の合成表に精密な行が無い長さ・大きさの関係（21関数）

D34 は「長さ・map/reverse/append/filter 等の契約を付ける」と定め、L40 は応答の補題を証明した。しかし合成表の参照先（`source9`・`source22`・`source7`）は通常の署名である（第1.3節）。

- 案 A: Lean を先に足す（R40-L.03b〜.06。各単位は第4節の四条件を満たす）。処理系の群 F（R40.30〜.33）はその後。実用への影響: `List.prepend(xs, x)` が非空の List を作り、`List.length(xs)` の結果を篩で使え、`reverse` 等の長さを渡せる。
- 案 B: 今回は足さない。処理系も通常のまま。実用への影響: 非空・長さの事実は `fromList`・`head`/`tail`・`append`・パターンから得るしかない。O130〜O134 の D34 の契約の提供を延期し、延期する契約・未完の義務・後の作業を obligations.md に書き、docs/todo に回す。
- 推す案: A。理由: D34 と、O142・O143 の「実際に使える」の判定に合う。`List.length` の行は A1b（`checkLength` の本体）の推す案 (i) で必ず要るので、案 B でも R40-L.03a は行う。 案 A では、R40.30 がリストの展開の書き出しの `concat` の型（区間の材料）も直す（RV-R40-plan-claude の N7。見込みに含めた）。

### J-R40-3: Checked* の篩付きの宣言の形

- 案 A: 欄の順を保ち、record 全体の篩（S5 の別名）を使う。篩の無い record を非公開の名前にし、公開の名前を別名にする。交換の data の名前が変わる。
- 案 B: R10 の欄の依存の形で書き、Lean の述語の形（等号の向き・連言の順）に合わせる。
- 推す案: B。理由: 公開の型の名前と data の名前を保てる。ソースを読んだ限り三つとも Lean の述語へ同じ形で写る（r40.01/results.md の (b)）。R40.01a で実際の出力を試験で確かめ、合わなければ案 A を問い直す。

### J-R40-4: NonEmptyList の別名への移行の互換の扱い

- 案 A: BREAKING_CHANGES に「表示の変更」と「名目の境界の撤廃」を登録し、移行の案内を D10 で書く。名目の境界の撤廃には、型引数の変性が不変（`@opaque`）から共変（List の別名）へ変わること、構成子と欄の名前（`NonEmptyList.NonEmptyList`・`first`・`rest`）が無くなることを含める（RV-R40-plan-claude の N3。detail.md 第3.7節）。
- 案 B: 表示だけの変更として CHANGELOG に書く。
- 推す案: A。理由: 名目の境界を撤廃する変更であり、golden の期待（`opaque-wrapper-equality.stdout`）も変わる。書ける形は広がる。

### J-R40-5: リストのリテラルの長さの事実

- 案 A: R40-L.07 で `E_ListRefined` を通る局所確認（`[1, 2]` を長さ2の篩付きの List へ受理し、長さ3を拒否）を置き、その後に処理系に同じ事実を足す（R40.15 に含める）。実用への影響: NonEmptyList や長さの篩を持つ引数へリテラルを直接渡せる。
- 案 B: 今回は足さず、docs/todo へ回す（少なく受理する差の一覧へ）。
- 推す案: A。理由: O142 の実用の主な形であり、Lean の実入口の確認の後に足すので P1 を保てる。 案 A では、リテラルの長さの事実を式の型の篩にすると交換の書き出しの分解の箇所に当たるので、R40.15 の完了条件に `desugar_export` の全件を入れ、R40.35b が分解を篩の基で読む形にした後に起動する（N8）。

### J-R40-6: Codec の後処理の失敗の文言と順

- (1) 文言: 案 A は expected に篩の述語を診断と同じ書式で（`Refinement.CheckError.expected` と同じ）、found に入力の種類（`Codec.kind` と同じ語）、reason に `"refinement not satisfied"`。案 B は L40 の代表の字面のまま。推す案: A。
- (2) 順: 通常の decode の失敗（余分な鍵の拒否を含む）→ 欄の篩（宣言順）→ record 全体の篩。推す案のまま（RV-R40-plan の J6 の評価）。
- (3) 診断の符号: Codec の失敗は値（`Result.Error`）で、処理系の診断の符号を足さない。

### J-R40-7: Property の生成不能の表し方

- 案 A: `CheckFailure[T]` に構成子 `GenerationFailed(String)` を足す。実用への影響: `CheckFailure` を網羅的に match している利用者のコードが網羅性の誤りになる（書ける形を狭める）。
- 案 B: 公開の data を変えず、生成器の構築時に `Result.Error(String)` を返す（今の `integer(low > high)` と同じ）。derive は空の区間・満たせない長さを preview の時点で断る。
- 推す案: B。理由: 公開の data を変えずに「0件の成功にしない」を満たせる。生成した全ての値の篩を型付けで示すこと（R40.05a・.05b）と、手書きの経路の保証（R40.23）は案に依らず別に閉じる。

### J-R40-8: derive の在庫・意味ハッシュ・生成規則の版の番号（U05 の derive の分）

- 案: 在庫を版5、意味ハッシュを版5、`GENERATOR_VERSION` を `'3.2.0-refinement'`、Property の型板の改訂を4、manifest・receipt・記録の封筒は版3のまま、設定は版1のまま。
- 推す案: 上の案。番号は在庫の篩型の行の形（signatures.md 第3.4節）を固めた上で、R40.06b の起動前に決める。R40.06b は標準の宣言に篩を置く全ての単位より前に要るので、この判断は群 A の最初の回答に含める（RV-R40-plan の J8 の評価、R40.03 の work の結果）。

### J-R40-9: L70 の申し送り #16・#17

- #16 `Example.pathBases` の改名: 案 A は Lean の内部名を改める小さな単位（R40-L.10）。案 B は改名せず、R50 の交換の表で名前を写す。推す案: B。
- #17 `CheckError.expected` の比べ方: 案 A は R50 の比較から `expected` の欄を外す。案 B は表示器を表の引数にする Lean の変更。推す案: A。条件: R50 が主張するのは「`expected` の欄を除いた観測の一致」であり、値全体の一致と呼ばない。

### J-R40-10: derive の拒否と処理系の診断の符号

R40 で足す拒否（自動化できない関係、空の区間、篩を持つ再帰の容器で有限基底が無い形）は derive の道具の拒否の名前（`derive.unsupported_refinement`・`derive.empty_refinement`・既存の `derive.no_finite_base`）にし、処理系の診断の符号を足さない。推す案: このとおり。理由: 処理系の型付けの拒否と、自動生成の対応範囲の拒否を分けられる。

### J-R40-11: 狭める・延期する・制限する判断の一覧

RV-R40-plan の J11 の評価に従い、性質の違う三つを分けた。

| 区分 | 判断と案 | 実用への影響 |
|---|---|---|
| 既存のプログラムの受理を狭める | J-R40-7 の案 A | `CheckFailure` を網羅的に match するコードが誤りになる |
| 同上 | R40-L.01 を置かずに Range の射影を精密にすること | `checkInteger` の結果を射影に渡す今のコードが断られる。計画は R40-L.01 を必須にしたので、この形は採らない |
| 処理系が Lean より少なく受理する（差の登録） | if の式・else if の式で、比較の枝の事実を結果の篩へ流す形（R40.05a） | [denials.md](denials.md) の行1。受け持ちは docs/todo の項目（取りまとめが登録） |
| 予定した提供範囲の延期 | J-R40-2 の案 B | D34 の長さ・大きさの契約（reverse 等）を今回提供しない |
| 同上 | J-R40-5 の案 B | リテラルを長さの篩付きの引数へ直接渡せない |
| 同上 | J-R40-13 の案 B | U02 R11 の「`Range.minimum(c)` を篩に書ける」を今回提供しない |
| 同上 | J-R40-12 の案 B（推す案） | `match xs with case [h, ..rest] ->` の腕で外側の `xs` の非空を使えない（今と同じ。R10b の決定のまま） |
| 同上 | J-R40-18 の案 B | String の文字数の篩を持つ欄の Property の自動生成を今回提供しない |
| 道具の対象の制限 | J-R40-16 の案 B | 篩を持つ再帰の容器を derive が自動生成しない |
| 既存のプログラムの受理を狭める（見つかったときに足す） | J-R40-19 の案 A で、処理系が呼び出しの引数のスロット（`ArgSlot`）の事実で受理し、Lean の実入口が同じ位置で層を落として断る形（checks.md 第10節の行18） | R40-L.11c と R40.08 で見つかったら、処理系の受理を Lean に合わせて狭めるか、Lean の閉じ方を広げるか（J-R40-19 の案 C）を設計者に問う |
| 同上 | 精密な結果の篩が推論で不変な位置の型引数へ入る形（checks.md 第10節の行13〜17。RV-R40-plan-claude の N9） | 今受理される `Reference.new(value: List.map(..))` の後の `Reference.set` などが断られるなら、R40.07〜.12 の担当が止めて報告し、ここに行を足す |
| 書ける形を広げる（互換の変更） | J-R40-4 の案 A（NonEmptyList の名目の境界の撤廃） | 型引数が不変から共変になり、`List` の値をそのまま渡せる。構成子・欄・表現パターンの名前が無くなる（BREAKING_CHANGES） |
| 同上 | J-R40-15 の案 A（推す案）の R50 に残す範囲 | 篩付きの欄を持つ record（欄の取り出しの定義と record 全体の篩）、`Refinement.check` の値、依存する関数の型を、交換の書き出し（`desugar_export`）が R50 まで版の外とする。derive の例は別のファイルに置く。利用者の header・式の型・型引数の篩は R40.35b から書き出す |

### J-R40-12: 照合の対象と外側の変数を結ぶ事実（新しい問い）

Lean の `.matchE` は照合の対象を新しい変数として加え、外側の `xs` との等号を作らない。処理系も同じである（r40.06a/results.md）。

- 案 A: 照合の対象が局所の変数のとき、新しい変数と外側の変数の等号の事実を Lean の規則に足す（R40-L.09。型付けの規則の変更で、主な定理の前提・証明の更新を要しうる。plan の「全 L 作業の停止条件」に当たれば止める）。処理系はその後に同じ事実を足す。見込み: Lean 3〜6時間、Rust 1〜2時間。実用への影響: `case [h, ..rest] -> NonEmptyList.head(xs)` が書ける。
- 案 B: 今のまま断り、docs/todo に回す。非空を得る方法は `NonEmptyList.fromList` の `Ok` の値、精密な `List.append` の結果、引数の篩で非空を受けた値（と J-R40-5 案 A のリテラル）とする。
- 推す案: B。理由: 主な定理に関わる規則の変更で、R40 の範囲（標準本体・道具）より広い。R10b の決定（腕の事実の対象を外側の束縛と同一視しない）を改めることになるので、独立に問う。

### J-R40-13: 篩の中の `Range.*` の公開の射影（R11）

U02 R11 は「公開の射影を欄の measure として登録し、篩の中で `Range.minimum(c)` と書ける」と決めた。今の処理系は E0469 で断る（試行 t10）。Lean の入力の篩の注釈は名前解決の後の `Ty.refined` で、欄の項は `declaredTerm`→`fieldCheck` で検査される（第1.3節）。したがって、Lean の今の入口が受理するかは、公開名をどの `FieldRef` と観測の項へ写すかと、その写しを形式化するかで決まる。再開1の「Lean は定義を持つ関数を欄へ写さないので断る」は誤りであった（RV-R40-plan-2 の所見2）。

- 案 A: Lean の側で先に確かめる。R40-L.08a で9名の `FieldRef` と観測の項（整数の7名は欄の値、List の2名は欄の List で、篩の中では長さの観測として使う）を固定し、今の `checkProgramAccepted` へ局所例を渡す。R40-L.08b で必要な作業を「名前から項への対応の形式化」「注釈規則・判定器の変更」「追加変更なし」に分類し、規則の不足が確認されたときだけ R40-L.08c で変える。その後に処理系を広げる（R40.13）。見込み: Lean 1〜2時間30分（.08c を含めると 2〜4時間30分）、Rust 45〜60分。
- 案 B: 今回は提供せず、利用者の篩の `Range.minimum(c)` を今と同じ E0469 で断る。Range.bnt の中は欄の取り出し（`CheckedInteger.minimum(value)`）で書けるので、R40 の他の単位には影響しない。docs/todo に回す。
- 推す案: A。理由: 設計者が決めた R11 を満たし、利用者が検査済みの端点との関係を自分の契約に書ける（O144）。先に今の入口の受理を確かめるので、要らない規則の変更を置かない。

### J-R40-14: 標準の組込みの精密な署名の与え方（A2 の決め直し。新しい問い）

R40.02 が、data の Some の欄を射影する表層の綴りが無いと分かって止まった。

- 案 a: 表層で書ける精密な署名（append、Map・Set の toList・fromList、`Map.replaceValues`〔R40.03 で `.bnt` に書いた〕、J-R40-2 案 A の多く）は `.bnt` の宣言に書く。構成子の判定と data の欄を含む署名（List.head・tail）だけを、処理系の組込みの表で精密な型として与える。その二つの `.bnt` の宣言は基の型のまま置き、型検査は表の型の基が宣言と一致することを確かめてから表の型を使う。Lean の `headSignature`・`tailSignature` も内部の表現で署名を持つので、同じ形になる。
- 案 b: 標準のソースの中でだけ使える綴り（構成子の判定と data の欄の射影）を足す。名前解決と述語の写しを広げ、`.bnt` の宣言に述語を書く。
- 推す案: a。理由: 利用者に見える構文・名前解決を変えずに済み、Lean と同じく内部の表現で署名を固定できる。`.bnt` の宣言と表の型の食い違いは、型検査の照合で処理系の不具合として見つかる。表の型の `Option`・`Some`・`None` は解決済みの束縛（`TyCon::Adt(BindingId)`・`FieldRef` の `BindingId`・`ConName::declared`）で表すので、表の関数は `ResolveOutput::stdlib` で引いた束縛を `StandardNames` として受け取る（RV-R40-plan-2 の所見4 の一つ目の案）。二つ目の案（未解決のテンプレートを返して型検査で具体化する）は、テンプレートの型と具体化の手続きを新しく作ることになるので推さない。

### J-R40-15: 篩型と交換の書き出しの分担（再開2で作り直し、再開3で範囲を改めた）

交換の書き出しは、書き出す入力の定義が参照する標準の関数の宣言の型（`decl_types` の Scheme）と使われた組込みの型を出し、篩型があれば版の外として止まる（`tests/desugar_export/exchange.rs:961`・`3525`、`builtins.rs:540`）。第7.1節のとおり、R40 で精密にする標準の関数のほぼ全てが既存の交換の試験の入力から参照される。`People.bnt` に篩付きの欄を足さないだけでは、`export_generated_record_property`（`Property.integer` を参照する）も `named.rs:351` の `List.map` の宣言の試験も、全 corpus の書き出しも通らない（RV-R40-plan-2 の所見1）。Lean の交換の層は篩型を既に読む（`formal/Benitoite/Exchange/Syntax.lean:70`・`110`、`RefinedJson.lean`）。さらに、篩は標準の宣言の header だけでなく、利用者の定義の header（`batch4/checked-lists.bnt` の `nonempty`・`mapped`・`nonemptySummary` が `NonEmptyList` を書き、R40.14 の別名の展開で篩付きの List になる）、式の型（`node_ty`・`annotation`）、型引数（`targs`）、区間の材料（`record_origins`）にも現れる。どの位置に現れるかは detail.md 第7.2節に列挙した（RV-R40-plan-3 の所見1）。

- 案 A: 交換の書き出しの篩型の対応のうち R40 に要る部分を前倒しする。範囲は、R40 による標準の型・契約の変更によって、既存の交換の入力の署名（利用者と標準の宣言の header）・局所の型（式の型）・型引数・組込みの表・区間の材料に現れる篩とし、`Surface::ty` が全ての型の位置で `Ty::Refined` を篩型の行として出す一様な形で実装し、変数は J-R40-19 の写しで出す（[units-x.md](units-x.md) 群 X の冒頭）。担当: Lean は R40-L.11a（述語の JSON の復号の局所確認）・.11b（同じ JSON を復号し、`CheckInput.prepare`、版の外が空であることと構成子・record・impl の名前の確認、準備した入力を `checkProgramAccepted` へ渡すまでの局所確認。普通の標準の関数と精密な組込みの代表、header と宣言の表の対応の例）・.11c（利用者の header・let の束縛の型・型引数の篩の局所確認と、呼び出しの結果の閉じ方の読み。J-R40-19）・.11d（Checked* の篩付きの data の型の局所確認）。合わなければ入口を直す（R30 の Lean L1 の D4c〜D4f の前例）。Rust は R40.34（述語と項の交換の出力）・.35a（標準の宣言の header と組込みの表）・.35b（利用者の header・式の型・型引数・区間の材料）・.35c（篩が現れる出力の位置の網羅。J-R40-20）・.36（Checked* の型と corpus の部分の確認）。変更するファイルは `tests/desugar_export/exchange.rs`・`builtins.rs`・`named.rs`・`desugar_export.rs` と Lean の `Exchange/` の例のモジュール（要るなら `CheckInput.lean`・`BuiltinAgreement.lean`）。読み手は `scripts/check-formal.sh` の交換の読み手（Lean の `decodeTy`）。完了の試験は `export_refinement_predicates_match_lean_json`・`export_refined_stdlib_header_and_builtin`・`export_accepts_refined_type_in_user_positions`（`export_rejects_refined_type` を置き換える）・`export_refinement_variables_follow_lean_closing`・`export_refined_types_in_destructured_positions`・`export_refined_positions_are_covered`・`export_checked_records_match_lean_types`・`export_corpus_sample_with_refined_stdlib` と `desugar_export` の全件、Lean の `#guard`。R50 に残すのは、record の欄の篩の取り出しの定義（`getter_definition`）と data の宣言の record 全体の篩、`Refinement.check` の値（`RefineCheck`）、依存する関数の型、外部の宣言、全 corpus の書き出しと全比較（F-CONN）であり、`export_rejects_dependent_function_type` と `export_rejects_refined_record_field` は今のまま通る。篩を出力時に消す、既存の入力を単純にする、既存の試験を外す・対象外へ移す案は置かない。標準の宣言に篩を置く全ての単位（R40.03 の取り込みを含む）は R40.35a〜.35c の全ての取り込みの後にする。derive の在庫の篩の形式は交換と共有せず R40.06b・.06c で設け、利用者の record に篩付きの欄を持つ derive の例は交換の書き出しが読まない別のファイル（`tools/derive/examples/Bounded.bnt`）に置く。見込み（再開4）: Lean（.11a〜.11d）2時間45分〜4時間45分、Rust（.34・.35a〜.35c・.36）5時間30分〜8時間15分（どちらも必ず行う分に含めた。入口を直すときは .11b・.11c の上端を超えうるので、超えた時点で取りまとめへ報告する）。
- 案 B: 既存の API の署名を保ち、篩付きの API を別の名前で置く。第7.1節のとおり精密にする関数のほぼ全てが既存の試験から参照されるので、List・Map・Set・Range・NonEmptyList・Property のほぼ全ての関数を二重にすることになる。同じ役割の関数が二つずつになり（設計原則5）、衝突18名の公開名を精密側へ切り替える J70-3 と D34 にも反する。
- 案 C: 標準の署名の精密化（群 B〜D の該当の単位）を、R50 の交換の対応の後へ回す。能動時間は変わらないが、R40 の段の中で精密な署名の受理・拒否と O124〜O144 の R40 の分を閉じられず、段の境界（plan の段の表の R40 の完了条件）を変える。
- 再開4の補い: 案 A の範囲と見込みは、変数の写し（J-R40-19）と試験の方式（J-R40-20）の回答で確定する（RV-R40-plan-claude の評価）。Lean の局所確認に R40-L.11d（Checked* の型）を足し、R40.36 を全ての型の位置へ広げて R40.01b と一回で取り込む形にした（N5）。正の向きは Lean の `#guard` の字面とする（N6）。
- 推す案: A。理由: Lean の交換の層は篩型を既に読むので、足りないのは Rust の書き出しと入口の局所確認だけである。篩の出どころで出力を分けると別名の展開で現れる利用者の header の篩（`batch3::export_batch4_checked_lists`）を取りこぼすので、全ての型の位置で一様に出す。既存の試験を弱めず、篩を落とさず、R40 の完了条件の中で閉じられる。篩を黙って消す・必須の宣言を出力から外す・試験を無効にする案は置かない。

### J-R40-16: 篩を持つ再帰の容器の有限基底（新しい問い）

`record Node children: List[Node]{xs | 0 < List.length(xs)} end record` は有限の値を持たない。今の `type_graph.py` は List の最小の費用を 0 とする。

- 案 a: 長さの下限 k を最小の費用へ反映する（List の費用を k × 要素の費用）。有限基底が無い形は `derive.no_finite_base` で断る。
- 案 b: 篩を持つ再帰の容器の自動生成を対象外にし、`derive.unsupported_refinement` で断る。
- 推す案: a。理由: 非空の容器を持つ再帰の型（木など）を生成でき、既存の有限基底の判定の延長で済む。

### J-R40-17: 在庫が標準の非公開の関数を `functions` の表に入れること（新しい問い）

今の在庫（`examples/derive_inventory/mod.rs`）は、読み込んだ全てのモジュールの関数を、標準の非公開の関数も含めて `functions` の表に入れる。そのため標準の非公開の関数の署名の変更（R40.03 の `Map.replaceValues`）が在庫の出力に現れ、在庫の版の検査に関わる。意味ハッシュは target の宣言・依存する record・設定した custom 関数だけを対象にするので、`functions` の表の中身の変化だけでは target のハッシュは変わらない（README の `declarationSha256`・`dependenciesSha256`・`customSignaturesSha256`）。

- 案 a: 入れ続ける。篩型の行は公開の標準の関数（List.head の精密な型など）のためにも要るので、R40.06b の作業は同じ。在庫の契約の文書（README）は変えない。
- 案 b: 他のモジュールの非公開の関数を表から除く（custom 関数は他のモジュールなら公開でなければならないので、生成器は使わない）。在庫の中身の契約が変わるので、在庫の版を上げる理由に含め、README を直す。標準の内部の変更が在庫に現れなくなる。
- 推す案: a。理由: 篩型の行はどちらの案でも要り、b は在庫の契約の変更を一つ増やすだけで R40 の目的に要らない。標準の内部の関数が在庫に現れることの不都合は、今回の失敗（篩型を表せないこと）以外に見つかっていない。

### J-R40-18: `String.fromCharacters` の変換の関係と String の文字数の生成（新しい問い）

長さを保証した文字の List から `String.fromCharacters` で文字列を作る Property の生成（R40.05b・.22）の型付けには、`characterCount(fromCharacters(cs)) = List.length(cs)` の関係が要る。今の `fromCharacters` は通常の `List[Character] -> String` で、Lean の p309 も `source5` の通常の署名である。J-R40-2 の21関数にこの行は無い（RV-R40-plan-2 の所見3）。

- 案 A: `fromCharacters` の結果に `String{r | String.characterCount(r) = List.length(cs)}` の精密な行を足す。Lean を先に（R40-L.12a: 署名と応答、.12b: 参照先の切り替えと実入口の局所確認）、Rust は R40.37（宣言の変更）。その後に .05b の `stringOfLength` と .22 の String の文字数の篩の生成を置く。見込み: 1時間45分〜2時間45分。実用への影響: 名前など文字数の上限・下限を持つ String の欄の Property を derive が生成できる。
- 案 B: String の文字数の生成を延期する。`Property.stringOfLength` を置かず、`String.characterCount` の篩を持つ欄を derive が `derive.unsupported_refinement` で断る（手書きの生成器を求める）。O119 と O130 の該当の分を未完として残し、後の作業（Lean の行と処理系の署名、生成）を docs/todo に回す。
- 推す案: A。理由: D35 の「単純区間・長さ・非空」の長さには String の文字数も入ると読め、変換の関係は一行の精密な署名と応答で足りる。`fromCharacters` も全 corpus の書き出しから参照される（第7.1節）が、J-R40-15 の案 A の対応の範囲に入る。

### J-R40-19: 式の型・型引数・区間の材料の篩の変数を Lean の項へ写す規則（新しい問い。RV-R40-plan-claude の N2）

処理系の述語の変数は `Bound`・`Local(BindingId)`・`ArgSlot { call, index }` の三種で（`src/types/refine.rs:266`）、呼び出しの結果型は `bind_result`（`src/typeck/calls.rs:3193`）で `ArgSlot` を持ったまま `expr_types` に入る。Lean の交換の述語の変数は de Bruijn の `Term.var` だけである（`Release/Refinement/TermSyntax.lean:11`）。Lean の側を読んだ事実は次のとおりである。束縛 `.bind _ t e rest` は、e の推論した型を t へ包含で寄せ（`coerceExpr … se t`）、後の文脈を t で広げる（`Γ.extend t`。`S/CheckInfer.lean:778〜783`）ので、束縛の型の篩は後の検査に使われる。呼び出しの結果型は、引数を一時の束縛として計算した後に `closeCallResult`（同77行）で閉じ、引数が項を持つ値なら `CheckOuterValues.outerValues?` で項へ置き換え、そうでなければ `dropBound`・`outerType`（同70〜74行）で引数を参照する篩の層を落とす。束縛が文脈を出るときも `outerType` で同じく落とす。

- 案 A: Lean の閉じ方に合わせて写す。`Bound` はそのまま、`Local` は書き出しの文脈の de Bruijn 番号へ写す。呼び出しの結果型を出す位置では、書き出す型を、Lean の優先の候補（`related`・`closeValues = true`）の `closeCallResult` が返す型と同じにする。すなわち `eligible`（引数の数の一致と `valueSlotsFree`）が偽なら `outerType` と同じく引数を参照する全ての層を落とし、真なら層ごとに `retainableLayer`（`Slot.retainable`・`bindingRelationEnabled`・`ValueSlot.retainableAt`・`ValueSlot.predFree`）で残すかを決め、残す層の引数のスロットを `bindValue` の項（`bindingAt?`）へ置き換える（`S/CheckOuterValues.lean`、[units-x.md](units-x.md) 群 X の冒頭）。表は R40-L.11c が作り、`#guard` の字面を正とする。実入口は優先の候補が通らなければ `closeValues := false`・`ordinary`・`operatorRelations := false` へ後戻りする（`S/CheckInfer.lean:1083〜1170`）。後戻りした候補の推論した型は書き出した型より弱いことがあるので、その形を R40-L.11c の `#guard` で確かめ、断られるなら後戻りの候補の閉じ方に合わせるかをこの判断の続きとして問う。写しの失敗は層を落とさず止める（signatures.md 第3.6節）。`Surface` の型の出力に文脈を渡す（試験のモジュールの中の非公開の型なので完全署名の変更の報告は要らない）。演算子の結果の関係を基の型で読む今の例外（`exchange.rs:907〜915`）は、Lean の交換の版が演算子の関係を持たない（R50）ことを根拠とする同じ種類の例外として保つ（J-R40-21 の案 A のときは、精密な行で出す比較についてこの規則に置き換える）。危険: 処理系が `ArgSlot` の事実で受理し、Lean が層を落として断る形があれば、Lean が断る形で現れる（処理系の受理は書き出しに依らないので、受理を広げる誤りではない）。checks.md 第10節の行18 で探り、見つかったら J-R40-11 の行として問う。見込み: R40.34 と R40.35b を各 90〜135 分、R40-L.11c を 75〜120 分にした（第11.1節に入れた）。
- 案 B: 式の型・型引数・区間の材料では篩を全て基の型へ写す。Lean の束縛の型は後の文脈の宣言の型なので、基の型にすると Lean が自分で導く事実（`List.length(xs)` の束縛の値と長さの等号など）を後の文脈で失い、処理系が受理するプログラムを Lean が断る。Lean の定義の上で篩を持つ位置なので、「篩を持たない位置への写し」の根拠が立たない。推さない。
- 案 C: Lean の交換の項に呼び出しの引数のスロットに当たる変数を足す（Lean の `Term` と交換の層を広げる）。`Term` を辿る全ての定義と証明に及ぶので R40 の範囲を超える。見込みは R40-L.11c の読みの結果が出るまで不明。R50 以降の検討として推さない。
- 案 D: 群 X の範囲を header と組込みの表（H・S・B）に戻し、式の型・型引数の篩を版の外のままにする。R40 の標準の変更の後、`batch3::export_batch4_checked_lists` や区間の二試験などの名前を持つ固定の入力が `outOfScope` になり、既存の試験を外すことになる。推さない。
- 推す案: A。理由: 束縛の型は、書き出した型を Lean が計算し直さずに後の文脈に使う。書き出した型が Lean の優先の候補の推論した型と同じなら、`coerceExpr` の包含は最初の分岐（`rawTyEq`）で反射として成り立ち、後の文脈は Lean が自分で導く事実をそのまま持つ。落とす層は Lean の `eligible`・`retainableLayer` で決まる層だけで、試験で層の数を期待として固定するので、篩を黙って消すことにならない。後戻りの候補との食い違いは R40-L.11c の `#guard` で先に確かめる（RV-R40-plan-claude の処置の確認の C2）。

### J-R40-20: 群 X の試験で R40 の標準の変更をどう先に確かめるか（新しい問い。RV-R40-plan-claude の N1）

前の計画の R40.35c は、R40 の変更後の標準の宣言を試験用のモジュールとして与えた写しを作るとしていた。しかし標準のソースは `src/prelude/mod.rs:9` の `STDLIB` に埋め込まれ、統合試験から差し替える口は無い（`tests/desugar_export/builtins.rs` の `complete_stdlib` も `STDLIB` を読む）。利用者のモジュールでは `@builtin` を宣言できず、精密な結果を通常の関数の本体で示せない形（`List.length` の measure の等号）や、Range の外で opaque の欄を取り出せない形がある。

- 案 A: 本番のコードを変えない。(1) `Ty`・`Pred`・`Term` を試験の中で組み立てて書き出しへ渡す（既存の `export_rejects_refined_type` と同じ形）、(2) 検査済みのプログラムの公開の表（`types.decl_types`・`expr_types`・`type_args`。`src/typeck/mod.rs:212` の `TypeckOutput` の公開の欄）を試験の中で書き換えた写し、(3) 今の規則で型付けできる利用者の篩付きの関数の入力、で篩が現れる出力の位置を網羅する（R40.35c）。実際の標準の変更の影響は、各標準の単位の作業木の実際の標準のソースで、完了条件に名指しした既存の交換試験と `desugar_export` の全件で確かめる（共通の指示14）。見込み: R40.35c 45〜75 分。
- 案 B: 試験の構成でだけ標準のモジュールの字面を差し替える口を `src/prelude/` に足す。本番の API を試験のために増やす（test-audit の「テスト専用の本番 API は増やさない」に反する）。触るファイルが `src/` に広がる。見込みは +60〜90 分。
- 案 C: 群 X では位置の網羅の試験を置かず、各標準の単位の作業木の名指しの交換試験だけで確かめる。位置ごとの写しの誤りが標準の単位の段で初めて見つかり、原因の切り分けが遅れる。
- 推す案: A。理由: 本番のコードに試験専用の口を足さずに、全ての位置の写しを群 X の中で先に確かめられる。実際の標準の変更は、その変更を持つ作業木で確かめるのが最も直接であり、取り込みの条件（共通の指示14）で順も保てる。

### J-R40-21: 比較の精密な行を交換でどう扱うか（新しい問い。RV-R40.A の所見2）

R40.05a は、処理系が比較の結果の関係を枝の事実に使い、入れ子の正の比較の文の中の `return x`（`scalar clamp`）を受理することを確かめた。Lean の実入口は `operatorRelations := true` のとき、`q.opPrim` が返した行の署名から関係を読む（`S/CheckInfer.lean` の `.binary`、438行以降）。精密な行は `L/StandardModelSignatures.lean` の p405・p406・p408（`%Integer.less.refined` など。provider は `StandardOperatorPrecision.table`）にあるが、交換は比較を通常の名前で出し（`exchange.rs` の `operators`、2297行）、`Exchange/Convert.lean` の `makeOpPrim`（481行）は名前をそのまま選び、`CanonicalNames.primitiveName` にも写しは無い。今の交換の版は篩を持たない（`exchange.rs:907〜915`）ので差は表に出ないが、群 X が篩を出すと、`scalar clamp` の形は通常の行を選ぶ Lean で断られる見込みである（R40.05a の読み）。処理系の受理を広げる誤りではないが、群 X の局所確認と R50 の F-CONN で Lean が断る形として現れる。

- 案 A: 処理系の書き出し（R40.35b）が、`StandardOperatorPrecision.table` に行のある比較を精密な行の名前で出す。演算子の結果の関係を基の型で読む今の例外は、その比較について J-R40-19 の規則に置き換える。Lean は R40-L.11c の (5) で、精密な名前を `makeOpPrim` が受け、`scalar clamp` を受理し、通常の名前では断ることを `#guard` で確かめる（Lean の定義は足さない）。見込み: R40.35b +30〜45 分、R40-L.11c +30〜45 分。
- 案 B: Lean の交換の層（`makeOpPrim` か `CanonicalNames`）で、通常の比較の名前を精密な行へ写す。Lean の交換の層の変更と、その写しが受理だけを広げることの証明を要する。全ての交換の入力の Lean の判断が変わる。見込みは R40-L.11c の読みの後でないと決まらない（Lean の単位を一つ足す見込み）。
- 案 C: 比較の枝の事実で結果の篩を示す形を群 X の範囲から外し、R40.35c の入力に使わない。演算子の関係は R50 に残す。処理系が受理して Lean が断る形が、R50 の F-CONN まで見えない。
- 推す案: A。理由: 処理系の比較の型付けは精密な行（比較との同値の層）に当たるので、書き出しでその名前を出すのが処理系の実際の判断を Lean へ渡す形である。Lean には精密な行と provider が既にあり、定義を足さずに局所確認で閉じられる。案 B は Lean の交換の層の意味を全ての入力について変え、案 C は分かっている差を R50 まで見えなくする。R40-L.11c の (5) で精密な名前を `makeOpPrim` が受けないと分かったら、案 B の要否をこの判断の続きとして問う。
