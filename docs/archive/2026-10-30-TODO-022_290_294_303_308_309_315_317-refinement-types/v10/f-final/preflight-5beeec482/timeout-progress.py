import datetime as dt
import hashlib
import json
import mmap
import pathlib
import re
import statistics
import subprocess

from pathlib import Path
target = Path.home() / "src/benitoite-m014/v10ff/target"
jst = dt.timezone(dt.timedelta(hours=9))
def localstamp(t):
    return dt.datetime.fromtimestamp(t, jst).isoformat(timespec="milliseconds")
def birth(path):
    stamp = subprocess.check_output(["stat", "-c", "%w", str(path)], text=True).strip()
    return dt.datetime.fromisoformat(stamp).timestamp()
def sha(path):
    with path.open("rb") as f:
        digest = hashlib.sha256()
        while chunk := f.read(1024 * 1024):
            digest.update(chunk)
        return digest.hexdigest()
def duration(a,b):
    return round(b - a, 3)
records = {}
for run in ["ffd-check", "ffd-check2"]:
    root = target / run
    for step, rel in [("writer", "writer"), ("prepare", "prep/export/desugar")]:
        path = root / rel
        files = sorted((int(p.stem.split("-")[1]), p) for p in path.glob("random-*.bnt"))
        keys = [i for i,p in files]
        assert keys == list(range(len(keys)))
        times = [p.stat().st_mtime_ns / 1e9 for i,p in files]
        assert times == sorted(times)
        success = len(files)==1000
        status = json.loads((root / "logs/mpgz690edgew" / step / "status.json").read_text())
        log = root / ("logs/mpgz690edgew/writer/stage.log" if step=="writer" else "prep/export/logs/command-0005.log")
        out = log.read_text()
        wall = status["wallSeconds"] if step=="writer" else json.loads((root/"prep/export/logs/exits.json").read_text())[5]["wallNanos"] / 1e9
        start = dt.datetime.fromisoformat(status["start"]).timestamp() if step=="writer" else birth(log)
        end = start + wall
        elapsed = float(re.search(r"; ([\d.]+)s;",out)[1]) if success else None
        # The coverage stream is closed last, explicitly flushed just before the success message.
        finished = (path / "named-programs-coverage.json").stat().st_mtime_ns / 1e9 if success else None
        body_start = finished - elapsed if success else birth(path / "named-programs-corpus.inputs.tmp")
        marks = [0,100,200,300,400,500,600,700,800,900,955]+([999] if success else [])
        records[run+"/"+step] = {
            "commandStartJst":localstamp(start), "commandEndJst":localstamp(end),
            "commandSeconds":round(wall,3), "cargoFinished":re.search(r'target\(s\) in ([^\n]+)',out)[1],
            "testSecondsLogged":elapsed, "estimatedTestStartJst":localstamp(body_start),
            "beforeFirstRandomSeconds":duration(body_start,times[0]),
            "firstRandomJst":localstamp(times[0]),"lastRandomJst":localstamp(times[-1]),
            "consecutiveSeedFiles":len(files), "secondsBetweenSeedWrites":[[a,b,duration(times[a],times[b])] for a,b in zip(marks,marks[1:])],
            "seed0To955Seconds":duration(times[0],times[955]),
            "seed955ToFinishedSeconds":duration(times[955],finished) if success else None,
            "seed955ToTimeoutSeconds":None if success else duration(times[955],end),
            "seedSourceSha256_0Through955":hashlib.sha256(b"".join(p.read_bytes() for i,p in files if i<=955)).hexdigest(),
        }
        if success:
            records[run+"/"+step]["finishedFileSha256"] = {n:sha(path/("named-programs-"+n+".json")) for n in ["corpus","coverage"]}
partial = {}
for name in ["corpus","builtins","stdlib","coverage"]:
    frag = target / f"ffd-check2/prep/export/desugar/named-programs-{name}.inputs.tmp"
    good = target / f"ffd-check2/writer/named-programs-{name}.json"
    key = b'"inputs":['
    with good.open("rb") as g, mmap.mmap(g.fileno(),0,access=mmap.ACCESS_READ) as m, frag.open("rb") as f:
        at = m.find(key)
        assert at >= 0
        off = at + len(key)
        while data := f.read(1024*1024):
            assert m[off:off+len(data)]==data, name
            off += len(data)
    partial[name] = {"bytesEqualToWriterInputArrayPrefix":frag.stat().st_size}
# The compact coverage stream has one top-level JSON object per input. Count only complete objects.
frag = target / "ffd-check2/prep/export/desugar/named-programs-coverage.inputs.tmp"
text = frag.read_text()
dec = json.JSONDecoder()
at = count = 0
last = None
while at < len(text):
    try:
        obj, at = dec.raw_decode(text,at)
    except json.JSONDecodeError:
        break
    count += 1
    last = [obj["group"],obj["name"]]
    if at < len(text):
        assert text[at]==","
        at+=1
print(json.dumps(dict(runs=records,partial=partial,completeCoverageObjects=count,lastCompleteCoverage=last),indent=2))
