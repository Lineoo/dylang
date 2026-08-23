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

pub fn parse(tokens: Vec<TokenIndex>) -> Result<Program, String> {
    let mut program = Program { stmts: Vec::new() };
    let mut errors: Vec<String> = Vec::new();
    let mut parser = Parser::Init;

    for token in tokens {
        parser = consume(&mut program, &mut errors, parser, token)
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
    token: TokenIndex,
) -> Parser {
    match (token.token, parser) {
        (Token::Let, Parser::Init) => Parser::Let,
        (Token::Ident(name), Parser::Init) => Parser::Var(name),
        (Token::Ident(name), Parser::Let) => Parser::LetVar(name),
        (Token::Eq, Parser::LetVar(name)) => Parser::LetEq(name),
        (Token::Impl, Parser::LetVar(name)) => Parser::LetImpl(name, None),
        (Token::Semicolon, Parser::LetVar(name)) => {
            program.stmts.push(Stmt::Let(Let {
                var: name,
                let_assign: None,
                let_impl: None,
            }));
            Parser::Init
        }
        (Token::Int(n), Parser::LetEq(name)) => Parser::LetEqExpr(name, Expr::Int(n)),
        (Token::Str(s), Parser::LetEq(name)) => Parser::LetEqExpr(name, Expr::Str(s)),
        (Token::Impl, Parser::LetEqExpr(name, expr)) => Parser::LetImpl(name, Some(expr)),
        (Token::Semicolon, Parser::LetEqExpr(var, expr)) => {
            program.stmts.push(Stmt::Let(Let {
                var: var.clone(),
                let_assign: Some(Assign { var, expr }),
                let_impl: None,
            }));
            Parser::Init
        }
        (Token::Int(n), Parser::LetImpl(name, assign)) => {
            Parser::LetImplExpr(name, assign, Expr::Int(n))
        }
        (Token::Str(s), Parser::LetImpl(name, assign)) => {
            Parser::LetImplExpr(name, assign, Expr::Str(s))
        }
        // TODO wrong here
        (Token::Semicolon, Parser::LetImplExpr(var, assign, expr)) => {
            program.stmts.push(Stmt::Let(Let {
                let_assign: assign.map(|e| Assign {
                    var: var.clone(),
                    expr: e,
                }),
                let_impl: Some(Assign {
                    var: var.clone(),
                    expr,
                }),
                var,
            }));
            Parser::Init
        }
        (Token::Eq, Parser::Var(name)) => Parser::Eq(name),
        (Token::Impl, Parser::Var(name)) => Parser::Impl(name),
        (Token::ColonColon, Parser::Var(name)) => Parser::EvalHead(name),
        (Token::Paren(tokens), Parser::Var(name)) => {
            let mut args = Vec::new();
            for arg in parse_list(tokens, errors) {
                args.push(parse_expr(arg, errors));
            }
            Parser::Call(name, args)
        }
        (Token::Paren(tokens), Parser::EvalHead(var)) => {
            let mut args = Vec::new();
            for arg in parse_list(tokens, errors) {
                args.push(parse_expr(arg, errors));
            }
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
        (Token::Int(n), Parser::Eq(name)) => Parser::EqExpr(name, Expr::Int(n)),
        (Token::Str(s), Parser::Eq(name)) => Parser::EqExpr(name, Expr::Str(s.clone())),
        (Token::Semicolon, Parser::EqExpr(var, expr)) => {
            program.stmts.push(Stmt::Assign(Assign { var, expr }));
            Parser::Init
        }
        (Token::Int(n), Parser::Impl(name)) => Parser::ImplExpr(name, Expr::Int(n)),
        (Token::Str(s), Parser::Impl(name)) => Parser::ImplExpr(name, Expr::Str(s.clone())),
        (Token::Semicolon, Parser::ImplExpr(var, expr)) => {
            program.stmts.push(Stmt::Impl(Assign { var, expr }));
            Parser::Init
        }
        (t, p) => {
            errors.push(format!(
                "unexpected {} at {}:{}",
                describe(&t),
                token.line,
                token.column
            ));
            p
        }
    }
}

enum ListParser {
    Init(Vec<TokenIndex>),
    Separate,
}

fn parse_list(tokens: Vec<TokenIndex>, _errors: &mut Vec<String>) -> Vec<Vec<TokenIndex>> {
    let mut args = Vec::new();
    let mut parser = ListParser::Init(Vec::new());
    for token in tokens {
        parser = match (&token.token, parser) {
            (Token::Comma, ListParser::Init(arg)) => {
                args.push(arg);
                ListParser::Separate
            }
            (Token::Comma, ListParser::Separate) => {
                args.push(Vec::new());
                ListParser::Separate
            }
            (_, ListParser::Init(mut arg)) => {
                arg.push(token);
                ListParser::Init(arg)
            }
            (_, ListParser::Separate) => {
                let arg = vec![token];
                ListParser::Init(arg)
            }
        }
    }

    if let ListParser::Init(arg) = parser {
        args.push(arg);
    }

    args
}

enum ExprParser {
    Init,
    Left(Expr),
    Meta(Expr),
}

fn parse_expr(tokens: Vec<TokenIndex>, errors: &mut Vec<String>) -> Expr {
    let mut parser = ExprParser::Init;
    for token in tokens {
        parser = match (token.token, parser) {
            (Token::Ident(name), ExprParser::Init) => ExprParser::Left(Expr::Var(name)),
            (Token::Int(n), ExprParser::Init) => ExprParser::Left(Expr::Int(n)),
            (Token::Str(s), ExprParser::Init) => ExprParser::Left(Expr::Str(s)),
            (Token::Angle(sub), ExprParser::Init) => {
                let mut iter = sub.into_iter();
                if let Some(token) = iter.next()
                    && let Token::Ident(var) = token.token
                {
                    if let Some(token) = iter.next()
                        && let Token::ColonColon = token.token
                    {
                        if let Some(token) = iter.next()
                            && let Token::Ident(meta) = token.token
                        {
                            ExprParser::Left(Expr::MetaTabelAccess(var, meta))
                        } else {
                            errors.push(format!(
                                "expect meta ident of {var} in {}:{}",
                                token.line, token.column
                            ));
                            ExprParser::Init
                        }
                    } else {
                        errors.push(format!(
                            "expect :: after {var} in {}:{}",
                            token.line, token.column
                        ));
                        ExprParser::Init
                    }
                } else {
                    errors.push(format!("expect ident in {}:{}", token.line, token.column));
                    ExprParser::Init
                }
            }
            (t, ExprParser::Init) => {
                errors.push(format!(
                    "unexpected token {t:?} at {}:{}",
                    token.line, token.column
                ));
                ExprParser::Init
            }

            (Token::ColonColon, ExprParser::Left(expr)) => ExprParser::Meta(expr),

            (Token::Ident(ident), ExprParser::Meta(expr)) => match expr {
                Expr::MetaTabelAccess(var, meta) => {
                    ExprParser::Left(Expr::ExplicitAccess(Box::new(Expr::Var(var)), meta, ident))
                }
                _ => ExprParser::Left(Expr::ImplicitAccess(Box::new(expr), ident)),
            },

            (t, p) => {
                errors.push(format!(
                    "unexpected {} at {}:{}",
                    describe(&t),
                    token.line,
                    token.column
                ));
                p
            }
        }
    }

    match parser {
        ExprParser::Left(expr) => expr,
        _ => {
            errors.push(String::from("unexpected expr truncate"));
            // FIXME nil
            Expr::Var("nil".into())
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
        Token::Comma => "`,`".to_string(),
        Token::ColonColon => "`::`".to_string(),
        Token::Colon => "`:`".to_string(),
        Token::Paren(_) => "`(...)`".to_string(),
        Token::Angle(_) => "`<...>`".to_string(),
        Token::Eq => "`=`".to_string(),
    }
}
