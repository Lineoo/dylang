#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub stmts: Vec<StmtIndex>,
    pub expr: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StmtIndex {
    pub stmt: Stmt,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, PartialEq)]
pub enum Stmt {
    Let(Let),
    Assign(Assign),
    Impl(Assign),
    Expr(Expr),
    Func(Func)
}

impl std::fmt::Debug for Stmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Stmt::Let(v) => v.fmt(f),
            Stmt::Assign(v) => v.fmt(f),
            Stmt::Impl(v) => v.fmt(f),
            Stmt::Expr(v) => v.fmt(f),
            Stmt::Func(v) => v.fmt(f),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Nil,
    Int(i64),
    Str(String),
    Var(String),
    MetaTabelAccess(Box<Expr>, String),
    MetaAccess(Box<Expr>, String),
    Block(Box<Block>),
    Call(Box<Expr>, Call),
    Eval(Box<Expr>, Call),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Let {
    pub var: String,
    pub assign: Option<Assign>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assign {
    pub var: String,
    pub expr: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub args: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    pub var: String,
    pub args: Vec<Expr>,
    pub block: Block,
}

