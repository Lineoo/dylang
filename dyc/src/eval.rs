use std::collections::HashMap;

use crate::ast::{Assign, Block, Expr, Stmt};

const TYPE_IDENT: &str = "type";
const I64_IDENT: &str = "i64";
const STR_IDENT: &str = "str";
const MAP_IDENT: &str = "map";
const VEC_IDENT: &str = "vec";
const BLOCK_IDENT: &str = "block";

const TYPED_VARIABLE_IDENT: &str = "TypedVariable";
const TYPED_VARIABLE_FIELD_TYPE: &str = "type";

const CONSTANT_VARIABLE_IDENT: &str = "ConstantVariable";
const CONSTANT_VARIABLE_FIELD_VALUE: &str = "value";

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    I64(i64),
    Str(String),
    #[expect(unused)]
    Vec(Vec<Value>),
    Map(HashMap<String, Value>),
    Var(String),
    Anonymous(HashMap<String, Value>),
    Block(Block),
    Dyn(Expr),
    Nil,
}

#[derive(Debug, Clone)]
pub struct Evaluator<'a> {
    pub base: Option<&'a Evaluator<'a>>,
    pub vars: HashMap<String, HashMap<String, Value>>,
}

impl Evaluator<'_> {
    pub fn new() -> Self {
        let mut vars = HashMap::new();

        builtin_type(&mut vars, TYPE_IDENT);
        builtin_type(&mut vars, I64_IDENT);
        builtin_type(&mut vars, STR_IDENT);
        builtin_type(&mut vars, VEC_IDENT);
        builtin_type(&mut vars, MAP_IDENT);

        Evaluator { base: None, vars }
    }

    pub fn eval(&mut self, program: &Block) -> Result<Value, String> {
        let mut result = Value::Nil;
        for stmt in &program.stmts {
            result = self
                .eval_stmt(&stmt.stmt)
                .map_err(|e| format!("{e} at {}:{}", stmt.line, stmt.column))?;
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
            Stmt::Func(func) => Ok(Value::Nil),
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

        let Some((key, mut tables)) = self.vars.remove_entry(&assign.var) else {
            return Err(format!("undeclared variable {}", assign.var));
        };

        match value {
            Value::I64(n) => {
                let mut typed_variable = HashMap::new();
                typed_variable.insert(
                    TYPED_VARIABLE_FIELD_TYPE.into(),
                    Value::Var(I64_IDENT.into()),
                );
                tables.insert(TYPED_VARIABLE_IDENT.into(), Value::Map(typed_variable));
                let mut constant_variable = HashMap::new();
                constant_variable.insert(CONSTANT_VARIABLE_FIELD_VALUE.into(), Value::I64(n));
                tables.insert(
                    CONSTANT_VARIABLE_IDENT.into(),
                    Value::Map(constant_variable),
                );
            }
            Value::Str(_) => return Err(format!("not implemented {}", assign.var)),
            Value::Vec(values) => return Err(format!("not implemented {}", assign.var)),
            Value::Map(hash_map) => return Err(format!("not implemented {}", assign.var)),
            Value::Var(var) => {
                let Some(from_tables) = self.vars.get(&var) else {
                    return Err(format!("undeclared variable {}", assign.var));
                };
                for (k, v) in from_tables {
                    tables.insert(k.clone(), v.clone());
                }
            }
            Value::Anonymous(from_tables) => {
                for (k, v) in from_tables {
                    tables.insert(k.clone(), v.clone());
                }
            }
            Value::Block(block) => return Err(format!("not implemented {}", assign.var)),
            Value::Dyn(expr) => return Err(format!("not implemented {}", assign.var)),
            Value::Nil => return Err(format!("not implemented {}", assign.var)),
        }

        self.vars.insert(key, tables);

        Ok(())
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Nil => Ok(Value::Nil),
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
            Expr::Block(block) => {
                for stmt in &block.stmts {
                    self.eval_stmt(&stmt.stmt)?;
                }

                if let Some(expr) = &block.expr {
                    self.eval_expr(expr)
                } else {
                    Ok(Value::Nil)
                }
            }
            Expr::Call(base, call) => match base.as_ref() {
                Expr::Var(var) => match &var[..] {
                    "call" => match call.args.get(0) {
                        Some(name) => match self.eval_expr(name)? {
                            Value::Str(name) => match &name[..] {
                                "add" => {
                                    if let Some(left) = call.args.get(1)
                                        && let Some(right) = call.args.get(2)
                                    {
                                        let left = self.eval_expr(left)?;
                                        let right = self.eval_expr(right)?;

                                        if let Value::I64(left) = left
                                            && let Value::I64(right) = right
                                        {
                                            return Ok(Value::I64(left + right));
                                        }
                                    }
                                    Ok(Value::Nil)
                                }
                                _ => Err(String::from("`call` expects string arguments")),
                            },
                            _ => return Err(String::from("`call` expect 0 str")),
                        },
                        None => Err(String::from("`call` expects string arguments")),
                    },
                    "dyn" => match call.args.get(0) {
                        Some(expr) => Ok(Value::Dyn(expr.clone())),
                        None => Err(String::from("`dyn` expects 1 argument")),
                    },
                    f => Err(format!("no such function `{f}`")),
                },
                _ => Err(String::from("expect function variable")),
            },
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
                        "call" => {}
                        _ => {}
                    },
                    _ => {}
                }
                Ok(Value::Nil)
            }
        }
    }

    fn lookup_member(&self, value: &Value, member: &str) -> Result<Value, String> {
        let tables = self.value_tables(value)?;

        let mut candidates = Vec::new();
        for (table_type, table_value) in tables {
            match table_value {
                Value::Map(map) => {
                    if let Some(field) = map.get(member) {
                        candidates.push((table_type, field.clone()));
                    }
                }
                Value::Vec(_) => todo!(),
                // skip other types
                _ => (),
            }
        }

        if candidates.len() < 1 {
            Err(format!("no variable {member} found in {value:?}"))
        } else if candidates.len() > 1 {
            Err(format!(
                "ambiguous candidates {candidates:?} for variable {member} in {value:?}"
            ))
        } else {
            Ok(candidates[0].1.clone())
        }
    }

    fn value_tables(&self, value: &Value) -> Result<HashMap<String, Value>, String> {
        match value {
            Value::I64(n) => {
                let mut tables = HashMap::new();

                let mut typed_table = HashMap::new();
                typed_table.insert(
                    String::from(TYPED_VARIABLE_FIELD_TYPE),
                    Value::Var(TYPE_IDENT.into()),
                );
                tables.insert(String::from(TYPED_VARIABLE_IDENT), Value::Map(typed_table));

                let mut constant_table = HashMap::new();
                constant_table.insert(String::from(CONSTANT_VARIABLE_FIELD_VALUE), Value::I64(*n));
                tables.insert(
                    String::from(CONSTANT_VARIABLE_IDENT),
                    Value::Map(constant_table),
                );

                Ok(tables)
            }
            Value::Str(_) => todo!(),
            Value::Vec(_) => todo!(),
            Value::Map(_) => todo!(),
            Value::Var(name) => {
                let Some(tables) = self.vars.get(name) else {
                    return Err(format!("undeclared variable {name} in meta access"));
                };

                Ok(tables.clone())
            }
            Value::Block(_) => todo!(),
            Value::Anonymous(_) => todo!(),
            Value::Dyn(expr) => todo!(),
            Value::Nil => todo!(),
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

fn builtin_type_c(ident: &'static str) -> HashMap<String, Value> {
    let mut builtin_type = HashMap::new();
    let mut typed_table = HashMap::new();
    typed_table.insert(
        String::from(TYPED_VARIABLE_FIELD_TYPE),
        Value::Var(TYPE_IDENT.into()),
    );
    builtin_type.insert(String::from(TYPED_VARIABLE_IDENT), Value::Map(typed_table));
    builtin_type
}

fn value_type(value: &Value) -> String {
    match value {
        Value::I64(_) => I64_IDENT.into(),
        Value::Str(_) => STR_IDENT.into(),
        Value::Vec(_) => VEC_IDENT.into(),
        Value::Map(_) => MAP_IDENT.into(),
        Value::Var(_) => TYPE_IDENT.into(),
        Value::Block(_) => BLOCK_IDENT.into(),
        Value::Anonymous(_) => todo!(),
        Value::Dyn(expr) => todo!(),
        Value::Nil => todo!(),
    }
}
