# R20.43 全処理の計上の照合と再帰の測り直しの結果

## 基準

- 基準のコミット（B_WORK）: `b557dfff241e292f5f46718efb8903b8f134c151`
- 作業ブランチ: `m014/r20.43`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git log`・`git diff` を使った。
- 変えたファイル:
  - `crates/benitoite/examples/stack_probe.rs`
  - `crates/benitoite/examples/stack_probe/support.rs`
  - 新規 `r20/r20.43/accounting.md`
  - 新規 `r20/r20.43/results.md`（このファイル）
- `crates/benitoite/src` は変えていない。`git diff B_WORK -- crates/benitoite/src` は空である。
- `git diff --stat B_WORK` は `stack_probe.rs` と `support.rs` の 2 ファイル（140 行追加・8 行削除）を示す。`accounting.md` と `results.md` は新規の未追跡ファイルである。

## 作業の概要

(1) `r20/r20.43/accounting.md` に、`l30/l/r20-contract.md` の 11 行の照合表、`src/proof/` の全ての `loop`・`while`・`for` の付表（267 個）、計上器を受け取らない公開の関数の付表（62 件）、計上の外の仕事とこれまでの群からの申し送りを置いた。

(2) `examples/stack_probe.rs` に段 `proof` と四つの形 `proof-conjunction`・`proof-disjunction`・`proof-negation`・`proof-certificate` を足した。各形は上限 `u64::MAX` で `decide` を呼び、結果が `Proved`、使用数が入力の節の数以上、終わりの予約数が 0 であることを確かめてから成功を返す。あわせて `support.rs` の `refined-type` の深さの式を、R20.04 から申し送られた `n + 3` から実際の型の入れ子 `2n + 2` に直した。

この単位の完了条件は、テストの完全名ではなく、照合表と `examples/stack_probe` の実行である。`cargo test -p benitoite --lib -- --exact <名前>` で確かめる項目は無い。

## 完了条件 1: 照合表の 11 行が埋まり、計上しないループが 0 件

### 11 行の照合表

`accounting.md` の第1節の表は 11 行で、各行に処理・読者、Rust の実装の関数と行、基本操作への対応、判定を書いた。実行したコマンドと出力:

```text
$ python3 - <<'PY'
from pathlib import Path
lines=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/r20.43/accounting.md').read_text().splitlines()
sec=False; rows=0
for l in lines:
    if l.startswith('## 1. '): sec=True; continue
    if sec and l.startswith('## 2. '): break
    if sec and l.startswith('| ') and not l.startswith('| #') and not l.startswith('|---'): rows+=1
print('11-row table rows:', rows)
PY
11-row table rows: 11
```

### ループの被覆

`accounting.md` の付表 A の (ファイル, 行) の集合と、`crates/benitoite/src/proof/` の `#[cfg(test)] mod tests` の外の `loop`・`while`・`for` の集合を比べた。`impl ... for`・`for<'id>`・文字列定数の中の `for` は除いた。実行したコマンドと出力:

```text
$ python3 <tmp>/check_r20_43.py
table entries: 267
source entries: 267
missing from table: 0
extra in table: 0
```

台本の全文はこのファイルの末尾に置いた。付表 A の内訳は、計上 230・定数 18・補助 17・計上器 2 で、合計 267 である。定数は Lean の登録表と固定の子の数、補助は要素の生成・比較・破棄の側で数える反復、計上器は `StepMeter` 自身の実装である。数えずに可変長の仕事をするループは 0 件である。

```text
$ python3 - <<'PY'
from pathlib import Path
from collections import Counter
lines=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/r20.43/accounting.md').read_text().splitlines()
start=None
for i,l in enumerate(lines):
    if l.startswith('| ファイル | 関数 | 行 | 分類 |'): start=i+2; break
c=Counter(); loops=Counter()
for l in lines[start:]:
    if not l.startswith('|'): break
    parts=[x.strip() for x in l.strip().strip('|').split('|')]
    cat=parts[3]; n=len([x for x in parts[2].split(',') if x.strip()])
    c[cat]+=1; loops[cat]+=n
print('loop rows:', sum(c.values()))
print('loop counts:', dict(loops), 'total:', sum(loops.values()))
PY
loop rows: 150
loop counts: {'計上': 230, '定数': 18, '補助': 17, '計上器': 2} total: 267
```

### 計上器を受け取らない公開の関数

```text
$ python3 <tmp>/check_r20_43_pub.py
public without meter: 62
plain pub: 39
pub(crate)/pub(super): 23
VarSorts entries: [('query.rs', 51, 'pub', 'insert'), ('query.rs', 62, 'pub', 'get')]
```

