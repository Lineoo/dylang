use crate::ast::{Assign, Expr, Impl, Let, Program, Stmt};
use crate::token::{Token, TokenIndex};

enum Parser {
    Init,
    Let,
    LetVar(String),
    LetEq(String),
    LetEqExpr(String, Expr),
    LetImpl(String, Option<Expr>),
    LetImplExpr(String, Option<Expr>, Expr),
    Var(String),
    Eq(String),
    EqExpr(String, Expr),
    Impl(String),
    ImplExpr(String, Expr),
}

pub fn parse(tokens: &[TokenIndex]) -> Result<Program, String> {
    let mut program = Program { stmts: Vec::new() };
    let mut errors: Vec<String> = Vec::new();
    let mut parser = Parser::Init;

    for token in tokens {
        parser = consume(&mut program, &mut errors, parser, &token)
    }

    if !matches!(parser, Parser::Init) {
        return Err(String::from("unexpected end of file"));
    }

    Ok(program)
}

fn consume(
    program: &mut Program,
    errors: &mut Vec<String>,
    parser: Parser,
    token: &TokenIndex,
) -> Parser {
    match (&token.token, parser) {
        (Token::Let, Parser::Init) => Parser::Let,
        (Token::Ident(name), Parser::Init) => Parser::Var(name.clone()),
        (Token::Ident(name), Parser::Let) => Parser::LetVar(name.clone()),
        (Token::Eq, Parser::LetVar(name)) => Parser::LetEq(name.clone()),
        (Token::Impl, Parser::LetVar(name)) => Parser::LetImpl(name.clone(), None),
        (Token::Semicolon, Parser::LetVar(name)) => {
            program.stmts.push(Stmt::Let(Let {
                var: name.clone(),
                let_assign: None,
                let_impl: None,
            }));
            Parser::Init
        }
        (Token::Int(n), Parser::LetEq(name)) => Parser::LetEqExpr(name.clone(), Expr::Int(*n)),
        (Token::Str(s), Parser::LetEq(name)) => {
            Parser::LetEqExpr(name.clone(), Expr::Str(s.clone()))
        }
        (Token::Impl, Parser::LetEqExpr(name, expr)) => {
            Parser::LetImpl(name.clone(), Some(expr.clone()))
        }
        (Token::Semicolon, Parser::LetEqExpr(name, expr)) => {
            program.stmts.push(Stmt::Let(Let {
                var: name.clone(),
                let_assign: Some(Assign {
                    var: name.clone(),
                    expr: expr.clone(),
                }),
                let_impl: None,
            }));
            Parser::Init
        }
        (Token::Int(n), Parser::LetImpl(name, assign)) => {
            Parser::LetImplExpr(name.clone(), assign.clone(), Expr::Int(*n))
        }
        (Token::Str(s), Parser::LetImpl(name, assign)) => {
            Parser::LetImplExpr(name.clone(), assign.clone(), Expr::Str(s.clone()))
        }
        (Token::Semicolon, Parser::LetImplExpr(name, assign, meta)) => {
            program.stmts.push(Stmt::Let(Let {
                var: name.clone(),
                let_assign: assign.clone().map(|e| Assign {
                    var: name.clone(),
                    expr: e,
                }),
                let_impl: Some(Impl {
                    var: name.clone(),
                    expr: meta.clone(),
                }),
            }));
            Parser::Init
        }
        (Token::Eq, Parser::Var(name)) => Parser::Eq(name.clone()),
        (Token::Impl, Parser::Var(name)) => Parser::Impl(name.clone()),
        (Token::Int(n), Parser::Eq(name)) => Parser::EqExpr(name.clone(), Expr::Int(*n)),
        (Token::Str(s), Parser::Eq(name)) => Parser::EqExpr(name.clone(), Expr::Str(s.clone())),
        (Token::Semicolon, Parser::EqExpr(name, expr)) => {
            program.stmts.push(Stmt::Assign(Assign {
                var: name.clone(),
                expr: expr.clone(),
            }));
            Parser::Init
        }
        (Token::Int(n), Parser::Impl(name)) => Parser::ImplExpr(name.clone(), Expr::Int(*n)),
        (Token::Str(s), Parser::Impl(name)) => Parser::ImplExpr(name.clone(), Expr::Str(s.clone())),
        (Token::Semicolon, Parser::ImplExpr(name, expr)) => {
            program.stmts.push(Stmt::Impl(Impl {
                var: name.clone(),
                expr: expr.clone(),
            }));
            Parser::Init
        }
        (_, p) => {
            errors.push(format!(
                "unexpected {} at {}:{}",
                describe(&token.token),
                token.line,
                token.column
            ));
            p
        }
    }
}

fn describe(token: &Token) -> String {
    match token {
        Token::Ident(name) => format!("identifier `{name}`"),
        Token::Int(n) => format!("integer `{n}`"),
        Token::Str(s) => format!("string `{s}`"),
        Token::Let => "keyword `let`".to_string(),
        Token::Impl => "keyword `impl`".to_string(),
        Token::Semicolon => "`;`".to_string(),
        Token::Eq => "`=`".to_string(),
    }
}
