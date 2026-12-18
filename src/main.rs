mod ast;
mod builtins;
mod compiler;
mod interp;
mod lexer;
mod parser;
mod value;
mod vm;

use std::io::{Read, Seek, SeekFrom, Write};
use std::process;

const VERSION: &str = "0.1.0";
const MAGIC: &[u8] = b"3AMPAYLOAD1";
const BIG_STACK: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Interpreted,
    Compiled,
}

fn parse_mode(s: &str) -> Option<Mode> {
    match s.trim().to_lowercase().as_str() {
        "interpreted" | "interpretada" | "interpretado" | "interpret" | "i" => {
            Some(Mode::Interpreted)
        }
        "compiled" | "compilada" | "compilado" | "compile" | "c" => Some(Mode::Compiled),
        _ => None,
    }
}

/// Procura a linha `3am mode = interpretada|compilada` e a remove do código.
fn extract_directive(src: &str) -> Result<(Option<Mode>, String), String> {
    let mut mode = None;
    let mut out = String::new();
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("3am mode") || t.starts_with("3am modo") {
            let after = t["3am mode".len()..].trim_start();
            let after = match after.strip_prefix('=') {
                Some(r) => r,
                None => {
                    return Err(
                        "diretiva inválida, use: 3am mode = interpretada | compilada".to_string(),
                    )
                }
            };
            let val = after
                .split("//")
                .next()
                .unwrap_or("")
                .split('#')
                .next()
                .unwrap_or("");
            match parse_mode(val) {
                Some(m) => mode = Some(m),
                None => {
                    return Err(format!(
                        "modo desconhecido '{}' (use interpretada ou compilada)",
                        val.trim()
                    ))
                }
            }
            out.push('\n');
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok((mode, out))
}

fn run_source(src: &str, mode: Mode) -> Result<(), String> {
    let toks = lexer::lex(src)?;
    let prog = parser::parse(toks)?;
    match mode {
        Mode::Interpreted => {
            let mut it = interp::Interp::new();
            it.run(&prog)
        }
        Mode::Compiled => {
            let c = compiler::compile(&prog)?;
            vm::run(&c)
        }
    }
}

fn run_in_big_thread(src: String, mode: Mode, script_args: Vec<String>) -> Result<(), String> {
    let handle = std::thread::Builder::new()
        .stack_size(BIG_STACK)
        .spawn(move || {
            builtins::set_script_args(script_args);
            run_source(&src, mode)
        })
        .map_err(|e| e.to_string())?;
    match handle.join() {
        Ok(r) => r,
        Err(_) => Err("o programa quebrou inesperadamente (panic)".to_string()),
    }
}

fn exit_with(r: Result<(), String>) -> ! {
    let _ = std::io::stdout().flush();
    match r {
        Ok(()) => process::exit(0),
        Err(e) => {
            eprintln!("3am: erro: {}", e);
            process::exit(1);
        }
    }
}

fn read_payload() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let mut f = std::fs::File::open(exe).ok()?;
    let total = f.metadata().ok()?.len();
    let tail = (MAGIC.len() + 8) as u64;
    if total < tail {
        return None;
    }
    f.seek(SeekFrom::Start(total - tail)).ok()?;
    let mut buf = vec![0u8; tail as usize];
    f.read_exact(&mut buf).ok()?;
    if &buf[8..] != MAGIC {
        return None;
    }
    let mut lb = [0u8; 8];
    lb.copy_from_slice(&buf[..8]);
    let n = u64::from_le_bytes(lb);
    if n > total - tail {
        return None;
    }
    f.seek(SeekFrom::Start(total - tail - n)).ok()?;
    let mut src = vec![0u8; n as usize];
    f.read_exact(&mut src).ok()?;
    String::from_utf8(src).ok()
}

fn print_help() {
    println!("3AM {} - a linguagem que nasceu às 3 da manhã", VERSION);
    println!();
    println!("USO:");
    println!("  3am arquivo.3am [args...]        roda um programa");
    println!("  3am run arquivo.3am [args...]    mesma coisa");
    println!("      --mode interpretada|compilada   força o modo (ganha da diretiva)");
    println!("  3am build arquivo.3am [-o saida] gera um executável standalone");
    println!("  3am repl                         console interativo");
    println!("  3am version                      mostra a versão");
    println!();
    println!("No topo do arquivo você pode escolher o modo:");
    println!("  3am mode = interpretada");
    println!("  3am mode = compilada");
    println!();
    println!("Docs: https://github.com/euzinho00000888-hue/3am/tree/main/docs");
}

fn cmd_run(rest: &[String]) -> ! {
    let mut mode_flag: Option<Mode> = None;
    let mut file: Option<String> = None;
    let mut script_args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        let a = rest[i].as_str();
        if file.is_none() && (a == "--mode" || a == "-m") {
            i += 1;
            let v = rest.get(i).cloned().unwrap_or_default();
            match parse_mode(&v) {
                Some(m) => mode_flag = Some(m),
                None => {
                    eprintln!("3am: modo desconhecido '{}' (use interpretada ou compilada)", v);
                    process::exit(2);
                }
            }
        } else if file.is_none() {
            file = Some(rest[i].clone());
        } else {
            script_args.push(rest[i].clone());
        }
        i += 1;
    }
    let file = match file {
        Some(f) => f,
        None => {
            eprintln!("uso: 3am run arquivo.3am");
            process::exit(2);
        }
    };
    let src = match std::fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("3am: não consegui ler '{}': {}", file, e);
            process::exit(1);
        }
    };
    let (directive, clean) = match extract_directive(&src) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("3am: erro: {}", e);
            process::exit(1);
        }
    };
    let mode = mode_flag.or(directive).unwrap_or(Mode::Interpreted);
    exit_with(run_in_big_thread(clean, mode, script_args));
}

