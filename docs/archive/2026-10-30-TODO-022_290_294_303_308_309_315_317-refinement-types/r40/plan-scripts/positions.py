# 通常の（ignored でない）交換の書き出しの試験の入力源を種類に分けて列挙し、
# R40 が変える標準の型・関数の使用と、篩が現れうる出力の位置の候補を数える。
# 字面による候補の棚卸しであり、実際の到達や上界を主張しない（RV-R40-plan-3 の所見3）。
# 数え方の限界（RV-R40-plan-claude の N10）: 呼び出しは「名前(」の字面だけを数え、括弧の無い関数の値や
# パイプの形は数えない。利用者の header は NonEmptyList と Range.Checked* の名前だけを数え、別名や
# 型推論で現れる型は数えない。
import re, os, sys, glob
# 根は絶対パスにする（"." を渡すと normpath が "./" を落とし、前置きの比較が外れるため）。
root = os.path.abspath(sys.argv[1])
crate = os.path.join(root, "crates/benitoite")
tests = os.path.join(crate, "tests")
rs_files = [os.path.join(tests, "desugar_export.rs"), os.path.join(tests, "coverage_export.rs")] + sorted(glob.glob(os.path.join(tests, "desugar_export/**/*.rs"), recursive=True))
included = set()
sources = {"直接の文字列（.rs の中のソース）": {}, "同梱のファイル（tests/desugar_export の .bnt）": {}, "include_str! で読む同梱の外のファイル": {}, "パスで読むファイル": {}, "生成器（固定 seed の生成入力の型板）": {}}
for f in rs_files:
    t = open(f, encoding="utf-8").read()
    sources["直接の文字列（.rs の中のソース）"][os.path.relpath(f, crate)] = t
    for m in re.finditer(r'include_str!\("([^"]+)"\)', t):
        p = os.path.normpath(os.path.join(os.path.dirname(f), m.group(1)))
        key = "同梱のファイル（tests/desugar_export の .bnt）" if p.startswith(os.path.join(tests, "desugar_export")) else "include_str! で読む同梱の外のファイル"
        included.add(p)
        if os.path.exists(p):
            sources[key][os.path.relpath(p, crate)] = open(p, encoding="utf-8").read()
for p in sorted(glob.glob(os.path.join(tests, "desugar_export/**/*.bnt"), recursive=True)):
    sources["同梱のファイル（tests/desugar_export の .bnt）"].setdefault(os.path.relpath(p, crate), open(p, encoding="utf-8").read())
# パスで読むもの: derive の例と coverage_export の package
for p in sorted(glob.glob(os.path.join(root, "tools/derive/examples/*.bnt"))) + sorted(glob.glob(os.path.join(crate, "testdata/packages/d6c-extensible-external/**/*.bnt"), recursive=True)):
    sources["パスで読むファイル"][os.path.relpath(p, root)] = open(p, encoding="utf-8").read()
g = os.path.join(tests, "random_programs/generator.rs")
sources["生成器（固定 seed の生成入力の型板）"][os.path.relpath(g, crate)] = open(g, encoding="utf-8").read()
precise = ["List.head","List.tail","List.append","List.length","List.map","List.filter","Map.toList","Map.fromList","Map.map","Map.filter","Set.toList","Set.fromList","Set.map","Set.filter",
 "Range.minimum","Range.maximum","Range.value","Range.lengthMinimum","Range.lengthMaximum","Range.checkedLength","Range.lengthValues","Range.indexValue","Range.indexValues","Range.get",
 "NonEmptyList.fromList","NonEmptyList.toList","NonEmptyList.head","NonEmptyList.tail","NonEmptyList.map","Property.integer","String.fromCharacters"]
groupF = ["List.isEmpty","List.prepend","List.concatenate","List.reverse","Bytes.fromList","Bytes.toList","Bytes.length","String.byteLength","String.characterCount","Map.size","Map.set","Map.remove","Map.keys","Map.values","Set.size","Set.add","Set.remove","Set.union","Set.intersection","Set.difference"]
print("| 入力源の種類 | ファイル | 利用者の header に NonEmptyList（位置 H） | 利用者の header に Range.Checked*（位置 H） | 精密にする関数の呼び出し（位置 E・T の候補） | 群 F の関数の呼び出し |")
print("|---|---|---|---|---|---|")
for kind, files in sources.items():
    for name, t in sorted(files.items()):
        h = len(re.findall(r"function[^\n]*NonEmptyList", t))
        hc = len(re.findall(r"function[^\n]*Range\.Checked", t))
        calls = {f: len(re.findall(r"\b" + re.escape(f) + r"\(", t)) for f in precise}
        calls = {k: v for k, v in calls.items() if v}
        fcalls = {f: len(re.findall(r"\b" + re.escape(f) + r"\(", t)) for f in groupF}
        fcalls = {k: v for k, v in fcalls.items() if v}
        if h or hc or calls or fcalls:
            print(f"| {kind} | `{name}` | {h} | {hc} | {'、'.join(f'{k} {v}' for k,v in calls.items()) or '—'} | {'、'.join(f'{k} {v}' for k,v in fcalls.items()) or '—'} |")
print()
print("入力源の数:", {k: len(v) for k, v in sources.items()})
print("include_str! で読む別のファイル:", len(included), "（うち同梱の外:", len([p for p in included if not p.startswith(os.path.join(tests, "desugar_export"))]), "）")
