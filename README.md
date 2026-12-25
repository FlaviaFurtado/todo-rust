# TO-DO em Rust (`todo` & `todo-ui`)

Gerenciador de tarefas leve, minimalista e local, escrito em **Rust**. Oferece duas formas de uso — **terminal (`todo`)** e **interface gráfica (`todo-ui`)** — sincronizadas automaticamente através do mesmo arquivo JSON (`~/.local/share/todo/tarefas.json`).

---

## Utilidade

Ideal para manter suas pendências do dia a dia sempre à vista sem depender de nuvem, navegador ou aplicativos pesados:

- **`todo` (CLI):** gerencie tarefas direto do terminal, de qualquer pasta — adicionar, listar, filtrar por status (`--pendentes` / `--concluidas`), concluir, remover e limpar tarefas feitas.
- **`todo-ui` (Interface gráfica):** janela minimalista com fundo preto (`#000000`), letras brancas (`#FFFFFF`), cards arredondados para cada tarefa, filtros rápidos e botão **Fixar no topo** (*Always-on-Top* no X11) para manter a lista visível acima de outras abas e janelas.
- **Sincronização automática:** alterações feitas pelo `todo` no terminal aparecem na janela do `todo-ui` (checagem a cada 1 segundo), e vice-versa.

---

## Linguagem

- **Rust** (`edition = "2024"`) — compilação nativa em binários autocontidos, sem runtime interpretado nem Electron.

---

## Bibliotecas (crates) utilizadas

| Crate | Versão | Uso |
|---|---|---|
| [`clap`](https://crates.io/crates/clap) (`derive`) | `4.6` | Construção da interface de linha de comando (`todo`) e geração automática de `--help` |
| [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) (`default_fonts`, `glow`, `x11`) | `0.31` | Interface gráfica nativa (`todo-ui`) e controle *Always-on-Top* |
| [`serde`](https://crates.io/crates/serde) (`derive`) | `1.0` | Serialização e desserialização das estruturas de tarefas |
| [`serde_json`](https://crates.io/crates/serde_json) | `1.0` | Persistência das tarefas em JSON |
| Biblioteca padrão (`std`) | — | Escrita atômica, backup automático, permissões Unix (`0700`/`0600`) e checagem de modificações |

---

## Proteção de dados

Implementada diretamente com `std`, sem dependências extras:

- **Escrita atômica:** salva primeiro em um arquivo temporário (`.tmp.<pid>`) na mesma pasta, executa `sync_all()` para garantir gravação em disco e só então substitui o destino com `fs::rename`. Evita arquivos truncados ou corrompidos em caso de queda de energia ou fechamento inesperado.
- **Backup automático + recuperação:** antes de sobrescrever um `tarefas.json` válido, cria/atualiza uma cópia atômica em `tarefas.json.bak`. Se o arquivo principal estiver ausente ou corrompido ao abrir, `ListaTarefas::carregar` recupera automaticamente a partir do backup válido.
- **Permissões privadas (Linux/Unix):** cria a pasta de dados com permissão `0700` (`drwx------`) e grava `tarefas.json` e `tarefas.json.bak` com `0600` (`-rw-------`).
- **Trava contra sobrescrita na GUI:** se o carregamento/recarregamento falhar (ex.: arquivo corrompido sem backup válido), o `todo-ui` exibe o erro e bloqueia gravações até o problema ser resolvido, evitando sobrescrever os dados com uma lista vazia.

---

## Consumo de memória e tamanho

Valores medidos em Linux `x86_64` (build `--release`):

| Componente | Tamanho em disco | Consumo estimado de RAM | Observações |
|---|---|---|---|
| `todo` (CLI) | **~1,2 MB** | **~2–4 MB** durante a execução | Executa em ~0,01s e encerra imediatamente |
| `todo-ui` (GUI) | **~8,3 MB** | **~30–60 MB** em uso | ~0% de CPU em repouso (maior parte da RAM vem do contexto OpenGL/Mesa) |
| `tarefas.json` | **poucas centenas de bytes** | — | Armazenado localmente em `~/.local/share/todo/tarefas.json` |

Em comparação, aplicativos desktop equivalentes baseados em **Electron** costumam ocupar **150–300 MB no disco** e **200–500 MB de RAM** apenas abertos.

---

## Instalação e uso

### Pré-requisitos
- [Rust e Cargo](https://rustup.rs/) instalados
- Linux com servidor gráfico X11 e suporte OpenGL/Mesa (para o `todo-ui`)

### Clonar e instalar

```bash
git clone https://github.com/FlaviaFurtado/todo-rust.git
cd todo-rust
cargo install --path .
```

Os binários `todo` e `todo-ui` serão instalados em `~/.cargo/bin/`.

### Comandos do CLI (`todo`)

```bash
todo add "Estudar ownership em Rust"   # adiciona uma nova tarefa
todo list                              # lista todas as tarefas
todo list --pendentes                  # lista apenas pendentes
todo list --concluidas                 # lista apenas concluídas
todo done 1                            # marca a tarefa #1 como concluída
todo remove 1                          # remove a tarefa #1
todo clear                             # remove todas as tarefas concluídas
todo --help                            # exibe a ajuda completa
```

### Abrir a interface gráfica (`todo-ui`)

```bash
todo-ui
```

Na janela, clique em **Fixar no topo** para mantê-la sobre outras abas e programas.

---

## Desenvolvimento e testes

```bash
cargo test                  # executa os 10 testes unitários
cargo clippy --all-targets  # análise estática de código
cargo fmt --check           # verifica formatação padrão Rust
```

### Estrutura do projeto

```text
src/
├── lib.rs          # expõe o módulo compartilhado `tarefas`
├── tarefas.rs      # lógica, persistência JSON, backup, escrita atômica e testes
├── main.rs         # binário `todo` (CLI com clap)
└── bin/
    └── todo_ui.rs  # binário `todo-ui` (GUI com eframe/egui)
```

---

## Dados locais

Suas tarefas ficam salvas em `$XDG_DATA_HOME/todo/tarefas.json` (ou `~/.local/share/todo/tarefas.json`). Arquivos de tarefas pessoais (`tarefas.json`, `tarefas.json.bak` e `*.tmp.*`) são ignorados pelo `.gitignore` para nunca irem acidentalmente para o repositório.
