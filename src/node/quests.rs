//! Quests catalog for the Node.js world ("The Event Loop Oasis").
//!
//! Data-only module: 7 chapters / 84 quests. Slot markers live inside `code`:
//! the first slot is `{slot}`, extra slots are `{slot2}`, `{slot3}`, ...
//! (one marker per line). `answers[i]` lists every token accepted for slot i
//! (the first one is canonical and is shown once the quest is completed);
//! `placeholders[i]` optionally reveals a visible hint for slot i.
//!
//! The `code` blocks are ALWAYS English — comments (`// ...`) and string
//! literals alike. Player-facing prose is localized through `Loc`.

use super::Loc;

// ---------------------------------------------------------------------------
// Chapters & Quests structures
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Chapter {
    pub id: &'static str,
    pub number: u8,
    pub icon: &'static str,
    pub title: Loc,
    pub desc: Loc,
    pub mascot_initial: Loc,
    pub mascot_success: Loc,
}

impl Chapter {
    fn zh_index(&self) -> usize {
        (self.number as usize).saturating_sub(1)
    }

    pub fn title_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_CHAPTER_TITLES, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_CHAPTER_TITLES, ZH_CHAPTER_TITLES, self.zh_index()) {
            return v;
        }
        self.title.get(lang)
    }

    pub fn desc_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_CHAPTER_DESCS, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_CHAPTER_DESCS, ZH_CHAPTER_DESCS, self.zh_index()) {
            return v;
        }
        self.desc.get(lang)
    }

    pub fn mascot_initial_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_CHAPTER_MASCOT_INITIAL, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_CHAPTER_MASCOT_INITIAL, ZH_CHAPTER_MASCOT_INITIAL, self.zh_index()) {
            return v;
        }
        self.mascot_initial.get(lang)
    }

    pub fn mascot_success_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_CHAPTER_MASCOT_SUCCESS, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_CHAPTER_MASCOT_SUCCESS, ZH_CHAPTER_MASCOT_SUCCESS, self.zh_index()) {
            return v;
        }
        self.mascot_success.get(lang)
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Quest {
    pub id: &'static str,
    pub chapter_id: &'static str,
    pub number: u8,
    pub xp_reward: i64,
    pub answers: &'static [&'static [&'static str]],
    pub placeholders: &'static [Option<&'static str>],
    pub code: &'static [&'static str],
    pub title: Loc,
    pub concept: Loc,
    pub lore: Loc,
    pub hint: Loc,
}

impl Quest {
    pub fn chapter(&self) -> &'static Chapter {
        CHAPTERS
            .iter()
            .find(|c| c.id == self.chapter_id)
            .unwrap_or(&CHAPTERS[0])
    }

    fn zh_index(&self) -> usize {
        (self.number as usize).saturating_sub(1)
    }

    pub fn title_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_TITLES, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_TITLES, ZH_TITLES, self.zh_index()) {
            return v;
        }
        self.title.get(lang)
    }

    pub fn concept_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_CONCEPTS, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_CONCEPTS, ZH_CONCEPTS, self.zh_index()) {
            return v;
        }
        self.concept.get(lang)
    }

    pub fn lore_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_LORES, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_LORES, ZH_LORES, self.zh_index()) {
            return v;
        }
        self.lore.get(lang)
    }

    pub fn hint_for(&self, lang: &str) -> &'static str {
        if let Some(v) = crate::loc::pick_ja(lang, JA_HINTS, self.zh_index()) {
            return v;
        }
        if let Some(v) = crate::loc::pick(lang, VI_HINTS, ZH_HINTS, self.zh_index()) {
            return v;
        }
        self.hint.get(lang)
    }

    pub fn mascot_initial(&self, lang: &str) -> &'static str {
        self.chapter().mascot_initial_for(lang)
    }

    pub fn mascot_success(&self, lang: &str) -> &'static str {
        self.chapter().mascot_success_for(lang)
    }

    /// Marker text of slot i (1-based): slot 1 = `{slot}`, slot 2+ = `{slotN}`.
    #[allow(dead_code)]
    pub fn slot_marker(i: usize) -> String {
        if i <= 1 { "{slot}".to_string() } else { format!("{{slot{i}}}") }
    }

    /// JavaScript is case-sensitive; only surrounding and repeated whitespace
    /// is forgiven, so `=>` and `...` stay comfortable to type.
    pub fn validate_tokens(&self, inputs: &[&str]) -> bool {
        if inputs.len() != self.answers.len() {
            return false;
        }
        self.answers.iter().zip(inputs.iter()).all(|(accepted, input)| {
            let typed = normalize(input);
            accepted.iter().any(|ans| normalize(ans) == typed)
        })
    }
}

fn normalize(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------------------------------------------------------------------------
// Lookup helpers
// ---------------------------------------------------------------------------

pub static CHAPTERS: &[Chapter] = &[
    Chapter {
        id: "basics", number: 1, icon: "🟩",
        title: super::tr("First Steps in the Terminal", "Первые шаги в терминале", "터미널의 첫걸음"),
        desc: super::tr(
            "console.log, let and const, primitives and the first honest look at types.",
            "console.log, let и const, примитивы и первый честный взгляд на типы.",
            "console.log, let과 const, 원시 타입, 그리고 타입을 정직하게 바라보기.",
        ),
        mascot_initial: super::tr(
            "No compiler here — the runtime just runs. That means typos become runtime errors, so read carefully.",
            "Компилятора тут нет — рантайм просто выполняет. Значит, опечатки становятся ошибками времени выполнения. Читай внимательно.",
            "여기엔 컴파일러가 없고 런타임이 그냥 실행해요. 오타가 런타임 오류가 된다는 뜻이죠. 잘 읽어 보세요.",
        ),
        mascot_success: super::tr(
            "Clean exit code 0. The oasis welcomes you.",
            "Чистый код выхода 0. Оазис тебя принимает.",
            "종료 코드 0. 오아시스가 당신을 받아들입니다.",
        ),
    },
    Chapter {
        id: "flow", number: 2, icon: "🧭",
        title: super::tr("Rivers of Logic", "Реки логики", "논리의 강"),
        desc: super::tr(
            "Branches, strict equality, boolean operators and every loop JavaScript gives you.",
            "Ветвления, строгое равенство, логические операторы и все циклы JavaScript.",
            "분기, 일치 연산자, 논리 연산자, 그리고 JavaScript의 모든 반복문.",
        ),
        mascot_initial: super::tr(
            "JavaScript has two equals signs and they are not friends. Use the triple one unless you enjoy surprises.",
            "В JavaScript два знака равенства, и они не друзья. Используй тройной, если не любишь сюрпризы.",
            "JavaScript에는 등호가 두 종류 있고, 둘은 친구가 아니에요. 놀라고 싶지 않다면 세 개짜리를 쓰세요.",
        ),
        mascot_success: super::tr(
            "Every branch accounted for. The current flows where you tell it.",
            "Все ветки учтены. Течение идёт туда, куда ты скажешь.",
            "모든 분기를 처리했네요. 물살이 당신이 말한 곳으로 흐릅니다.",
        ),
    },
    Chapter {
        id: "collections", number: 3, icon: "🗃️",
        title: super::tr("The Array Almanac", "Альманах массивов", "배열 연감"),
        desc: super::tr(
            "push, map, filter, reduce, spread, objects, destructuring and sets.",
            "push, map, filter, reduce, spread, объекты, деструктуризация и множества.",
            "push, map, filter, reduce, 스프레드, 객체, 구조 분해, 집합.",
        ),
        mascot_initial: super::tr(
            "Arrays are the workhorse of JavaScript. Learn map/filter/reduce and half of your loops disappear.",
            "Массивы — рабочая лошадка JavaScript. Освой map/filter/reduce, и половина циклов исчезнет.",
            "배열은 JavaScript의 일꾼이에요. map/filter/reduce를 익히면 반복문 절반이 사라집니다.",
        ),
        mascot_success: super::tr(
            "Neat rows, no stray indexes. The satchel is organised.",
            "Аккуратные ряды, ни одного лишнего индекса. Сумка в порядке.",
            "가지런한 줄, 어긋난 인덱스 하나 없네요. 주머니가 정리됐습니다.",
        ),
    },
    Chapter {
        id: "functions", number: 4, icon: "🧩",
        title: super::tr("The Callback Forge", "Кузница колбэков", "콜백의 공방"),
        desc: super::tr(
            "Declarations, arrow functions, defaults, rest, closures, callbacks and this.",
            "Объявления, стрелочные функции, значения по умолчанию, rest, замыкания, колбэки и this.",
            "선언, 화살표 함수, 기본값, 나머지 인자, 클로저, 콜백, this.",
        ),
        mascot_initial: super::tr(
            "In JavaScript a function is a value like any other. You can pass it, return it and store it in a box.",
            "В JavaScript функция — такое же значение, как любое другое. Её можно передать, вернуть и положить в коробку.",
            "JavaScript에서 함수는 여느 값과 같아요. 넘기고, 반환하고, 상자에 담을 수 있습니다.",
        ),
        mascot_success: super::tr(
            "The forge is hot and every tool has a handle.",
            "Кузница горяча, и у каждого инструмента есть рукоять.",
            "공방이 뜨겁고 모든 도구에 손잡이가 있네요.",
        ),
    },
    Chapter {
        id: "async", number: 5, icon: "⏳",
        title: super::tr("Tides of Async", "Приливы асинхронности", "비동기의 물결"),
        desc: super::tr(
            "Promises, async/await, timers, Promise.all and the event loop underneath.",
            "Промисы, async/await, таймеры, Promise.all и Event Loop под всем этим.",
            "프로미스, async/await, 타이머, Promise.all, 그리고 그 아래의 이벤트 루프.",
        ),
        mascot_initial: super::tr(
            "Nothing blocks, everything waits. The event loop keeps one thread busy while the world answers.",
            "Ничто не блокирует, всё ждёт. Event Loop держит один поток занятым, пока мир отвечает.",
            "아무것도 막지 않고, 모두 기다려요. 이벤트 루프가 세상이 답하는 동안 한 스레드를 바쁘게 유지합니다.",
        ),
        mascot_success: super::tr(
            "The promise resolved and nobody blocked the thread. Beautiful.",
            "Промис разрешился, и никто не заблокировал поток. Красиво.",
            "프로미스가 이행됐고 스레드는 막히지 않았어요. 아름답네요.",
        ),
    },
    Chapter {
        id: "modules", number: 6, icon: "📦",
        title: super::tr("The Package Bazaar", "Базар пакетов", "패키지 시장"),
        desc: super::tr(
            "require, module.exports, ESM imports, npm, path, fs, process.env and JSON.",
            "require, module.exports, ESM-импорты, npm, path, fs, process.env и JSON.",
            "require, module.exports, ESM import, npm, path, fs, process.env, JSON.",
        ),
        mascot_initial: super::tr(
            "A module is a room with one door. Everything you export is what visitors can see.",
            "Модуль — комната с одной дверью. Всё, что экспортируешь, и есть то, что видят гости.",
            "모듈은 문이 하나인 방이에요. 내보낸 것만 방문자가 볼 수 있습니다.",
        ),
        mascot_success: super::tr(
            "Imports resolved, no circular knots. The bazaar is open.",
            "Импорты разрешены, циклических узлов нет. Базар открыт.",
            "임포트가 해결됐고 순환 고리도 없네요. 시장이 열렸습니다.",
        ),
    },
    Chapter {
        id: "oop", number: 7, icon: "🏛️",
        title: super::tr("Temple of Prototypes", "Храм прототипов", "프로토타입의 신전"),
        desc: super::tr(
            "Classes, this, extends, super, getters, private fields and the prototype chain.",
            "Классы, this, extends, super, геттеры, приватные поля и цепочка прототипов.",
            "클래스, this, extends, super, 게터, 비공개 필드, 프로토타입 체인.",
        ),
        mascot_initial: super::tr(
            "Classes are sugar over prototypes. The sugar is sweet, but the prototype chain is what actually runs.",
            "Классы — сахар над прототипами. Сахар сладок, но работает именно цепочка прототипов.",
            "클래스는 프로토타입 위의 설탕이에요. 달콤하지만 실제로 도는 것은 프로토타입 체인입니다.",
        ),
        mascot_success: super::tr(
            "The temple stands on prototypes and nobody lost `this`.",
            "Храм стоит на прототипах, и никто не потерял `this`.",
            "신전이 프로토타입 위에 서 있고, 아무도 `this`를 잃지 않았네요.",
        ),
    },
];

/// Finds a quest by id ("node-01-console").
pub fn find_quest(id: &str) -> Option<&'static Quest> {
    QUESTS.iter().find(|q| q.id == id)
}

/// Resolves a chapter by slug ("flow") or by 1-based number ("2").
pub fn find_chapter(slug_or_number: &str) -> Option<&'static Chapter> {
    if let Ok(n) = slug_or_number.parse::<u8>() {
        CHAPTERS.iter().find(|c| c.number == n)
    } else {
        CHAPTERS.iter().find(|c| c.id == slug_or_number)
    }
}

pub fn prev_quest(number: u8) -> Option<&'static Quest> {
    if number <= 1 { return None; }
    QUESTS.iter().find(|q| q.number == number - 1)
}

pub fn next_quest(number: u8) -> Option<&'static Quest> {
    QUESTS.iter().find(|q| q.number == number + 1)
}

pub fn chapter_quests(chapter_id: &str) -> Vec<&'static Quest> {
    QUESTS.iter().filter(|q| q.chapter_id == chapter_id).collect()
}

pub fn total_quest_count() -> usize {
    QUESTS.len()
}

// ---------------------------------------------------------------------------
// Canonical Quests Data — the code blocks are ALWAYS English.
// ---------------------------------------------------------------------------

