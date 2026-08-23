#[derive(Debug, Clone)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let(Let),
    Assign(Assign),
    Impl(Impl),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Str(String),
}

#[derive(Debug, Clone)]
pub struct Let {
    pub var: String,
    #[expect(unused)]
    pub let_assign: Option<Assign>,
    pub let_impl: Option<Impl>,
}

#[derive(Debug, Clone)]
pub struct Assign {
    #[expect(unused)]
    pub var: String,
    #[expect(unused)]
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct Impl {
    pub var: String,
    pub expr: Expr,
}
