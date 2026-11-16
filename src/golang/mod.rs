//! Go world — "The Gopher Burrow", the fourth playable language.
//!
//! A fully independent game: its own chapters, quests, codex articles and
//! progression chain. It shares only the session XP purse and Ferris.
//!
//! Everything the player *reads* is localized (EN default, RU, KO).
//! Everything the player *types* — the Go snippets inside `code`, including
//! their string literals and `//` comments — is ALWAYS English.

pub mod articles;
pub mod articles_ja;
pub mod articles_vi;
pub mod articles_zh;
pub mod quests;

pub use crate::loc::{tr, tr5, trz, Loc};

/// Flavor identity of the Go realm (used by the hub and page heroes).
pub const GAME_TITLE: Loc = tr5(
    "Go: The Gopher Burrow",
    "Go: Нора Гоферов",
    "Go: 고퍼의 굴",
    "Go：地鼠洞穴",
    "Go: Hang của chuột đồng",
);

pub const GAME_SUBTITLE: Loc = tr5(
    "Packages, slices, interfaces and goroutines — a small language with a big standard library and no fear of concurrency.",
    "Пакеты, срезы, интерфейсы и горутины — маленький язык с большой стандартной библиотекой и без страха перед конкурентностью.",
    "패키지, 슬라이스, 인터페이스, 고루틴 — 큰 표준 라이브러리와 동시성을 두려워하지 않는 작은 언어.",
    "包、切片、接口与 goroutine——一门小而标准库很大、并且不怕并发的语言。",
    "Package, slice, interface và goroutine — một ngôn ngữ nhỏ với thư viện chuẩn lớn và không sợ đồng thời.",
);

pub const GAME_MASCOT: Loc = tr5(
    "Ferris here! Go compiles in a blink and complains about unused variables — a compiler after my own heart.",
    "Это я, Феррис! Go компилируется мгновенно и ругается на неиспользуемые переменные — компилятор по моему сердцу.",
    "페리스예요! Go는 눈 깜짝할 사이에 컴파일되고 안 쓰는 변수를 꼬집어요. 제 마음에 쏙 드는 컴파일러네요.",
    "我是费里斯！Go 眨眼间就编译完，还会为未使用的变量报错——正合我心的编译器。",
    "Ferris đây! Go biên dịch trong nháy mắt và phàn nàn về biến không dùng — đúng kiểu trình biên dịch mình thích.",
);

pub const CODEX_TITLE: Loc = tr5(
    "The Gopher Codex",
    "Кодекс Гофера",
    "고퍼 코덱스",
    "地鼠秘典",
    "Codex Chuột đồng",
);

pub const CODEX_SUBTITLE: Loc = tr5(
    "A slow-reading compendium of Go: the type system, slices and maps, interfaces, the error convention and the concurrency model built into the language.",
    "Свод для медленного чтения о Go: система типов, срезы и словари, интерфейсы, соглашение об ошибках и модель конкурентности, встроенная в язык.",
    "천천히 읽는 Go 보고서: 타입 시스템, 슬라이스와 맵, 인터페이스, 오류 관례, 그리고 언어에 내장된 동시성 모델.",
    "慢慢读的 Go 典籍：类型系统、切片与映射、接口、错误约定，以及内建于语言中的并发模型。",
    "Một bộ sách đọc chậm về Go: hệ kiểu, slice và map, interface, quy ước lỗi và mô hình đồng thời được xây sẵn trong ngôn ngữ.",
);
