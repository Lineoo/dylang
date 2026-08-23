use crate::ast::{Assign, Call, Expr, Let, Program, Stmt};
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
    EvalHead(String),
    Eval(String, Vec<Expr>),
    Call(String, Vec<Expr>),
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

    if errors.is_empty() {
        Ok(program)
    } else {
        Err(errors.join("\n"))
    }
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
                let_impl: Some(Assign {
                    var: name.clone(),
                    expr: meta.clone(),
                }),
            }));
            Parser::Init
        }
        (Token::Eq, Parser::Var(name)) => Parser::Eq(name),
        (Token::Impl, Parser::Var(name)) => Parser::Impl(name),
        (Token::ColonColon, Parser::Var(name)) => Parser::EvalHead(name),
        (Token::Paren(inner), Parser::Var(name)) => {
            let args = parse_args(inner, errors);
            Parser::Call(name, args)
        }
        (Token::Paren(inner), Parser::EvalHead(var)) => {
            let args = parse_args(inner, errors);
            Parser::Eval(var, args)
        }
        (Token::Semicolon, Parser::Call(var, args)) => {
            program.stmts.push(Stmt::Call(Call { var, args }));
            Parser::Init
        }
        (Token::Semicolon, Parser::Eval(var, args)) => {
            program.stmts.push(Stmt::Eval(Call { var, args }));
            Parser::Init
        }
        (Token::Int(n), Parser::Eq(name)) => Parser::EqExpr(name, Expr::Int(*n)),
        (Token::Str(s), Parser::Eq(name)) => Parser::EqExpr(name, Expr::Str(s.clone())),
        (Token::Semicolon, Parser::EqExpr(var, expr)) => {
            program.stmts.push(Stmt::Assign(Assign { var, expr }));
            Parser::Init
        }
        (Token::Int(n), Parser::Impl(name)) => Parser::ImplExpr(name, Expr::Int(*n)),
        (Token::Str(s), Parser::Impl(name)) => Parser::ImplExpr(name, Expr::Str(s.clone())),
        (Token::Semicolon, Parser::ImplExpr(var, expr)) => {
            program.stmts.push(Stmt::Impl(Assign { var, expr }));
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

fn parse_args(inner: &[TokenIndex], errors: &mut Vec<String>) -> Vec<Expr> {
    let mut args = Vec::new();
    let mut i = 0;
    let mut expect_value = true;
    while i < inner.len() {
        let token = &inner[i];
        if expect_value {
            match &token.token {
                Token::Ident(name) => args.push(Expr::Var(name.clone())),
                Token::Int(n) => args.push(Expr::Int(*n)),
                Token::Str(s) => args.push(Expr::Str(s.clone())),
                Token::Angle(sub) => {
                    let expr = parse_meta(sub, errors);
                    args.push(parse_explicit_access(expr, inner, &mut i, errors));
                }
                _ => errors.push(format!(
                    "unexpected {} in call arguments at {}:{}",
                    describe(&token.token),
                    token.line,
                    token.column
                )),
            }
            expect_value = false;
        } else {
            match &token.token {
                Token::Comma => expect_value = true,
                _ => errors.push(format!(
                    "expected `,` between call arguments at {}:{}",
                    token.line, token.column
                )),
            }
        }
        i += 1;
    }
    args
}

// `<X::Y>::Z` — explicit access: inside meta table Y, jump to member Z.
// `<X::Y>::Z::type` — jump to Z member's type meta table.
fn parse_explicit_access(
    expr: Expr,
    inner: &[TokenIndex],
    i: &mut usize,
    errors: &mut Vec<String>,
) -> Expr {
    let mut segments: Vec<String> = Vec::new();
    while *i + 1 < inner.len() && matches!(inner[*i + 1].token, Token::ColonColon) {
        *i += 2;
        if *i >= inner.len() {
            errors.push(String::from(
                "expected identifier after `::` in explicit meta access",
            ));
            break;
        }
        match &inner[*i].token {
            Token::Ident(name) => segments.push(name.clone()),
            other => errors.push(format!(
                "expected identifier after `::`, found {} at {}:{}",
                describe(other),
                inner[*i].line,
                inner[*i].column
            )),
        }
    }

    match segments.len() {
        0 => expr,
        1 => Expr::ExplicitAccess(Box::new(expr), segments[0].clone(), String::new()),
        2 => Expr::ExplicitAccess(Box::new(expr), segments[0].clone(), segments[1].clone()),
        n => {
            errors.push(format!(
                "too many `::` segments in explicit meta access ({n})"
            ));
            expr
        }
    }
}

// TODO current meta table fetch is not finalized yet
fn parse_meta(inner: &[TokenIndex], errors: &mut Vec<String>) -> Expr {
    let mut segs: Vec<String> = Vec::new();
    let mut expect_ident = true;
    for token in inner {
        if expect_ident {
            match &token.token {
                Token::Ident(name) => segs.push(name.clone()),
                _ => errors.push(format!(
                    "expected identifier in meta expression at {}:{}",
                    token.line, token.column
                )),
            }
            expect_ident = false;
        } else {
            match &token.token {
                Token::ColonColon => expect_ident = true,
                _ => errors.push(format!(
                    "expected `::` in meta expression at {}:{}",
                    token.line, token.column
                )),
            }
        }
    }

    if segs.len() < 2 {
        errors.push(String::from(
            "meta expression needs at least two `::`-separated names",
        ));
        return Expr::MetaAccess(String::new(), String::new());
    }

    let meta = segs.pop().unwrap();
    let var = segs.join("::");
    Expr::MetaAccess(var, meta)
}

fn describe(token: &Token) -> String {
    match token {
        Token::Ident(name) => format!("identifier `{name}`"),
        Token::Int(n) => format!("integer `{n}`"),
        Token::Str(s) => format!("string `{s}`"),
        Token::Let => "keyword `let`".to_string(),
        Token::Impl => "keyword `impl`".to_string(),
        Token::Semicolon => "`;`".to_string(),
        Token::Comma => "`,`".to_string(),
        Token::ColonColon => "`::`".to_string(),
        Token::Colon => "`:`".to_string(),
        Token::Paren(_) => "`(...)`".to_string(),
        Token::Angle(_) => "`<...>`".to_string(),
        Token::Eq => "`=`".to_string(),
    }
}
