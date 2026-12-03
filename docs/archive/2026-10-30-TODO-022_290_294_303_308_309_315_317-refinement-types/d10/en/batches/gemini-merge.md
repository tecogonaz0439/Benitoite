# Gemini の訳の取り込み（D10-G.01〜G.05 を 0.0.14 の V10 へ）

改造の README の 2026-12-01 の決定「Gemini の訳を 0.0.14 に取り込む」に従い、Gemini が退避の版 `3df4d51777cf2e9fc9117d5bdff80696a801e05a` から作り直した 5 コミットを、0.0.14 の V10 の先頭 `c58d09abb4dabf2df8f6ec8da942b4be99c24f0e`（以下、基準）へ当てた記録である。作業の枝は `m014/v10-gemini-merge` である。

今の付録（08-01〜08-04）の英語版と日本語版は Gemini の版である。その作業の記録は [`B22-gemini.md`](B22-gemini.md) と `parts/gemini/` にある。Codex の回の [`B22.md`](B22.md) と `parts/08-03.part1`〜`part8.md` は経緯として残しており、今の付録とは違う訳を記録している。取り込みの後に Gemini が足した G.06・G.07 と、そのレビューの後の状態は、末尾の「G.06・G.07 とレビューの後」にある。

## 方法

取り込む元の 5 コミットを、順に `git cherry-pick -x` で当てた（3 方向のマージ）。ぶつかりは次の方針で解いた。

- 付録の 8 ファイル（英日の 08-01〜08-04）は、各コミットの Gemini の版をそのまま採った。`ce73484b5bca9640e8ea1ac2c21cac91c68c2c5a`（Codex の訳の終わり）から基準までに付録の変更はない。
- 付録の外の章でぶつかったのは、日本語版の 3 行目の `訳の元` の行だけである。基準の側を採り、最後に全章の `訳の元` を取り込み後の英語版に合わせた（後述）。Gemini の本文の直しは、どれもぶつからずに入った。
- 改造の記録で Codex の回と同名のものは、Codex の記録を残し、Gemini の記録を名前を変えて並べた（後述）。

| 取り込んだコミット | 元のコミット | 内容 |
|---|---|---|
| `0ff65f9da3bf4b4561b18f54dab316597c153636` | `6aba4d946` | D10-G.01: 08-01・08-02 の所見の処置と、付録 4 章の英日 |
| `ad7b1d1d40da3b1832ebc356b31b07b9ddf4cadc` | `7bc97bfca` | D10-G.02: RV-D10-G.01 の処置 |
| `5a59227ab18ba2796bfc02dc003664b0a621d0e4` | `a3cf26eab` | D10-G.03: B23 の残りの所見と日本語版の注記の直し |
| `e10e354553ab3915e7311e8e893b6aab47e62e38` | `decb760f8` | D10-G.04: 設計者の決定 4 点の反映 |
| `3d278ff4810b4eba3c962498a9dc1e932889c9f5` | `2c7f38580` | D10-G.05: RV-D10-G.04 の処置 |
| `95bb87ad58923f1074b4c13fb7115b22c61710b2` | （追加の直し） | `訳の元` 6 章と `headings.tsv` |

## ぶつかりの解き方

