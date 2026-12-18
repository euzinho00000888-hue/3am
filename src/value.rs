use crate::ast::Op;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::rc::Rc;

pub const MAX_DEPTH: usize = 4000;

#[derive(Clone)]
pub enum Value {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Rc<RefCell<Vec<Value>>>),
    Map(Rc<RefCell<BTreeMap<String, Value>>>),
    Func(usize),
    Native(String),
}

pub fn fmt_num(n: f64) -> String {
    if n.is_nan() {
        "nan".to_string()
    } else if n.is_infinite() {
        if n > 0.0 {
            "inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{}", n)
    }
}

impl Value {
    pub fn list(v: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(v)))
    }

    pub fn map(m: BTreeMap<String, Value>) -> Value {
        Value::Map(Rc::new(RefCell::new(m)))
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "bool",
            Value::Num(_) => "numero",
            Value::Str(_) => "texto",
            Value::List(_) => "lista",
            Value::Map(_) => "mapa",
            Value::Func(_) | Value::Native(_) => "funcao",
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Nil => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }

    pub fn display(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            _ => self.repr(),
        }
    }

    pub fn repr(&self) -> String {
        match self {
            Value::Nil => "nil".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => fmt_num(*n),
            Value::Str(s) => format!("\"{}\"", s),
            Value::List(l) => {
                let items: Vec<String> = l.borrow().iter().map(|v| v.repr()).collect();
                format!("[{}]", items.join(", "))
            }
            Value::Map(m) => {
                let items: Vec<String> = m
                    .borrow()
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v.repr()))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Value::Func(_) => "<funcao>".to_string(),
            Value::Native(n) => format!("<nativa {}>", n),
        }
    }
}

pub fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Nil, Value::Nil) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::List(x), Value::List(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let x = x.borrow();
            let y = y.borrow();
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| values_equal(p, q))
        }
        (Value::Map(x), Value::Map(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let x = x.borrow();
            let y = y.borrow();
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).map_or(false, |w| values_equal(v, w)))
        }
        (Value::Func(x), Value::Func(y)) => x == y,
        (Value::Native(x), Value::Native(y)) => x == y,
        _ => false,
    }
}

pub fn binop(op: Op, a: &Value, b: &Value) -> Result<Value, String> {
    match op {
        Op::Add => match (a, b) {
            (Value::Num(x), Value::Num(y)) => Ok(Value::Num(x + y)),
            (Value::Str(x), _) => Ok(Value::Str(format!("{}{}", x, b.display()))),
            (_, Value::Str(y)) => Ok(Value::Str(format!("{}{}", a.display(), y))),
            (Value::List(x), Value::List(y)) => {
                let mut v = x.borrow().clone();
                v.extend(y.borrow().iter().cloned());
                Ok(Value::list(v))
            }
            _ => Err(format!(
                "não dá pra somar {} com {}",
                a.type_name(),
                b.type_name()
            )),
        },
        Op::Sub | Op::Mul | Op::Div | Op::Mod => {
            if let (Value::Num(x), Value::Num(y)) = (a, b) {
                match op {
                    Op::Sub => Ok(Value::Num(x - y)),
                    Op::Mul => Ok(Value::Num(x * y)),
                    Op::Div => {
                        if *y == 0.0 {
                            Err("divisão por zero".to_string())
                        } else {
                            Ok(Value::Num(x / y))
                        }
                    }
                    _ => {
                        if *y == 0.0 {
                            Err("módulo por zero".to_string())
                        } else {
                            Ok(Value::Num(x % y))
                        }
                    }
                }
            } else if op == Op::Mul {
                match (a, b) {
                    (Value::Str(s), Value::Num(n)) => {
                        let times = if *n > 0.0 { *n as usize } else { 0 };
                        Ok(Value::Str(s.repeat(times)))
                    }
                    _ => Err(format!(
                        "não dá pra multiplicar {} por {}",
                        a.type_name(),
                        b.type_name()
                    )),
                }
            } else {
                Err(format!(
                    "operação inválida entre {} e {}",
                    a.type_name(),
                    b.type_name()
                ))
            }
        }
        Op::Eq => Ok(Value::Bool(values_equal(a, b))),
        Op::Ne => Ok(Value::Bool(!values_equal(a, b))),
        Op::Lt | Op::Le | Op::Gt | Op::Ge => {
            let ord: Option<Ordering> = match (a, b) {
                (Value::Num(x), Value::Num(y)) => x.partial_cmp(y),
                (Value::Str(x), Value::Str(y)) => Some(x.cmp(y)),
                _ => {
                    return Err(format!(
                        "não dá pra comparar {} com {}",
                        a.type_name(),
                        b.type_name()
                    ))
                }
            };
            let o = match ord {
                Some(o) => o,
                None => return Ok(Value::Bool(false)),
            };
            let r = match op {
                Op::Lt => o == Ordering::Less,
                Op::Le => o != Ordering::Greater,
                Op::Gt => o == Ordering::Greater,
                _ => o != Ordering::Less,
            };
            Ok(Value::Bool(r))
        }
        Op::And | Op::Or => Err("erro interno: and/or tratado fora do binop".to_string()),
    }
}

fn norm_index(n: f64, len: usize) -> Result<usize, String> {
    let mut k = n as i64;
    if k < 0 {
        k += len as i64;
    }
    if k < 0 || k >= len as i64 {
        Err(format!("índice {} fora do limite (tamanho {})", fmt_num(n), len))
    } else {
        Ok(k as usize)
    }
}

pub fn index_get(o: &Value, i: &Value) -> Result<Value, String> {
    match (o, i) {
        (Value::List(l), Value::Num(n)) => {
            let l = l.borrow();
            let k = norm_index(*n, l.len())?;
            Ok(l[k].clone())
        }
        (Value::Str(s), Value::Num(n)) => {
            let len = s.chars().count();
            let k = norm_index(*n, len)?;
            Ok(Value::Str(s.chars().nth(k).unwrap_or(' ').to_string()))
        }
        (Value::Map(m), Value::Str(k)) => Ok(m.borrow().get(k).cloned().unwrap_or(Value::Nil)),
        _ => Err(format!(
            "não dá pra acessar {} com índice do tipo {}",
            o.type_name(),
            i.type_name()
        )),
    }
}

pub fn index_set(o: &Value, i: &Value, v: Value) -> Result<(), String> {
    match (o, i) {
        (Value::List(l), Value::Num(n)) => {
            let mut l = l.borrow_mut();
            let k = norm_index(*n, l.len())?;
            l[k] = v;
            Ok(())
        }
        (Value::Map(m), Value::Str(k)) => {
            m.borrow_mut().insert(k.clone(), v);
            Ok(())
        }
        _ => Err(format!(
            "não dá pra atribuir em {} com índice do tipo {}",
            o.type_name(),
            i.type_name()
        )),
    }
}

pub fn to_iter_vec(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::List(l) => Ok(l.borrow().clone()),
        Value::Str(s) => Ok(s.chars().map(|c| Value::Str(c.to_string())).collect()),
        Value::Map(m) => Ok(m.borrow().keys().map(|k| Value::Str(k.clone())).collect()),
        other => Err(format!("não dá pra percorrer um valor do tipo {}", other.type_name())),
    }
}
