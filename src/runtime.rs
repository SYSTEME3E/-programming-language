
use std::collections::HashMap;

use crate::ast::{Expr, Position, Stmt};
use crate::environment::Environment;
use crate::value::Value;

/// Nombre maximal d'appels de fonctions imbriqués.
const MAX_CALL_DEPTH: usize = 1000;

#[derive(Clone)]
struct Function {
    params: Vec<String>,
    body: Vec<Stmt>,
}

enum Flow {
    Normal,
    Return(Value),
}


pub struct Runtime {
    env: Environment,
    functions: HashMap<String, Function>,
    call_depth: usize,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            env: Environment::new(),
            functions: HashMap::new(),
            call_depth: 0,
        }
    }

    fn located_error(error: String, position: &Position) -> String {
        if error.starts_with("Line ") {
            error
        } else {
            format!(
                "Line {}, column {}: {}",
                position.line,
                position.column,
                error
            )
        }
    }

    fn truth(value: Value) -> Result<bool, String> {
        value.as_bool()
    }

    fn integer_index(value: Value) -> Result<usize, String> {
        let n = value.as_number()?;

        if n < 0.0 || n.fract() != 0.0 {
            return Err("Array index must be a non-negative integer".into());
        }

        if n > usize::MAX as f64 {
            return Err("Array index is too large".into());
        }

        Ok(n as usize)
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Located(inner, position) => {
                self.evaluate(inner)
                    .map_err(|error| Self::located_error(error, position))
            }

            Expr::Literal(value) => Ok(value.clone()),

            Expr::Variable(name) => self.env.get(name),

            Expr::Array(expressions) => {
                let mut values = Vec::new();

                for expr in expressions {
                    values.push(self.evaluate(expr)?);
                }

                Ok(Value::Array(values))
            }

            Expr::Index(array, index) => {
                let array = self.evaluate(array)?;
                let index = Self::integer_index(self.evaluate(index)?)?;

                match array {
                    Value::Array(items) => items
                        .get(index)
                        .cloned()
                        .ok_or_else(|| {
                            format!("Array index out of bounds: {index}")
                        }),

                    Value::String(text) => text
                        .chars()
                        .nth(index)
                        .map(|c| Value::String(c.to_string()))
                        .ok_or_else(|| {
                            format!("String index out of bounds: {index}")
                        }),

                    _ => Err("Indexing requires an array or string".into()),
                }
            }

            Expr::Unary(op, expr) => {
                let value = self.evaluate(expr)?;

                match op.as_str() {
                    "-" => Ok(Value::Number(-value.as_number()?)),
                    "!" => Ok(Value::Bool(!Self::truth(value)?)),
                    _ => Err(format!("Unknown unary operator: {op}")),
                }
            }

            Expr::Binary(left, op, right) => {
                let a = self.evaluate(left)?;

                if op == "&&" && !Self::truth(a.clone())? {
                    return Ok(Value::Bool(false));
                }

                if op == "||" && Self::truth(a.clone())? {
                    return Ok(Value::Bool(true));
                }

                let b = self.evaluate(right)?;

                match op.as_str() {
                    "+" => match (a, b) {
                        (Value::Number(x), Value::Number(y)) => {
                            Ok(Value::Number(x + y))
                        }
                        (x, y) => {
                            Ok(Value::String(x.display() + &y.display()))
                        }
                    },

                    "-" => Ok(Value::Number(
                        a.as_number()? - b.as_number()?
                    )),

                    "*" => Ok(Value::Number(
                        a.as_number()? * b.as_number()?
                    )),

                    "/" => {
                        let divisor = b.as_number()?;

                        if divisor == 0.0 {
                            return Err("Division by zero".into());
                        }

                        Ok(Value::Number(
                            a.as_number()? / divisor
                        ))
                    }

                    "%" => {
                        let divisor = b.as_number()?;

                        if divisor == 0.0 {
                            return Err("Division by zero".into());
                        }

                        Ok(Value::Number(
                            a.as_number()? % divisor
                        ))
                    }

                    "==" => Ok(Value::Bool(a == b)),
                    "!=" => Ok(Value::Bool(a != b)),

                    ">" => Ok(Value::Bool(
                        a.as_number()? > b.as_number()?
                    )),

                    "<" => Ok(Value::Bool(
                        a.as_number()? < b.as_number()?
                    )),

                    ">=" => Ok(Value::Bool(
                        a.as_number()? >= b.as_number()?
                    )),

                    "<=" => Ok(Value::Bool(
                        a.as_number()? <= b.as_number()?
                    )),

                    "&&" => Ok(Value::Bool(
                        Self::truth(a)? && Self::truth(b)?
                    )),

                    "||" => Ok(Value::Bool(
                        Self::truth(a)? || Self::truth(b)?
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

    fn call(
        &mut self,
        name: &str,
        args: Vec<Value>,
    ) -> Result<Value, String> {
        let function = self.functions
            .get(name)
            .cloned()
            .ok_or_else(|| format!("Unknown function: {name}"))?;

        if args.len() != function.params.len() {
            return Err(format!(
                "Function {name} expects {} arguments, got {}",
                function.params.len(),
                args.len()
            ));
        }

        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(format!("Recursion limit exceeded in function {name}"));
        }

        self.call_depth += 1;

        // Portée lexicale : la fonction ne voit pas les variables de l'appelant.
        let caller = self.env.enter_function();

        let result = (|| {
            for (param, value) in function.params.iter().zip(args) {
                self.env.declare(param.clone(), value, false)?;
            }

            match self.execute(&function.body)? {
                Flow::Normal => Ok(Value::Null),
                Flow::Return(value) => Ok(value),
            }
        })();

        self.env.leave_function(caller);
        self.call_depth -= 1;

        result
    }

    fn execute(
        &mut self,
        statements: &[Stmt],
    ) -> Result<Flow, String> {
        for statement in statements {
            match statement {
                Stmt::Located(inner, position) => {
                    match self.execute(std::slice::from_ref(inner.as_ref())) {
                        Ok(Flow::Normal) => {}

                        Ok(Flow::Return(value)) => {
                            return Ok(Flow::Return(value));
                        }

                        Err(error) => {
                            return Err(Self::located_error(
                                error,
                                position,
                            ));
                        }
                    }
                }

                Stmt::Declare {
                    name,
                    mutable,
                    value,
                } => {
                    let value = self.evaluate(value)?;
                    self.env.declare(
                        name.clone(),
                        value,
                        *mutable,
                    )?;
                }

                Stmt::Assign { name, value } => {
                    let value = self.evaluate(value)?;
                    self.env.assign(name, value)?;
                }

                Stmt::IndexAssign {
                    name,
                    index,
                    value,
                } => {
                    let index = Self::integer_index(
                        self.evaluate(index)?
                    )?;

                    let value = self.evaluate(value)?;

                    self.env.assign_index(name, index, value)?;
                }

                Stmt::Print(expr) => {
                    let value = self.evaluate(expr)?;
                    println!("{}", value.display());
                }

                Stmt::Expression(expr) => {
                    self.evaluate(expr)?;
                }

                Stmt::If {
                    condition,
                    then_block,
                    else_block,
                } => {
                    if Self::truth(self.evaluate(condition)?)? {
                        if let Flow::Return(value) =
                            self.execute_scoped(then_block)?
                        {
                            return Ok(Flow::Return(value));
                        }
                    } else if let Flow::Return(value) =
                        self.execute_scoped(else_block)?
                    {
                        return Ok(Flow::Return(value));
                    }
                }

                Stmt::While { condition, body } => {
                    let mut count = 0usize;

                    while Self::truth(self.evaluate(condition)?)? {
                        if count >= 1_000_000 {
                            return Err("Loop limit exceeded".into());
                        }

                        count += 1;

                        if let Flow::Return(value) =
                            self.execute_scoped(body)?
                        {
                            return Ok(Flow::Return(value));
                        }
                    }
                }

                Stmt::For {
                    variable,
                    iterable,
                    body,
                } => {
                    let iterable = self.evaluate(iterable)?;

                    let items = match iterable {
                        Value::Array(items) => items,

                        Value::String(text) => text
                            .chars()
                            .map(|c| Value::String(c.to_string()))
                            .collect(),

                        _ => {
                            return Err(
                                "for requires an array or string".into()
                            );
                        }
                    };

                    for item in items {
                        self.env.push_scope();

                        let result = (|| {
                            self.env.declare(
                                variable.clone(),
                                item,
                                false,
                            )?;

                            self.execute(body)
                        })();

                        self.env.pop_scope();

                        match result? {
                            Flow::Normal => {}

                            Flow::Return(value) => {
                                return Ok(Flow::Return(value));
                            }
                        }
                    }
                }

                Stmt::Function {
                    name,
                    params,
                    body,
                } => {
                    if self.functions.contains_key(name) {
                        return Err(format!(
                            "Function already declared: {name}"
                        ));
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

    fn execute_scoped(
        &mut self,
        statements: &[Stmt],
    ) -> Result<Flow, String> {
        self.env.push_scope();

        let result = self.execute(statements);

        self.env.pop_scope();

        result
    }

    pub fn run(
        &mut self,
        statements: &[Stmt],
    ) -> Result<(), String> {
        match self.execute(statements)? {
            Flow::Normal => Ok(()),

            Flow::Return(_) => {
                Err("return cannot be used outside a function".into())
            }
        }
    }
}
