# Relevance Ranking Research & Design

## How Existing Tools Rank History

### Zoxide — Directory frequency

Zoxide uses a step-function frequency algorithm for ranking directories:

- Score starts at 1, increments by 1 per visit
- Time-based multiplier applied at query time:
  - Last hour: ×4
  - Last day: ×2
  - Last week: ÷2
  - Older: ÷4
- Database normalized when total exceeds a threshold (all scores divided by k)
- Entries below score 1 are pruned

**Why it works:** Simple, deterministic, no floating point. The step function captures the intuition that "used today" is meaningfully different from "used last week" without needing continuous decay.

### Firefox — Exponential Decay frequency

Firefox's URL bar ranking uses:

```
score_visit = weight × e^(-λ(t_ref - t_visit))
```

Where λ = ln(2)/30 ≈ 0.0231 (30-day half-life). Samples the last ~10 visits, averages their decayed scores, then multiplies by total visit count.

**Storage optimization:** Rather than recalculating decay for all entries, Firefox stores a "frequency timestamp" — the future time at which the score would decay to 1. This allows checking if an entry is still relevant without constant recalculation.

**Bonus system:** Visit-type bonuses (typed URL > link click > redirect) act as multipliers on the base score.

### mcfly — Neural Network

mcfly uses a small neural network trained on:
- Working directory (strongest signal)
- Command sequence (what command preceded this one)
- Frequency and recency
- User selection history (what the user actually chose)
- Exit status (penalizes failures)

**Key insight:** mcfly found that **directory context** is the single most valuable signal for predicting which command the user wants.

### fzf — History Scheme

fzf's `--scheme=history` mode:
- Disables position-based scoring bonuses
- Uses input order (index) as the primary tiebreaker
- Effectively says: "trust the pre-sort order, only re-rank by match quality"

This is the right approach when items are pre-ranked by relevance.

### atuin — Filter-Based Context

atuin focuses on user-controlled filtering rather than automatic ranking:
- Search modes: global, session, directory, host
- Rich metadata capture similar to historia
- Less emphasis on automatic scoring, more on letting users narrow scope

## Signals for Ranking

### Tier 1: High-Value Signals (implement now)

| Signal | Why | Implementation |
|--------|-----|----------------|
| **Directory match** | Strongest predictor per mcfly. Commands in current directory are ~5× more likely to be wanted | Compare `$PWD` with stored `directory` |
| **Git repo match** | Catches same-project in different subdirectory | Compare current repo root with stored `git_repo` |
| **Recency** | Recent commands more likely to be re-run | Step function on `timestamp` age |
| **Frequency** | Commonly used commands more likely to be wanted | Already stored as `count` |
| **Exit code** | Failed commands are less likely to be intentionally re-run | Stored as `exit_code` |

### Tier 2: Medium-Value Signals (future extensions)

| Signal | Why | Implementation |
|--------|-----|----------------|
| **Session** | Commands from current terminal session are contextually close | Store `$$` (shell PID) as `session_id` |
| **Command sequences** | `git commit` after `git add`, `cargo test` after editing code | Store `prev_command_id` FK, boost followers of last command |
| **Git branch** | Deploy commands on main, test commands on feature branches | Store `git branch --show-current` |
| **Directory prefix** | `/home/user/project/src` is related to `/home/user/project/tests` | Longest common prefix scoring |

### Tier 3: Low-Value / Expensive Signals (maybe never)

| Signal | Why | Cost |
|--------|-----|------|
| **Time of day** | Some commands cluster by time (morning standup, evening deploy) | Adds complexity, marginal value |
| **Day of week** | Weekend vs weekday patterns | Same |
| **Command duration** | Long-running commands more memorable | Requires preexec hook timing |
| **Environment vars** | `$VIRTUAL_ENV`, `$NODE_ENV` etc. | Privacy concerns, many possible vars |

## Command Sequence Analysis

Commands frequently follow each other in patterns:

```
git add → git commit → git push
vim file.rs → cargo build → cargo test
cd project → ls → vim
make clean → make
```

### How to capture sequences

**Schema addition:**
```sql
ALTER TABLE commands ADD COLUMN session_id TEXT NOT NULL DEFAULT '';
ALTER TABLE commands ADD COLUMN prev_command_id INTEGER REFERENCES commands(id);
```

**Shell hook change:** Pass `--session $$` to `historia add`. Track a `__historia_last_id` variable in the shell hook, pass as `--prev-id`.

**Query at search time:**
```sql
-- Given the user just ran command X, what typically follows?
SELECT c.command, COUNT(*) as freq
FROM commands prev
JOIN commands c ON c.prev_command_id = prev.id
WHERE prev.command = ?
GROUP BY c.command
ORDER BY freq DESC;
```

**Ranking boost:** If the user's last command was "git add .", boost "git commit" by a sequence multiplier.

**Complexity note:** This requires a new unique constraint model since the same command in the same directory might now need multiple rows (one per sequence context). Or we can store sequence data in a separate table. Recommended to implement as a follow-up after basic frequency ranking is working.

## Integration with Nucleo-Picker

nucleo-picker v0.11 supports `PickerOptions::sort_results(false)`:

| `sort_results` | `reverse_items` | Sort priority |
|---|---|---|
| `true` (default) | `false` | Score (desc) → Length (asc) → Index (asc) |
| `true` | `true` | Score (desc) → Length (asc) → Index (desc) |
| **`false`** | `false` | **Index (asc)** — preserves insertion order |
| `false` | `true` | Index (desc) |

**Our approach:** Set `sort_results(false)`. Pre-sort commands by our relevance score. Feed them to the picker in that order. When the user types nothing, they see our ranked order. When they type a query, nucleo filters to matching items but preserves our order among matches.

This mirrors fzf's `--scheme=history` behavior.

## Proposed Scoring Algorithm

```
score = frequency × context_multiplier
```

### frequency (integer arithmetic, zoxide-style)

```
frequency = count × recency_weight

recency_weight by age:
  < 1 hour:   16
  < 1 day:     8
  < 1 week:    4
  < 1 month:   2
  older:        1
```

### Context Multiplier (basis points, 100 = 1.0×)

```
base = 100

same directory:    +400  (5.0× total when combined)
same git repo:     +200  (3.0× total)
exit_code == 0:     +50  (1.5× total)
exit_code != 0:     -25  (0.75× total)
```

### Example Rankings

Command A: `cargo build`, current dir, ran 50 times, last run 30 min ago, exit 0
```
frequency = 50 × 16 = 800
multiplier = 100 + 400 + 200 + 50 = 750
score = 800 × 750 = 600,000
```

Command B: `cargo build`, different project, ran 100 times, last run 2 hours ago, exit 0
```
frequency = 100 × 8 = 800
multiplier = 100 + 50 = 150
score = 800 × 150 = 120,000
```

Command C: `ls -la`, current dir, ran 5 times, last run 1 week ago, exit 0
```
frequency = 5 × 2 = 10
multiplier = 100 + 400 + 50 = 550
score = 10 × 550 = 5,500
```

Result: A (600k) > B (120k) > C (5.5k) — the frequently-used command in the current project ranks highest, even though B has more total runs.
