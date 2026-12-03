# R50-L.07a の結果

基準 B_WORK と HEAD は `0f67e3ba9324073352c5f3a01262cd50668e40d3`、ブランチは `m014/r50-l.07a` である。実入口で準備した corpus 19 と table 10 の宣言・本体から、比較用の初回照会を書き出す。比較用の上限を設定した入力に対する `CheckAccept.checkProgramAccepted` の返り値を、受理の結果とする。 [C1・C2・C17](../signatures.md)

## 変更先

| ファイル | 内容 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/CertificateScanBase.lean` | 鍵と文脈、形成の判定、証明済み・保留・拒否・打ち切り、保留への依存 |
| `formal/Benitoite/Release/Refinement/Surface/CertificateDraftCheck.lean`、`CertificateDraftInfer.lean` | 通常と開いた範囲の収集専用の走査。部分型、枝、合流、実引数列、後続のブロックを辿る |
| `formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py` | 推論と独立検査のソースから二つの走査を生成し、`--check` で生成結果と照合する |
| `formal/Benitoite/Release/Refinement/Surface/CertificateScan.lean` | 実入口と同じ依存列、view、位置で定義と実装の本体を走査する。受理の射影の等式も置く |
| `formal/Benitoite/Exchange/ProofQueries.lean` | C2 の符号化、候補内の鍵の衝突検査、三文書の SHA-256、照会文書と索引 |
| `formal/SurfaceCheck/Main.lean` | C17 の初回の `--write-queries` 入口と実入口の判定を含む報告 |
| 本ファイル | 完了条件の検査、固定入力の再現手順、R50.09 と R50-L.07b への引き渡し |

論理の葉を生成するときに、元の `CheckInfer.logicProof` へその位置と番号を渡す。収集用の案内では、この鍵を後の検査で読めるよう印を付ける。独立検査の対応箇所で前提の順序とゴールを照合し、値スロット順に sort を取る。照会が参照するスロットの sort が得られないときは位置・番号・候補と不足欄を報告する。

走査は非論理の型付けと形成の条件を検査し、論理の判定を出現ごとに保持する。枝の事実を仮置きした文脈、束縛後の文脈、展開の前置の呼び出しが作る結果型の下で、後続の照会に先行保留の鍵を付ける。候補は関係付き、閉じない関係付き、通常束縛の順で、演算子を旧版に戻した同順の三候補が続く。

`CertificateScan.observe_result` は、`observe` の第一成分が `CheckAccept.checkProgramAccepted` の呼び出しそのものであることを `rfl` で示す。写しの判定や照会と実入口の対応について、定理による保証はない。最終の受理は、変更していない実入口が判定する。

生成器は、実入口で使う推論と検査の規則を参照し、収集用の定義を作る。二つの生成ファイルには、引数としての論理の文脈、保留の保持、候補での継続、先行保留への依存に関する変更がある。閉値の反射性など照会を発行しない部品は元の定義を使う。元の定義が変わったときは生成器の `--check` と局所対照で対応を照合する。

## 検査の呼出し

`L` は `<repo>/formal` で `LAKE_LOCK_DIR=<locks>` を指定し、取りまとめの `lake-locked.sh codex-r50` に残りの引数を渡す呼出しを表す。`T` は作業木の外の一時ディレクトリである。`L build` は `lakefile.toml` の `-M 12288` を使用した。一ファイルの検査にも `-M 12288` を明示した。最後の既定ビルド前の空きは 66 GiB だった。

```sh
python3 -B T/make.py
L build
L env lean -M 12288 T/Axioms.lean
python3 -B T/check.py formal/.lake/build/bin/surfaceCheck
python3 -B formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check
```

比較の実行は `formal/.lake/build/bin/surfaceCheck T/corpus.json T/builtins.json T/stdlib.json r50-l.07a INPUT T/report.json --write-queries T/queries --proof-multiplier 10 --proof-steps 100000` を入口とした。固定証明書の対照は同じ入口の従来の引数を使用した。時間には起動と準備を含める。最初の試行は従来の入口で 8.34〜9.16 秒、比較用入口で 11.44〜14.17 秒だった。台本の各呼出しは既存の局所比較の 60 秒を使った。最大 RSS は計画上の非採取である。

## 入力の写し方

明示 `return`、record 全体、`need(xs: [x])`、展開は [R50.09a の型付き対照](../r50.09a/results.md#再開後の検査) の表層の構成子、宣言、位置を手で移した。`Scope.inScope` の表層と期待核に共通の Header の10欄を置いた。通常の `rangeParams` は空、`proofSteps` は null とし、開いた対照には `rangeParams=["host"]` と明示値73を置いた。通常の定義の `implementation` と `method` は null であり、型クラスの対照にその二欄を置いた。`scopeAcceptance` のパターンとホストは空列で、body と whole に別の上限を置いた。

組み込み表の `dataDecls` と corpus の `dataTypes` には、record 対照だけに `R` を置いた。構成子の欄の芯は整数であり、record の欄の篩は `records` にある。例では標準関数を参照しないので、table 10 の `functions`・`impls`・`standardRefs` は空である。三文書で同じ標準表識別子を使う。本体の `coverageView` は手書きの所属 `root` から見える標準の拡張可能 data の5件である。初回の `logicCertificates` は空であり、実入口の固定証明書の対照に R50-L.01 の線形証明書を置いた。

複数本体の例は、二つの束縛に続く明示 `return`、別の通常関数、範囲パラメータを持つ関数、実装のメソッドを含む。形成の負例は Boolean の引数を整数の篩へ返す。自動証明では閉じたリテラル `7` を `0 ≤ v` に返す。形成の負例と証明書の不足は実入口で同じ文言 `type or certificate check failed` を得る。比較では実入口の判定に加えて、形成・保留の記録を照合した。

最初の写しでは標準の view を空列としたため、準備で `coverage view/package mismatch` を得た。既存の table 10 の規則を読み、拡張可能な5件を指定して準備を通した。最初の record の検査はすべての候補に前提14件を要求し、通常束縛で停止した。通常束縛では関係付きの二つの等式が入らない。束縛の規則から候補別に前提の順序と内容を固定し、再実行した。

## test-audit の作成時の関門

| 対照 | 守る振る舞い | 捕まえる退行 | 既存の試験で確かめられない点 | 差し込み口 |
|---|---|---|---|---|
| 通常・範囲付き `return`、固定証明書と鍵の負例 | 同じ標準表の交換から、番号付きの照会と実入口の判定を得る | 子や番号のずれ、前提の並べ替え、明示上限の上書き | R50.09a は型付き Lean の本体を使う。新版の交換と C2 の欄を検査しない | なし。実入口を呼ぶ |
| record、リスト実引数、展開 | record 全体のゴールと候補ごとの前提、実引数の値・型・二つの列 | record を欄ごとに分ける、前置と後置を同じ鍵にする、自動証明も外部へ求める | R50.09a の局所例は C2 文書、候補別の前提、展開の依存を検査しない | なし |
| 複数本体、自動証明、形成失敗 | 最初の保留の後も同じ本体、他の定義・実装の照会に到達し、形成の失敗を区別する | 最初の失敗で打ち切る、形成の失敗を照会にする、先行保留に依存する後続を捨てる | 従来の実入口は最初の拒否で終了する。複数本体の C2 収集を検査する入口がなかった | なし |
| C2 の衝突・同一照会の再出現 | 同じ候補内の内容の違いを拒否し、異なる候補の行を残す | 経路と番号だけで辞書を上書きする。同じ候補でゴールの異なる自動と外部の照会を同一視する | 従来の証明書表には候補識別がない | なし。比較用の報告の公開関数を呼ぶ |
| 上限の丸めと索引 | 本番上限、比較上限、実バイトのハッシュ、索引の参照 | 積が固定幅であふれる。再整形したバイトをハッシュする | 現行の版の検査は照会文書のハッシュと C2 の上限を扱わない | なし |

## 照会の鍵と判定

| 項目 | コマンドと出力 |
|---|---|
| 同じ本体・複数定義・実装 | `T/check.py` の `multi`。一度の実行で最優先候補に6鍵、6候補で36行を得た。最初の本体の3鍵は `([0,0,1,0],0)`、`([0,0,1,1,0],0)`、`([0,0,1,1,1,0,0],0)`。後の二つの `dependsOn` はそれぞれ先行の1鍵と2鍵である。残る鍵は `([0,1,1,0,0],0)`、開いた定義の `([0,2,1,0,0],0)`、実装の `([1,0,1,0,0,0],0)`。最初の本体の上限は17と170、他の本体は100000と1000000 |
| 明示 `return` | `return` と `return-open` はどちらも `([0,0,1,0,0],0)`。前提は `i64::MIN ≤ var0`、`var0 ≤ i64::MAX`、`0 < var0` の順。ゴールは `0 ≤ var0`、sort は `["integer"]`。閉じた側の上限は100000と1000000、開いた側は73と730 |
| record 全体と候補間の同鍵 | `record` の同じ鍵 `([0,0,1,0,0],0)` に6候補の行。関係付きの4候補は前提14件、通常束縛の2候補は前提12件。4整数スロットと、二つの射影を含む連言のゴールを照合した |
| リスト実引数 | `list` の値導入 `([0,1,1,0,0,1,0,0],0)` は外部照会。型の比較 `([0,1,1,0,0,1,0,2],1)` は自動証明。C2 の外部照会は6行 |
| 展開の二列 | `spread` の前置は `([0,1,1,0,22,1],0)` で外部照会。後置の `([0,1,1,0,23,1],0)` と `([0,1,1,0,23,3],0)` は内部で証明し、どちらも前置の鍵を `dependsOn` に持つ。外部照会は6行、観測は18行 |
| 自動証明と形成失敗 | `auto` は実入口が受理し、外部照会0、内部の閉じた証明6行。 `formation` は終了1、実入口で拒否、外部照会0、形成失敗を6候補に記録した |
| 固定証明書の正負 | `return-proof` と `return-proof-open` は従来の実入口の終了0、`{"ok":true}`。 `return-wrong-index` と `return-wrong-path` は終了1、`[0,0,1] type or certificate check failed` |
| 同じ候補内の衝突 | `L env lean -M 12288 T/Axioms.lean` の境界検査で、同鍵・同内容の再出現は1行、候補の異なる同鍵は2行。同じ候補のゴールを変えた2対照は `certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 }` で拒否した。外部同士と、外部対内部をそれぞれ確かめた |
| 上限と C2 索引 | レビュー処置後の `saturation` は、出力の `comparisonLimitUnclamped` に184467440737095516150、`comparisonLimit` に18446744073709551615を記録した。各比較で三文書の SHA-256 と、索引が参照する照会文書のバイト数・SHA-256 を照合した |

通常・開いた範囲の実入口、下位の推論・部分型・診断、主な定理の言明を含む既存の Lean の対象は `SurfaceCheck/Main.lean` を除いて基準との差分がない。

```sh
git diff 0f67e3ba9324073352c5f3a01262cd50668e40d3 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
git diff --check 0f67e3ba9324073352c5f3a01262cd50668e40d3
```

Rust の差分走査は0行。 `git diff` は終了0、`grep` は終了1。 `git diff --check` は終了0で出力なし。

### 三文書の実バイト

| 文書 | バイト数 | SHA-256 |
|---|---:|---|
| corpus 19 | 160811 | `05915c852934ac2abf0051383b70da9fa130b86406412718540cb695ad3282a2` |
| builtins 10 | 3030 | `18529993f2737b8f62cd365b5cc7f31c706e5d11f2ec9770c0ed704e61ea80b7` |
| stdlib 10 | 2227 | `52e94801884f218c46bd9a53a14983e82c212b65212d447a5250279b4dfb1a18` |

## ビルドと A-L

- `L build` は終了0。 `Build completed successfully (2732 jobs).`、`[lake-locked] wait=0s run=43s rc=0`、外側43.33秒。ソースの `sorry`・`admit`・追加公理の走査は0行である。
- `L env lean -M 12288 T/Axioms.lean` は終了0。 `2055 declarations audited, no unexpected axioms or sorryAx`。同じ実行で C2 の候補内衝突2件、不足した sort、証明の打ち切りを検査した。後二者はそれぞれ理由を持ち、外部照会0行と比較未完を得た。
- `python3 -B T/check.py formal/.lake/build/bin/surfaceCheck` は終了0。14入力の判定と C2 の欄、C17 の引数の負例4件を照合した。空白の整形後に改めて既定ビルドを実行し、検査した実行ファイルとの SHA-256 の一致を確認した。SHA-256 は `67e8ab3a15381d62de54388e2a0d16e22176099e353b20c6cd17cbc3d71d0652`。
- 生成器の `--check` は終了0。生成した二ファイルが元の定義から作った結果と一致した。

<details>
<summary>A-L と C2 の検査出力</summary>

```text
'Benitoite.Release.Refinement.Surface.CertificateScan.Closed.checkBlockAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.Opened.checkBlockAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer.draft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer.draft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.taggedProof' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.proofDraft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.after' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.collect' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe_result' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofQueries.insert' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.report' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.document' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.write' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'main' depends on axioms: [propext, Classical.choice, Quot.sound]
2055 declarations audited, no unexpected axioms or sorryAx
certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true}
certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true}
C2 duplicate=1, distinct candidates=2, same-candidate collisions rejected=2
C2 missing sorts and stopped proof reported without a query row
[lake-locked] wait=0s run=2s rc=0
```

</details>

<details>
<summary>実入口の固定入力の検査出力</summary>

```text
multi: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=36 real=10.62s
multi: first candidate 6 keys, dependencies 0/1/2, ordinary/open definitions and implementation verified
return: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=6 real=9.08s
return: ordered premises=3 sort=integer explicit/inherited limit=100000
return-open: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=6 real=8.93s
return-open: ordered premises=3 sort=integer explicit/inherited limit=73
record: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=6 real=9.30s
record: same key, related=14 / ordinary=12 exact premises, four slots, both projections
list: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 1, 1]}} rows=6 real=9.62s
list: value at slot 0 requires proof; type at slot 1 uses an internal proof
spread: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 1, 1]}} rows=6 real=10.14s
spread: prefix is required, both suffix occurrences are internal and depend on prefix
auto: exit=0 strict={'ok': True} rows=0 real=8.86s
formation: exit=1 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=0 real=9.04s
return-proof: exit=0 strict={'ok': True} real=8.79s
return-proof-open: exit=0 strict={'ok': True} real=8.85s
return-wrong-index: exit=1 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} real=8.96s
return-wrong-path: exit=1 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} real=9.31s
saturation: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=6 real=11.55s
saturation: product=184467440737095516150, comparisonLimit=18446744073709551615
lean-default: exit=0 strict={'ok': False, 'error': {'reason': 'type or certificate check failed', 'path': [0, 0, 1]}} rows=6 real=11.56s
C17 invalid argument forms rejected=4
all expected C2 and strict-entry outcomes reached
```

</details>

## 計画との差と引き渡し

- 実入口の原本に手を入れず収集側で検査を再利用するため、推論と構造検査の走査を生成する方式を採った。照会の書き出しは、標準カタログの照合で既に使う `sha256sum` を実行時にも使う。R50.21 の配布の確認に渡す。
- R50.09 のデコーダへ渡す初回の文書は `QUERIES/queries.json` である。版は1、回は1。未変換プログラムの `basis.entry` は `{"mode":"program","target":null,"variant":"original"}`。索引 `QUERIES/index.json` は `{version:1,runs:[{basis,rounds:[{round,queries}]}]}` で、`queries` は C14 の相対パス・バイト数・SHA-256 の組である。 `proofSteps.source` は Lean が値を受けた経路を `--proof-steps` または `leanDefault` で記録する。実行計画が本番の設定を選んだ経路は、R50.17 の計画から辿る。
- `proofExchange.stage` は `collected` または `failed`。比較用入口の終了0は収集の完了を表す。`result` に比較用上限を使った実入口の判定がある。従来の入口の終了値は実入口の判定を表す。 `checkNanos` は比較用入口では厳密な判定・収集・出力を含む。
- R50-L.07b は応答を再検査し、採用した証明書表と照会の変化を照合する。R50.09b は record の射影を扱う。束 1〜8 の証明書待ち22行の再検査、束7の固定証明書、`surfaceCheckAll` への接続は後続の単位で確かめる。
- 作業末の work、別機、sandbox 外の試験、全比較、群の独立レビューは未実施である。取りまとめが受け持つ。基準に記録された sandbox の既知の HTTP の失敗は、この単位では未実施である。

## 局所検査の再現

以下は初回の実行に使った三ファイルである。レビュー処置後の実行は末尾の「レビューの処置」に記した試験を使う。

<details>
<summary>make.py</summary>

```python
from pathlib import Path
import json

