use crate::token::{Token, TokenIndex};

#[derive(Debug, Default)]
enum Lexer {
    #[default]
    Init,
    Term,
    Halt,
    Ident(String),
    Number(String),
    Str(String),
    StrEscape(String),
    Slash,
    Colon,
    Paren(Box<Lexer>, Vec<TokenIndex>),
    Angle(Box<Lexer>, Vec<TokenIndex>),
    Curly(Box<Lexer>, Vec<TokenIndex>),
    Square(Box<Lexer>, Vec<TokenIndex>),
    LineAnnotation,
    BlockAnnotation,
    BlockAnnotationEnd,
}

pub fn tokenize(src: &str, errors: &mut Vec<String>) -> Vec<TokenIndex> {
    let mut tokens: Vec<TokenIndex> = Vec::new();
    let mut lexer: Lexer = Lexer::Init;
    let mut line: usize = 1;
    let mut column: usize = 0;

    for ch in src.chars() {
        if ch == '\n' {
            line += 1;
            column = 0;
        }
        column += 1;

        lexer = tokenize_consume(&mut tokens, errors, lexer, Some(ch), line, column);
    }

    tokenize_consume(&mut tokens, errors, lexer, None, line, column);

    tokens
}

fn tokenize_consume(
    tokens: &mut Vec<TokenIndex>,
    errors: &mut Vec<String>,
    lexer: Lexer,
    ch: Option<char>,
    line: usize,
    column: usize,
) -> Lexer {
    match (lexer, ch) {
        (Lexer::Init, Some(ch)) if ch.is_ascii_whitespace() => Lexer::Init,
        (Lexer::Init, Some(ch)) if is_ident_start(ch) => Lexer::Ident(String::from(ch)),
        (Lexer::Init, Some(ch)) if ch.is_ascii_digit() => Lexer::Number(String::from(ch)),
        (Lexer::Init, Some('"')) => Lexer::Str(String::new()),
        (Lexer::Init, Some('/')) => Lexer::Slash,
        (Lexer::Init, Some('=')) => {
            tokens.push(TokenIndex {
                token: Token::Eq,
                line,
                column,
            });
            Lexer::Init
        }
        (Lexer::Init, Some(';')) => {
            tokens.push(TokenIndex {
                token: Token::Semicolon,
                line,
                column,
            });
            Lexer::Init
        }
        (Lexer::Init, Some(',')) => {
            tokens.push(TokenIndex {
                token: Token::Comma,
                line,
                column,
            });
            Lexer::Init
        }
        (Lexer::Init, Some('(')) => Lexer::Paren(Box::new(Lexer::Init), Vec::new()),
        (Lexer::Init, Some(')')) => Lexer::Halt,
        (Lexer::Init, Some('<')) => Lexer::Angle(Box::new(Lexer::Init), Vec::new()),
        (Lexer::Init, Some('>')) => Lexer::Halt,
        (Lexer::Init, Some('{')) => Lexer::Curly(Box::new(Lexer::Init), Vec::new()),
        (Lexer::Init, Some('}')) => Lexer::Halt,
        (Lexer::Init, Some('[')) => Lexer::Square(Box::new(Lexer::Init), Vec::new()),
        (Lexer::Init, Some(']')) => Lexer::Halt,
        (Lexer::Init, Some(':')) => Lexer::Colon,
        (Lexer::Init, Some(ch)) => {
            errors.push(format!("unexpected character `{ch}` at {line}:{column}"));
            Lexer::Init
        }
        (Lexer::Init, None) => Lexer::Term,

        (Lexer::Ident(mut ident), Some(ch)) if is_ident_continue(ch) => {
            ident.push(ch);
            Lexer::Ident(ident)
        }
        (Lexer::Ident(ident), ch) => {
            let token = ident_keyword(ident);
            tokens.push(TokenIndex {
                token,
                line,
                column,
            });
            tokenize_consume(tokens, errors, Lexer::Init, ch, line, column)
        }

        (Lexer::Number(mut number), Some(ch)) if ch.is_ascii_digit() => {
            number.push(ch);
            Lexer::Number(number)
        }
        (Lexer::Number(number), Some(ch)) => match number.parse::<i64>() {
            Ok(n) => {
                tokens.push(TokenIndex {
                    token: Token::Int(n),
                    line,
                    column,
                });
                tokenize_consume(tokens, errors, Lexer::Init, Some(ch), line, column)
            }
            Err(_) => {
                errors.push(format!("invalid number `{number}` at {line}:{column}"));
                tokenize_consume(tokens, errors, Lexer::Init, Some(ch), line, column)
            }
        },
        (Lexer::Number(number), None) => match number.parse::<i64>() {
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

        (Lexer::Str(string), Some('"')) => {
            tokens.push(TokenIndex {
                token: Token::Str(string),
                line,
                column,
            });
            Lexer::Init
        }
        (Lexer::Str(string), Some('\\')) => Lexer::StrEscape(string),
        (Lexer::Str(mut string), Some(ch)) => {
            string.push(ch);
            Lexer::Str(string)
        }
        (Lexer::StrEscape(mut string), Some(ch)) => {
            match ch {
                'n' => string.push('\n'),
                't' => string.push('\t'),
                'r' => string.push('\r'),
                '\\' => string.push('\\'),
                '"' => string.push('"'),
                other => {
                    errors.push(format!(
                        "unknown escape sequence `\\{other}` at {line}:{column}"
                    ));
                    string.push('\\');
                    string.push(other);
                }
            }
            Lexer::Str(string)
        }
        (Lexer::Str(_) | Lexer::StrEscape(_), None) => {
            errors.push(format!("unterminated string literal at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::Slash, Some('/')) => Lexer::LineAnnotation,
        (Lexer::Slash, Some('*')) => Lexer::BlockAnnotation,
        (Lexer::Slash, Some(ch)) => {
            errors.push(format!("unexpected character `/` at {line}:{column}"));
            tokenize_consume(tokens, errors, Lexer::Init, Some(ch), line, column)
        }
        (Lexer::Slash, None) => {
            errors.push(format!("unexpected character `/` at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::LineAnnotation, Some('\n')) => Lexer::Init,
        (Lexer::LineAnnotation, Some(_)) => Lexer::LineAnnotation,
        (Lexer::LineAnnotation, None) => Lexer::Term,

        (Lexer::BlockAnnotation, Some('*')) => Lexer::BlockAnnotationEnd,
        (Lexer::BlockAnnotationEnd, Some('/')) => Lexer::Init,
        (Lexer::BlockAnnotationEnd, Some(_)) => Lexer::BlockAnnotation,
        (Lexer::BlockAnnotation, Some(_)) => Lexer::BlockAnnotation,
        (Lexer::BlockAnnotation | Lexer::BlockAnnotationEnd, None) => {
            errors.push(format!("unterminated block comment at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::Paren(mut sub, mut sub_tokens), Some(ch)) => {
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = tokenize_consume(&mut sub_tokens, errors, sub_lexer, Some(ch), line, column);
            if let Lexer::Halt = sub_lexer {
                tokens.push(TokenIndex {
                    token: Token::Paren(sub_tokens),
                    line,
                    column,
                });
                Lexer::Init
            } else {
                *sub = sub_lexer;
                Lexer::Paren(sub, sub_tokens)
            }
        }
        (Lexer::Paren(..), None) => {
            errors.push(format!("unclosed parentheses block at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::Angle(mut sub, mut sub_tokens), Some(ch)) => {
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = tokenize_consume(&mut sub_tokens, errors, sub_lexer, Some(ch), line, column);
            if let Lexer::Halt = sub_lexer {
                tokens.push(TokenIndex {
                    token: Token::Angle(sub_tokens),
                    line,
                    column,
                });
                Lexer::Init
            } else {
                *sub = sub_lexer;
                Lexer::Angle(sub, sub_tokens)
            }
        }
        (Lexer::Angle(..), None) => {
            errors.push(format!("unclosed angle block at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::Curly(mut sub, mut sub_tokens), Some(ch)) => {
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = tokenize_consume(&mut sub_tokens, errors, sub_lexer, Some(ch), line, column);
            if let Lexer::Halt = sub_lexer {
                tokens.push(TokenIndex {
                    token: Token::Curly(sub_tokens),
                    line,
                    column,
                });
                Lexer::Init
            } else {
                *sub = sub_lexer;
                Lexer::Curly(sub, sub_tokens)
            }
        }
        (Lexer::Curly(..), None) => {
            errors.push(format!("unclosed curly block at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::Square(mut sub, mut sub_tokens), Some(ch)) => {
            let mut sub_lexer = std::mem::take(sub.as_mut());
            sub_lexer = tokenize_consume(&mut sub_tokens, errors, sub_lexer, Some(ch), line, column);
            if let Lexer::Halt = sub_lexer {
                tokens.push(TokenIndex {
                    token: Token::Square(sub_tokens),
                    line,
                    column,
                });
                Lexer::Init
            } else {
                *sub = sub_lexer;
                Lexer::Curly(sub, sub_tokens)
            }
        }
        (Lexer::Square(..), None) => {
            errors.push(format!("unclosed square block at {line}:{column}"));
            Lexer::Term
        }

        (Lexer::Colon, Some(':')) => {
            tokens.push(TokenIndex {
                token: Token::ColonColon,
                line,
                column,
            });
            Lexer::Init
        }
        (Lexer::Colon, Some(ch)) => {
            tokens.push(TokenIndex {
                token: Token::Colon,
                line,
                column,
            });
            tokenize_consume(tokens, errors, Lexer::Init, Some(ch), line, column)
        }
        (Lexer::Colon, None) => {
            tokens.push(TokenIndex {
                token: Token::Colon,
                line,
                column,
            });
            Lexer::Term
        }

        (Lexer::Term, Some(ch)) => {
            errors.push(format!(
                "terminated lexer try to consume `{ch}` at {line}:{column}"
            ));
            Lexer::Init
        }
        (Lexer::Term, None) => Lexer::Term,

        (Lexer::Halt, Some(ch)) => {
            errors.push(format!(
                "halted lexer try to consume `{ch}` at {line}:{column}"
            ));
            Lexer::Init
        }
        (Lexer::Halt, None) => Lexer::Halt,
    }
}

fn ident_keyword(ident: String) -> Token {
    match &ident[..] {
        "let" => Token::Let,
        "impl" => Token::Impl,
        "fn" => Token::Fn,
        _ => Token::Ident(ident),
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
