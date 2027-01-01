"""Management and JSON conversion tests through the real compiler and VM.

The inventory, formatter, normal check/test, edit protocol, and filesystem are
real. Fixed functions isolate management; JSON tests use production templates.
"""
from __future__ import annotations

import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import derive
from type_graph import TypeGraph


# Creation gate: protect reviewed edits, regeneration checks, and handwritten
# bytes. Omitting any input hash, trusting manual regions, skipping formatting,
# or comparing only output (not type/config/dependencies) must fail these tests.
# Existing source-migrate tests cannot see derive's record/marker/template
# decisions. Fixed ordinary function generation is an input to the manager;
# no compiler stage is replaced and no test-only CLI or production flag exists.
def fixed_functions(target, inventory, imports):
    names = target['config'].get('json', {})
    encode, decode = names.get('encode', 'countFields'), names.get('decode', 'unusedDecode')
    prefix = 'public ' if target['public'] else ''
    return derive.Generated(
        f'{prefix}function {encode}()->Integer\nreturn {len(target["fields"])}\nend function\n'
        f'{prefix}function {decode}()->Unit\n()\nend function\n', (encode, decode))


class Project:
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix='benitoite-derive-test-')
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name).resolve()
        self.source = self.root / 'People.bnt'
        self.config = self.root / 'derive.json'
        self.config_value = {'version': 1, 'targets': [{
            'source': 'People.bnt', 'type': 'People.Person', 'region': 'person',
            'json': {'encode': 'countFields', 'decode': 'unusedDecode'}}]}
        self.source.write_bytes(b'public record Person\n  name: String\nend record\n')
        self.save_config()
        self.manager = derive.Manager(self.root, self.config, fixed_functions)

    def save_config(self):
        self.config.write_text(json.dumps(self.config_value), encoding='utf-8')

    def preview(self, name='preview'):
        return self.manager.preview(self.root / name)

    def install(self, expected_files=1):
        path, checksum = self.preview()
        self.assertEqual(self.manager.apply(path, checksum), expected_files)
        return path, checksum

    def files(self):
        return {str(p.relative_to(self.root)): p.read_bytes()
                for p in self.root.rglob('*') if p.is_file()}

    def reject_apply_unchanged(self, path, checksum, message):
        before = self.files()
        with self.assertRaisesRegex(ValueError, message):
            self.manager.apply(path, checksum)
        self.assertEqual(self.files(), before)



class FileEffects(Project, unittest.TestCase):
    pure_features = {
        'property': {'generator': 'genPerson', 'shrinker': 'shrinkPerson'},
        'json': {'encode': 'encodePerson', 'decode': 'decodePerson'},
    }
    pure_imports = ('import Benitoite.Unofficial.Test.Property as P\n'
                    'import Benitoite.Unofficial.IO.Random\n'
                    'import Benitoite.Unofficial.Json as J\n'
                    'import Benitoite.Unofficial.Json.Codec as C\n')

    def reject_generation_unchanged(self, out, message):
        before = self.files()
        for operation in (lambda: self.preview(out), self.manager.check):
            with self.assertRaisesRegex(ValueError, message):
                operation()
            self.assertEqual(self.files(), before)
            self.assertFalse((self.root / out).exists())

    # 作成時の関門: 実inventoryと編集・通常checkの境界で、元バイト位置、
    # importの順序と合併後の純粋さを守る。既存例にはファイルusesがなく、
    # 誤った挿入や個別usesだけの署名でも通る。専用APIや段の置換は要らない。
    def test_inventory_file_uses_and_original_byte_boundary(self):
        for ending in ('\n', '\r\n'):
            with self.subTest(ending=ending):
                source = ('//! 日本語の説明\n'
                          '// import のない入力\nuses Log // 追加する契約\n'
                          'public record Person\n name: String\nend record\n'
                          'public function identity(value: String) -> String\n return value\nend function\n')
                data = source.replace('\n', ending).encode()
                self.source.write_bytes(data)
                inv = derive.collect(self.root, self.config)
                self.assertEqual(inv['version'], 5)
                module = next(m for m in inv['modules'] if m['name'] == 'People')
                use = module['fileUses']
                self.assertEqual(use['text'], 'uses Log')
                self.assertEqual(use['span'], {'path': 'People.bnt', 'start': data.index(b'uses Log'),
                                              'end': data.index(b'uses Log') + len(b'uses Log')})
                self.assertEqual(module['importInsertLimit'], use['span']['start'])
                self.assertEqual(module['preambleEnd'], len('//! 日本語の説明'.encode()))
                self.assertEqual(inv['functions']['People.identity']['signature']['effects'],
                                 {'names': [{'tag': 'builtin', 'name': 'Log.Log', 'ix': {'fixed': 'top'}}], 'vars': [], 'failures': []})
                for change in ('missing', 'missing-limit', 'old', 'null', 'bool', 'past-end', 'before-preamble', 'wrong-text', 'wrong-path'):
                    with self.subTest(change=change):
                        changed = copy.deepcopy(inv)
                        row = next(m for m in changed['modules'] if m['name'] == 'People')
                        if change == 'missing':
                            del row['fileUses']
                        elif change == 'missing-limit':
                            del row['importInsertLimit']
                        elif change == 'old':
                            changed['version'] = 2
                        elif change == 'null':
                            row['importInsertLimit'] = None
                        elif change == 'bool':
                            row['importInsertLimit'] = True
                        elif change == 'past-end':
                            row['importInsertLimit'] = len(data) + 1
                            row['fileUses']['span'].update(start=len(data) + 1, end=len(data) + 9)
                        elif change == 'before-preamble':
                            row['preambleEnd'] = row['importInsertLimit'] + 1
                        elif change == 'wrong-text':
                            row['fileUses']['text'] = 'uses IO.All'
                        else:
                            row['fileUses']['span']['path'] = 'Other.bnt'
                        with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                            derive.validate_inventory(changed, self.root)

    def test_pending_imports_with_file_uses_are_refused_without_writes(self):
        helper = self.root / 'Helpers.bnt'
        helper.write_text('public function encode(value: String) -> String\n return value\nend function\n'
                          'public function decode(value: String) -> String\n return value\nend function\n')
        # Showだけなら純粋さの事前検査を通るため、独立したimportの配置の
        # 拒否を引き続き確かめられる（設計書 03-06「Management and verification of external derivation」）。
        self.config_value['targets'][0].pop('json')
        self.config_value['targets'][0]['show'] = True
        self.config_value['targets'][0]['fields'] = {
            'name': {'encode': 'Helpers.encode', 'decode': 'Helpers.decode'}}
        self.save_config()

        def with_import(target, inventory, imports):
            imports.require('Helpers', 'Preferred')
            return fixed_functions(target, inventory, imports)

        self.manager = derive.Manager(self.root, self.config, with_import)
        for ending in ('\n', '\r\n'):
            for existing in (False, True):
                with self.subTest(ending=ending, existing=existing):
                    self.source.write_bytes(('//! 手書きの説明\n'
                                             '// import を入れる位置\nuses Log\n'
                                             'public record Person\n name: String\nend record\n').replace('\n', ending).encode())
                    if existing:
                        # 通常宣言より前でもusesより後の領域はimportの置き場にしない。
                        fixed = derive.Manager(self.root, self.config, fixed_functions)
                        manifest, checksum = fixed.preview(self.root / ('fixed-' + repr(ending)))
                        fixed.apply(manifest, checksum)
                        data = self.source.read_bytes()
                        begin = data.index(b'// benitoite-derive:begin')
                        body = data[begin:]
                        self.source.write_bytes(data[:begin].replace(b'public record', body + b'public record', 1))
                    before = self.files()
                    with self.assertRaisesRegex(ValueError, 'required imports.*file.*uses'):
                        self.preview('refused')
                    self.assertEqual(self.files(), before)
                    if self.manager.record.exists():
                        self.manager.record.unlink()

    def test_generated_pure_functions_reject_file_effects_without_writes(self):
        # 作成時の関門: preview/checkの純粋さの契約と非書き込みを守る。
        # 旧テストは生成後のE0401を許していた。必要なimportを揃え、
        # 拒否の欠落・JSONだけの漏れ・遅い拒否を実inventoryで捕まえる。
        # 既存の表を置き換え、本番の差し込み口や段の置換は追加しない。
        self.source.write_text('//! 日本語の説明\n' + self.pure_imports + 'uses Log\n'
                               'public record Person\n name: String\nend record\n'
                               'function main() -> Unit\n ()\nend function\n')
        data = self.source.read_bytes()
        start = data.index(b'uses Log')
        self.manager = derive.Manager(self.root, self.config)
        for effect, selected in ((effect, selected) for effect in ('Log', 'State')
                                 for selected in (('property',), ('json',), ('property', 'json'))):
            with self.subTest(effect=effect, features=selected):
                use = f'uses {effect}'.encode()
                self.source.write_bytes(data.replace(b'uses Log', use))
                self.config_value['targets'][0] = {
                    'source': 'People.bnt', 'type': 'People.Person', 'region': 'person',
                    **{key: self.pure_features[key] for key in selected}}
                self.save_config()
                before = self.files()
                out = 'refused-' + effect + '-' + '-'.join(selected)
                for operation in (lambda: self.preview(out), self.manager.check):
                    with self.assertRaisesRegex(ValueError, 'derive.file_effects') as caught:
                        operation()
                    message = str(caught.exception)
                    self.assertIn('target People.Person', message)
                    for feature in selected:
                        self.assertIn(feature, message)
                    self.assertIn(f'People.bnt [{start},{start + len(use)}): {use.decode()}', message)
                    self.assertIn('pure', message)
                    self.assertIn('top-level', message)
                    self.assertEqual(self.files(), before)
                    self.assertFalse((self.root / out).exists())

    # 作成時の関門: 拒否の対象と受理の境界を実生成で確かめる。
    # 全usesの拒否、依存先の宣言による拒否、複数対象の一部だけの適用を
    # 捕まえる。既存の純粋な入力だけの表では届かず、本番APIの追加は不要である。
    def test_trait_selections_with_file_effects_are_accepted(self):
        self.manager = derive.Manager(self.root, self.config)
        for selected in (('show',), ('order',), ('show', 'order')):
            with self.subTest(features=selected):
                self.source.write_text('import Benitoite.Trait as T\nuses Log\n'
                                       'public record Person\n name: String\nend record\n'
                                       'function main() -> Unit\n ()\nend function\n')
                self.manager.record.unlink(missing_ok=True)
                self.config_value['targets'][0] = {
                    'source': 'People.bnt', 'type': 'People.Person', 'region': 'person',
                    **{feature: True for feature in selected}}
                self.save_config()
                manifest, checksum = self.preview('traits-' + '-'.join(selected))
                self.assertEqual(self.manager.apply(manifest, checksum), 1)
                self.manager.check()
                result = subprocess.run([derive.BENITOITE, 'check', self.source], capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr.decode())
                row = derive.read_json(self.manager.record.read_bytes())['targets'][0]
                self.assertEqual(set(row['templates']), set(selected))

    def test_effectful_dependency_is_refused_only_when_targeted_and_can_be_repaired(self):
        helper = self.root / 'Helpers.bnt'
        helper.write_text(self.pure_imports + 'uses State\n'
                          'public record Item\n value: Integer\nend record\n'
                          'public function touch() -> Unit\n ()\nend function\n')
        self.source.write_text('import Helpers\n' + self.pure_imports +
                               'public record Person\n name: String\nend record\n'
                               'function main() -> Unit\n ()\nend function\n')
        self.config_value['targets'][0].update(self.pure_features)
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)
        self.install()
        self.manager.check()
        self.config_value['targets'].append({
            'source': 'Helpers.bnt', 'type': 'Helpers.Item', 'region': 'item',
            'json': {'encode': 'encodeItem', 'decode': 'decodeItem'},
            'property': {'generator': 'genItem', 'shrinker': 'shrinkItem'}})
        self.save_config()
        self.reject_generation_unchanged('refused-dependency', 'target Helpers.Item: derive.file_effects')
        # ファイルの宣言を個別の関数へ移せば、同じ設定で再生成できる。
        helper.write_text(helper.read_text().replace('uses State\n', '')
                          .replace('touch() -> Unit', 'touch() -> Unit uses State'))
        manifest, checksum = self.preview('repaired')
        self.assertEqual(self.manager.apply(manifest, checksum), 1)
        self.manager.check()
        result = subprocess.run([derive.BENITOITE, 'check', self.source], capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr.decode())

    def test_import_only_region_before_file_uses_cannot_gain_declarations(self):
        self.config_value['targets'][0].pop('json')
        self.config_value['targets'][0]['show'] = True
        self.save_config()

        def import_only(target, inventory, imports):
            imports.require('Benitoite.Trait', 'T')
            return derive.Generated('', ())

        self.manager = derive.Manager(self.root, self.config, import_only)
        self.install()
        data = self.source.read_bytes()
        self.source.write_bytes(data.replace(b'public record', b'uses Log\npublic record', 1))
        self.manager = derive.Manager(self.root, self.config, fixed_functions)
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'generated declarations cannot precede file uses'):
            self.preview('before-uses')
        self.assertEqual(self.files(), before)


