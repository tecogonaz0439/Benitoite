from pathlib import Path
import argparse
import csv
import re
import subprocess
from collections import defaultdict, Counter

base = "e8e88b8d6462f0cf34307f69dd199d6bb4b3d150"
boundary = "ba8fc20f7"
head = "081aec16fa1853d08e8ec08ac7ea86f7a19c33ac"
d = Path(__file__).resolve().parents[2].relative_to(Path.cwd())
parser = argparse.ArgumentParser()
parser.add_argument("--output-dir", type=Path, default=d / "k10")
args = parser.parse_args()

def git(*a):
    return subprocess.check_output(["git", *a], text=True)

def changes(a,b):
    return git("diff", "--name-only", a, b).splitlines()

groups = [
 ("設定・道具の固定", r"^(Cargo\.(toml|lock)|rust-toolchain\.toml|formal/lean-toolchain|formal/lakefile.toml)$"),
 ("型検査・設定・実 CLI・実行", r"^crates/benitoite/src/"),
 ("desugar の共通入口と交換器", r"^crates/benitoite/tests/(desugar_export(?:\.rs|/))"),
 ("coverage の書き出し", r"^crates/benitoite/tests/coverage_export\.rs$"),
 ("golden 入力と期待", r"^crates/benitoite/(testdata/|tests/golden(?:\.rs|/))"),
 ("そのほか Cargo の同梱物と検査", r"^crates/"),
 ("Lean の独立入力と台本", r"^formal/tests/"),
 ("Lean の実入口、reader、核と形式化", r"^formal/"),
 ("検査・比較・集約台本", r"^scripts/"),
 ("その他の開発道具", r"^tools/"),
 ("この改造の計画・結果・レビュー", r"^"+str(d)+"/"),
 ("設計書・利用者文書・その他", r".")
]
pairs = [(base,boundary),(boundary,head),(base,head)]
sets = [changes(*pair) for pair in pairs]
def cat(f):
    return next(n for n,p in groups if re.search(p,f))

links = ("最終構成", "01〜12、F4", "01・02・04〜12、F4", "03・04・07", "01・04〜12、F4", "独立検査・work・short",
         "05〜12", "全比較と合成レビュー", "全比較と再読", "主に D10/V10、個別読者を照合", "期待・証拠の読者だけ", "実行例等だけ")
out = ["# 基準間の差分と比較の部分", "",
       "旧 HEAD は [引用票](citation.md) の四組目の一回目、途中は R60 を取り込んだ `"+git("rev-parse",boundary).strip()+"`、現在は R70 を取り込んだ同票の基準である。道具の枝は R60 の途中で取り込まれたので、旧 HEAD を R60 開始版と同一視しない。次表は三つの二点間の純差分を重ならない分類で数えたもので、途中で戻した変更や実行時の入力件数を表さない。","",
       "| 差分の分類 | 旧→R60 | R60→R70 | 旧→R70 | 照合先（引用票の番号） |","|---|---:|---:|---:|---|"]
counts = [Counter(map(cat,s)) for s in sets]
for (label,_), link in zip(groups,links):
    out.append("| "+label+" | "+" | ".join(str(c[label]) for c in counts)+" | "+link+" |")
