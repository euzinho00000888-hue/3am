# Modos: interpretada e compilada

A 3AM tem dois motores de execução para o mesmo código. Você escolhe na primeira linha do arquivo:

```
3am mode = interpretada
```
```
3am mode = compilada
```

(também aceita `interpreted` / `compiled`). Sem diretiva, o padrão é **interpretada**.

| | Interpretada | Compilada |
|---|---|---|
| Como roda | percorre a árvore do programa (AST) | traduz para bytecode e executa numa VM |
| Início | imediato | uma pequena etapa de compilação |
| Velocidade | boa | geralmente bem mais rápida em laços e recursão |
| Erros de `break`/`continue` fora de laço | ao executar | antes de rodar |

O comportamento da linguagem é o mesmo nos dois modos.

## Forçando pela linha de comando

```sh
3am programa.3am --mode compilada
```

A flag ganha da diretiva do arquivo.

## `3am build`: executável standalone

```sh
3am build programa.3am -o programa
./programa
```

Gera um único arquivo executável que carrega o runtime da 3AM + seu código, e roda em modo compilado.
Quem for usar **não precisa ter a 3AM instalada**, mas o executável só roda na mesma plataforma em que foi gerado
(gerou no Termux/arm64, roda em Android/arm64).

### Sendo transparentes

"Compilada" aqui significa **bytecode + máquina virtual**, como Python, Lua ou Java.
O `3am build` empacota o runtime junto do programa; ele não gera código de máquina nativo.
Compilação nativa (via LLVM/Cranelift) está no roadmap.
