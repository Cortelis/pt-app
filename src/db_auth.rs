//! Database helpers specific to authentication: users, confirmation codes,
//! session↔account linking. Brevo-only era (Google OAuth removed).
//!
//! Session architecture (v2 — strict separation):
//! * Guest sessions carry `user_id = NULL` and belong to the cookie only.
//! * Registering / logging in ALWAYS plants a brand-new session linked to
//!   the user (`user_id` set). The guest session that was active before is
//!   left untouched — guest and account progress never mix.
//! * Logout does NOT mutate the account session row: it only issues a fresh
//!   guest cookie. Re-login aggregates stats across all of the user's
//!   sessions, so the account garden is always where you left it.
//! * Password recovery and e-mail change reuse `email_confirmations` with a
//!   `purpose` column: 'register' | 'recovery' | 'email_change:{user_id}'.

use chrono::Utc;
use serde::Serialize;
use sqlx::{Row, SqlitePool};

/// A registered user row.
#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: i64,
    pub email: String,
    /// Non-unique display name (chosen at registration, editable in /account).
    pub nickname: Option<String>,
    /// Argon2id PHC string. NOT NULL in the schema: every account is entered
    /// with a password, there is no external provider any more.
    pub password_hash: String,
    pub email_verified: bool,
}

// ---------------------------------------------------------------------------
// Schema extension – called from db::init_db after the base tables.
// ---------------------------------------------------------------------------

