# EK Programming Language

EK is an experimental programming language built with Rust.

Its goal is to provide a simple, readable programming language with its own interpreter and runtime.

## Current version

**EK 0.4.0**

## Features

- Variables (`let` and `var`)
- Numbers and strings
- Arithmetic operations
- Comparison operators
- Logical operators (`&&`, `||`, `!`)
- Conditional statements (`if`, `else`)
- `while` loops
- `for` loops
- Arrays
- Array indexing and modification
- Functions and parameters
- Return statements
- Recursive function calls
- Syntax checking
- Lexer and parser error detection
- Line and column tracking

## Project structure

```text
ek/
├── .github/
│   └── workflows/
│       └── build.yml
├── examples/
│   ├── hello.ek
│   └── ek03_test.ek
├── src/
│   ├── ast.rs
│   ├── environment.rs
│   ├── lexer.rs
│   ├── main.rs
│   ├── parser.rs
│   ├── runtime.rs
│   └── value.rs
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── README.md