# Biblioteca padrão

## Globais

| Função | O que faz |
|---|---|
| `say(...)` | imprime com espaço entre os valores e quebra de linha |
| `print(...)` | imprime sem quebra de linha |
| `input(prompt?)` | lê uma linha (`nil` no fim da entrada) |
| `len(x)` | tamanho de texto, lista ou mapa |
| `str(x)` / `num(x)` | converte (`num("abc")` dá `nil`) |
| `type(x)` | nome do tipo |
| `range(fim)`, `range(ini, fim)`, `range(ini, fim, passo)` | lista de números |
| `push(lista, x)` / `pop(lista)` | adiciona / remove do fim |
| `keys(mapa)` / `values(mapa)` / `has(mapa, chave)` | |
| `contains(x, item)` | texto em texto, item em lista, chave em mapa |
| `slice(x, ini, fim?)` | pedaço de texto ou lista (aceita índice negativo) |
| `sort(lista)` | nova lista ordenada (só números ou só textos) |
| `upper`, `lower`, `trim` | texto |
| `split(txt, sep)` / `join(lista, sep)` | |
| `replace(txt, de, para)` | |
| `starts_with(txt, p)` / `ends_with(txt, p)` | |
| `assert(cond, msg?)` | erro se `cond` for falso |
| `exit(codigo?)` | encerra o programa |

## `math`

`math.floor`, `math.ceil`, `math.round`, `math.abs`, `math.sqrt`, `math.pow(a, b)`,
`math.min(a, b)`, `math.max(a, b)`, `math.random()` (0 a 1), `math.pi()`.

## `time`

`time.now()` (segundos desde 1970), `time.ms()` (milissegundos), `time.sleep(segundos)`.

## `fs`

`fs.read(caminho)`, `fs.write(caminho, texto)`, `fs.append(caminho, texto)`,
`fs.exists(caminho)`, `fs.list(pasta)`, `fs.mkdir(pasta)`, `fs.remove(caminho)`.

Falhas (arquivo inexistente etc.) encerram o programa com mensagem; use `fs.exists` antes.

## `os`

| Função | O que faz |
|---|---|
| `os.args()` | lista de argumentos passados depois do arquivo |
| `os.env(nome)` | variável de ambiente (ou `nil`) |
| `os.exec(comando)` | roda no shell, devolve `{ok, code, out, err}` |
| `os.platform()` | `"linux"`, `"android"`, `"macos"`... |
| `os.exit(codigo?)` | igual a `exit` |

## `json`

`json.parse(texto)` e `json.stringify(valor)`.

## `http`

Veja [HTTP](04-http.md).
