#[derive(Debug, Clone)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Clone)]
pub enum Stmt {
    Let(Let),
    Assign(Assign),
    Impl(Assign),
    Expr(Expr),
}

impl std::fmt::Debug for Stmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Stmt::Let(v) => v.fmt(f),
            Stmt::Assign(v) => v.fmt(f),
            Stmt::Impl(v) => v.fmt(f),
            Stmt::Expr(v) => v.fmt(f),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Str(String),
    Var(String),
    MetaTabelAccess(Box<Expr>, String),
    MetaAccess(Box<Expr>, String),
    Block(Vec<Stmt>, Option<Box<Expr>>),
    Call(Box<Expr>, Call),
    Eval(Box<Expr>, Call),
}

#[derive(Debug, Clone)]
pub struct Let {
    pub var: String,
    pub assign: Option<Assign>,
}

#[derive(Debug, Clone)]
pub struct Assign {
    pub var: String,
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub args: Vec<Expr>,
}