pub static QUESTS: &[Quest] = &[
    // =====================================================================
    // Chapter 1 — First Steps in the Terminal (1..=12)
    // =====================================================================
    Quest {
        id: "node-01-console", chapter_id: "basics", number: 1, xp_reward: 25,
        answers: &[&["log"]], placeholders: &[Some("log")],
        code: &[
            r#"// The first spell of every JavaScript runtime"#,
            r#"console.{slot}("Hello, Ferris!");"#,
        ],
        title: super::tr("Hello, Ferris!", "Привет, Феррис!", "안녕, 페리스!"),
        concept: super::tr("console.log and stdout", "console.log и стандартный вывод", "console.log와 표준 출력"),
        lore: super::tr(
            "The terminal is dark until something prints. One method call is enough to light it up.",
            "Терминал тёмен, пока что-нибудь не напечатается. Одного вызова метода достаточно, чтобы его зажечь.",
            "무언가 출력하기 전까지 터미널은 어둡습니다. 메서드 호출 하나면 밝아져요.",
        ),
        hint: super::tr(
            "Three letters: console.<something> writes a line.",
            "Три буквы: console.<что-то> печатает строку.",
            "세 글자, console.<무언가>가 한 줄을 출력합니다.",
        ),
    },
    Quest {
        id: "node-02-let", chapter_id: "basics", number: 2, xp_reward: 25,
        answers: &[&["let"]], placeholders: &[Some("let")],
        code: &[
            r#"{slot} energy = 100;"#,
            r#"energy += 50;"#,
            r#"console.log(energy); // 150"#,
        ],
        title: super::tr("A Name That Can Change", "Имя, которое может меняться", "바뀔 수 있는 이름"),
        concept: super::tr("Block-scoped variables", "Переменные с блочной областью", "블록 범위 변수"),
        lore: super::tr(
            "Some values must be reassigned. For those, JavaScript offers a keyword that respects block scope.",
            "Некоторые значения нужно переприсваивать. Для них в JavaScript есть ключевое слово, уважающее блочную область.",
            "어떤 값은 다시 대입해야 합니다. JavaScript에는 블록 범위를 지키는 키워드가 있어요.",
        ),
        hint: super::tr(
            "Three letters, the modern replacement for var.",
            "Три буквы — современная замена var.",
            "세 글자, var의 현대적인 대체재예요.",
        ),
    },
    Quest {
        id: "node-03-const", chapter_id: "basics", number: 3, xp_reward: 25,
        answers: &[&["const"]], placeholders: &[Some("const")],
        code: &[
            r#"{slot} name = "Ferris";"#,
            r#"console.log(name);"#,
        ],
        title: super::tr("A Promise Not to Rebind", "Обещание не переприсваивать", "다시 묶지 않겠다는 약속"),
        concept: super::tr("Constants and intent", "Константы и намерение", "상수와 의도"),
        lore: super::tr(
            "Most bindings never change. Saying so out loud lets the engine and the reader relax.",
            "Большинство привязок никогда не меняются. Сказать это вслух позволяет и движку, и читателю расслабиться.",
            "대부분의 바인딩은 바뀌지 않아요. 그걸 명시하면 엔진도 읽는 사람도 편해집니다.",
        ),
        hint: super::tr(
            "Five letters: the default choice in modern JavaScript.",
            "Пять букв: выбор по умолчанию в современном JavaScript.",
            "다섯 글자, 현대 JavaScript의 기본 선택이에요.",
        ),
    },
    Quest {
        id: "node-04-template", chapter_id: "basics", number: 4, xp_reward: 25,
        answers: &[&["${"]], placeholders: &[Some("${")],
        code: &[
            r#"const name = "Ferris";"#,
            r#"console.log(`Hi, {slot}name}!`);"#,
        ],
        title: super::tr("Speaking with Placeholders", "Разговор с подстановками", "자리표시자와 대화하기"),
        concept: super::tr("Template literals", "Шаблонные строки", "템플릿 리터럴"),
        lore: super::tr(
            "Backticks turn a string into a template. Two characters open an expression inside it.",
            "Обратные кавычки превращают строку в шаблон. Два символа открывают внутри выражение.",
            "백틱은 문자열을 템플릿으로 바꿉니다. 두 글자가 그 안에 식을 엽니다.",
        ),
        hint: super::tr(
            "Dollar sign followed by an opening brace.",
            "Знак доллара и открывающая фигурная скобка.",
            "달러 기호 뒤에 여는 중괄호예요.",
        ),
    },
    Quest {
        id: "node-05-typeof", chapter_id: "basics", number: 5, xp_reward: 25,
        answers: &[&["typeof"]], placeholders: &[Some("typeof")],
        code: &[
            r#"console.log({slot} 42);      // "number""#,
            r#"console.log({slot} "crab");  // "string""#,
        ],
        title: super::tr("What Kind of Thing?", "Что это за штука?", "이건 어떤 종류일까?"),
        concept: super::tr("The typeof operator", "Оператор typeof", "typeof 연산자"),
        lore: super::tr(
            "JavaScript will tell you the type of any value — and it will be honest, including the famous quirks.",
            "JavaScript сообщит тип любого значения — и будет честен, включая знаменитые странности.",
            "JavaScript는 어떤 값이든 타입을 알려 줍니다. 유명한 quirks까지 정직하게요.",
        ),
        hint: super::tr(
            "Six letters, an operator rather than a function.",
            "Шесть букв, это оператор, а не функция.",
            "여섯 글자, 함수가 아니라 연산자예요.",
        ),
    },
    Quest {
        id: "node-06-number", chapter_id: "basics", number: 6, xp_reward: 25,
        answers: &[&["Number"]], placeholders: &[Some("Number")],
        code: &[
            r#"const n = {slot}("7.5");"#,
            r#"console.log(n + 1); // 8.5"#,
        ],
        title: super::tr("Text Pretending to Be a Number", "Текст, притворяющийся числом", "숫자인 척하는 텍스트"),
        concept: super::tr("Explicit numeric conversion", "Явное приведение к числу", "명시적 숫자 변환"),
        lore: super::tr(
            "The plus sign will happily concatenate instead of adding. Convert on purpose, not by accident.",
            "Плюс с удовольствием склеит строки вместо сложения. Преобразуй намеренно, а не случайно.",
            "더하기 기호는 덧셈 대신 문자열을 이어 붙입니다. 우연이 아니라 의도적으로 변환하세요.",
        ),
        hint: super::tr(
            "Six letters, capitalised: the built-in wrapper object.",
            "Шесть букв с большой буквы: встроенный объект-обёртка.",
            "대문자로 시작하는 여섯 글자, 내장 래퍼 객체예요.",
        ),
    },
    Quest {
        id: "node-07-string", chapter_id: "basics", number: 7, xp_reward: 25,
        answers: &[&["String"]], placeholders: &[Some("String")],
        code: &[
            r#"const s = {slot}(42);"#,
            r#"console.log(s.length); // 2"#,
        ],
        title: super::tr("The Other Direction", "В обратную сторону", "반대 방향"),
        concept: super::tr("Converting to text", "Приведение к тексту", "텍스트로 변환"),
        lore: super::tr(
            "Numbers become text the same way text becomes numbers — with an explicit call.",
            "Числа становятся текстом так же, как текст числами, — явным вызовом.",
            "숫자는 텍스트가 되는 방식도 텍스트가 숫자가 되는 것과 같아요. 명시적 호출입니다.",
        ),
        hint: super::tr(
            "Six letters, capitalised, the sibling of Number.",
            "Шесть букв с большой буквы, брат Number.",
            "대문자로 시작하는 여섯 글자, Number의 형제예요.",
        ),
    },
    Quest {
        id: "node-08-boolean", chapter_id: "basics", number: 8, xp_reward: 25,
        answers: &[&["Boolean"]], placeholders: &[Some("Boolean")],
        code: &[
            r#"console.log({slot}(0));    // false"#,
            r#"console.log({slot}("hi")); // true"#,
        ],
        title: super::tr("The Truth Converter", "Преобразователь истины", "진리 변환기"),
        concept: super::tr("Explicit truthiness", "Явная истинность", "명시적 참/거짓"),
        lore: super::tr(
            "Every value is already truthy or falsy. This call just makes the decision visible.",
            "Каждое значение уже истинно или ложно. Этот вызов просто делает решение видимым.",
            "모든 값은 이미 참이거나 거짓입니다. 이 호출은 그 결정을 눈에 보이게 할 뿐이에요.",
        ),
        hint: super::tr(
            "Seven letters, capitalised.",
            "Семь букв с большой буквы.",
            "대문자로 시작하는 일곱 글자예요.",
        ),
    },
    Quest {
        id: "node-09-null", chapter_id: "basics", number: 9, xp_reward: 25,
        answers: &[&["null"]], placeholders: &[Some("null")],
        code: &[
            r#"let treasure = {slot};"#,
            r#"console.log(treasure === null); // true"#,
        ],
        title: super::tr("Deliberate Emptiness", "Намеренная пустота", "의도된 공백"),
        concept: super::tr("null versus undefined", "null против undefined", "null과 undefined"),
        lore: super::tr(
            "`undefined` means «nobody set this». `null` means «somebody set it to nothing, on purpose».",
            "`undefined` значит «никто это не задавал». `null` значит «кто-то намеренно поставил пустоту».",
            "`undefined`는 '아무도 설정하지 않음', `null`은 '누군가 의도적으로 비움'을 뜻해요.",
        ),
        hint: super::tr(
            "Four letters: the intentional empty value.",
            "Четыре буквы: намеренно пустое значение.",
            "네 글자, 의도적으로 비어 있는 값이에요.",
        ),
    },
    Quest {
        id: "node-10-math", chapter_id: "basics", number: 10, xp_reward: 25,
        answers: &[&["Math"]], placeholders: &[Some("Math")],
        code: &[
            r#"console.log({slot}.max(3, 7));   // 7"#,
            r#"console.log({slot}.floor(2.9)); // 2"#,
        ],
        title: super::tr("The Number Toolkit", "Набор инструментов для чисел", "숫자 도구 상자"),
        concept: super::tr("The Math namespace", "Пространство имён Math", "Math 네임스페이스"),
        lore: super::tr(
            "JavaScript has no standard library in the usual sense — but it does have one object full of arithmetic.",
            "В JavaScript нет стандартной библиотеки в привычном смысле, но есть объект, полный арифметики.",
            "JavaScript에는 흔한 의미의 표준 라이브러리가 없지만, 산술로 가득한 객체가 하나 있습니다.",
        ),
        hint: super::tr(
            "Four letters, capitalised, no parentheses of its own.",
            "Четыре буквы с большой буквы, без собственных скобок.",
            "대문자로 시작하는 네 글자, 자체 괄호는 없어요.",
        ),
    },
    Quest {
        id: "node-11-increment", chapter_id: "basics", number: 11, xp_reward: 25,
        answers: &[&["++"]], placeholders: &[Some("++")],
        code: &[
            r#"let energy = 100;"#,
            r#"energy{slot}; // 101"#,
        ],
        title: super::tr("One Step Up", "На шаг выше", "한 칸 위로"),
        concept: super::tr("Increment", "Инкремент", "증가 연산자"),
        lore: super::tr(
            "Two characters add exactly one. They also return a value, which is where the postfix/prefix confusion begins.",
            "Два символа добавляют ровно единицу. Они ещё и возвращают значение — отсюда путаница постфикса и префикса.",
            "두 글자가 정확히 1을 더합니다. 값도 반환하는데, 여기서 전위/후위 혼란이 시작돼요.",
        ),
        hint: super::tr(
            "Two plus signs, no space.",
            "Два плюса без пробела.",
            "더하기 두 개를 붙여 쓰세요.",
        ),
    },
    Quest {
        id: "node-12-parseint", chapter_id: "basics", number: 12, xp_reward: 25,
        answers: &[&["parseInt"]], placeholders: &[Some("parseInt")],
        code: &[
            r#"console.log({slot}("42px", 10)); // 42"#,
        ],
        title: super::tr("Reading the Number Inside", "Прочитать число внутри", "안에 있는 숫자 읽기"),
        concept: super::tr("Parsing integers", "Разбор целых чисел", "정수 파싱"),
        lore: super::tr(
            "Sometimes the number is buried in text. This function digs it out — and the second argument keeps the base honest.",
            "Иногда число спрятано в тексте. Эта функция его достаёт, а второй аргумент держит основание честным.",
            "때로 숫자가 텍스트 속에 숨어 있어요. 이 함수가 꺼내고, 두 번째 인자가 진법을 정직하게 지킵니다.",
        ),
        hint: super::tr(
            "Eight letters: parse + Int.",
            "Восемь букв: parse + Int.",
            "여덟 글자, parse + Int예요.",
        ),
    },

    // =====================================================================
    // Chapter 2 — Rivers of Logic (13..=24)
    // =====================================================================
    Quest {
        id: "node-13-if", chapter_id: "flow", number: 13, xp_reward: 25,
        answers: &[&["if"]], placeholders: &[Some("if")],
        code: &[
            r#"const energy = 80;"#,
            r#"{slot} (energy > 50) {"#,
            r#"  console.log("Strong");"#,
            r#"}"#,
        ],
        title: super::tr("The First Fork", "Первая развилка", "첫 갈림길"),
        concept: super::tr("Conditional branches", "Условные ветвления", "조건 분기"),
        lore: super::tr(
            "The oldest keyword in the language. Parentheses around the condition are mandatory here.",
            "Самое старое ключевое слово языка. Скобки вокруг условия здесь обязательны.",
            "언어에서 가장 오래된 키워드입니다. 조건을 감싸는 괄호는 필수예요.",
        ),
        hint: super::tr(
            "Two letters, then a parenthesised condition.",
            "Две буквы, затем условие в скобках.",
            "두 글자 뒤에 괄호로 감싼 조건이 옵니다.",
        ),
    },
    Quest {
        id: "node-14-else", chapter_id: "flow", number: 14, xp_reward: 25,
        answers: &[&["else"]], placeholders: &[Some("else")],
        code: &[
            r#"if (energy > 50) {"#,
            r#"  console.log("Strong");"#,
            r#"} {slot} {"#,
            r#"  console.log("Tired");"#,
            r#"}"#,
        ],
        title: super::tr("The Other Bank", "Другой берег", "반대편 강기슭"),
        concept: super::tr("The alternative branch", "Альтернативная ветка", "대안 분기"),
        lore: super::tr(
            "The second bank needs no condition. It simply catches everything the first one missed.",
            "Второму берегу условие не нужно. Он просто ловит всё, что пропустил первый.",
            "두 번째 강기슭에는 조건이 필요 없어요. 첫 번째가 놓친 모든 것을 받아냅니다.",
        ),
        hint: super::tr(
            "Four letters, no parentheses needed.",
            "Четыре буквы, скобки не нужны.",
            "네 글자, 괄호는 필요 없어요.",
        ),
    },
    Quest {
        id: "node-15-else-if", chapter_id: "flow", number: 15, xp_reward: 25,
        answers: &[&["if"]], placeholders: &[Some("if")],
        code: &[
            r#"if (energy > 80) {"#,
            r#"  console.log("Full");"#,
            r#"} else {slot} (energy > 40) {"#,
            r#"  console.log("Okay");"#,
            r#"}"#,
        ],
        title: super::tr("The Middle Branch", "Средняя ветка", "가운데 갈래"),
        concept: super::tr("Chained conditions", "Цепочка условий", "연쇄 조건"),
        lore: super::tr(
            "JavaScript has no `elif`. The chain is spelled with two words — and the second one is the keyword you already know.",
            "В JavaScript нет `elif`. Цепочка пишется двумя словами, и второе — уже знакомое ключевое слово.",
            "JavaScript에는 `elif`가 없어요. 두 단어로 쓰고, 두 번째는 이미 아는 키워드입니다.",
        ),
        hint: super::tr(
            "The same two-letter keyword, after `else`.",
            "То же слово из двух букв, после `else`.",
            "`else` 뒤에 오는, 같은 두 글자 키워드예요.",
        ),
    },
    Quest {
        id: "node-16-strict-eq", chapter_id: "flow", number: 16, xp_reward: 25,
        answers: &[&["==="]], placeholders: &[Some("===")],
        code: &[
            r#"const a = 1;"#,
            r#"const b = "1";"#,
            r#"if (a {slot} b) {"#,
            r#"  console.log("never");"#,
            r#"}"#,
        ],
        title: super::tr("Three Equals, No Surprises", "Три равно, без сюрпризов", "등호 세 개, 놀라움 없음"),
        concept: super::tr("Strict equality", "Строгое равенство", "일치 연산자"),
        lore: super::tr(
            "Two equals signs coerce types and lie. Three compare type and value honestly.",
            "Два знака равенства приводят типы и лгут. Три сравнивают тип и значение честно.",
            "등호 두 개는 타입을 강제 변환해 거짓말합니다. 세 개는 타입과 값을 정직하게 비교해요.",
        ),
        hint: super::tr(
            "Three characters, all equals signs.",
            "Три символа, все — знаки равенства.",
            "세 글자, 모두 등호예요.",
        ),
    },
    Quest {
        id: "node-17-and", chapter_id: "flow", number: 17, xp_reward: 25,
        answers: &[&["&&"]], placeholders: &[Some("&&")],
        code: &[
            r#"if (energy > 50 {slot} coins > 10) {"#,
            r#"  console.log("Ready");"#,
            r#"}"#,
        ],
        title: super::tr("Two Keys at Once", "Два ключа сразу", "두 개의 열쇠"),
        concept: super::tr("Logical AND", "Логическое И", "논리곱"),
        lore: super::tr(
            "Two ampersands mean «both must hold». They also short-circuit: the right side is skipped when the left is falsy.",
            "Два амперсанда значат «оба должны выполняться». Они ещё и замыкаются: правая часть пропускается, если левая ложна.",
            "앰퍼샌드 두 개는 '둘 다 참'을 뜻해요. 단락 평가도 해서 왼쪽이 거짓이면 오른쪽은 건너뜁니다.",
        ),
        hint: super::tr(
            "Two ampersands, no spaces.",
            "Два амперсанда без пробелов.",
            "앰퍼샌드 두 개를 붙여 쓰세요.",
        ),
    },
    Quest {
        id: "node-18-or", chapter_id: "flow", number: 18, xp_reward: 25,
        answers: &[&["||"]], placeholders: &[Some("||")],
        code: &[
            r#"const name = input {slot} "anonymous";"#,
            r#"console.log(name);"#,
        ],
        title: super::tr("The Fallback", "Запасной вариант", "대체값"),
        concept: super::tr("Logical OR and defaults", "Логическое ИЛИ и значения по умолчанию", "논리합과 기본값"),
        lore: super::tr(
            "Two pipes return the first truthy operand — which makes them the oldest default-value idiom in JavaScript.",
            "Две вертикальные черты возвращают первый истинный операнд — это старейшая идиома значения по умолчанию.",
            "수직선 두 개는 첫 번째 참 값을 돌려줍니다. JavaScript에서 가장 오래된 기본값 관용구예요.",
        ),
        hint: super::tr(
            "Two vertical bars.",
            "Две вертикальные черты.",
            "수직선 두 개예요.",
        ),
    },
    Quest {
        id: "node-19-not", chapter_id: "flow", number: 19, xp_reward: 25,
        answers: &[&["!"]], placeholders: &[Some("!")],
        code: &[
            r#"const sleeping = false;"#,
            r#"if ({slot}sleeping) {"#,
            r#"  console.log("Shhh...");"#,
            r#"}"#,
        ],
        title: super::tr("The Inverted Lens", "Перевёрнутая линза", "뒤집힌 렌즈"),
        concept: super::tr("Negation", "Отрицание", "부정"),
        lore: super::tr(
            "One character flips the truth and also coerces the value into a boolean.",
            "Один символ переворачивает истину и заодно приводит значение к булеву типу.",
            "한 글자가 진리를 뒤집고, 동시에 값을 불리언으로 변환합니다.",
        ),
        hint: super::tr(
            "One character: an exclamation mark.",
            "Один символ: восклицательный знак.",
            "한 글자, 느낌표예요.",
        ),
    },
    Quest {
        id: "node-20-while", chapter_id: "flow", number: 20, xp_reward: 25,
        answers: &[&["while"]], placeholders: &[Some("while")],
        code: &[
            r#"let count = 3;"#,
            r#"{slot} (count > 0) {"#,
            r#"  console.log(count);"#,
            r#"  count--;"#,
            r#"}"#,
        ],
        title: super::tr("As Long As It Holds", "Пока держится", "조건이 참인 동안"),
        concept: super::tr("The while loop", "Цикл while", "while 반복문"),
        lore: super::tr(
            "The condition is re-checked before every iteration. Forget to change it and the process never ends.",
            "Условие перепроверяется перед каждой итерацией. Забудь его изменить — и процесс не закончится.",
            "조건은 매 반복 전에 다시 확인됩니다. 바꾸는 걸 잊으면 프로세스가 끝나지 않아요.",
        ),
        hint: super::tr(
            "Five letters: «for as long as».",
            "Пять букв: «пока».",
            "다섯 글자, '~하는 동안'이에요.",
        ),
    },
    Quest {
        id: "node-21-for", chapter_id: "flow", number: 21, xp_reward: 25,
        answers: &[&["++"]], placeholders: &[Some("++")],
        code: &[
            r#"for (let i = 0; i < 3; i{slot}) {"#,
            r#"  console.log(i);"#,
            r#"}"#,
        ],
        title: super::tr("The Classic Counter", "Классический счётчик", "고전적인 카운터"),
        concept: super::tr("The three-part for loop", "Цикл for из трёх частей", "세 부분 for 반복문"),
        lore: super::tr(
            "Initialise, test, update — three expressions separated by semicolons. The third one is missing here.",
            "Инициализация, проверка, обновление — три выражения через точку с запятой. Третьего здесь не хватает.",
            "초기화, 검사, 갱신 — 세미콜론으로 나뉜 세 식입니다. 여기서 세 번째가 빠졌어요.",
        ),
        hint: super::tr(
            "The two-character increment.",
            "Инкремент из двух символов.",
            "두 글자 증가 연산자예요.",
        ),
    },
    Quest {
        id: "node-22-for-of", chapter_id: "flow", number: 22, xp_reward: 25,
        answers: &[&["of"]], placeholders: &[Some("of")],
        code: &[
            r#"const spells = ["fire", "ice"];"#,
            r#"for (const spell {slot} spells) {"#,
            r#"  console.log(spell);"#,
            r#"}"#,
        ],
        title: super::tr("Walking the Values", "Идём по значениям", "값 위를 걷기"),
        concept: super::tr("for...of over iterables", "for...of по итерируемым", "이터러블 순회 for...of"),
        lore: super::tr(
            "`for...in` walks keys; `for...of` walks values. Arrays almost always want the second one.",
            "`for...in` идёт по ключам, `for...of` — по значениям. Массивам почти всегда нужен второй.",
            "`for...in`은 키를, `for...of`는 값을 걷습니다. 배열에는 거의 항상 두 번째가 필요해요.",
        ),
        hint: super::tr(
            "Two letters: the partner of `for`.",
            "Две буквы: партнёр `for`.",
            "두 글자, `for`의 짝이에요.",
        ),
    },
    Quest {
        id: "node-23-break", chapter_id: "flow", number: 23, xp_reward: 25,
        answers: &[&["break"]], placeholders: &[Some("break")],
        code: &[
            r#"for (const n of numbers) {"#,
            r#"  if (n === 3) {"#,
            r#"    {slot};"#,
            r#"  }"#,
            r#"  console.log(n);"#,
            r#"}"#,
        ],
        title: super::tr("Leaving the River", "Покидая реку", "강을 떠나기"),
        concept: super::tr("Early exit", "Досрочный выход", "조기 종료"),
        lore: super::tr(
            "When the answer is found, stop walking. This keyword leaves the nearest loop immediately.",
            "Когда ответ найден, прекрати идти. Это слово немедленно покидает ближайший цикл.",
            "답을 찾았으면 걷기를 멈추세요. 이 키워드는 가장 가까운 반복문을 즉시 떠납니다.",
        ),
        hint: super::tr(
            "Five letters: to shatter the loop.",
            "Пять букв: разбить цикл.",
            "다섯 글자, 반복문을 깨는 명령이에요.",
        ),
    },
    Quest {
        id: "node-24-switch", chapter_id: "flow", number: 24, xp_reward: 25,
        answers: &[&["switch"]], placeholders: &[Some("switch")],
        code: &[
            r#"const command = "go";"#,
            r#"{slot} (command) {"#,
            r#"  case "go":"#,
            r#"    console.log("Walking");"#,
            r#"    break;"#,
            r#"  default:"#,
            r#"    console.log("Waiting");"#,
            r#"}"#,
        ],
        title: super::tr("The Pattern Gate", "Врата образцов", "패턴의 문"),
        concept: super::tr("Multi-way branching", "Многоветвевое ветвление", "다중 분기"),
        lore: super::tr(
            "One expression, many doors. Do not forget `break`, or the flow falls through into the next case.",
            "Одно выражение, много дверей. Не забудь `break`, иначе поток провалится в следующий case.",
            "하나의 식, 여러 개의 문. `break`를 잊으면 다음 case로 흘러내립니다.",
        ),
        hint: super::tr(
            "Six letters, then a parenthesised expression.",
            "Шесть букв, затем выражение в скобках.",
            "여섯 글자 뒤에 괄호로 감싼 식이 옵니다.",
        ),
    },

    // =====================================================================
    // Chapter 3 — The Array Almanac (25..=36)
    // =====================================================================
    Quest {
        id: "node-25-push", chapter_id: "collections", number: 25, xp_reward: 25,
        answers: &[&["push"]], placeholders: &[Some("push")],
        code: &[
            r#"const spells = ["fire"];"#,
            r#"spells.{slot}("ice");"#,
            r#"console.log(spells); // ["fire", "ice"]"#,
        ],
        title: super::tr("One More Jar", "Ещё одна банка", "병 하나 더"),
        concept: super::tr("Growing an array", "Рост массива", "배열 늘리기"),
        lore: super::tr(
            "Arrays grow at the end. This method returns the new length, not the array itself.",
            "Массивы растут в конце. Метод возвращает новую длину, а не сам массив.",
            "배열은 끝에서 자랍니다. 이 메서드는 배열이 아니라 새 길이를 돌려줘요.",
        ),
        hint: super::tr(
            "Four letters: to shove one item in at the end.",
            "Четыре буквы: втолкнуть элемент в конец.",
            "네 글자, 끝에 하나를 밀어 넣는 메서드예요.",
        ),
    },
    Quest {
        id: "node-26-pop", chapter_id: "collections", number: 26, xp_reward: 25,
        answers: &[&["pop"]], placeholders: &[Some("pop")],
        code: &[
            r#"const spells = ["fire", "ice"];"#,
            r#"const last = spells.{slot}();"#,
            r#"console.log(last); // "ice""#,
        ],
        title: super::tr("Taking the Last One", "Забрать последний", "마지막 하나 꺼내기"),
        concept: super::tr("Removing from the end", "Удаление с конца", "끝에서 꺼내기"),
        lore: super::tr(
            "The mirror image of push: remove the last element and hand it back.",
            "Зеркальное отражение push: удалить последний элемент и вернуть его.",
            "push의 거울상이에요. 마지막 원소를 빼서 돌려줍니다.",
        ),
        hint: super::tr(
            "Three letters: the sound a cork makes.",
            "Три буквы: звук вылетающей пробки.",
            "세 글자, 코르크가 빠지는 소리예요.",
        ),
    },
    Quest {
        id: "node-27-length", chapter_id: "collections", number: 27, xp_reward: 25,
        answers: &[&["length"]], placeholders: &[Some("length")],
        code: &[
            r#"const spells = ["fire", "ice"];"#,
            r#"console.log(spells.{slot}); // 2"#,
        ],
        title: super::tr("Counting the Jars", "Считаем банки", "병 세기"),
        concept: super::tr("The length property", "Свойство length", "length 속성"),
        lore: super::tr(
            "A property, not a method — no parentheses. For strings it counts UTF-16 units, not characters.",
            "Свойство, а не метод — без скобок. Для строк считает единицы UTF-16, а не символы.",
            "메서드가 아니라 속성이라 괄호가 없어요. 문자열에서는 문자 수가 아니라 UTF-16 단위를 셉니다.",
        ),
        hint: super::tr(
            "Six letters, no parentheses.",
            "Шесть букв, без скобок.",
            "여섯 글자, 괄호 없이 쓰세요.",
        ),
    },
    Quest {
        id: "node-28-indexof", chapter_id: "collections", number: 28, xp_reward: 25,
        answers: &[&["indexOf"]], placeholders: &[Some("indexOf")],
        code: &[
            r#"const spells = ["fire", "ice"];"#,
            r#"console.log(spells.{slot}("ice")); // 1"#,
        ],
        title: super::tr("Where Is It?", "Где это?", "어디에 있나요?"),
        concept: super::tr("Finding an index", "Поиск индекса", "인덱스 찾기"),
        lore: super::tr(
            "Returns the first index or -1. The stricter `findIndex` takes a predicate instead of a value.",
            "Возвращает первый индекс или -1. Более строгий `findIndex` принимает предикат вместо значения.",
            "첫 인덱스 또는 -1을 돌려줍니다. 더 엄격한 `findIndex`는 값 대신 조건 함수를 받아요.",
        ),
        hint: super::tr(
            "Seven letters: index + Of.",
            "Семь букв: index + Of.",
            "일곱 글자, index + Of예요.",
        ),
    },
    Quest {
        id: "node-29-slice", chapter_id: "collections", number: 29, xp_reward: 25,
        answers: &[&["slice"]], placeholders: &[Some("slice")],
        code: &[
            r#"const letters = ["a", "b", "c", "d"];"#,
            r#"console.log(letters.{slot}(1, 3)); // ["b", "c"]"#,
        ],
        title: super::tr("A Window into the Array", "Окно в массив", "배열의 창"),
        concept: super::tr("Non-destructive slicing", "Срез без изменения", "원본을 바꾸지 않는 슬라이스"),
        lore: super::tr(
            "A slice copies a range and leaves the original alone. Its destructive cousin is `splice`.",
            "Срез копирует диапазон и не трогает исходник. Его разрушительный родственник — `splice`.",
            "슬라이스는 범위를 복사하고 원본을 그대로 둡니다. 파괴적인 사촌은 `splice`예요.",
        ),
        hint: super::tr(
            "Five letters, ends with «e».",
            "Пять букв, оканчивается на «e».",
            "다섯 글자, 'e'로 끝나요.",
        ),
    },
    Quest {
        id: "node-30-map", chapter_id: "collections", number: 30, xp_reward: 25,
        answers: &[&["map"]], placeholders: &[Some("map")],
        code: &[
            r#"const nums = [1, 2, 3];"#,
            r#"const doubled = nums.{slot}(n => n * 2);"#,
            r#"console.log(doubled); // [2, 4, 6]"#,
        ],
        title: super::tr("One Spell for Every Item", "Одно заклинание на каждый", "모두에게 같은 주문"),
        concept: super::tr("Transforming arrays", "Преобразование массивов", "배열 변환"),
        lore: super::tr(
            "Transform every element and get a new array of the same length. The original is untouched.",
            "Преобразуй каждый элемент и получи новый массив той же длины. Исходный не тронут.",
            "모든 원소를 변환해 같은 길이의 새 배열을 얻습니다. 원본은 그대로예요.",
        ),
        hint: super::tr(
            "Three letters: a chart of the world.",
            "Три буквы: карта мира.",
            "세 글자, 지도를 뜻하는 단어예요.",
        ),
    },
    Quest {
        id: "node-31-filter", chapter_id: "collections", number: 31, xp_reward: 25,
        answers: &[&["filter"]], placeholders: &[Some("filter")],
        code: &[
            r#"const nums = [1, 2, 3, 4];"#,
            r#"const evens = nums.{slot}(n => n % 2 === 0);"#,
            r#"console.log(evens); // [2, 4]"#,
        ],
        title: super::tr("The Sieve", "Сито", "체"),
        concept: super::tr("Keeping what matches", "Оставить подходящее", "조건에 맞는 것만 남기기"),
        lore: super::tr(
            "The predicate decides who stays. Everything else quietly leaves the new array.",
            "Предикат решает, кто остаётся. Всё остальное тихо покидает новый массив.",
            "조건이 누가 남을지 정합니다. 나머지는 조용히 새 배열에서 빠져요.",
        ),
        hint: super::tr(
            "Six letters: a sieve.",
            "Шесть букв: сито.",
            "여섯 글자, 여과기예요.",
        ),
    },
    Quest {
        id: "node-32-reduce", chapter_id: "collections", number: 32, xp_reward: 25,
        answers: &[&["reduce"]], placeholders: &[Some("reduce")],
        code: &[
            r#"const nums = [1, 2, 3];"#,
            r#"const sum = nums.{slot}((a, b) => a + b, 0);"#,
            r#"console.log(sum); // 6"#,
        ],
        title: super::tr("Collapse into One", "Свернуть в одно", "하나로 접기"),
        concept: super::tr("Folding an array", "Свёртка массива", "배열 접기"),
        lore: super::tr(
            "An accumulator and one element at a time. The second argument is the seed — always pass it.",
            "Аккумулятор и по одному элементу за раз. Второй аргумент — начальное значение; всегда передавай его.",
            "누산기와 한 번에 하나의 원소. 두 번째 인자는 시작값이니 항상 넘기세요.",
        ),
        hint: super::tr(
            "Six letters: to bring down to one.",
            "Шесть букв: свести к одному.",
            "여섯 글자, 하나로 줄이는 메서드예요.",
        ),
    },
    Quest {
        id: "node-33-spread", chapter_id: "collections", number: 33, xp_reward: 25,
        answers: &[&["..."]], placeholders: &[Some("...")],
        code: &[
            r#"const fire = ["fire"];"#,
            r#"const ice = ["ice"];"#,
            r#"const all = [{slot}fire, ...ice];"#,
            r#"console.log(all); // ["fire", "ice"]"#,
        ],
        title: super::tr("Unpacking the Bundle", "Распаковка свёртка", "묶음 풀기"),
        concept: super::tr("Spread syntax", "Синтаксис spread", "스프레드 문법"),
        lore: super::tr(
            "Three dots open an array and pour its elements into a new one — a shallow copy, not a deep clone.",
            "Три точки раскрывают массив и выливают его элементы в новый — поверхностная копия, не глубокий клон.",
            "점 세 개가 배열을 열어 원소를 새 배열에 쏟아붓습니다. 깊은 복사가 아니라 얕은 복사예요.",
        ),
        hint: super::tr(
            "Three characters: three dots.",
            "Три символа: три точки.",
            "세 글자, 점 세 개예요.",
        ),
    },
    Quest {
        id: "node-34-object-keys", chapter_id: "collections", number: 34, xp_reward: 25,
        answers: &[&["keys"]], placeholders: &[Some("keys")],
        code: &[
            r#"const bag = { coins: 10, gems: 3 };"#,
            r#"console.log(Object.{slot}(bag)); // ["coins", "gems"]"#,
        ],
        title: super::tr("Reading the Labels", "Читаем ярлыки", "이름표 읽기"),
        concept: super::tr("Object.keys", "Object.keys", "Object.keys"),
        lore: super::tr(
            "Objects are dictionaries with a prototype attached. This static method lists their own keys.",
            "Объекты — это словари с прикреплённым прототипом. Этот статический метод перечисляет собственные ключи.",
            "객체는 프로토타입이 붙은 딕셔너리예요. 이 정적 메서드가 자신의 키를 나열합니다.",
        ),
        hint: super::tr(
            "Four letters: the plural of «key».",
            "Четыре буквы: множественное число от «key».",
            "네 글자, 'key'의 복수형이에요.",
        ),
    },
    Quest {
        id: "node-35-destructuring", chapter_id: "collections", number: 35, xp_reward: 25,
        answers: &[&["="]], placeholders: &[Some("=")],
        code: &[
            r#"const bag = { coins: 10, gems: 3 };"#,
            r#"const { coins } {slot} bag;"#,
            r#"console.log(coins); // 10"#,
        ],
        title: super::tr("Taking What You Need", "Взять что нужно", "필요한 것만 꺼내기"),
        concept: super::tr("Object destructuring", "Деструктуризация объекта", "객체 구조 분해"),
        lore: super::tr(
            "The braces on the left mirror the object on the right. The assignment sign is still the assignment sign.",
            "Скобки слева повторяют объект справа. Знак присваивания остаётся знаком присваивания.",
            "왼쪽 중괄호가 오른쪽 객체를 그대로 비춥니다. 대입 기호는 여전히 대입 기호예요.",
        ),
        hint: super::tr(
            "One character: the assignment operator.",
            "Один символ: оператор присваивания.",
            "한 글자, 대입 연산자예요.",
        ),
    },
    Quest {
        id: "node-36-set", chapter_id: "collections", number: 36, xp_reward: 25,
        answers: &[&["Set"]], placeholders: &[Some("Set")],
        code: &[
            r#"const votes = ["a", "b", "a"];"#,
            r#"const unique = new {slot}(votes);"#,
            r#"console.log(unique.size); // 2"#,
        ],
        title: super::tr("Only One of Each", "Каждого по одному", "각각 하나씩만"),
        concept: super::tr("Sets and uniqueness", "Множества и уникальность", "집합과 유일성"),
        lore: super::tr(
            "A Set stores unique values in insertion order. It uses `size`, not `length`.",
            "Set хранит уникальные значения в порядке вставки. У него `size`, а не `length`.",
            "Set은 유일한 값을 삽입 순서로 저장합니다. `length`가 아니라 `size`를 씁니다.",
        ),
        hint: super::tr(
            "Three letters, capitalised: the collection of unique values.",
            "Три буквы с большой буквы: коллекция уникальных значений.",
            "대문자로 시작하는 세 글자, 유일한 값의 컬렉션이에요.",
        ),
    },

    // =====================================================================
    // Chapter 4 — The Callback Forge (37..=48)
    // =====================================================================
    Quest {
        id: "node-37-function", chapter_id: "functions", number: 37, xp_reward: 25,
        answers: &[&["function"]], placeholders: &[Some("function")],
        code: &[
            r#"{slot} greet(name) {"#,
            r#"  return "Hello, " + name;"#,
            r#"}"#,
        ],
        title: super::tr("Naming a Spell", "Имя для заклинания", "주문에 이름 붙이기"),
        concept: super::tr("Function declarations", "Объявления функций", "함수 선언"),
        lore: super::tr(
            "The oldest way to define behaviour. Declarations are hoisted, so they can be called before they appear.",
            "Древнейший способ определить поведение. Объявления поднимаются, поэтому их можно вызвать до появления в коде.",
            "행동을 정의하는 가장 오래된 방법입니다. 선언은 호이스팅되어 코드보다 먼저 호출할 수 있어요.",
        ),
        hint: super::tr(
            "Eight letters, then the name and parentheses.",
            "Восемь букв, затем имя и скобки.",
            "여덟 글자 뒤에 이름과 괄호가 옵니다.",
        ),
    },
    Quest {
        id: "node-38-return", chapter_id: "functions", number: 38, xp_reward: 25,
        answers: &[&["return"]], placeholders: &[Some("return")],
        code: &[
            r#"function double(n) {"#,
            r#"  {slot} n * 2;"#,
            r#"}"#,
        ],
        title: super::tr("Handing Back the Result", "Вернуть результат", "결과 돌려주기"),
        concept: super::tr("Returning values", "Возврат значений", "값 반환"),
        lore: super::tr(
            "Without it a function answers `undefined`. The keyword also ends the call immediately.",
            "Без него функция отвечает `undefined`. Ключевое слово ещё и немедленно завершает вызов.",
            "없으면 함수는 `undefined`를 답합니다. 이 키워드는 호출도 즉시 끝내요.",
        ),
        hint: super::tr(
            "Six letters: to give a value back.",
            "Шесть букв: отдать значение обратно.",
            "여섯 글자, 값을 돌려주는 명령이에요.",
        ),
    },
    Quest {
        id: "node-39-arrow", chapter_id: "functions", number: 39, xp_reward: 25,
        answers: &[&["=>"]], placeholders: &[Some("=>")],
        code: &[
            r#"const double = n {slot} n * 2;"#,
            r#"console.log(double(21)); // 42"#,
        ],
        title: super::tr("The Arrow", "Стрела", "화살표"),
        concept: super::tr("Arrow functions", "Стрелочные функции", "화살표 함수"),
        lore: super::tr(
            "Two characters replace the whole `function` keyword for small expressions. They also inherit `this`.",
            "Два символа заменяют всё слово `function` для маленьких выражений. Они ещё и наследуют `this`.",
            "두 글자가 작은 식에서 `function` 키워드 전체를 대신합니다. `this`도 상속해요.",
        ),
        hint: super::tr(
            "An equals sign and a greater-than sign.",
            "Знак равенства и знак больше.",
            "등호와 크다 기호예요.",
        ),
    },
    Quest {
        id: "node-40-default", chapter_id: "functions", number: 40, xp_reward: 25,
        answers: &[&["="]], placeholders: &[Some("=")],
        code: &[
            r#"function greet(name, greeting {slot} "Hello") {"#,
            r#"  return greeting + ", " + name;"#,
            r#"}"#,
            r#"console.log(greet("Ferris")); // "Hello, Ferris""#,
        ],
        title: super::tr("A Kind Default", "Доброе значение по умолчанию", "친절한 기본값"),
        concept: super::tr("Default parameters", "Параметры по умолчанию", "기본 매개변수"),
        lore: super::tr(
            "Give a parameter a fallback and callers may omit it. The default is used only for `undefined`.",
            "Дай параметру запасное значение, и вызывающий может его опустить. Значение по умолчанию применяется только к `undefined`.",
            "매개변수에 기본값을 주면 호출자가 생략할 수 있어요. 기본값은 `undefined`일 때만 쓰입니다.",
        ),
        hint: super::tr(
            "One character: the assignment sign.",
            "Один символ: знак присваивания.",
            "한 글자, 대입 기호예요.",
        ),
    },
    Quest {
        id: "node-41-rest", chapter_id: "functions", number: 41, xp_reward: 25,
        answers: &[&["..."]], placeholders: &[Some("...")],
        code: &[
            r#"function total({slot}numbers) {"#,
            r#"  return numbers.reduce((a, b) => a + b, 0);"#,
            r#"}"#,
            r#"console.log(total(1, 2, 3)); // 6"#,
        ],
        title: super::tr("Any Number of Gifts", "Сколько угодно даров", "몇 개든 받는 선물"),
        concept: super::tr("Rest parameters", "Rest-параметры", "나머지 매개변수"),
        lore: super::tr(
            "Three dots gather every remaining argument into a real array — unlike the old `arguments` object.",
            "Три точки собирают все оставшиеся аргументы в настоящий массив — в отличие от старого объекта `arguments`.",
            "점 세 개가 남은 인자를 진짜 배열로 모읍니다. 옛 `arguments` 객체와 달라요.",
        ),
        hint: super::tr(
            "Three characters: the same dots as spread.",
            "Три символа: те же точки, что и в spread.",
            "세 글자, 스프레드와 같은 점 세 개예요.",
        ),
    },
    Quest {
        id: "node-42-callback", chapter_id: "functions", number: 42, xp_reward: 25,
        answers: &[&["callback"]], placeholders: &[Some("callback")],
        code: &[
            r#"function run({slot}) {"#,
            r#"  {slot}();"#,
            r#"}"#,
            r#"run(() => console.log("done"));"#,
        ],
        title: super::tr("A Function as an Argument", "Функция как аргумент", "인자로서의 함수"),
        concept: super::tr("Callbacks", "Колбэки", "콜백"),
        lore: super::tr(
            "Pass behaviour into a function and it will call it when the time is right. This is the oldest async idiom in JavaScript.",
            "Передай поведение в функцию, и она вызовет его, когда придёт время. Древнейшая асинхронная идиома JavaScript.",
            "행동을 함수에 넘기면 적절한 때에 호출합니다. JavaScript에서 가장 오래된 비동기 관용구예요.",
        ),
        hint: super::tr(
            "Eight letters: the function you hand over to be called later.",
            "Восемь букв: функция, которую передают, чтобы вызвали позже.",
            "여덟 글자, 나중에 호출되도록 넘기는 함수예요.",
        ),
    },
    Quest {
        id: "node-43-arguments", chapter_id: "functions", number: 43, xp_reward: 25,
        answers: &[&["length"]], placeholders: &[Some("length")],
        code: &[
            r#"function count() {"#,
            r#"  return arguments.{slot};"#,
            r#"}"#,
            r#"console.log(count(1, 2, 3)); // 3"#,
        ],
        title: super::tr("How Many Arrived?", "Сколько пришло?", "몇 개 왔나요?"),
        concept: super::tr("The arguments object", "Объект arguments", "arguments 객체"),
        lore: super::tr(
            "Before rest parameters, `arguments` was the only way to see extra values. It is array-like, not an array.",
            "До rest-параметров `arguments` был единственным способом увидеть лишние значения. Он «как массив», но не массив.",
            "나머지 매개변수 이전에는 `arguments`만이 여분 값을 볼 수 있었어요. 배열 같지만 배열은 아닙니다.",
        ),
        hint: super::tr(
            "Six letters: the count property.",
            "Шесть букв: свойство количества.",
            "여섯 글자, 개수를 나타내는 속성이에요.",
        ),
    },
    Quest {
        id: "node-44-recursion", chapter_id: "functions", number: 44, xp_reward: 25,
        answers: &[&["-"]], placeholders: &[Some("-")],
        code: &[
            r#"function factorial(n) {"#,
            r#"  if (n <= 1) return 1;"#,
            r#"  return n * factorial(n {slot} 1);"#,
            r#"}"#,
        ],
        title: super::tr("The Mirror in the Mirror", "Зеркало в зеркале", "거울 속의 거울"),
        concept: super::tr("Recursion", "Рекурсия", "재귀"),
        lore: super::tr(
            "Each call must move strictly closer to the base case. Here, «closer» means one less.",
            "Каждый вызов должен строго приближаться к базовому случаю. Здесь «ближе» значит на единицу меньше.",
            "각 호출은 기저 조건에 엄격히 가까워져야 해요. 여기서 '가깝다'는 1만큼 작다는 뜻입니다.",
        ),
        hint: super::tr(
            "One character: subtraction.",
            "Один символ: вычитание.",
            "한 글자, 빼기예요.",
        ),
    },
    Quest {
        id: "node-45-foreach", chapter_id: "functions", number: 45, xp_reward: 25,
        answers: &[&["forEach"]], placeholders: &[Some("forEach")],
        code: &[
            r#"const spells = ["fire", "ice"];"#,
            r#"const result = spells.{slot}(spell => console.log(spell));"#,
            r#"console.log(result); // undefined"#,
        ],
        title: super::tr("For Each, Do This", "Для каждого сделай это", "각각에 대해 이것을"),
        concept: super::tr("Iterating with a callback", "Обход через колбэк", "콜백으로 순회"),
        lore: super::tr(
            "It runs the callback for every element and returns nothing — so do not chain it.",
            "Он вызывает колбэк для каждого элемента и ничего не возвращает — поэтому не строй на нём цепочку.",
            "모든 원소에 콜백을 실행하고 아무것도 돌려주지 않아요. 그래서 체이닝하면 안 됩니다.",
        ),
        hint: super::tr(
            "Seven letters: for + Each.",
            "Семь букв: for + Each.",
            "일곱 글자, for + Each예요.",
        ),
    },
    Quest {
        id: "node-46-bind", chapter_id: "functions", number: 46, xp_reward: 25,
        answers: &[&["bind"]], placeholders: &[Some("bind")],
        code: &[
            r#"function greet(greeting, name) {"#,
            r#"  return greeting + ", " + name;"#,
            r#"}"#,
            r#"const hi = greet.{slot}(null, "Hi");"#,
            r#"console.log(hi("Ferris")); // "Hi, Ferris""#,
        ],
        title: super::tr("Locking the Context", "Зафиксировать контекст", "문맥 고정하기"),
        concept: super::tr("bind and partial application", "bind и частичное применение", "bind와 부분 적용"),
        lore: super::tr(
            "It returns a new function with `this` and some arguments already fixed. The original stays untouched.",
            "Возвращает новую функцию с уже зафиксированными `this` и частью аргументов. Исходная не меняется.",
            "`this`와 일부 인자를 미리 고정한 새 함수를 돌려줍니다. 원본은 그대로예요.",
        ),
        hint: super::tr(
            "Four letters: to tie a function to a context.",
            "Четыре буквы: привязать функцию к контексту.",
            "네 글자, 함수를 문맥에 묶는 메서드예요.",
        ),
    },
    Quest {
        id: "node-47-iife", chapter_id: "functions", number: 47, xp_reward: 25,
        answers: &[&["function"]], placeholders: &[Some("function")],
        code: &[
            r#"({slot} () {"#,
            r#"  console.log("runs immediately");"#,
            r#"})();"#,
        ],
        title: super::tr("Run It Right Now", "Запустить прямо сейчас", "지금 바로 실행"),
        concept: super::tr("Immediately invoked expressions", "Немедленно вызываемые выражения", "즉시 실행 함수"),
        lore: super::tr(
            "Parentheses around a function turn it into an expression, and the trailing pair calls it at once.",
            "Скобки вокруг функции превращают её в выражение, а пара в конце вызывает её сразу.",
            "함수를 괄호로 감싸면 식이 되고, 뒤의 괄호 쌍이 즉시 호출합니다.",
        ),
        hint: super::tr(
            "The keyword that starts a classic function expression.",
            "Ключевое слово, с которого начинается классическое функциональное выражение.",
            "고전적인 함수 표현식을 시작하는 키워드예요.",
        ),
    },
    Quest {
        id: "node-48-freeze", chapter_id: "functions", number: 48, xp_reward: 25,
        answers: &[&["freeze"]], placeholders: &[Some("freeze")],
        code: &[
            r#"const config = { debug: false };"#,
            r#"Object.{slot}(config);"#,
            r#"config.debug = true; // silently ignored"#,
        ],
        title: super::tr("Sealing the Box", "Запечатать коробку", "상자 봉인하기"),
        concept: super::tr("Immutability with Object.freeze", "Неизменяемость через Object.freeze", "Object.freeze로 불변성"),
        lore: super::tr(
            "It is shallow and silent in sloppy mode, but it turns accidental mutation into a visible mistake.",
            "Он поверхностный и молчаливый в нестрогом режиме, но превращает случайную мутацию в заметную ошибку.",
            "얕고 비엄격 모드에서는 조용하지만, 우발적 변경을 눈에 띄는 실수로 바꿔 줍니다.",
        ),
        hint: super::tr(
            "Six letters: to make an object read-only.",
            "Шесть букв: сделать объект только для чтения.",
            "여섯 글자, 객체를 읽기 전용으로 만드는 메서드예요.",
        ),
    },

    // =====================================================================
    // Chapter 5 — Tides of Async (49..=60)
    // =====================================================================
    Quest {
        id: "node-49-promise", chapter_id: "async", number: 49, xp_reward: 25,
        answers: &[&["Promise"]], placeholders: &[Some("Promise")],
        code: &[
            r#"const p = new {slot}((resolve) => resolve(42));"#,
            r#"p.then(value => console.log(value)); // 42"#,
        ],
        title: super::tr("A Value That Is Not Here Yet", "Значение, которого ещё нет", "아직 오지 않은 값"),
        concept: super::tr("Promises", "Промисы", "프로미스"),
        lore: super::tr(
            "A promise is a receipt for a future value. It is either pending, fulfilled or rejected — never both.",
            "Промис — квитанция на будущее значение. Он либо ожидает, либо исполнен, либо отклонён — и никогда оба сразу.",
            "프로미스는 미래 값의 영수증이에요. 대기, 이행, 거부 중 하나이고 둘 다일 수는 없습니다.",
        ),
        hint: super::tr(
            "Seven letters, capitalised: the wrapper around an async result.",
            "Семь букв с большой буквы: обёртка вокруг асинхронного результата.",
            "대문자로 시작하는 일곱 글자, 비동기 결과의 래퍼예요.",
        ),
    },
    Quest {
        id: "node-50-then", chapter_id: "async", number: 50, xp_reward: 25,
        answers: &[&["then"]], placeholders: &[Some("then")],
        code: &[
            r#"loadUser().{slot}(user => {"#,
            r#"  console.log(user.name);"#,
            r#"});"#,
        ],
        title: super::tr("And Then What?", "И что потом?", "그다음엔?"),
        concept: super::tr("Chaining with then", "Цепочки через then", "then으로 연결하기"),
        lore: super::tr(
            "This method registers what to do when the value arrives. It returns a new promise, so chains stay flat.",
            "Этот метод регистрирует, что делать, когда значение придёт. Он возвращает новый промис, поэтому цепочки остаются плоскими.",
            "값이 도착했을 때 할 일을 등록합니다. 새 프로미스를 돌려주므로 체인이 평평하게 유지돼요.",
        ),
        hint: super::tr(
            "Four letters: «at that time».",
            "Четыре буквы: «затем».",
            "네 글자, '그때'라는 뜻이에요.",
        ),
    },
    Quest {
        id: "node-51-catch", chapter_id: "async", number: 51, xp_reward: 25,
        answers: &[&["catch"]], placeholders: &[Some("catch")],
        code: &[
            r#"loadUser().{slot}(err => {"#,
            r#"  console.error("failed:", err.message);"#,
            r#"});"#,
        ],
        title: super::tr("The Catch Clause", "Статья о поимке", "붙잡는 조항"),
        concept: super::tr("Handling rejections", "Обработка отказов", "거부 처리"),
        lore: super::tr(
            "A rejected promise is not an exception until something observes it. This method observes it.",
            "Отклонённый промис не становится исключением, пока кто-то его не заметит. Этот метод его замечает.",
            "거부된 프로미스는 누군가 관찰하기 전까지 예외가 아닙니다. 이 메서드가 관찰해요.",
        ),
        hint: super::tr(
            "Five letters: to seize a falling promise.",
            "Пять букв: поймать падающий промис.",
            "다섯 글자, 떨어지는 프로미스를 붙잡는 메서드예요.",
        ),
    },
    Quest {
        id: "node-52-async", chapter_id: "async", number: 52, xp_reward: 25,
        answers: &[&["async"]], placeholders: &[Some("async")],
        code: &[
            r#"{slot} function load() {"#,
            r#"  return 42;"#,
            r#"}"#,
            r#"load().then(console.log); // 42"#,
        ],
        title: super::tr("Marking the Function", "Пометить функцию", "함수에 표시하기"),
        concept: super::tr("async functions", "Асинхронные функции", "async 함수"),
        lore: super::tr(
            "One keyword wraps the return value in a promise automatically — even a plain number.",
            "Одно слово автоматически оборачивает возвращаемое значение в промис — даже обычное число.",
            "키워드 하나가 반환값을 자동으로 프로미스로 감쌉니다. 평범한 숫자조차요.",
        ),
        hint: super::tr(
            "Five letters: the opposite of «sync».",
            "Пять букв: противоположность «sync».",
            "다섯 글자, 'sync'의 반대예요.",
        ),
    },
    Quest {
        id: "node-53-await", chapter_id: "async", number: 53, xp_reward: 25,
        answers: &[&["await"]], placeholders: &[Some("await")],
        code: &[
            r#"async function load() {"#,
            r#"  const data = {slot} fetch(url);"#,
            r#"  return data.json();"#,
            r#"}"#,
        ],
        title: super::tr("Waiting Without Blocking", "Ждать, не блокируя", "막지 않고 기다리기"),
        concept: super::tr("await inside async", "await внутри async", "async 안의 await"),
        lore: super::tr(
            "It pauses this function, not the thread. The event loop keeps serving other work meanwhile.",
            "Он приостанавливает эту функцию, а не поток. Event Loop тем временем продолжает обслуживать другую работу.",
            "이 함수만 멈추고 스레드는 멈추지 않아요. 그동안 이벤트 루프는 다른 일을 계속 처리합니다.",
        ),
        hint: super::tr(
            "Five letters: to wait for a promise to settle.",
            "Пять букв: дождаться, пока промис завершится.",
            "다섯 글자, 프로미스가 끝나기를 기다리는 키워드예요.",
        ),
    },
    Quest {
        id: "node-54-try", chapter_id: "async", number: 54, xp_reward: 25,
        answers: &[&["try"]], placeholders: &[Some("try")],
        code: &[
            r#"async function load() {"#,
            r#"  {slot} {"#,
            r#"    return await fetch(url);"#,
            r#"  } catch (err) {"#,
            r#"    console.error(err);"#,
            r#"  }"#,
            r#"}"#,
        ],
        title: super::tr("The Guarded Gate", "Охраняемые врата", "지켜진 문"),
        concept: super::tr("try/catch with await", "try/catch с await", "await와 try/catch"),
        lore: super::tr(
            "With `await`, a rejected promise becomes a normal catchable exception. That is the whole point of async/await.",
            "С `await` отклонённый промис становится обычным перехватываемым исключением. В этом весь смысл async/await.",
            "`await`를 쓰면 거부된 프로미스가 평범한 catch 가능 예외가 됩니다. async/await의 핵심이죠.",
        ),
        hint: super::tr(
            "Three letters: «attempt this».",
            "Три буквы: «попробуй это».",
            "세 글자, '시도해 봐'예요.",
        ),
    },
    Quest {
        id: "node-55-settimeout", chapter_id: "async", number: 55, xp_reward: 25,
        answers: &[&["setTimeout"]], placeholders: &[Some("setTimeout")],
        code: &[
            r#"{slot}(() => {"#,
            r#"  console.log("tick");"#,
            r#"}, 1000);"#,
        ],
        title: super::tr("Schedule a Tick", "Запланировать тик", "틱 예약하기"),
        concept: super::tr("Timers", "Таймеры", "타이머"),
        lore: super::tr(
            "It does not sleep the thread; it asks the runtime to call you later. The delay is a minimum, not a promise.",
            "Он не усыпляет поток, а просит рантайм вызвать тебя позже. Задержка — минимум, а не обещание.",
            "스레드를 재우지 않고 런타임에 나중에 불러 달라고 요청합니다. 지연은 최소값이지 약속이 아니에요.",
        ),
        hint: super::tr(
            "Ten letters: set + Timeout.",
            "Десять букв: set + Timeout.",
            "열 글자, set + Timeout이에요.",
        ),
    },
    Quest {
        id: "node-56-promise-all", chapter_id: "async", number: 56, xp_reward: 25,
        answers: &[&["Promise"]], placeholders: &[Some("Promise")],
        code: &[
            r#"const [user, bag] = await {slot}.all([loadUser(), loadBag()]);"#,
        ],
        title: super::tr("All at Once", "Всё сразу", "한꺼번에"),
        concept: super::tr("Parallel awaiting", "Параллельное ожидание", "병렬 대기"),
        lore: super::tr(
            "Sequential awaits waste time when the tasks are independent. This static method starts them together.",
            "Последовательные await тратят время, когда задачи независимы. Этот статический метод запускает их вместе.",
            "독립적인 작업을 순서대로 await하면 시간이 낭비됩니다. 이 정적 메서드는 함께 시작해요.",
        ),
        hint: super::tr(
            "The same seven-letter class, used as a namespace.",
            "Тот же класс из семи букв, использованный как пространство имён.",
            "같은 일곱 글자 클래스를 네임스페이스로 씁니다.",
        ),
    },
    Quest {
        id: "node-57-promise-race", chapter_id: "async", number: 57, xp_reward: 25,
        answers: &[&["race"]], placeholders: &[Some("race")],
        code: &[
            r#"const first = await Promise.{slot}([fast(), slow()]);"#,
            r#"console.log(first);"#,
        ],
        title: super::tr("Whoever Answers First", "Кто ответит первым", "먼저 답하는 쪽"),
        concept: super::tr("Racing promises", "Гонка промисов", "프로미스 경주"),
        lore: super::tr(
            "It settles with the first promise to settle — fulfilled or rejected. Useful for timeouts.",
            "Он завершается первым завершившимся промисом — исполненным или отклонённым. Полезно для таймаутов.",
            "가장 먼저 끝난 프로미스로 확정됩니다. 이행이든 거부든요. 타임아웃에 유용합니다.",
        ),
        hint: super::tr(
            "Four letters: a competition.",
            "Четыре буквы: соревнование.",
            "네 글자, 경주를 뜻해요.",
        ),
    },
    Quest {
        id: "node-58-finally", chapter_id: "async", number: 58, xp_reward: 25,
        answers: &[&["finally"]], placeholders: &[Some("finally")],
        code: &[
            r#"loadUser().{slot}(() => {"#,
            r#"  console.log("cleanup");"#,
            r#"});"#,
        ],
        title: super::tr("Whatever Happens", "Что бы ни случилось", "무슨 일이 있어도"),
        concept: super::tr("Cleanup that always runs", "Очистка, которая всегда выполняется", "항상 실행되는 정리"),
        lore: super::tr(
            "It runs after fulfillment and after rejection alike, and passes the result through untouched.",
            "Он выполняется и после исполнения, и после отказа, и пропускает результат дальше нетронутым.",
            "이행 후에도 거부 후에도 실행되고, 결과는 그대로 통과시킵니다.",
        ),
        hint: super::tr(
            "Seven letters: «in the end, no matter what».",
            "Семь букв: «в конце, что бы ни было».",
            "일곱 글자, '무슨 일이 있어도 결국'이에요.",
        ),
    },
    Quest {
        id: "node-59-nexttick", chapter_id: "async", number: 59, xp_reward: 25,
        answers: &[&["process"]], placeholders: &[Some("process")],
        code: &[
            r#"{slot}.nextTick(() => console.log("microtask"));"#,
            r#"console.log("sync");"#,
            r#"// sync, then microtask"#,
        ],
        title: super::tr("Before the Next Tick", "До следующего тика", "다음 틱 전에"),
        concept: super::tr("Microtasks and process.nextTick", "Микрозадачи и process.nextTick", "마이크로태스크와 process.nextTick"),
        lore: super::tr(
            "Microtasks run after the current operation, before timers. The global object that schedules them is not `window` here.",
            "Микрозадачи выполняются после текущей операции, до таймеров. Глобальный объект, который их планирует, здесь не `window`.",
            "마이크로태스크는 현재 작업 뒤, 타이머 앞에서 실행됩니다. 이를 예약하는 전역 객체는 여기서 `window`가 아니에요.",
        ),
        hint: super::tr(
            "Seven letters: the Node.js global object.",
            "Семь букв: глобальный объект Node.js.",
            "일곱 글자, Node.js의 전역 객체예요.",
        ),
    },
    Quest {
        id: "node-60-fetch", chapter_id: "async", number: 60, xp_reward: 25,
        answers: &[&["fetch"]], placeholders: &[Some("fetch")],
        code: &[
            r#"const res = await {slot}("https://example.com/data.json");"#,
            r#"const data = await res.json();"#,
        ],
        title: super::tr("Asking the World", "Спросить у мира", "세상에 묻기"),
        concept: super::tr("HTTP requests with fetch", "HTTP-запросы через fetch", "fetch로 HTTP 요청"),
        lore: super::tr(
            "It returns a promise for a response. Note that HTTP 404 does not reject — you must check `res.ok`.",
            "Возвращает промис ответа. Обрати внимание: HTTP 404 не отклоняет промис — нужно проверять `res.ok`.",
            "응답에 대한 프로미스를 돌려줍니다. HTTP 404는 거부하지 않으니 `res.ok`를 확인해야 해요.",
        ),
        hint: super::tr(
            "Five letters: to go and get something.",
            "Пять букв: пойти и принести.",
            "다섯 글자, 가져오라는 뜻이에요.",
        ),
    },

    // =====================================================================
    // Chapter 6 — The Package Bazaar (61..=72)
    // =====================================================================
    Quest {
        id: "node-61-require", chapter_id: "modules", number: 61, xp_reward: 25,
        answers: &[&["require"]], placeholders: &[Some("require")],
        code: &[
            r#"const fs = {slot}("node:fs");"#,
            r#"console.log(typeof fs.readFile); // "function""#,
        ],
        title: super::tr("Opening the Door", "Открыть дверь", "문 열기"),
        concept: super::tr("CommonJS modules", "Модули CommonJS", "CommonJS 모듈"),
        lore: super::tr(
            "CommonJS loads modules synchronously and hands you the exported value. It is still the default in `.cjs` files.",
            "CommonJS загружает модули синхронно и отдаёт экспортированное значение. Он всё ещё по умолчанию в `.cjs`.",
            "CommonJS는 모듈을 동기적으로 불러와 내보낸 값을 건넵니다. 아직도 `.cjs`의 기본값이에요.",
        ),
        hint: super::tr(
            "Seven letters: to ask for a module.",
            "Семь букв: запросить модуль.",
            "일곱 글자, 모듈을 요청하는 함수예요.",
        ),
    },
    Quest {
        id: "node-62-module-exports", chapter_id: "modules", number: 62, xp_reward: 25,
        answers: &[&["module"]], placeholders: &[Some("module")],
        code: &[
            r#"function greet(name) {"#,
            r#"  return "Hello, " + name;"#,
            r#"}"#,
            r#"{slot}.exports = greet;"#,
        ],
        title: super::tr("What Visitors May See", "Что видят гости", "방문자가 볼 수 있는 것"),
        concept: super::tr("module.exports", "module.exports", "module.exports"),
        lore: super::tr(
            "Each CommonJS file gets its own `exports` object. Reassigning it replaces the whole public surface.",
            "Каждый файл CommonJS получает собственный объект `exports`. Переприсваивание заменяет всю публичную поверхность.",
            "각 CommonJS 파일은 자기 `exports` 객체를 받습니다. 다시 대입하면 공개 표면 전체가 바뀝니다.",
        ),
        hint: super::tr(
            "Six letters: the current file as an object.",
            "Шесть букв: текущий файл как объект.",
            "여섯 글자, 현재 파일을 뜻하는 객체예요.",
        ),
    },
    Quest {
        id: "node-63-import", chapter_id: "modules", number: 63, xp_reward: 25,
        answers: &[&["import"]], placeholders: &[Some("import")],
        code: &[
            r#"{slot} fs from "node:fs";"#,
            r#"console.log(typeof fs.readFile);"#,
        ],
        title: super::tr("The Modern Door", "Современная дверь", "현대적인 문"),
        concept: super::tr("ES modules", "ES-модули", "ES 모듈"),
        lore: super::tr(
            "ESM is the standard module system. It is static, so bundlers can see the whole graph before anything runs.",
            "ESM — стандартная система модулей. Она статическая, поэтому сборщики видят весь граф до запуска.",
            "ESM은 표준 모듈 시스템입니다. 정적이라 번들러가 실행 전에 전체 그래프를 볼 수 있어요.",
        ),
        hint: super::tr(
            "Six letters, the ESM counterpart of require.",
            "Шесть букв, ESM-аналог require.",
            "여섯 글자, require의 ESM 대응물이에요.",
        ),
    },
    Quest {
        id: "node-64-export", chapter_id: "modules", number: 64, xp_reward: 25,
        answers: &[&["export"]], placeholders: &[Some("export")],
        code: &[
            r#"{slot} function greet(name) {"#,
            r#"  return "Hello, " + name;"#,
            r#"}"#,
        ],
        title: super::tr("Putting It on the Shelf", "Выставить на полку", "선반에 올리기"),
        concept: super::tr("Named exports", "Именованные экспорты", "이름 있는 내보내기"),
        lore: super::tr(
            "A named export keeps its own name on the other side. `import { greet }` will find exactly this one.",
            "Именованный экспорт сохраняет своё имя на другой стороне. `import { greet }` найдёт именно его.",
            "이름 있는 내보내기는 반대편에서도 자기 이름을 유지합니다. `import { greet }`가 정확히 이것을 찾아요.",
        ),
        hint: super::tr(
            "Six letters: the opposite of import.",
            "Шесть букв: противоположность import.",
            "여섯 글자, import의 반대예요.",
        ),
    },
    Quest {
        id: "node-65-default", chapter_id: "modules", number: 65, xp_reward: 25,
        answers: &[&["default"]], placeholders: &[Some("default")],
        code: &[
            r#"export {slot} greet;"#,
            r#"// import greet from "./greet.js";"#,
        ],
        title: super::tr("The One Main Export", "Главный экспорт", "대표 내보내기"),
        concept: super::tr("Default exports", "Экспорты по умолчанию", "기본 내보내기"),
        lore: super::tr(
            "A module may have exactly one default export, and the importer may name it whatever it likes.",
            "У модуля может быть ровно один экспорт по умолчанию, и импортирующий может назвать его как угодно.",
            "모듈에는 기본 내보내기가 정확히 하나 있을 수 있고, 가져오는 쪽은 원하는 이름을 붙일 수 있어요.",
        ),
        hint: super::tr(
            "Seven letters: what happens when nothing else is specified.",
            "Семь букв: то, что используется, когда не указано иное.",
            "일곱 글자, 따로 지정하지 않았을 때 쓰이는 것이에요.",
        ),
    },
    Quest {
        id: "node-66-package-json", chapter_id: "modules", number: 66, xp_reward: 25,
        answers: &[&["name"]], placeholders: &[Some("name")],
        code: &[
            r#"const pkg = require("./package.json");"#,
            r#"console.log(pkg.{slot}); // "ferris-garden""#,
        ],
        title: super::tr("The Identity Card", "Удостоверение проекта", "프로젝트 신분증"),
        concept: super::tr("package.json fields", "Поля package.json", "package.json 필드"),
        lore: super::tr(
            "Every npm project carries a manifest. The first field every tool reads is the package's own name.",
            "У каждого npm-проекта есть манифест. Первое поле, которое читают все инструменты, — имя пакета.",
            "모든 npm 프로젝트에는 매니페스트가 있어요. 모든 도구가 가장 먼저 읽는 필드는 패키지 이름입니다.",
        ),
        hint: super::tr(
            "Four letters: what you call the package.",
            "Четыре буквы: как называется пакет.",
            "네 글자, 패키지의 이름이에요.",
        ),
    },
    Quest {
        id: "node-67-json-parse", chapter_id: "modules", number: 67, xp_reward: 25,
        answers: &[&["parse"]], placeholders: &[Some("parse")],
        code: &[
            r#"const text = '{"coins": 10}';"#,
            r#"const bag = JSON.{slot}(text);"#,
            r#"console.log(bag.coins); // 10"#,
        ],
        title: super::tr("Reading the Ledger", "Читаем книгу учёта", "장부 읽기"),
        concept: super::tr("Parsing JSON", "Разбор JSON", "JSON 파싱"),
        lore: super::tr(
            "Text becomes an object. Malformed input throws `SyntaxError`, so wrap it when the source is untrusted.",
            "Текст становится объектом. Битый ввод бросает `SyntaxError`, поэтому оборачивай, если источник недоверенный.",
            "텍스트가 객체가 됩니다. 잘못된 입력은 `SyntaxError`를 던지니 신뢰할 수 없는 출처라면 감싸세요.",
        ),
        hint: super::tr(
            "Five letters: the opposite of stringify.",
            "Пять букв: противоположность stringify.",
            "다섯 글자, stringify의 반대예요.",
        ),
    },
    Quest {
        id: "node-68-path-join", chapter_id: "modules", number: 68, xp_reward: 25,
        answers: &[&["join"]], placeholders: &[Some("join")],
        code: &[
            r#"const path = require("node:path");"#,
            r#"const file = path.{slot}("data", "bag.json");"#,
            r#"console.log(file); // "data/bag.json""#,
        ],
        title: super::tr("Building a Path", "Собрать путь", "경로 만들기"),
        concept: super::tr("Cross-platform paths", "Кроссплатформенные пути", "크로스 플랫폼 경로"),
        lore: super::tr(
            "Do not concatenate paths with slashes by hand. This method knows the separator of the current platform.",
            "Не склеивай пути слэшами вручную. Этот метод знает разделитель текущей платформы.",
            "경로를 슬래시로 직접 이어 붙이지 마세요. 이 메서드는 현재 플랫폼의 구분자를 압니다.",
        ),
        hint: super::tr(
            "Four letters: to put the parts together.",
            "Четыре буквы: соединить части.",
            "네 글자, 조각을 합치는 메서드예요.",
        ),
    },
    Quest {
        id: "node-69-readfile", chapter_id: "modules", number: 69, xp_reward: 25,
        answers: &[&["readFile"]], placeholders: &[Some("readFile")],
        code: &[
            r#"const fs = require("node:fs");"#,
            r#"fs.{slot}("notes.txt", "utf8", (err, text) => {"#,
            r#"  if (err) throw err;"#,
            r#"  console.log(text);"#,
            r#"});"#,
        ],
        title: super::tr("Opening a File", "Открыть файл", "파일 열기"),
        concept: super::tr("Reading files asynchronously", "Асинхронное чтение файлов", "비동기 파일 읽기"),
        lore: super::tr(
            "The callback style is the oldest API in Node. Modern code prefers `fs/promises` and `await`.",
            "Стиль с колбэком — древнейший API в Node. Современный код предпочитает `fs/promises` и `await`.",
            "콜백 스타일은 Node에서 가장 오래된 API예요. 현대 코드는 `fs/promises`와 `await`를 선호합니다.",
        ),
        hint: super::tr(
            "Eight letters: read + File.",
            "Восемь букв: read + File.",
            "여덟 글자, read + File이에요.",
        ),
    },
    Quest {
        id: "node-70-env", chapter_id: "modules", number: 70, xp_reward: 25,
        answers: &[&["env"]], placeholders: &[Some("env")],
        code: &[
            r#"const port = process.{slot}.PORT || 3000;"#,
            r#"console.log(port);"#,
        ],
        title: super::tr("Configuration from Outside", "Конфигурация снаружи", "바깥에서 온 설정"),
        concept: super::tr("Environment variables", "Переменные окружения", "환경 변수"),
        lore: super::tr(
            "Secrets do not belong in code. The process object carries the environment as strings.",
            "Секретам не место в коде. Объект process несёт окружение строками.",
            "비밀은 코드에 두지 않아요. process 객체가 환경을 문자열로 담고 있습니다.",
        ),
        hint: super::tr(
            "Three letters: the environment of the process.",
            "Три буквы: окружение процесса.",
            "세 글자, 프로세스의 환경이에요.",
        ),
    },
    Quest {
        id: "node-71-dirname", chapter_id: "modules", number: 71, xp_reward: 25,
        answers: &[&["__dirname"]], placeholders: &[Some("__dirname")],
        code: &[
            r#"const path = require("node:path");"#,
            r#"console.log(path.join({slot}, "data"));"#,
        ],
        title: super::tr("Where Am I?", "Где я?", "나는 어디에 있나?"),
        concept: super::tr("The module directory", "Каталог модуля", "모듈 디렉터리"),
        lore: super::tr(
            "CommonJS exposes the directory of the current file. In ESM you would derive it from `import.meta.url`.",
            "CommonJS показывает каталог текущего файла. В ESM его получают из `import.meta.url`.",
            "CommonJS는 현재 파일의 디렉터리를 알려 줍니다. ESM에서는 `import.meta.url`로 구합니다.",
        ),
        hint: super::tr(
            "Nine characters with two leading underscores.",
            "Девять символов с двумя подчёркиваниями в начале.",
            "앞에 밑줄 두 개가 붙은 아홉 글자예요.",
        ),
    },
    Quest {
        id: "node-72-stringify", chapter_id: "modules", number: 72, xp_reward: 25,
        answers: &[&["stringify"]], placeholders: &[Some("stringify")],
        code: &[
            r#"const bag = { coins: 10 };"#,
            r#"const text = JSON.{slot}(bag);"#,
            r#"console.log(text); // {"coins":10}"#,
        ],
        title: super::tr("Writing It Down", "Записать это", "기록하기"),
        concept: super::tr("Serialising JSON", "Сериализация JSON", "JSON 직렬화"),
        lore: super::tr(
            "Objects become text. Functions and `undefined` disappear silently — JSON only knows data.",
            "Объекты становятся текстом. Функции и `undefined` молча исчезают — JSON знает только данные.",
            "객체가 텍스트가 됩니다. 함수와 `undefined`는 조용히 사라져요. JSON은 데이터만 알거든요.",
        ),
        hint: super::tr(
            "Nine letters: to turn a value into a JSON string.",
            "Девять букв: превратить значение в JSON-строку.",
            "아홉 글자, 값을 JSON 문자열로 만드는 메서드예요.",
        ),
    },

    // =====================================================================
    // Chapter 7 — Temple of Prototypes (73..=84)
    // =====================================================================
    Quest {
        id: "node-73-class", chapter_id: "oop", number: 73, xp_reward: 25,
        answers: &[&["class"]], placeholders: &[Some("class")],
        code: &[
            r#"{slot} Crab {"#,
            r#"  wave() { return "hello"; }"#,
            r#"}"#,
            r#"console.log(new Crab().wave());"#,
        ],
        title: super::tr("The First Blueprint", "Первый чертёж", "첫 설계도"),
        concept: super::tr("Class syntax", "Синтаксис классов", "클래스 문법"),
        lore: super::tr(
            "Classes are sugar over the prototype chain. Under the hood, methods still live on a shared object.",
            "Классы — сахар над цепочкой прототипов. Под капотом методы всё ещё живут в общем объекте.",
            "클래스는 프로토타입 체인 위의 설탕이에요. 내부적으로 메서드는 여전히 공유 객체에 있습니다.",
        ),
        hint: super::tr(
            "Five letters: a blueprint for objects.",
            "Пять букв: чертёж для объектов.",
            "다섯 글자, 객체의 설계도예요.",
        ),
    },
    Quest {
        id: "node-74-constructor", chapter_id: "oop", number: 74, xp_reward: 25,
        answers: &[&["constructor"]], placeholders: &[Some("constructor")],
        code: &[
            r#"class Crab {"#,
            r#"  {slot}(name) {"#,
            r#"    this.name = name;"#,
            r#"  }"#,
            r#"}"#,
        ],
        title: super::tr("The Birth Ritual", "Ритуал рождения", "탄생 의식"),
        concept: super::tr("Constructors", "Конструкторы", "생성자"),
        lore: super::tr(
            "This special method runs when `new` creates an instance. It cannot be called without `new`.",
            "Этот особый метод запускается, когда `new` создаёт экземпляр. Без `new` его вызвать нельзя.",
            "`new`가 인스턴스를 만들 때 실행되는 특별한 메서드예요. `new` 없이는 호출할 수 없습니다.",
        ),
        hint: super::tr(
            "Eleven letters: the method that builds an instance.",
            "Одиннадцать букв: метод, создающий экземпляр.",
            "열한 글자, 인스턴스를 만드는 메서드예요.",
        ),
    },
    Quest {
        id: "node-75-this", chapter_id: "oop", number: 75, xp_reward: 25,
        answers: &[&["this"]], placeholders: &[Some("this")],
        code: &[
            r#"class Crab {"#,
            r#"  constructor(name) {"#,
            r#"    {slot}.name = name;"#,
            r#"  }"#,
            r#"}"#,
        ],
        title: super::tr("This Very Object", "Именно этот объект", "바로 이 객체"),
        concept: super::tr("The this binding", "Привязка this", "this 바인딩"),
        lore: super::tr(
            "`this` is decided at call time, not at definition time — except in arrow functions, which inherit it.",
            "`this` определяется во время вызова, а не определения — кроме стрелочных функций, которые его наследуют.",
            "`this`는 정의가 아니라 호출 시점에 정해져요. 상속하는 화살표 함수는 예외입니다.",
        ),
        hint: super::tr(
            "Four letters: the current instance.",
            "Четыре буквы: текущий экземпляр.",
            "네 글자, 현재 인스턴스를 뜻해요.",
        ),
    },
    Quest {
        id: "node-76-static", chapter_id: "oop", number: 76, xp_reward: 25,
        answers: &[&["static"]], placeholders: &[Some("static")],
        code: &[
            r#"class Crab {"#,
            r#"  {slot} create() {"#,
            r#"    return new Crab();"#,
            r#"  }"#,
            r#"}"#,
            r#"console.log(Crab.create());"#,
        ],
        title: super::tr("Speaking for the Class", "Говорить за класс", "클래스를 대표하여"),
        concept: super::tr("Static methods", "Статические методы", "정적 메서드"),
        lore: super::tr(
            "A static method belongs to the class itself, not to instances. It is the natural home for factories.",
            "Статический метод принадлежит самому классу, а не экземплярам. Естественный дом для фабрик.",
            "정적 메서드는 인스턴스가 아니라 클래스 자체에 속합니다. 팩토리의 자연스러운 자리예요.",
        ),
        hint: super::tr(
            "Six letters: not moving, not per-instance.",
            "Шесть букв: неподвижный, не для экземпляра.",
            "여섯 글자, 움직이지 않는다는 뜻이에요.",
        ),
    },
    Quest {
        id: "node-77-extends", chapter_id: "oop", number: 77, xp_reward: 25,
        answers: &[&["extends"]], placeholders: &[Some("extends")],
        code: &[
            r#"class Crab {"#,
            r#"  wave() { return "hello"; }"#,
            r#"}"#,
            r#"class KingCrab {slot} Crab {}"#,
            r#"console.log(new KingCrab().wave());"#,
        ],
        title: super::tr("The Royal Bloodline", "Королевская кровь", "왕가의 혈통"),
        concept: super::tr("Inheritance", "Наследование", "상속"),
        lore: super::tr(
            "The subclass inherits the prototype of the parent. The keyword is longer than in most languages.",
            "Подкласс наследует прототип родителя. Ключевое слово длиннее, чем в большинстве языков.",
            "서브클래스는 부모의 프로토타입을 물려받습니다. 키워드가 대부분의 언어보다 길어요.",
        ),
        hint: super::tr(
            "Seven letters: to stretch the family line.",
            "Семь букв: продлить родословную.",
            "일곱 글자, 가계를 잇는다는 뜻이에요.",
        ),
    },
    Quest {
        id: "node-78-super", chapter_id: "oop", number: 78, xp_reward: 25,
        answers: &[&["super"]], placeholders: &[Some("super")],
        code: &[
            r#"class KingCrab extends Crab {"#,
            r#"  constructor(name) {"#,
            r#"    {slot}(name);"#,
            r#"    this.crown = true;"#,
            r#"  }"#,
            r#"}"#,
        ],
        title: super::tr("Calling the Ancestor", "Зов предка", "조상 부르기"),
        concept: super::tr("super", "super", "super"),
        lore: super::tr(
            "A subclass constructor must call the parent before touching `this`. This keyword does exactly that.",
            "Конструктор подкласса обязан вызвать родителя до обращения к `this`. Это слово делает именно это.",
            "서브클래스 생성자는 `this`를 만지기 전에 부모를 호출해야 합니다. 이 키워드가 그 일을 해요.",
        ),
        hint: super::tr(
            "Five letters: the parent, from below.",
            "Пять букв: родитель, если смотреть снизу.",
            "다섯 글자, 아래에서 본 부모예요.",
        ),
    },
    Quest {
        id: "node-79-getter", chapter_id: "oop", number: 79, xp_reward: 25,
        answers: &[&["get"]], placeholders: &[Some("get")],
        code: &[
            r#"class Crab {"#,
            r#"  constructor() { this._energy = 100; }"#,
            r#"  {slot} energy() { return this._energy; }"#,
            r#"}"#,
            r#"console.log(new Crab().energy); // 100"#,
        ],
        title: super::tr("A Method in Disguise", "Метод под маскировкой", "변장한 메서드"),
        concept: super::tr("Getters", "Геттеры", "게터"),
        lore: super::tr(
            "A getter is read like a property, without parentheses. It is still a function underneath.",
            "Геттер читается как свойство, без скобок. Под ним всё равно функция.",
            "게터는 괄호 없이 속성처럼 읽힙니다. 그래도 내부는 함수예요.",
        ),
        hint: super::tr(
            "Three letters: to obtain.",
            "Три буквы: получить.",
            "세 글자, 얻는다는 뜻이에요.",
        ),
    },
    Quest {
        id: "node-80-setter", chapter_id: "oop", number: 80, xp_reward: 25,
        answers: &[&["set"]], placeholders: &[Some("set")],
        code: &[
            r#"class Crab {"#,
            r#"  {slot} energy(value) {"#,
            r#"    if (value < 0) throw new Error("negative");"#,
            r#"    this._energy = value;"#,
            r#"  }"#,
            r#"}"#,
        ],
        title: super::tr("Guarding the Door", "Охранять дверь", "문을 지키기"),
        concept: super::tr("Setters and validation", "Сеттеры и валидация", "세터와 검증"),
        lore: super::tr(
            "A setter is the natural place for validation: every assignment passes through it.",
            "Сеттер — естественное место для валидации: каждое присваивание проходит через него.",
            "세터는 검증의 자연스러운 자리예요. 모든 대입이 이곳을 지납니다.",
        ),
        hint: super::tr(
            "Three letters: to assign through a method.",
            "Три буквы: присвоить через метод.",
            "세 글자, 메서드를 통해 대입한다는 뜻이에요.",
        ),
    },
    Quest {
        id: "node-81-private", chapter_id: "oop", number: 81, xp_reward: 25,
        answers: &[&["#"]], placeholders: &[Some("#")],
        code: &[
            r#"class Crab {"#,
            r#"  {slot}energy = 100;"#,
            r#"  peek() { return this.#energy; }"#,
            r#"}"#,
        ],
        title: super::tr("The Locked Room", "Запертая комната", "잠긴 방"),
        concept: super::tr("Private fields", "Приватные поля", "비공개 필드"),
        lore: super::tr(
            "One character makes a field truly private — enforced by the language, not by convention.",
            "Один символ делает поле по-настоящему приватным — это обеспечивает язык, а не соглашение.",
            "한 글자가 필드를 진짜 비공개로 만듭니다. 관례가 아니라 언어가 강제해요.",
        ),
        hint: super::tr(
            "One character, the hash sign.",
            "Один символ: решётка.",
            "한 글자, 샵 기호예요.",
        ),
    },
    Quest {
        id: "node-82-instanceof", chapter_id: "oop", number: 82, xp_reward: 25,
        answers: &[&["instanceof"]], placeholders: &[Some("instanceof")],
        code: &[
            r#"class Crab {}"#,
            r#"const crab = new Crab();"#,
            r#"console.log(crab {slot} Crab); // true"#,
        ],
        title: super::tr("Are You One of Us?", "Ты из наших?", "우리 중 하나인가요?"),
        concept: super::tr("Instance checks", "Проверка экземпляра", "인스턴스 검사"),
        lore: super::tr(
            "It walks the prototype chain, so a subclass instance is also an instance of its parent.",
            "Он идёт по цепочке прототипов, поэтому экземпляр подкласса — ещё и экземпляр родителя.",
            "프로토타입 체인을 따라가므로 서브클래스 인스턴스는 부모의 인스턴스이기도 합니다.",
        ),
        hint: super::tr(
            "Ten letters: instance + of.",
            "Десять букв: instance + of.",
            "열 글자, instance + of예요.",
        ),
    },
    Quest {
        id: "node-83-prototype", chapter_id: "oop", number: 83, xp_reward: 25,
        answers: &[&["prototype"]], placeholders: &[Some("prototype")],
        code: &[
            r#"function Crab() {}"#,
            r#"Crab.{slot}.wave = function () { return "hello"; };"#,
            r#"console.log(new Crab().wave());"#,
        ],
        title: super::tr("Under the Sugar", "Под сахаром", "설탕 아래"),
        concept: super::tr("The prototype object", "Объект-прототип", "프로토타입 객체"),
        lore: super::tr(
            "Every function carries an object that becomes the prototype of its instances. Classes just hide it.",
            "Каждая функция несёт объект, который становится прототипом её экземпляров. Классы просто это скрывают.",
            "모든 함수에는 인스턴스의 프로토타입이 될 객체가 있습니다. 클래스는 그것을 감출 뿐이에요.",
        ),
        hint: super::tr(
            "Nine letters: what classes are built on.",
            "Девять букв: то, на чём построены классы.",
            "아홉 글자, 클래스가 세워진 기반이에요.",
        ),
    },
    Quest {
        id: "node-84-tostring", chapter_id: "oop", number: 84, xp_reward: 25,
        answers: &[&["toString"]], placeholders: &[Some("toString")],
        code: &[
            r#"class Crab {"#,
            r#"  {slot}() { return "🦀 Ferris"; }"#,
            r#"}"#,
            r#"console.log(String(new Crab()));"#,
        ],
        title: super::tr("How to Introduce Yourself", "Как представиться", "자기소개 방법"),
        concept: super::tr("toString", "toString", "toString"),
        lore: super::tr(
            "String conversion, template literals and `console.log` all look for this method first.",
            "Преобразование в строку, шаблонные строки и `console.log` ищут в первую очередь этот метод.",
            "문자열 변환, 템플릿 리터럴, `console.log`가 모두 이 메서드를 먼저 찾습니다.",
        ),
        hint: super::tr(
            "Eight letters: to + String.",
            "Восемь букв: to + String.",
            "여덟 글자, to + String이에요.",
        ),
    },
];

