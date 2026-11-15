use std::{env, error::Error, net::SocketAddr, process, sync::Arc };
use axum::{routing, Router};
use tera::Tera;
use tokio::net::TcpListener;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod achievements;
mod articles;
mod articles_vi;
mod articles_zh;
mod auth;
mod auth_routes;
mod config;
mod db;
mod db_auth;
mod error_pages;
mod games;
mod golang;
mod i18n;
mod i18n_vi;
mod i18n_zh;
mod loc;
mod node;
mod python;
mod quests;
mod routes;
mod state;

use auth_routes::{
    account_email_confirm_handler, account_email_request_handler, account_handler,
    account_nickname_handler, account_password_handler, account_signout_others_handler,
    login_handler, logout_handler, recovery_confirm_handler, recovery_page_handler,
    recovery_request_handler, register_handler, verify_email_handler,
};
use routes::{
    adventures_handler, codex_hub_handler, go_quest_shortcut_handler, golang_adventures_handler,
    golang_article_handler, golang_chapter_handler, golang_codex_handler, golang_quest_handler,
    health_handler, home_handler, leaderboard_handler, legacy_article_redirect,
    legacy_chapter_redirect, legacy_quest_redirect, node_adventures_handler,
    node_article_handler, node_chapter_handler, node_codex_handler, node_quest_handler,
    node_quest_shortcut_handler, pending_achievements_handler, python_adventures_handler,
    python_article_handler, python_chapter_handler, python_codex_handler,
    python_quest_handler, python_quest_shortcut_handler, quest_shortcut_handler,
    quick_check_handler, rust_adventures_handler, rust_article_handler,
    rust_chapter_handler, rust_codex_handler, rust_quest_handler,
    validate_quest_handler,
};
use state::AppState;
use crate::state::AppStateInner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    match dotenvy::dotenv() {
        Ok(path) => {
            tracing::debug!(?path, "Loaded .env");
        }
        Err(err) if err.not_found() => {
            tracing::debug!("No .env file; using environment variables");
        }
        Err(err) => return Err(err.into()),
    }

    // 1. Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or(
            "programming_tutorial_app=debug,tower_http=debug".into()
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
    tracing::info!(
        "Initializing Ferris Garden (multi-language learning game v{})...",
        config::VERSION
    );

    // 2. Initialize Database (SQLite with automatic migrations)
    let db_url = env::var("DATABASE_URL").unwrap_or("sqlite://app.db?mode=rwc".to_string());
    let db = db::init_db(&db_url).await.unwrap_or_else(|e| {
        tracing::error!("Failed to initialize database: {e}");
        process::exit(1);
    });

    // Apply auth-specific schema migrations
    db_auth::apply_auth_migrations(&db).await.unwrap_or_else(|e| {
        tracing::error!("Failed to apply auth migrations: {e}");
        process::exit(1);
    });

    // 3. Initialize Tera Templates
    let tera = Tera::new("templates/**/*.tera").unwrap_or_else(|e| {
        tracing::error!("Template parsing error: {e}");
        process::exit(1);
    });
    tracing::info!("Loaded templates successfully.");

    // 4. Read auth configuration from environment
    let brevo_api_key = env::var("BREVO_API_KEY").unwrap_or_default();
    if brevo_api_key.is_empty() {
        tracing::warn!("BREVO_API_KEY not set — email sending is in dev-skip mode.");
    }

    // 5. Initialize AppState (Arc wrapper with Deref)
    let state: AppState = Arc::new(
        AppStateInner { tera, db, brevo_api_key }
    );

    // 6. Setup Router & Static File Serving
    //
    // v0.1.0 layout: /adventures and /codex are catalogs of independent
    // language games. Each game owns its own subtree (/rust/…, /python/…),
    // its own progression chain, and its own codex. XP is shared.
    let app = Router::new()
        .route("/", routing::get(home_handler))
        // --- Catalogs -------------------------------------------------
        .route("/adventures", routing::get(adventures_handler))
        .route("/codex", routing::get(codex_hub_handler))
        // --- Rust game ------------------------------------------------
        .route("/rust/adventures", routing::get(rust_adventures_handler))
        .route("/rust/adventures/{chapter}", routing::get(rust_chapter_handler))
        .route("/rust/quests/{quest_id}", routing::get(rust_quest_handler))
        .route("/rust/quest/{quest_id}", routing::get(rust_quest_handler))
        .route("/rust/codex", routing::get(rust_codex_handler))
        .route("/rust/codex/{chapter}/article", routing::get(rust_article_handler))
        // --- Python game ----------------------------------------------
        .route("/python/adventures", routing::get(python_adventures_handler))
        .route("/python/adventures/{chapter}", routing::get(python_chapter_handler))
        .route("/python/quests/{quest_id}", routing::get(python_quest_handler))
        .route("/python/quest/{quest_id}", routing::get(python_quest_handler))
        .route("/python/codex", routing::get(python_codex_handler))
        .route("/python/codex/{chapter}/article", routing::get(python_article_handler))
        // --- Node.js game ---------------------------------------------
        .route("/node/adventures", routing::get(node_adventures_handler))
        .route("/node/adventures/{chapter}", routing::get(node_chapter_handler))
        .route("/node/quests/{quest_id}", routing::get(node_quest_handler))
        .route("/node/quest/{quest_id}", routing::get(node_quest_handler))
        .route("/node/codex", routing::get(node_codex_handler))
        .route("/node/codex/{chapter}/article", routing::get(node_article_handler))
        // --- Go game ---------------------------------------------------
        .route("/golang/adventures", routing::get(golang_adventures_handler))
        .route("/golang/adventures/{chapter}", routing::get(golang_chapter_handler))
        .route("/golang/quests/{quest_id}", routing::get(golang_quest_handler))
        .route("/golang/quest/{quest_id}", routing::get(golang_quest_handler))
        .route("/golang/codex", routing::get(golang_codex_handler))
        .route("/golang/codex/{chapter}/article", routing::get(golang_article_handler))
        // --- Legacy single-game URLs (pre-v0.1.0) → permanent redirects
        .route("/adventures/{chapter}", routing::get(legacy_chapter_redirect))
        .route("/codex/{chapter}/article", routing::get(legacy_article_redirect))
        .route("/quest/{quest_id}", routing::get(legacy_quest_redirect))
        .route("/leaderboard", routing::get(leaderboard_handler))
        // Short links: /rust-07-floats, /py-01-print, /node-01-console, /go-01-package
        .route("/rust-{slug}", routing::get(quest_shortcut_handler))
        .route("/py-{slug}", routing::get(python_quest_shortcut_handler))
        .route("/node-{slug}", routing::get(node_quest_shortcut_handler))
        .route("/go-{slug}", routing::get(go_quest_shortcut_handler))
        // Account cabinet & password recovery (Brevo-only auth era)
        .route("/account", routing::get(account_handler))
        .route("/recovery", routing::get(recovery_page_handler))
        .route("/health", routing::get(health_handler))
        .route("/api/quest/quick-check", routing::post(quick_check_handler))
        .route("/api/quest/validate", routing::post(validate_quest_handler))
        .route("/api/achievements/pending", routing::get(pending_achievements_handler))
        // Sign-in and sign-out
        .route("/api/auth/login", routing::post(login_handler))
        .route("/api/auth/logout", routing::post(logout_handler))
        // Auth API (via Brevo)
        .route("/api/auth/register", routing::post(register_handler))
        .route("/api/auth/verify-email", routing::post(verify_email_handler))
        // Password recovery
        .route("/api/auth/recovery-request", routing::post(recovery_request_handler))
        .route("/api/auth/recovery-confirm", routing::post(recovery_confirm_handler))
        // Account cabinet API
        .route("/api/auth/account/nickname", routing::post(account_nickname_handler))
        .route("/api/auth/account/email-request", routing::post(account_email_request_handler))
        .route("/api/auth/account/email-confirm", routing::post(account_email_confirm_handler))
        .route("/api/auth/account/password", routing::post(account_password_handler))
        .route("/api/auth/account/signout-others", routing::post(account_signout_others_handler))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(error_pages::not_found_handler)
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    // 7. Bind to Port (compatible with local test & Leapcell remote hosting)
    let port: u16 = (env::var("PORT").ok())
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0; 4], port));
    tracing::info!("✨ Ferris Garden running on http://127.0.0.1:{}", port);
    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
