"""本番の宣言を変えず、現在の CLI で判断用の入力だけを検査する。"""
from pathlib import Path
import hashlib,json,subprocess,time
ROOT=Path(__file__).resolve().parents[5]
OUT=Path(__file__).resolve().parent
CASES={}
def case(name,source):CASES[name]=source+'\nfunction main() -> Unit\n  ()\nend function\n'
case('actual-set-reference-inline', '''import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r <- Reference.new(value: Set.fromList(xs: xs))
  Reference.set(reference: r, value: Set.empty())
end function''')
case('actual-set-reference-local', '''import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind s <- Set.fromList(xs: xs)
  bind r <- Reference.new(value: s)
  Reference.set(reference: r, value: Set.empty())
end function''')
case('actual-set-reference-annotation', '''import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind r: Reference[Set[Integer]] <- Reference.new(value: Set.fromList(xs: xs))
  Reference.set(reference: r, value: Set.empty())
end function''')
case('actual-set-value-annotation', '''import Benitoite.Reference
function use(xs: List[Integer]) -> Unit uses State
  bind s: Set[Integer] <- Set.fromList(xs: xs)
  bind r <- Reference.new(value: s)
  Reference.set(reference: r, value: Set.empty())
end function''')
case('actual-map-reference', '''import Benitoite.Reference
function use(pairs: List[Pair[String, Integer]]) -> Unit uses State
  bind r <- Reference.new(value: Map.fromList(pairs: pairs))
  Reference.set(reference: r, value: Map.empty())
end function''')
case('actual-map-tolist-reference', '''import Benitoite.Reference
function use(m: Map[String, Integer]) -> Unit uses State
  bind r <- Reference.new(value: Map.toList(m: m))
  Reference.set(reference: r, value: [])
end function''')
case('actual-set-tolist-reference', '''import Benitoite.Reference
function use(s: Set[Integer]) -> Unit uses State
  bind r <- Reference.new(value: Set.toList(s: s))
  Reference.set(reference: r, value: [])
end function''')
case('actual-map-key', '''function need(m: Map[List[Pair[String, Integer]], Integer]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind nested <- Map.fromList([Pair(Map.toList(m: m), 1)])
  need(m: nested)
end function''')
case('actual-set-element', '''function need(s: Set[List[Pair[String, Integer]]]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind nested <- Set.fromList([Map.toList(m: m)])
  need(s: nested)
end function''')
case('actual-map-key-local', '''function need(m: Map[List[Pair[String, Integer]], Integer]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind key <- Map.toList(m: m)
  bind nested <- Map.fromList([Pair(key, 1)])
  need(m: nested)
end function''')
case('actual-set-element-local', '''function need(s: Set[List[Pair[String, Integer]]]) -> Unit
  ()
end function
function use(m: Map[String, Integer]) -> Unit
  bind key <- Map.toList(m: m)
  bind nested <- Set.fromList([key])
  need(s: nested)
end function''')
case('actual-positive-list', '''function need(ss: List[Set[Integer]]) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit
  bind s <- Set.fromList(xs: xs)
  need(ss: [s])
end function''')
CONSTANT='''function constant[T](value: T) -> function(ignored: T) -> T
  return lambda(ignored) return value end lambda
end function
'''
case('actual-function-argument', CONSTANT+'''function use(xs: List[Integer]) -> Unit
  bind f <- constant(value: Set.fromList(xs: xs))
  bind unused <- f(ignored: Set.empty())
  ()
end function''')
case('actual-function-value-annotation', CONSTANT+'''function use(xs: List[Integer]) -> Unit
  bind s: Set[Integer] <- Set.fromList(xs: xs)
  bind f <- constant(value: s)
  bind unused <- f(ignored: Set.empty())
  ()
end function''')
case('actual-function-parameter-contravariance', '''function need(f: function(value: Set[Integer]) -> Unit) -> Unit
  ()
end function
function narrow(value: Set[Integer]{s | Set.size(s) = 1}) -> Unit
  ()
end function
function use() -> Unit
  need(f: narrow)
end function''')
case('actual-invariant-data', '''import Benitoite.Reference
data Cell[T]
  Cell(Reference[T])
end data
function need(cell: Cell[Set[Integer]]) -> Unit
  ()
end function
function use(xs: List[Integer]) -> Unit uses State
  bind cell <- Cell.Cell(Reference.new(value: Set.fromList(xs: xs)))
  need(cell: cell)
end function''')
case('actual-explicit-refined-reference', '''import Benitoite.Reference
function use(r: Reference[Integer{v | 0 < v}]) -> Unit uses State
  Reference.set(reference: r, value: 0)
end function''')
case('actual-polymorphic-positive', '''function identity[T](value: T) -> T
  return value
end function
function use(xs: List[Integer]{s | 0 < List.length(s)}) -> List[Integer]{s | 0 < List.length(s)}
  bind ys <- identity(value: xs)
  return ys
end function''')
case('layers-existing-cr02', '''function g(n: Integer) -> Integer
 return n
end function
function f(x: Integer) -> Integer
 bind y <- x + 1
 return g(n: y)
end function''')
# 将来の契約の層の流れだけを調べる通常の関数。標準の写しや変更後の実装ではない。
for kind,typ,definition,argument,empty in [
 ('list','List[Integer]','List[Integer]{r | List.length(r) = List.length(xs)}','xs','[]'),
 ('bytes','Bytes','Bytes{r | Bytes.length(r) = Bytes.length(xs)}','xs','Bytes.fromList([])'),
 ('map','Map[String, Integer]','Map[String, Integer]{r | Map.size(r) <= Map.size(xs)}','xs','Map.empty()'),
 ('set','Set[Integer]','Set[Integer]{r | Set.size(r) <= Set.size(xs)}','xs','Set.empty()'),
 ('integer','Integer','Integer{r | xs <= r}','xs','0'),
]:
 for mode,ret in [('plain',typ),('refined',definition)]:
  case('future-'+kind+'-'+mode, f'''import Benitoite.Reference
function sample(xs: {typ}) -> {ret}
  return xs
end function
function use(xs: {typ}) -> Unit uses State
  bind r <- Reference.new(value: sample(xs: xs))
  Reference.set(reference: r, value: {empty})
end function''')
# 期待型だけで元の値を強めない拒否。案(b)/(c)でもこの義務を残す必要がある。
case('p3-no-expected-fact', '''function need(value: Integer{v | 0 < v}) -> Unit
  ()
end function
function identity[T](value: T) -> T
  return value
end function
function use(n: Integer) -> Unit
  need(value: identity(value: n))
end function''')

def main():
 rows=[];out=OUT/'probes';out.mkdir(exist_ok=True)
 for name,source in CASES.items():
  path=out/(name+'.bnt');path.write_text(source);start=time.monotonic()
  r=subprocess.run([str(ROOT/'target/debug/benitoite'),'check','--report=json',str(path)],cwd=ROOT,capture_output=True,text=True,timeout=15)
  report=json.loads(r.stdout);errors=[d for d in report.get('diagnostics',[]) if d.get('severity')=='error']
  rows.append({'name':name,'path':path.relative_to(ROOT).as_posix(),'sha256':hashlib.sha256(source.encode()).hexdigest(),'exit':r.returncode,'seconds':round(time.monotonic()-start,4),'diagnostics':errors})
  print(name,r.returncode,[d.get('code') for d in errors],flush=True)
 text=json.dumps(rows,ensure_ascii=False,indent=2).replace(str(ROOT),'<repo>')
 (OUT/'probes.json').write_text(text+'\n')
if __name__=='__main__':main()
