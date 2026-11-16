//! Shared localized string used by every game module.
//!
//! `en` is the default and the fallback. `ru`, `ko`, `zh` and `vi` are full
//! translations; `zh` and `vi` are optional so older catalogs keep compiling —
//! an empty value simply falls back to English until a translation is
//! supplied.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Loc {
    pub en: &'static str,
    pub ru: &'static str,
    pub ko: &'static str,
    /// Simplified Chinese. Empty string = fall back to `en`.
    pub zh: &'static str,
    /// Vietnamese. Empty string = fall back to `en`.
    pub vi: &'static str,
}

impl Loc {
    /// Three-language constructor (no Chinese / Vietnamese yet).
    pub const fn new(en: &'static str, ru: &'static str, ko: &'static str) -> Self {
        Self { en, ru, ko, zh: "", vi: "" }
    }

    /// Four-language constructor (adds Chinese).
    pub const fn with_zh(
        en: &'static str,
        ru: &'static str,
        ko: &'static str,
        zh: &'static str,
    ) -> Self {
        Self { en, ru, ko, zh, vi: "" }
    }

    /// Five-language constructor.
    pub const fn with_vi(
        en: &'static str,
        ru: &'static str,
        ko: &'static str,
        zh: &'static str,
        vi: &'static str,
    ) -> Self {
        Self { en, ru, ko, zh, vi }
    }

    /// Resolves the string for an interface language
    /// ("en" | "ru" | "ko" | "zh" | "vi").
    pub fn get(&self, lang: &str) -> &'static str {
        match lang {
            "ru" => self.ru,
            "ko" => self.ko,
            "zh" if !self.zh.is_empty() => self.zh,
            "vi" if !self.vi.is_empty() => self.vi,
            _ => self.en,
        }
    }
}

/// Compact constructor used all over the catalogs: `tr(en, ru, ko)`.
pub const fn tr(en: &'static str, ru: &'static str, ko: &'static str) -> Loc {
    Loc::new(en, ru, ko)
}

/// Four-language constructor: `trz(en, ru, ko, zh)`.
pub const fn trz(
    en: &'static str,
    ru: &'static str,
    ko: &'static str,
    zh: &'static str,
) -> Loc {
    Loc::with_zh(en, ru, ko, zh)
}

/// Five-language constructor: `tr5(en, ru, ko, zh, vi)`.
pub const fn tr5(
    en: &'static str,
    ru: &'static str,
    ko: &'static str,
    zh: &'static str,
    vi: &'static str,
) -> Loc {
    Loc::with_vi(en, ru, ko, zh, vi)
}

/// Looks up `lang` in a pair of parallel `(vi, zh)` tables.
///
/// The Python / Node / Go catalogs keep their extra languages in module-level
/// arrays instead of `Loc` fields (so the ~700 existing `tr(..)` literals stay
/// untouched). Every accessor therefore has to consult both tables — this
/// helper keeps that logic in one place and returns `None` for `en` / `ru` /
/// `ko`, which the caller resolves from the `Loc` itself.
pub fn pick(
    lang: &str,
    vi: &'static [&'static str],
    zh: &'static [&'static str],
    idx: usize,
) -> Option<&'static str> {
    match lang {
        "vi" => vi.get(idx).copied(),
        "zh" => zh.get(idx).copied(),
        _ => None,
    }
}

/// Japanese tables follow the same parallel-array pattern as `vi`/`zh`.
/// Kept as its own helper so the two-table accessors stay readable:
/// `pick_ja(lang, JA_TITLES, idx)` then `pick(lang, VI_TITLES, ZH_TITLES, idx)`.
pub fn pick_ja(
    lang: &str,
    ja: &'static [&'static str],
    idx: usize,
) -> Option<&'static str> {
    if lang == "ja" {
        ja.get(idx).copied()
    } else {
        None
    }
}
