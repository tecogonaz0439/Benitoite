# Generated-region management

This development tool manages reviewed edits to ordinary Benitoite source. It
uses the real declaration inventory and formatter, and shares byte-range edits,
diffs, input validation, and replay receipts with
[source-migrate](../source-migrate/README.md).

**Current availability:** region management, JSON record conversion, Property
generator/shrinker templates, and ordinary Show/Order implementations are implemented.
Each feature may be requested independently or together in the same managed region.
There is no `generationInfo` function, `--force`, or `detach` command.

Build the readers when their Rust inputs change:

```sh
cargo build -p benitoite-cli --example derive_inventory
cargo build -p benitoite-cli --bin benitoite
```

The current entry points are:

```sh
python3 -B tools/derive/derive.py preview --root /path/to/project --config /path/to/project/derive.json --out /path/to/review
python3 -B tools/derive/derive.py apply --root /path/to/project --config /path/to/project/derive.json --manifest /path/to/review/manifest.json --manifest-sha256 <reviewed-digest>
python3 -B tools/derive/derive.py check --root /path/to/project --config /path/to/project/derive.json
```

An empty `targets` array is accepted. JSON targets generate ordinary Result-based
functions; the [runnable example](examples/People.bnt) and its
[configuration](examples/derive.json) show a two-level record with both codecs and Property functions.
There is no new public `benitoite` subcommand. A relative `--config` is relative
to the current working directory, and `source` paths are relative to `--root`.

## Generation rules 3.2 transition

Generation rules 3.2 preserve refinement predicates in inventory and semantic hashes.
JSON checks outer field and record conditions. Property generation supports the
independent field bounds described below; unsupported conditions are refused
before any writes. The file-level
effect and import-boundary contract continues to apply to
the recursive and polymorphic templates from generation rules 3. Interpreter
versioning is updated separately at release. These versions identify different contracts:

| Contract | Current version |
|---|---|
| Derive configuration | `1` |
| Declaration inventory | `5` |
| Manifest / receipt / persistent generation record | `3` |
| Semantic hash | `5` |
| GENERATOR_VERSION | `3.4.0-refinement` |
| Property.libraryVersion | `2.0.0` |
| Property template revision | `4` |
| Show / Order template revisions | `2` / `2` |

