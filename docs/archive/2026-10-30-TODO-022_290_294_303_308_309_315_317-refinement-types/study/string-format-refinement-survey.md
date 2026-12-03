# 文字列の形式（正規表現・URL・パス）を篩型で表せるかの調査

調べた日: 2026-11-26
読んだ版: `m014/r50-f-int`
調査だけで、改造は行っていない（今の版の対象に加えない）。

処理系は実行していない。以下は、ソースと文書を読んで得た結論である。

## 1. 結論

**今できること**

- 篩の述語に正規表現はない。接頭辞・接尾辞・部分文字列の述語もない。
- String について書ける述語は次のとおりである（`crates/benitoite/src/typeck/refine_lower.rs` の `predicate_call`・`measure_name`、Lean の `formal/Benitoite/Release/Refinement/TermSyntax.lean` の `Pred`、`ScopeSyntax.lean` の `Measure`）。
  - 長さの measure: `String.byteLength` と `String.characterCount`。整数の線形の比較で使う。
  - 文字の範囲: `String.charactersIn(text: v, minimum: 'a', maximum: 'z')`。端点は文字のリテラルに限り、範囲は一つの閉区間だけである。「全文字が `[lo, hi]` に入る」という意味である。
  - リテラルとの等号・不等号: `v = "txt"`。
  - パスの所属: `Scope.pathMatches(pattern: "/data/**", path: v)`。パターンは起点を持たない絶対形のリテラルに限る。
  - ホストの所属: `Scope.hostMatches(pattern: "*.example.com", host: v)`。パターンはリテラルに限る。
  - これらを and・or・not で結べる。
- このため、例は「長さ」と「一つの文字区間」で近づけた上位集合、または有限個の列挙までしか表せない。
- 例外が一つある。`String{v | Scope.pathMatches(pattern: "/**", path: v)}` は「Benitoite の規則で正しい絶対パスである」ことを型で表せる。設計書 03-06 に「`/**` は根とすべての受理したパスを含む」とあるためである。ただし、この型を実際に検査してはいない。

**足せば実現できること**

- 正規表現が定数（リテラル）なら、所属も包含（部分型の判定）も決定可能である。証明書を外で作り、小さな検査器で確かめ、検査器の健全性を Lean で示す今の方式（D05）とも相性が良い。
- ただし本改造の決定 D03 と独立の制限 DET-L15 が、今回の範囲から外すことを明記している。
  - D03: 「任意の正規表現/前方一致を無制限には足さない」
  - DET-L15: 「文字列の長さ/連結だけで正規パス/URL/CIDR の所属を導かない」
- 入れるには設計者の新しい決定が要る。

**できないこと**

- 実行時に決まる正規表現（ファイルから読んで `bind` で束縛したもの）を、篩の述語に直接入れることはできない。型は静的に決まるためである。
- 代わりに取れる形は「検査済みの値」の型か、範囲の添字を Top にする形である（3 章）。

**SHA-256 の長さの訂正**

