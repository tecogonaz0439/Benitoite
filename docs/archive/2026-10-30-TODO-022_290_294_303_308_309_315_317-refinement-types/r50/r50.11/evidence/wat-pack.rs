use std::{env, fs, path::Path};
fn main() {
    for path in env::args_os().skip(1) {
        let path = Path::new(&path);
        let bytes = wat::parse_file(path).expect("WAT fixture");
        fs::write(path.with_extension("wasm"), bytes).expect("Wasm output");
    }
}
