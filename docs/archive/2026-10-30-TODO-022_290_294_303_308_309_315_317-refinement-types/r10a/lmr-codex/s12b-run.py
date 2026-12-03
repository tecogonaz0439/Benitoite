# coding: utf-8
"""段12bの検査を40分で制限し、ログ・終了値・控えを保存する。"""
from pathlib import Path
import datetime,hashlib,json,os,re,signal,subprocess,sys,time
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
external=repo.parent / 'Benitoite' / 'work' / 'm014' / 'lmr' / 'codex-checkpoints'
name,*command=sys.argv[1:]
cwd=repo / "formal"
if command[0] == "--repo":
    command=command[1:]; cwd=repo
started=time.monotonic()
with (external/(name+'.log')).open('wb') as out:
    p=subprocess.Popen(command,cwd=cwd,stdout=out,stderr=subprocess.STDOUT,start_new_session=True)
    try: code=p.wait(timeout=2400)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid,signal.SIGTERM)
        try: p.wait(timeout=10)
        except subprocess.TimeoutExpired: os.killpg(p.pid,signal.SIGKILL); p.wait()
        code=124
raw=(external/(name+'.log')).read_bytes()
row={'name':name,'cwd':'<repo>' if cwd==repo else '<repo>/formal','command':[x.replace('/private/tmp/', '<tmp>/') for x in command],'exit':code,'wall_seconds':round(time.monotonic()-started,3),'finished':datetime.datetime.now().astimezone().isoformat(),'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest(),'errors':raw.count(b'error:'),'lean_diagnostics':len(re.findall(rb'^(?:error: .*\.lean:|.*\.lean:\d+:\d+: error)',raw,re.M))}
normalized=raw.replace(str(repo).encode(),b'<repo>').replace(str(Path.home() / '.elan').encode(),b'<elan>').replace(b'/private/tmp/', b'<tmp>/')
row['normalized_bytes']=len(normalized)
row['normalized_sha256']=hashlib.sha256(normalized).hexdigest()
if len(raw)<=200000: (record/(name+'.log')).write_bytes(normalized)
if code==0 and name.startswith('s12b-target-'):
    number=1+max([0]+[int(x.stem.split('-')[1]) for x in external.glob('s12b-[0-9][0-9][0-9].patch') if int(x.stem.split('-')[1])<100])
    patch=subprocess.check_output(['git','diff','1b2fd636c','--','formal'],cwd=repo)
    new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
    for f in new:
        diff=subprocess.run(['git','diff','--no-index','--','/dev/null',f],cwd=repo,stdout=subprocess.PIPE,check=False)
        assert diff.returncode in (0,1)
        patch+=diff.stdout
    dest=f's12b-{number:03}.patch'; (external/dest).write_bytes(patch); row['checkpoint']=dest
with (record/'s12b-runs.jsonl').open('a') as f:f.write(json.dumps(row,ensure_ascii=False)+'\n')
print(json.dumps(row,ensure_ascii=False))
print('\n'.join(raw.decode(errors='replace').splitlines()[-14:]))
sys.exit(code)
