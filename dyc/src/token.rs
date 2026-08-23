#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Ident(String),
    Int(i64),
    Str(String),
    Let,
    Impl,
    Semicolon,
    Eq,
}

#[derive(Debug, Clone)]
pub struct TokenIndex {
    pub token: Token,
    pub line: usize,
    pub column: usize,
}
