//! Python world — "The Snake Alchemist", the second playable language.
//!
//! This module is a fully independent game: its own chapters, quests,
//! codex articles and progression chain. The only thing it shares with the
//! Rust world is the session XP counter (all quests feed one wallet) and the
//! Ferris mascot, who guides every language.
//!
//! Everything the player *reads* is localized (EN default, RU, KO).
//! Everything the player *types* — the Python snippets inside `code`,
//! including their string literals and `#` comments — is ALWAYS English.

pub mod articles;
pub mod articles_ja;
pub mod articles_vi;
pub mod articles_zh;
pub mod quests;

// The three-language string type is shared by every game module.
pub use crate::loc::{tr, tr5, trz, Loc};

/// Flavor identity of the Python realm (used by the hub and page heroes).
pub const GAME_TITLE: Loc = tr5(
    "Python: The Snake Alchemist",
    "Python: Алхимия Змей",
    "Python: 뱀 연금술사",
    "Python：蛇之炼金术士",
    "Python: Nhà giả kim rắn",
);

pub const GAME_SUBTITLE: Loc = tr5(
    "From your very first print() to generators and classes — a cozy path through the serpent's greenhouse.",
    "От первого print() до генераторов и классов — уютный путь через оранжерею змея.",
    "첫 print()부터 제너레이터와 클래스까지 — 뱀의 온실을 지나는 아늑한 여정.",
    "从第一个 print() 到生成器与类——穿过蛇之温室的一段惬意旅程。",
    "Từ print() đầu tiên tới generator và lớp — một lối đi ấm áp qua nhà kính của con rắn.",
);

pub const GAME_MASCOT: Loc = tr5(
    "Ferris here! Same claws, new language. Python is friendly — but it still has opinions about indentation. Let's go!",
    "Это я, Феррис! Те же клешни, новый язык. Python дружелюбный, но отступы он уважает строго. Поехали!",
    "페리스예요! 같은 집게발, 새로운 언어. Python은 친절하지만 들여쓰기만큼은 엄격하답니다. 시작해요!",
    "我是费里斯！同样的钳子，新的语言。Python 很友好，但对缩进有严格要求。出发吧！",
    "Ferris đây! Cùng cái càng, ngôn ngữ mới. Python thân thiện — nhưng rất có ý kiến về thụt lề. Đi thôi!",
);

pub const CODEX_TITLE: Loc = tr5(
    "The Serpent Codex",
    "Кодекс Змея",
    "뱀의 코덱스",
    "蛇之秘典",
    "Codex của Rắn",
);

pub const CODEX_SUBTITLE: Loc = tr5(
    "A slow-reading compendium of Python: the object model, the iteration protocol, the standard library and the small idioms that make code feel native.",
    "Свод для медленного чтения о Python: объектная модель, протокол итерации, стандартная библиотека и маленькие идиомы, от которых код становится родным.",
    "천천히 읽는 Python 보고서: 객체 모델, 이터레이션 프로토콜, 표준 라이브러리, 그리고 코드를 자연스럽게 만드는 작은 관용구들.",
    "慢慢读的 Python 典籍：对象模型、迭代协议、标准库，以及让代码显得地道的那些小惯用法。",
    "Một bộ sách đọc chậm về Python: mô hình đối tượng, giao thức lặp, thư viện chuẩn và những thành ngữ nhỏ khiến code trở nên tự nhiên.",
);
