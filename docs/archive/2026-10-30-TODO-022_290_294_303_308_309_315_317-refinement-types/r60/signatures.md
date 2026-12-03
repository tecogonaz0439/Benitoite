# R60 の完全署名と報告の形

2026-11-26。[detail.md](detail.md) の判断 J-R60-1〜11 の設計者の決定（2026-11-26。J-R60-10 は推す案と異なる案 B）に合わせた形である。英語の文は案であり、単位の担当は既存の文言の書き方（02-10「文章の形式」、`diag/codes.rs` の既存の符号）に揃えて確定し、確定した文を results.md に書く。型と関数の名前を変える必要が出たら、担当は進めずに取りまとめへ報告する。非公開の補助の関数と型は自由に足してよい。

文言の置き場所は今のコードに揃える。診断の主文・ラベル・注記・修正案の型板は `diag/codes.rs` の表、型板に埋める値の文は型検査の `typeck/text.rs`（`mod text`）、判定の結果の種類・打ち切りの理由・実現できなかった理由の語は `proof/text.rs` の定数を `ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` で読む。理由: 判定の手続きは診断の符号を知らない（R20 の境界）ので、`proof` は語だけを持ち、診断に組み立てるのは型検査の側である。

## 1. 診断の表

### 1.1 篩の判定の拒否

`RefineVerdict::NotProved` の `ProofOutcome` から作る。`ProofReport<'a>`（`proof/outcome.rs`）の `kind`・`used`・`limit`・`source`・`version` と、`Decision` の反例・候補・打ち切りの理由を読む。証明書の木（`CertificateTree`）・節の番号・`Malformation` は人向けの文に出さない（O152・D36）。

| 符号 | 主文（案） | 注記・修正案の鍵（案） | 出す条件 |
|---|---|---|---|
| E0474 | `the refinement condition is not satisfied`（変えない） | `required`: ``the destination requires `{predicate}` ``／`position`: `required by {position}`（第1.2節）／`known`: ``known facts: {facts}``（最大 8 件。超えた分は `and {count} more`）／`counterexample`: ``counterexample: {assignments}``／`unproved`: `the known facts do not imply the condition; no counterexample was confirmed`／既存の `contravariant_slot`・`inner_slot` は保つ。help: `check`: ``check the value at runtime with `Refinement.check` and handle the failure``、`annotate`: `state the needed fact in an annotation where the value is bound` | `Decision::Refuted` は `counterexample`、`Decision::Unproved` は `unproved`。どちらも `required` と `position` を付ける。`counterexample` は元の型に属する具体値で確かめた反例だけに付け、実現できなかった候補（`UnrealizedReason` の 8 種）を反例と呼ばない（O026） |
| E0475 | `the refinement condition could not be decided within the proof steps`（変えない） | `steps`: `used {used} of {limit} proof steps for this proof query ({source}; counting {version})`／`per_query`: `the limit applies to each proof query, not to the whole function`／`function_limit`: ``the limit comes from `@proofSteps` here``（補助の位置。`LimitSource::Function(Span)` のとき）／help: `annotate`（E0474 と同じ文）、`split`: `split the condition with an explicit `if` or `match` so that each branch needs fewer steps`、`steps`: ``raise the limit with `@proofSteps(n)` `` | `UnknownReason::StepsExhausted` |
| E0481（J-R60-2 の案 A、決定済み） | `the refinement condition needs a coefficient outside the supported range` | `representation`: `coefficients are limited to signed 128-bit integers`／`steps` と同じ四項目／help: `split`、`constants`: `use smaller constants or move the large arithmetic out of the refinement` | `UnknownReason::CoefficientRepresentation`。help に `steps` を付けない |

D36 の区別のうち「未対応」は、篩に書けない形と判定の手続きが扱えない形である。前者は名前解決と篩の写しの既存の符号（E0469・E0470 など）で、R60 は変えない。後者は判定の結果では `Unproved(UnsupportedKey)` などの実現できなかった候補になるので、E0474 の `unproved` に理由の語（`UnrealizedReason::text`）を添えて未対応と分かるようにする。

`{source}` の語は `LimitSource::text()` の文を使う。`{facts}` と `{assignments}` は第1.4節の表示の共通部で利用者の名前と値に書く。

E0474 を作る 6 か所と付ける注記を次に固定する（.02）。

