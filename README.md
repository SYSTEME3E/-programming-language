# EK Programming Language

EK is an experimental programming language built with Rust, with its own interpreter and runtime.

## Current version

**EK 0.4.0** (in development, not yet released)

## Features

- Variables: `let` (constant) and `var` (mutable)
- Numbers, strings, booleans, `null` and arrays
- Arithmetic, comparison and logical operators
- `if` / `else if` / `else`, `while` and `for`
- Functions with lexical scoping and recursion
- Errors reported with file, line and column

The full rules and limits are in the [language guide](docs/language.md).

## Build

You need a recent stable [Rust toolchain](https://www.rust-lang.org/tools/install).

```sh
cargo build --release
```

The binary is `target/release/ek` (`ek.exe` on Windows).

## Usage

```sh
ek run examples/hello.ek      # execute a program
ek check examples/hello.ek    # check syntax without executing
ek version
ek help
```

Without installing, use `cargo run --release -- run examples/hello.ek`.

| Exit code | Meaning               |
|-----------|-----------------------|
| 0         | success               |
| 1         | runtime error         |
| 2         | incorrect usage       |
| 3         | file cannot be read   |
| 4         | lexer or syntax error |

## Examples

| File                     | Shows                          |
|--------------------------|--------------------------------|
| `examples/hello.ek`      | printing, variables, functions |
| `examples/arrays.ek`     | arrays and loops               |
| `examples/functions.ek`  | recursion and global variables |
| `examples/ek03_test.ek`  | a mix of features              |

## Tests

```sh
cargo test
```

## Project structure

```text
.github/workflows/   CI
docs/                language guide
examples/            sample programs
src/                 lexer, parser, AST, environment, runtime, CLI
tests/               integration tests
```

## Known limits

No modules, objects, maps or standard library. No bytecode or virtual machine yet.

## License

MIT, see [LICENSE](LICENSE).