| コミット | ファイル | 箇所 | 解き方 |
|---|---|---|---|
| G.01 | `docs/design/08-appendix/08-03-language-surveys.md`・`08-04-fp-syntax-comparison.md` | 全体 | Gemini の版を採った |
| G.01 | `docs/ja/design/08-appendix/08-01`〜`08-04`（4 ファイル） | 全体（両側の追加） | Gemini の版を採った |
| G.01 | `docs/design/08-appendix/08-01`・`08-02` | 自動のマージ | 結果が Gemini の版と一致することを確かめた |
| G.01 | `d10/en/batches/B22.md` | 全体（両側の追加） | Codex の版を残し、Gemini の版を `B22-gemini.md` に置いた |
| G.01 | `d10/en/parts/08-03.part1`〜`part6.md` | 全体（両側の追加） | Codex の版（part1〜part8）を残し、Gemini の版を `parts/gemini/` に置いた |
| G.01 | `reviews/RV-D10-EN.22-handling.md` | 全体（両側の追加） | Codex の版を残し、Gemini の版を `RV-D10-EN.22-handling-gemini.md` に置いた |
| G.01 | `reviews/RV-D10-EN.22.md` | なし | 両側の内容が一致したので一つのままとした |
| G.01 | `d10/en/headings.tsv` | 付録の 9 行 | 基準の側を残し、最後の直しで作り直した（後述） |
| G.02 | `d10/en/batches/B22.md`、`parts/08-03.part3`・`part4`・`part6.md` | Gemini の直し | Codex の版を残し、`B22-gemini.md` と `parts/gemini/` の側へ当てた |
| G.03 | 日本語版 `01-12`・`02-04`・`02-05`・`06-06`・`07-03` | 3 行目（`訳の元`） | 基準の側を採った |
| G.04 | 日本語版 `02-04`・`02-05`・`07-03`・`07-04` | 3 行目（`訳の元`） | 基準の側を採った |
| G.05 | なし | — | ぶつかりはない。日本語版 07-04 の `非純粋（impure）` の 2 箇所は基準にすでに同じ変更があり、このコミットの 07-04 の差分は空になった |

G.03・G.04 の `tools/` の新しい台本（`verify_g03.py`・`check_en_jp_residue.py`・`verify_phrase_diff.py`）、`G03.md`・`G04.md`・`G05.md`、`reviews/RV-D10-G.*` はそのまま入った。基準の `tools/check_terms.py` などの Codex の台本は変えていない。

## 名前を変えた記録

| Gemini の枝での名前 | 取り込み後の名前 |
|---|---|
| `d10/en/batches/B22.md` | [`d10/en/batches/B22-gemini.md`](B22-gemini.md) |
| `d10/en/parts/08-03.part1.md`〜`part6.md` | `d10/en/parts/gemini/08-03.part1.md`〜`part6.md` |
| `reviews/RV-D10-EN.22-handling.md` | [`reviews/RV-D10-EN.22-handling-gemini.md`](../../../reviews/RV-D10-EN.22-handling-gemini.md) |

名前を変えたファイルの中身は、Gemini の枝の先頭 `2c7f38580` の同名のファイルとバイト単位で一致する。Gemini の記録（`B22-gemini.md`、`G03.md`〜`G05.md`、`reviews/RV-D10-G.*`、`RV-D10-EN.22-handling-gemini.md`）が文中で `B22.md`・`parts/08-03.partN.md`・`RV-D10-EN.22-handling.md` と書いている箇所は、上の表の取り込み後の名前を指す。これらはコードの書式で書いたパスで、Markdown のリンクではないので、文は変えていない。

`parts/` の部分のファイルは設計書の章を分けた断片であり、中のリンクは付録の章から見た相対パスで書かれている。部分のファイルの場所からは、Codex の部分（`parts/*.md`）も Gemini の部分（`parts/gemini/*.md`）も解決しない（両方で 243 件。名前を変える前から同じ）。名前を変えたことで新しく切れたリンクはない。

## 訳の後の変更が残っていることの照合

`ce73484b5`（訳の終わり）から基準までの `docs/design`・`docs/ja/design`・`formal/README.md` の差分について、足した行と消した行を章ごとに取り出し、取り込み後の同じファイルで、足した行が同じ数以上あり、消した行が基準より増えていないことを数えた（`訳の元` の行と空行は除く）。台本は後述の「照合の台本」である。

