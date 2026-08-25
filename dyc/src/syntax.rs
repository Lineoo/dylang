use crate::ast::{Assign, Call, Expr, Let, Program, Stmt};
use crate::token::{Token, TokenIndex};

enum Parser {
    Init,
    Let,
    LetVar(String),
    LetVarExpr(String, Vec<TokenIndex>),
    ExprAssignExpr(String, Vec<TokenIndex>),
    ExprImplExpr(String, Vec<TokenIndex>),
    Expr(Vec<TokenIndex>),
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
    match (parser, token.token) {
        (Parser::Init, Token::Let) => Parser::Let,
        (Parser::Init, Token::Ident(name)) => Parser::Expr(vec![TokenIndex {
            token: Token::Ident(name),
            line: token.line,
            column: token.column,
        }]),

        (Parser::Expr(expr), Token::Eq) => {
            let expr = parse_expr(expr, errors);
            if let Expr::Var(lval) = expr {
                Parser::ExprAssignExpr(lval, Vec::new())
            } else {
                errors.push("only support variable as left value".into());
                Parser::Init
            }
        }
        (Parser::Expr(expr), Token::Impl) => {
            let expr = parse_expr(expr, errors);
            if let Expr::Var(lval) = expr {
                Parser::ExprImplExpr(lval, Vec::new())
            } else {
                errors.push("only support variable as impl value".into());
                Parser::Init
            }
        }
        (Parser::Expr(expr), Token::Semicolon) => {
            let expr = parse_expr(expr, errors);
            program.stmts.push(Stmt::Expr(expr));
            Parser::Init
        }
        (Parser::Expr(mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            Parser::Expr(expr)
        }

        (Parser::LetVarExpr(name, expr), Token::Semicolon) => {
            program.stmts.push(Stmt::Let(Let {
                var: name.clone(),
                assign: Some(Assign {
                    var: name,
                    expr: parse_expr(expr, errors),
                }),
            }));
            Parser::Init
        }
        (Parser::LetVarExpr(name, mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            Parser::LetVarExpr(name, expr)
        }

        (Parser::LetVar(name), Token::Eq) => Parser::LetVarExpr(name, Vec::new()),
        (Parser::LetVar(name), Token::Semicolon) => {
            program.stmts.push(Stmt::Let(Let {
                var: name,
                assign: None,
            }));
            Parser::Init
        }

        (Parser::Let, Token::Ident(name)) => Parser::LetVar(name),

        (Parser::ExprAssignExpr(var, expr), Token::Semicolon) => {
            let expr = parse_expr(expr, errors);
            program.stmts.push(Stmt::Assign(Assign { var, expr }));
            Parser::Init
        }
        (Parser::ExprAssignExpr(name, mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            Parser::ExprAssignExpr(name, expr)
        }

        (Parser::ExprImplExpr(var, expr), Token::Semicolon) => {
            let expr = parse_expr(expr, errors);
            program.stmts.push(Stmt::Impl(Assign { var, expr }));
            Parser::Init
        }
        (Parser::ExprImplExpr(name, mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            Parser::ExprImplExpr(name, expr)
        }

        (p, t) => {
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
        parser = match (parser, &token.token) {
            (ListParser::Init(arg), Token::Comma) => {
                args.push(arg);
                ListParser::Separate
            }
            (ListParser::Separate, Token::Comma) => {
                args.push(Vec::new());
                ListParser::Separate
            }
            (ListParser::Init(mut arg), _) => {
                arg.push(token);
                ListParser::Init(arg)
            }
            (ListParser::Separate, _) => {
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
        parser = match (parser, token.token) {
            (ExprParser::Init, Token::Ident(name)) => ExprParser::Left(Expr::Var(name)),
            (ExprParser::Init, Token::Int(n)) => ExprParser::Left(Expr::Int(n)),
            (ExprParser::Init, Token::Str(s)) => ExprParser::Left(Expr::Str(s)),
            (ExprParser::Init, Token::Angle(_)) => {
                errors.push(format!(
                    "unexpected meta table access at expression start {}:{}",
                    token.line, token.column
                ));
                ExprParser::Init
            }
            (ExprParser::Init, t) => {
                errors.push(format!(
                    "unexpected token {t:?} at {}:{}",
                    token.line, token.column
                ));
                ExprParser::Init
            }

            (ExprParser::Left(expr), Token::ColonColon) => ExprParser::LeftColonColon(expr),
            (ExprParser::LeftColonColon(expr), Token::Ident(ident)) => {
                ExprParser::Left(Expr::MetaAccess(Box::new(expr), ident))
            }
            (ExprParser::LeftColonColon(expr), Token::Angle(tokens)) => {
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
            (ExprParser::Left(expr), Token::Paren(tokens)) => {
                let mut args = Vec::new();
                for arg in parse_list(tokens, errors) {
                    args.push(parse_expr(arg, errors));
                }
                ExprParser::Left(Expr::Call(Box::new(expr), Call { args }))
            }
            (ExprParser::LeftColonColon(expr), Token::Paren(tokens)) => {
                let mut args = Vec::new();
                for arg in parse_list(tokens, errors) {
                    args.push(parse_expr(arg, errors));
                }
                ExprParser::Left(Expr::Eval(Box::new(expr), Call { args }))
            }

            (p, t) => {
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
