
#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Number(f64),
    String(String),
    Ident(String),
    Symbol(String),
    Newline,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

struct Lexer {
    chars: Vec<char>,
    index: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            index: 0,
            line: 1,
            column: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.index + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;

        self.index += 1;

        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(c)
    }

    fn token(
        &self,
        kind: TokenKind,
        line: usize,
        column: usize,
    ) -> Token {
        Token {
            kind,
            line,
            column,
        }
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        // Nombre de '(' et '[' encore ouverts.
        let mut open_groups = 0usize;

        while let Some(c) = self.peek() {
            let line = self.line;
            let column = self.column;

            // Newline
            if c == '\n' {
                self.advance();

                // Entre () ou [], une expression peut continuer à la ligne.
                if open_groups == 0 {
                    tokens.push(self.token(
                        TokenKind::Newline,
                        line,
                        column,
                    ));
                }

                continue;
            }

            // Whitespace
            if c.is_whitespace() {
                self.advance();
                continue;
            }

            // Comments
            if c == '/' && self.peek_next() == Some('/') {
                while let Some(ch) = self.peek() {
                    if ch == '\n' {
                        break;
                    }

                    self.advance();
                }

                continue;
            }

            // Strings
            if c == '"' {
                self.advance();

                let mut value = String::new();
                let mut closed = false;

                while let Some(ch) = self.peek() {
                    if ch == '"' {
                        self.advance();
                        closed = true;
                        break;
                    }

                    if ch == '\\' {
                        self.advance();

                        match self.advance() {
                            Some('n') => value.push('\n'),
                            Some('t') => value.push('\t'),
                            Some('"') => value.push('"'),
                            Some('\\') => value.push('\\'),
                            Some(other) => value.push(other),
                            None => break,
                        }
                    } else {
                        value.push(ch);
                        self.advance();
                    }
                }

                if !closed {
                    return Err(format!(
                        "Line {line}, column {column}: unterminated string"
                    ));
                }

                tokens.push(self.token(
                    TokenKind::String(value),
                    line,
                    column,
                ));

                continue;
            }

            // Numbers
            if c.is_ascii_digit() {
                let mut number_text = String::new();

                while let Some(ch) = self.peek() {
                    if ch.is_ascii_digit() {
                        number_text.push(ch);
                        self.advance();
                    } else {
                        break;
                    }
                }

                if self.peek() == Some('.') {
                    number_text.push('.');
                    self.advance();

                    if !self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                        return Err(format!(
                            "Line {line}, column {column}: invalid number {number_text}"
                        ));
                    }

                    while let Some(ch) = self.peek() {
                        if ch.is_ascii_digit() {
                            number_text.push(ch);
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }

                let number = number_text.parse::<f64>()
                    .map_err(|_| {
                        format!(
                            "Line {line}, column {column}: invalid number {number_text}"
                        )
                    })?;

                if !number.is_finite() {
                    return Err(format!(
                        "Line {line}, column {column}: number out of range"
                    ));
                }

                tokens.push(self.token(
                    TokenKind::Number(number),
                    line,
                    column,
                ));

                continue;
            }

            // Identifiers
            if c.is_ascii_alphabetic() || c == '_' {
                let mut name = String::new();

                while let Some(ch) = self.peek() {
                    if ch.is_ascii_alphanumeric() || ch == '_' {
                        name.push(ch);
                        self.advance();
                    } else {
                        break;
                    }
                }

                tokens.push(self.token(
                    TokenKind::Ident(name),
                    line,
                    column,
                ));

                continue;
            }

            // Two-character operators
            let two = match (c, self.peek_next()) {
                ('=', Some('=')) => Some("=="),
                ('!', Some('=')) => Some("!="),
                ('>', Some('=')) => Some(">="),
                ('<', Some('=')) => Some("<="),
                ('&', Some('&')) => Some("&&"),
                ('|', Some('|')) => Some("||"),
                _ => None,
            };

            if let Some(operator) = two {
                self.advance();
                self.advance();

                tokens.push(self.token(
                    TokenKind::Symbol(operator.to_string()),
                    line,
                    column,
                ));

                continue;
            }

            // Single-character symbols
            if "+-*/%=(){}!,<>;[],".contains(c) {
                self.advance();

                match c {
                    '(' | '[' => open_groups += 1,
                    ')' | ']' => open_groups = open_groups.saturating_sub(1),
                    _ => {}
                }

                tokens.push(self.token(
                    TokenKind::Symbol(c.to_string()),
                    line,
                    column,
                ));

                continue;
            }

            return Err(format!(
                "Line {line}, column {column}: unexpected character '{c}'"
            ));
        }

        Ok(tokens)
    }
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    Lexer::new(source).tokenize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_numbers_and_identifiers() {
        let tokens = tokenize("let age = 25").unwrap();

        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].kind, TokenKind::Ident("let".into()));
        assert_eq!(tokens[1].kind, TokenKind::Ident("age".into()));
        assert_eq!(tokens[2].kind, TokenKind::Symbol("=".into()));
        assert_eq!(tokens[3].kind, TokenKind::Number(25.0));
    }

    #[test]
    fn tracks_line_and_column() {
        let tokens = tokenize("let x = 10\nprint(x)").unwrap();

        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[0].column, 1);

        assert_eq!(tokens[4].kind, TokenKind::Newline);

        assert_eq!(tokens[5].line, 2);
        assert_eq!(tokens[5].column, 1);
    }

    #[test]
    fn detects_unterminated_string() {
        let result = tokenize("print(\"Hello)");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unterminated string"));
    }

    #[test]
    fn detects_invalid_number() {
        let result = tokenize("let x = 12.");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid number"));
    }

    #[test]
    fn detects_unexpected_character() {
        let result = tokenize("let x = @");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unexpected character"));
    }

    #[test]
    fn detects_exact_error_position() {
        let result = tokenize("let x = 10\nprint(@)");

        let error = result.unwrap_err();

        assert!(error.contains("Line 2, column 7"));
    }
}