fn cmd_build(rest: &[String]) -> ! {
    let mut file: Option<String> = None;
    let mut out: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == "-o" || rest[i] == "--out" {
            i += 1;
            out = rest.get(i).cloned();
        } else if file.is_none() {
            file = Some(rest[i].clone());
        }
        i += 1;
    }
    let file = match file {
        Some(f) => f,
        None => {
            eprintln!("uso: 3am build arquivo.3am [-o saida]");
            process::exit(2);
        }
    };
    let src = match std::fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("3am: não consegui ler '{}': {}", file, e);
            process::exit(1);
        }
    };

    // valida antes de empacotar
    let check = extract_directive(&src).and_then(|(_, clean)| {
        let toks = lexer::lex(&clean)?;
        let prog = parser::parse(toks)?;
        compiler::compile(&prog)?;
        Ok(())
    });
    if let Err(e) = check {
        eprintln!("3am: erro: {}", e);
        process::exit(1);
    }

    let out_path = out.unwrap_or_else(|| {
        std::path::Path::new(&file)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "programa".to_string())
    });

    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("3am: não achei o próprio executável: {}", e);
            process::exit(1);
        }
    };
    let mut data = match std::fs::read(&exe) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("3am: não consegui ler o executável: {}", e);
            process::exit(1);
        }
    };
    data.extend_from_slice(src.as_bytes());
    data.extend_from_slice(&(src.len() as u64).to_le_bytes());
    data.extend_from_slice(MAGIC);

    if let Err(e) = std::fs::write(&out_path, &data) {
        eprintln!("3am: não consegui escrever '{}': {}", out_path, e);
        process::exit(1);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&out_path) {
            let mut perm = meta.permissions();
            perm.set_mode(0o755);
            let _ = std::fs::set_permissions(&out_path, perm);
        }
    }
    println!("3am: gerado '{}' ({} bytes). Rode com ./{}", out_path, data.len(), out_path);
    process::exit(0);
}

fn repl_loop() {
    println!("3AM {} - REPL (digite 'sair' ou Ctrl+D pra sair)", VERSION);
    let mut it = interp::Interp::new();
    let stdin = std::io::stdin();
    loop {
        let mut buf = String::new();
        print!("3am> ");
        let _ = std::io::stdout().flush();
        loop {
            let mut line = String::new();
            let n = stdin.read_line(&mut line).unwrap_or(0);
            if n == 0 {
                if buf.is_empty() {
                    println!();
                    process::exit(0);
                }
                break;
            }
            if buf.is_empty() && matches!(line.trim(), "sair" | "exit" | "quit") {
                process::exit(0);
            }
            buf.push_str(&line);
            let depth: i32 = buf
                .chars()
                .map(|c| match c {
                    '{' | '(' | '[' => 1,
                    '}' | ')' | ']' => -1,
                    _ => 0,
                })
                .sum();
            if depth <= 0 {
                break;
            }
            print!("...  ");
            let _ = std::io::stdout().flush();
        }
        if buf.trim().is_empty() {
            continue;
        }
        let parsed = lexer::lex(&buf).and_then(parser::parse);
        match parsed {
            Err(e) => eprintln!("erro: {}", e),
            Ok(prog) => {
                it.register(&prog);
                for s in &prog {
                    match it.run_repl_stmt(s) {
                        Ok(Some(v)) => {
                            if !matches!(v, value::Value::Nil) {
                                println!("{}", v.repr());
                            }
                        }
                        Ok(None) => {}
                        Err(e) => {
                            eprintln!("erro: {}", e);
                            it.reset_after_error();
                            break;
                        }
                    }
                }
            }
        }
    }
}

fn repl() -> ! {
    let h = std::thread::Builder::new()
        .stack_size(BIG_STACK)
        .spawn(repl_loop);
    match h {
        Ok(handle) => {
            let _ = handle.join();
            process::exit(0);
        }
        Err(e) => {
            eprintln!("3am: não consegui iniciar o REPL: {}", e);
            process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // executável gerado por `3am build`: roda o programa embutido
    if let Some(src) = read_payload() {
        let extra: Vec<String> = args.iter().skip(1).cloned().collect();
        exit_with(run_in_big_thread(src, Mode::Compiled, extra));
    }

    match args.get(1).map(|s| s.as_str()) {
        None | Some("help") | Some("--help") | Some("-h") => print_help(),
        Some("version") | Some("--version") | Some("-V") => println!("3AM {}", VERSION),
        Some("repl") => repl(),
        Some("run") => cmd_run(&args[2..]),
        Some("build") => cmd_build(&args[2..]),
        Some(other) => {
            if other.ends_with(".3am") || std::path::Path::new(other).exists() {
                cmd_run(&args[1..]);
            } else {
                eprintln!("3am: comando desconhecido '{}'. Tente: 3am help", other);
                process::exit(2);
            }
        }
    }
}