out = Path(__file__).parent
catalog = Path("formal/Benitoite/Exchange/StandardDigest.lean").read_text()
standard = {"revision": 1, "profile": "default", "digest": catalog.split('"')[1]}
group = "r50-l.07a"

def tag(case, **fields):
    return {case: fields}

def base(name):
    return tag("base", name=name)

def integer(value):
    return tag("integer", value=value)

def var(index):
    return tag("var", index=index)

def local(index):
    return tag("local", index=index)

def ref(t, p):
    return tag("refined", base=t, predicate=p)

def lst(t):
    return tag("list", elem=t)

def rel(op, a, b):
    return tag(op, left=a, right=b)

def last(expr):
    return tag("last", expr=expr)

def ret(value):
    return tag("ret", value=value)

def escape(value):
    return tag("escape", value=value)

def finish(t, expr):
    return last(tag("returnE", ret=t, inner=expr))

def fname(name):
    return tag("funName", name=name, tys=[], effs=[], ranges=[])

def fnref(name):
    return tag("fnRef", name=name, tys=[], effs=[], ranges=[])

def header(names, params, result, ranges=(), steps=None):
    return dict(names=names, params=params, ret=result, eff=[], rangeParams=list(ranges),
                proofSteps=steps, tparams=[], tparamKinds=[], neffs=0, effParams=[])

