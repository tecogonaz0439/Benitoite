# V10.03 のレビューの反例の再現

2026-11-30。[RV-V10.03](../../reviews/RV-V10.03.md) の重-1・中-1・中-2・中-3 の机上の反例を、旧版と今の候補の実 CLI で確かめた。担当は Claude（Opus 5.5 のサブエージェント）。手元ではビルドも試験も行わず、別機 mpgz690edgew で実行した。別機の作業の場所を `<remote>` と書く。

## 版

| 版 | コミット | 実行ファイルの SHA-256 | 作り方 |
|---|---|---|---|
| 旧版 `v0.0.13` | `71512dfb96ecce562818b8e29f375417668124cc` | `969e1f273e202cc0aacadd50cf0da855b215e056caee6444ee8f4ebaecb7006c` | `<remote>/repo` から `git worktree add -q --detach <remote>/v013 71512dfb96ecce562818b8e29f375417668124cc` で木を作り、そこで `cargo build --locked -p benitoite --bin benitoite` を実行した（debug、`CARGO_TARGET_DIR` なし、終了 0）。`--version` は `benitoite 0.0.13` |
| 今の候補 | `03538e606feed2ecf2bdad9ae090e9ee5d62f5bc` | `60d93126000c9c846b70f86ce819aeedddf720bb89bd3554d2c557f8b815dc0f` | `<remote>/v10-h06/target/debug/benitoite` を読み取りで実行した（ビルドし直していない）。別の検査（`v10-03w`）が状態ファイルに `done` を書いた後に実行した。そのとき木の HEAD は左のコミットで、`git status --short` は 0 行だった。`--version` は `benitoite 0.0.14` |

どの入力も単体のファイルで、`language` の宣言を書いていない。宣言なしの対照（`h1-control-*`・`m2-integer-direct`）が両版で受理されたので、単体のファイルでは両版とも宣言は要らない。

## 実行

入力ごとに、各版の実行ファイルで `benitoite check --report=json <入力>` を実行した。中-3 の入力では、加えて `benitoite check --deny-warnings <入力>` と `benitoite check <入力>` を実行した。台本は [run.sh](review-repro/run.sh)、要約は [summarize.py](review-repro/summarize.py)（`python3 -I` で実行）である。実行した台本は入力の場所を `<remote>/v10-probe/v1003` に固定しており、ここに置いた台本はその場所を台本のディレクトリに替えただけである。結果の要約は [summary-v013.tsv](review-repro/summary-v013.tsv) と [summary-h06.tsv](review-repro/summary-h06.tsv)、各診断の符号・文言・主位置・注記・案内は [diagnostics-v013.json](review-repro/diagnostics-v013.json) と [diagnostics-h06.json](review-repro/diagnostics-h06.json) にある。検査報告の `sources` の `contentHash` は、下に記す入力の SHA-256 と一致した。

下の結果は「終了・`complete`・診断（重さ:符号@主位置の開始の行:列-終了の行:列）」の形で書く。終了 0 は受理、終了 2 は検査の誤りである。

## 判定の要約

| 反例 | 旧版 | 今の候補 | 再現 | 案内の形の結果（今の候補） |
|---|---|---|---|---|
| 重-1 | `List.map`・`Option.map` に `Range.value`・`Range.minimum` を渡す形を受理した | E0454（関数の引数名の不一致。主位置は渡した関数値） | 再現した | レビューの案の注釈なしの lambda は E0474 で拒否された（位置引数で呼んでも同じ）。lambda の引数に `Range.CheckedInteger` を注釈した形と、引数名 `value` の補助の関数を渡す形は受理された（両版とも受理） |
| 中-1 | `Reference` と `Set` を経る二つの形を受理した | どちらも E0474（`0 < List.length(xs)` を示せない） | 再現した | `Reference[NonEmptyList.NonEmptyList[Integer]]`・`Set[NonEmptyList.NonEmptyList[Integer]]` と注釈した形は受理された（両版とも受理） |
| 中-2 | 一方の境界を固定した二つの部分適用とパイプの形を受理した | 三つとも E0478 | 再現した。パイプで直ちに適用する形も E0478 になった | 引数に注釈した lambda で包む形は受理された（両版とも受理）。E0478 の案内も lambda で包む書き方を示す |
| 中-3 | 診断なし。`--deny-warnings` でも終了 0 | W0405 の警告。`--report=json` と既定の `check` は終了 0、`--deny-warnings` は終了 2 | 再現した（効果の範囲の引数と `Scope.checkHost` の両方） | W0405 の案内は IPv4 の形（`192.0.2.1` など）で書くことを示す。書き直した形は実行していない |

