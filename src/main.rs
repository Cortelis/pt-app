use std::{env, error::Error, net::SocketAddr, process, sync::Arc };
use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware,
    response::IntoResponse,
    routing,
    Json, Router,
};
use tera::Tera;
use tokio::net::TcpListener;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod achievements;
mod articles;
mod articles_vi;
mod articles_ja;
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
mod i18n_ja;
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
    account_delete_handler, account_export_handler, account_nickname_handler, account_password_handler,
    account_reset_progress_handler, account_signout_others_handler,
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

/// Baseline security headers for every response.
///
/// The CSP keeps `'unsafe-inline'` because the project still ships a few
/// inline scripts/styles (leaderboard tabs, progress bars). It still blocks
/// external script injection, framing and form hijacking. Inline event
/// handlers (`onclick=…`) would be blocked by a stricter policy, so they are
/// part of the same follow-up as moving those handlers into app.js.
async fn security_headers(
    req: Request,
    next: middleware::Next,
) -> axum::response::Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("strict-origin-when-cross-origin"));
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; \
             img-src 'self' data:; \
             style-src 'self' 'unsafe-inline'; \
             script-src 'self' 'unsafe-inline'; \
             font-src 'self'; \
             connect-src 'self'; \
             frame-ancestors 'none'; \
             base-uri 'self'; \
             form-action 'self'",
        ),
    );
    resp
}

/// Per-IP rate limiting for the expensive / abusable endpoints.
///
/// * email-sending auth endpoints — 5 requests / 15 min per IP;
/// * the rest of `/api/auth/` — 30 / min;
/// * quest validation — 120 / min (normal play never comes close);
/// * index quick-check — 30 / min.
///
/// Behind Railway/Leapcell `X-Forwarded-For` carries the real client IP.
/// When it is absent (local curl) the "unknown" bucket is shared, which is
/// fine for development.
async fn rate_limit(
    State(state): State<AppState>,
    req: Request,
    next: middleware::Next,
) -> axum::response::Response {
    let path = req.uri().path().to_string();
    let (bucket, limit, window_secs) = match path.as_str() {
        "/api/auth/register"
        | "/api/auth/recovery-request"
        | "/api/auth/account/email-request" => ("email", 5u32, 900u64),
        _ if path.starts_with("/api/auth/") => ("auth", 30, 60),
        "/api/quest/validate" => ("validate", 120, 60),
        "/api/quest/quick-check" => ("quick", 30, 60),
        _ => return next.run(req).await,
    };

    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .or_else(|| {
            req.headers()
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(|v| v.to_string())
        })
        .unwrap_or_else(|| "unknown".to_string());

    let key = format!("{ip}:{bucket}");
    if !state.rate.check(&key, limit, std::time::Duration::from_secs(window_secs)) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "ok": false,
                "error": "Too many requests. Please wait a bit and try again."
            })),
        )
            .into_response();
    }

    next.run(req).await
}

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
    //
    // SECURITY: Tera only auto-escapes `.html` / `.htm` / `.xml` by default,
    // but this project stores its templates as `.tera`. Without the explicit
    // `autoescape_on` call every `{{ value }}` is emitted verbatim, which
    // turned the `?lang=` query parameter and the user nickname into XSS
    // vectors. Escaping is enabled here for every template in the project;
    // trusted HTML (codex articles) opts out with the `| safe` filter.
    let mut tera = Tera::new("templates/**/*.tera").unwrap_or_else(|e| {
        tracing::error!("Template parsing error: {e}");
        process::exit(1);
    });
    tera.autoescape_on(vec![".tera"]);
    tracing::info!("Loaded templates successfully (autoescape: .tera).");

    // 4. Read auth configuration from environment
    let brevo_api_key = env::var("BREVO_API_KEY").unwrap_or_default();
    if brevo_api_key.is_empty() {
        tracing::warn!("BREVO_API_KEY not set — email sending is in dev-skip mode.");
    }

    // 5. Initialize AppState (Arc wrapper with Deref)
    //
    // The email budget is a global safety net for the Brevo free tier. Keep a
    // little headroom under 300/day so a burst of legitimate sign-ups does not
    // hit the hard provider limit.
    let email_limit: u32 = env::var("BREVO_DAILY_LIMIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(250);
    let state: AppState = Arc::new(AppStateInner {
        tera,
        db,
        brevo_api_key,
        rate: state::RateLimiter::default(),
        email_budget: state::DailyCounter::new(email_limit),
    });
    let rate_limit_state = state.clone();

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
        .route("/api/auth/account/export", routing::get(account_export_handler))
        .route("/api/auth/account/reset-progress", routing::post(account_reset_progress_handler))
        .route("/api/auth/account/delete", routing::post(account_delete_handler))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(error_pages::not_found_handler)
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn_with_state(rate_limit_state, rate_limit))
        .layer(middleware::from_fn(security_headers));

    // 7. Bind to Port (compatible with local test & Leapcell remote hosting)
    let port: u16 = (env::var("PORT").ok())
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0; 4], port));
    tracing::info!("✨ Ferris Garden running on http://127.0.0.1:{}", port);
    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
