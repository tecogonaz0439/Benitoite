from pathlib import Path
import re

base = Path('formal/Benitoite/Release/Refinement/Surface')
names = '''CheckAccept CheckAcceptBase CheckPreparation CheckProgramSound CheckTables CheckTablesBase
CheckDeclarations CheckOpenDeclarations CheckDeclarationBase CheckEntrypoints CheckInput
CheckInfer CheckOpenInfer CheckInferCertificates CheckArguments CheckOpenArguments
CheckOuterValues CheckValueBinding CheckSubtyping'''.split()
pattern = (r'\bchild\s+(?:(?:\w+\s+)?\d+\b|path\s+\(if[^)\n]+\))|\b(?:\w*[Pp])ath\s*\+\+|'
           r'\b(?:logicProof|certs\.logic|inferLe|leFuel|functionFuel|telescopeFuel|argumentsFuel|'
           r'argumentObligation(?:Path)?|argumentValuePath|factIndex|certificateQueries|'
           r'valTelInfo|valTysInfo|inferValsTys|inferValsTel|checkNamed|joinType|coerceBlock|coerceExpr|bindingAs|bindingAt|logicCertificates)\b')
def family(name, decl, cl, line, token):
    if decl.startswith('theorem:'):
        return 'T'
    f = decl.split(':')[-1]
    if name in {'CheckTablesBase', 'CheckTables', 'CheckProgramSound'}:
        return '01'
    if name in {'CheckDeclarations', 'CheckOpenDeclarations', 'CheckDeclarationBase'}:
        return '02'
    if name in {'CheckAccept', 'CheckAcceptBase', 'CheckPreparation', 'CheckEntrypoints', 'CheckInput', 'CheckSubtyping'}:
        return '26'
    if name in {'CheckArguments', 'CheckOpenArguments'}:
        return '25'
    if name == 'CheckOuterValues':
        return '24'
    if name == 'CheckValueBinding':
        return '27'
    if name == 'CheckInferCertificates':
        # These three collection branches preserve both path and index (K06).
        if f == 'leFuel' and token == 'leFuel' and 'leFuel q certs Γ Φ path index n x y' in line:
            return '06'
        return {
            'logicProof':'26','leFuel':'05','functionFuel':'07','telescopeFuel':'07','argumentsFuel':'08',
            'inferLe':'05','inferDict':'12','inferDicts':'12','inferArg':'09','inferElems':'09',
            'argumentObligation':'10','inferValsTys':'10','inferValsTel':'10','argumentValuePath':'10',
            'argumentObligationPath':'10','factIndex':'15',
        }[f]
    regular = {
        'closeCallResult':'24', 'coerceExpr':'04', 'bindValue':'27', 'coerceBlock':'03',
        'joinType':'16', 'valTelInfo':'10', 'valTysInfo':'10', 'branchProofs':'15',
        'branchFacts':'15', 'factsHints':'15', 'condition':'15',
        'inferJoinFuel':'23', 'inferJoinParts':'23', 'inferArmsFuel':'19', 'inferClausesFuel':'20',
        'inferClauseResultFuel':'20', 'inferPipeFuel':'21', 'inferPartialFuel':'21',
        'inferPartialConFuel':'21', 'inferDieFuel':'22', 'inferSpreadFuel':'21',
        'inferInterpolationFuel':'23', 'inferExprsExpectedFuel':'23', 'inferInterpPartsFuel':'23',
    }
    if f == 'inferExprFuel':
        return {
            'funDicts':'12', 'opDicts':'12','methName':'12','conValue':'12','builderOp':'12',
            'record':'13','recordUpdate':'13','conCall':'13','call':'11','binary':'18','neg':'18',
            'list':'14','not':'17','and':'17','or':'17','ite':'16','elseIf':'16','ifOnly':'16',
            'matchE':'19','lam':'20','returnE':'20','lazyE':'20','resume':'20','withE':'20',
            'handleFail':'20','handleE':'20','tryResult':'20','tryOption':'20','tryResultDie':'22',
            'tryOptionDie':'22','pipe':'21','partialCall':'21','partialCon':'21','listSpread':'21',
            'interpolation':'23',
        }.get(cl,'03')
    if f in regular:
        return regular[f]
    if f in {'inferExprsFuel','inferFixedFuel','inferBlockFuel','inferBlockExpectedFuel'}:
        return '03'
    return '24'  # Candidate selection, wrappers and their checks.