def fn(name, h, body, core, impl=None, method=None):
    return dict(name=name, annotations={}, scope=tag("inScope",
        surface=dict(package="root", coverageView=[
                         "Benitoite.IOErrorKind.IOErrorKind", "Benitoite.NetworkErrorKind.NetworkErrorKind",
                         "Benitoite.Json.ParseError", "Benitoite.Csv.ParseError", "Benitoite.Json.Codec.ConversionError"], header=h, body=body,
                     dictParams=[], implementation=impl, method=method, supers=[]),
        core=dict(header=h, body=core, lambdaEffects=[], supers=[])))

int_ty = base("Integer")
unit = base("Unit")
pos = ref(int_ty, rel("lt", integer(0), var(0)))
goal = rel("le", integer(0), var(0))
nonneg = ref(int_ty, goal)
unit_expr = tag("literal", value="unit")
unit_val = tag("const", value="unit")

def return_case(name, param=pos, ranges=(), certs=(), steps=None):
    h = header(["x"], [param], nonneg, ranges, steps)
    return row(name,[fn("probe (fn:0)", h, finish(nonneg, local(0)), escape(var(0)))],
               certs=certs)

def row(name, definitions, types=(), records=(), certs=(), classes=(), impls=()):
    return dict(group=group, name=name, excluded=[], dataTypes=list(types), definitions=definitions,
                constants=[], candidates=[], ops=[], effects=[], primOps=[], classes=list(classes),
                impls=list(impls), aliases=[], records=list(records), testers=[], externals=[],
                issuerEffects=[], logicCertificates=list(certs), handlerObservations=[],
                scopeAcceptance=dict(patterns=[], hosts=[], limits={
                    "body": {"operations":1000000,"items":1000000},
                    "whole":{"operations":10000000,"items":10000000}}))

