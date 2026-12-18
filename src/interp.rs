use crate::ast::*;
use crate::builtins;
use crate::value::*;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

struct FuncDef {
    name: String,
    params: Vec<String>,
    body: Vec<Stmt>,
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Value),
}

struct Frame {
    scopes: Vec<HashMap<String, Value>>,
    is_main: bool,
}

pub struct Interp {
    globals: HashMap<String, Value>,
    funcs: Vec<Rc<FuncDef>>,
    frames: Vec<Frame>,
}

impl Interp {
    pub fn new() -> Interp {
        Interp {
            globals: HashMap::new(),
            funcs: Vec::new(),
            frames: vec![Frame {
                scopes: vec![HashMap::new()],
                is_main: true,
            }],
        }
    }

    pub fn register(&mut self, prog: &[Stmt]) {
        for s in prog {
            if let Stmt::Fn(n, p, b) = s {
                let idx = self.funcs.len();
                self.funcs.push(Rc::new(FuncDef {
                    name: n.clone(),
                    params: p.clone(),
                    body: b.clone(),
                }));
                self.globals.insert(n.clone(), Value::Func(idx));
            }
        }
    }

    pub fn run(&mut self, prog: &[Stmt]) -> Result<(), String> {
        self.register(prog);
        for s in prog {
            match self.exec(s)? {
                Flow::Normal => {}
                Flow::Return(_) => break,
                _ => return Err("'break'/'continue' fora de um laço".to_string()),
            }
        }
        Ok(())
    }

    pub fn run_repl_stmt(&mut self, s: &Stmt) -> Result<Option<Value>, String> {
        match s {
            Stmt::Expr(e) => Ok(Some(self.eval(e)?)),
            other => {
                self.exec(other)?;
                Ok(None)
            }
        }
    }

    pub fn reset_after_error(&mut self) {
        self.frames.truncate(1);
        self.frames[0].scopes.truncate(1);
    }

    fn cur(&mut self) -> &mut Frame {
        self.frames.last_mut().unwrap()
    }

    fn push_scope(&mut self) {
        self.cur().scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.cur().scopes.pop();
    }

    fn lookup(&self, name: &str) -> Option<Value> {
        if let Some(f) = self.frames.last() {
            for sc in f.scopes.iter().rev() {
                if let Some(v) = sc.get(name) {
                    return Some(v.clone());
                }
            }
        }
        self.globals.get(name).cloned()
    }

    fn declare(&mut self, name: String, v: Value) {
        let f = self.frames.last_mut().unwrap();
        if f.is_main && f.scopes.len() == 1 {
            self.globals.insert(name, v);
        } else {
            f.scopes.last_mut().unwrap().insert(name, v);
        }
    }

    fn assign(&mut self, name: &str, v: Value) -> Result<(), String> {
        let f = self.frames.last_mut().unwrap();
        for sc in f.scopes.iter_mut().rev() {
            if sc.contains_key(name) {
                sc.insert(name.to_string(), v);
                return Ok(());
            }
        }
        if self.globals.contains_key(name) {
            self.globals.insert(name.to_string(), v);
            return Ok(());
        }
        Err(format!("variável '{}' não existe (use 'let' pra criar)", name))
    }