class Management(Project, unittest.TestCase):
    # 四問: 在庫の読者とハッシュの境界で欄・全体・別名の義務の保存を守る。
    # 別名を未知として断る、全体の述語や別名の基を落とす退行を捕まえる。
    # 既存の署名の試験はrecordの行を通らない。試験専用の入口は不要である。
    def test_record_refinement_inventory_hashes_and_edges(self):
        source = ('public record Person\n value: refinement(x: Integer) where x >= 0\nend record\n'
                  'public type W = refinement(s: Person) where Person.value(s) <= 10\n')
        self.source.write_text(source)
        inv = derive.collect(self.root, self.config)
        record = inv['targets'][0]
        original = derive.digest(derive.record_structure(record))
        self.source.write_text(source.replace('x >= 0', 'x >= 1'))
        other = derive.collect(self.root, self.config)['targets'][0]
        # 全体へ射影した述語の差だけで通らないよう、欄だけの変更を分離する。
        other['recordPredicate'] = copy.deepcopy(record['recordPredicate'])
        self.assertNotEqual(derive.digest(derive.record_structure(other)), original)
        only_whole = copy.deepcopy(record)
        only_whole['recordPredicate'] = {'tag': 'false'}
        self.assertNotEqual(derive.digest(derive.record_structure(only_whole)), original)
        renamed = copy.deepcopy(record)
        renamed['fields'][0]['type']['binder'] = 'renamed'
        self.assertEqual(derive.digest(derive.record_structure(renamed)), original)

        self.config_value['targets'][0]['type'] = 'People.W'
        self.save_config()
        self.source.write_text(source)
        inv = derive.collect(self.root, self.config)
        alias = inv['targets'][0]
        alias_hash = derive.digest(derive.record_structure(alias))
        self.source.write_text(source.replace('<= 10', '<= 11'))
        changed = derive.collect(self.root, self.config)['targets'][0]
        self.assertEqual(changed['fields'], alias['fields'])
        self.assertEqual(changed['recordPredicate'], alias['recordPredicate'])
        self.assertNotEqual(derive.digest(derive.record_structure(changed)), alias_hash)
        graph = TypeGraph(inv, derive.invalid)
        self.assertEqual(graph.reachable('People.W'), ['People.Person', 'People.W'])
        self.assertEqual(graph.edges['People.W'], [alias['aliasType']['base']])
        self.assertEqual(list(derive.record_dependencies(alias, inv)), ['People.Person'])

        malformed = [
            ('recordPredicate', {'tag': 'unknown'}),
            ('recordPredicate', {'tag': 'eq', 'left': {'tag': 'argument', 'index': 0},
                                 'right': {'tag': 'integer', 'value': '0'}}),
            ('baseRecord', 'People.W'),
            ('baseRecord', 'Absent.Record'),
            ('aliasType', alias['aliasType']['base']),
            ('aliasType', {**alias['aliasType'], 'base': {
                'tag': 'application', 'head': {'tag': 'named', 'name': 'Benitoite.Integer.Integer'},
                'arguments': [], 'ix': {'fixed': 'top'}}}),
            ('aliasConstraints', [{'param': 0, 'class': 'Absent.Class'}]),
        ]
        for key, value in malformed:
            with self.subTest(key=key, value=value):
                bad = copy.deepcopy(inv)
                bad['targets'][0][key] = value
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(bad, self.root)
        for key in ('baseRecord', 'aliasType'):
            with self.subTest(missing=key):
                bad = copy.deepcopy(inv)
                del bad['targets'][0][key]
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(bad, self.root)

        self.source.write_text('import Benitoite.Trait\n'
                               'public record Box[T]\n value: T\n n: Integer\nend record\n'
                               'public type W[A] = refinement(b: Box[A]) where 0 <= Box.n(b)\n')
        generic = derive.collect(self.root, self.config)
        row = generic['targets'][0]
        self.assertEqual(row['fields'][0]['type'], {'tag': 'parameter', 'index': 0})
        # 別名の制約を構文が許すとは仮定せず、在庫の任意欄の契約を検査する。
        row['aliasConstraints'] = [{'param': 0, 'class': 'Benitoite.Trait.Show'}]
        derive.validate_inventory(generic, self.root)
        changed = copy.deepcopy(row)
        del changed['aliasConstraints']
        self.assertNotEqual(derive.digest(derive.record_structure(changed)),
                            derive.digest(derive.record_structure(row)))
        renamed = copy.deepcopy(row)
        renamed['aliasType']['binder'] = 'renamed'
        self.assertEqual(derive.digest(derive.record_structure(renamed)),
                         derive.digest(derive.record_structure(row)))

    def test_property_whole_record_and_alias_refusals_without_refined_fields(self):
        self.config_value['targets'][0].pop('json')
        self.config_value['targets'][0]['property'] = {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}
        self.save_config()
        inv = derive.collect(self.root, self.config)
        # 現在の構文では全体の述語は欄から集める。在庫の独立した読者には、
        # 欄に篩が無く全体だけに義務がある行を渡し、副作用による拒否を防ぐ。
        for record in (inv['records']['People.Person'], inv['targets'][0]):
            record['recordPredicate'] = {'tag': 'false'}
        derive.validate_inventory(inv, self.root)
        target = inv['targets'][0]
        for operation in (
            lambda: derive.reject_refined_target(target, inv),
            lambda: derive.generate(target, inv, derive.Imports({}, set(), inv['modules'])),
        ):
            with self.assertRaisesRegex(ValueError, 'derive.unsupported_refinement: record predicate'):
                operation()

        self.source.write_text('public record Detail\n value: Integer\nend record\n'
                               'public record Person\n detail: Detail\nend record\n')
        dependency_inv = derive.collect(self.root, self.config)
        dependency_inv['records']['People.Detail']['recordPredicate'] = {'tag': 'false'}
        derive.validate_inventory(dependency_inv, self.root)
        with self.assertRaisesRegex(ValueError, 'derive.unsupported_refinement: record predicate'):
            derive.reject_refined_target(dependency_inv['targets'][0], dependency_inv)

        self.source.write_text('public record SpanRaw\n low: Integer\n high: Integer\nend record\n'
                               'public type W = refinement(s: SpanRaw) where SpanRaw.high(s) - SpanRaw.low(s) <= 10\n')
        self.config_value['targets'][0]['type'] = 'People.W'
        self.save_config()
        inv = derive.collect(self.root, self.config)
        self.assertNotIn('recordPredicate', inv['targets'][0])
        self.assertTrue(all(f['type']['tag'] == 'application' for f in inv['targets'][0]['fields']))
        self.assertEqual(inv['types']['People.W']['kind'], 'alias')
        before = self.files()
        for operation in (self.preview, self.manager.check):
            with self.assertRaisesRegex(ValueError, 'derive.unsupported_refinement: alias target'):
                operation()
            self.assertEqual(self.files(), before)

    def test_ordinary_generation_and_record_keep_baseline(self):
        # 基準版790d706e（篩の在庫への対応後）の本文と記録の意味を固定する。
        # 新実装の出力から期待を作らず、同じ入力を基準版へ渡して採取した。
        self.source.write_text('public record Person\n name: String\n age: Integer\n active: Boolean\n'
                               ' scores: List[Integer]\nend record\n')
        self.config_value['targets'][0].update(
            json={'encode': 'encodePerson', 'decode': 'decodePerson'},
            property={'generator': 'genPerson', 'shrinker': 'shrinkPerson'}, show=True, order=True)
        self.save_config()
        inv = derive.collect(self.root, self.config)
        target = inv['targets'][0]
        dependencies = derive.TraitDependencies(inv, set())
        dependencies.infer()
        inv['_traitDependencies'] = dependencies
        generated = derive.generate(target, inv, derive.Imports({}, set(), inv['modules']))
        self.assertEqual(hashlib.sha256(generated.body.encode()).hexdigest(),
                         'f02dba7bdf94656b1721ea60a6a643491a683cc9cf7e7c0a81fd6dc73b16aaba')
        self.assertEqual(derive.digest(derive.structure(target, inv)),
                         'ba26354be1623f03c983e4feb1b628845fea8c752c4e4d874579ebc76ba402b6')

    # 四問: 実際の在庫と読者の境界で篩の保存・旧版拒否・厳密な検証を守る。
    # 基だけを書く、述語をハッシュから落とす、未知の項を許す退行で失敗する。
    # 既存の範囲の試験は述語を持たない。本番の差し込み口は足さない。
    def test_refined_inventory_reader_and_predicate_semantic_hash(self):
        self.source.write_text(self.source.read_text() + '''
public function bounded(value: refinement(x: Integer) where x >= 0) -> refinement(r: Integer) where r > 0
 return value
end function
public function dependent(n: Integer, xs: refinement(v: List[Integer]) where List.length(v) = n) -> Integer
 return n
end function
''')
        inv = derive.collect(self.root, self.config)
        self.assertEqual(inv['version'], 5)
        signature = inv['functions']['People.bounded']['signature']
        self.assertEqual(signature['params'][0]['type']['tag'], 'refined')
        self.assertEqual(signature['returnType']['tag'], 'refined')
        original = derive.digest(derive.semantic_signature(signature))
        renamed = copy.deepcopy(signature)
        renamed['params'][0]['type']['binder'] = 'renamed'
        self.assertEqual(derive.digest(derive.semantic_signature(renamed)), original)
        # 元の宣言から述語だけを変え、型・名前・順序を同じに保つ。
        self.source.write_text(self.source.read_text().replace('x >= 0', 'x >= 1'))
        other = derive.collect(self.root, self.config)['functions']['People.bounded']['signature']
        self.assertNotEqual(derive.digest(derive.semantic_signature(other)), original)
        self.assertEqual(inv['functions']['People.dependent']['signature']['params'][1]['type']['predicate'],
                         {'tag': 'eq', 'left': {'tag': 'measure', 'measure': 'listLength', 'of': {'tag': 'self'}},
                          'right': {'tag': 'argument', 'index': 0}})
        for version in (1, 2, 3, 4):
            with self.subTest(version=version):
                changed = copy.deepcopy(inv)
                changed['version'] = version
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)
        refined = signature['params'][0]['type']
        malformed = [
            {**refined, 'unknown': True}, {k: v for k, v in refined.items() if k != 'predicate'},
            {**refined, 'predicate': {'tag': 'unknown'}},
            {**refined, 'predicate': {'tag': 'eq', 'left': {'tag': 'local', 'index': 1}, 'right': {'tag': 'self'}}},
            {**refined, 'predicate': {'tag': 'eq', 'left': {'tag': 'integer', 'value': '01'}, 'right': {'tag': 'self'}}},
            {**refined, 'predicate': {'tag': 'eq', 'left': {'tag': 'argument', 'index': -1}, 'right': {'tag': 'self'}}},
        ]
        for value in malformed:
            with self.subTest(value=value):
                changed = copy.deepcopy(inv)
                changed['functions']['People.bounded']['signature']['params'][0]['type'] = value
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)

    def test_regex_predicate_terms_and_malformed_fields(self):
        self.source.write_text(
            'public type Digits = refinement(s: String) where String.matches(text: s, pattern: "[0-9]+")\n'
            'public type Pattern = refinement(p: String) where String.isPattern(p)\n'
            'public record Person\n digits: Digits\n pattern: Pattern\nend record\n')
        inv = derive.collect(self.root, self.config)
        derive.validate_inventory(inv, self.root)
        fields = inv['targets'][0]['fields']
        self.assertEqual(fields[0]['type']['predicate']['left'],
                         {'tag': 'regexMatch', 'text': {'tag': 'self'},
                          'pattern': {'tag': 'string', 'value': '[0-9]+'}})
        self.assertEqual(fields[1]['type']['predicate']['left'],
                         {'tag': 'regexPattern', 'pattern': {'tag': 'self'}})
        self.assertEqual(
            inv['functions']['Benitoite.String.isPattern']['signature']['returnType']
            ['predicate']['left']['right']['left'],
            {'tag': 'regexPattern', 'pattern': {'tag': 'argument', 'index': 0}})
        self.assertEqual(
            inv['functions']['Benitoite.String.matches']['signature']['returnType']
            ['predicate']['left']['right']['left'],
            {'tag': 'regexMatch', 'text': {'tag': 'argument', 'index': 1},
             'pattern': {'tag': 'argument', 'index': 0}})
        malformed = []
        for term in (fields[0]['type']['predicate']['left'],
                     fields[1]['type']['predicate']['left']):
            malformed.append({**term, 'extra': None})
            malformed.extend({k: v for k, v in term.items() if k != name}
                             for name in term if name != 'tag')
        for value in malformed:
            with self.subTest(value=value):
                changed = copy.deepcopy(inv)
                changed['targets'][0]['fields'][0]['type']['predicate']['left'] = value
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)

    def test_property_refined_target_refusal_precedes_generation_and_leaves_files(self):
        self.config_value['targets'][0].pop('json')
        self.config_value['targets'][0]['property'] = {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}
        self.save_config()
        plain = self.source.read_text()
        for field, dependency in (
            ('refinement(x: Integer) where x <> 0', ''),
            ('List[refinement(x: Integer) where x >= 0]', ''),
            ('Detail', 'public record Detail\n value: refinement(x: Integer) where x <> 0\nend record\n'),
        ):
            with self.subTest(field=field):
                self.source.write_text(plain.replace('name: String', 'name: ' + field) + dependency)
                inv = derive.collect(self.root, self.config)
                before = self.files()
                with self.assertRaisesRegex(ValueError, 'derive.unsupported_refinement'):
                    derive.structure(inv['targets'][0], inv)
                with self.assertRaisesRegex(ValueError, 'derive.unsupported_refinement'):
                    self.preview()
                self.assertEqual(self.files(), before)
        # 同じ本物の入口で、篩のない対象を受け、記録の封筒を維持する。
        self.source.write_text(plain)
        manifest, _ = self.preview()
        plan = json.loads(manifest.read_bytes())
        self.assertEqual(plan['version'], 3)
        self.assertEqual(plan['inventoryVersion'], 5)
        self.assertEqual(plan['hashVersion'], 5)
        self.assertEqual(plan['generatorVersion'], '3.4.0-refinement')

    def test_preview_apply_check_reapply_and_empty_second_diff(self):
        # UTF-8 before the declaration and both original line-ending styles.
        for line_end in ('\n', '\r\n'):
            with self.subTest(line_end=line_end):
                self.source.write_bytes(('// 日本語を含む手書き\npublic record Person\n'
                                         '  name: String\nend record\n'
                                         'function main() -> Unit\n  ()\nend function\n'
                                         '@test\nfunction generatedCount() -> Unit uses Assert.Check\n'
                                         '  Assert.equal(actual: countFields(), expected: 1)\n'
                                         'end function').replace('\n', line_end).encode())
                before = self.source.read_bytes()
                out = 'crlf' if line_end == '\r\n' else 'lf'
                manifest, checksum = self.preview(out)
                self.assertEqual(self.source.read_bytes(), before)
                self.assertFalse(self.manager.record.exists())
                plan = json.loads(manifest.read_bytes())
                edit = plan['rows'][0]['edits'][0]
                self.assertEqual(edit['start'], len(before))
                self.assertEqual(edit['end'], len(before))
                self.assertEqual(self.manager.apply(manifest, checksum), 1)
                after = self.source.read_bytes()
                self.assertTrue(after.startswith(before + b'\n'))
                self.assertIn(b'function countFields() -> Integer\n  return 1\n', after)
                record = json.loads(self.manager.record.read_bytes())
                body = after.split(b'// benitoite-derive:begin person\n')[1].split(
                    b'// benitoite-derive:end person\n')[0]
                self.assertEqual(record['targets'][0]['outputSha256'], hashlib.sha256(body).hexdigest())
                snapshots = self.files()
                self.assertIsNone(self.manager.apply(manifest, checksum))
                self.manager.check()
                self.assertEqual(self.files(), snapshots)
                second, _ = self.preview(out + '-second')
                self.assertEqual((second.parent / 'changes.diff').read_bytes(), b'')
                self.assertTrue(all(not row['edits'] for row in json.loads(second.read_bytes())['rows']))
                for command in ('check', 'test'):
                    result = subprocess.run([derive.BENITOITE, command, self.source], capture_output=True)
                    self.assertEqual(result.returncode, 0, result.stderr.decode())
                self.manager.record.unlink()

    def test_approval_and_every_input_are_verified_before_writing(self):
        self.source.write_bytes(b'import Helpers\n' + self.source.read_bytes())
        helper = self.root / 'Helpers.bnt'
        helper.write_text('public function helper() -> Integer\n  return 1\nend function\n')
        path, checksum = self.preview()
        self.reject_apply_unchanged(path, '0' * 64, 'reviewed manifest hash mismatch')
        original_manifest = path.read_bytes()
        changed = json.loads(original_manifest)
        changed['rows'][0]['edits'] = [{'start': 0, 'end': 0, 'before': '',
                                       'after': '// unrelated handwritten edit\n'}]
        path.write_text(json.dumps(changed))
        reviewed_change = hashlib.sha256(path.read_bytes()).hexdigest()
        self.reject_apply_unchanged(path, reviewed_change, 'differs from current generation plan')
        path.write_bytes(original_manifest)
        path.write_bytes(path.read_bytes() + b' ')
        self.reject_apply_unchanged(path, checksum, 'reviewed manifest hash mismatch')
        path.write_bytes(path.read_bytes()[:-1])
        helper.write_text(helper.read_text().replace('return 1', 'return 2'))
        self.reject_apply_unchanged(path, checksum, 'input hash mismatch')
        helper.write_text(helper.read_text().replace('return 2', 'return 1'))
        self.config.write_text(self.config.read_text() + '\n')
        self.reject_apply_unchanged(path, checksum, 'input hash mismatch')
        self.save_config()
        self.assertEqual(self.manager.apply(path, checksum), 1)
        helper.write_text(helper.read_text() + '\n')
        self.reject_apply_unchanged(path, checksum, 'applied receipt mismatch')

    def test_owned_and_unowned_handwritten_regions_are_protected(self):
        self.source.write_bytes(self.source.read_bytes() +
                                b'// benitoite-derive:begin person\n'
                                b'function manual() -> Unit\n  ()\nend function\n'
                                b'// benitoite-derive:end person\n')
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'no generation record'):
            self.preview()
        self.assertEqual(self.files(), before)
        self.source.write_bytes(b'public record Person\n  name: String\nend record\n')
        path, checksum = self.install()
        self.source.write_bytes(self.source.read_bytes().replace(b'return 1', b'return 9'))
        before = self.files()
        for action in (self.manager.check, lambda: self.preview('manual'),
                       lambda: self.manager.apply(path, checksum)):
            with self.assertRaisesRegex(ValueError, 'handwritten change|applied receipt mismatch'):
                action()
            self.assertEqual(self.files(), before)

    def test_marker_errors_and_record_changes_do_not_write(self):
        original = self.source.read_bytes()
        for text in (
            '// benitoite-derive:begin person\n',
            '// benitoite-derive:end person\n',
            '// benitoite-derive:begin person\n// benitoite-derive:begin other\n',
            '// benitoite-derive:begin person\n// benitoite-derive:end other\n',
            '// benitoite-derive:begin person\n// benitoite-derive:end person\n' * 2,
            '// benitoite-derive:begin person trailing\n',
        ):
            with self.subTest(markers=text):
                self.source.write_bytes(original + text.encode())
                with self.assertRaisesRegex(ValueError, 'region|marker'):
                    self.preview()
                self.assertFalse(self.manager.record.exists())
        self.source.write_bytes(original)
        path, checksum = self.preview()
        self.manager.record.write_text('{}')
        self.reject_apply_unchanged(path, checksum, 'generation record hash mismatch')

    def test_semantic_hashes_ignore_layout_but_detect_declaration_dependency_and_config_changes(self):
        self.source.write_text('import Address\npublic record Person\n  address: Address.Address\nend record\n')
        address = self.root / 'Address.bnt'
        address.write_text('public record Address\n  city: String\nend record\n')
        self.install()
        initial_record = self.manager.record.read_bytes()
        self.source.write_bytes('// 日本語のコメント\n'.encode() + self.source.read_bytes())
        address.write_text('// another comment\npublic record Address\n    city: String\nend record\n')
        self.manager.check()
        self.assertEqual(self.manager.record.read_bytes(), initial_record)
        baseline = self.files()
        for mutation, message in (
            (lambda: address.write_text(address.read_text().replace('city: String', 'city: String\n  zip: Integer')), 'regeneration mismatch'),
            (lambda: self.source.write_bytes(self.source.read_bytes().replace(b'address: Address.Address', b'address: Address.Address\n  age: Integer')), 'regeneration mismatch'),
            (lambda: self.set_keys({'address': 'postal_address'}), 'regeneration mismatch'),
        ):
            with self.subTest(change=message):
                mutation()
                with self.assertRaisesRegex(ValueError, message):
                    self.manager.check()
                for name, data in baseline.items():
                    (self.root / name).write_bytes(data)
        self.set_keys({'address': 'postal_address'})
        manifest, checksum = self.preview('config-change')
        self.assertEqual((manifest.parent / 'changes.diff').read_bytes(), b'')
        self.assertEqual(self.manager.apply(manifest, checksum), 0)
        self.manager.check()

    def set_keys(self, keys):
        self.config_value['targets'][0]['json']['keys'] = keys
        self.save_config()

    def test_custom_signature_changes_are_detected_even_when_output_is_identical(self):
        helper = self.root / 'Helpers.bnt'
        helper.write_text('public function encode(value: String) -> String\n  return value\nend function\n'
                          'public function decode(value: String) -> String\n  return value\nend function\n')
        self.config_value['targets'][0]['fields'] = {
            'name': {'encode': 'Helpers.encode', 'decode': 'Helpers.decode'}}
        self.save_config()
        self.install()
        helper.write_text(helper.read_text().replace('value: String', 'value: Integer'))
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()

    def test_name_collisions_and_multiple_regions_use_resolved_import_identity(self):
        original = self.source.read_bytes()
        self.source.write_bytes(original + b'function countFields() -> Unit\n  ()\nend function\n')
        with self.assertRaisesRegex(ValueError, 'generated name collision: countFields'):
            self.preview()
        self.source.write_bytes(b'import Helpers as Existing\n' + original)
        helper = self.root / 'Helpers.bnt'
        helper.write_text('public function value() -> Integer\n  return 3\nend function\n')

        def with_import(target, inventory, imports):
            alias = imports.require('Helpers', 'Preferred')
            value = fixed_functions(target, inventory, imports)
            return derive.Generated(value.body.replace('return 1', f'return {alias}.value()'), value.names)

        self.manager = derive.Manager(self.root, self.config, with_import)
        self.install()
        self.assertEqual(self.source.read_bytes().count(b'import Helpers'), 1)
        self.assertIn(b'Existing.value()', self.source.read_bytes())
        self.manager.check()
        # A later template requirement cannot insert import after the record.
        second_helper = self.root / 'Extra.bnt'
        second_helper.write_text('public function decode(value: String) -> String\n  return value\nend function\n')
        helper.write_text(helper.read_text() + 'public function encode(value: String) -> String\n  return value\nend function\n')
        self.config_value['targets'][0]['fields'] = {
            'name': {'encode': 'Helpers.encode', 'decode': 'Extra.decode'}}
        self.save_config()

        def new_requirement(target, inventory, imports):
            imports.require('Helpers', 'Preferred')
            imports.require('Extra', 'Extra')
            return fixed_functions(target, inventory, imports)

        late = derive.Manager(self.root, self.config, new_requirement)
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'required imports cannot follow declarations'):
            late.preview(self.root / 'late-import')
        self.assertEqual(self.files(), before)

    def test_new_imports_stay_in_the_region_and_alias_collisions_are_rejected(self):
        helper = self.root / 'Helpers.bnt'
        helper.write_text('public function encode(value: String) -> String\n  return value\nend function\n'
                          'public function decode(value: String) -> String\n  return value\nend function\n')
        self.config_value['targets'][0]['fields'] = {
            'name': {'encode': 'Helpers.encode', 'decode': 'Helpers.decode'}}
        self.save_config()

        def with_import(target, inventory, imports):
            imports.require('Helpers', 'Preferred')
            return fixed_functions(target, inventory, imports)

        self.manager = derive.Manager(self.root, self.config, with_import)
        original = self.source.read_bytes()
        missing = derive.Manager(self.root, self.config,
                                 lambda t, i, a: a.require('NotLoaded', 'NotLoaded'))
        with self.assertRaisesRegex(ValueError, 'absent from declaration inventory'):
            missing.preview(self.root / 'missing-module')
        self.assertFalse((self.root / 'missing-module').exists())
        self.source.write_bytes(original + b'record Preferred\n  value: Integer\nend record\n')
        with self.assertRaisesRegex(ValueError, 'import alias collision: Preferred'):
            self.preview()
        self.source.write_bytes(original)
        self.install()
        self.assertTrue(self.source.read_bytes().startswith(
            b'// benitoite-derive:begin person\nimport Helpers as Preferred\n'))
        self.assertTrue(self.source.read_bytes().endswith(original))
        self.manager.check()
        again, _ = self.preview('again')
        self.assertEqual((again.parent / 'changes.diff').read_bytes(), b'')

    def test_multiple_targets_and_regions_apply_together(self):
        second = copy.deepcopy(self.config_value['targets'][0])
        second.update(type='People.Other', region='other', json={'encode': 'countOther', 'decode': 'decodeOther'})
        third = copy.deepcopy(second)
        third.update(source='Other.bnt', type='Other.Other')
        third['json'] = {'encode': 'countOther', 'decode': 'decodeOther'}
        self.source.write_bytes(self.source.read_bytes() + b'public record Other\n  value: Integer\nend record\n')
        (self.root / 'Other.bnt').write_bytes(b'public record Other\n  value: Integer\nend record\n')
        self.config_value['targets'] += [second, third]
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)
        other = self.root / 'Other.bnt'
        # 最後の対象だけが不正でも、先行対象の成果物を残さない。
        other.write_bytes(b'uses Log\n' + other.read_bytes())
        before = self.files()
        for operation in (self.preview, self.manager.check):
            with self.assertRaisesRegex(ValueError, 'target Other.Other: derive.file_effects'):
                operation()
            self.assertEqual(self.files(), before)
            self.assertFalse((self.root / 'preview').exists())
        other.write_bytes(other.read_bytes().replace(b'uses Log\n', b'', 1))
        manifest, checksum = self.preview()
        self.assertEqual(self.manager.apply(manifest, checksum), 2)
        self.manager.check()
        again, _ = self.preview('again')
        self.assertEqual((again.parent / 'changes.diff').read_bytes(), b'')

    def test_formatter_failure_and_cycles_are_rejected_before_artifacts(self):
        manager = derive.Manager(self.root, self.config,
                                 lambda t, i, a: derive.Generated('function invalid(\n', ('invalid',)))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'formatting failed'):
            manager.preview(self.root / 'bad')
        self.assertEqual(self.files(), before)
        self.source.write_text('public record Person\n  next: Option[Person]\nend record\n')
        with self.assertRaisesRegex(ValueError, 'cyclic record dependency'):
            self.preview()

    def test_record_io_failure_can_be_completed_using_source_receipt(self):
        manifest, checksum = self.preview()
        original_write = Path.write_bytes

        def failing_record(path, data):
            if path == self.manager.record:
                raise OSError('record disk failure')
            return original_write(path, data)

        with patch.object(Path, 'write_bytes', failing_record):
            with self.assertRaisesRegex(OSError, 'record disk failure'):
                self.manager.apply(manifest, checksum)
        self.assertTrue(Path(str(manifest) + '.receipt.json').is_file())
        self.assertFalse(self.manager.record.exists())
        after = self.source.read_bytes()
        self.assertIsNone(self.manager.apply(manifest, checksum))
        self.assertEqual(self.source.read_bytes(), after)
        self.manager.check()

    def test_paths_artifact_collisions_and_detachment(self):
        manifest, checksum = self.preview()
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'artifact already exists'):
            self.preview()
        self.assertEqual(self.files(), before)
        self.manager.apply(manifest, checksum)
        source = self.source.read_bytes()
        self.source.unlink()
        elsewhere = self.root / 'real.bnt'
        elsewhere.write_bytes(source)
        self.source.symlink_to(elsewhere)
        self.reject_apply_unchanged(manifest, checksum, 'unsafe path')
        self.source.unlink()
        self.source.write_bytes(source)
        self.config_value['targets'] = []
        self.save_config()
        with self.assertRaisesRegex(ValueError, 'removed targets'):
            self.manager.check()
        self.source.write_bytes(source.replace(b'// benitoite-derive:begin person\n', b'').replace(
            b'// benitoite-derive:end person\n', b''))
        record = json.loads(self.manager.record.read_bytes())
        record['targets'] = []
        self.manager.record.write_text(derive.migrate.dump(record))
        self.manager.check()

    def test_public_cli_refuses_unsupported_types_and_invalid_config(self):
        self.source.write_text('public record Person\n  name: Character\nend record\n')
        cases = [
            (json.dumps({'version': 1, 'targets': [{'source': 'People.bnt', 'type': 'People.Person',
                                                  'region': 'person',
                                                  'property': {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}}]}),
             1, 'unsupported Property field type'),
            (json.dumps({'version': 1, 'targets': [{**self.config_value['targets'][0],
                                                  'property': {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}}]}),
             1, 'unsupported JSON field type'),
            ('{"version":1,"version":1,"targets":[]}', 2, 'duplicate key'),
            ('{"version":1,"targets":[],"unknown":true}', 2, 'unknown'),
            ('{"version":2,"targets":[]}', 2, 'version'),
            ('{"version":1,"targets":[', 2, ''),
        ]
        for raw, status, explanation in cases:
            with self.subTest(config=raw):
                self.config.write_text(raw)
                before = self.files()
                result = subprocess.run([sys.executable, '-B', Path(derive.__file__), 'preview',
                                         '--root', self.root, '--config', self.config,
                                         '--out', self.root / 'cli'], capture_output=True)
                self.assertEqual(result.returncode, status, result.stderr.decode())
                self.assertIn(explanation, result.stderr.decode())
                self.assertEqual(result.stdout, b'')
                self.assertEqual(self.files(), before)

    # 四問: 実際の出力を使い、外部JSONの契約と意味ハッシュの境界を確かめる。
    # 未知のタグや番号を通す退行、表示を意味として読む退行で失敗する。
    # VMの既存例はJSONの読者を検査しない。テスト専用の本番APIは加えない。
    def test_v4_reader_and_semantic_hash_contract(self):
        inv = derive.collect(self.root, self.config)
        self.assertTrue(all(m['fileUses'] is None and m['importInsertLimit'] is None for m in inv['modules']))
        original = derive.structure(inv['targets'][0], inv)
        changed = copy.deepcopy(inv)
        field = changed['targets'][0]['fields'][0]
        field['span']['start'] += 10
        field['typeSpan']['start'] += 10
        field['metadata'] = {'resolved': 'unrelated display', 'original': 'Text', 'span': {}}
        changed['targets'][0]['package'] = False
        derive.validate_inventory(changed, self.root)
        self.assertEqual(derive.structure(changed['targets'][0], changed), original)
        changed['targets'][0]['fields'][0]['type']['head']['name'] = 'Benitoite.Boolean.Boolean'
        derive.validate_inventory(changed, self.root)
        self.assertNotEqual(derive.structure(changed['targets'][0], changed)['declarationSha256'], original['declarationSha256'])
        changed = copy.deepcopy(inv)
        changed['functions']['Unrelated.unchecked'] = copy.deepcopy(next(iter(inv['functions'].values())))
        self.assertEqual(derive.structure(changed['targets'][0], changed), original)
        ty = inv['targets'][0]['fields'][0]['type']
        cases = [
            {'tag': 'unsupported', 'resolved': 'Fn(..)'},
            {**ty, 'unknown': True},
            {**ty, 'head': {'tag': 'named', 'name': 'Absent.Type'}},
            {**ty, 'arguments': [copy.deepcopy(ty)]},
            {'tag': 'parameter', 'index': 0},
            {**ty, 'head': {'tag': 'unknown', 'name': 'Benitoite.String.String'}},
            {'tag': 'function', 'params': [{'name': 'x', 'type': ty}, {'name': 'x', 'type': ty}],
             'returnType': ty, 'effects': {'names': [], 'vars': [], 'failures': []}},
            {'tag': 'function', 'params': [], 'returnType': ty,
             'effects': {'names': [], 'vars': [0], 'failures': []}},
        ]
        for bad in cases:
            with self.subTest(bad=bad):
                changed = copy.deepcopy(inv)
                changed['targets'][0]['fields'][0]['type'] = bad
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)
        for bad in ('Ctor { arity: 2 }', {'tag': 'constructor', 'arity': 0}, {'tag': 'mystery'}):
            with self.subTest(kind=bad):
                changed = copy.deepcopy(inv)
                c = next(iter(changed['classes'].values()))
                c['paramKind'] = bad
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)
        changed = copy.deepcopy(inv)
        changed['targets'][0]['visibility'] = 'private'
        with self.assertRaisesRegex(ValueError, 'inconsistent inventory visibility'):
            derive.validate_inventory(changed, self.root)

    # 作成時の関門: 実際の宣言JSONを消費する境界で、範囲の情報と厳密な検証を守る。
    # 既存のTopだけの例では範囲の欠落・種類の混同・ハッシュからの脱落を捕まえない。
    # 修正前のreaderではcollect自体が失敗する。新しい差し込み口は使わない。
    def test_range_inventory_validation_hashing_and_custom_refusal(self):
        self.source.write_text('''import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Network.Http
public record Person
  name: String
  path: Scope.PathIn["/data/**"]
  request: Http.RequestIn["example.com", 80..443]
end record
public function load(path: Scope.PathIn["/data/**"]) -> String uses File.Read["/data/**"]
  return ""
end function
public function unicodeEffects() -> Unit uses File.Read["/z", "/あ"]
  ()
end function
''')
        inv = derive.collect(self.root, self.config)
        path = inv['targets'][0]['fields'][1]['type']
        self.assertEqual(path['ix'], {'fixed': {'path': {'tree': ['data']}}})
        self.assertEqual(derive.resolved_type(path),
                         'Benitoite.Scope.PathIn[{"fixed":{"path":{"tree":["data"]}}}]')
        original = derive.structure(inv['targets'][0], inv)
        changed = copy.deepcopy(inv)
        changed['targets'][0]['fields'][1]['type']['ix'] = {'fixed': {'path': {'exact': ['data']}}}
        derive.validate_inventory(changed, self.root)
        self.assertNotEqual(derive.structure(changed['targets'][0], changed)['declarationSha256'],
                            original['declarationSha256'])
        signature = inv['functions']['Benitoite.Scope.widenPathIn']['signature']
        before = derive.digest(derive.semantic_signature(signature))
        for key, value in (('rkinds', ['endpoint', 'endpoint']), ('admission', 'any'),
                           ('shape', {'single': {'kind': 'path', 'position': 0}})):
            changed_signature = {**signature, key: value}
            self.assertNotEqual(derive.digest(derive.semantic_signature(changed_signature)), before)
        self.assertEqual([n['ix'] for n in inv['functions']['People.unicodeEffects']['signature']['effects']['names']],
                         [{'fixed': {'path': {'exact': ['z']}}}, {'fixed': {'path': {'exact': ['あ']}}}])
        signature = inv['functions']['People.load']['signature']
        self.assertEqual(signature['effects']['names'], [
            {'tag': 'builtin', 'name': 'IO.File.Read', 'ix': {'fixed': {'path': {'tree': ['data']}}}}])
        changed_signature = copy.deepcopy(signature)
        changed_signature['effects']['names'][0]['ix'] = {'fixed': 'top'}
        self.assertNotEqual(derive.digest(derive.semantic_signature(signature)),
                            derive.digest(derive.semantic_signature(changed_signature)))
        # IPv6 の整数を文字列や浮動小数へ落とさず、交換形式の全幅で検査する。
        changed = copy.deepcopy(inv)
        endpoint = changed['targets'][0]['fields'][2]['type']['ix']['fixed']['endpoint']
        endpoint['host'] = {'ip': {'exact': {'family': 'v6', 'bits': (1 << 128) - 1}}}
        derive.validate_inventory(changed, self.root)
        self.assertEqual(derive.semantic_type(changed['targets'][0]['fields'][2]['type'])['ix']
                         ['fixed']['endpoint']['host']['ip']['exact']['bits'], (1 << 128) - 1)
        for bad_host in (
                {'ip': {'exact': {'family': 'v6', 'bits': str((1 << 128) - 1)}}},
                {'ip': {'exact': {'family': 'v4', 'bits': 1 << 32}}},
                {'ip': {'cidr': {'family': 'v6', 'network': 1, 'prefixLen': 64}}},
                {'ip': {'cidr': {'family': 'v6', 'network': 0, 'prefixLen': 128}}},
                {'name': {'exact': ['EXAMPLE', 'com']}}):
            with self.subTest(host=bad_host):
                endpoint['host'] = bad_host
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)
        invalid_indices = [
            {'rvar': 0}, {'fixed': {'host': {'name': {'exact': ['example', 'com']}}}},
            {'fixed': {'path': {'tree': ['..']}}}, {'fixed': {'path': {'unknown': []}}},
            {'fixed': {'path': {'tree': ['data']}, 'host': {}}}, {'fixed': 'top', 'rvar': 0},
        ]
        for ix in invalid_indices:
            with self.subTest(ix=ix):
                changed = copy.deepcopy(inv)
                changed['targets'][0]['fields'][1]['type']['ix'] = ix
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)
        for key, value in (('rkinds', ['host', 'path']),
                           ('admission', {'covers': {'inner': 0, 'outer': 2}}),
                           ('shape', {'single': {'kind': 'path', 'position': 99}}),
                           ('shape', {'single': {'kind': 'path', 'position': 0}}),
                           ('shape', {'topTargeted': {'kind': 'path'}})):
            with self.subTest(key=key):
                changed = copy.deepcopy(inv)
                changed['functions']['Benitoite.Scope.widenPathIn']['signature'][key] = value
                with self.assertRaisesRegex(ValueError, 'derive.invalid_inventory'):
                    derive.validate_inventory(changed, self.root)
        self.source.write_text('public record Person\n name: String\nend record\n')
        self.config_value['targets'][0]['fields'] = {
            'name': {'encode': 'Benitoite.Unofficial.Scope.pathInValue', 'decode': 'Benitoite.Unofficial.Scope.checkPathIn'}}
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)
        before_files = self.files()
        with self.assertRaisesRegex(ValueError, 'custom encode.*range-polymorphic signatures.*pathInValue'):
            self.preview('range-custom')
        self.assertEqual(self.files(), before_files)

    def test_opaque_record_and_data_generation_refused_in_owner_module(self):
        for declaration in ('record Person\n  name: String\nend record\n',
                            'data Person\n  Person(String)\nend data\n'):
            for feature in ('json', 'property'):
                with self.subTest(declaration=declaration, feature=feature):
                    self.source.write_text('@opaque\npublic ' + declaration)
                    target = self.config_value['targets'][0]
                    target.pop('json', None)
                    target.pop('property', None)
                    target[feature] = ({'encode': 'encodePerson', 'decode': 'decodePerson'} if feature == 'json'
                                       else {'generator': 'genPerson', 'shrinker': 'shrinkPerson'})
                    self.save_config()
                    before = self.files()
                    result = subprocess.run([sys.executable, '-B', Path(derive.__file__), 'preview',
                                             '--root', self.root, '--config', self.config,
                                             '--out', self.root / 'opaque-preview'], capture_output=True)
                    self.assertEqual(result.returncode, 1, result.stderr.decode())
                    self.assertIn(b'derive.opaque_target', result.stderr)
                    self.assertEqual(result.stdout, b'')
                    self.assertEqual(self.files(), before)
        # 組込みの対象型にはrecord宣言自体が無いので、inventoryの入口で拒む。
        # 利用者が同名のopaque型を宣言する試験では標準型の偽造の経路を検査できない。
        self.source.write_text('import Benitoite.Unofficial.Scope\n'
                               'import Benitoite.Unofficial.Network.Http\n'
                               'public record Person\n  name: String\nend record\n')
        for ty in ('Benitoite.Unofficial.Scope.PathBases',
                   'Benitoite.Unofficial.Scope.PathIn',
                   'Benitoite.Unofficial.Network.Http.RequestIn'):
            for feature in ('json', 'property'):
                with self.subTest(target=ty, feature=feature):
                    target['type'] = ty
                    target.pop('json', None)
                    target.pop('property', None)
                    target[feature] = ({'encode': 'enc', 'decode': 'dec'} if feature == 'json'
                                       else {'generator': 'gen', 'shrinker': 'shrink'})
                    self.save_config()
                    before = self.files()
                    result = subprocess.run([sys.executable, '-B', Path(derive.__file__), 'preview',
                                             '--root', self.root, '--config', self.config,
                                             '--out', self.root / 'opaque-preview'], capture_output=True)
                    self.assertEqual(result.returncode, 1, result.stderr.decode())
                    self.assertIn('target is not a record: ' + ty, result.stderr.decode())
                    self.assertEqual(result.stdout, b'')
                    self.assertEqual(self.files(), before)
        target['type'] = 'People.Person'
        # 不透明型の欄も、検査付きの作成経路を迂回させない。
        self.source.write_text('@opaque\npublic record Checked\n  value: Integer\nend record\n'
                               'public record Person\n  checked: Checked\nend record\n')
        for feature in ('json', 'property'):
            target.pop('json', None)
            target.pop('property', None)
            target[feature] = ({'encode': 'enc', 'decode': 'dec'} if feature == 'json'
                               else {'generator': 'gen', 'shrinker': 'shrink'})
            self.save_config()
            self.manager = derive.Manager(self.root, self.config)
            with self.assertRaisesRegex(ValueError, 'unsupported .* field type'):
                self.preview('opaque-field')
            self.assertFalse((self.root / 'opaque-field').exists())

    # 作成時の関門: 実際の標準対象型を欄にした生成の拒否を守る。
    # 利用者のopaque宣言だけでは組込みの型表の変更による退行を捕まえられない。
    # 実CLIを通し、拒否時にソースや出力を変えないことも確かめる。
    def test_builtin_opaque_fields_require_checked_conversions(self):
        for ty, type_label in (('Scope.PathBases', 'PathBases'), ('Scope.PathIn', 'PathIn'),
                               ('Http.RequestIn', 'RequestIn'), ('List[Scope.PathBases]', 'PathBases'),
                               ('Bases', 'PathBases')):
            for feature in ('json', 'property'):
                with self.subTest(type=ty, feature=feature):
                    self.source.write_text(
                        'import Benitoite.Unofficial.Scope\n'
                        'import Benitoite.Unofficial.Network.Http\n'
                        'public type Bases = Scope.PathBases\n'
                        'public record Person\n  value: ' + ty + '\nend record\n')
                    self.config_value['targets'][0] = {
                        'source': 'People.bnt', 'type': 'People.Person', 'region': 'person',
                        feature: ({'encode': 'enc', 'decode': 'dec'} if feature == 'json'
                                  else {'generator': 'gen', 'shrinker': 'shrink'})}
                    self.save_config()
                    before = self.files()
                    result = subprocess.run(
                        [sys.executable, '-B', Path(derive.__file__), 'preview',
                         '--root', self.root, '--config', self.config,
                         '--out', self.root / 'opaque-preview'], capture_output=True)
                    self.assertEqual(result.returncode, 1, result.stderr.decode())
                    label = 'JSON' if feature == 'json' else 'Property'
                    self.assertIn('unsupported ' + label + ' field type:', result.stderr.decode())
                    self.assertIn(type_label, result.stderr.decode())
                    self.assertEqual(result.stdout, b'')
                    self.assertEqual(self.files(), before)

    def test_opaque_fields_use_explicit_checked_custom_functions(self):
        self.source.write_text('''import Benitoite.Unofficial.Json as Json
import Benitoite.Unofficial.Json.Codec as Codec
import Benitoite.Unofficial.Test.Property
@opaque
public record Checked
  value: Integer
end record
public record Person
  checked: Checked
end record
public function encodeChecked(value: Checked) -> Result[Json.Value, Codec.ConversionError]
  return Codec.encodeInteger(Checked.value(value))
end function
public function decodeChecked(value: Json.Value) -> Result[Checked, Codec.ConversionError]
  bind raw <- try Codec.decodeInteger(value)
  return Result.Ok(Checked(value: if raw < 0 then 0 else raw end if))
end function
public function genChecked() -> Property.Gen[Checked]
  return Property.constant(Checked(value: 0))
end function
public function shrinkChecked() -> Property.Shrinker[Checked]
  return Property.Shrinker(candidates: lambda(value) return Property.ShrinkStep.Done end lambda)
end function
function main() -> Unit
  ()
end function
@test
function checkedRoundtrip() -> Unit uses Assert.Check
  bind original <- Person(checked: Checked(value: 0))
  Assert.equal(actual: Result.andThen(r: encodePerson(original), f: decodePerson), expected: Result.Ok(original))
end function
''')
        self.config_value['targets'][0].update(
            json={'encode': 'encodePerson', 'decode': 'decodePerson'},
            property={'generator': 'genPerson', 'shrinker': 'shrinkPerson'},
            fields={'checked': {'encode': 'People.encodeChecked', 'decode': 'People.decodeChecked',
                                'gen': 'People.genChecked', 'shrink': 'People.shrinkChecked'}})
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)
        self.install()
        self.manager.check()
        for command in ('check', 'test'):
            result = subprocess.run([derive.BENITOITE, command, self.source], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr.decode() + result.stdout.decode())

    def test_v1_migration_review_and_modified_region_protection(self):
        self.install()
        old = json.loads(self.manager.record.read_bytes())
        old.update(version=1, generatorVersion='1.2.0-property')
        old.pop('inventoryVersion')
        old.pop('hashVersion')
        self.manager.record.write_text(json.dumps(old))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'derive.migration_required'):
            self.manager.check()
        self.assertEqual(self.files(), before)

        path, checksum = self.preview('migration')
        plan = json.loads(path.read_bytes())
        self.assertEqual(plan['version'], 3)
        self.assertEqual(plan['recordAfter']['inventoryVersion'], 5)
        self.assertEqual(plan['recordAfter']['hashVersion'], 5)
        self.assertEqual(plan['migration']['previousRecord'], old)
        self.assertFalse(plan['migration']['semanticHashesComparable'])
        self.assertEqual((path.parent / 'changes.diff').read_bytes(), b'')
        self.assertEqual(self.manager.apply(path, checksum), 0)
        self.manager.check()
        self.assertIsNone(self.manager.apply(path, checksum))
        plan['version'] = 1
        path = self.root / 'old-manifest.json'
        path.write_text(json.dumps(plan))
        self.reject_apply_unchanged(path, hashlib.sha256(path.read_bytes()).hexdigest(), 'derive.incompatible_manifest')
        # 新版が本文を置換する場合にも、旧記録と元のbytesを先に照合する。
        self.manager.record.write_text(json.dumps(old))
        self.source.write_bytes(self.source.read_bytes().replace(b'return 1', b'return 2'))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'derive.modified_region'):
            self.preview('modified-migration')
        self.assertEqual(self.files(), before)

    def test_v2_record_migration_receipt_and_stale_review_are_independent(self):
        self.install()
        old = json.loads(self.manager.record.read_bytes())
        old.update(version=2, hashVersion=2, generatorVersion='2.0.0-syntax-batch3')
        self.manager.record.write_text(json.dumps(old))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'derive.migration_required'):
            self.manager.check()
        self.assertEqual(self.files(), before)
        manifest, checksum = self.preview('v3')
        plan = json.loads(manifest.read_bytes())
        self.assertEqual(plan['version'], 3)
        self.assertEqual(plan['migration']['previousRecord'], old)
        self.assertEqual((manifest.parent / 'changes.diff').read_bytes(), b'')
        stale = copy.deepcopy(plan)
        stale.update(version=2, hashVersion=2, generatorVersion='2.0.0-syntax-batch3')
        path = self.root / 'old-manifest.json'
        path.write_text(json.dumps(stale))
        self.reject_apply_unchanged(path, hashlib.sha256(path.read_bytes()).hexdigest(), 'incompatible_manifest')
        self.assertEqual(self.manager.apply(manifest, checksum), 0)
        receipt = manifest.with_name(manifest.name + '.receipt.json')
        proof = json.loads(receipt.read_bytes())
        self.assertEqual(proof['version'], 3)
        self.assertEqual(proof['generatorVersion'], '3.4.0-refinement')
        self.assertEqual(proof['recordSha256'], hashlib.sha256(self.manager.record.read_bytes()).hexdigest())
        self.manager.check()
        self.assertIsNone(self.manager.apply(manifest, checksum))
        proof['version'] = 2
        receipt.write_text(json.dumps(proof))
        self.reject_apply_unchanged(manifest, checksum, 'incompatible_receipt')

    def test_older_inventory_record_requires_new_review_and_protects_old_body(self):
        self.source.write_text('import Address\npublic record Person\n  address: Address.Address\nend record\n')
        (self.root / 'Address.bnt').write_text('public record Address\n  city: String\nend record\n')
        manifest, _ = self.install()
        approved = json.loads(manifest.read_bytes())
        current_record = self.manager.record.read_bytes()
        current_source = self.source.read_bytes()
        # 同じ生成規則のinventory/hashだけの更新も、旧承認を引き継がない。
        versions = [
            ('batch4', dict(inventoryVersion=2, generatorVersion='3.0.0-syntax-batch4')),
            ('inventory4', dict(inventoryVersion=4, hashVersion=4,
                                generatorVersion='3.1.0-syntax-batch5')),
            ('inventory3', dict(inventoryVersion=3, hashVersion=3,
                                generatorVersion='3.1.0-syntax-batch5')),
        ]
        for label, previous_versions in versions:
            with self.subTest(label=label):
                self.source.write_bytes(current_source)
                self.manager.record.write_bytes(current_record)
                stale = {**approved, **previous_versions}
                manifest = self.root / (label + '-manifest.json')
                manifest.write_text(json.dumps(stale))
                self.reject_apply_unchanged(manifest, hashlib.sha256(manifest.read_bytes()).hexdigest(),
                                            'derive.incompatible_manifest')
                old = {**json.loads(current_record), **previous_versions}
                # 旧版の承認を比較に残す一方で、依存の意味ハッシュは引き継がない。
                # 生成本文が同じでも、この欄を再計算しない退行を捕まえる。
                old['targets'][0]['dependenciesSha256'] = '0' * 64
                self.manager.record.write_text(json.dumps(old))
                before = self.files()
                with self.assertRaisesRegex(ValueError, 'derive.migration_required'):
                    self.manager.check()
                self.assertEqual(self.files(), before)
                manifest, checksum = self.preview(label + '-migration')
                plan = json.loads(manifest.read_bytes())
                self.assertEqual(plan['migration']['previousRecord'], old)
                self.assertFalse(plan['migration']['semanticHashesComparable'])
                self.assertEqual(plan['recordAfter'], json.loads(current_record))
                self.assertEqual((manifest.parent / 'changes.diff').read_bytes(), b'')
                self.assertEqual(self.manager.apply(manifest, checksum), 0)
                self.manager.check()
                self.assertIsNone(self.manager.apply(manifest, checksum))
                self.manager.record.write_text(json.dumps(old))
                self.source.write_bytes(current_source.replace(b'return 1', b'return 2'))
                before = self.files()
                with self.assertRaisesRegex(ValueError, 'derive.modified_region'):
                    self.preview('modified-' + label)
                self.assertEqual(self.files(), before)


    def test_public_cli_empty_workflow_and_argument_errors(self):
        # 対象がなければ、ソースにファイルの宣言があっても生成は不要である。
        self.source.write_bytes(b'uses Log\n' + self.source.read_bytes())
        self.config_value['targets'] = []
        self.save_config()

        def cli(command, *extra):
            return subprocess.run([sys.executable, '-B', Path(derive.__file__), command,
                                   '--root', self.root, '--config', self.config, *extra], capture_output=True)

        self.assertEqual(cli('check').returncode, 0)
        result = cli('preview', '--out', self.root / 'cli')
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        manifest = self.root / 'cli/manifest.json'
        checksum = hashlib.sha256(manifest.read_bytes()).hexdigest()
        self.assertIn(checksum, result.stdout.decode())
        for expected in ('applied 0 source file(s)', 'already applied; inputs match receipt'):
            result = cli('apply', '--manifest', manifest, '--manifest-sha256', checksum)
            self.assertEqual(result.returncode, 0, result.stderr.decode())
            self.assertIn(expected, result.stdout.decode())
        self.assertEqual(cli('check').returncode, 0)
        self.assertEqual(cli('apply').returncode, 2)
        self.assertEqual(cli('preview', '--out', self.root / 'other', '--force').returncode, 2)