def record_pred(index):
    f = tag("field", ref=dict(owner="R", constructor="R", position=index, result="integer"), receiver=var(0))
    return rel("lt", integer(0), f)

record = dict(constructor="R", data="R", ntys=0, fields=[["a",pos],["b",pos]])
record_type = dict(builtin="ordinary", package="root", name="R", typeName="R", isRecord=True, extensible=False)
record_ctor = dict(name="R", constructorName="R", fields=["a","b"], args=[int_ty,int_ty])
record_data = dict(**record_type, ntys=0, ctors=[record_ctor], variances=[], requirements=[], publicBoundary=[])
record_ret = ref(tag("data", name="R", args=[]), rel("and", record_pred(0), rel("and", record_pred(1), "truth")))
record_h = header(["x","y"], [pos,pos], record_ret)
record_fn = fn("probe (fn:0)", record_h,
               finish(record_ret,tag("record", name="R", tys=[], positions=[0,1], args=[local(1),local(0)])),
               escape(tag("con",name="R",tys=[],args=[var(1),var(0)])))
record_row = row("record",[record_fn],[dict(**record_type,constructors=[["R","R"]])],[record])

need_h = header(["xs"], [lst(nonneg)], unit)
need = fn("need (fn:0)", need_h, finish(unit,unit_expr), escape(unit_val))
list_arg = tag("list",elem=pos,elems=[local(0)])
list_probe = fn("probe (fn:1)",header(["x"],[pos],unit),
                finish(unit,tag("call",callee=fname("fn:0"),labels=["xs"],positions=[0],args=[list_arg])),
                tag("letIn",bound=tag("app",callee=fnref("fn:0"),args=[tag("list",elems=[var(0)])]),body=escape(var(0))))

one = ref(lst(int_ty),rel("eq",tag("measure",operation="listLength",argument=var(0)),integer(1)))
join = fn("join (fn:0)",header(["xs","ys"],[one,lst(int_ty)],one),
          finish(one,local(1)),escape(var(1)))
spread_probe = fn("probe (fn:1)",header(["xs","x"],[lst(int_ty),int_ty],lst(int_ty)),
                  last(tag("listSpread",elem=int_ty,concat=fname("fn:0"),before=[local(0)],spread=local(1),after=[local(0)])),
                  tag("letIn",bound=tag("app",callee=fnref("fn:0"),args=[tag("list",elems=[var(0)]),var(1)]),
                      body=tag("app",callee=fnref("fn:0"),args=[var(0),tag("list",elems=[var(1)])])))

def bind(ty, expr, rest):
    return tag("bind", shadow=False, ty=ty, expr=expr, rest=rest)

def letin(value, rest):
    return tag("letIn", bound=ret(value), body=rest)

def scalar_proof():
    rule = tag("combine", terms=[[2,1],[3,1]],
               expected=dict(coefficients=[0,0,0,0],bound=-2))
    node = tag("derive", step=rule, next=tag("closeLinear", index=4))
    for _ in range(7):
        node = tag("consume", next=node)
    return tag("refute", proof=node)

chain_h = header(["x"],[pos],nonneg,steps=17)
chain_body = bind(nonneg,local(0),bind(nonneg,local(1),finish(nonneg,local(2))))
chain_core = letin(var(0),letin(var(1),escape(var(2))))
h = header(["x"],[pos],nonneg)
h_open = header(["x"],[pos],nonneg,ranges=["host"])
method = fn("impl (fn:3)",h,finish(nonneg,local(0)),escape(var(0)),"ProbeInt","value")
class_def = dict(name="Probe",argumentKind="value",supers=[],methods=[dict(name="value",header=h)])
impl_def = dict(name="ProbeInt",tparams=[],dictParams=[],cls="Probe",target=int_ty)
multi = row("multi",[
    fn("chain (fn:0)",chain_h,chain_body,chain_core),
    fn("second (fn:1)",h,finish(nonneg,local(0)),escape(var(0))),
    fn("opened (fn:2)",h_open,finish(nonneg,local(0)),escape(var(0))),
    method],classes=[class_def],impls=[impl_def])
formed_negative = return_case("formation",param=base("Boolean"))
closed_h = header([],[],nonneg)
auto = row("auto",[fn("closed (fn:0)",closed_h,
    finish(nonneg,tag("literal",value=integer(7))),escape(tag("const",value=integer(7))))])
cases = [return_case("return"),return_case("return-open", ranges=["host"], steps=73),
         return_case("return-bad",int_ty),record_row,row("list",[need,list_probe]),
         row("spread",[join,spread_probe]),multi,formed_negative,auto,return_case("saturation"),return_case("lean-default")]
def certificate_entry(path, index):
    return dict(path=path, index=index, certificate=scalar_proof(), actions=[])

key = [0,0,1,0,0]
cases += [return_case("return-proof",certs=[certificate_entry(key,0)]),
          return_case("return-proof-open",ranges=["host"],steps=73,certs=[certificate_entry(key,0)]),
          return_case("return-wrong-index",certs=[certificate_entry(key,1)]),
          return_case("return-wrong-path",certs=[certificate_entry([0,0,1,0],0)])]
