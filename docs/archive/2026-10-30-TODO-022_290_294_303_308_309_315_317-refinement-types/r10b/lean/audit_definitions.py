"""Leanの明示した宣言の本体を、コメントを除いて比較する補助。

名前空間を含むファイルと同名の出現番号で対応を取る。匿名instanceも数える。
構文木の意味の等価性を判定する道具ではなく、変更の見落としを防ぐソース監査である。
"""
import difflib
import hashlib
import re


def masked(source, strings=False):
    result = list(source)
    block = 0
    quote = False
    escaped = False
    line = False
    i = 0
    while i < len(source):
        c, pair = source[i], source[i:i + 2]
        if line:
            if c == '\n':
                line = False
            else:
                result[i] = ' '
        elif block:
            if pair in ('/-', '-/'):
                block += 1 if pair == '/-' else -1
                result[i:i + 2] = [' ', ' ']
                i += 2
                continue
            if c != '\n':
                result[i] = ' '
        elif quote:
            if strings and c != '\n':
                result[i] = ' '
            if escaped:
                escaped = False
            elif c == '\\':
                escaped = True
            elif c == '"':
                quote = False
        elif pair in ('/-', '--'):
            block = int(pair == '/-')
            line = pair == '--'
            result[i:i + 2] = [' ', ' ']
            i += 2
            continue
        elif c == '"':
            quote = True
            if strings:
                result[i] = ' '
        i += 1
    return ''.join(result)


DECL = re.compile(
    r'^(?P<indent>[ \t]*)(?:@\[[^\n]*?\][ \t]*)*'
    r'(?:(?:private|protected|noncomputable|unsafe|partial|nonrec|scoped|local)\s+)*'
    r'(?P<kind>def|abbrev|instance|inductive|structure|class|opaque|theorem|lemma)\b'
    r'[ \t]*(?P<name>[^\s({\[:=]+)?', re.M)
BOUNDARY = re.compile(
    r'^(?P<indent>[ \t]*)(?:end|mutual|namespace|section|open|variable|variables|'
    r'attribute|set_option|import|export|include|omit|universe|example|initialize|syntax|macro|elab)\b', re.M)
KINDS = {'def', 'abbrev', 'instance', 'inductive', 'structure', 'class', 'opaque'}


COMMAND = re.compile(
    r'^(?P<indent>[ \t]*)(?:@\[[^\n]*?\][ \t]*)*(?:(?:scoped|local)\s+)?'
    r'(?P<kind>variable|variables|open|set_option|export|include|omit|universe|attribute|notation|infixl|infixr|infix|prefix|postfix|'
    r'macro_rules|macro|syntax|elab_rules|elab|deriving[ \t]+instance)\b', re.M)


def attribute_blocks(commands):
    blocks = []
    for start in re.finditer(r'@\[', commands):
        depth = 1
        for end in range(start.end(), len(commands)):
            if commands[end] == '[':
                depth += 1
            elif commands[end] == ']':
                depth -= 1
                if depth == 0:
                    blocks.append((start.start(), end + 1))
                    break
    return blocks


def declarations(source):
    commands = masked(source, strings=True)
    code = masked(source)
    attributes = attribute_blocks(commands)
    declarations = list(DECL.finditer(commands))
    entries = []
    for match in declarations:
        start = match.start()
        # A preceding line attribute belongs to this declaration, including theorem/lemma.
        for a, b in reversed(attributes):
            if b <= start and not commands[b:start].strip():
                start = a
        entries.append((start, len(match['indent']), match))
    standalone = list(COMMAND.finditer(commands))
    command_entries = []
    for match in standalone:
        start = match.start()
        for a, b in reversed(attributes):
            if b <= start and not commands[b:start].strip():
                start = a
        command_entries.append((start, len(match['indent']), match))
    command_starts = {m.start() for m in standalone}
    boundaries = sorted([(start, indent) for start, indent, _ in entries] +
                        [(m.start(), len(m['indent'])) for m in BOUNDARY.finditer(commands)
                         if m.start() not in command_starts] +
                        [(start, indent) for start, indent, _ in command_entries])
    result, occurrences = {}, {}
    declaration_ids = []
    id_counts = {}
    for start, _, match in entries:
        key = (match['kind'], match['name'] or '<anonymous>')
        count = id_counts.get(key, 0)
        id_counts[key] = count + 1
        declaration_ids.append((start, key + (count,)))

    def add(kind, name, body):
        key = kind, name
        occurrence = occurrences.get(key, 0)
        occurrences[key] = occurrence + 1
        result[(kind, name, occurrence)] = body

    for start, indent, match in entries:
        kind, name = match['kind'], match['name'] or '<anonymous>'
        end = next((pos for pos, level in boundaries if pos > start and level <= indent), len(source))
        if kind in KINDS:
            add(kind, name, code[start:end].strip())
        else:
            attached = [code[a:b] for a, b in attributes if start <= a and b <= match.start('kind')]
            if attached:
                add('declaration_attributes', kind + ':' + name, '\n'.join(attached))
    for start, level, match in command_entries:
        end = next((pos for pos, indent in boundaries
                    if pos > start and indent <= level), len(source))
        kind = re.sub(r'\s+', ' ', match['kind'])
        body = code[start:end].strip()
        if kind in {'variable', 'variables', 'open', 'set_option', 'export', 'include', 'omit', 'universe'}:
            # 同じ字面のコマンドを別の宣言の前へ移した変更も記録する。
            following = next((identity for pos, identity in declaration_ids if pos > start), ('<end>',))
            body += '\n@following_declaration ' + repr(following)
        add(kind, '<command>', body)
    return result


def fingerprint(code):
    return hashlib.sha256(code.encode()).hexdigest()


def compare_definitions(oldfiles, newfiles, before, after):
    result = {'changed': [], 'added': [], 'removed': [], 'unchanged': 0}
    for file in sorted(oldfiles | newfiles):
        old = declarations(before(file)) if file in oldfiles else {}
        new = declarations(after(file)) if file in newfiles else {}
        for key in sorted(old.keys() | new.keys()):
            kind, name, occurrence = key
            row = {'file': file, 'kind': kind, 'name': name, 'occurrence': occurrence}
            if key not in old:
                row.update(sha256=fingerprint(new[key]), body=new[key])
                result['added'].append(row)
            elif key not in new:
                row.update(sha256=fingerprint(old[key]))
                result['removed'].append(row)
            elif old[key] != new[key]:
                row.update(old_sha256=fingerprint(old[key]), new_sha256=fingerprint(new[key]),
                           diff=''.join(difflib.unified_diff(
                               old[key].splitlines(True), new[key].splitlines(True),
                               fromfile='base/' + file, tofile='target/' + file)))
                result['changed'].append(row)
            else:
                result['unchanged'] += 1
    return result
