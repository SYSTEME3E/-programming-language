
use std::collections::HashMap;
use std::{env, fs};

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Number(f64),
    String(String),
    Bool(bool),
    Null,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    String(String),
    Ident(String),
    Symbol(String),
    Newline,
}

#[derive(Clone, Debug)]
enum Expr {
    Value(Value),
    Variable(String),
    Unary(String, Box<Expr>),
    Binary(Box<Expr>, String, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Clone, Debug)]
enum Stmt {
    Declare(String, bool, Expr),
    Assign(String, Expr),
    Print(Expr),
    Expression(Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Function(String, Vec<String>, Vec<Stmt>),
    Return(Option<Expr>),
}

#[derive(Clone)]
struct Function {
    params: Vec<String>,
    body: Vec<Stmt>,
}

fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if c == '\n' {
            tokens.push(Token::Newline);
            i += 1;
            continue;
        }

        if c.is_whitespace() {
            i += 1;
            continue;
        }

        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        if c == '"' {
            i += 1;
            let mut value = String::new();
            let mut closed = false;

            while i < chars.len() {
                if chars[i] == '"' {
                    closed = true;
                    i += 1;
                    break;
                }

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

            if !closed {
                return Err("Unterminated string".into());
            }

            tokens.push(Token::String(value));
            continue;
        }

        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit() || chars[i] == '.')
            {
                i += 1;
            }

            let text: String = chars[start..i].iter().collect();
            let number = text.parse::<f64>()
                .map_err(|_| format!("Invalid number: {text}"))?;