# Creation gate: generated functions must actually convert values in normal
# check/test, preserve relative errors and field order, and reject lossy types
# and stale output. Fixed-function management tests cannot exercise those
# contracts. Use the real CLI/compiler/VM without injection or source matching.
class JsonGeneration(Project, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.config_value['targets'][0]['json'] = {'encode': 'encodePerson', 'decode': 'decodePerson'}
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)

    def normal(self, command='test', expected=0):
        result = subprocess.run([derive.BENITOITE, command, self.source], capture_output=True)
        self.assertEqual(result.returncode, expected, result.stderr.decode() + result.stdout.decode())
        return result

    def test_refined_alias_decode_checks_fields_then_whole(self):
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Span
  low: refinement(l: Integer) where 0 <= l
  high: refinement(h: Integer) where low <= h
end record
public type Window = refinement(s: Span) where Span.high(s) - Span.low(s) <= 10
function main() -> Unit
  ()
end function
''')
        self.config_value['targets'][0]['type'] = 'People.Window'
        self.save_config()
        # 期待はCodecの公開契約とRefinementの型表示から定める。手書きdecodeは呼ばない。
        rows = [
            # Lean: StandardDecode.checksBody の successful。
            ('valid', '{"low":0,"high":3}', 'Result.Ok(Span(low: 0, high: 3))'),
            # Lean: StandardDecode.checksBody の errorReturn 0。両欄の違反でも先の欄。
            ('low', '{"low":-1,"high":-2}', ('[Codec.PathPart.Field("low")]',
                'refinement(l: Integer) where 0 <= l', 'integer', 'refinement not satisfied')),
            # Lean: StandardDecode.checksBody の errorReturn 1。期待型は診断と同じく、
            # 前の欄を decode の局所の名前で示す。局所は欄の名前なので、宣言の綴りと同じになる。
            ('high', '{"low":5,"high":3}', ('[Codec.PathPart.Field("high")]',
                'refinement(h: Integer) where low <= h', 'integer', 'refinement not satisfied')),
            # Lean: StandardDecode.checksBody の errorReturn 2。全体検査の脱落を捕まえる。
            ('whole', '{"low":0,"high":11}', ('[]',
                'refinement(s: Span) where Span.high(s) - Span.low(s) <= 10', 'object', 'refinement not satisfied')),
            # Lean: StandardDecode.postprocessBody の errorArm。
            ('kind', '{"low":"secret-input","high":3}', ('[Codec.PathPart.Field("low")]',
                'integer', 'string', 'wrong JSON kind')),
            # Lean: StandardDecode.decodeThen_firstReturn。通常decodeの全段が先である。
            ('extra', '{"low":-1,"high":3,"extra":null}', ('[Codec.PathPart.Key("extra")]',
                'known field', 'extra key', 'unexpected object key')),
        ]
        for label, document, expected in rows:
            if isinstance(expected, tuple):
                path, wanted, found, reason = expected
                expected = (f'Result.Error(Codec.ConversionError(path: {path}, '
                            f'expected: {derive.string_literal(wanted)}, found: {derive.string_literal(found)}, '
                            f'reason: {derive.string_literal(reason)}))')
            with self.source.open('a') as source:
                source.write(f'''@test
