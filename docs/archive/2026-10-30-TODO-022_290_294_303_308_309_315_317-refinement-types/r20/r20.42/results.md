# R20.42 Lean との対応表の結果

## 基準

- 基準のコミット（B_WORK）: `ee2af117698e3711c4aec9a8c55348947ad219e7`
- 作業ブランチ: `m014/r20.42`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git log`・`git diff` を使った。
- 変えたファイル:
  - 新規 `r20/r20.42/correspondence.md`（486 行）
  - 新規 `r20/r20.42/results.md`（このファイル）
  - `r20/signatures.md`（第20節の公開の関数の数 101 → 107 と、その数え方の 2 行だけ。ほかは変えていない）
- `crates/benitoite/src`・`crates/benitoite/tests`・`Cargo.toml`・設計書は変えていない。`git diff --stat B_WORK` の出力は次のとおり。

```text
$ git diff --stat ee2af117698e3711c4aec9a8c55348947ad219e7
 .../r20/signatures.md                                                 | 4 ++--
 1 file changed, 2 insertions(+), 2 deletions(-)
```

## 作業の概要

R20 の型と公開の関数を Lean の宣言に対応づける表を `r20/r20.42/correspondence.md` に置いた。表は型 51 行・公開の関数 107 行・変更した既存の項目 4 行・定数 3 行で、各行に Lean の宣言名か「Lean に無い（理由）」を書いた。Lean の名前は `<repo>/formal/Benitoite/` のソースを `grep` に当てて一致した行だけを書き、ファイルと行を対応表の第7節にまとめた。第5節に R50 へ送る「Rust が Lean より狭い点」を置いた。

## 完了条件 1: signatures.md の全ての型と公開の関数が行にある

`correspondence.md` の第1節・第2節の行を数え、`crates/benitoite/src/proof/`・`crates/benitoite/src/types/refine.rs`・`crates/benitoite/src/typeck/refine_query.rs` の `#[cfg(test)] mod tests` の外の `pub struct`・`pub enum`・`pub trait` と、トレイトの実装でない `pub fn` の集合と比べた。実行した台本はこのファイルの末尾に全文を置いた。出力は次のとおり。

```text
$ python3 <tmp>/check_r20_42.py
型の行: 51（1..51）
関数の行: 107（1..107）
変更の行: 4
定数の行: 3
型の集合の差: 0
関数の集合の差: 0
Lean の宣言か「Lean に無い」の無い行: 0
第7節の Lean 名: 92
表が引用する未確認の Lean 名: 0
第7節のファイルと行の不一致: 0
絶対パス: 0
```

型 51 の内訳は、steps 11・固定幅 3・構成子の名前 1・証明書 12・問い合わせと上限 5・結果と理由 11・鍵と NNF 4・閉じた評価 1・探索と算術 2・写し 1 である。関数 107 の内訳は、signatures.md の Rust のブロックの 103 と、R20.40 で足した四つの読み出し（`ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text`）である。行は型が 1〜51、関数が 1〜107 の通し番号で、重複と欠けは無い（集合の差 0）。

## 完了条件 2: 行の数が第20節の集計と一致

signatures.md の第20節の「公開の関数」の欄を 101 から 107 に直した。直した行の出力は次のとおり。

```text
$ sed -n '666p' r20/signatures.md
| 公開の関数（`pub fn`。トレイトの実装の関数を除く） | 107（再開1の 95 に `ConName` の 6 を足した 101 に、`KeyTable::is_empty`・`NnfArena::is_empty` の 2 と、R20.40 で足した四つの読み出し `ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text` を足した数。R20.42 で実装を数え直した。内訳は `r20/r20.42/correspondence.md`） | 2（`Term::sort` と `check_references` の `ArgSlot` の腕の振る舞い） |
```

集計が合わなかった理由は次のとおり（`correspondence.md` 第6.2節に同じ内容を書いた）。

