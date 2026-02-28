# Historia - Implementation Plan

## Context

Build a Rust-based shell history manager that stores commands with context (directory, git repo) in SQLite and provides fuzzy search via Ctrl-R integration for zsh and bash.

## Dependency Stack

```toml
[dependencies]
rusqlite = { version = "0.38", features = ["bundled"] }  # SQLite with bundled libsqlite3
nucleo-picker = "0.5"                                     # fzf-like TUI fuzzy finder (uses nucleo engine from helix-editor)
clap = { version = "4", features = ["derive"] }           # CLI argument parsing
directories = "6"                                          # XDG-compliant paths (~/.local/share/historia/)
```

No async runtime needed. Four direct dependencies total.

## Architecture

```
historia
├── src/
│   ├── main.rs          # CLI entry point (clap subcommands)
│   ├── db.rs            # SQLite schema, insert, query
│   ├── search.rs        # Interactive fuzzy search (nucleo-picker)
│   └── shell.rs         # Shell integration script generation
├── shell.nix
├── Cargo.toml
└── spec.md
```

### Subcommands

| Command | Purpose |
|---|---|
| `historia add` | Record a command (called by shell hook) |
| `historia search` | Interactive fuzzy search, prints selection to stdout |
| `historia init <shell>` | Output shell integration script (zsh/bash) |

### SQLite Schema

```sql
CREATE TABLE IF NOT EXISTS commands (
    id INTEGER PRIMARY KEY,
    command TEXT NOT NULL,
    directory TEXT NOT NULL,
    git_repo TEXT,              -- root of git repo, or NULL
    timestamp INTEGER NOT NULL, -- unix epoch
    exit_code INTEGER,
    hostname TEXT
);
CREATE INDEX IF NOT EXISTS idx_timestamp ON commands(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_command ON commands(command);
```

### Shell Integration

`historia init zsh` outputs a script that:
1. **precmd hook** - after each command, calls `historia add --command "..." --dir "..." --exit-code $? --git-repo "..."`
2. **Ctrl-R widget** - launches `historia search`, captures output, places it on the command line via `BUFFER=...`

`historia init bash` outputs similar using `PROMPT_COMMAND` / `DEBUG` trap and `bind -x`.

### Fuzzy Search Flow

1. Query all commands from SQLite (ordered by recency)
2. Format each as `command  (directory)` for display
3. Feed into `nucleo-picker` interactive TUI
4. Print selected command to stdout (shell widget captures it)

## Implementation Steps

1. **Project scaffolding** - `cargo init`, `Cargo.toml` with deps, `shell.nix`, git init
2. **Database layer** (`db.rs`) - open/create DB, schema migration, `add_command()`, `get_all_commands()`
3. **CLI structure** (`main.rs`) - clap derive with `Add`, `Search`, `Init` subcommands
4. **Add command** - parse args, detect git repo (walk up to find `.git/`), insert into DB
5. **Search command** (`search.rs`) - load history, run nucleo-picker, print selection
6. **Shell integration** (`shell.rs`) - generate zsh and bash init scripts
7. **Testing** - manual end-to-end test with `eval "$(historia init zsh)"`

## Nix Environment (`shell.nix`)

```nix
{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    rustc cargo rustfmt clippy rust-analyzer
    pkg-config sqlite
  ];
}
```

## Verification

1. `nix-shell --run "cargo build"` compiles successfully
2. `historia add --command "ls -la" --dir "/tmp"` stores a record
3. `historia search` opens fuzzy finder showing stored commands
4. `historia init zsh` outputs valid shell script
5. In a zsh session: `eval "$(./target/debug/historia init zsh)"` then Ctrl-R works
