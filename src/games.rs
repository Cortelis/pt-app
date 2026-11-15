//! Multi-game registry — one entry per programming-language world.
//!
//! Since v0.3.0 Ferris Garden hosts four independent games. They share
//! exactly two things: the single session XP purse and Ferris himself.
//! Chapters, quests, progression chains and codex articles are per-game.

use serde::Serialize;

use crate::golang;
use crate::i18n::Translation;
use crate::node;
use crate::python;
use crate::quests;

/// Per-game technical metadata consumed by the shared templates.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct GameMeta {
    pub slug: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    /// File name shown in the quest runner's editor tab.
    pub code_file: &'static str,
    /// Edition badge shown next to the file name.
    pub edition: &'static str,
    /// Separator that turns the tail of a code line into a comment
    /// (" // " for Rust/Node/Go, "  # " for Python).
    pub comment_sep: &'static str,
}

pub const RUST: GameMeta = GameMeta {
    slug: "rust",
    name: "Rust",
    icon: "🦀",
    code_file: "main.rs",
    edition: "Rust 2024",
    comment_sep: " // ",
};

pub const PYTHON: GameMeta = GameMeta {
    slug: "python",
    name: "Python",
    icon: "🐍",
    code_file: "main.py",
    edition: "Python 3.12",
    comment_sep: "  # ",
};

pub const NODE: GameMeta = GameMeta {
    slug: "node",
    name: "Node.js",
    icon: "🟩",
    code_file: "index.js",
    edition: "Node.js 22",
    comment_sep: " // ",
};

pub const GOLANG: GameMeta = GameMeta {
    slug: "golang",
    name: "Go",
    icon: "🐹",
    code_file: "main.go",
    edition: "Go 1.23",
    comment_sep: " // ",
};

/// Playable games, in catalog order.
pub const PLAYABLE: &[GameMeta] = &[RUST, PYTHON, NODE, GOLANG];

/// (chapters, quests, articles) for one game slug.
pub fn stats(slug: &str) -> (usize, usize, usize) {
    match slug {
        "rust" => (
            quests::CHAPTERS.len(),
            quests::QUESTS.len(),
            quests::CHAPTERS
                .iter()
                .filter(|c| crate::articles::has_article(c.id))
                .count(),
        ),
        "python" => (
            python::quests::CHAPTERS.len(),
            python::quests::QUESTS.len(),
            python::quests::CHAPTERS
                .iter()
                .filter(|c| python::articles::has_article(c.id))
                .count(),
        ),
        "node" => (
            node::quests::CHAPTERS.len(),
            node::quests::QUESTS.len(),
            node::quests::CHAPTERS
                .iter()
                .filter(|c| node::articles::has_article(c.id))
                .count(),
        ),
        "golang" => (
            golang::quests::CHAPTERS.len(),
            golang::quests::QUESTS.len(),
            golang::quests::CHAPTERS
                .iter()
                .filter(|c| golang::articles::has_article(c.id))
                .count(),
        ),
        _ => (0, 0, 0),
    }
}

/// Number of quests of this game already completed by the session.
pub fn completed_in(slug: &str, completed: &[String]) -> usize {
    let ids: Vec<&'static str> = match slug {
        "rust" => quests::QUESTS.iter().map(|q| q.id).collect(),
        "python" => python::quests::QUESTS.iter().map(|q| q.id).collect(),
        "node" => node::quests::QUESTS.iter().map(|q| q.id).collect(),
        "golang" => golang::quests::QUESTS.iter().map(|q| q.id).collect(),
        _ => Vec::new(),
    };
    completed
        .iter()
        .filter(|c| ids.iter().any(|id| id == &c.as_str()))
        .count()
}

fn title_for(slug: &str, lang: &str, t: &Translation) -> String {
    match slug {
        "rust" => t.world_rust_title.to_string(),
        "python" => python::GAME_TITLE.get(lang).to_string(),
        "node" => node::GAME_TITLE.get(lang).to_string(),
        "golang" => golang::GAME_TITLE.get(lang).to_string(),
        _ => String::new(),
    }
}

fn desc_for(slug: &str, lang: &str, t: &Translation) -> String {
    match slug {
        "rust" => t.world_rust_desc.to_string(),
        "python" => python::GAME_SUBTITLE.get(lang).to_string(),
        "node" => node::GAME_SUBTITLE.get(lang).to_string(),
        "golang" => golang::GAME_SUBTITLE.get(lang).to_string(),
        _ => String::new(),
    }
}

/// Everything the hub cards need to know about one world.
#[derive(Debug, Clone, Serialize)]
pub struct GameCardView {
    pub slug: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub title: String,
    pub desc: String,
    /// "live" | "dev" | "planned"
    pub status: &'static str,
    pub status_label: String,
    pub chapters: usize,
    pub quests: usize,
    /// Chapters that already carry a codex article in this game.
    pub articles: usize,
    pub completed: usize,
    pub percent: i64,
    /// Link to the game's adventure map or codex (empty when not playable).
    pub href: String,
    pub available: bool,
    /// Per-game file name, so the hub can show «main.py» on the card.
    pub code_file: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogLink {
    Adventures,
    Codex,
}

/// Builds the four cards of the `/adventures` or `/codex` hub.
pub fn catalog(
    t: &Translation,
    lang: &str,
    completed: &[String],
    link: CatalogLink,
) -> Vec<GameCardView> {
    PLAYABLE
        .iter()
        .map(|g| {
            let (chapters, quests, articles) = stats(g.slug);
            let done = completed_in(g.slug, completed);
            GameCardView {
                slug: g.slug,
                name: g.name,
                icon: g.icon,
                title: title_for(g.slug, lang, t),
                desc: desc_for(g.slug, lang, t),
                status: "live",
                status_label: t.games_status_live.to_string(),
                chapters,
                quests,
                articles,
                completed: done,
                percent: percent_of(done, quests),
                href: match link {
                    CatalogLink::Adventures => format!("/{}/adventures", g.slug),
                    CatalogLink::Codex => format!("/{}/codex", g.slug),
                },
                available: true,
                code_file: g.code_file,
            }
        })
        .collect()
}

pub fn percent_of(done: usize, total: usize) -> i64 {
    if total == 0 { 0 } else { (done * 100 / total) as i64 }
}