// ---------------------------------------------------------------------------
// Catalog invariants
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_tables_are_complete() {
        assert_eq!(JA_TITLES.len(), 84, "ja titles");
        assert_eq!(JA_CONCEPTS.len(), 84, "ja concepts");
        assert_eq!(JA_LORES.len(), 84, "ja lores");
        assert_eq!(JA_HINTS.len(), 84, "ja hints");
        assert_eq!(JA_CHAPTER_TITLES.len(), 7, "ja chapter titles");
        assert_eq!(JA_CHAPTER_DESCS.len(), 7, "ja chapter descs");
        assert_eq!(JA_CHAPTER_MASCOT_INITIAL.len(), 7, "ja chapter mascots");
        assert_eq!(JA_CHAPTER_MASCOT_SUCCESS.len(), 7, "ja chapter successes");

        let is_ja = |s: &str| {
            s.chars().any(|c| {
                ('\u{3040}'..='\u{30FF}').contains(&c) || ('\u{4E00}'..='\u{9FFF}').contains(&c)
            })
        };
        for (i, s) in JA_TITLES.iter().enumerate() {
            assert!(is_ja(s), "ja title {i} is not Japanese: {s}");
        }
        for (i, s) in JA_LORES.iter().enumerate() {
            assert!(is_ja(s), "ja lore {i} is not Japanese: {s}");
        }

        assert_eq!(QUESTS[0].title_for("ja"), JA_TITLES[0]);
        assert_eq!(QUESTS[83].title_for("ja"), JA_TITLES[83]);
        assert_eq!(CHAPTERS[0].title_for("ja"), JA_CHAPTER_TITLES[0]);
        assert_eq!(QUESTS[0].title_for("en"), "Hello, Ferris!");
    }

    #[test]
    fn catalog_is_consistent() {
        assert_eq!(CHAPTERS.len(), 7, "the Node.js world ships 7 chapters");
        assert_eq!(QUESTS.len(), 84, "the Node.js world ships 84 quests");

        for (i, q) in QUESTS.iter().enumerate() {
            assert_eq!(q.number as usize, i + 1, "quest numbers must be sequential");
            assert!(find_chapter(q.chapter_id).is_some(), "unknown chapter for {}", q.id);
            assert_eq!(q.answers.len(), q.placeholders.len(), "{}: slot/placeholder mismatch", q.id);

            for slot in 1..=q.answers.len() {
                let marker = Quest::slot_marker(slot);
                assert!(
                    q.code.iter().any(|line| line.contains(&marker)),
                    "{}: code is missing the marker {}", q.id, marker
                );
            }
            for slot in (q.answers.len() + 1)..=4 {
                let marker = Quest::slot_marker(slot);
                assert!(
                    !q.code.iter().any(|line| line.contains(&marker)),
                    "{}: code has an undeclared marker {}", q.id, marker
                );
            }
        }

        for ch in CHAPTERS {
            assert_eq!(chapter_quests(ch.id).len(), 12, "chapter {} must hold 12 quests", ch.id);
        }
    }

    #[test]
    fn every_quest_is_fully_localized() {
        for q in QUESTS {
            for (name, loc) in [
                ("title", q.title), ("concept", q.concept),
                ("lore", q.lore), ("hint", q.hint),
            ] {
                assert!(!loc.en.is_empty(), "{}: empty en {}", q.id, name);
                assert!(!loc.ru.is_empty(), "{}: empty ru {}", q.id, name);
                assert!(!loc.ko.is_empty(), "{}: empty ko {}", q.id, name);
            }
        }
    }

    #[test]
    fn canonical_answers_validate() {
        for q in QUESTS {
            let canonical: Vec<&str> = q.answers.iter().map(|a| a[0]).collect();
            assert!(q.validate_tokens(&canonical), "{}: canonical answer rejected", q.id);
            let wrong: Vec<&str> = canonical.iter().map(|_| "definitely-wrong").collect();
            assert!(!q.validate_tokens(&wrong), "{}: nonsense accepted", q.id);
        }
    }
}

