
mod ast;
mod environment;
mod lexer;
mod parser;
mod runtime;
mod value;

use std::{env, fs, process, thread};

use lexer::tokenize;
use parser::Parser;
use runtime::Runtime;

const EXIT_RUNTIME: i32 = 1;
const EXIT_USAGE: i32 = 2;
const EXIT_READ: i32 = 3;
const EXIT_SYNTAX: i32 = 4;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!("EK Programming Language {}", VERSION);
    println!();
    println!("Usage:");
    println!("  ek run <file.ek>       Execute an EK program");
    println!("  ek check <file.ek>     Check program syntax");
    println!("  ek version             Display EK version");
    println!("  ek help                Display this help");
    println!();
    println!("Source files use the .ek extension. Example: ek run examples/hello.ek");
    println!();
    println!("Exit codes:");
    println!("  0  success");
    println!("  1  runtime error");
    println!("  2  incorrect usage");
    println!("  3  file cannot be read");
    println!("  4  lexer or syntax error");
}

fn run_file(path: &str, execute: bool) -> Result<(), (i32, String)> {
    if !path.ends_with(".ek") {
        return Err((EXIT_USAGE, "Source files must use the .ek extension".into()));
    }

    let source = fs::read_to_string(path)
        .map_err(|error| {
            (EXIT_READ, format!("Cannot read {path}: {error}"))
        })?;

    let tokens = tokenize(&source)
        .map_err(|error| {
            (EXIT_SYNTAX, format!("{path}: Lexer error: {error}"))
        })?;

    let mut parser = Parser::new(tokens);

    let program = parser.program()
        .map_err(|error| {
            (EXIT_SYNTAX, format!("{path}: Syntax error: {error}"))
        })?;

    if !execute {
        println!("No syntax errors found.");
        return Ok(());
    }

    let mut runtime = Runtime::new();

    runtime.run(&program)
        .map_err(|error| {
            (EXIT_RUNTIME, format!("{path}: Runtime error: {error}"))
        })?;

    Ok(())
}

/// Pile du thread de l'interpréteur : les expressions profondes en consomment beaucoup.
const STACK_SIZE: usize = 64 * 1024 * 1024;

fn main() {
    let interpreter = thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(cli)
        .expect("EK error: cannot start the interpreter");

    if interpreter.join().is_err() {
        process::exit(101);
    }
}

fn cli() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        process::exit(EXIT_USAGE);
    }

    match args[1].as_str() {
        "version" | "--version" | "-V" => {
            println!("EK Programming Language {}", VERSION);
        }

        "help" | "--help" | "-h" => {
            print_help();
        }

        "run" | "check" => {
            if args.len() != 3 {
                eprintln!("EK error: missing or invalid file argument.");
                print_help();
                process::exit(EXIT_USAGE);
            }

            let execute = args[1] == "run";

            if let Err((code, error)) = run_file(&args[2], execute) {
                eprintln!("EK error: {}", error);
                process::exit(code);
            }
        }

        command => {
            eprintln!("EK error: unknown command '{}'", command);
            print_help();
            process::exit(EXIT_USAGE);
        }
    }
}
