from pathlib import Path
import subprocess,sys,time,json,datetime,hashlib,os,signal,re
repo=Path(__file__).resolve().parents[4];record=Path(__file__).resolve().parent
external=Path(sys.argv[1]);sys.argv.pop(1)
name=sys.argv[1];args=sys.argv[2:];start=time.monotonic();stamp=datetime.datetime.now().astimezone().isoformat();raw=external/(name+'.log')
with raw.open('wb') as f:
 p=subprocess.Popen(args,cwd=repo/'formal',stdout=f,stderr=subprocess.STDOUT,start_new_session=True)
 try:rc=p.wait(timeout=2400)
 except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGTERM);rc=p.wait();print('40分上限で停止')
data=raw.read_bytes();src=data.decode(errors='replace');norm=src.replace(str(repo),'<repo>').replace(str(Path.home()/'.elan'),'<elan>');log=record/(name+'.log')
if len(data)<=200000:log.write_text(norm)
else:
 norm='\n'.join(line for line in norm.splitlines() if 'error:' in line or 'Build completed' in line or 'LMR_BUILD_MEASUREMENT' in line or 'sysctl' in line)+'\n'; (record/(name+'-summary.log')).write_text(norm)
entry={'name':name,'argv':args,'started':stamp,'exit':rc,'wall_seconds':round(time.monotonic()-start,3),'errors':sum('error:' in x for x in src.splitlines()),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}
entry['lean_errors']=len(re.findall(r'(?m)^error: [^\n]+\.lean:\d+:\d+:|^[^\n]+\.lean:\d+:\d+: error(?:\b|\()',src))
entry['argv']=[x.replace(str(repo),'<repo>') for x in args]
with (record/'s15-runs.jsonl').open('a') as f:f.write(json.dumps(entry,ensure_ascii=False)+'\n')
if rc==0 and args[:2]==['lake','build']:
 cpfile=record/'s15-checkpoints.json';cps=json.loads(cpfile.read_text()) if cpfile.exists() else [];n=len(cps)+1
 patch=subprocess.check_output(['git','diff','edda68cc5','--','formal'],cwd=repo)
 for path in subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines():
  part=subprocess.run(['git','diff','--no-index','--','/dev/null',path],cwd=repo,capture_output=True)
  if part.returncode not in (0,1):raise RuntimeError(part.stderr)
  patch+=part.stdout
 (external/f's15-{n:03}.patch').write_bytes(patch)
 cps.append({'name':f's15-{n:03}.patch','target':args[2:],'time':datetime.datetime.now().astimezone().isoformat(),'bytes':len(patch),'sha256':hashlib.sha256(patch).hexdigest()});cpfile.write_text(json.dumps(cps,ensure_ascii=False,indent=2)+'\n');print('控え',cps[-1]['name'])
print(json.dumps(entry,ensure_ascii=False));lines=src.splitlines();errors=[i for i,x in enumerate(lines) if 'error:' in x]
if errors:
 for i in errors[:12]:print('\n'.join(lines[i:min(i+18,len(lines))]))
else:print('\n'.join(lines[-5:]))
sys.exit(rc)