| 章 | 英語版 足した行（残る/全） | 英語版 消した行（消えたまま/全） | 日本語版 足した行 | 日本語版 消した行 |
|---|---:|---:|---:|---:|
| `00-overview/00-01-goals.md` | 1/1 | 1/1 | 1/1 | 1/1 |
| `00-overview/00-04-glossary.md` | 6/6 | 3/3 | 6/6 | 3/3 |
| `01-spec/01-02-syntax.md` | 30/30 | 7/7 | 30/30 | 7/7 |
| `01-spec/01-03-names-modules.md` | 3/3 | 2/2 | 3/3 | 2/2 |
| `01-spec/01-07-effects.md` | 1/1 | 1/1 | 1/1 | 1/1 |
| `01-spec/01-12-core-calculus.md` | 10/10 | 6/6 | 10/10 | 6/6 |
| `02-impl/02-03-frontend.md` | 2/2 | 0/0 | 2/2 | 0/0 |
| `02-impl/02-04-resolver.md` | 1/1 | 0/0 | 1/1 | 0/0 |
| `02-impl/02-05-typechecker.md` | 19/19 | 8/8 | 19/19 | 8/8 |
| `02-impl/02-09-runtime.md` | 2/2 | 1/1 | 2/2 | 1/1 |
| `02-impl/02-10-diagnostics.md` | 14/14 | 2/2 | 14/14 | 2/2 |
| `03-interop/03-06-stdlib.md` | 16/16 | 17/17 | 16/16 | 17/17 |
| `03-interop/03-10-external-functions.md` | 2/2 | 0/0 | 2/2 | 0/0 |
| `06-tooling/06-01-cli.md` | 30/30 | 17/17 | 30/30 | 17/17 |
| `06-tooling/06-03-formatter.md` | 1/1 | 0/0 | 1/1 | 0/0 |
| `06-tooling/06-04-test-runner.md` | 3/3 | 3/3 | 3/3 | 3/3 |
| `06-tooling/06-06-agent-skills.md` | 1/1 | 1/1 | 1/1 | 1/1 |
| `06-tooling/06-09-packages.md` | 7/7 | 6/6 | 7/7 | 6/6 |
| `07-quality/07-01-security-model.md` | 2/2 | 1/1 | 2/2 | 1/1 |
| `07-quality/07-03-compiler-testing.md` | 7/7 | 2/2 | 7/7 | 2/2 |
| `07-quality/07-04-formal-semantics.md` | 45/45 | 34/34 | 45/45 | 34/34 |

`formal/README.md` は足した行 5/5、消した行 3/3 で、取り込みの前後で変わっていない。全体で足した行 411 件・消した行 227 件のうち、欠けた行と古い内容に戻った行は 0 件である。訳の後の変更が書き換えた段落を Gemini も直していた箇所はなく、Gemini の訳の文を書き換える必要は生じなかった。

同じ台本で、退避の版から Codex の訳の終わりまでに Codex が付録の外で入れた変更（06-06 の英日の「英語版を正とする」段落、日本語版 07-04 の注記、`formal/README.md`）を数えた。足した行 25 件のうち 22 件が残り、3 件（日本語版 07-04 の表の 1 行と `formal/README.md` の 2 行）は、基準の時点ですでに後の変更で書き換わっていた（基準に対して同じ台本を当てても同じ 3 件になる）。取り込みはこれらを消していない。日本語版 07-04 の `非純粋（impure）` は 2 箇所（「非純粋（impure）な種類」「非純粋（impure）な頭」）で、二重の注記はない。

逆向きに、Gemini の 5 コミットの直し（`3df4d5177`→`2c7f38580`）が取り込み後に入っていることも同じ台本で数えた。付録の外の 25 ファイルで足した行 153/153・消した行 153/153、付録の 8 ファイルで足した行 3371/3371・消した行 1087/1087 である。付録の 8 ファイルは `2c7f38580` とバイト単位で一致する。

## 訳の元

日本語版の全 48 ファイル（`README.md` を含む）の `訳の元` の blob を、取り込み後の英語版の `git hash-object` と照らした。42 章は一致し、6 章を直した。

| 日本語版 | 直す前 | 直した後 |
|---|---|---|
| `01-spec/01-12-core-calculus.md` | `751095565c6e7e7f048fb7edc51138e24c9a6eae` | `0e62fec882a966820dd3194141c5df5629332ebd` |
| `02-impl/02-04-resolver.md` | `b72cb4fd32a7575a9f3085a3d2f35570d6bac1c0` | `ffe6f827fa675a92fb14acd1f1ed0c37bca9263d` |
| `02-impl/02-05-typechecker.md` | `8a497774511033d7833df4b6c61ebd05b4efe4b3` | `87a2e14efb7f3d33c2866308d3450a3972171a89` |
| `06-tooling/06-06-agent-skills.md` | `82f05e2dae7402c27a7df2a2d5c895833468a98d` | `683c7cd4bdd586e6552e1fc4924fd04eddf9e2f5` |
| `07-quality/07-03-compiler-testing.md` | `e9d2f7b647614ed925e1bd326f7bfc27269abf4d` | `0083cc1b81c9c6962a1d343275546f4f0630b6b4` |
| `07-quality/07-04-formal-semantics.md` | `069e47d67fce14c7150ab85284a24123f0cf1d0f` | `21324b31ffe403bc148a9d3e912fe1fe3d724e50` |

