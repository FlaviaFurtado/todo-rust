<p align="center">
  <strong>English</strong> · <a href="README.pt-BR.md">Português (BR)</a>
</p>

# TO-DO in Rust (`todo` & `todo-ui`)

A lightweight, minimalist, local-first task manager written in **Rust**. It offers two modes — **CLI (`todo`)** and **desktop GUI (`todo-ui`)** — automatically synced through the same local JSON file (`~/.local/share/todo/tarefas.json` on Linux or `%APPDATA%\todo\tarefas.json` on Windows).

<p align="center">
  <img src="assets/todo-ui-preview.png" alt="Minimalist Rust TO-DO GUI" width="380" />
</p>

---

## Features & Purpose

Built to keep daily tasks always accessible without cloud services, browser wrappers, or heavy resource usage:

- **`todo` (CLI):** manage tasks directly from any directory in the terminal — add, list, filter by status (`--pendentes` / `--concluidas`), mark as done, remove, and clear completed items.
- **`todo-ui` (Desktop GUI):** minimalist window with a pure black background (`#000000`), white text (`#FFFFFF`), rounded task cards, creation dates formatted according to the OS region (stored as ISO 8601), quick filters, and an **Always-on-Top** pin button (*Fixar no topo* / *Fixado*) to keep tasks visible above other windows and tabs.
- **Automatic sync:** changes made with `todo` in the terminal automatically appear in `todo-ui` (checked every second), and vice versa.

---

## Language

- **Rust** (`edition = "2024"`) — compiled into standalone native binaries with no interpreted runtime and no Electron.

---

## Libraries (Crates)

