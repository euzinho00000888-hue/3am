use crate::builtins;
use crate::compiler::*;
use crate::value::*;
use std::collections::{BTreeMap, HashMap};

struct Frame {
    func: usize,
    ip: usize,
    locals: Vec<Value>,
}

fn pop(s: &mut Vec<Value>) -> Result<Value, String> {
    s.pop()
        .ok_or_else(|| "erro interno: pilha vazia".to_string())
}

pub fn run(prog: &Compiled) -> Result<(), String> {
    let mut globals: HashMap<String, Value> = HashMap::new();
    for (i, f) in prog.funcs.iter().enumerate() {
        if i != prog.main {
            globals.insert(f.name.clone(), Value::Func(i));
        }
    }

    let mut stack: Vec<Value> = Vec::new();
    let mut frames: Vec<Frame> = vec![Frame {
        func: prog.main,
        ip: 0,
        locals: vec![Value::Nil; prog.funcs[prog.main].nlocals],
    }];

    loop {
        let (func, ip) = {
            let f = frames.last().unwrap();
            (f.func, f.ip)
        };
        let instr = &prog.funcs[func].code[ip];
        frames.last_mut().unwrap().ip += 1;

        match instr {
            Instr::Push(v) => stack.push(v.clone()),
            Instr::Pop => {
                pop(&mut stack)?;
            }
            Instr::LoadLocal(s) => {
                let v = frames.last().unwrap().locals[*s].clone();
                stack.push(v);
            }
            Instr::StoreLocal(s) => {
                let v = pop(&mut stack)?;
                frames.last_mut().unwrap().locals[*s] = v;
            }
            Instr::LoadGlobal(n) => match globals.get(n) {
                Some(v) => stack.push(v.clone()),
                None => {
                    if builtins::is_builtin(n) {
                        stack.push(Value::Native(n.clone()));
                    } else {
                        return Err(format!("variável '{}' não foi definida", n));
                    }
                }
            },
            Instr::StoreGlobal(n) => {
                let v = pop(&mut stack)?;
                if globals.contains_key(n) {
                    globals.insert(n.clone(), v);
                } else {
                    return Err(format!("variável '{}' não existe (use 'let' pra criar)", n));
                }
            }
            Instr::DefGlobal(n) => {
                let v = pop(&mut stack)?;
                globals.insert(n.clone(), v);
            }
            Instr::Bin(op) => {
                let b = pop(&mut stack)?;
                let a = pop(&mut stack)?;
                stack.push(binop(*op, &a, &b)?);
            }
            Instr::Neg => match pop(&mut stack)? {
                Value::Num(n) => stack.push(Value::Num(-n)),
                o => {
                    return Err(format!(
                        "não dá pra negar um valor do tipo {}",
                        o.type_name()
                    ))
                }
            },
            Instr::Not => {
                let v = pop(&mut stack)?;
                stack.push(Value::Bool(!v.truthy()));
            }
            Instr::MakeList(n) => {
                if stack.len() < *n {
                    return Err("erro interno: pilha curta em MakeList".to_string());
                }
                let at = stack.len() - *n;
                let items = stack.split_off(at);
                stack.push(Value::list(items));
            }
            Instr::MakeMap(keys) => {
                if stack.len() < keys.len() {
                    return Err("erro interno: pilha curta em MakeMap".to_string());
                }
                let at = stack.len() - keys.len();
                let vals = stack.split_off(at);
                let mut m = BTreeMap::new();
                for (k, v) in keys.iter().zip(vals) {
                    m.insert(k.clone(), v);
                }
                stack.push(Value::map(m));
            }
            Instr::Index => {
                let i = pop(&mut stack)?;
                let o = pop(&mut stack)?;
                stack.push(index_get(&o, &i)?);
            }
            Instr::SetIndex => {
                let v = pop(&mut stack)?;
                let i = pop(&mut stack)?;
                let o = pop(&mut stack)?;
                index_set(&o, &i, v)?;
            }
            Instr::Call(n) => {
                if stack.len() < *n + 1 {
                    return Err("erro interno: pilha curta em Call".to_string());
                }
                let at = stack.len() - *n;
                let args = stack.split_off(at);
                let f = pop(&mut stack)?;
                match f {
                    Value::Native(name) => {
                        let r = builtins::call(&name, args)?;
                        stack.push(r);
                    }
                    Value::Func(i) => {
                        let def = &prog.funcs[i];
                        if args.len() != def.nparams {
                            return Err(format!(
                                "'{}' espera {} argumento(s) mas recebeu {}",
                                def.name,
                                def.nparams,
                                args.len()
                            ));
                        }
                        if frames.len() > MAX_DEPTH {
                            return Err(format!(
                                "recursão profunda demais (limite {})",
                                MAX_DEPTH
                            ));
                        }
                        let mut locals = vec![Value::Nil; def.nlocals];
                        for (k, a) in args.into_iter().enumerate() {
                            locals[k] = a;
                        }
                        frames.push(Frame {
                            func: i,
                            ip: 0,
                            locals,
                        });
                    }
                    o => {
                        return Err(format!(
                            "não dá pra chamar um valor do tipo {}",
                            o.type_name()
                        ))
                    }
                }
            }
            Instr::Jump(t) => {
                frames.last_mut().unwrap().ip = *t;
            }
            Instr::JumpIfFalse(t) => {
                let v = pop(&mut stack)?;
                if !v.truthy() {
                    frames.last_mut().unwrap().ip = *t;
                }
            }
            Instr::JumpIfFalseKeep(t) => {
                let truthy = stack.last().map(|v| v.truthy()).unwrap_or(false);
                if truthy {
                    pop(&mut stack)?;
                } else {
                    frames.last_mut().unwrap().ip = *t;
                }
            }
            Instr::JumpIfTrueKeep(t) => {
                let truthy = stack.last().map(|v| v.truthy()).unwrap_or(false);
                if truthy {
                    frames.last_mut().unwrap().ip = *t;
                } else {
                    pop(&mut stack)?;
                }
            }
            Instr::Return => {
                let v = pop(&mut stack)?;
                frames.pop();
                if frames.is_empty() {
                    return Ok(());
                }
                stack.push(v);
            }
            Instr::ToIter => {
                let v = pop(&mut stack)?;
                let items = to_iter_vec(&v)?;
                stack.push(Value::list(items));
            }
            Instr::ForNext {
                list,
                idx,
                var,
                exit,
            } => {
                let fr = frames.last_mut().unwrap();
                let i = match &fr.locals[*idx] {
                    Value::Num(n) => *n as usize,
                    _ => 0,
                };
                let item: Option<Value> = match &fr.locals[*list] {
                    Value::List(l) => l.borrow().get(i).cloned(),
                    _ => None,
                };
                match item {
                    Some(v) => {
                        fr.locals[*var] = v;
                        fr.locals[*idx] = Value::Num((i + 1) as f64);
                    }
                    None => {
                        fr.ip = *exit;
                    }
                }
            }
        }
    }
}