for k, version in [("corpus",19),("builtins",10),("stdlib",10)]:
    inputs = []
    for case in cases:
        identity = {key:case[key] for key in ["group","name"]}
        if k == "corpus":
            inputs.append(case)
        elif k == "builtins":
            inputs.append(dict(**identity,primitives=[],effects=[],dataDecls=[record_data] if case["name"]=="record" else []))
        else:
            inputs.append(dict(**identity,functions=[],impls=[],standardRefs=[]))
    (out/(k+".json")).write_text(json.dumps(dict(version=version,standardTable=standard,inputs=inputs),indent=2)+"\n")
```

</details>

<details>
<summary>check.py</summary>

```python
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

exe = Path(sys.argv[1]).resolve()
root = Path(__file__).parent
documents = [root / f"{name}.json" for name in ("corpus", "builtins", "stdlib")]
hashes = [hashlib.sha256(path.read_bytes()).hexdigest() for path in documents]
try_order = [
    ("related", True, True), ("related", False, True), ("ordinary", True, True),
    ("related", True, False), ("related", False, False), ("ordinary", True, False),
]

def run(name, *, comparison=True, exit_code=0, steps=100000, mult=10):
    report = root / f"final-{name}.json"
    query_dir = root / f"final-{name}"
    argv = [str(exe), *map(str, documents), "r50-l.07a", name, str(report)]
    if comparison:
        argv += ["--write-queries", str(query_dir),
                 "--proof-multiplier", str(mult)]
        if steps is not None:
            argv += ["--proof-steps", str(steps)]
    start = time.monotonic()
    p = subprocess.run(argv, text=True, capture_output=True, timeout=60)
    assert p.returncode == exit_code, (name, p.returncode, p.stderr, p.stdout[:2000])
    r = json.loads(report.read_text())
    verdict = r["result"]
    if not comparison:
        print(f"{name}: exit={p.returncode} strict={verdict} real={time.monotonic()-start:.2f}s", flush=True)
        return verdict
    exchange = r["proofExchange"]
    assert exchange["stage"] == ("failed" if exit_code else "collected"), exchange
    query = query_dir / "queries.json"
    payload = query.read_bytes()
    doc = json.loads(payload)
    assert set(doc) == {"version", "basis", "round", "queryRows"}
    assert (doc["version"], doc["round"]) == (1, 1)
    basis = doc["basis"]
    assert basis == exchange["basis"]
    assert basis["key"] == dict(group="r50-l.07a", input=name, kind="program", name=None)
    assert basis["entry"] == dict(mode="program", target=None, variant="original")
    assert [basis[field] for field in ("corpusSha256", "builtinsSha256", "stdlibSha256")] == hashes
    expected_budget = dict(value=4096, source="leanDefault") if steps is None else dict(value=steps, source="--proof-steps")
    assert basis["proofSteps"] == expected_budget
    assert basis["proofMultiplier"] == mult
    index = json.loads((query_dir / "index.json").read_text())
    assert index == {"version": 1, "runs": [{"basis": basis, "rounds": [{"round": 1,
        "queries": {"path": "queries.json", "bytes": len(payload),
                    "sha256": hashlib.sha256(payload).hexdigest()}}]}]}
    rs = doc["queryRows"]
    for q in rs:
        assert set(q) == {"path", "index", "premises", "goal", "sorts", "candidate",
            "priority", "dependsOn", "productionLimit", "comparisonLimit"}
        assert list(q["candidate"][k] for k in ("bindingMode", "closeValues", "operatorRelations")) == list(
            try_order[q["priority"]])
        assert q["comparisonLimit"] == min(q["productionLimit"] * mult, 2**64-1)
    print(f"{name}: exit={p.returncode} strict={verdict} rows={len(rs)}"
          f" real={time.monotonic()-start:.2f}s", flush=True)
    return verdict, rs, exchange["observations"]

return_goal = {"le":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}}
return_premises = [
    {"le":{"left":{"integer":{"value":-9223372036854775808}},"right":{"var":{"index":0}}}},
    {"le":{"left":{"var":{"index":0}},"right":{"integer":{"value":9223372036854775807}}}},
    {"lt":{"left":{"integer":{"value":0}},"right":{"var":{"index":0}}}},
]
keys = [[0,0,1,0], [0,0,1,1,0], [0,0,1,1,1,0,0],
        [0,1,1,0,0], [0,2,1,0,0], [1,0,1,0,0,0]]
verdict, rows, observations = run("multi")
assert not verdict["ok"] and len(rows) == 36 and len(observations) == 36
for priority in range(6):
    cs = [q for q in rows if q["priority"] == priority]
    assert [q["path"] for q in cs] == keys
    assert len({(tuple(q["path"]),q["index"]) for q in cs}) == 6
    assert [q["productionLimit"] for q in cs] == [17,17,17,100000,100000,100000]
    assert [len(q["dependsOn"]) for q in cs] == [0,1,2,0,0,0]
    for i in range(1,3):
        assert [k["path"] for k in cs[i]["dependsOn"]] == keys[:i]
        assert all(k["index"] == 0 and k["candidate"] == cs[i]["candidate"] for k in cs[i]["dependsOn"])
print("multi: first candidate 6 keys, dependencies 0/1/2, ordinary/open definitions and implementation verified", flush=True)

for name, limit in [("return",100000),("return-open",73)]:
    verdict, rows, observations = run(name)
    assert not verdict["ok"] and len(rows) == 6 and len(observations) == 6
    for q in rows:
        assert (q["path"],q["index"]) == ([0,0,1,0,0],0)
        assert (q["premises"],q["goal"],q["sorts"]) == (return_premises,return_goal,["integer"])
        assert q["productionLimit"] == limit
    print(f"{name}: ordered premises=3 sort=integer explicit/inherited limit={limit}", flush=True)