| 場所（開始版の行） | 今の形 | 付ける注記 |
|---|---|---|
| `typeck/context.rs` 2506（`reject_slot_call`） | 既存の注記（`contravariant_slot`・`inner_slot` など）を持つ | 既存の注記を保ち、`position` を足す。`ProofOutcome` が無いので `known`・`counterexample`・`unproved` を付けない |
| `typeck/context.rs` 3224（位置の引けなかった呼び出しの最初の義務） | 既存の注記を持つ | 2506 と同じ |
| `typeck/context.rs` 3247（文脈に無い局所を除けない） | 注記なし | `required`・`position` と、局所が呼び出しの外で見えないことを述べる注記（`absent_local`）。`unproved` を付けない |
| `typeck/context.rs` 3402（義務の文脈を作れない） | 注記なし | 3247 と同じ |
| `typeck/context.rs` 3643（判定の結果） | 注記なし | 上の表の全て |
| `typeck/solve/layers.rs` 822（隠れた層の衝突） | `HIDDEN_LAYER_CONFLICT` | 保つ。`position` を足す |

### 1.2 行き先の位置の語

`position` の `{position}` は、義務を作った位置から決める。F3 の位置（O069）は E0474 と E0401 で同じ語を使う。

| 位置 | 文（案） |
|---|---|
| 呼び出しの引数 | ``argument `{name}` of `{function}` `` |
| 関数の結果 | ``the result of `{function}` `` |
| 束縛の注釈・定数の注釈・return | 既存の `because_bind_annotation`・`because_const_annotation`・`because_return` の文 |
| record の欄・構成子の引数 | ``field `{field}` of `{record}` ``・``argument {index} of constructor `{constructor}` `` |
| 関数型の引数の中（反変） | `a parameter of the function type, which is checked in the opposite direction`（`contravariant` の注記として足す） |
| 不変の型引数（Reference・Fail・Map の鍵・Set の要素など） | ``the type argument of `{type}`, which must be equal`` |
| 関数型の効果の行（`uses E` の位置） | ``the effects of the function type, which must cover `{effect}` `` |
| ハンドラの節・resume | 既存の `because_resume`・`because_handle` |

### 1.3 新しい警告

| 符号 | 主文（案） | ラベル・注記・修正案（案） | 出す位置 |
|---|---|---|---|
| W0405 | `this host pattern matches only IPv4-mapped IPv6 addresses`（D69 の文） | ラベル: `matches only ::ffff:0:0/96`／note `rejected`: `a target with an IPv4-mapped IPv6 address is rejected as an invalid target, so no request can use this pattern`／help `ipv4`: `to allow an IPv4 address, write it in IPv4 form, such as `192.0.2.1``。自動修正は付けない | 元指定の span に一度。元指定は effect の範囲引数（`uses Http.Connect["::ffff:192.0.2.1", 443]`）、値型の範囲（`Http.RequestIn["::ffff:192.0.2.0/120", 443]` など、範囲付きの標準型の添字）、動的な条件の定数（`Scope.checkHost`・`Scope.checkEndpoint`・`Http.checkRequestIn` の pattern に渡したリテラル・定数） |
| W0406 | `this path pattern and target use different path bases`（D62 の文） | ラベルは `different path base`。注記 `bases` は所属が実行時の起点に依ることを示し、`outside` はどの起点でも不所属であることを示す。修正案 `explicit` は pattern の側だけに起点を書くよう案内する。例は cwd からの相対対象に対する `{cwd}/data/**` である。対象の `{名前}` は起点の指定にならないと明記し、自動修正は付けない | 直接の At の呼び出しの target の span。pattern の位置を補助に置く |

W0405 は Lean の `IPPattern.MappedOnly`（正規で、`::ffff:0.0.0.0/96` が条件全体を覆う）と同じ条件で判定する。W0406 は Lean の `PathBasesDiffer` と同じく、両方の起点が確定して異なるときに出す。Top・絶対形・`{secrets}` の pattern と絶対形の target は起点を持たないので含めない。

2026-11-27 の設計者の答えにより、起点が異なり、全ての有効な σ で不所属（`OutsideAllEnvs`）の組にも W0406 を出す。この組には注記 `outside` を付ける。E0462 の適用を広げる変更は R60 に含めない（docs/todo の TODO-373）。対象の `{名前}` で始まる字面の扱いも変えない（docs/todo の TODO-374）。

