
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
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;

    while i < chars.len() {
        let c = chars[i];

        if c == '\n' {
            tokens.push(Token {
                kind: TokenKind::Newline,
                line,
            });
            line += 1;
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

                if chars[i] == '\n' {
                    line += 1;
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
                return Err(format!("Line {line}: unterminated string"));
            }

            tokens.push(Token {
                kind: TokenKind::String(value),
                line,
            });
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
                .map_err(|_| format!("Line {line}: invalid number {text}"))?;

            tokens.push(Token {
                kind: TokenKind::Number(number),
                line,
            });
            continue;
        }

        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;

            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
            {
                i += 1;
            }

            let name: String = chars[start..i].iter().collect();

            tokens.push(Token {
                kind: TokenKind::Ident(name),
                line,
            });
            continue;
        }

        let two = if i + 1 < chars.len() {
            format!("{}{}", chars[i], chars[i + 1])
        } else {
            String::new()
        };

        if ["==", "!=", ">=", "<=", "&&", "||"].contains(&two.as_str()) {
            tokens.push(Token {
                kind: TokenKind::Symbol(two),
                line,
            });
            i += 2;
            continue;
        }

        if "+-*/%=(){}!,<>;[],".contains(c) {
            tokens.push(Token {
                kind: TokenKind::Symbol(c.to_string()),
                line,
            });
            i += 1;
            continue;
        }

        return Err(format!("Line {line}: unexpected character '{c}'"));
    }

    Ok(tokens)
}
