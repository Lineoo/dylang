use crate::ast::{Assign, Call, Expr, Let, Program, Stmt};
use crate::token::{Token, TokenIndex};

enum Parser {
    Init,
    Let,
    LetVar(String),
    LetVarAssign(String, Vec<TokenIndex>),
    Var(String),
    Eq(String),
    EqExpr(String, Expr),
    Impl(String),
    ImplExpr(String, Expr),
    EvalHead(String),
    Eval(String, Vec<Expr>),
    Call(String, Vec<Expr>),
}

pub fn parse(tokens: Vec<TokenIndex>, errors: &mut Vec<String>) -> Program {
    let mut program = Program { stmts: Vec::new() };
    let mut parser = Parser::Init;

    for token in tokens {
        parser = consume(&mut program, errors, parser, token)
    }

    if !matches!(parser, Parser::Init) {
        errors.push(String::from("unexpected end of file"));
    }

    program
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
        (Token::Eq, Parser::LetVar(name)) => Parser::LetVarAssign(name, Vec::new()),
        (Token::Semicolon, Parser::LetVar(name)) => {
            program.stmts.push(Stmt::Let(Let {
                var: name,
                assign: None,
            }));
            Parser::Init
        }
        (Token::Semicolon, Parser::LetVarAssign(name, expr)) => {
            program.stmts.push(Stmt::Let(Let {
                var: name.clone(),
                assign: Some(Assign {
                    var: name,
                    expr: parse_expr(expr, errors),
                }),
            }));
            Parser::Init
        }
        (t, Parser::LetVarAssign(name, mut expr)) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            Parser::LetVarAssign(name, expr)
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
                t.describe(),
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
    LeftColonColon(Expr),
}

fn parse_expr(tokens: Vec<TokenIndex>, errors: &mut Vec<String>) -> Expr {
    let mut parser = ExprParser::Init;
    for token in tokens {
        parser = match (token.token, parser) {
            (Token::Ident(name), ExprParser::Init) => ExprParser::Left(Expr::Var(name)),
            (Token::Int(n), ExprParser::Init) => ExprParser::Left(Expr::Int(n)),
            (Token::Str(s), ExprParser::Init) => ExprParser::Left(Expr::Str(s)),
            (Token::Angle(_), ExprParser::Init) => {
                errors.push(format!(
                    "unexpected meta table access at expression start {}:{}",
                    token.line, token.column
                ));
                ExprParser::Init
            }
            (t, ExprParser::Init) => {
                errors.push(format!(
                    "unexpected token {t:?} at {}:{}",
                    token.line, token.column
                ));
                ExprParser::Init
            }

            (Token::ColonColon, ExprParser::Left(expr)) => ExprParser::LeftColonColon(expr),
            (Token::Ident(ident), ExprParser::LeftColonColon(expr)) => {
                ExprParser::Left(Expr::MetaAccess(Box::new(expr), ident))
            }
            (Token::Angle(tokens), ExprParser::LeftColonColon(expr)) => {
                let mut iter = tokens.into_iter();
                if let Some(token) = iter.next()
                    && let Token::Ident(ident) = token.token
                {
                    if iter.next().is_some() {
                        errors.push(format!("unexpect token after ident"));
                    }

                    ExprParser::Left(Expr::MetaTabelAccess(Box::new(expr), ident))
                } else {
                    errors.push(format!("expect ident"));
                    ExprParser::Left(expr)
                }
            }

            (t, p) => {
                errors.push(format!(
                    "unexpected {} at {}:{}",
                    t.describe(),
                    token.line,
                    token.column
                ));
                p
            }
        }
    }

    match parser {
        ExprParser::Left(expr) => expr,
        ExprParser::LeftColonColon(expr) => {
            errors.push(String::from("unexpected expr truncate"));
            expr
        }
        ExprParser::Init => {
            errors.push(String::from("expect expr"));
            // FIXME nil
            Expr::Var("nil".into())
        }
    }
}
