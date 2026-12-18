# Instalação

## Um comando só

```sh
curl -fsSL https://raw.githubusercontent.com/euzinho00000888-hue/3am/main/install.sh | sh
```

O script instala o Rust (só no Termux, automaticamente), compila a 3AM e cria o comando `3am`.

## Termux (Android)

```sh
pkg update && pkg upgrade -y
pkg install -y curl
curl -fsSL https://raw.githubusercontent.com/euzinho00000888-hue/3am/main/install.sh | sh
```

A compilação no celular leva alguns minutos (a primeira vez baixa e compila as dependências de HTTPS).

## Manualmente

```sh
git clone https://github.com/euzinho00000888-hue/3am
cd 3am
cargo build --release
./target/release/threeam version
```

O binário se chama `threeam` (nomes de pacote do Cargo não podem começar com número).
O instalador cria o atalho `3am` pra você. Manualmente: `ln -s $(pwd)/target/release/threeam ~/.cargo/bin/3am`.

## Testando

```sh
3am version
3am examples/ola.3am
```
