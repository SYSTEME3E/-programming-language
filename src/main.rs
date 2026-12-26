

mod ast;
mod environment;
mod lexer;
mod parser;
mod runtime;
mod value;

use std::{env, fs, process};

use lexer::tokenize;
use parser::Parser;
use runtime::Runtime;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 || !["run", "check"].contains(&args[1].as_str()) {
        eprintln!("EK Programming Language 0.3.0");
        eprintln!("Usage: ek run <file.ek>");
        eprintln!("       ek check <file.ek>");
        process::exit(2);
    }

    let path = &args[2];

    if !path.ends_with(".ek") {
        eprintln!("EK error: source files must use .ek extension");
        process::exit(2);
    }

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("EK error: cannot read {path}: {error}");
            process::exit(1);
        }
    };

    let tokens = match tokenize(&source) {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("EK lexer error: {error}");
            process::exit(1);
        }
    };

    let mut parser = Parser::new(tokens);

    let program = match parser.program() {
        Ok(program) => program,
        Err(error) => {
            eprintln!("EK syntax error: {error}");
            process::exit(1);
        }
    };

    if args[1] == "check" {
        println!("No syntax errors found.");
        return;
    }

    let mut runtime = Runtime::new();

    if let Err(error) = runtime.run(&program) {
        eprintln!("EK runtime error: {error}");
        process::exit(1);
    }
}