function {label}() -> Unit uses Assert.Check
  bind document <- Result.unwrapOr(r: Json.parse({derive.string_literal(document)}), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(document), expected: {expected})
end function
''')
        self.install()
        self.normal('check')
        output = self.normal().stdout.decode()
        self.assertIn('6 passed', output)
        self.manager.check()

    def test_json_alias_without_refined_fields_checks_whole(self):
        # 欄の検出による副作用で別名の対応を確認したことにしない。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record SpanRaw
  low: Integer
  high: Integer
end record
public type W = refinement(s: SpanRaw) where SpanRaw.high(s) - SpanRaw.low(s) <= 10
function main() -> Unit
  ()
end function
@test
function whole() -> Unit uses Assert.Check
  bind good <- Json.Value.Object(Map.fromList([Pair("low", Json.Value.Integer(0)), Pair("high", Json.Value.Integer(10))]))
  Assert.equal(actual: decodePerson(good), expected: Result.Ok(SpanRaw(low: 0, high: 10)))
  bind bad <- Json.Value.Object(Map.fromList([Pair("low", Json.Value.Integer(0)), Pair("high", Json.Value.Integer(11))]))
  Assert.equal(actual: decodePerson(bad), expected: Result.Error(Codec.ConversionError(path: [], expected: "refinement(s: SpanRaw) where SpanRaw.high(s) - SpanRaw.low(s) <= 10", found: "object", reason: "refinement not satisfied")))
end function
''')
        self.config_value['targets'][0]['type'] = 'People.W'
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_json_refined_containers_keys_and_preceding_binder_capture(self):
        # 欄 `value` は decode の引数と同じ名前だが、局所は欄の名前のまま `shadow` で引数を隠す。
        # 次の欄の束縛名 `valueSelf` は欄の局所とも引数ともぶつからないので、綴りを保つ。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  value: Integer
  high: refinement(valueSelf: Integer) where value <= valueSelf
  text: refinement(s: String) where String.characterCount(s) >= 1
  items: refinement(xs: List[Integer]) where List.length(xs) >= 1
end record
function main() -> Unit
  ()
end function
@test
function bounds() -> Unit uses Assert.Check
  bind good <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(5)), Pair("upper", Json.Value.Integer(6)), Pair("text", Json.Value.String("é")), Pair("items", Json.Value.Array([Json.Value.Integer(1)]))]))
  match decodePerson(good) with
    case Result.Error(_) -> Assert.equal(actual: false, expected: true)
    case Result.Ok(person) ->
      Assert.equal(actual: Person.value(person), expected: 5)
      Assert.equal(actual: Person.high(person), expected: 6)
      Assert.equal(actual: Person.text(person), expected: "é")
      Assert.equal(actual: Person.items(person), expected: [1])
      Assert.equal(actual: Result.andThen(r: encodePerson(person), f: decodePerson), expected: Result.Ok(person))
  end match
  bind bad <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(5)), Pair("upper", Json.Value.Integer(3)), Pair("text", Json.Value.String("")), Pair("items", Json.Value.Array([]))]))
  Assert.equal(actual: decodePerson(bad), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("upper")], expected: "refinement(valueSelf: Integer) where value <= valueSelf", found: "integer", reason: "refinement not satisfied")))
  bind emptyText <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(5)), Pair("upper", Json.Value.Integer(6)), Pair("text", Json.Value.String("")), Pair("items", Json.Value.Array([]))]))
  Assert.equal(actual: decodePerson(emptyText), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("text")], expected: "refinement(s: String) where 1 <= String.characterCount(s)", found: "string", reason: "refinement not satisfied")))
  bind emptyItems <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(5)), Pair("upper", Json.Value.Integer(6)), Pair("text", Json.Value.String("é")), Pair("items", Json.Value.Array([]))]))
  Assert.equal(actual: decodePerson(emptyItems), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("items")], expected: "refinement(xs: List[Integer]) where 1 <= List.length(xs)", found: "array", reason: "refinement not satisfied")))
end function
''')
        self.config_value['targets'][0]['json']['keys'] = {'high': 'upper'}
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_json_decode_locals_avoid_generated_names(self):
        # 欄の名前が、decode の引数（value）、生成器の局所（raw・error・original・deriveRaw）、
        # 別の欄の検査の束縛（low の lowResult）、生成した関数（derive_decodePerson_error）と
        # 同じでも、欄の局所は欄の名前のままにし、生成器の側の名前を選び直す。依存する欄の
        # expected には value・raw・low が改名されずに出る。生成した本文を読んで名前を確かめ、
        # 通常の check と test も通す。error と next は直前でない前の欄を読むので、在庫の
        # 番号の向き（0 が直前の欄）も確かめる。欄の名前に `record` は書けない（record の
        # 宣言の欄の位置で E0201）ので、生成器がその名前を選ぶことも無い。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  value: refinement(v: Integer) where 0 <= v
  raw: Integer
  error: refinement(e: Integer) where value <= e
  original: refinement(o: Integer) where raw <= o
  lowResult: Integer
  low: refinement(l: Integer) where 0 <= l
  deriveRaw: Integer
  derive_decodePerson_error: Integer
  next: refinement(n: Integer) where low <= n
end record
function main() -> Unit
  ()
end function
@test
function locals() -> Unit uses Assert.Check
  bind good <- Result.unwrapOr(r: Json.parse("{\\"value\\":1,\\"raw\\":2,\\"error\\":3,\\"original\\":4,\\"lowResult\\":5,\\"low\\":6,\\"deriveRaw\\":7,\\"derive_decodePerson_error\\":8,\\"next\\":9}"), fallback: Json.Value.Null)
  bind person <- Person(value: 1, raw: 2, error: 3, original: 4, lowResult: 5, low: 6, deriveRaw: 7, derive_decodePerson_error: 8, next: 9)
  Assert.equal(actual: decodePerson(good), expected: Result.Ok(person))
  Assert.equal(actual: Result.andThen(r: encodePerson(person), f: decodePerson), expected: Result.Ok(person))
  bind badError <- Result.unwrapOr(r: Json.parse("{\\"value\\":4,\\"raw\\":2,\\"error\\":3,\\"original\\":4,\\"lowResult\\":5,\\"low\\":6,\\"deriveRaw\\":7,\\"derive_decodePerson_error\\":8,\\"next\\":9}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(badError), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("error")], expected: "refinement(e: Integer) where value <= e", found: "integer", reason: "refinement not satisfied")))
  bind badOriginal <- Result.unwrapOr(r: Json.parse("{\\"value\\":1,\\"raw\\":5,\\"error\\":3,\\"original\\":4,\\"lowResult\\":5,\\"low\\":6,\\"deriveRaw\\":7,\\"derive_decodePerson_error\\":8,\\"next\\":9}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(badOriginal), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("original")], expected: "refinement(o: Integer) where raw <= o", found: "integer", reason: "refinement not satisfied")))
  bind badNext <- Result.unwrapOr(r: Json.parse("{\\"value\\":1,\\"raw\\":2,\\"error\\":3,\\"original\\":4,\\"lowResult\\":5,\\"low\\":6,\\"deriveRaw\\":7,\\"derive_decodePerson_error\\":8,\\"next\\":5}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(badNext), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("next")], expected: "refinement(n: Integer) where low <= n", found: "integer", reason: "refinement not satisfied")))
end function
''')
        self.install()
        body = self.source.read_text(encoding='utf-8')
        for line in ('function derive_decodePerson_errorSelf(error: Codec.ConversionError)',
                     'bind deriveInput <- value',
                     'bind deriveRawSelf <- derive_decodePerson_raw(deriveInput)',
                     'case Result.Error(errorSelf) -> derive_decodePerson_errorSelf(errorSelf)',
                     'case Result.Ok(rawSelf) ->',
                     'shadow value: refinement(v: Integer) where (0 <= v) <- valueChecked',
                     'bind raw: Integer <- Derive_decodePerson_Raw.raw(rawSelf)',
                     'match Json.get(value: deriveInput, k: "error") with',
                     'case Option.Some(originalSelf) -> Codec.kind(originalSelf)',
                     'bind error: refinement(e: Integer) where (value <= e) <- errorChecked',
                     'bind original: refinement(o: Integer) where (raw <= o) <- originalChecked',
                     'bind lowResult: Integer <- Derive_decodePerson_Raw.lowResult(rawSelf)',
                     'bind lowResultSelf: Result[refinement(l: Integer) where (0 <= l), Refinement.CheckError]',
                     'bind low: refinement(l: Integer) where (0 <= l) <- lowChecked',
                     'bind deriveRaw: Integer <- Derive_decodePerson_Raw.deriveRaw(rawSelf)',
                     'bind derive_decodePerson_error: Integer <- Derive_decodePerson_Raw.derive_decodePerson_error(rawSelf)',
                     'bind next: refinement(n: Integer) where (low <= n) <- nextChecked'):
            self.assertIn(line, body)
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()

    def test_json_refinement_reads_two_preceding_fields_asymmetrically(self):
        # 一つの述語で前の二つの欄を非対称に読む。在庫の番号（0 が直前の欄）を取り違えると、
        # a と b が入れ替わり、範囲の内の値が断られるか、expected の位置が入れ替わる。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  a: Integer
  b: Integer
  c: refinement(v: Integer) where a <= v and v <= b
end record
function main() -> Unit
  ()
end function
@test
function between() -> Unit uses Assert.Check
  bind inside <- Result.unwrapOr(r: Json.parse("{\\"a\\":1,\\"b\\":9,\\"c\\":5}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(inside), expected: Result.Ok(Person(a: 1, b: 9, c: 5)))
  bind below <- Result.unwrapOr(r: Json.parse("{\\"a\\":4,\\"b\\":9,\\"c\\":3}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(below), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("c")], expected: "refinement(v: Integer) where a <= v and v <= b", found: "integer", reason: "refinement not satisfied")))
  bind above <- Result.unwrapOr(r: Json.parse("{\\"a\\":1,\\"b\\":4,\\"c\\":5}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(above), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("c")], expected: "refinement(v: Integer) where a <= v and v <= b", found: "integer", reason: "refinement not satisfied")))
end function
''')
        self.install()
        self.assertIn('bind c: refinement(v: Integer) where ((a <= v) and (v <= b)) <- cChecked',
                      self.source.read_text(encoding='utf-8'))
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()

    def test_json_field_names_like_generated_locals_keep_expected_text(self):
        # 欄 raw・error が生成器の Raw の値とパターン変数と同じ名前でも、依存する欄の
        # expected は欄の名前で示す（refinement(e: Integer) where raw <= e）。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Clash
  raw: Integer
  error: refinement(e: Integer) where raw <= e
  low: Integer
  high: refinement(h: Integer) where low <= h
end record
function main() -> Unit
  ()
end function
@test
function messages() -> Unit uses Assert.Check
  bind bad1 <- Json.Value.Object(Map.fromList([Pair("raw", Json.Value.Integer(5)), Pair("error", Json.Value.Integer(3)), Pair("low", Json.Value.Integer(1)), Pair("high", Json.Value.Integer(2))]))
  Assert.equal(actual: decodeClash(bad1), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("error")], expected: "refinement(e: Integer) where raw <= e", found: "integer", reason: "refinement not satisfied")))
  bind bad2 <- Json.Value.Object(Map.fromList([Pair("raw", Json.Value.Integer(1)), Pair("error", Json.Value.Integer(3)), Pair("low", Json.Value.Integer(4)), Pair("high", Json.Value.Integer(2))]))
  Assert.equal(actual: decodeClash(bad2), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: "refinement(h: Integer) where low <= h", found: "integer", reason: "refinement not satisfied")))
end function
''')
        self.config_value['targets'][0].update(
            type='People.Clash', json={'encode': 'encodeClash', 'decode': 'decodeClash'})
        self.save_config()
        self.install()
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()

    def test_json_refinement_binder_named_like_the_decode_parameter(self):
        # 束縛名 `value` は、生成した decode の本体の中で引数 `value` と同じ名前になり、
        # E0341 で断られる。束縛名だけを `valueSelf` に改名し、前の欄の局所は欄の名前のままにする。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  low: Integer
  high: refinement(value: Integer) where low <= value
end record
function main() -> Unit
  ()
end function
@test
function binder() -> Unit uses Assert.Check
  bind good <- Result.unwrapOr(r: Json.parse("{\\"low\\":1,\\"high\\":2}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(good), expected: Result.Ok(Person(low: 1, high: 2)))
  bind bad <- Result.unwrapOr(r: Json.parse("{\\"low\\":3,\\"high\\":2}"), fallback: Json.Value.Null)
  Assert.equal(actual: decodePerson(bad), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: "refinement(valueSelf: Integer) where low <= valueSelf", found: "integer", reason: "refinement not satisfied")))
end function
''')
        self.install()
        self.assertIn('bind high: refinement(valueSelf: Integer) where (low <= valueSelf) <- highChecked',
                      self.source.read_text(encoding='utf-8'))
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()

    def test_json_refinement_binders_named_like_generated_locals_are_kept(self):
        # 束縛名が生成器の局所（raw）、前の欄の検査の束縛（lowResult）、改名した生成器の局所
        # （rawSelf）と同じでも、束縛名は関数の引数ではないので E0341 にならず、綴りを保つ。
        # 引数 `value` と同じ束縛名だけを改名し、改名した名前は欄の名前（valueSelf）も避ける。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record A
  x: refinement(raw: Integer) where 0 <= raw
end record
public record B
  low: refinement(l: Integer) where 0 <= l
  high: refinement(lowResult: Integer) where low <= lowResult
end record
public record D
  raw: Integer
  x: refinement(rawSelf: Integer) where raw <= rawSelf
end record
public record E
  valueSelf: Integer
  high: refinement(value: Integer) where valueSelf <= value
end record
function main() -> Unit
  ()
end function
@test
function messages() -> Unit uses Assert.Check
  bind a <- Json.Value.Object(Map.fromList([Pair("x", Json.Value.Integer(-1))]))
  Assert.equal(actual: decodeA(a), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("x")], expected: "refinement(raw: Integer) where 0 <= raw", found: "integer", reason: "refinement not satisfied")))
  bind b <- Json.Value.Object(Map.fromList([Pair("low", Json.Value.Integer(5)), Pair("high", Json.Value.Integer(2))]))
  Assert.equal(actual: decodeB(b), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: "refinement(lowResult: Integer) where low <= lowResult", found: "integer", reason: "refinement not satisfied")))
  bind d <- Json.Value.Object(Map.fromList([Pair("raw", Json.Value.Integer(5)), Pair("x", Json.Value.Integer(2))]))
  Assert.equal(actual: decodeD(d), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("x")], expected: "refinement(rawSelf: Integer) where raw <= rawSelf", found: "integer", reason: "refinement not satisfied")))
  bind e <- Json.Value.Object(Map.fromList([Pair("valueSelf", Json.Value.Integer(5)), Pair("high", Json.Value.Integer(2))]))
  Assert.equal(actual: decodeE(e), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: "refinement(valueSelfSelf: Integer) where valueSelf <= valueSelfSelf", found: "integer", reason: "refinement not satisfied")))
  bind good <- Json.Value.Object(Map.fromList([Pair("valueSelf", Json.Value.Integer(1)), Pair("high", Json.Value.Integer(2))]))
  Assert.equal(actual: decodeE(good), expected: Result.Ok(E(valueSelf: 1, high: 2)))
end function
''')
        base = self.config_value['targets'][0]
        self.config_value['targets'] = [
            {**base, 'type': f'People.{name}', 'region': name.lower(),
             'json': {'encode': f'encode{name}', 'decode': f'decode{name}'}}
            for name in ('A', 'B', 'D', 'E')]
        self.save_config()
        self.install()
        body = self.source.read_text(encoding='utf-8')
        for line in ('case Result.Ok(raw) ->',
                     'bind x: refinement(raw: Integer) where (0 <= raw) <- xChecked',
                     'bind high: refinement(lowResult: Integer) where (low <= lowResult) <- highChecked',
                     'case Result.Ok(rawSelf) ->',
                     'bind x: refinement(rawSelf: Integer) where (raw <= rawSelf) <- xChecked',
                     'bind high: refinement(valueSelfSelf: Integer) where (valueSelf <= valueSelfSelf) <- highChecked'):
            self.assertIn(line, body)
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()

    def test_json_whole_checks_after_a_value_field_report_the_input_kind(self):
        # 欄 `value` の束縛は引数 `value` を `shadow` で隠す。全体の述語と別名の型の検査の失敗の
        # found は、退避した引数（deriveInput）の JSON の種類を報告する。隠した欄の値を読むと
        # 型が合わず、生成したソースが検査を通らない。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Span
  value: refinement(v: Integer) where 0 <= v
  high: refinement(h: Integer) where value <= h
end record
public type W = refinement(s: Span) where Span.high(s) - Span.value(s) <= 10
function main() -> Unit
  ()
end function
@test
function whole() -> Unit uses Assert.Check
  bind good <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(0)), Pair("high", Json.Value.Integer(10))]))
  Assert.equal(actual: decodePerson(good), expected: Result.Ok(Span(value: 0, high: 10)))
  bind wide <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(0)), Pair("high", Json.Value.Integer(11))]))
  Assert.equal(actual: decodePerson(wide), expected: Result.Error(Codec.ConversionError(path: [], expected: "refinement(s: Span) where Span.high(s) - Span.value(s) <= 10", found: "object", reason: "refinement not satisfied")))
  bind low <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(5)), Pair("high", Json.Value.Integer(4))]))
  Assert.equal(actual: decodePerson(low), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("high")], expected: "refinement(h: Integer) where value <= h", found: "integer", reason: "refinement not satisfied")))