計画の `bases_differ(&RangeExpr, &TargetInput)` は、実装では同じ判定を行う非公開の `path_bases_differ(&RangeExpr, &TargetInput)` とした。呼び出し側が使う `path_base_difference(&str, &str)` は、字句の解析と注記の選択に必要な不所属の判定も行う。

### 1.4 表示の共通部（.01）

| 対象 | 今の表示 | 改める表示（案） |
|---|---|---|
| 篩の述語の項 | 内部の形（`#1`・`#44`・`constructor_is`） | 利用者の束縛名・欄名・標準の判定の関数名（`Shape.isCircle(v)`） |
| 範囲変数 | `File.Read[rvar 0]`（外の関数と節の変数が同じ） | 宣言の名前（`File.Read[R]`）。外の関数の範囲変数と節の範囲変数が同じ名前なら、節の変数に節の操作名を添えて区別する（書き方は .01 で決め、results.md に書く） |
| 反例の値 | — | 変数ごとに `name = value`。値は Show と同じ書式で、4096 バイトの上限と逃がしを保つ |

表示の変更は J-R60-10 の案 B により `Ty::show` の全ての読者に及ぼす。表示の関数は一つのままとし、診断・実行時の値（`ir/desugar/refinement_check.rs` の `CheckError.expected`）・生成物（`cli/tools/skill/generate.rs`・`examples/derive_inventory/mod.rs`・`external/check.rs`）が同じ書式を使う。03-06 の「`expected` は診断と同じ書式の期待型の表示」をこの形で保つ。実行時の値の追随は .01b、生成物の追随は .01c が受け持つ。

### 1.5 E0519 の人向けの文と注記の鍵（.11a、J-R60-3 の案 B）

E0519 の注記の鍵の全てについて、人向けの文と `data`（第4節）への写しを決める。

| 鍵 | 今の文の要点 | 改める人向けの文（案） | `data` の欄 |
|---|---|---|---|
| ラベル | `` `{effect}` is not covered by `{expected}` ``（効果の上限と必須の判定で共用） | 効果の被覆は今のまま。必須の判定用の型板を分ける: `the annotated scope does not cover the checked scope` | — |
| `scope_check`・`scope_projection`・`scope_widen` | 「contract (requiredUpperBound) … Scope rule (knownUpperBound) ({reason})」 | ``the annotated scope for this check (`{required}`) does not cover the scope selected for the call (`{known}`)``（射影・拡大も同じ形） | `scope.required`・`scope.known`・`scope.reason`・`scope.role` |
| `scope_rule` | 規則の説明に `requiredUpperBound`・`knownUpperBound` | 普通の語で同じ規則を述べる | — |
| `scope_numbering`・`scope_budget_legacy`・`scope_budget_at`・`scope_numbering_help`・`scope_budget_help` | 予算と番号付けの停止 | 文は保ち、内部の語を除く | `scope.budget` |
| `atomic`・`uncovered`・`unknown` | 「(requiredUpperBound)」「(knownUpperBound)」の句 | 句を除いた文 | `scope.reason` |
| `uncoveredAtom`（`typeck/text.rs` の `SCOPE_UNCOVERED_ATOM`） | `uncoveredAtom: File.Write["/data/**"]` | ``the effect `{atom}` is not covered`` | `scope.uncoveredAtom` |
| `reason`・`requiredUpperBound`・`knownUpperBound`・`source` の欄名付きの注記（02-10 の【決定】の補足欄） | `reason: notCovered` など | 理由の語を文にする（`notCovered` → `the annotated scope does not cover it`、`unknownSource` → `the scope of this value is not known here`、`budgetExceeded` → 予算の注記）。上限は ``the scope selected for this call is `{scope}` `` | `scope.reason`・`scope.required`・`scope.known`・`scope.source` |
| `scope call: {definition} at surface preorder {n}`（`typeck/text.rs` 134〜135 行）・`successful check in {definition} at surface preorder {n}`（190 行） | 内部の定義名と先行順の番号 | ``in `{name}` ``（利用者の定義名。主モジュールの空の名前による先頭の点を付けない） | `scope.definition`・`scope.surfacePreorder` |
| `declared`・`scopes`・`top`・`top_write`・`top_endpoint`・`scope_unknown`・`scope_check_unknown`・`scope_coverage` | help と補助の位置 | 内部の語が無ければ変えない（.11a で一件ずつ確かめる） | — |

