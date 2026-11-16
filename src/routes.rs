use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::config;
use crate::db;
use crate::error_pages;
use crate::games::{self, GameMeta};
use crate::golang;
use crate::i18n;
use crate::node;
use crate::python;
use crate::quests;
use crate::state::AppState;

const SESSION_COOKIE_NAME: &str = "fg_session";

#[derive(Debug, Deserialize)]
pub struct HomeQuery {
    pub lang: Option<String>,
    /// Set by the "quest is locked" redirect so the adventure map can explain
    /// why the player was bounced back (`?locked=1`).
    pub locked: Option<String>,
}

/// Canonical interface language.
///
/// Only the five shipped editions are accepted; everything else falls back to
/// English. This is both a UX guarantee and the first line of defence against
/// reflected XSS via `?lang=` — the raw query value is never echoed back into
/// the page.
pub fn normalize_lang(raw: Option<&str>) -> &'static str {
    match raw {
        Some("ru") => "ru",
        Some("ko") => "ko",
        Some("zh") => "zh",
        Some("vi") => "vi",
        Some("ja") => "ja",
        _ => i18n::DEF_LANG,
    }
}

/// Canonical language as an owned `String` (most handlers keep using `String`).
pub fn lang_from(params: &HomeQuery) -> String {
    normalize_lang(params.lang.as_deref()).to_string()
}

// todo: rewrite it into axum-extra
/// Helper to extract session ID from incoming Cookie header
pub fn extract_session_id(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|pair| {
            let mut parts = pair.trim().splitn(2, '=');
            let name = parts.next()?.trim();
            let value = parts.next()?.trim();
            if name == SESSION_COOKIE_NAME && !value.is_empty() {
                Some(value.to_string())
            } else {
                None
            }
        })
}

/// `; Secure` for the session cookie unless `FG_INSECURE_COOKIES=1`.
///
/// Production (Railway/Leapcell) is HTTPS, so the flag is on by default.
/// The escape hatch exists for plain-HTTP LAN development, where some
/// browsers refuse to store a `Secure` cookie even on localhost.
pub fn cookie_secure_suffix() -> &'static str {
    static SECURE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let secure = *SECURE.get_or_init(|| {
        !matches!(std::env::var("FG_INSECURE_COOKIES").as_deref(), Ok("1"))
    });
    if secure { "; Secure" } else { "" }
}

/// Build Set-Cookie header value for persistent guest session
fn make_session_cookie(session_id: &str) -> HeaderValue {
    let cookie_str = format!(
        "{}={}; Path=/; HttpOnly{}; SameSite=Lax; Max-Age=31536000",
        SESSION_COOKIE_NAME,
        session_id,
        cookie_secure_suffix()
    );
    HeaderValue::from_str(&cookie_str).unwrap_or(
        HeaderValue::from_static("fg_session=anonymous; Path=/")
    )
}

/// Appends `?lang=xx` (or nothing) to an internal path.
fn with_lang(path: &str, lang: &str) -> String {
    format!("{path}?lang={lang}")
}

/// Canonical URL of one quest inside its own game subtree.
///
/// This is the ONLY place a quest URL is assembled on the server: every
/// handler, redirect and API response goes through it, so a Python quest can
/// never be linked under `/rust/quests/` (and vice versa).
fn quest_url(kind: GameKind, quest_id: &str, lang: &str) -> String {
    format!("{}/quests/{}?lang={}", kind.base(), quest_id, lang)
}

// ---------------------------------------------------------------------------
// Which game are we rendering? (v0.1.0: one shared engine, N catalogs)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Rust,
    Python,
    Node,
    Golang,
}

impl GameKind {
    pub fn meta(self) -> &'static GameMeta {
        match self {
            GameKind::Rust => &games::RUST,
            GameKind::Python => &games::PYTHON,
            GameKind::Node => &games::NODE,
            GameKind::Golang => &games::GOLANG,
        }
    }

    /// Base path of the game, e.g. "/rust".
    fn base(self) -> String {
        format!("/{}", self.meta().slug)
    }

    fn adventures_path(self) -> String {
        format!("{}/adventures", self.base())
    }

    fn codex_path(self) -> String {
        format!("{}/codex", self.base())
    }
}

// ---------------------------------------------------------------------------
// Game-agnostic views over the two quest catalogs
// ---------------------------------------------------------------------------

pub trait ChapterLike: Sync {
    fn id(&self) -> &'static str;
    fn number(&self) -> u8;
    fn icon(&self) -> &'static str;
    fn title(&self, lang: &str) -> &'static str;
    fn desc(&self, lang: &str) -> &'static str;
    fn mascot_initial(&self, lang: &str) -> &'static str;
    fn mascot_success(&self, lang: &str) -> &'static str;
}

impl ChapterLike for quests::Chapter {
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn icon(&self) -> &'static str { self.icon }
    fn title(&self, lang: &str) -> &'static str {
        quests::Chapter::title(self, i18n::get_translation(lang))
    }
    fn desc(&self, lang: &str) -> &'static str {
        quests::Chapter::desc(self, i18n::get_translation(lang))
    }
    fn mascot_initial(&self, lang: &str) -> &'static str {
        quests::Chapter::mascot_initial(self, i18n::get_translation(lang))
    }
    fn mascot_success(&self, lang: &str) -> &'static str {
        quests::Chapter::mascot_success(self, i18n::get_translation(lang))
    }
}

impl ChapterLike for python::quests::Chapter {
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn icon(&self) -> &'static str { self.icon }
    fn title(&self, lang: &str) -> &'static str { self.title_for(lang) }
    fn desc(&self, lang: &str) -> &'static str { self.desc_for(lang) }
    fn mascot_initial(&self, lang: &str) -> &'static str { self.mascot_initial_for(lang) }
    fn mascot_success(&self, lang: &str) -> &'static str { self.mascot_success_for(lang) }
}

impl ChapterLike for node::quests::Chapter {
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn icon(&self) -> &'static str { self.icon }
    fn title(&self, lang: &str) -> &'static str { self.title_for(lang) }
    fn desc(&self, lang: &str) -> &'static str { self.desc_for(lang) }
    fn mascot_initial(&self, lang: &str) -> &'static str { self.mascot_initial_for(lang) }
    fn mascot_success(&self, lang: &str) -> &'static str { self.mascot_success_for(lang) }
}

impl ChapterLike for golang::quests::Chapter {
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn icon(&self) -> &'static str { self.icon }
    fn title(&self, lang: &str) -> &'static str { self.title_for(lang) }
    fn desc(&self, lang: &str) -> &'static str { self.desc_for(lang) }
    fn mascot_initial(&self, lang: &str) -> &'static str { self.mascot_initial_for(lang) }
    fn mascot_success(&self, lang: &str) -> &'static str { self.mascot_success_for(lang) }
}

pub trait QuestLike: Sync {
    fn kind(&self) -> GameKind;
    fn id(&self) -> &'static str;
    fn number(&self) -> u8;
    fn xp_reward(&self) -> i64;
    fn chapter_id(&self) -> &'static str;
    fn answers(&self) -> &'static [&'static [&'static str]];
    fn placeholders(&self) -> &'static [Option<&'static str>];
    fn code(&self) -> &'static [&'static str];
    fn title(&self, lang: &str) -> &'static str;
    fn concept(&self, lang: &str) -> &'static str;
    fn lore(&self, lang: &str) -> &'static str;
    fn hint(&self, lang: &str) -> &'static str;
    fn mascot_initial(&self, lang: &str) -> &'static str;
    fn mascot_success(&self, lang: &str) -> &'static str;
    fn validate_tokens(&self, inputs: &[&str]) -> bool;
}

impl QuestLike for quests::Quest {
    fn kind(&self) -> GameKind { GameKind::Rust }
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn xp_reward(&self) -> i64 { self.xp_reward }
    fn chapter_id(&self) -> &'static str { self.chapter_id }
    fn answers(&self) -> &'static [&'static [&'static str]] { self.answers }
    fn placeholders(&self) -> &'static [Option<&'static str>] { self.placeholders }
    fn code(&self) -> &'static [&'static str] { self.code }
    fn title(&self, lang: &str) -> &'static str { self.get_title(i18n::get_translation(lang)) }
    fn concept(&self, lang: &str) -> &'static str {
        self.get_concept(i18n::get_translation(lang))
    }
    fn lore(&self, lang: &str) -> &'static str { self.get_lore(i18n::get_translation(lang)) }
    fn hint(&self, lang: &str) -> &'static str { self.get_hint(i18n::get_translation(lang)) }
    fn mascot_initial(&self, lang: &str) -> &'static str {
        self.get_mascot_initial(i18n::get_translation(lang))
    }
    fn mascot_success(&self, lang: &str) -> &'static str {
        self.get_mascot_success(i18n::get_translation(lang))
    }
    fn validate_tokens(&self, inputs: &[&str]) -> bool { quests::Quest::validate_tokens(self, inputs) }
}

impl QuestLike for python::quests::Quest {
    fn kind(&self) -> GameKind { GameKind::Python }
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn xp_reward(&self) -> i64 { self.xp_reward }
    fn chapter_id(&self) -> &'static str { self.chapter_id }
    fn answers(&self) -> &'static [&'static [&'static str]] { self.answers }
    fn placeholders(&self) -> &'static [Option<&'static str>] { self.placeholders }
    fn code(&self) -> &'static [&'static str] { self.code }
    fn title(&self, lang: &str) -> &'static str { self.title_for(lang) }
    fn concept(&self, lang: &str) -> &'static str { self.concept_for(lang) }
    fn lore(&self, lang: &str) -> &'static str { self.lore_for(lang) }
    fn hint(&self, lang: &str) -> &'static str { self.hint_for(lang) }
    fn mascot_initial(&self, lang: &str) -> &'static str {
        python::quests::Quest::mascot_initial(self, lang)
    }
    fn mascot_success(&self, lang: &str) -> &'static str {
        python::quests::Quest::mascot_success(self, lang)
    }
    fn validate_tokens(&self, inputs: &[&str]) -> bool {
        python::quests::Quest::validate_tokens(self, inputs)
    }
}

impl QuestLike for node::quests::Quest {
    fn kind(&self) -> GameKind { GameKind::Node }
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn xp_reward(&self) -> i64 { self.xp_reward }
    fn chapter_id(&self) -> &'static str { self.chapter_id }
    fn answers(&self) -> &'static [&'static [&'static str]] { self.answers }
    fn placeholders(&self) -> &'static [Option<&'static str>] { self.placeholders }
    fn code(&self) -> &'static [&'static str] { self.code }
    fn title(&self, lang: &str) -> &'static str { self.title_for(lang) }
    fn concept(&self, lang: &str) -> &'static str { self.concept_for(lang) }
    fn lore(&self, lang: &str) -> &'static str { self.lore_for(lang) }
    fn hint(&self, lang: &str) -> &'static str { self.hint_for(lang) }
    fn mascot_initial(&self, lang: &str) -> &'static str {
        node::quests::Quest::mascot_initial(self, lang)
    }
    fn mascot_success(&self, lang: &str) -> &'static str {
        node::quests::Quest::mascot_success(self, lang)
    }
    fn validate_tokens(&self, inputs: &[&str]) -> bool {
        node::quests::Quest::validate_tokens(self, inputs)
    }
}

impl QuestLike for golang::quests::Quest {
    fn kind(&self) -> GameKind { GameKind::Golang }
    fn id(&self) -> &'static str { self.id }
    fn number(&self) -> u8 { self.number }
    fn xp_reward(&self) -> i64 { self.xp_reward }
    fn chapter_id(&self) -> &'static str { self.chapter_id }
    fn answers(&self) -> &'static [&'static [&'static str]] { self.answers }
    fn placeholders(&self) -> &'static [Option<&'static str>] { self.placeholders }
    fn code(&self) -> &'static [&'static str] { self.code }
    fn title(&self, lang: &str) -> &'static str { self.title_for(lang) }
    fn concept(&self, lang: &str) -> &'static str { self.concept_for(lang) }
    fn lore(&self, lang: &str) -> &'static str { self.lore_for(lang) }
    fn hint(&self, lang: &str) -> &'static str { self.hint_for(lang) }
    fn mascot_initial(&self, lang: &str) -> &'static str {
        golang::quests::Quest::mascot_initial(self, lang)
    }
    fn mascot_success(&self, lang: &str) -> &'static str {
        golang::quests::Quest::mascot_success(self, lang)
    }
    fn validate_tokens(&self, inputs: &[&str]) -> bool {
        golang::quests::Quest::validate_tokens(self, inputs)
    }
}

