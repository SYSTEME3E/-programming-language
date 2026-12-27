
use crate::ast::{Expr, Position, Stmt};
use crate::lexer::{Token, TokenKind};
use crate::value::Value;

/// Profondeur maximale d'imbrication (blocs, parenthèses, opérateurs unaires).
const MAX_DEPTH: usize = 200;

/// Nombre maximal d'opérateurs et d'indexations dans une instruction.
const MAX_OPERATORS: usize = 1000;

/// Mots réservés : ils ne peuvent pas servir de noms.
const KEYWORDS: [&str; 13] = [
    "let", "var", "print", "if", "else", "while", "for", "in", "fn", "return", "true", "false",
    "null",
];

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    depth: usize,
    operators: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
            depth: 0,
            operators: 0,
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn previous(&self) -> Option<&Token> {
        self.current
            .checked_sub(1)
            .and_then(|index| self.tokens.get(index))
    }

    fn take(&mut self) -> Option<Token> {
        if self.current >= self.tokens.len() {
            return None;
        }

        let token = self.tokens[self.current].clone();
        self.current += 1;
        Some(token)
    }

    fn error(&self, message: &str) -> String {
        if let Some(token) = self.peek() {
            format!(
                "Line {}, column {}: {}",
                token.line, token.column, message
            )
        } else if let Some(token) = self.previous() {
            format!(
                "Line {}, column {}: {}",
                token.line,
                token.column + 1,
                message
            )
        } else {
            format!("Parser error: {}", message)
        }
    }

    fn current_position(&self) -> Position {
        if let Some(token) = self.peek() {
            Position {
                line: token.line,
                column: token.column,
            }
        } else if let Some(token) = self.previous() {
            Position {
                line: token.line,
                column: token.column + 1,
            }
        } else {
            Position {
                line: 1,
                column: 1,
            }
        }
    }

    fn check_symbol(&self, symbol: &str) -> bool {
        matches!(
            self.peek().map(|token| &token.kind),
            Some(TokenKind::Symbol(value)) if value == symbol
        )
    }

    fn check_keyword(&self, keyword: &str) -> bool {
        matches!(
            self.peek().map(|token| &token.kind),
            Some(TokenKind::Ident(value)) if value == keyword
        )
    }

    fn match_symbol(&mut self, symbol: &str) -> bool {
        if self.check_symbol(symbol) {
            self.take();
            true
        } else {
            false
        }
    }

    fn match_keyword(&mut self, keyword: &str) -> bool {
        if self.check_keyword(keyword) {
            self.take();
            true
        } else {
            false
        }
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), String> {
        if self.match_symbol(symbol) {
            Ok(())
        } else {
            Err(self.error(&format!("Expected '{}'", symbol)))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Token {
                kind: TokenKind::Ident(name),
                ..
            }) => {
                if KEYWORDS.contains(&name.as_str()) {
                    return Err(self.error(&format!("'{name}' is a reserved keyword")));
                }

                let name = name.clone();
                self.current += 1;
                Ok(name)
            }

            _ => Err(self.error("Expected an identifier")),
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(
            self.peek().map(|token| &token.kind),
            Some(TokenKind::Newline)
        ) || self.check_symbol(";")
        {
            self.take();
        }
    }

    fn is_end(&self) -> bool {
        self.current >= self.tokens.len()
    }

    pub fn program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();

        self.skip_newlines();

        while !self.is_end() {
            let statement = self.statement()?;
            statements.push(statement);

            if !self.is_end()
                && !matches!(
                    self.peek().map(|token| &token.kind),
                    Some(TokenKind::Newline)
                )
                && !self.check_symbol(";")
                && !self.check_symbol("}")
            {
                return Err(
                    self.error("Expected a newline or ';' after statement")
                );
            }

            self.skip_newlines();
        }

        Ok(statements)
    }

    fn enter(&mut self) -> Result<(), String> {
        if self.depth >= MAX_DEPTH {
            return Err(self.error("Code is nested too deeply"));
        }

        self.depth += 1;
        Ok(())
    }

    // Une longue chaîne produit un arbre profond, comme l'imbrication.
    fn count_operator(&mut self) -> Result<(), String> {
        self.operators += 1;

        if self.operators > MAX_OPERATORS {
            return Err(self.error("Expression is too long"));
        }

        Ok(())
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.enter()?;
        let result = self.block_body();
        self.depth -= 1;
        result
    }

    fn block_body(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect_symbol("{")?;

        let mut statements = Vec::new();

        self.skip_newlines();

        while !self.is_end() && !self.check_symbol("}") {
            statements.push(self.statement()?);

            if !self.is_end()
                && !self.check_symbol("}")
                && !matches!(
                    self.peek().map(|token| &token.kind),
                    Some(TokenKind::Newline)
                )
                && !self.check_symbol(";")
            {
                return Err(
                    self.error("Expected a newline or ';' inside block")
                );
            }

            self.skip_newlines();
        }

        if self.is_end() {
            return Err(self.error("Expected '}' to close block"));
        }

        self.expect_symbol("}")?;

        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, String> {
        self.skip_newlines();
        self.operators = 0;

        let position = self.current_position();

        let statement = if self.match_keyword("let") {
            self.declaration(false)?
        } else if self.match_keyword("var") {
            self.declaration(true)?
        } else if self.match_keyword("print") {
            self.print_statement()?
        } else if self.match_keyword("if") {
            self.if_statement()?
        } else if self.match_keyword("while") {
            self.while_statement()?
        } else if self.match_keyword("for") {
            self.for_statement()?
        } else if self.match_keyword("fn") {
            self.function_statement()?
        } else if self.match_keyword("return") {
            self.return_statement()?
        } else {
            self.expression_statement()?
        };

        Ok(Stmt::Located(Box::new(statement), position))
    }

    fn declaration(&mut self, mutable: bool) -> Result<Stmt, String> {
        let name = self.expect_ident()?;

        self.expect_symbol("=")?;

        let value = self.expression()?;

        Ok(Stmt::Declare {
            name,
            mutable,
            value,
        })
    }

    fn print_statement(&mut self) -> Result<Stmt, String> {
        Ok(Stmt::Print(self.expression()?))
    }

    fn if_statement(&mut self) -> Result<Stmt, String> {
        let condition = self.expression()?;

        let then_block = self.block()?;

        let position_before_else = self.current;

        self.skip_newlines();

        let else_block = if self.match_keyword("else") {
            let position = self.current_position();

            if self.match_keyword("if") {
                self.enter()?;
                let nested = self.if_statement();
                self.depth -= 1;
                let nested = nested?;

                vec![Stmt::Located(Box::new(nested), position)]
            } else {
                self.block()?
            }
        } else {
            self.current = position_before_else;
            Vec::new()
        };

        Ok(Stmt::If {
            condition,
            then_block,
            else_block,
        })
    }

    fn while_statement(&mut self) -> Result<Stmt, String> {
        let condition = self.expression()?;

        let body = self.block()?;

        Ok(Stmt::While {
            condition,
            body,
        })
    }

    fn for_statement(&mut self) -> Result<Stmt, String> {
        let variable = self.expect_ident()?;

        if !self.match_keyword("in") {
            return Err(self.error("Expected 'in' after loop variable"));
        }

        let iterable = self.expression()?;

        let body = self.block()?;

        Ok(Stmt::For {
            variable,
            iterable,
            body,
        })
    }

    fn function_statement(&mut self) -> Result<Stmt, String> {
        let name = self.expect_ident()?;

        self.expect_symbol("(")?;

        let mut params = Vec::new();

        if !self.check_symbol(")") {
            loop {
                let parameter = self.expect_ident()?;

                if params.contains(&parameter) {
                    return Err(self.error(&format!(
                        "Duplicate function parameter '{}'",
                        parameter
                    )));
                }

                params.push(parameter);

                if !self.match_symbol(",") {
                    break;
                }

                if self.check_symbol(")") {
                    return Err(
                        self.error("Expected a parameter after ','")
                    );
                }
            }
        }

        self.expect_symbol(")")?;

        let body = self.block()?;

        Ok(Stmt::Function {
            name,
            params,
            body,
        })
    }

    fn return_statement(&mut self) -> Result<Stmt, String> {
        if self.is_end()
            || matches!(
                self.peek().map(|token| &token.kind),
                Some(TokenKind::Newline)
            )
            || self.check_symbol(";")
            || self.check_symbol("}")
        {
            return Ok(Stmt::Return(None));
        }

        let value = self.expression()?;

        Ok(Stmt::Return(Some(value)))
    }

    fn expression_statement(&mut self) -> Result<Stmt, String> {
        let expression = self.expression()?;

        if self.match_symbol("=") {
            let target = Self::unlocated(expression);

            let value = self.expression()?;

            return match target {
                Expr::Variable(name) => {
                    Ok(Stmt::Assign {
                        name,
                        value,
                    })
                }

                Expr::Index(array, index) => {
                    match Self::unlocated(*array) {
                        Expr::Variable(name) => {
                            Ok(Stmt::IndexAssign {
                                name,
                                index: *index,
                                value,
                            })
                        }

                        _ => Err(self.error(
                            "Array assignment requires a variable"
                        )),
                    }
                }

                _ => Err(self.error("Invalid assignment target")),
            };
        }

        Ok(Stmt::Expression(expression))
    }

    fn unlocated(expression: Expr) -> Expr {
        match expression {
            Expr::Located(inner, _) => *inner,
            other => other,
        }
    }

    fn precedence(operator: &str) -> Option<u8> {
        match operator {
            "||" => Some(1),
            "&&" => Some(2),
            "==" | "!=" => Some(3),
            ">" | ">=" | "<" | "<=" => Some(4),
            "+" | "-" => Some(5),
            "*" | "/" | "%" => Some(6),
            _ => None,
        }
    }

    fn expression(&mut self) -> Result<Expr, String> {
        self.binary_expression(0)
    }

    fn binary_expression(
        &mut self,
        minimum_precedence: u8,
    ) -> Result<Expr, String> {
        let position = self.current_position();
        let mut left = self.unary_expression()?;
        loop {
            let operator = match self.peek() {
                Some(Token {
                    kind: TokenKind::Symbol(operator),
                    ..
                }) => operator.clone(),

                _ => break,
            };

            let precedence = match Self::precedence(&operator) {
                Some(value) if value >= minimum_precedence => value,
                _ => break,
            };

            self.count_operator()?;

            self.take();

            let right = self.binary_expression(precedence + 1)?;

            let binary = Expr::Binary(Box::new(left), operator, Box::new(right));
            left = Expr::Located(Box::new(binary), position.clone());
        }

        Ok(left)
    }

    fn unary_expression(&mut self) -> Result<Expr, String> {
        self.enter()?;
        let result = self.unary_operand();
        self.depth -= 1;
        result
    }

    fn unary_operand(&mut self) -> Result<Expr, String> {
        for operator in ["-", "!"] {
            if self.check_symbol(operator) {
                let position = self.current_position();
                self.take();

                let operand = self.unary_expression()?;
                let unary = Expr::Unary(operator.to_string(), Box::new(operand));

                return Ok(Expr::Located(Box::new(unary), position));
            }
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let token = self.take().ok_or_else(|| {
            self.error("Expected an expression")
        })?;

        let position = Position {
            line: token.line,
            column: token.column,
        };
        // Une expression entre parenthèses porte déjà sa position.
        let grouped = matches!(&token.kind, TokenKind::Symbol(s) if s == "(");

        let mut expression = match token.kind {
            TokenKind::Number(number) => {
                Expr::Literal(Value::Number(number))
            }

            TokenKind::String(value) => {
                Expr::Literal(Value::String(value))
            }

            TokenKind::Ident(name) => {
                match name.as_str() {
                    "true" => Expr::Literal(Value::Bool(true)),
                    "false" => Expr::Literal(Value::Bool(false)),
                    "null" => Expr::Literal(Value::Null),

                    keyword if KEYWORDS.contains(&keyword) => {
                        return Err(format!(
                            "Line {}, column {}: '{}' is a reserved keyword",
                            token.line, token.column, keyword
                        ));
                    }

                    _ => {
                        if self.match_symbol("(") {
                            let mut arguments = Vec::new();

                            if !self.check_symbol(")") {
                                loop {
                                    arguments.push(self.expression()?);

                                    if !self.match_symbol(",") {
                                        break;
                                    }

                                    if self.check_symbol(")") {
                                        return Err(self.error(
                                            "Expected an argument after ','"
                                        ));
                                    }
                                }
                            }

                            self.expect_symbol(")")?;

                            Expr::Call(name, arguments)
                        } else {
                            Expr::Variable(name)
                        }
                    }
                }
            }

            TokenKind::Symbol(symbol) if symbol == "(" => {
                let expression = self.expression()?;
                self.expect_symbol(")")?;
                expression
            }

            TokenKind::Symbol(symbol) if symbol == "[" => {
                let mut elements = Vec::new();

                if !self.check_symbol("]") {
                    loop {
                        elements.push(self.expression()?);

                        if !self.match_symbol(",") {
                            break;
                        }

                        if self.check_symbol("]") {
                            break;
                        }
                    }
                }

                self.expect_symbol("]")?;

                Expr::Array(elements)
            }

            _ => {
                return Err(format!(
                    "Line {}, column {}: expected an expression",
                    token.line,
                    token.column
                ));
            }
        };

        if !grouped {
            expression = Expr::Located(Box::new(expression), position.clone());
        }

        while self.check_symbol("[") {
            self.count_operator()?;

            self.take();

            let index = self.expression()?;

            self.expect_symbol("]")?;

            let access = Expr::Index(Box::new(expression), Box::new(index));
            expression = Expr::Located(Box::new(access), position.clone());
        }

        Ok(expression)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    fn parse(source: &str) -> Result<Vec<Stmt>, String> {
        let tokens = tokenize(source)?;
        let mut parser = Parser::new(tokens);
        parser.program()
    }

    #[test]
    fn parses_variable_declaration() {
        let result = parse("let age = 25");

        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn parses_mutable_variable() {
        let result = parse("var score = 10");

        assert!(result.is_ok());
    }

    #[test]
    fn parses_if_statement() {
        let result = parse("if true {\nprint(10)\n}");

        assert!(result.is_ok());
    }

    #[test]
    fn parses_if_else_statement() {
        let result = parse(
            "if true {\nprint(1)\n} else {\nprint(2)\n}"
        );

        assert!(result.is_ok());
    }

    #[test]
    fn parses_while_loop() {
        let result = parse(
            "var i = 0\nwhile i < 3 {\ni = i + 1\n}"
        );

        assert!(result.is_ok());
    }

    #[test]
    fn parses_for_loop() {
        let result = parse(
            "for item in [1, 2, 3] {\nprint(item)\n}"
        );

        assert!(result.is_ok());
    }

    #[test]
    fn parses_function() {
        let result = parse(
            "fn add(a, b) {\nreturn a + b\n}"
        );

        assert!(result.is_ok());
    }

    #[test]
    fn detects_duplicate_parameters() {
        let result = parse(
            "fn add(a, a) {\nreturn a\n}"
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Duplicate"));
    }

    #[test]
    fn detects_missing_closing_brace() {
        let result = parse("if true {\nprint(10)");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("}"));
    }

    #[test]
    fn detects_missing_closing_parenthesis() {
        let result = parse("print(10");

        assert!(result.is_err());
    }

    #[test]
    fn parses_array_assignment() {
        let result = parse(
            "var scores = [5, 10, 15]\nscores[1] = 50"
        );

        assert!(result.is_ok());
    }

    #[test]
    fn parses_function_call() {
        let result = parse(
            "fn add(a, b) {\nreturn a + b\n}\nprint(add(2, 3))"
        );

        assert!(result.is_ok());
    }

    #[test]
    fn parses_operator_precedence() {
        let result = parse("let result = 2 + 3 * 4");

        assert!(result.is_ok());
    }

    #[test]
    fn parses_boolean_operators() {
        let result = parse(
            "let result = true && false || true"
        );

        assert!(result.is_ok());
    }
}
