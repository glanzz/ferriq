//! Tokenizer for OpenQASM 2.0 source text.

use super::QasmError;

/// A token together with the position where it starts (1-based).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TokenKind {
    Ident(String),
    /// A numeric literal. `is_integer` is true when it was written without a
    /// decimal point or exponent, so it can be used as a register size or index.
    Number {
        value: f64,
        is_integer: bool,
    },
    Str(String),
    Symbol(&'static str),
    Eof,
}

impl TokenKind {
    pub(crate) fn describe(&self) -> String {
        match self {
            TokenKind::Ident(name) => format!("'{name}'"),
            TokenKind::Number { value, .. } => format!("number {value}"),
            TokenKind::Str(s) => format!("string \"{s}\""),
            TokenKind::Symbol(s) => format!("'{s}'"),
            TokenKind::Eof => "end of input".to_string(),
        }
    }
}

const SYMBOLS: [&str; 15] = [
    "->", "==", ";", ",", "[", "]", "(", ")", "{", "}", "+", "-", "*", "/", "^",
];

/// Split `source` into tokens, dropping whitespace and comments.
pub(crate) fn tokenize(source: &str) -> Result<Vec<Token>, QasmError> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut col = 1;

    // Advance over `n` characters, keeping line and column up to date.
    let advance = |i: &mut usize, line: &mut usize, col: &mut usize, n: usize| {
        for _ in 0..n {
            if chars[*i] == '\n' {
                *line += 1;
                *col = 1;
            } else {
                *col += 1;
            }
            *i += 1;
        }
    };

    while i < chars.len() {
        let c = chars[i];
        let (start_line, start_col) = (line, col);

        if c.is_whitespace() {
            advance(&mut i, &mut line, &mut col, 1);
            continue;
        }

        // Line comment
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                advance(&mut i, &mut line, &mut col, 1);
            }
            continue;
        }

        // Block comment
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            advance(&mut i, &mut line, &mut col, 2);
            loop {
                if i >= chars.len() {
                    return Err(QasmError::new(
                        start_line,
                        start_col,
                        "unterminated block comment",
                    ));
                }
                if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    advance(&mut i, &mut line, &mut col, 2);
                    break;
                }
                advance(&mut i, &mut line, &mut col, 1);
            }
            continue;
        }

        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                advance(&mut i, &mut line, &mut col, 1);
            }
            tokens.push(Token {
                kind: TokenKind::Ident(chars[start..i].iter().collect()),
                line: start_line,
                col: start_col,
            });
            continue;
        }

        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            let start = i;
            let mut is_integer = true;
            while i < chars.len() && chars[i].is_ascii_digit() {
                advance(&mut i, &mut line, &mut col, 1);
            }
            if i < chars.len() && chars[i] == '.' {
                is_integer = false;
                advance(&mut i, &mut line, &mut col, 1);
                while i < chars.len() && chars[i].is_ascii_digit() {
                    advance(&mut i, &mut line, &mut col, 1);
                }
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    is_integer = false;
                    let n = j - i;
                    advance(&mut i, &mut line, &mut col, n);
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        advance(&mut i, &mut line, &mut col, 1);
                    }
                }
            }
            let text: String = chars[start..i].iter().collect();
            let value: f64 = text.parse().map_err(|_| {
                QasmError::new(start_line, start_col, format!("invalid number '{text}'"))
            })?;
            tokens.push(Token {
                kind: TokenKind::Number { value, is_integer },
                line: start_line,
                col: start_col,
            });
            continue;
        }

        if c == '"' {
            advance(&mut i, &mut line, &mut col, 1);
            let start = i;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\n' {
                    return Err(QasmError::new(
                        start_line,
                        start_col,
                        "unterminated string literal",
                    ));
                }
                advance(&mut i, &mut line, &mut col, 1);
            }
            if i >= chars.len() {
                return Err(QasmError::new(start_line, start_col, "unterminated string literal"));
            }
            let text: String = chars[start..i].iter().collect();
            advance(&mut i, &mut line, &mut col, 1);
            tokens.push(Token {
                kind: TokenKind::Str(text),
                line: start_line,
                col: start_col,
            });
            continue;
        }

        let symbol = SYMBOLS.iter().find(|s| {
            s.chars()
                .enumerate()
                .all(|(k, sc)| chars.get(i + k) == Some(&sc))
        });
        match symbol {
            Some(s) => {
                advance(&mut i, &mut line, &mut col, s.len());
                tokens.push(Token {
                    kind: TokenKind::Symbol(s),
                    line: start_line,
                    col: start_col,
                });
            },
            None => {
                return Err(QasmError::new(
                    start_line,
                    start_col,
                    format!("unexpected character '{c}'"),
                ));
            },
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
        col,
    });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src).unwrap().into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn numbers_idents_and_symbols() {
        assert_eq!(
            kinds("rz(1.5e-3) q[10];"),
            vec![
                TokenKind::Ident("rz".into()),
                TokenKind::Symbol("("),
                TokenKind::Number {
                    value: 1.5e-3,
                    is_integer: false
                },
                TokenKind::Symbol(")"),
                TokenKind::Ident("q".into()),
                TokenKind::Symbol("["),
                TokenKind::Number {
                    value: 10.0,
                    is_integer: true
                },
                TokenKind::Symbol("]"),
                TokenKind::Symbol(";"),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn comments_are_skipped_and_positions_tracked() {
        let tokens = tokenize("// hi\n/* a\n b */ measure q -> c;").unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Ident("measure".into()));
        assert_eq!((tokens[0].line, tokens[0].col), (3, 7));
        assert_eq!(tokens[2].kind, TokenKind::Symbol("->"));
    }

    #[test]
    fn leading_dot_number() {
        assert_eq!(
            kinds(".5")[0],
            TokenKind::Number {
                value: 0.5,
                is_integer: false
            }
        );
    }

    #[test]
    fn errors_have_positions() {
        let err = tokenize("h q;\n  $").unwrap_err();
        assert_eq!((err.line, err.col), (2, 3));
        assert!(tokenize("/* open").is_err());
        assert!(tokenize("include \"x").is_err());
    }
}