/// Finds a quest in any catalog (ids are prefixed: `rust-` / `py-` / `node-` / `go-`).
pub fn find_any_quest(id: &str) -> Option<&'static dyn QuestLike> {
    if let Some(q) = quests::find_quest(id) {
        return Some(q);
    }
    if let Some(q) = python::quests::find_quest(id) {
        return Some(q);
    }
    if let Some(q) = node::quests::find_quest(id) {
        return Some(q);
    }
    golang::quests::find_quest(id).map(|q| q as &'static dyn QuestLike)
}

fn find_chapter_in(kind: GameKind, param: &str) -> Option<&'static dyn ChapterLike> {
    match kind {
        GameKind::Rust => quests::find_chapter(param).map(|c| c as &'static dyn ChapterLike),
        GameKind::Python => python::quests::find_chapter(param)
            .map(|c| c as &'static dyn ChapterLike),
        GameKind::Node => node::quests::find_chapter(param)
            .map(|c| c as &'static dyn ChapterLike),
        GameKind::Golang => golang::quests::find_chapter(param)
            .map(|c| c as &'static dyn ChapterLike),
    }
}

fn chapter_by_number(kind: GameKind, number: u8) -> Option<&'static dyn ChapterLike> {
    match kind {
        GameKind::Rust => quests::CHAPTERS
            .iter()
            .find(|c| c.number == number)
            .map(|c| c as &'static dyn ChapterLike),
        GameKind::Python => python::quests::CHAPTERS
            .iter()
            .find(|c| c.number == number)
            .map(|c| c as &'static dyn ChapterLike),
        GameKind::Node => node::quests::CHAPTERS
            .iter()
            .find(|c| c.number == number)
            .map(|c| c as &'static dyn ChapterLike),
        GameKind::Golang => golang::quests::CHAPTERS
            .iter()
            .find(|c| c.number == number)
            .map(|c| c as &'static dyn ChapterLike),
    }
}

/// Neighbouring chapters of `chapter` inside the same game. The chapter page
/// and the codex article page share one prev / all / next navigation, so the
/// lookup lives in one place.
fn chapter_nav(
    kind: GameKind,
    chapter: &dyn ChapterLike,
    lang: &str,
) -> (Option<NavChapterView>, Option<NavChapterView>) {
    let view = |c: &'static dyn ChapterLike| NavChapterView {
        id: c.id(),
        icon: c.icon(),
        title: c.title(lang).to_string(),
    };
    let prev = if chapter.number() > 1 {
        chapter_by_number(kind, chapter.number() - 1).map(view)
    } else {
        None
    };
    let next = if (chapter.number() as usize) < chapter_count(kind) {
        chapter_by_number(kind, chapter.number() + 1).map(view)
    } else {
        None
    };
    (prev, next)
}

fn chapter_count(kind: GameKind) -> usize {
    match kind {
        GameKind::Rust => quests::CHAPTERS.len(),
        GameKind::Python => python::quests::CHAPTERS.len(),
        GameKind::Node => node::quests::CHAPTERS.len(),
        GameKind::Golang => golang::quests::CHAPTERS.len(),
    }
}

fn total_quest_count(kind: GameKind) -> usize {
    match kind {
        GameKind::Rust => quests::total_quest_count(),
        GameKind::Python => python::quests::total_quest_count(),
        GameKind::Node => node::quests::total_quest_count(),
        GameKind::Golang => golang::quests::total_quest_count(),
    }
}

fn prev_quest_id(kind: GameKind, number: u8) -> Option<&'static str> {
    match kind {
        GameKind::Rust => quests::prev_quest(number).map(|q| q.id),
        GameKind::Python => python::quests::prev_quest(number).map(|q| q.id),
        GameKind::Node => node::quests::prev_quest(number).map(|q| q.id),
        GameKind::Golang => golang::quests::prev_quest(number).map(|q| q.id),
    }
}

fn next_quest_id(kind: GameKind, number: u8) -> Option<&'static str> {
    match kind {
        GameKind::Rust => quests::next_quest(number).map(|q| q.id),
        GameKind::Python => python::quests::next_quest(number).map(|q| q.id),
        GameKind::Node => node::quests::next_quest(number).map(|q| q.id),
        GameKind::Golang => golang::quests::next_quest(number).map(|q| q.id),
    }
}

/// Quest ids belonging to one game — used to compute per-game progress.
fn game_quest_ids(kind: GameKind) -> Vec<&'static str> {
    match kind {
        GameKind::Rust => quests::QUESTS.iter().map(|q| q.id).collect(),
        GameKind::Python => python::quests::QUESTS.iter().map(|q| q.id).collect(),
        GameKind::Node => node::quests::QUESTS.iter().map(|q| q.id).collect(),
        GameKind::Golang => golang::quests::QUESTS.iter().map(|q| q.id).collect(),
    }
}

fn completed_in_game(kind: GameKind, completed: &[String]) -> usize {
    let ids = game_quest_ids(kind);
    completed
        .iter()
        .filter(|c| ids.iter().any(|id| id == &c.as_str()))
        .count()
}

fn has_article(kind: GameKind, chapter_id: &str) -> bool {
    match kind {
        GameKind::Rust => crate::articles::has_article(chapter_id),
        GameKind::Python => python::articles::has_article(chapter_id),
        GameKind::Node => node::articles::has_article(chapter_id),
        GameKind::Golang => golang::articles::has_article(chapter_id),
    }
}

/// Chapter rows in a game-agnostic shape, so the card builders stay shared.
struct ChapterRow {
    id: &'static str,
    number: u8,
    icon: &'static str,
    title: String,
    desc: String,
    quest_ids: Vec<&'static str>,
    has_article: bool,
}

fn chapter_rows(kind: GameKind, lang: &str) -> Vec<ChapterRow> {
    let chapters: Vec<&'static dyn ChapterLike> = match kind {
        GameKind::Rust => quests::CHAPTERS.iter().map(|c| c as &'static dyn ChapterLike).collect(),
        GameKind::Python => python::quests::CHAPTERS
            .iter()
            .map(|c| c as &'static dyn ChapterLike)
            .collect(),
        GameKind::Node => node::quests::CHAPTERS
            .iter()
            .map(|c| c as &'static dyn ChapterLike)
            .collect(),
        GameKind::Golang => golang::quests::CHAPTERS
            .iter()
            .map(|c| c as &'static dyn ChapterLike)
            .collect(),
    };

    chapters
        .into_iter()
        .map(|ch| {
            let quest_ids = match kind {
                GameKind::Rust => quests::chapter_quests(ch.id()).iter().map(|q| q.id).collect(),
                GameKind::Python => python::quests::chapter_quests(ch.id())
                    .iter()
                    .map(|q| q.id)
                    .collect(),
                GameKind::Node => node::quests::chapter_quests(ch.id())
                    .iter()
                    .map(|q| q.id)
                    .collect(),
                GameKind::Golang => golang::quests::chapter_quests(ch.id())
                    .iter()
                    .map(|q| q.id)
                    .collect(),
            };
            ChapterRow {
                id: ch.id(),
                number: ch.number(),
                icon: ch.icon(),
                title: ch.title(lang).to_string(),
                desc: ch.desc(lang).to_string(),
                quest_ids,
                has_article: has_article(kind, ch.id()),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Chapter & quest view models (chapter-split pages)
// ---------------------------------------------------------------------------

/// One chapter rendered as a card on the adventures map / codex overview.
#[derive(Debug, Serialize)]
pub struct ChapterCardView {
    pub id: &'static str,
    pub number: u8,
    pub icon: &'static str,
    pub title: String,
    pub desc: String,
    pub quest_count: usize,
    pub completed_count: usize,
    pub completed_all: bool,
    pub progress_percent: i64,
    pub has_article: bool,
}

/// One quest rendered as a card on a chapter page (adventure or codex).
#[derive(Debug, Serialize)]
pub struct ChapterQuestView {
    pub id: &'static str,
    pub number: u8,
    pub title: String,
    pub concept: String,
    pub xp_reward: i64,
    pub is_completed: bool,
    pub is_unlocked: bool,
}

/// One rendered piece of a code line: a plain text span (`slot_number = 0`),
/// a slot input (`slot_number` = 1-based slot index), or an echo of a slot
/// that already has an input elsewhere (`echo_slot` > 0).
#[derive(Debug, Serialize)]
pub struct QuestPieceView {
    pub text: String,
    pub slot_number: usize,
    /// 1-based slot index mirrored here (0 = not an echo). Some quests use the
    /// same slot marker on several lines (e.g. `typeof` twice); the API still
    /// expects exactly one token per answer, so only the first occurrence is
    /// an `<input>` and the rest are read-only echoes kept in sync by app.js.
    pub echo_slot: usize,
    /// Per-slot input hint (text pieces keep it empty).
    pub placeholder_text: String,
    /// Canonical answer of this slot, revealed only after completion.
    pub answer_value: String,
}

/// One rendered line of the quest code block. Slotted lines carry one or
/// more slot inputs inside `pieces` (text spans alternate with inputs in
/// reading order — several slots may share one line, e.g. a tuple);
/// `slot` is true when at least one input is present.
#[derive(Debug, Serialize)]
pub struct QuestLineView {
    pub indent_spaces: usize,
    pub indent_str: String,
    pub slot: bool,
    pub pieces: Vec<QuestPieceView>,
    pub comment: Option<String>,
}

/// Minimal quest projection for the runner template (id / number / reward).
#[derive(Debug, Serialize)]
pub struct QuestView {
    pub id: &'static str,
    pub number: u8,
    pub xp_reward: i64,
}

/// Prev/next chapter navigation pill.
#[derive(Debug, Serialize)]
pub struct NavChapterView {
    pub id: &'static str,
    pub icon: &'static str,
    pub title: String,
}

fn build_chapter_cards(
    kind: GameKind,
    lang: &str,
    completed: &[String],
) -> Vec<ChapterCardView> {
    chapter_rows(kind, lang)
        .into_iter()
        .map(|ch| {
            let total = ch.quest_ids.len();
            let done = ch
                .quest_ids
                .iter()
                .filter(|qid| completed.iter().any(|c| c == *qid))
                .count();
            ChapterCardView {
                id: ch.id,
                number: ch.number,
                icon: ch.icon,
                title: ch.title,
                desc: ch.desc,
                quest_count: total,
                completed_count: done,
                completed_all: total > 0 && done == total,
                progress_percent: games::percent_of(done, total),
                has_article: ch.has_article,
            }
        })
        .collect()
}

fn build_chapter_quests(
    kind: GameKind,
    chapter_id: &str,
    lang: &str,
    completed: &[String],
) -> Vec<ChapterQuestView> {
    let rows: Vec<(&'static dyn QuestLike, Option<&'static str>)> = match kind {
        GameKind::Rust => quests::chapter_quests(chapter_id)
            .into_iter()
            .map(|q| {
                let prev = quests::prev_quest(q.number).map(|p| p.id);
                (q as &'static dyn QuestLike, prev)
            })
            .collect(),
        GameKind::Python => python::quests::chapter_quests(chapter_id)
            .into_iter()
            .map(|q| {
                let prev = python::quests::prev_quest(q.number).map(|p| p.id);
                (q as &'static dyn QuestLike, prev)
            })
            .collect(),
        GameKind::Node => node::quests::chapter_quests(chapter_id)
            .into_iter()
            .map(|q| {
                let prev = node::quests::prev_quest(q.number).map(|p| p.id);
                (q as &'static dyn QuestLike, prev)
            })
            .collect(),
        GameKind::Golang => golang::quests::chapter_quests(chapter_id)
            .into_iter()
            .map(|q| {
                let prev = golang::quests::prev_quest(q.number).map(|p| p.id);
                (q as &'static dyn QuestLike, prev)
            })
            .collect(),
    };

    rows.into_iter()
        .map(|(q, prev)| {
            let is_completed = completed.iter().any(|c| c == q.id());
            let is_unlocked = is_completed
                || prev
                    .map(|pid| completed.iter().any(|c| c == pid))
                    .unwrap_or(true);
            ChapterQuestView {
                id: q.id(),
                number: q.number(),
                title: q.title(lang).to_string(),
                concept: q.concept(lang).to_string(),
                xp_reward: q.xp_reward(),
                is_completed,
                is_unlocked,
            }
        })
        .collect()
}

/// Splits the quest `code` into renderable lines. Every slot marker on a
/// line becomes a piece in `pieces`, with text spans between them; a
/// trailing comment separator (` // ` for Rust/Node/Go, `  # ` for Python)
/// becomes a separate comment span. Markers never collide because `{slot}`
/// is not a substring of `{slot2}`/`{slot3}`...
///
/// Two important cases are handled explicitly:
/// * `#` is only a comment in Python. In Rust `#` starts an attribute
///   (`#[derive({slot})]`), which must stay code so its slot is rendered.
/// * a slot may be referenced several times (e.g. `typeof` on two lines).
///   Only the first occurrence becomes an `<input>`; later occurrences become
///   read-only echoes kept in sync by app.js, because the API expects exactly
///   one token per answer.
fn build_render_lines(
    quest: &dyn QuestLike,
    is_completed: bool,
    comment_sep: &str,
) -> Vec<QuestLineView> {
    let hash_comments = comment_sep.trim_start().starts_with('#');
    let slash_comments = comment_sep.trim_start().starts_with("//");
    let mut seen_slots: std::collections::HashSet<usize> = std::collections::HashSet::new();

    quest
        .code()
        .iter()
        .map(|raw| {
            let indent_spaces = raw.len() - raw.trim_start_matches(' ').len();
            let (body, comment) = match raw.find(comment_sep) {
                Some(pos) => (
                    raw[..pos].to_string(),
                    Some(raw[pos..].trim_start().to_string()),
                ),
                // A comment-only line (`# ...` in Python, `// ...` elsewhere):
                // keep the indentation, style the whole line as a comment.
                None if hash_comments && raw.trim_start().starts_with('#') => {
                    let trimmed = raw.trim_start();
                    let indent_len = raw.len() - trimmed.len();
                    (raw[..indent_len].to_string(), Some(trimmed.to_string()))
                }
                None if slash_comments && raw.trim_start().starts_with("//") => {
                    let trimmed = raw.trim_start();
                    let indent_len = raw.len() - trimmed.len();
                    (raw[..indent_len].to_string(), Some(trimmed.to_string()))
                }
                None => (raw.to_string(), None),
            };

            // Every marker on this line, in reading order. The old
            // `body.find()` pass only found the first occurrence of each slot
            // and silently left repeated markers as literal `{slot}` text.
            let mut hits: Vec<(usize, usize)> = Vec::new();
            let mut search_from = 0usize;
            loop {
                let next = (1..=quest.answers().len())
                    .filter_map(|i| {
                        body[search_from..]
                            .find(&slot_marker(i))
                            .map(|pos| (search_from + pos, i))
                    })
                    .min_by_key(|&(pos, _)| pos);
                match next {
                    Some((pos, i)) => {
                        hits.push((pos, i));
                        search_from = pos + slot_marker(i).len();
                    }
                    None => break,
                }
            }

            let mut pieces: Vec<QuestPieceView> = Vec::new();
            let mut cursor = 0usize;
            for (n, &(pos, i)) in hits.iter().enumerate() {
                let marker = slot_marker(i);
                // The first text span carries the line's indentation — it is
                // rendered as its own span, so strip it from the text.
                let mut text = body[cursor..pos].to_string();
                if n == 0 {
                    let cut = indent_spaces.min(text.len());
                    text = text[cut..].to_string();
                }
                if !text.is_empty() {
                    pieces.push(QuestPieceView {
                        text,
                        slot_number: 0,
                        echo_slot: 0,
                        placeholder_text: String::new(),
                        answer_value: String::new(),
                    });
                }
                let answer = if is_completed {
                    quest.answers()[i - 1].first().copied().unwrap_or("")
                } else {
                    ""
                };
                if seen_slots.insert(i) {
                    let placeholder = quest.placeholders().get(i - 1)
                        .copied().flatten().unwrap_or("");
                    pieces.push(QuestPieceView {
                        text: String::new(),
                        slot_number: i,
                        echo_slot: 0,
                        placeholder_text: placeholder.to_string(),
                        answer_value: answer.to_string(),
                    });
                } else {
                    pieces.push(QuestPieceView {
                        text: String::new(),
                        slot_number: 0,
                        echo_slot: i,
                        placeholder_text: String::new(),
                        answer_value: answer.to_string(),
                    });
                }
                cursor = pos + marker.len();
            }
            // Trailing text after the last marker — or the whole body on
            // plain lines.
            let mut text = body[cursor..].to_string();
            if hits.is_empty() {
                let cut = indent_spaces.min(text.len());
                text = text[cut..].to_string();
            }
            if !text.is_empty() {
                pieces.push(QuestPieceView {
                    text,
                    slot_number: 0,
                    echo_slot: 0,
                    placeholder_text: String::new(),
                    answer_value: String::new(),
                });
            }

            QuestLineView {
                indent_spaces,
                indent_str: " ".repeat(indent_spaces),
                slot: !hits.is_empty(),
                pieces,
                comment,
            }
        })
        .collect()
}

/// Marker text of slot i (1-based): slot 1 = `{slot}`, slot 2+ = `{slotN}`.
fn slot_marker(i: usize) -> String {
    if i <= 1 { "{slot}".to_string() } else { format!("{{slot{i}}}") }
}

// ---------------------------------------------------------------------------
// Home
// ---------------------------------------------------------------------------

pub async fn home_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, user_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading your garden", &e);
            tracing::error!("Database session error: {e}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, "/",
            );
        }
    };

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("active_page", "home");
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("index.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error: {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The home page could not be rendered. Please try again in a moment.",
                "/",
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

// ---------------------------------------------------------------------------
// Hubs: /adventures (games) and /codex (codexes)
// ---------------------------------------------------------------------------

pub async fn adventures_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, user_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the game library", &e);
            tracing::error!("Database session error in adventures hub: {e}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, "/adventures",
            );
        }
    };

    let cards = games::catalog(
        translation,
        &lang,
        &user_stats.completed_quest_ids,
        games::CatalogLink::Adventures,
    );
    let playable = games::PLAYABLE.len();
    // Totals across every world — always derived from the registry, so a new
    // game is counted automatically (and never twice).
    let total_quests: usize = games::PLAYABLE
        .iter()
        .map(|g| games::stats(g.slug).1)
        .sum();
    let total_chapters: usize = games::PLAYABLE
        .iter()
        .map(|g| games::stats(g.slug).0)
        .sum();

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("games", &cards);
        ctx.insert("playable_count", &playable);
        ctx.insert("total_quests_num", &total_quests);
        ctx.insert("total_chapters_num", &total_chapters);
        ctx.insert("active_page", "adventures");
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("games.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (games.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The game library could not be rendered. Please try again in a moment.",
                "/adventures",
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

pub async fn codex_hub_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, initial_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the codex library", &e);
            tracing::error!("Database session error in codex hub: {e}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, "/codex",
            );
        }
    };

    // Exploring any codex counts as scholarship.
    let _ = db::sync_and_award_achievements(&state.db, &session_id, true).await;
    let user_stats = db::get_user_stats(&state.db, &session_id)
        .await
        .unwrap_or(initial_stats);

    let cards = games::catalog(
        translation,
        &lang,
        &user_stats.completed_quest_ids,
        games::CatalogLink::Codex,
    );

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("games", &cards);
        ctx.insert("active_page", "codex");
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("codex_hub.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (codex_hub.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The codex library could not be rendered. Please try again in a moment.",
                "/codex",
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

// ---------------------------------------------------------------------------
// Per-game pages: /{game}/adventures, /{game}/quests/{id}, /{game}/codex
// ---------------------------------------------------------------------------

async fn render_game_adventures(
    state: AppState,
    headers: HeaderMap,
    params: HomeQuery,
    kind: GameKind,
) -> Response {
    let meta = kind.meta();
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, user_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the adventure map", &e);
            tracing::error!("Database session error in adventures: {e}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg,
                &kind.adventures_path(),
            );
        }
    };

    let (game_title, game_subtitle, game_mascot) = match kind {
        GameKind::Rust => (
            translation.world_rust_title.to_string(),
            translation.world_rust_desc.to_string(),
            translation.mascot_initial_speech.to_string(),
        ),
        GameKind::Python => (
            python::GAME_TITLE.get(&lang).to_string(),
            python::GAME_SUBTITLE.get(&lang).to_string(),
            python::GAME_MASCOT.get(&lang).to_string(),
        ),
        GameKind::Node => (
            node::GAME_TITLE.get(&lang).to_string(),
            node::GAME_SUBTITLE.get(&lang).to_string(),
            node::GAME_MASCOT.get(&lang).to_string(),
        ),
        GameKind::Golang => (
            golang::GAME_TITLE.get(&lang).to_string(),
            golang::GAME_SUBTITLE.get(&lang).to_string(),
            golang::GAME_MASCOT.get(&lang).to_string(),
        ),
    };

    let chapters = build_chapter_cards(kind, &lang, &user_stats.completed_quest_ids);
    let game_completed = completed_in_game(kind, &user_stats.completed_quest_ids);
    let game_total = total_quest_count(kind);
    // `?locked=1` is set by the quest runner when a locked quest is opened.
    let locked_notice = params.locked.as_deref() == Some("1");

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("game", meta);
        ctx.insert("game_title", &game_title);
        ctx.insert("game_subtitle", &game_subtitle);
        ctx.insert("game_mascot", &game_mascot);
        ctx.insert("chapters", &chapters);
        ctx.insert("game_completed", &game_completed);
        ctx.insert("game_total", &game_total);
        ctx.insert("game_percent", &games::percent_of(game_completed, game_total));
        ctx.insert("locked_notice", &locked_notice);
        ctx.insert("active_page", "adventures");
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("adventures.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (adventures.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The adventure map could not be rendered. Please try again in a moment.",
                &kind.adventures_path(),
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

async fn render_game_chapter(
    state: AppState,
    headers: HeaderMap,
    chapter_param: String,
    params: HomeQuery,
    kind: GameKind,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let chapter = match find_chapter_in(kind, &chapter_param) {
        Some(ch) => ch,
        None => return Redirect::to(&with_lang(&kind.adventures_path(), &lang)).into_response(),
    };

    let existing_sid = extract_session_id(&headers);
    let (session_id, user_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the chapter", &e);
            tracing::error!("Database session error in adventure chapter: {e}");
            let shown_path = format!("{}/{}", kind.adventures_path(), chapter_param);
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, &shown_path,
            );
        }
    };

    let quests_view = build_chapter_quests(
        kind, chapter.id(), &lang, &user_stats.completed_quest_ids,
    );
    let done_count = quests_view.iter().filter(|q| q.is_completed).count();
    let total_count = quests_view.len();
    let progress_percent = games::percent_of(done_count, total_count);

    let (prev_chapter, next_chapter) = chapter_nav(kind, chapter, &lang);

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("game", kind.meta());
        ctx.insert("active_page", "adventures");
        ctx.insert("chapter_id", chapter.id());
        ctx.insert("chapter_num", &chapter.number());
        ctx.insert("chapter_icon", chapter.icon());
        ctx.insert("chapter_title", chapter.title(&lang));
        ctx.insert("chapter_desc", chapter.desc(&lang));
        ctx.insert("mascot_speech", chapter.mascot_initial(&lang));
        ctx.insert("quests", &quests_view);
        ctx.insert("done_count", &done_count);
        ctx.insert("total_count", &total_count);
        ctx.insert("progress_percent", &progress_percent);
        ctx.insert("prev_chapter", &prev_chapter);
        ctx.insert("next_chapter", &next_chapter);
        ctx.insert("has_article", &has_article(kind, chapter.id()));
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("chapter.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (chapter.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The chapter could not be rendered. Please try again in a moment.",
                &format!("{}/{}", kind.adventures_path(), chapter_param),
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

async fn render_game_quest(
    state: AppState,
    headers: HeaderMap,
    quest_id: String,
    params: HomeQuery,
    kind: GameKind,
) -> Response {
    let meta = kind.meta();
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let quest = match find_any_quest(&quest_id) {
        Some(q) if q.kind() == kind => q,
        _ => return Redirect::to(&with_lang(&kind.adventures_path(), &lang)).into_response(),
    };

    let existing_sid = extract_session_id(&headers);
    let (session_id, user_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the quest", &e);
            tracing::error!("Database session error in quest runner: {e}");
            let shown_path = format!("{}/quests/{quest_id}", kind.base());
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, &shown_path,
            );
        }
    };

    let is_completed = user_stats.completed_quest_ids.iter().any(|q| q == &quest_id);

    // Access control: prevent skipping ahead into locked quests
    let is_unlocked = is_completed
        || prev_quest_id(kind, quest.number())
            .map(|prev| user_stats.completed_quest_ids.iter().any(|q| q == prev))
            .unwrap_or(true); // no previous quest => unlocked

    if !is_unlocked {
        return Redirect::to(&format!(
            "{}?locked=1&lang={}", kind.adventures_path(), lang
        )).into_response();
    }

    let chapter = find_chapter_in(kind, quest.chapter_id())
        .unwrap_or_else(|| chapter_by_number(kind, 1).expect("catalog has a first chapter"));

    let render_lines = build_render_lines(quest, is_completed, meta.comment_sep);
    let quest_view = QuestView {
        id: quest.id(),
        number: quest.number(),
        xp_reward: quest.xp_reward(),
    };

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("game", meta);
        ctx.insert("quest", &quest_view);
        ctx.insert("quest_title", quest.title(&lang));
        ctx.insert("quest_concept", quest.concept(&lang));
        ctx.insert("quest_lore", quest.lore(&lang));
        ctx.insert("quest_hint", quest.hint(&lang));
        ctx.insert(
            "mascot_speech",
            if is_completed { quest.mascot_success(&lang) } else { quest.mascot_initial(&lang) },
        );
        ctx.insert("is_completed", &is_completed);
        ctx.insert("render_lines", &render_lines);
        ctx.insert("chapter_title", chapter.title(&lang));
        ctx.insert("chapter_link", chapter.id());
        // Navigation is built here, on the server, from the quest's own game:
        // the template only renders the strings it is given.
        let prev_id_value = prev_quest_id(kind, quest.number());
        let next_id_value = next_quest_id(kind, quest.number());
        ctx.insert("prev_id", &prev_id_value.map(|s| s.to_string()));
        ctx.insert("next_id", &next_id_value.map(|s| s.to_string()));
        ctx.insert("prev_href", &prev_id_value.map(|id| quest_url(kind, id, &lang)));
        ctx.insert("next_href", &next_id_value.map(|id| quest_url(kind, id, &lang)));
        ctx.insert("active_page", "adventures");
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("quest_runner.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (quest_runner.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The quest page could not be rendered. Please try again in a moment.",
                &format!("{}/quests/{quest_id}", kind.base()),
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

async fn render_game_codex(
    state: AppState,
    headers: HeaderMap,
    params: HomeQuery,
    kind: GameKind,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, initial_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the codex", &e);
            tracing::error!("Database session error in codex: {e}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg,
                &kind.codex_path(),
            );
        }
    };

    // Award Codex Scholar achievement upon exploring the Codex
    let _ = db::sync_and_award_achievements(&state.db, &session_id, true).await;
    let user_stats = db::get_user_stats(&state.db, &session_id).await.unwrap_or(initial_stats);

    let codex_total = total_quest_count(kind);
    let codex_done = completed_in_game(kind, &user_stats.completed_quest_ids);

    let (codex_heading, codex_sub) = match kind {
        GameKind::Rust => (
            translation.codex_title.to_string(),
            translation.codex_subtitle.to_string(),
        ),
        GameKind::Python => (
            python::CODEX_TITLE.get(&lang).to_string(),
            python::CODEX_SUBTITLE.get(&lang).to_string(),
        ),
        GameKind::Node => (
            node::CODEX_TITLE.get(&lang).to_string(),
            node::CODEX_SUBTITLE.get(&lang).to_string(),
        ),
        GameKind::Golang => (
            golang::CODEX_TITLE.get(&lang).to_string(),
            golang::CODEX_SUBTITLE.get(&lang).to_string(),
        ),
    };

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("game", kind.meta());
        ctx.insert("chapters", &build_chapter_cards(kind, &lang, &user_stats.completed_quest_ids));
        ctx.insert("codex_total", &codex_total);
        ctx.insert("codex_percent", &games::percent_of(codex_done, codex_total));
        ctx.insert("codex_done", &codex_done);
        ctx.insert("codex_heading", &codex_heading);
        ctx.insert("codex_sub", &codex_sub);
        ctx.insert("active_page", "codex");
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("codex.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (codex.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The codex could not be rendered. Please try again in a moment.",
                &kind.codex_path(),
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

async fn render_game_article(
    state: AppState,
    headers: HeaderMap,
    chapter_param: String,
    params: HomeQuery,
    kind: GameKind,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let chapter = match find_chapter_in(kind, &chapter_param) {
        Some(ch) => ch,
        None => return Redirect::to(&with_lang(&kind.codex_path(), &lang)).into_response(),
    };

    let existing_sid = extract_session_id(&headers);
    let (session_id, user_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the article", &e);
            tracing::error!("Database session error in codex article: {e}");
            let shown_path = format!("{}/{chapter_param}/article", kind.codex_path());
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, &shown_path,
            );
        }
    };

    // Award Codex Scholar achievement upon exploring the Codex — including
    // a direct visit to the article that skipped the index page.
    let _ = db::sync_and_award_achievements(&state.db, &session_id, true).await;
    let user_stats = db::get_user_stats(&state.db, &session_id).await.unwrap_or(user_stats);

    // Each game has its own article registry with its own Article type, so
    // the projection to (title, paragraphs) happens inside each branch.
    let (article_title, paragraphs, article_lang) = match kind {
        GameKind::Rust => match crate::articles::find_article(chapter.id(), &lang) {
            Some(a) => (
                a.title.to_string(),
                a.paragraphs.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                a.lang,
            ),
            None => (chapter.title(&lang).to_string(), Vec::new(), "en"),
        },
        GameKind::Python => match python::articles::find_article(chapter.id(), &lang) {
            Some(a) => (
                a.title.to_string(),
                a.paragraphs.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                a.lang,
            ),
            None => (chapter.title(&lang).to_string(), Vec::new(), "en"),
        },
        GameKind::Node => match node::articles::find_article(chapter.id(), &lang) {
            Some(a) => (
                a.title.to_string(),
                a.paragraphs.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                a.lang,
            ),
            None => (chapter.title(&lang).to_string(), Vec::new(), "en"),
        },
        GameKind::Golang => match golang::articles::find_article(chapter.id(), &lang) {
            Some(a) => (
                a.title.to_string(),
                a.paragraphs.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                a.lang,
            ),
            None => (chapter.title(&lang).to_string(), Vec::new(), "en"),
        },
    };
    let has_art = !paragraphs.is_empty();

    // The codex is per-game: the Rust "Rune Codex" must not leak into the
    // Python article's title or footer.
    let codex_heading = match kind {
        GameKind::Rust => translation.codex_title.to_string(),
        GameKind::Python => python::CODEX_TITLE.get(&lang).to_string(),
        GameKind::Node => node::CODEX_TITLE.get(&lang).to_string(),
        GameKind::Golang => golang::CODEX_TITLE.get(&lang).to_string(),
    };

    let (prev_chapter, next_chapter) = chapter_nav(kind, chapter, &lang);

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("game", kind.meta());
        ctx.insert("active_page", "codex");
        ctx.insert("chapter_id", chapter.id());
        ctx.insert("chapter_icon", chapter.icon());
        ctx.insert("chapter_title", chapter.title(&lang));
        ctx.insert("article_title", &article_title);
        ctx.insert("paragraphs", &paragraphs);
        ctx.insert("has_article", &has_art);
        ctx.insert("article_lang", &article_lang);
        ctx.insert("codex_heading", &codex_heading);
        ctx.insert("prev_chapter", &prev_chapter);
        ctx.insert("next_chapter", &next_chapter);
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("codex_article.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (codex_article.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The article could not be rendered. Please try again in a moment.",
                &format!("{}/{chapter_param}/article", kind.codex_path()),
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

// --- Thin per-game handlers (explicit routes: no dynamic-segment ambiguity) ---

pub async fn rust_adventures_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_adventures(state, headers, params, GameKind::Rust).await
}

pub async fn python_adventures_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_adventures(state, headers, params, GameKind::Python).await
}

pub async fn rust_chapter_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_chapter(state, headers, chapter, params, GameKind::Rust).await
}

pub async fn python_chapter_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_chapter(state, headers, chapter, params, GameKind::Python).await
}

pub async fn rust_quest_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_quest(state, headers, quest_id, params, GameKind::Rust).await
}

pub async fn python_quest_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_quest(state, headers, quest_id, params, GameKind::Python).await
}

pub async fn rust_codex_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_codex(state, headers, params, GameKind::Rust).await
}

pub async fn python_codex_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_codex(state, headers, params, GameKind::Python).await
}

pub async fn rust_article_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_article(state, headers, chapter, params, GameKind::Rust).await
}

pub async fn python_article_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_article(state, headers, chapter, params, GameKind::Python).await
}