# The scanner covers the literal forms used in the indexed Lean files.
# Apostrophes after identifier characters are part of identifiers, not chars.
CHAR = re.compile(r"(?<![\w'])'(?:\\(?:u[0-9A-Fa-f]{4}|x[0-9A-Fa-f]{2}|[^\n])|[^'\\\n])'")
RAW = re.compile(r'r(#+)"')

def mask_non_code(source):
    """Blank comments and literals, preserving line and character coordinates."""
    blanked = list(source)
    size = len(source)
    pos = 0
    while pos < size:
        end = pos
        if source.startswith('--', pos):
            end = source.find('\n', pos)
            if end == -1:
                end = size
        elif source.startswith('/-', pos):
            depth = 1
            end = pos + 2
            while depth and end < size:
                marker = source[end:end+2]
                if marker in ('/-', '-/'):
                    depth += 1 if marker == '/-' else -1
                    end += 2
                else:
                    end += 1
            if depth:
                raise ValueError('unclosed block comment')
        elif (raw := RAW.match(source, pos)):
            delimiter = '"' + raw[1]
            close = source.find(delimiter, raw.end())
            if close == -1:
                raise ValueError('unclosed raw string')
            end = close + len(delimiter)
        elif source[pos] == '"':
            end = pos + 1
            while end < size and source[end] != '"':
                end += 2 if source[end] == '\\' else 1
            if end >= size:
                raise ValueError('unclosed string')
            end += 1
        elif source[pos] == "'" and (character := CHAR.match(source, pos)):
            end = character.end()
        if end <= pos:
            pos += 1
        else:
            for offset in range(pos, end):
                if blanked[offset] != '\n':
                    blanked[offset] = ' '
            pos = end
    return ''.join(blanked)


rows = {}
for name in names:
    src = base / (name + '.lean')
    code = mask_non_code(src.read_text(encoding='utf-8'))
    decl = '—'
    arm = ''
    rows[name] = []
    for i, line in enumerate(code.splitlines(), 1):
        h = re.match(r'\s*(?:(?:private|protected|partial|noncomputable) )*(def|theorem|abbrev) (\w+)',line)
        if h:
            decl = ':'.join(h.groups())
            arm = ''
        a = re.match(r'      \| \.(\w+)',line)
        if a:
            arm = a[1]
        for match in re.finditer(pattern,line):
            first = match.start()
            tail = line[first:match.end()+20].strip()
            if tail.endswith((' := by', ' =>')):
                tail = tail.rsplit(maxsplit=1)[0]
            rows[name].append((i,first+1,decl,family(name,decl,arm,line,match.group()),tail))
print()
print('次の抽出条件で、コメントと文字列・文字のリテラルを空白に置き換え（改行・桁を保持）、各行に正規表現を繰り返し適用する。次表のファイルを全て対象とし、0件のファイルも記録する。実入口から参照する範囲の外へ新しく分岐する変更では、移動先も加える。')
print()
print('```regex')
print(pattern)
print('```')
print()
print('| ファイル | 出現 |')
print('|---|---:|')
for name, entries in rows.items():
    print(f'| `{name}.lean` | {len(entries)} |')
print(f'| 合計 | {sum(map(len, rows.values()))} |')
for name, entries in rows.items():
    if not entries:
        continue
    print(f'\n### {name}\n\n| 行・列 | 定義・補題 | K | 出現からの抜粋 |\n|---|---|---|---|')
    for line,col,decl,key,tail in entries:
        print(f'| {line}:{col} | `{decl}` | {key} | `{tail.replace("|", "&#124;").replace(chr(96), "")}` |')
