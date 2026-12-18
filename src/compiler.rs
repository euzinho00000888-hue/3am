use crate::ast::*;
use crate::value::Value;
use std::collections::HashMap;

#[derive(Clone)]
pub enum Instr {
    Push(Value),
    Pop,
    LoadLocal(usize),
    StoreLocal(usize),
    LoadGlobal(String),
    StoreGlobal(String),
    DefGlobal(String),
    Bin(Op),
    Neg,
    Not,
    MakeList(usize),
    MakeMap(Vec<String>),
    Index,
    SetIndex,
    Call(usize),
    Jump(usize),
    JumpIfFalse(usize),
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    Return,
    ToIter,
    ForNext {
        list: usize,
        idx: usize,
        var: usize,
        exit: usize,
    },
}

pub struct CompiledFn {
    pub name: String,
    pub nparams: usize,
    pub nlocals: usize,
    pub code: Vec<Instr>,
}

pub struct Compiled {
    pub funcs: Vec<CompiledFn>,
    pub main: usize,
}

struct LoopCtx {
    start: usize,
    breaks: Vec<usize>,
}

struct Ctx {
    code: Vec<Instr>,
    scopes: Vec<HashMap<String, usize>>,
    nlocals: usize,
    is_main: bool,
    loops: Vec<LoopCtx>,
}

pub fn compile(prog: &[Stmt]) -> Result<Compiled, String> {
    let mut funcs: Vec<CompiledFn> = Vec::new();

    for s in prog {
        if let Stmt::Fn(name, params, body) = s {
            let mut c = Ctx::new(false);
            for p in params {
                c.declare_local(p);
            }
            c.block_stmts(body)?;
            c.code.push(Instr::Push(Value::Nil));
            c.code.push(Instr::Return);
            funcs.push(CompiledFn {
                name: name.clone(),
                nparams: params.len(),
                nlocals: c.nlocals,
                code: c.code,
            });
        }
    }

    let mut m = Ctx::new(true);
    for s in prog {
        if !matches!(s, Stmt::Fn(..)) {
            m.stmt(s)?;
        }
    }
    m.code.push(Instr::Push(Value::Nil));
    m.code.push(Instr::Return);
    funcs.push(CompiledFn {
        name: "<main>".to_string(),
        nparams: 0,
        nlocals: m.nlocals,
        code: m.code,
    });
    let main = funcs.len() - 1;
    Ok(Compiled { funcs, main })
}

impl Ctx {
    fn new(is_main: bool) -> Ctx {
        Ctx {
            code: Vec::new(),
            scopes: vec![HashMap::new()],
            nlocals: 0,
            is_main,
            loops: Vec::new(),
        }
    }

    fn new_slot(&mut self) -> usize {
        let s = self.nlocals;
        self.nlocals += 1;
        s
    }

    fn declare_local(&mut self, n: &str) -> usize {
        let s = self.new_slot();
        self.scopes.last_mut().unwrap().insert(n.to_string(), s);
        s
    }

    fn resolve(&self, n: &str) -> Option<usize> {
        for sc in self.scopes.iter().rev() {
            if let Some(s) = sc.get(n) {
                return Some(*s);
            }
        }
        None
    }

    fn emit(&mut self, i: Instr) -> usize {
        self.code.push(i);
        self.code.len() - 1
    }

    fn here(&self) -> usize {
        self.code.len()
    }

    fn patch(&mut self, at: usize, target: usize) {
        match &mut self.code[at] {
            Instr::Jump(t)
            | Instr::JumpIfFalse(t)
            | Instr::JumpIfFalseKeep(t)
            | Instr::JumpIfTrueKeep(t) => *t = target,
            Instr::ForNext { exit, .. } => *exit = target,
            _ => {}
        }
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        let r = self.block_stmts(stmts);
        self.scopes.pop();
        r
    }

    fn block_stmts(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        for s in stmts {
            self.stmt(s)?;
        }
        Ok(())
    }

