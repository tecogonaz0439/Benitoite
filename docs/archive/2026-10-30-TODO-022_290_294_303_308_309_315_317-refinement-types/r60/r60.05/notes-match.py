# 同じ入力の診断を文章の形式と JSON の形式で出し、各診断の注記の列が同じかを確かめる。
import json, subprocess, sys
binary = sys.argv[1]
failed = 0
for path in sys.argv[2:]:
    text = subprocess.run([binary, "check", path], capture_output=True, text=True)
    js = subprocess.run([binary, "check", "--diagnostics=json", path], capture_output=True, text=True)
    text_notes, current = [], None
    for line in (text.stdout + text.stderr).splitlines():
        if line.startswith(("error[", "warning[")):
            current = []
            text_notes.append(current)
        elif line.strip().startswith("= note: ") and current is not None:
            current.append(line.strip()[len("= note: "):])
    json_notes = [json.loads(l)["notes"] for l in (js.stdout + js.stderr).splitlines() if l.startswith("{")]
    same = text_notes == json_notes
    failed += not same
    print(("same" if same else "DIFF"), path, sum(len(n) for n in json_notes))
sys.exit(1 if failed else 0)
