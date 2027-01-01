#!/usr/bin/env python3
"""Manage generated regions using resolved declarations (design 03-06).

JSON, Property, Show and Order templates supply ordinary source to this manager.
"""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from type_graph import TypeGraph, applications, parameter_name

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'tools/source-migrate'))
import source_migrate as migrate

INVENTORY = REPO / 'target/debug/examples/derive_inventory'
BENITOITE = REPO / 'target/debug/benitoite'
# Includes the management protocol and template revision. Bump when rules change.
# 純粋さの契約に既に反する生成の事前拒否は、受理入力の本文と記録を
# 変えないため、生成規則の版を上げる変更には当たらない。
GENERATOR_VERSION = '3.4.0-refinement'
INVENTORY_VERSION = 5
HASH_VERSION = 5
MARKER = re.compile(rb'// benitoite-derive:(begin|end) ([A-Za-z0-9_-]+)')
_UNSUPPORTED_ALIAS = ': derive.unsupported_refinement: alias target requires checked generation'
_UNSUPPORTED_RECORD_PREDICATE = ': derive.unsupported_refinement: record predicate requires checked generation'
_UNSUPPORTED_REFINED_FIELD = ': derive.unsupported_refinement: refined fields require checked generation'


class DeriveError(ValueError):
    """An explanation for a rejected operation (exit 1)."""


class ConfigError(DeriveError):
    """Invalid argument or configuration syntax/schema (exit 2)."""


def unique_object(pairs):
    out = {}
    for key, value in pairs:
        if key in out:
            raise ValueError('duplicate key: ' + key)
        out[key] = value
    return out


def read_json(raw):
    return json.loads(raw, object_pairs_hook=unique_object,
                      parse_constant=lambda s: invalid('invalid JSON constant: ' + s))


def invalid(message):
    raise DeriveError(message)


def digest(value):
    return migrate.sha(json.dumps(value, ensure_ascii=False, sort_keys=True,
                                  separators=(',', ':'), allow_nan=False).encode())


def semantic_type(ty):
    tag = ty['tag']
    if tag == 'refined':
        return {'tag': tag, 'base': semantic_type(ty['base']), 'predicate': ty['predicate']}
    if tag == 'application':
        return {'tag': tag, 'head': semantic_head(ty['head']),
                'arguments': [semantic_type(t) for t in ty['arguments']], 'ix': ty['ix']}
    if tag == 'parameter':
        return {'tag': tag, 'index': ty['index']}
    return {'tag': tag, 'params': [{'name': p['name'], 'type': semantic_type(p['type'])}
                                  for p in ty['params']],
            'returnType': semantic_type(ty['returnType']), 'effects': semantic_effects(ty['effects'])}


def semantic_head(h):
    return {'tag': h['tag'], **({'name': h['name']} if h['tag'] == 'named' else {'index': h['index']})}


def semantic_effects(e):
    return {'names': [dict(tag=n['tag'], name=n['name'], ix=n['ix']) for n in e['names']],
            'vars': list(e['vars']), 'failures': [semantic_type(t) for t in e['failures']]}


def semantic_signature(s):
    return {'params': [{'name': p['name'], 'type': semantic_type(p['type'])} for p in s['params']],
            'returnType': semantic_type(s['returnType']), 'effects': semantic_effects(s['effects']),
            'typeParams': [dict(name=p['name'], kind=dict(p['kind']), builtin=p['builtin']) for p in s['typeParams']],
            'effectParams': list(s['effectParams']), 'noFail': list(s['noFail']),
            'rkinds': list(s['rkinds']), 'admission': s['admission'], 'shape': s['shape'],
            'constraints': [dict(param=c['param'], **{'class': c['class']}) for c in s['constraints']]}


def normalized_config(target):
    result = dict(target)
    for feature in ('show', 'order'):
        if not result.get(feature):
            result.pop(feature, None)
    result.setdefault('fields', {})
    if 'json' in result:
        result['json'] = {'keys': {}, **result['json']}
    return result


def file_state(path):
    if path.is_symlink():
        invalid('symlink is not a managed file: ' + str(path))
    return migrate.sha(path.read_bytes()) if path.exists() else None


def run(command):
    result = subprocess.run([str(a) for a in command], capture_output=True)
    if result.returncode:
        explanation = result.stderr.decode(errors='replace').strip()
        error = ConfigError if result.returncode == 2 else DeriveError
        raise error(explanation or 'command failed: ' + str(command[0]))
    return result.stdout


def collect(root, config):
    raw = config.read_bytes()
    try:
        value = read_json(raw)
    except (ValueError, UnicodeError) as error:
        raise ConfigError(str(error)) from error
    inventory = read_json(run([INVENTORY, '--root', root, '--config', config]))
    if inventory.get('version') != INVENTORY_VERSION or inventory.get('configSha256') != migrate.sha(raw):
        invalid('derive.invalid_inventory: inventory version or config hash mismatch')
    if inventory['targets'] and [t['config'] for t in inventory['targets']] != value['targets']:
        invalid('inventory targets differ from config')
    validate_inventory(inventory, root)
    return inventory


@dataclass(frozen=True)
class Region:
    start: int
    body_start: int
    body_end: int
    end: int


def regions(data, path):
    """Read exact marker lines in original UTF-8 byte coordinates, including CRLF."""
    data.decode('utf-8')
    found = {}
    opened = None
    offset = 0
    for line in data.splitlines(keepends=True):
        text = line.removesuffix(b'\n').removesuffix(b'\r')
        match = MARKER.fullmatch(text)
        if text.lstrip().startswith(b'// benitoite-derive:') and not match:
            invalid(f'{path} [{offset},{offset + len(line)}): malformed management marker')
        if match:
            kind, name = match.group(1), match.group(2).decode()
            if kind == b'begin':
                if opened or name in found:
                    invalid(f'{path} [{offset},{offset + len(line)}): duplicate/nested region {name}')
                opened = (name, offset, offset + len(line))
            else:
                if not opened or opened[0] != name:
                    invalid(f'{path} [{offset},{offset + len(line)}): unmatched end region {name}')
                found[name] = Region(opened[1], opened[2], offset, offset + len(line))
                opened = None
        offset += len(line)
    if opened:
        invalid(f'{path} [{opened[1]},{len(data)}): missing end region {opened[0]}')
    return found


def location(target):
    span = target['span']
    return f"{span['path']} [{span['start']},{span['end']}): target {target['type']}"


def structure(target, inventory):
    """Hash ordered declarations, transitive dependencies, and custom signatures."""
    reject_refined_target(target, inventory)
    graph = inventory.get('_typeGraph') or TypeGraph(inventory, invalid)
    for feature in ('json', 'property', 'show', 'order'):
        if target['config'].get(feature):
            graph.validate(target, feature)
    dependencies = {name: record_structure(inventory['records'][name])
                    for name in graph.reachable(target['type']) if name != target['type']}
    return {
        'declarationSha256': digest(record_structure(target)),
        'dependenciesSha256': digest(dependencies),
        'customSignaturesSha256': digest({n: {'name': f['name'], 'visibility': f['visibility'], 'signature': semantic_signature(f['signature'])} for n, f in target['customFunctions'].items()}),
        'configSha256': digest(normalized_config(target['config'])),
        'inventoryVersion': INVENTORY_VERSION, 'hashVersion': HASH_VERSION,
        'fieldOrder': [f['name'] for f in target['fields']],
        'templates': {k: ('4' if k == 'property' else '2' if k in ('show', 'order') else '1') for k in ('json', 'property', 'show', 'order') if target['config'].get(k)},
        'propertyLibraryVersion': '2.0.0' if 'property' in target['config'] else None,
        'implementationDependencies': [],
        'declarationGraph': [{
            'name': name, 'structure': record_structure(inventory['records'][name]),
            'edges': [semantic_type(t) for t in graph.edges[name]],
            'component': graph.groups[graph.scc[name]], 'minimum': graph.minimum[name],
            'parameters': sorted(graph.used[name]),
            'shrinkEquality': sorted(graph.shrink_equality[name]),
        } for name in graph.reachable(target['type'])],
        'budgetRule': 'minimum+max(size,0);reserve-required;subtract-consumed;independent-scc;v1',
    }


def record_dependencies(record, inventory):
    trees = [f['type'] for f in record['fields']]
    if 'aliasType' in record:
        trees.append(record['aliasType'])
    return dict.fromkeys(t['head']['name'] for tree in trees for t in applications(tree)
                         if t['head']['tag'] == 'named' and t['head']['name'] in inventory['records'])


def reject_refined_target(target, inventory):
    """生成前に依存先も辿り、篩の義務をテンプレートへ渡す前に明示に断る。"""
    json_only = ('json' in target['config'] and not any(
        target['config'].get(k) for k in ('property', 'show', 'order')))
    property_fields = ('property' in target['config'] and not any(
        target['config'].get(k) for k in ('show', 'order')))
    pending, visited = [target], {target['type']}
    while pending:
        record = pending.pop()
        if json_only:
            JsonRefinements(record, inventory, Imports({}, set(), inventory['modules'])).validate()
        if property_fields:
            from property_gen import validate_refinements
            validate_refinements(record, lambda message: invalid(location(target) + ': ' + message))
        if not json_only and inventory['types'][record['type']]['kind'] == 'alias':
            invalid(location(target) + _UNSUPPORTED_ALIAS)
        if not json_only and not property_fields and 'recordPredicate' in record:
            invalid(location(target) + _UNSUPPORTED_RECORD_PREDICATE)
        trees = [unrefined(f['type']) if json_only or property_fields else f['type'] for f in record['fields']]
        while trees:
            ty = trees.pop()
            if ty['tag'] == 'refined':
                invalid(location(target) + _UNSUPPORTED_REFINED_FIELD)
            if ty['tag'] == 'application':
                trees.extend(ty['arguments'])
                h = ty['head']
                if h['tag'] == 'named' and h['name'] in inventory['records'] and h['name'] not in visited:
                    visited.add(h['name'])
                    pending.append(inventory['records'][h['name']])
            elif ty['tag'] == 'function':
                trees.extend([*(p['type'] for p in ty['params']), ty['returnType'], *ty['effects']['failures']])


def record_structure(record):
    result = {**{k: record[k] for k in ('type', 'visibility', 'opaque', 'canConstruct', 'canInspect', 'typeParams')},
              'fields': [{'name': f['name'], 'type': semantic_type(f['type'])} for f in record['fields']]}
    # 義務のある行だけを足し、篩のない宣言の生成記録を保つ（設計書03-06）。
    for key in ('recordPredicate', 'baseRecord', 'aliasConstraints'):
        if key in record:
            result[key] = record[key]
    if 'aliasType' in record:
        result['aliasType'] = semantic_type(record['aliasType'])
    return result


def template_type(ty, inventory):
    """検証済みの型をテンプレートの対象に分類し、表示の文は解析しない。"""
    out = {'tag': 'unsupported', '_tree': ty, 'resolved': resolved_type(ty)}
    if ty['tag'] == 'parameter':
        return {**out, 'tag': 'parameter', 'index': ty['index']}
    if ty['tag'] != 'application' or ty['head']['tag'] != 'named':
        return out
    name, args = ty['head']['name'], ty['arguments']
    if inventory['types'][name]['opaque']:
        return out
    basic = {f'Benitoite.{n}.{n}': n for n in ('String', 'Boolean', 'Integer', 'Float')}
    if name in basic and not args:
        return {**out, 'tag': 'builtin', 'name': basic[name]}
    containers = {'Benitoite.List.List': 'list', 'Benitoite.Map.Map': 'map', 'Benitoite.Option.Option': 'option'}
    tag = containers.get(name)
    if tag in ('list', 'option'):
        return {**out, 'tag': tag, 'element': template_type(args[0], inventory)}
    if tag == 'map' and args[0] == {'tag': 'application', 'head': {'tag': 'named', 'name': 'Benitoite.String.String'}, 'arguments': [], 'ix': {'fixed': 'top'}}:
        return {**out, 'tag': tag, 'value': template_type(args[1], inventory)}
    if name in inventory['records']:
        return {**out, 'tag': 'record', 'name': name, 'arguments': args}
    return out