| Crate | Version | Purpose |
|---|---|---|
| [`clap`](https://crates.io/crates/clap) (`derive`) | `4.6` | Command-line interface (`todo`) and automatic `--help` generation |
| [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) (`default_fonts`, `glow`, Linux `x11` + `wayland`) | `0.31` | Native desktop GUI (`todo-ui`) and Always-on-Top window control |
| [`serde`](https://crates.io/crates/serde) (`derive`) | `1.0` | Struct serialization and deserialization |
| [`serde_json`](https://crates.io/crates/serde_json) | `1.0` | JSON task persistence |
| [`chrono`](https://crates.io/crates/chrono) (`clock`, `std`) | `0.4` | ISO 8601 creation timestamps and local timezone formatting |
| [`sys-locale`](https://crates.io/crates/sys-locale) | `0.3` | Lightweight OS locale detection for regional date formatting |
| Standard Library (`std`) | — | Atomic writes, automatic backup, Unix permissions (`0700`/`0600`), and change polling |

---

## Data Safety

Implemented directly with Rust's `std`, with zero extra dependencies:

- **Atomic writes:** writes to a temporary file (`.tmp.<pid>`) in the same directory, calls `sync_all()` to flush to disk, and replaces the target file via `fs::rename`. Prevents truncated or corrupted files on crashes or power loss.
- **Automatic backup & recovery:** before overwriting a valid `tarefas.json`, updates an atomic backup copy at `tarefas.json.bak`. If the primary file is missing or corrupted on startup, `ListaTarefas::carregar` automatically recovers from the valid backup.
- **Private permissions (Linux/Unix):** creates the data directory with `0700` (`drwx------`) and writes `tarefas.json` and `tarefas.json.bak` with `0600` (`-rw-------`).
- **GUI overwrite guard:** if loading or reloading fails (e.g., corrupted file with no valid backup), `todo-ui` shows an error banner and locks writes so existing data is never overwritten with an empty list.

---

## Memory & Disk Footprint

Measured on Linux `x86_64` (`--release` build with `lto = "thin"` and `strip = true`):

| Component | Disk Size | Estimated RAM | Notes |
|---|---|---|---|
| `todo` (CLI) | **~0.9 MB** | **~2–4 MB** while running | Runs in ~0.01s and exits immediately |
| `todo-ui` (GUI) | **~7.3 MB** | **~30–60 MB** active | ~0% idle CPU (most RAM comes from the OpenGL/Mesa context) |
| Release downloads | **~2.6–4.6 MB** | — | Ready-to-use installers/binaries for Linux and Windows |
| `tarefas.json` | **a few hundred bytes** | — | Stored locally |

For comparison, equivalent **Electron**-based desktop apps typically take **150–300 MB on disk** and **200–500 MB of RAM** just sitting open.

---

## Download Ready-to-Use Binaries (No Coding Required)

Go to the **[Releases page](https://github.com/FlaviaFurtado/todo-rust/releases/latest)** and download the file for your system:

- **Windows:**
  - Download **`todo-ui-windows-x86_64.exe`** and **double-click** to launch the GUI right away. *(Since this is an independent unsigned app, Windows SmartScreen may show a prompt — click **More info → Run anyway**.)*
  - If you also want the `todo` CLI tool, download **`todo-rust-windows-x86_64.zip`**.
- **Linux Mint / Ubuntu / Debian:**
  - Download the **`.deb`** package, **double-click** it, and click **Install**. It adds **To-Do** to your app menu and installs `todo` in your terminal.
- **Other Linux distributions:**
  - Download **`todo-rust-linux-x86_64.tar.gz`**, extract it, and run `./todo-ui` or `./todo`.

Tasks are saved locally at `~/.local/share/todo/tarefas.json` (Linux) or `%APPDATA%\todo\tarefas.json` (Windows).

---

## Build from Source (Step-by-Step)

Instructions for **Linux Mint, Ubuntu, or Debian**:

### Step 1 — Install system prerequisites

```bash
sudo apt update && sudo apt install -y curl git build-essential
```

- `curl`: downloads the Rust installer.
- `git`: clones this repository.
- `build-essential`: provides the C linker required by Rust.
- *(`todo-ui` uses X11/Wayland and OpenGL/Mesa, which are included by default on Linux Mint and Ubuntu.)*

### Step 2 — Install Rust and Cargo

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

1. Press **Enter** to accept the default option (`1`).
2. **Open a new terminal** (or run `source "$HOME/.cargo/env"` in the current one).
3. Verify the installation:

```bash
rustc --version && cargo --version
```

### Step 3 — Clone and install `todo` and `todo-ui`

```bash
git clone https://github.com/FlaviaFurtado/todo-rust.git
cd todo-rust
cargo install --path .
```

The first build downloads and compiles the crates (~1 minute) and installs both binaries into `~/.cargo/bin/`:
- `todo` (terminal CLI)
- `todo-ui` (desktop GUI)

### Step 4 (Optional) — Add a "To-Do" app menu shortcut on Linux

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

### Step 5 — Usage

#### Desktop GUI (`todo-ui`)
Search for **To-Do** in your app menu or run:

```bash
todo-ui
```

- Type a task in **Nova tarefa...** and press **Enter** (or click **`+`**).
- Check the box to complete a task, or click **`×`** to delete it.
- Filter by **Todas** (All), **Pendentes** (Pending), or **Concluídas** (Completed), and clear finished ones with **Limpar feitas**.
- Click **Fixar no topo** to pin the window above other tabs and apps.

#### Terminal CLI (`todo`)

```bash
todo add "Learn ownership in Rust"   # add a new task
todo list                            # list all tasks
todo list --pendentes                # list pending tasks only
todo list --concluidas               # list completed tasks only
todo done 1                          # mark task #1 as completed
todo remove 1                        # remove task #1
todo clear                           # remove all completed tasks
todo --help                          # show full help
```

### Update or Uninstall

**Update:**

```bash
cd todo-rust
git pull
cargo install --path .
```

**Uninstall:**

```bash
cargo uninstall rust_project1
rm -f ~/.local/share/applications/todo-ui.desktop
```

*(Your saved tasks in `~/.local/share/todo/tarefas.json` are preserved when uninstalling.)*

---

## Development & Tests

```bash
cargo test                  # run the 13 unit tests
cargo clippy --all-targets  # static code analysis
cargo fmt --check           # check standard Rust formatting
```

### Project Structure

```text
src/
├── lib.rs          # exposes the shared `tarefas` module
├── tarefas.rs      # business logic, JSON persistence, backup, atomic writes, and tests
├── main.rs         # `todo` binary (CLI with clap)
└── bin/
    └── todo_ui.rs  # `todo-ui` binary (GUI with eframe/egui)
```

---

## Local Data

Tasks are stored at `$XDG_DATA_HOME/todo/tarefas.json` (or `~/.local/share/todo/tarefas.json` on Linux) and `%APPDATA%\todo\tarefas.json` (on Windows). Personal task files (`tarefas.json`, `tarefas.json.bak`, and `*.tmp.*`) are excluded in `.gitignore` so they are never accidentally committed.
