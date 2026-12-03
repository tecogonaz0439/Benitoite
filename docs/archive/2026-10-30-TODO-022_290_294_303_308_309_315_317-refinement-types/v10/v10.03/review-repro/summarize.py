# 使い方: python3 -I summarize.py <out ディレクトリ>。各入力の終了・状態・診断の符号と主位置を一行ずつ出す。
import json, sys, pathlib
o = pathlib.Path(sys.argv[1])
for ex in sorted(o.glob("*.json.exit")):
    b = ex.name[:-len(".json.exit")]
    code = ex.read_text().strip()
    try:
        r = json.loads((o / f"{b}.json.stdout").read_text())
        ds = [f"{d['severity']}:{d['code']}@{d['primary']['start']['line']}:{d['primary']['start']['column']}-{d['primary']['end']['line']}:{d['primary']['end']['column']}" for d in r.get("diagnostics", [])]
        st = f"complete={r.get('complete')}"
    except Exception as e:
        ds, st = [f"<unparsed: {e}>"], "?"
    extra = ""
    for m in ("deny", "plain"):
        p = o / f"{b}.{m}.exit"
        if p.exists():
            extra += f" {m}_exit={p.read_text().strip()}"
    print(f"{b}\texit={code}\t{st}\t{' '.join(ds) or '-'}{extra}")
