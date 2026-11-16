//! Node.js world — "The Event Loop Oasis", the third playable language.
//!
//! A fully independent game: its own chapters, quests, codex articles and
//! progression chain. It shares only two things with the other worlds: the
//! single session XP purse and Ferris, who guides every language.
//!
//! Everything the player *reads* is localized (EN default, RU, KO).
//! Everything the player *types* — the JavaScript snippets inside `code`,
//! including their string literals and `//` comments — is ALWAYS English.

pub mod articles;
pub mod articles_ja;
pub mod articles_vi;
pub mod articles_zh;
pub mod quests;

pub use crate::loc::{tr, tr5, trz, Loc};

/// Flavor identity of the Node.js realm (used by the hub and page heroes).
pub const GAME_TITLE: Loc = tr5(
    "Node.js: The Event Loop Oasis",
    "Node.js: Оазис Event Loop",
    "Node.js: 이벤트 루프 오아시스",
    "Node.js：事件循环绿洲",
    "Node.js: Ốc đảo vòng lặp sự kiện",
);

pub const GAME_SUBTITLE: Loc = tr5(
    "From console.log to promises, streams and classes — JavaScript on the server, one tick at a time.",
    "От console.log до промисов, потоков и классов — JavaScript на сервере, тик за тиком.",
    "console.log부터 프로미스, 스트림, 클래스까지 — 서버 위의 JavaScript를 한 틱씩.",
    "从 console.log 到 Promise、流与类——服务器上的 JavaScript，一个 tick 一个 tick 地前进。",
    "Từ console.log tới promise, stream và lớp — JavaScript trên máy chủ, từng nhịp một.",
);

pub const GAME_MASCOT: Loc = tr5(
    "Ferris here! No compiler to argue with this time — just a runtime that never sleeps. Mind the callbacks!",
    "Это я, Феррис! Тут нет компилятора, с которым можно спорить, — только рантайм, который никогда не спит. Осторожнее с колбэками!",
    "페리스예요! 이번엔 논쟁할 컴파일러가 없어요. 잠들지 않는 런타임만 있죠. 콜백을 조심하세요!",
    "我是费里斯！这次没有编译器跟你争论——只有一个永不睡眠的运行时。小心回调！",
    "Ferris đây! Lần này không có trình biên dịch để tranh luận — chỉ có một runtime không bao giờ ngủ. Coi chừng callback!",
);

pub const CODEX_TITLE: Loc = tr5(
    "The Event Loop Codex",
    "Кодекс Event Loop",
    "이벤트 루프 코덱스",
    "事件循环秘典",
    "Codex Vòng lặp sự kiện",
);

pub const CODEX_SUBTITLE: Loc = tr5(
    "A slow-reading compendium of Node.js: the runtime, the asynchronous model, modules, streams and the small idioms that keep JavaScript honest.",
    "Свод для медленного чтения о Node.js: рантайм, асинхронная модель, модули, потоки и маленькие идиомы, которые держат JavaScript честным.",
    "천천히 읽는 Node.js 보고서: 런타임, 비동기 모델, 모듈, 스트림, 그리고 JavaScript를 정직하게 유지하는 작은 관용구들.",
    "慢慢读的 Node.js 典籍：运行时、异步模型、模块、流，以及让 JavaScript 保持诚实的那些小惯用法。",
    "Một bộ sách đọc chậm về Node.js: runtime, mô hình bất đồng bộ, module, stream và những thành ngữ nhỏ giữ cho JavaScript trung thực.",
);
