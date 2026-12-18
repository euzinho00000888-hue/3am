use crate::value::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const GLOBALS: &[&str] = &[
    "say", "print", "len", "str", "num", "type", "range", "push", "pop", "keys", "values", "has",
    "contains", "upper", "lower", "trim", "split", "join", "replace", "starts_with", "ends_with",
    "slice", "sort", "input", "exit", "assert",
];

pub const NAMESPACES: &[&str] = &["http", "fs", "os", "time", "math", "json"];

pub fn is_builtin(n: &str) -> bool {
    GLOBALS.iter().any(|g| *g == n)
}

thread_local! {
    static SCRIPT_ARGS: RefCell<Vec<String>> = RefCell::new(Vec::new());
    static RNG: Cell<u64> = Cell::new(0);
}

pub fn set_script_args(a: Vec<String>) {
    SCRIPT_ARGS.with(|s| *s.borrow_mut() = a);
}

fn next_random() -> f64 {
    RNG.with(|r| {
        let mut x = r.get();
        if x == 0 {
            x = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(88172645463325252)
                | 1;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        r.set(x);
        ((x >> 11) as f64) / ((1u64 << 53) as f64)
    })
}

fn want<'a>(a: &'a [Value], i: usize, f: &str) -> Result<&'a Value, String> {
    a.get(i)
        .ok_or_else(|| format!("{}(): faltou o argumento {}", f, i + 1))
}

fn s_arg(a: &[Value], i: usize, f: &str) -> Result<String, String> {
    match want(a, i, f)? {
        Value::Str(s) => Ok(s.clone()),
        o => Err(format!(
            "{}(): o argumento {} deve ser texto, recebi {}",
            f,
            i + 1,
            o.type_name()
        )),
    }
}

fn n_arg(a: &[Value], i: usize, f: &str) -> Result<f64, String> {
    match want(a, i, f)? {
        Value::Num(n) => Ok(*n),
        o => Err(format!(
            "{}(): o argumento {} deve ser número, recebi {}",
            f,
            i + 1,
            o.type_name()
        )),
    }
}

fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn call(name: &str, args: Vec<Value>) -> Result<Value, String> {
    let a: &[Value] = &args;
    match name {
        // ---------- saída / entrada ----------
        "say" | "print" => {
            let parts: Vec<String> = a.iter().map(|v| v.display()).collect();
            let mut out = io::stdout();
            if name == "say" {
                let _ = writeln!(out, "{}", parts.join(" "));
            } else {
                let _ = write!(out, "{}", parts.join(" "));
                let _ = out.flush();
            }
            Ok(Value::Nil)
        }
        "input" => {
            if let Some(p) = a.get(0) {
                print!("{}", p.display());
                let _ = io::stdout().flush();
            }
            let mut line = String::new();
            let n = io::stdin().read_line(&mut line).unwrap_or(0);
            if n == 0 {
                Ok(Value::Nil)
            } else {
                Ok(Value::Str(line.trim_end_matches(|c: char| c == '\n' || c == '\r').to_string()))
            }
        }
        "exit" => {
            let code = match a.get(0) {
                Some(Value::Num(n)) => *n as i32,
                _ => 0,
            };
            let _ = io::stdout().flush();
            std::process::exit(code);
        }
        "assert" => {
            if want(a, 0, name)?.truthy() {
                Ok(Value::Nil)
            } else {
                let msg = match a.get(1) {
                    Some(m) => m.display(),
                    None => "assert falhou".to_string(),
                };
                Err(msg)
            }
        }

        // ---------- tipos e conversões ----------
        "len" => match want(a, 0, name)? {
            Value::Str(s) => Ok(Value::Num(s.chars().count() as f64)),
            Value::List(l) => Ok(Value::Num(l.borrow().len() as f64)),
            Value::Map(m) => Ok(Value::Num(m.borrow().len() as f64)),
            o => Err(format!("len(): {} não tem tamanho", o.type_name())),
        },
        "str" => Ok(Value::Str(want(a, 0, name)?.display())),
        "num" => match want(a, 0, name)? {
            Value::Num(n) => Ok(Value::Num(*n)),
            Value::Str(s) => match s.trim().parse::<f64>() {
                Ok(n) => Ok(Value::Num(n)),
                Err(_) => Ok(Value::Nil),
            },
            Value::Bool(b) => Ok(Value::Num(if *b { 1.0 } else { 0.0 })),
            _ => Ok(Value::Nil),
        },
        "type" => Ok(Value::Str(want(a, 0, name)?.type_name().to_string())),

        // ---------- listas e mapas ----------
        "range" => {
            let (start, end, step) = match a.len() {
                1 => (0.0, n_arg(a, 0, name)?, 1.0),
                2 => (n_arg(a, 0, name)?, n_arg(a, 1, name)?, 1.0),
                3 => (n_arg(a, 0, name)?, n_arg(a, 1, name)?, n_arg(a, 2, name)?),
                _ => return Err("range(): use de 1 a 3 argumentos".to_string()),
            };
            if step == 0.0 {
                return Err("range(): o passo não pode ser 0".to_string());
            }
            let mut v = Vec::new();
            let mut i = start;
            if step > 0.0 {
                while i < end {
                    v.push(Value::Num(i));
                    i += step;
                }
            } else {
                while i > end {
                    v.push(Value::Num(i));
                    i += step;
                }
            }
            Ok(Value::list(v))
        }
        "push" => match want(a, 0, name)? {
            Value::List(l) => {
                let v = want(a, 1, name)?.clone();
                l.borrow_mut().push(v);
                Ok(Value::Nil)
            }
            o => Err(format!("push(): esperava lista, recebi {}", o.type_name())),
        },
        "pop" => match want(a, 0, name)? {
            Value::List(l) => Ok(l.borrow_mut().pop().unwrap_or(Value::Nil)),
            o => Err(format!("pop(): esperava lista, recebi {}", o.type_name())),
        },
        "keys" => match want(a, 0, name)? {
            Value::Map(m) => Ok(Value::list(
                m.borrow().keys().map(|k| Value::Str(k.clone())).collect(),
            )),
            o => Err(format!("keys(): esperava mapa, recebi {}", o.type_name())),
        },
        "values" => match want(a, 0, name)? {
            Value::Map(m) => Ok(Value::list(m.borrow().values().cloned().collect())),
            o => Err(format!("values(): esperava mapa, recebi {}", o.type_name())),
        },
        "has" => match want(a, 0, name)? {
            Value::Map(m) => {
                let k = s_arg(a, 1, name)?;
                let r = m.borrow().contains_key(&k);
                Ok(Value::Bool(r))
            }
            o => Err(format!("has(): esperava mapa, recebi {}", o.type_name())),
        },
        "contains" => {
            let x = want(a, 0, name)?;
            let y = want(a, 1, name)?;
            match (x, y) {
                (Value::Str(s), Value::Str(t)) => Ok(Value::Bool(s.contains(t.as_str()))),
                (Value::List(l), item) => {
                    let r = l.borrow().iter().any(|v| values_equal(v, item));
                    Ok(Value::Bool(r))
                }
                (Value::Map(m), Value::Str(k)) => {
                    let r = m.borrow().contains_key(k);
                    Ok(Value::Bool(r))
                }
                _ => Err("contains(): combinação de tipos inválida".to_string()),
            }
        }
        "slice" => {
            let x = want(a, 0, name)?;
            let len = match x {
                Value::Str(s) => s.chars().count(),
                Value::List(l) => l.borrow().len(),
                o => return Err(format!("slice(): não funciona com {}", o.type_name())),
            };
            let clamp = |n: f64| -> usize {
                let mut k = n as i64;
                if k < 0 {
                    k += len as i64;
                }
                k.max(0).min(len as i64) as usize
            };
            let s0 = clamp(n_arg(a, 1, name)?);
            let e0 = if a.len() > 2 { clamp(n_arg(a, 2, name)?) } else { len };
            let e0 = e0.max(s0);
            match x {
                Value::Str(s) => Ok(Value::Str(s.chars().skip(s0).take(e0 - s0).collect())),
                Value::List(l) => Ok(Value::list(l.borrow()[s0..e0].to_vec())),
                _ => Err("slice(): erro interno".to_string()),
            }
        }
        "sort" => match want(a, 0, name)? {
            Value::List(l) => {
                let mut v = l.borrow().clone();
                if v.iter().all(|x| matches!(x, Value::Num(_))) {
                    v.sort_by(|x, y| match (x, y) {
                        (Value::Num(p), Value::Num(q)) => p.partial_cmp(q).unwrap_or(Ordering::Equal),
                        _ => Ordering::Equal,
                    });
                } else if v.iter().all(|x| matches!(x, Value::Str(_))) {
                    v.sort_by(|x, y| match (x, y) {
                        (Value::Str(p), Value::Str(q)) => p.cmp(q),
                        _ => Ordering::Equal,
                    });
                } else {
                    return Err("sort(): a lista deve ter só números ou só textos".to_string());
                }
                Ok(Value::list(v))
            }
            o => Err(format!("sort(): esperava lista, recebi {}", o.type_name())),
        },

        // ---------- textos ----------
        "upper" => Ok(Value::Str(s_arg(a, 0, name)?.to_uppercase())),
        "lower" => Ok(Value::Str(s_arg(a, 0, name)?.to_lowercase())),
        "trim" => Ok(Value::Str(s_arg(a, 0, name)?.trim().to_string())),
        "split" => {
            let s = s_arg(a, 0, name)?;
            let sep = s_arg(a, 1, name)?;
            let parts: Vec<Value> = if sep.is_empty() {
                s.chars().map(|c| Value::Str(c.to_string())).collect()
            } else {
                s.split(sep.as_str()).map(|p| Value::Str(p.to_string())).collect()
            };
            Ok(Value::list(parts))
        }
        "join" => match want(a, 0, name)? {
            Value::List(l) => {
                let sep = if a.len() > 1 { s_arg(a, 1, name)? } else { String::new() };
                let parts: Vec<String> = l.borrow().iter().map(|v| v.display()).collect();
                Ok(Value::Str(parts.join(&sep)))
            }
            o => Err(format!("join(): esperava lista, recebi {}", o.type_name())),
        },
        "replace" => {
            let s = s_arg(a, 0, name)?;
            let from = s_arg(a, 1, name)?;
            let to = s_arg(a, 2, name)?;
            Ok(Value::Str(s.replace(from.as_str(), to.as_str())))
        }
        "starts_with" => {
            let s = s_arg(a, 0, name)?;
            let p = s_arg(a, 1, name)?;
            Ok(Value::Bool(s.starts_with(p.as_str())))
        }
        "ends_with" => {
            let s = s_arg(a, 0, name)?;
            let p = s_arg(a, 1, name)?;
            Ok(Value::Bool(s.ends_with(p.as_str())))
        }

        // ---------- math ----------
        "math.floor" => Ok(Value::Num(n_arg(a, 0, name)?.floor())),
        "math.ceil" => Ok(Value::Num(n_arg(a, 0, name)?.ceil())),
        "math.round" => Ok(Value::Num(n_arg(a, 0, name)?.round())),
        "math.abs" => Ok(Value::Num(n_arg(a, 0, name)?.abs())),
        "math.sqrt" => Ok(Value::Num(n_arg(a, 0, name)?.sqrt())),
        "math.pow" => Ok(Value::Num(n_arg(a, 0, name)?.powf(n_arg(a, 1, name)?))),
        "math.min" => Ok(Value::Num(n_arg(a, 0, name)?.min(n_arg(a, 1, name)?))),
        "math.max" => Ok(Value::Num(n_arg(a, 0, name)?.max(n_arg(a, 1, name)?))),
        "math.random" => Ok(Value::Num(next_random())),
        "math.pi" => Ok(Value::Num(std::f64::consts::PI)),

        // ---------- time ----------
        "time.now" => Ok(Value::Num(now_secs())),
        "time.ms" => Ok(Value::Num((now_secs() * 1000.0).floor())),
        "time.sleep" => {
            let secs = n_arg(a, 0, name)?.max(0.0).min(86400.0);
            std::thread::sleep(Duration::from_secs_f64(secs));
            Ok(Value::Nil)
        }

        // ---------- fs ----------
        "fs.read" => {
            let p = s_arg(a, 0, name)?;
            std::fs::read_to_string(&p)
                .map(Value::Str)
                .map_err(|e| format!("fs.read('{}'): {}", p, e))
        }
        "fs.write" => {
            let p = s_arg(a, 0, name)?;
            let c = want(a, 1, name)?.display();
            std::fs::write(&p, c)
                .map(|_| Value::Nil)
                .map_err(|e| format!("fs.write('{}'): {}", p, e))
        }
        "fs.append" => {
            let p = s_arg(a, 0, name)?;
            let c = want(a, 1, name)?.display();
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&p)
                .map_err(|e| format!("fs.append('{}'): {}", p, e))?;
            f.write_all(c.as_bytes())
                .map_err(|e| format!("fs.append('{}'): {}", p, e))?;
            Ok(Value::Nil)
        }
        "fs.exists" => {
            let p = s_arg(a, 0, name)?;
            Ok(Value::Bool(std::path::Path::new(&p).exists()))
        }
        "fs.list" => {
            let p = s_arg(a, 0, name)?;
            let rd = std::fs::read_dir(&p).map_err(|e| format!("fs.list('{}'): {}", p, e))?;
            let mut names: Vec<String> = rd
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            names.sort();
            Ok(Value::list(names.into_iter().map(Value::Str).collect()))
        }
        "fs.mkdir" => {
            let p = s_arg(a, 0, name)?;
            std::fs::create_dir_all(&p)
                .map(|_| Value::Nil)
                .map_err(|e| format!("fs.mkdir('{}'): {}", p, e))
        }
        "fs.remove" => {
            let p = s_arg(a, 0, name)?;
            let path = std::path::Path::new(&p);
            let r = if path.is_dir() {
                std::fs::remove_dir_all(path)
            } else {
                std::fs::remove_file(path)
            };
            r.map(|_| Value::Nil)
                .map_err(|e| format!("fs.remove('{}'): {}", p, e))
        }

        // ---------- os ----------
        "os.args" => {
            let v: Vec<Value> = SCRIPT_ARGS.with(|s| {
                s.borrow().iter().map(|x| Value::Str(x.clone())).collect()
            });
            Ok(Value::list(v))
        }
        "os.env" => {
            let n = s_arg(a, 0, name)?;
            Ok(match std::env::var(&n) {
                Ok(v) => Value::Str(v),
                Err(_) => Value::Nil,
            })
        }
        "os.platform" => Ok(Value::Str(std::env::consts::OS.to_string())),
        "os.exit" => call("exit", args.clone()),
        "os.exec" => {
            let cmd = s_arg(a, 0, name)?;
            match std::process::Command::new("sh").arg("-c").arg(&cmd).output() {
                Ok(o) => {
                    let mut m = BTreeMap::new();
                    m.insert(
                        "code".to_string(),
                        Value::Num(o.status.code().unwrap_or(-1) as f64),
                    );
                    m.insert("ok".to_string(), Value::Bool(o.status.success()));
                    m.insert(
                        "out".to_string(),
                        Value::Str(String::from_utf8_lossy(&o.stdout).to_string()),
                    );
                    m.insert(
                        "err".to_string(),
                        Value::Str(String::from_utf8_lossy(&o.stderr).to_string()),
                    );
                    Ok(Value::map(m))
                }
                Err(e) => Err(format!("os.exec(): {}", e)),
            }
        }

        // ---------- json ----------
        "json.parse" => {
            let s = s_arg(a, 0, name)?;
            json_parse(&s)
        }
        "json.stringify" => Ok(Value::Str(json_stringify(want(a, 0, name)?))),

        // ---------- http ----------
        "http.get" | "http.delete" => {
            let url = s_arg(a, 0, name)?;
            let method = if name == "http.get" { "GET" } else { "DELETE" };
            Ok(http_do(method, &url, None, a.get(1)))
        }
        "http.post" | "http.put" => {
            let url = s_arg(a, 0, name)?;
            let method = if name == "http.post" { "POST" } else { "PUT" };
            Ok(http_do(method, &url, a.get(1), a.get(2)))
        }
        "http.request" => {
            let method = s_arg(a, 0, name)?.to_uppercase();
            let url = s_arg(a, 1, name)?;
            Ok(http_do(&method, &url, a.get(2), a.get(3)))
        }

        _ => Err(format!("função nativa desconhecida: {}", name)),
    }
}