### 重-1 の lambda についての所見

レビューの修正案の `lambda(value) return Range.value(checked: value) end lambda` は、今の候補で受理されない。診断は E0474 で、主位置は lambda の中の実引数 `value` である。注記は、`value` 関数の引数 `checked` が `CheckedInteger.minimum(value) <= CheckedInteger.value(value) and CheckedInteger.value(value) <= CheckedInteger.maximum(value)` を要し、既知の事実から導けないと述べる。位置引数の `Range.value(value)` にしても同じである。

一方で、引数に `Range.CheckedInteger` と注釈した lambda、注釈した関数の引数、`List[Range.CheckedInteger]` から `match` で取り出した要素は受理された。したがって、この拒否の原因は引数名ではない。期待する関数型から推論した lambda の引数の型が、`CheckedInteger` の欄の条件を持たないことによる。案内に書ける形は、引数を注釈した `lambda(value: Range.CheckedInteger) return Range.value(value) end lambda`（位置引数で呼ぶので両版で受理される）か、補助の関数である。注釈のない lambda の引数が欄の条件を持たないことが意図した挙動かどうかは、この作業では判断していない。

## 入力と結果

### 重-1 `Range` の関数を関数値として渡す

#### `h1-range-map.bnt`

反例。`List.map` の `f`（`function(value: T) -> U`）に `Range.value` を渡す。SHA-256 `6eedf6e175bf0fa3deba01db375f468aad9dfa55fefd6d872918e3f00f7ac7cc`。

```text
import Benitoite.Unofficial.Range
function values(checks: List[Range.CheckedInteger]) -> List[Integer]
  return List.map(xs: checks, f: Range.value)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0454@3:34-3:45

#### `h1-range-option.bnt`

反例。`Option.map` の `f` に `Range.minimum` を渡す。SHA-256 `167348af941dfe376293ed4223cdeea81472574b1f74cb40cad5e7a749dfee93`。

```text
import Benitoite.Unofficial.Range
function lowest(check: Option[Range.CheckedInteger]) -> Option[Integer]
  return Option.map(o: check, f: Range.minimum)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0454@3:34-3:47

#### `h1-range-map-lambda.bnt`

レビューの案の lambda（引数の注釈なし、`checked:` で呼ぶ）。旧版には `checked` がないので、今の候補のための形である。SHA-256 `bc8eb19acc80ceeb10a1805fadba6e97160cece15d4b7f24d0184bd648725a2e`。

```text
import Benitoite.Unofficial.Range
function values(checks: List[Range.CheckedInteger]) -> List[Integer]
  return List.map(xs: checks, f: lambda(value) return Range.value(checked: value) end lambda)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 2・`complete=False`・error:E0451@3:67-3:74
- 今の候補: 終了 2・`complete=False`・error:E0474@3:76-3:81

#### `h1-range-option-lambda.bnt`

同じ案を `Option.map` に当てた形。SHA-256 `aa6fc26d03d585dea1ee9ee962117b6e3e55d2d977480b366556dd484019fcfe`。

```text
import Benitoite.Unofficial.Range
function lowest(check: Option[Range.CheckedInteger]) -> Option[Integer]
  return Option.map(o: check, f: lambda(value) return Range.minimum(checked: value) end lambda)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 2・`complete=False`・error:E0451@3:69-3:76
