# 3AM 🌙

> A linguagem de programação que nasceu às 3 da manhã. Começou como piada, mas funciona de verdade.

3AM é uma linguagem de uso geral (scripts de terminal, automação, clientes HTTP e mais),
escrita em **Rust**, com **HTTP nativo** e **dois modos de execução** que você escolhe
dentro do próprio código:

```
3am mode = interpretada    // roda direto, bom pra testar
3am mode = compilada       // vira bytecode e roda numa VM, bem mais rápido
```

```
3am mode = interpretada

fn saudar(nome) {
    return "Bom dia, " + nome + "! (são 3 da manhã)"
}

say(saudar("mundo"))

let r = http.get("https://api.github.com/zen")
say(r.body)
```

## Instalação

```sh
curl -fsSL https://raw.githubusercontent.com/euzinho00000888-hue/3am/main/install.sh | sh
```

Funciona em Linux, macOS e **Termux (Android)**. Detalhes em [docs/01-instalacao.md](docs/01-instalacao.md).

## Uso rápido

```sh
3am ola.3am                 # roda um programa
3am ola.3am --mode compilada  # força o modo
3am build ola.3am -o ola    # gera um executável standalone
3am repl                    # console interativo
```

## Documentação

| Página | Conteúdo |
|---|---|
| [01 · Instalação](docs/01-instalacao.md) | Linux, macOS, Termux |
| [02 · Sintaxe](docs/02-sintaxe.md) | Variáveis, funções, laços, listas, mapas |
| [03 · Biblioteca padrão](docs/03-biblioteca.md) | Todas as funções nativas |
| [04 · HTTP](docs/04-http.md) | `http.get`, `http.post`, JSON |
| [05 · Modos](docs/05-modos.md) | Interpretada vs compilada, `3am build` |
| [06 · CLI](docs/06-cli.md) | Todos os comandos |

Exemplos prontos na pasta [`examples/`](examples).

## Como funciona por dentro

`código → lexer → parser → AST → (interpretador de árvore | compilador de bytecode + VM)`

Tudo em Rust, sem runtime externo. A única dependência é a [`ureq`](https://crates.io/crates/ureq) (HTTP/HTTPS).

## Status

Versão `0.1.0`, experimental. Veja o que falta na [seção de limitações](docs/02-sintaxe.md#limitações-da-v010).

## Licença

MIT
