//! Quests catalog for the Python world ("The Snake Alchemist").
//!
//! Data-only module: 8 chapters / 96 quests. Slot markers live inside `code`:
//! the first slot is `{slot}`, extra slots are `{slot2}`, `{slot3}`, ...
//! (one marker per line). `answers[i]` lists every token accepted for slot i
//! (the first one is canonical and is shown once the quest is completed);
//! `placeholders[i]` optionally reveals a visible hint for slot i.
//!
//! The `code` blocks are ALWAYS English — comments (`# ...`) and string
//! literals alike. Player-facing prose (title / concept / lore / hint) is
//! localized right here through `Loc`, so the Rust i18n tables stay clean.

use serde::Serialize;
use super::Loc;

// ---------------------------------------------------------------------------
// Chapters & Quests structures
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize)]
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

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Quest {
    pub id: &'static str,
    pub chapter_id: &'static str,
    /// Global sequential number (1..=96) — drives progress, XP chain and nav.
    pub number: u8,
    pub xp_reward: i64,
    /// Accepted tokens per slot. The FIRST token is canonical.
    pub answers: &'static [&'static [&'static str]],
    /// Shown in the empty input of slot i (`None` = keep it hidden).
    pub placeholders: &'static [Option<&'static str>],
    /// Full code block. Slot i is marked with `{slot}` for i = 1 and
    /// `{slot2}`, `{slot3}`, ... for the rest. Trailing `  # ...` becomes a
    /// comment. Comments and string literals here are ALWAYS English.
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
    /// (The HTTP layer has its own game-agnostic copy; this one is used by
    /// the catalog tests.)
    #[allow(dead_code)]
    pub fn slot_marker(i: usize) -> String {
        if i <= 1 { "{slot}".to_string() } else { format!("{{slot{i}}}") }
    }

    /// Python is case-sensitive (`True` is not `true`), so the comparison is
    /// exact — only surrounding and repeated whitespace is forgiven, which
    /// keeps answers like `yield from` comfortable to type.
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
        id: "first-steps", number: 1, icon: "🐍",
        title: super::tr("First Steps in the Grove", "Первые шаги в роще", "숲의 첫걸음"),
        desc: super::tr(
            "print(), variables, numbers and your very first conversation with the interpreter.",
            "print(), переменные, числа и первый разговор с интерпретатором.",
            "print(), 변수, 숫자, 그리고 인터프리터와의 첫 대화.",
        ),
        mascot_initial: super::tr(
            "Welcome to the greenhouse! Python reads your code line by line — no compiler scolding, just honest tracebacks.",
            "Добро пожаловать в оранжерею! Python читает код строка за строкой — без брани компилятора, только честные traceback'и.",
            "온실에 온 걸 환영해요! Python은 코드를 한 줄씩 읽어요. 컴파일러의 잔소리 대신 솔직한 트레이스백이 기다립니다.",
        ),
        mascot_success: super::tr(
            "The snake nods approvingly. That is Python's highest compliment.",
            "Змей одобрительно кивает. Это высшая похвала в Python.",
            "뱀이 고개를 끄덕였어요. 이게 Python의 최고 칭찬이랍니다.",
        ),
    },
    Chapter {
        id: "flow", number: 2, icon: "🧭",
        title: super::tr("Rivers of Control Flow", "Реки управления потоком", "제어 흐름의 강"),
        desc: super::tr(
            "Branches, loops and the four spaces that decide where your program goes.",
            "Ветвления, циклы и четыре пробела, которые решают, куда пойдёт программа.",
            "분기, 반복문, 그리고 프로그램의 길을 정하는 네 칸의 공백.",
        ),
        mascot_initial: super::tr(
            "Indentation is not decoration here — it is syntax. Four spaces, and the river changes course.",
            "Отступы здесь не украшение, а синтаксис. Четыре пробела — и река меняет русло.",
            "여기서 들여쓰기는 장식이 아니라 문법이에요. 네 칸이면 강줄기가 바뀝니다.",
        ),
        mascot_success: super::tr(
            "Smooth sailing! The current obeys your indentation.",
            "Гладкой воды! Течение слушается твоих отступов.",
            "순조로운 항해! 물살이 당신의 들여쓰기를 따르네요.",
        ),
    },
    Chapter {
        id: "collections", number: 3, icon: "🗃️",
        title: super::tr("The Collector's Satchel", "Сумка собирателя", "수집가의 주머니"),
        desc: super::tr(
            "Lists, tuples, dictionaries and sets — four ways to keep many things in one place.",
            "Списки, кортежи, словари и множества — четыре способа хранить много вещей вместе.",
            "리스트, 튜플, 딕셔너리, 집합 — 여러 값을 담는 네 가지 방법.",
        ),
        mascot_initial: super::tr(
            "A list is a row of jars, a dict is a labeled shelf. Choose the right furniture and half the bugs disappear.",
            "Список — ряд банок, словарь — полка с ярлыками. Выбери правильную мебель, и половина багов исчезнет.",
            "리스트는 병을 늘어놓은 선반, 딕셔너리는 이름표가 붙은 책장이에요. 가구를 잘 고르면 버그 절반이 사라집니다.",
        ),
        mascot_success: super::tr(
            "Everything in its jar, every jar on its shelf. Beautiful.",
            "Всё по банкам, все банки по полкам. Красота!",
            "모두 제 병에, 병은 모두 제 선반에. 아름다워요!",
        ),
    },
    Chapter {
        id: "functions", number: 4, icon: "🧩",
        title: super::tr("Workshop of Functions", "Мастерская функций", "함수의 공방"),
        desc: super::tr(
            "def, return, arguments, closures and decorators — reusable spells with names.",
            "def, return, аргументы, замыкания и декораторы — переиспользуемые заклинания с именами.",
            "def, return, 인자, 클로저, 데코레이터 — 이름을 가진 재사용 가능한 주문.",
        ),
        mascot_initial: super::tr(
            "Name a piece of work once and call it forever. That is the whole trick of functions.",
            "Назови работу один раз — и вызывай вечно. В этом весь фокус функций.",
            "한 번 이름 붙여 두면 영원히 부를 수 있어요. 그게 함수의 전부랍니다.",
        ),
        mascot_success: super::tr(
            "A tidy workshop: every tool has a handle and a home.",
            "Аккуратная мастерская: у каждого инструмента есть ручка и своё место.",
            "정돈된 공방이네요. 모든 도구에 손잡이와 자리가 있어요.",
        ),
    },
    Chapter {
        id: "strings", number: 5, icon: "📜",
        title: super::tr("Scrolls of Text", "Свитки текста", "문자의 두루마리"),
        desc: super::tr(
            "Slicing, splitting, joining and f-string formatting — text is data too.",
            "Срезы, split, join и форматирование f-строк — текст тоже данные.",
            "슬라이싱, split, join, f-string 서식 — 텍스트도 데이터예요.",
        ),
        mascot_initial: super::tr(
            "Text is the oldest interface in the world. Learn to cut it cleanly and you will never fear a log file.",
            "Текст — древнейший интерфейс мира. Научись резать его аккуратно, и логи перестанут пугать.",
            "텍스트는 세상에서 가장 오래된 인터페이스예요. 깔끔하게 다루면 로그 파일이 두렵지 않습니다.",
        ),
        mascot_success: super::tr(
            "Not a single ragged edge. The scribes would approve.",
            "Ни одного рваного края. Писцы одобрили бы.",
            "거친 모서리가 하나도 없네요. 필경사들이 좋아하겠어요.",
        ),
    },
    Chapter {
        id: "oop", number: 6, icon: "🏛️",
        title: super::tr("Temple of Classes", "Храм классов", "클래스의 신전"),
        desc: super::tr(
            "Classes, self, inheritance, dunder methods and dataclasses — blueprints for living things.",
            "Классы, self, наследование, dunder-методы и датаклассы — чертежи живых существ.",
            "클래스, self, 상속, 던더 메서드, 데이터클래스 — 살아 있는 것들의 설계도.",
        ),
        mascot_initial: super::tr(
            "A class is a cookie cutter; an object is the cookie. And `self` is simply «this very cookie».",
            "Класс — формочка для печенья, объект — само печенье. А `self` — это «вот это конкретное печенье».",
            "클래스는 쿠키 틀, 객체는 쿠키예요. `self`는 '바로 이 쿠키'를 뜻하고요.",
        ),
        mascot_success: super::tr(
            "The temple stands. Its pillars are methods and its roof is `self`.",
            "Храм стоит. Его колонны — методы, а крыша — `self`.",
            "신전이 서 있네요. 기둥은 메서드, 지붕은 `self`입니다.",
        ),
    },
    Chapter {
        id: "errors", number: 7, icon: "⚖️",
        title: super::tr("Court of Exceptions", "Суд исключений", "예외의 법정"),
        desc: super::tr(
            "try / except / finally, raise, assert, files, json and context managers.",
            "try / except / finally, raise, assert, файлы, json и контекстные менеджеры.",
            "try / except / finally, raise, assert, 파일, json, 컨텍스트 관리자.",
        ),
        mascot_initial: super::tr(
            "A traceback is not an insult — it is a map. Read the last line first, then walk upwards.",
            "Traceback — не оскорбление, а карта. Сначала читай последнюю строку, потом иди вверх.",
            "트레이스백은 모욕이 아니라 지도예요. 마지막 줄부터 읽고 위로 올라가세요.",
        ),
        mascot_success: super::tr(
            "Case dismissed: the exception was caught, judged and released.",
            "Дело закрыто: исключение поймано, рассмотрено и отпущено.",
            "사건 종결! 예외는 붙잡혀 심리되고 풀려났습니다.",
        ),
    },
    Chapter {
        id: "pythonic", number: 8, icon: "✨",
        title: super::tr("The Pythonic Path", "Питонический путь", "파이썬다운 길"),
        desc: super::tr(
            "Iterators, generators, comprehensions, lambda, sorted keys and the sacred `__main__`.",
            "Итераторы, генераторы, включения, lambda, ключи сортировки и священный `__main__`.",
            "이터레이터, 제너레이터, 컴프리헨션, lambda, 정렬 키, 그리고 신성한 `__main__`.",
        ),
        mascot_initial: super::tr(
            "There is a shorter way to write this. There is always a shorter way — but it must stay readable.",
            "Это можно написать короче. Всегда можно короче — но читаемость важнее.",
            "이건 더 짧게 쓸 수 있어요. 항상 더 짧은 길이 있죠. 단, 읽기 쉬워야 합니다.",
        ),
        mascot_success: super::tr(
            "Readable, lazy and elegant. Now *that* is Pythonic.",
            "Читаемо, лениво и элегантно. Вот это по-питоновски!",
            "읽기 쉽고 게으르고 우아하네요. 이게 바로 파이썬다운 코드예요.",
        ),
    },
];

/// Finds a quest by id ("py-01-print").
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

/// The quest immediately before (number - 1), if any — Python chain only.
pub fn prev_quest(number: u8) -> Option<&'static Quest> {
    if number <= 1 { return None; }
    QUESTS.iter().find(|q| q.number == number - 1)
}

/// The quest immediately after (number + 1), if any — Python chain only.
pub fn next_quest(number: u8) -> Option<&'static Quest> {
    QUESTS.iter().find(|q| q.number == number + 1)
}