def resolved_type(ty):
    if '_tree' in ty:
        ty = ty['_tree']
    if ty['tag'] == 'application':
        h = ty['head']
        name = h['name'] if h['tag'] == 'named' else '$' + str(h['index'])
        if name.startswith('Benitoite.') and name.count('.') == 2:
            owner, local = name.split('.')[1:]
            if owner == local and local in ('String', 'Boolean', 'Integer', 'Float', 'Character', 'Byte'):
                name = local
        if name == 'Benitoite.Unit':
            name = 'Unit'
        args = ty['arguments']
        return (name + ('[' + ', '.join(resolved_type(t) for t in args) + ']' if args else '')
                + range_suffix(ty['ix']))
    if ty['tag'] == 'refined':
        return ('refinement(' + ty['binder'] + ': ' + resolved_type(ty['base']) + ') where '
                + json.dumps(ty['predicate'], ensure_ascii=False, sort_keys=True, separators=(',', ':')))
    if ty['tag'] == 'parameter':
        return '$' + str(ty['index'])
    return ('function(' + ', '.join(p['name'] + ': ' + resolved_type(p['type']) for p in ty['params'])
            + ') -> ' + resolved_type(ty['returnType'])
            + (' uses ' + json.dumps(semantic_effects(ty['effects']), ensure_ascii=False, sort_keys=True, separators=(',', ':'))
               if any(ty['effects'].values()) else ''))


def range_suffix(ix):
    # 範囲の正規表示は別の契約であるため、既存の交換JSONを診断にそのまま示す。
    return '' if ix == {'fixed': 'top'} else '[' + json.dumps(
        ix, ensure_ascii=False, sort_keys=True, separators=(',', ':')) + ']'


def validate_inventory(inv, root):
    try:
        _validate_inventory(inv, root)
    except (KeyError, TypeError, IndexError, AttributeError) as error:
        raise DeriveError('derive.invalid_inventory: malformed declaration tree') from error


