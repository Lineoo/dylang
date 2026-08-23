use crate::ast::{Expr, Program, Stmt};
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Program, String> {
        let mut stmts = Vec::new();
        while !self.at_eof() {
            stmts.push(self.parse_stmt()?);
        }
        Ok(Program { stmts })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        if self.eat_ident("let") {
            let name = self.expect_ident("expected variable name after `let`")?;
            self.expect_symbol('=', "expected `=` in `let`")?;
            let value = self.parse_expr()?;
            self.expect_symbol(';', "expected `;` after `let` statement")?;
            Ok(Stmt::Let { name, value })
        } else {
            let expr = self.parse_expr()?;
            self.expect_symbol(';', "expected `;` after expression")?;
            Ok(Stmt::Expr(expr))
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.eat_symbol('(') {
                let mut args = Vec::new();
                if !self.eat_symbol(')') {
                    loop {
                        args.push(self.parse_expr()?);
                        if self.eat_symbol(',') {
                            continue;
                        }
                        self.expect_symbol(')', "expected `)` after call arguments")?;
                        break;
                    }
                }
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args,
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match &self.peek().kind {
            TokenKind::Int(n) => {
                let n = *n;
                self.bump();
                Ok(Expr::Int(n))
            }
            TokenKind::Str(s) => {
                let s = s.clone();
                self.bump();
                Ok(Expr::Str(s))
            }
            TokenKind::Ident(name) => {
                let name = name.clone();
                self.bump();
                Ok(Expr::Var(name))
            }
            other => Err(format!(
                "expected expression, found {} at {}:{}",
                other.describe(),
                self.peek().line,
                self.peek().col
            )),
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn at_eof(&self) -> bool {
        self.peek().kind == TokenKind::Eof
    }

    fn bump(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if !self.at_eof() {
            self.pos += 1;
        }
        token
    }

    fn eat_ident(&mut self, name: &str) -> bool {
        if let TokenKind::Ident(id) = &self.peek().kind
            && id == name
        {
            self.bump();
            return true;
        }
        false
    }

    fn eat_symbol(&mut self, c: char) -> bool {
        if self.peek().kind == TokenKind::Symbol(c) {
            self.bump();
            return true;
        }
        false
    }

    fn expect_ident(&mut self, msg: &str) -> Result<String, String> {
        match &self.peek().kind {
            TokenKind::Ident(id) => {
                let id = id.clone();
                self.bump();
                Ok(id)
            }
            other => Err(self.error(other.describe(), msg)),
        }
    }

    fn expect_symbol(&mut self, c: char, msg: &str) -> Result<(), String> {
        if self.eat_symbol(c) {
            Ok(())
        } else {
            Err(self.error(self.peek().kind.describe(), msg))
        }
    }

    fn error(&self, found: String, msg: &str) -> String {
        format!("{msg}, found {found} at {}:{}", self.peek().line, self.peek().col)
    }
}
