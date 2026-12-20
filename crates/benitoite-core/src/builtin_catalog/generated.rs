//! `cargo run -p benitoite-std --example gen_builtin_catalog` で生成する。手で直さない。
//! `scripts/check.sh` の `builtin_catalog_generated` が再生成を照合する
//! （設計書 07-03「Implementation conventions and static checks」）。

use super::{BuiltinMetadata, Capability};

pub(super) static BUILTINS: &[BuiltinMetadata] = &[
    BuiltinMetadata {
        name: "%Integer.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.divide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Float.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.divide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Decimal.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Decimal.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%String.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%String.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%String.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%String.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%String.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Character.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Character.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Character.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Character.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Byte.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Byte.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Byte.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Byte.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%eq",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%ne",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer.shiftRightUnsigned",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Float.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.truncate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isNaN",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.floor",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.ceiling",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.round",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.squareRoot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isFinite",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isInfinite",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isPositiveInfinity",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isNegativeInfinity",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isPositiveZero",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float.isNegativeZero",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isASCIIDigit",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isASCIIWhitespace",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.byteLength",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.characterCount",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.byteSlice",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "String.characterSlice",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "String.characterAt",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.isEmpty",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.contains",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.startsWith",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.endsWith",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.byteIndexOf",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.split",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.lines",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.join",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.trim",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.replace",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "String.repeat",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.characters",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.fromCharacters",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.charactersIn",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "String.isPattern",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.matches",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.inspectPattern",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Boolean.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Byte.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Byte.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Byte.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Byte.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Byte.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Byte.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Byte.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Byte.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Byte.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Decimal.round",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Decimal.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Decimal.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Decimal.truncate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Decimal.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Decimal.fromFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Decimal.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Decimal.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "List.length",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "List.isEmpty",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "List.head",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "List.tail",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "List.get",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.prepend",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.append",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.concatenate",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.reverse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "List.take",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.drop",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.range",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.contains",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "List.sort",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%List.length",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%List.getFront",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%List.getBack",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%List.slice",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "List.getFront",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Map.empty",
        capability: Capability::Pure,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Map.fromList",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Map.toList",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Map.replaceValues",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Set.empty",
        capability: Capability::Pure,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Set.fromList",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Set.toList",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "IOError.message",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "IOError.kind",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Reference.new",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Reference.get",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Reference.set",
        capability: Capability::State,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Reference.update",
        capability: Capability::State,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Lazy.force",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Task.all",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Task.allOk",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Task.race",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Task.withTimeout",
        capability: Capability::State,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Task.await",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "TaskGroup.open",
        capability: Capability::State,
        arity: 0,
    },
    BuiltinMetadata {
        name: "TaskGroup.spawn",
        capability: Capability::State,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Trait.showString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Trait.showCharacter",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.write",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.writeLine",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.writeError",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.writeErrorLine",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.readLine",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.readAll",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readText",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.writeText",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.appendText",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.openReader",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readLine",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "IO.File.closeReader",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.arguments",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.exit",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Clock.sleep",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Clock.monotonicMilliseconds",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.Assert.equal",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.Assert.notEqual",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.Assert.isTrue",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.Assert.fail",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isAlphabetic",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isNumeric",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isWhitespace",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isUppercase",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.isLowercase",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.toUppercase",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Character.toLowercase",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.toUppercase",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.toLowercase",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Map.get",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Map.set",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Map.remove",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Map.contains",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Map.size",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Map.keys",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Map.values",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Set.contains",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Set.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Set.remove",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Set.size",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Set.union",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Set.intersection",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Set.difference",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.toUTF8",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.fromUTF8",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.empty",
        capability: Capability::Pure,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Bytes.fromList",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.fromIntegers",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.fromHex",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.fromBinary",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.toList",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.toHex",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.toBinary",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.length",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Bytes.get",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Bytes.slice",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Bytes.concatenate",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Bytes.readUnsigned",
        capability: Capability::Pure,
        arity: 4,
    },
    BuiltinMetadata {
        name: "Bytes.readSigned",
        capability: Capability::Pure,
        arity: 4,
    },
    BuiltinMetadata {
        name: "Bytes.fromUnsigned",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Bytes.fromSigned",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "NetworkError.kind",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "NetworkError.message",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.readAllLines",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Console.readAllBytes",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.scriptDirectory",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.environmentVariable",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.workingDirectory",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Clock.now",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Clock.localOffsetMinutes",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readBytes",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readLines",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.exists",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.info",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.listDirectory",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.walk",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.canonicalize",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.writeBytes",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.appendBytes",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.createDirectory",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.remove",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.removeTree",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.rename",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readChunk",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.openWriter",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.write",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.writeLine",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.writeChunk",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "IO.File.closeWriter",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.run",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.runAttached",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.shell",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Random.integer",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Random.float",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Random.boolean",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Random.shuffle",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Random.choose",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "IO.Random.fromSeed",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "IO.Random.nextInteger",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "IO.Random.nextFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "IO.Random.shuffleWith",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Path.join",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Path.joinAll",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.parent",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.fileName",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.stem",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.extension",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.withExtension",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Path.isAbsolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.components",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Path.normalize",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Json.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Json.stringify",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Json.stringifyPretty",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Regex.compile",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Regex.isMatch",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Regex.find",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Regex.matchText",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Regex.matchByteStart",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Regex.matchByteEnd",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Regex.group",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Regex.namedGroup",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Regex.replaceFirst",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Regex.findAt",
        capability: Capability::Pure,
        arity: 4,
    },
    BuiltinMetadata {
        name: "Regex.spanAt",
        capability: Capability::Pure,
        arity: 4,
    },
    BuiltinMetadata {
        name: "Regex.maxStringBytes",
        capability: Capability::Pure,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Csv.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Csv.parseWith",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Csv.parseWithHeader",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Csv.format",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Csv.formatWith",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Time.fromUnixSeconds",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Time.fromUnixMilliseconds",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Time.toUnixSeconds",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Time.toUnixMilliseconds",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Time.addMilliseconds",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Time.differenceMilliseconds",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Time.toDateTime",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Time.fromDateTime",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Time.formatISO8601",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Time.parseISO8601",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Time.format",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Encoding.base64Encode",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Encoding.base64Decode",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Encoding.base64UrlEncode",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Encoding.base64UrlDecode",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Hash.sha256",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.Network.Http.listen",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.Network.Http.listenerPort",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.Network.Http.accept",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.Network.Http.respond",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Network.Http.requestOf",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Network.Http.closeListener",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Network.Http.closeExchange",
        capability: Capability::State,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Network.Http.pathSegments",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.Network.Http.send",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer8.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer16.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer32.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.div",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.mod",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.add",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.subtract",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.multiply",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.divide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.negate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer8.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer8.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer16.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer16.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Integer32.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Integer32.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger16.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger32.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%UnsignedInteger64.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "%Float32.less",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.lessOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.greater",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Float32.greaterOrEqual",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Float32.toString",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer16.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer16.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer16.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer16.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer16.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer32.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer32.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer32.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer32.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer32.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.fromInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.toInteger",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.toDecimal",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.fromDecimal",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.minimum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.maximum",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.floorDivide",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.floorModulo",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Float32.fromFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.toFloat",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.parse",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.truncate",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isNaN",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isInfinite",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.absolute",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.floor",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.ceiling",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.round",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.squareRoot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isFinite",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isPositiveInfinity",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isNegativeInfinity",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isPositiveZero",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Float32.isNegativeZero",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer8.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer8.shiftRightUnsigned",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer16.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer16.shiftRightUnsigned",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Integer32.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Integer32.shiftRightUnsigned",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger16.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger32.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.bitwiseAnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.bitwiseOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.bitwiseExclusiveOr",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.bitwiseNot",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.shiftLeft",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "UnsignedInteger64.shiftRight",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Scope.checkHost",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Scope.checkPath",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Scope.checkEndpoint",
        capability: Capability::Pure,
        arity: 5,
    },
    BuiltinMetadata {
        name: "Scope.checkPathIn",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Scope.pathInValue",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Scope.widenPathIn",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Scope.pathMatches",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Scope.hostMatches",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.Log.emit",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.Log.enabled",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "SourceLocation.here",
        capability: Capability::Pure,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Log.formatRecord",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.displayWidth",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.displayWidthCJK",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "String.displayWidthPadStart",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.displayWidthPadEnd",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.displayWidthPadStartCJK",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "String.displayWidthPadEndCJK",
        capability: Capability::Pure,
        arity: 2,
    },
    BuiltinMetadata {
        name: "%Format.Integer",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Integer8",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Integer16",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Integer32",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Byte",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.UnsignedInteger16",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.UnsignedInteger32",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.UnsignedInteger64",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Float",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Float32",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Decimal",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.String",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Character",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "%Format.Boolean",
        capability: Capability::Pure,
        arity: 8,
    },
    BuiltinMetadata {
        name: "Http.checkRequestIn",
        capability: Capability::Pure,
        arity: 4,
    },
    BuiltinMetadata {
        name: "Http.requestInValue",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Http.widenRequestIn",
        capability: Capability::Pure,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readTextIn",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.readBytesIn",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.writeTextIn",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.appendTextIn",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.writeBytesIn",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.File.appendBytesIn",
        capability: Capability::Io,
        arity: 2,
    },
    BuiltinMetadata {
        name: "Benitoite.Network.Http.sendIn",
        capability: Capability::Io,
        arity: 1,
    },
    BuiltinMetadata {
        name: "Benitoite.IO.Process.pathBases",
        capability: Capability::Io,
        arity: 0,
    },
    BuiltinMetadata {
        name: "Scope.checkPathInAt",
        capability: Capability::Pure,
        arity: 3,
    },
    BuiltinMetadata {
        name: "Refinement.check",
        capability: Capability::Pure,
        arity: 1,
    },
];