02-10 の E0519 の【決定】（補足欄を欄名付きの注記として出し JSON の `notes` にも同じ内容を残す、という段落と欄の表、補足欄の順序の文）は、この表の形に改める（.22）。

## 2. 検査報告の欄（J-R60-1 の案 A）

`checkReport` の `schemaVersion: 1`、`testCheckReport` の 1・2、`--version=json` の `formats` は変えない。足す欄は任意の欄であり、06-01 の「無視しても意味が変わらない任意欄の追加は同じ版でよい」に当たる。旧版の報告に欄が無ければ、受け手は今までどおり `bounds` を読む。

### 2.1 `bounds` の起点付きの原子

`Effects.bounds` の各原子のうち、範囲が `RangeExpr::Based` か `RangeExpr::Secrets` のものは `{"name": …, "scope": {"kind": "all"}}` とする。06-01 の「範囲が未知なら Top」と同じく、宣言より広い保守的な表示である。`expanded` は変えない。`aggregateEffects` も同じ Effects の形なので同じ扱いにする。

### 2.2 `contracts`（版 1）

Target（main の報告は `targets[0].main`、test の報告は `tests[]` の各項目）の `effects` と並べて置く。`aggregateEffects` には置かない（`aggregateEffects` は main の Effects の写しであり、原子の出どころは Target の `contracts` で読む）。

```json
{
  "contracts": {
    "version": 1,
    "basis": "declaredUpperBound",
    "atoms": [
      {
        "name": "File.Read",
        "written": "data/**",
        "scope": {"kind": "basedPathTree", "base": "root", "path": "data"},
        "observed": {"at": "check", "path": "/home/u/project/data"},
        "origins": [{"kind": "uses", "location": {"file": "main.bnt", "start": {"line": 1, "column": 30, "offset": 29}, "end": {"line": 1, "column": 49, "offset": 48}, "label": ""}}]
      },
      {
        "name": "Console.Write",
        "written": null,
        "scope": {"kind": "all"},
        "observed": null,
        "origins": [{"kind": "file", "location": {"file": "main.bnt", "start": {"line": 1, "column": 1, "offset": 0}, "end": {"line": 1, "column": 22, "offset": 21}, "label": ""}}]
      }
    ]
  }
}
```

| 欄 | 値 |
|---|---|
| `scope.kind` | 06-01 の四種（`all`・`pathExact`・`pathTree`・`endpoint`）に、`basedPathExact`・`basedPathTree`（`base` は `root`・`cwd`・`home`・`work`・`tmp`、`path` は起点からの要素を `/` でつないだ文字列。`.` は空文字列）と `secrets` を足す。`contracts` は版 1 で導入する欄なので、種類は最初からこの七種である |
| `written` | 原子に対応する範囲引数の元の字句。文字列は引用符と raw の接頭辞を除き、エスケープを含む元の内容を残す。他の要素は元の字句を残す。複数の要素はソース順にコンマと空白で区切る。範囲引数の無い原子と `IO.All` の展開は null |
| `observed` | check の時点の解決。`root` は入口のルートディレクトリ、`cwd` と `home` は check の起動の時点の値で解いた絶対パス。`work`・`tmp`・`secrets` は check に登録が無いので `{"at": "check", "unresolved": "notRegistered"}`。絶対の範囲と `all` は null。run の固定値は R70 の実行前の確認が示し、この欄は run の値を保証しない（D58） |
| `origins` | `uses`（関数の `uses`）・`file`（ファイル単位の宣言）・`ioAll`（`IO.All` の展開。位置は `IO.All` を書いた位置）。同じ原子が複数の宣言から来れば全てを並べる |

依存のパッケージの関数の契約の起点付きの範囲も、入口のルートディレクトリから解く（O095、D53）。`contracts` は入口の契約だけを出すので、依存の範囲は入口の契約に現れた場合だけ現れる。

J-R60-4 は案 A に決まったので、本体の範囲付きの値の流れ（検査・拡大・渡し先）は出さない。D36 の四項目のうち「宣言」だけを出す再解釈であることと理由を 06-01 に書く（.22）。

### 2.3 `proofSteps`

main の検査報告では報告全体と Target に置く。型検査に着手しなかった検査では null とし、着手した検査で葉が一件もない場合は件数 0 の集計を置く。