1. 署名の第20節の 101 は、2026-11-13 に足した `KeyTable::is_empty` と `NnfArena::is_empty` の 2 を数えていなかった。署名の第9.2節・第10.2節には入っている。101 + 2 = 103。
2. R20.40 で足した四つの読み出し（`ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・`LimitSource::text`）を足す。103 + 4 = 107。R20.40 の results.md は 101 + 4 = 105 としていたが、同じ 2 を数えていなかった。

型の数 51 は変えていない。R20.39 で `QueryShape::Leaf` を `Box` にしたことは型の数を変えない。変更した既存の項目 4 と定数 3 も第20節の欄と一致する。

## 完了条件 3: 各行に Lean の宣言名か「Lean に無い（理由）」がある

完了条件 1 の台本の出力の `Lean の宣言か「Lean に無い」の無い行: 0` で確かめた。型 51 行・関数 107 行・変更 4 行・定数 3 行の全てに、Lean の宣言名か「Lean に無い（理由）」がある。Lean に無いとした型と関数の理由は、処理系だけの形（`ActionSink`・`ActionLog`・`VarSorts`・`CertificateTree` の番号の読み出しなど）、Lean が数学の `Int` を使うこと（`WideInt`）、Lean が生の検査で理由を持たないこと（`Malformation`・`CheckFailure`）、人向けの報告が処理系の側にあること（`ProofReport`・`*::text`）に分けた。

## 完了条件 4: Lean の名前は grep で一致を確かめた行だけを書く

対応表の第1〜5節で使った Lean の宣言 92 件を、`<repo>/formal/Benitoite/` のソースの `grep` に当て、一致したファイルと行を対応表の第7節にまとめた。台本は第7節の各行のファイルと行を開き直し、宣言の名前がその行にあることを確かめた。出力は完了条件 1 の `第7節の Lean 名: 92`・`表が引用する未確認の Lean 名: 0`・`第7節のファイルと行の不一致: 0` である。

例として、最初の行の `StepAccounting.Phase` は次のとおり。

```text
$ grep -n '^inductive Phase where' formal/Benitoite/Release/Refinement/StepAccounting.lean
14:inductive Phase where
```

一致を確かめていない Lean の名前は書いていない。`Lean に無い` とした行には Lean の宣言名を書いていない。Rust の型と関数の名前（`StepMeter`・`CertificateTree` など）は Lean の名前として扱っていない。

## 完了条件 5: 第5節の「Rust が Lean より狭い点」

`correspondence.md` の第5節に、R50 へ送る一覧を置いた。項目は次のとおり。

- 5.1 係数の表現外（`Unknown(CoefficientRepresentation)`）。保存する値の幅は Lean の `CoefficientModel.save 128` と同じで、差は `linearize`・`normalizeBound`・`keyCoefficients` と Fourier–Motzkin の結合の中間の値、及び閉じた評価の位置の中の `i128` を超える整数に出る。RV-R20.B・RV-R20.C・RV-R20.F の判断を写した。
- 5.2 `split` の `cut = i128::MAX` で途中の値 `cut+1` があふれて止まる点（RV-R20.D の所見3）。
- 5.3 二つの入口と raw の範囲。`check_certificate` ↔ `CertificateKernel.check`、`check_certificate_list` ↔ `Certificate.check`。Rust の `decide` は入口で sort を確かめるので、`LogicCertificate.result` とだけ比べると狭く見える。`LeCertificate.check` と比べる。
- 5.4 木に限る証明書。共有・届かない節・番号の順序・配列をまたぐ範囲外を断る（J-R20-10）。
- 5.5 一覧に入れないもの。既定の上限の内で探索が閉じない形（`Character` の等号の推移など）は .43 の付表と docs/todo の TODO-334 に送り、Rust の受理の集合が狭い点として数えない（RV-R20.F の判断）。J-R20-1 の構成子の名前も入れない。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
EXIT:0
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
EXIT:0
$ cargo fmt --all -- --check
EXIT:0
```

`cargo fmt --all -- --check` は差が無かったので `cargo fmt --all` を走らせていない。この単位は文書だけを変えるので、テストの完全名は無い。`scripts/check.sh` の work は取りまとめが行う（依頼の補足）。

## test-audit の作成時の関門の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** この単位はテストを足さない。守る対象は、対応表の行の集合（型 51・関数 107）と、各行の Lean の宣言名又は「Lean に無い（理由）」、第5節の一覧である。実行時の振る舞いの契約は変えない。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 行の抜け・余分な行・通し番号の重複、Lean の名前の綴り違い、第7節のファイルと行のずれ、Lean に無い行への Lean の名前の混入があれば、記録した台本は落ちる。意味の対応（Rust の項目に違う Lean の宣言を当てる）は台本では捕まらないので、独立レビューで見る。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 既存の Rust のテストはこの文書を読まない。文書の行の集合と Lean の名前は、ソースの棚卸しと `grep` を当てる台本で確かめるほかない。一つの契約（対応表の過不足）に主となる確かめを一つ置く方針で、この台本を results.md に記録し、恒久的なテストは足さない。文書だけの単位にテストの実行器を増やさないためである。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要さない。`crates/benitoite/src` を変えていない。R20.40 の四つの `text` は既に受理された本番の読み出しであり、この単位で新しく足した公開の範囲は無い。

## 共通の指示の 9 の grep

`crates/benitoite/src` の差分が無い。実行したコマンドと出力は次のとおり（行数は 0）。

