# Sintaxe

Arquivos de código usam a extensão `.3am`. Comentários: `// assim` ou `# assim`.
Ponto e vírgula é **opcional**. Se uma linha começar com `(` ou `[`, o parser não a junta com a linha de cima.

## Valores

| Tipo | Exemplo | `type()` |
|---|---|---|
| nil | `nil` | `"nil"` |
| bool | `true`, `false` | `"bool"` |
| número | `42`, `3.14` | `"numero"` |
| texto | `"oi"` ou `'oi'` | `"texto"` |
| lista | `[1, "dois", true]` | `"lista"` |
| mapa | `{nome: "Ana", "idade": 30}` | `"mapa"` |
| função | `say`, uma `fn` | `"funcao"` |

Só `nil` e `false` são falsos. `0` e `""` são verdadeiros.
Listas e mapas são passados **por referência**.
Mapas imprimem com as chaves em ordem alfabética.

## Variáveis

```
let x = 10          // cria
x = x + 1           // altera (precisa ter sido criada com let)
x += 5              // também: -=  *=  /=
```

## Operadores

`+ - * / %`, `== != < <= > >=`, `and`/`&&`, `or`/`||`, `not`/`!`, `-x`.

- `"a" + 1` vira `"a1"` (texto + qualquer coisa concatena).
- `"ha" * 3` vira `"hahaha"`.
- `[1] + [2]` vira `[1, 2]`.
- `and` e `or` têm curto-circuito e devolvem um dos operandos.

## Controle de fluxo

```
if x > 10 {
    say("grande")
} else if x > 5 {
    say("médio")
} else {
    say("pequeno")
}

while x > 0 { x -= 1 }

for item in [1, 2, 3] { say(item) }
for letra in "abc" { say(letra) }
for chave in {a: 1} { say(chave) }
for i in range(10) { if i == 5 { break } else { continue } }
```

Não precisa de parênteses na condição. As chaves `{ }` são obrigatórias.

## Funções

Declaradas **no nível principal** do arquivo e disponíveis em todo o programa (mesmo antes da declaração).

```
fn soma(a, b) {
    return a + b
}
say(soma(2, 3))
```

Sem `return`, a função devolve `nil`. Número errado de argumentos é erro.

## Listas, mapas e texto

```
let l = [10, 20, 30]
say(l[0], l[-1])        // 10 30
l[1] = 99
push(l, 40)

let m = {a: 1}
m.b = 2                 // m["b"] = 2
say(m.a, m["b"], m.nao_existe)   // 1 2 nil

say("3am"[0])           // 3
```

## Escopo

Variáveis criadas com `let` no nível principal são **globais** (funções enxergam).
Variáveis dentro de `{ }` ou de funções são locais ao bloco.
Funções enxergam seus parâmetros, suas locais e as globais.

## Nomes reservados

Palavras-chave: `let fn if else while for in return break continue true false nil and or not`.
Namespaces nativos: `http fs os time math json`. Não use esses nomes como variáveis.

## Limitações da v0.1.0

- Sem closures (funções não capturam variáveis locais de outras funções).
- Sem `struct`/classes, sem módulos/`import`, sem `try/catch` (erros encerram o programa; funções HTTP devolvem `ok`/`error`).
- Sem funções anônimas nem funções de ordem superior nativas (`map`, `filter`).
- Sem servidor HTTP (só cliente).
- O "modo compilado" gera bytecode + VM, não código de máquina nativo ([entenda](05-modos.md)).
