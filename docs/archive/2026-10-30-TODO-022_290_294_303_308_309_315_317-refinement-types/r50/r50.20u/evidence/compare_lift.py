"""Rust の持ち上げと Python の試作の持ち上げの応答を、行ごとの状態と証明書で比べる。

使い方: python3 -I compare_lift.py <試作の照会> <方式 3 の照会> <試作の持ち上げた応答> <Rust の応答>
"""
import json, sys
q1, q2 = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
assert q1["queryRows"] == q2["queryRows"], "different queries"
key = lambda r: (tuple(r["path"]), r["index"], json.dumps(r["candidate"], sort_keys=True))
py = {key(r): r for r in json.load(open(sys.argv[3]))["responses"]}
rs = {key(r): r for r in json.load(open(sys.argv[4]))["responses"]}
same_status = sum(py[k]["status"] == rs[k]["status"] for k in py)
proved = [k for k in py if py[k]["status"] == "proved"]
same_cert = sum(py[k]["certificate"] == rs[k]["certificate"] for k in proved)
py_actions = sum(len(py[k]["actions"]) for k in proved); rs_actions = sum(len(rs[k]["actions"]) for k in proved)
print(f"rows {len(py)} same status {same_status} proved {len(proved)} same certificate {same_cert} "
      f"actions python {py_actions} rust {rs_actions}")