直した後は 48/48 が一致する。Gemini が英語版を直した 00-02・01-06・02-06 の日本語版は、Gemini の側の `訳の元` がそのまま入り、取り込み後の英語版と一致した。

## 見出しと参照

- 両版の見出しを、コードの塊を除いて章ごとに取り出した。48 章のすべてで、数・水準・順序が一致する（945 個）。
- `headings.tsv` を両版の見出しから作り直した。基準の表との違いは次の 10 行である。付録の 9 行の英語の見出しを Gemini の版に合わせ、訳の後の変更で増えた 06-01 の `### Preflight report`（`実行前の確認`）の行を足した（基準の表にはこの行がなかった）。行の重複はない。作り直した表は Gemini の枝の表とも、この 06-01 の行を除いて一致する。

| 章 | Codex の版の英語の見出し | 取り込み後（Gemini の版） |
|---|---|---|
| 08-02 | Implementation and infrastructure prior art | Language implementation and infrastructure prior art |
| 08-03 | Real-number and decimal fraction types in functional languages | Real-number types and decimal types in functional languages |
| 08-03 | Source file layout and startup | Source file layout and invocation |
| 08-03 | Built-in effect names | Names of built-in effects |
| 08-03 | Shebangs | Shebang |
| 08-03 | Network operations and their separation from IO | Separation of network operations and IO |
| 08-03 | Kinds of IO failure | Kinds of IO failures |
| 08-03 | Representing permission target ranges in types or values | Mechanisms for representing target ranges of permissions in types or values |
| 08-04 | Pattern matching expressions and guards | Pattern-matching expressions and guards |

- 付録の旧い英語の見出しとそのアンカーを、`docs/archive` と改造のディレクトリを除くリポジトリ全体で `git grep` した。付録の節を引く参照（コードのコメント、`// spec:` の印、試験、道具、Lean、設計書）はなく、直した参照は 0 件である。`Kinds of IO failures` の一致は 01-09 の節を引くもの、06-09 の `Shebangs` は本文の語である。検査 `heading_refs` も通った（後述）。
- Gemini が付録の外の英語版で引き直した節名（02-04 の `"Modules"`、02-04 の 03-10 `"Matching"`、02-06 の `"Desugaring from the surface language"`）は、引く先の章に見出しがある。
- 設計書（`docs/design`・`docs/ja/design`）と `formal/README.md` の相対リンクとアンカーは、4763 件のうち切れが 0 件である。

## 生成物

`crates/benitoite/skill/references/` の元になる英語版 01-02 と標準ライブラリは変わっていない。検査 `skill_generated` で `gen_skill` を走らせ、生成物に差がないことを確かめた（後述）。

## 検査

別機（mpgz690edgew）の作業木 `<home>/src/benitoite-m014/v10-gmerge`（`95bb87ad5` を取り出したもの）で行った。指示の `--test spec_examples --test reference_examples` を付けた dry-run は「`--test` を使う検査が選ばれない」として使い方の誤りで止まった。`--test` を外した dry-run は `spec_tally`・`heading_refs`・`spec_examples` を選び、`skill_generated` と `source_rules` を選ばなかったので、5 単位を `--only` で名指しした。`docs/reference/` は変わっていないので `reference_examples` は走らせていない。

| コマンド | 終了 | 外側の時間 |
|---|---:|---:|
| `scripts/check.sh --level work --base c58d09abb4dabf2df8f6ec8da942b4be99c24f0e --dry-run` | 0 | 数秒 |
| `scripts/check.sh --level work --base c58d09abb4dabf2df8f6ec8da942b4be99c24f0e --only spec_tally,heading_refs,spec_examples,skill_generated,source_rules` | 0 | 106 秒（最初のビルドを含む） |