/// Apply auth-specific migrations (users, email_confirmations and the
/// nullable `user_id` column on `user_sessions`).
pub async fn apply_auth_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // Users table (nickname is NOT unique — it's a display name).
    // `password_hash` is NOT NULL: there is no external identity provider any
    // more, so an account without a password would be an account nobody can
    // ever enter.
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id               INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
            email            TEXT    UNIQUE NOT NULL,
            nickname         TEXT,
            password_hash    TEXT    NOT NULL,
            email_verified   INTEGER NOT NULL DEFAULT 0,
            created_at       TEXT    NOT NULL,
            last_login_at    TEXT    NOT NULL
        )",
    ).execute(pool).await?;

    // Column backfills for pre-existing databases
    let user_cols: Vec<String> = sqlx::query("PRAGMA table_info(users)")
        .fetch_all(pool)
        .await?
        .into_iter()
        .filter_map(|r| r.try_get::<String, _>("name").ok())
        .collect();
    if !user_cols.contains(&"nickname".to_string()) {
        sqlx::query("ALTER TABLE users ADD COLUMN nickname TEXT")
            .execute(pool)
            .await?;
    }

    // Two "account existence" badges (consecrated_traveler, garden_founder)
    // were removed: they rewarded having an account rather than playing, and
    // after a progress reset they could never be earned again. Drop any rows
    // a previous version wrote.
    sqlx::query(
        "DELETE FROM user_achievements
         WHERE achievement_id IN ('consecrated_traveler', 'garden_founder')",
    )
    .execute(pool)
    .await?;

    // ---- OAuth era removal ------------------------------------------------
    // Google sign-in is gone for good. It left an `oauth_states` table and a
    // nullable `google_sub` column behind; both are dead weight now. Worse,
    // the nullable `password_hash` allowed "accounts" that could only ever be
    // entered through an external provider. Drop the table, drop the column
    // and make the hash mandatory so that shape cannot come back.
    sqlx::query("DROP TABLE IF EXISTS oauth_states").execute(pool).await?;

    let mut has_google_sub = false;
    let mut hash_is_nullable = false;
    for row in sqlx::query("PRAGMA table_info(users)").fetch_all(pool).await? {
        let name: String = row.try_get("name")?;
        let notnull: i64 = row.try_get("notnull")?;
        if name == "google_sub" {
            has_google_sub = true;
        }
        if name == "password_hash" && notnull == 0 {
            hash_is_nullable = true;
        }
    }

    if has_google_sub || hash_is_nullable {
        // SQLite cannot add NOT NULL in place, so rebuild the table (one row
        // per account, and nothing references it with a foreign key).
        // A row with no hash could never authenticate — drop it rather than
        // carry a ghost account forward.
        let mut tx = pool.begin().await?;
        sqlx::query("DROP TABLE IF EXISTS users_rebuilt")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM users WHERE password_hash IS NULL OR password_hash = ''")
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "CREATE TABLE users_rebuilt (
                id               INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                email            TEXT    UNIQUE NOT NULL,
                nickname         TEXT,
                password_hash    TEXT    NOT NULL,
                email_verified   INTEGER NOT NULL DEFAULT 0,
                created_at       TEXT    NOT NULL,
                last_login_at    TEXT    NOT NULL
            )",
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO users_rebuilt
                 (id, email, nickname, password_hash, email_verified, created_at, last_login_at)
             SELECT id, email, nickname, password_hash, email_verified, created_at, last_login_at
             FROM users",
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query("DROP TABLE users").execute(&mut *tx).await?;
        sqlx::query("ALTER TABLE users_rebuilt RENAME TO users")
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        tracing::info!("users table rebuilt: google_sub dropped, password_hash now NOT NULL");
    }

    // Email confirmation codes.
    // `purpose`: 'register' | 'recovery' | 'email_change:{user_id}' —
    // codes of different purposes never collide even for the same address.
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS email_confirmations (
            id            INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
            email         TEXT    NOT NULL,
            code          TEXT    NOT NULL,
            purpose       TEXT    NOT NULL DEFAULT 'register',
            nickname      TEXT,
            password_hash TEXT,
            expires_at    TEXT    NOT NULL,
            used          INTEGER NOT NULL DEFAULT 0,
            attempts      INTEGER NOT NULL DEFAULT 0
        )",
    ).execute(pool).await?;

    let conf_cols: Vec<String> = sqlx::query("PRAGMA table_info(email_confirmations)")
        .fetch_all(pool)
        .await?
        .into_iter()
        .filter_map(|r| r.try_get::<String, _>("name").ok())
        .collect();
    for (col, ddl) in [
        ("password_hash", "ALTER TABLE email_confirmations ADD COLUMN password_hash TEXT"),
        ("nickname", "ALTER TABLE email_confirmations ADD COLUMN nickname TEXT"),
        ("purpose", "ALTER TABLE email_confirmations ADD COLUMN purpose TEXT NOT NULL DEFAULT 'register'"),
        ("attempts", "ALTER TABLE email_confirmations ADD COLUMN attempts INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !conf_cols.contains(&col.to_string()) {
            sqlx::query(ddl).execute(pool).await?;
        }
    }

    // Housekeeping: used or day-old codes are useless and used to accumulate
    // forever. Keep the table small without touching anything recent.
    let cutoff = (Utc::now() - chrono::Duration::days(1)).to_rfc3339();
    sqlx::query("DELETE FROM email_confirmations WHERE used = 1 OR expires_at < ?")
        .bind(&cutoff)
        .execute(pool)
        .await?;

    // Add user_id column to user_sessions if not yet present.
    let cols: Vec<String> = sqlx::query("PRAGMA table_info(user_sessions)")
        .fetch_all(pool)
        .await?
        .into_iter()
        .filter_map(|r| r.try_get::<String, _>("name").ok())
        .collect();

    if !cols.contains(&"user_id".to_string()) {
        sqlx::query("ALTER TABLE user_sessions ADD COLUMN user_id INTEGER")
            .execute(pool)
            .await?;
    }

    // `revoked` lets logout / password reset invalidate a cookie without
    // deleting the row: the row keeps user_id and quest completions, so the
    // account's XP is preserved while the old cookie stops authenticating.
    if !cols.contains(&"revoked".to_string()) {
        sqlx::query("ALTER TABLE user_sessions ADD COLUMN revoked INTEGER NOT NULL DEFAULT 0")
            .execute(pool)
            .await?;
    }

    // Session lookups by user are hot (stats aggregation, leaderboard,
    // sign-out-others) and the table only grows, so keep an index.
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_user_sessions_user_id ON user_sessions(user_id)")
        .execute(pool)
        .await?;

    // Housekeeping: drop empty guest sessions older than 30 days. Crawlers and
    // one-off visitors used to leave a row (and sometimes a codex achievement)
    // forever; a session with no quest completions holds no XP, so removing it
    // is safe. Sessions with any progress are never touched.
    let session_cutoff = (Utc::now() - chrono::Duration::days(30)).to_rfc3339();
    sqlx::query(
        "DELETE FROM user_achievements
         WHERE user_identifier LIKE 'session:%'
           AND substr(user_identifier, 9) IN (
               SELECT session_id FROM user_sessions
               WHERE user_id IS NULL AND created_at < ?
                 AND NOT EXISTS (
                     SELECT 1 FROM quest_completions qc
                     WHERE qc.session_id = user_sessions.session_id
                 )
           )",
    )
    .bind(&session_cutoff)
    .execute(pool)
    .await?;
    sqlx::query(
        "DELETE FROM user_sessions
         WHERE user_id IS NULL AND created_at < ?
           AND NOT EXISTS (
               SELECT 1 FROM quest_completions qc
               WHERE qc.session_id = user_sessions.session_id
           )",
    )
    .bind(&session_cutoff)
    .execute(pool)
    .await?;

    tracing::info!("Auth migrations applied.");
    Ok(())
}