- 今の候補: 終了 2・`complete=False`・error:E0474@3:78-3:83

#### `h1-range-map-lambda-positional.bnt`

引数の注釈なしの lambda で、位置引数で呼ぶ形（両版に共通の書き方）。SHA-256 `29497e5e02bf21bec4ad93529e2677cd44870906b777cf6854fca5b022632b96`。

```text
import Benitoite.Unofficial.Range
function values(checks: List[Range.CheckedInteger]) -> List[Integer]
  return List.map(xs: checks, f: lambda(value) return Range.value(value) end lambda)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0474@3:67-3:72

#### `h1-range-map-lambda-annotated.bnt`

lambda の引数に `Range.CheckedInteger` を注釈し、位置引数で呼ぶ形。SHA-256 `c1229f127071e6ba0faf3dd94b19e06a3dacfd288f9902e5db27a23b43634474`。

```text
import Benitoite.Unofficial.Range
function values(checks: List[Range.CheckedInteger]) -> List[Integer]
  return List.map(xs: checks, f: lambda(value: Range.CheckedInteger) return Range.value(value) end lambda)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

#### `h1-range-map-lambda-function.bnt`

引数名が `value` の補助の関数を定義して渡す形。SHA-256 `fb4f1b77d621ea023b7d457acfb7595129769cb495613bdac2ba0b2f08a9eee0`。

```text
import Benitoite.Unofficial.Range
function valueOf(value: Range.CheckedInteger) -> Integer
  return Range.value(value)
end function
function values(checks: List[Range.CheckedInteger]) -> List[Integer]
  return List.map(xs: checks, f: valueOf)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

#### `h1-range-map-hole.bnt`

穴の部分適用 `Range.value(checked: _)` を渡す形（穴は `checked` の名前を継ぐ）。SHA-256 `6fdc9b366a3169c962f08706be9b8483aaa6f44e8688387170b611af62f98cfe`。

```text
import Benitoite.Unofficial.Range
function values(checks: List[Range.CheckedInteger]) -> List[Integer]
  return List.map(xs: checks, f: Range.value(checked: _))
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 2・`complete=False`・error:E0451@3:46-3:53
- 今の候補: 終了 2・`complete=False`・error:E0454@3:34-3:57

#### `h1-control-direct-param.bnt`

対照。注釈した引数を直接渡す。SHA-256 `954fdeee6e7e18674a78b98447876cf27187a10d84e0f13fea1c7765eac203c7`。

```text
import Benitoite.Unofficial.Range
function get(c: Range.CheckedInteger) -> Integer
  return Range.value(c)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

#### `h1-control-list-match.bnt`

対照。`List[Range.CheckedInteger]` の要素を `match` で取り出して渡す。SHA-256 `d8b592859a152b01bbc457c91523b6ecc8af9c338d07e89ede68ed0cb6c20022`。

```text
import Benitoite.Unofficial.Range
function firstValue(checks: List[Range.CheckedInteger]) -> Integer
  return match checks with
    case [c, ..] -> Range.value(c)
    case [] -> 0
  end match
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

#### `h1-control-checked-result.bnt`

対照。`checkInteger` の成功値を渡す。SHA-256 `867ab681778ef9ee11c25a9fc7d0aad7c075adba66dfe41e96161e93c6573043`。

