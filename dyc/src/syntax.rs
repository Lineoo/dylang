use crate::ast::{Assign, Block, Call, Expr, Func, Let, Stmt, StmtIndex};
use crate::token::{Token, TokenIndex};

enum BlockParser {
    Init,
    Let,
    LetVar(String),
    LetVarExpr(String, Vec<TokenIndex>),
    ExprAssignExpr(String, Vec<TokenIndex>),
    ExprImplExpr(String, Vec<TokenIndex>),
    Expr(Vec<TokenIndex>),
    Fn,
    FnVar(String),
    FnVarArgs(String, Vec<TokenIndex>),
}

pub fn parse_block(tokens: Vec<TokenIndex>, errors: &mut Vec<String>) -> Block {
    let mut block = Block {
        stmts: Vec::new(),
        expr: None,
    };
    let mut parser = BlockParser::Init;

    for token in tokens {
        parser = parse_block_consume(&mut block, errors, parser, token)
    }

    match parser {
        BlockParser::Init => (),
        BlockParser::Expr(expr) => block.expr = Some(parse_expr(expr, errors)),
        _ => errors.push(String::from("unexpected end of block")),
    }

    block
}

fn parse_block_consume(
    block: &mut Block,
    errors: &mut Vec<String>,
    parser: BlockParser,
    token: TokenIndex,
) -> BlockParser {
    match (parser, token.token) {
        (BlockParser::Init, Token::Let) => BlockParser::Let,
        (BlockParser::Init, Token::Fn) => BlockParser::Fn,
        (BlockParser::Init, t) => BlockParser::Expr(vec![TokenIndex {
            token: t,
            line: token.line,
            column: token.column,
        }]),

        (BlockParser::Expr(expr), Token::Eq) => {
            let expr = parse_expr(expr, errors);
            if let Expr::Var(lval) = expr {
                BlockParser::ExprAssignExpr(lval, Vec::new())
            } else {
                errors.push("only support variable as left value".into());
                BlockParser::Init
            }
        }
        (BlockParser::Expr(expr), Token::Impl) => {
            let expr = parse_expr(expr, errors);
            if let Expr::Var(lval) = expr {
                BlockParser::ExprImplExpr(lval, Vec::new())
            } else {
                errors.push("only support variable as impl value".into());
                BlockParser::Init
            }
        }
        (BlockParser::Expr(expr), Token::Semicolon) => {
            let expr = parse_expr(expr, errors);
            block.stmts.push(StmtIndex {
                stmt: Stmt::Expr(expr),
                line: token.line,
                column: token.column,
            });
            BlockParser::Init
        }
        (BlockParser::Expr(mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            BlockParser::Expr(expr)
        }

        (BlockParser::ExprAssignExpr(var, expr), Token::Semicolon) => {
            let expr = parse_expr(expr, errors);
            block.stmts.push(StmtIndex {
                stmt: Stmt::Assign(Assign { var, expr }),
                line: token.line,
                column: token.column,
            });
            BlockParser::Init
        }
        (BlockParser::ExprAssignExpr(name, mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            BlockParser::ExprAssignExpr(name, expr)
        }

        (BlockParser::ExprImplExpr(var, expr), Token::Semicolon) => {
            let expr = parse_expr(expr, errors);
            block.stmts.push(StmtIndex {
                stmt: Stmt::Impl(Assign { var, expr }),
                line: token.line,
                column: token.column,
            });
            BlockParser::Init
        }
        (BlockParser::ExprImplExpr(name, mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            BlockParser::ExprImplExpr(name, expr)
        }

        (BlockParser::Let, Token::Ident(name)) => BlockParser::LetVar(name),

        (BlockParser::LetVar(name), Token::Eq) => BlockParser::LetVarExpr(name, Vec::new()),
        (BlockParser::LetVar(name), Token::Semicolon) => {
            block.stmts.push(StmtIndex {
                stmt: Stmt::Let(Let {
                    var: name,
                    assign: None,
                }),
                line: token.line,
                column: token.column,
            });
            BlockParser::Init
        }

        (BlockParser::LetVarExpr(name, expr), Token::Semicolon) => {
            block.stmts.push(StmtIndex {
                stmt: Stmt::Let(Let {
                    var: name.clone(),
                    assign: Some(Assign {
                        var: name,
                        expr: parse_expr(expr, errors),
                    }),
                }),
                line: token.line,
                column: token.column,
            });
            BlockParser::Init
        }
        (BlockParser::LetVarExpr(name, mut expr), t) => {
            expr.push(TokenIndex {
                token: t,
                line: token.line,
                column: token.column,
            });
            BlockParser::LetVarExpr(name, expr)
        }

        (BlockParser::Fn, Token::Ident(var)) => BlockParser::FnVar(var),
        (BlockParser::FnVar(var), Token::Paren(args)) => BlockParser::FnVarArgs(var, args),
        (BlockParser::FnVarArgs(var, args_tokens), Token::Curly(block_tokens)) => {
            let mut args = Vec::new();
            for arg in parse_list(args_tokens, errors) {
                args.push(parse_expr(arg, errors));
            }
            let fn_block = parse_block(block_tokens, errors);
            block.stmts.push(StmtIndex {
                stmt: Stmt::Func(Func {
                    var,
                    args,
                    block: fn_block,
                }),
                line: token.line,
                column: token.column,
            });
            BlockParser::Init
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
            (ExprParser::Init, Token::Curly(curly)) => {
                let block = parse_block(curly, errors);
                ExprParser::Left(Expr::Block(Box::new(block)))
            }
            (ExprParser::Init, t) => {
                errors.push(format!(
                    "unexpected token {t:?} at {}:{}",
                    token.line, token.column
                ));
                ExprParser::Init
            }

            (ExprParser::Left(expr), Token::ColonColon) => ExprParser::LeftColonColon(expr),
            (ExprParser::Left(expr), Token::Paren(tokens)) => {
                let mut args = Vec::new();
                for arg in parse_list(tokens, errors) {
                    args.push(parse_expr(arg, errors));
                }
                ExprParser::Left(Expr::Call(Box::new(expr), Call { args }))
            }
            (ExprParser::Left(expr), t) => {
                errors.push(format!(
                    "unexpected token {t:?} at expression {}:{}",
                    token.line, token.column
                ));
                ExprParser::Left(expr)
            }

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
            (ExprParser::LeftColonColon(expr), Token::Paren(tokens)) => {
                let mut args = Vec::new();
                for arg in parse_list(tokens, errors) {
                    args.push(parse_expr(arg, errors));
                }
                ExprParser::Left(Expr::Eval(Box::new(expr), Call { args }))
            }
            (ExprParser::LeftColonColon(expr), t) => {
                errors.push(format!(
                    "unexpected token {t:?} after `::` {}:{}",
                    token.line, token.column
                ));
                ExprParser::Left(expr)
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
            Expr::Nil
        }
    }
}