- `source_rules`: 合格。
- `skill_generated`: 合格（生成物に差なし）。
- `spec_tally`: 自己検査に合格。試験の参照のない仕様の節は 108 件、初回リリース版の完了条件の未記入は 0 件で、基準の版で走らせた出力とバイト単位で一致した。
- `heading_refs`: 設計書の見出しの参照 6034 件を確かめ、誤りは 0 件。
- `spec_examples`: 7 件合格（01-spec と 08-04 の `text` のブロック。08-04 の 15 個のブロックは基準と一致する）。

手元で走らせた D10 の照合の台本は次のとおりである。

| 台本 | 結果 |
|---|---|
| `tools/check_terms.py --self-test` | 28/28 合格 |
| `tools/check_en_jp_residue.py --self-test` | 8/8 合格 |
| `tools/verify_phrase_diff.py --self-test` | 8/8 合格 |
| `tools/check_en_jp_residue.py`（英語版 48 章） | 終了 1。予期しない行 6 件（「残る点」の 1） |
| 同じ台本の例外の表を行番号によらず当てた写し | 予期しない行 0 件、例外の行 17 件（G04.md の値と同じ） |
| `tools/check_terms.py --check-links --report-only`（48 章） | Check 4（リンクと引用の見出し）61 件（基準 65 件）、Check 2a 208 件（基準 216 件）、Check 2c 9 件（基準 8 件。「残る点」の 2） |
| `tools/verify_g03.py`・`tools/verify_phrase_diff.py --batch g04\|g05` | 取り込み後のコミットには当てられない（「残る点」の 1）。代わりに前述の行の照合で確かめた |

## 照合の台本

前述の行の照合に使った台本の本体である。`A..B` の差分で足した行・消した行を、HEAD の同じファイルの行の数と比べる。

```python
"""A..B の差分で足した行・消した行が、HEAD の同じファイルで保たれているかを数で確かめる。
使い方: verify_kept.py A B HEAD paths..."""
import subprocess,sys,collections,difflib
A,B,H=sys.argv[1:4]; paths=sys.argv[4:]
def show(rev,p):
    r=subprocess.run(['git','show',f'{rev}:{p}'],capture_output=True,text=True)
    return r.stdout.split('\n') if r.returncode==0 else None
files=subprocess.run(['git','diff','--name-only',A,B,'--']+paths,capture_output=True,text=True).stdout.split()
for f in files:
    a=show(A,f) or []; b=show(B,f) or []; h=show(H,f) or []
    added=[];removed=[]
    for op,i1,i2,j1,j2 in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
        if op in('replace','delete'): removed+=a[i1:i2]
        if op in('replace','insert'): added+=b[j1:j2]
    skip=lambda s: (not s.strip()) or '訳の元' in s
    cb=collections.Counter(b); ch=collections.Counter(h); miss=[]
    na=sum(1 for s in set(added) if not skip(s)); okA=sum(1 for s in set(added) if not skip(s) and ch[s]>=cb[s])
    rem=[s for s in set(removed) if not skip(s) and cb[s]==0]; okR=sum(1 for s in rem if ch[s]<=cb[s])
    print(f'{f}\tadded={na} kept={okA}\tremoved={len(rem)} gone={okR}')
```

`訳の元` は、日本語版の各ファイルの `訳の元: 英語版 `<path>`（blob `<sha>`）` を取り出し、`git hash-object <path>` と比べた。見出しは、コードの塊の外の `#` で始まる行を両版から取り出し、章ごとに組にして `headings.tsv` の形（`chapter`・`level`・`ja_heading`・`en_heading`）で書き出した。

## 残る点