```text
import Benitoite.Unofficial.Range
function checkedValue() -> Integer
  return match Range.checkInteger(minimum: 1, maximum: 10, value: 5) with
    case Result.Ok(c) -> Range.value(c)
    case Result.Error(_) -> 0
  end match
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

### 中-1 `NonEmptyList` の値を不変の位置へ通す

#### `m1-reference.bnt`

反例。注釈なしの `Reference.new` → `Reference.get` → `NonEmptyList.head`。SHA-256 `b9c62bfbcca0ded95f8812d8f2d4fc866f7608f1f215b82320e4c8d8bb726298`。

```text
import Benitoite.Reference
import Benitoite.Unofficial.NonEmptyList
function first(xs: NonEmptyList.NonEmptyList[Integer]) -> Integer uses State
  bind r <- Reference.new(value: xs)
  return NonEmptyList.head(value: Reference.get(reference: r))
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0474@5:35-5:62

#### `m1-reference-annotated.bnt`

`bind r: Reference[NonEmptyList.NonEmptyList[Integer]]` と注釈した形。SHA-256 `e0062baed71047f528597124da8a4cd90f1a563b66a61b1cc80d063c7b17f2d1`。

```text
import Benitoite.Reference
import Benitoite.Unofficial.NonEmptyList
function first(xs: NonEmptyList.NonEmptyList[Integer]) -> Integer uses State
  bind r: Reference[NonEmptyList.NonEmptyList[Integer]] <- Reference.new(value: xs)
  return NonEmptyList.head(value: Reference.get(reference: r))
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

#### `m1-set.bnt`

反例。注釈なしの `Set.fromList` → `Set.toList` → `NonEmptyList.head`。SHA-256 `102cb61e30c62fe7b309d9dcca65211a1015e4e591dbc91701650822abb79c77`。

```text
import Benitoite.Unofficial.NonEmptyList
function first(xs: NonEmptyList.NonEmptyList[Integer]) -> Integer
  bind s <- Set.fromList(xs: [xs])
  return match Set.toList(s) with
    case [one, ..] -> NonEmptyList.head(value: one)
    case [] -> 0
  end match
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0474@5:48-5:51

#### `m1-set-annotated.bnt`

`bind s: Set[NonEmptyList.NonEmptyList[Integer]]` と注釈した形。SHA-256 `3e2eade1093df5995c889b018b29ca7dad8b33e1aec934c4625ae018db839318`。

```text
import Benitoite.Unofficial.NonEmptyList
function first(xs: NonEmptyList.NonEmptyList[Integer]) -> Integer
  bind s: Set[NonEmptyList.NonEmptyList[Integer]] <- Set.fromList(xs: [xs])
  return match Set.toList(s) with
    case [one, ..] -> NonEmptyList.head(value: one)
    case [] -> 0
  end match
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

### 中-2 `Property.integer` の部分適用

#### `m2-integer-partial-low.bnt`

反例。`Property.integer(low: 0, high: _)`。SHA-256 `5108f5ed483af32dd63e34084c1072e44770e08d0250b3c868f0c35e00b41a85`。

```text
import Benitoite.Unofficial.Test.Property
function fromZero(high: Integer) -> Result[Property.Gen[Integer], String]
  bind f <- Property.integer(low: 0, high: _)
  return f(high: high)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0478@3:13-3:46

#### `m2-integer-partial-high.bnt`

反例。`Property.integer(low: _, high: 10)`。SHA-256 `8f368695c58c81c2bc4a730bfca87affd12b8205e861422ca218b240a3adc61c`。

```text
import Benitoite.Unofficial.Test.Property
function toTen(low: Integer) -> Result[Property.Gen[Integer], String]
  bind f <- Property.integer(low: _, high: 10)
  return f(low: low)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0478@3:13-3:47

#### `m2-integer-pipe.bnt`

反例。`high |> Property.integer(low: 0, high: _)`（パイプで直ちに適用する）。SHA-256 `95034c2519b277e1f9c881ea982e5c03914013252940a69fa36438d9e9ca5388`。

```text
import Benitoite.Unofficial.Test.Property
function fromZero(high: Integer) -> Result[Property.Gen[Integer], String]
  return high |> Property.integer(low: 0, high: _)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 2・`complete=False`・error:E0478@3:18-3:51

