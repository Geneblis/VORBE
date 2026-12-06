# Configuração e Build

Guia de requisitos, execução, testes, redução do tamanho de artefatos de debug e geração da documentação offline do VORBE.

## Pré-requisitos

- **Rust Toolchain** (edição 2024) com `cargo` e `rustc`.
- **Visual Studio Build Tools** (Windows) com componente C++ (`link.exe`) para compilação de scripts e binários nativos.
- **Python 3.9+** e **Pandoc** (e opcionalmente `mmdc` para diagramas Mermaid) caso deseje reconstruir a documentação offline.

## Comandos Principais

```powershell
cargo run
cargo test
cargo check --all-targets
```

O manifesto declara `bevy` (`0.20.1`), `bevy_egui` (`0.43.1`) e `rfd` (`0.17`), utilizando `opt-level = 1` para o pacote principal e `opt-level = 3` para dependências em modo `dev`, garantindo fluidez no viewport mesmo durante o desenvolvimento.[^1]

## Redução do Tamanho da Pasta `target/`

Em modo debug padrão, os símbolos de depuração das dependências (`.pdb` / DWARF) e o cache incremental fazem a pasta `target/` crescer para cerca de 8–10 GB. Para aproximá-la de ~2 GB sem perder desempenho no viewport:

```toml
[profile.dev]
debug = "line-tables-only"
opt-level = 1
incremental = false

[profile.dev.package."*"]
debug = 0
opt-level = 2
```

Também é possível compartilhar um único diretório de build entre projetos via variável `CARGO_TARGET_DIR` ou limpar artefatos antigos com `cargo sweep`.

## Reconstruindo a Documentação Offline

Após editar arquivos Markdown dentro de `.docs/`, gere novamente `.docs/index.html` executando:

```powershell
python <path-to-offline-docs>/scripts/build.py --docs .docs --title "VORBE Documentation"
```

O arquivo gerado `.docs/index.html` é autocontido e pode ser aberto diretamente no navegador sem servidor web.

## Referências

[^1]: Dependências e perfis de compilação em `Cargo.toml` (linhas 1–16).
