
use std::collections::HashMap;
use std::env;
use std::fs;

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Number(f64),
    String(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    String(String),
    Ident(String),
    Plus, Minus, Star, Slash,
    LParen, RParen,
    Equal,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }

        match c {
            '+' => { out.push(Token::Plus); i += 1; }
            '-' => { out.push(Token::Minus); i += 1; }
            '*' => { out.push(Token::Star); i += 1; }
            '/' => { out.push(Token::Slash); i += 1; }
            '(' => { out.push(Token::LParen); i += 1; }
            ')' => { out.push(Token::RParen); i += 1; }
            '=' => { out.push(Token::Equal); i += 1; }
            '"' => {
                i += 1;
                let start = i;
                let mut value = String::new();
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                        value.push(match chars[i] {
                            'n' => '\n',
                            't' => '\t',
                            '"' => '"',
                            '\\' => '\\',
                            other => other,
                        });
                    } else {
                        value.push(chars[i]);
                    }
                    i += 1;
                }
                if i >= chars.len() {
                    return Err(format!("Unterminated string starting near character {}", start));
                }
                i += 1;
                out.push(Token::String(value));
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') { i += 1; }
                let text: String = chars[start..i].iter().collect();
                let value = text.parse::<f64>().map_err(|_| format!("Invalid number: {text}"))?;
                out.push(Token::Number(value));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
                out.push(Token::Ident(chars[start..i].iter().collect()));
            }
            other => return Err(format!("Unexpected character: {other}")),
        }
    }
    Ok(out)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    vars: &'a HashMap<String, Value>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> { self.tokens.get(self.pos) }

    fn take(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() { self.pos += 1; }
        token
    }

    fn expression(&mut self) -> Result<Value, String> { self.additive() }

    fn additive(&mut self) -> Result<Value, String> {
        let mut left = self.multiplicative()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.take();
                    let right = self.multiplicative()?;
                    left = match (left, right) {
                        (Value::Number(a), Value::Number(b)) => Value::Number(a + b),
                        (Value::String(a), Value::String(b)) => Value::String(a + &b),
                        (Value::String(a), Value::Number(b)) => Value::String(a + &format_number(b)),
                        (Value::Number(a), Value::String(b)) => Value::String(format_number(a) + &b),
                    };
                }
                Some(Token::Minus) => {
                    self.take();
                    let right = self.multiplicative()?;
                    left = Value::Number(as_number(left)? - as_number(right)?);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn multiplicative(&mut self) -> Result<Value, String> {
        let mut left = self.primary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.take();
                    let right = self.primary()?;
                    left = Value::Number(as_number(left)? * as_number(right)?);
                }
                Some(Token::Slash) => {
                    self.take();
                    let right = self.primary()?;
                    let divisor = as_number(right)?;
                    if divisor == 0.0 { return Err("Division by zero".into()); }
                    left = Value::Number(as_number(left)? / divisor);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn primary(&mut self) -> Result<Value, String> {
        match self.take() {
            Some(Token::Number(n)) => Ok(Value::Number(n)),
            Some(Token::String(s)) => Ok(Value::String(s)),
            Some(Token::Ident(name)) => self.vars.get(&name).cloned()
                .ok_or_else(|| format!("Unknown variable: {name}")),
            Some(Token::Minus) => {
                let value = self.primary()?;
                Ok(Value::Number(-as_number(value)?))
            }
            Some(Token::LParen) => {
                let value = self.expression()?;
                match self.take() {
                    Some(Token::RParen) => Ok(value),
                    _ => Err("Expected ')'".into()),
                }
            }
            _ => Err("Expected a value".into()),
        }
    }
}

fn as_number(value: Value) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(n),
        Value::String(_) => Err("Expected a number".into()),
    }
}

fn format_number(n: f64) -> String {
    if n.fract() == 0.0 { format!("{}", n as i64) } else { n.to_string() }
}

fn evaluate(tokens: &[Token], vars: &HashMap<String, Value>) -> Result<Value, String> {
    let mut parser = Parser { tokens, pos: 0, vars };
    let value = parser.expression()?;
    if parser.pos != tokens.len() {
        return Err("Unexpected token after expression".into());
    }
    Ok(value)
}

fn run(source: &str, check_only: bool) -> Result<(), String> {
    let mut vars: HashMap<String, Value> = HashMap::new();
    let mut immutable: HashMap<String, bool> = HashMap::new();

    for (index, original) in source.lines().enumerate() {
        let line_no = index + 1;
        let line = original.trim();
        if line.is_empty() || line.starts_with("//") { continue; }

        let result = if line.starts_with("print(") && line.ends_with(')') {
            let inner = &line[6..line.len()-1];
            let tokens = tokenize(inner)?;
            let value = evaluate(&tokens, &vars)?;
            if !check_only {
                match value {
                    Value::Number(n) => println!("{}", format_number(n)),
                    Value::String(s) => println!("{s}"),
                }
            }
            Ok(())
        } else if line.starts_with("let ") || line.starts_with("var ") {
            let is_immutable = line.starts_with("let ");
            let rest = &line[4..];
            let (name, expr) = rest.split_once('=')
                .ok_or_else(|| "Expected '=' in variable declaration".to_string())?;
            let name = name.trim();

            if name.is_empty() || !name.chars().enumerate().all(|(i,c)| {
                if i == 0 { c.is_ascii_alphabetic() || c == '_' }
                else { c.is_ascii_alphanumeric() || c == '_' }
            }) {
                Err("Invalid variable name".into())
            } else if vars.contains_key(name) {
                Err(format!("Variable already declared: {name}"))
            } else {
                let tokens = tokenize(expr)?;
                let value = evaluate(&tokens, &vars)?;
                vars.insert(name.to_string(), value);
                immutable.insert(name.to_string(), is_immutable);
                Ok(())
            }
        } else if let Some((name, expr)) = line.split_once('=') {
            let name = name.trim();
            if !vars.contains_key(name) {
                Err(format!("Unknown variable: {name}"))
            } else if *immutable.get(name).unwrap_or(&false) {
                Err(format!("Cannot reassign immutable variable: {name}"))
            } else {
                let tokens = tokenize(expr)?;
                let value = evaluate(&tokens, &vars)?;
                vars.insert(name.to_string(), value);
                Ok(())
            }
        } else {
            Err("Unknown statement. Supported statements: let, var, assignment, print(...).".into())
        };

        if let Err(message) = result {
            return Err(format!("EK:{line_no}: {message}"));
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 || (args[1] != "run" && args[1] != "check") {
        eprintln!("EK Programming Language 0.1.0");
        eprintln!("Usage: ek run <file.ek>");
        eprintln!("       ek check <file.ek>");
        std::process::exit(2);
    }

    let path = &args[2];
    if !path.ends_with(".ek") {
        eprintln!("EK error: source files must use the .ek extension");
        std::process::exit(2);
    }

    let source = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("EK error: cannot read {path}: {error}");
            std::process::exit(1);
        }
    };

    match run(&source, args[1] == "check") {
        Ok(()) => {
            if args[1] == "check" {
                println!("No errors found.");
            }
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_basic_program() {
        let source = "let name = \"EK\"\nvar total = 2 + 3 * 4\nprint(name)\nprint(total)\n";
        assert!(run(source, true).is_ok());
    }

    #[test]
    fn rejects_reassignment_of_let() {
        let source = "let name = \"EK\"\nname = \"Other\"\n";
        assert!(run(source, true).is_err());
    }

    #[test]
    fn rejects_unknown_variable() {
        let source = "print(missing)\n";
        assert!(run(source, true).is_err());
    }
}