// =====================================================================
// HTTP
// =====================================================================

fn http_error(msg: String) -> Value {
    let mut m = BTreeMap::new();
    m.insert("ok".to_string(), Value::Bool(false));
    m.insert("status".to_string(), Value::Num(0.0));
    m.insert("body".to_string(), Value::Str(String::new()));
    m.insert("headers".to_string(), Value::map(BTreeMap::new()));
    m.insert("error".to_string(), Value::Str(msg));
    Value::map(m)
}

fn http_do(method: &str, url: &str, body: Option<&Value>, headers: Option<&Value>) -> Value {
    let mut has_ct = false;
    let mut req = ureq::request(method, url).timeout(Duration::from_secs(30));

    if let Some(Value::Map(h)) = headers {
        for (k, v) in h.borrow().iter() {
            if k.eq_ignore_ascii_case("content-type") {
                has_ct = true;
            }
            req = req.set(k, &v.display());
        }
    }

    let payload: Option<String> = match body {
        None => None,
        Some(Value::Nil) => None,
        Some(Value::Str(s)) => Some(s.clone()),
        Some(other) => {
            if !has_ct {
                req = req.set("Content-Type", "application/json");
            }
            Some(json_stringify(other))
        }
    };

    let result = match &payload {
        Some(p) => req.send_string(p),
        None => req.call(),
    };

    let resp = match result {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(e) => return http_error(e.to_string()),
    };

    let status = resp.status();
    let mut hm = BTreeMap::new();
    for n in resp.headers_names() {
        if let Some(v) = resp.header(&n) {
            hm.insert(n.to_lowercase(), Value::Str(v.to_string()));
        }
    }
    let text = resp.into_string().unwrap_or_default();

    let mut m = BTreeMap::new();
    m.insert("ok".to_string(), Value::Bool(status >= 200 && status < 300));
    m.insert("status".to_string(), Value::Num(status as f64));
    m.insert("body".to_string(), Value::Str(text));
    m.insert("headers".to_string(), Value::map(hm));
    Value::map(m)
}

