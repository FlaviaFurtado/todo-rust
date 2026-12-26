<p align="center">
  <a href="README.md">English</a> · <strong>Português (BR)</strong>
</p>

# TO-DO em Rust (`todo` & `todo-ui`)

Gerenciador de tarefas leve, minimalista e local, escrito em **Rust**. Oferece duas formas de uso — **terminal (`todo`)** e **interface gráfica (`todo-ui`)** — sincronizadas automaticamente através do mesmo arquivo JSON (`~/.local/share/todo/tarefas.json` no Linux ou `%APPDATA%\todo\tarefas.json` no Windows).

<p align="center">
  <img src="assets/todo-ui-preview.png" alt="Interface minimalista do TO-DO em Rust" width="380" />
</p>

---

## Utilidade

Ideal para manter suas pendências do dia a dia sempre à vista sem depender de nuvem, navegador ou aplicativos pesados:

- **`todo` (CLI):** gerencie tarefas direto do terminal, de qualquer pasta — adicionar, listar, filtrar por status (`--pendentes` / `--concluidas`), concluir, remover e limpar tarefas feitas.
- **`todo-ui` (Interface gráfica):** janela minimalista com fundo preto (`#000000`), letras brancas (`#FFFFFF`), cards arredondados para cada tarefa (com data e hora de criação adaptadas à região do sistema operacional, salvas em ISO 8601), filtros rápidos e botão **Fixar no topo** (*Always-on-Top* no X11) para manter a lista visível acima de outras abas e janelas.
- **Sincronização automática:** alterações feitas pelo `todo` no terminal aparecem na janela do `todo-ui` (checagem a cada 1 segundo), e vice-versa.

---

## Linguagem

- **Rust** (`edition = "2024"`) — compilação nativa em binários autocontidos, sem runtime interpretado nem Electron.

---

## Bibliotecas (crates) utilizadas

