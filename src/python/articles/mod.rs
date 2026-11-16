//! Codex deep-dive articles for the Python world — one long-form self-study
//! essay per chapter, rendered as trusted HTML through `| safe`.
//!
//! One file per chapter, each holding the three language editions
//! (EN / RU / KO). A chapter without an entry renders the graceful
//! "coming soon" page.

pub struct Article {
    pub chapter_id: &'static str,
    pub lang: &'static str,
    pub title: &'static str,
    pub paragraphs: &'static [&'static str],
}

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;
mod ch07;
mod ch08;

/// All language editions of one chapter's article, if the chapter has any.
pub fn articles_for(chapter_id: &str) -> Option<&'static [Article]> {
    match chapter_id {
        "first-steps" => Some(ch01::ARTICLES),
        "flow" => Some(ch02::ARTICLES),
        "collections" => Some(ch03::ARTICLES),
        "functions" => Some(ch04::ARTICLES),
        "strings" => Some(ch05::ARTICLES),
        "oop" => Some(ch06::ARTICLES),
        "errors" => Some(ch07::ARTICLES),
        "pythonic" => Some(ch08::ARTICLES),
        _ => None,
    }
}

/// The article for an exact (chapter, language) pair; falls back to the
/// English edition when the requested language has no text of its own.
pub fn find_article(chapter_id: &str, lang: &str) -> Option<&'static Article> {
    // Chinese lives in its own table so the EN/RU/KO groups stay untouched.
    if lang == "zh" {
        if let Some(a) = crate::python::articles_zh::find_zh(chapter_id) {
            return Some(a);
        }
    }
    if lang == "ja" {
        if let Some(a) = crate::python::articles_ja::find_ja(chapter_id) {
            return Some(a);
        }
    }
    if lang == "vi" {
        if let Some(a) = crate::python::articles_vi::find_vi(chapter_id) {
            return Some(a);
        }
    }
    let group = articles_for(chapter_id)?;
    group
        .iter()
        .find(|a| a.lang == lang && a.chapter_id == chapter_id)
        .or_else(|| {
            group
                .iter()
                .find(|a| a.lang == "en" && a.chapter_id == chapter_id)
        })
}

/// Does the chapter carry an article in any language? (card badges, links)
pub fn has_article(chapter_id: &str) -> bool {
    articles_for(chapter_id).is_some()
}

// ---------------------------------------------------------------------------
// Content invariants
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::python::quests::CHAPTERS;

    #[test]
    fn every_chapter_ships_three_editions() {
        for ch in CHAPTERS {
            let group = articles_for(ch.id)
                .unwrap_or_else(|| panic!("{} has no article group", ch.id));
            assert!(
                group.len() >= 3 && group.len() <= 4,
                "{} must have en/ru/ko (and optionally zh) editions", ch.id
            );
            for lang in ["en", "ru", "ko"] {
                assert!(
                    find_article(ch.id, lang).is_some(),
                    "{} is missing the {} edition", ch.id, lang
                );
            }
        }
    }

    #[test]
    fn articles_are_long_enough() {
        for ch in CHAPTERS {
            for art in articles_for(ch.id).unwrap() {
                assert!(
                    art.paragraphs.len() >= 25 && art.paragraphs.len() <= 50,
                    "{} {} has {} paragraphs (expected 25..=50)",
                    art.chapter_id, art.lang, art.paragraphs.len()
                );
                assert!(!art.title.is_empty(), "{} {} has no title", art.chapter_id, art.lang);
            }
        }
    }

    #[test]
    fn every_chapter_ships_a_chinese_edition() {
        for ch in CHAPTERS {
            let art = crate::python::articles_zh::find_zh(ch.id)
                .unwrap_or_else(|| panic!("{} is missing the zh edition", ch.id));
            assert_eq!(art.lang, "zh");
            assert_eq!(art.chapter_id, ch.id);
            assert!(!art.title.is_empty(), "{} zh has no title", ch.id);
            assert!(
                art.paragraphs.len() >= 25 && art.paragraphs.len() <= 50,
                "{} zh has {} paragraphs (expected 25..=50)",
                ch.id,
                art.paragraphs.len()
            );
        }
    }

    #[test]
    fn unknown_chapter_has_no_article() {
        assert!(find_article("no-such-chapter", "en").is_none());
        assert!(!has_article("no-such-chapter"));
    }

    #[test]
    fn every_chapter_ships_a_japanese_edition() {
        let is_ja = |s: &str| {
            s.chars().any(|c| {
                ('\u{3040}'..='\u{30FF}').contains(&c) || ('\u{4E00}'..='\u{9FFF}').contains(&c)
            })
        };
        for ch in CHAPTERS {
            let art = crate::python::articles_ja::find_ja(ch.id)
                .unwrap_or_else(|| panic!("{} is missing the ja edition", ch.id));
            assert_eq!(art.lang, "ja");
            assert_eq!(art.chapter_id, ch.id);
            assert!(is_ja(art.title), "{} ja title is not Japanese", ch.id);
            assert!(
                art.paragraphs.len() >= 25 && art.paragraphs.len() <= 50,
                "{} ja has {} paragraphs (expected 25..=50)",
                ch.id,
                art.paragraphs.len()
            );
        }
    }

    #[test]
    fn every_chapter_ships_a_vietnamese_edition() {
        for ch in CHAPTERS {
            let art = crate::python::articles_vi::find_vi(ch.id)
                .unwrap_or_else(|| panic!("{} is missing the vi edition", ch.id));
            assert_eq!(art.lang, "vi");
            assert_eq!(art.chapter_id, ch.id);
            assert!(!art.title.is_empty(), "{} vi has no title", ch.id);
            assert!(
                art.paragraphs.len() >= 25 && art.paragraphs.len() <= 50,
                "{} vi has {} paragraphs (expected 25..=50)",
                ch.id,
                art.paragraphs.len()
            );
        }
    }
}