    fn stmt(&mut self, s: &Stmt) -> Result<(), String> {
        match s {
            Stmt::Let(n, e) => {
                self.expr(e)?;
                if self.is_main && self.scopes.len() == 1 {
                    self.emit(Instr::DefGlobal(n.clone()));
                } else {
                    let slot = self.declare_local(n);
                    self.emit(Instr::StoreLocal(slot));
                }
            }
            Stmt::Assign(n, e) => {
                self.expr(e)?;
                match self.resolve(n) {
                    Some(slot) => {
                        self.emit(Instr::StoreLocal(slot));
                    }
                    None => {
                        self.emit(Instr::StoreGlobal(n.clone()));
                    }
                }
            }
            Stmt::SetIndex(o, i, e) => {
                self.expr(o)?;
                self.expr(i)?;
                self.expr(e)?;
                self.emit(Instr::SetIndex);
            }
            Stmt::Expr(e) => {
                self.expr(e)?;
                self.emit(Instr::Pop);
            }
            Stmt::If(c, t, e) => {
                self.expr(c)?;
                let jf = self.emit(Instr::JumpIfFalse(0));
                self.block(t)?;
                match e {
                    Some(eb) => {
                        let je = self.emit(Instr::Jump(0));
                        let h = self.here();
                        self.patch(jf, h);
                        self.block(eb)?;
                        let h2 = self.here();
                        self.patch(je, h2);
                    }
                    None => {
                        let h = self.here();
                        self.patch(jf, h);
                    }
                }
            }
            Stmt::While(c, b) => {
                let start = self.here();
                self.expr(c)?;
                let jf = self.emit(Instr::JumpIfFalse(0));
                self.loops.push(LoopCtx {
                    start,
                    breaks: Vec::new(),
                });
                self.block(b)?;
                self.emit(Instr::Jump(start));
                let end = self.here();
                self.patch(jf, end);
                let lp = self.loops.pop().unwrap();
                for br in lp.breaks {
                    self.patch(br, end);
                }
            }
            Stmt::For(var, it, body) => {
                self.expr(it)?;
                self.emit(Instr::ToIter);
                self.scopes.push(HashMap::new());
                let la = self.new_slot();
                let lb = self.new_slot();
                self.emit(Instr::StoreLocal(la));
                self.emit(Instr::Push(Value::Num(0.0)));
                self.emit(Instr::StoreLocal(lb));
                let lv = self.declare_local(var);
                let start = self.here();
                let fnx = self.emit(Instr::ForNext {
                    list: la,
                    idx: lb,
                    var: lv,
                    exit: 0,
                });
                self.loops.push(LoopCtx {
                    start,
                    breaks: Vec::new(),
                });
                self.block(body)?;
                self.emit(Instr::Jump(start));
                let end = self.here();
                self.patch(fnx, end);
                let lp = self.loops.pop().unwrap();
                for br in lp.breaks {
                    self.patch(br, end);
                }
                self.scopes.pop();
            }
            Stmt::Return(e) => {
                match e {
                    Some(x) => self.expr(x)?,
                    None => {
                        self.emit(Instr::Push(Value::Nil));
                    }
                }
                self.emit(Instr::Return);
            }
            Stmt::Break => {
                let j = self.emit(Instr::Jump(0));
                match self.loops.last_mut() {
                    Some(lp) => lp.breaks.push(j),
                    None => return Err("'break' fora de um laço".to_string()),
                }
            }
            Stmt::Continue => {
                let start = match self.loops.last() {
                    Some(lp) => lp.start,
                    None => return Err("'continue' fora de um laço".to_string()),
                };
                self.emit(Instr::Jump(start));
            }
            Stmt::Fn(..) => {}
        }
        Ok(())
    }

    fn expr(&mut self, e: &Expr) -> Result<(), String> {
        match e {
            Expr::Num(n) => {
                self.emit(Instr::Push(Value::Num(*n)));
            }
            Expr::Str(s) => {
                self.emit(Instr::Push(Value::Str(s.clone())));
            }
            Expr::Bool(b) => {
                self.emit(Instr::Push(Value::Bool(*b)));
            }
            Expr::Nil => {
                self.emit(Instr::Push(Value::Nil));
            }
            Expr::Native(n) => {
                self.emit(Instr::Push(Value::Native(n.clone())));
            }
            Expr::Ident(n) => match self.resolve(n) {
                Some(slot) => {
                    self.emit(Instr::LoadLocal(slot));
                }
                None => {
                    self.emit(Instr::LoadGlobal(n.clone()));
                }
            },
            Expr::List(items) => {
                for i in items {
                    self.expr(i)?;
                }
                self.emit(Instr::MakeList(items.len()));
            }
            Expr::Map(pairs) => {
                let mut keys = Vec::new();
                for (k, v) in pairs {
                    self.expr(v)?;
                    keys.push(k.clone());
                }
                self.emit(Instr::MakeMap(keys));
            }
            Expr::Neg(x) => {
                self.expr(x)?;
                self.emit(Instr::Neg);
            }
            Expr::Not(x) => {
                self.expr(x)?;
                self.emit(Instr::Not);
            }
            Expr::Binary(Op::And, a, b) => {
                self.expr(a)?;
                let j = self.emit(Instr::JumpIfFalseKeep(0));
                self.expr(b)?;
                let h = self.here();
                self.patch(j, h);
            }
            Expr::Binary(Op::Or, a, b) => {
                self.expr(a)?;
                let j = self.emit(Instr::JumpIfTrueKeep(0));
                self.expr(b)?;
                let h = self.here();
                self.patch(j, h);
            }
            Expr::Binary(op, a, b) => {
                self.expr(a)?;
                self.expr(b)?;
                self.emit(Instr::Bin(*op));
            }
            Expr::Index(o, i) => {
                self.expr(o)?;
                self.expr(i)?;
                self.emit(Instr::Index);
            }
            Expr::Call(f, args) => {
                self.expr(f)?;
                for a in args {
                    self.expr(a)?;
                }
                self.emit(Instr::Call(args.len()));
            }
        }
        Ok(())
    }
}