// ---------------------------------------------------------------------------
// Simplified Chinese prose (indexed by number - 1).
// ---------------------------------------------------------------------------

pub static ZH_CHAPTER_TITLES: &[&str] = &[
    "终端里的第一步", "逻辑之河", "数组年鉴", "回调工坊",
    "异步之潮", "包之集市", "原型之殿",
];

pub static ZH_CHAPTER_DESCS: &[&str] = &[
    "console.log、let 与 const、原始类型，以及第一次诚实地打量类型。",
    "分支、严格相等、布尔运算符，以及 JavaScript 给你的每一种循环。",
    "push、map、filter、reduce、展开、对象、解构与集合。",
    "声明、箭头函数、默认值、剩余参数、闭包、回调与 this。",
    "Promise、async/await、定时器、Promise.all，以及底下的事件循环。",
    "require、module.exports、ESM 导入、npm、path、fs、process.env 与 JSON。",
    "类、this、extends、super、取值器、私有字段与原型链。",
];

pub static ZH_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "这里没有编译器——运行时直接就跑。也就是说打错字会变成运行时错误，读仔细点。",
    "JavaScript 有两个等号，它们不是朋友。除非你喜欢惊喜，否则用三个的那个。",
    "数组是 JavaScript 的老黄牛。学会 map/filter/reduce，一半的循环就消失了。",
    "在 JavaScript 里，函数和别的值一样。可以传、可以返回、也可以装进盒子。",
    "什么都不阻塞，一切都在等待。世界在回答时，事件循环让一个线程保持忙碌。",
    "模块是一间只有一扇门的房间。你导出的，就是访客能看见的。",
    "类只是原型之上的糖。糖很甜，但真正跑的是原型链。",
];

