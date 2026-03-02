# Historia

Shell history manager with fuzzy search and relevance ranking. Replaces Ctrl-R with a smarter alternative.

## Build & Test

```sh
nix-shell --run "cargo test"    # run tests (must use nix-shell for linker)
nix-shell --run "cargo build"   # build
nix-build historia.nix         # build nix package
```

Direct `cargo test` fails outside nix-shell due to a stale rustup/nix linker wrapper path.

## Architecture

Rust 2024 edition. Binary crate (`src/main.rs`) + library crate (`src/lib.rs`). 4 dependencies: rusqlite (bundled SQLite), nucleo-picker (fuzzy TUI from helix-editor), clap (CLI), directories (XDG paths).

### Source files

| File | Purpose |
|------|---------|
| `src/main.rs` | CLI entry point, clap subcommands (Add, Search, Import, Init) |
| `src/db.rs` | SQLite schema, insert with dedup (ON CONFLICT), queries. `CommandRecord` struct |
| `src/search.rs` | Interactive fuzzy search via nucleo-picker. Collapses generics, scores + sorts by relevance, uses `sort_results(false)` |
| `src/scoring.rs` | `relevance_score()` — frecency × context multiplier. Exported from lib crate for testability |
| `src/dedup.rs` | `collapse_generic_commands()` — merges entries for generic/common commands across directories |
| `src/shell.rs` | Generates zsh/bash init scripts (precmd hook, Ctrl-R widget) |
| `src/import.rs` | Parses zsh history files (extended `: ts:elapsed;cmd` and plain formats) |
| `src/lib.rs` | Lib root. Exports db, dedup, import, scoring, shell modules. `detect_git_repo()` |

### Key patterns

- `search.rs` is in the binary crate (mod in main.rs), scoring logic lives in lib crate (`scoring.rs`) so integration tests can access it
- Dedup key: `(command, directory, git_repo, hostname)` — same command in different dirs = separate entries
- `count` field tracks frequency, `timestamp` tracks most recent use (MAX on conflict)
- Shell widgets pass `--dir $PWD` and `--git-repo` to `historia search` for context-aware ranking

### Scoring formula

```
score = frecency × multiplier

frecency = count × recency_weight(age)
  <1h=16, <24h=8, <1w=4, <1mo=2, older=1

multiplier = 100 (base)
  same directory: +6400
  same git repo:  +200
  exit code 0:    +50
  exit code != 0: -25
```

### Generic command collapsing (dedup.rs)

Commands appearing in 3+ distinct directories are collapsed into a single entry at search time (counts summed, most recent timestamp/directory kept, git_repo cleared). A seed list of ~35 POSIX/coreutils commands (`ls`, `cat`, `grep`, etc.) bootstraps this for fresh installs. See `dedup.md` for design rationale.

## Tests

55 tests across 6 files in `tests/`. All are integration tests using `tempfile` for isolated DBs. Test files mirror source modules: `db_tests.rs`, `dedup_tests.rs`, `search_tests.rs`, `shell_tests.rs`, `import_tests.rs`, `git_tests.rs`.
