
use crate::ast::{Expr, Stmt};
use crate::lexer::{Token, TokenKind};
use crate::value::Value;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&TokenKind> {
        self.tokens.get(self.pos).map(|t| &t.kind)
    }

    fn take(&mut self) -> Option<TokenKind> {
        let token = self.tokens.get(self.pos).map(|t| t.kind.clone());
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn symbol(&self, value: &str) -> bool {
        matches!(self.peek(), Some(TokenKind::Symbol(s)) if s == value)
    }

    fn keyword(&self, value: &str) -> bool {
        matches!(self.peek(), Some(TokenKind::Ident(s)) if s == value)
    }

    fn skip(&mut self) {
        while matches!(self.peek(), Some(TokenKind::Newline))
            || self.symbol(";")
        {
            self.take();
        }
    }

    fn expect(&mut self, value: &str) -> Result<(), String> {
        if self.symbol(value) {
            self.take();
            Ok(())
        } else {
            Err(format!("Expected '{value}'"))
        }
    }

    fn ident(&mut self) -> Result<String, String> {
        match self.take() {
            Some(TokenKind::Ident(name)) => Ok(name),
            _ => Err("Expected an identifier".into()),
        }
    }

    pub fn program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();
        self.skip();

        while self.peek().is_some() {
            statements.push(self.statement()?);
            self.skip();
        }

        Ok(statements)
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect("{")?;

        let mut statements = Vec::new();
        self.skip();

        while !self.symbol("}") {
            if self.peek().is_none() {
                return Err("Expected '}' to close block".into());
            }

            statements.push(self.statement()?);
            self.skip();
        }

        self.take();
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, String> {
        if self.keyword("let") || self.keyword("var") {
            let mutable = self.keyword("var");
            self.take();

            let name = self.ident()?;
            self.expect("=")?;
            let value = self.expression(0)?;

            return Ok(Stmt::Declare {
                name,
                mutable,
                value,
            });
        }

        if self.keyword("if") {
            self.take();

            let condition = self.expression(0)?;
            let then_block = self.block()?;

            self.skip();

            let else_block = if self.keyword("else") {
                self.take();
                if self.keyword("if") {
                    vec![self.statement()?]
                } else {
                    self.block()?
                }
            } else {
                Vec::new()
            };

            return Ok(Stmt::If {
                condition,
                then_block,
                else_block,
            });
        }

        if self.keyword("while") {
            self.take();

            let condition = self.expression(0)?;
            let body = self.block()?;

            return Ok(Stmt::While { condition, body });
        }

        if self.keyword("for") {
            self.take();

            let variable = self.ident()?;

            if !self.keyword("in") {
                return Err("Expected 'in' after for variable".into());
            }

            self.take();

            let iterable = self.expression(0)?;
            let body = self.block()?;

            return Ok(Stmt::For {
                variable,
                iterable,
                body,
            });
        }

        if self.keyword("fn") {
            self.take();

            let name = self.ident()?;
            self.expect("(")?;

            let mut params = Vec::new();

            if !self.symbol(")") {
                loop {
                    params.push(self.ident()?);

                    if self.symbol(",") {
                        self.take();
                    } else {
                        break;
                    }
                }
            }

            self.expect(")")?;
            let body = self.block()?;

            return Ok(Stmt::Function { name, params, body });
        }

        if self.keyword("return") {
            self.take();

            let value = if self.peek().is_none()
                || matches!(self.peek(), Some(TokenKind::Newline))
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
            self.expect("(")?;

            let value = self.expression(0)?;
            self.expect(")")?;

            return Ok(Stmt::Print(value));
        }

        if let Some(TokenKind::Ident(name)) = self.peek().cloned() {
            if matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(TokenKind::Symbol(s)) if s == "="
            ) {
                self.take();
                self.take();

                let value = self.expression(0)?;
                return Ok(Stmt::Assign { name, value });
            }

            if matches!(
                self.tokens.get(self.pos + 1).map(|t| &t.kind),
                Some(TokenKind::Symbol(s)) if s == "["
            ) {
                self.take();
                self.take();

                let index = self.expression(0)?;
                self.expect("]")?;

                if self.symbol("=") {
                    self.take();
                    let value = self.expression(0)?;

                    return Ok(Stmt::IndexAssign {
                        name,
                        index,
                        value,
                    });
                }

                return Err("Expected '=' after array index".into());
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

    fn expression(&mut self, min: u8) -> Result<Expr, String> {
        let mut left = self.primary()?;

        loop {
            if self.symbol("[") {
                self.take();
                let index = self.expression(0)?;
                self.expect("]")?;

                left = Expr::Index(Box::new(left), Box::new(index));
                continue;
            }

            let op = match self.peek() {
                Some(TokenKind::Symbol(s)) => s.clone(),
                _ => break,
            };

            let prec = Self::precedence(&op);

            if prec == 0 || prec < min {
                break;
            }

            self.take();
            let right = self.expression(prec + 1)?;

            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.take() {
            Some(TokenKind::Number(n)) => {
                Ok(Expr::Literal(Value::Number(n)))
            }

            Some(TokenKind::String(s)) => {
                Ok(Expr::Literal(Value::String(s)))
            }

            Some(TokenKind::Ident(name)) if name == "true" => {
                Ok(Expr::Literal(Value::Bool(true)))
            }

            Some(TokenKind::Ident(name)) if name == "false" => {
                Ok(Expr::Literal(Value::Bool(false)))
            }

            Some(TokenKind::Ident(name)) if name == "null" => {
                Ok(Expr::Literal(Value::Null))
            }

            Some(TokenKind::Ident(name)) => {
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

                    self.expect(")")?;
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Variable(name))
                }
            }

            Some(TokenKind::Symbol(s)) if s == "[" => {
                let mut items = Vec::new();

                if !self.symbol("]") {
                    loop {
                        items.push(self.expression(0)?);

                        if self.symbol(",") {
                            self.take();
                        } else {
                            break;
                        }
                    }
                }

                self.expect("]")?;
                Ok(Expr::Array(items))
            }

            Some(TokenKind::Symbol(s)) if s == "(" => {
                let expr = self.expression(0)?;
                self.expect(")")?;
                Ok(expr)
            }

            Some(TokenKind::Symbol(s)) if s == "-" || s == "!" => {
                let expr = self.primary()?;
                Ok(Expr::Unary(s, Box::new(expr)))
            }

            _ => Err("Expected an expression".into()),
        }
    }
}