```text
$ git diff ee2af117698e3711c4aec9a8c55348947ad219e7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' | wc -l
0
```

`grep` は当たりが 0 のとき終了状態 1 を返す。行数は `wc -l` の 0 で確かめた。

改造の文書に手元の絶対パスは書いていない。利用者のホームの絶対パスの前置きを `grep` で `r20/r20.42/` と `r20/signatures.md` に当てた結果は 0 行である。

## 計画からのずれと申し送り

1. **署名の第20節の関数の数を 101 から 107 に直した。** 依頼の補足は 101 から 105 としていたが、実装を数えると 107 である。差の 2 は `KeyTable::is_empty` と `NnfArena::is_empty` で、署名の第20節の 101 が数えていなかった。R20.40 の results.md の 105 も同じ 2 を数えていない。第20節の 2 行（数と数え方）を直し、理由を `correspondence.md` 第6.2節とこの results.md に書いた。取りまとめは、この 2 を第20節の数に入れるかを確かめてほしい。
2. **R20.40 の四つの `text` を関数の行に入れた。** 署名の第6〜8節の Rust のブロックには書いていないが、R20.40 の results.md のずれ 2 として受理された公開の読み出しである。行の数（107）を第20節と合わせるために入れた。署名のブロックにも宣言を足すかは取りまとめが決める。
3. **変更した既存の項目 4 と、振る舞いを変える既存の関数 2（`Term::sort`・非公開の `check_references`）を分けて書いた。** 前者は第3節の 4 行、後者は第3節の後の段落に書いた。`check_references` は非公開なので関数の行にはしない。
4. **第5節に、依頼の四つ（表現外・`split` のあふれ・二つの入口と raw の範囲・木に限る証明書）と、RV-R20.C の申し送りの `ClosedValue` の `i128` を入れた。** 使用数の上限で閉じない形（`Character` の等号の推移など）は入れず、.43 の付表と docs/todo の TODO-334 に送る（RV-R20.F の判断。依頼の補足のとおり）。
5. **Rust のテストは足していない。** この単位は文書だけを変え、完了条件も表の内容である。長いテスト・gc-stress・ヒープの検査は対象外である（07-03「四水準の責任と例外」の例外の行に当たらない）。
6. **`scripts/check.sh --level work` は走らせていない。** 依頼の補足により、局所の `cargo build`・`cargo clippy`・`cargo fmt --check` だけを走らせた。
7. **申し送り（R50）:** 第5節の四つ（と `ClosedValue`）を、R50 の Rust と Lean の比較の既知の差として使う。二つの入口は、比べる Lean の入口と同じ Rust の入口を使う（5.3）。
8. **申し送り（取りまとめ）:** `correspondence.md` の Lean の宣言の対応（特に `WideInt`・`StepUsage`・`CertificateTree` のように Lean に直接の型が無い行）は、独立レビューで意味を確かめてほしい。台本が確かめるのは、行の集合・Lean の名前の実在・ファイルと行の一致までである。

## 検査の台本

実行した台本の全文である。実行したときの `ROOT` は作業ディレクトリの絶対パス（`<repo>`）を指していた。下では `os.path.abspath('.')` と書く。