1. Gemini の照合の台本は Gemini の枝の行番号に固定されている。`check_en_jp_residue.py` の例外の表は (ファイル, 行番号) で引くので、訳の後の変更で行がずれた 6 行（00-04 の `"篩型"`、07-03 の 3 行、07-04 の 2 行）を予期しない行として報告する。例外の語句そのものは変わっていない。`verify_g03.py` と `verify_phrase_diff.py` も、元のコミットの行番号と作業木を前提にしており、取り込み後の作業木では走らない。台本は変えていない。取り込み後の行番号に合わせるかは取りまとめが決める。
2. `check_terms.py` の Check 2c が日本語版 01-12 L604 の `値を書式化（formatting）する頭` を語の途中の注記として報告する（基準は 0 件）。G04.md の処置（RV-D10-G.03 の情報 5）で Gemini が原文の位置へ戻した注記であり、直していない。
3. Check 4 の残りのうち 02-05 の 2 件（L46 の `"Scope of standard library body checking"` が見出しでない、L807 のリンクの表示文字の揺れ）は、G04.md 第 2 節に Gemini が理由と案を記録したもの、または基準からあるものである。
4. 訳の後の変更で足した行には、Gemini が退避の版の行に当てた注記の直し（日本語版の術語の英語の併記など）が当たっていない。英語版については、Gemini が直した語（`typed integer`・`non-pure`・`tester function`・`Hindley-Milner`・節名の引き方）が残っていないことを `git grep` で確かめた。日本語版の併記の揃いは確かめていない。
5. 別機に作業木 `<home>/src/benitoite-m014/v10-gmerge`、記録 `<home>/src/benitoite-m014/v10-gmerge-logs/`、bundle `<home>/src/benitoite-m014/gmerge.bundle` が残る。消すかは取りまとめが決める。

## G.06・G.07 とレビューの後

この記録の最初のコミット `b0da2187ed6c23882cd07c44aaff1a8258270eaf` の後に、同じ枝へ次の 2 コミットが入った。あわせて、Claude のレビュー [RV-D10-gemini-merge](../../../reviews/RV-D10-gemini-merge.md) の判定は「取り込んでよい」（重 0、中 0、軽 2、情報 7）である。軽 2 件は G.07 で処置した。

| コミット | 内容 | 記録 |
|---|---|---|
| `84c139f3bd049273f950da69538e460f72b29631` | D10-G.06: 訳の後に入った行の語と注記を揃えた | [G06.md](G06.md) |
| `e29cbd7dfa65dba2101487c97a2db04383a85ab4` | D10-G.07: RV-D10-gemini-merge の軽 2 件の処置 | [G07.md](G07.md) |

2 コミットで設計書は英語版 9 ファイル（19 行）、日本語版 12 ファイル（32 行）が変わった。「残る点」の 1（`check_en_jp_residue.py` の行番号）と 4（訳の後の行の注記）は、G.06 で扱った。

`e29cbd7df` で、前と同じ照合を手元で走らせた結果は次のとおりである。

- `訳の元`: 48 章のすべてが英語版の `git hash-object` と一致する。
- 見出し: 48 章で両版の数・水準・順序が一致し（945 個）、`headings.tsv` は両版から作り直した表と一致する。
- 設計書と `formal/README.md` のリンクとアンカー: 4763 件で切れは 0 件。
- `check_en_jp_residue.py`（G.06 で改めた版）: 予期しない行 0 件、例外の行 17 件。
- 訳の後の変更の照合: 足した行 411 件のうち 369 件がそのまま残る。残りの 42 件は、G.06 が語と注記を揃えるために書き換えた行である（`b0da2187e` では 411/411）。消した行は 227/227 が消えたままである。

別機の作業木 `<home>/src/benitoite-m014/v10-gmerge` を `e29cbd7df` に進め、dry-run で同じ 5 単位が選ばれることを確かめてから、前と同じ検査を一度走らせた。

| コマンド | 終了 | 外側の時間 |
|---|---:|---:|
| `scripts/check.sh --level work --base c58d09abb4dabf2df8f6ec8da942b4be99c24f0e --only spec_tally,heading_refs,spec_examples,skill_generated,source_rules --dry-run` | 0 | 数秒 |
| `scripts/check.sh --level work --base c58d09abb4dabf2df8f6ec8da942b4be99c24f0e --only spec_tally,heading_refs,spec_examples,skill_generated,source_rules` | 0 | 25 秒 |

- `source_rules`・`skill_generated`: 合格（生成物に差なし）。
- `spec_tally`: 自己検査に合格。試験の参照のない仕様の節は 108 件、完了条件の未記入は 0 件で、`95bb87ad5` での出力と一致した。
- `heading_refs`: 6034 件を確かめ、誤りは 0 件。
- `spec_examples`: 7 件合格。

別機には、前に挙げたものに加えて bundle `<home>/src/benitoite-m014/gmerge2.bundle` が残る。