pub static ZH_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "干净的退出码 0。绿洲欢迎你。",
    "每条分支都交代清楚了。水流去你指的地方。",
    "整齐的行，没有走失的索引。行囊收拾好了。",
    "炉火正旺，每件工具都有手柄。",
    "Promise 已兑现，没有人阻塞线程。漂亮。",
    "导入全部解析，没有循环死结。集市开门了。",
    "圣殿立在原型之上，没有人弄丢 `this`。",
];

pub static ZH_TITLES: &[&str] = &[
    "你好，费里斯！", "会改变的名字", "不再重绑的承诺", "与占位符对话", "这是什么东西？",
    "假装成数字的文本", "另一个方向", "真理转换器", "刻意的空无", "数字工具箱",
    "向上一步", "读取里面的数字", "第一个岔路", "另一岸", "中间的分支",
    "三个等号，没有惊喜", "两把钥匙", "兜底", "倒转的镜片", "只要还成立",
    "经典计数器", "走过值", "离开河流", "模式之门", "再来一个罐子",
    "取走最后一个", "数一数罐子", "它在哪里？", "数组之窗", "给每一项一个咒语",
    "筛子", "折叠成一个", "解开包裹", "读取标签", "取你所需",
    "每种只要一个", "给咒语命名", "交回结果", "箭", "温柔的默认值",
    "任意数量的礼物", "作为参数的函数", "来了多少个？", "镜中之镜", "对每一个，做这个",
    "锁定上下文", "立刻运行", "封住盒子", "尚未抵达的值", "然后呢？",
    "捕获条款", "标记函数", "不阻塞地等待", "受守护的门", "安排一个 tick",
    "一次全部", "谁先回答", "无论如何", "下一个 tick 之前", "向世界发问",
    "打开门", "访客能看到什么", "现代之门", "放上货架", "唯一的主导出",
    "身份卡", "阅读账本", "构建路径", "打开文件", "来自外部的配置",
    "我在哪里？", "写下来", "第一张蓝图", "诞生仪式", "就是这个对象",
    "为类发声", "王室血脉", "呼唤祖先", "伪装的方法", "守住门",
    "上锁的房间", "你是我们中的一员吗？", "糖衣之下", "如何自我介绍",
];

