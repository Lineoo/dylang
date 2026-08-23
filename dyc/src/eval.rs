use std::collections::HashMap;

use crate::ast::{Expr, Program, Stmt};

const TYPE_IDENT: &str = "type";
const I64_IDENT: &str = "i64";
const STR_IDENT: &str = "str";

#[derive(Debug, Clone)]
pub enum Value {
    #[expect(unused)]
    Int(i64),
    #[expect(unused)]
    Str(String),
    #[expect(unused)]
    Vec(Vec<Value>),
    #[expect(unused)]
    Map(HashMap<String, Value>),
    Var(String),
    Nil,
}

#[derive(Debug, Clone)]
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
        i64_type.insert(String::from(TYPE_IDENT), Value::Var(TYPE_IDENT.into()));
        vars.insert(String::from(I64_IDENT), i64_type);

        let mut str_type = HashMap::new();
        str_type.insert(String::from(TYPE_IDENT), Value::Var(TYPE_IDENT.into()));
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
                let v = self.eval_expr(&imp.expr)?;
                let k = value_type(&v);
                let Some(tables) = self.vars.get_mut(&imp.var) else {
                    return Err(format!("undeclared variable {}", imp.var));
                };

                tables.insert(k, v);

                Ok(Value::Nil)
            }
            Stmt::Call(_call) => Ok(Value::Nil),
            Stmt::Eval(call) => {
                match &call.var[..] {
                    "println" => {
                        for arg in &call.args {
                            let v = self.eval_expr(arg)?;
                            print!("{:?} ", v);
                        }
                        print!("\n");
                    }
                    _ => {}
                }
                Ok(Value::Nil)
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Int(n) => Ok(Value::Int(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Var(name) => Ok(Value::Var(name.clone())),
            Expr::MetaAccess(var, meta) => {
                let Some(table) = self.vars.get(var) else {
                    return Err(format!("undeclared variable {var} in meta table fetch"));
                };

                match table.get(meta) {
                    Some(value) => Ok(value.clone()),
                    None => Err(format!("empty meta path for {var}")),
                }
            }
            Expr::ExplicitAccess(var, meta, field) => {
                let base = self.eval_expr(var)?;
                let Value::Var(name) = base else {
                    return Err(format!(
                        "explicit meta access base must resolve to a symbol, got {base:?}"
                    ));
                };

                let Some(table) = self.vars.get(&name) else {
                    return Err(format!(
                        "undeclared variable {name} in explicit meta table fetch"
                    ));
                };

                match table.get(meta) {
                    Some(value) => {
                        if field.is_empty() {
                            Ok(value.clone())
                        } else {
                            let Value::Var(sub) = value else {
                                return Err(format!(
                                    "explicit meta access {meta} must resolve to a symbol, got {value:?}"
                                ));
                            };
                            match self.vars.get(sub).and_then(|t| t.get(field)) {
                                Some(v) => Ok(v.clone()),
                                None => Err(format!("empty meta path for {sub}")),
                            }
                        }
                    }
                    None => Err(format!("empty meta path for {name}")),
                }
            }
        }
    }
}

fn value_type(value: &Value) -> String {
    match value {
        Value::Int(_) => I64_IDENT.into(),
        Value::Str(_) => STR_IDENT.into(),
        Value::Vec(_) => todo!(),
        Value::Map(_) => todo!(),
        Value::Var(name) => name.clone(),
        Value::Nil => todo!(),
    }
}
