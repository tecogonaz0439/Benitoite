"""再帰する成分ごとの予算を共有する遅延生成器（設計書03-08）。"""
from __future__ import annotations

import json

from type_graph import parameter_name


def conjunctions(predicate):
    pending = [predicate]
    while pending:
        current = pending.pop()
        if current['tag'] == 'and':
            pending.extend((current['right'], current['left']))
        elif current['tag'] != 'true':
            yield current


def interval(ty, reject):
    """単独の欄の定数境界だけを読み、関係や未知の条件は生成前に断る。"""
    predicates = []
    while ty['tag'] == 'refined':
        predicates.append(ty['predicate'])
        ty = ty['base']
    name = ty.get('head', {}).get('name')
    measures = {'Benitoite.Integer.Integer': None,
                'Benitoite.List.List': 'listLength',
                'Benitoite.String.String': 'stringCharacters'}
    if name not in measures:
        reject('derive.unsupported_refinement: expected Integer, List length or String character count; use handwritten functions')
    measure = measures[name]
    observed = {'tag': 'self'}
    if measure:
        observed = {'tag': 'measure', 'measure': measure, 'of': observed}
    lower, upper = (0 if measure else -9223372036854775808), 9223372036854775807
    for predicate in predicates:
        for atom in conjunctions(predicate):
            tag = atom['tag']
            if tag == 'false':
                reject('derive.empty_refinement: empty interval')
            if tag not in ('eq', 'le', 'lt', 'compare'):
                reject('derive.unsupported_refinement: expected conjunctive constant bounds; use handwritten functions')
            op = atom['op'] if tag == 'compare' else tag
            left, right = atom['left'], atom['right']
            if left['tag'] == 'integer' and right == observed:
                left, right = right, left
                op = {'eq': 'eq', 'ne': 'ne', 'lt': 'gt', 'le': 'ge', 'gt': 'lt', 'ge': 'le'}[op]
            if (left != observed or right['tag'] != 'integer'
                    or tag == 'compare' and atom['sort'] != 'integer'
                    or op not in ('eq', 'le', 'lt', 'ge', 'gt')):
                reject('derive.unsupported_refinement: expected independent constant bounds; use handwritten functions')
            value = int(right['value'])
            if op in ('eq', 'ge', 'gt'):
                lower = max(lower, value + (op == 'gt'))
            if op in ('eq', 'le', 'lt'):
                upper = min(upper, value - (op == 'lt'))
    if lower > upper:
        reject('derive.empty_refinement: empty interval')
    return ty, lower, upper


def validate_refinements(target, reject):
    """欄の条件の射影と独立した全体の義務を区別し、後者は断る。"""
    projected = []
    for index, field in enumerate(target['fields']):
        ty = field['type']
        if ty['tag'] == 'refined':
            base, _, _ = interval(ty, reject)
            sort = {'Benitoite.Integer.Integer': 'integer', 'Benitoite.List.List': 'list',
                    'Benitoite.String.String': 'string'}[base['head']['name']]
            projection = {'tag': 'field', 'record': target['type'], 'constructor': target['type'],
                          'index': index, 'sort': sort, 'of': {'tag': 'self'}}

            def project(value):
                if isinstance(value, dict):
                    if value == {'tag': 'self'}:
                        return projection
                    return {k: project(v) for k, v in value.items()}
                return value

            while ty['tag'] == 'refined':
                projected.extend(project(p) for p in conjunctions(ty['predicate']))
                ty = ty['base']
        pending = [ty]
        while pending:
            child = pending.pop()
            if child['tag'] == 'refined':
                reject('derive.unsupported_refinement: refinement inside a field container or function; use handwritten functions')
            if child['tag'] == 'application':
                pending.extend(child['arguments'])
            elif child['tag'] == 'function':
                pending.extend([*(p['type'] for p in child['params']), child['returnType'], *child['effects']['failures']])
    if 'recordPredicate' in target:
        canonical = lambda rows: sorted(json.dumps(row, sort_keys=True) for row in rows)
        if canonical(conjunctions(target['recordPredicate'])) != canonical(projected):
            reject('derive.unsupported_refinement: record predicate requires handwritten functions')


