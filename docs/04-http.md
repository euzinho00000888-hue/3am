# HTTP nativo

Cliente HTTP/HTTPS embutido, sem nenhuma biblioteca para importar.

```
let r = http.get("https://api.github.com/zen")
say(r.status, r.body)
```

## Funções

| Chamada | Método |
|---|---|
| `http.get(url, headers?)` | GET |
| `http.post(url, corpo?, headers?)` | POST |
| `http.put(url, corpo?, headers?)` | PUT |
| `http.delete(url, headers?)` | DELETE |
| `http.request(metodo, url, corpo?, headers?)` | qualquer método |

- **`headers`** é um mapa: `{"Authorization": "Bearer abc", "Accept": "application/json"}`.
- **`corpo`** pode ser um texto (enviado como está) ou um **mapa/lista**, que é convertido
  automaticamente em JSON com `Content-Type: application/json`.

## Resposta

Sempre um mapa (nunca derruba o programa por erro de rede):

| Campo | Significado |
|---|---|
| `ok` | `true` se o status for 2xx |
| `status` | código HTTP (`0` se não conseguiu conectar) |
| `body` | corpo da resposta (texto) |
| `headers` | mapa com os cabeçalhos (chaves em minúsculas) |
| `error` | só existe se houve falha de rede/TLS |

Timeout: 30 segundos.

## Exemplo completo

```
let res = http.get("https://api.github.com/repos/rust-lang/rust", {"Accept": "application/json"})
if not res.ok {
    say("erro:", res.status, res.error)
    exit(1)
}
let repo = json.parse(res.body)
say(repo.full_name, "tem", repo.stargazers_count, "estrelas")
```