    fn exec_stmts(&mut self, stmts: &[Stmt]) -> Result<Flow, String> {
        for s in stmts {
            match self.exec(s)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<Flow, String> {
        self.push_scope();
        let r = self.exec_stmts(stmts);
        self.pop_scope();
        r
    }

    fn exec(&mut self, s: &Stmt) -> Result<Flow, String> {
        match s {
            Stmt::Let(n, e) => {
                let v = self.eval(e)?;
                self.declare(n.clone(), v);
                Ok(Flow::Normal)
            }
            Stmt::Assign(n, e) => {
                let v = self.eval(e)?;
                self.assign(n, v)?;
                Ok(Flow::Normal)
            }
            Stmt::SetIndex(o, i, e) => {
                let ov = self.eval(o)?;
                let iv = self.eval(i)?;
                let v = self.eval(e)?;
                index_set(&ov, &iv, v)?;
                Ok(Flow::Normal)
            }
            Stmt::Expr(e) => {
                self.eval(e)?;
                Ok(Flow::Normal)
            }
            Stmt::If(c, t, e) => {
                if self.eval(c)?.truthy() {
                    self.block(t)
                } else if let Some(eb) = e {
                    self.block(eb)
                } else {
                    Ok(Flow::Normal)
                }
            }
            Stmt::While(c, b) => {
                while self.eval(c)?.truthy() {
                    match self.block(b)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::For(var, it, b) => {
                let iv = self.eval(it)?;
                let items = to_iter_vec(&iv)?;
                for item in items {
                    self.push_scope();
                    self.cur().scopes.last_mut().unwrap().insert(var.clone(), item);
                    let r = self.exec_stmts(b);
                    self.pop_scope();
                    match r? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Return(e) => {
                let v = match e {
                    Some(x) => self.eval(x)?,
                    None => Value::Nil,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Break => Ok(Flow::Break),
            Stmt::Continue => Ok(Flow::Continue),
            Stmt::Fn(..) => Ok(Flow::Normal),
        }
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        match e {
            Expr::Num(n) => Ok(Value::Num(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Nil => Ok(Value::Nil),
            Expr::Native(n) => Ok(Value::Native(n.clone())),
            Expr::Ident(n) => {
                if let Some(v) = self.lookup(n) {
                    Ok(v)
                } else if builtins::is_builtin(n) {
                    Ok(Value::Native(n.clone()))
                } else {
                    Err(format!("variável '{}' não foi definida", n))
                }
            }
            Expr::List(items) => {
                let mut v = Vec::new();
                for i in items {
                    v.push(self.eval(i)?);
                }
                Ok(Value::list(v))
            }
            Expr::Map(pairs) => {
                let mut m = BTreeMap::new();
                for (k, x) in pairs {
                    let v = self.eval(x)?;
                    m.insert(k.clone(), v);
                }
                Ok(Value::map(m))
            }
            Expr::Neg(x) => match self.eval(x)? {
                Value::Num(n) => Ok(Value::Num(-n)),
                o => Err(format!("não dá pra negar um valor do tipo {}", o.type_name())),
            },
            Expr::Not(x) => {
                let v = self.eval(x)?;
                Ok(Value::Bool(!v.truthy()))
            }
            Expr::Binary(Op::And, a, b) => {
                let l = self.eval(a)?;
                if !l.truthy() {
                    Ok(l)
                } else {
                    self.eval(b)
                }
            }
            Expr::Binary(Op::Or, a, b) => {
                let l = self.eval(a)?;
                if l.truthy() {
                    Ok(l)
                } else {
                    self.eval(b)
                }
            }
            Expr::Binary(op, a, b) => {
                let l = self.eval(a)?;
                let r = self.eval(b)?;
                binop(*op, &l, &r)
            }
            Expr::Index(o, i) => {
                let ov = self.eval(o)?;
                let iv = self.eval(i)?;
                index_get(&ov, &iv)
            }
            Expr::Call(f, args) => {
                let fv = self.eval(f)?;
                let mut av = Vec::new();
                for a in args {
                    av.push(self.eval(a)?);
                }
                self.call(fv, av)
            }
        }
    }

    fn call(&mut self, f: Value, args: Vec<Value>) -> Result<Value, String> {
        match f {
            Value::Native(n) => builtins::call(&n, args),
            Value::Func(i) => {
                let def = self.funcs[i].clone();
                if args.len() != def.params.len() {
                    return Err(format!(
                        "'{}' espera {} argumento(s) mas recebeu {}",
                        def.name,
                        def.params.len(),
                        args.len()
                    ));
                }
                if self.frames.len() > MAX_DEPTH {
                    return Err(format!("recursão profunda demais (limite {})", MAX_DEPTH));
                }
                let mut scope = HashMap::new();
                for (p, a) in def.params.iter().zip(args) {
                    scope.insert(p.clone(), a);
                }
                self.frames.push(Frame {
                    scopes: vec![scope],
                    is_main: false,
                });
                let r = self.exec_stmts(&def.body);
                self.frames.pop();
                match r? {
                    Flow::Return(v) => Ok(v),
                    Flow::Normal => Ok(Value::Nil),
                    _ => Err("'break'/'continue' fora de um laço".to_string()),
                }
            }
            o => Err(format!(
                "não dá pra chamar um valor do tipo {}",
                o.type_name()
            )),
        }
    }
}
