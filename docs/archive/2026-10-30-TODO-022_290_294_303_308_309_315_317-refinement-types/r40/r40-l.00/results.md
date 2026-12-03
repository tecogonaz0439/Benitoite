# R40-L.00 読みの結果

2026-11-19。B_WORK と確認時の HEAD はともに `58d6d5afd839c4daaf27a363748af1bb0456718a`。作業木は `<repo>`、ブランチは依頼で指定された `m014/r40-lean` である。ブランチを切り替える操作はしていない。

## 1. 作成した文書と結論

作成したのは [reading.md](reading.md) と本書だけである。`formal/`・処理系・計画・署名の文書は変えていない。git の書き込み操作、`lake`、Cargo、全比較は実行していない。

`checkLength` は A1b の案 (i) を選び、精密な `List.length`（p262、`r = L(xs)`）を R40-L.03a で先行させる。`checkInteger` は既存の `%Integer.less.refined`（p405）・`%Integer.greater.refined`（p407）を使う比較の枝の方式とする。現在の通常名を呼ぶ本体の型を変更するだけでは足りない。

`checkIndex` は方式が未確定である。通常の `List.get`（p259）の Some の枝には添字の境界の契約が無い。成功枝に `List.length` を足す案は、長さが Integer に収まらない List で従来の成功を停止へ変える。構築した record 全体を既存の `Refinement.check`（p392）へ渡す代案と、その Error の意味・必要な補題を reading.md 第4節へ記した。三本全ての本体方式の確定という完了条件は、全て済みとはしない。

## 2. 完了条件の照合

| 完了条件 | 結果 | 確認のコマンド・出力又は保存箇所 |
|---|---|---|
| 三本の本体の方式を書く | 一部。checkInteger・checkLength を選択。checkIndex は不足と代案を記録し、確定を保留 | 下記 C1〜C4。reading.md 第1〜4節 |
| 要る組込みの精密な行の名前を書く | 済み。選択した二本に必要な p262・p405・p407 と、checkIndex の不足する契約を記録 | C2 の p262・p405・p407 の出力。reading.md 第1節・第4節 |
| 案 (i) なら R40-L.03a を R40-L.01a1 の前に置く | 済み。既存の計画と同じ順を本単位の引き継ぎに明記 | C5。reading.md 第5節 |
| 依頼の写しと文書の照合 | 内容の食い違いなし。触る文書は取りまとめの補足を優先 | units-lean.md 冒頭と R40-L.00、detail.md A1b、judgments.md「設計者の回答」を読んだ。環境の差は C6 |
| Lean のビルド・A-L・実入口の局所確認 | 未実施。読むだけの単位として対象外 | checks.md 第8節の R40-L.00 の例外と今回の補足に従う |

### C0 基準

```sh
rtk proxy git log -1 --format='%H %s'
```

終了0。出力:

```text
58d6d5afd839c4daaf27a363748af1bb0456718a R40-plan: record the designer's answers and the plan approval
```

### C1 現行の本体と List.get の署名

```sh
rtk proxy sed -n '1,165p' formal/Benitoite/Release/Refinement/StandardOrdinaryCoreProgram.lean
rtk proxy sed -n '60,64p' formal/Benitoite/Release/Refinement/StandardOrdinaryListBodies.lean
```

各終了0。前者の出力では `.checkInteger`・`.checkLength`・`.checkIndex` の本体と、篩の無い `rangeResult`・`lengthResult`・`indexResult` を読んだ。後者の署名の行をそのまま写す:

```lean
def getSignature : PrimSig :=
 ⟨[TypeCtx.valueParam],0,["xs","i"],[.list (.tvar 0),.base .integer],.data "Option" [.tvar 0],Eff.empty,(fun _ ts => ts.length=1),.pure,none,[],.untargeted⟩
```

### C2 合成表が読む組込みの行

```sh
rtk proxy rg -n '^  \| \.p(259|262|405|407) =>' formal/Benitoite/Release/Refinement/StandardModelSignatures.lean
```

終了0。出力:

```text
800:  | .p259 => "List.get"
803:  | .p262 => "List.length"
947:  | .p405 => "%Integer.less.refined"
949:  | .p407 => "%Integer.greater.refined"
1330:  | .p259 => source8
1333:  | .p262 => source9
1477:  | .p405 => StandardOperatorPrecision.table signatureBase
1479:  | .p407 => StandardOperatorPrecision.table signatureBase
1793:  | .p259 => (source8.sig "List.get").get (by rfl)
1796:  | .p262 => (source9.sig "List.length").get (by rfl)
1942:  | .p405 => StandardOperatorPrecision.Entry.signature (.order .integer64 .lt)
1944:  | .p407 => StandardOperatorPrecision.Entry.signature (.order .integer64 .gt)
```