```json
{
  "proofSteps": {
    "counting": "proof-steps-v1",
    "limit": {"value": 100000, "source": "default"},
    "packages": [{"package": "textkit", "limit": {"value": 20000, "source": "dependencyPackage"}, "conditions": {"total": 3, "proved": 3, "refuted": 0, "unproved": 0, "stepsExceeded": 0, "representation": 0}}],
    "functions": [{"symbol": "parse", "location": {"…": "…"}, "limit": {"value": 200000, "source": "function"}}],
    "conditions": {"total": 12, "proved": 11, "refuted": 0, "unproved": 0, "stepsExceeded": 1, "representation": 0},
    "maxUsed": 100000,
    "measures": {
      "inputNodes": {"unit": "node", "total": 5120, "maxPerQuery": 640},
      "generatedConstraints": {"unit": "constraint", "total": 880, "maxPerQuery": 210},
      "appendedFacts": {"unit": "fact", "total": 1400, "maxPerQuery": 300},
      "certificateNodes": {"unit": "node", "total": 960, "maxPerQuery": 180},
      "branches": {"unit": "branch", "total": 44, "maxPerQuery": 12}
    }
  }
}
```

| 欄 | 定め |
|---|---|
| `limit` | 入口のパッケージの上限（入口のモジュールの関数に効く値）と出どころ |
| `packages` | 依存のパッケージごとに、そのパッケージの関数に効いた上限と出どころ、条件の件数。U09 の案 A により、依存の `package.bnt` に値があれば `dependencyPackage`、無ければ入口の値（`commandLine`・`entryPackage`・`default`）を写す。R60 の時点では依存の設定を読む経路が無いので、全て入口の値と同じになる（R70 が読む） |
| `functions` | `@proofSteps` を持つ関数ごとの上限。入口と依存の両方の関数を並べ、依存の関数には `package` を足す |
| `conditions` | 入口のパッケージのモジュールの、葉の問い合わせ一つを一件とした件数（2026-11-21 の決定。条件ごとの合計の使用数は R70 が足す）。標準ライブラリは処理系が篩の義務を作らないので数えない |
| `source` | `LimitSource` の五値（`function`・`commandLine`・`entryPackage`・`dependencyPackage`・`default`）の名前。R60 の時点で作れるのは `function` と `default` だけで、`commandLine`・`entryPackage`・`dependencyPackage` は R70 が CLI と設定から作る |
| `measures` | `ProofMeasures` の 5 欄（O025）。`total` は全ての問い合わせの累計、`maxPerQuery` は一つの問い合わせの値の最大（現在値）。`inputNodes` は入力の走査、`generatedConstraints` は生成した制約の累計（使わなかったものを含む）、`appendedFacts` は枝の facts へ足した要素の累計（取り消したものを含む）、`certificateNodes` は最終の証明書の節の数、`branches` は探索した枝の数。`maxUsed` は steps の使用数の最大 |

### 2.4 `limits`

```json
{"limits": {"maxCallStack": {"value": "1GiB", "bytes": 1073741824, "source": "default"}, "wasmMemory": {"value": "64MiB", "bytes": 67108864, "source": "default"}, "wasmFuel": {"value": 10000000000, "source": "default"}, "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}}}
```

`check` は `--max-call-stack` を受け付ける（`cli/mod.rs` の 161 行の使い方と 384〜386 行の読み取り）ので、`maxCallStack` の `source` は `commandLine`・`entryPackage`（R70）・`default` を取る。`check` は wasm の三つのオプションを受け付けないので、wasm の `source` は `entryPackage`（R70）か `default` になる。`value` は 06-01 の CLI の値と同じ字面、`bytes` は大きさの整数である。燃料は大きさでないので `bytes` を持たない。

### 2.5 test と doc の報告（.16）

`testCheckReport` 版 1 の各 `tests[]` に `contracts` を、Target に `proofSteps` と `limits` を置く。型検査に着手しなかった入口の `proofSteps` は null とする。版 2（`--doc`）は 06-01 のとおり空の Effects と `tests: []` を返すので、`contracts` を置かない。

## 3. Rust の署名（案）