// =====================================================================
// JSON
// =====================================================================

fn json_escape(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn json_stringify(v: &Value) -> String {
    match v {
        Value::Nil => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Num(n) => {
            if n.is_finite() {
                fmt_num(*n)
            } else {
                "null".to_string()
            }
        }
        Value::Str(s) => json_escape(s),
        Value::List(l) => {
            let items: Vec<String> = l.borrow().iter().map(json_stringify).collect();
            format!("[{}]", items.join(","))
        }
        Value::Map(m) => {
            let items: Vec<String> = m
                .borrow()
                .iter()
                .map(|(k, v)| format!("{}:{}", json_escape(k), json_stringify(v)))
                .collect();
            format!("{{{}}}", items.join(","))
        }
        Value::Func(_) | Value::Native(_) => "null".to_string(),
    }
}

struct J {
    c: Vec<char>,
    i: usize,
}

impl J {
    fn ws(&mut self) {
        while self.i < self.c.len() && self.c[self.i].is_whitespace() {
            self.i += 1;
        }
    }

    fn peek_is(&self, ch: char) -> bool {
        self.i < self.c.len() && self.c[self.i] == ch
    }

    fn expect(&mut self, ch: char) -> Result<(), String> {
        if self.peek_is(ch) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("json: esperava '{}' na posição {}", ch, self.i))
        }
    }

    fn lit(&mut self, w: &str, v: Value) -> Result<Value, String> {
        let n = w.chars().count();
        let end = (self.i + n).min(self.c.len());
        let got: String = self.c[self.i..end].iter().collect();
        if got == w {
            self.i += n;
            Ok(v)
        } else {
            Err(format!("json: valor inválido na posição {}", self.i))
        }
    }

    fn number(&mut self) -> Result<Value, String> {
        let st = self.i;
        while self.i < self.c.len()
            && (self.c[self.i].is_ascii_digit() || "+-.eE".contains(self.c[self.i]))
        {
            self.i += 1;
        }
        let t: String = self.c[st..self.i].iter().collect();
        t.parse::<f64>()
            .map(Value::Num)
            .map_err(|_| format!("json: número inválido na posição {}", st))
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut s = String::new();
        loop {
            if self.i >= self.c.len() {
                return Err("json: texto sem fechar".to_string());
            }
            let ch = self.c[self.i];
            self.i += 1;
            if ch == '"' {
                break;
            }
            if ch == '\\' {
                if self.i >= self.c.len() {
                    return Err("json: escape incompleto".to_string());
                }
                let e = self.c[self.i];
                self.i += 1;
                match e {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    'b' => s.push('\u{8}'),
                    'f' => s.push('\u{c}'),
                    'u' => {
                        let end = (self.i + 4).min(self.c.len());
                        let h: String = self.c[self.i..end].iter().collect();
                        self.i += 4;
                        let code = u32::from_str_radix(&h, 16).unwrap_or(0xFFFD);
                        s.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                    }
                    other => s.push(other),
                }
            } else {
                s.push(ch);
            }
        }
        Ok(s)
    }

    fn val(&mut self) -> Result<Value, String> {
        self.ws();
        if self.i >= self.c.len() {
            return Err("json: fim inesperado".to_string());
        }
        match self.c[self.i] {
            '{' => {
                self.i += 1;
                let mut m = BTreeMap::new();
                self.ws();
                if self.peek_is('}') {
                    self.i += 1;
                    return Ok(Value::map(m));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    self.expect(':')?;
                    let v = self.val()?;
                    m.insert(k, v);
                    self.ws();
                    if self.peek_is(',') {
                        self.i += 1;
                        continue;
                    }
                    self.expect('}')?;
                    break;
                }
                Ok(Value::map(m))
            }
            '[' => {
                self.i += 1;
                let mut v = Vec::new();
                self.ws();
                if self.peek_is(']') {
                    self.i += 1;
                    return Ok(Value::list(v));
                }
                loop {
                    let x = self.val()?;
                    v.push(x);
                    self.ws();
                    if self.peek_is(',') {
                        self.i += 1;
                        continue;
                    }
                    self.expect(']')?;
                    break;
                }
                Ok(Value::list(v))
            }
            '"' => Ok(Value::Str(self.string()?)),
            't' => self.lit("true", Value::Bool(true)),
            'f' => self.lit("false", Value::Bool(false)),
            'n' => self.lit("null", Value::Nil),
            _ => self.number(),
        }
    }
}

fn json_parse(s: &str) -> Result<Value, String> {
    let mut j = J {
        c: s.chars().collect(),
        i: 0,
    };
    let v = j.val()?;
    j.ws();
    if j.i < j.c.len() {
        return Err(format!("json: sobrou lixo na posição {}", j.i));
    }
    Ok(v)
}