| Crate | Versão | Uso |
|---|---|---|
| [`clap`](https://crates.io/crates/clap) (`derive`) | `4.6` | Construção da interface de linha de comando (`todo`) e geração automática de `--help` |
| [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) (`default_fonts`, `glow`, Linux `x11` + `wayland`) | `0.31` | Interface gráfica nativa (`todo-ui`) e controle *Always-on-Top* |
| [`serde`](https://crates.io/crates/serde) (`derive`) | `1.0` | Serialização e desserialização das estruturas de tarefas |
| [`serde_json`](https://crates.io/crates/serde_json) | `1.0` | Persistência das tarefas em JSON |
| [`chrono`](https://crates.io/crates/chrono) (`clock`, `std`) | `0.4` | Registro de data/hora de criação em ISO 8601 e formatação local |
| [`sys-locale`](https://crates.io/crates/sys-locale) | `0.3` | Detecção leve da região do sistema operacional para exibir a data no formato local |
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

Valores medidos em Linux `x86_64` (build `--release` com `lto = "thin"` e `strip = true`):

| Componente | Tamanho em disco | Consumo estimado de RAM | Observações |
|---|---|---|---|
| `todo` (CLI) | **~0,9 MB** | **~2–4 MB** durante a execução | Executa em ~0,01s e encerra imediatamente |
| `todo-ui` (GUI) | **~7,3 MB** | **~30–60 MB** em uso | ~0% de CPU em repouso (maior parte da RAM vem do contexto OpenGL/Mesa) |
| Downloads na Release | **~2,6–4,6 MB** | — | Instaladores/executáveis prontos para Linux e Windows |
| `tarefas.json` | **poucas centenas de bytes** | — | Armazenado localmente |

Em comparação, aplicativos desktop equivalentes baseados em **Electron** costumam ocupar **150–300 MB no disco** e **200–500 MB de RAM** apenas abertos.

---

## Baixar pronto (sem precisar programar)

Acesse a **[página de Releases](https://github.com/FlaviaFurtado/todo-rust/releases/latest)** e baixe o arquivo para o seu sistema:

- **Windows:**
  - Baixe **`todo-ui-windows-x86_64.exe`** e dê **dois cliques** para abrir a interface diretamente. *(Como é um aplicativo independente sem certificado pago, o Windows SmartScreen pode exibir um aviso — clique em **Mais informações → Executar assim mesmo**.)*
  - Se também quiser o comando `todo` no terminal, baixe **`todo-rust-windows-x86_64.zip`**.
- **Linux Mint / Ubuntu / Debian:**
  - Baixe o arquivo **`.deb`**, dê **dois cliques** e clique em **Instalar**. Ele já adiciona o app **To-Do** ao menu de aplicativos e o comando `todo` ao terminal.
- **Outras distribuições Linux:**
  - Baixe **`todo-rust-linux-x86_64.tar.gz`**, extraia e execute `./todo-ui` ou `./todo`.

Suas tarefas são salvas automaticamente em `~/.local/share/todo/tarefas.json` (Linux) ou `%APPDATA%\todo\tarefas.json` (Windows).

---

## Compilar a partir do código-fonte (passo a passo)

Guia completo para quem está instalando do zero no **Linux Mint, Ubuntu ou Debian**:

### Passo 1 — Instalar dependências básicas

Abra o terminal e execute:

```bash
sudo apt update && sudo apt install -y curl git build-essential
```

- `curl`: baixa o instalador do Rust.
- `git`: baixa o código deste repositório.
- `build-essential`: fornece o linker C necessário para compilar programas em Rust.
- *(A interface `todo-ui` usa X11/Wayland e OpenGL/Mesa, que já vêm instalados por padrão no Linux Mint e no Ubuntu.)*

### Passo 2 — Instalar o Rust e o Cargo

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

1. Quando o instalador perguntar, aperte **Enter** para aceitar a opção padrão (`1`).
2. **Feche e abra um novo terminal** (ou rode `source "$HOME/.cargo/env"` no terminal atual).
3. Confirme que funcionou:

```bash
rustc --version && cargo --version
```

### Passo 3 — Baixar e instalar o `todo` e o `todo-ui`

```bash
git clone https://github.com/FlaviaFurtado/todo-rust.git
cd todo-rust
cargo install --path .
```

A primeira compilação baixa e compila as bibliotecas (leva cerca de 1 minuto) e instala automaticamente os dois comandos em `~/.cargo/bin/`:
- `todo` (uso pelo terminal)
- `todo-ui` (interface gráfica)

### Passo 4 (Opcional) — Criar atalho "To-Do" no menu de aplicativos

Para abrir o app clicando no menu do Linux sem precisar usar o terminal, execute:

```bash
mkdir -p ~/.local/share/applications
cat << EOF > ~/.local/share/applications/todo-ui.desktop
[Desktop Entry]
Type=Application
Name=To-Do
Comment=Lista de tarefas minimalista em Rust
Exec=$HOME/.cargo/bin/todo-ui
Terminal=false
Categories=Utility;
EOF
```

Depois disso, basta procurar por **To-Do** no menu de aplicativos.

### Passo 5 — Como usar

#### Interface gráfica (`todo-ui`)
Procure por **To-Do** no menu (se criou o atalho) ou rode no terminal:

```bash
todo-ui
```

- Digite uma tarefa no campo **Nova tarefa...** e aperte **Enter** (ou clique em **`+`**).
- Marque o checkbox para concluir e clique em **`×`** para remover.
- Use os filtros **Todas**, **Pendentes** e **Concluídas** (ou **Limpar feitas**).
- Clique em **Fixar no topo** para manter a janela acima de outras abas e programas.

#### Terminal (`todo`)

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

### Como atualizar ou desinstalar

**Atualizar para a versão mais recente:**

```bash
cd todo-rust
git pull
cargo install --path .
```

**Desinstalar:**

```bash
cargo uninstall rust_project1
rm -f ~/.local/share/applications/todo-ui.desktop
```

*(Suas tarefas salvas em `~/.local/share/todo/tarefas.json` não são apagadas ao desinstalar.)*

---

## Desenvolvimento e testes

```bash
cargo test                  # executa os 13 testes unitários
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

Suas tarefas ficam salvas em `$XDG_DATA_HOME/todo/tarefas.json` (ou `~/.local/share/todo/tarefas.json` no Linux) e em `%APPDATA%\todo\tarefas.json` (no Windows). Arquivos de tarefas pessoais (`tarefas.json`, `tarefas.json.bak` e `*.tmp.*`) são ignorados pelo `.gitignore` para nunca irem acidentalmente para o repositório.
