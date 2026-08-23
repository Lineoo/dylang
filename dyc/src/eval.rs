use std::collections::HashMap;

use crate::ast::{Program, Stmt, Expr};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Str(String),
    Nil,
}

#[derive(Debug, Default)]
pub struct Env {
    vars: HashMap<String, Value>,
    impls: HashMap<String, Value>,
}

impl Env {
    pub fn define(&mut self, name: String, value: Value) {
        self.vars.insert(name, value);
    }

    pub fn set(&mut self, name: String, value: Value) -> Result<(), String> {
        if self.vars.contains_key(&name) {
            self.vars.insert(name, value);
            Ok(())
        } else {
            Err(format!("assignment to undefined variable `{name}`"))
        }
    }
}

pub struct Evaluator {
    pub env: Env,
}

impl Evaluator {
    pub fn new() -> Self {
        Evaluator { env: Env::default() }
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
                let value = match &let_stmt.let_assign {
                    Some(assign) => self.eval_expr(&assign.expr)?,
                    None => Value::Nil,
                };
                self.env.define(let_stmt.var.clone(), value.clone());
                if let Some(imp) = &let_stmt.let_impl {
                    let value = self.eval_expr(&imp.expr)?;
                    self.env.impls.insert(imp.var.clone(), value);
                }
                Ok(value)
            }
            Stmt::Assign(assign) => {
                let value = self.eval_expr(&assign.expr)?;
                self.env.set(assign.var.clone(), value.clone())?;
                Ok(value)
            }
            Stmt::Impl(imp) => {
                let value = self.eval_expr(&imp.expr)?;
                self.env.impls.insert(imp.var.clone(), value.clone());
                Ok(value)
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Int(n) => Ok(Value::Int(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
        }
    }
}

impl Default for Evaluator {
    fn default() -> Self {
        Self::new()
    }
}