| 場所 | 署名 | 単位 |
|---|---|---|
| `typeck/text.rs`（追加） | `pub(crate) fn refine_failure(builder: DiagBuilder, outcome: Option<&ProofOutcome>, site: &RefineSite, names: &DisplayNames) -> DiagBuilder`（`ProofOutcome` の無い 4 か所は `None`） | .02〜.04 |
| `typeck/text.rs`（追加） | `pub(crate) struct RefineSite { pub span: Span, pub position: RefinePosition }`、`pub(crate) enum RefinePosition { Argument { function: String, name: String }, Result { function: String }, Field { record: String, field: String }, ConstructorArgument { constructor: String, index: usize }, Annotation(ReasonKind), Contravariant(Box<RefinePosition>), Invariant { ty: String }, EffectRow { effect: String } }` | .02・.05 |
| `types/mod.rs` の表示（既存の `TyNames` を広げる） | `pub fn pred_text(pred: &Pred, names: &DisplayNames) -> String`、範囲変数の表示名の表 `DisplayNames::range_var(&self, var: RangeVar) -> &str`。J-R60-10 の案 B により表示の目的を分けない（診断・値・生成物で同じ関数） | .01 |
| `types/scope/warnings.rs`・`typeck/scope/warnings.rs` | `pub(crate) fn mapped_only(pattern: &HostPattern) -> bool` と元指定の判定は `types::scope` に置く。起点差は第1.3節の `path_bases_differ` と `path_base_difference` を使う | .09・.10・BC-fix |
| `cli/inspection.rs` | `function_contract` は原子の出どころと字句を組み立てない。報告だけが `contract_atoms(checked: &CheckedProgram, contract: &FunctionContract) -> Result<Vec<ContractAtom>, InternalError>` を呼ぶ。`ContractAtom.written` は範囲要素の位置を持ち、報告でソースから字句を取る。`EffectSummary::value` の `bounds` と `--allow-effects` の名前の照合は変えない | .13・.14・BC-fix |
| `cli/check_report.rs` | `contracts_value` は検査済みプログラムとソースの表を受け取り、AST を破棄する前に報告用の値を作る。`proof_steps_value(summary: &ProofStepsSummary, sources: &SourceTable) -> Result<Value, InternalError>` は `checked_proof_steps_value` から呼ぶ。`limits_value(limits: &EffectiveLimits) -> Value` は従来どおり | .14・.15・BC-fix |
| `pipeline.rs` の検査の結果 | `CheckResult.proof_steps` は型検査が採った試行と経路の葉から集計する。クレート内の `typecheck_started` で未着手と件数 0 を区別する | .15・BC-fix |
| `diag/mod.rs`・`diag/render.rs`（J-R60-3 の案 B） | `Diagnostic` に `pub data: Option<DiagData>` を足す。`DiagData` は機械向けの値の型付きの enum（今は `Scope(ScopeData)` だけ）とし、JSON の描画だけが読む。文章の描画は読まない | .11a |

`CheckObservation` は check の時点の root・cwd・home を一度だけ読んで持つ。`runtime::run` の `PathEnv` の固定（実行ごとに一度）と同じ解決関数を使い、check のために別の解決の規則を作らない。大域の可変状態を足さない。

## 4. 診断の JSON の機械向けの欄（J-R60-3 の案 B）

公開の診断 JSON（JSON Lines と検査報告の `diagnostics`）では、E0519 のオブジェクトにだけ `data.scope` を置く。文章の形式には出さず、E0519 の主文にも理由の名前を付けない。`schemaVersion` と `--version=json` の `formats` は変えない。

```json
{"kind": "check", "code": "E0519", "message": "…", "data": {"scope": {"role": "check", "reason": "notCovered", "definition": "sample", "surfacePreorder": 0, "required": [{"kind": "pathExact", "path": "/data/in"}], "known": [{"kind": "pathTree", "path": "/data"}], "uncoveredAtom": null, "source": "literalConditions", "budget": null}}}
```

