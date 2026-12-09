//! 標準ライブラリの実行本体の登録順から、検査用の宣言の表を生成する
//! （設計書 07-03「Implementation conventions and static checks」）。

use std::error::Error;
use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};

use benitoite_core::builtin_catalog::Capability;
use benitoite_std::builtins::funcs::PARTS;

fn main() -> Result<(), Box<dyn Error>> {
    let mut source = String::from(
        "//! `cargo run -p benitoite-std --example gen_builtin_catalog` で生成する。手で直さない。\n\
         //! `scripts/check.sh` の `builtin_catalog_generated` が再生成を照合する\n\
         //! （設計書 07-03「Implementation conventions and static checks」）。\n\n\
         use super::{BuiltinMetadata, Capability};\n\n\
         pub(super) static BUILTINS: &[BuiltinMetadata] = &[\n",
    );
    for (index, decl) in PARTS.iter().flat_map(|part| part.iter()).enumerate() {
        u16::try_from(index)?;
        let capability = match decl.capability {
            Capability::Pure => "Pure",
            Capability::State => "State",
            Capability::Io => "Io",
        };
        writeln!(
            source,
            "    BuiltinMetadata {{ name: {:?}, capability: Capability::{capability}, arity: {} }},",
            decl.name, decl.arity,
        )?;
    }
    source.push_str("];\n");

    let mut formatter = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let input = formatter
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("missing rustfmt stdin"))?
        .write_all(source.as_bytes());
    let output = formatter.wait_with_output()?;
    input?;
    if !output.status.success() {
        return Err(io::Error::other(format!("rustfmt exited with {}", output.status)).into());
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../benitoite-core/src/builtin_catalog/generated.rs");
    std::fs::write(&path, output.stdout)?;
    println!("wrote {}", path.display());
    Ok(())
}