62 件のうち、O(1) でないのは `VarSorts::insert`・`get` の 2 件だけである。どちらも判定の外の問い合わせの構築であり、`query.rs` の冒頭が steps に数えないと定める。判定の内側の `BTreeMap` の照会は一回の `CompareWord` として数える。この例外は `accounting.md` の 3.4 と 4.1 の 8 に記録した。

## 完了条件 2: 四つの形の最小のスタックが深さ 1,000 と 100,000 で 16 KiB の刻みの中で等しい

実行したコマンドと出力（`-q` は cargo の進捗を消すためだけに付けた。`stack_probe` の引数は detail.md 第7.3節のとおり）:

```text
$ cargo run --release -p benitoite --example stack_probe -- measure proof-conjunction 1000 proof
proof-conjunction,proof,1000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-conjunction 100000 proof
proof-conjunction,proof,100000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-disjunction 1000 proof
proof-disjunction,proof,1000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-disjunction 100000 proof
proof-disjunction,proof,100000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-negation 1000 proof
proof-negation,proof,1000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-negation 100000 proof
proof-negation,proof,100000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-certificate 1000 proof
proof-certificate,proof,1000,16384,16384,0
$ cargo run --release -p benitoite --example stack_probe -- measure proof-certificate 100000 proof
proof-certificate,proof,100000,16384,16384,0
```

四つの形の最小のスタック（出力の `large`）は、深さ 1,000 と 100,000 のどちらも 16,384 byte で等しい。各実行の外側の時間は、proof-conjunction が 0.62 秒と 3.10 秒、proof-disjunction が 0.75 秒と 2.64 秒、proof-negation が 0.49 秒と 1.95 秒、proof-certificate が 0.48 秒と 4.13 秒だった（`/usr/bin/time -p` の real）。

各実行は `proof_stage` の中で、`Proved`、`usage.used >= measures.input_nodes`、`usage.reserved == 0` を確かめている。入口で止まった実行（`Unknown`・`Unproved`・`Rejected`）は子のプロセスが終了 2 を返し、`minimum` はそれを成功として扱わない。

### 既存の四つの形（付随の確認）

detail.md 第7.3節の既存の四つの形も測った。`refined-type` は式を直した後に成功する。

```text
$ cargo run --release -p benitoite --example stack_probe -- measure list-type max all
list-type,all,997,770048,1540096,1543
$ cargo run --release -p benitoite --example stack_probe -- measure function-type max all
function-type,all,997,491520,983040,985
$ cargo run --release -p benitoite --example stack_probe -- measure refined-type max all
refined-type,all,499,376832,737280,1441
$ cargo run --release -p benitoite --example stack_probe -- measure refinement-predicate max all
refinement-predicate,all,993,49152,81920,65
```

`refined-type` の式は、以前の `n + 3` では `n = 997` で E0208（型の入れ子の上限 1000）になった。実際の型の入れ子は一巡ごとに二段なので `2n + 2` に直し、`n = 499`（型の入れ子 1000）で成功する。深さを下げたのではなく、式を実際の数え方に合わせた。R20.04 の結果がこの失敗を記録し、形の直しをこの単位へ申し送っていた。

## 完了条件 3: 第7節の群 H の work が終了0

未実施。取りまとめの補足のとおり、第7節の work（`scripts/check.sh --level work --base <B_WORK> --only ... ,release_stack`、release_stack、O027 の最大常駐量の計測）は取りまとめが実行する。この単位では局所の検査だけを行った。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.69s
$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.54s
$ cargo fmt --all -- --check
（出力なし、終了 0）
```

`cargo fmt --all -- --check` は変更の後に一度実行し、終了 0 だった。

## 共通の指示の 9 の grep

```text
$ git diff b557dfff241e292f5f46718efb8903b8f134c151 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし、終了 1）
```

`src` の差分は空なので、当たる行は 0 行である。examples も同じ式で確かめた。

```text
$ git diff b557dfff241e292f5f46718efb8903b8f134c151 -- crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            let shape = shape.clone();
```

この 1 行は、コマンドラインの形の名前（`&String`）を測るスレッドへ移すための複製である。名前は固定の短い文字列で、入力の長さに比例する仕事ではない。`unwrap`・`expect`・数値の `as` の変換は examples にも無い。

## test-audit の作成時の関門の四つの問い

この単位は `#[cfg(test)]` のテストを足していない。完了条件は `examples/stack_probe` の実行で確かめる。四つの問いには、その実行について答える。

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るか。** 深い連言・選言・否定・証明書について、`decide` が `Proved` を返し、使用数が入力の節の数以上で、終わりの予約数が 0 であり、最小のスタックが深さに依らず等しいことを守る。これは R20 の判定の入口の到達と後始末、および非再帰の走査の契約である。
2. **どんな現実的な退行があれば失敗するか。** `pred_size`・`check_sorts`・`closed_true`・`normalize`・証明書の検査・`Pred` の `Drop` のどれかが深さに比例して Rust のスタックを使う形に戻る。上限の手前で `Unknown` を返す。予約を破棄しない。入力の節を数えずに使用数を入力より小さくする。どれでも子のプロセスが終了 2 になるか、最小のスタックが深さで変わる。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `proof::term`・`proof::nnf`・`proof::search`・`proof::kernel::refute` の長いテストは深い入力の正しさを確かめるが、Rust のスタックの最小量は測らない。`pipeline` の `stages_fit_the_measured_stack_` は構文解析からコード生成までで、`proof` の段を通らない。`examples/stack_probe` がこの境界の唯一の測定である。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。`example` と `support` だけを変え、`decide` の公開の署名・型・フラグ・ラッパーは変えていない。`stack_probe` は既存の公開の `decide` を呼ぶ。

