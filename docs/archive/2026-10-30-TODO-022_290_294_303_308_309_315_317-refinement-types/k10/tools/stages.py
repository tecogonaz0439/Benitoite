from pathlib import Path
import argparse
import subprocess
def run(*cmd):
    return subprocess.check_output(cmd,text=True)
stage={
 '01': 'formal/DesugarDiff/ crates/benitoite/tests/desugar_export/atom_order.rs crates/benitoite/tests/desugar_export/exchange.rs crates/benitoite/tests/desugar_export.rs',
 '02': 'formal/BuiltinCheck/ crates/benitoite/tests/desugar_export/builtins.rs crates/benitoite/tests/desugar_export/named.rs formal/Benitoite/Exchange/StandardCatalog.lean',
 '03': 'formal/CoverageDiff/ crates/benitoite/tests/coverage_export.rs',
 '04': 'formal/CoverageProgramDiff/ crates/benitoite/tests/desugar_export.rs crates/benitoite/tests/coverage_export.rs',
 '05': 'formal/SurfaceCheck/Main.lean formal/Benitoite/Exchange/ crates/benitoite/src/cli/formal_check.rs crates/benitoite/src/cli/formal_check/ crates/benitoite/tests/desugar_export/exchange.rs',
 '06': 'formal/SurfaceCheck/Batch.lean formal/Benitoite/Exchange/ crates/benitoite/tests/desugar_export/proof_queries.rs',
 '07': 'formal/tests/ crates/benitoite/tests/desugar_export/batch5.rs crates/benitoite/tests/desugar_export/check_batch3.py',
 '08': 'crates/benitoite/tests/desugar_export/interval.rs crates/benitoite/tests/desugar_export/interval/source.rs formal/IntervalDiff/',
 '09': 'scripts/check/formal_interval.py scripts/check/interval_artifacts.py crates/benitoite/tests/desugar_export/interval/manifest.rs crates/benitoite/tests/desugar_export/interval/check-manifest.py',
 '10': 'crates/benitoite/tests/desugar_export/range_sources.rs crates/benitoite/tests/desugar_export/range_budget.rs crates/benitoite/tests/desugar_export/interval/ formal/tests/test_range_sources.py',
 '11': 'crates/benitoite/tests/desugar_export/interval/vm.rs crates/benitoite/src/cli/preflight.rs crates/benitoite/src/pipeline/interval_inventory.rs crates/benitoite/src/runtime/',
 '12': 'crates/benitoite/tests/desugar_export/check_named.py formal/tests/p1_scope.py crates/benitoite/tests/desugar_export/exchange-manifest.json crates/benitoite/tests/desugar_export/routing-manifest.json',
 '13': 'scripts/check-formal.sh scripts/check/formal_plan.py scripts/check/formal_proof_compare.py',
 '14': 'crates/benitoite/src/typeck/ crates/benitoite/src/proof/ crates/benitoite/src/pipeline.rs crates/benitoite/src/cli/formal_check.rs'
}
b='e8e88b8d6462f0cf34307f69dd199d6bb4b3d150'
m='ba8fc20f7'
h='081aec16fa1853d08e8ec08ac7ea86f7a19c33ac'
d = Path(__file__).resolve().parents[2].relative_to(Path.cwd())
parser = argparse.ArgumentParser()
parser.add_argument("--output-dir", type=Path, default=d / "k10")
args = parser.parse_args()
p = args.output_dir / "changes.md"
lines=['','## 比較の責任ごとの直接差分','',
 '次は各責任が直接読む代表のファイルとディレクトリで絞った純差分である。共有ファイルは複数の行へ現れる。直接差分が 0 でも入口・設定・依存や共通の実行ファイルが変われば古くなる。数は段や入力の件数ではない。上流の影響を除くために使わない。','',
 '| 引用票の番号 | 旧→R60 | R60→R70 | 旧→R70 | 照合したパス（リポジトリ相対） |','|---|---:|---:|---:|---|']
for ident,s in stage.items():
    roots=s.split()
    ns=[len(run('git','diff','--name-only',a,c,'--',*roots).splitlines()) for a,c in ((b,m),(m,h),(b,h))]
    lines.append('| '+ident+' | '+' | '.join(map(str,ns))+' | '+', '.join('`'+r+'`' for r in roots)+' |')
lines+=['','### Corpus 19 の直接の参照','',
 '版の変更で見直す最初の候補は、`V19.readCorpus` 又は同じ行に corpus と 19 を書く Lean のファイル 10、`"version":19` 又は `"corpus":19` の JSON 形を持つ Rust・Python・JSON・Lean のファイル 16 である。二集合は重なり、網羅を意味しない。名前空間 `V19` は stdlib 等も共有するため、すべての参照を機械的に版 20 としない。L.01/.03 では既定 import と六入口の起動を実際に辿って追加・除外の理由を記録する。']
lines += ["", "K10.07 で非 Top 一箇所の負例を検出できなければ、固定期待の照合を追加する。影響段は 07 と 12 を確認対象とし、`_check_gate` や集約の判定も変える場合は 13 を含める。実際に再実行する段は変更後の読者を辿って .07 の結果に記す。"]
# changes.py の出力に付け加える。再実行の際に同じ表を二重にしない。
prior = p.read_text().split("\n## 比較の責任ごとの直接差分\n", 1)[0]
p.write_text(prior+"\n".join(lines)+'\n')
