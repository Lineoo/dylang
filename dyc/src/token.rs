#[derive(Debug, Clone)]
pub enum Token {
    Ident(String),
    Int(i64),
    Str(String),
    Let,
    Impl,
    Semicolon,
    Comma,
    ColonColon,
    Colon,
    Paren(Vec<TokenIndex>),
    Angle(Vec<TokenIndex>),
    Eq,
}

#[derive(Debug, Clone)]
pub struct TokenIndex {
    pub token: Token,
    pub line: usize,
    pub column: usize,
}
