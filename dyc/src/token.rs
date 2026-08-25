#[derive(Debug, Clone)]
pub enum Token {
    Ident(String),
    Int(i64),
    Str(String),
    Let,
    Impl,
    Fn,
    Semicolon,
    Comma,
    ColonColon,
    Colon,
    Paren(Vec<TokenIndex>),
    Angle(Vec<TokenIndex>),
    Curly(Vec<TokenIndex>),
    Square(Vec<TokenIndex>),
    Eq,
}

#[derive(Clone)]
pub struct TokenIndex {
    pub token: Token,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Debug for TokenIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.token.fmt(f)
    }
}

impl Token {
    pub fn describe(&self) -> String {
        match self {
            Token::Ident(name) => format!("identifier `{name}`"),
            Token::Int(n) => format!("integer `{n}`"),
            Token::Str(s) => format!("string `{s}`"),
            Token::Let => "keyword `let`".to_string(),
            Token::Impl => "keyword `impl`".to_string(),
            Token::Fn => "keyword `fn`".to_string(),
            Token::Semicolon => "`;`".to_string(),
            Token::Comma => "`,`".to_string(),
            Token::ColonColon => "`::`".to_string(),
            Token::Colon => "`:`".to_string(),
            Token::Paren(_) => "`(...)`".to_string(),
            Token::Angle(_) => "`<...>`".to_string(),
            Token::Curly(_) => "`{...}`".to_string(),
            Token::Square(_) => "`[...]`".to_string(),
            Token::Eq => "`=`".to_string(),
        }
    }
}