pub async fn node_adventures_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_adventures(state, headers, params, GameKind::Node).await
}

pub async fn node_chapter_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_chapter(state, headers, chapter, params, GameKind::Node).await
}

pub async fn node_quest_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_quest(state, headers, quest_id, params, GameKind::Node).await
}

pub async fn node_codex_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_codex(state, headers, params, GameKind::Node).await
}

pub async fn node_article_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_article(state, headers, chapter, params, GameKind::Node).await
}

pub async fn golang_adventures_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_adventures(state, headers, params, GameKind::Golang).await
}

pub async fn golang_chapter_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_chapter(state, headers, chapter, params, GameKind::Golang).await
}

pub async fn golang_quest_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_quest(state, headers, quest_id, params, GameKind::Golang).await
}

pub async fn golang_codex_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_codex(state, headers, params, GameKind::Golang).await
}

pub async fn golang_article_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    render_game_article(state, headers, chapter, params, GameKind::Golang).await
}

// ---------------------------------------------------------------------------
// Legacy URLs (pre-v0.1.0 single-game layout) — permanent redirects
// ---------------------------------------------------------------------------

/// `/adventures/{chapter}` → `/rust/adventures/{chapter}`
pub async fn legacy_chapter_redirect(
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    Redirect::permanent(&format!("/rust/adventures/{chapter}?lang={lang}")).into_response()
}

