use std::collections::HashMap;

use crate::ast::{Assign, Expr, Program, Stmt};

const TYPE_IDENT: &str = "type";
const I64_IDENT: &str = "i64";
const STR_IDENT: &str = "str";
const MAP_IDENT: &str = "map";
const VEC_IDENT: &str = "vec";

const TYPED_VARIABLE_IDENT: &str = "TypedVariable";
const TYPED_VARIABLE_FIELD_TYPE: &str = "type";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    I64(i64),
    Str(String),
    #[expect(unused)]
    Vec(Vec<Value>),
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

        builtin_type(&mut vars, TYPE_IDENT);
        builtin_type(&mut vars, I64_IDENT);
        builtin_type(&mut vars, STR_IDENT);
        builtin_type(&mut vars, VEC_IDENT);
        builtin_type(&mut vars, MAP_IDENT);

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
                if let Some(assign) = &let_stmt.assign {
                    self.eval_assign(assign)?;
                }

                Ok(Value::Nil)
            }
            Stmt::Assign(assign) => {
                self.eval_assign(assign)?;
                Ok(Value::Nil)
            }
            Stmt::Impl(imp) => {
                self.eval_impl(imp)?;
                Ok(Value::Nil)
            }
            Stmt::Expr(expr) => self.eval_expr(expr),
        }
    }

    fn eval_impl(&mut self, imp: &Assign) -> Result<(), String> {
        let value = self.eval_expr(&imp.expr)?;
        let type_name = value_type(&value);

        let Some(tables) = self.vars.get_mut(&imp.var) else {
            return Err(format!("undeclared variable {}", imp.var));
        };

        tables.insert(type_name, value);

        Ok(())
    }

    fn eval_assign(&mut self, assign: &Assign) -> Result<(), String> {
        let value = self.eval_expr(&assign.expr)?;
        let type_name = value_type(&value);

        let Some(tables) = self.vars.get_mut(&assign.var) else {
            return Err(format!("undeclared variable {}", assign.var));
        };

        let mut typed_table = HashMap::new();
        typed_table.insert(
            String::from(TYPED_VARIABLE_FIELD_TYPE),
            Value::Var(type_name.clone()),
        );

        tables.insert(String::from(TYPED_VARIABLE_IDENT), Value::Map(typed_table));

        Ok(())
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Int(n) => Ok(Value::I64(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Var(name) => Ok(Value::Var(name.clone())),
            Expr::MetaTabelAccess(expr, meta) => {
                let value = self.eval_expr(expr)?;

                let Value::Var(var) = value else {
                    return Err(format!(
                        "variable {value:?} is invalid for meta table fetch"
                    ));
                };

                let Some(table) = self.vars.get(&var) else {
                    return Err(format!("undeclared variable {var} in meta table fetch"));
                };

                match table.get(meta) {
                    Some(value) => Ok(value.clone()),
                    None => Err(format!("empty meta path for {var}")),
                }
            }
            Expr::MetaAccess(base, ident) => {
                let base_value = self.eval_expr(base)?;
                let value = self.lookup_member(&base_value, ident)?;
                Ok(value)
            }
            Expr::Block(stmts, expr) => {
                for stmt in stmts {
                    self.eval_stmt(stmt)?;
                }

                if let Some(expr) = expr {
                    self.eval_expr(expr)
                } else {
                    Ok(Value::Nil)
                }
            }
            Expr::Call(_base, _call) => Ok(Value::Nil),
            Expr::Eval(base, call) => {
                match base.as_ref() {
                    Expr::Var(var) => match &var[..] {
                        "println" => {
                            for arg in &call.args {
                                let v = self.eval_expr(arg)?;
                                print!("{:?} ", v);
                            }
                            print!("\n");
                        }
                        "assert_eq" => {
                            if let (Some(left), Some(right)) = (call.args.get(0), call.args.get(1))
                            {
                                let (left, right) = (self.eval_expr(left)?, self.eval_expr(right)?);
                                if left != right {
                                    return Err(format!(
                                        "`assert_qe` does not satisfied:\n  left: {left:?}\n right: {right:?}"
                                    ));
                                }
                            } else {
                                return Err(String::from("`assert_qe` expects 2 arguments"));
                            }
                        }
                        _ => {}
                    },
                    _ => {}
                }
                Ok(Value::Nil)
            }
        }
    }

    fn lookup_member(&self, value: &Value, member: &str) -> Result<Value, String> {
        match value {
            Value::Map(map) => match map.get(member) {
                Some(v) => Ok(v.clone()),
                None => Err(format!("empty meta path for {value:?}")),
            },
            Value::Var(name) => {
                let Some(tables) = self.vars.get(name) else {
                    return Err(format!("undeclared variable {name} in meta access"));
                };

                let mut candidates = Vec::new();
                for (table_type, table_value) in tables {
                    match table_value {
                        Value::Map(map) => {
                            if let Some(field) = map.get(member) {
                                candidates.push((table_type, field));
                            }
                        }
                        Value::Vec(_) => todo!(),
                        // skip other types
                        _ => (),
                    }
                }

                if candidates.len() < 1 {
                    Err(format!("no variable {member} found in {name}"))
                } else if candidates.len() > 1 {
                    Err(format!(
                        "ambiguous candidates {candidates:?} for variable {member} in {name}"
                    ))
                } else {
                    Ok(candidates[0].1.clone())
                }
            }
            Value::Vec(_) => Err(String::from(
                "index access on `Vec` in meta path is not implemented yet",
            )),
            Value::I64(_) => match member {
                "type" => Ok(Value::Var(I64_IDENT.into())),
                other => Err(format!("meta access not supported on {other:?}")),
            },
            other => Err(format!("meta access not supported on {other:?}")),
        }
    }
}

fn builtin_type(vars: &mut HashMap<String, HashMap<String, Value>>, ident: &'static str) {
    let mut builtin_type = HashMap::new();
    let mut typed_table = HashMap::new();
    typed_table.insert(
        String::from(TYPED_VARIABLE_FIELD_TYPE),
        Value::Var(TYPE_IDENT.into()),
    );
    builtin_type.insert(String::from(TYPED_VARIABLE_IDENT), Value::Map(typed_table));
    vars.insert(String::from(ident), builtin_type);
}

fn value_type(value: &Value) -> String {
    match value {
        Value::I64(_) => I64_IDENT.into(),
        Value::Str(_) => STR_IDENT.into(),
        Value::Vec(_) => VEC_IDENT.into(),
        Value::Map(_) => MAP_IDENT.into(),
        Value::Var(_) => TYPE_IDENT.into(),
        Value::Nil => todo!(),
    }
}