#### `m2-integer-lambda.bnt`

引数に注釈した lambda で包む形。SHA-256 `8f011d7bb1c5ba2e2b8f1d76ead0e5adb7318c95e0caecc61da533524a3ca8a0`。

```text
import Benitoite.Unofficial.Test.Property
function fromZero(high: Integer) -> Result[Property.Gen[Integer], String]
  bind f <- lambda(limit: Integer) return Property.integer(low: 0, high: limit) end lambda
  return f(limit: high)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

#### `m2-integer-direct.bnt`

対照。全部の引数を渡す直接の呼び出し。SHA-256 `0a97b94e5b63dca2b18a45c35f4240a78c14338f24f1a73678b3c9a0701c6301`。

```text
import Benitoite.Unofficial.Test.Property
function fromZero(high: Integer) -> Result[Property.Gen[Integer], String]
  return Property.integer(low: 0, high: high)
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし
- 今の候補: 終了 0・`complete=True`・診断なし

### 中-3 IPv4 射影の IPv6 だけを書いた host の条件

#### `m3-w0405-effect.bnt`

効果の閉じた範囲の引数 `Http.Connect["::ffff:192.0.2.1", 443]`。SHA-256 `6aca638247c51e59c86077341c53516fe95fd1200572e535a70fb886a4bc4cc6`。

```text
import Benitoite.Unofficial.Network.Http
function fetch() -> Unit uses Http.Connect["::ffff:192.0.2.1", 443]
  ()
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし（`--deny-warnings` の終了 0、既定の `check` の終了 0）
- 今の候補: 終了 0・`complete=True`・warning:W0405@2:44-2:62（`--deny-warnings` の終了 2、既定の `check` の終了 0）

#### `m3-w0405-checkhost.bnt`

`Scope.checkHost` の既知のパターン `"::ffff:192.0.2.1"`。SHA-256 `9f11464ad3f14dc86d7ff938bb51d846b7ec3e3c5565d29b47c2b70053b2c76d`。

```text
import Benitoite.Unofficial.Scope
function allowed(host: String) -> Boolean
  return match Scope.checkHost(pattern: "::ffff:192.0.2.1", host: host) with
    case Result.Ok(_) -> true
    case Result.Error(_) -> false
  end match
end function
function main() -> Unit
  ()
end function
```

- 旧版: 終了 0・`complete=True`・診断なし（`--deny-warnings` の終了 0、既定の `check` の終了 0）
- 今の候補: 終了 0・`complete=True`・warning:W0405@3:41-3:59（`--deny-warnings` の終了 2、既定の `check` の終了 0）

## 主な診断の文言（今の候補）

- E0454（`h1-range-map`）: `function parameter names do not match`。注記は ``parameter 1: expected `value`, found `checked` `` である。`h1-range-option` と `h1-range-map-hole` も同じ符号である。
- E0474（`m1-reference`）: `the refinement condition is not satisfied`。`head` の引数 `value` が `0 < List.length(xs)` を要し、既知の事実から導けないと述べる。主位置は `Reference.get(reference: r)` である。`m1-set` の主位置は、`match` で束縛した `one` の使用である。
- E0478（`m2-integer-partial-low`）: `the result type depends on a fixed argument inside a function or constructor type`。案内は、穴の値を引数に取って呼ぶ `lambda ... end lambda` を書くことを示す。主位置は部分適用の呼び出しの全体である。
- W0405（`m3-w0405-effect`）: `this host pattern matches only IPv4-mapped IPv6 addresses`。`--deny-warnings` では ``treated as an error because of `--deny-warnings` `` の注記が付き、終了 2 になる。旧版はどの実行でも診断を出さない。
- 旧版の E0451（`h1-range-map-lambda` など）: ``this function has no parameter named `checked` ``。今の候補のための書き方を旧版に与えた結果であり、旧ソースの移行の根拠ではない。
