use historia::db::CommandRecord;
use historia::scoring::{relevance_score, SearchContext};

fn make_record(
    command: &str,
    directory: &str,
    git_repo: Option<&str>,
    timestamp: i64,
    exit_code: Option<i32>,
    count: i64,
) -> CommandRecord {
    CommandRecord {
        command: command.to_string(),
        directory: directory.to_string(),
        git_repo: git_repo.map(|s| s.to_string()),
        timestamp,
        exit_code,
        hostname: None,
        count,
    }
}

fn ctx(dir: Option<&str>, git_repo: Option<&str>, now: i64) -> SearchContext {
    SearchContext {
        directory: dir.map(|s| s.to_string()),
        git_repo: git_repo.map(|s| s.to_string()),
        now,
    }
}

#[test]
fn same_directory_scores_higher() {
    let now = 1000000;
    let same_dir = make_record("ls", "/home/user", None, now, Some(0), 1);
    let diff_dir = make_record("ls", "/tmp", None, now, Some(0), 1);
    let ctx = ctx(Some("/home/user"), None, now);

    assert!(relevance_score(&same_dir, &ctx) > relevance_score(&diff_dir, &ctx));
}

#[test]
fn same_git_repo_scores_higher() {
    let now = 1000000;
    let same_repo = make_record("cargo test", "/proj/src", Some("/proj"), now, Some(0), 1);
    let diff_repo = make_record("cargo test", "/other/src", Some("/other"), now, Some(0), 1);
    let ctx = ctx(None, Some("/proj"), now);

    assert!(relevance_score(&same_repo, &ctx) > relevance_score(&diff_repo, &ctx));
}

#[test]
fn recent_commands_score_higher() {
    let now = 1000000;
    let recent = make_record("ls", "/tmp", None, now - 60, Some(0), 1);
    let old = make_record("ls", "/tmp", None, now - 1000000, Some(0), 1);
    let ctx = ctx(None, None, now);

    assert!(relevance_score(&recent, &ctx) > relevance_score(&old, &ctx));
}

#[test]
fn frequent_commands_score_higher() {
    let now = 1000000;
    let frequent = make_record("ls", "/tmp", None, now, Some(0), 50);
    let rare = make_record("ls", "/tmp", None, now, Some(0), 1);
    let ctx = ctx(None, None, now);

    assert!(relevance_score(&frequent, &ctx) > relevance_score(&rare, &ctx));
}

#[test]
fn successful_commands_score_higher_than_failed() {
    let now = 1000000;
    let success = make_record("cargo build", "/proj", None, now, Some(0), 1);
    let failure = make_record("cargo build", "/proj", None, now, Some(1), 1);
    let ctx = ctx(None, None, now);

    assert!(relevance_score(&success, &ctx) > relevance_score(&failure, &ctx));
}

#[test]
fn no_context_uses_pure_frecency() {
    let now = 1000000;
    let cmd = make_record("ls", "/tmp", None, now, Some(0), 5);
    let ctx = ctx(None, None, now);

    // age_hours = 0 → recency = 16, frecency = 5 * 16 = 80
    // multiplier = 100 + 50 (exit 0) = 150
    // score = 80 * 150 = 12000
    assert_eq!(relevance_score(&cmd, &ctx), 12000);
}

#[test]
fn directory_boost_is_strongest() {
    let now = 1000000;
    // Same dir, no repo match
    let same_dir = make_record("ls", "/home/user", Some("/other"), now, Some(0), 1);
    // Different dir, same repo
    let same_repo = make_record("ls", "/proj/sub", Some("/proj"), now, Some(0), 1);
    let ctx = ctx(Some("/home/user"), Some("/proj"), now);

    assert!(relevance_score(&same_dir, &ctx) > relevance_score(&same_repo, &ctx));
}

#[test]
fn recency_step_function_boundaries() {
    let now = 1000000;
    let ctx = ctx(None, None, now);

    // Within 1 hour → weight 16
    let r1 = make_record("a", "/tmp", None, now - 3599, None, 1);
    // 1-24 hours → weight 8
    let r2 = make_record("b", "/tmp", None, now - 3600, None, 1);
    // 1-7 days → weight 4
    let r3 = make_record("c", "/tmp", None, now - 86400, None, 1);
    // 7-30 days → weight 2
    let r4 = make_record("d", "/tmp", None, now - 604800, None, 1);
    // >30 days → weight 1
    let r5 = make_record("e", "/tmp", None, now - 2592000, None, 1);

    let s1 = relevance_score(&r1, &ctx);
    let s2 = relevance_score(&r2, &ctx);
    let s3 = relevance_score(&r3, &ctx);
    let s4 = relevance_score(&r4, &ctx);
    let s5 = relevance_score(&r5, &ctx);

    assert!(s1 > s2, "within-hour should beat 1-24h: {s1} vs {s2}");
    assert!(s2 > s3, "1-24h should beat 1-7d: {s2} vs {s3}");
    assert!(s3 > s4, "1-7d should beat 7-30d: {s3} vs {s4}");
    assert!(s4 > s5, "7-30d should beat >30d: {s4} vs {s5}");
}

#[test]
fn no_exit_code_is_neutral() {
    let now = 1000000;
    let no_exit = make_record("ls", "/tmp", None, now, None, 1);
    let success = make_record("ls", "/tmp", None, now, Some(0), 1);
    let failure = make_record("ls", "/tmp", None, now, Some(1), 1);
    let ctx = ctx(None, None, now);

    let s_none = relevance_score(&no_exit, &ctx);
    let s_ok = relevance_score(&success, &ctx);
    let s_fail = relevance_score(&failure, &ctx);

    assert!(s_ok > s_none, "success should beat neutral");
    assert!(s_none > s_fail, "neutral should beat failure");
}
