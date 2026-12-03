# 交換の書き出しを通る試験の入力のソースで、R40 が署名を精密にする標準の関数の字面の参照を数える。
# 字面による参照候補の棚卸しであり、到達の上限を主張しない。生成器の入力・別名の展開で現れる篩は
# 数えない（RV-R40-plan-3 の所見3。入力源の列挙は positions.py）。
import re, os, sys, glob, json
root = sys.argv[1]
crate = os.path.join(root, "crates/benitoite")
groups = {
  "corpus（testdata、ignored の export_desugar_corpus。F-CONN）": [p for p in glob.glob(crate+"/testdata/**/*.bnt", recursive=True) if ".formatted" not in p],
  "desugar_export の通常の試験（*.rs の入力と同梱の .bnt）": glob.glob(crate+"/tests/desugar_export.rs")+glob.glob(crate+"/tests/desugar_export/**/*.rs", recursive=True)+glob.glob(crate+"/tests/desugar_export/**/*.bnt", recursive=True),
  "coverage_export": [crate+"/tests/coverage_export.rs"],
  "derive の例（export_generated_record_property が書き出す）": glob.glob(root+"/tools/derive/examples/*.bnt"),
}
funcs = {
 "List": ["head","tail","append","length","map","filter","at"],
 "Map": ["toList","fromList","map","filter"],
 "Set": ["toList","fromList","map","filter"],
 "Range": ["checkInteger","checkLength","checkIndex","minimum","maximum","value","lengthMinimum","lengthMaximum","checkedLength","lengthValues","indexValue","indexValues","get","getFrom"],
 "NonEmptyList": ["fromList","toList","head","tail","map"],
 "Property": ["integer","listOfLength","stringOfLength","refineShrinker"],
 "F:List": ["isEmpty","prepend","concatenate","reverse"],
 "F:Bytes": ["fromList","toList","length"],
 "F:String": ["byteLength","characterCount","fromCharacters"],
 "F:Map": ["size","set","remove","keys","values"],
 "F:Set": ["size","add","remove","union","intersection","difference"],
}
texts = {g: {p: open(p, encoding="utf-8", errors="replace").read() for p in ps} for g, ps in groups.items()}
rows = []
for mod, names in funcs.items():
    m = mod.split(":")[-1]
    for n in names:
        pat = re.compile(r"\b" + re.escape(m) + r"\." + re.escape(n) + r"\b(?!\w)")
        counts = []
        for g in groups:
            files = [p for p, t in texts[g].items() if pat.search(t)]
            counts.append(len(files))
        rows.append((mod + "." + n if ":" not in mod else mod[2:] + "." + n + "（群F）", counts))
print("| 関数 | " + " | ".join(groups) + " |")
for name, c in rows:
    print("| " + name + " | " + " | ".join(str(x) for x in c) + " |")
