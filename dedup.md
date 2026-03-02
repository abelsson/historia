# Smart Deduplication for Generic Commands

## Problem

The dedup key is `(command, directory, git_repo, hostname)`. Running `ls` in 10 directories creates 10 rows. These all show up in search results as separate entries:

```
ls  (/home/henrik/projects/historia2)
ls  (/tmp)
ls  (/home/henrik)
ls  (/etc)
...
```

This clutters search with low-value duplicates. Project-specific commands like `cargo build` or `npm test` *should* be tracked per-directory — but `ls`, `cat`, `cd`, `grep` are context-independent and don't need separate entries.

## Detection: Which Commands Are Generic?

### Approach: Cross-directory frequency (no hardcoded list)

A command that appears in many distinct directories is almost certainly generic. After a command has been recorded in **N+ distinct directories** (e.g. N=3), treat it as context-independent.

This is self-learning — no explicit list of "common tools" is needed. A user who only uses `terraform` in one project keeps it project-specific. A user who runs `terraform` everywhere gets it collapsed.

**Query to identify generic commands:**

```sql
SELECT command, COUNT(DISTINCT directory) as dir_count
FROM commands
GROUP BY command
HAVING dir_count >= 3;
```

### Bootstrapping: seed list for fresh installs

Before enough history accumulates, a small seed list of POSIX/coreutils commands covers the obvious cases. This is not the primary mechanism — it just avoids the cold start where `ls` clutters results until it hits the threshold.

```rust
const SEED_GENERICS: &[&str] = &[
    "ls", "cd", "pwd", "cat", "echo", "mkdir", "rmdir", "rm", "cp", "mv",
    "touch", "head", "tail", "less", "more", "grep", "find", "wc",
    "sort", "uniq", "cut", "tr", "sed", "awk", "chmod", "chown",
    "ps", "kill", "top", "htop", "df", "du", "free", "which", "whoami",
    "date", "cal", "man", "clear", "true", "false", "exit",
];
```

Match on the first word of the command (before the first space). A command is seed-generic if its first word is in this list.

## Implementation: Search-Time Aggregation

The simplest approach that avoids schema changes: aggregate generic command entries at search time, before scoring.

### Algorithm

1. Query all commands from DB (as today)
2. Identify generic commands (cross-directory count >= 3, or first word in seed list)
3. For each generic command text, collapse all entries into one:
   - `count` = sum of all counts
   - `timestamp` = max of all timestamps
   - `exit_code` = most recent (from the row with max timestamp)
   - `directory` = most recent directory (from the row with max timestamp)
   - `git_repo` = None (not meaningful for generic commands)
4. For project-specific commands, keep entries as-is
5. Score and sort as today

### Where in the code

In `search.rs`, between loading commands and scoring them:

```rust
let commands = db.get_all_commands()?;
let commands = collapse_generic_commands(commands);  // new step
let mut scored: Vec<_> = commands.iter()...
```

### The collapse function

```rust
fn collapse_generic_commands(commands: Vec<CommandRecord>) -> Vec<CommandRecord> {
    // Count distinct directories per command text
    let mut dir_counts: HashMap<&str, HashSet<&str>> = HashMap::new();
    for cmd in &commands {
        dir_counts.entry(&cmd.command)
            .or_default()
            .insert(&cmd.directory);
    }

    let mut collapsed: HashMap<String, CommandRecord> = HashMap::new();
    let mut result: Vec<CommandRecord> = Vec::new();

    for cmd in commands {
        let is_generic = dir_counts.get(cmd.command.as_str())
            .is_some_and(|dirs| dirs.len() >= 3)
            || is_seed_generic(&cmd.command);

        if is_generic {
            collapsed.entry(cmd.command.clone())
                .and_modify(|existing| {
                    existing.count += cmd.count;
                    if cmd.timestamp > existing.timestamp {
                        existing.timestamp = cmd.timestamp;
                        existing.directory = cmd.directory.clone();
                        existing.exit_code = cmd.exit_code;
                    }
                })
                .or_insert(cmd);
        } else {
            result.push(cmd);
        }
    }

    result.extend(collapsed.into_values());
    result
}

fn is_seed_generic(command: &str) -> bool {
    let first_word = command.split_whitespace().next().unwrap_or("");
    SEED_GENERICS.contains(&first_word)
}
```

## Effect on scoring

Collapsed generic commands get:
- **Higher frecency** — aggregated count from all directories
- **No directory boost** — directory match is less likely (shows most recent dir, not necessarily current)
- **No git repo boost** — git_repo is cleared

This is correct behavior: `ls` should rank by overall frequency, not by whether you happen to be in the same directory as last time you ran it.

Project-specific commands like `cargo build` keep their per-directory tracking and get the full +6400 same-directory boost when relevant.

## Alternatives Considered

### Insert-time dedup (change dedup key per command)

For detected generics, use `(command, hostname)` as the dedup key instead of `(command, directory, git_repo, hostname)`. This keeps the DB small.

Pro: cleaner storage, no search-time processing.
Con: requires schema changes (two dedup indexes, or a flag column), harder to undo if the heuristic is wrong. A command wrongly classified as generic loses its directory history permanently.

Verdict: good optimization for later, after the heuristic is proven correct via search-time aggregation.

### Explicit user-maintained allowlist/blocklist

Let users configure which commands are generic via a config file.

Pro: full control.
Con: requires config infrastructure, bad defaults experience, most users won't configure it.

Verdict: could layer on top as an override mechanism later.

### Match on command prefix only (ignore arguments)

Treat `ls` and `ls -la` and `ls -R /tmp` as the same command for dedup purposes.

Pro: fewer entries.
Con: `ls -la` and `ls` are different enough that users may want both. Argument-aware dedup is complicated (flags vs positional args). Also, `git commit -m "..."` and `git push` would wrongly merge under `git`.

Verdict: not worth the complexity. The current full-command-text dedup is fine — the problem is only about context (directory/repo), not about argument variants.

## Test Plan

- `ls` run in 3+ directories collapses to 1 entry with summed count
- `cargo build` in 2 directories stays as 2 entries
- Seed-generic `cat` collapses even with only 1 directory in history
- Collapsed entry uses most recent timestamp and directory
- Collapsed entry's exit_code comes from the most recent execution
- Scoring still works correctly on collapsed entries