/// `/codex/{chapter}/article` → `/rust/codex/{chapter}/article`
pub async fn legacy_article_redirect(
    Path(chapter): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    Redirect::permanent(&format!("/rust/codex/{chapter}/article?lang={lang}")).into_response()
}

/// `/quest/{id}` → `/{game}/quests/{id}` (game inferred from the id prefix).
pub async fn legacy_quest_redirect(
    Path(quest_id): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    let kind = if quest_id.starts_with("py-") {
        GameKind::Python
    } else if quest_id.starts_with("node-") {
        GameKind::Node
    } else if quest_id.starts_with("go-") {
        GameKind::Golang
    } else {
        GameKind::Rust
    };
    Redirect::permanent(&quest_url(kind, &quest_id, &lang)).into_response()
}

/// User convenience shortcut: `/rust-:slug` → `/rust/quests/rust-:slug`
pub async fn quest_shortcut_handler(
    Path(slug): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    Redirect::to(&format!("/rust/quests/rust-{slug}?lang={lang}")).into_response()
}

/// User convenience shortcut: `/py-:slug` → `/python/quests/py-:slug`
pub async fn python_quest_shortcut_handler(
    Path(slug): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    Redirect::to(&format!("/python/quests/py-{slug}?lang={lang}")).into_response()
}

