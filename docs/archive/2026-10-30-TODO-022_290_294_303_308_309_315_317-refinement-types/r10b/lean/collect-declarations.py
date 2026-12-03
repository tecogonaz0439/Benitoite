"""A1の新規の署名を記録し、共通の公理監査へ公開の定義と補題を追加する。"""
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
ROOT = REPO / 'formal/Benitoite/Release/Refinement'
sources = [
    ('ValueBindingRelation.lean', 'Benitoite.Release.Refinement'),
    ('ValueTermSubstitution.lean', 'Benitoite.Release.Refinement'),
    ('Surface/CheckValueBinding.lean', 'Benitoite.Release.Refinement.Surface.CheckValueBinding'),
    ('Surface/ValueBindingExamples.lean', 'Benitoite.Release.Refinement.Surface.ValueBindingExamples'),
]
pattern = re.compile(r'^(?:@\[[^\n]*\]\s*)?(?P<private>private )?(?P<kind>def|theorem) (?P<name>[^\s({:]+)', re.M)
record = ['# 段A1の追加定義・補題の言明', '',
          '開始版 `7917665f8dfb15ecde8c17570a1058f1636bacdb` には以下の名前は存在しない。旧から新への差は全て新規追加である。privateの補助はその公開の読者の依存公理として監査する。例の匿名言明はValueBindingExamples.leanを既定buildで検査する。', '']
prints = []
for relative, namespace in sources:
    text = (ROOT / relative).read_text()
    record += [f'## {relative}', '']
    for m in pattern.finditer(text):
        name = m['name']
        if relative.endswith('CheckPropositional.lean') and name not in {
            'builtinCandidateUnchecked', 'candidateFromBuiltin', 'candidateFromBuiltin_checked'}:
            continue
        header = text[m.start():text.index(':=', m.start())].strip()
        record += ['```lean', header, '```', '']
        if not m['private']:
            prints.append(f'#print axioms {namespace}.{name}')
record += ['## 既存の登録と証明', '',
           '| 定義・証明 | 旧 | 新 |', '|---|---|---|',
           '| BuiltinLemma | 14構成子 | 旧構成子を保ちvalueBindingRefl sort constructorsを一つ追加 |',
           '| BuiltinSchema.candidates | 旧14種類の有限節 | 一項uからfieldRelation s cs none u uの一候補を追加 |',
           '| BuiltinSchema.candidates_sound_at | pが候補なら全ν・ηでpredBind ν pの解釈が真 | 言明は同一。新節の反射性を証明する枝を追加 |',
           '| CheckPropositional.candidate | 既存の命題論理の探索と独立再検査 | 変更なし。Rの変換は既存のLeCertificate.convertを使う |',
           '| 主な十言明・宣言的判断・信頼条件 | 開始版の定義・言明 | ファイル全体を同一に保つ。audit-signatures.pyで変更範囲も検査する |', '']
(HERE / 'A1-declarations.md').write_text('\n'.join(record))
p = HERE / 'axioms.lean'
base = p.read_text().split('/-! A1の追加監査 -/')[0].rstrip()
p.write_text(base + '\n\n/-! A1の追加監査 -/\n' + '\n'.join(prints) + '\n')
print(f'追加の印刷命令: {len(prints)}、共通との計: {p.read_text().count("#print axioms ")}')
