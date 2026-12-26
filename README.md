
# EK Programming Language

EK is an independent programming language with English syntax.

## EK 0.1 prototype

This first prototype supports:
- `.ek` source files
- `let` immutable variables
- `var` mutable variables
- numbers and strings
- arithmetic: `+`, `-`, `*`, `/`
- `print(...)`
- variable reassignment for `var`
- `ek run` and `ek check`

It does **not** yet support conditions, loops, functions, arrays, bytecode, a production runtime, or native compilation.

## Example

```ek
let name = "EK"
var year = 2026

print("Welcome to " + name)
print("Project year: " + year)
print(10 + 5 * 2)
```

## Build locally (when Rust is available)

```sh
cargo build --release
cargo test
cargo run -- run examples/hello.ek
cargo run -- check examples/hello.ek
```

## Build in GitHub

The GitHub Actions workflow in `.github/workflows/build.yml` compiles the project and runs tests automatically when code is pushed or a pull request is opened.

## Status

This is an experimental first interpreter prototype. The language specification is still evolving. Do not use it for production applications yet.