end function
''')
        self.config_value['targets'][0]['type'] = 'People.W'
        self.save_config()
        self.install()
        body = self.source.read_text(encoding='utf-8')
        self.assertIn('bind deriveInput <- value', body)
        self.assertIn('shadow value: refinement(v: Integer) where (0 <= v) <- valueChecked', body)
        self.assertIn('Codec.kind(deriveInput)', body)
        self.assertNotIn('Codec.kind(value)', body)
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()
        # 全体の述語（在庫の recordPredicate）も同じく退避した引数の種類を報告する。
        self.source.write_text('import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.Json\nimport Benitoite.Unofficial.Json.Codec\npublic record Person\n value: refinement(v: Integer) where 0 <= v\nend record\n')
        self.config_value['targets'][0]['type'] = 'People.Person'
        self.save_config()
        inv = derive.collect(self.root, self.config)
        target = inv['targets'][0]
        target['recordPredicate'] = {
            'tag': 'le', 'left': {'tag': 'field', 'record': 'People.Person',
                'constructor': 'People.Person', 'index': 0, 'sort': 'integer', 'of': {'tag': 'self'}},
            'right': {'tag': 'integer', 'value': '10'}}
        derive.validate_inventory(inv, self.root)
        generated = derive.generate(target, inv, derive.Imports({}, set(), inv['modules']))
        self.assertIn('Codec.kind(deriveInput)', generated.body)
        self.assertNotIn('Codec.kind(value)', generated.body)
        self.source.write_text(self.source.read_text() + generated.body + '''
function main() -> Unit
  ()
end function
@test
function whole() -> Unit uses Assert.Check
  bind invalid <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(11))]))
  Assert.equal(actual: decodePerson(invalid), expected: Result.Error(Codec.ConversionError(path: [], expected: "refinement(deriveWhole: Person) where Person.value(deriveWhole) <= 10", found: "object", reason: "refinement not satisfied")))
end function
''')
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())

    def test_json_generator_names_avoid_fields_named_like_them(self):
        # 欄 deriveInput・value・deriveRecord・deriveAlias と、全体の述語の deriveWhole・
        # deriveRecordChecked と同じ名前の欄があっても、欄の局所は欄の名前のままにし、生成器の
        # 側の名前に `Self` を付ける。
        self.source.write_text('''import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  value: refinement(v: Integer) where 0 <= v
  deriveInput: Integer
  deriveRecord: Integer
  deriveAlias: refinement(a: Integer) where value <= a
end record
public type W = refinement(p: Person) where Person.deriveAlias(p) - Person.value(p) <= 10
function main() -> Unit
  ()
end function
@test
function names() -> Unit uses Assert.Check
  bind good <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(1)), Pair("deriveInput", Json.Value.Integer(2)), Pair("deriveRecord", Json.Value.Integer(3)), Pair("deriveAlias", Json.Value.Integer(4))]))
  Assert.equal(actual: decodePerson(good), expected: Result.Ok(Person(value: 1, deriveInput: 2, deriveRecord: 3, deriveAlias: 4)))
  bind field <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(5)), Pair("deriveInput", Json.Value.Integer(2)), Pair("deriveRecord", Json.Value.Integer(3)), Pair("deriveAlias", Json.Value.Integer(4))]))
  Assert.equal(actual: decodePerson(field), expected: Result.Error(Codec.ConversionError(path: [Codec.PathPart.Field("deriveAlias")], expected: "refinement(a: Integer) where value <= a", found: "integer", reason: "refinement not satisfied")))
  bind wide <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(1)), Pair("deriveInput", Json.Value.Integer(2)), Pair("deriveRecord", Json.Value.Integer(3)), Pair("deriveAlias", Json.Value.Integer(12))]))
  Assert.equal(actual: decodePerson(wide), expected: Result.Error(Codec.ConversionError(path: [], expected: "refinement(p: Person) where Person.deriveAlias(p) - Person.value(p) <= 10", found: "object", reason: "refinement not satisfied")))
end function
''')
        self.config_value['targets'][0]['type'] = 'People.W'
        self.save_config()
        self.install()
        body = self.source.read_text(encoding='utf-8')
        for line in ('bind deriveInputSelf <- value',
                     'bind deriveInput: Integer <- ',
                     'bind deriveRecord: Integer <- ',
                     'bind deriveAlias: refinement(a: Integer) where (value <= a) <- deriveAliasChecked',
                     'bind deriveRecordSelf <- ',
                     'bind deriveAliasSelf: W <- deriveAliasSelfChecked',
                     'Codec.kind(deriveInputSelf)'):
            self.assertIn(line, body)
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())
        self.manager.check()
        # 全体の述語の束縛名と検査の束縛も、同じ名前の欄を避ける。
        self.source.write_text('import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.Json\nimport Benitoite.Unofficial.Json.Codec\npublic record Person\n value: refinement(v: Integer) where 0 <= v\n deriveInput: Integer\n deriveWhole: Integer\n deriveRecordChecked: Integer\n deriveRecord: Integer\nend record\n')
        self.config_value['targets'][0]['type'] = 'People.Person'
        self.save_config()
        inv = derive.collect(self.root, self.config)
        target = inv['targets'][0]
        target['recordPredicate'] = {
            'tag': 'le', 'left': {'tag': 'field', 'record': 'People.Person',
                'constructor': 'People.Person', 'index': 2, 'sort': 'integer', 'of': {'tag': 'self'}},
            'right': {'tag': 'integer', 'value': '10'}}
        derive.validate_inventory(inv, self.root)
        generated = derive.generate(target, inv, derive.Imports({}, set(), inv['modules']))
        for line in ('bind deriveInputSelf <- value', 'bind deriveRecordSelf <- ',
                     'bind deriveRecordCheckedSelf: refinement(deriveWholeSelf: Person) where ',
                     'Codec.kind(deriveInputSelf)'):
            self.assertIn(line, generated.body)
        self.source.write_text(self.source.read_text() + generated.body + '''
function main() -> Unit
  ()
end function
@test
function whole() -> Unit uses Assert.Check
  bind invalid <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(1)), Pair("deriveInput", Json.Value.Integer(2)), Pair("deriveWhole", Json.Value.Integer(11)), Pair("deriveRecordChecked", Json.Value.Integer(4)), Pair("deriveRecord", Json.Value.Integer(5))]))
  Assert.equal(actual: decodePerson(invalid), expected: Result.Error(Codec.ConversionError(path: [], expected: "refinement(deriveWholeSelf: Person) where Person.deriveWhole(deriveWholeSelf) <= 10", found: "object", reason: "refinement not satisfied")))
end function
''')
        self.normal('check')
        self.assertIn('1 passed', self.normal().stdout.decode())

    def test_json_record_predicate_without_refined_fields_is_checked(self):
        # 在庫の独立した入力。欄からの収集による検査と、全体の読取りを分離する。
        self.source.write_text('import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.Json\nimport Benitoite.Unofficial.Json.Codec\npublic record Person\n value: Integer\nend record\n')
        inv = derive.collect(self.root, self.config)
        target = inv['targets'][0]
        target['recordPredicate'] = {
            'tag': 'le', 'left': {'tag': 'field', 'record': 'People.Person',
                'constructor': 'People.Person', 'index': 0, 'sort': 'integer', 'of': {'tag': 'self'}},
            'right': {'tag': 'integer', 'value': '10'}}
        derive.validate_inventory(inv, self.root)
        imports = derive.Imports({}, set(), inv['modules'])
        generated = derive.generate(target, inv, imports)
        original = self.source.read_text()
        self.source.write_text(original + generated.body + '''
function main() -> Unit
  ()
end function
@test
function whole() -> Unit uses Assert.Check
  bind valid <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(10))]))
  Assert.equal(actual: decodePerson(valid), expected: Result.Ok(Person(value: 10)))
  bind invalid <- Json.Value.Object(Map.fromList([Pair("value", Json.Value.Integer(11))]))
  Assert.equal(actual: decodePerson(invalid), expected: Result.Error(Codec.ConversionError(path: [], expected: "refinement(deriveWhole: Person) where Person.value(deriveWhole) <= 10", found: "object", reason: "refinement not satisfied")))
end function
''')
        self.normal('check')
        self.normal()

    def test_json_unsupported_refinements_refuse_without_writes(self):
        for field in ('List[refinement(x: Integer) where x >= 0]', 'refinement(x: Float) where Float.isNaN(x)'):
            with self.subTest(field=field):
                self.source.write_text(f'public record Person\n value: {field}\nend record\n')
                before = self.files()
                with self.assertRaisesRegex(ValueError, 'derive.unsupported_refinement'):
                    self.preview()
                self.assertEqual(self.files(), before)

    # 一律のグラフ拒否が既存の単相カスタム変換まで狭める退行を検出する。
    # Json.Codec単体では生成対象の欄の置換を検査できない。
    def test_custom_whole_generic_field_keeps_existing_json_scope(self):
        self.source.write_text('''import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Box[T]
  value: T
end record
public record Person
  boxed: Box[Integer]
end record
public function encodeBox(value: Box[Integer]) -> Result[Json.Value, Codec.ConversionError]
  return Codec.encodeInteger(Box.value(value))
end function
public function decodeBox(value: Json.Value) -> Result[Box[Integer], Codec.ConversionError]
  bind decoded <- try Codec.decodeInteger(value)
  return Result.Ok(Box(value: decoded))
end function
function main() -> Unit
  ()
end function
@test
function roundtrip() -> Unit uses Assert.Check
  bind original <- Person(boxed: Box(value: 17))
  Assert.equal(actual: Result.andThen(r: encodePerson(original), f: decodePerson), expected: Result.Ok(original))
end function
''')
        self.config_value['targets'][0]['fields'] = {'boxed': {'encode': 'People.encodeBox', 'decode': 'People.decodeBox'}}
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_imports_preserve_module_doc(self):
        prefix = b'//! Keep this module explanation first.\n'
        self.source.write_bytes(prefix + self.source.read_bytes() + b'function main() -> Unit\n  ()\nend function\n')
        self.install()
        self.assertTrue(self.source.read_bytes().startswith(prefix))
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_two_level_records_containers_option_renaming_and_failure_order(self):
        self.source.write_text('''import Address as Place
import Benitoite.Unofficial.Json as J
import Benitoite.Unofficial.Json.Codec as C
public record Person
  name: String
  address: Place.Address
  nickname: Option[String]
  groups: List[Map[String, Integer]]
end record
function main() -> Unit
  ()
end function
@test
function conversions() -> Unit uses Assert.Check
  bind original <- Person(name: "é😀", address: Place.Address(city: "京都"), nickname: Option.Some("n"), groups: [Map.fromList([Pair("a", 1)])])
  Assert.equal(actual: Result.andThen(r: encodePerson(original), f: decodePerson), expected: Result.Ok(original))
  bind missing <- J.Value.Object(Map.fromList([Pair("display_name", J.Value.String("x")), Pair("address", J.Value.Object(Map.fromList([Pair("city", J.Value.String("京都"))]))), Pair("groups", J.Value.Array([]))]))
  bind expected <- Person(..original, name: "x", nickname: Option.None, groups: [])
  Assert.equal(actual: decodePerson(missing), expected: Result.Ok(expected))
  bind members <- Result.unwrapOr(r: C.decodeObject(missing), fallback: Map.empty())
  Assert.equal(actual: decodePerson(J.Value.Object(Map.set(m: members, k: "nickname", value: J.Value.Null))), expected: Result.Ok(expected))
  bind extra <- Map.set(m: Map.set(m: members, k: "z", value: J.Value.Null), k: "a", value: J.Value.Null)
  Assert.equal(actual: errorPath(decodePerson(J.Value.Object(extra))), expected: [C.PathPart.Key("a")])
  bind badName <- Map.set(m: extra, k: "display_name", value: J.Value.Integer(1))
  Assert.equal(actual: errorPath(decodePerson(J.Value.Object(badName))), expected: [C.PathPart.Field("display_name")])
  bind bothBad <- Map.set(m: badName, k: "address", value: J.Value.Null)
  Assert.equal(actual: errorPath(decodePerson(J.Value.Object(bothBad))), expected: [C.PathPart.Field("display_name")])
  Assert.equal(actual: errorPath(decodePerson(J.Value.Object(Map.remove(m: members, k: "display_name")))), expected: [C.PathPart.Field("display_name")])
  bind badAddress <- Map.set(m: extra, k: "address", value: J.Value.Object(Map.fromList([Pair("city", J.Value.Null)])))
  Assert.equal(actual: errorPath(decodePerson(J.Value.Object(badAddress))), expected: [C.PathPart.Field("address"), C.PathPart.Field("city")])
  bind badGroups <- Map.set(m: members, k: "groups", value: J.Value.Array([J.Value.Object(Map.fromList([Pair("z", J.Value.Null), Pair("a", J.Value.Float(1.0))]))]))
  Assert.equal(actual: errorPath(decodePerson(J.Value.Object(badGroups))), expected: [C.PathPart.Field("groups"), C.PathPart.Index(0), C.PathPart.Key("a")])
end function
function errorPath(result: Result[Person, C.ConversionError]) -> List[C.PathPart]
  return match result with
    case Result.Error(e) -> C.ConversionError.path(e)
    case Result.Ok(_) -> []
  end match
end function
''')
        address = self.root / 'Address.bnt'
        address.write_text('public record Address\n  city: String\nend record\n')
        target = self.config_value['targets'][0]
        target['json']['keys'] = {'name': 'display_name'}
        self.config_value['targets'].append({'source': 'Address.bnt', 'type': 'Address.Address',
            'region': 'address', 'json': {'encode': 'encodeAddress', 'decode': 'decodeAddress'}})
        self.save_config()
        self.install(expected_files=2)
        self.normal('check')
        self.normal()
        self.manager.check()
        second, _ = self.preview('second')
        self.assertEqual((second.parent / 'changes.diff').read_bytes(), b'')
        # Existing encode reads a subset of fields and still type-checks after
        # a new field is added. Normal check cannot replace derive check.
        address.write_text(address.read_text().replace('  city: String', '  city: String\n  postal: Option[String]'))
        self.normal('check', expected=2)  # the old decoder now lacks the new field
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()

    def test_ordinary_encode_can_stay_valid_after_field_added_but_check_detects_it(self):
        self.source.write_text('''import Benitoite.Unofficial.Json
public record Person
  name: String
end record
function main() -> Unit
  ()
end function
''')
        self.install()
        # Keep a separately copied old encoder as a normal handwritten function
        # after regeneration; it still ignores the newly added field.
        text = self.source.read_text()
        start = text.index('public function encodePerson')
        end = text.index('end function', start) + len('end function')
        old_encoder = text[start:end].replace('encodePerson', 'oldEncodePerson')
        self.source.write_text(text.replace('  name: String', '  name: String\n  age: Integer') + '\n' + old_encoder + '\n')
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()
        path, checksum = self.preview('new-field')
        self.manager.apply(path, checksum)
        self.normal('check')
        self.manager.check()
        self.config_value['targets'][0]['json']['keys'] = {'name': 'full_name'}
        self.save_config()
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()
        path, checksum = self.preview('new-key')
        self.manager.apply(path, checksum)
        self.normal('check')
        self.manager.check()

    def test_custom_whole_field_missing_and_literal_json_keys(self):
        self.source.write_text('''import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  number: Integer
  nested: Option[Option[String]]
end record
function main() -> Unit
  ()
end function
@test
function conversions() -> Unit uses Assert.Check
  bind original <- Person(number: 7, nested: Option.Some(Option.None))
  Assert.equal(actual: Result.andThen(r: encodePerson(original), f: decodePerson), expected: Result.Ok(original))
  Assert.equal(actual: decodePerson(Json.Value.Object(Map.empty())), expected: Result.Ok(Person(number: 7, nested: Option.Some(Option.None))))
  bind bad <- Json.Value.Object(Map.fromList([Pair("number", Json.Value.Boolean(true))]))
  Assert.equal(actual: Result.isError(decodePerson(bad)), expected: true)
end function
''')
        (self.root / 'Custom.bnt').write_text('''import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public function encodeNumber(n: Integer) -> Result[Json.Value, Codec.ConversionError]
  return Codec.encodeString(Integer.toString(n))
end function
public function decodeNumber(input: Json.Value) -> Result[Integer, Codec.ConversionError]
  bind text <- try Codec.decodeString(input)
  return Option.okOr(o: Integer.parse(text), error: Codec.error(expected: "decimal", found: "string", reason: "invalid number"))
end function
public function defaultNumber() -> Result[Integer, Codec.ConversionError]
  return Result.Ok(7)
end function
public function encodeNested(nested: Option[Option[String]]) -> Result[Json.Value, Codec.ConversionError]
  return match nested with
    case Option.None -> Result.Ok(Json.Value.Null)
    case Option.Some(Option.None) -> Result.Ok(Json.Value.Array([]))
    case Option.Some(Option.Some(text)) -> Result.Ok(Json.Value.Array([Json.Value.String(text)]))
  end match
end function
public function decodeNested(input: Json.Value) -> Result[Option[Option[String]], Codec.ConversionError]
  return match input with
    case Json.Value.Null -> Result.Ok(Option.None)
    case Json.Value.Array([]) -> Result.Ok(Option.Some(Option.None))
    case Json.Value.Array([Json.Value.String(text)]) -> Result.Ok(Option.Some(Option.Some(text)))
    case _ -> Result.Error(Codec.error(expected: "nested option", found: Codec.kind(input), reason: "invalid representation"))
  end match
end function
public function defaultNested() -> Result[Option[Option[String]], Codec.ConversionError]
  return Result.Ok(Option.Some(Option.None))
end function
''')
        target = self.config_value['targets'][0]
        target['json']['keys'] = {'nested': '${literal}\x00\b\f\n\r\t"\\日本語\u202e'}
        target['fields'] = {
            'number': {'encode': 'Custom.encodeNumber', 'decode': 'Custom.decodeNumber', 'decodeMissing': 'Custom.defaultNumber'},
            'nested': {'encode': 'Custom.encodeNested', 'decode': 'Custom.decodeNested', 'decodeMissing': 'Custom.defaultNested'}}
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()
        # Changing a custom signature, while retaining its body, invalidates
        # generation before any source/artifact write.
        custom = self.root / 'Custom.bnt'
        custom.write_text(custom.read_text().replace('encodeNumber(n: Integer)', 'encodeNumber(n: String)'))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'custom encode must be pure'):
            self.preview('bad-custom')
        self.assertEqual(self.files(), before)

    def test_unsupported_lossy_missing_dependency_and_wrong_custom_signatures(self):
        for annotation, explanation in [
            ('Option[Option[String]]', 'nested Option'),
            ('List[Option[Option[Integer]]]', 'nested Option'),
            ('Json.Value', 'unsupported JSON field type'),
            ('Character', 'unsupported JSON field type'),
            ('Map[Integer, String]', 'unsupported JSON field type'),
            ('Pair[String, Integer]', 'unsupported JSON field type'),
        ]:
            with self.subTest(annotation=annotation):
                self.source.write_text('import Benitoite.Unofficial.Json\npublic record Person\n  name: ' + annotation + '\nend record\n')
                before = self.files()
                with self.assertRaisesRegex(ValueError, explanation):
                    self.preview('unsupported')
                self.assertEqual(self.files(), before)
        self.source.write_text('import Address\npublic record Person\n  name: Address.Address\nend record\n')
        (self.root / 'Address.bnt').write_text('public record Address\n  city: String\nend record\n')
        with self.assertRaisesRegex(ValueError, 'requires a JSON target'):
            self.preview('missing-dependency')
        self.source.write_text('''import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec
public record Person
  name: String
end record
public function enc(value: String) -> Result[Json.Value, Codec.ConversionError]
  return Codec.encodeString(value)
end function
public function dec(value: Json.Value) -> Result[String, Codec.ConversionError]
  return Codec.decodeString(value)
