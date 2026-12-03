import datetime
import hashlib
import json
import os
import re
import resource
import subprocess
import threading
import time
from pathlib import Path

base = Path.cwd().resolve()
def digest(path):
    with path.open("rb") as f:
        h = hashlib.sha256()
        while data := f.read(1024*1024):
            h.update(data)
        return h.hexdigest()
def now():
    return datetime.datetime.now().astimezone().isoformat(timespec="seconds")
def psi():
    return int(re.search(r"^some.*total=(\d+)", Path("/proc/pressure/cpu").read_text(), re.M)[1])
def run_with_usage(argv, wd, environment, out):
    with out.open("xb") as log:
        child = subprocess.Popen(argv, cwd=wd, env=environment, stdout=log, stderr=subprocess.STDOUT)
        _, status, usage = os.wait4(child.pid,0)
        child.returncode = os.waitstatus_to_exitcode(status)
        if child.returncode:
            raise RuntimeError(f"{argv[0]} exit {child.returncode}: {out}")
        return dict(userSeconds=round(usage.ru_utime,3),sysSeconds=round(usage.ru_stime,3),
                    involuntarySwitches=usage.ru_nivcsw,majorFaults=usage.ru_majflt)
def artifact(log):
    rows = [x for x in map(json.loads,(base/log).open()) if x.get("executable") and x.get("target",{}).get("name")=="desugar_export"]
    [row] = rows
    assert not row["fresh"]
    return row

previous = artifact("previous-build.jsonl")
candidate = artifact("candidate-separate.jsonl")
roots = {n:(base/n).resolve() for n in ("previous","candidate")}
bins = {"previous":base/"previous.export","candidate":Path(candidate["executable"])}
for n,meta in [("previous",previous),("candidate",candidate)]:
    assert Path(meta["target"]["src_path"]).is_relative_to(roots[n])
info = {n:dict(head=subprocess.check_output(["git","rev-parse","HEAD"],cwd=wd,text=True).strip(), binarySha256=digest(bins[n])) for n,wd in roots.items()}
assert info["previous"]["binarySha256"]!=info["candidate"]["binarySha256"]
assert info["previous"]["head"]=="3fd3078f8e3fe81d0f2773d37b3fa97b5ce01d83"
assert info["candidate"]["head"]=="5beeec48237a76ea28af6f566c295c8745fdfbb5"
load_root = base.parent / "v10chg"
load_id = "5e8622df50e23d9d"
load_bin = load_root / ("target/debug/deps/benitoite-"+load_id)
load_fp = json.loads((load_root/("target/debug/.fingerprint/benitoite-"+load_id)/"test-lib-benitoite.json").read_text())
load_filter = "typeck::tests::refine_check::"
load_cmd = [str(load_bin),load_filter,"--quiet"]
outbase=base/"sample-data"
outbase.mkdir()
env = dict(os.environ)
env.pop("RUST_TEST_THREADS",None)
assert (outbase/"tmp").exists()==False
(outbase/"tmp").mkdir()
env.update(TMPDIR=str(outbase/"tmp"), GIT_OPTIONAL_LOCKS="0", CARGO_INCREMENTAL="0", CARGO_PROFILE_TEST_OPT_LEVEL="1")
for name in bins:
    subprocess.run([str(bins[name]),"export_desugar_corpus_p1_sample","--exact","--list"],check=True,stdout=subprocess.DEVNULL,env=env)
load_list=subprocess.check_output([str(load_bin),load_filter,"--list"],text=True,env=env)
load_count=sum(line.endswith(": test") for line in load_list.splitlines())
assert load_count > 100
result = dict(start=now(),host=os.uname().nodename,availableCPUs=len(os.sched_getaffinity(0)),versions=info,
              load=dict(binary=load_bin.name,sha256=digest(load_bin),features=json.loads(load_fp["features"]),
                        testFilter=load_filter,listedTests=load_count),rows=[])
def persist():
    tmp=base/"samples.next.json"
    tmp.write_text(json.dumps(result,indent=2)+"\n")
    tmp.replace(base/"samples.json")
persist()
order=[("previous",False),("candidate",False),("candidate",True),("previous",True),("previous",True),("candidate",True),("candidate",False),("previous",False)]
ref=None
expected=set(range(16))|set(range(984,1000))
for index,(version,loaded) in enumerate(order,1):
    slug=f"{index:02d}-{version}-"+("loaded" if loaded else "quiet")
    root=roots[version]
    output=root/"target"/"sample-diagnosis"/slug
    output.mkdir(parents=True)
    env_test=dict(env,BENITOITE_DESUGAR_DIFF_DIR=str(output))
    errors=[]
    load_runs=[]
    stop=threading.Event()
    started=threading.Event()
    def run_load():
        try:
            while not stop.is_set():
                output_log=outbase/(slug+f"-load-{len(load_runs)}.log")
                started.set()
                usage=run_with_usage(load_cmd,roots["candidate"]/"crates/benitoite",env,output_log)
                m=re.search(r"test result: ok\. (\d+) passed; 0 failed;",output_log.read_text())
                assert m and int(m[1])>100
                load_runs.append(dict(passed=int(m[1]),**usage))
        except BaseException as e:
            errors.append(str(e))
            started.set()
    thread=None
    if loaded:
        thread=threading.Thread(target=run_load)
        thread.start()
        started.wait()
        time.sleep(.3)
    try:
        stamp=now()
        pressure=psi()
        start=time.monotonic()
        log=outbase/(slug+".log")
        usage=run_with_usage([str(bins[version]),"export_desugar_corpus_p1_sample","--exact","--ignored","--nocapture"],
                             root/"crates/benitoite",env_test,log)
        wall=round(time.monotonic()-start,3)
        pressure_fraction=round((psi()-pressure)/1e6/wall,4)
        finish=now()
        assert "test result: ok. 1 passed; 0 failed;" in log.read_text()
    finally:
        stop.set()
        if thread:
            thread.join()
    assert not errors,errors
    assert not loaded or len(load_runs)>0
    seeds={int(p.stem.split("-")[1]) for p in output.glob("random-*.bnt")}
    assert seeds == expected
    hashes={leaf:digest(output/("named-programs-"+leaf+".json")) for leaf in ("corpus","coverage","builtins","stdlib")}
    if ref is None: ref=hashes; result["sampleOutputSha256"]=ref
    assert hashes==ref
    result["rows"].append(dict(order=index,version=version,concurrentRegression=loaded,start=stamp,end=finish,
                          wallSeconds=wall,**usage,systemCPUPressureFraction=pressure_fraction,
                          sourceFiles=len(seeds),loadRuns=load_runs))
    persist()
result["end"]=now()
persist()
