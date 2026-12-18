use crate::ast::*;
use crate::builtins::NAMESPACES;
use crate::lexer::{Tok, Token};

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

pub fn parse(toks: Vec<Token>) -> Result<Vec<Stmt>, String> {
    let mut p = Parser { toks, pos: 0 };
    let mut out = Vec::new();
    while !p.check(&Tok::Eof) {
        if let Some(s) = p.stmt(true)? {
            out.push(s);
        }
    }
    Ok(out)
}

fn op_for(level: usize, t: &Tok) -> Option<Op> {
    match (level, t) {
        (0, Tok::Or) => Some(Op::Or),
        (1, Tok::And) => Some(Op::And),
        (2, Tok::Eq) => Some(Op::Eq),
        (2, Tok::Ne) => Some(Op::Ne),
        (3, Tok::Lt) => Some(Op::Lt),
        (3, Tok::Le) => Some(Op::Le),
        (3, Tok::Gt) => Some(Op::Gt),
        (3, Tok::Ge) => Some(Op::Ge),
        (4, Tok::Plus) => Some(Op::Add),
        (4, Tok::Minus) => Some(Op::Sub),
        (5, Tok::Star) => Some(Op::Mul),
        (5, Tok::Slash) => Some(Op::Div),
        (5, Tok::Percent) => Some(Op::Mod),
        _ => None,
    }
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn peek2(&self) -> &Tok {
        let i = (self.pos + 1).min(self.toks.len() - 1);
        &self.toks[i].tok
    }

    fn line(&self) -> usize {
        self.toks[self.pos].line
    }

    fn same_line(&self) -> bool {
        self.pos > 0 && self.toks[self.pos - 1].line == self.toks[self.pos].line
    }

    fn advance(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn check(&self, t: &Tok) -> bool {
        self.peek() == t
    }

    fn eat(&mut self, t: &Tok) -> bool {
        if self.check(t) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("linha {}: {}", self.line(), msg))
    }

    fn expect(&mut self, t: &Tok, what: &str) -> Result<(), String> {
        if self.eat(t) {
            Ok(())
        } else {
            let found = format!("{:?}", self.peek());
            self.err(&format!("esperava {}, achei {}", what, found))
        }
    }

    fn ident(&mut self, what: &str) -> Result<String, String> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.advance();
                Ok(s)
            }
            other => self.err(&format!("esperava {}, achei {:?}", what, other)),
        }
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(&Tok::LBrace, "'{'")?;
        let mut v = Vec::new();
        while !self.check(&Tok::RBrace) {
            if self.check(&Tok::Eof) {
                return self.err("bloco sem fechar, faltou '}'");
            }
            if let Some(s) = self.stmt(false)? {
                v.push(s);
            }
        }
        self.expect(&Tok::RBrace, "'}'")?;
        Ok(v)
    }

    fn if_stmt(&mut self) -> Result<Stmt, String> {
        self.advance();
        let cond = self.expr()?;
        let then = self.block()?;
        let mut els = None;
        if self.eat(&Tok::Else) {
            if self.check(&Tok::If) {
                els = Some(vec![self.if_stmt()?]);
            } else {
                els = Some(self.block()?);
            }
        }
        Ok(Stmt::If(cond, then, els))
    }

    fn stmt(&mut self, top: bool) -> Result<Option<Stmt>, String> {
        match self.peek().clone() {
            Tok::Semi => {
                self.advance();
                Ok(None)
            }
            Tok::Let => {
                self.advance();
                let name = self.ident("nome da variável")?;
                self.expect(&Tok::Assign, "'='")?;
                let e = self.expr()?;
                Ok(Some(Stmt::Let(name, e)))
            }
            Tok::Fn => {
                if !top {
                    return self.err("'fn' só pode ser declarada no nível principal do arquivo");
                }
                self.advance();
                let name = self.ident("nome da função")?;
                self.expect(&Tok::LParen, "'('")?;
                let mut params = Vec::new();
                if !self.check(&Tok::RParen) {
                    loop {
                        params.push(self.ident("nome do parâmetro")?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                }
                self.expect(&Tok::RParen, "')'")?;
                let body = self.block()?;
                Ok(Some(Stmt::Fn(name, params, body)))
            }
            Tok::If => Ok(Some(self.if_stmt()?)),
            Tok::While => {
                self.advance();
                let c = self.expr()?;
                let b = self.block()?;
                Ok(Some(Stmt::While(c, b)))
            }
            Tok::For => {
                self.advance();
                let v = self.ident("variável do laço")?;
                self.expect(&Tok::In, "'in'")?;
                let it = self.expr()?;
                let b = self.block()?;
                Ok(Some(Stmt::For(v, it, b)))
            }
            Tok::Return => {
                self.advance();
                if matches!(self.peek(), Tok::Semi | Tok::RBrace | Tok::Eof) {
                    Ok(Some(Stmt::Return(None)))
                } else {
                    let e = self.expr()?;
                    Ok(Some(Stmt::Return(Some(e))))
                }
            }
            Tok::Break => {
                self.advance();
                Ok(Some(Stmt::Break))
            }
            Tok::Continue => {
                self.advance();
                Ok(Some(Stmt::Continue))
            }
            _ => {
                let e = self.expr()?;
                let compound = match self.peek() {
                    Tok::PlusEq => Some(Op::Add),
                    Tok::MinusEq => Some(Op::Sub),
                    Tok::StarEq => Some(Op::Mul),
                    Tok::SlashEq => Some(Op::Div),
                    _ => None,
                };
                if self.check(&Tok::Assign) || compound.is_some() {
                    self.advance();
                    let rhs = self.expr()?;
                    let value = match compound {
                        Some(op) => Expr::Binary(op, Box::new(e.clone()), Box::new(rhs)),
                        None => rhs,
                    };
                    return match e {
                        Expr::Ident(n) => Ok(Some(Stmt::Assign(n, value))),
                        Expr::Index(o, i) => Ok(Some(Stmt::SetIndex(*o, *i, value))),
                        _ => self.err("alvo de atribuição inválido"),
                    };
                }
                Ok(Some(Stmt::Expr(e)))
            }
        }
    }

    fn expr(&mut self) -> Result<Expr, String> {
        self.bin(0)
    }

    fn bin(&mut self, level: usize) -> Result<Expr, String> {
        if level > 5 {
            return self.unary();
        }
        let mut l = self.bin(level + 1)?;
        while let Some(op) = op_for(level, self.peek()) {
            self.advance();
            let r = self.bin(level + 1)?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.eat(&Tok::Minus) {
            let e = self.unary()?;
            return Ok(Expr::Neg(Box::new(e)));
        }
        if self.eat(&Tok::Bang) {
            let e = self.unary()?;
            return Ok(Expr::Not(Box::new(e)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, String> {
        let mut e = self.primary()?;
        loop {
            if self.check(&Tok::LParen) && self.same_line() {
                self.advance();
                let mut args = Vec::new();
                if !self.check(&Tok::RParen) {
                    loop {
                        args.push(self.expr()?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                }
                self.expect(&Tok::RParen, "')'")?;
                e = Expr::Call(Box::new(e), args);
            } else if self.check(&Tok::LBrack) && self.same_line() {
                self.advance();
                let i = self.expr()?;
                self.expect(&Tok::RBrack, "']'")?;
                e = Expr::Index(Box::new(e), Box::new(i));
            } else if self.check(&Tok::Dot) {
                self.advance();
                let n = self.ident("nome depois do '.'")?;
                e = Expr::Index(Box::new(e), Box::new(Expr::Str(n)));
            } else {
                break;
            }
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let line = self.line();
        match self.advance() {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Str(s) => Ok(Expr::Str(s)),
            Tok::True => Ok(Expr::Bool(true)),
            Tok::False => Ok(Expr::Bool(false)),
            Tok::Nil => Ok(Expr::Nil),
            Tok::Ident(name) => {
                if NAMESPACES.iter().any(|n| *n == name.as_str()) && self.check(&Tok::Dot) {
                    if let Tok::Ident(f) = self.peek2().clone() {
                        self.advance();
                        self.advance();
                        return Ok(Expr::Native(format!("{}.{}", name, f)));
                    }
                }
                Ok(Expr::Ident(name))
            }
            Tok::LParen => {
                let e = self.expr()?;
                self.expect(&Tok::RParen, "')'")?;
                Ok(e)
            }
            Tok::LBrack => {
                let mut items = Vec::new();
                while !self.check(&Tok::RBrack) {
                    items.push(self.expr()?);
                    if !self.eat(&Tok::Comma) {
                        break;
                    }
                }
                self.expect(&Tok::RBrack, "']'")?;
                Ok(Expr::List(items))
            }
            Tok::LBrace => {
                let mut pairs = Vec::new();
                while !self.check(&Tok::RBrace) {
                    let key = match self.advance() {
                        Tok::Ident(s) => s,
                        Tok::Str(s) => s,
                        t => {
                            return Err(format!("linha {}: chave de mapa inválida: {:?}", line, t));
                        }
                    };
                    self.expect(&Tok::Colon, "':'")?;
                    let v = self.expr()?;
                    pairs.push((key, v));
                    if !self.eat(&Tok::Comma) {
                        break;
                    }
                }
                self.expect(&Tok::RBrace, "'}'")?;
                Ok(Expr::Map(pairs))
            }
            t => Err(format!("linha {}: expressão inesperada: {:?}", line, t)),
        }
    }
}
