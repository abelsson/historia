use crate::db::CommandRecord;

pub struct SearchContext {
    pub directory: Option<String>,
    pub git_repo: Option<String>,
    pub now: i64,
}

pub fn relevance_score(record: &CommandRecord, ctx: &SearchContext) -> i64 {
    let age_hours = (ctx.now - record.timestamp).max(0) / 3600;
    let recency = match age_hours {
        0 => 16,
        1..24 => 8,
        24..168 => 4,
        168..720 => 2,
        _ => 1,
    };
    let frecency = record.count * recency;

    let mut multiplier: i64 = 100;
    if let Some(dir) = &ctx.directory {
        if dir == &record.directory {
            multiplier += 6400;
        }
    }
    if let (Some(ctx_repo), Some(rec_repo)) = (&ctx.git_repo, &record.git_repo) {
        if ctx_repo == rec_repo {
            multiplier += 200;
        }
    }
    match record.exit_code {
        Some(0) => multiplier += 50,
        Some(_) => multiplier -= 25,
        None => {}
    }

    frecency * multiplier
}