verdict, rows, observations = run("record")
assert not verdict["ok"] and len(rows) == 6
for q in rows:
    assert (q["path"],q["index"]) == ([0,0,1,0,0],0)
    assert q["sorts"] == ["integer"] * 4
    # Γ in a record has the two evaluated field values before the two arguments.
    # The related candidate adds equality for the two evaluated values.
    expected_premises = []
    for i in range(4):
        value = lambda n: {"var":{"index":n}}
        expected_premises.extend([
            {"le":{"left":{"integer":{"value":-9223372036854775808}},"right":value(i)}},
            {"le":{"left":value(i),"right":{"integer":{"value":9223372036854775807}}}},
            {"lt":{"left":{"integer":{"value":0}},"right":value(i)}},
        ])
        if i < 2 and q["candidate"]["bindingMode"] == "related":
            expected_premises.append({"eq":{"left":value(i),"right":value(i+2)}})
    assert q["premises"] == expected_premises
    goal = q["goal"]["and"]
    for field, index in [(goal["left"],0),(goal["right"]["and"]["left"],1)]:
        projection = field["lt"]["right"]["field"]
        assert projection["ref"] == dict(constructor="R",owner="R",position=index,result="integer")
        assert projection["receiver"]["dataValue"] == dict(constructor="R",fields=[
            {"var":{"index":1}},{"var":{"index":0}}])
    assert goal["right"]["and"]["right"] == "truth"
print("record: same key, related=14 / ordinary=12 exact premises, four slots, both projections", flush=True)

verdict, rows, observations = run("list")
assert not verdict["ok"] and len(rows) == 6
assert {o["status"] for o in observations} == {"required", "internal"}
assert {(tuple(o["query"]["path"]),o["query"]["index"]) for o in observations} == {
   ((0,1,1,0,0,1,0,0),0),((0,1,1,0,0,1,0,2),1)}
print("list: value at slot 0 requires proof; type at slot 1 uses an internal proof", flush=True)

verdict, rows, observations = run("spread")
assert not verdict["ok"] and len(rows) == 6 and len(observations) == 18
for o in observations:
    q = o["query"]
    if q["path"] == [0,1,1,0,22,1]:
        assert o["status"] == "required" and q["dependsOn"] == []
    else:
        assert q["path"] in ([0,1,1,0,23,1],[0,1,1,0,23,3]) and o["status"] == "internal"
        assert q["dependsOn"] == [{"path":[0,1,1,0,22,1],"index":0,"candidate":q["candidate"]}]
print("spread: prefix is required, both suffix occurrences are internal and depend on prefix", flush=True)

verdict, rows, observations = run("auto")
assert verdict["ok"] and len(rows) == 0 and len(observations) == 6
assert all(o["status"] == "internal" and o["query"]["sorts"] == [] for o in observations)
verdict, rows, observations = run("formation",exit_code=1)
assert not verdict["ok"] and len(rows) == 0 and len(observations) == 6
assert all(o["stage"] == "formation" for o in observations)

for name, accepted in [("return-proof", True), ("return-proof-open", True),
                       ("return-wrong-index", False), ("return-wrong-path", False)]:
    verdict = run(name,comparison=False,exit_code=0 if accepted else 1)
    assert verdict["ok"] == accepted
    if not accepted:
        assert verdict["error"] == {"path":[0,0,1],"reason":"type or certificate check failed"}
verdict, rows, observations = run("saturation", steps=2**64-1)
assert not verdict["ok"] and len(rows) == 6
for row in rows:
    assert row["productionLimit"] == row["comparisonLimit"] == 2**64-1
print(f"saturation: product={(2**64-1)*10}, comparisonLimit={2**64-1}", flush=True)
verdict, rows, observations = run("lean-default", steps=None)
assert not verdict["ok"] and len(rows) == 6
assert all((row["productionLimit"],row["comparisonLimit"]) == (4096,40960) for row in rows)

prefix = [str(exe), *map(str, documents), "r50-l.07a", "return", str(root/"bad-cli.json")]
query_args = ["--write-queries", str(root/"bad-cli"), "--proof-multiplier"]
invalid = [
    ["--write-queries"],
    query_args + ["0"],
    query_args + ["10","--proof-steps","18446744073709551616"],
    ["fn:0"] + query_args + ["10"],
]
for suffix in invalid:
    p = subprocess.run(prefix+suffix, text=True, capture_output=True, timeout=60)
    assert p.returncode == 2 and not (root/"bad-cli.json").exists(), (suffix,p)
print("C17 invalid argument forms rejected=4", flush=True)
print("all expected C2 and strict-entry outcomes reached", flush=True)
```

</details>

<details>
<summary>Axioms.lean</summary>

```lean
import SurfaceCheck.Main

open Lean Elab Command
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface
open CertificateScan Benitoite.Exchange.ProofQueries

#print axioms CertificateScan.Closed.checkBlockAt
#print axioms CertificateScan.Opened.checkBlockAt
#print axioms CertificateScan.ClosedInfer.draft
#print axioms CertificateScan.OpenedInfer.draft
#print axioms CertificateScan.taggedProof
#print axioms CertificateScan.proofDraft
#print axioms CertificateScan.Draft.after
#print axioms CertificateScan.collect
#print axioms CertificateScan.observe
#print axioms CertificateScan.observe_result
#print axioms Benitoite.Exchange.ProofQueries.insert
#print axioms Benitoite.Exchange.ProofQueries.report
#print axioms Benitoite.Exchange.ProofQueries.document
#print axioms Benitoite.Exchange.ProofQueries.write
#print axioms run
#print axioms main

run_cmd do
  let env ← getEnv
  let mut count : Nat := 0
  for (name, _) in env.constants.toList do
    let text := name.toString
    if text.contains "CertificateScan" || text.contains "CertificateDraft" ||
        text.contains "Benitoite.Exchange.ProofQueries" || text.startsWith "_private.SurfaceCheck.Main" then
      count := count + 1
      for dependency in ← Lean.collectAxioms name do
        unless ["propext", "Quot.sound", "Classical.choice"].contains dependency.toString do
          throwError "unexpected axiom {dependency} in {name}"
  unless count > 0 do throwError "no new declarations audited"
  logInfo m!"{count} declarations audited, no unexpected axioms or sorryAx"

private def body (candidate : Candidate) (observations : List CertificateScan.Observation) :
    BodyOutcome :=
  ⟨[0,0,1], candidate, 0, 10, .ok {formed := true, observations}⟩

private def row (bound : Int) (evidence : Evidence := .pending) : CertificateScan.Observation :=
  ⟨⟨⟨[0,0,1,0,0], 0⟩, [], .le (.integer bound) (.var 0), [some .integer], 100⟩,
    evidence, []⟩