            tokens.push(Token::Number(number));
            continue;
        }

        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
            {
                i += 1;
            }

            tokens.push(Token::Ident(chars[start..i].iter().collect()));
            continue;
        }

        let two = if i + 1 < chars.len() {
            format!("{}{}", chars[i], chars[i + 1])
        } else {
            String::new()
        };

        if ["==", "!=", ">=", "<=", "&&", "||"].contains(&two.as_str()) {
            tokens.push(Token::Symbol(two));
            i += 2;
            continue;
        }

        if "+-*/%=(){}!,<>;".contains(c) {
            tokens.push(Token::Symbol(c.to_string()));
            i += 1;
            continue;
        }

        return Err(format!("Unexpected character: {c}"));
    }

    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn take(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn symbol(&self, value: &str) -> bool {
        matches!(self.peek(), Some(Token::Symbol(s)) if s == value)
    }

    fn keyword(&self, value: &str) -> bool {
        matches!(self.peek(), Some(Token::Ident(s)) if s == value)
    }

    fn skip_separators(&mut self) {
        while matches!(self.peek(), Some(Token::Newline))
            || self.symbol(";")
        {
            self.take();
        }
    }

    fn expect_symbol(&mut self, value: &str) -> Result<(), String> {
        if self.symbol(value) {
            self.take();
            Ok(())
        } else {
            Err(format!("Expected '{value}'"))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.take() {
            Some(Token::Ident(name)) => Ok(name),
            _ => Err("Expected an identifier".into()),
        }
    }

    fn program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();

        self.skip_separators();

        while self.peek().is_some() {
            statements.push(self.statement()?);
            self.skip_separators();
        }

        Ok(statements)
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect_symbol("{")?;

        let mut statements = Vec::new();
        self.skip_separators();

        while !self.symbol("}") {
            if self.peek().is_none() {
                return Err("Expected '}' to close block".into());
            }

            statements.push(self.statement()?);
            self.skip_separators();
        }

        self.take();
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, String> {
        if self.keyword("let") || self.keyword("var") {
            let mutable = self.keyword("var");
            self.take();

            let name = self.expect_ident()?;
            self.expect_symbol("=")?;
            let value = self.expression(0)?;

            return Ok(Stmt::Declare(name, mutable, value));
        }

        if self.keyword("if") {
            self.take();

            let condition = self.expression(0)?;
            let then_block = self.block()?;

            self.skip_separators();

            let else_block = if self.keyword("else") {
                self.take();
                self.block()?
            } else {
                Vec::new()
            };

            return Ok(Stmt::If(condition, then_block, else_block));
        }

        if self.keyword("while") {
            self.take();

            let condition = self.expression(0)?;
            let body = self.block()?;

            return Ok(Stmt::While(condition, body));
        }

        if self.keyword("fn") {
            self.take();

            let name = self.expect_ident()?;
            self.expect_symbol("(")?;

            let mut params = Vec::new();

            if !self.symbol(")") {
                loop {
                    params.push(self.expect_ident()?);

                    if self.symbol(",") {
                        self.take();
                    } else {
                        break;
                    }
                }
            }

            self.expect_symbol(")")?;
            let body = self.block()?;

            return Ok(Stmt::Function(name, params, body));
        }

        if self.keyword("return") {
            self.take();

            let value = if matches!(self.peek(), None | Some(Token::Newline))
                || self.symbol("}")
                || self.symbol(";")
            {
                None
            } else {
                Some(self.expression(0)?)
            };

            return Ok(Stmt::Return(value));
        }

        if self.keyword("print") {
            self.take();
            self.expect_symbol("(")?;

            let value = self.expression(0)?;
            self.expect_symbol(")")?;

            return Ok(Stmt::Print(value));
        }

        if let Some(Token::Ident(name)) = self.peek().cloned() {
            if matches!(
                self.tokens.get(self.pos + 1),
                Some(Token::Symbol(s)) if s == "="
            ) {
                self.take();
                self.take();

                let value = self.expression(0)?;
                return Ok(Stmt::Assign(name, value));
            }
        }

        Ok(Stmt::Expression(self.expression(0)?))
    }

    fn precedence(op: &str) -> u8 {
        match op {
            "||" => 1,
            "&&" => 2,
            "==" | "!=" => 3,
            ">" | "<" | ">=" | "<=" => 4,
            "+" | "-" => 5,
            "*" | "/" | "%" => 6,
            _ => 0,
        }
    }

    fn expression(&mut self, min_precedence: u8) -> Result<Expr, String> {
        let mut left = self.primary()?;

        loop {
            let op = match self.peek() {
                Some(Token::Symbol(s)) => s.clone(),
                _ => break,
            };

            let precedence = Self::precedence(&op);

            if precedence < min_precedence || precedence == 0 {
                break;
            }

            self.take();

            let right = self.expression(precedence + 1)?;

            left = Expr::Binary(
                Box::new(left),
                op,
                Box::new(right),
            );
        }

        Ok(left)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.take() {
            Some(Token::Number(n)) => Ok(Expr::Value(Value::Number(n))),

            Some(Token::String(s)) => Ok(Expr::Value(Value::String(s))),

            Some(Token::Ident(name)) if name == "true" => {
                Ok(Expr::Value(Value::Bool(true)))
            }

            Some(Token::Ident(name)) if name == "false" => {
                Ok(Expr::Value(Value::Bool(false)))
            }

            Some(Token::Ident(name)) => {
                if self.symbol("(") {
                    self.take();

                    let mut args = Vec::new();

                    if !self.symbol(")") {
                        loop {
                            args.push(self.expression(0)?);

                            if self.symbol(",") {
                                self.take();
                            } else {
                                break;
                            }
                        }
                    }

                    self.expect_symbol(")")?;

                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Variable(name))
                }
            }

            Some(Token::Symbol(s)) if s == "(" => {
                let value = self.expression(0)?;
                self.expect_symbol(")")?;
                Ok(value)
            }

            Some(Token::Symbol(s)) if s == "-" || s == "!" => {
                let value = self.primary()?;
                Ok(Expr::Unary(s, Box::new(value)))
            }

            _ => Err("Expected an expression".into()),
        }
    }
}