/// User convenience shortcut: `/node-:slug` → `/node/quests/node-:slug`
pub async fn node_quest_shortcut_handler(
    Path(slug): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    Redirect::to(&format!("/node/quests/node-{slug}?lang={lang}")).into_response()
}

/// User convenience shortcut: `/go-:slug` → `/golang/quests/go-:slug`
pub async fn go_quest_shortcut_handler(
    Path(slug): Path<String>,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    Redirect::to(&format!("/golang/quests/go-{slug}?lang={lang}")).into_response()
}

// ---------------------------------------------------------------------------
// Quest validation API (shared by every game)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct ValidateQuestRequest {
    pub quest_id: String,
    /// Legacy single-slot payload. Kept for API compatibility.
    pub token: Option<String>,
    /// Multi-slot payload: one token per slot, in slot order. Takes
    /// priority over `token` when present.
    pub tokens: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct UnlockedAchievementDto {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub xp_bonus: i64,
}

#[derive(Debug, Serialize)]
pub struct ValidateQuestResponse {
    pub correct: bool,
    pub message: String,
    pub mascot_response: String,
    pub xp_awarded: i64,
    pub total_xp: i64,
    pub already_completed: bool,
    pub next_quest_id: Option<String>,
    /// Fully-built, game-correct URL of the next quest (server-side truth).
    /// The client must prefer this over any string it could compose itself.
    pub next_quest_url: Option<String>,
    pub newly_unlocked_achievements: Vec<UnlockedAchievementDto>,
}

/// Emoji used by the mascot in validation messages.
fn mascot_face(kind: GameKind) -> &'static str {
    match kind {
        GameKind::Rust => "🦀",
        GameKind::Python => "🐍",
        GameKind::Node => "🟩",
        GameKind::Golang => "🐹",
    }
}