## 計画からのずれと申し送り

1. **依頼文の写しと units.md の食い違い。** 依頼文の units.md の写しは、R20.43 の目的の括弧のうち「探索の積み重ね（`frames`・`pending`・試行の `steps`）の要素の計上」と「捨てる試行の `close_atom_at` を述語の構造の索引で引く案と、索引の無い今の実装で原子が選言の後にある形の使用数が三乗に近く増えること」を落としていた。文書（`r20/units.md`）を正とし、`accounting.md` の 4.2・4.3 に両方を書いた。
2. **`refined-type` の深さの式を直した。** 依頼の四つの新しい形の外だが、`support.rs` の変更として、R20.04 から申し送られた `n + 3` を `2n + 2` に直した。以前は `measure refined-type max all` が E0208 で終了 2 になった。直した後は `refined-type,all,499,376832,737280,1441` で終了 0 になる。深さを下げたのではなく、型の入れ子の実際の数え方に式を合わせた。
3. **第7節の work は未実施。** 取りまとめが `release_stack` と O027 の最大常駐量の計測を含めて実行する。この単位の結果は、その work の代わりにならない。
4. **`VarSorts::insert`・`get` の O(log n)。** 判定の外の問い合わせの構築なので steps に数えないが、signatures.md 第1.3節第2項の「O(1) の読み出し」の文言とは合わない。`src/proof` はこの単位の触るファイルではないので直さず、`accounting.md` の 3.4・4.1 の 8 に例外として記録した。signatures を直すか、計上器を受け取る構築の入口を足すかは取りまとめが決める。
5. **R20.41 の detail.md 第5.1節の wasm32 の記録。** `r20/detail.md` の 251 行は E0463（標準ライブラリの不在）と書くが、R20.41 の結果では標準ライブラリは入っており、`errno` と `signal-hook-registry` で止まる。detail.md は触るファイルではないので直さず、`accounting.md` の 4.7 に食い違いを記録した。O081・J30-1 の未閉鎖と代表 12 件は R20.41 のとおり。
6. **群 F の確認の所見 12・15。** 所見 12（開いた枝と停止の経路の中間の木の予約）は `search/mod.rs` の 1110〜1128 行で開いた枝の `discard_reservations` が呼ばれ、閉じている。所見 15（`arithmetic_at` の戻し）は `cases_left_restores_arithmetic_marker`（`search/mod.rs` 1715 行）で閉じている。どちらもこの単位では直していない。
7. **G9・F17 のコメント。** `proof/realize.rs` の 7 行と `typeck/refine_query.rs` の 114 行は、まだ signatures.md を引く。触るファイルではないので直さず、`accounting.md` の 4.1 の 14 と本項に申し送る。
8. **`close_atom_at` の索引。** この単位では実装しない。原子が選言の後にある形の三乗に近い増え方と、索引の案を `accounting.md` の 4.3 に記録した。docs/todo の TODO-334 と R70 の測定へ送る。
9. **算術の費用の残り。** 既定の上限で `StepsExhausted` になる 601 件と Character の等号の推移の 189,444 は、`accounting.md` の 4.5 に記録した。R20.29a の設計の費用であり、docs/todo の TODO-334 で測る。
10. **丸めない消去を先に置く順。** 費用の大きさは測っていない。順の理由と、丸めた消去を先に試す案を `accounting.md` の 4.4 に記録した。
11. **`destroy_reserved` が `Ticket` を経ない点。** `steps.rs` 246 行の `pub(crate)` の入口で、`CertificateTree::discard_reservations` が使う。今の呼び出しは木を作った同じ計上器の中だけで、木を消費する。可視性を `proof` に狭めるかは取りまとめが決める。`accounting.md` の 4.1 の 4 に記録した。
12. **計上の外の仕事。** `scope::Target`・`Range` の内部、`Key` の `Drop`、`NnfArena::truncate` の `Literal` の述語、`AssignmentSorts` の `HashMap`、`BTreeMap` の照会、置換の `Hyp` の鎖、葉の検査の段の印を `accounting.md` の 4.1 に記録した。受理は変えない。