pub static ZH_CONCEPTS: &[&str] = &[
    "console.log 与标准输出", "块级作用域变量", "常量与意图", "模板字面量", "typeof 运算符",
    "显式数值转换", "转换为文本", "显式真值", "null 与 undefined", "Math 命名空间",
    "自增", "解析整数", "条件分支", "备选分支", "链式条件",
    "严格相等", "逻辑与", "逻辑或与默认值", "取反", "while 循环",
    "三段式 for 循环", "for...of 遍历可迭代对象", "提前退出", "多路分支", "让数组增长",
    "从末尾移除", "length 属性", "查找索引", "非破坏性切片", "变换数组",
    "只保留匹配项", "折叠数组", "展开语法", "Object.keys", "对象解构",
    "集合与唯一性", "函数声明", "返回值", "箭头函数", "默认参数",
    "剩余参数", "回调", "arguments 对象", "递归", "用回调迭代",
    "bind 与部分应用", "立即调用表达式", "用 Object.freeze 实现不可变", "Promise", "用 then 链式调用",
    "处理拒绝", "async 函数", "async 中的 await", "与 await 一起用 try/catch", "定时器",
    "并行等待", "竞速 Promise", "总会执行的清理", "微任务与 process.nextTick", "用 fetch 发 HTTP 请求",
    "CommonJS 模块", "module.exports", "ES 模块", "具名导出", "默认导出",
    "package.json 字段", "解析 JSON", "跨平台路径", "异步读取文件", "环境变量",
    "模块所在目录", "序列化 JSON", "类语法", "构造器", "this 绑定",
    "静态方法", "继承", "super", "取值器", "设值器与校验",
    "私有字段", "实例检查", "原型对象", "toString",
];

pub static ZH_LORES: &[&str] = &[
    "在有什么被打印之前，终端是黑的。一次方法调用就足以点亮它。",
    "有些值必须被重新赋值。为此 JavaScript 提供了一个尊重块级作用域的关键字。",
    "大多数绑定从不改变。把这一点说出来，引擎和读者都能松口气。",
    "反引号把字符串变成模板。两个字符在里面打开一个表达式。",
    "JavaScript 会告诉你任何值的类型——而且它很诚实，包括那些著名的怪癖。",
    "加号会乐意拼接而不是相加。要有意转换，而不是碰巧转换。",
    "数字变成文本的方式，和文本变成数字一样——一次显式调用。",
    "每个值本来就真或假。这次调用只是让决定变得可见。",
    "`undefined` 意味着「没人设置过」。`null` 意味着「有人刻意设成了空」。",
    "JavaScript 没有通常意义上的标准库——但它有一个装满算术的对象。",
    "两个字符恰好加一。它们还会返回值，后缀与前缀的混乱正是从这里开始。",
    "有时数字埋在文本里。这个函数把它挖出来——第二个参数让进制保持诚实。",
    "语言里最古老的关键字。这里条件外面的括号是必须的。",
    "第二岸不需要条件。它只是接住第一岸漏掉的一切。",
    "JavaScript 没有 `elif`。这条链用两个词拼出来——第二个是你已经认识的关键字。",
    "两个等号会强制转换类型并撒谎。三个才诚实地比较类型与值。",
    "两个 & 意味着「两者都必须成立」。它们还会短路：左边为假时右边被跳过。",
    "两条竖线返回第一个真值操作数——这使它们成为 JavaScript 最古老的默认值惯用法。",
    "一个字符翻转真值，同时把值强制成布尔。",
    "每次迭代前都会重新检查条件。忘了改它，进程就永远不会结束。",
    "初始化、测试、更新——三个用分号隔开的表达式。这里缺的是第三个。",
    "`for...in` 走键；`for...of` 走值。数组几乎总是要后者。",
    "答案找到时就停止行走。这个关键字立刻离开最近的循环。",
    "一个表达式，许多扇门。别忘了 `break`，否则流程会漏进下一个 case。",
    "数组在末尾生长。这个方法返回新长度，而不是数组本身。",
    "push 的镜像：移除最后一个元素并把它交回来。",
    "属性，不是方法——没有括号。对字符串它数的是 UTF-16 单元，不是字符。",
    "返回第一个索引或 -1。更严格的 `findIndex` 接受的是谓词而不是值。",
    "切片复制一段并保持原数组不动。它破坏性的表亲是 `splice`。",
    "变换每个元素，得到同样长度的新数组。原数组不受影响。",
    "谓词决定谁留下。其余的悄悄离开新数组。",
    "一个累加器，一次一个元素。第二个参数是种子——永远要传它。",
    "三个点打开一个数组，把元素倒进新数组——浅拷贝，不是深克隆。",
    "对象是挂着原型的字典。这个静态方法列出它们自己的键。",
    "左边的花括号映照右边的对象。赋值符号仍然是赋值符号。",
    "Set 按插入顺序存储唯一值。它用 `size`，不是 `length`。",
    "定义行为的最古老方式。声明会被提升，所以可以在出现之前调用。",
    "没有它，函数会回答 `undefined`。这个关键字也会立刻结束调用。",
    "两个字符就替小表达式换掉了整个 `function` 关键字。它们还继承 `this`。",
    "给参数一个备用值，调用者就可以省略它。默认值只对 `undefined` 生效。",
    "三个点把剩余参数收进真正的数组——不同于旧的 `arguments` 对象。",
    "把行为传进函数，它会在合适的时机调用。这是 JavaScript 最古老的异步惯用法。",
    "在剩余参数之前，`arguments` 是看到多余值的唯一方式。它像数组，但不是数组。",
    "每次调用都必须严格靠近基线条件。这里「更近」意味着少一。",
    "它对每个元素运行回调，什么也不返回——所以不要链式调用它。",
    "它返回一个新函数，`this` 和部分参数已经固定。原函数不受影响。",
    "函数外面的括号把它变成表达式，末尾那一对立刻调用它。",
    "它是浅的，在非严格模式下还是安静的，但它把意外修改变成看得见的错误。",
    "Promise 是未来值的收据。它要么待定、要么兑现、要么拒绝——绝不会两者兼有。",
    "这个方法登记值抵达时该做什么。它返回新 Promise，所以链保持扁平。",
    "被拒绝的 Promise 在有人观察之前不算异常。这个方法就是那个观察者。",
    "一个关键字自动把返回值包进 Promise——哪怕只是普通数字。",
    "它暂停的是这个函数，不是线程。事件循环同时继续服务其他工作。",
    "有了 `await`，被拒绝的 Promise 变成普通可捕获异常。这就是 async/await 的全部意义。",
    "它不睡线程；它请运行时稍后调用你。延迟是最小值，不是承诺。",
    "任务彼此独立时，顺序 await 纯属浪费时间。这个静态方法让它们一起开始。",
    "它以第一个敲定的 Promise 为准——兑现或拒绝都算。做超时很有用。",
    "兑现之后、拒绝之后它都会运行，并把结果原样传下去。",
    "微任务在当前操作之后、定时器之前运行。这里调度它们的全局对象不是 `window`。",
    "它返回一个响应 Promise。注意 HTTP 404 不会拒绝——你必须检查 `res.ok`。",
    "CommonJS 同步加载模块，把导出的值交给你。在 `.cjs` 文件里它仍是默认。",
    "每个 CommonJS 文件都有自己的 `exports` 对象。重新赋值会替换整个公开表面。",
    "ESM 是标准模块系统。它是静态的，所以打包器能在运行前看见整张图。",
    "具名导出在对面保留自己的名字。`import { greet }` 会精确找到这一个。",
    "一个模块只能有一个默认导出，而导入方可以随意给它起名。",
    "每个 npm 项目都带着清单。所有工具读的第一个字段就是包自己的名字。",
    "文本变成对象。格式错误会抛 `SyntaxError`，来源不可信时要包起来。",
    "不要用手工斜杠拼接路径。这个方法知道当前平台的分隔符。",
    "回调风格是 Node 最古老的 API。现代代码更喜欢 `fs/promises` 和 `await`。",
    "密钥不该写进代码。process 对象以字符串携带环境。",
    "CommonJS 暴露当前文件所在目录。在 ESM 里你要从 `import.meta.url` 推导。",
    "对象变成文本。函数和 `undefined` 会悄悄消失——JSON 只懂数据。",
    "类是原型链之上的糖。底层里，方法仍住在共享对象上。",
    "这个特殊方法在 `new` 创建实例时运行。没有 `new` 就调不了它。",
    "`this` 在调用时决定，而不是定义时——箭头函数例外，它继承。",
    "静态方法属于类本身，不属于实例。它是工厂函数的天然归宿。",
    "子类继承父类的原型。这个关键字比大多数语言里的都长。",
    "子类构造器必须在碰 `this` 之前调用父类。这个关键字正是做这件事。",
    "取值器像属性一样被读取，没有括号。它底下仍然是函数。",
    "设值器是校验的天然位置：每次赋值都会经过它。",
    "一个字符就让字段真正私有——由语言强制，而不是靠约定。",
    "它沿原型链行走，所以子类实例也是父类的实例。",
    "每个函数都带着一个对象，它成为实例的原型。类只是把它藏起来。",
    "字符串转换、模板字面量和 `console.log` 都首先找这个方法。",
];

pub static ZH_HINTS: &[&str] = &[
    "三个字母：console.<某个东西> 打印一行。",
    "三个字母，var 的现代替代品。",
    "五个字母：现代 JavaScript 的默认选择。",
    "美元符号后面跟一个左花括号。",
    "六个字母，是运算符而不是函数。",
    "六个字母，首字母大写：内建的包装对象。",
    "六个字母，首字母大写，Number 的兄弟。",
    "七个字母，首字母大写。",
    "四个字母：刻意的空值。",
    "四个字母，首字母大写，自己不带括号。",
    "两个加号，没有空格。",
    "八个字母：parse + Int。",
    "两个字母，后面跟括号里的条件。",
    "四个字母，不需要括号。",
    "与 if 分支相同的两字母关键字，放在 `else` 之后。",
    "三个字符，都是等号。",
    "两个 &，没有空格。",
    "两条竖线。",
    "一个字符：感叹号。",
    "五个字母：「只要还……」。",
    "两字符的自增。",
    "两个字母：`for` 的搭档。",
    "五个字母：打碎循环。",
    "六个字母，后面跟括号里的表达式。",
    "四个字母：把一项塞到末尾。",
    "三个字母：软木塞弹出的声音。",
    "六个字母，没有括号。",
    "七个字母：index + Of。",
    "五个字母，以 «e» 结尾。",
    "三个字母：世界的地图。",
    "六个字母：筛子。",
    "六个字母：折叠成一个。",
    "三个字符：三个点。",
    "四个字母：«key» 的复数。",
    "一个字符：赋值运算符。",
    "三个字母，首字母大写：唯一值的集合。",
    "八个字母，后面跟名字和括号。",
    "六个字母：把值交回去。",
    "一个等号和一个大于号。",
    "一个字符：赋值符号。",
    "三个字符：与展开相同的点。",
    "八个字母：你交给别人稍后调用的函数。",
    "六个字母：计数属性。",
    "一个字符：减法。",
    "七个字母：for + Each。",
    "四个字母：把函数绑到上下文。",
    "开启经典函数表达式的那个关键字。",
    "六个字母：让对象只读。",
    "七个字母，首字母大写：异步结果的包装。",
    "四个字母：「在那个时候」。",
    "五个字母：抓住下坠的 Promise。",
    "五个字母：«sync» 的反面。",
    "五个字母：等 Promise 敲定。",
    "三个字母：「试试这个」。",
    "十个字母：set + Timeout。",
    "同一个七字母类，当作命名空间用。",
    "四个字母：一场竞赛。",
    "七个字母：「最后，无论如何」。",
    "七个字母：Node.js 的全局对象。",
    "五个字母：去把东西取来。",
    "七个字母：请求一个模块。",
    "六个字母：当前文件作为对象。",
    "六个字母，require 的 ESM 对应物。",
    "六个字母：import 的反面。",
    "七个字母：没有特别指定时发生的事。",
    "四个字母：你给包起的名字。",
    "五个字母：stringify 的反面。",
    "四个字母：把各部分拼起来。",
    "八个字母：read + File。",
    "三个字母：进程的环境。",
    "九个字符，前面两个下划线。",
    "九个字母：把值变成 JSON 字符串。",
    "五个字母：对象的蓝图。",
    "十一个字母：构建实例的方法。",
    "四个字母：当前实例。",
    "六个字母：不动，也不属于单个实例。",
    "七个字母：延续家族血脉。",
    "五个字母：从下面看父类。",
    "三个字母：获得。",
    "三个字母：通过方法赋值。",
    "一个字符：井号。",
    "十个字母：instance + of。",
    "九个字母：类所建立于其上的东西。",
    "八个字母：to + String。",
];

// ---------------------------------------------------------------------------
// Vietnamese editions (indexed by quest.number - 1)
// ---------------------------------------------------------------------------

pub static VI_TITLES: &[&str] = &[
    "Xin chào, Ferris!", "Cái tên biết thay đổi", "Lời hứa không ràng buộc lại",
    "Nói chuyện với phần giữ chỗ", "Đây là thứ gì?", "Văn bản giả làm số",
    "Hướng còn lại", "Bộ chuyển hoá chân lý", "Sự trống rỗng có chủ đích",
    "Hộp đồ nghề số", "Lên một bước", "Đọc con số bên trong",
    "Ngã rẽ đầu tiên", "Bờ bên kia", "Nhánh ở giữa", "Ba dấu bằng, không bất ngờ",
    "Hai chìa khoá", "Lưới đỡ", "Tròng kính đảo ngược", "Chừng nào còn đúng",
    "Bộ đếm kinh điển", "Bước qua giá trị", "Rời khỏi dòng sông", "Cánh cổng của mẫu",
    "Thêm một cái lọ nữa", "Lấy đi phần tử cuối", "Đếm số lọ", "Nó ở đâu?",
    "Khung cửa sổ của mảng", "Một câu chú cho mỗi phần tử", "Cái sàng", "Gấp lại thành một",
    "Mở gói", "Đọc nhãn", "Lấy đúng thứ bạn cần", "Mỗi loại chỉ một",
    "Đặt tên cho câu chú", "Trả lại kết quả", "Mũi tên", "Giá trị mặc định dịu dàng",
    "Món quà với số lượng bất kỳ", "Hàm như một tham số", "Bao nhiêu cái đã tới?",
    "Gương trong gương", "Với từng cái, làm điều này", "Khoá chặt ngữ cảnh",
    "Chạy ngay lập tức", "Niêm phong chiếc hộp",
    "Giá trị chưa tới", "Rồi sao nữa?", "Điều khoản bắt giữ", "Đánh dấu hàm",
    "Chờ mà không chặn", "Cánh cổng được canh giữ", "Hẹn một nhịp tick", "Tất cả cùng lúc",
    "Ai trả lời trước", "Dù thế nào đi nữa", "Trước nhịp tick kế tiếp", "Hỏi thế giới bên ngoài",
    "Mở cánh cửa", "Vị khách nhìn thấy gì", "Cánh cổng hiện đại", "Đặt lên kệ",
    "Lối ra duy nhất", "Thẻ căn cước", "Đọc sổ cái", "Dựng đường dẫn",
    "Mở tệp", "Cấu hình từ bên ngoài", "Tôi đang ở đâu?", "Viết xuống",
    "Bản thiết kế đầu tiên", "Nghi lễ ra đời", "Chính là đối tượng này", "Lên tiếng cho cả lớp",
    "Dòng máu hoàng gia", "Gọi tổ tiên", "Phương pháp cải trang", "Giữ cửa",
    "Căn phòng bị khoá", "Bạn có thuộc về chúng tôi không?", "Bên dưới lớp đường",
    "Cách tự giới thiệu",
];

