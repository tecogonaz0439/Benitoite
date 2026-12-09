# Benitoite

Japanese translation: [README-ja.md](README-ja.md)

Benitoite is a statically typed functional scripting language for automating everyday tasks; scripts end in `.bnt` and are run with the `benitoite` command. Before anything runs, `benitoite` checks the types of the script and the effects it declares, such as writing files or starting commands. The checks guarantee only that the script follows these rules; they do not guarantee that it does what you intended, that an outside operation succeeds, or that it finishes.

## Getting started

To build from source, you need Rust and a C compiler. From the root of the repository:

```sh
cargo install --locked --path crates/benitoite-cli
benitoite skill install
```

See [Installing Benitoite](docs/reference/install.md) for supported systems, updating, and uninstalling.

## Documentation

- [Benitoite Language Reference](docs/reference/benitoite.md): the language, the command line, and the standard library
- [Installing Benitoite](docs/reference/install.md)
- [Security policy](SECURITY.md)
- [Changes and migration](CHANGELOG.md)
- [Japanese translation of the language reference](docs/ja/reference/benitoite.md)
- [Japanese translation of the installation guide](docs/ja/reference/install.md)
- [Design documents](docs/design/README.md) ([Japanese translation](docs/ja/design/README.md))
- [Development derive tool](tools/derive/README.md)

## Related projects

[BenitoiteHarness](https://github.com/tecogonaz0439/BenitoiteHarness) is a prototype coding-agent harness whose restricted mode lets the agent only write, check, and run Benitoite scripts and read files in the project.

## Status

The current version is `0.0.15` ([changes and migration](CHANGELOG.md#0015-yamagoe)). Source-only release. No executables are provided. Executables will be provided from `0.1.0`.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option (`MIT OR Apache-2.0`).

Copyright (c) 2026 tecogonaz and Benitoite contributors