fn display(value: &Value) -> String {
    match value {
        Value::Number(n) => {
            if n.fract() == 0.0 {
                format!("{}", *n as i64)
            } else {
                n.to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
    }
}

fn number(value: Value) -> Result<f64, String> {
    match value {
        Value::Number(n) => Ok(n),
        _ => Err("Expected a number".into()),
    }
}

fn truthy(value: Value) -> Result<bool, String> {
    match value {
        Value::Bool(b) => Ok(b),
        _ => Err("Condition must be true or false".into()),
    }
}

enum Flow {
    Normal,
    Return(Value),
}

struct Runtime {
    variables: HashMap<String, Value>,
    mutable: HashMap<String, bool>,
    functions: HashMap<String, Function>,
}

impl Runtime {
    fn new() -> Self {
        Self {
            variables: HashMap::new(),
            mutable: HashMap::new(),
            functions: HashMap::new(),
        }
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Value(value) => Ok(value.clone()),

            Expr::Variable(name) => self.variables.get(name)
                .cloned()
                .ok_or_else(|| format!("Unknown variable: {name}")),

            Expr::Unary(op, expr) => {
                let value = self.evaluate(expr)?;

                match op.as_str() {
                    "-" => Ok(Value::Number(-number(value)?)),
                    "!" => Ok(Value::Bool(!truthy(value)?)),
                    _ => Err(format!("Unknown unary operator: {op}")),
                }
            }

            Expr::Binary(left, op, right) => {
                let a = self.evaluate(left)?;

                if op == "&&" && !truthy(a.clone())? {
                    return Ok(Value::Bool(false));
                }

                if op == "||" && truthy(a.clone())? {
                    return Ok(Value::Bool(true));
                }

                let b = self.evaluate(right)?;

                match op.as_str() {
                    "+" => match (a, b) {
                        (Value::Number(x), Value::Number(y)) =>
                            Ok(Value::Number(x + y)),
                        (x, y) =>
                            Ok(Value::String(display(&x) + &display(&y))),
                    },

                    "-" => Ok(Value::Number(number(a)? - number(b)?)),
                    "*" => Ok(Value::Number(number(a)? * number(b)?)),

                    "/" => {
                        let divisor = number(b)?;
                        if divisor == 0.0 {
                            return Err("Division by zero".into());
                        }
                        Ok(Value::Number(number(a)? / divisor))
                    }

                    "%" => {
                        let divisor = number(b)?;
                        if divisor == 0.0 {
                            return Err("Division by zero".into());
                        }
                        Ok(Value::Number(number(a)? % divisor))
                    }

                    "==" => Ok(Value::Bool(a == b)),
                    "!=" => Ok(Value::Bool(a != b)),

                    ">" => Ok(Value::Bool(number(a)? > number(b)?)),
                    "<" => Ok(Value::Bool(number(a)? < number(b)?)),
                    ">=" => Ok(Value::Bool(number(a)? >= number(b)?)),
                    "<=" => Ok(Value::Bool(number(a)? <= number(b)?)),

                    "&&" => Ok(Value::Bool(
                        truthy(a)? && truthy(b)?
                    )),

                    "||" => Ok(Value::Bool(
                        truthy(a)? || truthy(b)?
                    )),

                    _ => Err(format!("Unknown operator: {op}")),
                }
            }

            Expr::Call(name, args) => {
                let mut values = Vec::new();

                for arg in args {
                    values.push(self.evaluate(arg)?);
                }

                self.call(name, values)
            }
        }
    }

    fn call(&mut self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        let function = self.functions.get(name)
            .cloned()
            .ok_or_else(|| format!("Unknown function: {name}"))?;

        if args.len() != function.params.len() {
            return Err(format!(
                "Function {name} expects {} arguments, got {}",
                function.params.len(),
                args.len()
            ));
        }

        let saved_variables = self.variables.clone();
        let saved_mutable = self.mutable.clone();

        self.variables.clear();
        self.mutable.clear();

        for (param, value) in function.params.iter().zip(args) {
            self.variables.insert(param.clone(), value);
            self.mutable.insert(param.clone(), false);
        }

        let result = self.execute(&function.body);

        self.variables = saved_variables;
        self.mutable = saved_mutable;

        match result? {
            Flow::Return(value) => Ok(value),
            Flow::Normal => Ok(Value::Null),
        }
    }

    fn execute(&mut self, statements: &[Stmt]) -> Result<Flow, String> {
        for statement in statements {
            match statement {
                Stmt::Declare(name, is_mutable, expr) => {
                    if self.variables.contains_key(name) {
                        return Err(format!("Variable already declared: {name}"));
                    }

                    let value = self.evaluate(expr)?;

                    self.variables.insert(name.clone(), value);
                    self.mutable.insert(name.clone(), *is_mutable);
                }

                Stmt::Assign(name, expr) => {
                    if !self.variables.contains_key(name) {
                        return Err(format!("Unknown variable: {name}"));
                    }

                    if !self.mutable.get(name).copied().unwrap_or(false) {
                        return Err(format!("Cannot modify immutable variable: {name}"));
                    }

                    let value = self.evaluate(expr)?;
                    self.variables.insert(name.clone(), value);
                }

                Stmt::Print(expr) => {
                    let value = self.evaluate(expr)?;
                    println!("{}", display(&value));
                }

                Stmt::Expression(expr) => {
                    self.evaluate(expr)?;
                }

                Stmt::If(condition, then_block, else_block) => {
                    let value = self.evaluate(condition)?;

                    if truthy(value)? {
                        if let Flow::Return(v) = self.execute(then_block)? {
                            return Ok(Flow::Return(v));
                        }
                    } else if let Flow::Return(v) = self.execute(else_block)? {
                        return Ok(Flow::Return(v));
                    }
                }

                Stmt::While(condition, body) => {
                    let mut count = 0usize;

                    loop {
                        let value = self.evaluate(condition)?;

                        if !truthy(value)? {
                            break;
                        }

                        if count >= 1_000_000 {
                            return Err("Loop limit exceeded".into());
                        }

                        count += 1;

                        if let Flow::Return(v) = self.execute(body)? {
                            return Ok(Flow::Return(v));
                        }
                    }
                }

                Stmt::Function(name, params, body) => {
                    if self.functions.contains_key(name) {
                        return Err(format!("Function already declared: {name}"));
                    }

                    self.functions.insert(
                        name.clone(),
                        Function {
                            params: params.clone(),
                            body: body.clone(),
                        },
                    );
                }

                Stmt::Return(expr) => {
                    let value = match expr {
                        Some(expr) => self.evaluate(expr)?,
                        None => Value::Null,
                    };

                    return Ok(Flow::Return(value));
                }
            }
        }

        Ok(Flow::Normal)
    }
}

fn run(source: &str) -> Result<(), String> {
    let tokens = tokenize(source)?;
    let mut parser = Parser::new(tokens);
    let program = parser.program()?;

    let mut runtime = Runtime::new();

    match runtime.execute(&program)? {
        Flow::Normal => Ok(()),
        Flow::Return(_) => Err("return cannot be used outside a function".into()),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3
        || !["run", "check"].contains(&args[1].as_str())
    {
        eprintln!("EK Programming Language 0.2.0");
        eprintln!("Usage: ek run <file.ek>");
        eprintln!("       ek check <file.ek>");
        std::process::exit(2);
    }

    let path = &args[2];

    if !path.ends_with(".ek") {
        eprintln!("EK error: source files must use .ek extension");
        std::process::exit(2);
    }

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Cannot read file: {error}");
            std::process::exit(1);
        }
    };

    match run(&source) {
        Ok(()) => {
            if args[1] == "check" {
                println!("No errors found.");
            }
        }
        Err(error) => {
            eprintln!("EK error: {error}");
            std::process::exit(1);
        }
    }
}