pub static VI_CONCEPTS: &[&str] = &[
    "console.log và đầu ra chuẩn", "Biến phạm vi khối", "Hằng số và ý định",
    "Template literal", "Toán tử typeof", "Chuyển đổi số tường minh",
    "Chuyển thành văn bản", "Giá trị chân lý tường minh", "null và undefined",
    "Không gian tên Math", "Tăng một", "Phân tích số nguyên",
    "Rẽ nhánh điều kiện", "Nhánh dự phòng", "Điều kiện nối tiếp", "So sánh nghiêm ngặt",
    "Phép VÀ logic", "Phép HOẶC và giá trị mặc định", "Phủ định", "Vòng lặp while",
    "Vòng for ba phần", "for...of duyệt đối tượng lặp", "Thoát sớm", "Rẽ nhiều nhánh",
    "Cho mảng lớn lên", "Xoá từ cuối", "Thuộc tính length", "Tìm chỉ số",
    "Lát cắt không phá huỷ", "Biến đổi mảng", "Chỉ giữ phần tử khớp", "Gấp mảng lại",
    "Cú pháp trải", "Object.keys", "Bóc gói đối tượng", "Tập hợp và tính duy nhất",
    "Khai báo hàm", "Giá trị trả về", "Hàm mũi tên", "Tham số mặc định",
    "Tham số còn lại", "Callback", "Đối tượng arguments", "Đệ quy",
    "Lặp bằng callback", "bind và áp dụng một phần", "Biểu thức gọi ngay",
    "Bất biến với Object.freeze",
    "Promise", "Nối chuỗi bằng then", "Xử lý lời từ chối", "Hàm async",
    "await trong async", "try/catch cùng await", "Hẹn giờ", "Chờ song song",
    "Đua Promise", "Phần dọn dẹp luôn chạy", "Microtask và process.nextTick",
    "Gửi yêu cầu HTTP bằng fetch",
    "Module CommonJS", "module.exports", "Module ES", "Xuất có tên",
    "Xuất mặc định", "Các trường của package.json", "Phân tích JSON",
    "Đường dẫn đa nền tảng", "Đọc tệp bất đồng bộ", "Biến môi trường",
    "Thư mục chứa module", "Tuần tự hoá JSON",
    "Cú pháp lớp", "Hàm khởi tạo", "Ràng buộc this", "Phương thức tĩnh",
    "Kế thừa", "super", "Getter", "Setter và kiểm tra", "Trường riêng tư",
    "Kiểm tra instance", "Đối tượng nguyên mẫu", "toString",
];

pub static VI_LORES: &[&str] = &[
    "Terminal tối cho tới khi có gì đó được in ra. Một lời gọi phương thức là đủ để thắp sáng nó.",
    "Có những giá trị buộc phải được gán lại. JavaScript cho việc đó một từ khóa tôn trọng phạm vi khối.",
    "Phần lớn ràng buộc không bao giờ đổi. Nói ra điều đó, cả engine lẫn người đọc đều nhẹ lòng.",
    "Dấu huyền biến chuỗi thành khuôn mẫu. Hai ký tự mở ra một biểu thức bên trong.",
    "JavaScript sẽ cho bạn biết kiểu của mọi giá trị — và nó rất trung thực, kể cả những quirk nổi tiếng.",
    "Dấu cộng sẵn lòng nối chuỗi thay vì cộng. Hãy chuyển đổi có chủ đích, đừng để tình cờ.",
    "Số hoá thành văn bản cũng như văn bản hoá thành số — bằng một lời gọi tường minh.",
    "Mỗi giá trị vốn đã đúng hay sai. Lời gọi này chỉ làm quyết định trở nên nhìn thấy được.",
    "`undefined` nghĩa là «chưa ai đặt». `null` nghĩa là «có người cố ý đặt thành rỗng».",
    "JavaScript không có thư viện chuẩn theo nghĩa thông thường — nhưng nó có một đối tượng đầy phép tính.",
    "Hai ký tự cộng đúng một. Chúng còn trả về giá trị, và chính từ đó sinh ra mớ lộn xộn giữa hậu tố và tiền tố.",
    "Đôi khi con số nằm vùi trong văn bản. Hàm này đào nó ra — tham số thứ hai giữ cho cơ số trung thực.",
    "Từ khóa cổ nhất của ngôn ngữ. Ở đây ngoặc quanh điều kiện là bắt buộc.",
    "Bờ thứ hai không cần điều kiện. Nó chỉ hứng mọi thứ bờ thứ nhất bỏ sót.",
    "JavaScript không có `elif`. Chuỗi này ghép từ hai từ — từ thứ hai là từ bạn đã biết.",
    "Hai dấu bằng ép kiểu và nói dối. Ba dấu mới so sánh trung thực cả kiểu lẫn giá trị.",
    "Hai dấu và nghĩa là «cả hai đều phải đúng». Chúng cũng ngắt mạch: bên trái sai thì bỏ qua bên phải.",
    "Hai gạch đứng trả về toán hạng đúng đầu tiên — điều đó khiến chúng thành mẫu giá trị mặc định cổ nhất của JavaScript.",
    "Một ký tự lật giá trị chân lý, đồng thời ép giá trị về boolean.",
    "Điều kiện được kiểm tra lại trước mỗi vòng. Quên thay đổi nó, tiến trình sẽ không bao giờ kết thúc.",
    "Khởi tạo, kiểm tra, cập nhật — ba biểu thức ngăn bằng dấu chấm phẩy. Thiếu ở đây là phần thứ ba.",
    "`for...in` đi qua khoá; `for...of` đi qua giá trị. Mảng gần như luôn cần cái sau.",
    "Dừng bước ngay khi tìm thấy câu trả lời. Từ khóa này rời vòng gần nhất lập tức.",
    "Một biểu thức, nhiều cánh cổng. Đừng quên `break`, nếu không dòng chảy sẽ rò sang case sau.",
    "Mảng lớn lên ở cuối. Phương thức này trả về độ dài mới, không phải mảng.",
    "Ảnh gương của push: bỏ phần tử cuối và trao nó lại.",
    "Thuộc tính, không phải phương thức — không có ngoặc. Với chuỗi nó đếm đơn vị UTF-16, không phải ký tự.",
    "Trả về chỉ số đầu tiên hoặc -1. `findIndex` nghiêm khắc hơn nhận vị từ thay vì giá trị.",
    "Lát cắt sao một đoạn và để mảng gốc yên. Người anh em phá huỷ của nó là `splice`.",
    "Biến đổi từng phần tử, nhận mảng mới cùng độ dài. Mảng gốc không bị đụng tới.",
    "Vị từ quyết định ai ở lại. Phần còn lại lặng lẽ rời mảng mới.",
    "Một bộ tích luỹ, mỗi lần một phần tử. Tham số thứ hai là hạt giống — luôn truyền nó.",
    "Ba dấu chấm mở một mảng và đổ các phần tử sang mảng mới — sao chép nông, không phải nhân bản sâu.",
    "Đối tượng là một từ điển mang theo nguyên mẫu. Phương thức tĩnh này liệt kê các khoá riêng của nó.",
    "Ngoặc nhọn bên trái phản chiếu đối tượng bên phải. Dấu gán vẫn là dấu gán.",
    "Set lưu giá trị duy nhất theo thứ tự chèn. Nó dùng `size`, không dùng `length`.",
    "Cách cổ nhất để định nghĩa hành vi. Khai báo được nâng lên, nên gọi được trước khi nó xuất hiện.",
    "Không có nó, hàm trả lời `undefined`. Từ khóa này cũng kết thúc lời gọi ngay.",
    "Hai ký tự thay cả từ khóa `function` cho biểu thức nhỏ. Chúng còn thừa hưởng `this`.",
    "Cho tham số một giá trị dự phòng, người gọi có thể bỏ qua. Mặc định chỉ áp dụng cho `undefined`.",
    "Ba dấu chấm gom các tham số còn lại vào một mảng thật — khác đối tượng `arguments` cũ.",
    "Truyền hành vi vào hàm, nó sẽ gọi đúng lúc. Đây là mẫu bất đồng bộ cổ nhất của JavaScript.",
    "Trước tham số còn lại, `arguments` là cách duy nhất thấy các giá trị thừa. Nó giống mảng nhưng không phải mảng.",
    "Mỗi lời gọi phải tiến chắc chắn về điều kiện dừng. Ở đây «gần hơn» nghĩa là ít đi một.",
    "Nó chạy callback trên từng phần tử và không trả gì — nên đừng nối chuỗi nó.",
    "Nó trả về một hàm mới, với `this` và một phần tham số đã cố định. Hàm gốc không đổi.",
    "Ngoặc ngoài hàm biến nó thành biểu thức, cặp ngoặc cuối gọi nó ngay.",
    "Nó nông, và trong chế độ không nghiêm ngặt thì còn im lặng, nhưng nó biến sửa đổi ngoài ý thành lỗi nhìn thấy được.",
    "Promise là biên nhận cho một giá trị tương lai. Nó hoặc đang chờ, hoặc đã thành, hoặc bị từ chối — không bao giờ cả hai.",
    "Phương thức này đăng ký việc cần làm khi giá trị tới. Nó trả về Promise mới, nên chuỗi vẫn phẳng.",
    "Promise bị từ chối không phải ngoại lệ cho tới khi có người quan sát. Phương thức này là người quan sát đó.",
    "Một từ khóa tự bọc giá trị trả về vào Promise — kể cả khi chỉ là số thường.",
    "Nó tạm dừng hàm này, không dừng tuyến. Vòng lặp sự kiện vẫn phục vụ việc khác.",
    "Có `await`, Promise bị từ chối thành ngoại lệ bắt được bình thường. Đó là toàn bộ ý nghĩa của async/await.",
    "Nó không ru tuyến ngủ; nó nhờ runtime gọi bạn sau. Độ trễ là mức tối thiểu, không phải lời hứa.",
    "Khi các việc độc lập nhau, await tuần tự là phí thời gian. Phương thức tĩnh này cho chúng khởi động cùng lúc.",
    "Nó lấy Promise đầu tiên ngã ngũ — thành hay bị từ chối đều tính. Hữu ích để làm timeout.",
    "Nó chạy sau khi thành và sau khi bị từ chối, chuyển kết quả đi nguyên vẹn.",
    "Microtask chạy sau thao tác hiện tại và trước hẹn giờ. Đối tượng toàn cục lên lịch chúng ở đây không phải `window`.",
    "Nó trả về một Promise phản hồi. Lưu ý HTTP 404 không bị từ chối — bạn phải kiểm tra `res.ok`.",
    "CommonJS nạp module đồng bộ và trao cho bạn giá trị đã xuất. Trong tệp `.cjs` nó vẫn là mặc định.",
    "Mỗi tệp CommonJS có đối tượng `exports` riêng. Gán lại là thay toàn bộ bề mặt công khai.",
    "ESM là hệ module chuẩn. Nó tĩnh, nên bundler thấy được toàn bộ đồ thị trước khi chạy.",
    "Xuất có tên giữ nguyên tên ở phía bên kia. `import { greet }` tìm đúng cái đó.",
    "Một module chỉ có một xuất mặc định, và phía nhập được đặt tên tuỳ ý.",
    "Mọi dự án npm đều mang bản kê. Trường đầu tiên mọi công cụ đọc là tên của chính gói.",
    "Văn bản thành đối tượng. Định dạng sai ném `SyntaxError`, nên hãy bọc lại khi nguồn không đáng tin.",
    "Đừng ghép đường dẫn bằng tay. Phương thức này biết dấu phân cách của nền tảng hiện tại.",
    "Kiểu callback là API cổ nhất của Node. Mã hiện đại thích `fs/promises` và `await` hơn.",
    "Khoá bí mật không nên nằm trong mã. Đối tượng process mang biến môi trường dưới dạng chuỗi.",
    "CommonJS để lộ thư mục của tệp hiện tại. Trong ESM bạn phải suy ra từ `import.meta.url`.",
    "Đối tượng thành văn bản. Hàm và `undefined` lặng lẽ biến mất — JSON chỉ hiểu dữ liệu.",
    "Lớp là đường bọc quanh chuỗi nguyên mẫu. Bên dưới, phương thức vẫn sống trên đối tượng chia sẻ.",
    "Phương thức đặc biệt này chạy khi `new` tạo instance. Không có `new` thì không gọi được.",
    "`this` được quyết định lúc gọi, không phải lúc định nghĩa — trừ hàm mũi tên, nó thừa hưởng.",
    "Phương thức tĩnh thuộc về lớp, không thuộc instance. Đó là chỗ tự nhiên cho hàm nhà máy.",
    "Lớp con thừa hưởng nguyên mẫu của lớp cha. Từ khóa này dài hơn ở hầu hết ngôn ngữ khác.",
    "Hàm khởi tạo của lớp con phải gọi lớp cha trước khi chạm `this`. Từ khóa này làm đúng việc đó.",
    "Getter được đọc như thuộc tính, không ngoặc. Bên dưới nó vẫn là hàm.",
    "Setter là chỗ tự nhiên để kiểm tra: mọi phép gán đều đi qua nó.",
    "Một ký tự khiến trường thật sự riêng tư — do ngôn ngữ cưỡng chế, không phải theo lệ.",
    "Nó đi dọc chuỗi nguyên mẫu, nên instance của lớp con cũng là instance của lớp cha.",
    "Mỗi hàm mang theo một đối tượng trở thành nguyên mẫu của instance. Lớp chỉ giấu nó đi.",
    "Chuyển chuỗi, template literal và `console.log` đều tìm phương thức này trước tiên.",
];

pub static VI_HINTS: &[&str] = &[
    "Ba chữ cái: console.<cái gì đó> in một dòng.",
    "Ba chữ cái, bản thay thế hiện đại của var.",
    "Năm chữ cái: lựa chọn mặc định của JavaScript hiện đại.",
    "Dấu đô la theo sau là ngoặc nhọn mở.",
    "Sáu chữ cái, là toán tử chứ không phải hàm.",
    "Sáu chữ cái, chữ đầu viết hoa: đối tượng bọc có sẵn.",
    "Sáu chữ cái, chữ đầu viết hoa, anh em của Number.",
    "Bảy chữ cái, chữ đầu viết hoa.",
    "Bốn chữ cái: giá trị rỗng có chủ đích.",
    "Bốn chữ cái, chữ đầu viết hoa, tự nó không có ngoặc.",
    "Hai dấu cộng, không dấu cách.",
    "Tám chữ cái: parse + Int.",
    "Hai chữ cái, theo sau là điều kiện trong ngoặc.",
    "Bốn chữ cái, không cần ngoặc.",
    "Đúng từ khóa hai chữ cái như nhánh if, đặt sau `else`.",
    "Ba ký tự, đều là dấu bằng.",
    "Hai dấu và, không dấu cách.",
    "Hai gạch đứng.",
    "Một ký tự: dấu chấm than.",
    "Năm chữ cái: «chừng nào còn…».",
    "Hai ký tự tự tăng.",
    "Hai chữ cái: bạn đồng hành của `for`.",
    "Năm chữ cái: đập vỡ vòng lặp.",
    "Sáu chữ cái, theo sau là biểu thức trong ngoặc.",
    "Bốn chữ cái: nhét một mục vào cuối.",
    "Ba chữ cái: tiếng nút bần bật ra.",
    "Sáu chữ cái, không có ngoặc.",
    "Bảy chữ cái: index + Of.",
    "Năm chữ cái, kết thúc bằng «e».",
    "Ba chữ cái: tấm bản đồ của thế giới.",
    "Sáu chữ cái: cái sàng.",
    "Sáu chữ cái: gấp lại thành một.",
    "Ba ký tự: ba dấu chấm.",
    "Bốn chữ cái: số nhiều của «key».",
    "Một ký tự: toán tử gán.",
    "Ba chữ cái, chữ đầu viết hoa: tập hợp giá trị duy nhất.",
    "Tám chữ cái, theo sau là tên và ngoặc.",
    "Sáu chữ cái: trao giá trị lại.",
    "Một dấu bằng và một dấu lớn hơn.",
    "Một ký tự: dấu gán.",
    "Ba ký tự: cùng những dấu chấm như trải.",
    "Tám chữ cái: hàm bạn đưa cho người khác gọi sau.",
    "Sáu chữ cái: thuộc tính đếm.",
    "Một ký tự: phép trừ.",
    "Bảy chữ cái: for + Each.",
    "Bốn chữ cái: gắn hàm vào ngữ cảnh.",
    "Từ khóa mở đầu biểu thức hàm cổ điển.",
    "Sáu chữ cái: làm đối tượng chỉ đọc.",
    "Bảy chữ cái, chữ đầu viết hoa: vỏ bọc kết quả bất đồng bộ.",
    "Bốn chữ cái: «vào lúc đó».",
    "Năm chữ cái: bắt lấy Promise đang rơi.",
    "Năm chữ cái: mặt trái của «sync».",
    "Năm chữ cái: chờ Promise ngã ngũ.",
    "Ba chữ cái: «thử cái này xem».",
    "Mười chữ cái: set + Timeout.",
    "Cùng lớp bảy chữ cái đó, dùng như không gian tên.",
    "Bốn chữ cái: một cuộc đua.",
    "Bảy chữ cái: «cuối cùng, dù thế nào».",
    "Bảy chữ cái: đối tượng toàn cục của Node.js.",
    "Năm chữ cái: đi lấy thứ gì đó về.",
    "Bảy chữ cái: yêu cầu một module.",
    "Sáu chữ cái: tệp hiện tại như một đối tượng.",
    "Sáu chữ cái, bản ESM của require.",
    "Sáu chữ cái: mặt trái của import.",
    "Bảy chữ cái: điều xảy ra khi không chỉ định gì.",
    "Bốn chữ cái: cái tên bạn đặt cho gói.",
    "Năm chữ cái: mặt trái của stringify.",
    "Bốn chữ cái: ghép các phần lại.",
    "Tám chữ cái: read + File.",
    "Ba chữ cái: môi trường của tiến trình.",
    "Chín ký tự, hai gạch dưới ở đầu.",
    "Chín chữ cái: biến giá trị thành chuỗi JSON.",
    "Năm chữ cái: bản thiết kế của đối tượng.",
    "Mười một chữ cái: phương thức dựng instance.",
    "Bốn chữ cái: instance hiện tại.",
    "Sáu chữ cái: không đổi, cũng không thuộc instance riêng.",
    "Bảy chữ cái: nối tiếp dòng máu gia tộc.",
    "Năm chữ cái: nhìn lớp cha từ bên dưới.",
    "Ba chữ cái: lấy được.",
    "Ba chữ cái: gán qua phương thức.",
    "Một ký tự: dấu thăng.",
    "Mười chữ cái: instance + of.",
    "Chín chữ cái: thứ mà lớp được dựng lên trên đó.",
    "Tám chữ cái: to + String.",
];

pub static VI_CHAPTER_TITLES: &[&str] = &[
    "Những bước đầu trong terminal", "Dòng sông logic", "Niên giám của mảng",
    "Xưởng của callback", "Thuỷ triều bất đồng bộ", "Chợ của package",
    "Đền thờ nguyên mẫu",
];

pub static VI_CHAPTER_DESCS: &[&str] = &[
    "console.log, let và const, kiểu nguyên thuỷ, và lần đầu nhìn thẳng vào kiểu.",
    "Rẽ nhánh, so sánh nghiêm ngặt, toán tử logic, và mọi kiểu vòng lặp JavaScript cho bạn.",
    "push, map, filter, reduce, trải, đối tượng, bóc gói và tập hợp.",
    "Khai báo, hàm mũi tên, giá trị mặc định, tham số còn lại, closure, callback và this.",
    "Promise, async/await, hẹn giờ, Promise.all, và vòng lặp sự kiện bên dưới.",
    "require, module.exports, import ESM, npm, path, fs, process.env và JSON.",
    "Lớp, this, extends, super, getter, trường riêng tư và chuỗi nguyên mẫu.",
];

