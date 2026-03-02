# Historia

A shell history manager that replaces Ctrl-R with context-aware fuzzy search. Commands are ranked by *relevance* — what you ran here, recently, and often — not just by time.

## Features

- **Fuzzy search** powered by [nucleo](https://github.com/helix-editor/nucleo) (the engine behind Helix editor)
- **Relevance ranking** — frecency (frequency + recency) combined with directory and git repo context
- **Automatic deduplication** — repeated commands are counted, not duplicated
- **Smart collapsing** — common tools like `ls` and `cat` are collapsed across directories so they don't clutter results
- **SQLite storage** — fast, reliable, single-file database
- **Zsh and Bash** support

## Install

### With Nix (from GitHub)

In your NixOS configuration or home-manager:

```nix
let
  historia = pkgs.rustPlatform.buildRustPackage {
    pname = "historia";
    version = "0.1.0";

    src = pkgs.fetchFromGitHub {
      owner = "abelsson";
      repo = "historia";
      rev = "main"; # or a specific commit/tag
      hash = ""; # nix will tell you the correct hash on first build
    };

    cargoHash = "sha256-RMSRrAfqpXqKu0y+r2EeLnBlJDvK3qAlZNEE1NdKStk=";

    nativeBuildInputs = [ pkgs.pkg-config ];

    meta.mainProgram = "historia";
  };
in
{
  environment.systemPackages = [ historia ];  # NixOS
  # home.packages = [ historia ];             # home-manager
}
```

### With Nix (local)

```sh
nix-build historia.nix
```

### With Cargo

```sh
cargo install --path .
```

## Setup

Add to your `.zshrc`:

```zsh
eval "$(historia init zsh)"
```

Or `.bashrc`:

```bash
eval "$(historia init bash)"
```

This hooks into your shell to:
- Record every command with its directory, git repo, and exit code
- Bind **Ctrl-R** to historia's fuzzy search

## How It Works

### Recording

Every command you run is saved to a SQLite database at `~/.local/share/historia/history.db` with:

- Command text
- Working directory
- Git repository root (auto-detected)
- Exit code
- Hostname
- Execution count

If the same command is run again in the same directory, the existing entry is updated (count incremented, timestamp refreshed) rather than creating a duplicate.

### Searching

Press **Ctrl-R** to open the fuzzy finder. Results are pre-ranked by relevance before the fuzzy matcher filters them. The ranking considers:

| Signal | Effect |
|--------|--------|
| Same directory | Strongest boost — commands from your current directory appear first |
| Same git repo | Project-level boost for commands from the same repository |
| Recency | Step function: last hour > last day > last week > last month > older |
| Frequency | Commands you run more often rank higher |
| Exit code | Successful commands are mildly preferred over failures |

Common unix tools (`ls`, `grep`, `cat`, etc.) are automatically collapsed across directories into single entries, so they don't crowd out project-specific commands.

### Importing

Import your existing zsh history:

```sh
historia import                          # from ~/.zsh_history
historia import --file /path/to/history  # from a specific file
```

## CLI Reference

```
historia add --command CMD --dir DIR [--exit-code N] [--git-repo PATH]
historia search [--dir DIR] [--git-repo PATH]
historia import [--file PATH]
historia init {zsh|bash}
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| [rusqlite](https://crates.io/crates/rusqlite) | SQLite with bundled libsqlite3 |
| [nucleo-picker](https://crates.io/crates/nucleo-picker) | Fuzzy picker TUI |
| [clap](https://crates.io/crates/clap) | CLI argument parsing |
| [directories](https://crates.io/crates/directories) | XDG-compliant paths |