class Generator:
    def __init__(self, target, inventory, imports, template, graph, generated):
        self.target, self.inv, self.template, self.graph = target, inventory, template, graph
        self.generated = generated
        self.prop = imports.require('Benitoite.Test.Property', 'Property')
        self.random = imports.require('Benitoite.IO.Random', 'Random')
        self.component = graph.scc[target['type']]
        self.recursive = self.component in graph.recursive
        self.used = sorted(graph.used[target['type']])
        self.parameters = target['typeParams']
        self.params = ', '.join(f'{parameter_name(i)}: {self.prop}.Gen[{p["name"]}]'
                                for i, p in enumerate(self.parameters) if i in self.used)
        self.args = ', '.join(f'{parameter_name(i)}: {parameter_name(i)}' for i in self.used)
        self.type_params = ('[' + ', '.join(p['name'] + (': ' + p['builtin'] if p['builtin'] else '')
                                          for p in self.parameters) + ']') if self.parameters else ''
        self.value_type = target['name'] + ('[' + ', '.join(p['name'] for p in self.parameters) + ']' if self.parameters else '')
        self.name = target['config']['property']['generator']
        self.helper = 'derive_' + self.name + '_budget'
        self.helpers, self.names = [], [self.helper]
        self.serial = 0
        self.needs_require = False

    def join(self, *args):
        return ', '.join(a for a in args if a)

    def result_type(self, ty):
        return f'Pair[{ty}, Pair[Integer, {self.random}.Generator]]'

    def result(self, value, used, state):
        return f'Pair({value}, Pair({used}, {state}))'

    def dependency(self, ty, field):
        return self.template.dependency({'name': ty['head']['name']}, 'property', field)

    def require(self, expression):
        self.needs_require = True
        return f'derive_{self.name}_require(result: {expression})'

    def checked(self, value, ty):
        refinement = self.template.imports.require('Benitoite.Refinement', 'Refinement')
        return (f'block\n bind deriveChecked: Result[{self.template.type_name(ty)}, {refinement}.CheckError] <- '
                f'{refinement}.check(value: {value})\n {self.require("deriveChecked")}\nend block')

    def refined_factory(self, ty, field):
        base, lower, upper = interval(ty, lambda message: self.template.fail(field, message))
        name = base['head']['name']
        if name == 'Benitoite.Integer.Integer':
            factory = f'{self.prop}.integer(low: {lower}, high: {upper})'
        else:
            maximum = f'Integer.minimum(a: {upper}, b: Integer.maximum(a: {lower}, b: size))'
            if name == 'Benitoite.List.List':
                factory = f'{self.prop}.listOfLength(element: {self.factory(base["arguments"][0], field)}, minimum: {lower}, maximum: {maximum})'
            else:
                factory = f'{self.prop}.stringOfLength(minimum: {lower}, maximum: {maximum})'
        # 一度の検査で生成物の型を固定する。拒否した値の引き直しは行わない。
        return (f'block\n bind deriveBounded: Result[{self.prop}.Gen[{self.template.type_name(base)}], String] <- {factory}\n'
                f'{self.prop}.map(gen: {self.require("deriveBounded")}, '
                f'f: lambda(value: {self.template.type_name(base)}) -> {self.template.type_name(ty)}\n'
                f' return {self.checked("value", ty)}\nend lambda)\nend block')

    def factory(self, ty, field):
        tag = ty['tag']
        if tag == 'refined':
            return self.refined_factory(ty, field)
        if tag == 'parameter':
            return parameter_name(ty["index"])
        if tag != 'application' or ty['head']['tag'] != 'named':
            self.template.fail(field, 'unsupported Property field type; specify custom gen/shrink')
        name, args = ty['head']['name'], ty['arguments']
        basics = {f'Benitoite.{n}.{n}': n for n in ('String', 'Boolean', 'Integer', 'Float')}
        if name in basics:
            if basics[name] == 'Integer':
                return f'Result.unwrapOr(r: {self.prop}.integer(low: -9223372036854775808, high: 9223372036854775807), fallback: {self.prop}.constant(0))'
            return f'{self.prop}.{basics[name].lower()}()'
        containers = {'Benitoite.List.List': ('list', 'element', 0),
                      'Benitoite.Option.Option': ('option', 'element', 0),
                      'Benitoite.Map.Map': ('stringMap', 'value', 1)}
        if name in containers:
            fn, label, index = containers[name]
            return f'{self.prop}.{fn}({label}: {self.factory(args[index], field)})'
        if name in self.inv['records']:
            dependency = self.dependency(ty, field)
            fn = self.template.reference(dependency['module'] + '.' + dependency['config']['property']['generator'])
            arguments = self.join(*(f'{parameter_name(i)}: {self.factory(args[i], field)}' for i in sorted(self.graph.used[name])))
            # phantomの型引数は普通の引数から推論できないので、結果に型を書く。
            return f'block bind deriveFactory: {self.prop}.Gen[{self.template.type_name(ty)}] <- {fn}({arguments})\n deriveFactory end block'
        self.template.fail(field, 'unsupported Property field type; specify custom gen/shrink')

    def call(self, ty, field, budget, state):
        if ty['tag'] == 'refined' and self.recursive and self.graph.contains(ty, self.component):
            fn = self.container(ty, field)
            return f'{fn}({self.join(self.args, "budget: " + budget, "generator: " + state, "size: size")})'
        name = ty.get('head', {}).get('name')
        if name in self.graph.records and self.graph.scc[name] == self.component and self.recursive:
            dependency = self.dependency(ty, field)
            fn = 'derive_' + dependency['config']['property']['generator'] + '_budget'
            args = self.join(*(f'{parameter_name(i)}: {self.factory(ty["arguments"][i], field)}'
                               for i in sorted(self.graph.used[name])))
            return f'{fn}({self.join(args, "budget: " + budget, "generator: " + state, "size: size")})'
        if self.recursive and self.graph.contains(ty, self.component):
            fn = self.container(ty, field)
            return f'{fn}({self.join(self.args, "budget: " + budget, "generator: " + state, "size: size")})'
        factory = self.factory(ty, field)
        return (f'block\n bind deriveRun <- {self.prop}.Gen.run({factory})\n'
                f' bind derivePair <- deriveRun(generator: {state}, size: size)\n'
                f' {self.result("Pair.first(derivePair)", "0", "Pair.second(derivePair)")}\nend block')

    def container(self, ty, field):
        refined = ty['tag'] == 'refined'
        annotation = ty
        lower, upper = 0, 9223372036854775806
        if refined:
            ty, lower, upper = interval(ty, lambda message: self.template.fail(field, message))
        self.serial += 1
        fn = f'derive_{self.name}_container{self.serial}'
        self.names.append(fn)
        name, args = ty['head']['name'], ty['arguments']
        is_option = name == 'Benitoite.Option.Option'
        is_map = name == 'Benitoite.Map.Map'
        if name not in ('Benitoite.Option.Option', 'Benitoite.List.List', 'Benitoite.Map.Map'):
            self.template.fail(field, 'derive.unsupported_type: unsupported recursive container')
        child = args[1 if is_map else 0]
        child_min = self.graph.cost(child, self.component)
        value_ty = self.template.type_name(ty)
        result_ty = self.template.type_name(annotation)
        signature = self.join(self.params, f'budget: Integer, generator: {self.random}.Generator, size: Integer')
        if is_option:
            body = (f'function {fn}{self.type_params}({signature}) -> {self.result_type(value_ty)}\n'
                    f' if budget < {child_min} then return {self.result("Option.None", "0", "generator")} end if\n'
                    f' bind branch <- {self.random}.nextInteger(generator: generator, low: 0, high: 4)\n'
                    f' if Pair.first(branch) = 0 then return {self.result("Option.None", "0", "Pair.second(branch)")} end if\n'
                    f' bind child: {self.result_type(self.template.type_name(child))} <- {self.call(child, field, "budget", "Pair.second(branch)")}\n'
                    f' return {self.result("Option.Some(Pair.first(child))", "Pair.first(Pair.second(child))", "Pair.second(Pair.second(child))")}\nend function\n')
        else:
            # 後続要素の最小量を先に予約し、子に渡した予算全体ではなく実消費
            # だけを引く。空の容器の再帰節点数は0である。
            loop = fn + '_loop'
            self.names.append(loop)
            empty = 'Map.empty()' if is_map else '[]'
            cap = f'Integer.minimum(a: size, b: budget div {child_min})' if child_min else 'Integer.minimum(a: size, b: 9223372036854775806)'
            if refined:
                cap = f'Integer.minimum(a: {upper}, b: Integer.maximum(a: {lower}, b: {cap}))'
                count = ''
                if lower and child_min:
                    count = (f' bind budgetCheck: Result[Unit, String] <- if {lower * child_min} <= budget then Result.Ok(()) else Result.Error("insufficient generator budget") end if\n'
                             f' bind budgetReady <- {self.require("budgetCheck")}\n')
                count += (f' bind lengthResult: Result[{self.prop}.Gen[Integer], String] <- {self.prop}.integer(low: {lower}, high: {cap})\n'
                         f' bind lengthRun <- {self.prop}.Gen.run({self.require("lengthResult")})\n'
                         f' bind count <- lengthRun(generator: generator, size: size)\n')
            else:
                count = f' bind count <- {self.random}.nextInteger(generator: generator, low: 0, high: {cap} + 1)\n'
            result = self.checked('acc', annotation) if refined else 'acc'
            body = (f'function {fn}{self.type_params}({signature}) -> {self.result_type(result_ty)}\n'
                    + count +
                    f' return {loop}({self.join(self.args, "budget: budget", "generator: Pair.second(count)", "size: size", "remaining: Pair.first(count)", "used: 0", "acc: " + empty)})\nend function\n'
                    f'function {loop}{self.type_params}({signature}, remaining: Integer, used: Integer, acc: {value_ty}) -> {self.result_type(result_ty)}\n'
                    f' if remaining = 0 then return {self.result(result, "used", "generator")} end if\n')
            state = 'generator'
            if is_map:
                body += (f' bind keyRun <- {self.prop}.Gen.run({self.prop}.string())\n'
                         f' bind key <- keyRun(generator: generator, size: size)\n')
                state = 'Pair.second(key)'
            body += f' bind child: {self.result_type(self.template.type_name(child))} <- {self.call(child, field, f"budget - used - (remaining - 1) * {child_min}", state)}\n'
            if is_map:
                body += ' bind next <- if Map.contains(m: acc, k: Pair.first(key)) then acc else Map.set(m: acc, k: Pair.first(key), value: Pair.first(child)) end if\n'
            else:
                body += ' bind next <- List.append(xs: acc, x: Pair.first(child))\n'
            body += (f' return {loop}({self.join(self.args, "budget: budget", "generator: Pair.second(Pair.second(child))", "size: size", "remaining: remaining - 1", "used: used + Pair.first(Pair.second(child))", "acc: next")})\nend function\n')
        self.helpers.append(body)
        return fn

    def generate(self):
        fields = self.target['fields']
        raws = [f['type'].get('_tree', f['type']) for f in fields]
        costs = [self.graph.cost(t, self.component) if self.recursive else 0 for t in raws]
        draws, values = [], []
        state, used = 'generator', '1' if self.recursive else '0'
        for i, (field, ty) in enumerate(zip(fields, raws)):
            pair = f'deriveField{i}'
            raw = self.template.resolved(field['type'])
            custom = self.template.custom(field, 'gen', None, f'Benitoite.Test.Property.Gen[{raw}]')
            if custom:
                # 独自生成器の内部の停止と確保量は、道具の予算の保証に含めない。
                call = (f'block\n bind run <- {self.prop}.Gen.run({custom}())\n'
                        f' bind p <- run(generator: {state}, size: size)\n'
                        f' {self.result("Pair.first(p)", "0", "Pair.second(p)")}\nend block')
            else:
                call = self.call(ty, field, f'budget - ({used}) - {sum(costs[i+1:])}', state)
            draws.append(f' bind {pair}: {self.result_type(self.template.type_name(ty))} <- {call}\n')
            values.append(f'{field["name"]}: Pair.first({pair})')
            state = f'Pair.second(Pair.second({pair}))'
            previous = f'deriveUsed{i}'
            draws.append(f' bind {previous} <- {used} + Pair.first(Pair.second({pair}))\n')
            used = previous
        helper = (f'function {self.helper}{self.type_params}({self.join(self.params, f"budget: Integer, generator: {self.random}.Generator, size: Integer")}) -> {self.result_type(self.value_type)}\n'
                  + ''.join(draws) + f' return {self.result(self.target["name"] + "(" + ", ".join(values) + ")", used, state)}\nend function\n')
        minimum = self.graph.minimum[self.target['type']] if self.recursive else 0
        # Gen.runを直接呼ぶ場合も最小量の加算をオーバーフローさせない。
        # Property.checkはこれより小さいsizeの範囲を既に検査する。
        public = (f'/// Generates {self.target["name"]} with a shared recursive-node budget.\n'
                  f'{"public " if self.target["public"] else ""}function {self.name}{self.type_params}({self.params}) -> {self.prop}.Gen[{self.value_type}]\n'
                  f' return {self.prop}.Gen(run: lambda(generator: {self.random}.Generator, size: Integer)\n'
                  f' bind nonnegative <- Integer.maximum(a: size, b: 0)\n'
                  f' bind budget <- {minimum} + Integer.minimum(a: nonnegative, b: 9223372036854775807 - {minimum})\n'
                  f' bind result: {self.result_type(self.value_type)} <- {self.helper}({self.join(self.args, "budget: budget", "generator: generator", "size: nonnegative")})\n'
                  f' return Pair(Pair.first(result), Pair.second(Pair.second(result)))\n'
                  ' end lambda)\nend function\n')
        if self.needs_require:
            require = f'derive_{self.name}_require'
            failure = f'derive_{self.name}_failure'
            self.names.extend((require, failure))
            # 純粋な生成器のAPIにResultや終了のエフェクトを加えない。
            # 予期しないErrorは値へ置換せず、実行時エラーで停止する。
            self.helpers.append(
                f'function {require}[T, E](result: Result[T, E]) -> T\n'
                ' return match result with\n'
                ' case Result.Ok(value) -> value\n'
                f' case Result.Error(_) -> {failure}(divisor: 0)\n'
                ' end match\nend function\n'
                f'function {failure}[T](divisor: Integer) -> T\n'
                ' bind deriveInvalid <- 1 div divisor\n'
                f' return {failure}(divisor: divisor)\nend function\n')
        return self.generated('\n'.join(self.helpers) + helper + public, (self.name, *self.names))