/// All quests of a chapter, already ordered by number.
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
    // Chapter 1 — First Steps in the Grove (1..=12)
    // =====================================================================
    Quest {
        id: "py-01-print", chapter_id: "first-steps", number: 1, xp_reward: 25,
        answers: &[&["print"]], placeholders: &[Some("print")],
        code: &[
            "# The first spell of every language",
            "{slot}(\"Hello, Ferris!\")",
        ],
        title: super::tr("Hello, Ferris!", "Привет, Феррис!", "안녕, 페리스!"),
        concept: super::tr("print() and your first output", "print() и первый вывод", "print()와 첫 출력"),
        lore: super::tr(
            "The greenhouse is silent until someone speaks. One built-in call is enough to make the snake lift its head.",
            "Оранжерея молчит, пока к ней не обратятся. Одного встроенного вызова достаточно, чтобы змей поднял голову.",
            "온실은 누군가 말을 걸기 전까지 조용합니다. 내장 함수 하나면 뱀이 고개를 듭니다.",
        ),
        hint: super::tr(
            "The function that writes text to the console has five letters and starts with p.",
            "Функция, которая пишет текст в консоль, состоит из пяти букв и начинается с p.",
            "콘솔에 글자를 쓰는 함수는 다섯 글자이고 p로 시작해요.",
        ),
    },
    Quest {
        id: "py-02-energy", chapter_id: "first-steps", number: 2, xp_reward: 25,
        answers: &[&["+="]], placeholders: &[Some("+=")],
        code: &[
            "energy = 100",
            "energy {slot} 50  # add fifty more points",
            "print(energy)",
        ],
        title: super::tr("Garden Energy", "Энергия сада", "정원의 기운"),
        concept: super::tr("Variables and augmented assignment", "Переменные и оператор +=", "변수와 복합 대입"),
        lore: super::tr(
            "A variable is a jar with a name. You may refill it — but you must say so with an operator.",
            "Переменная — банка с именем. Её можно наполнять заново, но об этом нужно сказать оператором.",
            "변수는 이름표가 붙은 병이에요. 다시 채울 수 있지만 연산자로 말해 줘야 합니다.",
        ),
        hint: super::tr(
            "Combine addition and assignment into a single two-character operator.",
            "Соедини сложение и присваивание в один оператор из двух символов.",
            "덧셈과 대입을 두 글자 연산자 하나로 합쳐 보세요.",
        ),
    },
    Quest {
        id: "py-03-fstring", chapter_id: "first-steps", number: 3, xp_reward: 25,
        answers: &[&["f"]], placeholders: &[Some("f")],
        code: &[
            "name = \"Ferris\"",
            "print({slot}\"Hello, {name}!\")",
        ],
        title: super::tr("Speaking with Names", "Разговор с именами", "이름을 담은 인사"),
        concept: super::tr("f-strings and interpolation", "f-строки и подстановка", "f-string과 보간"),
        lore: super::tr(
            "Glue text and values together without a single plus sign. One letter before the quote opens the door.",
            "Склей текст и значения без единого плюса. Одна буква перед кавычкой открывает дверь.",
            "더하기 없이 텍스트와 값을 붙여 보세요. 따옴표 앞 글자 하나가 문을 열어요.",
        ),
        hint: super::tr(
            "The prefix is a single letter: the first letter of «format».",
            "Префикс — одна буква: первая буква слова «format».",
            "접두사는 한 글자, 'format'의 첫 글자예요.",
        ),
    },
    Quest {
        id: "py-04-int", chapter_id: "first-steps", number: 4, xp_reward: 25,
        answers: &[&["int"]], placeholders: &[Some("int")],
        code: &[
            "age = \"7\"",
            "# text plus a number would explode, so convert first",
            "print({slot}(age) + 1)  # 8",
        ],
        title: super::tr("Text Pretending to Be a Number", "Текст, притворяющийся числом", "숫자인 척하는 텍스트"),
        concept: super::tr("Type conversion with int()", "Преобразование типов через int()", "int()로 형 변환"),
        lore: super::tr(
            "Values from the outside world always arrive as text. Before arithmetic, invite them to become numbers.",
            "Значения из внешнего мира всегда приходят текстом. Перед арифметикой пригласи их стать числами.",
            "바깥에서 온 값은 언제나 텍스트예요. 계산 전에 숫자로 변신시켜야 합니다.",
        ),
        hint: super::tr(
            "The three-letter built-in that turns a string into an integer.",
            "Встроенная функция из трёх букв, превращающая строку в целое число.",
            "문자열을 정수로 바꾸는 세 글자 내장 함수예요.",
        ),
    },
    Quest {
        id: "py-05-type", chapter_id: "first-steps", number: 5, xp_reward: 25,
        answers: &[&["type"]], placeholders: &[Some("type")],
        code: &[
            "print({slot}(3.14))",
            "# <class 'float'>",
        ],
        title: super::tr("What Are You, Really?", "Кто ты на самом деле?", "너는 정체가 뭐니?"),
        concept: super::tr("Inspecting values with type()", "Инспекция значений через type()", "type()으로 값 검사"),
        lore: super::tr(
            "Python never lies about types — you only have to ask politely.",
            "Python никогда не врёт о типах — достаточно вежливо спросить.",
            "Python은 타입에 대해 거짓말하지 않아요. 정중히 물어보기만 하면 됩니다.",
        ),
        hint: super::tr(
            "Four letters. It answers with `<class '...'>`.",
            "Четыре буквы. Отвечает в формате `<class '...'>`.",
            "네 글자예요. `<class '...'>` 형식으로 답합니다.",
        ),
    },
    Quest {
        id: "py-06-input", chapter_id: "first-steps", number: 6, xp_reward: 25,
        answers: &[&["input"]], placeholders: &[Some("input")],
        code: &[
            "name = {slot}(\"What is your name? \")",
            "print(f\"Welcome, {name}!\")",
        ],
        title: super::tr("Listening to the Visitor", "Слушаем гостя", "방문자의 말을 듣기"),
        concept: super::tr("Reading user input", "Чтение пользовательского ввода", "사용자 입력 읽기"),
        lore: super::tr(
            "A game that never listens is just a lecture. Ask a question and the greenhouse answers.",
            "Игра, которая не слушает, — просто лекция. Задай вопрос, и оранжерея ответит.",
            "듣지 않는 게임은 그냥 강의예요. 질문을 던지면 온실이 대답합니다.",
        ),
        hint: super::tr(
            "The built-in that shows a prompt and returns the typed line as a string.",
            "Встроенная функция, которая показывает приглашение и возвращает введённую строку.",
            "프롬프트를 보여 주고 입력한 줄을 문자열로 돌려주는 내장 함수예요.",
        ),
    },
    Quest {
        id: "py-07-len", chapter_id: "first-steps", number: 7, xp_reward: 25,
        answers: &[&["len"]], placeholders: &[Some("len")],
        code: &[
            "word = \"crab\"",
            "print({slot}(word))",
        ],
        title: super::tr("Counting the Letters", "Считаем буквы", "글자 수 세기"),
        concept: super::tr("Length with len()", "Длина через len()", "len()으로 길이 구하기"),
        lore: super::tr(
            "Every collection knows its own size. You never need to count by hand.",
            "Каждая коллекция знает свой размер. Считать вручную не нужно.",
            "모든 컬렉션은 자기 크기를 알고 있어요. 직접 셀 필요가 없습니다.",
        ),
        hint: super::tr(
            "Three letters, works on strings, lists, dicts and sets alike.",
            "Три буквы; работает и со строками, и со списками, и со словарями.",
            "세 글자이고 문자열, 리스트, 딕셔너리 모두에 통합니다.",
        ),
    },
    Quest {
        id: "py-08-true", chapter_id: "first-steps", number: 8, xp_reward: 25,
        answers: &[&["True"]], placeholders: &[Some("True")],
        code: &[
            "is_ready = {slot}",
            "print(is_ready)",
        ],
        title: super::tr("The Capitalized Truth", "Правда с большой буквы", "대문자로 시작하는 진실"),
        concept: super::tr("Booleans are capitalized", "Булевы значения с большой буквы", "대문자 불리언"),
        lore: super::tr(
            "In Python the two truth values are named like ancient gods: capitalized, and unforgiving about it.",
            "В Python два значения истины названы как древние боги: с большой буквы и без снисхождения к опечаткам.",
            "Python의 두 진리값은 고대 신의 이름처럼 대문자로 시작합니다. 소문자는 용서하지 않아요.",
        ),
        hint: super::tr(
            "Not `true` — Python wants the capitalized form.",
            "Не `true` — Python требует форму с большой буквы.",
            "`true`가 아니라 대문자로 시작하는 형태예요.",
        ),
    },
    Quest {
        id: "py-09-none", chapter_id: "first-steps", number: 9, xp_reward: 25,
        answers: &[&["None"]], placeholders: &[Some("None")],
        code: &[
            "treasure = {slot}",
            "print(treasure is None)",
        ],
        title: super::tr("The Honest Emptiness", "Честная пустота", "정직한 공백"),
        concept: super::tr("None as «no value»", "None как «нет значения»", "값 없음을 뜻하는 None"),
        lore: super::tr(
            "Some jars are simply empty, and Python has a single, dignified word for that.",
            "Некоторые банки просто пусты, и у Python есть одно достойное слово для этого.",
            "어떤 병은 그냥 비어 있어요. Python에는 그걸 위한 품위 있는 단어가 하나 있습니다.",
        ),
        hint: super::tr(
            "Four letters, capitalized, means «nothing here».",
            "Четыре буквы с большой буквы означают «здесь ничего нет».",
            "대문자로 시작하는 네 글자, '여기엔 아무것도 없음'을 뜻해요.",
        ),
    },
    Quest {
        id: "py-10-sep", chapter_id: "first-steps", number: 10, xp_reward: 25,
        answers: &[&["sep"]], placeholders: &[Some("sep")],
        code: &[
            "# print() can glue several values with your own separator",
            "print(\"Ferris\", \"Garden\", {slot}=\" & \")",
        ],
        title: super::tr("The Glue Between Words", "Клей между словами", "단어 사이의 접착제"),
        concept: super::tr("Keyword arguments of print()", "Именованные аргументы print()", "print()의 키워드 인자"),
        lore: super::tr(
            "By default print() separates values with a space. You may replace that space with anything.",
            "По умолчанию print() разделяет значения пробелом. Этот пробел можно заменить чем угодно.",
            "print()는 기본적으로 값을 공백으로 구분해요. 그 공백을 무엇이든 바꿀 수 있습니다.",
        ),
        hint: super::tr(
            "Three letters: short for «separator».",
            "Три буквы: сокращение от «separator».",
            "세 글자, 'separator'의 약자예요.",
        ),
    },
    Quest {
        id: "py-11-floor", chapter_id: "first-steps", number: 11, xp_reward: 25,
        answers: &[&["//"]], placeholders: &[Some("//")],
        code: &[
            "apples = 7",
            "# how many whole pairs can we make?",
            "print(apples {slot} 2)",
        ],
        title: super::tr("Whole Pairs Only", "Только целые пары", "온전한 한 쌍만"),
        concept: super::tr("Floor division", "Целочисленное деление", "몫 나눗셈"),
        lore: super::tr(
            "One slash gives you a float. Two slashes throw away the remainder and keep the whole pairs.",
            "Один слэш даёт дробь. Два слэша отбрасывают остаток и оставляют целые пары.",
            "슬래시 하나는 소수를, 둘은 나머지를 버리고 온전한 쌍만 남깁니다.",
        ),
        hint: super::tr(
            "Two characters, both slashes.",
            "Два символа, оба — слэши.",
            "두 글자, 둘 다 슬래시예요.",
        ),
    },
    Quest {
        id: "py-12-power", chapter_id: "first-steps", number: 12, xp_reward: 25,
        answers: &[&["**"]], placeholders: &[Some("**")],
        code: &[
            "# two to the tenth power",
            "print(2 {slot} 10)",
        ],
        title: super::tr("The Doubling Rune", "Руна удвоения", "두 배의 룬"),
        concept: super::tr("Exponentiation", "Возведение в степень", "거듭제곱"),
        lore: super::tr(
            "Python has no `pow` symbol on the keyboard, so it borrowed two stars from the sky.",
            "В Python нет отдельного символа степени, поэтому он позаимствовал две звезды с неба.",
            "Python에는 거듭제곱 기호가 없어서 하늘에서 별 두 개를 빌려 왔어요.",
        ),
        hint: super::tr(
            "Two asterisks, no spaces.",
            "Две звёздочки без пробелов.",
            "별표 두 개를 붙여 쓰세요.",
        ),
    },

    // =====================================================================
    // Chapter 2 — Rivers of Control Flow (13..=24)
    // =====================================================================
    Quest {
        id: "py-13-if", chapter_id: "flow", number: 13, xp_reward: 25,
        answers: &[&["if"]], placeholders: &[Some("if")],
        code: &[
            "energy = 80",
            "{slot} energy > 50:",
            "    print(\"Strong\")",
        ],
        title: super::tr("The First Fork", "Первая развилка", "첫 갈림길"),
        concept: super::tr("Conditional branches", "Условные ветвления", "조건 분기"),
        lore: super::tr(
            "A river that never forks never chooses. The first keyword of choice is only two letters long.",
            "Река без развилок ничего не выбирает. Первое слово выбора — всего два символа.",
            "갈림길이 없는 강은 선택하지 않아요. 선택의 첫 단어는 딱 두 글자입니다.",
        ),
        hint: super::tr(
            "Two letters, followed by a condition and a colon.",
            "Две буквы, затем условие и двоеточие.",
            "두 글자 뒤에 조건과 콜론이 옵니다.",
        ),
    },
    Quest {
        id: "py-14-else", chapter_id: "flow", number: 14, xp_reward: 25,
        answers: &[&["else"]], placeholders: &[Some("else")],
        code: &[
            "energy = 20",
            "if energy > 50:",
            "    print(\"Strong\")",
            "{slot}:",
            "    print(\"Tired\")",
        ],
        title: super::tr("The Other Bank", "Другой берег", "반대편 강기슭"),
        concept: super::tr("The else branch", "Ветка else", "else 분기"),
        lore: super::tr(
            "Every fork has two banks. The second one needs no condition at all.",
            "У каждой развилки два берега. Второму условие уже не нужно.",
            "모든 갈림길에는 두 강기슭이 있어요. 두 번째에는 조건이 필요 없습니다.",
        ),
        hint: super::tr(
            "Four letters: «in every other case».",
            "Четыре буквы: «во всех остальных случаях».",
            "네 글자, '그 밖의 모든 경우'라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-15-elif", chapter_id: "flow", number: 15, xp_reward: 25,
        answers: &[&["elif"]], placeholders: &[Some("elif")],
        code: &[
            "energy = 60",
            "if energy > 80:",
            "    print(\"Full\")",
            "{slot} energy > 40:",
            "    print(\"Okay\")",
        ],
        title: super::tr("The Middle Branch", "Средняя ветка", "가운데 갈래"),
        concept: super::tr("Chained conditions", "Цепочка условий", "연쇄 조건"),
        lore: super::tr(
            "Python refuses to write `else if`. It fused the two words into one and saved you a keystroke.",
            "Python не желает писать `else if`. Он сплавил два слова в одно и сэкономил нажатие.",
            "Python은 `else if`라고 쓰지 않아요. 두 단어를 하나로 합쳐 버렸습니다.",
        ),
        hint: super::tr(
            "«Else» and «if» merged into four letters.",
            "«Else» и «if», слитые в четыре буквы.",
            "'else'와 'if'가 합쳐진 네 글자예요.",
        ),
    },
    Quest {
        id: "py-16-and", chapter_id: "flow", number: 16, xp_reward: 25,
        answers: &[&["and"]], placeholders: &[Some("and")],
        code: &[
            "energy = 80",
            "coins = 12",
            "if energy > 50 {slot} coins > 10:",
            "    print(\"Ready to travel\")",
        ],
        title: super::tr("Two Keys at Once", "Два ключа сразу", "두 개의 열쇠"),
        concept: super::tr("Boolean conjunction", "Логическое «и»", "논리곱"),
        lore: super::tr(
            "Some doors demand two keys turned at the same moment. Python spells that with a word, not a symbol.",
            "Некоторые двери требуют два ключа одновременно. Python пишет это словом, а не символом.",
            "어떤 문은 두 열쇠를 동시에 돌려야 열려요. Python은 기호 대신 단어로 씁니다.",
        ),
        hint: super::tr(
            "Three letters, the opposite of `or`.",
            "Три буквы, противоположность `or`.",
            "세 글자, `or`의 반대말이에요.",
        ),
    },
    Quest {
        id: "py-17-not", chapter_id: "flow", number: 17, xp_reward: 25,
        answers: &[&["not"]], placeholders: &[Some("not")],
        code: &[
            "sleeping = False",
            "if {slot} sleeping:",
            "    print(\"Shhh...\")",
        ],
        title: super::tr("The Inverted Lens", "Перевёрнутая линза", "뒤집힌 렌즈"),
        concept: super::tr("Negation", "Отрицание", "부정"),
        lore: super::tr(
            "Instead of comparing with `False`, simply invert the question. It reads better and never lies.",
            "Вместо сравнения с `False` просто переверни вопрос. Читается лучше и не врёт.",
            "`False`와 비교하는 대신 질문을 뒤집어 보세요. 읽기도 좋고 거짓말도 없습니다.",
        ),
        hint: super::tr(
            "Three letters that turn true into false.",
            "Три буквы, превращающие истину в ложь.",
            "참을 거짓으로 바꾸는 세 글자예요.",
        ),
    },
    Quest {
        id: "py-18-while", chapter_id: "flow", number: 18, xp_reward: 25,
        answers: &[&["while"]], placeholders: &[Some("while")],
        code: &[
            "count = 3",
            "{slot} count > 0:",
            "    print(count)",
            "    count -= 1",
        ],
        title: super::tr("As Long As It Holds", "Пока держится", "조건이 참인 동안"),
        concept: super::tr("The while loop", "Цикл while", "while 반복문"),
        lore: super::tr(
            "A loop that repeats while a condition stays true — and stops the instant it breaks.",
            "Цикл повторяется, пока условие истинно, и останавливается в миг, когда оно ломается.",
            "조건이 참인 동안 반복하고, 거짓이 되는 순간 멈춥니다.",
        ),
        hint: super::tr(
            "Five letters: «for as long as».",
            "Пять букв: «пока».",
            "다섯 글자, '~하는 동안'이라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-19-for", chapter_id: "flow", number: 19, xp_reward: 25,
        answers: &[&["for"]], placeholders: &[Some("for")],
        code: &[
            "{slot} step in range(3):",
            "    print(\"step\", step)",
        ],
        title: super::tr("Marching in Order", "Шагаем по порядку", "순서대로 걷기"),
        concept: super::tr("Iterating with for and range()", "Итерация через for и range()", "for와 range() 반복"),
        lore: super::tr(
            "Python's loop does not count — it walks through things. range() simply manufactures a row of numbers to walk on.",
            "Цикл Python не считает — он идёт по предметам. range() просто создаёт ряд чисел для прогулки.",
            "Python의 반복문은 세지 않고 '걸어갑니다'. range()는 걸을 수 있는 숫자 줄을 만들어 줄 뿐이에요.",
        ),
        hint: super::tr(
            "Three letters, the most common loop keyword in Python.",
            "Три буквы — самый частый цикл в Python.",
            "세 글자, Python에서 가장 흔한 반복 키워드예요.",
        ),
    },
    Quest {
        id: "py-20-break", chapter_id: "flow", number: 20, xp_reward: 25,
        answers: &[&["break"]], placeholders: &[Some("break")],
        code: &[
            "for n in range(10):",
            "    if n == 3:",
            "        {slot}",
            "    print(n)",
        ],
        title: super::tr("Leaving the River", "Покидая реку", "강을 떠나기"),
        concept: super::tr("Early exit with break", "Досрочный выход через break", "break로 조기 종료"),
        lore: super::tr(
            "Sometimes the answer is already found. Leave the loop immediately instead of finishing the round.",
            "Иногда ответ уже найден. Покинь цикл сразу, а не доигрывай круг до конца.",
            "때로는 답을 이미 찾았어요. 한 바퀴를 다 돌지 말고 즉시 빠져나오세요.",
        ),
        hint: super::tr(
            "Five letters: to shatter the loop from inside.",
            "Пять букв: разбить цикл изнутри.",
            "다섯 글자, 안에서 반복문을 깨뜨리는 명령이에요.",
        ),
    },
    Quest {
        id: "py-21-continue", chapter_id: "flow", number: 21, xp_reward: 25,
        answers: &[&["continue"]], placeholders: &[Some("continue")],
        code: &[
            "for n in range(5):",
            "    if n % 2 == 0:",
            "        {slot}",
            "    print(n)",
        ],
        title: super::tr("Skipping a Stone", "Пропуская камень", "돌 하나 건너뛰기"),
        concept: super::tr("Skipping an iteration", "Пропуск итерации", "반복 건너뛰기"),
        lore: super::tr(
            "Do not break the loop — just skip this one stone and keep walking.",
            "Не ломай цикл — просто пропусти этот камень и иди дальше.",
            "반복문을 깨지 말고 이 돌 하나만 건너뛰고 계속 걸으세요.",
        ),
        hint: super::tr(
            "Eight letters: «carry on with the next one».",
            "Восемь букв: «переходи к следующему».",
            "여덟 글자, '다음 것으로 넘어가기'예요.",
        ),
    },
    Quest {
        id: "py-22-for-else", chapter_id: "flow", number: 22, xp_reward: 25,
        answers: &[&["else"]], placeholders: &[Some("else")],
        code: &[
            "for n in range(3):",
            "    print(n)",
            "{slot}:",
            "    print(\"loop finished\")",
        ],
        title: super::tr("The Loop's Second Act", "Второй акт цикла", "반복문의 두 번째 막"),
        concept: super::tr("for ... else", "for ... else", "for ... else"),
        lore: super::tr(
            "Python loops have a secret second act: it plays only when the loop was never broken.",
            "У циклов Python есть тайный второй акт: он играет, только если цикл не прерывали.",
            "Python 반복문에는 숨은 두 번째 막이 있어요. 중간에 끊기지 않았을 때만 재생됩니다.",
        ),
        hint: super::tr(
            "The same four-letter word as the if-branch — but attached to the loop.",
            "То же слово из четырёх букв, что и у ветки if, но приклеенное к циклу.",
            "if 분기와 같은 네 글자 단어를 반복문에 붙입니다.",
        ),
    },
    Quest {
        id: "py-23-ternary", chapter_id: "flow", number: 23, xp_reward: 25,
        answers: &[&["if"]], placeholders: &[Some("if")],
        code: &[
            "energy = 70",
            "mood = \"happy\" {slot} energy > 50 else \"tired\"",
            "print(mood)",
        ],
        title: super::tr("One-Line Choice", "Выбор в одну строку", "한 줄 선택"),
        concept: super::tr("Conditional expression", "Условное выражение", "조건 표현식"),
        lore: super::tr(
            "A whole if/else squeezed into an expression — value first, question second.",
            "Целый if/else, сжатый в выражение: сначала значение, потом вопрос.",
            "if/else 전체를 표현식 하나로 압축했어요. 값이 먼저, 질문이 나중입니다.",
        ),
        hint: super::tr(
            "The keyword sits between the two possible values.",
            "Ключевое слово стоит между двумя возможными значениями.",
            "키워드는 두 값 사이에 놓입니다.",
        ),
    },
    Quest {
        id: "py-24-match", chapter_id: "flow", number: 24, xp_reward: 25,
        answers: &[&["case"]], placeholders: &[Some("case")],
        code: &[
            "command = \"go\"",
            "match command:",
            "    {slot} \"go\":",
            "        print(\"Walking north\")",
            "    case _:",
            "        print(\"Waiting\")",
        ],
        title: super::tr("The Pattern Gate", "Врата образцов", "패턴의 문"),
        concept: super::tr("Structural pattern matching", "Сопоставление с образцом", "구조적 패턴 매칭"),
        lore: super::tr(
            "Since Python 3.10 a single `match` can open many doors. Each door is called a… well, you'll see.",
            "С Python 3.10 один `match` открывает много дверей. Каждая дверь называется… сейчас увидишь.",
            "Python 3.10부터 `match` 하나로 여러 문을 열 수 있어요. 각 문의 이름은… 곧 알게 됩니다.",
        ),
        hint: super::tr(
            "Four letters. The wildcard branch is `_`.",
            "Четыре буквы. Ветка-джокер обозначается `_`.",
            "네 글자, 와일드카드 분기는 `_`예요.",
        ),
    },

    // =====================================================================
    // Chapter 3 — The Collector's Satchel (25..=36)
    // =====================================================================
    Quest {
        id: "py-25-append", chapter_id: "collections", number: 25, xp_reward: 25,
        answers: &[&["append"]], placeholders: &[Some("append")],
        code: &[
            "spells = [\"fire\"]",
            "spells.{slot}(\"ice\")",
            "print(spells)",
        ],
        title: super::tr("One More Jar", "Ещё одна банка", "병 하나 더"),
        concept: super::tr("Growing a list", "Рост списка", "리스트 늘리기"),
        lore: super::tr(
            "Lists grow at the right end. The method that does it is six letters long and never returns the list itself.",
            "Списки растут справа. Метод, который это делает, состоит из шести букв и не возвращает сам список.",
            "리스트는 오른쪽 끝에서 자라요. 그 일을 하는 메서드는 여섯 글자이고 리스트 자체는 돌려주지 않습니다.",
        ),
        hint: super::tr(
            "Six letters: to add one item at the end.",
            "Шесть букв: добавить один элемент в конец.",
            "여섯 글자, 끝에 하나를 더하는 메서드예요.",
        ),
    },
    Quest {
        id: "py-26-negative", chapter_id: "collections", number: 26, xp_reward: 25,
        answers: &[&["-"]], placeholders: &[Some("-")],
        code: &[
            "spells = [\"fire\", \"ice\", \"wind\"]",
            "print(spells[{slot}1])  # the last spell",
        ],
        title: super::tr("Counting from the End", "Счёт с конца", "끝에서 세기"),
        concept: super::tr("Negative indexes", "Отрицательные индексы", "음수 인덱스"),
        lore: super::tr(
            "Python indexes from the front with 0 — and from the back with a tiny minus sign.",
            "Python считает с начала с нуля, а с конца — с маленьким минусом.",
            "Python은 앞에서 0부터, 뒤에서 작은 마이너스로 셉니다.",
        ),
        hint: super::tr(
            "One character, the sign of «from the back».",
            "Один символ — знак «с конца».",
            "한 글자, '뒤에서부터'를 뜻하는 부호예요.",
        ),
    },
    Quest {
        id: "py-27-slice", chapter_id: "collections", number: 27, xp_reward: 25,
        answers: &[&["3"]], placeholders: &[Some("3")],
        code: &[
            "letters = [\"a\", \"b\", \"c\", \"d\"]",
            "print(letters[1:{slot}])  # ['b', 'c']",
        ],
        title: super::tr("A Window into the List", "Окно в список", "리스트의 창"),
        concept: super::tr("Slicing with start:stop", "Срезы start:stop", "start:stop 슬라이싱"),
        lore: super::tr(
            "A slice takes everything from `start` up to — but never including — `stop`.",
            "Срез берёт всё от `start` до `stop`, но сам `stop` не включает.",
            "슬라이스는 `start`부터 `stop` 직전까지만 가져옵니다.",
        ),
        hint: super::tr(
            "The stop index is exclusive: one past the last wanted element.",
            "Верхняя граница не включается: на единицу больше последнего нужного элемента.",
            "끝 인덱스는 포함되지 않아요. 원하는 마지막 요소보다 하나 큽니다.",
        ),
    },
    Quest {
        id: "py-28-pop", chapter_id: "collections", number: 28, xp_reward: 25,
        answers: &[&["pop"]], placeholders: &[Some("pop")],
        code: &[
            "spells = [\"fire\", \"ice\"]",
            "last = spells.{slot}()",
            "print(last, spells)",
        ],
        title: super::tr("Taking the Last One", "Забрать последний", "마지막 하나 꺼내기"),
        concept: super::tr("Removing items with pop()", "Удаление через pop()", "pop()으로 꺼내기"),
        lore: super::tr(
            "Some methods return what they removed. This one does — and the list becomes one jar shorter.",
            "Некоторые методы возвращают то, что удалили. Этот именно так и делает, а список становится короче.",
            "어떤 메서드는 지운 값을 돌려줘요. 이 메서드가 그렇고, 리스트는 한 칸 짧아집니다.",
        ),
        hint: super::tr(
            "Three letters: the sound a cork makes.",
            "Три буквы: звук, с которым вылетает пробка.",
            "세 글자, 코르크가 빠지는 소리예요.",
        ),
    },
    Quest {
        id: "py-29-sort", chapter_id: "collections", number: 29, xp_reward: 25,
        answers: &[&["sort"]], placeholders: &[Some("sort")],
        code: &[
            "nums = [3, 1, 2]",
            "nums.{slot}()",
            "print(nums)",
        ],
        title: super::tr("Putting Things in Order", "Навести порядок", "순서대로 정리하기"),
        concept: super::tr("In-place sorting", "Сортировка на месте", "제자리 정렬"),
        lore: super::tr(
            "This method changes the list itself and returns `None`. Forgetting that is a classic rite of passage.",
            "Этот метод меняет сам список и возвращает `None`. Забыть об этом — классический обряд посвящения.",
            "이 메서드는 리스트 자체를 바꾸고 `None`을 돌려줘요. 이걸 잊는 건 클래식한 통과 의례입니다.",
        ),
        hint: super::tr(
            "Four letters. The function `sorted()` returns a new list; this method does not.",
            "Четыре буквы. Функция `sorted()` возвращает новый список, а этот метод — нет.",
            "네 글자, `sorted()`는 새 리스트를 주지만 이 메서드는 아닙니다.",
        ),
    },
    Quest {
        id: "py-30-tuple", chapter_id: "collections", number: 30, xp_reward: 25,
        answers: &[&["point"]], placeholders: &[Some("point")],
        code: &[
            "point = (3, 5)",
            "x, y = {slot}",
            "print(x, y)",
        ],
        title: super::tr("Unpacking the Bundle", "Распаковка свёртка", "묶음 풀기"),
        concept: super::tr("Tuple unpacking", "Распаковка кортежа", "튜플 언패킹"),
        lore: super::tr(
            "A tuple travels as one bundle and unpacks into as many names as it has parts.",
            "Кортеж путешествует одним свёртком и распаковывается в столько имён, сколько в нём частей.",
            "튜플은 하나의 묶음으로 다니다가, 가진 만큼의 이름으로 풀립니다.",
        ),
        hint: super::tr(
            "Unpack the variable itself, not a new tuple.",
            "Распакуй саму переменную, а не новый кортеж.",
            "새 튜플이 아니라 변수 자체를 푸세요.",
        ),
    },
    Quest {
        id: "py-31-get", chapter_id: "collections", number: 31, xp_reward: 25,
        answers: &[&["get"]], placeholders: &[Some("get")],
        code: &[
            "bag = {\"coins\": 10}",
            "print(bag.{slot}(\"gems\", 0))  # 0",
            "print(bag)  # {'coins': 10} — the dict is unchanged",
        ],
        title: super::tr("The Forgiving Key", "Снисходительный ключ", "관대한 열쇠"),
        concept: super::tr("Safe dictionary access", "Безопасный доступ к словарю", "안전한 딕셔너리 접근"),
        lore: super::tr(
            "Square brackets raise KeyError on a missing key. This method offers a default instead.",
            "Квадратные скобки бросают KeyError, если ключа нет. Этот метод предлагает значение по умолчанию.",
            "대괄호는 키가 없으면 KeyError를 던져요. 이 메서드는 기본값을 대신 내밉니다.",
        ),
        hint: super::tr(
            "Three letters, the polite way to ask a dict for something.",
            "Три буквы — вежливый способ попросить что-то у словаря.",
            "세 글자, 딕셔너리에 정중히 물어보는 방법이에요.",
        ),
    },
    Quest {
        id: "py-32-dict-set", chapter_id: "collections", number: 32, xp_reward: 25,
        answers: &[&["="]], placeholders: &[Some("=")],
        code: &[
            "bag = {\"coins\": 10}",
            "bag[\"gems\"] {slot} 3",
            "print(bag)",
        ],
        title: super::tr("A New Shelf Label", "Новый ярлык на полке", "새로운 선반 이름표"),
        concept: super::tr("Adding dictionary entries", "Добавление в словарь", "딕셔너리 항목 추가"),
        lore: super::tr(
            "Assigning to a missing key does not fail — it quietly creates the shelf.",
            "Присваивание по отсутствующему ключу не падает — оно тихо создаёт полку.",
            "없는 키에 대입해도 실패하지 않아요. 조용히 선반을 만들어 냅니다.",
        ),
        hint: super::tr(
            "One character: the assignment sign.",
            "Один символ: знак присваивания.",
            "한 글자, 대입 기호예요.",
        ),
    },
    Quest {
        id: "py-33-keys", chapter_id: "collections", number: 33, xp_reward: 25,
        answers: &[&["keys"]], placeholders: &[Some("keys")],
        code: &[
            "bag = {\"coins\": 10, \"gems\": 3}",
            "for key in bag.{slot}():",
            "    print(key)",
        ],
        title: super::tr("Reading the Labels", "Читаем ярлыки", "이름표 읽기"),
        concept: super::tr("Iterating over a dict", "Обход словаря", "딕셔너리 순회"),
        lore: super::tr(
            "A dictionary can hand you its labels, its values, or both at once.",
            "Словарь может выдать ярлыки, значения или и то и другое сразу.",
            "딕셔너리는 이름표만, 값만, 또는 둘 다 건넬 수 있어요.",
        ),
        hint: super::tr(
            "Four letters: the plural of what a dict is keyed by.",
            "Четыре буквы: множественное число от того, по чему индексируется словарь.",
            "네 글자, 딕셔너리의 기준이 되는 것의 복수형이에요.",
        ),
    },
    Quest {
        id: "py-34-set", chapter_id: "collections", number: 34, xp_reward: 25,
        answers: &[&["set"]], placeholders: &[Some("set")],
        code: &[
            "votes = [\"a\", \"b\", \"a\"]",
            "unique = {slot}(votes)",
            "print(unique)",
        ],
        title: super::tr("Only One of Each", "Каждого по одному", "각각 하나씩만"),
        concept: super::tr("Deduplicating with sets", "Дедупликация через множества", "집합으로 중복 제거"),
        lore: super::tr(
            "A set refuses duplicates on principle. Feed it a noisy list, receive a calm one.",
            "Множество из принципа не терпит дубликатов. Дай ему шумный список — получишь спокойный.",
            "집합은 원칙적으로 중복을 거부해요. 시끄러운 리스트를 넣으면 조용한 것이 나옵니다.",
        ),
        hint: super::tr(
            "Three letters: the type that stores unordered unique items.",
            "Три буквы: тип, хранящий уникальные элементы без порядка.",
            "세 글자, 순서 없이 유일한 값만 담는 타입이에요.",
        ),
    },
    Quest {
        id: "py-35-comprehension", chapter_id: "collections", number: 35, xp_reward: 25,
        answers: &[&["for"]], placeholders: &[Some("for")],
        code: &[
            "squares = [n * n {slot} n in range(5)]",
            "print(squares)",
        ],
        title: super::tr("A List in One Breath", "Список на одном дыхании", "한 호흡의 리스트"),
        concept: super::tr("List comprehensions", "Списковые включения", "리스트 컴프리헨션"),
        lore: super::tr(
            "Build a list inside the brackets themselves. The keyword you need is the same one that starts a loop.",
            "Построй список прямо внутри скобок. Нужное слово — то же, что начинает цикл.",
            "대괄호 안에서 리스트를 바로 만드세요. 필요한 키워드는 반복문을 시작하는 그 단어예요.",
        ),
        hint: super::tr(
            "Three letters, borrowed from the loop syntax.",
            "Три буквы, позаимствованные из синтаксиса цикла.",
            "반복문 문법에서 빌려온 세 글자예요.",
        ),
    },
    Quest {
        id: "py-36-enumerate", chapter_id: "collections", number: 36, xp_reward: 25,
        answers: &[&["enumerate"]], placeholders: &[Some("enumerate")],
        code: &[
            "spells = [\"fire\", \"ice\"]",
            "for index, spell in {slot}(spells):",
            "    print(index, spell)",
        ],
        title: super::tr("Numbering the Jars", "Нумеруем банки", "병에 번호 붙이기"),
        concept: super::tr("Index + value with enumerate()", "Индекс + значение через enumerate()", "enumerate()로 인덱스와 값"),
        lore: super::tr(
            "Counting by hand invites off-by-one spirits. This helper hands you the index and the item together.",
            "Считать вручную — звать духов off-by-one. Этот помощник выдаёт индекс и элемент вместе.",
            "직접 세면 off-by-one 귀신이 와요. 이 도우미는 인덱스와 값을 함께 건넵니다.",
        ),
        hint: super::tr(
            "Nine letters, starts with «enum».",
            "Девять букв, начинается с «enum».",
            "아홉 글자, 'enum'으로 시작해요.",
        ),
    },

    // =====================================================================
    // Chapter 4 — Workshop of Functions (37..=48)
    // =====================================================================
    Quest {
        id: "py-37-def", chapter_id: "functions", number: 37, xp_reward: 25,
        answers: &[&["def"]], placeholders: &[Some("def")],
        code: &[
            "{slot} greet(name):",
            "    print(f\"Hello, {name}!\")",
            "",
            "greet(\"Ferris\")",
        ],
        title: super::tr("Naming a Spell", "Имя для заклинания", "주문에 이름 붙이기"),
        concept: super::tr("Defining functions", "Определение функций", "함수 정의"),
        lore: super::tr(
            "Three letters turn a block of work into a named tool you can call forever.",
            "Три буквы превращают кусок работы в именованный инструмент, который можно вызывать вечно.",
            "세 글자가 작업 덩어리를 영원히 부를 수 있는 이름난 도구로 바꿉니다.",
        ),
        hint: super::tr(
            "Three letters: short for «define».",
            "Три буквы: сокращение от «define».",
            "세 글자, 'define'의 약자예요.",
        ),
    },
    Quest {
        id: "py-38-return", chapter_id: "functions", number: 38, xp_reward: 25,
        answers: &[&["return"]], placeholders: &[Some("return")],
        code: &[
            "def double(n):",
            "    {slot} n * 2",
            "",
            "print(double(21))",
        ],
        title: super::tr("Handing Back the Result", "Вернуть результат", "결과 돌려주기"),
        concept: super::tr("Returning values", "Возврат значений", "값 반환"),
        lore: super::tr(
            "Without a return, a function answers `None` — politely, but uselessly.",
            "Без return функция отвечает `None` — вежливо, но бесполезно.",
            "return이 없으면 함수는 `None`이라고 답해요. 정중하지만 쓸모는 없죠.",
        ),
        hint: super::tr(
            "Six letters: to give a value back to the caller.",
            "Шесть букв: отдать значение вызывающему.",
            "여섯 글자, 호출한 쪽에 값을 돌려주는 명령이에요.",
        ),
    },
    Quest {
        id: "py-39-default", chapter_id: "functions", number: 39, xp_reward: 25,
        answers: &[&["="]], placeholders: &[Some("=")],
        code: &[
            "def greet(name, greeting{slot}\"Hello\"):",
            "    print(f\"{greeting}, {name}!\")",
            "",
            "greet(\"Ferris\")",
        ],
        title: super::tr("A Kind Default", "Доброе значение по умолчанию", "친절한 기본값"),
        concept: super::tr("Default parameters", "Параметры по умолчанию", "기본 매개변수"),
        lore: super::tr(
            "Give a parameter a fallback and callers may forget it without breaking anything.",
            "Дай параметру запасное значение — и вызывающий может забыть о нём без последствий.",
            "매개변수에 기본값을 주면 호출하는 쪽이 잊어도 아무 일도 일어나지 않아요.",
        ),
        hint: super::tr(
            "The same single character used for assignment.",
            "Тот же одиночный символ, что и при присваивании.",
            "대입에 쓰는 그 한 글자예요.",
        ),
    },
    Quest {
        id: "py-40-keyword", chapter_id: "functions", number: 40, xp_reward: 25,
        answers: &[&["name"]], placeholders: &[Some("name")],
        code: &[
            "def greet(name, greeting=\"Hello\"):",
            "    print(f\"{greeting}, {name}!\")",
            "",
            "greet({slot}=\"Ferris\", greeting=\"Hi\")",
        ],
        title: super::tr("Calling by Name", "Вызов по имени", "이름으로 호출하기"),
        concept: super::tr("Keyword arguments", "Именованные аргументы", "키워드 인자"),
        lore: super::tr(
            "Keyword arguments make a call self-documenting: the name travels with the value.",
            "Именованные аргументы делают вызов самодокументируемым: имя путешествует вместе со значением.",
            "키워드 인자는 호출을 스스로 설명하게 만듭니다. 이름이 값과 함께 다녀요.",
        ),
        hint: super::tr(
            "Use the first parameter's own name on the left of the equals sign.",
            "Используй имя первого параметра слева от знака равенства.",
            "등호 왼쪽에 첫 번째 매개변수의 이름을 쓰세요.",
        ),
    },
    Quest {
        id: "py-41-args", chapter_id: "functions", number: 41, xp_reward: 25,
        answers: &[&["*"]], placeholders: &[Some("*")],
        code: &[
            "def total({slot}numbers):",
            "    return sum(numbers)",
            "",
            "print(total(1, 2, 3))",
        ],
        title: super::tr("Any Number of Gifts", "Сколько угодно даров", "몇 개든 받는 선물"),
        concept: super::tr("Variadic positional arguments", "Произвольное число позиционных аргументов", "가변 위치 인자"),
        lore: super::tr(
            "One star gathers every stray positional argument into a single tuple.",
            "Одна звезда собирает все лишние позиционные аргументы в один кортеж.",
            "별표 하나가 남는 위치 인자를 모두 모아 튜플로 만듭니다.",
        ),
        hint: super::tr(
            "A single character before the parameter name.",
            "Один символ перед именем параметра.",
            "매개변수 이름 앞의 한 글자예요.",
        ),
    },
    Quest {
        id: "py-42-kwargs", chapter_id: "functions", number: 42, xp_reward: 25,
        answers: &[&["**"]], placeholders: &[Some("**")],
        code: &[
            "def show({slot}options):",
            "    for key, value in options.items():",
            "        print(key, value)",
            "",
            "show(color=\"orange\", size=3)",
        ],
        title: super::tr("A Bag of Named Gifts", "Мешок именованных даров", "이름 붙은 선물 주머니"),
        concept: super::tr("Variadic keyword arguments", "Произвольное число именованных аргументов", "가변 키워드 인자"),
        lore: super::tr(
            "Two stars gather every stray keyword argument into a dictionary.",
            "Две звезды собирают все лишние именованные аргументы в словарь.",
            "별표 두 개가 남는 키워드 인자를 모두 모아 딕셔너리로 만듭니다.",
        ),
        hint: super::tr(
            "Two characters — one more star than the positional version.",
            "Два символа — на одну звезду больше, чем у позиционной версии.",
            "두 글자, 위치 인자 버전보다 별표가 하나 더 많아요.",
        ),
    },
    Quest {
        id: "py-43-lambda", chapter_id: "functions", number: 43, xp_reward: 25,
        answers: &[&["lambda"]], placeholders: &[Some("lambda")],
        code: &[
            "double = {slot} x: x * 2",
            "print(double(21))",
        ],
        title: super::tr("A Function Without a Name", "Функция без имени", "이름 없는 함수"),
        concept: super::tr("Anonymous functions", "Анонимные функции", "익명 함수"),
        lore: super::tr(
            "For a single expression, Python offers a one-line function with a Greek letter's name.",
            "Для одного выражения Python предлагает функцию в одну строку с именем греческой буквы.",
            "표현식 하나라면 Python은 그리스 문자 이름의 한 줄 함수를 내밉니다.",
        ),
        hint: super::tr(
            "Six letters, borrowed from lambda calculus.",
            "Шесть букв, позаимствованных из лямбда-исчисления.",
            "여섯 글자, 람다 대수에서 빌려온 이름이에요.",
        ),
    },
    Quest {
        id: "py-44-nonlocal", chapter_id: "functions", number: 44, xp_reward: 25,
        answers: &[&["nonlocal"]], placeholders: &[Some("nonlocal")],
        code: &[
            "def counter():",
            "    count = 0",
            "    def step():",
            "        {slot} count",
            "        count += 1",
            "        return count",
            "    return step",
            "",
            "tick = counter()",
            "print(tick(), tick())",
        ],
        title: super::tr("Reaching One Level Out", "Дотянуться на уровень наружу", "한 단계 바깥으로"),
        concept: super::tr("Closures and nonlocal", "Замыкания и nonlocal", "클로저와 nonlocal"),
        lore: super::tr(
            "The inner function may read the outer variable freely — but writing needs a permission slip.",
            "Внутренняя функция может свободно читать внешнюю переменную, но для записи нужен пропуск.",
            "안쪽 함수는 바깥 변수를 자유롭게 읽지만, 쓰려면 허가증이 필요해요.",
        ),
        hint: super::tr(
            "Eight letters: «not from this local scope».",
            "Восемь букв: «не из этой локальной области».",
            "여덟 글자, '이 지역 범위가 아님'을 뜻해요.",
        ),
    },
    Quest {
        id: "py-45-decorator", chapter_id: "functions", number: 45, xp_reward: 25,
        answers: &[&["@"]], placeholders: &[Some("@")],
        code: &[
            "def logger(func):",
            "    def wrapper():",
            "        print(\"calling\", func.__name__)",
            "        return func()",
            "    return wrapper",
            "",
            "{slot}logger",
            "def cast():",
            "    print(\"sparkles\")",
            "",
            "cast()",
        ],
        title: super::tr("The Wrapping Sigil", "Окутывающая печать", "감싸는 표식"),
        concept: super::tr("Decorators", "Декораторы", "데코레이터"),
        lore: super::tr(
            "A decorator wraps a function in another function. The sigil that applies it is a single character.",
            "Декоратор оборачивает функцию в другую функцию. Печать, применяющая его, — один символ.",
            "데코레이터는 함수를 다른 함수로 감쌉니다. 적용하는 표식은 한 글자예요.",
        ),
        hint: super::tr(
            "One character, sitting on the line above `def`.",
            "Один символ в строке над `def`.",
            "`def` 위 줄에 놓이는 한 글자예요.",
        ),
    },
    Quest {
        id: "py-46-docstring", chapter_id: "functions", number: 46, xp_reward: 25,
        answers: &[&["__doc__"]], placeholders: &[Some("__doc__")],
        code: &[
            "def cast():",
            "    \"\"\"Cast a sparkling spell.\"\"\"",
            "    print(\"sparkles\")",
            "",
            "print(cast.{slot})",
        ],
        title: super::tr("The Hidden Inscription", "Скрытая надпись", "숨겨진 비문"),
        concept: super::tr("Docstrings", "Строки документации", "독스트링"),
        lore: super::tr(
            "The first string inside a function becomes its documentation — and lives in a dunder attribute.",
            "Первая строка внутри функции становится её документацией и живёт в dunder-атрибуте.",
            "함수 안 첫 문자열은 문서가 되어 던더 속성에 살아요.",
        ),
        hint: super::tr(
            "Double underscores around `doc`.",
            "Двойные подчёркивания вокруг `doc`.",
            "`doc` 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },
    Quest {
        id: "py-47-global", chapter_id: "functions", number: 47, xp_reward: 25,
        answers: &[&["global"]], placeholders: &[Some("global")],
        code: &[
            "score = 0",
            "",
            "def add_point():",
            "    {slot} score",
            "    score += 1",
            "",
            "add_point()",
            "print(score)",
        ],
        title: super::tr("The Shared Ledger", "Общая книга учёта", "공유 장부"),
        concept: super::tr("Module-level state", "Состояние уровня модуля", "모듈 수준 상태"),
        lore: super::tr(
            "Reaching for a module-level variable from inside a function requires an explicit declaration.",
            "Чтобы из функции изменить переменную уровня модуля, нужно явное объявление.",
            "함수 안에서 모듈 수준 변수를 바꾸려면 명시적 선언이 필요해요.",
        ),
        hint: super::tr(
            "Six letters: «the whole module can see it».",
            "Шесть букв: «видно всему модулю».",
            "여섯 글자, '모듈 전체가 볼 수 있음'을 뜻해요.",
        ),
    },
    Quest {
        id: "py-48-recursion", chapter_id: "functions", number: 48, xp_reward: 25,
        answers: &[&["1"]], placeholders: &[Some("1")],
        code: &[
            "def factorial(n):",
            "    if n <= 1:",
            "        return {slot}",
            "    return n * factorial(n - 1)",
            "",
            "print(factorial(5))",
        ],
        title: super::tr("The Mirror in the Mirror", "Зеркало в зеркале", "거울 속의 거울"),
        concept: super::tr("Recursion and the base case", "Рекурсия и базовый случай", "재귀와 기저 조건"),
        lore: super::tr(
            "A recursive function must know when to stop. That single value is the floor of the whole tower.",
            "Рекурсивная функция должна знать, когда остановиться. Это единственное значение — пол всей башни.",
            "재귀 함수는 언제 멈출지 알아야 해요. 그 값 하나가 탑의 바닥입니다.",
        ),
        hint: super::tr(
            "Zero factorial is one — and so is one factorial.",
            "Ноль факториал равен единице, и один факториал тоже.",
            "0!도 1이고 1!도 1이에요.",
        ),
    },

    // =====================================================================
    // Chapter 5 — Scrolls of Text (49..=60)
    // =====================================================================
    Quest {
        id: "py-49-upper", chapter_id: "strings", number: 49, xp_reward: 25,
        answers: &[&["upper"]], placeholders: &[Some("upper")],
        code: &[
            "name = \"ferris\"",
            "print(name.{slot}())  # FERRIS",
        ],
        title: super::tr("Shouting Politely", "Вежливый крик", "정중한 외침"),
        concept: super::tr("Changing case", "Изменение регистра", "대소문자 바꾸기"),
        lore: super::tr(
            "Strings are immutable, so case methods return a brand-new string and leave the original untouched.",
            "Строки неизменяемы, поэтому методы регистра возвращают новую строку, не трогая исходную.",
            "문자열은 불변이에요. 그래서 대소문자 메서드는 원본을 두고 새 문자열을 돌려줍니다.",
        ),
        hint: super::tr(
            "Five letters: to make everything capital.",
            "Пять букв: сделать всё заглавным.",
            "다섯 글자, 모두 대문자로 만드는 메서드예요.",
        ),
    },
    Quest {
        id: "py-50-strip", chapter_id: "strings", number: 50, xp_reward: 25,
        answers: &[&["strip"]], placeholders: &[Some("strip")],
        code: &[
            "raw = \"  ferris  \"",
            "print(f\"[{raw.{slot}()}]\")  # [ferris]",
        ],
        title: super::tr("Trimming the Edges", "Обрезаем края", "가장자리 다듬기"),
        concept: super::tr("Removing whitespace", "Удаление пробелов по краям", "공백 제거"),
        lore: super::tr(
            "User input arrives wrapped in invisible spaces. One method removes them from both ends at once.",
            "Пользовательский ввод приходит завёрнутым в невидимые пробелы. Один метод убирает их с обоих концов.",
            "사용자 입력은 보이지 않는 공백에 싸여 도착해요. 메서드 하나가 양끝을 한 번에 정리합니다.",
        ),
        hint: super::tr(
            "Five letters: to peel the edges off.",
            "Пять букв: снять кожуру с краёв.",
            "다섯 글자, 가장자리를 벗겨 내는 메서드예요.",
        ),
    },
    Quest {
        id: "py-51-split", chapter_id: "strings", number: 51, xp_reward: 25,
        answers: &[&["split"]], placeholders: &[Some("split")],
        code: &[
            "line = \"fire,ice,wind\"",
            "print(line.{slot}(\",\"))",
        ],
        title: super::tr("Breaking the Seal", "Сломать печать", "봉인 깨기"),
        concept: super::tr("Splitting text into a list", "Разбиение текста в список", "텍스트를 리스트로 나누기"),
        lore: super::tr(
            "One string enters, a list of strings leaves. The separator decides where the cuts fall.",
            "Входит одна строка, выходит список строк. Разделитель решает, где пройдут разрезы.",
            "문자열 하나가 들어가고 문자열 리스트가 나옵니다. 구분자가 어디를 자를지 정해요.",
        ),
        hint: super::tr(
            "Five letters, the inverse of `join`.",
            "Пять букв, обратный `join`.",
            "다섯 글자, `join`의 반대예요.",
        ),
    },
    Quest {
        id: "py-52-join", chapter_id: "strings", number: 52, xp_reward: 25,
        answers: &[&["join"]], placeholders: &[Some("join")],
        code: &[
            "words = [\"fire\", \"ice\", \"wind\"]",
            "print(\" + \".{slot}(words))",
        ],
        title: super::tr("Weaving the Strands", "Сплетаем нити", "실 가닥 엮기"),
        concept: super::tr("Joining a list into text", "Склейка списка в текст", "리스트를 텍스트로 합치기"),
        lore: super::tr(
            "The separator stands in front and calls the method; the list is the guest.",
            "Разделитель стоит впереди и вызывает метод; список — гость.",
            "구분자가 앞에 서서 메서드를 부르고, 리스트는 손님으로 옵니다.",
        ),
        hint: super::tr(
            "Four letters. Note the unusual order: separator first.",
            "Четыре буквы. Обрати внимание на необычный порядок: сначала разделитель.",
            "네 글자, 순서가 특이해요. 구분자가 먼저입니다.",
        ),
    },
    Quest {
        id: "py-53-replace", chapter_id: "strings", number: 53, xp_reward: 25,
        answers: &[&["replace"]], placeholders: &[Some("replace")],
        code: &[
            "text = \"I like crabs\"",
            "print(text.{slot}(\"crabs\", \"ferris\"))",
        ],
        title: super::tr("Swapping the Words", "Подмена слов", "단어 바꾸기"),
        concept: super::tr("Replacing substrings", "Замена подстрок", "부분 문자열 교체"),
        lore: super::tr(
            "Find and substitute, all in one call — and the original string still remembers its old self.",
            "Найти и заменить одним вызовом — а исходная строка всё ещё помнит себя прежней.",
            "찾아서 바꾸기를 한 번에. 원본 문자열은 예전 모습을 그대로 기억합니다.",
        ),
        hint: super::tr(
            "Seven letters: to put something in place of another.",
            "Семь букв: поставить одно на место другого.",
            "일곱 글자, 다른 것을 대신 넣는 메서드예요.",
        ),
    },
    Quest {
        id: "py-54-startswith", chapter_id: "strings", number: 54, xp_reward: 25,
        answers: &[&["startswith"]], placeholders: &[Some("startswith")],
        code: &[
            "name = \"ferris.py\"",
            "print(name.{slot}(\"ferris\"))",
        ],
        title: super::tr("The First Letters", "Первые буквы", "첫 글자들"),
        concept: super::tr("Prefix checks", "Проверка префикса", "접두사 확인"),
        lore: super::tr(
            "Ask a string whether it begins with something. It answers True or False, never a lecture.",
            "Спроси строку, начинается ли она с чего-то. Она ответит True или False, без лекций.",
            "문자열에게 무엇으로 시작하는지 물어보세요. True 아니면 False로만 답합니다.",
        ),
        hint: super::tr(
            "Ten letters: `start` + `with`.",
            "Десять букв: `start` + `with`.",
            "열 글자, `start` + `with`예요.",
        ),
    },
    Quest {
        id: "py-55-find", chapter_id: "strings", number: 55, xp_reward: 25,
        answers: &[&["find"]], placeholders: &[Some("find")],
        code: &[
            "text = \"hello ferris\"",
            "# searching for a word that is not there",
            "print(text.{slot}(\"dragon\"))  # -1",
        ],
        title: super::tr("Where Does It Hide?", "Где оно прячется?", "어디에 숨어 있나요?"),
        concept: super::tr("Locating a substring", "Поиск подстроки", "부분 문자열 위치 찾기"),
        lore: super::tr(
            "The answer is an index — or -1 when the substring is nowhere to be found.",
            "Ответ — индекс, или -1, если подстроки нигде нет.",
            "답은 인덱스이고, 없으면 -1입니다.",
        ),
        hint: super::tr(
            "Four letters. Its stricter sibling raises instead of returning -1.",
            "Четыре буквы. Его строгий брат бросает исключение вместо -1.",
            "네 글자, 엄격한 형제는 -1 대신 예외를 던져요.",
        ),
    },
    Quest {
        id: "py-56-count", chapter_id: "strings", number: 56, xp_reward: 25,
        answers: &[&["count"]], placeholders: &[Some("count")],
        code: &[
            "text = \"crab crab crab\"",
            "print(text.{slot}(\"crab\"))",
        ],
        title: super::tr("How Many Crabs?", "Сколько крабов?", "게가 몇 마리?"),
        concept: super::tr("Counting occurrences", "Подсчёт вхождений", "등장 횟수 세기"),
        lore: super::tr(
            "No loop required: the string already knows how many times each guest appears.",
            "Цикл не нужен: строка сама знает, сколько раз появляется каждый гость.",
            "반복문이 필요 없어요. 문자열은 각 손님이 몇 번 나왔는지 이미 알고 있습니다.",
        ),
        hint: super::tr(
            "Five letters, the same word as the verb «to count».",
            "Пять букв, то же слово, что глагол «считать».",
            "다섯 글자, '세다'라는 동사와 같은 단어예요.",
        ),
    },
    Quest {
        id: "py-57-format", chapter_id: "strings", number: 57, xp_reward: 25,
        answers: &[&["2"]], placeholders: &[Some("2")],
        code: &[
            "price = 12.5",
            "print(f\"{price:.{slot}f} coins\")  # 12.50 coins",
        ],
        title: super::tr("Two Digits of Gold", "Две цифры золота", "금화의 소수 두 자리"),
        concept: super::tr("Format specs inside f-strings", "Спецификаторы формата в f-строках", "f-string 서식 지정자"),
        lore: super::tr(
            "After the colon, an f-string accepts a tiny formatting language: precision, width, alignment.",
            "После двоеточия f-строка принимает мини-язык форматирования: точность, ширина, выравнивание.",
            "콜론 뒤에서 f-string은 작은 서식 언어를 받아들여요. 정밀도, 너비, 정렬 같은 것들입니다.",
        ),
        hint: super::tr(
            "The number of digits after the decimal point in `12.50`.",
            "Сколько цифр после точки в `12.50`?",
            "`12.50`에서 소수점 아래 숫자는 몇 개일까요?",
        ),
    },
    Quest {
        id: "py-58-raw", chapter_id: "strings", number: 58, xp_reward: 25,
        answers: &[&["r"]], placeholders: &[Some("r")],
        code: &[
            "# without the prefix \\t would become a tab",
            "path = {slot}\"C:\\temp\\new\"",
            "print(path)",
        ],
        title: super::tr("The Literal Path", "Буквальный путь", "그대로의 경로"),
        concept: super::tr("Raw strings", "Сырые строки", "원시 문자열"),
        lore: super::tr(
            "Backslashes in Windows paths are escape characters — unless you forbid the string from interpreting them.",
            "Обратные слэши в путях Windows — это escape-символы, если запретить строке их толковать.",
            "Windows 경로의 역슬래시는 이스케이프 문자예요. 문자열이 해석하지 못하게 막으면 달라집니다.",
        ),
        hint: super::tr(
            "One letter before the quote: short for «raw».",
            "Одна буква перед кавычкой: сокращение от «raw».",
            "따옴표 앞 한 글자, 'raw'의 약자예요.",
        ),
    },
    Quest {
        id: "py-59-in", chapter_id: "strings", number: 59, xp_reward: 25,
        answers: &[&["in"]], placeholders: &[Some("in")],
        code: &[
            "text = \"the crab garden\"",
            "if \"crab\" {slot} text:",
            "    print(\"Found it\")",
        ],
        title: super::tr("Is It Inside?", "Есть ли внутри?", "안에 있나요?"),
        concept: super::tr("Membership tests", "Проверка вхождения", "포함 여부 검사"),
        lore: super::tr(
            "The same keyword works for strings, lists, dicts and sets. It always asks the same question.",
            "Одно и то же слово работает для строк, списков, словарей и множеств. Вопрос всегда один.",
            "같은 키워드가 문자열, 리스트, 딕셔너리, 집합에 모두 통합니다. 묻는 것은 늘 같아요.",
        ),
        hint: super::tr(
            "Two letters, the most Pythonic membership operator.",
            "Две буквы — самый питонический оператор вхождения.",
            "두 글자, 가장 파이썬다운 포함 연산자예요.",
        ),
    },
    Quest {
        id: "py-60-title", chapter_id: "strings", number: 60, xp_reward: 25,
        answers: &[&["title"]], placeholders: &[Some("title")],
        code: &[
            "name = \"ferris the crab\"",
            "print(name.{slot}())  # Ferris The Crab",
        ],
        title: super::tr("A Name Fit for a Cover", "Имя для обложки", "표지에 어울리는 이름"),
        concept: super::tr("Capitalizing every word", "Заглавные буквы в каждом слове", "각 단어 첫 글자 대문자"),
        lore: super::tr(
            "Not the same as `capitalize()`: this method treats every word as the start of something.",
            "Это не `capitalize()`: метод считает каждое слово началом чего-то нового.",
            "`capitalize()`와 달라요. 이 메서드는 모든 단어를 무언가의 시작으로 봅니다.",
        ),
        hint: super::tr(
            "Five letters, the word for the name of a book.",
            "Пять букв — слово, которым называют название книги.",
            "다섯 글자, 책 이름을 뜻하는 단어예요.",
        ),
    },

    // =====================================================================
    // Chapter 6 — Temple of Classes (61..=72)
    // =====================================================================
    Quest {
        id: "py-61-class", chapter_id: "oop", number: 61, xp_reward: 25,
        answers: &[&["class"]], placeholders: &[Some("class")],
        code: &[
            "{slot} Crab:",
            "    pass",
            "",
            "crab = Crab()",
            "print(crab)",
        ],
        title: super::tr("The First Blueprint", "Первый чертёж", "첫 설계도"),
        concept: super::tr("Defining a class", "Определение класса", "클래스 정의"),
        lore: super::tr(
            "A class is a blueprint; an object is the house built from it. Five letters lay the foundation.",
            "Класс — чертёж, объект — дом, построенный по нему. Пять букв закладывают фундамент.",
            "클래스는 설계도, 객체는 그 설계도로 지은 집이에요. 다섯 글자가 기초를 놓습니다.",
        ),
        hint: super::tr(
            "Five letters, the same word as «a group of students».",
            "Пять букв — то же слово, что «класс учеников».",
            "다섯 글자, '학급'을 뜻하는 그 단어예요.",
        ),
    },
    Quest {
        id: "py-62-init", chapter_id: "oop", number: 62, xp_reward: 25,
        answers: &[&["__init__"]], placeholders: &[Some("__init__")],
        code: &[
            "class Crab:",
            "    def {slot}(self, name):",
            "        self.name = name",
            "",
            "crab = Crab(\"Ferris\")",
            "print(crab.name)",
        ],
        title: super::tr("The Birth Ritual", "Ритуал рождения", "탄생 의식"),
        concept: super::tr("Constructors", "Конструкторы", "생성자"),
        lore: super::tr(
            "This method runs automatically the moment an object is born. Its name wears double underscores.",
            "Этот метод запускается сам в момент рождения объекта. Его имя носит двойные подчёркивания.",
            "이 메서드는 객체가 태어나는 순간 자동으로 실행돼요. 이름에 밑줄이 두 개씩 붙습니다.",
        ),
        hint: super::tr(
            "Double underscores around `init`.",
            "Двойные подчёркивания вокруг `init`.",
            "`init` 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },
    Quest {
        id: "py-63-self", chapter_id: "oop", number: 63, xp_reward: 25,
        answers: &[&["self"]], placeholders: &[Some("self")],
        code: &[
            "class Crab:",
            "    def __init__(self, name):",
            "        {slot}.name = name",
            "",
            "crab = Crab(\"Ferris\")",
            "print(crab.name)",
        ],
        title: super::tr("This Very Crab", "Именно этот краб", "바로 이 게"),
        concept: super::tr("Instance references", "Ссылка на экземпляр", "인스턴스 참조"),
        lore: super::tr(
            "Inside a method, the first parameter is the object itself. Python passes it silently.",
            "Внутри метода первый параметр — сам объект. Python передаёт его молча.",
            "메서드 안에서 첫 매개변수는 객체 자신이에요. Python이 조용히 넘겨줍니다.",
        ),
        hint: super::tr(
            "Four letters: the conventional name of the instance.",
            "Четыре буквы: общепринятое имя экземпляра.",
            "네 글자, 인스턴스의 관례적인 이름이에요.",
        ),
    },
    Quest {
        id: "py-64-method", chapter_id: "oop", number: 64, xp_reward: 25,
        answers: &[&["self"]], placeholders: &[Some("self")],
        code: &[
            "class Crab:",
            "    def wave({slot}):",
            "        print(\"hello\")",
            "",
            "Crab().wave()",
        ],
        title: super::tr("A Gesture of Its Own", "Собственный жест", "자기만의 몸짓"),
        concept: super::tr("Methods take self", "Методы принимают self", "메서드와 self"),
        lore: super::tr(
            "Forget the first parameter and the call explodes with a TypeError about arguments.",
            "Забудь первый параметр — и вызов рухнет с TypeError про аргументы.",
            "첫 매개변수를 잊으면 인자에 관한 TypeError와 함께 무너집니다.",
        ),
        hint: super::tr(
            "Even a method that uses no data still declares this parameter.",
            "Даже метод, не использующий данные, объявляет этот параметр.",
            "데이터를 쓰지 않는 메서드도 이 매개변수는 선언합니다.",
        ),
    },
    Quest {
        id: "py-65-inherit", chapter_id: "oop", number: 65, xp_reward: 25,
        answers: &[&["Crab"]], placeholders: &[Some("Crab")],
        code: &[
            "class Crab:",
            "    def wave(self):",
            "        print(\"hello\")",
            "",
            "class KingCrab({slot}):",
            "    pass",
            "",
            "KingCrab().wave()",
        ],
        title: super::tr("The Royal Bloodline", "Королевская кровь", "왕가의 혈통"),
        concept: super::tr("Inheritance", "Наследование", "상속"),
        lore: super::tr(
            "A subclass inherits every method of its parent — put the parent's name in the parentheses.",
            "Подкласс наследует все методы родителя — впиши имя родителя в скобки.",
            "서브클래스는 부모의 모든 메서드를 물려받아요. 괄호 안에 부모 이름을 넣으세요.",
        ),
        hint: super::tr(
            "The class defined three lines above.",
            "Класс, определённый тремя строками выше.",
            "세 줄 위에 정의된 클래스예요.",
        ),
    },
    Quest {
        id: "py-66-super", chapter_id: "oop", number: 66, xp_reward: 25,
        answers: &[&["super"]], placeholders: &[Some("super")],
        code: &[
            "class Crab:",
            "    def __init__(self, name):",
            "        self.name = name",
            "",
            "class KingCrab(Crab):",
            "    def __init__(self, name):",
            "        {slot}().__init__(name)",
            "        self.crown = True",
            "",
            "king = KingCrab(\"Ferris\")",
            "print(king.name, king.crown)",
        ],
        title: super::tr("Calling the Ancestor", "Зов предка", "조상 부르기"),
        concept: super::tr("Delegating with super()", "Делегирование через super()", "super()로 위임"),
        lore: super::tr(
            "When a child overrides a method, it may still ask the parent to do its part.",
            "Когда ребёнок переопределяет метод, он всё ещё может попросить родителя сделать свою часть.",
            "자식이 메서드를 재정의해도 부모에게 자기 몫을 부탁할 수 있어요.",
        ),
        hint: super::tr(
            "Five letters: the built-in that returns the parent object.",
            "Пять букв: встроенная функция, возвращающая родительский объект.",
            "다섯 글자, 부모 객체를 돌려주는 내장 함수예요.",
        ),
    },
    Quest {
        id: "py-67-str", chapter_id: "oop", number: 67, xp_reward: 25,
        answers: &[&["__str__"]], placeholders: &[Some("__str__")],
        code: &[
            "class Crab:",
            "    def {slot}(self):",
            "        return \"Ferris the crab\"",
            "",
            "print(Crab())",
        ],
        title: super::tr("How to Introduce Yourself", "Как представиться", "자기소개 방법"),
        concept: super::tr("The __str__ dunder", "Dunder-метод __str__", "__str__ 던더 메서드"),
        lore: super::tr(
            "print() asks the object for its human-readable face. This dunder supplies it.",
            "print() просит объект показать человеческое лицо. Этот dunder его и предоставляет.",
            "print()는 객체에게 사람이 읽을 얼굴을 요청해요. 이 던더가 그것을 제공합니다.",
        ),
        hint: super::tr(
            "Double underscores around `str`.",
            "Двойные подчёркивания вокруг `str`.",
            "`str` 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },
    Quest {
        id: "py-68-eq", chapter_id: "oop", number: 68, xp_reward: 25,
        answers: &[&["__eq__"]], placeholders: &[Some("__eq__")],
        code: &[
            "class Crab:",
            "    def __init__(self, name):",
            "        self.name = name",
            "",
            "    def {slot}(self, other):",
            "        return self.name == other.name",
            "",
            "print(Crab(\"Ferris\") == Crab(\"Ferris\"))",
        ],
        title: super::tr("Two Crabs, One Name", "Два краба, одно имя", "두 게, 같은 이름"),
        concept: super::tr("Equality by value", "Равенство по значению", "값 기준 동등성"),
        lore: super::tr(
            "By default objects compare by identity. This dunder teaches them to compare by content.",
            "По умолчанию объекты сравниваются по идентичности. Этот dunder учит их сравнивать по содержимому.",
            "기본적으로 객체는 동일성으로 비교해요. 이 던더는 내용으로 비교하도록 가르칩니다.",
        ),
        hint: super::tr(
            "Double underscores around `eq` (equality).",
            "Двойные подчёркивания вокруг `eq` (equality).",
            "`eq`(equality) 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },
    Quest {
        id: "py-69-len", chapter_id: "oop", number: 69, xp_reward: 25,
        answers: &[&["__len__"]], placeholders: &[Some("__len__")],
        code: &[
            "class Bag:",
            "    def __init__(self, items):",
            "        self.items = items",
            "",
            "    def {slot}(self):",
            "        return len(self.items)",
            "",
            "print(len(Bag([1, 2, 3])))",
        ],
        title: super::tr("How Full Is the Bag?", "Насколько полна сумка?", "주머니가 얼마나 찼나요?"),
        concept: super::tr("The __len__ dunder", "Dunder-метод __len__", "__len__ 던더 메서드"),
        lore: super::tr(
            "`len()` is not magic — it simply calls this dunder on your object.",
            "`len()` — не магия: он просто вызывает этот dunder у твоего объекта.",
            "`len()`은 마법이 아니에요. 객체의 이 던더를 부를 뿐입니다.",
        ),
        hint: super::tr(
            "Double underscores around `len`.",
            "Двойные подчёркивания вокруг `len`.",
            "`len` 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },
    Quest {
        id: "py-70-property", chapter_id: "oop", number: 70, xp_reward: 25,
        answers: &[&["@property"]], placeholders: &[Some("@property")],
        code: &[
            "class Crab:",
            "    def __init__(self):",
            "        self._energy = 100",
            "",
            "    {slot}",
            "    def energy(self):",
            "        return self._energy",
            "",
            "print(Crab().energy)",
        ],
        title: super::tr("A Method in Disguise", "Метод под маскировкой", "변장한 메서드"),
        concept: super::tr("Computed attributes", "Вычисляемые атрибуты", "계산된 속성"),
        lore: super::tr(
            "This decorator lets a method be read like a plain attribute — no parentheses at the call site.",
            "Этот декоратор позволяет читать метод как обычный атрибут — без скобок при обращении.",
            "이 데코레이터는 메서드를 평범한 속성처럼 읽게 해요. 호출할 때 괄호가 없습니다.",
        ),
        hint: super::tr(
            "A decorator: `@` plus the word «property».",
            "Декоратор: `@` плюс слово «property».",
            "데코레이터예요. `@`와 'property'를 붙여 씁니다.",
        ),
    },
    Quest {
        id: "py-71-classmethod", chapter_id: "oop", number: 71, xp_reward: 25,
        answers: &[&["classmethod"]], placeholders: &[Some("classmethod")],
        code: &[
            "class Crab:",
            "    @{slot}",
            "    def species(cls):",
            "        return cls.__name__",
            "",
            "print(Crab.species())",
        ],
        title: super::tr("Speaking for the Species", "Говорить за весь вид", "종족을 대표하여"),
        concept: super::tr("Class methods", "Методы класса", "클래스 메서드"),
        lore: super::tr(
            "A class method receives the class, not the instance. Its first parameter is conventionally `cls`.",
            "Метод класса получает класс, а не экземпляр. Его первый параметр традиционно называется `cls`.",
            "클래스 메서드는 인스턴스가 아니라 클래스를 받아요. 첫 매개변수는 관례적으로 `cls`입니다.",
        ),
        hint: super::tr(
            "Eleven letters: `class` + `method`.",
            "Одиннадцать букв: `class` + `method`.",
            "열한 글자, `class` + `method`예요.",
        ),
    },
    Quest {
        id: "py-72-dataclass", chapter_id: "oop", number: 72, xp_reward: 25,
        answers: &[&["@dataclass"]], placeholders: &[Some("@dataclass")],
        code: &[
            "from dataclasses import dataclass",
            "",
            "{slot}",
            "class Crab:",
            "    name: str",
            "    energy: int = 100",
            "",
            "print(Crab(\"Ferris\"))",
        ],
        title: super::tr("The Self-Writing Blueprint", "Самопишущийся чертёж", "스스로 쓰이는 설계도"),
        concept: super::tr("Dataclasses", "Датаклассы", "데이터클래스"),
        lore: super::tr(
            "One decorator writes __init__, __repr__ and __eq__ for you, based on the annotations.",
            "Один декоратор пишет __init__, __repr__ и __eq__ за тебя, опираясь на аннотации.",
            "데코레이터 하나가 애너테이션을 보고 __init__, __repr__, __eq__를 대신 써 줍니다.",
        ),
        hint: super::tr(
            "A decorator: `@` plus «dataclass».",
            "Декоратор: `@` плюс «dataclass».",
            "데코레이터예요. `@`와 'dataclass'를 붙여 씁니다.",
        ),
    },

    // =====================================================================
    // Chapter 7 — Court of Exceptions (73..=84)
    // =====================================================================
    Quest {
        id: "py-73-try", chapter_id: "errors", number: 73, xp_reward: 25,
        answers: &[&["try"]], placeholders: &[Some("try")],
        code: &[
            "{slot}:",
            "    number = int(\"abc\")",
            "except ValueError:",
            "    print(\"Not a number\")",
        ],
        title: super::tr("The Guarded Gate", "Охраняемые врата", "지켜진 문"),
        concept: super::tr("Guarding risky code", "Защита опасного кода", "위험한 코드 보호"),
        lore: super::tr(
            "Wrap the risky line in a guarded block. If it explodes, the court is already prepared.",
            "Оберни опасную строку в охраняемый блок. Если рванёт — суд уже готов.",
            "위험한 줄을 보호 블록으로 감싸세요. 터져도 법정은 준비되어 있습니다.",
        ),
        hint: super::tr(
            "Three letters: «attempt this».",
            "Три буквы: «попробуй это».",
            "세 글자, '이걸 시도해 봐'라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-74-except", chapter_id: "errors", number: 74, xp_reward: 25,
        answers: &[&["except"]], placeholders: &[Some("except")],
        code: &[
            "try:",
            "    number = int(\"abc\")",
            "{slot} ValueError:",
            "    print(\"Not a number\")",
        ],
        title: super::tr("The Catch Clause", "Статья о поимке", "붙잡는 조항"),
        concept: super::tr("Catching exceptions", "Перехват исключений", "예외 잡기"),
        lore: super::tr(
            "Name the exact exception you expect. A blanket catch hides the bugs you actually need to see.",
            "Называй точное исключение, которое ждёшь. Глухой перехват скрывает баги, которые нужно видеть.",
            "예상하는 예외를 정확히 지정하세요. 무차별 catch는 꼭 봐야 할 버그를 숨깁니다.",
        ),
        hint: super::tr(
            "Six letters: «but in case of».",
            "Шесть букв: «а в случае».",
            "여섯 글자, '~한 경우에는'이라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-75-valueerror", chapter_id: "errors", number: 75, xp_reward: 25,
        answers: &[&["ValueError"]], placeholders: &[Some("ValueError")],
        code: &[
            "try:",
            "    number = int(\"abc\")",
            "except {slot}:",
            "    print(\"Not a number\")",
        ],
        title: super::tr("The Right Culprit", "Настоящий виновник", "진짜 범인"),
        concept: super::tr("Specific exception types", "Конкретные типы исключений", "구체적 예외 타입"),
        lore: super::tr(
            "`int()` does not raise TypeError when the text is wrong — it raises a different, very specific error.",
            "`int()` не бросает TypeError, когда текст плохой — он бросает другую, очень конкретную ошибку.",
            "`int()`는 텍스트가 이상할 때 TypeError가 아니라 아주 구체적인 다른 오류를 던져요.",
        ),
        hint: super::tr(
            "Two words glued together: the problem is the *value*.",
            "Два слова слитно: проблема в *значении*.",
            "두 단어를 붙여 써요. 문제는 *값*에 있습니다.",
        ),
    },
    Quest {
        id: "py-76-finally", chapter_id: "errors", number: 76, xp_reward: 25,
        answers: &[&["finally"]], placeholders: &[Some("finally")],
        code: &[
            "try:",
            "    print(\"working\")",
            "{slot}:",
            "    print(\"cleanup\")",
        ],
        title: super::tr("Whatever Happens", "Что бы ни случилось", "무슨 일이 있어도"),
        concept: super::tr("Cleanup that always runs", "Очистка, которая всегда выполняется", "항상 실행되는 정리"),
        lore: super::tr(
            "This block runs whether the try succeeded, failed, or even returned early.",
            "Этот блок выполняется независимо от того, успешен try, провален или даже завершился досрочно.",
            "이 블록은 try가 성공하든 실패하든, 심지어 일찍 반환해도 실행됩니다.",
        ),
        hint: super::tr(
            "Seven letters: «in the end, no matter what».",
            "Семь букв: «в конце, что бы ни было».",
            "일곱 글자, '무슨 일이 있어도 결국'이라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-77-raise", chapter_id: "errors", number: 77, xp_reward: 25,
        answers: &[&["raise"]], placeholders: &[Some("raise")],
        code: &[
            "def withdraw(balance, amount):",
            "    if amount > balance:",
            "        {slot} ValueError(\"Not enough coins\")",
            "    return balance - amount",
            "",
            "withdraw(10, 50)",
        ],
        title: super::tr("Ringing the Alarm", "Бить тревогу", "경보 울리기"),
        concept: super::tr("Raising your own errors", "Свои исключения", "직접 예외 발생시키기"),
        lore: super::tr(
            "When a rule is broken, do not return a magic number — announce the problem loudly.",
            "Когда правило нарушено, не возвращай магическое число — объяви проблему громко.",
            "규칙이 깨지면 마법의 숫자를 돌려주지 말고 문제를 크게 알리세요.",
        ),
        hint: super::tr(
            "Five letters: to lift the exception up.",
            "Пять букв: поднять исключение.",
            "다섯 글자, 예외를 들어 올리는 명령이에요.",
        ),
    },
    Quest {
        id: "py-78-custom", chapter_id: "errors", number: 78, xp_reward: 25,
        answers: &[&["Exception"]], placeholders: &[Some("Exception")],
        code: &[
            "class GardenError({slot}):",
            "    pass",
            "",
            "raise GardenError(\"The garden is closed\")",
        ],
        title: super::tr("A Family of Your Own", "Собственная семья", "나만의 가문"),
        concept: super::tr("Custom exception classes", "Свои классы исключений", "사용자 정의 예외"),
        lore: super::tr(
            "Every exception inherits from one root. Give your error a name and it joins the family tree.",
            "Каждое исключение наследуется от одного корня. Дай своей ошибке имя — и она войдёт в родословное древо.",
            "모든 예외는 하나의 뿌리에서 상속해요. 오류에 이름을 주면 가계도에 들어갑니다.",
        ),
        hint: super::tr(
            "The nine-letter base class of almost every built-in error.",
            "Базовый класс из девяти букв почти для всех встроенных ошибок.",
            "거의 모든 내장 오류의 아홉 글자 기반 클래스예요.",
        ),
    },
    Quest {
        id: "py-79-assert", chapter_id: "errors", number: 79, xp_reward: 25,
        answers: &[&["assert"]], placeholders: &[Some("assert")],
        code: &[
            "energy = 100",
            "{slot} energy > 0, \"Energy must be positive\"",
            "print(\"ok\")",
        ],
        title: super::tr("The Watchman's Oath", "Клятва стража", "파수꾼의 맹세"),
        concept: super::tr("Sanity checks", "Проверки здравости", "정합성 검사"),
        lore: super::tr(
            "An assertion states what must be true. If the world disagrees, the program stops and tells you why.",
            "Утверждение заявляет, что должно быть истинно. Если мир против — программа останавливается и объясняет.",
            "단언은 반드시 참이어야 할 것을 선언해요. 세상이 동의하지 않으면 프로그램이 멈추고 이유를 알려줍니다.",
        ),
        hint: super::tr(
            "Six letters: to state firmly that something holds.",
            "Шесть букв: твёрдо заявить, что нечто верно.",
            "여섯 글자, 무언가 참이라고 단호히 선언하는 명령이에요.",
        ),
    },
    Quest {
        id: "py-80-with", chapter_id: "errors", number: 80, xp_reward: 25,
        answers: &[&["with"]], placeholders: &[Some("with")],
        code: &[
            "{slot} open(\"notes.txt\", \"w\") as file:",
            "    file.write(\"Ferris was here\")",
        ],
        title: super::tr("The Self-Closing Door", "Самозакрывающаяся дверь", "스스로 닫히는 문"),
        concept: super::tr("Context managers", "Контекстные менеджеры", "컨텍스트 관리자"),
        lore: super::tr(
            "Files must be closed even when the code inside fails. This keyword guarantees it.",
            "Файлы нужно закрывать, даже если код внутри падает. Это ключевое слово гарантирует закрытие.",
            "안쪽 코드가 실패해도 파일은 닫혀야 해요. 이 키워드가 그것을 보장합니다.",
        ),
        hint: super::tr(
            "Four letters, the partner of `as`.",
            "Четыре буквы, партнёр `as`.",
            "네 글자, `as`의 짝이에요.",
        ),
    },
    Quest {
        id: "py-81-json", chapter_id: "errors", number: 81, xp_reward: 25,
        answers: &[&["loads"]], placeholders: &[Some("loads")],
        code: &[
            "import json",
            "",
            "text = '{\"coins\": 10}'",
            "data = json.{slot}(text)",
            "print(data[\"coins\"])",
        ],
        title: super::tr("Reading the Ledger", "Читаем книгу учёта", "장부 읽기"),
        concept: super::tr("Parsing JSON text", "Разбор текста JSON", "JSON 텍스트 파싱"),
        lore: super::tr(
            "`load` reads from a file, `loads` reads from a string. The extra «s» stands for «string».",
            "`load` читает из файла, `loads` — из строки. Лишняя «s» значит «string».",
            "`load`는 파일에서, `loads`는 문자열에서 읽어요. 마지막 's'는 'string'입니다.",
        ),
        hint: super::tr(
            "Five letters: load + s(tring).",
            "Пять букв: load + s(tring).",
            "다섯 글자, load + s(tring)이에요.",
        ),
    },
    Quest {
        id: "py-82-pathlib", chapter_id: "errors", number: 82, xp_reward: 25,
        answers: &[&["Path"]], placeholders: &[Some("Path")],
        code: &[
            "from pathlib import Path",
            "",
            "path = {slot}(\"notes.txt\")",
            "print(path.name)",
        ],
        title: super::tr("The Modern Map", "Современная карта", "현대적인 지도"),
        concept: super::tr("Filesystem paths as objects", "Пути как объекты", "객체로서의 경로"),
        lore: super::tr(
            "Forget string concatenation and backslash juggling: a path can be an object with methods.",
            "Забудь склейку строк и жонглирование слэшами: путь может быть объектом с методами.",
            "문자열 이어 붙이기와 역슬래시 곡예는 잊으세요. 경로도 메서드를 가진 객체가 될 수 있습니다.",
        ),
        hint: super::tr(
            "Four letters, capitalized, imported from `pathlib`.",
            "Четыре буквы с большой буквы, импортируется из `pathlib`.",
            "네 글자, 대문자로 시작하며 `pathlib`에서 가져옵니다.",
        ),
    },
    Quest {
        id: "py-83-as", chapter_id: "errors", number: 83, xp_reward: 25,
        answers: &[&["as"]], placeholders: &[Some("as")],
        code: &[
            "try:",
            "    number = int(\"abc\")",
            "except ValueError {slot} err:",
            "    print(\"Bad input:\", err)",
        ],
        title: super::tr("Naming the Culprit", "Назвать виновника", "범인에게 이름 주기"),
        concept: super::tr("Binding the exception object", "Привязка объекта исключения", "예외 객체 바인딩"),
        lore: super::tr(
            "Catch the error, then give it a name so you can read its message and log it properly.",
            "Поймай ошибку и дай ей имя, чтобы прочитать сообщение и записать его в лог.",
            "오류를 잡고 이름을 붙이면 메시지를 읽고 로그에 남길 수 있어요.",
        ),
        hint: super::tr(
            "Two letters: the same keyword as in `import x as y`.",
            "Две буквы: то же слово, что и в `import x as y`.",
            "두 글자, `import x as y`에 쓰이는 그 키워드예요.",
        ),
    },
    Quest {
        id: "py-84-exit", chapter_id: "errors", number: 84, xp_reward: 25,
        answers: &[&["__exit__"]], placeholders: &[Some("__exit__")],
        code: &[
            "class Gate:",
            "    def __enter__(self):",
            "        print(\"open\")",
            "        return self",
            "",
            "    def {slot}(self, exc_type, exc, tb):",
            "        print(\"close\")",
            "",
            "with Gate():",
            "    print(\"inside\")",
        ],
        title: super::tr("Closing the Gate", "Закрыть врата", "문 닫기"),
        concept: super::tr("Building your own context manager", "Свой контекстный менеджер", "나만의 컨텍스트 관리자"),
        lore: super::tr(
            "`with` calls one dunder on the way in and another on the way out — even if the way out is an exception.",
            "`with` вызывает один dunder на входе и другой на выходе — даже если выход через исключение.",
            "`with`는 들어갈 때 한 던더, 나올 때 다른 던더를 부릅니다. 예외로 나가도 마찬가지예요.",
        ),
        hint: super::tr(
            "Double underscores around `exit`.",
            "Двойные подчёркивания вокруг `exit`.",
            "`exit` 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },

    // =====================================================================
    // Chapter 8 — The Pythonic Path (85..=96)
    // =====================================================================
    Quest {
        id: "py-85-iter", chapter_id: "pythonic", number: 85, xp_reward: 25,
        answers: &[&["iter"]], placeholders: &[Some("iter")],
        code: &[
            "spells = [\"fire\", \"ice\"]",
            "it = {slot}(spells)",
            "print(next(it))",
        ],
        title: super::tr("Opening the Stream", "Открыть поток", "흐름 열기"),
        concept: super::tr("Iterators", "Итераторы", "이터레이터"),
        lore: super::tr(
            "A list can produce a cursor that remembers where it stopped. This built-in asks for one.",
            "Список может выдать курсор, который помнит, где остановился. Эта функция просит его.",
            "리스트는 어디까지 갔는지 기억하는 커서를 만들어 줄 수 있어요. 이 내장 함수가 그것을 요청합니다.",
        ),
        hint: super::tr(
            "Four letters, the verb «to iterate» shortened.",
            "Четыре буквы — сокращённое «iterate».",
            "네 글자, 'iterate'를 줄인 말이에요.",
        ),
    },
    Quest {
        id: "py-86-next", chapter_id: "pythonic", number: 86, xp_reward: 25,
        answers: &[&["next"]], placeholders: &[Some("next")],
        code: &[
            "spells = [\"fire\", \"ice\"]",
            "it = iter(spells)",
            "print({slot}(it))",
        ],
        title: super::tr("One Step Forward", "Шаг вперёд", "한 걸음 앞으로"),
        concept: super::tr("Pulling values from an iterator", "Получение значений из итератора", "이터레이터에서 값 꺼내기"),
        lore: super::tr(
            "Each call hands you the next value. When the stream dries up, it raises StopIteration.",
            "Каждый вызов выдаёт следующее значение. Когда поток иссякнет, он бросит StopIteration.",
            "호출할 때마다 다음 값을 건넵니다. 흐름이 마르면 StopIteration을 던져요.",
        ),
        hint: super::tr(
            "Four letters: the one after «this».",
            "Четыре буквы: то, что идёт после «этого».",
            "네 글자, '이것' 다음에 오는 것이라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-87-yield", chapter_id: "pythonic", number: 87, xp_reward: 25,
        answers: &[&["yield"]], placeholders: &[Some("yield")],
        code: &[
            "def countdown(n):",
            "    while n > 0:",
            "        {slot} n",
            "        n -= 1",
            "",
            "print(list(countdown(3)))",
        ],
        title: super::tr("Giving Without Ending", "Отдавать, не заканчиваясь", "끝나지 않고 내어주기"),
        concept: super::tr("Generator functions", "Функции-генераторы", "제너레이터 함수"),
        lore: super::tr(
            "One keyword turns a function into a factory of values: it pauses at each delivery and resumes later.",
            "Одно слово превращает функцию в фабрику значений: она замирает на каждой выдаче и продолжает позже.",
            "키워드 하나가 함수를 값 공장으로 바꿔요. 값을 낼 때마다 멈추고 나중에 이어서 실행합니다.",
        ),
        hint: super::tr(
            "Five letters: to hand over a value and pause.",
            "Пять букв: выдать значение и приостановиться.",
            "다섯 글자, 값을 내주고 잠시 멈추는 명령이에요.",
        ),
    },
    Quest {
        id: "py-88-yield-from", chapter_id: "pythonic", number: 88, xp_reward: 25,
        answers: &[&["yield from"]], placeholders: &[Some("yield from")],
        code: &[
            "def both():",
            "    {slot} [1, 2]",
            "    yield from [3, 4]",
            "",
            "print(list(both()))",
        ],
        title: super::tr("Delegating the Stream", "Делегировать поток", "흐름 위임하기"),
        concept: super::tr("Delegating to a sub-iterator", "Делегирование субитератору", "하위 이터레이터에 위임"),
        lore: super::tr(
            "Instead of yielding item by item, hand the whole sub-stream to Python and let it flow through.",
            "Вместо выдачи по одному элементу передай весь подпоток Python — пусть течёт насквозь.",
            "하나씩 내보내는 대신 하위 흐름 전체를 Python에 맡겨 흘려보내세요.",
        ),
        hint: super::tr(
            "Two words: the generator keyword plus «from».",
            "Два слова: ключевое слово генератора плюс «from».",
            "두 단어, 제너레이터 키워드와 'from'이에요.",
        ),
    },
    Quest {
        id: "py-89-genexpr", chapter_id: "pythonic", number: 89, xp_reward: 25,
        answers: &[&["for"]], placeholders: &[Some("for")],
        code: &[
            "total = sum(n * n {slot} n in range(10))",
            "print(total)",
        ],
        title: super::tr("A Lazy Sum", "Ленивая сумма", "게으른 합계"),
        concept: super::tr("Generator expressions", "Генераторные выражения", "제너레이터 표현식"),
        lore: super::tr(
            "Swap the square brackets of a comprehension for parentheses and nothing is stored — values appear on demand.",
            "Замени квадратные скобки включения на круглые — и ничего не хранится, значения появляются по требованию.",
            "컴프리헨션의 대괄호를 소괄호로 바꾸면 아무것도 저장되지 않고 값이 필요할 때 나타납니다.",
        ),
        hint: super::tr(
            "The same three-letter loop keyword as in a list comprehension.",
            "То же трёхбуквенное слово цикла, что и в списковом включении.",
            "리스트 컴프리헨션과 같은 세 글자 반복 키워드예요.",
        ),
    },
    Quest {
        id: "py-90-map", chapter_id: "pythonic", number: 90, xp_reward: 25,
        answers: &[&["map"]], placeholders: &[Some("map")],
        code: &[
            "numbers = [\"1\", \"2\", \"3\"]",
            "print(list({slot}(int, numbers)))",
        ],
        title: super::tr("Applying One Spell to All", "Одно заклинание на всех", "모두에게 같은 주문"),
        concept: super::tr("Mapping a function", "Отображение функции", "함수 매핑"),
        lore: super::tr(
            "Give it a function and an iterable; receive a lazy stream of transformed values.",
            "Дай ему функцию и итерируемое — получишь ленивый поток преобразованных значений.",
            "함수와 이터러블을 주면 변환된 값의 게으른 흐름을 받습니다.",
        ),
        hint: super::tr(
            "Three letters: the word for a geographical chart.",
            "Три буквы: слово, которым называют географическую карту.",
            "세 글자, 지도를 뜻하는 그 단어예요.",
        ),
    },
    Quest {
        id: "py-91-filter", chapter_id: "pythonic", number: 91, xp_reward: 25,
        answers: &[&["filter"]], placeholders: &[Some("filter")],
        code: &[
            "numbers = [1, 2, 3, 4]",
            "print(list({slot}(lambda n: n % 2 == 0, numbers)))",
        ],
        title: super::tr("The Sieve", "Сито", "체"),
        concept: super::tr("Filtering with a predicate", "Фильтрация предикатом", "조건으로 걸러내기"),
        lore: super::tr(
            "A predicate decides who stays. Everything else quietly leaves the stream.",
            "Предикат решает, кто остаётся. Всё остальное тихо покидает поток.",
            "조건이 누가 남을지 정해요. 나머지는 조용히 흐름을 떠납니다.",
        ),
        hint: super::tr(
            "Six letters: the word for a sieve.",
            "Шесть букв: слово «фильтр».",
            "여섯 글자, '여과기'를 뜻하는 단어예요.",
        ),
    },
    Quest {
        id: "py-92-sorted-key", chapter_id: "pythonic", number: 92, xp_reward: 25,
        answers: &[&["key"]], placeholders: &[Some("key")],
        code: &[
            "words = [\"crab\", \"garden\", \"ferris\"]",
            "words.sort({slot}=len)",
            "print(words)",
        ],
        title: super::tr("Sorting by a Secret Rule", "Сортировка по тайному правилу", "비밀 규칙으로 정렬"),
        concept: super::tr("Custom sort keys", "Свои ключи сортировки", "사용자 정렬 키"),
        lore: super::tr(
            "Sorting does not compare items directly — it compares whatever the key function returns.",
            "Сортировка сравнивает не сами элементы, а то, что возвращает ключевая функция.",
            "정렬은 항목 자체가 아니라 키 함수가 돌려주는 값을 비교해요.",
        ),
        hint: super::tr(
            "Three letters: the keyword argument that names the sorting function.",
            "Три буквы: именованный аргумент, задающий функцию сортировки.",
            "세 글자, 정렬 함수를 지정하는 키워드 인자예요.",
        ),
    },
    Quest {
        id: "py-93-any", chapter_id: "pythonic", number: 93, xp_reward: 25,
        answers: &[&["any"]], placeholders: &[Some("any")],
        code: &[
            "answers = [False, False, True]",
            "print({slot}(answers))  # True",
        ],
        title: super::tr("At Least One", "Хотя бы один", "적어도 하나"),
        concept: super::tr("Existential checks", "Проверка существования", "존재 검사"),
        lore: super::tr(
            "True if at least one item is truthy — and it stops scanning the moment it finds one.",
            "True, если хотя бы один элемент истинен, — и перестаёт сканировать, как только найдёт.",
            "하나라도 참이면 True이고, 찾는 순간 스캔을 멈춥니다.",
        ),
        hint: super::tr(
            "Three letters: «some of them».",
            "Три буквы: «хоть какой-нибудь».",
            "세 글자, '어느 하나라도'라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-94-all", chapter_id: "pythonic", number: 94, xp_reward: 25,
        answers: &[&["all"]], placeholders: &[Some("all")],
        code: &[
            "answers = [True, True, False]",
            "print({slot}(answers))",
        ],
        title: super::tr("Every Single One", "Каждый до единого", "하나도 빠짐없이"),
        concept: super::tr("Universal checks", "Проверка всеобщности", "전체 검사"),
        lore: super::tr(
            "True only when every item is truthy — and it stops at the first liar.",
            "True только если все элементы истинны, — и останавливается на первом лжеце.",
            "모두 참일 때만 True이고, 첫 거짓을 만나면 멈춥니다.",
        ),
        hint: super::tr(
            "Three letters: «the whole set».",
            "Три буквы: «всё целиком».",
            "세 글자, '전부'라는 뜻이에요.",
        ),
    },
    Quest {
        id: "py-95-walrus", chapter_id: "pythonic", number: 95, xp_reward: 25,
        answers: &[&[":="]], placeholders: &[Some(":=")],
        code: &[
            "line = \"ferris\"",
            "if (n {slot} len(line)) > 3:",
            "    print(\"long name:\", n)",
        ],
        title: super::tr("Assign and Ask at Once", "Присвоить и спросить сразу", "대입과 질문을 한 번에"),
        concept: super::tr("The walrus operator", "Моржовый оператор", "바다코끼리 연산자"),
        lore: super::tr(
            "Bind a name inside an expression — useful when you need the value twice in one line.",
            "Свяжи имя прямо внутри выражения — удобно, когда значение нужно дважды в одной строке.",
            "표현식 안에서 이름을 묶어 보세요. 한 줄에서 값을 두 번 써야 할 때 유용합니다.",
        ),
        hint: super::tr(
            "Two characters: a colon and an equals sign.",
            "Два символа: двоеточие и знак равенства.",
            "두 글자, 콜론과 등호예요.",
        ),
    },
    Quest {
        id: "py-96-main", chapter_id: "pythonic", number: 96, xp_reward: 25,
        answers: &[&["__name__"]], placeholders: &[Some("__name__")],
        code: &[
            "def main():",
            "    print(\"Garden is running\")",
            "",
            "if {slot} == \"__main__\":",
            "    main()",
        ],
        title: super::tr("The Guardian of Entry", "Страж входа", "입구의 수호자"),
        concept: super::tr("Script vs module", "Скрипт против модуля", "스크립트와 모듈"),
        lore: super::tr(
            "A file may be run directly or imported. This dunder tells the two apart — and protects your demo code.",
            "Файл можно запустить напрямую или импортировать. Этот dunder различает их и защищает демонстрационный код.",
            "파일은 직접 실행되거나 임포트될 수 있어요. 이 던더가 둘을 구별하고 데모 코드를 지켜 줍니다.",
        ),
        hint: super::tr(
            "Double underscores around `name`.",
            "Двойные подчёркивания вокруг `name`.",
            "`name` 양옆에 밑줄 두 개씩 붙여요.",
        ),
    },
];

// ---------------------------------------------------------------------------
// Catalog invariants — cheap tests that catch content regressions early.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_tables_are_complete() {
        assert_eq!(JA_TITLES.len(), 96, "ja titles");
        assert_eq!(JA_CONCEPTS.len(), 96, "ja concepts");
        assert_eq!(JA_LORES.len(), 96, "ja lores");
        assert_eq!(JA_HINTS.len(), 96, "ja hints");
        assert_eq!(JA_CHAPTER_TITLES.len(), 8, "ja chapter titles");
        assert_eq!(JA_CHAPTER_DESCS.len(), 8, "ja chapter descs");
        assert_eq!(JA_CHAPTER_MASCOT_INITIAL.len(), 8, "ja chapter mascots");
        assert_eq!(JA_CHAPTER_MASCOT_SUCCESS.len(), 8, "ja chapter successes");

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

        // The accessors must actually reach the Japanese tables …
        assert_eq!(QUESTS[0].title_for("ja"), JA_TITLES[0]);
        assert_eq!(QUESTS[95].title_for("ja"), JA_TITLES[95]);
        assert_eq!(CHAPTERS[0].title_for("ja"), JA_CHAPTER_TITLES[0]);
        // … and leave the other languages alone.
        assert_eq!(QUESTS[0].title_for("en"), "Hello, Ferris!");
    }

    #[test]
    fn catalog_is_consistent() {
        assert_eq!(CHAPTERS.len(), 8, "the Python world ships 8 chapters");
        assert_eq!(QUESTS.len(), 96, "the Python world ships 96 quests");

        for (i, q) in QUESTS.iter().enumerate() {
            assert_eq!(q.number as usize, i + 1, "quest numbers must be sequential");
            assert!(find_chapter(q.chapter_id).is_some(), "unknown chapter for {}", q.id);
            assert_eq!(
                q.answers.len(), q.placeholders.len(),
                "{}: one placeholder entry per slot", q.id
            );

            // Every declared slot must have its marker in `code` …
            for slot in 1..=q.answers.len() {
                let marker = Quest::slot_marker(slot);
                assert!(
                    q.code.iter().any(|line| line.contains(&marker)),
                    "{}: code is missing the marker {}", q.id, marker
                );
            }
            // … and no marker may exist beyond the declared slots.
            for slot in (q.answers.len() + 1)..=4 {
                let marker = Quest::slot_marker(slot);
                assert!(
                    !q.code.iter().any(|line| line.contains(&marker)),
                    "{}: code has an undeclared marker {}", q.id, marker
                );
            }
        }

        for ch in CHAPTERS {
            assert_eq!(
                chapter_quests(ch.id).len(), 12,
                "chapter {} must hold 12 quests", ch.id
            );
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
        for ch in CHAPTERS {
            for (name, loc) in [
                ("title", ch.title), ("desc", ch.desc),
                ("mascot_initial", ch.mascot_initial), ("mascot_success", ch.mascot_success),
            ] {
                assert!(!loc.en.is_empty(), "{}: empty en {}", ch.id, name);
                assert!(!loc.ru.is_empty(), "{}: empty ru {}", ch.id, name);
                assert!(!loc.ko.is_empty(), "{}: empty ko {}", ch.id, name);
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
// Simplified Chinese prose (indexed by number - 1). Kept as parallel arrays
// so the three-language `Loc` literals above stay untouched.
// ---------------------------------------------------------------------------

pub static ZH_CHAPTER_TITLES: &[&str] = &[
    "树林里的第一步", "控制流之河", "收藏家的行囊", "函数工坊",
    "文本卷轴", "类之圣殿", "异常法庭", "地道的 Python 之路",
];

pub static ZH_CHAPTER_DESCS: &[&str] = &[
    "print()、变量、数字，以及你与解释器的第一次对话。",
    "分支、循环，以及决定程序走向的四个空格。",
    "列表、元组、字典与集合——把许多东西放在一起的四种方式。",
    "def、return、参数、闭包与装饰器——有名字的可复用咒语。",
    "切片、拆分、拼接与 f-string 格式化——文本也是数据。",
    "类、self、继承、魔术方法与数据类——活物的蓝图。",
    "try / except / finally、raise、assert、文件、json 与上下文管理器。",
    "迭代器、生成器、推导式、lambda、排序键与神圣的 __main__。",
];

pub static ZH_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "欢迎来到温室！Python 逐行读取你的代码——没有编译器的训斥，只有诚实的 traceback。",
    "这里缩进不是装饰，而是语法。四个空格，河流就改了道。",
    "列表是一排罐子，字典是带标签的货架。选对家具，一半的 bug 就消失了。",
    "给一段工作起一次名字，就能永远调用它。这就是函数的全部诀窍。",
    "文本是世界上最古老的接口。学会干净地裁剪它，你就再也不会怕日志文件。",
    "类是饼干模具，对象是饼干。而 `self` 就是「这一块饼干」。",
    "traceback 不是侮辱，而是一张地图。先读最后一行，再往上走。",
    "总有更短的写法。永远有更短的写法——但它必须保持可读。",
];

pub static ZH_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "蛇满意地点了点头。这是 Python 最高的赞美。",
    "一帆风顺！水流服从你的缩进。",
    "每样东西都在自己的罐子里，每个罐子都在自己的货架上。漂亮。",
    "整洁的工坊：每件工具都有手柄，也都有家。",
    "没有一个毛边。缮写士们会认可的。",
    "圣殿立住了。柱子是方法，屋顶是 `self`。",
    "退庭：异常被捕获、审判并释放。",
    "可读、惰性、优雅。这才是 Pythonic。",
];

pub static ZH_TITLES: &[&str] = &[
    "你好，费里斯！", "花园能量", "与名字对话", "假装成数字的文本", "你到底是什么？",
    "倾听访客", "数一数字母", "大写的真理", "诚实的空无", "词语之间的胶水",
    "只要整对", "翻倍符文", "第一个岔路", "另一岸", "中间的分支",
    "两把钥匙", "倒转的镜片", "只要还成立", "按顺序前进", "离开河流",
    "跳过一块石头", "循环的第二幕", "一行选择", "模式之门", "再来一个罐子",
    "从末尾数起", "列表之窗", "取走最后一个", "把东西排好", "解开包裹",
    "宽容的钥匙", "新的货架标签", "读取标签", "每种只要一个", "一口气的列表",
    "给罐子编号", "给咒语命名", "交回结果", "温柔的默认值", "按名字调用",
    "任意数量的礼物", "一袋具名礼物", "没有名字的函数", "向外一层", "包裹的符印",
    "隐藏的铭文", "共享账本", "镜中之镜", "礼貌地大喊", "修剪边缘",
    "打破封印", "编织丝线", "替换词语", "开头的字母", "它藏在哪里？",
    "有多少只蟹？", "两位金币小数", "字面路径", "它在里面吗？", "适合封面的名字",
    "第一张蓝图", "诞生仪式", "就是这只蟹", "属于它的动作", "王室血脉",
    "呼唤祖先", "如何自我介绍", "两只蟹，一个名字", "袋子有多满？", "伪装的方法",
    "为族群发声", "自我书写的蓝图", "受守护的门", "捕获条款", "真正的元凶",
    "无论如何", "敲响警报", "你自己的家族", "守夜人的誓言", "会自动关的门",
    "阅读账本", "现代地图", "为元凶命名", "关上大门", "打开数据流",
    "向前一步", "给予而不终结", "委托数据流", "惰性求和", "对全体施加一个咒语",
    "筛子", "按秘密规则排序", "至少一个", "每一个", "一次完成赋值与提问",
    "入口的守护者",
];

pub static ZH_CONCEPTS: &[&str] = &[
    "print() 与第一次输出", "变量与增量赋值", "f-string 与插值", "用 int() 转换类型", "用 type() 检查值",
    "读取用户输入", "用 len() 求长度", "布尔值要首字母大写", "None 表示「没有值」", "print() 的关键字参数",
    "整除", "幂运算", "条件分支", "else 分支", "链式条件",
    "逻辑与", "取反", "while 循环", "用 for 与 range() 迭代", "用 break 提前退出",
    "跳过一次迭代", "for ... else", "条件表达式", "结构化模式匹配", "让列表增长",
    "负索引", "用 start:stop 切片", "用 pop() 删除元素", "原地排序", "元组解包",
    "安全的字典访问", "添加字典条目", "遍历字典", "用集合去重", "列表推导式",
    "用 enumerate() 取索引与值", "定义函数", "返回值", "默认参数", "关键字参数",
    "可变位置参数", "可变关键字参数", "匿名函数", "闭包与 nonlocal", "装饰器",
    "文档字符串", "模块级状态", "递归与基线条件", "改变大小写", "去除空白",
    "把文本拆成列表", "把列表合成文本", "替换子串", "前缀检查", "定位子串",
    "统计出现次数", "f-string 里的格式说明符", "原始字符串", "成员测试", "每个单词首字母大写",
    "定义类", "构造器", "实例引用", "方法接收 self", "继承",
    "用 super() 委托", "__str__ 魔术方法", "按值比较相等", "__len__ 魔术方法", "计算属性",
    "类方法", "数据类", "守护有风险的代码", "捕获异常", "具体的异常类型",
    "总会执行的清理", "抛出自己的错误", "自定义异常类", "健全性检查", "上下文管理器",
    "解析 JSON 文本", "把文件路径当作对象", "绑定异常对象", "构建自己的上下文管理器", "迭代器",
    "从迭代器取值", "生成器函数", "委托给子迭代器", "生成器表达式", "映射函数",
    "用谓词过滤", "自定义排序键", "存在性检查", "全称检查", "海象运算符",
    "脚本与模块",
];

pub static ZH_LORES: &[&str] = &[
    "温室在有人开口之前一直沉默。一次内建调用，就足以让蛇抬起头。",
    "变量是一个有名字的罐子。你可以重新装满它——但必须用一个运算符说出来。",
    "不用一个加号，就把文本和值粘在一起。引号前的一个字母打开了门。",
    "来自外部世界的值总是以文本抵达。做算术之前，先邀请它们变成数字。",
    "Python 从不对类型撒谎——你只需礼貌地问。",
    "一个从不倾听的游戏只是讲座。提出问题，温室就会回答。",
    "每个集合都知道自己的大小。你永远不必用手数。",
    "在 Python 里，两个真值像古老的神祇一样命名：首字母大写，且不容许例外。",
    "有些罐子就是空的，Python 为此有一个体面的词。",
    "默认情况下 print() 用空格分隔值。你可以用任何东西替换那个空格。",
    "一个斜杠给你小数。两个斜杠丢掉余数，只留整对。",
    "Python 键盘上没有 `pow` 符号，于是它从天上学了两颗星。",
    "从不分岔的河流从不选择。第一个选择的关键字只有两个字母。",
    "每个岔路都有两岸。第二岸根本不需要条件。",
    "Python 拒绝写 `else if`。它把两个词熔成一个，省了你一次按键。",
    "有些门要求两把钥匙同时转动。Python 用词而不是符号来拼写它。",
    "与其和 `False` 比较，不如把问题反过来。读起来更好，也从不撒谎。",
    "条件为真时重复，条件破碎的瞬间停止。",
    "Python 的循环不计数——它走过一件件东西。range() 只是造出一排可以走的数字。",
    "有时答案已经找到。立刻离开循环，而不是把这一轮走完。",
    "不要打断循环——只是跳过这块石头，继续走。",
    "Python 的循环有隐秘的第二幕：只有从未被 break 打断时才会上演。",
    "整个 if/else 压进一个表达式——先值，后问题。",
    "从 Python 3.10 起，一个 `match` 能打开许多门。每扇门叫……你很快就知道。",
    "列表在右端生长。做这件事的方法有六个字母，而且从不返回列表本身。",
    "Python 从前面用 0 数起，从后面用一个小小的减号。",
    "切片从 `start` 取到 `stop`，但从不包含 `stop`。",
    "有些方法会返回它删掉的东西。这个方法就是——列表少了一个罐子。",
    "这个方法改变列表本身并返回 `None`。忘记这点是经典的成年礼。",
    "元组作为一个包裹旅行，按部件数量解包成同样多的名字。",
    "方括号在键缺失时抛 KeyError。这个方法改为提供一个默认值。",
    "给缺失的键赋值不会失败——它悄悄造出那层货架。",
    "字典可以交给你标签、值，或两者一起。",
    "集合原则上拒绝重复。喂给它一个嘈杂的列表，收获一个安静的。",
    "在方括号里直接造一个列表。你需要的关键字，正是启动循环的那个。",
    "用手数数会招来差一错误的小鬼。这个帮手把索引和元素一起交给你。",
    "三个字母把一段工作变成可以永远调用的具名工具。",
    "没有 return，函数会回答 `None`——礼貌，但没用。",
    "给参数一个备用值，调用者就可以忘记它而不弄坏任何东西。",
    "关键字参数让调用自带说明：名字与值同行。",
    "一颗星把每个散落的位置参数收进一个元组。",
    "两颗星把每个散落的关键字参数收进一个字典。",
    "对于单个表达式，Python 提供了一行函数，名字来自一个希腊字母。",
    "内层函数可以自由读取外层变量——但写入需要一张许可条。",
    "装饰器把函数包进另一个函数。施加它的符印只有一个字符。",
    "函数里的第一个字符串成为它的文档——住在双下划线属性里。",
    "在函数里修改模块级变量需要显式声明。",
    "递归函数必须知道何时停下。那一个值就是整座塔的地板。",
    "字符串不可变，所以大小写方法返回全新字符串，原字符串不动。",
    "用户输入总裹着看不见的空格抵达。一个方法同时去掉两端。",
    "一个字符串进去，一个字符串列表出来。分隔符决定切口落在哪里。",
    "分隔符站在前面调用方法；列表是客人。",
    "查找与替换，一次调用完成——而原字符串仍记得自己从前的样子。",
    "问一个字符串是否以某物开头。它只回答 True 或 False，从不讲课。",
    "答案是索引——子串无处可寻时则是 -1。",
    "不需要循环：字符串早已知道每位客人出现了几次。",
    "冒号之后，f-string 接受一门小小的格式语言：精度、宽度、对齐。",
    "Windows 路径里的反斜杠是转义字符——除非你不让字符串解释它们。",
    "同一个关键字对字符串、列表、字典和集合都有效。它问的总是同一个问题。",
    "与 `capitalize()` 不同：这个方法把每个词都当作某个东西的开头。",
    "类是蓝图，对象是照着它盖的房子。五个字母打下地基。",
    "这个方法在对象诞生的瞬间自动运行。它的名字戴着双下划线。",
    "在方法内部，第一个参数就是对象本身。Python 悄悄把它传进来。",
    "忘了第一个参数，调用就会因参数问题炸出 TypeError。",
    "子类继承父类的每个方法——把父类的名字放进括号。",
    "当孩子重写方法时，它仍可以请父母完成自己那一份。",
    "print() 向对象索取它人类可读的脸。这个魔术方法提供它。",
    "默认情况下对象按身份比较。这个魔术方法教它们按内容比较。",
    "`len()` 不是魔法——它只是对你的对象调用这个魔术方法。",
    "这个装饰器让方法能像普通属性一样被读取——调用处没有括号。",
    "类方法接收的是类，不是实例。它的第一个参数习惯上叫 `cls`。",
    "一个装饰器根据注解替你写下 __init__、__repr__ 和 __eq__。",
    "把有风险的那行包进受守护的块。如果它炸了，法庭早已准备好。",
    "说出你期待的确切异常。一网打尽会藏起你真正需要看见的 bug。",
    "文本不对时，`int()` 抛的不是 TypeError——而是另一种非常具体的错误。",
    "这个块无论 try 成功、失败，还是提前返回，都会执行。",
    "规则被打破时，不要返回一个魔法数字——大声宣布问题。",
    "每个异常都继承自同一个根。给你的错误起个名字，它就加入家谱。",
    "断言声明必须为真的事。如果世界不同意，程序就停下并告诉你原因。",
    "即使里面的代码失败，文件也必须关闭。这个关键字保证这一点。",
    "`load` 从文件读，`loads` 从字符串读。多出的那个 «s» 代表 «string»。",
    "忘掉字符串拼接和反斜杠杂耍吧：路径可以是一个带方法的对象。",
    "捕获错误，然后给它一个名字，这样你才能读它的消息并正确记录。",
    "`with` 进入时调用一个魔术方法，退出时调用另一个——即使退出是因为异常。",
    "列表可以产出一个记得自己停在哪里的游标。这个内建函数就是来要一个的。",
    "每次调用都交给你下一个值。数据流干涸时，它抛出 StopIteration。",
    "一个关键字把函数变成值的工厂：每次交付时暂停，之后再继续。",
    "与其逐项产出，不如把整条子流交给 Python，让它流过去。",
    "把推导式的方括号换成圆括号，就什么都不存——值按需出现。",
    "给它一个函数和一个可迭代对象；收获一条惰性的变换值流。",
    "谓词决定谁留下。其余的都悄悄离开数据流。",
    "排序不直接比较元素——它比较键函数返回的东西。",
    "至少有一项为真时返回 True——找到的那一刻就停止扫描。",
    "只有当每一项都为真时才返回 True——遇到第一个说谎者就停下。",
    "在表达式内部绑定一个名字——当一行里需要这个值两次时很有用。",
    "文件可以被直接运行，也可以被导入。这个魔术方法区分两者——并保护你的演示代码。",
];

pub static ZH_HINTS: &[&str] = &[
    "把文本写到控制台的函数有五个字母，以 p 开头。",
    "把加法与赋值合成一个两字符运算符。",
    "前缀只有一个字母：单词 «format» 的首字母。",
    "三个字母的内建函数，把字符串变成整数。",
    "四个字母。它用 `<class '...'>` 回答。",
    "显示提示符、并把输入行作为字符串返回的内建函数。",
    "三个字母，对字符串、列表、字典和集合都有效。",
    "不是 `true`——Python 要的是首字母大写的形式。",
    "四个字母，首字母大写，意思是「这里什么都没有」。",
    "三个字母：«separator» 的缩写。",
    "两个字符，都是斜杠。",
    "两个星号，没有空格。",
    "两个字母，后面跟条件和冒号。",
    "四个字母：「其他所有情况」。",
    "«else» 与 «if» 熔成四个字母。",
    "三个字母，`or` 的反面。",
    "三个字母，把真变成假。",
    "五个字母：「只要还……」。",
    "三个字母，Python 中最常见的循环关键字。",
    "五个字母：从内部打碎循环。",
    "八个字母：「继续下一个」。",
    "与 if 分支相同的四个字母——但挂在循环上。",
    "关键字站在两个可能的值之间。",
    "四个字母。通配分支是 `_`。",
    "六个字母：在末尾添加一项。",
    "一个字符：「从后面数」的符号。",
    "结束索引不包含在内：比最后一个想要的元素多一。",
    "三个字母：软木塞弹出的声音。",
    "四个字母。函数 `sorted()` 返回新列表；这个方法不返回。",
    "解包变量本身，而不是一个新的元组。",
    "三个字母，向字典礼貌索取的方式。",
    "一个字符：赋值符号。",
    "四个字母：字典用来索引的东西的复数。",
    "三个字母：存储无序唯一元素的类型。",
    "三个字母，借自循环语法。",
    "九个字母，以 «enum» 开头。",
    "三个字母：«define» 的缩写。",
    "六个字母：把值交还给调用者。",
    "用于赋值的同一个单字符。",
    "在等号左边使用第一个参数自己的名字。",
    "参数名前的一个字符。",
    "两个字符——比位置版本多一颗星。",
    "六个字母，借自 lambda 演算。",
    "八个字母：「不属于这个局部作用域」。",
    "一个字符，站在 `def` 上一行。",
    "`doc` 两边的双下划线。",
    "六个字母：「整个模块都能看见」。",
    "零的阶乘是一——一的阶乘也是一。",
    "五个字母：让一切变成大写。",
    "五个字母：把边缘削掉。",
    "五个字母，`join` 的逆操作。",
    "四个字母。注意不寻常的顺序：分隔符在前。",
    "七个字母：把某物放到另一物的位置上。",
    "十个字母：`start` + `with`。",
    "四个字母。它更严格的兄弟不返回 -1，而是抛异常。",
    "五个字母，与动词 «count» 同一个词。",
    "`12.50` 中小数点后的数字个数。",
    "引号前的一个字母：«raw» 的缩写。",
    "两个字母，最 Pythonic 的成员运算符。",
    "五个字母，表示一本书的名字的那个词。",
    "五个字母，与 «a group of students» 同一个词。",
    "`init` 两边的双下划线。",
    "四个字母：实例的惯用名。",
    "即使方法不使用任何数据，也仍要声明这个参数。",
    "上面三行定义的那个类。",
    "五个字母：返回父对象的那个内建函数。",
    "`str` 两边的双下划线。",
    "`eq`（equality）两边的双下划线。",
    "`len` 两边的双下划线。",
    "一个装饰器：`@` 加上单词 «property»。",
    "十一个字母：`class` + `method`。",
    "一个装饰器：`@` 加上 «dataclass»。",
    "三个字母：「试试这个」。",
    "六个字母：「但万一……」。",
    "两个词粘在一起：问题出在*值*上。",
    "七个字母：「最后，无论如何」。",
    "五个字母：把异常举起来。",
    "几乎所有内建错误的九字母基类。",
    "六个字母：坚定地声明某事成立。",
    "四个字母，`as` 的搭档。",
    "五个字母：load + s(tring)。",
    "四个字母，首字母大写，从 `pathlib` 导入。",
    "两个字母：与 `import x as y` 同一个关键字。",
    "`exit` 两边的双下划线。",
    "四个字母，动词 «to iterate» 的缩写。",
    "四个字母：「这个」之后的那一个。",
    "五个字母：交出一个值并暂停。",
    "两个词：生成器关键字加上 «from»。",
    "与列表推导式中相同的三字母循环关键字。",
    "三个字母：地理图表的那个词。",
    "六个字母：筛子的那个词。",
    "三个字母：给排序函数命名的关键字参数。",
    "三个字母：「其中一些」。",
    "三个字母：「整个集合」。",
    "两个字符：冒号和等号。",
    "`name` 两边的双下划线。",
];

// ---------------------------------------------------------------------------
// Vietnamese editions (indexed by quest.number - 1)
// ---------------------------------------------------------------------------

pub static VI_TITLES: &[&str] = &[
    "Xin chào, Ferris!", "Năng lượng khu vườn", "Nói chuyện với cái tên",
    "Văn bản giả làm số", "Bạn thực sự là gì?", "Lắng nghe vị khách", "Đếm chữ cái",
    "Chân lý viết hoa", "Sự trống rỗng trung thực", "Keo dính giữa các từ", "Chỉ nhận cặp nguyên",
    "Rune nhân đôi",
    "Ngã rẽ đầu tiên", "Bờ bên kia", "Nhánh ở giữa", "Hai chìa khoá", "Tròng kính đảo ngược",
    "Chừng nào còn đúng", "Tiến theo thứ tự", "Rời khỏi dòng sông", "Nhảy qua một hòn đá",
    "Hồi hai của vòng lặp", "Một dòng lựa chọn", "Cánh cổng của mẫu",
    "Thêm một cái lọ nữa", "Đếm từ cuối", "Khung cửa sổ của danh sách", "Lấy đi phần tử cuối",
    "Sắp xếp mọi thứ", "Mở gói", "Chiếc chìa khoá bao dung", "Nhãn kệ hàng mới", "Đọc nhãn",
    "Mỗi loại chỉ một", "Danh sách trong một hơi",
    "Đánh số cho lọ", "Đặt tên cho câu chú", "Trả lại kết quả", "Giá trị mặc định dịu dàng",
    "Gọi theo tên", "Món quà với số lượng bất kỳ", "Một túi quà có tên", "Hàm không tên",
    "Ra một tầng ngoài", "Ấn của lớp bọc", "Văn khắc ẩn giấu", "Sổ cái chia sẻ", "Gương trong gương",
    "Hét lên một cách lịch sự", "Tỉa bờ mép", "Phá vỡ ấn phong", "Dệt sợi chỉ", "Thay thế từ ngữ",
    "Chữ cái đầu", "Nó trốn ở đâu?", "Có bao nhiêu con cua?", "Hai chữ số thập phân của đồng xu",
    "Con đường nguyên bản", "Nó có ở trong đó không?", "Cái tên hợp với bìa sách",
    "Bản thiết kế đầu tiên", "Nghi lễ ra đời", "Chính là con cua này", "Hành động thuộc về nó",
    "Dòng máu hoàng gia", "Gọi tổ tiên", "Cách tự giới thiệu", "Hai con cua, một cái tên",
    "Cái túi đầy đến đâu?", "Phương pháp cải trang", "Lên tiếng cho cả bầy",
    "Bản thiết kế tự viết",
    "Cánh cổng được canh giữ", "Điều khoản bắt giữ", "Thủ phạm thật sự", "Dù thế nào đi nữa",
    "Rung chuông báo động", "Gia tộc của riêng bạn", "Lời thề của người canh đêm",
    "Cánh cửa tự đóng", "Đọc sổ cái", "Bản đồ hiện đại", "Đặt tên cho thủ phạm",
    "Đóng cánh cổng lớn",
    "Mở dòng dữ liệu", "Tiến một bước", "Trao đi mà không kết thúc", "Uỷ thác dòng dữ liệu",
    "Tổng lười biếng", "Thi triển một câu chú lên tất cả", "Cái sàng", "Sắp xếp theo luật bí mật",
    "Ít nhất một", "Từng cái một", "Gán và hỏi trong một lần", "Người gác cổng vào",
];

pub static VI_CONCEPTS: &[&str] = &[
    "print() và lần xuất đầu tiên", "Biến và phép gán kết hợp", "f-string và nội suy",
    "Chuyển kiểu bằng int()", "Kiểm tra giá trị bằng type()", "Đọc dữ liệu người dùng nhập",
    "Đo độ dài bằng len()", "Giá trị logic phải viết hoa chữ đầu",
    "None nghĩa là «không có giá trị»", "Tham số từ khóa của print()", "Phép chia lấy phần nguyên",
    "Phép luỹ thừa",
    "Rẽ nhánh điều kiện", "Nhánh else", "Điều kiện nối tiếp", "Phép VÀ logic", "Phủ định",
    "Vòng lặp while", "Lặp bằng for và range()", "Thoát sớm bằng break", "Bỏ qua một vòng",
    "for ... else", "Biểu thức điều kiện", "So khớp mẫu có cấu trúc",
    "Cho danh sách lớn lên", "Chỉ số âm", "Lát cắt start:stop", "Xoá phần tử bằng pop()",
    "Sắp xếp tại chỗ", "Bóc gói tuple", "Truy cập từ điển an toàn", "Thêm mục vào từ điển",
    "Duyệt từ điển", "Khử trùng lặp bằng set", "List comprehension",
    "Lấy chỉ số và giá trị bằng enumerate()", "Định nghĩa hàm", "Giá trị trả về",
    "Tham số mặc định", "Tham số từ khóa", "Tham số vị trí biến thiên",
    "Tham số từ khóa biến thiên", "Hàm ẩn danh", "Closure và nonlocal", "Decorator", "Docstring",
    "Trạng thái cấp module", "Đệ quy và điều kiện dừng",
    "Đổi chữ hoa chữ thường", "Cắt khoảng trắng", "Tách văn bản thành danh sách",
    "Ghép danh sách thành văn bản", "Thay thế chuỗi con", "Kiểm tra tiền tố",
    "Định vị chuỗi con", "Đếm số lần xuất hiện", "Chỉ định dạng trong f-string",
    "Chuỗi thô", "Kiểm tra thành viên", "Viết hoa chữ đầu mỗi từ",
    "Định nghĩa lớp", "Hàm khởi tạo", "Tham chiếu tới instance", "Phương thức nhận self",
    "Kế thừa", "Uỷ thác bằng super()", "Phương thức đặc biệt __str__",
    "So sánh bằng theo giá trị", "Phương thức đặc biệt __len__", "Thuộc tính tính toán",
    "Phương thức lớp", "Dataclass",
    "Canh giữ đoạn mã rủi ro", "Bắt ngoại lệ", "Kiểu ngoại lệ cụ thể", "Phần dọn dẹp luôn chạy",
    "Ném lỗi của chính bạn", "Lớp ngoại lệ tuỳ biến", "Kiểm tra tính hợp lệ", "Context manager",
    "Phân tích văn bản JSON", "Xem đường dẫn tệp như một đối tượng",
    "Ràng buộc đối tượng ngoại lệ", "Tự dựng context manager",
    "Iterator", "Lấy giá trị từ iterator", "Hàm generator", "Uỷ thác cho iterator con",
    "Biểu thức generator", "Hàm ánh xạ", "Lọc bằng vị từ", "Khoá sắp xếp tuỳ biến",
    "Kiểm tra tồn tại", "Kiểm tra phổ quát", "Toán tử hải mã", "Script và module",
];

pub static VI_LORES: &[&str] = &[
    "Nhà kính im lặng cho tới khi có ai lên tiếng. Một lời gọi có sẵn là đủ để con rắn ngẩng đầu.",
    "Biến là một cái lọ có tên. Bạn có thể rót đầy lại — nhưng phải nói ra bằng một toán tử.",
    "Dính văn bản với giá trị mà không cần dấu cộng. Một chữ cái trước dấu ngoặc kép mở ra cánh cửa.",
    "Giá trị từ thế giới bên ngoài luôn tới dưới dạng văn bản. Hãy mời chúng hoá thành số trước khi làm phép tính.",
    "Python không bao giờ nói dối về kiểu — bạn chỉ cần hỏi một cách lịch sự.",
    "Một trò chơi không bao giờ lắng nghe chỉ là một bài giảng. Hãy đặt câu hỏi, nhà kính sẽ trả lời.",
    "Mỗi tập hợp đều biết kích thước của mình. Bạn không bao giờ phải đếm bằng tay.",
    "Trong Python, hai giá trị chân lý được đặt tên như những vị thần cổ: chữ đầu viết hoa, không có ngoại lệ.",
    "Có những cái lọ đơn giản là rỗng, và Python có một từ đàng hoàng cho việc đó.",
    "Mặc định print() ngăn các giá trị bằng dấu cách. Bạn có thể thay dấu cách đó bằng bất cứ thứ gì.",
    "Một dấu gạch chéo cho bạn phần thập phân. Hai dấu gạch chéo bỏ phần dư, chỉ giữ cặp nguyên.",
    "Bàn phím Python không có ký hiệu lũy thừa, nên nó học hai ngôi sao từ trên trời.",
    "Dòng sông không bao giờ rẽ thì không bao giờ chọn. Từ khóa của lựa chọn đầu tiên chỉ có hai chữ cái.",
    "Mỗi ngã rẽ đều có hai bờ. Bờ thứ hai không cần điều kiện gì cả.",
    "Python từ chối viết hai từ riêng cho nhánh còn lại. Nó nấu chúng thành một, tiết kiệm cho bạn một lần gõ.",
    "Có những cánh cổng đòi hai chìa khoá cùng lúc. Python đánh vần điều đó bằng từ ngữ chứ không bằng ký hiệu.",
    "Thay vì so với giá trị sai, hãy lật ngược câu hỏi. Đọc dễ hơn, và không bao giờ nói dối.",
    "Lặp khi điều kiện còn đúng, dừng ngay khoảnh khắc nó vỡ.",
    "Vòng lặp của Python không đếm — nó bước qua từng thứ một. range() chỉ tạo ra một hàng số để bước.",
    "Đôi khi câu trả lời đã tìm thấy. Hãy rời vòng lặp ngay, thay vì đi hết vòng này.",
    "Đừng cắt ngang vòng lặp — chỉ nhảy qua hòn đá này rồi đi tiếp.",
    "Vòng lặp Python có một hồi hai bí mật: chỉ diễn ra khi chưa từng bị break cắt ngang.",
    "Cả if/else nén vào một biểu thức — giá trị trước, câu hỏi sau.",
    "Từ Python 3.10, một match mở được nhiều cánh cổng. Mỗi cổng gọi là… bạn sẽ sớm biết.",
    "Danh sách lớn lên ở đầu phải. Phương thức làm việc đó có sáu chữ cái và không bao giờ trả lại chính danh sách.",
    "Python đếm từ trước bằng số 0, từ sau bằng một dấu trừ nhỏ xíu.",
    "Lát cắt lấy từ start tới stop, nhưng không bao giờ gồm stop.",
    "Có những phương thức trả lại thứ chúng vừa xoá. Phương thức này đây — danh sách mất đi một cái lọ.",
    "Phương thức này đổi chính danh sách và trả về None. Quên điều đó là nghi lễ trưởng thành kinh điển.",
    "Tuple đi như một gói hàng, được bóc thành đúng số cái tên theo số phần.",
    "Dấu ngoặc vuông ném KeyError khi thiếu khoá. Phương thức này thì đưa ra giá trị mặc định.",
    "Gán vào một khoá còn thiếu không hề thất bại — nó lặng lẽ dựng nên ngăn kệ đó.",
    "Từ điển có thể trao cho bạn nhãn, giá trị, hoặc cả hai cùng lúc.",
    "Tập hợp về nguyên tắc từ chối trùng lặp. Cho nó một danh sách ồn ào, nhận lại một danh sách im lặng.",
    "Dựng một danh sách ngay trong ngoặc vuông. Từ khóa bạn cần chính là từ khóa khởi động vòng lặp.",
    "Đếm bằng tay sẽ gọi con quỷ lệch-một ra. Người trợ giúp này trao cho bạn cả chỉ số lẫn phần tử.",
    "Ba chữ cái biến một mẩu việc thành công cụ có tên, gọi được mãi mãi.",
    "Không có return, hàm sẽ trả lời None — lịch sự, nhưng vô ích.",
    "Cho tham số một giá trị dự phòng, người gọi có thể quên nó mà không làm vỡ gì.",
    "Tham số từ khóa khiến lời gọi tự kèm lời giải thích: tên đi cùng giá trị.",
    "Một ngôi sao gom mọi tham số vị trí rải rác vào một tuple.",
    "Hai ngôi sao gom mọi tham số từ khóa rải rác vào một từ điển.",
    "Với một biểu thức duy nhất, Python cho bạn một hàm một dòng, tên mượn từ một chữ cái Hy Lạp.",
    "Hàm bên trong đọc được biến bên ngoài thoải mái — nhưng muốn ghi thì cần một tờ giấy phép.",
    "Decorator bọc hàm này trong hàm khác. Ấn để áp nó chỉ có một ký tự.",
    "Chuỗi đầu tiên trong hàm trở thành tài liệu của nó — sống trong thuộc tính hai gạch dưới.",
    "Sửa biến cấp module bên trong hàm cần một khai báo rõ ràng.",
    "Hàm đệ quy phải biết khi nào dừng. Giá trị đó là sàn của cả toà tháp.",
    "Chuỗi là bất biến, nên các phương thức đổi hoa thường trả về chuỗi mới, chuỗi gốc không đổi.",
    "Dữ liệu người dùng luôn tới kèm khoảng trắng vô hình. Một phương thức gọt cả hai đầu.",
    "Một chuỗi vào, một danh sách chuỗi ra. Dấu phân cách quyết định vết cắt rơi ở đâu.",
    "Dấu phân cách đứng trước để gọi phương thức; danh sách là khách.",
    "Tìm và thay, xong trong một lời gọi — còn chuỗi gốc vẫn nhớ hình dạng cũ của mình.",
    "Hỏi một chuỗi xem nó có bắt đầu bằng thứ gì đó không. Nó chỉ trả lời True hoặc False, không giảng bài.",
    "Câu trả lời là chỉ số — hoặc -1 khi chuỗi con không tìm thấy ở đâu cả.",
    "Không cần vòng lặp: chuỗi đã biết mỗi vị khách xuất hiện bao nhiêu lần.",
    "Sau dấu hai chấm, f-string nhận một ngôn ngữ định dạng nhỏ: độ chính xác, độ rộng, căn lề.",
    "Dấu gạch chéo ngược trong đường dẫn Windows là ký tự thoát — trừ khi bạn không cho chuỗi diễn giải chúng.",
    "Cùng một từ khóa đúng cho chuỗi, danh sách, từ điển và tập hợp. Nó luôn hỏi cùng một câu.",
    "Khác capitalize(): phương thức này coi mỗi từ là phần đầu của một thứ gì đó.",
    "Lớp là bản thiết kế, đối tượng là ngôi nhà dựng theo nó. Năm chữ cái đặt móng.",
    "Phương thức này tự chạy đúng khoảnh khắc đối tượng ra đời. Tên nó mang hai gạch dưới.",
    "Bên trong phương thức, tham số đầu tiên chính là đối tượng. Python lặng lẽ truyền nó vào.",
    "Quên tham số đầu tiên, lời gọi sẽ nổ TypeError vì lý do tham số.",
    "Lớp con thừa hưởng mọi phương thức của lớp cha — đặt tên lớp cha vào trong ngoặc.",
    "Khi con ghi đè phương thức, nó vẫn có thể nhờ cha làm phần của mình.",
    "print() hỏi đối tượng khuôn mặt dễ đọc của nó. Phương thức đặc biệt này đưa ra câu trả lời.",
    "Mặc định đối tượng so theo danh tính. Phương thức đặc biệt này dạy chúng so theo nội dung.",
    "len() không phải phép thuật — nó chỉ gọi phương thức đặc biệt này trên đối tượng của bạn.",
    "Decorator này cho phương thức được đọc như thuộc tính thường — không có ngoặc ở nơi gọi.",
    "Phương thức lớp nhận lớp, không nhận instance. Tham số đầu của nó theo lệ gọi là cls.",
    "Một decorator viết hộ bạn __init__, __repr__ và __eq__ dựa trên chú thích.",
    "Bọc dòng rủi ro vào một khối được canh giữ. Nếu nó nổ, toà án đã sẵn sàng.",
    "Nói ra đúng ngoại lệ bạn mong đợi. Bắt tất cả sẽ giấu đi con bug bạn thật sự cần thấy.",
    "Khi văn bản không đúng, int() không ném TypeError — mà một lỗi khác rất cụ thể.",
    "Khối này chạy dù try thành công, thất bại, hay quay về sớm.",
    "Khi luật bị phá, đừng trả về một con số ma thuật — hãy công bố vấn đề thật to.",
    "Mọi ngoại lệ đều thừa hưởng từ một gốc chung. Đặt tên cho lỗi của bạn, nó gia nhập gia phả.",
    "Assert khẳng định điều bắt buộc phải đúng. Nếu thế giới không đồng ý, chương trình dừng và nói lý do.",
    "Tệp phải được đóng kể cả khi mã bên trong thất bại. Từ khóa này bảo đảm điều đó.",
    "load đọc từ tệp, loads đọc từ chuỗi. Chữ «s» thừa ra là viết tắt của «string».",
    "Quên ghép chuỗi và tung hứng dấu gạch chéo đi: đường dẫn có thể là một đối tượng có phương thức.",
    "Bắt lỗi rồi đặt cho nó một cái tên, để bạn đọc được thông điệp và ghi log cho đúng.",
    "with gọi một phương thức đặc biệt khi vào và một phương thức khác khi ra — kể cả khi ra vì ngoại lệ.",
    "Danh sách sinh ra được một con trỏ nhớ mình đã dừng ở đâu. Hàm có sẵn này tới xin một con.",
    "Mỗi lần gọi trao cho bạn giá trị kế tiếp. Khi dòng dữ liệu cạn, nó ném StopIteration.",
    "Một từ khóa biến hàm thành nhà máy giá trị: tạm dừng mỗi lần giao hàng, rồi chạy tiếp.",
    "Thay vì đưa ra từng mục, hãy giao cả dòng con cho Python để nó chảy qua.",
    "Đổi ngoặc vuông của comprehension thành ngoặc tròn là không lưu gì cả — giá trị hiện ra khi cần.",
    "Đưa cho nó một hàm và một đối tượng lặp; nhận lại một dòng giá trị đã biến đổi, lười biếng.",
    "Vị từ quyết định ai ở lại. Phần còn lại lặng lẽ rời dòng dữ liệu.",
    "Sắp xếp không so trực tiếp các phần tử — nó so thứ mà hàm khoá trả về.",
    "Trả về True khi ít nhất một mục đúng — dừng quét ngay khoảnh khắc tìm thấy.",
    "Chỉ trả về True khi mọi mục đều đúng — dừng ngay khi gặp kẻ nói dối đầu tiên.",
    "Ràng buộc một cái tên ngay trong biểu thức — hữu ích khi một dòng cần giá trị đó hai lần.",
    "Tệp có thể được chạy trực tiếp hoặc được import. Phương thức đặc biệt này phân biệt hai việc — và bảo vệ mã trình diễn của bạn.",
];

pub static VI_HINTS: &[&str] = &[
    "Hàm ghi văn bản ra console có năm chữ cái, bắt đầu bằng p.",
    "Ghép phép cộng và phép gán thành một toán tử hai ký tự.",
    "Tiền tố chỉ một chữ cái: chữ đầu của từ «format».",
    "Hàm có sẵn ba chữ cái, biến chuỗi thành số nguyên.",
    "Bốn chữ cái. Nó trả lời bằng <class '...'>.",
    "Hàm có sẵn hiện dấu nhắc và trả lại dòng nhập dưới dạng chuỗi.",
    "Ba chữ cái, đúng cho chuỗi, danh sách, từ điển và tập hợp.",
    "Không phải chữ thường — Python muốn dạng viết hoa chữ đầu.",
    "Bốn chữ cái, chữ đầu viết hoa, nghĩa là «ở đây không có gì cả».",
    "Ba chữ cái: viết tắt của «separator».",
    "Hai ký tự, đều là dấu gạch chéo.",
    "Hai ngôi sao, không có dấu cách.",
    "Hai chữ cái, theo sau là điều kiện và dấu hai chấm.",
    "Bốn chữ cái: «mọi trường hợp còn lại».",
    "Hai từ của nhánh, nấu lại thành bốn chữ cái.",
    "Ba chữ cái, mặt trái của phép HOẶC.",
    "Ba chữ cái, biến đúng thành sai.",
    "Năm chữ cái: «chừng nào còn…».",
    "Ba chữ cái, từ khóa vòng lặp phổ biến nhất trong Python.",
    "Năm chữ cái: đập vỡ vòng lặp từ bên trong.",
    "Tám chữ cái: «đi tiếp vòng sau».",
    "Đúng bốn chữ cái như nhánh if — nhưng treo trên vòng lặp.",
    "Từ khóa đứng giữa hai giá trị khả dĩ.",
    "Bốn chữ cái. Nhánh bao trùm là dấu gạch dưới.",
    "Sáu chữ cái: thêm một mục vào cuối.",
    "Một ký tự: dấu của «đếm từ phía sau».",
    "Chỉ số kết thúc không được tính: nhiều hơn phần tử cuối bạn muốn đúng một.",
    "Ba chữ cái: tiếng nút bần bật ra.",
    "Bốn chữ cái. Hàm sorted() trả về danh sách mới; phương thức này thì không.",
    "Bóc vào chính các biến, không phải vào một tuple mới.",
    "Ba chữ cái, cách hỏi từ điển một cách lịch sự.",
    "Một ký tự: dấu gán.",
    "Bốn chữ cái: số nhiều của thứ mà từ điển dùng để tra.",
    "Ba chữ cái: kiểu lưu các phần tử duy nhất không thứ tự.",
    "Ba chữ cái, mượn từ cú pháp vòng lặp.",
    "Chín chữ cái, bắt đầu bằng «enum».",
    "Ba chữ cái: viết tắt của «define».",
    "Sáu chữ cái: trao giá trị lại cho nơi gọi.",
    "Đúng ký tự đơn dùng để gán.",
    "Dùng chính tên của tham số đầu tiên ở bên trái dấu bằng.",
    "Một ký tự đứng trước tên tham số.",
    "Hai ký tự — nhiều hơn bản vị trí một ngôi sao.",
    "Sáu chữ cái, mượn từ phép tính lambda.",
    "Tám chữ cái: «không thuộc phạm vi cục bộ này».",
    "Một ký tự, đứng trên dòng def.",
    "Hai gạch dưới hai bên chữ doc.",
    "Sáu chữ cái: «cả module đều nhìn thấy».",
    "Giai thừa của không là một — giai thừa của một cũng là một.",
    "Năm chữ cái: biến mọi thứ thành chữ hoa.",
    "Năm chữ cái: gọt bỏ bờ mép.",
    "Năm chữ cái, phép ngược của join.",
    "Bốn chữ cái. Để ý thứ tự lạ: dấu phân cách đứng trước.",
    "Bảy chữ cái: đặt thứ này vào chỗ của thứ khác.",
    "Mười chữ cái: start + with.",
    "Bốn chữ cái. Người anh em nghiêm khắc hơn của nó không trả -1 mà ném ngoại lệ.",
    "Năm chữ cái, cùng từ với động từ «count».",
    "Số chữ số sau dấu thập phân trong 12.50.",
    "Một chữ cái trước dấu ngoặc kép: viết tắt của «raw».",
    "Hai chữ cái, toán tử thành viên Pythonic nhất.",
    "Năm chữ cái, từ dùng để chỉ tên một cuốn sách.",
    "Năm chữ cái, cùng từ với «một nhóm học sinh».",
    "Hai gạch dưới hai bên chữ init.",
    "Bốn chữ cái: tên quen thuộc của instance.",
    "Vẫn phải khai báo tham số này kể cả khi phương thức không dùng dữ liệu nào.",
    "Lớp đã định nghĩa ở ba dòng phía trên.",
    "Năm chữ cái: hàm có sẵn trả về đối tượng cha.",
    "Hai gạch dưới hai bên chữ str.",
    "Hai gạch dưới hai bên chữ eq (equality).",
    "Hai gạch dưới hai bên chữ len.",
    "Một decorator: a còng cộng từ «property».",
    "Mười một chữ cái: class + method.",
    "Một decorator: a còng cộng «dataclass».",
    "Ba chữ cái: «thử cái này xem».",
    "Sáu chữ cái: «nhưng lỡ như…».",
    "Hai từ dính liền: vấn đề nằm ở giá trị.",
    "Bảy chữ cái: «cuối cùng, dù thế nào».",
    "Năm chữ cái: giơ ngoại lệ lên.",
    "Lớp cơ sở chín chữ cái của gần như mọi lỗi có sẵn.",
    "Sáu chữ cái: khẳng định chắc chắn một điều là đúng.",
    "Bốn chữ cái, bạn đồng hành của as.",
    "Năm chữ cái: load + s(tring).",
    "Bốn chữ cái, chữ đầu viết hoa, import từ pathlib.",
    "Hai chữ cái: cùng từ khóa với import x as y.",
    "Hai gạch dưới hai bên chữ exit.",
    "Bốn chữ cái, viết tắt của động từ «to iterate».",
    "Bốn chữ cái: từ đứng sau «cái này».",
    "Năm chữ cái: trao ra một giá trị rồi tạm dừng.",
    "Hai từ: từ khóa generator cộng «from».",
    "Đúng từ khóa vòng lặp ba chữ cái như trong list comprehension.",
    "Ba chữ cái: từ dùng cho biểu đồ địa lý.",
    "Sáu chữ cái: từ dùng cho cái sàng.",
    "Ba chữ cái: tham số từ khóa đặt tên cho hàm sắp xếp.",
    "Ba chữ cái: «một vài trong số đó».",
    "Ba chữ cái: «toàn bộ tập hợp».",
    "Hai ký tự: dấu hai chấm và dấu bằng.",
    "Hai gạch dưới hai bên chữ name.",
];

pub static VI_CHAPTER_TITLES: &[&str] = &[
    "Những bước đầu trong rừng cây", "Dòng sông điều khiển",
    "Hành trang của người sưu tập", "Xưởng của hàm", "Cuộn giấy văn bản",
    "Đền thờ của lớp", "Toà án ngoại lệ", "Con đường Python chính hiệu",
];

pub static VI_CHAPTER_DESCS: &[&str] = &[
    "print(), biến, số, và cuộc nói chuyện đầu tiên với trình thông dịch.",
    "Rẽ nhánh, vòng lặp, và bốn dấu cách quyết định dòng chảy của chương trình.",
    "List, tuple, dict và set — bốn cách để giữ nhiều thứ cạnh nhau.",
    "def, return, tham số, closure và decorator — những câu chú có tên, dùng lại được.",
    "Lát cắt, tách, ghép và định dạng f-string — văn bản cũng là dữ liệu.",
    "Lớp, self, kế thừa, phương thức đặc biệt và dataclass — bản thiết kế của sinh vật sống.",
    "try / except / finally, raise, assert, tệp, json và context manager.",
    "Iterator, generator, comprehension, lambda, khoá sắp xếp và __main__ thiêng liêng.",
];

pub static VI_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "🐍: «Chào mừng tới nhà kính! Python đọc mã của bạn từng dòng — không có trình biên dịch mắng mỏ, chỉ có traceback trung thực.»",
    "🐍: «Ở đây thụt lề không phải trang trí, mà là cú pháp. Bốn dấu cách, và dòng sông đổi hướng.»",
    "🐍: «List là một hàng lọ, dict là kệ có nhãn. Chọn đúng đồ đạc là một nửa số bug biến mất.»",
    "🐍: «Đặt tên cho một mẩu việc một lần là gọi nó mãi mãi. Đó là toàn bộ mẹo của hàm.»",
    "🐍: «Văn bản là giao diện cổ nhất thế giới. Cắt nó gọn gàng, bạn sẽ không còn sợ tệp log.»",
    "🐍: «Lớp là khuôn bánh, đối tượng là bánh. Còn self chính là «chiếc bánh này».»",
    "🐍: «Traceback không phải lời sỉ nhục, mà là tấm bản đồ. Đọc dòng cuối trước, rồi đi lên.»",
    "🐍: «Luôn có cách viết ngắn hơn. Luôn luôn có — nhưng nó phải còn đọc được.»",
];

pub static VI_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "🐍✨: «Con rắn gật đầu hài lòng. Đó là lời khen cao nhất của Python.»",
    "🐍✨: «Thuận buồm xuôi gió! Dòng nước phục tùng thụt lề của bạn.»",
    "🐍✨: «Mọi thứ trong lọ của nó, mọi lọ trên kệ của nó. Đẹp.»",
    "🐍✨: «Xưởng gọn gàng: mọi dụng cụ đều có chuôi và đều có nhà.»",
    "🐍✨: «Không một sợi tưa. Các thư lại sẽ chấp thuận.»",
    "🐍✨: «Đền thờ đứng vững. Cột là phương thức, mái là self.»",
    "🐍✨: «Bế mạc: ngoại lệ đã bị bắt, xét xử và phóng thích.»",
    "🐍✨: «Dễ đọc, lười biếng, thanh lịch. Đó mới là Pythonic.»",
];

// ---------------------------------------------------------------------------
// Japanese (ja) tables — parallel arrays indexed by `number - 1`.
// The accessors above consult them before falling back to `Loc` (en/ru/ko).
// ---------------------------------------------------------------------------

pub static JA_TITLES: &[&str] = &[
    "こんにちは、フェリス！",
    "庭のエネルギー",
    "名前で語る",
    "数字のふりをしたテキスト",
    "きみは本当は何？",
    "訪れる人の声を聞く",
    "文字を数える",
    "大文字の真理",
    "正直な空",
    "言葉をつなぐ糊",
    "整数の組だけ",
    "倍化のルーン",
    "最初の分岐",
    "もう一方の岸",
    "真ん中の枝",
    "同時にふたつの鍵",
    "反転するレンズ",
    "成り立つあいだ",
    "順に行進する",
    "川を離れる",
    "石をひとつ飛ばす",
    "ループの第二幕",
    "一行の選択",
    "パターンの門",
    "もうひとつの壺",
    "終わりから数える",
    "リストへの窓",
    "最後のひとつを取る",
    "順に並べる",
    "包みを解く",
    "寛容な鍵",
    "新しい棚のラベル",
    "ラベルを読む",
    "それぞれひとつだけ",
    "ひと息でリストを",
    "壺に番号を振る",
    "呪文に名を与える",
    "結果を返す",
    "親切な既定値",
    "名前で呼ぶ",
    "いくつでも贈り物を",
    "名前付きの贈り物の袋",
    "名前のない関数",
    "ひとつ外へ手を伸ばす",
    "包み込む印",
    "隠された刻文",
    "共有の台帳",
    "鏡の中の鏡",
    "礼儀正しく叫ぶ",
    "縁を整える",
    "封印を破る",
    "糸を織る",
    "言葉を差し替える",
    "最初の文字たち",
    "どこに隠れている？",
    "カニは何匹？",
    "金の2桁",
    "そのままの道",
    "中にある？",
    "表紙にふさわしい名",
    "最初の設計図",
    "誕生の儀式",
    "まさにこのカニ",
    "自分自身の仕草",
    "王家の血筋",
    "祖先を呼ぶ",
    "自己紹介の仕方",
    "ふたりのカニ、ひとつの名",
    "袋はどれだけ満ちている？",
    "変装したメソッド",
    "種を代表して語る",
    "自ら書く設計図",
    "守られた門",
    "受け止める条項",
    "正しい犯人",
    "何があっても",
    "警報を鳴らす",
    "自分の一族",
    "番人の誓い",
    "ひとりで閉まる扉",
    "台帳を読む",
    "現代の地図",
    "犯人に名を与える",
    "門を閉じる",
    "流れを開く",
    "一歩進む",
    "終わりなく与える",
    "流れを委ねる",
    "怠惰な合計",
    "ひとつの呪文をすべてに",
    "篩",
    "秘密の規則で並べる",
    "少なくともひとつ",
    "すべてひとつ残らず",
    "代入して同時に尋ねる",
    "入口の守護者",
];

pub static JA_CONCEPTS: &[&str] = &[
    "print() と最初の出力",
    "変数と累積代入",
    "f-string と埋め込み",
    "int() による型変換",
    "type() で値を調べる",
    "ユーザー入力の読み取り",
    "len() で長さを測る",
    "真偽値は大文字で",
    "「値がない」を表す None",
    "print() のキーワード引数",
    "切り捨て除算",
    "べき乗",
    "条件分岐",
    "else の枝",
    "連鎖する条件",
    "論理積",
    "否定",
    "while ループ",
    "for と range() で反復",
    "break で早めに抜ける",
    "反復を飛ばす",
    "for ... else",
    "条件式",
    "構造的パターンマッチ",
    "リストを伸ばす",
    "負のインデックス",
    "start:stop のスライス",
    "pop() で要素を取り出す",
    "その場で並べ替え",
    "タプルのアンパック",
    "安全な辞書アクセス",
    "辞書に項目を足す",
    "辞書を反復する",
    "集合で重複を除く",
    "リスト内包表記",
    "enumerate() で添字と値",
    "関数の定義",
    "値を返す",
    "既定引数",
    "キーワード引数",
    "可変長位置引数",
    "可変長キーワード引数",
    "無名関数",
    "クロージャと nonlocal",
    "デコレータ",
    "docstring",
    "モジュールレベルの状態",
    "再帰と基底条件",
    "大文字小文字の変換",
    "空白を取り除く",
    "テキストをリストに分割",
    "リストをテキストに結合",
    "部分文字列の置換",
    "接頭辞の判定",
    "部分文字列の位置",
    "出現回数を数える",
    "f-string の中の書式指定",
    "生文字列",
    "所属の判定",
    "各単語を大文字に",
    "クラスの定義",
    "コンストラクタ",
    "インスタンス参照",
    "メソッドは self を取る",
    "継承",
    "super() で委譲する",
    "__str__ ダンダー",
    "値による等価",
    "__len__ ダンダー",
    "計算された属性",
    "クラスメソッド",
    "データクラス",
    "危険なコードを守る",
    "例外を捕まえる",
    "具体的な例外の型",
    "必ず走る後片付け",
    "自分でエラーを出す",
    "独自の例外クラス",
    "健全性の確認",
    "コンテキストマネージャ",
    "JSON テキストの解析",
    "ファイルパスをオブジェクトとして",
    "例外オブジェクトを束縛する",
    "独自のコンテキストマネージャ",
    "イテレータ",
    "イテレータから値を取り出す",
    "ジェネレータ関数",
    "サブイテレータへの委譲",
    "ジェネレータ式",
    "関数のマッピング",
    "述語で絞り込む",
    "独自のソートキー",
    "存在の確認",
    "全称の確認",
    "セイウチ演算子",
    "スクリプトかモジュールか",
];

pub static JA_LORES: &[&str] = &[
    "温室は誰かが話すまで静かです。組み込みの呼び出しひとつで、蛇は頭を上げます。",
    "変数は名前の付いた壺。中身を足せますが、演算子でそう告げる必要があります。",
    "プラス記号をひとつも使わずに、テキストと値を貼り合わせます。引用符の前の1文字が扉を開きます。",
    "外の世界から来る値はいつもテキストです。計算の前に、数値になってもらいましょう。",
    "Python は型について嘘をつきません。丁寧に尋ねるだけです。",
    "決して耳を傾けないゲームは、ただの講義です。問いかければ、温室が答えます。",
    "どのコレクションも自分の大きさを知っています。手で数える必要はありません。",
    "Python ではふたつの真理値は古代の神のように名付けられています。大文字で、それについて容赦がありません。",
    "ただ空の壺もあります。Python にはそのための、ひとつの品位ある言葉があります。",
    "既定では print() は値を空白で区切ります。その空白は何にでも置き換えられます。",
    "スラッシュ1本なら浮動小数点。2本なら余りを捨てて、整数の組だけを残します。",
    "キーボードに pow の記号はないので、Python は空から星をふたつ借りてきました。",
    "決して分かれない川は、決して選びません。選択の最初のキーワードはたった2文字です。",
    "どの分岐にも両岸があります。二番目には条件がまったく要りません。",
    "Python は else if とは書きません。ふたつの言葉をひとつに溶かして、打鍵を1回節約してくれました。",
    "同時にふたつの鍵を回すことを求める扉もあります。Python はそれを記号ではなく言葉で綴ります。",
    "False と比べる代わりに、問いを反転させます。読みやすく、嘘をつきません。",
    "条件が真のあいだ繰り返し、崩れた瞬間に止まるループ。",
    "Python のループは数えません。ものの上を歩きます。range() は歩くための数値の列を作ります。",
    "答えがもう見つかっていることもあります。一周を終えずに、すぐループを離れましょう。",
    "ループを壊さず、この石だけ飛ばして歩き続けます。",
    "Python のループには秘密の第二幕があります。ループが一度も壊されなかったときだけ演じられます。",
    "if/else 全体を式に押し込みます。値が先、問いが後。",
    "Python 3.10 から、ひとつの match が多くの扉を開けます。各扉は…まあ、見てのお楽しみ。",
    "リストは右端で伸びます。そのメソッドは6文字で、リスト自体は返しません。",
    "Python は前からは0で、後ろからは小さなマイナス記号で数えます。",
    "スライスは start から stop の手前までを取ります。stop は含みません。",
    "取り除いたものを返すメソッドもあります。これもそうです。リストは壺ひとつ分短くなります。",
    "このメソッドはリスト自体を変え、None を返します。忘れるのは通過儀礼のようなものです。",
    "タプルはひとつの包みとして旅をし、要素の数だけの名前に分かれます。",
    "角括弧は存在しない鍵で KeyError を出します。このメソッドは代わりの値を差し出します。",
    "存在しない鍵への代入は失敗しません。静かに棚を作ります。",
    "辞書はラベルだけ、値だけ、あるいは両方を渡せます。",
    "集合は原則として重複を拒みます。騒がしいリストを渡せば、静かなリストが返ります。",
    "角括弧の中でリストを組み立てます。必要なキーワードはループを始めるのと同じ。",
    "手で数えると off-by-one の霊が寄ってきます。この助っ人は添字と要素を一緒に渡します。",
    "3文字で、仕事の塊が永遠に呼べる名前付きの道具になります。",
    "return がなければ、関数は None と答えます。礼儀正しいけれど、役には立ちません。",
    "引数に代替値を与えれば、呼び出し側は忘れても壊れません。",
    "キーワード引数は呼び出しを自己文書化します。名前が値と一緒に旅をします。",
    "星ひとつが、はぐれた位置引数をすべてひとつのタプルに集めます。",
    "星ふたつが、はぐれたキーワード引数をすべて辞書に集めます。",
    "ひとつの式のために、Python はギリシャ文字の名前を持つ一行の関数を用意します。",
    "内側の関数は外側の変数を自由に読めますが、書き込みには許可証が要ります。",
    "デコレータは関数を別の関数で包みます。適用する印は1文字です。",
    "関数の中の最初の文字列がその説明になり、ダンダー属性に住みます。",
    "関数の中からモジュールレベルの変数に触れるには、明示的な宣言が要ります。",
    "再帰関数はいつ止まるかを知らなければなりません。そのひとつの値が塔の床です。",
    "文字列は不変なので、大小変換は新しい文字列を返し、元はそのままです。",
    "ユーザー入力は見えない空白に包まれて届きます。ひとつのメソッドが両端から一度に取り除きます。",
    "文字列がひとつ入り、文字列のリストが出てきます。区切り文字が切れ目を決めます。",
    "区切り文字が前に立ち、メソッドを呼びます。リストは客です。",
    "検索と置換を一度に。しかも元の文字列は昔の自分を忘れません。",
    "文字列に、何かで始まるかを尋ねます。答えは True か False で、講義はありません。",
    "答えは添字、見つからなければ -1。",
    "ループは不要。文字列は各客が何回現れたかをすでに知っています。",
    "コロンのあと、f-string は小さな書式言語を受け付けます。精度、幅、整列。",
    "Windows のパスのバックスラッシュはエスケープ文字です。文字列に解釈を禁じない限り。",
    "同じキーワードが文字列、リスト、辞書、集合で使えます。いつも同じ問いをします。",
    "capitalize() とは違います。このメソッドはすべての単語を何かの始まりとして扱います。",
    "クラスは設計図、オブジェクトはそこから建つ家。5文字が基礎を据えます。",
    "このメソッドはオブジェクトが生まれた瞬間に自動で走ります。名は二重アンダースコアをまとっています。",
    "メソッドの中では、最初の引数がオブジェクト自身です。Python は黙って渡します。",
    "最初の引数を忘れると、呼び出しは引数についての TypeError で爆発します。",
    "サブクラスは親のすべてのメソッドを継承します。括弧の中に親の名前を入れます。",
    "子がメソッドを上書きしても、親に自分の役目を頼めます。",
    "print() はオブジェクトに人間向けの顔を求めます。このダンダーがそれを差し出します。",
    "既定ではオブジェクトは同一性で比べます。このダンダーは中身で比べることを教えます。",
    "len() は魔法ではありません。あなたのオブジェクトのこのダンダーを呼ぶだけです。",
    "このデコレータはメソッドを普通の属性のように読ませます。呼び出しに括弧は要りません。",
    "クラスメソッドはインスタンスではなくクラスを受け取ります。最初の引数は慣習的に cls です。",
    "デコレータひとつが、注釈に基づいて __init__、__repr__、__eq__ を書いてくれます。",
    "危険な行を守られたブロックで包みます。爆発しても、法廷はすでに準備済み。",
    "予想する例外を正確に名指しします。大雑把な捕捉は、見るべきバグを隠します。",
    "テキストが不正なとき int() は TypeError を出しません。もっと具体的な別のエラーを出します。",
    "このブロックは try が成功しても、失敗しても、途中で return しても走ります。",
    "規則が破られたら、魔法の数値を返さず、問題を大きな声で告げます。",
    "すべての例外はひとつの根から継承します。エラーに名前を与えれば、家系図に加わります。",
    "アサーションは成り立つべきことを宣言します。世界が同意しなければ、プログラムは止まって理由を告げます。",
    "中のコードが失敗してもファイルは閉じなければなりません。このキーワードがそれを保証します。",
    "load はファイルから、loads は文字列から読みます。余分な s は string の s です。",
    "文字列連結とバックスラッシュの曲芸は忘れましょう。パスはメソッドを持つオブジェクトになれます。",
    "エラーを捕まえたら名前を与え、メッセージを読んで正しく記録できるようにします。",
    "with は入るときにひとつのダンダーを、出るときにもうひとつを呼びます。出口が例外でも。",
    "リストは止まった場所を覚えるカーソルを生み出せます。この組み込み関数がそれを求めます。",
    "呼ぶたびに次の値が手に入ります。流れが尽きれば StopIteration を出します。",
    "キーワードひとつで関数が値の工場になります。渡すたびに止まり、あとで再開します。",
    "要素をひとつずつ yield する代わりに、サブの流れ全体を Python に渡して流してもらいます。",
    "内包表記の角括弧を丸括弧に変えれば何も保存されず、値は必要になったときに現れます。",
    "関数とイテラブルを渡せば、変換された値の遅延ストリームが返ります。",
    "述語が残る者を決めます。それ以外は静かに流れを去ります。",
    "並べ替えは要素を直接比べません。キー関数が返すものを比べます。",
    "真である要素がひとつでもあれば True。見つけた瞬間に走査を止めます。",
    "すべての要素が真のときだけ True。最初の嘘つきで止まります。",
    "式の中で名前に束縛します。一行で値を二度使いたいときに便利。",
    "ファイルは直接実行も、インポートもされます。このダンダーが両者を見分け、デモコードを守ります。",
];

pub static JA_HINTS: &[&str] = &[
    "コンソールに文字を書く関数は5文字で、p で始まります。",
    "加算と代入をひとつの2文字の演算子にまとめます。",
    "接頭辞は1文字。「format」の最初の文字です。",
    "文字列を整数にする3文字の組み込み関数。",
    "4文字。`<class '...'>` と答えてくれます。",
    "プロンプトを表示し、入力された行を文字列で返す組み込み関数。",
    "3文字。文字列、リスト、辞書、集合のどれにも使えます。",
    "`true` ではありません。Python は大文字の形を求めます。",
    "4文字、大文字で「ここには何もない」。",
    "3文字。「separator」の略です。",
    "2文字、どちらもスラッシュ。",
    "アスタリスク2つ、空白なし。",
    "2文字のあとに条件とコロン。",
    "4文字。「その他のすべての場合」。",
    "「else」と「if」が合わさって4文字。",
    "3文字、`or` の反対。",
    "true を false に変える3文字。",
    "5文字。「〜のあいだ」。",
    "3文字、Python で最も一般的なループのキーワード。",
    "5文字。内側からループを砕きます。",
    "8文字。「次のものへ進む」。",
    "if の枝と同じ4文字の言葉。ただしループに添えます。",
    "キーワードはふたつの値のあいだに置きます。",
    "4文字。ワイルドカードの枝は `_`。",
    "6文字。末尾に要素をひとつ足します。",
    "1文字。「後ろから」の印。",
    "終端は排他的。欲しい最後の要素のひとつ先を指定します。",
    "3文字。コルクが抜ける音。",
    "4文字。`sorted()` は新しいリストを返しますが、このメソッドは返しません。",
    "変数そのものを解きます。新しいタプルを作るのではありません。",
    "3文字、辞書にものを尋ねる礼儀正しい方法。",
    "1文字、代入の記号。",
    "4文字。辞書の鍵の複数形。",
    "3文字。順序を持たず一意な要素を保存する型。",
    "3文字、ループの構文から借りてきます。",
    "9文字、「enum」で始まります。",
    "3文字。「define」の略。",
    "6文字。呼び出し元に値を返します。",
    "代入と同じ1文字。",
    "イコールの左に、最初の引数の名前をそのまま書きます。",
    "引数名の前に1文字。",
    "2文字。位置引数の版より星がひとつ多い。",
    "6文字、ラムダ計算から借りてきました。",
    "8文字。「このローカルスコープのものではない」。",
    "1文字、`def` の上の行に置きます。",
    "`doc` を二重アンダースコアで囲みます。",
    "6文字。「モジュール全体から見える」。",
    "0の階乗は1。1の階乗も1。",
    "5文字。すべてを大文字にします。",
    "5文字。縁を剥がします。",
    "5文字、`join` の逆。",
    "4文字。順序が珍しいので注意。区切り文字が先です。",
    "7文字。何かを別のものに置き換えます。",
    "10文字。`start` + `with`。",
    "4文字。-1 を返さず例外を出す、厳しい兄弟もいます。",
    "5文字。「数える」という動詞と同じ言葉。",
    "`12.50` の小数点以下の桁数。",
    "引用符の前の1文字。「raw」の略。",
    "2文字、もっとも Pythonic な所属演算子。",
    "5文字、本の題名を表す言葉。",
    "5文字。「生徒の集まり」と同じ言葉。",
    "`init` を二重アンダースコアで囲みます。",
    "4文字。インスタンスの慣習的な名前。",
    "データを使わないメソッドでも、この引数は宣言します。",
    "三行上で定義されたクラス。",
    "5文字。親オブジェクトを返す組み込み。",
    "`str` を二重アンダースコアで囲みます。",
    "`eq`（equality）を二重アンダースコアで囲みます。",
    "`len` を二重アンダースコアで囲みます。",
    "デコレータ：`@` と「property」。",
    "11文字。`class` + `method`。",
    "デコレータ：`@` と「dataclass」。",
    "3文字。「これを試す」。",
    "6文字。「しかし〜の場合には」。",
    "ふたつの単語が繋がっています。問題は*値*です。",
    "7文字。「最後に、何があっても」。",
    "5文字。例外を持ち上げます。",
    "ほとんどすべての組み込みエラーの、9文字の基底クラス。",
    "6文字。何かが成り立つと固く述べます。",
    "4文字、`as` の相棒。",
    "5文字。load + s(tring)。",
    "4文字、大文字で、`pathlib` からインポートします。",
    "2文字。`import x as y` と同じキーワード。",
    "`exit` を二重アンダースコアで囲みます。",
    "4文字。「反復する」という動詞を短くしたもの。",
    "4文字。「this」の次。",
    "5文字。値を渡して止まります。",
    "2語。ジェネレータのキーワードと「from」。",
    "リスト内包表記と同じ3文字のループキーワード。",
    "3文字。地図を表す言葉。",
    "6文字。篩を表す言葉。",
    "3文字。並べ替え関数を指定するキーワード引数。",
    "3文字。「そのうちのいくつか」。",
    "3文字。「集合全体」。",
    "2文字。コロンとイコール。",
    "`name` を二重アンダースコアで囲みます。",
];

pub static JA_CHAPTER_TITLES: &[&str] = &[
    "森の最初の一歩",
    "制御の流れの川",
    "収集家の革袋",
    "関数の工房",
    "テキストの巻物",
    "クラスの神殿",
    "例外の法廷",
    "Python らしき道",
];

pub static JA_CHAPTER_DESCS: &[&str] = &[
    "print()、変数、数値、そしてインタープリタとの最初の会話。",
    "分岐、ループ、そしてプログラムの行き先を決める4つの空白。",
    "リスト、タプル、辞書、集合 — たくさんのものをひとまとめに置く4つの方法。",
    "def、return、引数、クロージャ、デコレータ — 名前のある再利用可能な呪文。",
    "スライス、分割、結合、f-string の整形 — テキストもデータです。",
    "クラス、self、継承、ダンダーメソッド、データクラス — 生きたものの設計図。",
    "try / except / finally、raise、assert、ファイル、json、コンテキストマネージャ。",
    "イテレータ、ジェネレータ、内包表記、lambda、sorted のキー、そして聖なる __main__。",
];

pub static JA_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "🐍：「温室へようこそ！Python はコードを一行ずつ読みます。コンパイラの小言はなく、あるのは正直なトレースバックだけ。」",
    "🐍：「ここではインデントは飾りではなく文法です。4つの空白で川の流れが変わります。」",
    "🐍：「リストは壺の列、辞書はラベルの付いた棚。正しい家具を選べば、バグの半分は消えます。」",
    "🐍：「仕事に一度名前をつければ、永遠に呼び出せます。それが関数のすべて。」",
    "🐍：「テキストは世界で最も古いインターフェース。きれいに切る術を覚えれば、ログファイルを恐れることはありません。」",
    "🐍：「クラスは型抜き、オブジェクトは抜かれたクッキー。そして self は『まさにこのクッキー』です。」",
    "🐍：「トレースバックは侮辱ではなく地図です。最後の行から読み、上へ歩いていきましょう。」",
    "🐍：「もっと短く書く方法はあります。いつでもあります。ただし読みやすさは手放さずに。」",
];

pub static JA_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "🐍✨：「蛇が満足げにうなずきました。これが Python の最高の褒め言葉です。」",
    "🐍✨：「順調な航行！流れはあなたのインデントに従います。」",
    "🐍✨：「すべてが自分の壺に、壺はすべて棚に。美しい。」",
    "🐍✨：「整った工房。どの道具にも持ち手と居場所があります。」",
    "🐍✨：「ほつれひとつない仕上がり。写字生も認めるでしょう。」",
    "🐍✨：「神殿は立っています。柱はメソッド、屋根は self。」",
    "🐍✨：「事件は却下。例外は捕らえられ、裁かれ、解放されました。」",
    "🐍✨：「読みやすく、遅延評価で、エレガント。これこそ Pythonic。」",
];
