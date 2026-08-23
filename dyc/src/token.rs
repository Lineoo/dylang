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
