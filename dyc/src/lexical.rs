use crate::token::{Token, TokenIndex};

#[derive(Debug, Default)]
enum Lexer {
    #[default]
    Init,
    Term,
    Ident(String),
    Number(String),
    Str(String),
    StrEscape(String),
    Slash,
    Colon,
    Paren(Box<Lexer>, Vec<TokenIndex>),
    Angle(Box<Lexer>, Vec<TokenIndex>),
    LineAnnotation,
    BlockAnnotation,
    BlockAnnotationEnd,
}

pub fn tokenize(src: &str) -> Result<Vec<TokenIndex>, String> {
    let mut tokens: Vec<TokenIndex> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut lexer: Lexer = Lexer::Init;
    let mut line: usize = 1;
    let mut column: usize = 0;

    for ch in src.chars() {
        if ch == '\n' {
            line += 1;
            column = 0;
        }
        column += 1;

        lexer = consume(&mut tokens, &mut errors, lexer, Some(ch), line, column);
    }

    consume(&mut tokens, &mut errors, lexer, None, line, column);

    if errors.is_empty() {
        Ok(tokens)
    } else {
        Err(errors.join("\n"))
    }
}

fn consume(
    tokens: &mut Vec<TokenIndex>,
    errors: &mut Vec<String>,
    lexer: Lexer,
    ch: Option<char>,
    line: usize,
    column: usize,
) -> Lexer {
    match (ch, lexer) {
        (Some(ch), Lexer::Ident(mut ident)) if is_ident_continue(ch) => {
            ident.push(ch);
            Lexer::Ident(ident)
        }
        (Some(ch), Lexer::Ident(ident)) => {
            let token = ident_token(ident);
            tokens.push(TokenIndex {
                token,
                line,
                column,
            });
            consume(tokens, errors, Lexer::Init, Some(ch), line, column)
        }

        (Some(ch), Lexer::Number(mut number)) if ch.is_ascii_digit() => {
            number.push(ch);
            Lexer::Number(number)
        }
        (Some(ch), Lexer::Number(number)) => match number.parse::<i64>() {
            Ok(n) => {
                tokens.push(TokenIndex {
                    token: Token::Int(n),
                    line,
                    column,
                });
                consume(tokens, errors, Lexer::Init, Some(ch), line, column)
            }
            Err(_) => {
                errors.push(format!("invalid number `{number}` at {line}:{column}"));
                consume(tokens, errors, Lexer::Init, Some(ch), line, column)
            }
        },

        (Some('"'), Lexer::Str(string)) => {
            tokens.push(TokenIndex {
                token: Token::Str(string.clone()),
                line,
                column,
            });
            Lexer::Init
        }
        (Some('\\'), Lexer::Str(string)) => Lexer::StrEscape(string),
        (Some(ch), Lexer::Str(mut string)) => {
            string.push(ch);
            Lexer::Str(string)
        }
        (Some(ch), Lexer::StrEscape(string)) => {
            let mut escaped = string.clone();
            match ch {
                'n' => escaped.push('\n'),
                't' => escaped.push('\t'),
                'r' => escaped.push('\r'),
                '\\' => escaped.push('\\'),
                '"' => escaped.push('"'),
                other => {
                    errors.push(format!(
                        "unknown escape sequence `\\{other}` at {line}:{column}"
                    ));
                    escaped.push('\\');
                    escaped.push(other);
                }
            }
            Lexer::Str(escaped)
        }

        (Some('/'), Lexer::Slash) => Lexer::LineAnnotation,
        (Some('*'), Lexer::Slash) => Lexer::BlockAnnotation,
        (Some(ch), Lexer::Slash) => {
            errors.push(format!("unexpected character `/` at {line}:{column}"));
            consume(tokens, errors, Lexer::Init, Some(ch), line, column)
        }

        (Some('\n'), Lexer::LineAnnotation) => Lexer::Init,
        (Some('*'), Lexer::BlockAnnotation) => Lexer::BlockAnnotationEnd,
        (Some('/'), Lexer::BlockAnnotationEnd) => Lexer::Init,
        (Some(_), Lexer::BlockAnnotationEnd) => Lexer::BlockAnnotation,
        (Some(_), Lexer::LineAnnotation) => Lexer::LineAnnotation,
        (Some(_), Lexer::BlockAnnotation) => Lexer::BlockAnnotation,

        (Some(')'), Lexer::Paren(mut sub, sub_tokens)) => {
            let mut sub_tokens = sub_tokens;
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = consume(&mut sub_tokens, errors, sub_lexer, None, line, column);
            debug_assert!(matches!(sub_lexer, Lexer::Term));
            tokens.push(TokenIndex {
                token: Token::Paren(sub_tokens),
                line,
                column,
            });
            Lexer::Init
        }
        (Some(ch), Lexer::Paren(mut sub, mut sub_tokens)) => {
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = consume(&mut sub_tokens, errors, sub_lexer, Some(ch), line, column);
            *sub = sub_lexer;
            Lexer::Paren(sub, sub_tokens)
        }

        (Some('>'), Lexer::Angle(mut sub, sub_tokens)) => {
            let mut sub_tokens = sub_tokens;
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = consume(&mut sub_tokens, errors, sub_lexer, None, line, column);
            debug_assert!(matches!(sub_lexer, Lexer::Term));
            tokens.push(TokenIndex {
                token: Token::Angle(sub_tokens),
                line,
                column,
            });
            Lexer::Init
        }
        (Some(ch), Lexer::Angle(mut sub, mut sub_tokens)) => {
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = consume(&mut sub_tokens, errors, sub_lexer, Some(ch), line, column);
            *sub = sub_lexer;
            Lexer::Angle(sub, sub_tokens)
        }

        (Some(ch), Lexer::Init) if ch.is_ascii_whitespace() => Lexer::Init,
        (Some(ch), Lexer::Init) if is_ident_start(ch) => Lexer::Ident(String::from(ch)),
        (Some(ch), Lexer::Init) if ch.is_ascii_digit() => Lexer::Number(String::from(ch)),
        (Some('"'), Lexer::Init) => Lexer::Str(String::new()),
        (Some('/'), Lexer::Init) => Lexer::Slash,
        (Some('='), Lexer::Init) => {
            tokens.push(TokenIndex {
                token: Token::Eq,
                line,
                column,
            });
            Lexer::Init
        }
        (Some(';'), Lexer::Init) => {
            tokens.push(TokenIndex {
                token: Token::Semicolon,
                line,
                column,
            });
            Lexer::Init
        }
        (Some(','), Lexer::Init) => {
            tokens.push(TokenIndex {
                token: Token::Comma,
                line,
                column,
            });
            Lexer::Init
        }
        (Some('('), Lexer::Init) => Lexer::Paren(Box::new(Lexer::Init), Vec::new()),
        (Some('<'), Lexer::Init) => Lexer::Angle(Box::new(Lexer::Init), Vec::new()),
        (Some(':'), Lexer::Init) => Lexer::Colon,
        (Some(ch), Lexer::Init) => {
            errors.push(format!("unexpected character `{ch}` at {line}:{column}"));
            Lexer::Init
        }

        (Some(':'), Lexer::Colon) => {
            tokens.push(TokenIndex {
                token: Token::ColonColon,
                line,
                column,
            });
            Lexer::Init
        }
        (Some(ch), Lexer::Colon) => {
            tokens.push(TokenIndex {
                token: Token::Colon,
                line,
                column,
            });
            consume(tokens, errors, Lexer::Init, Some(ch), line, column)
        }

        (Some(ch), Lexer::Term) => {
            errors.push(format!(
                "terminated lexer try to consume `{ch}` at {line}:{column}"
            ));
            Lexer::Init
        }

        (None, Lexer::Ident(ident)) => {
            let token = ident_token(ident);
            tokens.push(TokenIndex {
                token,
                line,
                column,
            });
            Lexer::Term
        }
        (None, Lexer::Number(number)) => match number.parse::<i64>() {
            Ok(n) => {
                tokens.push(TokenIndex {
                    token: Token::Int(n),
                    line,
                    column,
                });
                Lexer::Term
            }
            Err(_) => {
                errors.push(format!("invalid number `{number}` at {line}:{column}"));
                Lexer::Term
            }
        },
        (None, Lexer::Str(_) | Lexer::StrEscape(_)) => {
            errors.push(format!("unterminated string literal at {line}:{column}"));
            Lexer::Term
        }
        (None, Lexer::Slash) => {
            errors.push(format!("unexpected character `/` at {line}:{column}"));
            Lexer::Term
        }
        (None, Lexer::Colon) => {
            tokens.push(TokenIndex {
                token: Token::Colon,
                line,
                column,
            });
            Lexer::Term
        }
        (None, Lexer::BlockAnnotation | Lexer::BlockAnnotationEnd) => {
            errors.push(format!("unterminated block comment at {line}:{column}"));
            Lexer::Term
        }
        (None, Lexer::Paren(..)) => {
            errors.push(format!("unclosed parentheses block at {line}:{column}"));
            Lexer::Term
        }
        (None, Lexer::Angle(..)) => {
            errors.push(format!("unclosed angle block at {line}:{column}"));
            Lexer::Term
        }
        (None, Lexer::LineAnnotation | Lexer::Init | Lexer::Term) => Lexer::Term,
    }
}

fn ident_token(ident: String) -> Token {
    match &ident[..] {
        "let" => Token::Let,
        "impl" => Token::Impl,
        _ => Token::Ident(ident),
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
