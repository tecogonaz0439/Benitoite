"""指定された既存CLIによるU-2の局所検査。新しいRustビルドや全比較の証拠とはしない。"""
from pathlib import Path
import subprocess,sys,json,hashlib,datetime
record=Path(__file__).resolve().parent
repo=record.parents[3]
binary=Path(sys.argv[1]).resolve()
reference=binary.parents[2]
auto=record/'s15-u2-auto.bnt'
closed=record/'s15-u2-closed.bnt'
closed.write_text(auto.read_text().replace('use[range R: path](path: Scope.PathIn[R])','use(path: Scope.PathIn)'))
def sha(b):return hashlib.sha256(b).hexdigest()
summary={'time':datetime.datetime.now().astimezone().isoformat(),'binary_sha256':sha(binary.read_bytes()),
 'version':subprocess.check_output([str(binary),'--version'],text=True).strip(),
 'scope':'既存CLIの局所検査。新しいRustビルドとR50/F-CONN・F-REGではない。'}
files=['crates/benitoite/src/typeck/traits/solve.rs','crates/benitoite/src/resolve/walk.rs','crates/benitoite/src/typeck/traits/impls.rs','Cargo.lock']
summary['source_comparison']={f:{'bytes':(repo/f).stat().st_size,'sha256':sha((repo/f).read_bytes()),'same_as_cli_workspace':(repo/f).read_bytes()==(reference/f).read_bytes()} for f in files}
summary['runs']=[]
for p in [auto,closed]:
 relative=str(p.relative_to(repo));cmd=[str(binary),'check',relative]
 run=subprocess.run(cmd,cwd=repo,capture_output=True,text=True,timeout=60)
 log=run.stdout+run.stderr
 (record/(p.stem+'.log')).write_text(log.replace(str(repo),'<repo>').replace(str(reference),'<rust-workspace>'))
 summary['runs'].append({'argv':['<rust-cli>','check',relative],'exit':run.returncode,'log':p.stem+'.log','input_sha256':sha(p.read_bytes())})
summary['note']='参照先とソース4点の一致を確認する。既存CLIのビルド元コミットは未同定。現在のRustの仕様についての根拠は当該ソースの範囲一致の分岐とし、実行は補助の観測とする。'
(record/'s15-u2-rust.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(summary,ensure_ascii=False,indent=2))
