use std::collections::HashMap;

use crate::ast::{Expr, Program, Stmt};

const TYPE_IDENT: &str = "type";
const I64_IDENT: &str = "i64";
const STR_IDENT: &str = "str";

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Str(String),
    #[expect(unused)]
    Vec(Vec<Value>),
    #[expect(unused)]
    Map(HashMap<String, Value>),
    Var(String),
    Nil,
}

#[derive(Debug)]
pub struct Evaluator {
    pub vars: HashMap<String, HashMap<String, Value>>,
}

impl Evaluator {
    pub fn new() -> Self {
        let mut vars = HashMap::new();

        let mut type_type = HashMap::new();
        type_type.insert(String::from(TYPE_IDENT), Value::Var(TYPE_IDENT.into()));
        vars.insert(String::from(TYPE_IDENT), type_type);

        let mut i64_type = HashMap::new();
        i64_type.insert(String::from(TYPE_IDENT), Value::Var(I64_IDENT.into()));
        vars.insert(String::from(I64_IDENT), i64_type);

        let mut str_type = HashMap::new();
        str_type.insert(String::from(TYPE_IDENT), Value::Var(STR_IDENT.into()));
        vars.insert(String::from(STR_IDENT), str_type);

        Evaluator { vars }
    }

    pub fn eval(&mut self, program: &Program) -> Result<Value, String> {
        let mut result = Value::Nil;
        for stmt in &program.stmts {
            result = self.eval_stmt(stmt)?;
        }
        Ok(result)
    }

    fn eval_stmt(&mut self, stmt: &Stmt) -> Result<Value, String> {
        match stmt {
            Stmt::Let(let_stmt) => {
                self.vars.insert(let_stmt.var.clone(), HashMap::new());
                if let Some(imp) = &let_stmt.let_impl {
                    self.eval_stmt(&Stmt::Impl(imp.clone()))?;
                }

                Ok(Value::Nil)
            }
            Stmt::Assign(_assign) => Ok(Value::Nil),
            Stmt::Impl(imp) => {
                let Some(tables) = self.vars.get_mut(&imp.var) else {
                    return Err(format!("undeclared variable {}", imp.var));
                };

                let (k, v) = Self::eval_expr(&imp.expr)?;
                tables.insert(k, v);

                Ok(Value::Nil)
            }
        }
    }

    fn eval_expr(expr: &Expr) -> Result<(String, Value), String> {
        match expr {
            Expr::Int(n) => Ok((String::from(I64_IDENT), Value::Int(*n))),
            Expr::Str(s) => Ok((String::from(STR_IDENT), Value::Str(s.clone()))),
        }
    }
}