// ---------------------------------------------------------------------------
// User CRUD
// ---------------------------------------------------------------------------

/// Insert a new VERIFIED user (the account is created only after the email
/// confirmation code succeeds). Returns its `id`.
pub async fn create_verified_user(
    pool: &SqlitePool,
    email: &str,
    password_hash: &str,
    nickname: Option<&str>,
) -> Result<i64, sqlx::Error> {
    let now = Utc::now().to_rfc3339();
    let row = sqlx::query(
        "INSERT INTO users (email, nickname, password_hash, email_verified, created_at, last_login_at)
         VALUES (?, ?, ?, 1, ?, ?)
         RETURNING id",
    )
    .bind(email)
    .bind(nickname)
    .bind(password_hash)
    .bind(&now)
    .bind(&now)
    .fetch_one(pool)
    .await?;

    row.try_get::<i64, _>("id")
}

/// Remove a leftover UNVERIFIED user row (an abandoned registration
/// attempt being replaced). No session can be linked to such a row,
/// so nothing else is lost.
pub async fn delete_unverified_user(pool: &SqlitePool, email: &str) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("DELETE FROM users WHERE email = ? AND email_verified = 0")
        .bind(email)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

pub async fn find_user_by_email(pool: &SqlitePool, email: &str) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, email, nickname, password_hash, email_verified FROM users WHERE email = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        Ok(Some(User {
            id: r.try_get::<i64, _>("id")?,
            email: r.try_get::<String, _>("email")?,
            nickname: r.try_get::<Option<String>, _>("nickname")?,
            password_hash: r.try_get::<String, _>("password_hash")?,
            email_verified: r.try_get::<i64, _>("email_verified")? != 0,
        }))
    } else { Ok(None) }
}

/// The account currently linked to the given session (None for guests).
pub async fn get_session_user(pool: &SqlitePool, session_id: &str) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT u.id, u.email, u.nickname, u.password_hash, u.email_verified
         FROM users u
         JOIN user_sessions s ON s.user_id = u.id
         WHERE s.session_id = ? AND s.revoked = 0",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        Ok(Some(User {
            id: r.try_get::<i64, _>("id")?,
            email: r.try_get::<String, _>("email")?,
            nickname: r.try_get::<Option<String>, _>("nickname")?,
            password_hash: r.try_get::<String, _>("password_hash")?,
            email_verified: r.try_get::<i64, _>("email_verified")? != 0,
        }))
    } else { Ok(None) }
}

