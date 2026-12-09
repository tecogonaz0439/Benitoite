//! 組み込みの関数の番号・宣言・型の表。実行本体を含まない
//! （設計書 02-08「Calling built-in functions」、02-09「Built-in operations and handler tables」）。

pub mod checked_regex;
pub mod checked_scope;
mod generated;
pub mod table;

/// 組み込みの関数の番号（組み込みの表の中の位置）。組み込みの関数は 65536 個に満たない。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BuiltinId(pub u16);

/// 組み込みの関数の権限。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Capability {
    Pure,
    State,
    Io,
}

/// 番号で引ける組み込みの関数の宣言。番号は生成した表の添字である。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuiltinMetadata {
    pub name: &'static str,
    pub capability: Capability,
    pub arity: u16,
}

/// 番号に対応する宣言を返す。表にない番号なら `None`。
pub fn builtin_decl(id: BuiltinId) -> Option<&'static BuiltinMetadata> {
    generated::BUILTINS.get(usize::from(id.0))
}

/// 修飾した名前（`BuiltinMetadata::name`。`String.byteLength`、`Benitoite.IO.Console.writeLine` など、
/// 標準ライブラリのソースで宣言する名前）から番号を引く。表にない名前なら `None`。
pub fn lookup_builtin(name: &str) -> Option<BuiltinId> {
    let index = generated::BUILTINS
        .iter()
        .position(|decl| decl.name == name)?;
    u16::try_from(index).ok().map(BuiltinId)
}