#eval show IO Unit from do
  let a : Candidate := ⟨.related, true, true⟩
  let b : Candidate := ⟨.ordinary, true, true⟩
  let repeated ← IO.ofExcept <| report ⟨[], [body a [row 0, row 0]]⟩
  unless repeated.rows.size == 1 do throw <| IO.userError "repeated query was not deduplicated"
  let distinct ← IO.ofExcept <| report ⟨[], [body a [row 0], body b [row 1]]⟩
  unless distinct.rows.size == 2 do throw <| IO.userError "different candidates lost queries"
  for observations in [[row 0, row 1], [row 0 .internal, row 1]] do
    let .error reason := report ⟨[], [body a observations]⟩
      | throw <| IO.userError "collision not rejected"
    unless reason.startsWith "certificate query collision at" do throw <| IO.userError reason
    IO.println reason
  IO.println "C2 duplicate=1, distinct candidates=2, same-candidate collisions rejected=2"
  let present := row 0
  let missing := {present with query := {present.query with sorts := [none]}}
  let unsupported ← IO.ofExcept <| report ⟨[], [body a [missing]]⟩
  unless unsupported.incomplete && unsupported.rows.isEmpty && unsupported.observations.size == 1 do
    throw <| IO.userError "missing sort was not reported"
  let #[message] := unsupported.observations | throw (IO.userError "expected one unsupported observation")
  let observation ← IO.ofExcept (message.getObjValAs? String "missing")
  unless observation == "sorts" do throw <| IO.userError "wrong missing field"
  let stopped ← IO.ofExcept <| report ⟨[], [body a [row 0 (.stopped (some .stepsExhausted))]]⟩
  unless stopped.incomplete && stopped.rows.isEmpty && stopped.observations.size == 1 do
    throw <| IO.userError "stopped proof was not reported"
  IO.println "C2 missing sorts and stopped proof reported without a query row"