pub async fn update_last_login(pool: &SqlitePool, user_id: i64) -> Result<(), sqlx::Error> {
    let now = Utc::now().to_rfc3339();
    sqlx::query("UPDATE users SET last_login_at = ? WHERE id = ?")
        .bind(&now)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Change the display nickname — always allowed, never unique.
pub async fn update_user_nickname(pool: &SqlitePool, user_id: i64, nickname: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET nickname = ? WHERE id = ?")
        .bind(nickname)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Point the account at a new (pre-verified via code) e-mail address.
pub async fn update_user_email(pool: &SqlitePool, user_id: i64, new_email: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET email = ? WHERE id = ?")
        .bind(new_email)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Replace the account password hash (recovery flow or /account change).
pub async fn update_user_password(pool: &SqlitePool, user_id: i64, password_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(password_hash)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Email confirmation codes
// ---------------------------------------------------------------------------

/// Store a confirmation code. Any previous unused codes for the SAME
/// (email, purpose) pair are invalidated first — so when a user requests
/// several codes in a row, the LAST one is the only valid one.
pub async fn create_confirmation(
    pool: &SqlitePool,
    email: &str,
    code: &str,
    password_hash: Option<&str>,
    nickname: Option<&str>,
    purpose: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE email_confirmations SET used = 1 WHERE email = ? AND purpose = ? AND used = 0")
        .bind(email)
        .bind(purpose)
        .execute(pool)
        .await?;

    let expires_at = (Utc::now() + chrono::Duration::minutes(15)).to_rfc3339();
    sqlx::query(
        "INSERT INTO email_confirmations (email, code, purpose, nickname, password_hash, expires_at, used)
         VALUES (?, ?, ?, ?, ?, ?, 0)",
    )
    .bind(email)
    .bind(code)
    .bind(purpose)
    .bind(nickname)
    .bind(password_hash)
    .bind(&expires_at)
    .execute(pool)
    .await?;

    Ok(())
}

/// What a successfully verified code carries along.
#[derive(Debug, Clone)]
pub struct ConfirmedCode {
    /// Registration flow: the pending Argon2 hash. Recovery / e-mail change:
    /// `None` (the new value arrives with the request payload instead).
    pub password_hash: Option<String>,
    /// Registration flow: the chosen nickname.
    pub nickname: Option<String>,
}

/// Verify a confirmation code for the given (email, purpose) pair.
///
/// Only the newest unused code is accepted. A wrong guess increments
/// `attempts`; after [`MAX_CODE_ATTEMPTS`] misses the code is burned, so a
/// 6-digit code cannot be brute-forced within its 15-minute lifetime.
pub async fn verify_confirmation_code(
    pool: &SqlitePool,
    email: &str,
    code: &str,
    purpose: &str,
) -> Result<Option<ConfirmedCode>, sqlx::Error> {
    const MAX_CODE_ATTEMPTS: i64 = 5;

    let now = Utc::now().to_rfc3339();
    let row = sqlx::query(
        "SELECT id, code, password_hash, nickname, attempts FROM email_confirmations
         WHERE email = ? AND purpose = ? AND used = 0 AND expires_at > ?
         ORDER BY id DESC
         LIMIT 1",
    )
    .bind(email)
    .bind(purpose)
    .bind(&now)
    .fetch_optional(pool)
    .await?;

    let Some(r) = row else { return Ok(None) };

    let id: i64 = r.try_get("id")?;
    let stored: String = r.try_get("code")?;
    let attempts: i64 = r.try_get("attempts").unwrap_or(0);

    if stored != code {
        let next = attempts + 1;
        if next >= MAX_CODE_ATTEMPTS {
            // Burn the code: a new one must be requested.
            sqlx::query("UPDATE email_confirmations SET attempts = ?, used = 1 WHERE id = ?")
                .bind(next)
                .bind(id)
                .execute(pool)
                .await?;
        } else {
            sqlx::query("UPDATE email_confirmations SET attempts = ? WHERE id = ?")
                .bind(next)
                .bind(id)
                .execute(pool)
                .await?;
        }
        return Ok(None);
    }

    let hash: Option<String> = r.try_get("password_hash")?;
    let nickname: Option<String> = r.try_get("nickname")?;
    sqlx::query("UPDATE email_confirmations SET used = 1 WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(Some(ConfirmedCode { password_hash: hash, nickname }))
}

// ---------------------------------------------------------------------------
// Session ↔ account linking
// ---------------------------------------------------------------------------

/// Link a session row to the user account. Account sessions are always
/// FRESH rows created for this login/registration — never a reused guest
/// session, so guest and account progress never mix.
pub async fn link_session_to_user(
    pool: &SqlitePool,
    session_id: &str,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE user_sessions SET user_id = ? WHERE session_id = ?")
        .bind(user_id)
        .bind(session_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Revoke one session (logout). The row is kept so the account keeps its
/// completions and XP; `get_or_create_session` treats revoked rows as absent,
/// so the old cookie gets a fresh guest session on its next request.
pub async fn revoke_session(pool: &SqlitePool, session_id: &str) -> Result<u64, sqlx::Error> {
    let res = sqlx::query(
        "UPDATE user_sessions SET revoked = 1 WHERE session_id = ? AND revoked = 0",
    )
    .bind(session_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

/// Revoke every session of a user (password reset). XP is preserved because
/// the rows (and their `quest_completions`) stay linked to `user_id`.
pub async fn revoke_all_sessions(pool: &SqlitePool, user_id: i64) -> Result<u64, sqlx::Error> {
    let res = sqlx::query(
        "UPDATE user_sessions SET revoked = 1 WHERE user_id = ? AND revoked = 0",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

/// Revoke every session of a user except the current one (password change).
pub async fn revoke_other_sessions(
    pool: &SqlitePool,
    user_id: i64,
    keep_session_id: &str,
) -> Result<u64, sqlx::Error> {
    let res = sqlx::query(
        "UPDATE user_sessions SET revoked = 1
         WHERE user_id = ? AND session_id != ? AND revoked = 0",
    )
    .bind(user_id)
    .bind(keep_session_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

/// "Sign out other devices": revoke every OTHER session of this user.
///
/// Unlike the old implementation this does not copy or delete anything: the
/// rows stay linked to `user_id`, so `get_user_stats` / `get_leaderboard`
/// still aggregate their quest completions (no XP loss), while
/// `revoked = 1` makes the other devices' cookies stop authenticating. Their
/// next request plants a fresh guest session. Returns the revoked count.
pub async fn sign_out_other_sessions(
    pool: &SqlitePool,
    current_session_id: &str,
    user_id: i64,
) -> Result<u64, sqlx::Error> {
    revoke_other_sessions(pool, user_id, current_session_id).await
}

// ---------------------------------------------------------------------------
// Destructive account operations (cabinet "danger zone")
// ---------------------------------------------------------------------------

/// Wipe every trace of an account's progress, permanently.
///
/// Progress is aggregated across *all* sessions linked to the user, so the
/// wipe has to cover all of them: quest completions, per-session stats and
/// achievements (both the `user:{id}` bucket and any legacy `session:{sid}`
/// rows a session collected before it was linked). The account itself, its
/// e-mail, password and sessions survive — the player simply starts the
/// garden over on the next request.
pub async fn reset_user_progress(pool: &SqlitePool, user_id: i64) -> Result<(), sqlx::Error> {
    let identifier = format!("user:{user_id}");
    let mut tx = pool.begin().await?;

    sqlx::query(
        "DELETE FROM quest_completions
         WHERE session_id IN (SELECT session_id FROM user_sessions WHERE user_id = ?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "DELETE FROM user_stats
         WHERE session_id IN (SELECT session_id FROM user_sessions WHERE user_id = ?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "DELETE FROM user_achievements
         WHERE user_identifier = ?
            OR user_identifier IN (
                SELECT 'session:' || session_id FROM user_sessions WHERE user_id = ?
            )",
    )
    .bind(&identifier)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

/// Delete an account and everything attached to it, permanently.
///
/// Removes quest completions and stats of every session, the sessions
/// themselves, achievements, pending confirmation codes for the address and
/// finally the `users` row. The e-mail becomes free immediately, so the same
/// person may register again — the usual registration rate limits still
/// apply. Returns the number of sessions that were removed.
pub async fn purge_user(
    pool: &SqlitePool,
    user_id: i64,
    email: &str,
) -> Result<u64, sqlx::Error> {
    let identifier = format!("user:{user_id}");
    let mut tx = pool.begin().await?;

    sqlx::query(
        "DELETE FROM quest_completions
         WHERE session_id IN (SELECT session_id FROM user_sessions WHERE user_id = ?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "DELETE FROM user_stats
         WHERE session_id IN (SELECT session_id FROM user_sessions WHERE user_id = ?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "DELETE FROM user_achievements
         WHERE user_identifier = ?
            OR user_identifier IN (
                SELECT 'session:' || session_id FROM user_sessions WHERE user_id = ?
            )",
    )
    .bind(&identifier)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    let removed_sessions = sqlx::query("DELETE FROM user_sessions WHERE user_id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();

    // Pending codes for this address (register / recovery / email_change).
    sqlx::query("DELETE FROM email_confirmations WHERE email = ?")
        .bind(email)
        .execute(&mut *tx)
        .await?;

    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(removed_sessions)
}

// ---------------------------------------------------------------------------
// Progress export (JSON keepsake — export only, no import)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct ExportQuest {
    pub id: String,
    pub xp: i64,
    pub completed_at: String,
}

#[derive(Debug, Serialize)]
pub struct ExportAchievement {
    pub id: String,
    pub unlocked_at: String,
}

/// A self-contained snapshot of everything the player earned.
#[derive(Debug, Serialize)]
pub struct ProgressExport {
    /// Version tag so a future reader (human or tool) knows the shape.
    pub format: &'static str,
    pub exported_at: String,
    pub nickname: Option<String>,
    /// Quest XP + achievement bonuses, i.e. what the header shows.
    pub xp: i64,
    pub quest_xp: i64,
    pub achievement_bonus: i64,
    pub completed_count: usize,
    pub achievements_count: usize,
    pub quests: Vec<ExportQuest>,
    pub achievements: Vec<ExportAchievement>,
}

/// Build the JSON keepsake for an account.
///
/// XP is deduplicated per quest (a quest completed in several sessions is
/// paid once, with the highest reward), achievements come from both the
/// `user:{id}` bucket and any legacy `session:{sid}` rows, and the totals
/// match what the cabinet header shows.
pub async fn export_progress(
    pool: &SqlitePool,
    user_id: i64,
    nickname: Option<&str>,
) -> Result<ProgressExport, sqlx::Error> {
    let quest_rows = sqlx::query(
        "SELECT quest_id,
                MAX(xp_awarded) AS xp,
                MAX(completed_at) AS at
         FROM quest_completions
         WHERE session_id IN (SELECT session_id FROM user_sessions WHERE user_id = ?)
         GROUP BY quest_id
         ORDER BY at ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let mut quests = Vec::with_capacity(quest_rows.len());
    let mut quest_xp = 0i64;
    for r in quest_rows {
        let id: String = r.try_get("quest_id")?;
        let xp: i64 = r.try_get("xp").unwrap_or(0);
        let at: String = r.try_get("at").unwrap_or_default();
        quest_xp += xp;
        quests.push(ExportQuest { id, xp, completed_at: at });
    }

    let identifier = format!("user:{user_id}");
    let ach_rows = sqlx::query(
        "SELECT achievement_id, MIN(unlocked_at) AS at
         FROM user_achievements
         WHERE user_identifier = ?
            OR user_identifier IN (
                SELECT 'session:' || session_id FROM user_sessions WHERE user_id = ?
            )
         GROUP BY achievement_id
         ORDER BY at ASC",
    )
    .bind(&identifier)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let mut achievements = Vec::with_capacity(ach_rows.len());
    let mut achievement_bonus = 0i64;
    for r in ach_rows {
        let id: String = r.try_get("achievement_id")?;
        let at: String = r.try_get("at").unwrap_or_default();
        if let Some(ach) = crate::achievements::find_achievement(&id) {
            achievement_bonus += ach.xp_bonus;
        }
        achievements.push(ExportAchievement { id, unlocked_at: at });
    }

    Ok(ProgressExport {
        format: "ferris-garden/progress@1",
        exported_at: Utc::now().to_rfc3339(),
        nickname: nickname.map(|s| s.to_string()),
        xp: quest_xp + achievement_bonus,
        quest_xp,
        achievement_bonus,
        completed_count: quests.len(),
        achievements_count: achievements.len(),
        quests,
        achievements,
    })
}

#[cfg(test)]
mod danger_zone_tests {
    use super::*;

    async fn count(pool: &SqlitePool, table: &str) -> i64 {
        let sql = format!("SELECT COUNT(*) AS n FROM {table}");
        sqlx::query(&sql)
            .fetch_one(pool)
            .await
            .expect("count")
            .try_get::<i64, _>("n")
            .expect("n")
    }

    #[tokio::test]
    async fn reset_wipes_progress_but_keeps_the_account() {
        let pool = crate::db::init_db("sqlite::memory:").await.expect("db");
        apply_auth_migrations(&pool).await.expect("auth migrations");
        let uid = create_verified_user(&pool, "reset@example.com", "hash", Some("Reset"))
            .await
            .expect("user");
        let (sid, _) = crate::db::get_or_create_session(&pool, None).await.expect("session");
        link_session_to_user(&pool, &sid, uid).await.expect("link");

        sqlx::query("INSERT INTO quest_completions (session_id, quest_id, xp_awarded, completed_at) VALUES (?,?,?,?)")
            .bind(&sid).bind("rust-01-mutability").bind(25).bind("now")
            .execute(&pool).await.unwrap();
        sqlx::query("UPDATE user_stats SET xp = ?, completed_count = ? WHERE session_id = ?")
            .bind(25).bind(1).bind(&sid)
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO user_achievements (user_identifier, achievement_id, unlocked_at, notified) VALUES (?,?,?,0)")
            .bind(format!("user:{uid}")).bind("first_spark").bind("now")
            .execute(&pool).await.unwrap();

        reset_user_progress(&pool, uid).await.expect("reset");

        assert_eq!(count(&pool, "quest_completions").await, 0);
        assert_eq!(count(&pool, "user_stats").await, 0);
        assert_eq!(count(&pool, "user_achievements").await, 0);
        // The account and its session survive, with zeroed stats.
        assert!(find_user_by_email(&pool, "reset@example.com").await.unwrap().is_some());
        assert!(get_session_user(&pool, &sid).await.unwrap().is_some());
        let stats = crate::db::get_user_stats(&pool, &sid).await.expect("stats");
        assert_eq!(stats.xp, 0);
        assert_eq!(stats.completed_count, 0);
    }

    #[tokio::test]
    async fn export_contains_quests_achievements_and_matching_totals() {
        let pool = crate::db::init_db("sqlite::memory:").await.expect("db");
        apply_auth_migrations(&pool).await.expect("auth migrations");
        let uid = create_verified_user(&pool, "export@example.com", "hash", Some("Export"))
            .await
            .expect("user");
        let (sid, _) = crate::db::get_or_create_session(&pool, None).await.expect("session");
        link_session_to_user(&pool, &sid, uid).await.expect("link");

        for (qid, xp, at) in [
            ("rust-01-mutability", 25, "2026-11-10T10:00:00Z"),
            ("rust-02-shadowing", 25, "2026-11-10T10:05:00Z"),
        ] {
            sqlx::query("INSERT INTO quest_completions (session_id, quest_id, xp_awarded, completed_at) VALUES (?,?,?,?)")
                .bind(&sid).bind(qid).bind(xp).bind(at)
                .execute(&pool).await.unwrap();
        }
        sqlx::query("INSERT INTO user_achievements (user_identifier, achievement_id, unlocked_at, notified) VALUES (?,?,?,0)")
            .bind(format!("user:{uid}")).bind("first_spark").bind("2026-11-10T10:00:00Z")
            .execute(&pool).await.unwrap();

        let export = export_progress(&pool, uid, Some("Export")).await.expect("export");
        assert_eq!(export.format, "ferris-garden/progress@1");
        assert_eq!(export.nickname.as_deref(), Some("Export"));
        assert_eq!(export.completed_count, 2);
        assert_eq!(export.achievements_count, 1);
        assert_eq!(export.quest_xp, 50);
        let bonus = crate::achievements::find_achievement("first_spark")
            .map(|a| a.xp_bonus)
            .unwrap_or(0);
        assert_eq!(export.achievement_bonus, bonus);
        assert_eq!(export.xp, 50 + bonus);
        assert_eq!(export.quests[0].id, "rust-01-mutability");
        assert_eq!(export.achievements[0].id, "first_spark");
    }

    #[tokio::test]
    async fn purge_removes_the_account_and_frees_the_email() {
        let pool = crate::db::init_db("sqlite::memory:").await.expect("db");
        apply_auth_migrations(&pool).await.expect("auth migrations");
        let uid = create_verified_user(&pool, "bye@example.com", "hash", Some("Bye"))
            .await
            .expect("user");
        let (sid, _) = crate::db::get_or_create_session(&pool, None).await.expect("session");
        link_session_to_user(&pool, &sid, uid).await.expect("link");

        sqlx::query("INSERT INTO quest_completions (session_id, quest_id, xp_awarded, completed_at) VALUES (?,?,?,?)")
            .bind(&sid).bind("rust-01-mutability").bind(25).bind("now")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO user_achievements (user_identifier, achievement_id, unlocked_at, notified) VALUES (?,?,?,0)")
            .bind(format!("user:{uid}")).bind("first_spark").bind("now")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO email_confirmations (email, code, purpose, expires_at, used) VALUES (?,?,?,?,0)")
            .bind("bye@example.com").bind("123456").bind("recovery").bind("later")
            .execute(&pool).await.unwrap();

        let removed = purge_user(&pool, uid, "bye@example.com").await.expect("purge");
        assert_eq!(removed, 1);

        assert!(find_user_by_email(&pool, "bye@example.com").await.unwrap().is_none());
        assert!(get_session_user(&pool, &sid).await.unwrap().is_none());
        assert_eq!(count(&pool, "user_sessions").await, 0);
        assert_eq!(count(&pool, "quest_completions").await, 0);
        assert_eq!(count(&pool, "user_achievements").await, 0);
        assert_eq!(count(&pool, "email_confirmations").await, 0);

        // The address is free again: a brand-new account can claim it.
        let again = create_verified_user(&pool, "bye@example.com", "hash2", Some("Again"))
            .await
            .expect("re-register");
        assert_ne!(again, uid);
    }
}