## 末尾: 検証の台本

ループの被覆を確かめた台本の全文である。

```python
import os, re
from pathlib import Path
root = Path('crates/benitoite/src/proof')
table = set()
in_table = False
for line in Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/r20.43/accounting.md').read_text().splitlines():
    if line.startswith('| ファイル | 関数 | 行 | 分類 |'):
        in_table = True
        continue
    if in_table:
        if not line.startswith('|'):
            break
        parts = [p.strip() for p in line.strip().strip('|').split('|')]
        if len(parts) < 4 or parts[0].startswith('---'):
            continue
        f = parts[0].strip('`')
        for n in parts[2].split(','):
            table.add((f, int(n.strip())))
source = set()
false = re.compile(r'\bimpl\b.*\bfor\b')
for dirpath, _, names in os.walk(root):
    for name in sorted(names):
        if not name.endswith('.rs'):
            continue
        path = Path(dirpath) / name
        rel = str(path.relative_to(root))
        lines = path.read_text().splitlines()
        test_start = len(lines) + 1
        for i, l in enumerate(lines, 1):
            if re.match(r'\s*#\[cfg\(test\)\]', l):
                test_start = i
                break
        for i, l in enumerate(lines[:test_start-1], 1):
            if 'for<' in l or l.lstrip().startswith('//') or false.search(l):
                continue
            if 'const ' in l or '= "' in l:
                continue
            if re.search(r'(?<![A-Za-z_])(loop|while|for)(?![A-Za-z_])', l):
                source.add((rel, i))
print('table entries:', len(table))
print('source entries:', len(source))
print('missing from table:', len(source - table))
print('extra in table:', len(table - source))
```

公開の関数の台本の全文である。

```python
import os, re
from pathlib import Path
root = Path('crates/benitoite/src/proof')
found = []
for dirpath, _, names in os.walk(root):
    for name in sorted(names):
        if not name.endswith('.rs'):
            continue
        path = Path(dirpath) / name
        rel = str(path.relative_to(root))
        lines = path.read_text().splitlines()
        test_start = len(lines) + 1
        for i, l in enumerate(lines, 1):
            if re.match(r'\s*#\[cfg\(test\)\]', l):
                test_start = i
                break
        i = 0
        while i < test_start - 1:
            m = re.match(r'\s*(pub(?:\([^)]*\))?)\s+(?:const\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)', lines[i])
            if m:
                sig = []
                j = i
                while j < test_start - 1:
                    sig.append(lines[j].strip())
                    if '{' in lines[j]:
                        break
                    j += 1
                s = ' '.join(sig)
                if not re.search(r'meter\s*:', s):
                    found.append((rel, i + 1, m.group(1), m.group(2)))
            i += 1
print('public without meter:', len(found))
print('plain pub:', sum(1 for x in found if x[2] == 'pub'))
print('pub(crate)/pub(super):', sum(1 for x in found if x[2] != 'pub'))
print('VarSorts entries:', [x for x in found if x[3] in ('insert','get') and 'query.rs' in x[0]])
```

## 段の最後の work（取りまとめ、detail.md 第7.2節の .43 の行）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `b557dfff2`（群 G の処置の取り込み） |
| コマンド | `/usr/bin/time -l scripts/check.sh --level work --base b557dfff241e292f5f46718efb8903b8f134c151 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1708 件成功・32 件 ignored。release_stack 10 件成功 |
| 外側の時間 | 299 秒 |
| 最大常駐量（O027） | 5,586,780,160 バイト（`/usr/bin/time -l` の maximum resident set size。cargo と全ての子を含む） |
| 反例の台本 | `bash 改造/r10a/r10a-stage-fix/sweep/run.sh <target>/debug/benitoite`。87 件で `misses=0`、終了 0。.40 の取り込みの後にも走らせる決まり（detail.md 第7.4節）だったが、取りまとめが走らせ忘れ、この .43 の後の一回でまとめて確かめた |

- stack_probe の第7.3節の形は担当が測った（上の「完了条件」の 2）。
- 照合表の付表 C に、群 E〜G から .43 へ回した申し送り（群 G の所見7・8 を含む）が全て載っていることを取りまとめが確かめた。
- DeepSeek の所要: 1,111 秒、出力 102,804 トークン（キャッシュの読み 29,707,520）。
