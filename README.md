# rusty-kode

`rusty-kode` is an experimental Rust port of [Radon](https://github.com/rubik/radon), a Python package and command-line tool for calculating code metrics such as cyclomatic complexity, Halstead metrics, raw metrics, and maintainability index.

This project is at an early stage and is not ready for production use.

## Current status

The command currently:

- reports the application version when invoked with `--version`;
- displays top-level help when invoked without arguments;
- preserves non-empty argument sequences for downstream dispatch.

The library currently provides bounded APIs for:

- identifying lowercase `.py` filenames and Python shebangs;
- resolving typed configuration values;
- removing column-zero IPython magic lines;
- parsing Python source into an inspectable syntax tree;
- constructing a visitor from an existing Python syntax tree;
- representing raw Python-module counts.

These capabilities are incomplete and do not yet constitute a full Radon-compatible implementation.

## Development

Development is supported through the repository's dev container. Verify a change with:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-targets --all-features --locked
cargo package --locked
```

The same checks run in GitHub Actions for pull requests and pushes to `main`.

Run the current executable with:

```sh
cargo run
```

Report the application version with:

```sh
cargo run -- --version
```

## Contributions

This is a publicly visible, owner-maintained repository. External code contributions and pull requests are not accepted. Security reports remain welcome through GitHub's private vulnerability-reporting channel; see [SECURITY.md](SECURITY.md).

## License

Copyright (C) 2026 Rajiv Yanamandra.

This project is licensed under the GNU General Public License version 3 or later (`GPL-3.0-or-later`). See [LICENSE](LICENSE).