```

</details>

## レビューの処置

基準は `0f67e3ba9324073352c5f3a01262cd50668e40d3`。独立レビューの中6件と軽7件を対象とした。[RV-R50-L.07a](../../reviews/RV-R50-L.07a.md)

変更先は、表層の `CertificateScanBase.lean`・`CertificateScan.lean`、生成器と生成する二ファイル、`Exchange/ProofQueries.lean`、`SurfaceCheck/Main.lean`、`scripts/check-formal.sh`、`formal/README.md`、本ファイルである。局所の交換入力・試験・公理監査を `formal/tests` に置いた。[入力](../../../../../formal/tests/certificate_scan_inputs.py) [交換試験](../../../../../formal/tests/test_certificate_scan.py) [Lean の対照と公理監査](../../../../../formal/tests/CertificateScan.lean)

| 所見 | 処置 |
|---|---|
| 中1 | 生成器の文字列・正規表現の置換に期待件数を指定した。元の合流の規則を空白1字だけ変えた写しを渡し、件数の不一致で終了1になることを試験にした。`check-formal.sh` は生成の `--check` を含む試験を呼ぶ。`observe_result` の言明の範囲は本文の冒頭に記した。逆向きの実行時の照合は L.07b に渡す |
| 中2 | 順方向が検査を通ればその型を採り、次に逆方向の検査を試す。両方向とも検査を通らないときに保留で走査を続け、保留できないときは元の推論の合流の処理を使う。拒否・打ち切り・照会の不整合は、その向きが選ばれない場合も記録する。枝や親の部分型判定、評価済みの実引数の型を使う比較に、先に保留した合流の鍵を付ける |
| 中3 | C2 の照会行に必須・任意の欄はない。比較報告で、走査中に検査を通った証明書の利用を `undetermined`（未判別）と表示する。必須・任意の区別、`unproved` の再入力、`used`・`unused` の判別は引き渡しに記した |
| 中4 | 前提とゴールの両方から参照されない sort なしのスロットを省き、残ったスロットの順に述語の番号を付け直す。元の番号を `proofExchange.observations[].omittedSortSlots.indices`、件数を `count` に記録する。参照先の sort が得られない照会は、位置・候補と `missing sort for value slot N` を報告し、比較を失敗にする |
| 中5 | 丸めを行った観測に `comparisonLimitUnclamped` と `comparisonLimit` を記録した。二つの値を出力から読んで固定値と照合する。C2 の照会行は指定の10欄である |
| 中6 | corpus 19 と table 10 の手書き入力、実入口・C2・C17 の対照、公理監査を `formal/tests` に置いた。`check-formal.sh` は既定のビルドの後で交換試験と Lean の対照を実行する |
| 軽1・軽2 | 生成物の見出しに生成器の名前を記した。`surfaceCheck --write-queries` の実行時に必要な `sha256sum` を `formal/README.md` に記載した |
| 軽3 | 生成と検査で前提・ゴールが食い違った鍵を、型形成の失敗と区別して記録する。別候補が成立しても比較は失敗する |
| 軽4 | 上限0の形成検査を Header の明示値に適用する。準備済みの一覧に対応する本体が欠ける場合は、名前と位置を記録して比較を失敗にする既存の処理を用いる。一覧の欠落を飛ばすには、準備済みの一覧と照会対象の関係を確かめる必要があるため、扱いの変更は見送った |
| 軽5 | 重複検査の見積もりは F-LOCAL 前に渡す。局所で最多の固定入力は36照会であり、行の多い実入力での計測は未実施 |
| 軽6・軽7 | Lean の試験に宣言の公理監査を含めた。リスト実引数の値の照会と展開の前置・後置の前提とゴールを固定した。開いた範囲で番号だけを移した負例を足した。初回の作成器で使わなかった `return-bad` は移さず、形成の負例は `formation` で確かめる |

### test-audit の作成時の関門

| 対照 | 守る振る舞い | 捕まえる退行 | 既存の試験が捕まえない理由 | 差し込み口 |
|---|---|---|---|---|
| 生成照合と元の合流の変更 | 現在の規則から生成物を作れ、必要な置換が外れれば失敗する | 置換を一件取りこぼしたまま再生成する | Lean のビルドは古い生成物でも通りうる | なし。生成器の `--check` を呼ぶ |
| 合流と範囲付きの証明書 | 逆方向を使うときの受理・照会、拒否された順方向、保留に依存する枝と実引数の比較 | 保留を先に採る、別方向の拒否を消す、後続の依存を欠く、開いた本体で別の番号を読む | 実入口の既存例は収集の順・状態・依存を観測しない。初回の CLI は証明書表を空にするため、渡した証明書を含む対照は Lean の `observe` を呼ぶ | なし |
| sort と上限、写しの不整合 | 参照を保ったスロットの省略、不足の理由、丸めの二値、不整合の失敗状態 | 欠けた sort を一律に拒む、変数番号の付け替えがずれる、積を出さない、別候補の成立で不整合を隠す | 従来の実入口は C2 と比較報告を出さない | なし。比較の CLI と `ProofQueries.report` を呼ぶ |
| 永続化した対照と公理監査 | 残した固定入力の判定・C2 の欄・C17 の拒否と、新しい宣言の公理の範囲 | 一時の試験だけが通り、後の変更で鍵・照会や公理の依存が退行する | 既存の全比較にはこの初回の照会と生成を照合する試験がなかった | なし |

### 引き渡し

- L.07b と R50.09 は、必須の照会と任意の義務を区別する。任意の義務は、枝に追加する事実、`subOk`・`falseOk`、合流の向きを含む。この単位の `required` は走査中の保留を示す。Rust が `unproved` と答えた `{path,index,candidate}` を再走査へ渡し、任意の義務を採らないときの経路と後続の照会を求め直す。実入口で使った証明書を照合して `used` と `unused` を判別する。
- R50.09 は C2 の `sorts` と述語に記録された連続した番号を使って解く。残した番号 `i` は、`i` より小さい省略スロットの個数だけ減らす。省いた元の番号は比較報告の観測にある。L.07b は、圧縮後の C2 の前提・ゴールに対する応答を検査し、証明書表へ渡すときに元のスロットへの対応を確認する。項や会計の操作が値スロットを参照する場合も同じ対応を使い、元の文脈と実入口で再検査する。
- L.07b は実入口が受理した各本体の経路を照会の観測と比較し、収集が対応する経路を示せない場合を比較の失敗にする。F-LOCAL 前に、照会の多い入力で `ProofQueries.insert` の重複検査の所要を測る。

### 検査

`L` は上の「検査の呼出し」と同じである。既定ビルドを始める前の空きは60 GiB だった。

| コマンド | 結果 |
|---|---|
| `L build` | 終了0。 `Build completed successfully (2732 jobs).`、`[lake-locked] wait=0s run=35s rc=0`、外側34.92秒。ビルドの `sorry` 警告は0件 |
| `L env lean -M 12288 tests/CertificateScan.lean` | 終了0。 `2064 declarations audited, no unexpected axioms or sorryAx`、`[lake-locked] wait=30s run=4s rc=0`、外側33.87秒 |
| `python3 -B formal/tests/test_certificate_scan.py` | 終了0、190.67秒。固定入力18件と C17 の引数の負例4件を照合した。`C17 invalid argument forms rejected=4`、`all expected C2 and strict-entry outcomes reached` |
| 同台本からの `generate_certificate_scan.py --check` | 未変更の入力で終了0。 `certificate scan generation: matches both generated Lean files`。合流の規則を変更した一時の写しでは終了1を照合した。 `certificate scan generation: changed join rule rejected by replacement count` |
| `bash -n scripts/check-formal.sh` | 終了0、出力なし |
| `git diff --check 0f67e3ba9324073352c5f3a01262cd50668e40d3` | 終了0、出力なし |
| `git diff --exit-code 0f67e3ba9324073352c5f3a01262cd50668e40d3 -- formal/Benitoite/Release/Refinement docs/design crates/benitoite/src` | 終了0、出力なし。既存の推論・独立検査・実入口の判定・主定理と 01-12 の差分は0件 |
| 当初の依頼の `git diff … -- crates/benitoite/src \| grep -E …` | `git diff` は終了0、`grep` は終了1。該当行0件 |

<details>
<summary>変更した定義の公理と Lean の対照</summary>

```text
'Benitoite.Release.Refinement.Surface.CertificateScan.Closed.checkBlockAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.Opened.checkBlockAt' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer.draft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer.draft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.taggedProof' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.proofDraft' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.and' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.after' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.afterJoins' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.hasQueryFailure' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.joins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.collect' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe_result' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofQueries.insert' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.report' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.document' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.write' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'main' depends on axioms: [propext, Classical.choice, Quot.sound]
2064 declarations audited, no unexpected axioms or sorryAx
certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true}
certificate query collision at { path := [0, 0, 1, 0, 0], index := 0 } in {"bindingMode":"related","closeValues":true,"operatorRelations":true}
C2 duplicate=1, distinct candidates=2, same-candidate collisions rejected=2
C2 sort compaction [0, 2], referenced sort, stopped proof, and query mismatch verified
closed and open reverse joins accepted; rejected forward certificates preserved (6 each)
```

</details>

| 交換の対照 | 出力 |
|---|---|
| 複数本体 | `multi` は一度で6鍵、全候補で36照会。最初の本体の3鍵の依存件数は0・1・2 |
| 明示 return・record・リスト・展開 | `return`・`return-open`・`record`・`list`・`spread` は各6照会。record は候補別の前提14／12件。展開の観測は18行。各照会で固定した述語を照合した |
| 実入口と形成の対照 | `auto` は受理・内部6観測、`formation` は拒否・形成失敗6観測。正しい証明書の通常・開いた範囲の2入力は受理し、鍵を移した3入力は終了1で拒否した |
| 合流 | `join-reverse` は `strict={'ok': True} rows=0`。開いた範囲の `join-reverse-negative` は実入口が拒否し、逆方向が選んだ整数の下で実引数の照会を6行出した。`join-pending` は18照会を出し、各候補の枝の比較と実引数の比較が先行の合流に依存した |
| 比較の丸め | `saturation: product=184467440737095516150, comparisonLimit=18446744073709551615` |

比較用入口の起動・準備込みの所要は8.63〜11.14秒だった。各呼出しの上限60秒を維持した。展開の後置では、値の導入と部分型の検査の両方を同じ前提で照合した最初の試験が失敗した。部分型の規則 `LeCertificate.refine` と `assumptions` から、self が入るときの前提順と番号を求めて固定した。

work、全比較、別機、sandbox 外の試験は未実施。sandbox の既知の HTTP の失敗の再試験も未実施。