| 欄 | 値 |
|---|---|
| `role` | `check`・`projection`・`widen`（Scope の必須の判定）、`effect`（効果の被覆）、`admission`（範囲付きの呼び出しの許容） |
| `reason` | `notCovered`・`atomicCoverOnly`・`unknownSource`・`budgetExceeded`・`undeterminedRange`。`undeterminedRange` は `role: admission` で、Top にせず範囲引数が決まらないとして断ったことを示す |
| `definition` | 定義の利用者向けの名前。主モジュールでは先頭の点を付けない。実装のメソッドも `project` または `Module.project` のように名前だけを書き、内部の鍵を出さない。Scope の必須の判定以外では null |
| `definitionKind` | 実装のメソッドの場合だけ `implementMethod` を置く。それ以外では欄を置かない |
| `surfacePreorder` | 表層の先行順の番号。番号付けが止まった定義と、Scope の必須の判定以外では null |
| `required`・`known` | 範囲の配列。閉じた範囲は第2.2節の `contracts.atoms[].scope` と同じ構造で書く。Top の要素は `{"kind":"all"}` とし、配列自体が分からない場合だけ欄の値を null にする。範囲変数は `{"kind":"variable","name":"R"}` とする。節が束縛した変数に同名の変数がある場合は、その節の操作名を `operation` に加える（例 `{"kind":"variable","name":"R","operation":"fetch"}`） |
| `uncoveredAtom` | 効果の被覆で覆われなかった原子の表示。それ以外は null |
| `source` | `literalConditions`・`unknownConditions`・`noProvenance`・`numberingStopped`・`analysisBudget`・`effectFlow`・`successfulCheck`。出どころが分からなければ null |
| `budget` | 超えた予算の配列。各要素は `analysis`（`at`・`legacy`・`numbering`）、`resource`（`operations`・`items`・`events`）、`scope`（`whole`・`body`）、`limit`（整数）を持つ。超過がなければ null |

`known` は局所の規則が選んだ上限を示す。由来が分からないか予算を超えて規則が Top を選んだ場合も、配列の要素は `{"kind":"all"}` である。Top を選んだ理由は `reason` と `source` で区別する。範囲を決められず呼び出しの許容を断った場合など、範囲の配列自体がないときは null のままである。

R60.11b の読者は次の欄へ移す。判定の期待も新しい構造で書き、人向けの範囲の表示を再解析しない。

| 読者 | 今読む文 | 移し先 |
|---|---|---|
| `scripts/check/formal_plan.py::_whole_budget_diagnostic` | `whole operations limit` | `data.scope.budget` が配列なら、同じ要素の `scope: whole` と `resource: operations` を照合する |
| `formal/tests/test_range_rejections.py` | `reason: `・`scope call: .sample at surface preorder N`・`knownUpperBound: ` | `data.scope.reason`・`definition`・`surfacePreorder` と `known` の構造を読む。Top の要素は `{"kind":"all"}` とし、配列自体の null と区別する。実装のメソッドは `definition` と `definitionKind` で照合する。範囲変数は `name` を照合し、同名の節の変数を区別するときは `operation` も読む |
| `formal/tests/test_range_sources.py` | 公開の CLI の報告の `notes` の `reason: ` | 同じ報告の `data.scope.reason` を読む。入力源は変えない |
| Rust の lib と統合テスト | 注記の文や主文の末尾の理由 | この処置で移し替え済み。機械の値は `data.scope`、人向けの文は新しい文で照合する |

## 5. 拒否の理由の対応表（.21）

処理系の拒否の符号と、Lean の実入口の拒否の理由（`CheckError` の構成子と受理の段の理由）を一行ずつ対応させる。`formal-check` の表示と F-CONN の承認済みの期待の `rustDiagnostic` はこの表の語を使う。

| 欄 | 内容 |
|---|---|
| `rustCode` | `E0474` など |
| `rustReason` | E0519 なら第4節の `reason`（`undeterminedRange` は受理の段に対応せず `noLeanCounterpart`）、篩の判定なら `refuted`・`unproved`・`stepsExceeded`・`representation` |
| `leanReason` | Lean の拒否の理由の名前（受理の段の `unknownSource`・`notCovered`・`budgetExceeded`、checker の `CheckError` の構成子） |
| `relation` | `same`（同じ理由）・`rustNarrower`（処理系が狭い既知の差）・`noLeanCounterpart`（Lean に対応が無い処理系だけの拒否。例: 構文の誤り） |

表の置き場所は `crates/benitoite/tests/desugar_export/` の固定期待とし、.21 が開始版の F-CONN の承認済みの期待 443 行の符号を全て覆うことを自己検査で確かめる。

C16 の Rust の拒否の行は、`rust.code`・`location` が null の行（通常の全件の書き出しの `excluded`）を含めて、元の診断 JSON（ゴールデンの `.diag.json` か CLI の報告）の符号と一次位置に結び付ける。結び付けの表は入力の鍵・元の診断 JSON の参照（パスと SHA-256）・符号・一次位置・C16 の理由を持つ。R50-L.12 の採否・前提・理由・比較不能の台帳の各行も、同じ鍵で結ぶ。
