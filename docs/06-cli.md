# Linha de comando

```
3am arquivo.3am [args...]         roda um programa
3am run arquivo.3am [args...]     mesma coisa
    --mode interpretada|compilada força o modo
3am build arquivo.3am [-o saida]  executável standalone
3am repl                          console interativo
3am version                       versão
3am help                          ajuda
```

Argumentos depois do arquivo ficam disponíveis em `os.args()`.

Códigos de saída: `0` sucesso, `1` erro (de leitura, sintaxe ou execução), `2` uso incorreto.
Erros aparecem em `stderr` no formato `3am: erro: mensagem`. Erros de sintaxe incluem o número da linha.

## REPL

```
$ 3am repl
3am> let x = 21
3am> x * 2
42
3am> fn dobro(n) { return n * 2 }
3am> dobro(x)
42
3am> sair
```

Blocos com `{ }` abertos continuam na linha seguinte (`...`).