`source8`・`source9` の定義、`StandardListRemainingResponse.API.result`・`API.signature`、`StandardListResponse.API.result`・`Relation`・`relation` も読んだ。精密な整数比較が既に表にあることと、長さの精密な行はまだ無いことを区別した。

### C3 三本の公開の本体の参照先

```sh
rtk proxy rg -n '^  \| \.b(016|020|025) =>' formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean
```

終了0。出力の definition の三行:

```text
425:  | .b016 => (StandardOrdinaryCoreProgram.program.defs "Range.checkInteger" : Option Def).get (by rfl)
429:  | .b020 => (StandardOrdinaryCoreProgram.program.defs "Range.checkLength" : Option Def).get (by rfl)
434:  | .b025 => (StandardOrdinaryCoreProgram.program.defs "Range.checkIndex" : Option Def).get (by rfl)
```

`PublicNames.safeEntries` と `S/CheckAccept.lean` の `checkProgramAccepted` も読んだ。三本の精密な契約が公開の実入口で使われるという証拠はまだ無く、四条件は後続に残す。

### C4 長さの停止条件

```sh
rtk proxy sed -n '30,34p' formal/Benitoite/Release/Refinement/StandardCollections.lean
```

終了0。出力中の言明:

```lean
theorem countReply_stop (n : Nat) :
    countReply n = .err "length does not fit Integer" ↔ Benitoite.Release.max64 < (n : Int) := by
```

`StandardListRemainingResponse.at?`（149行）と現行の Some の本体を合わせて読んだ。長さが `max64` を超える List と小さい有効な添字の組み合わせは、型にも `at?` の条件にも排除されていない。これは定義からの比較であり、大きな List や数の具体値の評価は行っていない。

### C5 作業順

```sh
rtk proxy rg -n 'A1b|^## 7|^### 7' docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md
```

終了0。出力の363行に次の順がある:

```text
R40-L.00（`checkLength` の本体の方式の読み）→ R40-L.03a（`List.length` の精密な行。A1b の推す案 (i)）→ R40-L.01a1 → .01a2 → .01b → .01c
```

units-lean.md の R40-L.01a1 の依存にも `(i) なら R40-L.03a` がある。順序を変える計画ファイルの編集は不要である。

### C6 環境の差

```sh
rtk proxy python3 -B - <<'PY'
from pathlib import Path
p = Path('formal/.lake')
print('formal/.lake is_symlink:', p.is_symlink())
print('formal/.lake is_dir:', p.is_dir())
print('formal/.lake entries:', ', '.join(sorted(x.name for x in p.iterdir())) if p.is_dir() else '(none)')
PY
```

終了0。出力:

```text
formal/.lake is_symlink: False
formal/.lake is_dir: True
formal/.lake entries: build
```

「formal/.lake が無い」という補足との違いである。ビルドの成否を示すものではなく、ビルドを行わない指示はそのまま守った。

## 3. build・公理・言明・弱化の監査

| 項目 | 結果 |
|---|---|
| `lake env lean`・既定の `lake build` | 未実施。終了状態・外側の時間・最大常駐量は該当なし。`/usr/bin/time -l` による build の計測も対象外 |
| W-L の work と dry-run | 未実施。checks.md 第8節が R40-L.00 を除いているため |
| A-L の `#print axioms` | 未実施。Lean の追加・変更が無く、axioms.lean も作っていない |
| 公理・信頼条件・主な言明 | 追加・変更なし。全体系の公理依存を実行して再監査したという意味ではない |
| 篩の条件・引数・戻り値 | ソース・signatures.md の変更なし。checkIndex の不足を、篩の削除・Top 化・追加仮定で埋めていない |
| テストの作成時の関門・完全名の存在と成功の確認 | 対象外。テストの作成・変更・レビューをしておらず、Rust のテストも実行していない |
| sandbox の既知のネットワーク失敗 | 未実施。該当する試験を起動していない |
| `formal/` の控え patch | 作成なし。Lean の変更が無いことを差分で確認する。補足の二文書だけを書く範囲を守った |

## 4. 差分と文書の確認

次の最終確認を実行した。新規の Markdown は通常の `git diff` の対象に入らないため、二文書そのものの UTF-8・末尾改行・行末空白・相対リンクの確認も別に行った。