pub static VI_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "🟩: «Ở đây không có trình biên dịch — runtime chạy thẳng. Nghĩa là gõ sai sẽ thành lỗi lúc chạy, đọc kỹ nhé.»",
    "🟩: «JavaScript có hai dấu bằng, và chúng không phải bạn của nhau. Trừ khi bạn thích bất ngờ, hãy dùng loại ba dấu.»",
    "🟩: «Mảng là con bò kéo cày của JavaScript. Học map/filter/reduce là một nửa số vòng lặp biến mất.»",
    "🟩: «Trong JavaScript, hàm cũng như mọi giá trị khác. Truyền được, trả về được, đóng hộp được.»",
    "🟩: «Không gì chặn, mọi thứ đều chờ. Trong khi thế giới trả lời, vòng lặp sự kiện giữ một tuyến luôn bận.»",
    "🟩: «Module là căn phòng chỉ có một cửa. Thứ bạn xuất ra chính là thứ khách nhìn thấy.»",
    "🟩: «Lớp chỉ là lớp đường trên nguyên mẫu. Đường thì ngọt, nhưng thứ thật sự chạy là chuỗi nguyên mẫu.»",
];

pub static VI_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "🟩✨: «Mã thoát 0 sạch sẽ. Ốc đảo chào bạn.»",
    "🟩✨: «Mọi nhánh đều đã khai rõ. Dòng nước chảy tới nơi bạn chỉ.»",
    "🟩✨: «Hàng lối ngay ngắn, không chỉ số nào đi lạc. Hành trang đã gói xong.»",
    "🟩✨: «Lò còn nóng, mọi dụng cụ đều có chuôi.»",
    "🟩✨: «Promise đã thành, không ai chặn tuyến. Đẹp.»",
    "🟩✨: «Mọi import đều phân giải, không có nút thắt vòng tròn. Chợ mở cửa.»",
    "🟩✨: «Đền thờ đứng trên nguyên mẫu, không ai làm mất this.»",
];

// ---------------------------------------------------------------------------
// Japanese (ja) tables — parallel arrays indexed by `number - 1`.
// ---------------------------------------------------------------------------

pub static JA_TITLES: &[&str] = &[
    "こんにちは、フェリス！",
    "変えられる名前",
    "再束縛しない約束",
    "プレースホルダで語る",
    "どんな種類のもの？",
    "数字のふりをしたテキスト",
    "反対の向き",
    "真理の変換器",
    "意図された空",
    "数の道具箱",
    "一歩上げる",
    "中の数を読み取る",
    "最初の分岐",
    "もう一方の岸",
    "真ん中の枝",
    "イコール3つ、驚きなし",
    "同時にふたつの鍵",
    "フォールバック",
    "反転するレンズ",
    "成り立つあいだ",
    "古典的なカウンタ",
    "値を歩く",
    "川を離れる",
    "パターンの門",
    "もうひとつの壺",
    "最後のひとつを取る",
    "壺を数える",
    "どこにある？",
    "配列への窓",
    "すべての要素にひとつの呪文",
    "篩",
    "ひとつに畳む",
    "包みを解く",
    "ラベルを読む",
    "必要なものだけ取る",
    "それぞれひとつだけ",
    "呪文に名を与える",
    "結果を返す",
    "矢",
    "親切な既定値",
    "いくつでも贈り物を",
    "引数としての関数",
    "何個届いた？",
    "鏡の中の鏡",
    "それぞれに、これを",
    "文脈を固定する",
    "いますぐ実行する",
    "箱を封じる",
    "まだここにない値",
    "それで次は？",
    "受け止める条項",
    "関数に印をつける",
    "ブロックせずに待つ",
    "守られた門",
    "時を刻む予約",
    "すべて同時に",
    "最初に答えた者",
    "何があっても",
    "次のティックの前に",
    "世界に問い合わせる",
    "扉を開く",
    "訪問者が見られるもの",
    "現代の扉",
    "棚に載せる",
    "ただひとつの主エクスポート",
    "身分証明書",
    "台帳を読む",
    "パスを組み立てる",
    "ファイルを開く",
    "外からの設定",
    "ここはどこ？",
    "書き留める",
    "最初の設計図",
    "誕生の儀式",
    "まさにこのオブジェクト",
    "クラスを代表して語る",
    "王家の血筋",
    "祖先を呼ぶ",
    "変装したメソッド",
    "扉を守る",
    "鍵のかかった部屋",
    "きみは仲間か？",
    "糖衣の下",
    "自己紹介の仕方",
];

pub static JA_CONCEPTS: &[&str] = &[
    "console.log と標準出力",
    "ブロックスコープの変数",
    "定数と意図",
    "テンプレートリテラル",
    "typeof 演算子",
    "明示的な数値変換",
    "テキストへの変換",
    "明示的な真偽判定",
    "null と undefined",
    "Math 名前空間",
    "インクリメント",
    "整数のパース",
    "条件分岐",
    "代替の枝",
    "連鎖する条件",
    "厳密等価",
    "論理積",
    "論理和と既定値",
    "否定",
    "while ループ",
    "3部構成の for ループ",
    "イテラブルの for...of",
    "早期脱出",
    "多方向分岐",
    "配列を伸ばす",
    "末尾から取り除く",
    "length プロパティ",
    "添字を探す",
    "非破壊のスライス",
    "配列の変換",
    "一致するものを残す",
    "配列の畳み込み",
    "スプレッド構文",
    "Object.keys",
    "オブジェクトの分割代入",
    "Set と一意性",
    "関数宣言",
    "値を返す",
    "アロー関数",
    "既定引数",
    "レスト引数",
    "コールバック",
    "arguments オブジェクト",
    "再帰",
    "コールバックで反復",
    "bind と部分適用",
    "即時実行式",
    "Object.freeze による不変性",
    "Promise",
    "then による連鎖",
    "拒否の処理",
    "async 関数",
    "async の中の await",
    "await と try/catch",
    "タイマー",
    "並行して待つ",
    "プロミスの競争",
    "必ず走る後片付け",
    "マイクロタスクと process.nextTick",
    "fetch で HTTP リクエスト",
    "CommonJS モジュール",
    "module.exports",
    "ES モジュール",
    "名前付きエクスポート",
    "デフォルトエクスポート",
    "package.json のフィールド",
    "JSON のパース",
    "クロスプラットフォームのパス",
    "非同期のファイル読み取り",
    "環境変数",
    "モジュールのディレクトリ",
    "JSON へのシリアライズ",
    "クラス構文",
    "コンストラクタ",
    "this の束縛",
    "静的メソッド",
    "継承",
    "super",
    "ゲッター",
    "セッターと検証",
    "プライベートフィールド",
    "インスタンス判定",
    "プロトタイプオブジェクト",
    "toString",
];

pub static JA_LORES: &[&str] = &[
    "何かが出力されるまでターミナルは暗いままです。メソッド呼び出しひとつで灯がともります。",
    "再代入が必要な値もあります。そのために JavaScript はブロックスコープを守るキーワードを用意しました。",
    "ほとんどの束縛は変わりません。そう明言すれば、エンジンも読み手も安心できます。",
    "バッククォートが文字列をテンプレートに変えます。2文字で中の式を開きます。",
    "JavaScript はどんな値の型も教えてくれます。有名なクセも含めて正直です。",
    "プラス記号は足し算ではなく連結を喜んで行います。偶然ではなく、意図して変換しましょう。",
    "数値はテキストが数値になるのと同じ方法でテキストになります。明示的な呼び出しです。",
    "どの値もすでに truthy か falsy です。この呼び出しは判断を見えるようにするだけ。",
    "undefined は「誰も設定していない」。null は「誰かが意図的に空にした」。",
    "JavaScript に通常の意味での標準ライブラリはありません。でも算術が詰まったオブジェクトならあります。",
    "2文字でちょうど1を足します。値も返すので、後置と前置の混乱が始まります。",
    "数値がテキストに埋もれていることがあります。この関数が掘り出し、第2引数が基数を正しく保ちます。",
    "言語で最も古いキーワード。ここでは条件を丸括弧で囲むのが必須です。",
    "二番目の岸に条件は要りません。最初の枝が取りこぼしたすべてを受け止めます。",
    "JavaScript に elif はありません。連鎖は2語で綴り、2番目はもう知っているキーワードです。",
    "イコール2つは型を変換して嘘をつきます。3つは型と値を正直に比べます。",
    "アンパサンド2つは「両方が成り立つ」という意味。短絡もします。左が falsy なら右は評価されません。",
    "パイプ2つは最初の truthy なオペランドを返します。だから JavaScript で最も古い既定値の書き方です。",
    "1文字で真偽を反転し、値を真偽値に変換もします。",
    "条件は毎回の反復前に再確認されます。変えるのを忘れるとプロセスは終わりません。",
    "初期化、判定、更新。セミコロンで区切られた3つの式。ここでは3番目が抜けています。",
    "for...in は鍵を、for...of は値を歩きます。配列はほぼ常に後者です。",
    "答えが見つかったら歩くのを止めます。このキーワードは最も近いループを即座に離れます。",
    "ひとつの式、多くの扉。break を忘れると次のケースへ流れ落ちます。",
    "配列は末尾で伸びます。このメソッドは新しい長さを返し、配列自体は返しません。",
    "push の鏡像。最後の要素を取り除いて返します。",
    "メソッドではなくプロパティ。括弧は不要。文字列では文字数ではなく UTF-16 単位を数えます。",
    "最初の添字か -1 を返します。厳しい findIndex は値ではなく述語を取ります。",
    "スライスは範囲をコピーし、元はそのまま。破壊的な従兄弟は splice。",
    "各要素を変換し、同じ長さの新しい配列を得ます。元はそのまま。",
    "述語が残る者を決めます。それ以外は静かに新しい配列から去ります。",
    "アキュムレータと要素をひとつずつ。第2引数は種です。必ず渡しましょう。",
    "3つの点が配列を開き、要素を新しい配列に注ぎます。浅いコピーで、深い複製ではありません。",
    "オブジェクトはプロトタイプの付いた辞書です。この静的メソッドは自身の鍵を並べます。",
    "左の波括弧が右のオブジェクトを映します。代入記号はやはり代入記号です。",
    "Set は一意な値を挿入順に保存します。length ではなく size を使います。",
    "振る舞いを定義する最も古い方法。宣言は巻き上げられるので、現れる前に呼べます。",
    "これがなければ関数は undefined と答えます。このキーワードは呼び出しも即座に終えます。",
    "小さな式なら2文字で function キーワード全体を置き換えます。this も継承します。",
    "引数に代替値を与えれば、呼び出し側は省略できます。既定値は undefined のときだけ使われます。",
    "3つの点が残りの引数をすべて本物の配列に集めます。古い arguments オブジェクトとは違います。",
    "振る舞いを関数に渡せば、適切なときに呼んでくれます。JavaScript で最も古い非同期の作法です。",
    "レスト引数の前は、余分な値を見る唯一の方法でした。配列風であって配列ではありません。",
    "各呼び出しは基底条件に厳密に近づかねばなりません。ここでの「近い」は1少ないこと。",
    "すべての要素でコールバックを走らせ、何も返しません。だから連鎖させないでください。",
    "this と一部の引数を固定した新しい関数を返します。元はそのまま。",
    "関数を括弧で囲むと式になり、末尾の括弧がその場で呼びます。",
    "浅く、非厳格モードでは静かですが、うっかりした変更を見える間違いに変えます。",
    "プロミスは未来の値の領収書です。pending、fulfilled、rejected のいずれかで、両方にはなりません。",
    "値が届いたときの処理を登録します。新しいプロミスを返すので、連鎖は平らなまま。",
    "拒否されたプロミスは、誰かが観測するまで例外になりません。このメソッドが観測します。",
    "キーワードひとつで戻り値を自動的にプロミスで包みます。ただの数値でも。",
    "止まるのはこの関数で、スレッドではありません。その間もイベントループは他の仕事をさばきます。",
    "await があれば、拒否されたプロミスは普通の捕まえられる例外になります。それが async/await の要点です。",
    "スレッドを眠らせるのではなく、あとで呼ぶようランタイムに頼みます。遅延は最小値であって約束ではありません。",
    "独立したタスクを順に await すると時間を無駄にします。この静的メソッドは同時に始めます。",
    "最初に決着したプロミスで決まります。成功でも失敗でも。タイムアウトに便利。",
    "成功のあとでも失敗のあとでも走り、結果はそのまま通します。",
    "マイクロタスクは現在の処理のあと、タイマーの前に走ります。それを予約するグローバルはここでは window ではありません。",
    "レスポンスのプロミスを返します。HTTP 404 は拒否にならないので、res.ok を確認しましょう。",
    "CommonJS は同期的にモジュールを読み、エクスポートされた値を渡します。.cjs では今も既定です。",
    "各 CommonJS ファイルは自分の exports オブジェクトを持ちます。再代入すると公開面全体が入れ替わります。",
    "ESM は標準のモジュールシステムです。静的なので、バンドラは実行前にグラフ全体を見られます。",
    "名前付きエクスポートは向こう側でも自分の名前を保ちます。import { greet } はまさにこれを見つけます。",
    "モジュールはデフォルトエクスポートをひとつだけ持てます。インポート側は好きな名前を付けられます。",
    "すべての npm プロジェクトはマニフェストを持ちます。どのツールも最初に読むのがパッケージ自身の名前です。",
    "テキストがオブジェクトになります。壊れた入力は SyntaxError を投げるので、信頼できない出所では包みましょう。",
    "スラッシュで手作業で連結しないこと。このメソッドは現在のプラットフォームの区切りを知っています。",
    "コールバック式は Node で最も古い API です。現代のコードは fs/promises と await を好みます。",
    "秘密情報はコードに置くものではありません。process オブジェクトが環境を文字列として運びます。",
    "CommonJS は現在のファイルのディレクトリを公開します。ESM では import.meta.url から導きます。",
    "オブジェクトがテキストになります。関数と undefined は静かに消えます。JSON はデータしか知りません。",
    "クラスはプロトタイプチェーンの糖衣です。内部ではメソッドは共有オブジェクトに住んでいます。",
    "new がインスタンスを作るときに走る特別なメソッド。new なしでは呼べません。",
    "this は定義時ではなく呼び出し時に決まります。継承するアロー関数は例外です。",
    "静的メソッドはインスタンスではなくクラス自身に属します。ファクトリの自然な住処です。",
    "サブクラスは親のプロトタイプを継承します。キーワードは多くの言語より長めです。",
    "サブクラスのコンストラクタは this に触れる前に親を呼ばねばなりません。このキーワードがまさにそれをします。",
    "ゲッターは括弧なしでプロパティのように読まれます。中身はやはり関数です。",
    "セッターは検証の自然な場所です。すべての代入がそこを通ります。",
    "1文字でフィールドは本当にプライベートになります。慣習ではなく言語が強制します。",
    "プロトタイプチェーンを辿るので、サブクラスのインスタンスは親のインスタンスでもあります。",
    "すべての関数は、そのインスタンスのプロトタイプになるオブジェクトを運びます。クラスはそれを隠すだけ。",
    "文字列変換、テンプレートリテラル、console.log はすべて最初にこのメソッドを探します。",
];

pub static JA_HINTS: &[&str] = &[
    "3文字。console.<何か> が一行を書き出します。",
    "3文字、var の現代的な置き換え。",
    "5文字、現代 JavaScript の既定の選択。",
    "ドル記号と開き波括弧。",
    "6文字、関数ではなく演算子。",
    "6文字、大文字始まり。組み込みのラッパーオブジェクト。",
    "6文字、大文字始まり。Number の兄弟。",
    "7文字、大文字始まり。",
    "4文字。意図された空の値。",
    "4文字、大文字始まり、自分では括弧を持ちません。",
    "プラス記号2つ、空白なし。",
    "8文字。parse + Int。",
    "2文字のあとに括弧で囲んだ条件。",
    "4文字、括弧は不要。",
    "else のあとに、同じ2文字のキーワード。",
    "3文字、すべてイコール。",
    "アンパサンド2つ、空白なし。",
    "縦棒2本。",
    "1文字、感嘆符。",
    "5文字。「〜のあいだ」。",
    "2文字のインクリメント。",
    "2文字、for の相棒。",
    "5文字。ループを砕きます。",
    "6文字のあとに括弧で囲んだ式。",
    "4文字。末尾に要素をひとつ押し込みます。",
    "3文字。コルクが抜ける音。",
    "6文字、括弧なし。",
    "7文字。index + Of。",
    "5文字、e で終わります。",
    "3文字。世界地図のこと。",
    "6文字。篩。",
    "6文字。ひとつに引き下げます。",
    "3文字、3つの点。",
    "4文字。「key」の複数形。",
    "1文字、代入演算子。",
    "3文字、大文字始まり。一意な値のコレクション。",
    "8文字のあとに名前と括弧。",
    "6文字。値を返します。",
    "イコールと大なり記号。",
    "1文字、代入記号。",
    "3文字、スプレッドと同じ点。",
    "8文字。あとで呼ばれるよう渡す関数。",
    "6文字、個数のプロパティ。",
    "1文字、減算。",
    "7文字。for + Each。",
    "4文字。関数を文脈に結びつけます。",
    "古典的な関数式を始めるキーワード。",
    "6文字。オブジェクトを読み取り専用にします。",
    "7文字、大文字始まり。非同期結果のラッパー。",
    "4文字。「そのとき」。",
    "5文字。落ちてくるプロミスを掴みます。",
    "5文字。「sync」の反対。",
    "5文字。プロミスが決着するのを待ちます。",
    "3文字。「これを試す」。",
    "10文字。set + Timeout。",
    "同じ7文字のクラスを名前空間として使います。",
    "4文字。競争。",
    "7文字。「最後に、何があっても」。",
    "7文字。Node.js のグローバルオブジェクト。",
    "5文字。何かを取りに行きます。",
    "7文字。モジュールを要求します。",
    "6文字。現在のファイルをオブジェクトとして。",
    "6文字、require の ESM 版。",
    "6文字、import の反対。",
    "7文字。他に何も指定されないときに起こること。",
    "4文字。パッケージを何と呼ぶか。",
    "5文字、stringify の反対。",
    "4文字。部品を組み合わせます。",
    "8文字。read + File。",
    "3文字。プロセスの環境。",
    "先頭にアンダースコア2つを付けた9文字。",
    "9文字。値を JSON 文字列に変えます。",
    "5文字。オブジェクトの設計図。",
    "11文字。インスタンスを組み立てるメソッド。",
    "4文字。現在のインスタンス。",
    "6文字。動かない、インスタンスごとではない。",
    "7文字。家系を伸ばします。",
    "5文字。下から見た親。",
    "3文字。得る。",
    "3文字。メソッド経由で代入します。",
    "1文字、ハッシュ記号。",
    "10文字。instance + of。",
    "9文字。クラスが建つ土台。",
    "8文字。to + String。",
];

pub static JA_CHAPTER_TITLES: &[&str] = &[
    "ターミナルの最初の一歩",
    "論理の川",
    "配列の暦",
    "コールバックの鍛冶場",
    "非同期の潮汐",
    "パッケージの市場",
    "プロトタイプの神殿",
];

pub static JA_CHAPTER_DESCS: &[&str] = &[
    "console.log、let と const、プリミティブ、そして型を初めて正直に見る。",
    "分岐、厳密等価、論理演算子、そして JavaScript のすべてのループ。",
    "push、map、filter、reduce、スプレッド、オブジェクト、分割代入、Set。",
    "宣言、アロー関数、既定値、レスト、クロージャ、コールバック、this。",
    "Promise、async/await、タイマー、Promise.all、そしてその下のイベントループ。",
    "require、module.exports、ESM の import、npm、path、fs、process.env、JSON。",
    "クラス、this、extends、super、ゲッター、プライベートフィールド、プロトタイプチェーン。",
];

pub static JA_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "🟩：「ここにコンパイラはありません。ランタイムがただ走るだけ。つまりタイポは実行時エラーになります。よく読みましょう。」",
    "🟩：「JavaScript にはイコール記号が2種類あり、仲が悪いのです。驚きが好きでなければ3つのほうを使いましょう。」",
    "🟩：「配列は JavaScript の働き者。map/filter/reduce を覚えれば、ループの半分は消えます。」",
    "🟩：「JavaScript では関数も他の値と同じです。渡し、返し、箱にしまうことができます。」",
    "🟩：「何もブロックせず、すべてが待ちます。世界が答えるあいだ、イベントループはひとつのスレッドを働かせ続けます。」",
    "🟩：「モジュールは扉がひとつの部屋。エクスポートしたものが訪問者に見えます。」",
    "🟩：「クラスはプロトタイプの糖衣です。糖衣は甘いけれど、実際に動くのはプロトタイプチェーン。」",
];

pub static JA_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "🟩✨：「終了コード0、きれいな終了。オアシスがあなたを歓迎します。」",
    "🟩✨：「すべての分岐が説明済み。流れはあなたの言うとおりに進みます。」",
    "🟩✨：「整った列、はぐれた添字なし。革袋は整理されました。」",
    "🟩✨：「鍛冶場は熱く、どの道具にも持ち手があります。」",
    "🟩✨：「プロミスは解決し、誰もスレッドを止めませんでした。美しい。」",
    "🟩✨：「import は解決し、循環の結び目もなし。市場は開いています。」",
    "🟩✨：「神殿はプロトタイプの上に立ち、誰も this を失いませんでした。」",
];