- 問いの「256 文字の16進文字列」は誤りである。SHA-256 の出力は 256 **ビット**、つまり 32 バイトで、16 進で書くと **64 文字**である。
- 出典: [RFC 6234](https://www.rfc-editor.org/rfc/rfc6234.txt) の sha.h の説明に「SHA-256 32 byte / 256 bit」とある。Benitoite の `Hash.sha256` の文書の注釈にも「(32 bytes)」とある（`crates/benitoite/src/prelude/stdlib/Hash.bnt`）。
- 一次規格の FIPS 180-4 の PDF（[NIST](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf)）は取得したが、本文を抜き出せず、該当の表は確かめていない。
- 256 文字になるのは 1024 ビットの値である。SHA-512 でも 128 文字である。

## 2. 例ごとの表

| 例 | 今の篩型 | 定数の正規表現を足した場合 | 要る述語 | 注意 |
|---|---|---|---|---|
| SHA-256（16 進） | 近似だけ。`String{v \| String.characterCount(v) = 64 and String.charactersIn(text: v, minimum: '0', maximum: 'f')}` は `:;<=>?@`・`A-Z`・`[\]^_` と逆引用符も通す上位集合。`[0-9a-f]` は区間二つの和なので書けない。**正確に書ける代替**: 値を `Bytes{b \| Bytes.length(b) = 32}` で持つ | 書ける: 全体一致の `[0-9a-f]{64}` | 正規表現の全体一致。長さとの両立には、正規表現から長さを導く組込みの補題 | `Hash.sha256` の戻り値は篩のない `Bytes` なので、`Refinement.check` で導入するか、標準の署名を変える必要がある。標準ライブラリに 16 進の符号化はない（`Encoding` は Base64 だけ）。大文字の 16 進を許すかも決める |
| 拡張子が txt・json・xml（任意の集合も同じ） | パスの値については書けない。`Path.extension` は measure ではなく、接尾辞の述語もない。拡張子そのものを値に持つなら `v = "txt" or v = "json" or v = "xml"` で書ける | 書ける: `.*\.(txt\|json\|xml)` の全体一致 | 正規表現（任意の拡張子の集合なら、選言の展開か正規表現） | 大小文字（`.TXT`）、`.tar.gz`、先頭が点のファイル（`.json` は拡張子か名前か）。`Path.extension` の意味と正規表現の意味がずれうる。Windows では NUL.txt が予約名になる、末尾の点や空白を避ける、などの規則がある（[Microsoft](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)） |
| FQDN のホスト名 | 書けない。`hostMatches` は空でない幹を持つ特定のパターン（完全一致・`*.幹`・`**.幹`）だけ。「任意の正しいホスト名」を表す普遍のパターンはない。IP なら `0.0.0.0/0`・`::/0` で全体を表せる。実行時なら `Scope.checkHost` の `CheckedHost` が字面を保証するが、篩ではなく不透明な record | 書ける: ラベルの正規表現。総長は `String.characterCount(v) <= 253` と組み合わせる | 正規表現と長さ | RFC 1035 はラベルを 63 オクテット以下、名前を 255 オクテット以下とする（[2.3.4](https://www.rfc-editor.org/rfc/rfc1035#section-2.3.4)）。255 は通信上の長さ欄を含むので、表記の上限 253 文字はそこからの導出であり、本調査では確かめていない。ラベルの 63 を `{0,61}` で正規表現に書くと DFA が大きくなる。Benitoite の規則は末尾の点・非 ASCII を拒否し、DNS の長さへの適合を保証しない（03-06）。IDN（punycode）は対象外。先頭の数字を RFC 1123 が許す点は未確認 |
| メールアドレス | 書けない | 実用の形なら書ける | 正規表現と長さ | WHATWG の HTML の `valid e-mail address` は正規表現で定義され、「RFC 5322 への意図的な違反（willful violation）」と明記されている（[HTML](https://html.spec.whatwg.org/multipage/input.html#valid-e-mail-address)）。RFC 5321 の上限は local-part 64、domain 255、path 256 オクテット（[4.5.3.1](https://www.rfc-editor.org/rfc/rfc5321.txt)）。RFC 5322 の完全な文法が正規言語か（コメントの入れ子）は未確認。どの形を採るかを型の名前で示す必要がある |
| 任意の正規表現 | 書けない | 正規表現の方言を正規言語に限れば書ける | 正規表現 | Rust の `regex` クレートは先読みと後方参照を持たない（[docs.rs](https://docs.rs/regex/latest/regex/)）。それでも `\b`、多行の `^`/`$`、Unicode の `\w`・`\d`、`(?i)` の大文字小文字の畳み込みは、形式化の負担が大きい |
| URL | 書けない。実行時の `Http.checkRequestIn` → `Http.RequestIn[H,P]` はある（4 章） | 文法の一部なら書けるが勧めない | ― | WHATWG の URL Standard は URL を状態機械のパーサで定義する（[URL](https://url.spec.whatwg.org/#url-parsing)）。正規表現で近似すると、実際の解析とずれる |
| パス（POSIX 風の絶対形） | 書ける: `String{v \| Scope.pathMatches(pattern: "/**", path: v)}`。範囲を狭めるなら `"/data/**"` | ― | 既存の `member` | 拒否するもの: 途中の `.`・`..`・空要素・余分な末尾 `/`・NUL・逆斜線（03-06）。リンクの解決や存在は保証しない。相対形は篩では書けず、At の検査（`checkPathInAt`）が要る |
| Windows のパス | 書けない | 正規表現で近似はできる | ― | Benitoite は Windows 向けの実行ファイルを配らず、WSL2 の Linux 版を使う（05-01）。区切り・ドライブ・UNC・`\\?\`・予約名・MAX_PATH の規則は OS 側の解析を要する（[Microsoft](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)） |

## 3. 定数でない正規表現の扱いの案

1. **検査済みの値の型（今の `CheckedPath` と同じ形）**
   - `Regex.checkMatch(pattern: Regex.Pattern, text: String) -> Result[Regex.Checked, …]` の形で、成功値は不透明な型にする。中身はパターンと文字列で、射影で文字列を返す。
   - 型が保証するのは「保持しているパターンに全体一致した」ことだけで、どのパターンかは型に現れない。
   - 今の機能に最も小さく足せる形である。
2. **範囲の添字 Top の形（`checkPathIn` と同じ）**
   - `Regex.MatchedIn[R]` のように、正規表現を静的な添字にする。
   - リテラルなら R をその正規表現にし、動的なら期待型か Top にする。
   - 実行時には、動的なパターンと静的な R の両方への所属を検査する。At の手順（03-06）と同じである。Top は「実行時に何かのパターンへ一致した」ことしか表さない。
3. **値を添字にする依存型の形**
   - 篩が別の変数 `p: Regex.Pattern` を参照する形である（`String{v | Regex.fullMatch(pattern: p, text: v)}`）。
   - `p` について推論できるのは同じ原子どうしの一致だけで、論理の上では未解釈の述語になる。これは D03 が除いた「一般の未解釈関数」に当たる。
   - 他言語では、Agda の標準ライブラリの `Text.Regex` に、所属の決定手続き `_∈?_`（Brzozowski の導関数による。[agda-stdlib](https://agda.github.io/agda-stdlib/master/Text.Regex.html)）がある。値と所属の証明を組（Σ 型）にして返す形が取れる。これは型の一般の機能（Σ 型）から推論した形であり、ライブラリが既製の型として提供しているかは確かめていない。
   - Scala の refined と Iron は、実行時の値を `refineV`・`RuntimeConstraint` で検査する（[refined](https://github.com/fthomas/refined)、[Iron](https://iltotore.github.io/iron/docs/reference/constraint.html)）。いずれも型引数として静的に書いた条件に対する検査であり、実行時に決まる正規表現を型にするものではない。

## 4. 既存の専用の型と、その保証

URL・パス専用の、OS ごとの差を扱う型は**ない**。`Path` モジュールは `String` を文字列として操作するだけである（`Path.bnt`、03-08）。`Url` 型はない。範囲の型は次のとおりである。

| 型 | 字面の保証 | 範囲と所属 | 保証しないもの |
|---|---|---|---|
| `Scope.PathIn[R]`（`checkPathIn`・`checkPathInAt`） | 斜線で区切る絶対形。途中の `.`・`..`・空要素・余分な末尾 `/`・NUL・逆斜線を拒否する。At は相対形・`~`・起点を実行ごとの `PathBases` で解決する | 静的な範囲 R（直接のパターンがリテラルならその範囲、未知なら Top）と動的なパターンの両方に所属する | リンクの解決、存在、ファイルシステム上の同一性、IO の許可。Windows の形は扱わない |
| `Scope.CheckedPath`・`CheckedHost`・`CheckedEndpoint` | ホスト名は ASCII の英数字とハイフンのラベル（先頭末尾のハイフン・末尾の点・非 ASCII を拒否）。小文字にそろえる。IP は正規形 | 保持したパターンへの所属 | DNS の長さの規格への適合（03-06 に明記）。名前の解決 |
| `Http.RequestIn[H,P]`（`checkRequestIn`） | http・https の URL だけ。ポートの省略は 80・443 | 実効のホストとポートの範囲 | DNS、通信の成功。URL 全体の形式は型として残らない |
| 篩の `member`（`pathMatches`・`hostMatches`） | 上と同じ字面の解析。Lean でも実行できる定義がある（`formal/Benitoite/Release/Refinement/TargetText.lean` の `parseTargetInput`） | リテラルのパターン | 同上 |

Lean の `formal/Benitoite/Scope/Domain.lean` の注釈は「文字列からの解析は形式化の外側」としている。一方、篩の層には Lean の解析器の定義がある。正規表現を足すときの前例になる。

**補足**（取りまとめが設計者に補った点）

- `Scope.PathIn`・`CheckedPath`・`CheckedHost`・`Http.RequestIn` は、どれも中身のパスや URL を `String` のまま持つ。URL を構造（スキーム・ホスト・ポート・パス・クエリ）に分けて持つ型はない。
- これらは不透明な型で、`String` の部分型ではない。検査の関数を通さないと作れない。
- `RequestIn` は URL を解析して範囲を確かめるが、解析の結果は型に残らない。取り出せるのは元の `url: String` を含む `ClientRequest` である。

## 5. 他の処理系の比較

| 処理系 | 正規表現を型にするか | 判定の方式 |
|---|---|---|
| SMT-LIB の文字列の理論 | `str.in_re`。`re.range`・`re.union`・`re.inter`・`re.comp`・`re.loop` などを持つ（版 2.7。[SMT-LIB](https://smt-lib.org/theories-UnicodeStrings.shtml)） | ソルバに任せる |
| Z3 | 所属を導関数で遅延して展開する。記号でない正規表現どうしの等号・不等号は決定手続きとする。文字列の制約と組み合わせると完全ではない。`re.loop` は境界が数値のときだけ解釈する（[Z3 guide](https://microsoft.github.io/z3guide/docs/theories/Regular%20Expressions)） | SMT |
| cvc5 | SMT-LIB の文字列の演算子をすべて支持する（[cvc5](https://cvc5.github.io/docs/latest/theories/strings.html)）。所属の完全性の記述は確認できなかった | SMT |
| Liquid Haskell | 正規表現の篩の記述は見つからなかった（未確認） | ― |
| F* | 未調査（未確認） | ― |
| TypeScript の template literal types | 文字列の和集合の組合せと、接頭辞・接尾辞の照合（`infer`）だけ（[handbook](https://www.typescriptlang.org/docs/handbook/2/template-literal-types.html)）。正規表現の型の提案 #41160 は open のまま（[issue](https://github.com/microsoft/TypeScript/issues/41160)） | 型検査 |
| Scala refined | `MatchesRegex[S]`・`StartsWith`・`EndsWith`・`Uri`・`Url`・`Uuid`・`IPv4`・`IPv6` などを持つ。リテラルはマクロでコンパイル時に検査し、動的な値は `refineV` で `Either` を返す | 正規表現どうしの含意を判定するかは未確認 |
| Scala Iron | `Match`・`StartWith`・`EndWith`・`ValidURL`・`ValidUUID` を持つ。リテラルは inline で検査し、動的な値は `RuntimeConstraint` で検査する | 同上 |
| Rust の nutype | `validate(regex = …)` で、`try_new` のとき実行時に検査する（[docs.rs](https://docs.rs/nutype/latest/nutype/)）。正規表現をコンパイル時に検査するかは文書に記載がない | 実行時 |
| Agda | `Text.Regex` に決定可能な所属 `_∈?_` がある（前掲） | 証明項 |
| Idris | 未調査（未確認） | ― |
| Lean（Mathlib） | `RegularExpression` と計算できる `rmatch`、正しさの定理 `rmatch_iff_matches'` を持つ（[RegularExpressions](https://leanprover-community.github.io/mathlib4_docs/Mathlib/Computability/RegularExpressions.html)）。`DFA` は補集合・積・和を持つが、包含の定理と正規表現から DFA への変換は、確認したページにない（[DFA](https://leanprover-community.github.io/mathlib4_docs/Mathlib/Computability/DFA.html)） | 証明 |

## 6. Benitoite に入れる場合の論点と規模

**正規表現の方言**

- 全体一致だけにし、文字区間の集まり・連結・選択・`*`・`+`・`?`・有界の `{m,n}` に限る案を推す。
- アンカーの指定、`\b`、フラグ、Unicode の分類（`\w`・`\d`）、捕獲は除く。
- `Regex.isMatch` は部分一致（「どこかに一致」）なので、篩の述語と意味を分けて名前を付けないと誤解を招く。
- 字母は Unicode のスカラー値にそろえる。Lean の `String` は `Char` の列である。

**判定と計算量**

- 所属は線形時間で判定できる（`regex` クレートは O(m·n)、Mathlib は導関数）。
- 包含 L1 ⊆ L2 は L1 ∩ ¬L2 = ∅ と同じである。DFA の補集合と積の構成、到達可能性の判定で決まる。
- 正規表現から DFA を作ると、状態数は最悪で指数的に増える。正規表現の包含が PSPACE 完全であるという通説は、一次資料で確かめられなかった（未確認）。Stockmeyer の学位論文（[PDF](https://people.csail.mit.edu/meyer/Stockmeyer-thesis.pdf)）は大きすぎて読めず、Hunt・Rosenkrantz・Szymanski（1976、JCSS 12(2)）は書誌と範囲だけを確かめた。
- 上限はステップ数の上限（D43）で数え、超えたら unknown として拒否する。

**証明書と Lean**

- 不成立の証拠は反例の文字列で示せる。`rmatch` で確かめられ、診断にも示しやすい。
- 成立の証拠には二つの方式がある。
  - 有限の模倣関係（simulation）を証明書にする。Bonchi・Pous の「bisimulation up to congruence」は NFA の等価性を判定し、作者のページは Coq での形式化に触れている（[HAL](https://hal.archives-ouvertes.fr/hal-00639716)、[付録](https://perso.ens-lyon.fr/damien.pous/hknt)）。
  - 検査器が導関数で再計算する。
- `formal/` は Mathlib に依存しない（`lakefile.toml`、`leanprover/lean4:v4.34.1`）。Mathlib を足すか、自作の定義を書くかを決める必要がある。`TargetText.lean` の自作の解析器が、自作する場合の前例である。Lean のコアと Std に正規表現があるかは未確認である。

**既存の論理との組合せ**

- 長さの事実（`characterCount(v) = 64`）と正規表現を両立させるには、正規言語の長さの集合を整数の論理へ渡す組込みの補題が要る。
- 今の `charactersIn` は `[lo-hi]*` の特別な場合なので、関係を補題で結ぶか、述語を統合するかを決める。

**実行時**

- 篩の述語に加えれば、`Refinement.check` と `if` の真の枝で絞る規則（今の `charactersIn` と同じ PredicateResponse の行）がそのまま使える。
- 実行時の判定を `regex` クレートに任せると、Lean の意味との一致は差分テストでしか確かめられない。限った方言なら自作の照合器が素直である。
- D37 は論理の中核に大きな依存を入れないことを求めている。組込み向けの構成（docs/todo の TODO-263〜265）も考える必要がある。

**診断**

- 「期待した正規表現」「既知の事実」「反例の文字列」を示せる。設計原則 4（記述量より検査と診断の明確さ）にも合う。

**規模の見立て（数字は未見積もり）**

- 述語の構成子を一つ足すと、今の `charactersIn` と同じく、構成子を数え上げるすべての箇所に触れる。目安として、Rust では 29 ファイル 104 行、Lean では 46 ファイル 93 行が `charactersIn` に触れている（2026-11-26 に `m014/r50-f-int` で数えた）。
- これに加えて新しく要るもの:
  - 方言の解析器（Rust と Lean）
  - 包含の判定の手続きと証明書の検査器
  - Lean の健全性の証明
  - 交換のテスト、診断、文書
- 0.0.14 の範囲（D03）の外なので、別の改造として扱うのが妥当と考える。

## 7. 既存の docs/todo と改造の文書の関連項目

**docs/todo**

- docs/todo の TODO-022: 篩型の本実装（0.0.14）。
- docs/todo の TODO-311: SMT で検査する一般の述語の篩型。残りは利用者の measure、未解釈関数、abstract refinement など。正規表現の個別の項目はない。
- docs/todo の TODO-026（閉じた項目）: `Regex.compile` の定数の引数を検査の時点で組み立てる（E0457・E0458）。
- docs/todo の TODO-210: Regex の繰り返す照合の一致ごとの費用。
- docs/todo の TODO-070: Web システムに要る標準ライブラリの部品の範囲。URL 型の検討はない。
- docs/todo の TODO-079: Windows で直接動く実行ファイルを含む、対応環境の拡大。
- docs/todo の TODO-059: Windows での `Process.shell`。
- docs/todo の TODO-303: 範囲のパスを基準のディレクトリからの相対で書く（0.0.14 に含む）。
- docs/todo の TODO-335: 篩型の反例の実現で、文字列の長さが片方しか分からない候補を補うか。

正規表現の篩、URL 型、Windows のパス型、メール・FQDN の型を扱う項目は見つからなかった。

**改造の文書**（本改造のディレクトリ）

- `decisions.md` の D03 と DET-L15。
- O127（String の文字範囲。各段の記録に「正規表現の一般判定を足さない」とある）。
- `study/questions-full.md` の Q01 の「Stringの一般の述語」の行。組込みの measure として個別に加えるか、案 II で扱うかを選ぶとしており、費用は未調査である。
- `study/refinement-full.md` の比較表（Scala refined の正規表現）と、918 行付近の除外の記述。

設計者の指示（2026-11-26）で、正規表現の篩を docs/todo の TODO-366、URL・ファイルパス・ホスト名の専用の型と、Scope の検査関数でそれらの型を扱うことを docs/todo の TODO-367 として足した。

## 8. 未確認の点

- 正規表現の包含が PSPACE 完全であること（一次資料を読めなかった）。
- Liquid Haskell・F*・Idris が正規表現の篩を持つか。Lean のコアと Std に正規表現があるか。
- Scala refined と Iron が正規表現どうしの含意を判定するか。nutype が正規表現をコンパイル時に検査するか。
- FIPS 180-4 の本文（RFC 6234 で代わりに確かめた）。RFC 1123 が先頭の数字を許すこと。表記の上限 253 文字。RFC 5322 のメールの文法が正規言語か。
- Benitoite の次の振る舞い。いずれもコードと設計書を読んだ推論であり、実行していない。
  - `Scope.pathMatches(pattern: "/**", path: v)` を篩に書いて受理されること。
  - 空の幹を持つホストのパターンが拒否されること。