pub async fn validate_quest_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
    Json(payload): Json<ValidateQuestRequest>,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, current_stats) = db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await.unwrap_or_else(|e| {
        tracing::error!("DB error in validate_quest: {e}");
        ("guest".to_string(), db::UserStats::default())
    });

    let quest = match find_any_quest(&payload.quest_id) {
        Some(q) => q,
        None => return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "correct": false, "message": "Quest not found" })),
        ).into_response(),
    };

    let kind = quest.kind();
    let face = mascot_face(kind);

    // Strict access control: prevent cheating by validating locked quests
    let is_unlocked = current_stats.completed_quest_ids.iter().any(|q| q == &quest.id())
        || prev_quest_id(kind, quest.number())
            .map(|prev| current_stats.completed_quest_ids.iter().any(|q| q == prev))
            .unwrap_or(true); // no previous quest => unlocked

    if !is_unlocked {
        let (msg, mascot_msg) = match (kind, lang.as_str()) {
            (GameKind::Rust, "en") => (
                "This quest is locked. Complete the preceding quest first!",
                "🦀: «You cannot skip the steps of knowledge! Finish the previous quest.»",
            ),
            (GameKind::Rust, "ko") => (
                "이 퀘스트는 잠겨 있습니다. 이전 퀘스트를 먼저 완료하세요!",
                "🦀: «지식의 계단을 건너뛸 수 없어요! 이전 퀘스트를 먼저 통과하세요.»",
            ),
            (GameKind::Rust, "zh") => (
                "这个任务尚未解锁。请先完成前一个任务！",
                "🦀：「不能跳过知识的台阶！先通过前一个任务。」",
            ),
            (GameKind::Rust, "vi") => (
                "Nhiệm vụ này đang khoá. Hãy hoàn thành nhiệm vụ trước đó!",
                "🦀: «Không thể bỏ qua bậc thang tri thức! Hãy hoàn thành nhiệm vụ trước.»",
            ),
            (GameKind::Rust, "ja") => (
                "このクエストはロックされています。前のクエストを先にクリアしてください！",
                "🦀：「知識の階段を飛ばすことはできません！前のクエストを先にクリアしよう。」",
            ),
            (GameKind::Rust, _) => (
                "Этот квест заблокирован. Сначала завершите предыдущее задание!",
                "🦀: «Нельзя перепрыгивать через ступени познания! Пройди предыдущий квест.»",
            ),
            (GameKind::Python, "en") => (
                "This quest is locked. Complete the preceding quest first!",
                "🐍: «One stone at a time — finish the previous quest first.»",
            ),
            (GameKind::Python, "ko") => (
                "이 퀘스트는 잠겨 있습니다. 이전 퀘스트를 먼저 완료하세요!",
                "🐍: «한 걸음씩! 이전 퀘스트를 먼저 끝내요.»",
            ),
            (GameKind::Python, "zh") => (
                "这个任务尚未解锁。请先完成前一个任务！",
                "🐍：「一次一颗石子——先完成前一个任务。」",
            ),
            (GameKind::Python, "vi") => (
                "Nhiệm vụ này đang khoá. Hãy hoàn thành nhiệm vụ trước!",
                "🐍: «Mỗi lần một viên đá — hãy hoàn thành nhiệm vụ trước.»",
            ),
            (GameKind::Python, "ja") => (
                "このクエストはロックされています。前のクエストを先にクリアしてください！",
                "🐍：「一石ずつ — 前のクエストを先に終わらせよう。」",
            ),
            (GameKind::Python, _) => (
                "Этот квест заблокирован. Сначала завершите предыдущее задание!",
                "🐍: «По одному камню за раз — сначала предыдущий квест.»",
            ),
            (GameKind::Node, "en") => (
                "This quest is locked. Complete the preceding quest first!",
                "🟩: «The runtime is patient — finish the previous quest first.»",
            ),
            (GameKind::Node, "ko") => (
                "이 퀘스트는 잠겨 있습니다. 이전 퀘스트를 먼저 완료하세요!",
                "🟩: «런타임은 기다립니다. 이전 퀘스트를 먼저 끝내요.»",
            ),
            (GameKind::Node, "zh") => (
                "这个任务尚未解锁。请先完成前一个任务！",
                "🟩：「运行时很有耐心——先完成前一个任务。」",
            ),
            (GameKind::Node, "vi") => (
                "Nhiệm vụ này đang khoá. Hãy hoàn thành nhiệm vụ trước!",
                "🟩: «Runtime rất kiên nhẫn — hãy hoàn thành nhiệm vụ trước.»",
            ),
            (GameKind::Node, "ja") => (
                "このクエストはロックされています。前のクエストを先にクリアしてください！",
                "🟩：「ランタイムは待ってくれる — 前のクエストを先に終わらせよう。」",
            ),
            (GameKind::Node, _) => (
                "Этот квест заблокирован. Сначала завершите предыдущее задание!",
                "🟩: «Рантайм терпелив — сначала предыдущий квест.»",
            ),
            (GameKind::Golang, "en") => (
                "This quest is locked. Complete the preceding quest first!",
                "🐹: «One package at a time — finish the previous quest first.»",
            ),
            (GameKind::Golang, "ko") => (
                "이 퀘스트는 잠겨 있습니다. 이전 퀘스트를 먼저 완료하세요!",
                "🐹: «한 패키지씩! 이전 퀘스트를 먼저 끝내요.»",
            ),
            (GameKind::Golang, "zh") => (
                "这个任务尚未解锁。请先完成前一个任务！",
                "🐹：「一次一个包——先完成前一个任务。」",
            ),
            (GameKind::Golang, "vi") => (
                "Nhiệm vụ này đang khoá. Hãy hoàn thành nhiệm vụ trước!",
                "🐹: «Mỗi lần một package — hãy hoàn thành nhiệm vụ trước.»",
            ),
            (GameKind::Golang, "ja") => (
                "このクエストはロックされています。前のクエストを先にクリアしてください！",
                "🐹：「一パッケージずつ — 前のクエストを先に終わらせよう。」",
            ),
            (GameKind::Golang, _) => (
                "Этот квест заблокирован. Сначала завершите предыдущее задание!",
                "🐹: «По одному пакету за раз — сначала предыдущий квест.»",
            ),
        };

        return (
            StatusCode::FORBIDDEN,
            Json(ValidateQuestResponse {
                correct: false,
                message: msg.to_string(),
                mascot_response: mascot_msg.to_string(),
                xp_awarded: 0,
                total_xp: current_stats.xp,
                already_completed: false,
                next_quest_id: None,
                next_quest_url: None,
                newly_unlocked_achievements: Vec::new(),
            }),
        ).into_response();
    }

    // The multi-slot client posts `tokens` (one per slot); the legacy
    // single-slot client still posts `token`. Both funnel into one
    // trimmed list that validate_tokens understands.
    let tokens_owned: Vec<String> = payload.tokens
        .clone()
        .or_else(|| payload.token.clone().map(|t| vec![t]))
        .unwrap_or_default();
    let tokens: Vec<&str> = tokens_owned.iter().map(|t| t.trim()).collect();
    // The slot holds a token, not a paragraph. Capping what we echo back keeps
    // an oversized payload from being reflected verbatim into the error text.
    let shown_tokens: String = tokens.join(", ").chars().take(64).collect();
    let is_correct = quest.validate_tokens(&tokens);

    let json_body = if is_correct {
        let (already_completed, total_xp) = db::record_quest_completion(
            &state.db, &session_id, quest.id(), quest.xp_reward(),
        ).await.unwrap_or_else(|e| {
            tracing::error!("Failed to record quest completion: {e}");
            (false, current_stats.xp + quest.xp_reward())
        });

        // Sync and check for newly unlocked achievements
        let newly_unlocked = db::sync_and_award_achievements(&state.db, &session_id, false)
            .await
            .unwrap_or_default();

        let newly_dto: Vec<UnlockedAchievementDto> = newly_unlocked
            .into_iter()
            .map(|a| UnlockedAchievementDto {
                id: a.id.to_string(),
                title: a.get_title(translation).to_string(),
                icon: a.icon.to_string(),
                xp_bonus: a.xp_bonus,
            })
            .collect();

        // These achievements are shown inline by the quest runner response,
        // so mark them notified right away — the global polling endpoint will
        // not present them a second time.
        if !newly_dto.is_empty() {
            let ids: Vec<&str> = newly_dto.iter().map(|a| a.id.as_str()).collect();
            if let Err(e) = db::mark_achievements_notified(&state.db, &session_id, &ids).await {
                tracing::error!("mark_achievements_notified error: {e}");
            }
        }

        let final_total_xp = if !newly_dto.is_empty() {
            db::get_user_stats(&state.db, &session_id)
                .await
                .map(|s| s.xp)
                .unwrap_or(total_xp)
        } else {
            total_xp
        };

        let msg = match (kind, lang.as_str(), already_completed) {
            (_, "en", true) => format!(
                "Correct rune! (Quest already solved previously, total XP: {})", final_total_xp
            ),
            (_, "ko", true) => format!(
                "정답입니다! (이미 완료된 퀘스트입니다, 총 경험치: {})", final_total_xp
            ),
            (_, "zh", true) => format!(
                "符文正确！（此任务此前已完成，总经验：{}）", final_total_xp
            ),
            (_, "vi", true) => format!(
                "Rune chính xác! (Nhiệm vụ đã hoàn thành trước đó, tổng XP: {})", final_total_xp
            ),
            (_, "ja", true) => format!(
                "正解のルーンです！（このクエストはクリア済み、合計 XP: {}）", final_total_xp
            ),
            (_, _, true) => format!(
                "Руна верна! (Задание уже было пройдено ранее, всего XP: {})", final_total_xp
            ),
            (GameKind::Rust, "en", false) => format!(
                "Compiled successfully! +{} XP earned for your journey.", quest.xp_reward()
            ),
            (GameKind::Rust, "ko", false) => format!(
                "성공적으로 컴파일되었습니다! +{} XP를 획득했습니다.", quest.xp_reward()
            ),
            (GameKind::Rust, "zh", false) => format!(
                "编译成功！本段旅程获得 +{} 经验。", quest.xp_reward()
            ),
            (GameKind::Rust, "vi", false) => format!(
                "Biên dịch thành công! +{} XP cho hành trình của bạn.", quest.xp_reward()
            ),
            (GameKind::Rust, "ja", false) => format!(
                "コンパイル成功！旅の途中で +{} XP を獲得しました。", quest.xp_reward()
            ),
            (GameKind::Rust, _, false) => format!(
                "Успешно скомпилировано! +{} XP добавлено в твою копилку.", quest.xp_reward()
            ),
            (GameKind::Python, "en", false) => format!(
                "Interpreted successfully! +{} XP earned for your journey.", quest.xp_reward()
            ),
            (GameKind::Python, "ko", false) => format!(
                "성공적으로 해석되었습니다! +{} XP를 획득했습니다.", quest.xp_reward()
            ),
            (GameKind::Python, "zh", false) => format!(
                "解释成功！本段旅程获得 +{} 经验。", quest.xp_reward()
            ),
            (GameKind::Python, "vi", false) => format!(
                "Thông dịch thành công! +{} XP cho hành trình của bạn.", quest.xp_reward()
            ),
            (GameKind::Python, "ja", false) => format!(
                "解釈に成功しました！旅の途中で +{} XP を獲得しました。", quest.xp_reward()
            ),
            (GameKind::Python, _, false) => format!(
                "Успешно интерпретировано! +{} XP добавлено в твою копилку.", quest.xp_reward()
            ),
            (GameKind::Node, "en", false) => format!(
                "Executed successfully! +{} XP earned for your journey.", quest.xp_reward()
            ),
            (GameKind::Node, "ko", false) => format!(
                "성공적으로 실행되었습니다! +{} XP를 획득했습니다.", quest.xp_reward()
            ),
            (GameKind::Node, "zh", false) => format!(
                "执行成功！本段旅程获得 +{} 经验。", quest.xp_reward()
            ),
            (GameKind::Node, "vi", false) => format!(
                "Thực thi thành công! +{} XP cho hành trình của bạn.", quest.xp_reward()
            ),
            (GameKind::Node, "ja", false) => format!(
                "実行に成功しました！旅の途中で +{} XP を獲得しました。", quest.xp_reward()
            ),
            (GameKind::Node, _, false) => format!(
                "Успешно выполнено! +{} XP добавлено в твою копилку.", quest.xp_reward()
            ),
            (GameKind::Golang, "en", false) => format!(
                "Build succeeded! +{} XP earned for your journey.", quest.xp_reward()
            ),
            (GameKind::Golang, "ko", false) => format!(
                "빌드 성공! +{} XP를 획득했습니다.", quest.xp_reward()
            ),
            (GameKind::Golang, "zh", false) => format!(
                "构建成功！本段旅程获得 +{} 经验。", quest.xp_reward()
            ),
            (GameKind::Golang, "vi", false) => format!(
                "Build thành công! +{} XP cho hành trình của bạn.", quest.xp_reward()
            ),
            (GameKind::Golang, "ja", false) => format!(
                "ビルド成功！旅の途中で +{} XP を獲得しました。", quest.xp_reward()
            ),
            (GameKind::Golang, _, false) => format!(
                "Сборка прошла! +{} XP добавлено в твою копилку.", quest.xp_reward()
            ),
        };

        let next_id_value = next_quest_id(kind, quest.number());

        ValidateQuestResponse {
            correct: true,
            message: msg,
            mascot_response: quest.mascot_success(&lang).to_string(),
            xp_awarded: if already_completed { 0 } else { quest.xp_reward() },
            total_xp: final_total_xp,
            already_completed,
            next_quest_id: next_id_value.map(|s| s.to_string()),
            next_quest_url: next_id_value.map(|id| quest_url(kind, id, &lang)),
            newly_unlocked_achievements: newly_dto,
        }
    } else if tokens.iter().all(|t| t.is_empty()) {
        let (msg, mascot_msg) = match (kind, lang.as_str()) {
            (GameKind::Rust, "en") => (
                "Rune slot is empty. Please enter the missing Rust keyword or expression.",
                "🦀: «The slot is empty! Enter the keyword to satisfy the compiler.»",
            ),
            (GameKind::Rust, "ko") => (
                "룬 슬롯이 비어 있습니다. 알맞은 키워드를 입력해주세요.",
                "🦀: «빈칸을 채워주세요! 컴파일러가 기다리고 있어요.»",
            ),
            (GameKind::Rust, "zh") => (
                "符文槽是空的。请输入缺失的 Rust 关键字或表达式。",
                "🦀：「槽是空的！输入让编译器满意的关键字。」",
            ),
            (GameKind::Rust, "vi") => (
                "Ô rune trống. Hãy nhập từ khóa hoặc biểu thức Rust còn thiếu.",
                "🦀: «Ô trống! Hãy nhập từ khóa để thoả trình biên dịch.»",
            ),
            (GameKind::Rust, "ja") => (
                "ルーンの空欄が空です。Rust のキーワードか式を入力してください。",
                "🦀：「空欄だよ！コンパイラが満足するキーワードを入れてね。」",
            ),
            (GameKind::Rust, _) => (
                "Поле руны пусто. Введи недостающее ключевое слово или выражение Rust.",
                "🦀: «Слот пуст! Вспомни нужное ключевое слово компилятора.»",
            ),
            (GameKind::Python, "en") => (
                "Rune slot is empty. Please enter the missing Python keyword or expression.",
                "🐍: «The slot is empty! The interpreter is waiting.»",
            ),
            (GameKind::Python, "ko") => (
                "룬 슬롯이 비어 있습니다. 알맞은 Python 키워드를 입력해주세요.",
                "🐍: «빈칸을 채워주세요! 인터프리터가 기다리고 있어요.»",
            ),
            (GameKind::Python, "zh") => (
                "符文槽是空的。请输入缺失的 Python 关键字或表达式。",
                "🐍：「槽是空的！解释器在等。」",
            ),
            (GameKind::Python, "vi") => (
                "Ô rune trống. Hãy nhập từ khóa hoặc biểu thức Python còn thiếu.",
                "🐍: «Ô trống! Trình thông dịch đang chờ.»",
            ),
            (GameKind::Python, "ja") => (
                "ルーンの空欄が空です。Python のキーワードか式を入力してください。",
                "🐍：「空欄だよ！インタープリタが待っている。」",
            ),
            (GameKind::Python, _) => (
                "Поле руны пусто. Введи недостающее ключевое слово или выражение Python.",
                "🐍: «Слот пуст! Интерпретатор ждёт.»",
            ),
            (GameKind::Node, "en") => (
                "Slot is empty. Enter the missing JavaScript keyword or expression.",
                "🟩: «The terminal is waiting for input.»",
            ),
            (GameKind::Node, "ko") => (
                "슬롯이 비어 있습니다. 알맞은 JavaScript 키워드를 입력하세요.",
                "🟩: «터미널이 입력을 기다리고 있어요.»",
            ),
            (GameKind::Node, "zh") => (
                "符文槽是空的。请输入缺失的 JavaScript 关键字或表达式。",
                "🟩：「槽是空的！运行时在等。」",
            ),
            (GameKind::Node, "vi") => (
                "Ô rune trống. Hãy nhập từ khóa hoặc biểu thức JavaScript còn thiếu.",
                "🟩: «Ô trống! Runtime đang chờ.»",
            ),
            (GameKind::Node, "ja") => (
                "空欄が空です。JavaScript のキーワードか式を入力してください。",
                "🟩：「ターミナルが入力を待っている。」",
            ),
            (GameKind::Node, _) => (
                "Слот пуст. Введи недостающее ключевое слово или выражение JavaScript.",
                "🟩: «Терминал ждёт ввода.»",
            ),
            (GameKind::Golang, "en") => (
                "Slot is empty. Enter the missing Go keyword or expression.",
                "🐹: «go build is waiting for the missing token.»",
            ),
            (GameKind::Golang, "ko") => (
                "슬롯이 비어 있습니다. 알맞은 Go 키워드를 입력하세요.",
                "🐹: «go build가 빈칸을 기다립니다.»",
            ),
            (GameKind::Golang, "zh") => (
                "符文槽是空的。请输入缺失的 Go 关键字或表达式。",
                "🐹：「槽是空的！编译器在等。」",
            ),
            (GameKind::Golang, "vi") => (
                "Ô rune trống. Hãy nhập từ khóa hoặc biểu thức Go còn thiếu.",
                "🐹: «Ô trống! Trình biên dịch đang chờ.»",
            ),
            (GameKind::Golang, "ja") => (
                "空欄が空です。Go のキーワードか式を入力してください。",
                "🐹：「go build が空欄を待っている。」",
            ),
            (GameKind::Golang, _) => (
                "Слот пуст. Введи недостающее ключевое слово или выражение Go.",
                "🐹: «go build ждёт недостающий токен.»",
            ),
        };

        ValidateQuestResponse {
            correct: false,
            message: msg.to_string(),
            mascot_response: mascot_msg.to_string(),
            xp_awarded: 0,
            total_xp: current_stats.xp,
            already_completed: false,
            next_quest_id: None,
            next_quest_url: None,
            newly_unlocked_achievements: Vec::new(),
        }
    } else {
        let (msg, mascot_msg) = match (kind, lang.as_str()) {
            (GameKind::Rust, "en") => (
                format!("Compiler error: '{}' does not satisfy the compiler checks.", shown_tokens),
                format!("🦀: «Compiler diagnostic failed on '{}'! Check the hint scroll below.»", shown_tokens),
            ),
            (GameKind::Rust, "ko") => (
                format!("컴파일 에러: '{}' 키워드가 컴파일 조건을 만족하지 않습니다.", shown_tokens),
                format!("🦀: «'{}'에서 컴파일 오류가 발생했어요! 아래 힌트를 확인해보세요.»", shown_tokens),
            ),
            (GameKind::Rust, "zh") => (
                format!("编译器错误：'{}' 无法通过编译检查。", shown_tokens),
                format!("🦀：「'{}' 编译诊断失败！看看下面的提示卷轴。」", shown_tokens),
            ),
            (GameKind::Rust, "vi") => (
                format!("Lỗi biên dịch: '{}' không thoả các kiểm tra của trình biên dịch.", shown_tokens),
                format!("🦀: «Chẩn đoán biên dịch thất bại ở '{}'! Xem cuộn gợi ý bên dưới.»", shown_tokens),
            ),
            (GameKind::Rust, "ja") => (
                format!("コンパイラエラー：'{}' はコンパイラの検査を通りません。", shown_tokens),
                format!("🦀：「'{}' でコンパイル診断に失敗！下のヒント巻物を見てね。」", shown_tokens),
            ),
            (GameKind::Rust, _) => (
                format!("Ошибка компилятора: руна '{}' не удовлетворяет правилам языка.", shown_tokens),
                format!("🦀: «Компилятор ругается на '{}'! Загляни в подсказку внизу.»", shown_tokens),
            ),
            (GameKind::Python, "en") => (
                format!("Traceback: '{}' is not what the interpreter expects.", shown_tokens),
                format!("{}: «NameError on '{}'! Check the hint scroll below.»", face, shown_tokens),
            ),
            (GameKind::Python, "ko") => (
                format!("Traceback: '{}' 은(는) 인터프리터가 기대한 값이 아닙니다.", shown_tokens),
                format!("{}: «'{}'에서 NameError! 아래 힌트를 확인해보세요.»", face, shown_tokens),
            ),
            (GameKind::Python, "zh") => (
                format!("Traceback：'{}' 不是解释器期待的值。", shown_tokens),
                format!("{}: «'{}' 触发 NameError！看看下面的提示卷轴。»", face, shown_tokens),
            ),
            (GameKind::Python, "vi") => (
                format!("Traceback: '{}' không phải thứ trình thông dịch mong đợi.", shown_tokens),
                format!("{}: «NameError ở '{}'! Xem cuộn gợi ý bên dưới.»", face, shown_tokens),
            ),
            (GameKind::Python, "ja") => (
                format!("Traceback：'{}' はインタープリタが期待する値ではありません。", shown_tokens),
                format!("{}: «'{}' で NameError！下のヒントを見てね。»", face, shown_tokens),
            ),
            (GameKind::Python, _) => (
                format!("Traceback: '{}' — не то, что ждёт интерпретатор.", shown_tokens),
                format!("{}: «NameError на '{}'! Загляни в подсказку внизу.»", face, shown_tokens),
            ),
            (GameKind::Node, "en") => (
                format!("ReferenceError: '{}' is not defined in this runtime.", shown_tokens),
                format!("{}: «'{}' threw at runtime! Check the hint below.»", face, shown_tokens),
            ),
            (GameKind::Node, "ko") => (
                format!("ReferenceError: '{}' 은(는) 이 런타임에 정의되지 않았습니다.", shown_tokens),
                format!("{}: «'{}'에서 런타임 오류! 아래 힌트를 확인하세요.»", face, shown_tokens),
            ),
            (GameKind::Node, "zh") => (
                format!("ReferenceError：'{}' 在这个运行时中未定义。", shown_tokens),
                format!("{}: «'{}' 在运行时抛出错误！看看下面的提示卷轴。»", face, shown_tokens),
            ),
            (GameKind::Node, "vi") => (
                format!("ReferenceError: '{}' không được định nghĩa trong runtime này.", shown_tokens),
                format!("{}: «'{}' ném lỗi lúc chạy! Xem cuộn gợi ý bên dưới.»", face, shown_tokens),
            ),
            (GameKind::Node, "ja") => (
                format!("ReferenceError：'{}' はこのランタイムで定義されていません。", shown_tokens),
                format!("{}: «'{}' で実行時エラー！下のヒントを見てね。»", face, shown_tokens),
            ),
            (GameKind::Node, _) => (
                format!("ReferenceError: '{}' не определён в этом рантайме.", shown_tokens),
                format!("{}: «'{}' упал во время выполнения! Загляни в подсказку внизу.»", face, shown_tokens),
            ),
            (GameKind::Golang, "en") => (
                format!("compile error: '{}' is not what the compiler expects.", shown_tokens),
                format!("{}: «go build rejects '{}'! Check the hint below.»", face, shown_tokens),
            ),
            (GameKind::Golang, "ko") => (
                format!("compile error: '{}' 은(는) 컴파일러가 기대한 값이 아닙니다.", shown_tokens),
                format!("{}: «go build가 '{}'을(를) 거부합니다! 아래 힌트를 확인하세요.»", face, shown_tokens),
            ),
            (GameKind::Golang, "zh") => (
                format!("编译错误：'{}' 不是编译器期待的值。", shown_tokens),
                format!("{}: «go build 拒绝 '{}'！看看下面的提示卷轴。»", face, shown_tokens),
            ),
            (GameKind::Golang, "vi") => (
                format!("Lỗi biên dịch: '{}' không phải thứ trình biên dịch mong đợi.", shown_tokens),
                format!("{}: «go build từ chối '{}'! Xem cuộn gợi ý bên dưới.»", face, shown_tokens),
            ),
            (GameKind::Golang, "ja") => (
                format!("コンパイルエラー：'{}' はコンパイラが期待する値ではありません。", shown_tokens),
                format!("{}: «go build が '{}' を拒否！下のヒントを見てね。»", face, shown_tokens),
            ),
            (GameKind::Golang, _) => (
                format!("compile error: '{}' — не то, что ждёт компилятор.", shown_tokens),
                format!("{}: «go build отвергает '{}'! Загляни в подсказку внизу.»", face, shown_tokens),
            ),
        };

        ValidateQuestResponse {
            correct: false,
            message: msg,
            mascot_response: mascot_msg,
            xp_awarded: 0,
            total_xp: current_stats.xp,
            already_completed: false,
            next_quest_id: None,
            next_quest_url: None,
            newly_unlocked_achievements: Vec::new(),
        }
    };

    let mut resp = Json(json_body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

// ---------------------------------------------------------------------------
// Leaderboard, playground, health, achievements
// ---------------------------------------------------------------------------

/// Stage 7: Leaderboard & Achievements handler (`/leaderboard`)
pub async fn leaderboard_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, initial_stats) = match db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await {
        Ok(pair) => pair,
        Err(e) => {
            let msg = error_pages::db_error_message("loading the hall of fame", &e);
            tracing::error!("Database session error in leaderboard: {e}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked", &msg, "/leaderboard",
            );
        }
    };

    // Sync achievements before displaying
    let _ = db::sync_and_award_achievements(&state.db, &session_id, false).await;
    let user_stats = db::get_user_stats(&state.db, &session_id)
        .await
        .unwrap_or(initial_stats);

    let leaderboard_entries = db::get_leaderboard(&state.db, &session_id, translation)
        .await
        .unwrap_or_default();

    let unlocked_map = db::get_unlocked_achievements(&state.db, &session_id)
        .await
        .unwrap_or_default();

    let achievements_view: Vec<crate::achievements::AchievementView> = crate::achievements::ALL_ACHIEVEMENTS
        .iter()
        .map(|a| {
            let uat = unlocked_map.get(a.id).cloned();
            let is_unlocked = uat.is_some();
            crate::achievements::AchievementView {
                id: a.id.to_string(),
                icon: a.icon.to_string(),
                title: a.get_title(translation).to_string(),
                desc: a.get_desc(translation).to_string(),
                xp_bonus: a.xp_bonus,
                category: a.category.to_string(),
                is_unlocked,
                unlocked_at: uat,
            }
        })
        .collect();

    let ctx = {
        let mut ctx = tera::Context::new();
        ctx.insert("lang", &lang);
        ctx.insert("translation", &translation);
        ctx.insert("user_stats", &user_stats);
        ctx.insert("leaderboard_entries", &leaderboard_entries);
        ctx.insert("achievements", &achievements_view);
        ctx.insert("active_page", "leaderboard");
        // Every playable game contributes to the same purse, so the
        // denominator must be the sum over the whole registry.
        let total_quests: usize = games::PLAYABLE
            .iter()
            .map(|g| games::stats(g.slug).1)
            .sum();
        ctx.insert("quests_nbr", &total_quests);
        // leaderboard.tera also divides unlocked achievements by the total
        // ({{ user_stats.unlocked_achievements_count }} / {{ achievements_nbr }}).
        ctx.insert("achievements_nbr", &crate::achievements::ALL_ACHIEVEMENTS.len());
        ctx.insert("version", config::VERSION);
        ctx
    };

    let body = match state.tera.render("leaderboard.tera", &ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("Template render error (leaderboard.tera): {e:?}");
            return error_pages::render_error_response(
                &state, 500, "500.tera", "The compiler panicked",
                "The hall of fame could not be rendered. Please try again in a moment.",
                "/leaderboard",
            );
        }
    };

    let mut resp = Html(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

#[derive(Debug, Deserialize)]
pub struct QuickCheckRequest {
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct QuickCheckResponse {
    pub correct: bool,
    pub message: String,
    pub mascot_response: String,
    pub intro_continue: Option<String>,
    pub xp_awarded: i64,
    pub total_xp: i64,
    pub already_completed: bool,
}

pub async fn quick_check_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
    Json(payload): Json<QuickCheckRequest>,
) -> Response {
    let translation = i18n::get_translation(normalize_lang(params.lang.as_deref()));

    let existing_sid = extract_session_id(&headers);
    let (session_id, current_stats) = db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await.unwrap_or_else(|e| {
        tracing::error!("DB error in quick_check: {e}");
        ("guest".to_string(), db::UserStats::default())
    });

    // Same cap as the quest runner: this value is echoed back in the message.
    let token: String = payload.token.trim().to_lowercase().chars().take(32).collect();

    let json_body = match token.as_str() {
        "mut" => {
            // XP follows the catalog: quests 1..=5 cost a flat 25 now.
            let first_xp = quests::find_quest("rust-01-mutability")
                .map(|q| q.xp_reward)
                .unwrap_or(25);
            let (already_completed, total_xp) = db::record_quest_completion(
                &state.db, &session_id, "rust-01-mutability", first_xp,
            ).await.unwrap_or_else(|e| {
                tracing::error!("Failed to record quest completion: {e}");
                (false, current_stats.xp + first_xp)
            });

            // Achievements (first_spark etc.) may unlock right here on the index
            // page; the client-side popup will fetch them via the drain endpoint.
            // Their bonus XP must be reflected in `total_xp` immediately —
            // otherwise the header counter lags one reload behind (the old
            // +25 quest / +25 achievement split showed 25 instead of 50).
            let newly_unlocked = db::sync_and_award_achievements(&state.db, &session_id, false)
                .await
                .unwrap_or_default();
            let total_xp = if newly_unlocked.is_empty() {
                total_xp
            } else {
                db::get_user_stats(&state.db, &session_id)
                    .await
                    .map(|s| s.xp)
                    .unwrap_or(total_xp)
            };

            let (msg, mascot_msg, xp_awarded) = if already_completed {
                (translation.qc_already.to_string(), translation.qc_already_mascot.to_string(), 0)
            } else {
                (translation.qc_success.to_string(), translation.qc_success_mascot.to_string(), first_xp)
            };

            QuickCheckResponse {
                correct: true,
                message: msg,
                mascot_response: mascot_msg,
                intro_continue: Some(translation.intro_continue.to_owned()),
                xp_awarded,
                total_xp,
                already_completed,
            }
        },
        "" => QuickCheckResponse {
            correct: false,
            message: translation.qc_empty.to_string(),
            mascot_response: translation.qc_empty_mascot.to_string(),
            intro_continue: None,
            xp_awarded: 0,
            total_xp: current_stats.xp,
            already_completed: false,
        },
        _ => QuickCheckResponse {
            correct: false,
            message: translation.qc_wrong.replace("{token}", &token),
            mascot_response: translation.qc_wrong_mascot.to_string(),
            intro_continue: None,
            xp_awarded: 0,
            total_xp: current_stats.xp,
            already_completed: false,
        }
    };

    let mut resp = Json(json_body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

pub async fn health_handler() -> &'static str {
    "OK"
}

/// Global achievement popup pipeline (Stage: "achievement toast on any page").
///
/// Returns and silently marks as notified all achievements that were unlocked
/// for the current session/user but not yet shown to the client. The frontend
/// pollers this shortly after page load, periodically, and right after the
/// index-page playground succeeds.
pub async fn pending_achievements_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HomeQuery>,
) -> Response {
    let lang = lang_from(&params);
    let translation = i18n::get_translation(&lang);

    let existing_sid = extract_session_id(&headers);
    let (session_id, _) = db::get_or_create_session(
        &state.db, existing_sid.as_deref()
    ).await.unwrap_or_else(|e| {
        tracing::error!("DB error in pending achievements: {e}");
        (existing_sid.clone().unwrap_or_else(|| "fallback".to_string()), db::UserStats::default())
    });

    let newly_available = db::get_and_clear_pending_achievements(&state.db, &session_id)
        .await
        .unwrap_or_default();

    let payload: Vec<UnlockedAchievementDto> = newly_available
        .into_iter()
        .map(|a| UnlockedAchievementDto {
            id: a.id.to_string(),
            title: a.get_title(&translation).to_string(),
            icon: a.icon.to_string(),
            xp_bonus: a.xp_bonus,
        })
        .collect();

    let body = serde_json::json!({ "achievements": payload });

    let mut resp = Json(body).into_response();
    if existing_sid.as_deref() != Some(&session_id) {
        resp.headers_mut().insert(header::SET_COOKIE, make_session_cookie(&session_id));
    }
    resp
}

// ---------------------------------------------------------------------------
// Routing invariants — quest links must never leak into another game.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    fn all_quests(kind: GameKind) -> Vec<&'static dyn QuestLike> {
        match kind {
            GameKind::Rust => quests::QUESTS.iter().map(|q| q as &'static dyn QuestLike).collect(),
            GameKind::Python => python::quests::QUESTS
                .iter()
                .map(|q| q as &'static dyn QuestLike)
                .collect(),
            GameKind::Node => node::quests::QUESTS
                .iter()
                .map(|q| q as &'static dyn QuestLike)
                .collect(),
            GameKind::Golang => golang::quests::QUESTS
                .iter()
                .map(|q| q as &'static dyn QuestLike)
                .collect(),
        }
    }

    /// Every slot must render exactly one real input; repeated markers become
    /// read-only echoes. This is the regression guard for the Rust
    /// `#[derive({slot})]` wall and the Node repeated-slot wall.
    #[test]
    fn every_slot_renders_exactly_one_input() {
        for kind in [GameKind::Rust, GameKind::Python, GameKind::Node, GameKind::Golang] {
            let sep = kind.meta().comment_sep;
            for q in all_quests(kind) {
                let lines = build_render_lines(q, false, sep);
                let mut inputs = std::collections::HashSet::new();
                let mut echoes = Vec::new();
                for line in &lines {
                    for p in &line.pieces {
                        if p.slot_number > 0 {
                            assert!(
                                inputs.insert(p.slot_number),
                                "{}: duplicate input for slot {}",
                                q.id(), p.slot_number
                            );
                        }
                        if p.echo_slot > 0 {
                            echoes.push(p.echo_slot);
                        }
                        assert!(
                            !p.text.contains("{slot"),
                            "{}: literal marker left in {:?}",
                            q.id(), p.text
                        );
                    }
                }
                assert_eq!(
                    inputs.len(), q.answers().len(),
                    "{}: rendered inputs vs answers", q.id()
                );
                for i in 1..=q.answers().len() {
                    assert!(inputs.contains(&i), "{}: slot {} has no input", q.id(), i);
                }
                for e in echoes {
                    assert!(inputs.contains(&e), "{}: echo for slot {} without input", q.id(), e);
                }
            }
        }
    }

    #[test]
    fn rust_attributes_are_code_not_comments() {
        let q = quests::find_quest("rust-54-clone-trait").expect("quest exists");
        let lines = build_render_lines(q, false, games::RUST.comment_sep);
        let inputs = lines
            .iter()
            .flat_map(|l| l.pieces.iter())
            .filter(|p| p.slot_number == 1)
            .count();
        assert_eq!(inputs, 1, "rust-54 must render its #[derive({{slot}})] input");
        assert!(!lines.iter().any(|l| l.comment.as_deref() == Some("#[derive({slot})]")));
    }

    #[test]
    fn repeated_slots_become_echoes() {
        let q = node::quests::find_quest("node-05-typeof").expect("quest exists");
        let lines = build_render_lines(q, false, games::NODE.comment_sep);
        let inputs = lines
            .iter()
            .flat_map(|l| l.pieces.iter())
            .filter(|p| p.slot_number > 0)
            .count();
        let echoes = lines
            .iter()
            .flat_map(|l| l.pieces.iter())
            .filter(|p| p.echo_slot > 0)
            .count();
        assert_eq!(inputs, 1, "node-05 must render exactly one input");
        assert_eq!(echoes, 1, "node-05 must mirror the repeated marker once");
    }

    #[test]
    fn quest_urls_never_cross_games() {
        let kinds = [GameKind::Rust, GameKind::Python, GameKind::Node, GameKind::Golang];

        for lang in ["en", "ru", "ko", "zh", "vi"] {
            for kind in kinds {
                let prefix = format!("{}/quests/", kind.base());
                for q in all_quests(kind) {
                    let url = quest_url(kind, q.id(), lang);
                    assert!(url.starts_with(&prefix), "{} -> {}", q.id(), url);
                    assert!(url.ends_with(&format!("?lang={lang}")), "{}", url);

                    if let Some(next) = next_quest_id(kind, q.number()) {
                        let next_url = quest_url(kind, next, lang);
                        assert!(
                            next_url.starts_with(&prefix),
                            "{} -> next {} escaped its subtree: {}",
                            q.id(), next, next_url
                        );
                        let found = find_any_quest(next).expect("next quest must exist");
                        assert_eq!(
                            found.kind(), kind,
                            "{} -> next {} belongs to another game", q.id(), next
                        );
                    }
                }
            }
        }
    }

    /// Chinese must be a real translation, not an English fallback.
    ///
    /// Prose fields (title / lore / hint, chapter title / desc / greeting)
    /// must contain at least one CJK character. The `concept` badge is a code
    /// token (`fmt.Println`, `for ... else`, `sync.WaitGroup`) and therefore
    /// stays English by design — same rule as quest snippets — so it is only
    /// checked for being non-empty.
    #[test]
    fn chinese_quest_text_is_really_translated() {
        fn has_cjk(s: &str) -> bool {
            s.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
        }

        let kinds = [GameKind::Rust, GameKind::Python, GameKind::Node, GameKind::Golang];
        for kind in kinds {
            for q in all_quests(kind) {
                for (field, value) in [
                    ("title", q.title("zh")),
                    ("lore", q.lore("zh")),
                    ("hint", q.hint("zh")),
                ] {
                    assert!(
                        has_cjk(value),
                        "{} {} has no Chinese text: {:?}",
                        q.id(), field, value
                    );
                }
                assert!(
                    !q.concept("zh").is_empty(),
                    "{} has an empty concept badge", q.id()
                );
            }
            for n in 1..=chapter_count(kind) {
                let ch = chapter_by_number(kind, n as u8).expect("chapter must exist");
                for (field, value) in [
                    ("title", ch.title("zh")),
                    ("desc", ch.desc("zh")),
                    ("mascot_initial", ch.mascot_initial("zh")),
                    ("mascot_success", ch.mascot_success("zh")),
                ] {
                    assert!(
                        has_cjk(value),
                        "{}/{} {} has no Chinese text: {:?}",
                        kind.base(), ch.id(), field, value
                    );
                }
            }
        }
    }

    /// Vietnamese must be a real translation too: the same CJK-style guard,
    /// but keyed on Latin letters with Vietnamese diacritics OR on the fact
    /// that the text differs from the English original.
    #[test]
    fn vietnamese_quest_text_is_really_translated() {
        /// Vietnamese uses Latin script, so "translated" cannot be detected by
        /// an alphabet range. Every Vietnamese sentence here carries at least
        /// one diacritic (ă â đ ê ô ơ ư or an accented vowel), all of which are
        /// non-ASCII — so a plain ASCII string means the English fallback leaked
        /// through.
        fn has_vi(s: &str) -> bool {
            s.chars().any(|c| (c as u32) > 0x7F)
        }

        let kinds = [GameKind::Rust, GameKind::Python, GameKind::Node, GameKind::Golang];
        for kind in kinds {
            for q in all_quests(kind) {
                for (field, value) in [
                    ("title", q.title("vi")),
                    ("lore", q.lore("vi")),
                    ("hint", q.hint("vi")),
                ] {
                    assert!(
                        has_vi(value),
                        "{} {} has no Vietnamese text: {:?}",
                        q.id(), field, value
                    );
                }
                assert!(
                    !q.concept("vi").is_empty(),
                    "{} has an empty concept badge", q.id()
                );
            }
            for n in 1..=chapter_count(kind) {
                let ch = chapter_by_number(kind, n as u8).expect("chapter must exist");
                for (field, value) in [
                    ("title", ch.title("vi")),
                    ("desc", ch.desc("vi")),
                    ("mascot_initial", ch.mascot_initial("vi")),
                    ("mascot_success", ch.mascot_success("vi")),
                ] {
                    assert!(
                        has_vi(value),
                        "{}/{} {} has no Vietnamese text: {:?}",
                        kind.base(), ch.id(), field, value
                    );
                }
            }
        }
    }

    /// Game identity strings (title / subtitle / mascot / codex) are `Loc`
    /// constants, not `Translation` fields — so they are not covered by the
    /// quest/chapter guards. A missing `zh` or `vi` there silently shows
    /// English on the Vietnamese chapter page, which is exactly what happened
    /// once. Assert every edition is present.
    #[test]
    fn game_identity_strings_are_fully_localized() {
        let locs: [(&str, &crate::loc::Loc); 15] = [
            ("python GAME_TITLE", &python::GAME_TITLE),
            ("python GAME_SUBTITLE", &python::GAME_SUBTITLE),
            ("python GAME_MASCOT", &python::GAME_MASCOT),
            ("python CODEX_TITLE", &python::CODEX_TITLE),
            ("python CODEX_SUBTITLE", &python::CODEX_SUBTITLE),
            ("node GAME_TITLE", &node::GAME_TITLE),
            ("node GAME_SUBTITLE", &node::GAME_SUBTITLE),
            ("node GAME_MASCOT", &node::GAME_MASCOT),
            ("node CODEX_TITLE", &node::CODEX_TITLE),
            ("node CODEX_SUBTITLE", &node::CODEX_SUBTITLE),
            ("golang GAME_TITLE", &golang::GAME_TITLE),
            ("golang GAME_SUBTITLE", &golang::GAME_SUBTITLE),
            ("golang GAME_MASCOT", &golang::GAME_MASCOT),
            ("golang CODEX_TITLE", &golang::CODEX_TITLE),
            ("golang CODEX_SUBTITLE", &golang::CODEX_SUBTITLE),
        ];
        for (name, loc) in locs {
            assert!(!loc.en.is_empty(), "{name} has no EN text");
            assert!(!loc.ru.is_empty(), "{name} has no RU text");
            assert!(!loc.ko.is_empty(), "{name} has no KO text");
            assert!(!loc.zh.is_empty(), "{name} has no ZH text");
            assert!(!loc.vi.is_empty(), "{name} has no VI text");
        }
    }

    #[test]
    fn hub_totals_match_the_registry() {
        // The catalog stats bar must sum every world exactly once.
        let quests: usize = games::PLAYABLE.iter().map(|g| games::stats(g.slug).1).sum();
        let chapters: usize = games::PLAYABLE.iter().map(|g| games::stats(g.slug).0).sum();
        let articles: usize = games::PLAYABLE.iter().map(|g| games::stats(g.slug).2).sum();

        assert_eq!(quests, 103 + 96 + 84 + 84, "quest total across four worlds");
        assert_eq!(chapters, 11 + 8 + 7 + 7, "chapter total across four worlds");
        assert_eq!(articles, 11 + 8 + 7 + 7, "one article per chapter");
        assert_eq!(games::PLAYABLE.len(), 4, "four playable worlds");
    }

    #[test]
    fn game_bases_and_totals_are_consistent() {
        assert_eq!(GameKind::Rust.base(), "/rust");
        assert_eq!(GameKind::Python.base(), "/python");
        assert_eq!(GameKind::Node.base(), "/node");
        assert_eq!(GameKind::Golang.base(), "/golang");

        for kind in [GameKind::Rust, GameKind::Python, GameKind::Node, GameKind::Golang] {
            assert_eq!(total_quest_count(kind), all_quests(kind).len());
            assert!(chapter_count(kind) >= 7, "{:?} has too few chapters", kind);
            // Every quest id must resolve back to the same game.
            for q in all_quests(kind) {
                let found = find_any_quest(q.id()).expect("quest must resolve");
                assert_eq!(found.kind(), kind, "{} resolved to another game", q.id());
            }
        }
    }
}