def _validate_inventory(inv, root):
    """未知のJSON、参照先の欠落、種類に合わない番号を拒否する。"""
    def require(ok, message='invalid inventory schema'):
        if not ok:
            invalid('derive.invalid_inventory: ' + message)

    def obj(v, keys, optional=()):
        require(isinstance(v, dict) and set(v) - set(optional) == set(keys),
                'unknown or missing inventory keys')

    def number(v, bound=None):
        require(type(v) is int and v >= 0 and (bound is None or v < bound), 'invalid inventory index/arity')

    def kind(k):
        require(isinstance(k, dict))
        if k.get('tag') == 'value':
            obj(k, ('tag',))
            return 0
        obj(k, ('tag', 'arity'))
        require(k['tag'] == 'constructor', 'unknown inventory kind tag')
        number(k['arity'])
        require(k['arity'] > 0)
        return k['arity']

    def params(ps):
        require(isinstance(ps, list))
        names = []
        for p in ps:
            obj(p, ('name', 'kind', 'builtin'))
            require(isinstance(p['name'], str) and bool(p['name']))
            kind(p['kind'])
            require(p['builtin'] in (None, 'equality', 'key', 'ordered'))
            names.append(p['name'])
        require(len(set(names)) == len(names))

    def visibility(d):
        require(d['visibility'] in ('private', 'package', 'public'))
        require(type(d['public']) is bool and type(d['package']) is bool)
        require((d['public'], d['package']) == (d['visibility'] == 'public', d['visibility'] == 'package'),
                'inconsistent inventory visibility')

    obj(inv, ('version', 'configSha256', 'targets', 'records', 'functions', 'types', 'classes',
              'implementations', 'modules', 'declarations', 'inputs'))
    require(type(inv['version']) is int and inv['version'] == INVENTORY_VERSION)
    for m in inv['modules']:
        obj(m, ('name', 'importPath', 'path', 'imports', 'preambleEnd', 'fileUses', 'importInsertLimit'))
        number(m['preambleEnd'])
        use, limit = m['fileUses'], m['importInsertLimit']
        if use is None:
            require(limit is None, 'import limit without file uses')
            continue
        obj(use, ('text', 'span'))
        obj(use['span'], ('path', 'start', 'end'))
        number(limit)
        number(use['span']['start'])
        number(use['span']['end'])
        require(use['span']['path'] == m['path'], 'file uses source mismatch')
        require(isinstance(use['text'], str), 'invalid file uses text')
        data = input_path(Path(root), m['path']).read_bytes()
        require(m['preambleEnd'] <= limit == use['span']['start'] < use['span']['end'] <= len(data),
                'invalid file uses/import boundary')
        require(data[limit:use['span']['end']] == use['text'].encode('utf-8'), 'file uses text mismatch')
        for i in m['imports']:
            require(i['span']['path'] == m['path'], 'import source mismatch')
            number(i['span']['start'])
            number(i['span']['end'])
            require(m['preambleEnd'] <= i['span']['start'] < i['span']['end'] <= limit,
                    'import follows file uses')
    types, classes = inv['types'], inv['classes']
    require(isinstance(types, dict) and isinstance(classes, dict))
    for name, t in types.items():
        obj(t, ('name', 'kind', 'arity', 'module', 'visibility', 'public', 'package', 'opaque', 'extensible', 'rangeKind'))
        require(t['name'] == name and t['kind'] in ('data', 'record', 'builtin', 'external', 'alias'))
        require(isinstance(name, str) and bool(name))
        number(t['arity'])
        require(t['rangeKind'] in (None, 'path', 'host', 'endpoint'))
        require(t['rangeKind'] is None or t['kind'] == 'builtin' and t['arity'] == 0)
        require(type(t['opaque']) is bool and type(t['extensible']) is bool)
        visibility(t)

    def head(h, ps):
        require(isinstance(h, dict))
        if h.get('tag') == 'named':
            obj(h, ('tag', 'name'))
            require(h['name'] in types, 'unknown inventory named type')
            return types[h['name']]['arity']
        obj(h, ('tag', 'index'))
        require(h['tag'] == 'parameter', 'unknown inventory head tag')
        number(h['index'], len(ps))
        arity = kind(ps[h['index']]['kind'])
        require(arity > 0, 'value parameter used as head')
        return arity

    def variant(v, tags):
        require(isinstance(v, dict) and len(v) == 1)
        tag = next(iter(v))
        require(tag in tags, 'unknown inventory range tag')
        return tag, v[tag]

    def host(h):
        tag, value = variant(h, ('name', 'ip'))
        if tag == 'name':
            _, labels = variant(value, ('exact', 'one', 'many'))
            require(isinstance(labels, list) and bool(labels))
            require(all(isinstance(p, str) and re.fullmatch(r'[a-z0-9](?:[a-z0-9-]*[a-z0-9])?', p)
                        for p in labels), 'invalid inventory host labels')
            require(not (len(labels) == 4 and all(p.isascii() and p.isdecimal() for p in labels)))
        else:
            form, data = variant(value, ('exact', 'cidr'))
            obj(data, ('family', 'bits') if form == 'exact' else ('family', 'network', 'prefixLen'))
            require(data['family'] in ('v4', 'v6'))
            width = 32 if data['family'] == 'v4' else 128
            bits = data['bits'] if form == 'exact' else data['network']
            number(bits, 1 << width)
            if form == 'cidr':
                number(data['prefixLen'], width)
                require(bits % (1 << (width - data['prefixLen'])) == 0, 'noncanonical inventory host bits')

    def closed_range(r):
        if r == 'top':
            return None
        tag, value = variant(r, ('path', 'host', 'endpoint'))
        if tag == 'path':
            _, parts = variant(value, ('exact', 'tree'))
            require(isinstance(parts, list))
            require(all(isinstance(p, str) and p not in ('', '.', '..')
                        and not any(c in p for c in ('/', '\\', '\0', '*')) for p in parts),
                    'invalid inventory path parts')
        elif tag == 'host':
            host(value)
        else:
            obj(value, ('host', 'ports'))
            host(value['host'])
            obj(value['ports'], ('lo', 'hi'))
            number(value['ports']['lo'], 65536)
            number(value['ports']['hi'], 65536)
            require(value['ports']['lo'] <= value['ports']['hi'], 'invalid inventory port interval')
        return tag

    def index(ix, expected, rs):
        form, value = variant(ix, ('fixed', 'rvar'))
        if form == 'rvar':
            number(value, len(rs))
            require(expected is not None and rs[value] == expected, 'inventory range variable kind mismatch')
        else:
            actual = closed_range(value)
            require(actual is None or actual == expected, 'inventory closed range kind mismatch')

    def range_signature(s):
        rs = s['rkinds']
        require(isinstance(rs, list) and all(k in ('path', 'host', 'endpoint') for k in rs))
        if s['admission'] != 'any':
            obj(s['admission'], ('covers',))
            obj(s['admission']['covers'], ('inner', 'outer'))
            inner, outer = (s['admission']['covers'][k] for k in ('inner', 'outer'))
            number(inner, len(rs))
            number(outer, len(rs))
            require(rs[inner] == rs[outer], 'inventory range admission kind mismatch')
        shape = s['shape']
        if shape == 'untargeted':
            return
        form, data = variant(shape, ('topTargeted', 'single'))
        obj(data, ('kind',) if form == 'topTargeted' else ('kind', 'position'))
        require(data['kind'] in ('path', 'host', 'endpoint'))
        effects = s['effects']
        require(len(effects['names']) == 1 and not effects['vars'] and not effects['failures']
                and not s['effectParams'], 'inventory target effect shape mismatch')
        effect = effects['names'][0]
        require(effect['tag'] == 'builtin' and effect_kind(effect['name']) == data['kind'],
                'inventory target effect kind mismatch')
        if form == 'single':
            number(data['position'], len(s['params']))
            target = s['params'][data['position']]['type']
            require(target.get('tag') == 'application' and target['head']['tag'] == 'named')
            require(types[target['head']['name']]['rangeKind'] == data['kind'],
                    'inventory target kind mismatch')
            require(rs == [data['kind']] and target['ix'] == effect['ix'] == {'rvar': 0},
                    'inventory single target range mismatch')
        else:
            require(not rs and effect['ix'] == {'fixed': 'top'}, 'inventory top target range mismatch')

    def effect_kind(name):
        return {'IO.File.Read': 'path', 'IO.File.Write': 'path',
                'Network.Http.Connect': 'endpoint'}.get(name)

    def effects(e, ps, es, rs, values=0):
        obj(e, ('names', 'vars', 'failures'))
        for n in e['names']:
            obj(n, ('tag', 'name', 'ix'))
            require(n['tag'] in ('builtin', 'named') and isinstance(n['name'], str) and bool(n['name']),
                    'unknown inventory effect tag')
            expected = effect_kind(n['name']) if n['tag'] == 'builtin' else None
            index(n['ix'], expected, rs)
        keys = [(n['name'], json.dumps(n['ix'], ensure_ascii=False, sort_keys=True, separators=(',', ':'))) for n in e['names']]
        require(keys == sorted(set(keys)), 'noncanonical inventory effects')
        for i in e['vars']:
            number(i, len(es))
        require(e['vars'] == sorted(set(e['vars'])))
        for t in e['failures']:
            ty(t, ps, es, rs, values)
        keys = [json.dumps(t, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode() for t in e['failures']]
        require(keys == sorted(set(keys)), 'noncanonical inventory failure types')

    def function(f, ps, es, rs, values=0):
        names = []
        for i, p in enumerate(f['params']):
            obj(p, ('name', 'type'))
            require(isinstance(p['name'], str) and bool(p['name']))
            names.append(p['name'])
            ty(p['type'], ps, es, rs, values + i)
        require(len(set(names)) == len(names), 'duplicate inventory contract name')
        ty(f['returnType'], ps, es, rs, values + len(f['params']))
        effects(f['effects'], ps, es, rs, values + len(f['params']))

    def decimal_integer(v, lo=-(1 << 127), hi=(1 << 127) - 1):
        require(isinstance(v, str) and re.fullmatch(r'0|-?[1-9][0-9]*', v) is not None,
                'invalid inventory refinement integer')
        require(lo <= int(v) <= hi, 'inventory refinement integer out of bounds')

    def sort(v):
        if isinstance(v, dict):
            obj(v, ('target',))
            require(v['target'] in ('path', 'host', 'endpoint'))
        else:
            require(v in ('integer', 'character', 'float64', 'float32', 'decimal', 'boolean',
                          'unit', 'string', 'list', 'bytes', 'map', 'set', 'data'))

    def character(v):
        require(isinstance(v, str) and len(v) == 1 and not 0xd800 <= ord(v) <= 0xdfff)

    def slots(v, bindings):
        require(isinstance(v, list))
        for value in v:
            if value is not None:
                term(value, bindings)

    def target_value(v):
        form, value = variant(v, ('path', 'host', 'endpoint'))
        if form == 'path':
            closed_range({'path': {'exact': value}})
        elif form == 'host':
            target_host(value)
        else:
            obj(value, ('host', 'port'))
            target_host(value['host'])
            number(value['port'], 65536)

    def target_host(v):
        form, value = variant(v, ('name', 'ip'))
        if form == 'name':
            host({'name': {'exact': value}})
        else:
            obj(value, ('family', 'bits'))
            require(value['family'] in ('v4', 'v6'))
            decimal_integer(value['bits'], 0, (1 << (32 if value['family'] == 'v4' else 128)) - 1)

    def term(t, bindings):
        require(isinstance(t, dict))
        tag = t.get('tag')
        fields = {
            'self': (), 'argument': ('index',), 'integer': ('value',), 'character': ('value',),
            'float64': ('bits',), 'float32': ('bits',), 'decimal': ('coefficient', 'scale'),
            'boolean': ('value',), 'unit': (), 'string': ('value',), 'bytes': ('values',),
            'list': ('values',), 'set': ('values',), 'map': ('keys', 'values'),
            'data': ('constructor', 'fields'), 'target': ('value',),
            'field': ('record', 'constructor', 'index', 'sort', 'of'),
            'measure': ('measure', 'of'), 'add': ('left', 'right'),
            'neg': ('value',), 'scale': ('coefficient', 'value'),
            'regexMatch': ('text', 'pattern'), 'regexPattern': ('pattern',),
        }
        require(isinstance(tag, str) and tag in fields, 'unknown inventory refinement term')
        obj(t, ('tag', *fields[tag]))
        if tag == 'argument':
            number(t['index'], min(bindings, (1 << 32) - 1))
        elif tag == 'integer':
            decimal_integer(t['value'])
        elif tag == 'character':
            character(t['value'])
        elif tag in ('float32', 'float64'):
            decimal_integer(t['bits'], 0, (1 << (32 if tag == 'float32' else 64)) - 1)
        elif tag == 'decimal':
            decimal_integer(t['coefficient'])
            number(t['scale'], 1 << 32)
        elif tag == 'boolean':
            require(type(t['value']) is bool)
        elif tag == 'string':
            require(isinstance(t['value'], str))
        elif tag == 'bytes':
            require(isinstance(t['values'], list))
            for b in t['values']:
                number(b, 256)
        elif tag in ('list', 'set'):
            slots(t['values'], bindings)
        elif tag == 'map':
            slots(t['keys'], bindings)
            slots(t['values'], bindings)
            require(len(t['keys']) == len(t['values']), 'inventory refinement map length mismatch')
        elif tag == 'data':
            require(isinstance(t['constructor'], str))
            slots(t['fields'], bindings)
        elif tag == 'target':
            target_value(t['value'])
        elif tag == 'field':
            require(t['record'] in types and types[t['record']]['kind'] in ('record', 'data'))
            require(isinstance(t['constructor'], str))
            number(t['index'], 1 << 32)
            sort(t['sort'])
            term(t['of'], bindings)
        elif tag == 'measure':
            require(t['measure'] in ('stringBytes', 'stringCharacters', 'listLength', 'bytesLength',
                                     'mapSize', 'setSize', 'characterCode'))
            term(t['of'], bindings)
        elif tag == 'add':
            term(t['left'], bindings)
            term(t['right'], bindings)
        elif tag in ('neg', 'scale'):
            if tag == 'scale':
                decimal_integer(t['coefficient'])
            term(t['value'], bindings)
        elif tag in ('regexMatch', 'regexPattern'):
            for name in fields[tag]:
                term(t[name], bindings)

    def predicate(p, bindings):
        require(isinstance(p, dict))
        tag = p.get('tag')
        fields = {'true': (), 'false': (), 'eq': ('left', 'right'), 'le': ('left', 'right'),
                  'lt': ('left', 'right'), 'compare': ('sort', 'op', 'left', 'right'),
                  'and': ('left', 'right'), 'or': ('left', 'right'), 'not': ('value',),
                  'floatClass': ('width', 'class', 'value'), 'decimalRepresented': ('value',),
                  'charactersIn': ('value', 'lo', 'hi'), 'member': ('kind', 'value', 'ix'),
                  'constructorIs': ('value', 'constructor')}
        require(isinstance(tag, str) and tag in fields, 'unknown inventory refinement predicate')
        obj(p, ('tag', *fields[tag]))
        if tag in ('and', 'or'):
            predicate(p['left'], bindings)
            predicate(p['right'], bindings)
        elif tag == 'not':
            predicate(p['value'], bindings)
        elif tag in ('eq', 'le', 'lt', 'compare'):
            if tag == 'compare':
                sort(p['sort'])
                require(p['op'] in ('eq', 'ne', 'lt', 'le', 'gt', 'ge'))
            term(p['left'], bindings)
            term(p['right'], bindings)
        elif tag not in ('true', 'false'):
            term(p['value'], bindings)
            if tag == 'floatClass':
                require(type(p['width']) is int and p['width'] in (32, 64))
                require(p['class'] in ('finite', 'nan', 'positiveInfinity', 'negativeInfinity',
                                       'positiveZero', 'negativeZero'))
            elif tag == 'charactersIn':
                character(p['lo'])
                character(p['hi'])
                require(ord(p['lo']) <= ord(p['hi']))
            elif tag == 'member':
                require(p['kind'] in ('path', 'host', 'endpoint'))
                require(isinstance(p['ix'], dict) and 'fixed' in p['ix'])
                index(p['ix'], p['kind'], ())
            elif tag == 'constructorIs':
                require(isinstance(p['constructor'], str))

    def ty(t, ps, es, rs=(), values=0):
        require(isinstance(t, dict))
        tag = t.get('tag')
        if tag == 'application':
            obj(t, ('tag', 'head', 'arguments', 'ix'))
            require(isinstance(t['arguments'], list))
            require(head(t['head'], ps) == len(t['arguments']), 'inventory kind/arity mismatch')
            h = t['head']
            index(t['ix'], types[h['name']]['rangeKind'] if h['tag'] == 'named' else None, rs)
            for a in t['arguments']:
                ty(a, ps, es, rs, values)
        elif tag == 'parameter':
            obj(t, ('tag', 'index'))
            number(t['index'], len(ps))
            require(kind(ps[t['index']]['kind']) == 0, 'constructor parameter used as value')
        elif tag == 'function':
            obj(t, ('tag', 'params', 'returnType', 'effects'))
            function(t, ps, es, rs, values)
        elif tag == 'refined':
            obj(t, ('tag', 'base', 'binder', 'predicate'))
            require(isinstance(t['binder'], str))
            ty(t['base'], ps, es, rs, values)
            predicate(t['predicate'], values)
        else:
            invalid('derive.invalid_inventory: unknown inventory type tag')

    def constraints(cs, ps):
        for c in cs:
            obj(c, ('param', 'class'))
            number(c['param'], len(ps))
            require(c['class'] in classes, 'unknown inventory class')
            require(kind(ps[c['param']]['kind']) == kind(classes[c['class']]['paramKind']), 'inventory constraint kind mismatch')

    def signature(s):
        obj(s, ('params', 'returnType', 'effects', 'typeParams', 'effectParams', 'noFail', 'constraints', 'rkinds', 'admission', 'shape'))
        params(s['typeParams'])
        require(all(isinstance(n, str) and n for n in s['effectParams']))
        require(len(set(s['effectParams'])) == len(s['effectParams']))
        for i in s['noFail']:
            number(i, len(s['effectParams']))
        require(s['noFail'] == sorted(set(s['noFail'])))
        constraints(s['constraints'], s['typeParams'])
        range_signature(s)
        function(s, s['typeParams'], s['effectParams'], s['rkinds'])

    def methods(ms):
        names = []
        for m in ms:
            obj(m, ('name', 'signature'))
            require(isinstance(m['name'], str) and bool(m['name']))
            names.append(m['name'])
            signature(m['signature'])
        require(len(set(names)) == len(names))

    for name, c in classes.items():
        obj(c, ('name', 'module', 'visibility', 'public', 'package', 'paramKind', 'superclasses', 'methods'))
        require(c['name'] == name)
        visibility(c)
        kind(c['paramKind'])
        require(all(n in classes and classes[n]['paramKind'] == c['paramKind'] for n in c['superclasses']))
        methods(c['methods'])
    for i in inv['implementations']:
        obj(i, ('class', 'target', 'typeParams', 'constraints', 'module', 'span', 'methods', 'sourceRegion'))
        require(i['class'] in classes)
        params(i['typeParams'])
        constraints(i['constraints'], i['typeParams'])
        expected = kind(classes[i['class']]['paramKind'])
        if expected:
            require(head(i['target'], i['typeParams']) == expected, 'inventory implementation kind mismatch')
        else:
            ty(i['target'], i['typeParams'], [])
        methods(i['methods'])
    for name, f in inv['functions'].items():
        obj(f, ('name', 'span', 'visibility', 'public', 'package', 'signature'))
        require(f['name'] == name)
        visibility(f)
        signature(f['signature'])
    for r in [*inv['records'].values(), *inv['targets']]:
        visibility(r)
        require(r['type'] in types and types[r['type']]['kind'] in ('record', 'alias'))
        require(r['opaque'] == types[r['type']]['opaque'])
        require(type(r['canConstruct']) is bool and type(r['canInspect']) is bool)
        require(r['module'] == types[r['type']]['module'])
        params(r['typeParams'])
        require(len(r['typeParams']) == types[r['type']]['arity'])
        names = []
        for position, f in enumerate(r['fields']):
            obj(f, ('name', 'span', 'typeSpan', 'type', 'metadata'))
            names.append(f['name'])
            ty(f['type'], r['typeParams'], [], values=position)
        require(len(names) == len(set(names)))
        if 'recordPredicate' in r:
            predicate(r['recordPredicate'], 0)
        if types[r['type']]['kind'] == 'alias':
            require(r['baseRecord'] in inv['records'] and types[r['baseRecord']]['kind'] == 'record',
                    'invalid inventory alias base record')
            alias = r['aliasType']
            ty(alias, r['typeParams'], [])
            require(alias['tag'] == 'refined' and alias['base']['tag'] == 'application'
                    and alias['base']['head'] == {'tag': 'named', 'name': r['baseRecord']},
                    'inventory alias type/base mismatch')
            require(names == [f['name'] for f in inv['records'][r['baseRecord']]['fields']],
                    'inventory alias field mismatch')
            if 'aliasConstraints' in r:
                require(isinstance(r['aliasConstraints'], list))
                constraints(r['aliasConstraints'], r['typeParams'])
        else:
            require(not any(k in r for k in ('baseRecord', 'aliasType', 'aliasConstraints')),
                    'alias metadata on inventory record')
        for f in r.get('customFunctions', {}).values():
            visibility(f)
            signature(f['signature'])
    for d in inv['declarations']:
        visibility(d)
        require(d['kind'] in ('function', 'implementationFunction', 'constant', 'data', 'builtinType', 'alias',
                              'externalType', 'record', 'field', 'constructor', 'trait', 'method', 'effect',
                              'operation', 'module', 'namespace', 'typeParameter', 'effectParameter', 'local',
                              'stringBuilder', 'listBuilder', 'bytesBuilder'), 'unknown inventory declaration kind')


class Imports:
    """Resolve/reuse imports by identity and reserve aliases within one source."""
    def __init__(self, existing, occupied, modules):
        self.existing = dict(existing)
        self.occupied = set(occupied) | set(self.existing)
        self.pending = []
        self.modules = {m['name']: m['importPath'] for m in modules}

    def require(self, module, preferred):
        for alias, resolved in self.existing.items():
            if resolved == module:
                return alias
        if module not in self.modules:
            invalid('required module is absent from declaration inventory: ' + module +
                    '; import it before collecting declarations')
        if preferred in self.occupied:
            invalid('import alias collision: ' + preferred)
        self.occupied.add(preferred)
        self.existing[preferred] = module
        # エフェクトを宣言する Random は、同じ名前でも as を付けられない。
        suffix = '' if module == 'Benitoite.IO.Random' else f' as {preferred}'
        self.pending.append(f'import {self.modules[module]}{suffix}\n')
        return preferred


@dataclass(frozen=True)
class Generated:
    """Unformatted ordinary functions and their declared top-level names."""
    body: str
    names: tuple[str, ...]


def string_literal(value):
    """Encode configuration keys as language literals, including literal interpolation markers."""
    escaped = {'"': '\\"', '\\': '\\\\', '$': '\\$', '\n': '\\n', '\r': '\\r', '\t': '\\t'}
    forbidden = {0x61c, 0x200e, 0x200f, 0xfeff, *range(0x202a, 0x202f), *range(0x2066, 0x206a)}
    return '"' + ''.join(escaped.get(c, '\\u{' + format(ord(c), 'x') + '}'
                                   if ord(c) < 32 or ord(c) == 127 or ord(c) in forbidden else c)
                         for c in value) + '"'


class Template:
    """Shared resolved types and custom signatures; no second type resolver."""
    def __init__(self, target, inventory, imports):
        self.target, self.inventory, self.imports = target, inventory, imports

    def fail(self, field, message):
        span = field['typeSpan']
        invalid(f"{location(self.target)} field {field['name']} "
                f"[{span['start']},{span['end']}): {message}")

    def reference(self, name):
        owner, local = name.rsplit('.', 1)
        if owner == self.target['module']:
            return local
        alias = self.imports.require(owner, owner.rsplit('.', 1)[-1])
        return alias + '.' + local

    def resolved(self, ty):
        return resolved_type(ty)

    def custom(self, field, operation, input_type, output_type):
        name = self.target['config'].get('fields', {}).get(field['name'], {}).get(operation)
        if not name:
            return None
        function = self.target['customFunctions'][name]
        signature = function['signature']
        params = signature['params']
        expected_params = [] if input_type is None else [input_type]
        if signature['rkinds']:
            self.fail(field, f'custom {operation} must be pure and monomorphic: '
                      'range-polymorphic signatures are unsupported (' + function['name'] + ')')
        actual_params = [self.resolved(p['type']) for p in params]
        if (actual_params != expected_params or self.resolved(signature['returnType']) != output_type
                or signature['typeParams'] or signature['effectParams'] or signature['constraints']
                or any(signature['effects'].values())):
            self.fail(field, f'custom {operation} must be pure and monomorphic: '
                      f'({", ".join(expected_params)}) -> {output_type}')
        return self.reference(function['name'])

    def type_name(self, ty):
        ty = ty.get('_tree', ty)
        if ty['tag'] == 'function':
            names = []
            for n in ty['effects']['names']:
                if n['ix'] != {'fixed': 'top'}:
                    invalid('unsupported generated range annotation: ' + range_suffix(n['ix']))
                if n['tag'] == 'named':
                    names.append(self.reference(n['name']))
                elif n['name'] == 'State':
                    names.append('State')
                else:
                    module, local = ('Benitoite.' + n['name']).rsplit('.', 1)
                    names.append(self.imports.require(module, module.rsplit('.', 1)[-1]) + '.' + local)
            if ty['effects']['vars']:
                invalid('polymorphic generated field annotation')
            if ty['effects']['failures']:
                failure = self.imports.require('Benitoite.Failure', 'Failure')
                names.extend(failure + '.Fail[' + self.type_name(t) + ']' for t in ty['effects']['failures'])
            return ('function(' + ', '.join(p['name'] + ': ' + self.type_name(p['type']) for p in ty['params'])
                    + ') -> ' + self.type_name(ty['returnType']) + (' uses ' + ', '.join(names) if names else ''))
        if ty['tag'] == 'parameter':
            return self.target['typeParams'][ty['index']]['name']
        if ty['tag'] != 'application' or ty['head']['tag'] != 'named':
            invalid('unsupported generated type annotation')
        name = ty['head']['name']
        local = resolved_type({**ty, 'arguments': []})
        if self.inventory['types'][name]['kind'] == 'builtin' or name in ('Benitoite.Option.Option', 'Benitoite.Result.Result', 'Benitoite.Pair.Pair'):
            local = name.rsplit('.', 1)[-1]
        elif '.' in local:
            local = self.reference(name)
        args = ty['arguments']
        if ty['ix'] != {'fixed': 'top'}:
            invalid('unsupported generated range annotation: ' + range_suffix(ty['ix']))
        return local + ('[' + ', '.join(self.type_name(t) for t in args) + ']' if args else '')

    def dependency(self, ty, feature, field):
        dependency = next((t for t in self.inventory['targets'] if t['type'] == ty['name']), None)
        if dependency is None or feature not in dependency['config']:
            label = 'JSON' if feature == 'json' else 'Property'
            self.fail(field, f'record dependency requires a {label} target: ' + ty['name'])
        if dependency['module'] != self.target['module'] and not dependency['public']:
            self.fail(field, 'record dependency is not public: ' + ty['name'])
        return dependency


def generate(target, inventory, imports):
    reject_refined_target(target, inventory)
    if (target['opaque'] and any(k in target['config'] for k in ('json', 'property'))
            or not target['canConstruct'] or not target['canInspect']):
        invalid(location(target) + ': derive.opaque_target: opaque type requires handwritten checked construction')
    outputs = [generate_trait(target, inventory, imports, feature)
               for feature in ('show', 'order') if target['config'].get(feature)]
    target = {**target, 'fields': [{**f, 'type': template_type(f['type'], inventory)} for f in target['fields']]}
    if 'json' in target['config']:
        outputs.append(generate_json(target, inventory, imports))
    if 'property' in target['config']:
        outputs.append(generate_property(target, inventory, imports))
    if not outputs:
        invalid(location(target) + ': no generation requested')
    return Generated('\n'.join(o.body for o in outputs), tuple(n for o in outputs for n in o.names))


def generate_trait(target, inventory, imports, feature):
    """宣言順の通常のimplementを出力し、値の表示と比較は欄の辞書へ委ねる。"""
    graph = inventory.get('_typeGraph') or TypeGraph(inventory, invalid)
    graph.validate(target, feature)
    trait = imports.require('Benitoite.Trait', 'Trait')
    name = Template(target, inventory, imports).type_name({
        'tag': 'application', 'head': {'tag': 'named', 'name': target['type']},
        'arguments': [{'tag': 'parameter', 'index': i} for i in range(len(target['typeParams']))],
        'ix': {'fixed': 'top'}})
    requirements = inventory['_traitDependencies'].requirements[(target['type'], 'Benitoite.Trait.' + feature.title())]
    params = []
    for i, p in enumerate(target['typeParams']):
        constraints = ([p['builtin']] if p['builtin'] else []) + [
            Template(target, inventory, imports).reference(c) for j, c in sorted(requirements) if j == i]
        params.append(p['name'] + (': ' + ' & '.join(constraints) if constraints else ''))
    generic = '[' + ', '.join(params) + ']' if params else ''
    constructor = target['name']
    if feature == 'show':
        parts = [string_literal(constructor + '(')]
        for index, field in enumerate(target['fields']):
            parts += [string_literal((', ' if index else '') + field['name'] + ': '),
                      f'{trait}.Show.show({constructor}.{field["name"]}(x))']
        parts.append(string_literal(')'))
        body = (f'implement{generic} {trait}.Show[{name}]\n  function show(x: {name}) -> String\n'
                + '    return ' + ' + '.join(parts) + '\n  end function\nend implement\n')
    else:
        lines = [f'implement{generic} {trait}.Order[{name}]\n',
                 f'  function compare(x: {name}, y: {name}) -> {trait}.Ordering\n']
        # 前の欄がEqualのときだけ次を評価し、深いmatchの入れ子を作らない。
        for index, field in enumerate(target['fields']):
            lines += [f'    bind deriveOrder{index} <- {trait}.Order.compare('
                      f'x: {constructor}.{field["name"]}(x), y: {constructor}.{field["name"]}(y))\n',
                      f'    match deriveOrder{index} with\n',
                      f'      case {trait}.Ordering.Equal -> ()\n',
                      '      case other -> return other\n', '    end match\n']
        lines += [f'    return {trait}.Ordering.Equal\n', '  end function\nend implement\n']
        body = ''.join(lines)
    return Generated(body, ())


class TraitDependencies:
    """解決済みの実装の頭と直接の型引数を照合する。型名・型構文は解決しない。"""
    def __init__(self, inventory, replaceable):
        self.inventory = inventory
        self.targets = {t['type']: t for t in inventory['targets']}
        self.implementations = [i for i in inventory['implementations']
                                if (i['span']['path'], i['sourceRegion'], i['class'], self.head(i['target']))
                                not in replaceable]

    @staticmethod
    def head(ty):
        if ty['tag'] == 'application' and ty['head']['tag'] == 'named':
            return ty['head']['name']
        return None

    def infer(self):
        # 生成予定の頭を先に登録し、欄を再展開せず署名の要求を固定点まで
        # 伝播する。再帰するimplementも通常の辞書解決へ渡す（設計書03-08）。
        self.requirements = {(t['type'], 'Benitoite.Trait.' + f.title()): set()
                             for t in self.targets.values() for f in ('show', 'order')
                             if t['config'].get(f)}
        changed = True
        while changed:
            changed = False
            for target in self.targets.values():
                for feature in ('show', 'order'):
                    key = (target['type'], 'Benitoite.Trait.' + feature.title())
                    if key not in self.requirements:
                        continue
                    required, _ = self.resolve_fields(target, key[1])
                    if required != self.requirements[key]:
                        self.requirements[key] = required
                        changed = True

    def resolve_fields(self, target, class_name):
        dependencies, required, active, resolved = {}, set(), set(), set()

        def resolve(cls, ty, field):
            if ty['tag'] == 'parameter':
                required.add((ty['index'], cls))
                return
            key = (cls, digest(semantic_type(ty)))
            if key in resolved:
                return
            if key in active:
                Template(target, self.inventory, None).fail(field,
                    'derive.missing_implementation: cyclic dictionary dependency does not close')
            active.add(key)
            name = self.head(ty)
            generated = self.targets.get(name)
            if (name, cls) in self.requirements:
                identity = {'class': cls, 'target': semantic_type(ty),
                            'module': generated['module'], 'sourceRegion': generated['region'],
                            'template': cls.rsplit('.', 1)[-1].lower(), 'revision': '2',
                            'constraints': [dict(param=i, **{'class': c})
                                            for i, c in sorted(self.requirements[(name, cls)])]}
                dependencies[digest(identity)] = identity
                for i, constraint in sorted(self.requirements[(name, cls)]):
                    resolve(constraint, ty['arguments'][i], field)
            else:
                impl = next((i for i in self.implementations
                             if i['class'] == cls and self.head(i['target']) == name and name), None)
                if impl is None:
                    Template(target, self.inventory, None).fail(field,
                        f'derive.missing_implementation: {cls}[{resolved_type(ty)}]')
                identity = {'class': impl['class'], 'target': semantic_type(impl['target']),
                            'module': impl['module'],
                            'typeParams': [dict(kind=p['kind'], builtin=p['builtin']) for p in impl['typeParams']],
                            'constraints': impl['constraints'],
                            'methods': [dict(name=m['name'], signature=semantic_signature(m['signature']))
                                        for m in impl['methods']]}
                dependencies[digest(identity)] = identity
                arguments = {p['index']: value for p, value in zip(impl['target']['arguments'], ty['arguments'])
                             if p['tag'] == 'parameter'}
                for constraint in impl['constraints']:
                    resolve(constraint['class'], arguments[constraint['param']], field)
            active.remove(key)
            resolved.add(key)

        for field in target['fields']:
            resolve(class_name, field['type'], field)
        return required, dependencies

    def selected(self, target):
        dependencies = {}
        for feature in ('show', 'order'):
            if not target['config'].get(feature):
                continue
            class_name = 'Benitoite.Trait.' + feature.title()
            for impl in self.implementations:
                if impl['class'] == class_name and self.head(impl['target']) == target['type']:
                    invalid(location(target) + ': derive.overlapping_implementation: '
                            + class_name + ' at ' + json.dumps(impl['span'], sort_keys=True))
            _, selected = self.resolve_fields(target, class_name)
            dependencies.update(selected)
        return [dependencies[k] for k in sorted(dependencies)]


def ordered_targets(inventory):
    """設定順を安定した同順位として、依存レコードを先に生成する。"""
    targets = {t['type']: t for t in inventory['targets']}
    result, visited = [], set()

    def visit(target):
        if target['type'] in visited:
            return
        visited.add(target['type'])
        for name in record_dependencies(target, inventory):
            if name in targets:
                visit(targets[name])
        result.append(target)

    for target in inventory['targets']:
        visit(target)
    return result


def generate_json(target, inventory, imports):
    """Generate ordinary Result-based JSON conversions from resolved types."""
    if ('aliasType' in target or 'recordPredicate' in target
            or any(f['type']['_tree']['tag'] == 'refined' for f in target['fields'])):
        return generate_refined_json(target, inventory, imports)
    adapters, encoder, decoder, adapter_names = json_conversion_parts(target, inventory, imports)
    return Generated(adapters + encoder + decoder,
                     (target['config']['json']['encode'], target['config']['json']['decode'], *adapter_names))


def json_conversion_parts(target, inventory, imports, encoder=None):
    """Raw の decode と検査済みの encode に、同じ通常の欄変換を使う。"""
    codec = imports.require('Benitoite.Json.Codec', 'Codec')
    js = imports.require('Benitoite.Json', 'Json')
    template = Template(target, inventory, imports)
    fail, reference = template.fail, template.reference
    resolved, custom, type_name = template.resolved, template.custom, template.type_name
    result_type = lambda value: f'Result[{value}, {codec}.ConversionError]'

    def converter(ty, operation, field):
        tag = ty['tag']
        if tag == 'builtin':
            return f"{codec}.{operation}{ty['name']}"
        if tag in ('list', 'map', 'option'):
            child = ty['value'] if tag == 'map' else ty['element']
            if tag == 'option' and child['tag'] == 'option':
                fail(field, 'nested Option loses None/Some(None); specify custom encode/decode')
            child_fn = converter(child, operation, field)
            container = {'list': 'List', 'map': 'Map', 'option': 'Option'}[tag]
            return f'{codec}.{operation}{container}(value: _, {operation}: {child_fn})'
        if tag == 'record' and not ty.get('arguments'):
            dependency = template.dependency(ty, 'json', field)
            return reference(dependency['module'] + '.' + dependency['config']['json'][operation])
        fail(field, 'unsupported JSON field type: ' + ty['resolved'] + '; specify custom encode/decode')

    prefix = 'public ' if target['public'] else ''
    name = target['name']
    encode_name = target['config']['json']['encode']
    decode_name = target['config']['json']['decode']
    encode_prefix, encode_type, encode_owner, encode_name = encoder or (prefix, name, name, encode_name)
    keys = target['config']['json'].get('keys', {})
    encodes, decodes, members, fields, adapters, adapter_names = [], [], [], [], [], []
    for index, field in enumerate(target['fields']):
        key = keys.get(field['name'], field['name'])
        literal = string_literal(key)
        ty = resolved(field['type'])
        error_type = 'Benitoite.Json.Codec.ConversionError'
        json_type = 'Benitoite.Json.Value'
        enc = custom(field, 'encode', ty, f'Benitoite.Result.Result[{json_type}, {error_type}]')
        dec = custom(field, 'decode', json_type, f'Benitoite.Result.Result[{ty}, {error_type}]')
        missing = custom(field, 'decodeMissing', None, f'Benitoite.Result.Result[{ty}, {error_type}]')
        if enc is None:
            enc = converter(field['type'], 'encode', field)
            dec = converter(field['type'], 'decode', field)
            if field['type']['tag'] == 'option':
                missing = 'lambda() return Result.Ok(Option.None) end lambda'
        if dec is not None and target['config'].get('fields', {}).get(field['name'], {}).get('decode'):
            configured = target['config']['fields'][field['name']]['decode']
            if target['customFunctions'][configured]['signature']['params'][0]['name'] != 'value':
                adapter = f'derive_{decode_name}_{index}'
                adapters.append(f'function {adapter}(value: {js}.Value) -> {result_type(type_name(field["type"]))}\n'
                                f'  return {dec}(value)\nend function\n\n')
                adapter_names.append(adapter)
                dec = adapter
        missing = missing or f'{codec}.missing'
        # All local names are generated, independent of user field spellings.
        local = f'deriveField{index}'
        encodes.append(f'  bind {local} <- try Result.mapError(r: ({enc})({encode_owner}.{field["name"]}(value)), '
                       f'f: lambda(error) return {codec}.prepend(part: {codec}.PathPart.Field({literal}), error: error) end lambda)\n')
        decodes.append(f'  bind {local} <- try {codec}.decodeField(members: deriveMembers, key: {literal}, decode: {dec}, decodeMissing: {missing})\n')
        members.append(f'Pair({literal}, {local})')
        fields.append(f'{field["name"]}: {local}')
    encode_body = (f'/// Encodes {encode_type} in declaration order, returning the first relative conversion failure.\n'
            f'{encode_prefix}function {encode_name}(value: {encode_type}) -> {result_type(js + ".Value")}\n'
            + ''.join(encodes)
            + f'  return Result.Ok({js}.Value.Object(Map.fromList([{", ".join(members)}])))\nend function\n\n')
    decode_body = (f'/// Decodes {name} in declaration order, then rejects the first extra key.\n'
            + f'{prefix}function {decode_name}(value: {js}.Value) -> {result_type(name)}\n'
            + f'  bind deriveMembers <- try {codec}.decodeObject(value)\n'
            + ''.join(decodes)
            + f'  bind _ <- try {codec}.rejectExtra(members: deriveMembers, keys: ['
            + ', '.join(string_literal(keys.get(f['name'], f['name'])) for f in target['fields'])
            + '])\n'
            + f'  return Result.Ok({name}({", ".join(fields)}))\nend function\n')
    return ''.join(adapters), encode_body, decode_body, tuple(adapter_names)


def unrefined(ty):
    """外側だけを Raw に移し、容器の内側の義務は消さない。"""
    while ty['tag'] == 'refined':
        ty = ty['base']
    return ty


class JsonRefinements(Template):
    """在庫の述語を通常の篩の構文へ写す。未対応の項は明示に断る。"""
    def unsupported(self, detail):
        invalid(location(self.target) + ': derive.unsupported_refinement: ' + detail)

    def term(self, term, binder, preceding):
        tag = term['tag']
        if tag == 'self':
            return binder
        if tag == 'argument':
            if term['index'] >= len(preceding):
                self.unsupported('unavailable preceding field')
            # 番号は外向きの de Bruijn の距離から 1 を引いたもので、0 が直前の欄である
            # （derive_inventory の README の項の図式）。
            return preceding[len(preceding) - 1 - term['index']]
        if tag == 'integer':
            return term['value']
        if tag == 'boolean':
            return 'true' if term['value'] else 'false'
        if tag == 'string':
            return string_literal(term['value'])
        if tag == 'unit':
            return '()'
        if tag == 'field':
            record = self.inventory['records'].get(term['record'])
            if (record is None or term['constructor'] != term['record']
                    or term['index'] >= len(record['fields'])):
                self.unsupported('unavailable record projection')
            owner = self.reference(term['record'])
            field = record['fields'][term['index']]['name']
            return f'{owner}.{field}({self.term(term["of"], binder, preceding)})'
        if tag == 'measure':
            names = {'listLength': 'Benitoite.List.List.length',
                     'mapSize': 'Benitoite.Map.Map.size', 'setSize': 'Benitoite.Set.Set.size',
                     'stringCharacters': 'Benitoite.String.String.characterCount',
                     'stringBytes': 'Benitoite.String.String.byteLength',
                     'bytesLength': 'Benitoite.Bytes.Bytes.length',
                     'characterCode': 'Benitoite.Character.Character.toInteger'}
            # 組込み型の名前はモジュール名と重なるため、関数はモジュールから参照する。
            module, _, function = names[term['measure']].rsplit('.', 2)
            alias = self.imports.require(module, module.rsplit('.', 1)[-1])
            return f'{alias}.{function}({self.term(term["of"], binder, preceding)})'
        if tag == 'add':
            return f'({self.term(term["left"], binder, preceding)} + {self.term(term["right"], binder, preceding)})'
        if tag == 'neg':
            return f'(-{self.term(term["value"], binder, preceding)})'
        if tag == 'scale':
            return f'({term["coefficient"]} * {self.term(term["value"], binder, preceding)})'
        self.unsupported('term ' + tag)

    def predicate(self, pred, binder, preceding=()):
        tag = pred['tag']
        if tag in ('true', 'false'):
            return tag
        if tag in ('and', 'or'):
            return f'({self.predicate(pred["left"], binder, preceding)} {tag} {self.predicate(pred["right"], binder, preceding)})'
        if tag == 'not':
            return f'(not {self.predicate(pred["value"], binder, preceding)})'
        if tag in ('eq', 'le', 'lt', 'compare'):
            op = pred['op'] if tag == 'compare' else tag
            symbol = {'eq': '=', 'ne': '<>', 'lt': '<', 'le': '<=', 'gt': '>', 'ge': '>='}[op]
            return f'({self.term(pred["left"], binder, preceding)} {symbol} {self.term(pred["right"], binder, preceding)})'
        self.unsupported('predicate ' + tag)

    def annotation(self, ty, preceding=(), parameters=(), avoid=()):
        if ty['tag'] == 'refined':
            # 束縛名が、その位置で見える関数の引数（`parameters`）と同じときだけ、`Self` を付けて
            # 改名する（E0341）。改名した名前は、述語が読む欄の局所（`avoid`）も捕えない。
            binder = ty['binder']
            if binder in parameters:
                while binder in parameters or binder in avoid:
                    binder += 'Self'
            return ('refinement(' + binder + ': ' + self.annotation(ty['base'], preceding, parameters, avoid)
                    + ') where ' + self.predicate(ty['predicate'], binder, preceding))
        return self.type_name(ty)

    def validate(self):
        # 描けるかだけを確かめるので、前の欄は名前で数える（依存先の record は設定を持たない）。
        preceding = []
        for field in self.target['fields']:
            ty = field['type']
            trees = [unrefined(ty)]
            while trees:
                child = trees.pop()
                if child['tag'] == 'refined':
                    self.unsupported('refinement inside a field container or function')
                if child['tag'] == 'application':
                    trees.extend(child['arguments'])
                elif child['tag'] == 'function':
                    trees.extend([*(p['type'] for p in child['params']), child['returnType'],
                                  *child['effects']['failures']])
            if ty['tag'] == 'refined':
                self.annotation(ty, preceding)
            preceding.append(field['name'])
        if 'recordPredicate' in self.target:
            self.predicate(self.target['recordPredicate'], 'deriveWhole')
        if 'aliasType' in self.target:
            self.annotation(self.target['aliasType'])
            if self.target.get('aliasConstraints'):
                self.unsupported('alias constraints')


class DecodeNames:
    """篩の欄を持つ decode の本体で、生成器が束縛する小文字の名前を選ぶ（設計書03-08）。
    欄の局所は常に欄の名前なので、依存する欄の `expected` には欄の名前がそのまま出る。
    生成器の側の名前（引数の退避、Raw の値、`match` のパターン変数、検査の束縛）は、全ての欄の
    名前、引数 `value`、既に選んだ生成器の名前とぶつかるときに、ぶつからなくなるまで `Self` を
    後ろに付ける。パターン変数が見えている局所と同じ名前だと暗黙の隠しとして断られ（E0338）、
    `bind` も見えている局所を隠せない（設計書 01-03「Shadowing」）。"""

    def __init__(self, target):
        self.fields = [f['name'] for f in target['fields']]
        self.taken = {*self.fields, 'value'}

    def choose(self, name):
        while name in self.taken:
            name += 'Self'
        self.taken.add(name)
        return name


def decode_error_helper(decode, target, imports, generated):
    """欄の失敗を返す補助の関数の名前。欄の局所に隠されると本体の中の呼び出しが局所を指すので、
    欄の名前、同じソースファイルの宣言、この対象が生成する別の宣言の名前とぶつかるときに `Self` を付ける。"""
    name = f'derive_{decode}_error'
    avoid = {*(f['name'] for f in target['fields']), *imports.occupied, *generated}
    while name in avoid:
        name += 'Self'
    return name


def generate_refined_json(target, inventory, imports):
    """通常の decode が成功してから、欄と全体の順に検査する（設計書03-08）。"""
    template = JsonRefinements(target, inventory, imports)
    codec = imports.require('Benitoite.Json.Codec', 'Codec')
    js = imports.require('Benitoite.Json', 'Json')
    refinement = imports.require('Benitoite.Refinement', 'Refinement')
    name = target['name']
    encode, decode = (target['config']['json'][op] for op in ('encode', 'decode'))
    raw_name, raw_decode = f'Derive_{decode}_Raw', f'derive_{decode}_raw'
    base_name = template.reference(target.get('baseRecord', target['type']))
    raw_fields = [{**f, 'type': template_type(unrefined(f['type']['_tree']), inventory)}
                  for f in target['fields']]
    raw_target = {k: v for k, v in target.items() if k not in ('aliasType', 'recordPredicate')}
    raw_target.update(name=raw_name, public=False, fields=raw_fields,
                      config={**target['config'], 'json': {**target['config']['json'],
                              'encode': f'derive_{encode}_raw', 'decode': raw_decode}})
    adapters, encode_body, decode_body, adapter_names = json_conversion_parts(
        raw_target, inventory, imports,
        encoder=('public ' if target['public'] else '', name, base_name, encode))
    error_name = decode_error_helper(decode, target, imports,
                                     (encode, decode, raw_name, raw_decode, *adapter_names))
    names = DecodeNames(target)
    # 欄 `value` は公開の引数と同じ名前なので、引数を生成器の側の名前に退避し、欄の束縛だけが
    # `shadow` で引数を隠す。退避した後は、元の JSON を読む所は全て退避した名前を読む。
    shadows_parameter = 'value' in names.fields
    source = names.choose('deriveInput') if shadows_parameter else 'value'
    raw_local, raw_value_name, error_local, original = (
        names.choose(n) for n in ('deriveRaw', 'raw', 'error', 'original'))
    result = f'Result[{name}, {codec}.ConversionError]'
    lines = [f'record {raw_name}\n']
    lines.extend(f'  {f["name"]}: {template.type_name(f["type"])}\n' for f in raw_fields)
    lines += ['end record\n\n', adapters, encode_body, decode_body,
              f'\nfunction {error_name}(error: {codec}.ConversionError) -> {result}\n',
              '  return Result.Error(error)\nend function\n\n',
              f'{"public " if target["public"] else ""}function {decode}(value: {js}.Value) -> {result}\n']
    if shadows_parameter:
        lines.append(f'  bind {source} <- value\n')
    lines += [f'  bind {raw_local} <- {raw_decode}({source})\n', f'  return match {raw_local} with\n',
              f'    case Result.Error({error_local}) -> {error_name}({error_local})\n',
              f'    case Result.Ok({raw_value_name}) ->\n']
    indent, closing, preceding = '      ', [], []

    def check(value, annotation, local, result_name, checked, path, found, keyword='bind'):
        nonlocal indent
        lines.extend([f'{indent}bind {result_name}: Result[{annotation}, {refinement}.CheckError] <- {refinement}.check(value: {value})\n',
                      f'{indent}match {result_name} with\n',
                      f'{indent}  case Result.Error({error_local}) -> {error_name}({codec}.ConversionError(path: {path}, expected: {refinement}.CheckError.expected({error_local}), found: {found}, reason: "refinement not satisfied"))\n',
                      f'{indent}  case Result.Ok({checked}) ->\n'])
        closing.append(indent + 'end match\n')
        indent += '    '
        lines.append(f'{indent}{keyword} {local}: {annotation} <- {checked}\n')

    keys = target['config']['json'].get('keys', {})
    visible_parameters = ('value',)
    for field in target['fields']:
        local, ty = field['name'], field['type']['_tree']
        keyword = 'shadow' if local == 'value' else 'bind'
        raw_value = f'{raw_name}.{field["name"]}({raw_value_name})'
        if ty['tag'] == 'refined':
            # 通常decode済みでも、found は元のJSONの種類を報告する。
            # Rawの再encodeは利用者のcustom変換を再実行するため使わない。
            key = string_literal(keys.get(field['name'], field['name']))
            found = (f'(match {js}.get(value: {source}, k: {key}) with\n'
                     f'case Option.Some({original}) -> {codec}.kind({original})\n'
                     'case Option.None -> "missing"\nend match)')
            # 束縛名は、引数 `value` がまだ見える所でその名前と同じなら改名する（E0341）。
            # `shadow value` の注釈は、左の名前が入る前に読むので、引数がまだ見える。
            annotation = template.annotation(ty, preceding, visible_parameters, names.fields)
            check(raw_value, annotation, local, names.choose(local + 'Result'),
                  names.choose(local + 'Checked'), f'[{codec}.PathPart.Field({key})]', found, keyword)
        else:
            lines.append(f'{indent}{keyword} {local}: {template.type_name(ty)} <- {raw_value}\n')
        if local == 'value':
            visible_parameters = ()
        preceding.append(local)
    fields = ', '.join(f'{f["name"]}: {local}' for f, local in zip(target['fields'], preceding))
    value = names.choose('deriveRecord')
    lines.append(f'{indent}bind {value} <- {base_name}({fields})\n')
    if 'recordPredicate' in target:
        whole = names.choose('deriveWhole')
        checked = names.choose('deriveRecordChecked')
        annotation = 'refinement(' + whole + ': ' + base_name + ') where ' + template.predicate(target['recordPredicate'], whole)
        check(value, annotation, checked, names.choose(checked + 'Result'), names.choose(checked + 'Checked'),
              '[]', f'{codec}.kind({source})')
        value = checked
    if 'aliasType' in target:
        alias = names.choose('deriveAlias')
        check(value, name, alias, names.choose(alias + 'Result'), names.choose(alias + 'Checked'),
              '[]', f'{codec}.kind({source})')
        value = alias
    lines += [f'{indent}Result.Ok({value})\n', *reversed(closing), '  end match\nend function\n']
    return Generated(''.join(lines), (encode, decode, raw_name, raw_decode, error_name, *adapter_names))


def generate_property(target, inventory, imports):
    """Thread random state and defer each field shrinker in declaration order."""
    prop = imports.require('Benitoite.Test.Property', 'Property')
    random = imports.require('Benitoite.IO.Random', 'Random')
    class PropertyTemplate(JsonRefinements):
        def type_name(self, ty):
            ty = ty.get('_tree', ty)
            if ty['tag'] != 'refined':
                return super().type_name(ty)
            binder, predicates = ty['binder'], []
            while ty['tag'] == 'refined':
                predicates.append(self.predicate(ty['predicate'], binder))
                ty = ty['base']
            return 'refinement(' + binder + ': ' + super().type_name(ty) + ') where ' + ' and '.join(predicates)

        def checked_value(self, value, ty):
            ty = ty.get('_tree', ty)
            return engine.checked(value, ty) if ty['tag'] == 'refined' else value

        def record_update(self, original, field, value):
            if not any(f['type']['_tree']['tag'] == 'refined' for f in target['fields']):
                return f'{target["name"]}(..{original}, {field["name"]}: {value})'
            bindings, values = [], []
            for i, other in enumerate(target['fields']):
                local = f'deriveUpdated{i}'
                expression = value if other['name'] == field['name'] else f'{target["name"]}.{other["name"]}({original})'
                expression = self.checked_value(expression, other['type'])
                bindings.append(f' bind {local}: {self.type_name(other["type"])} <- {expression}\n')
                values.append(f'{other["name"]}: {local}')
            return 'block\n' + ''.join(bindings) + f' {target["name"]}({", ".join(values)})\nend block'

    template = PropertyTemplate(target, inventory, imports)
    graph = inventory.get('_typeGraph') or TypeGraph(inventory, invalid)
    used = sorted(graph.used[target['type']])
    parameters = target['typeParams']
    recursive = graph.scc[target['type']] in graph.recursive
    extended = bool(parameters) or any(graph.scc[n] in graph.recursive or inventory['records'][n]['typeParams']
                                      for n in graph.reachable(target['type']))
    refined = any(f['type']['tag'] == 'refined' for n in graph.reachable(target['type'])
                  for f in inventory['records'][n]['fields'])
    extended = extended or refined
    generic = ('[' + ', '.join(p['name'] + (': ' + p['builtin'] if p['builtin'] else '') for p in parameters) + ']') if parameters else ''
    # 縮小は既存の標準容器を遅延合成し、そのequality要求を署名へ伝える。
    # 生成器の署名には縮小器だけの制約を加えない（設計書03-08）。
    shrink_generic = ('[' + ', '.join(p['name'] + (': ' + (p['builtin'] or 'equality') if p['builtin'] or i in graph.shrink_equality[target['type']] else '') for i, p in enumerate(parameters)) + ']') if parameters else ''
    value_type = target['name'] + ('[' + ', '.join(p['name'] for p in parameters) + ']' if parameters else '')
    shrink_params = ', '.join(f'{parameter_name(i)}: {prop}.Shrinker[{parameters[i]["name"]}]' for i in used)
    shrink_args = ', '.join(f'{parameter_name(i)}: {parameter_name(i)}' for i in used)
    from property_gen import Generator
    engine = Generator(target, inventory, imports, template, graph, Generated)
    refinement_adapters, refinement_names = [], []

    def component(ty, operation, field):
        raw = ty.get('_tree', ty)
        if raw['tag'] == 'refined':
            if operation == 'gen':
                return engine.factory(raw, field)
            base = unrefined(raw)
            from property_shrink import refined_shrinker
            narrow = f'derive_{target["config"]["property"]["shrinker"]}_narrow{len(refinement_names)}'
            factory = component(template_type(base, inventory), operation, field)
            shrinker, body, names = refined_shrinker(
                prop, template, base, raw, factory, shrink_generic, narrow)
            refinement_names.extend(names)
            refinement_adapters.append(body)
            return shrinker
        tag = ty['tag']
        if tag == 'parameter':
            return parameter_name(ty['index'])
        if tag == 'builtin':
            name = ty['name']
            if operation == 'gen':
                if name == 'Integer':
                    # 固定した正順の両端なので Error へは進まない。
                    # ゼロ引数の公開 API に try や Fail を要求しない。
                    return f'Result.unwrapOr(r: {prop}.integer(low: -9223372036854775808, high: 9223372036854775807), fallback: {prop}.constant(0))'
                return f'{prop}.{name.lower()}()'
            return f'{prop}.shrink{name}()'
        if tag in ('list', 'map', 'option'):
            child = ty['value'] if tag == 'map' else ty['element']
            value = component(child, operation, field)
            container = {'list': 'List', 'map': 'StringMap', 'option': 'Option'}[tag]
            function = container[0].lower() + container[1:] if operation == 'gen' else 'shrink' + container
            param = 'value' if tag == 'map' else 'element'
            return f'{prop}.{function}({param}: {value})'
        if tag == 'record':
            dependency = template.dependency(ty, 'property', field)
            key = 'generator' if operation == 'gen' else 'shrinker'
            arguments = ty.get('arguments', [])
            values = ', '.join(f'{parameter_name(i)}: ' + component(template_type(arguments[i], inventory), operation, field) for i in sorted(graph.used[ty['name']]))
            factory = template.reference(dependency['module'] + '.' + dependency['config']['property'][key]) + '(' + values + ')'
            if arguments:
                kind = 'Gen' if operation == 'gen' else 'Shrinker'
                return f'block bind deriveFactory: {prop}.{kind}[{template.type_name(ty)}] <- {factory}\n deriveFactory end block'
            return factory
        template.fail(field, 'unsupported Property field type: ' + ty['resolved'] + '; specify custom gen/shrink')

    name = value_type
    constructor = target['name']
    prefix = 'public ' if target['public'] else ''
    gen_name = target['config']['property']['generator']
    shrink_name = target['config']['property']['shrinker']
    generators, draws, fields, adapters = [], [], [], []
    adapter_names = []
    state = 'generator'
    for index, field in enumerate(target['fields']):
        ty = template.resolved(field['type'])
        gen = template.custom(field, 'gen', None, f'Benitoite.Test.Property.Gen[{ty}]')
        shrink = template.custom(field, 'shrink', None, f'Benitoite.Test.Property.Shrinker[{ty}]')
        gen = gen + '()' if gen else component(field['type'], 'gen', field)
        shrink = shrink + '()' if shrink else component(field['type'], 'shrink', field)
        generators.append(f'  bind deriveRun{index} <- {prop}.Gen.run({gen})\n')
        pair = f'derivePair{index}'
        draws.append(f'    bind {pair} <- deriveRun{index}(generator: {state}, size: size)\n')
        state = f'Pair.second({pair})'
        fields.append(f'{field["name"]}: Pair.first({pair})')
        adapter = f'derive_{shrink_name}_{index}'
        adapter_names.append(adapter)
        adapters.append(f'function {adapter}{generic}(original: {name}, value: {template.type_name(field["type"])}) -> {name}\n'
                        f'  return {template.record_update("original", field, "value")}\nend function\n\n')
        step = f'derive_{shrink_name}_steps_{index}'
        adapter_names.append(step)
        following = (f'derive_{shrink_name}_steps_{index + 1}(' + (shrink_args + ', value: value' if shrink_args else 'value') + ')'
                     if index + 1 < len(target['fields']) else f'{prop}.ShrinkStep.Done')
        adapters.append(f'function {step}{shrink_generic}(' + ', '.join(v for v in (shrink_params, f'value: {name}') if v) + f') -> {prop}.ShrinkStep[{name}]\n'
                        f'  return {prop}.ShrinkStep.Skip(lambda()\n'
                        f'    bind candidates <- {prop}.Shrinker.candidates({shrink})\n'
                        f'    return {prop}.appendSteps(left: {prop}.mapSteps(steps: candidates({template.checked_value(constructor + "." + field["name"] + "(value)", field["type"])}), '
                        f'f: {adapter}(original: value, value: _)), right: lambda() return {following} end lambda)\n'
                        f'  end lambda)\nend function\n\n')
    if recursive:
        from property_shrink import recursive_steps
        shrink_adapters, adapter_names = recursive_steps(
            target, graph, prop, template, component, shrink_generic, shrink_params, shrink_args)
        adapters = [shrink_adapters]
    step_value = 'recordValue: value' if recursive else 'value: value'
    first_step_args = shrink_args + ', ' + step_value if shrink_args else (step_value if recursive else 'value')
    body = (f'/// Generates {name} in field order with the same size and successive random states.\n'
            f'{prefix}function {gen_name}() -> {prop}.Gen[{name}]\n'
            + ''.join(generators)
            + f'  return {prop}.Gen(run: lambda(generator: {random}.Generator, size: Integer)\n'
            + ''.join(draws)
            + f'    return Pair({name}({", ".join(fields)}), {state})\n'
            + '  end lambda)\nend function\n\n'
            + f'/// Shrinks one field at a time in declaration order; cross-field conditions require a custom shrinker.\n'
            + f'{prefix}function {shrink_name}{shrink_generic}({shrink_params}) -> {prop}.Shrinker[{name}]\n'
            + f'  return {prop}.Shrinker(candidates: lambda(value: {name})\n'
            + '    return ' + (f'derive_{shrink_name}_steps_0(' + first_step_args + ')' if target['fields'] else f'{prop}.ShrinkStep.Done') + '\n'
            + '  end lambda)\nend function\n')
    if extended:
        generated = engine.generate()
        shrink_body = body[body.index('/// Shrinks'): ]
        return Generated(''.join(refinement_adapters) + ''.join(adapters) + generated.body + shrink_body,
                         (*generated.names, shrink_name, *adapter_names, *refinement_names))
    return Generated(''.join(adapters) + body, (gen_name, shrink_name, *adapter_names))


def formatted(body):
    # Format only generated text. Formatting the whole source would modify the
    # handwritten area, including its original line endings and whitespace.
    with tempfile.TemporaryDirectory(prefix='benitoite-derive-fmt-') as directory:
        source = Path(directory) / 'Generated.bnt'
        source.write_bytes(body.encode())
        try:
            run([BENITOITE, 'fmt', source])
        except DeriveError as error:
            raise DeriveError('generated output formatting failed: ' + str(error)) from error
        result = source.read_bytes()
    if regions(result, '<generated>'):
        invalid('template emitted management markers')
    return result


def input_path(root, name):
    # External package and tool inputs are read-only. Edit rows separately require
    # a safe, root-relative target source, never this absolute-path branch.
    path = Path(name)
    if path.is_absolute():
        if path.is_symlink() or path.resolve() != path:
            invalid('noncanonical input path: ' + name)
        return path
    return migrate.safe_path(root, name)


def tools():
    return [Path(__file__).resolve(), Path(__file__).with_name('type_graph.py'),
            Path(__file__).with_name('property_gen.py'), Path(__file__).with_name('property_shrink.py'), Path(migrate.__file__).resolve(), INVENTORY, BENITOITE]


class Manager:
    """The generation/editing boundary shared by present and future templates."""
    def __init__(self, root, config, generator=generate):
        self.root = Path(root).resolve(strict=True)
        self.config = Path(config).absolute()
        if self.config.is_symlink():
            invalid('symlink config: ' + str(self.config))
        self.config = self.config.resolve(strict=True)
        self.record = self.config.with_name(self.config.stem + '.generated.json')
        self.generator = generator

    def prepare(self):
        inventory = collect(self.root, self.config)
        modules = {m['name']: m for m in inventory['modules']}
        for target in inventory['targets']:
            features = [k for k in ('property', 'json') if k in target['config']]
            use = modules[target['module']]['fileUses']
            if features and use is not None:
                span = use['span']
                invalid(location(target) + ': derive.file_effects: cannot generate ' + ', '.join(features)
                        + f" with file-level effects at {span['path']} [{span['start']},{span['end']}): "
                        + use['text'] + '; generated top-level functions must be pure, but inherit file-level effects; '
                        'use per-function uses declarations or move the type definition and derive target '
                        'to a module without file-level uses')
            if (target['opaque'] and any(k in target['config'] for k in ('json', 'property'))
                    or not target['canConstruct'] or not target['canInspect']):
                invalid(location(target) + ': derive.opaque_target: opaque type requires handwritten checked construction')
        for target in inventory['targets']:
            reject_refined_target(target, inventory)
        inventory['_typeGraph'] = TypeGraph(inventory, invalid)
        old_hash = file_state(self.record)
        old = read_json(self.record.read_bytes()) if old_hash else None
        if old is not None and (old.get('version') not in (1, 2, 3) or not isinstance(old.get('targets'), list)):
            invalid('unsupported generation record: ' + str(self.record))
        previous = {}
        for row in old['targets'] if old else []:
            key = (row['source'], row['region'], row['type'])
            if key in previous:
                invalid('duplicate target in generation record')
            previous[key] = row
        target_keys = {(t['source'], t['region'], t['type']) for t in inventory['targets']}
        if set(previous) - target_keys:
            invalid('record contains removed targets; detach markers/config/record manually')
        inputs = []
        embedded = []
        for unit in inventory['inputs']:
            if unit['kind'] == 'embedded':
                embedded.append(unit)
            else:
                inputs.append({'path': unit['path'], 'source_sha256': unit['sha256']})
        inputs.append({'path': str(self.config), 'source_sha256': inventory['configSha256']})
        for path in tools():
            inputs.append({'path': str(path), 'source_sha256': migrate.sha(path.read_bytes())})
        sources = {}
        for target in inventory['targets']:
            name = target['source']
            path = migrate.safe_path(self.root, name)
            if path.suffix != '.bnt':
                invalid('target is not a .bnt source: ' + name)
            if path.resolve() in {self.config, self.record}:
                invalid('source/config/record path collision')
            if name not in sources:
                data = path.read_bytes()
                found = regions(data, name)
                configured = {t['region'] for t in inventory['targets'] if t['source'] == name}
                if set(found) - configured:
                    invalid(name + ': unmanaged region; detach its markers or restore its target')
                owned = list(found.values())

                def outside(span):
                    return not any(r.start <= span['start'] < r.end for r in owned)

                declared = {d['name'].rsplit('.', 1)[-1] for d in inventory['declarations']
                            if d['module'] == target['module'] and d['topLevel'] and outside(d['span'])}
                module = next(m for m in inventory['modules'] if m['name'] == target['module'])
                existing = {i['alias']: i['module'] for i in module['imports'] if outside(i['span'])}
                last_import = max((i['span']['end'] for i in module['imports'] if outside(i['span'])),
                                  default=module['preambleEnd'])
                import_end = data.find(b'\n', last_import) + 1 if last_import else 0
                if last_import and not import_end:
                    import_end = len(data)
                positions = [d['span']['start'] for d in inventory['declarations']
                             if d['module'] == target['module'] and d['topLevel']
                             and d['kind'] not in ('module', 'stringBuilder', 'listBuilder', 'bytesBuilder')]
                sources[name] = {'data': data, 'regions': found, 'edits': [],
                                 'imports': Imports(existing, declared, inventory['modules']), 'outputs': [],
                                 'import_end': import_end, 'import_limit': module['importInsertLimit'],
                                 'declaration_positions': positions}
        record_rows = {}
        replaceable = set()
        for target in inventory['targets']:
            data = sources[target['source']]['data']
            found = sources[target['source']]['regions'].get(target['region'])
            prior = previous.get((target['source'], target['region'], target['type']))
            if found is not None:
                if prior is None:
                    invalid(location(target) + ': existing region has no generation record (handwritten)')
                if migrate.sha(data[found.body_start:found.body_end]) != prior['outputSha256']:
                    invalid(location(target) + ': derive.modified_region: handwritten change in generated region ' + target['region'])
                for feature in ('show', 'order'):
                    if feature in prior.get('templates', {}):
                        replaceable.add((target['source'], target['region'],
                                         'Benitoite.Trait.' + feature.title(), target['type']))
            elif prior is not None:
                invalid(location(target) + ': recorded region is missing: ' + target['region'])
        trait_dependencies = TraitDependencies(inventory, replaceable)
        inventory['_traitDependencies'] = trait_dependencies
        trait_dependencies.infer()
        # 機能ごとの対応範囲を先に検査し、循環を展開せずに依存を記録する。
        hashes_by_type = {t['type']: structure(t, inventory) for t in inventory['targets']}
        for target in ordered_targets(inventory):
            name, region = target['source'], target['region']
            source = sources[name]
            hashes = hashes_by_type[target['type']]
            hashes['implementationDependencies'] = trait_dependencies.selected(target)
            hashes['dependencyPlans'] = [{
                'name': child['type'], 'config': normalized_config(child['config']),
                'customSignatures': {n: semantic_signature(f['signature']) for n, f in child['customFunctions'].items()},
                'implementations': trait_dependencies.selected(child),
            } for child in sorted(inventory['targets'], key=lambda t: t['type'])
                if child['type'] in inventory['_typeGraph'].reachable(target['type'])]
            hashes['generatedSignatures'] = {
                'typeParams': target['typeParams'],
                'valueParameters': sorted(inventory['_typeGraph'].used[target['type']]),
                'shrinkEquality': sorted(inventory['_typeGraph'].shrink_equality[target['type']]),
                'traits': {feature: [dict(param=i, **{'class': c}) for i, c in sorted(
                    trait_dependencies.requirements.get((target['type'], 'Benitoite.Trait.' + feature.title()), set()))]
                           for feature in ('show', 'order') if target['config'].get(feature)},
            }
            if any(target['config'].get(k) for k in ('show', 'order')):
                hashes['traitTarget'] = {'type': target['type'], 'opaque': target['opaque'],
                                         'show': bool(target['config'].get('show')),
                                         'order': bool(target['config'].get('order'))}
            imports = source['imports']
            output = self.generator(target, inventory, imports)
            for generated_name in output.names:
                if generated_name in imports.occupied:
                    invalid(location(target) + ': generated name collision: ' + generated_name)
                imports.occupied.add(generated_name)
            source['outputs'].append((target, hashes, output))
        rows = []
        for name, source in sources.items():
            data = source['data']
            pending = ''.join(source['imports'].pending)
            header = None
            limit = source['import_limit']
            # 領域はimportと通常宣言を一緒に持つので、usesの前へ新設すると
            # 宣言順を壊す。手書き部分を移動せず、必要なimportを明示してもらう。
            if pending and limit is not None:
                invalid(name + ': required imports cannot share a declaration region across file uses; '
                        'add handwritten imports before file uses and preview again: ' + pending.strip())
            if limit is not None and any(r.start < limit for r in source['regions'].values()):
                invalid(name + ': generated declarations cannot precede file uses; '
                        'move the managed region after file uses and preview again')
            if pending:
                for target, _, _ in source['outputs']:
                    found = source['regions'].get(target['region'])
                    if found and not any(p < found.start for p in source['declaration_positions']):
                        header = target['region']
                        break
                if header is None:
                    header = next((t['region'] for t, _, _ in source['outputs']
                                   if t['region'] not in source['regions']), None)
                if header is None:
                    invalid(name + ': required imports cannot follow declarations; '
                            'add a handwritten import before declarations and preview again')
            insertions = {}
            for target, hashes, output in source['outputs']:
                region = target['region']
                found = source['regions'].get(region)
                body = formatted((pending if region == header else '') + output.body)
                hashes['semanticSha256'] = digest(hashes)
                record_rows[target['type']] = {'source': name, 'region': region, 'type': target['type'],
                                               **hashes, 'outputSha256': migrate.sha(body)}
                if found:
                    if data[found.body_start:found.body_end] != body:
                        source['edits'].append({'start': found.body_start, 'end': found.body_end,
                                                'before': data[found.body_start:found.body_end].decode(),
                                                'after': body.decode()})
                else:
                    block = (b'// benitoite-derive:begin ' + region.encode() + b'\n' + body +
                             b'// benitoite-derive:end ' + region.encode() + b'\n')
                    offset = source['import_end'] if region == header else len(data)
                    insertions.setdefault(offset, []).append(block)
            for offset, blocks in insertions.items():
                prefix = b'\n' if offset and data[offset - 1:offset] != b'\n' else b''
                source['edits'].append({'start': offset, 'end': offset, 'before': '',
                                        'after': (prefix + b''.join(blocks)).decode()})
            rows.append({'path': name, 'source_sha256': migrate.sha(data), 'edits': source['edits']})
        records = [record_rows[t['type']] for t in inventory['targets']]
        next_record = {'version': 3, 'inventoryVersion': INVENTORY_VERSION, 'hashVersion': HASH_VERSION, 'generatorVersion': GENERATOR_VERSION, 'targets': records}
        manifest = {'version': 3, 'inventoryVersion': INVENTORY_VERSION, 'hashVersion': HASH_VERSION, 'generatorVersion': GENERATOR_VERSION,
                    'root': str(self.root), 'config': str(self.config),
                    'inputs': inputs, 'embeddedInputs': embedded, 'rows': rows,
                    'recordBeforeSha256': old_hash, 'recordAfter': next_record,
                    'migration': ({'previousRecord': old, 'semanticHashesComparable': False}
                                  if old and (old.get('version') != 3
                                      or old.get('inventoryVersion') != INVENTORY_VERSION
                                      or old.get('hashVersion') != HASH_VERSION
                                      or old.get('generatorVersion') != GENERATOR_VERSION) else None)}
        self.verify_inputs(inputs)
        return manifest

    def verify_inputs(self, inputs):
        for unit in inputs:
            if migrate.sha(input_path(self.root, unit['path']).read_bytes()) != unit['source_sha256']:
                invalid('input hash mismatch: ' + unit['path'])

    def preview(self, out):
        plan = self.prepare()
        results = migrate.proposed(plan['rows'], lambda p: migrate.safe_path(self.root, p))
        out = Path(out).absolute()
        if out.is_symlink():
            invalid('symlink preview directory: ' + str(out))
        out = out.resolve()
        # Never let review artifacts overwrite an input, managed record, or tool.
        protected = {input_path(self.root, i['path']).resolve() for i in plan['inputs']} | {self.record}
        for filename in ('manifest.json', 'changes.diff', 'generated.json', 'manifest.json.receipt.json'):
            dest = out / filename
            if dest.is_symlink() or dest in protected or dest.exists():
                invalid('preview artifact already exists or collides with input: ' + str(dest))
        out.mkdir(parents=True, exist_ok=True)
        migrate.write_diff(results, out / 'changes.diff')
        (out / 'generated.json').write_text(migrate.dump(plan['recordAfter']), encoding='utf-8')
        manifest = out / 'manifest.json'
        manifest.write_text(migrate.dump(plan), encoding='utf-8')
        return manifest, migrate.sha(manifest.read_bytes())

    def check(self):
        if file_state(self.record) is not None:
            old = read_json(self.record.read_bytes())
            if (old.get('version') != 3 or old.get('inventoryVersion') != INVENTORY_VERSION
                    or old.get('hashVersion') != HASH_VERSION or old.get('generatorVersion') != GENERATOR_VERSION):
                invalid('derive.migration_required: preview, review, and apply a version 3 record')
        plan = self.prepare()
        if not plan['recordAfter']['targets'] and plan['recordBeforeSha256'] is None:
            return
        expected = migrate.dump(plan['recordAfter']).encode()
        if file_state(self.record) != migrate.sha(expected) or any(r['edits'] for r in plan['rows']):
            invalid('regeneration mismatch: preview, review, and apply current output')

    def apply(self, manifest_path, reviewed_sha256):
        manifest_path = Path(manifest_path).absolute()
        plan = migrate.reviewed_manifest(manifest_path, reviewed_sha256)
        if (plan.get('version') != 3 or plan.get('inventoryVersion') != INVENTORY_VERSION or plan.get('hashVersion') != HASH_VERSION or plan.get('generatorVersion') != GENERATOR_VERSION
                or plan.get('root') != str(self.root) or plan.get('config') != str(self.config)):
            invalid('derive.incompatible_manifest: manifest version, generator, root or config mismatch')
        # Recollect for the set of filesystem/embedded inputs, not body checking.
        current = collect(self.root, self.config)
        if [u for u in current['inputs'] if u['kind'] == 'embedded'] != plan['embeddedInputs']:
            invalid('embedded input mismatch')
        paths = {u['path'] for u in current['inputs'] if u['kind'] == 'file'}
        paths |= {str(self.config), *(str(p) for p in tools())}
        if paths != {u['path'] for u in plan['inputs']}:
            invalid('inventory input set changed')
        allowed = {t['source'] for t in current['targets']}
        for row in plan['rows']:
            if row['path'] not in allowed:
                invalid('edit is outside target source: ' + row['path'])
            migrate.safe_path(self.root, row['path'])
        receipt = manifest_path.with_name(manifest_path.name + '.receipt.json')
        protected = {input_path(self.root, p).resolve() for p in paths} | {self.record}
        if receipt.is_symlink() or receipt.resolve() in protected or receipt == manifest_path:
            invalid('unsafe receipt path')
        next_bytes = migrate.dump(plan['recordAfter']).encode()
        old_hash = plan['recordBeforeSha256']
        state = file_state(self.record)
        replay = receipt.exists()
        if replay:
            receipt_record = read_json(receipt.read_bytes())
            if (receipt_record.get('version', 3) != 3
                    or receipt_record.get('generatorVersion', GENERATOR_VERSION) != GENERATOR_VERSION
                    or receipt_record.get('recordSha256', migrate.sha(next_bytes)) != migrate.sha(next_bytes)):
                invalid('derive.incompatible_receipt: receipt version or generation record mismatch')
        accepted = {old_hash, migrate.sha(next_bytes)} if replay else {old_hash}
        if state not in accepted:
            invalid('generation record hash mismatch: ' + str(self.record))
        if not replay:
            self.verify_inputs(plan['inputs'])
            if self.prepare() != plan:
                invalid('manifest differs from current generation plan')
        count = migrate.apply(plan['inputs'], plan['rows'], manifest_sha256=reviewed_sha256,
                              receipt=receipt, path_for=lambda p: input_path(self.root, p))
        receipt_record = read_json(receipt.read_bytes())
        receipt_record.update(version=3, generatorVersion=GENERATOR_VERSION,
                              recordSha256=migrate.sha(next_bytes))
        receipt_bytes = migrate.dump(receipt_record).encode()
        if receipt.read_bytes() != receipt_bytes:
            receipt.write_bytes(receipt_bytes)
        # Record creation is outside source_migrate's existing-file edit protocol.
        # Its old hash/absence was checked before any source write. The receipt
        # allows completing this last write after an IO failure, with all sources
        # still verified. This is not a multi-file transaction.
        if state != migrate.sha(next_bytes):
            self.record.write_bytes(next_bytes)
        return count


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for name in ('preview', 'apply', 'check'):
        command = commands.add_parser(name)
        command.add_argument('--root', required=True)
        command.add_argument('--config', required=True)
        if name == 'preview':
            command.add_argument('--out', required=True)
        if name == 'apply':
            command.add_argument('--manifest', required=True)
            command.add_argument('--manifest-sha256', required=True)
    args = parser.parse_args(argv)
    try:
        manager = Manager(args.root, args.config)
        if args.command == 'preview':
            manifest, checksum = manager.preview(args.out)
            print(f'{manifest}\nSHA-256: {checksum}')
        elif args.command == 'check':
            manager.check()
            print('generated regions and records match')
        else:
            count = manager.apply(args.manifest, args.manifest_sha256)
            print('already applied; inputs match receipt' if count is None else f'applied {count} source file(s)')
        return 0
    except (OSError, ValueError, KeyError, TypeError, StopIteration) as error:
        print(str(error) or type(error).__name__, file=sys.stderr)
        return 2 if isinstance(error, ConfigError) else 1


if __name__ == '__main__':
    sys.exit(main())