```sh
rtk proxy git diff --exit-code 58d6d5afd839c4daaf27a363748af1bb0456718a -- formal crates/benitoite/src crates/benitoite/examples
rtk proxy git diff --check 58d6d5afd839c4daaf27a363748af1bb0456718a
```

各終了0、出力なし。Lean と処理系のソース・example に差分が無い。

共通の指示10の追加行の点検は、次で行った。

```sh
rtk proxy git diff 58d6d5afd839c4daaf27a363748af1bb0456718a -- crates/benitoite/src crates/benitoite/examples | rg -n '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、末尾の `rg` は終了1（該当なし）。元のソースの差分も空であり、事実・義務を落とす追加行は無い。

文書そのものは次で確認した。

```sh
rtk proxy python3 -B - <<'PY'
from pathlib import Path
import re
root = Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.00')
paths = sorted(root.iterdir())
assert [p.name for p in paths] == ['reading.md', 'results.md']
links = 0
for p in paths:
    data = p.read_bytes()
    value = data.decode('utf-8')
    assert data.endswith(b'\n'), p.name
    assert all(line == line.rstrip() for line in value.splitlines()), p.name
    assert all(chr(47) + name + chr(47) not in value for name in ('Users', 'private')), p.name
    for target in re.findall(r'\]\(([^)]+)\)', value):
        if '://' in target:
            continue
        filename = target.split('#', 1)[0]
        assert (p.parent / filename).is_file(), (p.name, target)
        links += 1
    print(p.name + ': UTF-8, final newline, whitespace, paths OK')
print('relative link targets: ' + str(links) + ' OK')
print('unit files: reading.md, results.md')
PY
```

終了0。出力:

```text
reading.md: UTF-8, final newline, whitespace, paths OK
results.md: UTF-8, final newline, whitespace, paths OK
relative link targets: 5 OK
unit files: reading.md, results.md
```

## 5. 計画との差と申し送り

`checkLength` の案 (i) と先行する p262 の行は確定した。`checkInteger` には既存の精密な比較の行を使う。R40-L.03a の準備は進められる。

三本目は、Some の枝だけでは不足することが分かったため、本体方式の確定を残した。R40-L.01a2 の起動前に、record 全体を `Refinement.check` へ渡す候補の成功条件と Error の扱いを読むか、`List.get` に精密な契約を足さない判断を見直す必要がある。後続の補題・接続・レビューの所要時間は未見積もりである。本単位の読みを、三本全ての `Row.BodyTyped` や実入口の受理の証拠として引用しない。

依頼の補足と現物の差は `formal/.lake` の存在だけを確認した。新しい公理、主な言明の前提・結論の変更、結論の弱化を必要と判断して実装を進めた箇所は無い。

## 取りまとめの判断（2026-11-19）: `checkIndex` の本体

`checkIndex` の本体は、`checkLength` と同じく R40-L.03a の `List.length` の精密な行（`r = L(xs)`）を使い、先に長さを一度束縛して範囲を比べる形にする。

```text
public function checkIndex[T](index: Integer, values: List[T]) -> Result[CheckedIndex[T], IndexError]
  bind n <- List.length(values)
  if index < 0 or n <= index then
    return Result.Error(IndexError.OutOfBounds(index, n))
  end if
  return match List.get(xs: values, i: index) with
    case Option.None -> Result.Error(IndexError.OutOfBounds(index, n))
    case Option.Some(element) -> Result.Ok(CheckedIndex(values: values, index: index, element: element))
  end match
end function
```

理由: 処理系の `List.length` は長さを値に持つので O(1) であり（`crates/benitoite/src/runtime/list.rs` の `len`）、List の長さの上限は u32（`MAX_LIST_LEN`）である。成功の枝で長さを計算しても計算量は変わらず、「長さが Integer の上限を超える List で旧本体は成功し新本体は停止する」差は、処理系では作れない List にだけ現れる。Lean の側でこの差が旧の応答との一致の証明に要るなら、その範囲を results.md に書いて止める（主な言明の変更は要らない見込み）。`None` の枝は範囲の比較の後では実行時に到達しないが、`List.get` の署名が篩の無い `Option[T]` なので残し、同じ `OutOfBounds` を返す（失敗を成功にしない）。読みの代案のうち、`List.get` の精密化（新しい組込みの行が要り、detail.md A11 と食い違う）と `Refinement.check` で包む案（追加の Error の意味と補題が要る）は採らない。利用者の書き方と結果は変わらない内部の判断なので、取りまとめが決め、設計者へ報告した。