out.extend(["| 計 | "+" | ".join(str(len(s)) for s in sets)+" | — |", "",
  "旧→R70 は `git log --format=%H <旧>..<R70>` で "+str(len(git("log","--format=%H",base+".."+head).splitlines()))+
  " コミット（非マージ "+str(len(git("log","--no-merges","--format=%H",base+".."+head).splitlines()))+
  "）。`git diff --stat <旧> <R70>` の末尾も "+str(len(sets[-1]))+" ファイルで一致した。以下の表の道具・直接入力だけの一覧を [差分 TSV](changed-files.tsv) に置く。全件の目録は同じ二点間の `git diff --name-status --no-renames` で再現できる。", "",
  "| 取り込みで変わった関係 | 関係するコミット・ファイルと読者 |",
  "|---|---|",
  "| 01・02・04・05・06・07・12 | R60.F1 `1aee528fa`、F1b `6db96542b` の `atom_order.rs`・`exchange.rs` と Lean `Refinement.Atom.code`、束縛付きの範囲を型引数代入前に具体化。R60.18 `a6224b9f2`、D-fix `790c846bf` の閉じた範囲群。R70.11 `a9e2df5dc` の `desugar_export.rs` と `named.rs` の入口切替。標準ソース `Trait.bnt` の位置は書き出しで確認する |",
  "| 03・04・07・08〜11 | R70.06 `b2dac253b`、.10 `e1cc07795`、.11 `a9e2df5dc` の `pipeline/interval_inventory.rs`、`coverage_export.rs`、`desugar_export/{at_entry,interval}.rs` の入口。R60.D-fix の宣言の範囲文脈。R60.11a/b `26b59ef19`／`ca40388f3` の E0519 を `data.scope` へ移した読者 |",
  "| 05・06・12・14 | R70.13 `e581feff6` の所有者別上限、.14 `0102178d0` と C-fix `1a3e403a0` の固定の前処理、E-fix2 `8212f61a2`／`f9fa0bef6` の前提の選言のみでの範囲試行。R70.S-fix `c1115bfa7` と S-fix2 `a70ce3c3c` の表示差は型の受理と分ける |",
  "| 08〜11 | R70.19 `fa42d844f`、.20 `07b680bc8`、D-fix `eb87d2fba` の起点・実行上限。R60.13〜.16 の検査報告を `range-sources/report-expected.json` の読者に照合。依存や設定の上限を読まない低水準入口を対照にしない |",
  "| 07・13、すべての指紋 | R60-L.01 `79819ee5e` のコメント、.20 `b90592a9a` の説明欄・時限の `source`、`formal_plan.py` と `formal_proof_compare.py`。四組目に既に入った tf3〜tf5 系の修正を R70 固有の差と二重計上しない。各ファイルの差は TSV を正とする |",
  "| 05・06・12・13 の期待 | R60.21 `9be347cc0`、R60.23 と F2、R70.26 `4bca2c89c` の期待・位置・証拠。R60 の型の表示だけで VM・組込みの意味の比較へ新しい観測を足さない（R60.21 の読者照合） |",
  "", "## 四組目の一回目の部分別実績", "",
  "155 部分の [計測表](../r50/r50.20-acceptance/peak-rss-4a.tsv) から末尾の 4 桁の部分番号を外し、同じ段の最大値を採った。時間は部分一つの外側の秒、メモリは測れた最大 GiB（Linux scope と Darwin の計測は同一量ではない）。空欄を 0 にしない。次の版の初回試行までに使う実績であり、所要の上限ではない。", "",
  "| 旧の段 | 部分 | 最大秒 | 最大 GiB | 上限 GiB（記録あり） |", "|---|---:|---:|---:|---:|"])
stages = defaultdict(list)
for row in csv.DictReader((d/"r50/r50.20-acceptance/peak-rss-4a.tsv").open(),delimiter="\t"):
    stages[re.sub(r"-\d{4}$","",row["id"])].append(row)
def maximum(rows, key, divisor):
    ns=[float(row[key]) for row in rows if row[key] not in ("", "-", "null")]
    return f"{max(ns)/divisor:.2f}" if ns else "未取得"
for name, rows in stages.items():
    out.append(f"| `{name}` | {len(rows)} | {maximum(rows,'wallSeconds',1)} | {maximum(rows,'peakRssBytes',1024**3)} | {maximum(rows,'memoryLimitBytes',1024**3)} |")
(args.output_dir/"changes.md").write_text("\n".join(out)+"\n")
lines=["区間\t区分\t変更\tパス"]
for label,(a,b) in zip(("R60","R70","総差分"),pairs):
    rows=git("diff","--name-status","--no-renames",a,b).splitlines()
    for row in rows:
        status,name=row.split("\t",1)
        if name.startswith(("formal/", "scripts/", "crates/benitoite/tests/desugar_export")) or name=="crates/benitoite/tests/coverage_export.rs":
            lines.append("\t".join((label,cat(name),status,name)))
(args.output_dir/"changed-files.tsv").write_text("\n".join(lines)+"\n")
print(len(sets[-1]),len(stages),sum(map(len,stages.values())),len(lines)-1)
