#[derive(Debug, Clone)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Clone)]
pub enum Stmt {
    Let(Let),
    Assign(Assign),
    Impl(Assign),
    Call(Call),
    Eval(Call),
}

impl std::fmt::Debug for Stmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Stmt::Let(v) => v.fmt(f),
            Stmt::Assign(v) => v.fmt(f),
            Stmt::Impl(v) => v.fmt(f),
            Stmt::Call(v) => v.fmt(f),
            Stmt::Eval(v) => v.fmt(f),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Str(String),
    Var(String),
    MetaTabelAccess(String, String),
    ImplicitAccess(Box<Expr>, String),
    ExplicitAccess(Box<Expr>, String, String),
}

#[derive(Debug, Clone)]
pub struct Let {
    pub var: String,
    pub let_assign: Option<Assign>,
    pub let_impl: Option<Assign>,
}

#[derive(Debug, Clone)]
pub struct Assign {
    pub var: String,
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub var: String,
    pub args: Vec<Expr>,
}