end function
''')
        original = self.source.read_text().replace('public record Person\n  name: String\nend record\n', '')
        custom = self.root / 'Custom.bnt'
        self.source.write_text('import Custom\npublic record Person\n  name: String\nend record\n')
        self.config_value['targets'][0]['fields'] = {'name': {'encode': 'Custom.enc', 'decode': 'Custom.dec'}}
        self.save_config()
        custom_error = 'custom .*must be pure'
        for old, new, explanation in [
            ('enc(value: String)', 'enc(value: Integer)', custom_error),
            ('-> Result[Json.Value, Codec.ConversionError]', '-> Result[String, Codec.ConversionError]', custom_error),
            ('-> Result[String, Codec.ConversionError]', '-> Result[String, Codec.ConversionError] uses IO.All', custom_error),
            ('enc(value: String)', 'enc[T](value: String)', custom_error),
            # Contract: file-level uses in a separate callback module must be
            # merged into its signature and rejected as impure before writes.
            # Individual uses rows cannot catch a regression that drops this
            # merge. The real inventory/preview boundary needs no test-only API.
            ('public function', 'uses Log\npublic function', custom_error),
        ]:
            with self.subTest(change=new):
                custom.write_text(original.replace(old, new, 1))
                before = self.files()
                with self.assertRaisesRegex(ValueError, explanation):
                    self.preview('bad-signature')
                self.assertEqual(self.files(), before)


# 作成時の関門: preview/apply で生成した関数を本物の check/test から検査する。
# ライブラリ単体では生成時の接続・カスタム署名・依存の誤りを検出できない。
# コンパイラの内部の段は代用しない。
class PropertyGeneration(Project, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.config_value['targets'][0].pop('json')
        self.config_value['targets'][0]['property'] = {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)

    def normal(self, command='test', expected=0):
        result = subprocess.run([derive.BENITOITE, command, self.source], capture_output=True)
        self.assertEqual(result.returncode, expected, result.stderr.decode() + result.stdout.decode())
        return result

    def test_independent_refinements_generate_checked_values_at_zero_size(self):
        # 標準の生成器の試験と異なり、在庫からの境界の抽出と生成した本体を通す。
        # Lean: Property の新しい関数は合成表の外。通常の本体と篩の検査を使う。
        self.source.write_text('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Unofficial.IO.Random
public type Small = refinement(x: Integer) where -2 <= x
public record Person
  bounded: refinement(v: Integer) where -3 < v and v < 5
  natural: refinement(v: Integer) where v >= 0
  fixed: refinement(v: Integer) where v = 7
  negative: refinement(v: Integer) where v <= -5
  items: refinement(xs: List[Integer]) where 2 <= List.length(xs) and List.length(xs) <= 4
  nonempty: refinement(xs: List[Integer]) where 0 < List.length(xs)
  text: refinement(s: String) where 1 <= String.characterCount(s) and String.characterCount(s) <= 3
  fixedText: refinement(s: String) where String.characterCount(s) = 2
  layered: refinement(v: Small) where v < 1
  emptyItems: refinement(xs: List[Integer]) where List.length(xs) = 0
  emptyText: refinement(s: String) where String.characterCount(s) = 0
end record
function main() -> Unit
  ()
end function
function obeys(value: Person) -> Result[Unit, String]
  if Person.layered(value) < -2 or 1 <= Person.layered(value) or List.length(Person.emptyItems(value)) <> 0 or String.characterCount(Person.emptyText(value)) <> 0 then
    return Result.Error("layered or zero bound violated")
  end if
  if -3 < Person.bounded(value) and Person.bounded(value) < 5 and Person.natural(value) >= 0 and Person.fixed(value) = 7 and Person.negative(value) <= -5 and 2 <= List.length(Person.items(value)) and List.length(Person.items(value)) <= 4 and 0 < List.length(Person.nonempty(value)) and 1 <= String.characterCount(Person.text(value)) and String.characterCount(Person.text(value)) <= 3 and String.characterCount(Person.fixedText(value)) = 2 then
    return Result.Ok(())
  end if
  return Result.Error("generated value violates a bound")
end function
@test
function generatedRefinements() -> Unit uses Assert.Check
  bind run <- P.Gen.run(genPerson())
  bind zero <- Pair.first(run(generator: Random.fromSeed(17), size: 0))
  Assert.equal(actual: obeys(zero), expected: Result.Ok(()))
  Assert.equal(actual: List.length(Person.items(zero)), expected: 2)
  Assert.equal(actual: List.length(Person.nonempty(zero)), expected: 1)
  Assert.equal(actual: String.characterCount(Person.text(zero)), expected: 1)
  Assert.equal(actual: String.characterCount(Person.fixedText(zero)), expected: 2)
  bind config <- P.Config(seed: 17, trials: 40, size: 6, maxShrinks: 0, maxShrinkWork: 100)
  Assert.equal(actual: P.check(config: config, gen: genPerson(), shrinker: shrinkPerson(), property: obeys), expected: Result.Ok(()))
end function
''')
        self.install()
        self.normal('check')
        self.assertIn(b'1 passed', self.normal().stdout)
        self.manager.check()
        second, _ = self.preview('second')
        self.assertEqual((second.parent / 'changes.diff').read_bytes(), b'')

    def test_refined_shrink_candidates_keep_all_fields_and_work_budget(self):
        # 標準のアダプタだけでは、生成した欄の更新と検査の接続を確かめられない。
        self.source.write_text('''import Benitoite.Unofficial.Test.Property as P
public type Positive = refinement(x: Integer) where 3 <= x
public record Person
  positive: refinement(x: Positive) where x <= 12
  negative: refinement(x: Integer) where -12 <= x and x <= -3
  fixed: refinement(x: Integer) where x = 7
  items: refinement(xs: List[Integer]) where 2 <= List.length(xs) and List.length(xs) <= 3
  nonempty: refinement(xs: List[Integer]) where 0 < List.length(xs)
  text: refinement(s: String) where 2 <= String.characterCount(s) and String.characterCount(s) <= 3
end record
function main() -> Unit
  ()
end function
function collect(steps: P.ShrinkStep[Person], acc: List[Person]) -> List[Person]
  return match steps with
    case P.ShrinkStep.Done -> acc
    case P.ShrinkStep.Skip(next) -> collect(steps: next(), acc: acc)
    case P.ShrinkStep.Yield(value, next) -> collect(steps: next(), acc: List.append(xs: acc, x: value))
  end match
end function
function changed(value: Boolean) -> Boolean
  return value
end function
function obeys(value: Person) -> Boolean
  return 3 <= Person.positive(value) and Person.positive(value) <= 12 and -12 <= Person.negative(value) and Person.negative(value) <= -3 and Person.fixed(value) = 7 and 2 <= List.length(Person.items(value)) and List.length(Person.items(value)) <= 3 and 0 < List.length(Person.nonempty(value)) and 2 <= String.characterCount(Person.text(value)) and String.characterCount(Person.text(value)) <= 3
end function
@test
function shrunkRefinements() -> Unit uses Assert.Check
  bind items: refinement(xs: List[Integer]) where 2 <= List.length(xs) and List.length(xs) <= 3 <- [8, 4, 2]
  bind nonempty: refinement(xs: List[Integer]) where 0 < List.length(xs) <- [8]
  bind text: refinement(s: String) where 2 <= String.characterCount(s) and String.characterCount(s) <= 3 <- "é😀a"
  bind original <- Person(positive: 12, negative: -12, fixed: 7, items: items, nonempty: nonempty, text: text)
  bind candidates <- collect(steps: P.Shrinker.candidates(shrinkPerson())(original), acc: [])
  Assert.equal(actual: List.isEmpty(candidates), expected: false)
  Assert.equal(actual: List.all(xs: candidates, p: obeys), expected: true)
  Assert.equal(actual: List.any(xs: candidates, p: lambda(value) return Person.positive(value) = 6 end lambda), expected: true)
  Assert.equal(actual: List.any(xs: candidates, p: lambda(value) return Person.negative(value) = -6 end lambda), expected: true)
  Assert.equal(actual: List.all(xs: candidates, p: lambda(value)
    bind changes <- [Person.positive(value) <> 12, Person.negative(value) <> -12, Person.fixed(value) <> 7, Person.items(value) <> [8, 4, 2], Person.nonempty(value) <> [8], Person.text(value) <> "é😀a"]
    return List.length(List.filter(xs: changes, p: changed)) = 1
  end lambda), expected: true)
  bind config <- P.Config(seed: 0, trials: 1, size: 0, maxShrinks: 100, maxShrinkWork: 3)
  bind result <- P.check(config: config, gen: P.constant(original), shrinker: shrinkPerson(), property: lambda(value)
    if not obeys(value) then return Result.Error(Integer.toString(1 div 0)) end if
    return Result.Error("fails")
  end lambda)
  Assert.equal(actual: match result with
    case Result.Error(P.CheckFailure.Falsified(failure)) -> P.Counterexample.shrinkWork(failure) = 3 and P.Counterexample.shrinks(failure) = 0 and P.Counterexample.limitReached(failure) and obeys(P.Counterexample.reduced(failure))
    case _ -> false
  end match, expected: true)
end function
''')
        self.install()
        self.normal('check')
        self.assertIn(b'1 passed', self.normal().stdout)
        self.manager.check()

    def test_refined_dependency_generation(self):
        self.source.write_text('''import Benitoite.Unofficial.Test.Property as P
public record Detail
  value: refinement(x: Integer) where x >= 0
end record
public record Person
  detail: Detail
end record
function main() -> Unit
  ()
end function
@test
function generatedDependency() -> Unit uses Assert.Check
  bind config <- P.Config(seed: 42, trials: 20, size: 3, maxShrinks: 0, maxShrinkWork: 100)
  bind result <- P.check(config: config, gen: genPerson(), shrinker: shrinkPerson(), property: lambda(value)
    return if Detail.value(Person.detail(value)) >= 0 then Result.Ok(()) else Result.Error("negative") end if
  end lambda)
  Assert.equal(actual: result, expected: Result.Ok(()))
end function
''')
        self.config_value['targets'].append({
            'source': 'People.bnt', 'type': 'People.Detail', 'region': 'detail',
            'property': {'generator': 'genDetail', 'shrinker': 'shrinkDetail'}})
        self.save_config()
        self.install()
        self.normal('check')
        self.assertIn(b'1 passed', self.normal().stdout)
        self.manager.check()

    def test_empty_and_unsupported_refinements_refuse_without_writes(self):
        # 拒否の期待は区間の空性・対応範囲から決め、出力から写さない。
        rows = [
            ('empty-integer', 'n: refinement(x: Integer) where x < 1 and 1 <= x', 'derive.empty_refinement'),
            ('strict-maximum', 'n: refinement(x: Integer) where x > 9223372036854775807', 'derive.empty_refinement'),
            ('strict-minimum', 'n: refinement(x: Integer) where x < -9223372036854775808', 'derive.empty_refinement'),
            ('empty-list', 'items: refinement(xs: List[Integer]) where List.length(xs) < 0', 'derive.empty_refinement'),
            ('empty-string', 'text: refinement(s: String) where String.characterCount(s) < 0', 'derive.empty_refinement'),
            ('preceding-field', 'low: Integer\n high: refinement(x: Integer) where low <= x', 'derive.unsupported_refinement'),
            ('disjunction', 'n: refinement(x: Integer) where x = 0 or x = 2', 'derive.unsupported_refinement'),
            ('not-equal', 'n: refinement(x: Integer) where x <> 0', 'derive.unsupported_refinement'),
            ('byte-length', 'text: refinement(s: String) where 1 <= String.byteLength(s)', 'derive.unsupported_refinement'),
            ('inner-refinement', 'items: List[refinement(x: Integer) where 0 <= x]', 'derive.unsupported_refinement'),
        ]
        for label, fields, error in rows:
            with self.subTest(label=label):
                self.source.write_text('public record Person\n ' + fields + '\nend record\n')
                before = self.files()
                for operation in (self.preview, self.manager.check):
                    with self.assertRaisesRegex(ValueError, error):
                        operation()
                    self.assertEqual(self.files(), before)

    def test_field_order_state_size_custom_functions_and_one_field_shrinks(self):
        self.source.write_text('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Unofficial.IO.Random
public record Person
  first: Integer
  second: Integer
  sizeSeen: Integer
end record
public function draw() -> P.Gen[Integer]
  return P.Gen(run: lambda(generator, size) return Random.nextInteger(generator: generator, low: 0, high: 1000000) end lambda)
end function
public function sizes() -> P.Gen[Integer]
  return P.Gen(run: lambda(generator, size) return Pair(size, generator) end lambda)
end function
public function halves() -> P.Shrinker[Integer]
  return P.Shrinker(candidates: lambda(value) return if value = 0 then P.ShrinkStep.Done else P.ShrinkStep.Yield(0, lambda() return P.ShrinkStep.Yield(value div 2, lambda() return P.ShrinkStep.Done end lambda) end lambda) end if end lambda)
end function
function main() -> Unit
  ()
end function
function collect[T](steps: P.ShrinkStep[T], acc: List[T]) -> List[T]
  return match steps with
    case P.ShrinkStep.Done -> acc
    case P.ShrinkStep.Skip(next) -> collect(steps: next(), acc: acc)
    case P.ShrinkStep.Yield(value, next) -> collect(steps: next(), acc: List.append(xs: acc, x: value))
  end match
end function
@test
function generatedContracts() -> Unit uses Assert.Check
  bind initial <- Random.fromSeed(17)
  bind one <- Random.nextInteger(generator: initial, low: 0, high: 1000000)
  bind two <- Random.nextInteger(generator: Pair.second(one), low: 0, high: 1000000)
  bind next <- Random.nextInteger(generator: Pair.second(two), low: 0, high: 1000000)
  bind run <- P.Gen.run(genPerson())
  bind actual <- run(generator: initial, size: 7)
  Assert.equal(actual: Pair.first(actual), expected: Person(first: Pair.first(one), second: Pair.first(two), sizeSeen: 7))
  Assert.equal(actual: Pair.first(Random.nextInteger(generator: Pair.second(actual), low: 0, high: 1000000)), expected: Pair.first(next))
  Assert.equal(actual: Pair.first(run(generator: Random.fromSeed(17), size: 7)), expected: Pair.first(actual))
  Assert.equal(actual: Person.sizeSeen(Pair.first(run(generator: initial, size: 0))), expected: 0)
  bind shrink <- lambda(value) return collect(steps: P.Shrinker.candidates(shrinkPerson())(value), acc: []) end lambda
  Assert.equal(actual: shrink(Person(first: 8, second: 4, sizeSeen: 6)), expected: [Person(first: 0, second: 4, sizeSeen: 6), Person(first: 4, second: 4, sizeSeen: 6), Person(first: 8, second: 0, sizeSeen: 6), Person(first: 8, second: 2, sizeSeen: 6), Person(first: 8, second: 4, sizeSeen: 0), Person(first: 8, second: 4, sizeSeen: 3)])
  Assert.equal(actual: shrink(Person(first: 0, second: 0, sizeSeen: 0)), expected: [])
  bind config <- P.Config(seed: 17, trials: 3, size: 7, maxShrinks: 3, maxShrinkWork: 10000)
  bind failure <- P.check(config: config, gen: genPerson(), shrinker: shrinkPerson(), property: lambda(value) return Result.Error("fails") end lambda)
  Assert.equal(actual: failure, expected: P.check(config: config, gen: genPerson(), shrinker: shrinkPerson(), property: lambda(value) return Result.Error("fails") end lambda))
  match failure with
    case Result.Error(P.CheckFailure.Falsified(example)) ->
      Assert.equal(actual: P.Counterexample.original(example), expected: Pair.first(actual))
      Assert.equal(actual: P.Counterexample.reduced(example), expected: Person(first: 0, second: 0, sizeSeen: 0))
      Assert.equal(actual: P.Counterexample.shrinks(example), expected: 3)
    case _ -> Assert.fail("expected a generated counterexample")
  end match
end function
''')
        self.config_value['targets'][0]['fields'] = {
            name: {'gen': 'People.' + gen, 'shrink': 'People.halves'}
            for name, gen in [('first', 'draw'), ('second', 'draw'), ('sizeSeen', 'sizes')]}
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()
        second, _ = self.preview('second')
        self.assertEqual((second.parent / 'changes.diff').read_bytes(), b'')
        # 設定と構造は別々に検査し、もう一方の不一致で通る負の例にしない。
        self.config_value['targets'][0]['fields']['sizeSeen']['gen'] = 'People.draw'
        self.save_config()
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()
        self.config_value['targets'][0]['fields']['sizeSeen']['gen'] = 'People.sizes'
        self.save_config()
        self.manager.check()
        self.source.write_text(self.source.read_text().replace('  sizeSeen: Integer', '  sizeSeen: Integer\n  added: Boolean'))
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()

    def test_json_and_property_two_modules_all_basic_types_and_containers(self):
        # 保存した例そのものを生成入力にし、基本型と容器の実行結果も確かめる。
        # 写すソースは例の設定の対象から読み、例に対象を足しても名前の決め打ちを直さずに済むようにする。
        examples = Path(derive.__file__).parent / 'examples'
        bundled_config = json.loads((examples / 'derive.json').read_bytes())
        sources = sorted({target['source'] for target in bundled_config['targets']})
        for name in (*sources, 'derive.json', 'derive.generated.json'):
            (self.root / name).write_bytes((examples / name).read_bytes())
        # 同じ例の生成・照合を、範囲付きの標準署名を読むimportのある入力で守る。
        self.source.write_text(self.source.read_text().replace('import Address\n',
            'import Address\nimport Benitoite.Unofficial.IO.File\n'
            'import Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.Network.Http\n'))
        self.source.write_text(self.source.read_text() + '''
@test
function generatedBasics() -> Unit uses Assert.Check
  bind run <- Property.Gen.run(genPerson())
  bind empty <- Pair.first(run(generator: Random.fromSeed(1), size: 0))
  Assert.equal(actual: Person.displayName(empty), expected: "")
  Assert.equal(actual: Address.Address.city(Person.address(empty)), expected: "")
  Assert.equal(actual: Person.scores(empty), expected: [])
  bind samples <- List.map(xs: List.range(start: 0, stop: 80), f: lambda(value) return Pair.first(run(generator: Random.fromSeed(value), size: 0)) end lambda)
  bind integers <- List.map(xs: samples, f: Person.count)
  Assert.equal(actual: List.contains(xs: integers, x: -9223372036854775808) and List.contains(xs: integers, x: 9223372036854775807), expected: true)
  bind booleans <- List.map(xs: samples, f: Person.active)
  Assert.equal(actual: List.contains(xs: booleans, x: true) and List.contains(xs: booleans, x: false), expected: true)
end function
''')
        # 保存した記録は今の版の承認であり、そのまま照合を通る。
        bundled = json.loads(self.manager.record.read_bytes())
        self.assertEqual((bundled['version'], bundled['inventoryVersion'], bundled['hashVersion'],
                          bundled['generatorVersion']),
                         (3, derive.INVENTORY_VERSION, derive.HASH_VERSION, derive.GENERATOR_VERSION))
        self.manager.check()
        # 同じ記録を前の版（inventory・hash 4）の承認に戻す。本文と意味のハッシュが同じでも、
        # 旧い承認を新しい版の承認として使わず、移行の再確認を省かない。
        old = {**bundled, 'inventoryVersion': 4, 'hashVersion': 4,
               'generatorVersion': '3.1.0-syntax-batch5'}
        self.manager.record.write_text(json.dumps(old))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'derive.migration_required'):
            self.manager.check()
        self.assertEqual(self.files(), before)
        preview, checksum = self.preview('bundled')
        migration = json.loads(preview.read_bytes())['migration']
        self.assertEqual(migration['previousRecord'], old)
        self.assertFalse(migration['semanticHashesComparable'])
        self.assertEqual((preview.parent / 'changes.diff').read_bytes(), b'')
        self.assertEqual(self.manager.apply(preview, checksum), 0)
        self.manager.check()
        self.normal('check')
        self.normal()
        path, _ = self.preview()
        plan = json.loads(path.read_bytes())
        self.assertEqual(plan['recordAfter']['version'], 3)
        self.assertEqual((path.parent / 'changes.diff').read_bytes(), b'')
        self.assertEqual(json.loads(self.manager.record.read_bytes())['version'], 3)

    def test_generated_shrinker_defers_later_factories_and_continuations(self):
        self.source.write_text('''import Benitoite.Unofficial.Test.Property
public record Person
  first: Integer
  later: Character
end record
public function charGen() -> Property.Gen[Character]
  return Property.constant('x')
end function
public function charShrink() -> Property.Shrinker[Character]
  bind never <- 1 div 0
  return Property.Shrinker(candidates: lambda(value) return Property.ShrinkStep.Done end lambda)
end function
function main() -> Unit
  ()
end function
@test
function deferredFactories() -> Unit uses Assert.Check
  bind shrinker <- shrinkPerson()
  bind config <- Property.Config(seed: 1, trials: 1, size: 0, maxShrinks: 1, maxShrinkWork: 2)
  bind initial <- Person(first: 8, later: 'x')
  bind result <- Property.check(config: config, gen: Property.constant(initial), shrinker: shrinker, property: lambda(value) return Result.Error("original") end lambda)
  match result with
    case Result.Error(Property.CheckFailure.Falsified(example)) ->
      Assert.equal(actual: Property.Counterexample.shrinkWork(example), expected: 2)
      Assert.equal(actual: Property.Counterexample.shrinks(example), expected: 0)
      Assert.equal(actual: Property.Counterexample.reduced(example), expected: initial)
      Assert.equal(actual: Property.Counterexample.limitReached(example), expected: true)
    case _ -> Assert.fail("expected an untried generated candidate")
  end match
end function
''')
        self.config_value['targets'][0]['fields'] = {'later': {'gen': 'People.charGen', 'shrink': 'People.charShrink'}}
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_property_only_nested_option_private_record_and_custom_unsupported_field(self):
        self.source.write_text('''import Benitoite.Unofficial.Test.Property
record Person
  nested: Option[Option[Boolean]]
  custom: Character
end record
public function charGen() -> Property.Gen[Character]
  return Property.constant('x')
end function
public function charShrink() -> Property.Shrinker[Character]
  return Property.Shrinker(candidates: lambda(value) return Property.ShrinkStep.Done end lambda)
end function
function main() -> Unit
  ()
end function
function collect[T](steps: Property.ShrinkStep[T], acc: List[T]) -> List[T]
  return match steps with
    case Property.ShrinkStep.Done -> acc
    case Property.ShrinkStep.Skip(next) -> collect(steps: next(), acc: acc)
    case Property.ShrinkStep.Yield(value, next) -> collect(steps: next(), acc: List.append(xs: acc, x: value))
  end match
end function
@test
function propertyOnly() -> Unit uses Assert.Check
  bind run <- Property.Gen.run(genPerson())
  Assert.equal(actual: Person.custom(Pair.first(run(generator: Random.fromSeed(1), size: 0))), expected: 'x')
  bind shrink <- lambda(value) return collect(steps: Property.Shrinker.candidates(shrinkPerson())(value), acc: []) end lambda
  Assert.equal(actual: shrink(Person(nested: Option.Some(Option.Some(true)), custom: 'x')), expected: [Person(nested: Option.None, custom: 'x'), Person(nested: Option.Some(Option.None), custom: 'x'), Person(nested: Option.Some(Option.Some(false)), custom: 'x')])
end function
''')
        self.config_value['targets'][0]['fields'] = {'custom': {'gen': 'People.charGen', 'shrink': 'People.charShrink'}}
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_unsupported_dependencies_and_custom_signatures_refuse_before_artifacts(self):
        for annotation in ('Character', 'Pair[String, Integer]', 'Map[Integer, String]'):
            with self.subTest(annotation=annotation):
                self.source.write_text('public record Person\n  name: ' + annotation + '\nend record\n')
                before = self.files()
                with self.assertRaisesRegex(ValueError, 'unsupported Property field type'):
                    self.preview('unsupported')
                self.assertEqual(self.files(), before)
        self.source.write_text('import Address\npublic record Person\n  name: Address.Address\nend record\n')
        (self.root / 'Address.bnt').write_text('public record Address\n  city: String\nend record\n')
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'requires a Property target'):
            self.preview('missing')
        self.assertEqual(self.files(), before)
        original = '''import Benitoite.Unofficial.Test.Property
public record Person
  name: String
end record
public function customGen() -> Property.Gen[String]
  return Property.constant("")
end function
public function customShrink() -> Property.Shrinker[String]
  return Property.shrinkString()
end function
'''
        original = original.replace('public record Person\n  name: String\nend record\n', '')
        custom = self.root / 'Custom.bnt'
        self.source.write_text('import Custom\npublic record Person\n  name: String\nend record\n')
        self.config_value['targets'][0]['fields'] = {'name': {'gen': 'Custom.customGen', 'shrink': 'Custom.customShrink'}}
        self.save_config()
        custom_error = 'custom .*must be pure and monomorphic'
        for old, new, explanation in [
            ('customGen()', 'customGen(value: Integer)', custom_error),
            ('-> Property.Gen[String]', '-> Property.Gen[Integer]', custom_error),
            ('-> Property.Shrinker[String]', '-> Property.Shrinker[Integer]', custom_error),
            ('-> Property.Gen[String]', '-> Property.Gen[String] uses IO.All', custom_error),
            ('customGen()', 'customGen[T]()', custom_error),
            # Contract: file-level uses in a separate callback module must be
            # merged into its signature and rejected as impure before writes.
            # Individual uses rows cannot catch a regression that drops this
            # merge. The real inventory/preview boundary needs no test-only API.
            ('public function', 'uses Log\npublic function', custom_error),
        ]:
            with self.subTest(change=new):
                custom.write_text(original.replace(old, new, 1))
                before = self.files()
                with self.assertRaisesRegex(ValueError, explanation):
                    self.preview('custom')
                self.assertEqual(self.files(), before)


class FiniteBases(unittest.TestCase):
    # 作成時の関門: 在庫の木から求める有限基底と成分内の費用を守る。
    # 既存のCLI試験は篩を生成前に拒否するため、長さの下限の無視や
    # 篩の基を辺から落とす退行に届かない。本番のグラフを直接使う。
    def test_refined_container_finite_bases(self):
        def application(name, *arguments):
            return {'tag': 'application', 'head': {'tag': 'named', 'name': name},
                    'arguments': list(arguments), 'ix': {'fixed': 'top'}}

        def sequence(child):
            return application('Benitoite.List.List', child)

        def optional(child):
            return application('Benitoite.Option.Option', child)

        def integer(value):
            return {'tag': 'integer', 'value': str(value)}

        length = {'tag': 'measure', 'measure': 'listLength', 'of': {'tag': 'self'}}

        def relation(tag, left, right, **extra):
            return {'tag': tag, 'left': left, 'right': right, **extra}

        def refined(base, predicate):
            return {'tag': 'refined', 'base': base, 'binder': 'xs', 'predicate': predicate}

        node, tree = application('People.Node'), application('People.Tree')
        pair, leaf = application('People.Pair2'), application('People.Leaf')
        parameter = {'tag': 'parameter', 'index': 0}
        positive = relation('lt', integer(0), length)
        two = relation('le', integer(2), length)
        upper = relation('le', length, integer(3))
        conjunction = relation('and', two, upper)
        # 期待は節点の数から手で求める。Pair2 と Leaf は同じ成分であり、
        # Leaf の Option は空にできるので葉は1、items は2、全体は3となる。
        rows = [
            ('positive-self', {'Node': [refined(sequence(node), positive)]},
             'Node', None, None, 'derive.no_finite_base'),
            ('ordinary-tree', {'Tree': [sequence(tree)]}, 'Tree', 1, 0, None),
            ('two-leaves', {'Pair2': [refined(sequence(leaf), two)], 'Leaf': [optional(pair)]},
             'Pair2', 3, 2, None),
            ('strict-two-leaves', {'Pair2': [refined(sequence(leaf), relation('lt', integer(1), length))],
                                   'Leaf': [optional(pair)]}, 'Pair2', 3, 2, None),
            ('compare-ge', {'Pair2': [refined(sequence(leaf), relation('compare', length, integer(2), op='ge', sort='integer'))],
                            'Leaf': [optional(pair)]}, 'Pair2', 3, 2, None),
            ('compare-gt', {'Pair2': [refined(sequence(leaf), relation('compare', length, integer(1), op='gt', sort='integer'))],
                            'Leaf': [optional(pair)]}, 'Pair2', 3, 2, None),
            ('equality', {'Pair2': [refined(sequence(leaf), relation('eq', length, integer(2)))],
                          'Leaf': [optional(pair)]}, 'Pair2', 3, 2, None),
            ('conjunction', {'Pair2': [refined(sequence(leaf), conjunction)], 'Leaf': [optional(pair)]},
             'Pair2', 3, 2, None),
            ('layered', {'Pair2': [refined(refined(sequence(leaf), two), upper)], 'Leaf': [optional(pair)]},
             'Pair2', 3, 2, None),
            ('upper-only', {'Tree': [refined(sequence(tree), upper)]}, 'Tree', 1, 0, None),
            ('strict-upper', {'Tree': [refined(sequence(tree), relation('lt', length, integer(3)))]},
             'Tree', 1, 0, None),
            ('reversed-upper', {'Tree': [refined(sequence(tree), relation('compare', integer(3), length, op='gt', sort='integer'))]},
             'Tree', 1, 0, None),
            ('upper-parameter', {'Tree': [sequence(application('People.Tree', parameter)), refined(sequence(parameter), upper)]},
             'Tree', 1, 0, None),
            ('zero-lower', {'Tree': [refined(sequence(tree), relation('le', integer(0), length))]},
             'Tree', 1, 0, None),
            ('negative-lower', {'Tree': [refined(sequence(tree), relation('lt', integer(-2), length))]},
             'Tree', 1, 0, None),
            ('optional-inner', {'Node': [optional(refined(sequence(node), positive))]},
             'Node', 1, 0, None),
            ('empty-outer', {'Node': [sequence(refined(sequence(node), positive))]},
             'Node', 1, 0, None),
            ('positive-outer-empty-inner', {'Node': [refined(sequence(sequence(node)), positive)]},
             'Node', 1, 0, None),
            ('positive-both', {'Node': [refined(sequence(refined(sequence(node), positive)), positive)]},
             'Node', None, None, 'derive.no_finite_base'),
            ('mutual-positive', {'Pair2': [refined(sequence(leaf), two)], 'Leaf': [pair]},
             'Pair2', None, None, 'derive.no_finite_base'),
            ('refined-required', {'Node': [refined(node, {'tag': 'true'})]},
             'Node', None, None, 'derive.no_finite_base'),
            ('budget-overflow', {'Pair2': [refined(sequence(leaf), relation('le', integer(9223372036854775807), length))],
                                 'Leaf': [optional(pair)]},
             'Pair2', 9223372036854775808, 9223372036854775807, 'derive.generator_budget'),
        ]
        for label, fields, target_name, minimum, field_cost, error in rows:
            with self.subTest(case=label):
                records = {
                    'People.' + name: {
                        'type': 'People.' + name, 'module': 'People', 'typeParams': [],
                        'fields': [{'name': 'field' + str(i), 'type': ty} for i, ty in enumerate(types)],
                        'span': {'path': 'People.bnt', 'start': 0, 'end': 1}}
                    for name, types in fields.items()}
                if label == 'upper-parameter':
                    records['People.Tree']['typeParams'] = [{'kind': {'tag': 'value'}}]
                graph = TypeGraph({'records': records}, derive.invalid)
                target = records['People.' + target_name]
                component = graph.scc[target['type']]
                self.assertIn(component, graph.recursive)
                self.assertEqual(graph.reachable(target['type']), sorted(records))
                self.assertEqual(graph.minimum[target['type']], minimum)
                self.assertEqual(graph.cost(target['fields'][0]['type'], component), field_cost)
                if error:
                    with self.assertRaisesRegex(ValueError, error):
                        graph.validate(target, 'property')
                else:
                    graph.validate(target, 'property')
                if label == 'upper-parameter':
                    self.assertEqual(graph.cost(target['fields'][1]['type'], component), 0)
                    self.assertEqual(graph.used[target['type']], {0})
                    self.assertEqual(graph.shrink_equality[target['type']], {0})

        # 費用を求められない述語を0に落とさず、空の区間も有限基底にしない。
        # 上の在庫の準備を共有し、式を評価する別の実装は試験へ持ち込まない。
        for label, predicate, error in [
            ('relational', relation('le', {'tag': 'argument', 'index': 0}, length),
             'derive.unsupported_refinement'),
            ('disjunction', relation('or', positive, upper), 'derive.unsupported_refinement'),
            ('contradiction', relation('and', two, relation('lt', length, integer(2))),
             'derive.empty_refinement'),
            ('negative-upper', relation('lt', length, integer(0)), 'derive.empty_refinement'),
        ]:
            with self.subTest(case=label):
                record = {'type': 'People.Node', 'module': 'People', 'typeParams': [],
                          'fields': [{'name': 'children', 'type': refined(sequence(node), predicate)}],
                          'span': {'path': 'People.bnt', 'start': 0, 'end': 1}}
                unrelated = {**record, 'type': 'People.Plain', 'fields': []}
                graph = TypeGraph({'records': {'People.Node': record, 'People.Plain': unrelated}}, derive.invalid)
                self.assertIsNone(graph.minimum['People.Node'])
                graph.validate(unrelated, 'property')
                with self.assertRaisesRegex(ValueError, error):
                    graph.validate(record, 'property')


class RecursiveGeneration(Project, unittest.TestCase):
    # 作成時の関門: 実生成コードをCLIで動かし、総節点数・有限基底・乱数の
    # 再現と型引数の契約を検査する。予算の複製、作成時の無限再帰、phantom
    # 引数への不要なGenで失敗する。既存例は再帰/多相を拒否していたため
    # 覆わない。専用の本番APIやコンパイラの置換は加えない。
    def configure(self, source, names):
        self.source.write_text(source + '\nfunction main() -> Unit\n ()\nend function\n')
        self.config_value['targets'] = [
            {'source': 'People.bnt', 'type': 'People.' + name, 'region': name.lower(),
             'property': {'generator': 'gen' + name, 'shrinker': 'shrink' + name}}
            for name in names]
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)

    def execute(self):
        manifest, checksum = self.install()
        for command in ('check', 'test'):
            result = subprocess.run([derive.BENITOITE, command, self.source], capture_output=True, timeout=30)
            self.assertEqual(result.returncode, 0, result.stderr.decode() + result.stdout.decode())
        self.manager.check()
        self.assertIsNone(self.manager.apply(manifest, checksum))
        second, _ = self.preview('second')
        self.assertEqual((second.parent / 'changes.diff').read_bytes(), b'')

    def test_refined_list_minimum_reserves_recursive_children_at_zero_size(self):
        # TypeGraph.cost の正の下限は、同じ成分の子の最小費用を予約する。
        self.configure('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Unofficial.IO.Random
public record Pair2[T]
  children: refinement(xs: List[Leaf[T]]) where 2 <= List.length(xs) and List.length(xs) <= 3
end record
public record Leaf[T]
  value: T
  next: Option[Pair2[T]]
end record
function nodes(tree: Pair2[Integer]) -> Integer
  return 1 + List.fold(xs: Pair2.children(tree), initial: 0, f: lambda(acc, value)
    return acc + 1 + match Leaf.next(value) with
      case Option.None -> 0
      case Option.Some(child) -> nodes(child)
    end match
  end lambda)
end function
@test
function refinedRecursiveMinimum() -> Unit uses Assert.Check
  bind run <- P.Gen.run(genPair2(element: P.constant(11)))
  bind zero <- Pair.first(run(generator: Random.fromSeed(17), size: 0))
  Assert.equal(actual: List.length(Pair2.children(zero)), expected: 2)
  Assert.equal(actual: nodes(zero), expected: 3)
  bind config <- P.Config(seed: 17, trials: 15, size: 3, maxShrinks: 0, maxShrinkWork: 100)
  bind result <- P.check(config: config, gen: genPair2(element: P.constant(11)), shrinker: shrinkPair2(element: P.shrinkInteger()), property: lambda(value)
    return if nodes(value) <= 6 and 2 <= List.length(Pair2.children(value)) and List.length(Pair2.children(value)) <= 3 then Result.Ok(()) else Result.Error("minimum or budget violated") end if
  end lambda)
  Assert.equal(actual: result, expected: Result.Ok(()))
end function
''', ['Pair2', 'Leaf'])
        self.execute()

    def test_self_recursion_all_containers_total_budget_and_replay(self):
        self.configure('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Unofficial.IO.Random
public record Node[T]
  value: T
  children: List[Node[T]]
  next: Option[Node[T]]
  keyed: Map[String, Node[T]]
end record
function count[T](node: Node[T]) -> Integer
  bind children <- List.fold(xs: Node.children(node), initial: 0, f: lambda(acc, value) return acc + count(value) end lambda)
  bind keyed <- List.fold(xs: Map.values(Node.keyed(node)), initial: 0, f: lambda(acc, value) return acc + count(value) end lambda)
  bind next <- match Node.next(node) with
    case Option.None -> 0
    case Option.Some(value) -> count(value)
  end match
  return 1 + children + keyed + next
end function
function samples(seed: Integer, size: Integer) -> Integer uses Assert.Check
  if seed = 16 then return 0 end if
  bind gen <- genNode(element: P.constant(7))
  bind run <- P.Gen.run(gen)
  bind original <- run(generator: Random.fromSeed(seed), size: size)
  bind replay <- run(generator: Random.fromSeed(seed), size: size)
  Assert.equal(actual: Pair.first(original), expected: Pair.first(replay))
  Assert.equal(actual: Pair.first(Random.nextInteger(generator: Pair.second(original), low: 0, high: 1000000)), expected: Pair.first(Random.nextInteger(generator: Pair.second(replay), low: 0, high: 1000000)))
  Assert.equal(actual: Node.value(Pair.first(original)), expected: 7)
  Assert.equal(actual: count(Pair.first(original)) <= 1 + Integer.maximum(a: size, b: 0), expected: true)
  if size <= 0 then
    Assert.equal(actual: Node.children(Pair.first(original)), expected: [])
    Assert.equal(actual: Node.next(Pair.first(original)), expected: Option.None)
    Assert.equal(actual: Map.size(Node.keyed(Pair.first(original))), expected: 0)
  end if
  return count(Pair.first(original)) + samples(seed: seed + 1, size: size)
end function
@test
function generatedBudget() -> Unit uses Assert.Check
  Assert.equal(actual: samples(seed: 0, size: -1), expected: 16)
  Assert.equal(actual: samples(seed: 0, size: 0), expected: 16)
  Assert.equal(actual: samples(seed: 0, size: 12) > 16, expected: true)
end function
''', ['Node'])
        self.execute()

    def test_mutual_recursion_and_required_siblings_reserve_minima(self):
        self.configure('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Unofficial.IO.Random
import Benitoite.Trait
public record A[T]
  value: T
  next: Option[B[T]]
end record
public record B[T]
  children: List[A[T]]
end record
public record Fork
  left: Leaf
  right: Leaf
end record
public record Leaf
  children: List[Fork]
end record
function countFork(value: Fork) -> Integer
  return 1 + countLeaf(Fork.left(value)) + countLeaf(Fork.right(value))
end function
function countLeaf(parent: Leaf) -> Integer
  return 1 + List.fold(xs: Leaf.children(parent), initial: 0, f: lambda(acc, value) return acc + countFork(value) end lambda)
end function
function countA[T](value: A[T]) -> Integer
  return 1 + match A.next(value) with
    case Option.None -> 0
    case Option.Some(child) -> countB(child)
  end match
end function
function countB[T](parent: B[T]) -> Integer
  return 1 + List.fold(xs: B.children(parent), initial: 0, f: lambda(acc, value) return acc + countA(value) end lambda)
end function
function samples(seed: Integer) -> Unit uses Assert.Check
  if seed = 16 then return () end if
  bind runA <- P.Gen.run(genA(element: P.constant(9)))
  bind runB <- P.Gen.run(genB(element: P.constant(9)))
  Assert.equal(actual: countA(Pair.first(runA(generator: Random.fromSeed(seed), size: 0))), expected: 1)
  Assert.equal(actual: countB(Pair.first(runB(generator: Random.fromSeed(seed), size: 0))), expected: 1)
  Assert.equal(actual: countA(Pair.first(runA(generator: Random.fromSeed(seed), size: 12))) <= 13, expected: true)
  Assert.equal(actual: countB(Pair.first(runB(generator: Random.fromSeed(seed), size: 12))) <= 13, expected: true)
  bind runFork <- P.Gen.run(genFork())
  Assert.equal(actual: countFork(Pair.first(runFork(generator: Random.fromSeed(seed), size: 0))), expected: 3)
  Assert.equal(actual: countFork(Pair.first(runFork(generator: Random.fromSeed(seed), size: 12))) <= 15, expected: true)
  samples(seed + 1)
end function
@test
function requiredBase() -> Unit uses Assert.Check
  samples(0)
end function
@test
function mutualTraits() -> Unit uses Assert.Check
  bind root <- A(value: 4, next: Option.Some(B(children: [A(value: 2, next: Option.None)])))
  Assert.equal(actual: Trait.Show.show(root), expected: "A(value: 4, next: Option.Some(B(children: [A(value: 2, next: Option.None)])))")
  Assert.equal(actual: Trait.Order.compare(x: root, y: root), expected: Trait.Ordering.Equal)
  Assert.equal(actual: Trait.Order.compare(x: root, y: A(..root, value: 5)), expected: Trait.Ordering.Less)
  Assert.equal(actual: Trait.Order.compare(x: root, y: A(..root, next: Option.Some(B(children: [A(value: 1, next: Option.None)])))), expected: Trait.Ordering.Greater)
end function
''', ['A', 'B', 'Fork', 'Leaf'])
        for target in self.config_value['targets'][:2]:
            target.update(show=True, order=True)
        self.save_config()
        self.execute()
        # A changed peer invalidates every dependent managed region, even when
        # the old ordinary generated functions could still type-check.
        self.source.write_text(self.source.read_text().replace('children: List[A[T]]', 'children: List[A[T]]\n  flag: Boolean'))
        with self.assertRaisesRegex(ValueError, 'stale|differ|regenerat'):
            self.manager.check()

    def test_polymorphic_parameter_order_phantoms_and_independent_components(self):
        self.configure('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Unofficial.IO.Random
public record Box[A, B, Unused]
  second: B
  first: A
end record
public record Phantom[T]
  value: Integer
end record
public record Inner
  children: List[Inner]
end record
public record Outer
  inner: Inner
  children: List[Outer]
end record
function innerCount(parent: Inner) -> Integer
  return 1 + List.fold(xs: Inner.children(parent), initial: 0, f: lambda(acc, value) return acc + innerCount(value) end lambda)
end function
function outerCount(parent: Outer) -> Integer uses Assert.Check
  Assert.equal(actual: innerCount(Outer.inner(parent)) <= 5, expected: true)
  return 1 + List.fold(xs: Outer.children(parent), initial: 0, f: lambda(acc, value) return acc + outerCount(value) end lambda)
end function
@test
function polymorphicGenerators() -> Unit uses Assert.Check
  bind boxed: P.Gen[Box[Integer, String, function() -> Unit]] <- genBox(element: P.constant(11), element2: P.constant("second"))
  bind run <- P.Gen.run(boxed)
  bind result <- run(generator: Random.fromSeed(5), size: 0)
  Assert.equal(actual: Box.first(Pair.first(result)), expected: 11)
  Assert.equal(actual: Box.second(Pair.first(result)), expected: "second")
  bind functional: P.Gen[Box[function() -> Unit, String, Boolean]] <- genBox(element: P.constant(lambda() return () end lambda), element2: P.constant("b"))
  bind functionRun <- P.Gen.run(functional)
  bind withFunction <- functionRun(generator: Random.fromSeed(5), size: 0)
  bind callback <- Box.first(Pair.first(withFunction))
  Assert.equal(actual: callback(), expected: ())
  bind firstGen <- Result.unwrapOr(r: P.integer(low: 0, high: 1000), fallback: P.constant(0))
  bind secondGen <- P.string()
  bind ordered: P.Gen[Box[Integer, String, Boolean]] <- genBox(element: firstGen, element2: secondGen)
  bind orderedRun <- P.Gen.run(ordered)
  bind actual <- orderedRun(generator: Random.fromSeed(12), size: 3)
  bind secondRun <- P.Gen.run(secondGen)
  bind second <- secondRun(generator: Random.fromSeed(12), size: 3)
  bind firstRun <- P.Gen.run(firstGen)
  bind first <- firstRun(generator: Pair.second(second), size: 3)
  Assert.equal(actual: Box.first(Pair.first(actual)), expected: Pair.first(first))
  Assert.equal(actual: Box.second(Pair.first(actual)), expected: Pair.first(second))
  Assert.equal(actual: Pair.first(Random.nextInteger(generator: Pair.second(actual), low: 0, high: 1000000)), expected: Pair.first(Random.nextInteger(generator: Pair.second(first), low: 0, high: 1000000)))
  bind phantom: P.Gen[Phantom[function() -> Unit]] <- genPhantom()
  bind phantomShrink: P.Shrinker[Phantom[function() -> Unit]] <- shrinkPhantom()
  bind phantomRun <- P.Gen.run(phantom)
  bind ignored <- phantomRun(generator: Random.fromSeed(5), size: 0)
  bind outerRun <- P.Gen.run(genOuter())
  Assert.equal(actual: outerCount(Pair.first(outerRun(generator: Random.fromSeed(5), size: 4))) <= 5, expected: true)
end function
''', ['Box', 'Phantom', 'Inner', 'Outer'])
        self.execute()

    def test_feature_specific_rejections_do_not_write(self):
        for source, reason in [
            ('public record Impossible\n next: Impossible\nend record\n', 'no_finite_base'),
            ('public record Nested[T]\n next: Option[Nested[List[T]]]\nend record\n', 'non_regular_recursion'),
            ('public record Reordered[A, B]\n next: List[Reordered[B, A]]\nend record\n', 'non_regular_recursion'),
            ('public record Higher[F[_]]\n values: F[Integer]\nend record\n', 'E0201'),
        ]:
            name = source.split()[2].split('[')[0]
            with self.subTest(name=name):
                self.configure(source, [name])
                before = self.files()
                result = subprocess.run([sys.executable, '-B', Path(derive.__file__), 'preview',
                                         '--root', self.root, '--config', self.config,
                                         '--out', self.root / 'refused'], capture_output=True)
                self.assertEqual(result.returncode, 1, result.stderr.decode())
                self.assertIn(reason, result.stderr.decode())
                self.assertEqual(self.files(), before)

        self.configure('import Other\npublic record A\n next: Option[Other.B]\nend record\n', ['A'])
        (self.root / 'Other.bnt').write_text('import People\npublic record B\n next: Option[People.A]\nend record\n')
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'E0322'):
            self.preview('cross-module')
        self.assertEqual(self.files(), before)
        for source, name, reason in [
            ('public record Node\n children: List[Node]\nend record\n', 'Node', 'cyclic record dependency'),
            ('public record Box[T]\n value: T\nend record\n', 'Box', 'must not have type parameters'),
        ]:
            with self.subTest(feature='json', name=name):
                self.configure(source, [name])
                self.config_value['targets'][0]['json'] = {'encode': 'encode', 'decode': 'decode'}
                self.save_config()
                before = self.files()
                with self.assertRaisesRegex(ValueError, reason):
                    self.preview('json-refused')
                self.assertEqual(self.files(), before)

    def test_mutual_shrinking_required_fields_map_order_and_dependency_review(self):
        self.configure('''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Trait as T
public record A[Element]
  value: Element
  child: B[Element]
end record
public record B[Element]
  children: List[A[Element]]
  keyed: Map[String, A[Element]]
end record
function count[Element](node: A[Element]) -> Integer
  bind child <- A.child(node)
  return 2 + List.fold(xs: B.children(child), initial: 0, f: lambda(acc, value) return acc + count(value) end lambda)
    + List.fold(xs: Map.values(B.keyed(child)), initial: 0, f: lambda(acc, value) return acc + count(value) end lambda)
end function
function collect[Element](steps: P.ShrinkStep[Element], acc: List[Element]) -> List[Element]
  return match steps with
    case P.ShrinkStep.Done -> acc
    case P.ShrinkStep.Skip(next) -> collect(steps: next(), acc: acc)
    case P.ShrinkStep.Yield(value, next) -> collect(steps: next(), acc: List.append(xs: acc, x: value))
  end match
end function
function leaf(value: Integer) -> A[Integer]
  return A(value: value, child: B(children: [], keyed: Map.empty()))
end function
@test
function mutualShrink() -> Unit uses Assert.Check
  bind child <- B(children: [leaf(2)], keyed: Map.fromList([Pair("b", leaf(4)), Pair("a", leaf(0))]))
  bind input <- A(value: 0, child: child)
  bind candidates <- collect(steps: P.Shrinker.candidates(shrinkA(element: P.shrinkInteger()))(input), acc: [])
  Assert.equal(actual: List.take(xs: candidates, n: 3), expected: [
    A(..input, child: B(..child, children: [])),
    A(..input, child: B(..child, keyed: Map.remove(m: B.keyed(child), k: "a"))),
    A(..input, child: B(..child, keyed: Map.remove(m: B.keyed(child), k: "b")))])
  Assert.equal(actual: List.length(candidates), expected: 8)
  Assert.equal(actual: List.all(xs: candidates, p: lambda(value) return count(value) <= count(input) and not (value = input) end lambda), expected: true)
  Assert.equal(actual: T.Show.show(leaf(3)), expected: "A(value: 3, child: B(children: [], keyed: Map.fromList([])))")
end function
''', ['A', 'B'])
        for target in self.config_value['targets']:
            target['show'] = True
        self.save_config()
        self.execute()
        manifest, checksum = self.preview('stale')
        # 相互再帰の相手の欄を変えたときは、review/applyだけでなく既存の
        # 全管理領域のcheckも無効になる。本文は手で直さない。
        self.source.write_text(self.source.read_text().replace('keyed: Map[String, A[Element]]', 'keyed: Map[String, A[Element]]\n  extra: Integer'))
        self.reject_apply_unchanged(manifest, checksum, 'input hash mismatch')
        with self.assertRaisesRegex(ValueError, 'regeneration mismatch'):
            self.manager.check()
        new, _ = self.preview('new-dependency')
        previous = json.loads(self.manager.record.read_bytes())['targets']
        current = json.loads(new.read_bytes())['recordAfter']['targets']
        self.assertNotEqual(previous[0]['dependenciesSha256'], current[0]['dependenciesSha256'])
        self.assertNotEqual(previous[1]['declarationSha256'], current[1]['declarationSha256'])


class TraitGeneration(Project, unittest.TestCase):
    # 四問: preview/applyから実VMまで、表示・比較順・明示要求・手書き保護を守る。
    # 欄の逆順、暗黙の依存追加、既存implementの上書きで失敗する。
    # JSON/Propertyの既存テストはクラス辞書を生成しない。本番の差し込み口は不要である。
    normal = JsonGeneration.normal

    def setUp(self):
        super().setUp()
        self.config_value['targets'][0] = {
            'source': 'People.bnt', 'type': 'People.Person', 'region': 'person',
            'show': True, 'order': True}
        self.save_config()
        self.manager = derive.Manager(self.root, self.config)

    def test_review_apply_runtime_field_order_dependencies_opaque_and_replay(self):
        self.source.write_text('''import Address as Place
import Benitoite.Trait as T
import Benitoite.Assert
public record Person
  name: String
  age: Integer
  addresses: List[Place.Address]
end record
@opaque
public(package) record Secret
  value: Integer
end record
@test
function derived() -> Unit uses Assert.Check
  bind ada <- Person(name: "Ada", age: 7, addresses: [Place.Address(zip: 9)])
  Assert.equal(actual: T.Show.show(ada), expected: "Person(name: \\"Ada\\", age: 7, addresses: [Address(zip: 9)])")
  Assert.equal(actual: T.Order.compare(x: ada, y: Person(name: "Ada", age: 8, addresses: [])), expected: T.Ordering.Less)
  Assert.equal(actual: T.Order.compare(x: ada, y: Person(name: "Bob", age: 0, addresses: [])), expected: T.Ordering.Less)
  Assert.equal(actual: T.Order.compare(x: ada, y: Person(name: "Ada", age: 7, addresses: [Place.Address(zip: 8)])), expected: T.Ordering.Greater)
  Assert.equal(actual: T.Order.compare(x: ada, y: ada), expected: T.Ordering.Equal)
  Assert.equal(actual: T.Show.show(Secret(value: 42)), expected: "Secret(value: 42)")
  Assert.equal(actual: T.Order.compare(x: Secret(value: 42), y: Secret(value: 41)), expected: T.Ordering.Greater)
end function
function main() -> Unit
  ()
end function
''')
        address = self.root / 'Address.bnt'
        address.write_text('public record Address\n  zip: Integer\nend record\n')
        self.config_value['targets'] += [
            {'source': 'Address.bnt', 'type': 'Address.Address', 'region': 'address', 'show': True, 'order': True},
            {'source': 'People.bnt', 'type': 'People.Secret', 'region': 'secret', 'show': True, 'order': True}]
        self.save_config()
        before = self.source.read_bytes()
        manifest, checksum = self.preview()
        plan = derive.read_json(manifest.read_bytes())
        rows = plan['recordAfter']['targets']
        self.assertEqual(rows[0]['templates'], {'show': '2', 'order': '2'})
        self.assertTrue(rows[2]['traitTarget']['opaque'])
        self.assertTrue(any(d.get('template') == 'show' and d['target']['head']['name'] == 'Address.Address'
                            for d in rows[0]['implementationDependencies']))
        self.assertTrue(any(d.get('module') == 'Benitoite.Trait' and d['typeParams']
                            for d in rows[0]['implementationDependencies'] if 'typeParams' in d))
        self.assertEqual(self.source.read_bytes(), before)
        self.assertEqual(self.manager.apply(manifest, checksum), 2)
        self.normal('check')
        self.normal()
        self.manager.check()
        self.assertIsNone(self.manager.apply(manifest, checksum))
        again, _ = self.preview('again')
        self.assertEqual((again.parent / 'changes.diff').read_bytes(), b'')
        self.assertEqual(derive.read_json(again.read_bytes())['recordAfter'], plan['recordAfter'])
        self.assertIn(before, self.source.read_bytes())

    def test_independent_selections_and_combined_json_property(self):
        for show, order in ((True, False), (False, True), (True, True)):
            with self.subTest(show=show, order=order):
                self.source.write_text('public record Person\n  name: String\nend record\nfunction main() -> Unit\n ()\nend function\n')
                self.manager.record.unlink(missing_ok=True)
                target = self.config_value['targets'][0]
                target.update(show=show, order=order)
                target['json'] = {'encode': 'encodePerson', 'decode': 'decodePerson'}
                target['property'] = {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}
                self.save_config()
                manifest, checksum = self.preview(f'selection-{show}-{order}')
                self.manager.apply(manifest, checksum)
                self.normal('check')
                self.normal()
                self.manager.check()
                record = derive.read_json(self.manager.record.read_bytes())['targets'][0]
                self.assertEqual(set(record['templates']), {'json', 'property'} | ({'show'} if show else set()) | ({'order'} if order else set()))

    def test_handwritten_dictionary_for_data_and_generic_record_is_used(self):
        self.source.write_text('''import Benitoite.Trait
import Benitoite.Assert
data Token
  Token
end data
implement Trait.Show[Token]
  function show(x: Token) -> String
    return "token"
  end function
end implement
implement Trait.Order[Token]
  function compare(x: Token, y: Token) -> Trait.Ordering
    return if 1 div 0 = 0 then Trait.Ordering.Less else Trait.Ordering.Greater end if
  end function
end implement
record Box[T]
  value: T
end record
implement[T: Trait.Show] Trait.Show[Box[T]]
  function show(x: Box[T]) -> String
    return "box:" + Trait.Show.show(Box.value(x))
  end function
end implement
implement[T: Trait.Order] Trait.Order[Box[T]]
  function compare(x: Box[T], y: Box[T]) -> Trait.Ordering
    return Trait.Order.compare(x: Box.value(x), y: Box.value(y))
  end function
end implement
record Person
  rank: Integer
  box: Box[Token]
end record
@test
function derived() -> Unit uses Assert.Check
  bind box <- Box(value: Token.Token)
  Assert.equal(actual: Trait.Show.show(Person(rank: 1, box: box)), expected: "Person(rank: 1, box: box:token)")
  Assert.equal(actual: Trait.Order.compare(x: Person(rank: 1, box: box), y: Person(rank: 2, box: box)), expected: Trait.Ordering.Less)
end function
function main() -> Unit
  ()
end function
''')
        self.save_config()
        self.install()
        self.normal('check')
        self.normal()
        self.manager.check()

    def test_refusals_preserve_source_and_report_specific_contract(self):
        for declaration, settings, explanation in (
            ('record Person\n  callback: function(value: Integer) -> Integer\nend record\n', {}, 'derive.missing_implementation'),
            ('record Person[T]\n  next: Option[Person[List[T]]]\nend record\n', {}, 'derive.non_regular_recursion'),
            ('record Person[T]\n  value: function(value: T) -> T\nend record\n', {}, 'derive.missing_implementation'),
            ('@opaque\npublic record Person\n  name: String\nend record\n', {'json': {'encode': 'enc', 'decode': 'dec'}}, 'derive.opaque_target'),
            ('@opaque\npublic record Person\n  name: String\nend record\n', {'property': {'generator': 'gen', 'shrinker': 'shrink'}}, 'derive.opaque_target'),
            ('record Child\n  value: Integer\nend record\nrecord Person\n  child: Child\nend record\n', {}, 'derive.missing_implementation'),
            ('import Benitoite.Trait\nrecord Person\n  name: String\nend record\n'
             'implement Trait.Show[Person]\n  function show(x: Person) -> String\n    return "handwritten"\n  end function\nend implement\n', {}, 'derive.overlapping_implementation'),
        ):
            with self.subTest(explanation=explanation):
                self.source.write_text(declaration)
                self.config_value['targets'][0] = {
                    'source': 'People.bnt', 'type': 'People.Person', 'region': 'person',
                    'show': True, 'order': True, **settings}
                self.save_config()
                before = self.files()
                with self.assertRaisesRegex(ValueError, explanation):
                    self.preview('refused')
                self.assertEqual(self.files(), before)

    def test_flags_are_strict_and_unselected_trait_is_not_loaded(self):
        target = self.config_value['targets'][0]
        for key, value in (('show', 1), ('show', 'true'), ('order', None), ('order', {})):
            with self.subTest(key=key, value=value):
                target.update(show=False, order=False)
                target[key] = value
                self.save_config()
                result = subprocess.run([derive.INVENTORY, '--root', self.root, '--config', self.config], capture_output=True)
                self.assertEqual(result.returncode, 2, result.stderr.decode())
                self.assertIn(b'expected boolean', result.stderr)
                self.assertEqual(result.stdout, b'')
        target.update(show=False, order=False)
        self.save_config()
        inv = derive.collect(self.root, self.config)
        self.assertNotIn('Benitoite.Trait.Show', inv['classes'])
        del target['show']
        del target['order']
        self.assertEqual(derive.normalized_config(inv['targets'][0]['config']), derive.normalized_config(target))

    def test_polymorphic_recursive_traits_shrink_order_and_constraints(self):
        # 作成時の関門: 道具の公開境界から生成した通常コードを実行する。
        # 制約の過不足、factoryの即時再帰、葉より遅い削除、自己候補の混入を
        # 独立の期待値で検出する。従来例は単相・非再帰だけであり、代用しない。
        RecursiveGeneration.configure(self, '''import Benitoite.Unofficial.Test.Property as P
import Benitoite.Trait as T
public record Node[A]
  value: A
  children: List[Node[A]]
  next: Option[Node[A]]
end record
public record Box[A, Phantom]
  value: A
end record
function collect[A](steps: P.ShrinkStep[A], acc: List[A]) -> List[A]
  return match steps with
    case P.ShrinkStep.Done -> acc
    case P.ShrinkStep.Skip(next) -> collect(steps: next(), acc: acc)
    case P.ShrinkStep.Yield(value, next) -> collect(steps: next(), acc: List.append(xs: acc, x: value))
  end match
end function
function leaf(value: Integer) -> Node[Integer]
  return Node(value: value, children: [], next: Option.None)
end function
function chain(depth: Integer) -> Node[Integer]
  if depth = 0 then return leaf(1) end if
  return Node(value: 1, children: [], next: Option.Some(chain(depth - 1)))
end function
function boxShrink[A, B](element: P.Shrinker[A]) -> P.Shrinker[Box[A, B]]
  return shrinkBox(element: element)
end function
@test
function recursiveDerived() -> Unit uses Assert.Check
  bind shrinker <- shrinkNode(element: P.shrinkInteger())
  bind input <- Node(value: 4, children: [leaf(2)], next: Option.Some(leaf(0)))
  bind candidates <- collect(steps: P.Shrinker.candidates(shrinker)(input), acc: [])
  Assert.equal(actual: candidates, expected: [
    Node(..input, children: []), Node(..input, next: Option.None),
    Node(..input, value: 0), Node(..input, value: 2), Node(..input, value: 1),
    Node(..input, children: [leaf(0)]), Node(..input, children: [leaf(1)])])
  Assert.equal(actual: List.contains(xs: candidates, x: input), expected: false)
  bind poison <- P.Shrinker(candidates: lambda(value: Integer)
    bind never <- 1 div 0
    return P.ShrinkStep.Done
  end lambda)
  bind bounded <- P.check(config: P.Config(seed: 0, trials: 1, size: 0, maxShrinks: 1, maxShrinkWork: 100), gen: P.constant(input), shrinker: shrinkNode(element: poison), property: lambda(value) return Result.Error("fails") end lambda)
  match bounded with
    case Result.Error(P.CheckFailure.Falsified(example)) ->
      Assert.equal(actual: P.Counterexample.reduced(example), expected: Node(..input, children: []))
      Assert.equal(actual: P.Counterexample.shrinks(example), expected: 1)
      Assert.equal(actual: P.Counterexample.limitReached(example), expected: true)
    case _ -> Assert.fail("expected a bounded recursive shrink")
  end match
  Assert.equal(actual: T.Show.show(input), expected: "Node(value: 4, children: [Node(value: 2, children: [], next: Option.None)], next: Option.Some(Node(value: 0, children: [], next: Option.None)))")
  Assert.equal(actual: T.Order.compare(x: input, y: Node(..input, value: 5)), expected: T.Ordering.Less)
  Assert.equal(actual: T.Order.compare(x: input, y: Node(..input, children: [leaf(1)])), expected: T.Ordering.Greater)
  Assert.equal(actual: T.Order.compare(x: input, y: input), expected: T.Ordering.Equal)
  bind box: Box[Integer, function(x: Integer) -> Integer] <- Box(value: 3)
  Assert.equal(actual: T.Show.show(box), expected: "Box(value: 3)")
  bind plain <- boxShrink(element: P.shrinkInteger())
  ()
end function
@test
function recursiveDepth() -> Unit uses Assert.Check
  bind deep <- chain(128)
  Assert.equal(actual: T.Order.compare(x: deep, y: deep), expected: T.Ordering.Equal)
  Assert.equal(actual: String.startsWith(s: T.Show.show(deep), prefix: "Node(value: 1"), expected: true)
end function
''', ['Node', 'Box'])
        for target in self.config_value['targets']:
            target.update(show=True, order=True)
        self.save_config()
        RecursiveGeneration.execute(self)
        limited = subprocess.run([derive.BENITOITE, 'test', '--max-call-stack=8KiB', self.source], capture_output=True, timeout=30)
        self.assertEqual(limited.returncode, 1, limited.stderr.decode() + limited.stdout.decode())
        self.assertIn('recursiveDepth ... FAILED', limited.stdout.decode())
        self.assertIn('runtime error[R0901]', limited.stdout.decode())
        self.assertIn('recursiveDerived ... ok', limited.stdout.decode())
        original = self.source.read_text()
        for value, code in [('T.Show.show(Box(value: lambda(x: Integer) return x end lambda))', 'E0705'),
                            ('T.Order.compare(x: Box(value: lambda(x: Integer) return x end lambda), y: Box(value: lambda(x: Integer) return x end lambda))', 'E0705')]:
            with self.subTest(code=code, value=value):
                self.source.write_text(original + '\nfunction refused() -> Unit\n bind bad <- ' + value + '\n ()\nend function\n')
                result = subprocess.run([derive.BENITOITE, 'check', self.source], capture_output=True, timeout=30)
                self.assertEqual(result.returncode, 2, result.stderr.decode())
                self.assertIn(code, result.stderr.decode())
        self.source.write_text(original)

    def test_another_authenticated_region_cannot_authorize_replacing_an_implementation(self):
        body = ('implement Trait.Show[Person]\n  function show(x: Person) -> String\n'
                '    return "owned by another region"\n  end function\nend implement\n')
        self.source.write_text('import Benitoite.Trait\nrecord Person\n  value: Integer\nend record\n'
                               'record Other\n  value: Integer\nend record\n'
                               '// benitoite-derive:begin other\n' + body + '// benitoite-derive:end other\n')
        self.config_value['targets'].append({
            'source': 'People.bnt', 'type': 'People.Other', 'region': 'other', 'show': True})
        self.save_config()
        self.manager.record.write_text(json.dumps({
            'version': 2, 'generatorVersion': derive.GENERATOR_VERSION, 'targets': [{
                'source': 'People.bnt', 'type': 'People.Other', 'region': 'other',
                'templates': {'show': '1'}, 'outputSha256': hashlib.sha256(body.encode()).hexdigest()}]}))
        before = self.files()
        with self.assertRaisesRegex(ValueError, 'derive.overlapping_implementation.*People.bnt'):
            self.preview('other-region')
        self.assertEqual(self.files(), before)


if __name__ == '__main__':
    unittest.main()