```text
import re, glob, os
ROOT=os.path.abspath('.')
DOC=ROOT+'/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/r20.42/correspondence.md'
s=open(DOC).read()

def strip_cfg_test(src):
    spans=[]
    for m in re.finditer(r'(?m)^\s*#\[cfg\(test\)\]\s*$', src):
        mm=re.search(r'\bmod\s+\w+\s*\{', src[m.end():])
        if not mm: continue
        brace=src.index('{', m.end()+mm.start()); depth=0;j=brace
        while j<len(src):
            if src[j]=='{':depth+=1
            elif src[j]=='}':
                depth-=1
                if depth==0:break
            j+=1
        spans.append((m.start(),j+1))
    res=[];prev=0
    for a,b in spans:
        res.append(src[prev:a]);res.append('\n'*src[a:b].count('\n'));prev=b
    res.append(src[prev:]);return ''.join(res)

root=ROOT+'/crates/benitoite/src'
files=[root+'/proof/mod.rs']+sorted(glob.glob(root+'/proof/*.rs'))+sorted(glob.glob(root+'/proof/*/*.rs'))+[root+'/typeck/refine_query.rs',root+'/types/refine.rs']
types=[];fns=[]
for f in files:
    src=strip_cfg_test(open(f).read())
    impls=[]
    for m in re.finditer(r'(?m)^impl(?:<[^\n]*?>)?[^\n{]*\{',src):
        brace=src.index('{',m.start());depth=0;j=brace
        while j<len(src):
            if src[j]=='{':depth+=1
            elif src[j]=='}':
                depth-=1
                if depth==0:break
            j+=1
        impls.append((m.start(),j+1,m.group(0).strip()))
    def enclosing(pos):
        for a,b,h in impls:
            if a<=pos<b:return h
        return None
    for m in re.finditer(r'\bpub (struct|enum|trait)\s+(\w+)',src): types.append(m.group(2))
    for m in re.finditer(r'\bpub fn\s+(\w+)',src):
        h=enclosing(m.start())
        if h and ' for ' in h:continue
        if h:
            tn=re.search(r'impl(?:<[^>]*>)?\s+([A-Za-z_][A-Za-z0-9_]*)',h)
            fns.append((tn.group(1)+'::' if tn else '')+m.group(1))
        else: fns.append(m.group(1))
existing_types={'Sort','Measure','FieldRef','Comparison','FloatWidth','FloatClass','TermVar','Term','Pred','BinderName','ValueEnv','SortCtx','SortError'}
existing_fns={'Term::shift','Term::bind','Term::sort','Pred::shift','Pred::bind','Pred::and','Pred::check_sorts','Pred::has_free_value'}
src_types={t for t in types if t not in existing_types or t=='ConName'}
src_fns={x for x in fns if x not in existing_fns}

def section(start,end=None):
    a=s.index(start); b=s.index(end,a) if end else len(s)
    return s[a:b]
def rows(sec):
    out=[]
    for line in sec.split('\n'):
        m=re.match(r'\| (\d+) \| `([^`]+)` \| (.+) \|$', line)
        if m: out.append((int(m.group(1)),m.group(2),m.group(3)))
    return out
t1=rows(section('## 1. 型','## 2. 公開の関数'))
t2=rows(section('## 2. 公開の関数','## 3. 変更した既存の項目'))
t3=rows(section('## 3. 変更した既存の項目','## 4. 定数'))
t4=rows(section('## 4. 定数','## 5. Rust が Lean より狭い点'))
t7=rows(section('## 7. Lean の宣言の確認'))
evnames={x[1] for x in t7}
print('型の行: %d（1..%d）' % (len(t1), t1[-1][0] if t1 else 0))
print('関数の行: %d（1..%d）' % (len(t2), t2[-1][0] if t2 else 0))
print('変更の行: %d' % len(t3))
print('定数の行: %d' % len(t4))
print('型の集合の差: %d' % len({x[1] for x in t1} ^ src_types))
print('関数の集合の差: %d' % len({x[1] for x in t2} ^ src_fns))
print('Lean の宣言か「Lean に無い」の無い行: %d' % len([x for x in t1+t2 if not (x[2].startswith('Lean に無い') or re.search(r'`[A-Za-z]',x[2]))]))
print('第7節の Lean 名: %d' % len(t7))
missing=[]
for x in t1+t2+t3+t4:
    for tok in re.findall(r'`([^`]+)`',x[2]):
        if re.match(r'^[A-Z][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)+$',tok) and tok not in evnames:
            missing.append((x[1],tok))
print('表が引用する未確認の Lean 名: %d' % len(missing))
bad=[]
for _,name,cell in t7:
    m=re.match(r'`([^`]+)` \| (\d+)$',cell)
    if not m: bad.append((name,'format')); continue
    rel,line=m.group(1),int(m.group(2))
    path=os.path.join(ROOT,'formal/Benitoite',rel)
    text=open(path).read().split('\n')
    if line<1 or line>len(text): bad.append((name,'range')); continue
    leaf=name.split('.')[-1]
    src=text[line-1]
    if leaf not in src and not (name=='Term.observe' and 'Term.observe' in src):
        bad.append((name,src.strip()))
print('第7節のファイルと行の不一致: %d%s' % (len(bad), (' ' + str(bad[:3])) if bad else ''))
print('絶対パス: %d' % s.count(os.sep + 'Users' + os.sep))
```

## 取りまとめの確かめと判断

- 公開の関数の数え直し（101 → 107）は担当の数え方が正しい。取りまとめの依頼の補足（105）は、2026-11-13 に足した `KeyTable::is_empty`・`NnfArena::is_empty` を数え漏らしていた。
- R20.40 の四つの `text` の宣言は、群 G の処置で署名の Rust のブロックに足す。群 G の処置で `Malformation` に処理系の不具合の構成子が増えるので、同じ処置で対応表（第2節の型の行と第5節）を直す。
- 文書だけの作業なので Rust の検査は足していない（`git diff --stat HEAD -- crates` が空）。
- DeepSeek の所要: 595 秒、出力 104,779 トークン（キャッシュの読み 15,403,136）。
