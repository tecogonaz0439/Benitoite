"""段18のコマンドを40分で制限し、出力・終了値・所要・控えを記録する。"""
import argparse, datetime, hashlib, json, os, re, resource, signal, subprocess, time
from pathlib import Path
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--label', required=True)
parser.add_argument('--cwd', default='.')
parser.add_argument('--checkpoint', action='store_true')
parser.add_argument('command', nargs=argparse.REMAINDER)
a=parser.parse_args()
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
# 控えの場所は引数ではなく環境から受け取り、公開する記録には書かない。
checkpoints=Path(os.environ['LMR_CHECKPOINTS'])
command=a.command[1:] if a.command[:1]==['--'] else a.command
raw=checkpoints/(a.label+'.raw.log')
started=datetime.datetime.now(datetime.timezone.utc).isoformat()
t=time.monotonic()
with raw.open('wb') as out:
 p=subprocess.Popen(command,cwd=repo/a.cwd,stdout=out,stderr=subprocess.STDOUT,start_new_session=True)
 (checkpoints/(a.label+'.pid')).write_text(str(p.pid)+'\n')
 try: code=p.wait(timeout=2400)
 except (subprocess.TimeoutExpired, KeyboardInterrupt) as error:
  os.killpg(p.pid,signal.SIGTERM)
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()
  code=130 if isinstance(error,KeyboardInterrupt) else 124
elapsed=time.monotonic()-t
content=raw.read_bytes()
sanitized=content.decode(errors='replace').replace(str(repo),'<repo>').replace(str(checkpoints),'<控え>')
sanitized=re.sub(r'/Users/[^/\s]+/\.elan','<elan>',sanitized)
sanitized=re.sub(r'/(?:private/)?(?:var/folders/[^\s:]+|tmp)/lmr-s18-before-[^/\s]+', '<一時入力>',sanitized)
saved=record/(a.label+'.log')
if len(sanitized.encode())<=50000:saved.write_text(sanitized)
checkpoint=None
if code==0 and a.checkpoint:
 existing=list(checkpoints.glob('s18-[0-9][0-9][0-9].patch'))
 n=max([int(p.stem.split('-')[1]) for p in existing],default=0)+1
 patch=checkpoints/f's18-{n:03d}.patch'
 with patch.open('wb') as out:
  subprocess.run(['git','diff','f0beba10c','--','formal'],cwd=repo,stdout=out,check=True)
  new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
  for path in new:
   result=subprocess.run(['git','diff','--no-index','--','/dev/null',path],cwd=repo,stdout=out)
   if result.returncode not in (0,1):raise RuntimeError('新規ファイルの控えに失敗')
 checkpoint={'name':patch.name,'bytes':patch.stat().st_size,'sha256':hashlib.sha256(patch.read_bytes()).hexdigest()}
entry={'label':a.label,'started_utc':started,'cwd':a.cwd,'argv':[s.replace(str(repo),'<repo>').replace(str(checkpoints),'<控え>') for s in command],
 'exit':code,'wall_seconds':round(elapsed,3),'ru_maxrss':resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
 'ru_maxrss_unit':'bytes','raw_bytes':len(content),'raw_sha256':hashlib.sha256(content).hexdigest(),
 'saved_log':saved.name if len(sanitized.encode())<=50000 else None,'checkpoint':checkpoint}
with (record/'s18-runs.jsonl').open('a') as out:out.write(json.dumps(entry,ensure_ascii=False)+'\n')
print(json.dumps(entry,ensure_ascii=False))
diagnostics=re.findall(r'^error:.*?(?=^warning:|^error:|^Some required|\Z)',sanitized,re.M|re.S)
print(('\n'.join(diagnostics) if diagnostics else '\n'.join(sanitized.splitlines()[-3:]))[-10000:])
raise SystemExit(code)