Finish pending old apply/recovery with the saved old tool, then rebuild both
binaries and make one fresh preview for the combined transition. Review its
source diff and new record before applying that exact manifest's SHA-256. The
[record migration protocol](#markers-records-and-review-artifacts) authenticates
old bodies and refuses old manifests; normal check/test and derive check are
both required. The checked-in example already uses the versions above.

## Configuration and declaration input

[config.example.json](config.example.json) illustrates the version 1 settings
including JSON, Property, Show and Order. Use
[examples/derive.json](examples/derive.json) for an executable combined configuration.
The schema and resolved inventory are defined in the
[inventory contract](../../crates/benitoite-cli/examples/derive_inventory/README.md).
The Rust reader rejects duplicate and unknown keys, invalid target declarations,
unknown fields, incomplete custom function pairs, and duplicate JSON keys. Python
does not parse type syntax or implement another type resolver. It follows resolved
record edges through the type tree to detect cycles and hash transitive records.
Templates check supported types, dependency targets, visibility,
and custom signature compatibility before producing review artifacts.

The inventory reads declarations without resolving or checking bodies. Its
success is not a successful normal `check`, `test --check`, or an effects report.

## Inventory 4 and range information

Inventory 4 preserves range indices on every application type and named effect
atom in `ix`: `{"fixed":"top"}` for Top, `{"fixed": Range}` for a closed
range, and `{"rvar": 0}` for a signature-local range variable. These are the
existing exchange representations, including structured path/host/endpoint
ranges and full-width JSON integers for IP addresses. A type row's `rangeKind`
identifies its range kind, or is null for a type that only accepts Top.
Signatures carry ordered `rkinds`, `admission`, and `shape`, preserving both
range quantification and widening/IO conditions. The
[inventory contract](../../crates/benitoite-cli/examples/derive_inventory/README.md)
defines their exact structure. File, Scope and Http imports therefore retain
their ordinary functions and signatures without erasing range information.

Maintenance: `effect_kind` inside `validate_inventory` in
[derive.py](derive.py) copies Rust's `BuiltinEffectId::scope_kind` in
[types/builtin.rs](../../crates/benitoite-core/src/types/builtin.rs). Effect atoms do
not carry a separate range-kind field. When adding or changing a builtin effect,
keep both mappings synchronized: `IO.File.Read` and `IO.File.Write` use `path`,
`Network.Http.Connect` uses `endpoint`, and other effects accept only Top.
A new non-Top effect index is rejected until the Python mapping is updated.

The current declaration inventory emits only `"untargeted"` for `shape`.
Effect operations are outside the declaration list, so `single` and
`topTargeted` do not currently appear in reader output. Their schema and
validation rules retain the existing exchange representation; they do not
indicate that effect operations are included in the inventory.

Semantic hash 5 includes indices in types/effects and the signature's range
kinds, admission and shape. It continues to exclude source positions and display
metadata. Non-Top diagnostic type descriptions expose the exchange index
structure. This transition does not expand the generation templates' supported
types: a non-Top generated source annotation is explicitly refused, and custom
JSON/Property functions with range parameters are refused as polymorphic.

Inventory 5 adds `{tag: "refined", base, binder, predicate}` types. The full
predicate and term schema is documented in the declaration reader's README.
Semantic hashes retain the entire predicate tree and base type, excluding only
the display binder spelling. Private embedded standard functions remain in the
inventory, including functions with refined signatures. Unknown predicate/term
tags, missing or extra keys, invalid constants, and out-of-scope argument indices
are inventory errors. Inventories from versions 1–4 must be recollected.

Show and Order generation refuse targets with refinement rows. Property generation
accepts the independent outer field bounds described in Property generation
contracts and refuses other refinements with `derive.unsupported_refinement`
before writing review artifacts or source edits. Custom field functions do not
bypass unsupported conditions. Unrelated refined function
signatures can be inventoried and hashed without changing generation for an
ordinary target. Generated bodies for ordinary targets are unchanged; inventory,
hash, generator and Property template version metadata require fresh review.
The reader preserves declared record-field refinements. Record-wide `recordPredicate` rows are
validated and hashed independently of field refinements. A selected alias's
`kind: "alias"` descriptor requires a valid `baseRecord` and expanded refined
`aliasType`; optional `aliasConstraints` use the signature constraint schema.
The base record, complete alias type and constraints enter the declaration hash,
and the expanded base contributes a dependency edge to the nominal record.
The alias binder spelling remains display metadata and is excluded from hashes.
Unknown predicates, invalid preceding-field indices, and inconsistent alias
bases are inventory errors. JSON-only generation checks field refinements,
record-wide predicates and refined alias targets as described below. Property
generation allows a record predicate only when it is exactly the conjunction of
its supported field conditions projected onto the record. Independent record
conditions and refined aliases require handwritten Property functions. Show and
Order still explicitly refuse these obligations, including on referenced records
whose fields have no refinement rows.
Ordinary records acquire no optional refinement metadata in their semantic
structures, so their generated text and semantic generation records stay unchanged.
The inventory additionally refuses
`PathBases` fields before generation, including occurrences inside containers or
aliases, retaining the existing JSON/Property unsupported-field explanation.

Configuration remains version 1; manifests, receipts and persistent records keep
their version 3 envelopes. Manifests and records carry `inventoryVersion: 5` and
`hashVersion: 5`; receipts remain bound through the exact manifest digest and
`recordSha256`.
Generation rules are `3.4.0-refinement`, with Property template revision `4`. Rules `3.4.0-refinement`
write generated refinement types as `refinement(x: T) where p`. Rebuild the reader and
formatter, finish any pending old apply/recovery with the saved old tool first,
then make and review a fresh preview. New tools reject old manifests; old
records require the existing authenticated migration protocol. Saved old
manifest bytes and their SHA-256 do not change, but they no longer authorize an
apply with the new tool. A fresh manifest has a new digest, even if the generated
body stays identical. The checked-in example has completed this record migration.

## File-level effects on generation targets

JSON and Property generation require a target module without file-level `uses`.
Generated top-level functions inherit that declaration even when their bodies
perform no effects, which violates the templates' pure-function contracts.
`preview`, initial `apply`, and derive `check` refuse such a target with
`derive.file_effects` before writing review artifacts, source, or records. The
explanation identifies the target, selected features, and original declaration
text and byte interval. If one target is refused, the entire request is refused.
Show/Order-only targets remain accepted, subject to the usual dictionary and
import checks. An empty target list or a file-level declaration only in an
untargeted dependency does not trigger this refusal.

Choose one of these remedies:

- Remove the file-level declaration and write individual `uses` on the functions
  that need those effects. Keep generated JSON/Property helpers pure.
- Move the type definition and its derive target to a model module without
  file-level `uses`, then import that module from the code that performs effects.
  For an already managed target, follow the
  [target relocation procedure](#verification-and-recovery) before generating again.

Changing only the target's `source` is insufficient: it must match the record's
declaring module. There is no separate generated-output destination setting.
Custom JSON/Property callbacks must also have pure merged signatures.

This check also applies to previously generated targets that used to pass derive
`check`; reorganize them before making a new preview. The refusal enforces the
existing purity contract without changing accepted inputs' generated bodies,
semantic hashes, or records. It does not change the generator rules version,
and this check adds no language-version E0908 entry.
It does not make an earlier manifest reusable: `apply` authenticates the tool
sources and binaries as inputs. Finish any pending apply/recovery with the saved
old tool **before** updating it; after updating, make and review a fresh preview
and apply its exact reviewed manifest hash.

## JSON conversion contracts

Import `Benitoite.Unofficial.Json.Codec` for pure `Result` conversions.
`ConversionError` is an extensible record with `path`, `expected`, `found`, and
`reason`. Path steps are `Field(String)`, `Index(Integer)`, and `Key(String)`,
ordered from the outermost container. Show reports the path and kinds, without
automatically including the input payload or reason.

A target supports String, Boolean, Integer, finite Float, noncyclic records,
List, String-keyed Map, and Option of a non-null-accepting supported element.
Record dependencies need their own JSON target; across modules their types and
generated functions must be public. Generic records, recursive records, other
types, and nested Option require custom conversions (recursive record graphs
remain unsupported). Integer and Float require their exact JSON constructors;
NaN and infinities are rejected on both encode and decode.

`json.encode` and `json.decode` name the generated functions; their parameter is
`value`, and both return `Result[..., Codec.ConversionError]`. Functions have
the record's visibility. Fields are processed in declaration order, with the
first failure returned. `json.keys` changes JSON keys, including their Field
path component. Once all fields succeed, the first extra key in key order is
rejected. List errors add an index; Map errors add a key and use key order.
None encodes as null. An automatic Option field decodes missing or null as None;
required fields have no implicit default.

A JSON-only target may have outer field refinements and may be a refined alias
of a record (for example, `Window = refinement(s: Span) where Span.high(s) - Span.low(s) <= 10`).
Import `Benitoite.Unofficial.Refinement` before collecting the inventory. Generated
decoders first decode every field into a private Raw record and reject extra
keys. Only after that complete decode succeeds do they call `Refinement.check`
on fields in declaration order, using already checked preceding fields in
dependent conditions. They construct the base record, check the inventory's
`recordPredicate` if present, and finally check the refined alias if selected.
No refinement condition is silently skipped. A target without refinements
keeps the previous generated source and semantic generation record.

A failed field check returns a `ConversionError` at `Field(jsonKey)`; a failed
record-wide or alias check uses the root path `[]`. `expected` comes from
`Refinement.CheckError.expected`, `found` uses the original JSON kind, and
`reason` is `"refinement not satisfied"`. The expected text uses the same type
display as diagnostics, so a dependent field's expected text names the
preceding field by its generated decode local. That local is always the field
name (for `high: refinement(h: Integer) where low <= h`, the expected text is
`refinement(h: Integer) where low <= h`, also for fields named `raw` or `value`). The generator
chooses its own lowercase names instead: the saved decode parameter
(`deriveInput`), the Raw result and value (`deriveRaw`, `raw`), the `match`
pattern variables (`error`, `original`, and each check's `<field>Checked`), the
check results (`<field>Result`), and the locals of the record-wide and alias
checks (`deriveRecord`, `deriveWhole`, `deriveRecordChecked`, `deriveAlias`, and
their `Result` and `Checked` names). When such a name would equal a field name,
the parameter `value`, or a generator name chosen before it, `Self` is appended
until it no longer clashes (with fields `low` and `lowResult`, the check result
of `low` is `lowResultSelf`). A pattern variable that equals a visible local is
rejected as implicit shadowing, and a `bind` cannot hide a visible local, so the
generator never reuses these names. The failure helper `derive_<decode>_error`
is renamed the same way when it would equal a field name, a declaration of the
source file, or another declaration generated for the target, because a field
local of that name would hide the helper in the decode body. A field named
`value` has the same name as the public decode parameter: the generated body
first binds the parameter to `deriveInput`, reads the original JSON only through
that name, and binds the field with `shadow value`. A refinement binder is
renamed by appending `Self` only when it equals the parameter `value` while the
parameter is still visible (E0341); the renamed binder also avoids the field
names. Other binders keep their spelling. Generation rules `3.3.0-refinement`
introduced these local names;
generated bodies of targets without refined fields are unchanged. Ordinary
conversion errors retain all four error fields and take precedence over
refinement failures, including extra-key errors.

The predicate renderer supports Boolean combinations and comparisons of self,
preceding fields, record projections, Integer/Boolean/String/Unit constants,
linear Integer arithmetic, and the inventory's standard length/size measures.
Unrenderable terms or predicates (including float-class predicates), refinements
inside container elements or function types, and alias constraints are refused
as `derive.unsupported_refinement`. As with ordinary targets, normal
`benitoite check` and `test` after apply remain required; derive checks do not
replace compiler checks of generated bodies.

A `fields` entry can replace the **entire** field conversion with fully qualified
`encode` and `decode` function names. They must be pure monomorphic one-argument
functions from the field type to `Result[Json.Value, Codec.ConversionError]` and
back. Parameter names may differ: generated adapters preserve the codec's
`value` contract. An optional zero-argument `decodeMissing` returns the decoded
field type in the same Result; without it, a custom field is required even when
its type is Option. Failures are relative; generated callers prepend the field.
This also permits explicit numeric conversion or an injective nested-Option
representation. Custom function bodies and their roundtrip properties remain
the user's responsibility.

For supported values and custom functions that satisfy the same law,
`decode(encode(x)) = Ok(x)`. This does not promise preservation of arbitrary JSON
text, duplicate-key detection, or numeric representation across parse/stringify.
Parsing errors remain `Json.ParseError`; combine parse and decode explicitly.
The codec requires no Fail effect. An application may explicitly call
`Failure.fromResult` at its own boundary, as the example's `requirePerson` does.

After building the binaries, the checked-in example can be verified with:

```sh
python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json
benitoite check tools/derive/examples/People.bnt
benitoite test tools/derive/examples/People.bnt
benitoite check tools/derive/examples/Bounded.bnt
benitoite test tools/derive/examples/Bounded.bnt
```

The generated source and version 3 persistent record are checked in. They use
Property library 2.0.0; the first command verifies both record and source. To regenerate, use
the preview/review/apply commands above with the example's root and config.

[Bounded.bnt](examples/Bounded.bnt) adds `Sample`, whose Integer interval, List
length and String character-count fields have both JSON and Property targets.
Its tests run a generated roundtrip property and show that size=0 preserves the
declared minimum lengths. `Span` has a nonnegative `low` and a `high` that must
be at least `low`; the JSON-only alias target `Window` additionally limits their
difference to 10. Its tests show successful conversion and errors at `low`,
`high`, and the root path for the alias condition. That relationship requires
handwritten Property functions, so the configuration requests only JSON for
`Window`. These refined declarations are kept in their own module; `People.bnt`
continues to serve as the ordinary-record exchange example.

## Property generation contracts

`property.generator` and `property.shrinker` name ordinary functions returning
`Property.Gen[Record]` and `Property.Shrinker[Record]`. Visibility matches the
record. Monomorphic targets retain their zero-argument API. Generic targets take
the generators/shrinkers for used parameters in declaration order, with labels
`element`, `element2`, etc. Phantom parameters require no argument. For example,
`genBox[T](element: Property.Gen[T]) -> Property.Gen[Box[T]]` takes one generator.
Write a type annotation on the binding when phantom arguments cannot be inferred;
Benitoite function calls do not accept explicit type arguments.

Property fields support String, Boolean, Integer (the full signed 64-bit range),
finite Float, records, List, String-keyed Map, and Option. Property-only nested
Option preserves None/Some(None); adding JSON still requires custom JSON
conversions for that field. A referenced record needs a Property target and must
be public across modules. Opaque targets still require checked handwritten
construction. Arbitrary data, function/resource fields without whole-field
custom functions, higher-kinded targets, cross-module cycles, and nonregular
recursion are refused. Recursive edges must pass the same type parameters in the
same declaration order. JSON retains its monomorphic, noncyclic scope.

An outer field refinement can specify an Integer interval, a List length interval
(including nonempty lists), or a String character-count interval. Bounds must be
integer constants compared with the field itself or with `List.length` /
`String.characterCount` of that field. Equality, inclusive and strict bounds,
reversed comparisons, conjunctions and repeated refinement layers are supported.
Missing Integer bounds extend to the signed 64-bit endpoints. Lengths have a
nonnegative lower bound. An inconsistent interval returns
`derive.empty_refinement` before artifacts or edits are written.

Bounded generation uses `Property.integer`, `Property.listOfLength` and
`Property.stringOfLength`. For List and String, size limits the selected upper
bound but never reduces the declared minimum: the effective maximum is
`min(upper, max(minimum, size))`. Thus size=0 still produces the required minimum
length. A final refinement check fixes the declared field type; a failed check
does not cause another draw. An unexpected constructor or check error stops
execution as a runtime error; it never substitutes a default value. Recursive List fields reserve the minimum cost of
every required child before generating earlier children, and bound the number
of children by the shared budget.

The generated shrinker uses `Property.refineShrinker` to retain only candidates
that pass the field refinement. This adapter is necessary for the generated
record functions to typecheck; ordinary shrinkers cannot be used at a refined
field type.

Use handwritten functions for conditions involving preceding fields or the
whole record, disjunctions, excluded values, other measures (including
`String.byteLength`), refinements inside containers, and refined record aliases.
These return `derive.unsupported_refinement`, including on referenced records;
custom field functions do not bypass that refusal. The record predicate collected
from supported field bounds is retained and checked against their projected
conditions, so an additional whole-record obligation is never silently dropped.

The inventory is version 5. The tool collects declaration identities and
edges with resolved type arguments, computes strongly connected components, and
finds a minimum finite base before generating source. Required record fields add
their minima; None and empty List/Map need no children. A required-field cycle
without a finite base returns `derive.no_finite_base`; changing recursive type
arguments returns `derive.non_regular_recursion`. Refusal happens before review
artifacts or source edits are written.

For each recursive component, size means additional record nodes beyond that
minimum. Internal ordinary functions receive a total budget and return the value,
actual node consumption and next random state. Each record costs one node;
remaining required fields/elements reserve their minima before an earlier child
runs. Containers bound their child counts by the remaining budget, and subtract
actual consumption rather than duplicating the available budget. Thus size=0
makes a finite base; `max(size, 0)` extra nodes are available. Independently
recursive components use independent minima/budgets. Nonrecursive containers
retain the existing size meaning. Factories for children are evaluated inside
Gen.run, so constructing a recursive generator terminates. This bounds recursive
record nodes, not String allocation or arbitrary user-supplied generators.
Random state passes through fields in declaration order and container elements
in their draw order. String Map draws keys before values and keeps the first
value for duplicate keys without retry.

Recursive shrinkers defer factory assembly until candidates are requested. They
first delete recursive containers in field order (None, then the existing
List/Map deletion orders), then shrink one field at a time in declaration order.
Required record fields shrink their own contents; a child of the same type never
replaces its parent. Standard rules exclude self candidates and never increase
recursive record-node counts; at equal counts they retain the existing leaf
order. Recursive container replacements also filter self candidates. Custom
shrinker termination and cycles remain the caller's responsibility, bounded by
`maxShrinks`, `maxShrinkWork`, and `limitReached` in Property.check.

Only the standard containers' required equality constraints propagate to the
outer shrinker signature; generators do not acquire them. A direct `T` field
requires no equality. Its supplied Shrinker must exclude self candidates itself,
since values of an unconstrained `T` cannot be compared. Phantom parameters need
neither a Gen/Shrinker argument nor trait constraints. Each field factory and
candidates callback is deferred until reached. The built-in rules are those of
[Property](../../crates/benitoite-core/src/prelude/stdlib/Test/Property.bnt).
Field relationships are not inferred: use handwritten functions for the whole
record when relationships must be preserved.

A `fields` entry may specify fully qualified `gen` and `shrink` functions
**together**. Each must be pure, monomorphic, and take zero arguments, returning
`Property.Gen[FieldType]` and `Property.Shrinker[FieldType]` respectively. This
replaces the entire field, including an otherwise unsupported field type.
Signatures are checked before artifacts are written and hashed in the generation
record. The functions' bodies and distributions remain the user's responsibility.

The [example](examples/People.bnt) generates JSON and Property in one region and
runs JSON roundtrips from `generatedJsonRoundtrip`, one ordinary `@test`. It
matches Property.check and returns Property.formatFailure as a String error.
`test --check` executes no generator, shrinker, or property; no special attribute,
seed CLI flag, or new structured counterexample report is introduced.

For replay, keep the seed/config, type structures, custom functions, property,
and tool/library rule versions. Attach the generation record (including
`generatorVersion` and the target's `configSha256`) to a saved failure report;
no identification function is generated. The library failure retains original
and reduced inputs and messages, but a lossy show function cannot reconstruct
the input. Preserve a concrete counterexample as a fixed test for long-term use.

## Show and Order generation contracts

Set `"show": true` and/or `"order": true` on a target. Omitted or false flags
generate nothing for that class; values other than booleans are rejected.
Neither JSON nor Property is required for a Show/Order-only target.
The tool imports `Benitoite.Trait` when needed, reusing an existing alias by
resolved module identity. It emits ordinary `implement Trait.Show[Record]`
and `implement Trait.Order[Record]` declarations in the record's owner module,
then passes their source through the normal formatter.

Show uses the local type name, field names and declaration order. For example,
`Person(name: "Ada", age: 7)` is displayed with the String field's quotes and
escapes supplied by its own Show dictionary. The display is not a serialization
format. Order compares fields in declaration order and returns the first
non-Equal result, evaluating later fields only after Equal. All equal fields
produce Equal. This does not imply builtin equality or a `key` constraint.

Targets may have value type parameters and regular self/mutual recursion within
one module, with the same arguments in declaration order on recursive edges.
The tool registers generated implementation heads first, then computes required
parameter class constraints to a fixed point; it emits ordinary constrained
implementations, for example `implement[T: Trait.Show] Trait.Show[Node[T]]`.
Phantom parameters get no class requirement. Order does not imply equality.
The tool never introduces recursive dictionary values into the core. Each
requested field dictionary must resolve from generated signatures or an existing
handwritten implementation; otherwise `derive.missing_implementation` explains
the field and requirement. The normal check after apply remains required for
bodies and builtin constraints. Generated dependencies must explicitly request
the corresponding class: Show does not imply Order or request Show for another
record. Deep finite values still consume display space and runtime stack budget;
these templates do not remove runtime limits or guarantee arbitrary dictionary
termination. Empty record declarations retain the parser's E0201 diagnostic.

Handwritten implementations, implementations in another region, and polymorphic
implementations with the same resolved class/type head block generation with
`derive.overlapping_implementation` and the previous location. Input declarations
already containing duplicates retain the compiler's E0702 diagnostic. Only an
implementation for the same target and class in its authenticated previous
generated region may be replaced. Handwritten bytes outside the region are kept.

Private, package-public and public records use the same generation scheme;
`implement` does not acquire a public modifier. An opaque record may explicitly
request Show/Order in its owner module. Review the `traitTarget` row in
`generated.json`, including its `opaque` flag, to approve revealing its fields.
Combining that request with automatic JSON or Property construction rejects
the entire request with `derive.opaque_target`.

## Markers, records, and review artifacts

Each region uses exact complete comment lines:

```text
// benitoite-derive:begin person
... ordinary generated functions and required imports ...
// benitoite-derive:end person
```

Missing regions normally append to the declaring `.bnt` file. If new imports are
required, one new region is placed after module documentation, header declarations,
and existing imports, and before the first ordinary declaration; it contains all
newly required imports for that source. This placement follows the parser's requirement that imports precede declarations.
If every existing region follows declarations and no new region is being added,
new imports are refused: add an appropriate handwritten import before declarations
and preview again.

With file-level `uses`, required imports must precede that declaration. Inventory
3 supplies the original `fileUses` and `importInsertLimit`; `preambleEnd` still
ends at documentation/header metadata. The current region format holds imports
and generated declarations together. Such a region cannot be inserted before
`uses`, because ordinary declarations must follow it. If new imports are needed,
preview refuses with the required import lines: add them by hand after existing
imports and before `uses`, then preview again. Existing regions after `uses`
cannot receive new imports, even before the first ordinary declaration. A region
before `uses` cannot be rewritten with generated declarations; move the whole
managed region after `uses`, preserve its body, and preview again after providing
any needed handwritten imports. With the needed handwritten imports in place, new regions and regions after
`uses` can be generated for Show/Order-only targets. JSON/Property targets are
refused under the [file-level effect rule](#file-level-effects-on-generation-targets),
even when every required import is already present.

Generated top-level functions receive the file's effects like handwritten ones.
Custom JSON/Property functions are validated using their merged signatures.
Generation and derive `check` do not check bodies: the harness must also run
normal `benitoite check`/`test` after apply and inspect the reports before execution.

Existing regions are edited only between the marker lines. Original
UTF-8 byte offsets are used; handwritten bytes, CRLF line endings, and marker
lines outside that body are preserved. Duplicate, nested, unmatched, or malformed
markers are rejected. An existing region without its generation record is treated
as handwritten code. A changed body is rejected rather than overwritten.

The persistent record is `<config-stem>.generated.json` beside the config. It
contains `version: 3`, `inventoryVersion: 5`, `hashVersion: 5`,
`generatorVersion: "3.4.0-refinement"`, and ordered `targets`. Each target
contains `source`, `region`, the resolved `type`, and these SHA-256 hashes:

| Key | Input |
| --- | --- |
| `declarationSha256` | Visibility, name, type parameters, ordered fields and resolved types, nominal dependencies. |
| `dependenciesSha256` | Transitive resolved record structures, keyed by resolved identity. |
| `customSignaturesSha256` | Configured custom functions with resolved names and signatures. |
| `configSha256` | Sorted-key JSON with absent `fields` and JSON `keys` normalized to empty objects. |
| `outputSha256` | Exact generated body bytes **after** the real formatter runs. |

Positions, annotation spelling, and source metadata are excluded from structural
hashes. Comments and whitespace in declarations therefore do not require
regeneration. Raw input hashes for a reviewed apply still include those bytes.
Changing the management rules or templates requires a `GENERATOR_VERSION` bump.
Semantic hashes explicitly select typed structure, canonical identities, normalized
visibility and opaque/access boundaries, field order, selected custom signatures,
and normalized configuration. Metadata, source positions, display text, package
display names, and unrelated functions are excluded. Canonical JSON uses UTF-8,
sorted object keys, no whitespace, ensure_ascii=false, and no non-finite numbers.
Target rows also record `inventoryVersion`, `hashVersion`, `fieldOrder`, selected
`templates` and their revisions, `propertyLibraryVersion` (currently `2.0.0`),
and `implementationDependencies` (empty for JSON/Property-only targets).
Show/Order dependencies record resolved classes, target trees, declaring modules,
parameter kinds/bounds, class constraints and method signatures, or the selected
generated target/region and template revision. Source positions and display
metadata are excluded. `traitTarget` records the explicit class selections and
opaque status for review. Show/Order templates use revision `2`, Property uses
revision `4`, and JSON retains revision `1`. `declarationGraph` lists reachable
declarations in name order with resolved argument-bearing edges, component
members, minimum finite bases and parameter/equality requirements; cycles are
never expanded into recursive JSON. `budgetRule`, `generatedSignatures`, and
`dependencyPlans` include the budget rule, inferred constraints, dependency
configuration/custom signatures, and selected implementations. `semanticSha256`
hashes all this semantic metadata. `outputSha256` separately authenticates the
formatted body bytes. Changing a dependency therefore requires review of every
reachable managed region even when some body bytes stay identical.

Version 1 and 2 records, and version 3 records from older inventory, hash, or generator
rules (including `3.0.0-syntax-batch4`), require migration: `check` returns `derive.migration_required`
without writing. Finish any pending old apply/recovery with the saved old tool
and its manifest/receipt first. New `preview` includes the previous record in `manifest.migration` and marks its
semantic hashes incomparable, so old input/record hashes remain visible for
review rather than silently gaining a new approval. It authenticates the existing region
against the old `outputSha256` before proposing replacements; mismatching bytes
return `derive.modified_region`. Old semantic hashes are never recalculated as
new approvals. Review the source diff **and** the version 3 record, then apply
the new manifest by its exact reviewed SHA-256. A record-only migration may
have an empty source diff. New apply refuses old manifests with
`derive.incompatible_manifest`; receipts remain bound to the exact manifest
hash, so an old receipt cannot authorize a new plan. Reapply and recovery after
a final record-write failure retain the same protocol. Version 3 receipts carry
`version`, `generatorVersion`, and `recordSha256` as well as the exact manifest
hash and post-apply file hashes. The shared edit protocol first saves its file
receipt; if interrupted before derive adds these fields, reapply verifies that
receipt against the exact version 3 manifest and current files before completing
metadata and the generation record. Old manifests remain rejected. The seed and
Property.libraryVersion alone do not reproduce an old generated distribution;
keep the generator rule version and a concrete saved counterexample too.

The checked-in People/Address example has completed this combined migration.
Person requests Show, while Address requests Show and Order; Person.scores
contains a Map without an Order dictionary, so Person does not request Order.
Old List-returning shrinkers must be rewritten as deferred ShrinkStep sequences;
there is no default adapter that first constructs the complete list. Config now
requires maxShrinkWork and Counterexample includes shrinkWork after shrinks.
Seed alone does not reproduce a counterexample across these rule changes; retain
Property.libraryVersion, GENERATOR_VERSION, config, handwritten sources and
the concrete input.

Opaque target types require handwritten checked construction. JSON decoding
and Property generator/shrinker generation are refused for opaque records/data,
even in the owner module. Normal records containing opaque fields require
explicit custom encode/decode or gen/shrink functions for those whole fields.

`preview` writes three review artifacts to a fresh output location; apply adds
the receipt:

| Artifact | Content |
| --- | --- |
| `manifest.json` | Version 3 plan (inventory 5 / hash 5): generator version, canonical root/config, all filesystem input hashes, embedded input hashes, exact before/after edits, old record hash or absence, new record. |
| `changes.diff` | Unified source diff from source-migrate; empty for a record-only change. |
| `generated.json` | Proposed new generation record for review. |
| `manifest.json.receipt.json` | After apply: reviewed manifest hash and post-apply hashes for all filesystem inputs. |

Preview never overwrites an existing artifact or the persistent record. Reuse a
new review directory for each preview. Review both the source diff and proposed
record, then calculate/confirm the SHA-256 of the exact reviewed manifest bytes.
The printed preview digest identifies those bytes; it is not automatic approval.

`apply` requires that digest. It checks config, tool sources and reader/formatter
binaries, all inventory filesystem inputs (including read-only external package
inputs), embedded inputs, existing record state, and the current generation plan
before writing. Edit destinations must be safe root-relative target sources;
external inputs cannot become edit destinations. Changed inputs, records,
handwritten regions, and conflicting names or import aliases cause refusal.
Required imports belong inside a region. Templates use resolved module identity
to reuse existing aliases rather than modifying handwritten imports. Import
requests use the inventory's `importPath`; a required module absent from that
inventory is rejected before preview writes anything. The reader includes Json.Codec for JSON and Test.Property for Property, with
their dependencies, even when the target has no handwritten imports. Their
inputs are therefore covered before approval.

`check` regenerates and compares both the current record and generated bodies. It
does not write files. It detects structure/config/template changes even when old
generated functions still type-check or happen to have identical output text.
Formatter changes inside a region are changes too: output is formatted before
its hash is saved, and later edits to those bytes cause a mismatch.

## Verification and recovery

The required sequence is preview → human review →
apply → normal `benitoite check`/`test` → **derive check**. A second preview must
have an empty source diff and unchanged proposed record. Normal `benitoite check`
does not read generation records and cannot replace derive check. Generation
does not establish that custom function bodies implement the intended semantics.

Validation refusal happens before source writes. As with source-migrate, there
is no lock excluding concurrent external edits after validation and no atomic
multi-file transaction. IO failure during writes returns nonzero; inspect the
remaining diff and receipt before retrying. The record is written after source
edits and the receipt. If only the final record write fails, reapply the same
reviewed manifest: the source receipt verifies all post-apply inputs and allows
finishing the record write without rewriting source. A changed record is rejected
unless it is precisely the old or proposed state for that recovery. If no receipt
was saved after a partial source write, inspect/restore the exact pre-apply state
before retrying; do not delete protection data to force acceptance.

To stop managing a target, manually keep the generated body and remove:

1. Its begin and end marker lines.
2. Its target entry in the config.
3. Its target entry in the generation record (or the record file if none remain).

Then run derive check for remaining targets and normal check/test for the source.
These manual changes also invalidate older reviewed manifests and receipts.

To relocate an already managed type to a pure model module, first finish any
pending apply/recovery with the tool that created its manifest. Stop managing
the old target using the three steps above, keeping the old body for review.
Move the type definition, update imports and references, and remove obsolete
generated helpers or implementations as part of the reviewed source edit.
Configure a new target with the new declaring `source` and resolved type name;
do not transfer the old markers or generation-record entry as approval for the
new target. Review a fresh preview and record, apply its exact manifest hash,
and have the harness run normal check/test and derive check for all remaining
and new targets. No automatic region or type relocation is provided.

## Diagnostics and self-tests

Failures print an English explanation to stderr. Target-related failures include
the source path, original half-open UTF-8 byte interval, and resolved target;
compiler diagnostics retain their own codes/positions. There is no separate
diagnostic JSON schema or D-number system.

| Exit | Meaning |
| --- | --- |
| 0 | Matching check, successful preview/apply, or verified reapplication. |
| 1 | Generation unavailable/impossible, collision, input/record/body mismatch, formatting or IO failure. |
| 2 | Invalid arguments or configuration syntax/schema. |

Run the self-tests after building the two binaries:

```sh
python3 -B tools/derive/test_derive.py
```

They use temporary projects and the real reader, formatter, source-migrate, and
normal check/test. Small fixed generation functions isolate the management
contract, and real JSON templates additionally test conversions through the VM. The suite checks first apply,
replay, empty second diff, structural changes, handwritten protection, collisions,
CRLF/UTF-8 offsets, all-input verification, unsupported settings, and record-write
recovery. JSON cases also cover nested records/containers, missing/null Option,
field and key order, renamed/literal keys, custom conversions, lossy types,
signature rejection, file-level effects on custom and generated functions,
import boundaries and stale generation records. Property cases check field-order
random state and size, one-field shrinking, custom functions, nested Option,
replay, unsupported types, and the combined JSON roundtrip example. The suite
does not invoke an LLM or modify repository fixtures.
