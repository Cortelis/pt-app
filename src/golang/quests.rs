//! Quests catalog for the Go world ("The Gopher Burrow").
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

    /// Go is case-sensitive; only surrounding and repeated whitespace is
    /// forgiven, so tokens like `:=` and `...` stay comfortable to type.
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
        id: "basics", number: 1, icon: "🐹",
        title: super::tr("First Steps in the Burrow", "Первые шаги в норе", "굴 속의 첫걸음"),
        desc: super::tr(
            "package, import, func main, variables, the basic types and the zero value.",
            "package, import, func main, переменные, базовые типы и нулевое значение.",
            "package, import, func main, 변수, 기본 타입, 제로 값.",
        ),
        mascot_initial: super::tr(
            "Go compiles the whole program before it runs, so every mistake is caught early. It will also scold you for unused variables.",
            "Go компилирует всю программу до запуска, поэтому каждая ошибка ловится рано. Ещё он отругает за неиспользуемые переменные.",
            "Go는 실행 전에 프로그램 전체를 컴파일해서 실수를 일찍 잡아냅니다. 안 쓰는 변수도 혼내고요.",
        ),
        mascot_success: super::tr(
            "Build passed. The burrow is warm and the gopher approves.",
            "Сборка прошла. В норе тепло, и гофер одобряет.",
            "빌드 통과. 굴이 따뜻하고 고퍼가 만족합니다.",
        ),
    },
    Chapter {
        id: "flow", number: 2, icon: "🧭",
        title: super::tr("Rivers of Control Flow", "Реки управления потоком", "제어 흐름의 강"),
        desc: super::tr(
            "if with a statement, the one and only for loop, switch without fallthrough and defer.",
            "if с инструкцией, единственный цикл for, switch без провала и defer.",
            "문장이 있는 if, 유일한 for 반복문, 폴스루 없는 switch, 그리고 defer.",
        ),
        mascot_initial: super::tr(
            "Go has one loop keyword and it does the work of three. Learn its shapes and you never miss `while`.",
            "У Go одно ключевое слово цикла, и оно делает работу трёх. Освой его формы — и не будешь скучать по `while`.",
            "Go에는 반복 키워드가 하나뿐이고 그게 셋의 일을 합니다. 모양을 익히면 `while`이 그립지 않아요.",
        ),
        mascot_success: super::tr(
            "Every branch accounted for, and nothing leaked past its scope.",
            "Все ветки учтены, и ничто не вытекло за свою область.",
            "모든 분기를 처리했고 스코프를 벗어난 것도 없네요.",
        ),
    },
    Chapter {
        id: "collections", number: 3, icon: "🗃️",
        title: super::tr("The Slice Satchel", "Сумка со срезами", "슬라이스 주머니"),
        desc: super::tr(
            "make, append, len and cap, maps with the comma-ok idiom, copy and sort.",
            "make, append, len и cap, словари с идиомой comma-ok, copy и sort.",
            "make, append, len, cap, comma-ok 관용구의 맵, copy, sort.",
        ),
        mascot_initial: super::tr(
            "A slice is a little header: pointer, length, capacity. Understand those three numbers and append stops surprising you.",
            "Срез — маленький заголовок: указатель, длина, ёмкость. Пойми эти три числа, и append перестанет удивлять.",
            "슬라이스는 작은 헤더예요. 포인터, 길이, 용량. 이 세 숫자를 이해하면 append가 놀라게 하지 않습니다.",
        ),
        mascot_success: super::tr(
            "No reallocation surprises, no aliased backing arrays. Tidy satchel.",
            "Никаких неожиданных перевыделений и общих базовых массивов. Аккуратная сумка.",
            "재할당에 놀랄 일도, 공유된 기반 배열도 없네요. 깔끔한 주머니입니다.",
        ),
    },
    Chapter {
        id: "functions", number: 4, icon: "🧩",
        title: super::tr("Workshop of Functions", "Мастерская функций", "함수의 공방"),
        desc: super::tr(
            "Multiple return values, named results, variadics, closures, defer and first-class functions.",
            "Несколько возвращаемых значений, именованные результаты, вариадики, замыкания, defer и функции как значения.",
            "다중 반환값, 이름 있는 결과, 가변 인자, 클로저, defer, 일등 함수.",
        ),
        mascot_initial: super::tr(
            "A Go function may return several values at once — which is how errors travel without exceptions.",
            "Функция Go может вернуть несколько значений сразу — так ошибки путешествуют без исключений.",
            "Go 함수는 값을 여러 개 반환할 수 있어요. 예외 없이 오류가 이동하는 방법이죠.",
        ),
        mascot_success: super::tr(
            "Clean signatures, deferred cleanup, no forgotten returns.",
            "Чистые сигнатуры, отложенная очистка, ни одного забытого возврата.",
            "깔끔한 시그니처, 지연된 정리, 잊힌 반환은 없네요.",
        ),
    },
    Chapter {
        id: "structs", number: 5, icon: "🏛️",
        title: super::tr("Temple of Structs", "Храм структур", "구조체의 신전"),
        desc: super::tr(
            "type, struct, methods, pointer receivers, embedding, interfaces and type switches.",
            "type, struct, методы, указательные получатели, встраивание, интерфейсы и переключатели типов.",
            "type, struct, 메서드, 포인터 리시버, 임베딩, 인터페이스, 타입 스위치.",
        ),
        mascot_initial: super::tr(
            "Go has no classes. It has structs and methods, and interfaces are satisfied implicitly — no `implements` keyword.",
            "В Go нет классов. Есть структуры и методы, а интерфейсы удовлетворяются неявно — без слова `implements`.",
            "Go에는 클래스가 없습니다. 구조체와 메서드가 있고, 인터페이스는 암묵적으로 만족됩니다. `implements` 키워드도 없어요.",
        ),
        mascot_success: super::tr(
            "The temple stands on composition, and every interface is satisfied by behaviour, not by declaration.",
            "Храм стоит на композиции, и каждый интерфейс удовлетворён поведением, а не объявлением.",
            "신전이 합성 위에 서 있고, 모든 인터페이스가 선언이 아니라 행동으로 만족됐네요.",
        ),
    },
    Chapter {
        id: "errors", number: 6, icon: "⚖️",
        title: super::tr("Court of Errors", "Суд ошибок", "오류의 법정"),
        desc: super::tr(
            "error as a value, errors.New, wrapping with %w, errors.Is and As, panic and recover.",
            "error как значение, errors.New, обёртка через %w, errors.Is и As, panic и recover.",
            "값으로서의 error, errors.New, %w로 감싸기, errors.Is와 As, panic과 recover.",
        ),
        mascot_initial: super::tr(
            "In Go an error is a value you return, not an exception you throw. That single decision shapes every API you will write.",
            "В Go ошибка — значение, которое возвращают, а не исключение, которое бросают. Это решение формирует каждый API, который ты напишешь.",
            "Go에서 오류는 던지는 예외가 아니라 반환하는 값입니다. 이 결정이 앞으로 쓸 모든 API를 형성해요.",
        ),
        mascot_success: super::tr(
            "Case dismissed: the error was wrapped, inspected and handled.",
            "Дело закрыто: ошибка обёрнута, изучена и обработана.",
            "사건 종결! 오류는 감싸지고, 검사되고, 처리됐습니다.",
        ),
    },
    Chapter {
        id: "concurrency", number: 7, icon: "🧵",
        title: super::tr("The Goroutine Warren", "Нора горутин", "고루틴 굴"),
        desc: super::tr(
            "go, channels, select, WaitGroup, Mutex and the race detector's favourite mistakes.",
            "go, каналы, select, WaitGroup, Mutex и любимые ошибки race detector.",
            "go, 채널, select, WaitGroup, Mutex, 그리고 레이스 탐지기가 좋아하는 실수들.",
        ),
        mascot_initial: super::tr(
            "Goroutines are cheap, which is exactly why you must think about who owns the data. Channels pass it; mutexes guard it.",
            "Горутины дешёвы — именно поэтому надо думать, кому принадлежат данные. Каналы их передают, мьютексы охраняют.",
            "고루틴은 싸서, 데이터 소유권을 반드시 생각해야 합니다. 채널은 전달하고 뮤텍스는 보호하죠.",
        ),
        mascot_success: super::tr(
            "No deadlocks, no races, every goroutine accounted for. The warren hums.",
            "Ни дедлоков, ни гонок, каждая горутина учтена. Нора гудит.",
            "교착도 경쟁도 없고 모든 고루틴이 정리됐네요. 굴이 활기찹니다.",
        ),
    },
];

/// Finds a quest by id ("go-01-package").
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
    // Chapter 1 — First Steps in the Burrow (1..=12)
    // =====================================================================
    Quest {
        id: "go-01-package", chapter_id: "basics", number: 1, xp_reward: 25,
        answers: &[&["package"]], placeholders: &[Some("package")],
        code: &[
            r#"// Every Go file starts with its package"#,
            r#"{slot} main"#,
        ],
        title: super::tr("Every File Belongs Somewhere", "Каждый файл чему-то принадлежит", "모든 파일은 어딘가에 속한다"),
        concept: super::tr("Packages", "Пакеты", "패키지"),
        lore: super::tr(
            "A Go file declares its package before anything else. `package main` is special: it produces an executable.",
            "Файл Go объявляет свой пакет прежде всего остального. `package main` особенный: он производит исполняемый файл.",
            "Go 파일은 무엇보다 먼저 패키지를 선언합니다. `package main`은 특별해서 실행 파일을 만듭니다.",
        ),
        hint: super::tr(
            "Seven letters: the declaration at the top of every file.",
            "Семь букв: объявление в начале каждого файла.",
            "일곱 글자, 모든 파일 맨 위의 선언이에요.",
        ),
    },
    Quest {
        id: "go-02-import", chapter_id: "basics", number: 2, xp_reward: 25,
        answers: &[&["import"]], placeholders: &[Some("import")],
        code: &[
            r#"{slot} "fmt""#,
            r#""#,
            r#"func main() {"#,
            r#"    fmt.Println("Hello, Ferris!")"#,
            r#"}"#,
        ],
        title: super::tr("Borrowing a Tool", "Одолжить инструмент", "도구 빌려 오기"),
        concept: super::tr("Imports", "Импорты", "임포트"),
        lore: super::tr(
            "Go has a small language and a large standard library. Everything outside your package must be imported explicitly.",
            "У Go маленький язык и большая стандартная библиотека. Всё вне твоего пакета нужно импортировать явно.",
            "Go는 언어가 작고 표준 라이브러리가 큽니다. 패키지 밖의 모든 것은 명시적으로 임포트해야 해요.",
        ),
        hint: super::tr(
            "Six letters: the keyword before \"fmt\".",
            "Шесть букв: ключевое слово перед \"fmt\".",
            "여섯 글자, \"fmt\" 앞의 키워드예요.",
        ),
    },
    Quest {
        id: "go-03-func", chapter_id: "basics", number: 3, xp_reward: 25,
        answers: &[&["func"]], placeholders: &[Some("func")],
        code: &[
            r#"{slot} main() {"#,
            r#"    fmt.Println("running")"#,
            r#"}"#,
        ],
        title: super::tr("The Entry Point", "Точка входа", "진입점"),
        concept: super::tr("Functions and main", "Функции и main", "함수와 main"),
        lore: super::tr(
            "A program starts at `main` in `package main`. The keyword that declares it is four letters and used for every function.",
            "Программа начинается с `main` в `package main`. Ключевое слово, объявляющее её, состоит из четырёх букв и используется для каждой функции.",
            "프로그램은 `package main`의 `main`에서 시작합니다. 그것을 선언하는 키워드는 네 글자이고 모든 함수에 쓰여요.",
        ),
        hint: super::tr(
            "Four letters: short for «function».",
            "Четыре буквы: сокращение от «function».",
            "네 글자, 'function'의 약자예요.",
        ),
    },
    Quest {
        id: "go-04-println", chapter_id: "basics", number: 4, xp_reward: 25,
        answers: &[&["Println"]], placeholders: &[Some("Println")],
        code: &[
            r#"fmt.{slot}("Hello, Ferris!")"#,
        ],
        title: super::tr("Speaking to the Terminal", "Обратиться к терминалу", "터미널에 말 걸기"),
        concept: super::tr("fmt.Println", "fmt.Println", "fmt.Println"),
        lore: super::tr(
            "The `fmt` package formats and prints. This function adds spaces between arguments and a newline at the end.",
            "Пакет `fmt` форматирует и печатает. Эта функция добавляет пробелы между аргументами и перевод строки в конце.",
            "`fmt` 패키지는 서식을 만들고 출력합니다. 이 함수는 인자 사이에 공백을, 끝에 줄바꿈을 더해요.",
        ),
        hint: super::tr(
            "Seven letters: Print + ln (line).",
            "Семь букв: Print + ln (line).",
            "일곱 글자, Print + ln(line)이에요.",
        ),
    },
    Quest {
        id: "go-05-var", chapter_id: "basics", number: 5, xp_reward: 25,
        answers: &[&["var"]], placeholders: &[Some("var")],
        code: &[
            r#"{slot} energy int = 100"#,
            r#"fmt.Println(energy)"#,
        ],
        title: super::tr("The Explicit Declaration", "Явное объявление", "명시적 선언"),
        concept: super::tr("var with a type", "var с типом", "타입이 있는 var"),
        lore: super::tr(
            "This keyword works everywhere, including package level, and lets you state the type explicitly.",
            "Это ключевое слово работает везде, включая уровень пакета, и позволяет явно указать тип.",
            "이 키워드는 패키지 수준을 포함해 어디서나 동작하고 타입을 명시할 수 있어요.",
        ),
        hint: super::tr(
            "Three letters: the long form of a declaration.",
            "Три буквы: длинная форма объявления.",
            "세 글자, 선언의 긴 형태예요.",
        ),
    },
    Quest {
        id: "go-06-short", chapter_id: "basics", number: 6, xp_reward: 25,
        answers: &[&[":="]], placeholders: &[Some(":=")],
        code: &[
            r#"energy {slot} 100"#,
            r#"fmt.Println(energy)"#,
        ],
        title: super::tr("The Short Declaration", "Короткое объявление", "짧은 선언"),
        concept: super::tr("Type inference with :=", "Вывод типа через :=", ":="),
        lore: super::tr(
            "Inside a function you can declare and assign in one go, letting the compiler infer the type.",
            "Внутри функции можно объявить и присвоить сразу, позволив компилятору вывести тип.",
            "함수 안에서는 선언과 대입을 한 번에 하고 컴파일러가 타입을 추론하게 할 수 있어요.",
        ),
        hint: super::tr(
            "Two characters: a colon and an equals sign.",
            "Два символа: двоеточие и знак равенства.",
            "두 글자, 콜론과 등호예요.",
        ),
    },
    Quest {
        id: "go-07-const", chapter_id: "basics", number: 7, xp_reward: 25,
        answers: &[&["const"]], placeholders: &[Some("const")],
        code: &[
            r#"{slot} Name = "Ferris""#,
            r#"fmt.Println(Name)"#,
        ],
        title: super::tr("A Value That Never Changes", "Значение, которое не меняется", "절대 바뀌지 않는 값"),
        concept: super::tr("Constants", "Константы", "상수"),
        lore: super::tr(
            "Constants are compile-time values. They can be typed or untyped, and untyped ones adapt to the context.",
            "Константы — значения времени компиляции. Они бывают типизированными и нетипизированными, а нетипизированные подстраиваются под контекст.",
            "상수는 컴파일 시점의 값입니다. 타입이 있거나 없을 수 있고, 없는 쪽은 문맥에 맞춰집니다.",
        ),
        hint: super::tr(
            "Five letters: the sibling of var.",
            "Пять букв: брат var.",
            "다섯 글자, var의 형제예요.",
        ),
    },
    Quest {
        id: "go-08-int", chapter_id: "basics", number: 8, xp_reward: 25,
        answers: &[&["int"]], placeholders: &[Some("int")],
        code: &[
            r#"// len() returns this type — no other integer fits the slot"#,
            r#"var size {slot} = len("crab")"#,
            r#"fmt.Println(size + 1)"#,
        ],
        title: super::tr("The Default Integer", "Целое по умолчанию", "기본 정수"),
        concept: super::tr("Integer types", "Целочисленные типы", "정수 타입"),
        lore: super::tr(
            "Go has sized integers, but one of them is the natural choice for counting and indexing.",
            "В Go есть целые разных размеров, но один из них — естественный выбор для счёта и индексации.",
            "Go에는 크기가 다른 정수가 있지만, 세기와 인덱싱에는 하나가 자연스러운 선택이에요.",
        ),
        hint: super::tr(
            "Three letters: the platform-sized signed integer.",
            "Три буквы: знаковое целое размером с платформу.",
            "세 글자, 플랫폼 크기의 부호 있는 정수예요.",
        ),
    },
    Quest {
        id: "go-09-string", chapter_id: "basics", number: 9, xp_reward: 25,
        answers: &[&["string"]], placeholders: &[Some("string")],
        code: &[
            r#"var name {slot} = "Ferris""#,
            r#"fmt.Println(len(name))"#,
        ],
        title: super::tr("Text, Immutably", "Текст, неизменяемо", "불변의 텍스트"),
        concept: super::tr("Strings", "Строки", "문자열"),
        lore: super::tr(
            "A Go string is an immutable sequence of bytes, usually UTF-8. `len` counts bytes, not characters.",
            "Строка Go — неизменяемая последовательность байтов, обычно UTF-8. `len` считает байты, а не символы.",
            "Go 문자열은 보통 UTF-8인 불변 바이트 시퀀스입니다. `len`은 문자 수가 아니라 바이트를 셉니다.",
        ),
        hint: super::tr(
            "Six letters: the type for text.",
            "Шесть букв: тип для текста.",
            "여섯 글자, 텍스트 타입이에요.",
        ),
    },
    Quest {
        id: "go-10-bool", chapter_id: "basics", number: 10, xp_reward: 25,
        answers: &[&["bool"]], placeholders: &[Some("bool")],
        code: &[
            r#"var ready {slot} = true"#,
            r#"fmt.Println(ready)"#,
        ],
        title: super::tr("True or False, Nothing Else", "Истина или ложь, ничего больше", "참 또는 거짓, 그뿐"),
        concept: super::tr("Booleans", "Булевы значения", "불리언"),
        lore: super::tr(
            "Go does not coerce numbers or strings into booleans. A condition must be a real boolean.",
            "Go не приводит числа или строки к булевым значениям. Условие должно быть настоящим булевым.",
            "Go는 숫자나 문자열을 불리언으로 강제 변환하지 않습니다. 조건은 진짜 불리언이어야 해요.",
        ),
        hint: super::tr(
            "Four letters: the boolean type.",
            "Четыре буквы: булев тип.",
            "네 글자, 불리언 타입이에요.",
        ),
    },
    Quest {
        id: "go-11-nil", chapter_id: "basics", number: 11, xp_reward: 25,
        answers: &[&["nil"]], placeholders: &[Some("nil")],
        code: &[
            r#"var note *string"#,
            r#"fmt.Println(note == {slot}) // true"#,
        ],
        title: super::tr("The Zero Pointer", "Нулевой указатель", "제로 포인터"),
        concept: super::tr("nil and zero values", "nil и нулевые значения", "nil과 제로 값"),
        lore: super::tr(
            "Every variable in Go starts at its zero value. For pointers, slices, maps and interfaces that value has a name.",
            "Каждая переменная в Go начинается с нулевого значения. У указателей, срезов, словарей и интерфейсов это значение имеет имя.",
            "Go의 모든 변수는 제로 값에서 시작합니다. 포인터, 슬라이스, 맵, 인터페이스의 제로 값에는 이름이 있어요.",
        ),
        hint: super::tr(
            "Three letters: the absent value.",
            "Три буквы: отсутствующее значение.",
            "세 글자, 값이 없음을 뜻해요.",
        ),
    },
    Quest {
        id: "go-12-sprintf", chapter_id: "basics", number: 12, xp_reward: 25,
        answers: &[&["Sprintf"]], placeholders: &[Some("Sprintf")],
        code: &[
            r#"name := "Ferris""#,
            r#"msg := fmt.{slot}("Hi, %s", name)"#,
            r#"fmt.Println(msg)"#,
        ],
        title: super::tr("Building a String", "Собрать строку", "문자열 만들기"),
        concept: super::tr("Formatted strings", "Форматированные строки", "서식 문자열"),
        lore: super::tr(
            "Println writes; this sibling returns the formatted text instead, so you can store it or send it.",
            "Println пишет; этот родственник возвращает отформатированный текст, чтобы его можно было сохранить или отправить.",
            "Println은 출력하고, 이 형제는 서식이 적용된 텍스트를 반환합니다. 저장하거나 보낼 수 있죠.",
        ),
        hint: super::tr(
            "Seven letters: S + printf.",
            "Семь букв: S + printf.",
            "일곱 글자, S + printf예요.",
        ),
    },

    // =====================================================================
    // Chapter 2 — Rivers of Control Flow (13..=24)
    // =====================================================================
    Quest {
        id: "go-13-if", chapter_id: "flow", number: 13, xp_reward: 25,
        answers: &[&["if"]], placeholders: &[Some("if")],
        code: &[
            r#"energy := 80"#,
            r#"{slot} energy > 50 {"#,
            r#"    fmt.Println("Strong")"#,
            r#"}"#,
        ],
        title: super::tr("The First Fork", "Первая развилка", "첫 갈림길"),
        concept: super::tr("Conditionals without parentheses", "Условия без скобок", "괄호 없는 조건문"),
        lore: super::tr(
            "No parentheses around the condition — the braces are mandatory instead. This is the whole style of Go.",
            "Никаких скобок вокруг условия — зато фигурные скобки обязательны. В этом весь стиль Go.",
            "조건에 괄호가 없고 대신 중괄호가 필수입니다. Go 스타일의 전부예요.",
        ),
        hint: super::tr(
            "Two letters, then the condition.",
            "Две буквы, затем условие.",
            "두 글자 뒤에 조건이 옵니다.",
        ),
    },
    Quest {
        id: "go-14-else", chapter_id: "flow", number: 14, xp_reward: 25,
        answers: &[&["else"]], placeholders: &[Some("else")],
        code: &[
            r#"if energy > 50 {"#,
            r#"    fmt.Println("Strong")"#,
            r#"} {slot} {"#,
            r#"    fmt.Println("Tired")"#,
            r#"}"#,
        ],
        title: super::tr("The Other Bank", "Другой берег", "반대편 강기슭"),
        concept: super::tr("The else branch", "Ветка else", "else 분기"),
        lore: super::tr(
            "In Go `else` must sit on the same line as the closing brace. The formatter enforces it, and so does the compiler.",
            "В Go `else` должен стоять на той же строке, что и закрывающая скобка. Это обеспечивает форматтер, и компилятор тоже.",
            "Go에서 `else`는 닫는 중괄호와 같은 줄에 있어야 합니다. 포매터가 강제하고 컴파일러도 마찬가지예요.",
        ),
        hint: super::tr(
            "Four letters after the closing brace.",
            "Четыре буквы после закрывающей скобки.",
            "닫는 중괄호 뒤의 네 글자예요.",
        ),
    },
    Quest {
        id: "go-15-for", chapter_id: "flow", number: 15, xp_reward: 25,
        answers: &[&["for"]], placeholders: &[Some("for")],
        code: &[
            r#"{slot} i := 0; i < 3; i++ {"#,
            r#"    fmt.Println(i)"#,
            r#"}"#,
        ],
        title: super::tr("The Only Loop", "Единственный цикл", "유일한 반복문"),
        concept: super::tr("The three-part for", "for из трёх частей", "세 부분 for"),
        lore: super::tr(
            "Go has one loop keyword. With three parts it is a C-style loop; with a condition it is `while`; alone it is infinite.",
            "У Go одно ключевое слово цикла. С тремя частями это цикл в стиле C; с условием — `while`; само по себе — бесконечный.",
            "Go에는 반복 키워드가 하나입니다. 세 부분이면 C 스타일, 조건만 있으면 `while`, 혼자면 무한 루프예요.",
        ),
        hint: super::tr(
            "Three letters: the loop keyword.",
            "Три буквы: ключевое слово цикла.",
            "세 글자, 반복 키워드예요.",
        ),
    },
    Quest {
        id: "go-16-range", chapter_id: "flow", number: 16, xp_reward: 25,
        answers: &[&["range"]], placeholders: &[Some("range")],
        code: &[
            r#"items := []string{"fire", "ice"}"#,
            r#"for i, v {slot} items {"#,
            r#"    fmt.Println(i, v)"#,
            r#"}"#,
        ],
        title: super::tr("Walking a Collection", "Пройти по коллекции", "컬렉션 순회"),
        concept: super::tr("range over slices and maps", "range по срезам и словарям", "슬라이스와 맵의 range"),
        lore: super::tr(
            "This keyword gives you the index and the value, and works on slices, arrays, maps, strings and channels.",
            "Это слово даёт индекс и значение и работает со срезами, массивами, словарями, строками и каналами.",
            "이 키워드는 인덱스와 값을 주고, 슬라이스·배열·맵·문자열·채널에서 동작합니다.",
        ),
        hint: super::tr(
            "Five letters: the range keyword.",
            "Пять букв: ключевое слово range.",
            "다섯 글자, range 키워드예요.",
        ),
    },
    Quest {
        id: "go-17-switch", chapter_id: "flow", number: 17, xp_reward: 25,
        answers: &[&["switch"]], placeholders: &[Some("switch")],
        code: &[
            r#"command := "go""#,
            r#"{slot} command {"#,
            r#"case "go":"#,
            r#"    fmt.Println("Walking")"#,
            r#"default:"#,
            r#"    fmt.Println("Waiting")"#,
            r#"}"#,
        ],
        title: super::tr("Many Doors, One Key", "Много дверей, один ключ", "여러 문, 하나의 열쇠"),
        concept: super::tr("switch", "switch", "switch"),
        lore: super::tr(
            "Go's switch does not fall through by default, which removes the most common C bug.",
            "Switch в Go не проваливается по умолчанию, что убирает самый частый баг C.",
            "Go의 switch는 기본적으로 폴스루하지 않아서 C의 가장 흔한 버그가 사라집니다.",
        ),
        hint: super::tr(
            "Six letters: the branching keyword.",
            "Шесть букв: ключевое слово ветвления.",
            "여섯 글자, 분기 키워드예요.",
        ),
    },
    Quest {
        id: "go-18-case", chapter_id: "flow", number: 18, xp_reward: 25,
        answers: &[&["case"]], placeholders: &[Some("case")],
        code: &[
            r#"switch command {"#,
            r#"{slot} "go":"#,
            r#"    fmt.Println("Walking")"#,
            r#"default:"#,
            r#"    fmt.Println("Waiting")"#,
            r#"}"#,
        ],
        title: super::tr("Naming a Door", "Назвать дверь", "문에 이름 붙이기"),
        concept: super::tr("case clauses", "Ветки case", "case 절"),
        lore: super::tr(
            "Each branch of a switch starts with this keyword and a value. Multiple values may share one branch.",
            "Каждая ветка switch начинается с этого слова и значения. Несколько значений могут делить одну ветку.",
            "switch의 각 분기는 이 키워드와 값으로 시작합니다. 여러 값을 한 분기에 둘 수도 있어요.",
        ),
        hint: super::tr(
            "Four letters: a branch label.",
            "Четыре буквы: метка ветки.",
            "네 글자, 분기 레이블이에요.",
        ),
    },
    Quest {
        id: "go-19-default", chapter_id: "flow", number: 19, xp_reward: 25,
        answers: &[&["default"]], placeholders: &[Some("default")],
        code: &[
            r#"switch command {"#,
            r#"case "go":"#,
            r#"    fmt.Println("Walking")"#,
            r#"{slot}:"#,
            r#"    fmt.Println("Waiting")"#,
            r#"}"#,
        ],
        title: super::tr("When Nothing Matches", "Когда ничего не совпало", "아무것도 맞지 않을 때"),
        concept: super::tr("The default branch", "Ветка по умолчанию", "기본 분기"),
        lore: super::tr(
            "This branch catches every value that no case matched. It is optional but almost always a good idea.",
            "Эта ветка ловит каждое значение, которое не совпало ни с одним case. Она необязательна, но почти всегда хороша.",
            "이 분기는 어떤 case와도 맞지 않은 값을 받습니다. 선택 사항이지만 거의 항상 좋은 생각이에요.",
        ),
        hint: super::tr(
            "Seven letters: what happens otherwise.",
            "Семь букв: то, что происходит иначе.",
            "일곱 글자, 그 밖의 경우를 뜻해요.",
        ),
    },
    Quest {
        id: "go-20-break", chapter_id: "flow", number: 20, xp_reward: 25,
        answers: &[&["break"]], placeholders: &[Some("break")],
        code: &[
            r#"for i := 0; i < 10; i++ {"#,
            r#"    if i == 3 {"#,
            r#"        {slot}"#,
            r#"    }"#,
            r#"    fmt.Println(i)"#,
            r#"}"#,
        ],
        title: super::tr("Leaving the Loop", "Покинуть цикл", "반복문 떠나기"),
        concept: super::tr("break", "break", "break"),
        lore: super::tr(
            "It exits the nearest `for` or `switch` immediately. Inside a `select` it exits the select instead.",
            "Он немедленно покидает ближайший `for` или `switch`. Внутри `select` покидает select.",
            "가장 가까운 `for`나 `switch`를 즉시 떠납니다. `select` 안에서는 select를 떠나요.",
        ),
        hint: super::tr(
            "Five letters: to shatter the loop.",
            "Пять букв: разбить цикл.",
            "다섯 글자, 반복문을 깨는 명령이에요.",
        ),
    },
    Quest {
        id: "go-21-continue", chapter_id: "flow", number: 21, xp_reward: 25,
        answers: &[&["continue"]], placeholders: &[Some("continue")],
        code: &[
            r#"for i := 0; i < 5; i++ {"#,
            r#"    if i%2 == 0 {"#,
            r#"        {slot}"#,
            r#"    }"#,
            r#"    fmt.Println(i)"#,
            r#"}"#,
        ],
        title: super::tr("Skipping a Stone", "Пропустить камень", "돌 하나 건너뛰기"),
        concept: super::tr("continue", "continue", "continue"),
        lore: super::tr(
            "Do not break the loop — skip the rest of this iteration and go to the next one.",
            "Не ломай цикл — пропусти остаток этой итерации и перейди к следующей.",
            "반복문을 깨지 말고 이번 반복의 나머지를 건너뛰고 다음으로 가세요.",
        ),
        hint: super::tr(
            "Eight letters: to carry on with the next one.",
            "Восемь букв: перейти к следующей.",
            "여덟 글자, 다음으로 넘어가기예요.",
        ),
    },
    Quest {
        id: "go-22-fallthrough", chapter_id: "flow", number: 22, xp_reward: 25,
        answers: &[&["fallthrough"]], placeholders: &[Some("fallthrough")],
        code: &[
            r#"switch level {"#,
            r#"case 1:"#,
            r#"    fmt.Println("novice")"#,
            r#"    {slot}"#,
            r#"case 2:"#,
            r#"    fmt.Println("adept")"#,
            r#"}"#,
        ],
        title: super::tr("The Deliberate Fall", "Намеренное падение", "의도된 폴스루"),
        concept: super::tr("Explicit fallthrough", "Явный провал", "명시적 폴스루"),
        lore: super::tr(
            "Go removed the implicit fall-through and kept it as an explicit keyword — you must ask for it.",
            "Go убрал неявный провал и оставил его явным ключевым словом — о нём надо попросить.",
            "Go는 암묵적 폴스루를 없애고 명시적 키워드로 남겼습니다. 요청해야만 동작해요.",
        ),
        hint: super::tr(
            "Eleven letters: fall + through.",
            "Одиннадцать букв: fall + through.",
            "열한 글자, fall + through예요.",
        ),
    },
    Quest {
        id: "go-23-defer", chapter_id: "flow", number: 23, xp_reward: 25,
        answers: &[&["defer"]], placeholders: &[Some("defer")],
        code: &[
            r#"func main() {"#,
            r#"    {slot} fmt.Println("cleanup")"#,
            r#"    fmt.Println("working")"#,
            r#"}"#,
        ],
        title: super::tr("Later, for Sure", "Позже, но точно", "나중에, 반드시"),
        concept: super::tr("deferred calls", "Отложенные вызовы", "지연 호출"),
        lore: super::tr(
            "The call is pushed onto a stack and runs when the surrounding function returns — even if it panics.",
            "Вызов кладётся в стек и выполняется при возврате окружающей функции — даже если она паникует.",
            "호출은 스택에 쌓이고 주변 함수가 반환될 때 실행됩니다. 패닉이 나도요.",
        ),
        hint: super::tr(
            "Five letters: to postpone until return.",
            "Пять букв: отложить до возврата.",
            "다섯 글자, 반환까지 미루는 키워드예요.",
        ),
    },
    Quest {
        id: "go-24-errnil", chapter_id: "flow", number: 24, xp_reward: 25,
        answers: &[&["nil"]], placeholders: &[Some("nil")],
        code: &[
            r#"data, err := os.ReadFile("notes.txt")"#,
            r#"if err != {slot} {"#,
            r#"    fmt.Println("failed:", err)"#,
            r#"    return"#,
            r#"}"#,
            r#"fmt.Println(string(data))"#,
        ],
        title: super::tr("The Most Common Line in Go", "Самая частая строка в Go", "Go에서 가장 흔한 줄"),
        concept: super::tr("The error-check idiom", "Идиома проверки ошибок", "오류 검사 관용구"),
        lore: super::tr(
            "Every second line of real Go looks like this. No error means the value equals the absent one.",
            "Каждая вторая строка настоящего Go выглядит так. Нет ошибки — значит, значение равно отсутствующему.",
            "실제 Go 코드의 두 줄 중 하나가 이렇게 생겼습니다. 오류가 없다는 것은 값이 '없음'과 같다는 뜻이에요.",
        ),
        hint: super::tr(
            "Three letters: no error.",
            "Три буквы: ошибки нет.",
            "세 글자, 오류 없음이에요.",
        ),
    },

    // =====================================================================
    // Chapter 3 — The Slice Satchel (25..=36)
    // =====================================================================
    Quest {
        id: "go-25-make", chapter_id: "collections", number: 25, xp_reward: 25,
        answers: &[&["make"]], placeholders: &[Some("make")],
        code: &[
            r#"nums := {slot}([]int, 0, 3)"#,
            r#"fmt.Println(len(nums), cap(nums)) // 0 3"#,
        ],
        title: super::tr("Reserving Room", "Зарезервировать место", "자리 확보하기"),
        concept: super::tr("make for slices", "make для срезов", "슬라이스용 make"),
        lore: super::tr(
            "This builtin creates a slice with a length and a capacity — the cheapest way to avoid repeated reallocation.",
            "Этот встроенный вызов создаёт срез с длиной и ёмкостью — самый дешёвый способ избежать повторных перевыделений.",
            "이 내장 함수는 길이와 용량을 가진 슬라이스를 만듭니다. 반복 재할당을 피하는 가장 싼 방법이에요.",
        ),
        hint: super::tr(
            "Four letters: to build a slice, map or channel.",
            "Четыре буквы: создать срез, словарь или канал.",
            "네 글자, 슬라이스·맵·채널을 만드는 함수예요.",
        ),
    },
    Quest {
        id: "go-26-append", chapter_id: "collections", number: 26, xp_reward: 25,
        answers: &[&["append"]], placeholders: &[Some("append")],
        code: &[
            r#"nums := []int{1, 2}"#,
            r#"nums = {slot}(nums, 3)"#,
            r#"fmt.Println(nums) // [1 2 3]"#,
        ],
        title: super::tr("Growing the Slice", "Растим срез", "슬라이스 늘리기"),
        concept: super::tr("append", "append", "append"),
        lore: super::tr(
            "It returns a new slice header, which is why you must assign the result back. When capacity runs out it allocates a bigger array.",
            "Он возвращает новый заголовок среза, поэтому результат нужно присвоить обратно. Когда ёмкость кончается, он выделяет массив побольше.",
            "새 슬라이스 헤더를 반환하므로 결과를 다시 대입해야 합니다. 용량이 부족하면 더 큰 배열을 할당해요.",
        ),
        hint: super::tr(
            "Six letters: to add at the end.",
            "Шесть букв: добавить в конец.",
            "여섯 글자, 끝에 더하는 함수예요.",
        ),
    },
    Quest {
        id: "go-27-len", chapter_id: "collections", number: 27, xp_reward: 25,
        answers: &[&["len"]], placeholders: &[Some("len")],
        code: &[
            r#"nums := []int{1, 2, 3}"#,
            r#"fmt.Println({slot}(nums)) // 3"#,
        ],
        title: super::tr("How Long Is It?", "Какой длины?", "얼마나 길까?"),
        concept: super::tr("len", "len", "len"),
        lore: super::tr(
            "This builtin works on strings, slices, arrays, maps and channels. For strings it counts bytes.",
            "Этот встроенный вызов работает со строками, срезами, массивами, словарями и каналами. Для строк считает байты.",
            "이 내장 함수는 문자열, 슬라이스, 배열, 맵, 채널에 동작합니다. 문자열에서는 바이트를 셉니다.",
        ),
        hint: super::tr(
            "Three letters: the length builtin.",
            "Три буквы: встроенная длина.",
            "세 글자, 길이 내장 함수예요.",
        ),
    },
    Quest {
        id: "go-28-cap", chapter_id: "collections", number: 28, xp_reward: 25,
        answers: &[&["cap"]], placeholders: &[Some("cap")],
        code: &[
            r#"nums := make([]int, 2, 5)"#,
            r#"fmt.Println({slot}(nums)) // 5"#,
        ],
        title: super::tr("How Much Room Is Left?", "Сколько места осталось?", "얼마나 남았나?"),
        concept: super::tr("cap", "cap", "cap"),
        lore: super::tr(
            "Length is what you can read; capacity is how far you can grow before a reallocation happens.",
            "Длина — то, что можно прочитать; ёмкость — насколько можно вырасти до перевыделения.",
            "길이는 읽을 수 있는 양, 용량은 재할당 전까지 자랄 수 있는 양입니다.",
        ),
        hint: super::tr(
            "Three letters: the capacity builtin.",
            "Три буквы: встроенная ёмкость.",
            "세 글자, 용량 내장 함수예요.",
        ),
    },
    Quest {
        id: "go-29-slice-literal", chapter_id: "collections", number: 29, xp_reward: 25,
        answers: &[&["[]int"]], placeholders: &[Some("[]int")],
        code: &[
            r#"nums := {slot}{1, 2, 3}"#,
            r#"nums = append(nums, 4)  // append needs a slice"#,
            r#"fmt.Println(nums)"#,
        ],
        title: super::tr("A Slice in One Line", "Срез в одну строку", "한 줄의 슬라이스"),
        concept: super::tr("Composite literals", "Составные литералы", "복합 리터럴"),
        lore: super::tr(
            "The type goes before the braces. A slice type is written with empty brackets and the element type.",
            "Тип ставится перед скобками. Тип среза пишется пустыми квадратными скобками и типом элемента.",
            "타입이 중괄호 앞에 옵니다. 슬라이스 타입은 빈 대괄호와 원소 타입으로 씁니다.",
        ),
        hint: super::tr(
            "Five characters: empty brackets plus the element type.",
            "Пять символов: пустые скобки плюс тип элемента.",
            "다섯 글자, 빈 대괄호와 원소 타입이에요.",
        ),
    },
    Quest {
        id: "go-30-map", chapter_id: "collections", number: 30, xp_reward: 25,
        answers: &[&["map"]], placeholders: &[Some("map")],
        code: &[
            r#"bag := {slot}[string]int{"coins": 10}"#,
            r#"fmt.Println(bag["coins"]) // 10"#,
        ],
        title: super::tr("The Labelled Shelf", "Полка с ярлыками", "이름표가 붙은 선반"),
        concept: super::tr("Maps", "Словари", "맵"),
        lore: super::tr(
            "A map type is written as `map[KeyType]ValueType`. Maps are reference types and must be created before use.",
            "Тип словаря пишется как `map[KeyType]ValueType`. Словари — ссылочные типы, их нужно создать до использования.",
            "맵 타입은 `map[KeyType]ValueType`로 씁니다. 맵은 참조 타입이라 사용 전에 만들어야 해요.",
        ),
        hint: super::tr(
            "Three letters: the keyword of a dictionary type.",
            "Три буквы: ключевое слово типа-словаря.",
            "세 글자, 사전 타입의 키워드예요.",
        ),
    },
    Quest {
        id: "go-31-delete", chapter_id: "collections", number: 31, xp_reward: 25,
        answers: &[&["delete"]], placeholders: &[Some("delete")],
        code: &[
            r#"bag := map[string]int{"coins": 10}"#,
            r#"{slot}(bag, "coins")"#,
            r#"fmt.Println(len(bag)) // 0"#,
        ],
        title: super::tr("Removing a Label", "Убрать ярлык", "이름표 떼기"),
        concept: super::tr("delete", "delete", "delete"),
        lore: super::tr(
            "This builtin removes a key. Deleting a missing key is a no-op, not an error.",
            "Этот встроенный вызов удаляет ключ. Удаление отсутствующего ключа — не ошибка, а пустая операция.",
            "이 내장 함수는 키를 지웁니다. 없는 키를 지우는 것은 오류가 아니라 아무 일도 아닙니다.",
        ),
        hint: super::tr(
            "Six letters: to remove a key.",
            "Шесть букв: удалить ключ.",
            "여섯 글자, 키를 지우는 함수예요.",
        ),
    },
    Quest {
        id: "go-32-copy", chapter_id: "collections", number: 32, xp_reward: 25,
        answers: &[&["copy"]], placeholders: &[Some("copy")],
        code: &[
            r#"dst := make([]int, 2)"#,
            r#"src := []int{1, 2, 3}"#,
            r#"n := {slot}(dst, src)"#,
            r#"fmt.Println(n, dst) // 2 [1 2]"#,
        ],
        title: super::tr("Copying on Purpose", "Копировать намеренно", "의도적으로 복사하기"),
        concept: super::tr("copy", "copy", "copy"),
        lore: super::tr(
            "Slicing does not copy; it shares the backing array. This builtin copies min(len(dst), len(src)) elements.",
            "Срез не копирует, а делит базовый массив. Этот встроенный вызов копирует min(len(dst), len(src)) элементов.",
            "슬라이싱은 복사가 아니라 기반 배열을 공유합니다. 이 내장 함수는 min(len(dst), len(src))개를 복사해요.",
        ),
        hint: super::tr(
            "Four letters: to duplicate elements.",
            "Четыре буквы: дублировать элементы.",
            "네 글자, 원소를 복사하는 함수예요.",
        ),
    },
    Quest {
        id: "go-33-sort", chapter_id: "collections", number: 33, xp_reward: 25,
        answers: &[&["sort"]], placeholders: &[Some("sort")],
        code: &[
            r#"nums := []int{3, 1, 2}"#,
            r#"{slot}.Ints(nums)"#,
            r#"fmt.Println(nums) // [1 2 3]"#,
        ],
        title: super::tr("Putting Things in Order", "Навести порядок", "순서대로 정리하기"),
        concept: super::tr("Sorting", "Сортировка", "정렬"),
        lore: super::tr(
            "The standard library sorts in place. For custom types you pass a `less` function instead.",
            "Стандартная библиотека сортирует на месте. Для своих типов передают функцию `less`.",
            "표준 라이브러리는 제자리에서 정렬합니다. 사용자 타입에는 `less` 함수를 넘겨요.",
        ),
        hint: super::tr(
            "Four letters: the sorting package.",
            "Четыре буквы: пакет сортировки.",
            "네 글자, 정렬 패키지예요.",
        ),
    },
    Quest {
        id: "go-34-join", chapter_id: "collections", number: 34, xp_reward: 25,
        answers: &[&["Join"]], placeholders: &[Some("Join")],
        code: &[
            r#"parts := []string{"fire", "ice"}"#,
            r#"fmt.Println(strings.{slot}(parts, ", "))"#,
        ],
        title: super::tr("Weaving the Strands", "Сплести нити", "실 가닥 엮기"),
        concept: super::tr("strings.Join", "strings.Join", "strings.Join"),
        lore: super::tr(
            "The `strings` package is the toolbox for text. This function glues a slice with a separator.",
            "Пакет `strings` — ящик инструментов для текста. Эта функция склеивает срез разделителем.",
            "`strings` 패키지는 텍스트 도구 상자입니다. 이 함수는 구분자로 슬라이스를 붙여요.",
        ),
        hint: super::tr(
            "Four letters: to put together.",
            "Четыре буквы: соединить.",
            "네 글자, 이어 붙인다는 뜻이에요.",
        ),
    },
    Quest {
        id: "go-35-atoi", chapter_id: "collections", number: 35, xp_reward: 25,
        answers: &[&["Atoi"]], placeholders: &[Some("Atoi")],
        code: &[
            r#"n, err := strconv.{slot}("42")"#,
            r#"if err != nil {"#,
            r#"    fmt.Println("not a number")"#,
            r#"}"#,
            r#"fmt.Println(n + 1) // 43"#,
        ],
        title: super::tr("Text into a Number", "Текст в число", "텍스트를 숫자로"),
        concept: super::tr("strconv.Atoi", "strconv.Atoi", "strconv.Atoi"),
        lore: super::tr(
            "ASCII to integer: four letters, two results. The second result is the error you must check.",
            "ASCII to integer: четыре буквы, два результата. Второй результат — ошибка, которую нужно проверить.",
            "ASCII to integer. 네 글자, 두 개의 결과. 두 번째는 반드시 확인해야 할 오류예요.",
        ),
        hint: super::tr(
            "Four letters: ASCII to integer.",
            "Четыре буквы: ASCII to integer.",
            "네 글자, ASCII to integer예요.",
        ),
    },
    Quest {
        id: "go-36-comma-ok", chapter_id: "collections", number: 36, xp_reward: 25,
        answers: &[&["ok"]], placeholders: &[Some("ok")],
        code: &[
            r#"bag := map[string]int{"coins": 10}"#,
            r#"v, {slot} := bag["gems"]"#,
            r#"fmt.Println(v, ok) // 0 false"#,
        ],
        title: super::tr("Did the Key Exist?", "Ключ существовал?", "키가 있었나요?"),
        concept: super::tr("The comma-ok idiom", "Идиома comma-ok", "comma-ok 관용구"),
        lore: super::tr(
            "Reading a missing key returns the zero value. The second result tells you whether it was really there.",
            "Чтение отсутствующего ключа возвращает нулевое значение. Второй результат говорит, был ли он там на самом деле.",
            "없는 키를 읽으면 제로 값이 나옵니다. 두 번째 결과가 실제로 있었는지 알려줘요.",
        ),
        hint: super::tr(
            "Two letters: the conventional name of the boolean.",
            "Две буквы: общепринятое имя булева значения.",
            "두 글자, 불리언의 관례적인 이름이에요.",
        ),
    },

    // =====================================================================
    // Chapter 4 — Workshop of Functions (37..=48)
    // =====================================================================
    Quest {
        id: "go-37-func", chapter_id: "functions", number: 37, xp_reward: 25,
        answers: &[&["func"]], placeholders: &[Some("func")],
        code: &[
            r#"{slot} greet(name string) string {"#,
            r#"    return "Hello, " + name"#,
            r#"}"#,
        ],
        title: super::tr("Naming a Spell", "Имя для заклинания", "주문에 이름 붙이기"),
        concept: super::tr("Function declarations", "Объявления функций", "함수 선언"),
        lore: super::tr(
            "Parameter types come after names, and the return type after the parentheses. It reads left to right like a sentence.",
            "Типы параметров идут после имён, а тип возврата — после скобок. Читается слева направо как предложение.",
            "매개변수 타입은 이름 뒤에, 반환 타입은 괄호 뒤에 옵니다. 문장처럼 왼쪽에서 오른쪽으로 읽혀요.",
        ),
        hint: super::tr(
            "Four letters: the function keyword.",
            "Четыре буквы: ключевое слово функции.",
            "네 글자, 함수 키워드예요.",
        ),
    },
    Quest {
        id: "go-38-return", chapter_id: "functions", number: 38, xp_reward: 25,
        answers: &[&["return"]], placeholders: &[Some("return")],
        code: &[
            r#"func double(n int) int {"#,
            r#"    {slot} n * 2"#,
            r#"}"#,
        ],
        title: super::tr("Handing Back the Result", "Вернуть результат", "결과 돌려주기"),
        concept: super::tr("Return values", "Возвращаемые значения", "반환값"),
        lore: super::tr(
            "The keyword ends the function immediately. Go has no implicit return of the last expression.",
            "Ключевое слово немедленно завершает функцию. В Go нет неявного возврата последнего выражения.",
            "이 키워드는 함수를 즉시 끝냅니다. Go에는 마지막 식의 암묵적 반환이 없어요.",
        ),
        hint: super::tr(
            "Six letters: to give a value back.",
            "Шесть букв: отдать значение обратно.",
            "여섯 글자, 값을 돌려주는 명령이에요.",
        ),
    },
    Quest {
        id: "go-39-error", chapter_id: "functions", number: 39, xp_reward: 25,
        answers: &[&["error"]], placeholders: &[Some("error")],
        code: &[
            r#"func div(a, b int) (int, {slot}) {"#,
            r#"    if b == 0 {"#,
            r#"        return 0, errors.New("division by zero")"#,
            r#"    }"#,
            r#"    return a / b, nil"#,
            r#"}"#,
            r#""#,
            r#"q, err := div(10, 2)"#,
            r#"if err != nil {"#,
            r#"    fmt.Println(err.Error())  // Error() is the pin"#,
            r#"}"#,
            r#"fmt.Println(q)"#,
        ],
        title: super::tr("Two Results at Once", "Два результата сразу", "한 번에 두 결과"),
        concept: super::tr("Multiple return values", "Несколько возвращаемых значений", "다중 반환값"),
        lore: super::tr(
            "Go functions return a value and an error side by side. The error type is a built-in interface with one method.",
            "Функции Go возвращают значение и ошибку рядом. Тип error — встроенный интерфейс с одним методом.",
            "Go 함수는 값과 오류를 나란히 반환합니다. error 타입은 메서드 하나를 가진 내장 인터페이스예요.",
        ),
        hint: super::tr(
            "Five letters: the built-in error type.",
            "Пять букв: встроенный тип ошибки.",
            "다섯 글자, 내장 오류 타입이에요.",
        ),
    },
    Quest {
        id: "go-40-named", chapter_id: "functions", number: 40, xp_reward: 25,
        answers: &[&["int"]], placeholders: &[Some("int")],
        code: &[
            r#"func sum(a, b int) (total {slot}) {"#,
            r#"    total = a + b"#,
            r#"    return"#,
            r#"}"#,
        ],
        title: super::tr("Naming the Result", "Назвать результат", "결과에 이름 주기"),
        concept: super::tr("Named return values", "Именованные возвраты", "이름 있는 반환값"),
        lore: super::tr(
            "A named result is a variable initialised to its zero value; a bare `return` sends it back. The type still has to be written.",
            "Именованный результат — переменная, инициализированная нулевым значением; голый `return` возвращает её. Тип всё равно нужно написать.",
            "이름 있는 결과는 제로 값으로 초기화된 변수이고, 맨 `return`이 그것을 돌려줍니다. 타입은 여전히 써야 해요.",
        ),
        hint: super::tr(
            "Three letters: the integer type.",
            "Три буквы: целочисленный тип.",
            "세 글자, 정수 타입이에요.",
        ),
    },
    Quest {
        id: "go-41-variadic", chapter_id: "functions", number: 41, xp_reward: 25,
        answers: &[&["..."]], placeholders: &[Some("...")],
        code: &[
            r#"func total(nums {slot}int) int {"#,
            r#"    sum := 0"#,
            r#"    for _, n := range nums {"#,
            r#"        sum += n"#,
            r#"    }"#,
            r#"    return sum"#,
            r#"}"#,
        ],
        title: super::tr("Any Number of Arguments", "Сколько угодно аргументов", "몇 개든 받는 인자"),
        concept: super::tr("Variadic parameters", "Вариадические параметры", "가변 인자"),
        lore: super::tr(
            "Three dots before the type make the parameter a slice that collects every remaining argument.",
            "Три точки перед типом делают параметр срезом, собирающим все оставшиеся аргументы.",
            "타입 앞의 점 세 개가 매개변수를 슬라이스로 만들어 남은 인자를 모두 모읍니다.",
        ),
        hint: super::tr(
            "Three characters: three dots.",
            "Три символа: три точки.",
            "세 글자, 점 세 개예요.",
        ),
    },
    Quest {
        id: "go-42-closure", chapter_id: "functions", number: 42, xp_reward: 25,
        answers: &[&["++", "+= 1"]], placeholders: &[Some("++")],
        code: &[
            r#"func counter() func() int {"#,
            r#"    count := 0"#,
            r#"    return func() int {"#,
            r#"        count{slot}"#,
            r#"        return count"#,
            r#"    }"#,
            r#"}"#,
        ],
        title: super::tr("A Function That Remembers", "Функция, которая помнит", "기억하는 함수"),
        concept: super::tr("Closures", "Замыкания", "클로저"),
        lore: super::tr(
            "The inner function captures `count` by reference, so the variable outlives the outer call.",
            "Внутренняя функция захватывает `count` по ссылке, поэтому переменная переживает внешний вызов.",
            "안쪽 함수가 `count`를 참조로 캡처하므로 변수가 바깥 호출보다 오래 살아요.",
        ),
        hint: super::tr(
            "Two characters: increment.",
            "Два символа: инкремент.",
            "두 글자, 증가 연산자예요.",
        ),
    },
    Quest {
        id: "go-43-recursion", chapter_id: "functions", number: 43, xp_reward: 25,
        answers: &[&["-"]], placeholders: &[Some("-")],
        code: &[
            r#"func fact(n int) int {"#,
            r#"    if n <= 1 {"#,
            r#"        return 1"#,
            r#"    }"#,
            r#"    return n * fact(n{slot}1)"#,
            r#"}"#,
        ],
        title: super::tr("The Mirror in the Mirror", "Зеркало в зеркале", "거울 속의 거울"),
        concept: super::tr("Recursion", "Рекурсия", "재귀"),
        lore: super::tr(
            "Each call must move toward the base case. Go has no tail-call optimisation, so deep recursion is a real cost.",
            "Каждый вызов должен двигаться к базовому случаю. В Go нет оптимизации хвостовых вызовов, поэтому глубокая рекурсия — реальная цена.",
            "각 호출은 기저 조건으로 향해야 합니다. Go에는 꼬리 호출 최적화가 없어 깊은 재귀는 실제 비용이에요.",
        ),
        hint: super::tr(
            "One character: subtraction.",
            "Один символ: вычитание.",
            "한 글자, 빼기예요.",
        ),
    },
    Quest {
        id: "go-44-functype", chapter_id: "functions", number: 44, xp_reward: 25,
        answers: &[&["func"]], placeholders: &[Some("func")],
        code: &[
            r#"var op {slot}(int, int) int = add"#,
            r#"fmt.Println(op(2, 3)) // 5"#,
        ],
        title: super::tr("A Function in a Variable", "Функция в переменной", "변수 안의 함수"),
        concept: super::tr("Function types", "Типы функций", "함수 타입"),
        lore: super::tr(
            "Function types are written with the keyword, the parameter types and the result type — and values of that type are callable.",
            "Типы функций пишутся ключевым словом, типами параметров и типом результата — и значения такого типа можно вызывать.",
            "함수 타입은 키워드, 매개변수 타입, 결과 타입으로 쓰고, 그 타입의 값은 호출할 수 있어요.",
        ),
        hint: super::tr(
            "Four letters: the keyword that starts a function type.",
            "Четыре буквы: ключевое слово, с которого начинается тип функции.",
            "네 글자, 함수 타입을 시작하는 키워드예요.",
        ),
    },
    Quest {
        id: "go-45-defer", chapter_id: "functions", number: 45, xp_reward: 25,
        answers: &[&["defer"]], placeholders: &[Some("defer")],
        code: &[
            r#"func read(path string) error {"#,
            r#"    f, err := os.Open(path)"#,
            r#"    if err != nil {"#,
            r#"        return err"#,
            r#"    }"#,
            r#"    {slot} f.Close()"#,
            r#"    return nil"#,
            r#"}"#,
        ],
        title: super::tr("Closing the Door", "Закрыть дверь", "문 닫기"),
        concept: super::tr("defer for cleanup", "defer для очистки", "정리를 위한 defer"),
        lore: super::tr(
            "This is the idiomatic way to guarantee cleanup. Deferred calls run in reverse order when the function returns.",
            "Это идиоматический способ гарантировать очистку. Отложенные вызовы выполняются в обратном порядке при возврате функции.",
            "정리를 보장하는 관용적 방법입니다. 지연된 호출은 함수가 반환될 때 역순으로 실행돼요.",
        ),
        hint: super::tr(
            "Five letters: to postpone the close.",
            "Пять букв: отложить закрытие.",
            "다섯 글자, 닫기를 미루는 키워드예요.",
        ),
    },
    Quest {
        id: "go-46-blank", chapter_id: "functions", number: 46, xp_reward: 25,
        answers: &[&["_"]], placeholders: &[Some("_")],
        code: &[
            r#"{slot}, err := os.ReadFile("notes.txt")"#,
            r#"if err != nil {"#,
            r#"    fmt.Println(err)"#,
            r#"}"#,
        ],
        title: super::tr("I Do Not Need That One", "Мне это не нужно", "그건 필요 없어요"),
        concept: super::tr("The blank identifier", "Пустой идентификатор", "빈 식별자"),
        lore: super::tr(
            "Go refuses to compile unused variables. When you must ignore a result, this single character says so explicitly.",
            "Go отказывается компилировать неиспользуемые переменные. Когда результат нужно проигнорировать, этот символ говорит об этом явно.",
            "Go는 쓰지 않는 변수의 컴파일을 거부합니다. 결과를 무시해야 할 때 이 한 글자가 그것을 명시해요.",
        ),
        hint: super::tr(
            "One character: the underscore.",
            "Один символ: подчёркивание.",
            "한 글자, 밑줄이에요.",
        ),
    },
    Quest {
        id: "go-47-iife", chapter_id: "functions", number: 47, xp_reward: 25,
        answers: &[&["func"]], placeholders: &[Some("func")],
        code: &[
            r#"{slot}() {"#,
            r#"    fmt.Println("runs immediately")"#,
            r#"}()"#,
        ],
        title: super::tr("Run It Right Now", "Запустить прямо сейчас", "지금 바로 실행"),
        concept: super::tr("Anonymous functions", "Анонимные функции", "익명 함수"),
        lore: super::tr(
            "A function literal can be called on the spot by adding parentheses. Useful for small scoped blocks.",
            "Литерал функции можно вызвать на месте, добавив скобки. Полезно для маленьких ограниченных блоков.",
            "함수 리터럴에 괄호를 붙이면 즉시 호출할 수 있어요. 작은 범위 블록에 유용합니다.",
        ),
        hint: super::tr(
            "The keyword that starts an anonymous function.",
            "Ключевое слово, с которого начинается анонимная функция.",
            "익명 함수를 시작하는 키워드예요.",
        ),
    },
    Quest {
        id: "go-48-fmtvalue", chapter_id: "functions", number: 48, xp_reward: 25,
        answers: &[&["fmt"]], placeholders: &[Some("fmt")],
        code: &[
            r#"log := {slot}.Println"#,
            r#"log("a function value")"#,
        ],
        title: super::tr("A Function Without Call", "Функция без вызова", "호출 없는 함수"),
        concept: super::tr("Method values", "Значения методов", "메서드 값"),
        lore: super::tr(
            "Naming a package function without parentheses produces a value you can pass around and call later.",
            "Упоминание функции пакета без скобок даёт значение, которое можно передать и вызвать позже.",
            "패키지 함수를 괄호 없이 쓰면 넘기고 나중에 호출할 수 있는 값이 됩니다.",
        ),
        hint: super::tr(
            "Three letters: the formatting package.",
            "Три буквы: пакет форматирования.",
            "세 글자, 서식 패키지예요.",
        ),
    },

    // =====================================================================
    // Chapter 5 — Temple of Structs (49..=60)
    // =====================================================================
    Quest {
        id: "go-49-type", chapter_id: "structs", number: 49, xp_reward: 25,
        answers: &[&["type"]], placeholders: &[Some("type")],
        code: &[
            r#"{slot} Crab struct {"#,
            r#"    Name string"#,
            r#"}"#,
        ],
        title: super::tr("Naming a New Shape", "Назвать новую форму", "새 모양에 이름 붙이기"),
        concept: super::tr("Type declarations", "Объявления типов", "타입 선언"),
        lore: super::tr(
            "Go has no classes, but it has named types. This keyword introduces a struct, an interface, or an alias.",
            "В Go нет классов, но есть именованные типы. Это ключевое слово вводит структуру, интерфейс или псевдоним.",
            "Go에는 클래스가 없지만 이름 있는 타입이 있습니다. 이 키워드가 구조체, 인터페이스, 별칭을 소개해요.",
        ),
        hint: super::tr(
            "Four letters: the declaration keyword.",
            "Четыре буквы: ключевое слово объявления.",
            "네 글자, 선언 키워드예요.",
        ),
    },
    Quest {
        id: "go-50-struct", chapter_id: "structs", number: 50, xp_reward: 25,
        answers: &[&["struct"]], placeholders: &[Some("struct")],
        code: &[
            r#"type Crab {slot} {"#,
            r#"    Name string"#,
            r#"}"#,
        ],
        title: super::tr("The Blueprint", "Чертёж", "설계도"),
        concept: super::tr("Struct types", "Типы-структуры", "구조체 타입"),
        lore: super::tr(
            "A struct groups fields. It is a value type: assignment copies every field.",
            "Структура группирует поля. Это тип-значение: присваивание копирует каждое поле.",
            "구조체는 필드를 묶습니다. 값 타입이라 대입하면 모든 필드가 복사돼요.",
        ),
        hint: super::tr(
            "Six letters: the keyword for a record type.",
            "Шесть букв: ключевое слово типа-записи.",
            "여섯 글자, 레코드 타입 키워드예요.",
        ),
    },
    Quest {
        id: "go-51-field", chapter_id: "structs", number: 51, xp_reward: 25,
        answers: &[&["string"]], placeholders: &[Some("string")],
        code: &[
            r#"type Crab struct {"#,
            r#"    Name {slot}"#,
            r#"}"#,
            r#""#,
            r#"c := Crab{Name: "Ferris"}"#,
            r#"fmt.Println(len(c.Name)) // 6 — len() only accepts a string"#,
        ],
        title: super::tr("Typing a Field", "Тип поля", "필드에 타입 주기"),
        concept: super::tr("Struct fields", "Поля структуры", "구조체 필드"),
        lore: super::tr(
            "Fields are written name first, type second. Every field must have a type, and it may be any type at all.",
            "Поля пишутся: сначала имя, потом тип. У каждого поля должен быть тип, и это может быть любой тип.",
            "필드는 이름 먼저, 타입 나중에 씁니다. 모든 필드에 타입이 있어야 하고, 어떤 타입이든 될 수 있어요.",
        ),
        hint: super::tr(
            "Six letters: the text type.",
            "Шесть букв: тип текста.",
            "여섯 글자, 텍스트 타입이에요.",
        ),
    },
    Quest {
        id: "go-52-method", chapter_id: "structs", number: 52, xp_reward: 25,
        answers: &[&["Wave"]], placeholders: &[Some("Wave")],
        code: &[
            r#"func (c Crab) {slot}() string {"#,
            r#"    return c.Name + " waves""#,
            r#"}"#,
            r#""#,
            r#"fmt.Println(Crab{Name: "Ferris"}.Wave())"#,
        ],
        title: super::tr("A Behaviour of Its Own", "Собственное поведение", "자기만의 행동"),
        concept: super::tr("Methods", "Методы", "메서드"),
        lore: super::tr(
            "A method is a function with a receiver in parentheses. The receiver name is conventionally a short letter.",
            "Метод — функция с получателем в скобках. Имя получателя по соглашению — короткая буква.",
            "메서드는 괄호 안에 리시버가 있는 함수입니다. 리시버 이름은 관례적으로 짧은 글자예요.",
        ),
        hint: super::tr(
            "Four letters, capitalised: the method name in the snippet.",
            "Четыре буквы с большой: имя метода в сниппете.",
            "대문자로 시작하는 네 글자, 스니펫의 메서드 이름이에요.",
        ),
    },
    Quest {
        id: "go-53-pointer-receiver", chapter_id: "structs", number: 53, xp_reward: 25,
        answers: &[&["*"]], placeholders: &[Some("*")],
        code: &[
            r#"func (c {slot}Crab) SetName(n string) {"#,
            r#"    c.Name = n"#,
            r#"}"#,
            r#""#,
            r#"c := Crab{Name: "Ferris"}"#,
            r#"c.SetName("Bo")"#,
            r#"fmt.Println(c.Name) // Bo — only a pointer receiver mutates"#,
        ],
        title: super::tr("Changing the Original", "Изменить оригинал", "원본 바꾸기"),
        concept: super::tr("Pointer receivers", "Указательные получатели", "포인터 리시버"),
        lore: super::tr(
            "A value receiver works on a copy. To mutate the struct, the receiver must be a pointer — one character does it.",
            "Получатель-значение работает с копией. Чтобы изменить структуру, получатель должен быть указателем — это делает один символ.",
            "값 리시버는 복사본에서 동작합니다. 구조체를 변경하려면 리시버가 포인터여야 하고, 한 글자가 그 일을 해요.",
        ),
        hint: super::tr(
            "One character: the pointer marker.",
            "Один символ: маркер указателя.",
            "한 글자, 포인터 표시예요.",
        ),
    },
    Quest {
        id: "go-54-embedding", chapter_id: "structs", number: 54, xp_reward: 25,
        answers: &[&["Crab"]], placeholders: &[Some("Crab")],
        code: &[
            r#"type KingCrab struct {"#,
            r#"    {slot}"#,
            r#"    Crown bool"#,
            r#"}"#,
            r#""#,
            r#"k := KingCrab{}"#,
            r#"k.Wave()  // promoted from the embedded type"#,
        ],
        title: super::tr("The Royal Bloodline", "Королевская кровь", "왕가의 혈통"),
        concept: super::tr("Embedding", "Встраивание", "임베딩"),
        lore: super::tr(
            "Writing a type name without a field name embeds it: the outer struct gains its fields and methods automatically.",
            "Имя типа без имени поля встраивает его: внешняя структура автоматически получает его поля и методы.",
            "필드 이름 없이 타입 이름을 쓰면 임베딩됩니다. 바깥 구조체가 그 필드와 메서드를 자동으로 얻어요.",
        ),
        hint: super::tr(
            "Four letters: the embedded type.",
            "Четыре буквы: встраиваемый тип.",
            "네 글자, 임베딩되는 타입이에요.",
        ),
    },
    Quest {
        id: "go-55-interface", chapter_id: "structs", number: 55, xp_reward: 25,
        answers: &[&["interface"]], placeholders: &[Some("interface")],
        code: &[
            r#"type Waver {slot} {"#,
            r#"    Wave() string"#,
            r#"}"#,
        ],
        title: super::tr("A Contract of Behaviour", "Контракт поведения", "행동의 계약"),
        concept: super::tr("Interfaces", "Интерфейсы", "인터페이스"),
        lore: super::tr(
            "An interface lists method signatures. Any type with those methods satisfies it — no declaration needed.",
            "Интерфейс перечисляет сигнатуры методов. Любой тип с этими методами его удовлетворяет — объявление не нужно.",
            "인터페이스는 메서드 시그니처를 나열합니다. 그 메서드를 가진 타입은 선언 없이 만족해요.",
        ),
        hint: super::tr(
            "Nine letters: the keyword for a method set.",
            "Девять букв: ключевое слово набора методов.",
            "아홉 글자, 메서드 집합의 키워드예요.",
        ),
    },
    Quest {
        id: "go-56-blank-interface", chapter_id: "structs", number: 56, xp_reward: 25,
        answers: &[&["_"]], placeholders: &[Some("_")],
        code: &[
            r#"// compile-time check: Crab must satisfy Waver"#,
            r#"var {slot} Waver = Crab{}"#,
        ],
        title: super::tr("Proving It at Compile Time", "Доказать на этапе компиляции", "컴파일 시점에 증명하기"),
        concept: super::tr("Interface satisfaction checks", "Проверка удовлетворения интерфейсу", "인터페이스 만족 검사"),
        lore: super::tr(
            "Assigning to the blank identifier forces the compiler to verify the contract without creating a usable variable.",
            "Присваивание пустому идентификатору заставляет компилятор проверить контракт, не создавая пригодную переменную.",
            "빈 식별자에 대입하면 쓸모 있는 변수를 만들지 않고 컴파일러가 계약을 검증하게 합니다.",
        ),
        hint: super::tr(
            "One character: the identifier you never use.",
            "Один символ: идентификатор, который не используется.",
            "한 글자, 절대 쓰지 않는 식별자예요.",
        ),
    },
    Quest {
        id: "go-57-assert", chapter_id: "structs", number: 57, xp_reward: 25,
        answers: &[&[":="]], placeholders: &[Some(":=")],
        code: &[
            r#"var v any = Crab{Name: "Ferris"}"#,
            r#"crab, ok {slot} v.(Crab)"#,
            r#"fmt.Println(crab.Name, ok)"#,
        ],
        title: super::tr("Is It Really That Type?", "Это действительно тот тип?", "정말 그 타입인가요?"),
        concept: super::tr("Type assertions", "Утверждения типа", "타입 단언"),
        lore: super::tr(
            "A type assertion extracts the concrete value from an interface. The two-result form never panics.",
            "Утверждение типа извлекает конкретное значение из интерфейса. Форма с двумя результатами не паникует.",
            "타입 단언은 인터페이스에서 구체 값을 꺼냅니다. 두 결과 형태는 패닉하지 않아요.",
        ),
        hint: super::tr(
            "Two characters: the short declaration.",
            "Два символа: короткое объявление.",
            "두 글자, 짧은 선언이에요.",
        ),
    },
    Quest {
        id: "go-58-typeswitch", chapter_id: "structs", number: 58, xp_reward: 25,
        answers: &[&["type"]], placeholders: &[Some("type")],
        code: &[
            r#"switch v := v.({slot}) {"#,
            r#"case Crab:"#,
            r#"    fmt.Println(v.Name)"#,
            r#"case KingCrab:"#,
            r#"    fmt.Println(v.Crown)"#,
            r#"}"#,
        ],
        title: super::tr("One Switch, Many Shapes", "Один switch, много форм", "하나의 switch, 여러 모양"),
        concept: super::tr("Type switches", "Переключатели типов", "타입 스위치"),
        lore: super::tr(
            "This special assertion form switches on the dynamic type and binds the value in each branch.",
            "Эта особая форма утверждения переключается по динамическому типу и связывает значение в каждой ветке.",
            "이 특별한 단언 형태는 동적 타입으로 분기하고 각 분기에서 값을 묶습니다.",
        ),
        hint: super::tr(
            "Four letters: the keyword inside the parentheses.",
            "Четыре буквы: ключевое слово в скобках.",
            "괄호 안의 네 글자 키워드예요.",
        ),
    },
    Quest {
        id: "go-59-constructor", chapter_id: "structs", number: 59, xp_reward: 25,
        answers: &[&["New"]], placeholders: &[Some("New")],
        code: &[
            r#"func {slot}Crab(name string) *Crab {"#,
            r#"    return &Crab{Name: name}"#,
            r#"}"#,
        ],
        title: super::tr("The Birth Ritual", "Ритуал рождения", "탄생 의식"),
        concept: super::tr("Constructor functions", "Функции-конструкторы", "생성자 함수"),
        lore: super::tr(
            "Go has no constructors. The convention is a function named New plus the type, returning a pointer.",
            "В Go нет конструкторов. Соглашение — функция с именем New плюс тип, возвращающая указатель.",
            "Go에는 생성자가 없습니다. 관례는 New와 타입 이름을 붙인 함수가 포인터를 반환하는 것이에요.",
        ),
        hint: super::tr(
            "Three letters: the conventional prefix.",
            "Три буквы: общепринятый префикс.",
            "세 글자, 관례적인 접두사예요.",
        ),
    },
    Quest {
        id: "go-60-string-method", chapter_id: "structs", number: 60, xp_reward: 25,
        answers: &[&["String"]], placeholders: &[Some("String")],
        code: &[
            r#"func (c Crab) {slot}() string {"#,
            r#"    return "🦀 " + c.Name"#,
            r#"}"#,
            r#"// fmt.Println uses it automatically"#,
        ],
        title: super::tr("How to Introduce Yourself", "Как представиться", "자기소개 방법"),
        concept: super::tr("The Stringer interface", "Интерфейс Stringer", "Stringer 인터페이스"),
        lore: super::tr(
            "One method makes a type print nicely: `fmt` checks for it before falling back to the raw fields.",
            "Один метод заставляет тип красиво печататься: `fmt` проверяет его, прежде чем вернуться к сырым полям.",
            "메서드 하나가 타입을 예쁘게 출력합니다. `fmt`가 원시 필드로 돌아가기 전에 확인해요.",
        ),
        hint: super::tr(
            "Six letters, capitalised: the method `fmt` looks for.",
            "Шесть букв с большой: метод, который ищет `fmt`.",
            "대문자로 시작하는 여섯 글자, `fmt`가 찾는 메서드예요.",
        ),
    },

    // =====================================================================
    // Chapter 6 — Court of Errors (61..=72)
    // =====================================================================
    Quest {
        id: "go-61-errors-new", chapter_id: "errors", number: 61, xp_reward: 25,
        answers: &[&["New"]], placeholders: &[Some("New")],
        code: &[
            r#"var ErrClosed = errors.{slot}("the gate is closed")"#,
        ],
        title: super::tr("A Brand New Error", "Совершенно новая ошибка", "새로운 오류"),
        concept: super::tr("Sentinel errors", "Сентинельные ошибки", "센티널 오류"),
        lore: super::tr(
            "This function creates a simple error with a fixed message. Package-level ones are called sentinel errors.",
            "Эта функция создаёт простую ошибку с фиксированным сообщением. Ошибки уровня пакета называют сентинельными.",
            "이 함수는 고정 메시지를 가진 단순한 오류를 만듭니다. 패키지 수준의 것을 센티널 오류라고 해요.",
        ),
        hint: super::tr(
            "Three letters: the constructor in the errors package.",
            "Три буквы: конструктор в пакете errors.",
            "세 글자, errors 패키지의 생성자예요.",
        ),
    },
    Quest {
        id: "go-62-errorf", chapter_id: "errors", number: 62, xp_reward: 25,
        answers: &[&["Errorf"]], placeholders: &[Some("Errorf")],
        code: &[
            r#"return fmt.{slot}("cannot open %s: %w", path, err)"#,
        ],
        title: super::tr("An Error with Context", "Ошибка с контекстом", "문맥이 있는 오류"),
        concept: super::tr("Formatted errors", "Форматированные ошибки", "서식 있는 오류"),
        lore: super::tr(
            "It builds an error with a format string, so you can add context without losing the original.",
            "Он строит ошибку со строкой формата, чтобы добавить контекст, не теряя исходную.",
            "서식 문자열로 오류를 만들어 원본을 잃지 않고 문맥을 더할 수 있어요.",
        ),
        hint: super::tr(
            "Six letters: Error + f (formatted).",
            "Шесть букв: Error + f (formatted).",
            "여섯 글자, Error + f(formatted)예요.",
        ),
    },
    Quest {
        id: "go-63-wrap", chapter_id: "errors", number: 63, xp_reward: 25,
        answers: &[&["%w"]], placeholders: &[Some("%w")],
        code: &[
            r#"return fmt.Errorf("load failed: {slot}", err)"#,
            r#"// errors.Is can still find the original"#,
        ],
        title: super::tr("Keeping the Cause", "Сохранить причину", "원인 보존하기"),
        concept: super::tr("Error wrapping", "Обёртка ошибок", "오류 감싸기"),
        lore: super::tr(
            "One verb in the format string wraps the error instead of flattening it into text.",
            "Один глагол в строке формата оборачивает ошибку, а не расплющивает её в текст.",
            "서식 문자열의 한 동사가 오류를 텍스트로 납작하게 만들지 않고 감쌉니다.",
        ),
        hint: super::tr(
            "Two characters: percent and w.",
            "Два символа: процент и w.",
            "두 글자, 퍼센트와 w예요.",
        ),
    },
    Quest {
        id: "go-64-errors-is", chapter_id: "errors", number: 64, xp_reward: 25,
        answers: &[&["Is"]], placeholders: &[Some("Is")],
        code: &[
            r#"if errors.{slot}(err, ErrClosed) {"#,
            r#"    fmt.Println("the gate is closed")"#,
            r#"}"#,
        ],
        title: super::tr("Is It This One?", "Это именно она?", "이 오류인가요?"),
        concept: super::tr("errors.Is", "errors.Is", "errors.Is"),
        lore: super::tr(
            "It walks the wrapping chain, so a wrapped sentinel still matches. Never compare errors with `==`.",
            "Он идёт по цепочке обёрток, поэтому обёрнутая сентинельная ошибка всё равно совпадает. Никогда не сравнивай ошибки через `==`.",
            "감싸인 체인을 따라가므로 감싸인 센티널도 일치합니다. 오류를 `==`로 비교하지 마세요.",
        ),
        hint: super::tr(
            "Two letters: the identity check.",
            "Две буквы: проверка идентичности.",
            "두 글자, 동일성 검사예요.",
        ),
    },
    Quest {
        id: "go-65-errors-as", chapter_id: "errors", number: 65, xp_reward: 25,
        answers: &[&["As"]], placeholders: &[Some("As")],
        code: &[
            r#"var target *os.PathError"#,
            r#"if errors.{slot}(err, &amp;target) {"#,
            r#"    fmt.Println(target.Path)"#,
            r#"}"#,
        ],
        title: super::tr("Give Me the Details", "Дай мне подробности", "자세한 것을 주세요"),
        concept: super::tr("errors.As", "errors.As", "errors.As"),
        lore: super::tr(
            "This function extracts a concrete error type from the chain, so you can read its fields.",
            "Эта функция извлекает конкретный тип ошибки из цепочки, чтобы прочитать его поля.",
            "이 함수는 체인에서 구체적 오류 타입을 꺼내 필드를 읽게 합니다.",
        ),
        hint: super::tr(
            "Two letters: the type extraction.",
            "Две буквы: извлечение типа.",
            "두 글자, 타입 추출이에요.",
        ),
    },
    Quest {
        id: "go-66-panic", chapter_id: "errors", number: 66, xp_reward: 25,
        answers: &[&["panic"]], placeholders: &[Some("panic")],
        code: &[
            r#"if level < 0 {"#,
            r#"    {slot}("level cannot be negative")"#,
            r#"}"#,
        ],
        title: super::tr("Ringing the Alarm", "Бить тревогу", "경보 울리기"),
        concept: super::tr("panic", "panic", "panic"),
        lore: super::tr(
            "A panic unwinds the stack and crashes unless recovered. Reserve it for programmer errors, not for expected failures.",
            "Паника раскручивает стек и роняет программу, если её не восстановить. Береги её для ошибок программиста, а не для ожидаемых сбоев.",
            "패닉은 스택을 풀고 복구하지 않으면 프로그램을 종료합니다. 예상된 실패가 아니라 프로그래머의 실수에 아껴 쓰세요.",
        ),
        hint: super::tr(
            "Five letters: to raise an unrecoverable alarm.",
            "Пять букв: поднять невосстановимую тревогу.",
            "다섯 글자, 복구 불가능한 경보를 올리는 함수예요.",
        ),
    },
    Quest {
        id: "go-67-recover", chapter_id: "errors", number: 67, xp_reward: 25,
        answers: &[&["recover"]], placeholders: &[Some("recover")],
        code: &[
            r#"defer func() {"#,
            r#"    if r := {slot}(); r != nil {"#,
            r#"        fmt.Println("recovered:", r)"#,
            r#"    }"#,
            r#" }()"#,
        ],
        title: super::tr("Catching the Fall", "Поймать падение", "추락 붙잡기"),
        concept: super::tr("recover", "recover", "recover"),
        lore: super::tr(
            "It only works inside a deferred function and stops the panic from crashing the program.",
            "Он работает только внутри отложенной функции и не даёт панике уронить программу.",
            "지연된 함수 안에서만 동작하고 패닉이 프로그램을 종료하지 못하게 막습니다.",
        ),
        hint: super::tr(
            "Seven letters: to regain control after a panic.",
            "Семь букв: вернуть контроль после паники.",
            "일곱 글자, 패닉 후 제어를 되찾는 함수예요.",
        ),
    },
    Quest {
        id: "go-68-defer-close", chapter_id: "errors", number: 68, xp_reward: 25,
        answers: &[&["defer"]], placeholders: &[Some("defer")],
        code: &[
            r#"f, err := os.Open("notes.txt")"#,
            r#"if err != nil {"#,
            r#"    return err"#,
            r#"}"#,
            r#"{slot} f.Close()"#,
        ],
        title: super::tr("Whatever Happens, Close It", "Что бы ни случилось, закрой", "무슨 일이 있어도 닫기"),
        concept: super::tr("Deferred cleanup", "Отложенная очистка", "지연된 정리"),
        lore: super::tr(
            "The cleanup runs even if a later panic unwinds the function — which is exactly why it is deferred.",
            "Очистка выполняется, даже если поздняя паника раскручивает функцию — именно поэтому её откладывают.",
            "나중의 패닉이 함수를 풀어도 정리는 실행됩니다. 그래서 지연시키는 거예요.",
        ),
        hint: super::tr(
            "Five letters: the postponement keyword.",
            "Пять букв: ключевое слово откладывания.",
            "다섯 글자, 미루는 키워드예요.",
        ),
    },
    Quest {
        id: "go-69-custom-error", chapter_id: "errors", number: 69, xp_reward: 25,
        answers: &[&["GardenError"]], placeholders: &[Some("GardenError")],
        code: &[
            r#"type {slot} struct {"#,
            r#"    Plot int"#,
            r#"}"#,
            r#"#,
            r#"func (e GardenError) Error() string {"#,
            r#"    return fmt.Sprintf("plot %d is taken", e.Plot)"#,
            r#"}"#,
        ],
        title: super::tr("A Family of Your Own", "Собственная семья", "나만의 가문"),
        concept: super::tr("Custom error types", "Свои типы ошибок", "사용자 정의 오류 타입"),
        lore: super::tr(
            "Any type with an `Error() string` method is an error. That is the whole contract — no base class required.",
            "Любой тип с методом `Error() string` является ошибкой. Вот весь контракт — базовый класс не нужен.",
            "`Error() string` 메서드를 가진 타입은 모두 오류입니다. 계약은 그게 전부이고 기반 클래스는 필요 없어요.",
        ),
        hint: super::tr(
            "Eleven letters: the type name in the snippet.",
            "Одиннадцать букв: имя типа в сниппете.",
            "열한 글자, 스니펫의 타입 이름이에요.",
        ),
    },
    Quest {
        id: "go-70-open", chapter_id: "errors", number: 70, xp_reward: 25,
        answers: &[&[":="]], placeholders: &[Some(":=")],
        code: &[
            r#"f, err {slot} os.Open("notes.txt")"#,
            r#"if err != nil {"#,
            r#"    log.Fatal(err)"#,
            r#"}"#,
        ],
        title: super::tr("Two Results from the Disk", "Два результата с диска", "디스크에서 온 두 결과"),
        concept: super::tr("The (value, error) pattern", "Шаблон (значение, ошибка)", "(값, 오류) 패턴"),
        lore: super::tr(
            "Almost every standard-library call returns a value and an error. Both arrive on the same line.",
            "Почти каждый вызов стандартной библиотеки возвращает значение и ошибку. Оба приходят в одной строке.",
            "표준 라이브러리 호출은 거의 모두 값과 오류를 반환합니다. 둘 다 같은 줄에 도착해요.",
        ),
        hint: super::tr(
            "Two characters: declare and assign.",
            "Два символа: объявить и присвоить.",
            "두 글자, 선언과 대입이에요.",
        ),
    },
    Quest {
        id: "go-71-log-fatal", chapter_id: "errors", number: 71, xp_reward: 25,
        answers: &[&["Fatal"]], placeholders: &[Some("Fatal")],
        code: &[
            r#"if err != nil {"#,
            r#"    log.{slot}(err)  // prints the error and exits with status 1"#,
            r#"}"#,
        ],
        title: super::tr("The Last Word", "Последнее слово", "마지막 말"),
        concept: super::tr("log.Fatal", "log.Fatal", "log.Fatal"),
        lore: super::tr(
            "It prints the message and exits with status 1. In a library it is almost always the wrong tool; in `main` it is often fine.",
            "Он печатает сообщение и выходит со статусом 1. В библиотеке это почти всегда неправильный инструмент; в `main` часто нормально.",
            "메시지를 출력하고 상태 1로 종료합니다. 라이브러리에서는 거의 항상 틀린 도구이고, `main`에서는 대개 괜찮아요.",
        ),
        hint: super::tr(
            "Five letters: the terminal log level.",
            "Пять букв: фатальный уровень лога.",
            "다섯 글자, 치명적 로그 수준이에요.",
        ),
    },
    Quest {
        id: "go-72-return-nil", chapter_id: "errors", number: 72, xp_reward: 25,
        answers: &[&["nil"]], placeholders: &[Some("nil")],
        code: &[
            r#"func load() error {"#,
            r#"    return {slot}"#,
            r#"}"#,
        ],
        title: super::tr("No News Is Good News", "Нет новостей — хорошие новости", "무소식이 희소식"),
        concept: super::tr("Returning nil", "Возврат nil", "nil 반환"),
        lore: super::tr(
            "A function that returns only an error reports success by returning the absent value. The caller checks it.",
            "Функция, возвращающая только ошибку, сообщает об успехе отсутствующим значением. Вызывающий его проверяет.",
            "오류만 반환하는 함수는 성공을 '없음'으로 알립니다. 호출자가 그것을 확인해요.",
        ),
        hint: super::tr(
            "Three letters: no error at all.",
            "Три буквы: ошибки нет вовсе.",
            "세 글자, 오류가 전혀 없음이에요.",
        ),
    },

    // =====================================================================
    // Chapter 7 — The Goroutine Warren (73..=84)
    // =====================================================================
    Quest {
        id: "go-73-goroutine", chapter_id: "concurrency", number: 73, xp_reward: 25,
        answers: &[&["go"]], placeholders: &[Some("go")],
        code: &[
            r#"{slot} worker()"#,
            r#"fmt.Println("main keeps running")"#,
        ],
        title: super::tr("A Thread for Two Coins", "Поток за две монеты", "두 푼짜리 스레드"),
        concept: super::tr("Goroutines", "Горутины", "고루틴"),
        lore: super::tr(
            "Two letters start a goroutine — a function running concurrently on the runtime's scheduler.",
            "Две буквы запускают горутину — функцию, работающую параллельно в планировщике рантайма.",
            "두 글자가 고루틴을 시작합니다. 런타임 스케줄러에서 동시에 도는 함수예요.",
        ),
        hint: super::tr(
            "Two letters: the keyword before a call.",
            "Две буквы: ключевое слово перед вызовом.",
            "두 글자, 호출 앞의 키워드예요.",
        ),
    },
    Quest {
        id: "go-74-chan", chapter_id: "concurrency", number: 74, xp_reward: 25,
        answers: &[&["chan"]], placeholders: &[Some("chan")],
        code: &[
            r#"ch := make({slot} int)"#,
            r#"go func() { ch <- 42 }()"#,
            r#"fmt.Println(<-ch)"#,
        ],
        title: super::tr("A Pipe Between Goroutines", "Труба между горутинами", "고루틴 사이의 파이프"),
        concept: super::tr("Channels", "Каналы", "채널"),
        lore: super::tr(
            "A channel is a typed pipe. Sending and receiving synchronise, which makes it a coordination tool, not just a queue.",
            "Канал — типизированная труба. Отправка и получение синхронизируются, поэтому это инструмент координации, а не просто очередь.",
            "채널은 타입이 있는 파이프입니다. 송신과 수신이 동기화되어 단순한 큐가 아니라 조정 도구예요.",
        ),
        hint: super::tr(
            "Four letters: the channel keyword.",
            "Четыре буквы: ключевое слово канала.",
            "네 글자, 채널 키워드예요.",
        ),
    },
    Quest {
        id: "go-75-make-chan", chapter_id: "concurrency", number: 75, xp_reward: 25,
        answers: &[&[":="]], placeholders: &[Some(":=")],
        code: &[
            r#"ch {slot} make(chan int, 3)"#,
            r#"ch <- 1"#,
            r#"fmt.Println(<-ch)"#,
        ],
        title: super::tr("Building the Pipe", "Построить трубу", "파이프 만들기"),
        concept: super::tr("Creating a channel", "Создание канала", "채널 만들기"),
        lore: super::tr(
            "Channels are reference types and must be created. The second argument is the buffer size.",
            "Каналы — ссылочные типы, их нужно создавать. Второй аргумент — размер буфера.",
            "채널은 참조 타입이라 만들어야 합니다. 두 번째 인자는 버퍼 크기예요.",
        ),
        hint: super::tr(
            "Two characters: declare and assign.",
            "Два символа: объявить и присвоить.",
            "두 글자, 선언과 대입이에요.",
        ),
    },
    Quest {
        id: "go-76-send", chapter_id: "concurrency", number: 76, xp_reward: 25,
        answers: &[&["<-"]], placeholders: &[Some("<-")],
        code: &[
            r#"ch := make(chan int, 1)"#,
            r#"ch {slot} 42"#,
            r#"fmt.Println(<-ch)"#,
        ],
        title: super::tr("Sending a Value", "Отправить значение", "값 보내기"),
        concept: super::tr("Channel send", "Отправка в канал", "채널 송신"),
        lore: super::tr(
            "The arrow points into the channel. On an unbuffered channel the send blocks until someone receives.",
            "Стрелка указывает в канал. На небуферизованном канале отправка блокируется, пока кто-нибудь не получит.",
            "화살표가 채널 안을 가리킵니다. 버퍼 없는 채널에서는 누군가 받을 때까지 송신이 블록돼요.",
        ),
        hint: super::tr(
            "Two characters: an arrow into the channel.",
            "Два символа: стрелка в канал.",
            "두 글자, 채널로 들어가는 화살표예요.",
        ),
    },
    Quest {
        id: "go-77-receive", chapter_id: "concurrency", number: 77, xp_reward: 25,
        answers: &[&[":="]], placeholders: &[Some(":=")],
        code: &[
            r#"ch := make(chan int, 1)"#,
            r#"ch <- 42"#,
            r#"value {slot} <-ch"#,
            r#"fmt.Println(value)"#,
        ],
        title: super::tr("Receiving a Value", "Получить значение", "값 받기"),
        concept: super::tr("Channel receive", "Получение из канала", "채널 수신"),
        lore: super::tr(
            "The arrow now points out of the channel. The receive blocks until a value is available or the channel is closed.",
            "Теперь стрелка указывает из канала. Получение блокируется, пока значение не появится или канал не закроется.",
            "이제 화살표가 채널 밖을 가리킵니다. 값이 생기거나 채널이 닫힐 때까지 수신이 블록돼요.",
        ),
        hint: super::tr(
            "Two characters: declare and assign the received value.",
            "Два символа: объявить и присвоить полученное значение.",
            "두 글자, 받은 값을 선언하고 대입해요.",
        ),
    },
    Quest {
        id: "go-78-close", chapter_id: "concurrency", number: 78, xp_reward: 25,
        answers: &[&["close"]], placeholders: &[Some("close")],
        code: &[
            r#"ch := make(chan int, 2)"#,
            r#"ch <- 1"#,
            r#"ch <- 2"#,
            r#"{slot}(ch)"#,
            r#"for v := range ch {"#,
            r#"    fmt.Println(v)"#,
            r#"}"#,
        ],
        title: super::tr("Sealing the Pipe", "Запечатать трубу", "파이프 봉인하기"),
        concept: super::tr("Closing a channel", "Закрытие канала", "채널 닫기"),
        lore: super::tr(
            "Only the sender should close. Receivers see the remaining values and then a zero value with `ok == false`.",
            "Закрывать должен только отправитель. Получатели видят оставшиеся значения, а затем нулевое значение с `ok == false`.",
            "닫는 것은 송신자만 해야 합니다. 수신자는 남은 값을 본 뒤 `ok == false`와 제로 값을 받아요.",
        ),
        hint: super::tr(
            "Five letters: to seal the channel.",
            "Пять букв: запечатать канал.",
            "다섯 글자, 채널을 닫는 함수예요.",
        ),
    },
    Quest {
        id: "go-79-select", chapter_id: "concurrency", number: 79, xp_reward: 25,
        answers: &[&["select"]], placeholders: &[Some("select")],
        code: &[
            r#"{slot} {"#,
            r#"case v := <-ch1:"#,
            r#"    fmt.Println("one", v)"#,
            r#"case v := <-ch2:"#,
            r#"    fmt.Println("two", v)"#,
            r#"}"#,
        ],
        title: super::tr("Whoever Is Ready", "Кто готов", "준비된 쪽"),
        concept: super::tr("select", "select", "select"),
        lore: super::tr(
            "It waits on several channel operations at once and runs the first one that can proceed.",
            "Он ждёт несколько операций с каналами сразу и выполняет первую, которая может продолжиться.",
            "여러 채널 연산을 동시에 기다리고 진행 가능한 첫 번째를 실행합니다.",
        ),
        hint: super::tr(
            "Six letters: the multiplexing keyword.",
            "Шесть букв: ключевое слово мультиплексирования.",
            "여섯 글자, 다중화 키워드예요.",
        ),
    },
    Quest {
        id: "go-80-waitgroup", chapter_id: "concurrency", number: 80, xp_reward: 25,
        answers: &[&["sync.WaitGroup"]], placeholders: &[Some("sync.WaitGroup")],
        code: &[
            r#"var wg {slot}"#,
            r#"wg.Add(2)"#,
            r#"go func() { defer wg.Done() }()"#,
            r#"go func() { defer wg.Done() }()"#,
            r#"wg.Wait()"#,
        ],
        title: super::tr("Waiting for the Team", "Дождаться команды", "팀을 기다리기"),
        concept: super::tr("sync.WaitGroup", "sync.WaitGroup", "sync.WaitGroup"),
        lore: super::tr(
            "A counter for goroutines: `Add` before starting, `Done` when finished, `Wait` to block until zero.",
            "Счётчик горутин: `Add` перед запуском, `Done` по завершении, `Wait` для блокировки до нуля.",
            "고루틴용 카운터입니다. 시작 전 `Add`, 끝나면 `Done`, 0이 될 때까지 `Wait`로 블록해요.",
        ),
        hint: super::tr(
            "Fourteen characters: package + type.",
            "Четырнадцать символов: пакет + тип.",
            "열네 글자, 패키지 + 타입이에요.",
        ),
    },
    Quest {
        id: "go-81-mutex", chapter_id: "concurrency", number: 81, xp_reward: 25,
        answers: &[&["sync.Mutex"]], placeholders: &[Some("sync.Mutex")],
        code: &[
            r#"var mu {slot}"#,
            r#"mu.Lock()"#,
            r#"counter++"#,
            r#"mu.Unlock()"#,
        ],
        title: super::tr("One at a Time", "По одному", "한 번에 하나씩"),
        concept: super::tr("Mutual exclusion", "Взаимное исключение", "상호 배제"),
        lore: super::tr(
            "A mutex guards shared state. Lock before touching it and unlock as soon as possible — usually with `defer`.",
            "Мьютекс охраняет общее состояние. Блокируй перед обращением и разблокируй как можно скорее — обычно через `defer`.",
            "뮤텍스는 공유 상태를 보호합니다. 만지기 전에 잠그고 가능한 한 빨리 풀어요. 보통 `defer`로요.",
        ),
        hint: super::tr(
            "Ten characters: package + type.",
            "Десять символов: пакет + тип.",
            "열 글자, 패키지 + 타입이에요.",
        ),
    },
    Quest {
        id: "go-82-atomic", chapter_id: "concurrency", number: 82, xp_reward: 25,
        answers: &[&["AddInt64"]], placeholders: &[Some("AddInt64")],
        code: &[
            r#"var counter int64"#,
            r#"atomic.{slot}(&amp;counter, 1)"#,
            r#"fmt.Println(counter)"#,
        ],
        title: super::tr("One Instruction, No Lock", "Одна инструкция, без замка", "명령 하나, 잠금 없음"),
        concept: super::tr("Atomic operations", "Атомарные операции", "원자적 연산"),
        lore: super::tr(
            "For a single counter a mutex is overkill; the `sync/atomic` package does it in one hardware instruction.",
            "Для одного счётчика мьютекс избыточен; пакет `sync/atomic` делает это одной инструкцией процессора.",
            "카운터 하나에는 뮤텍스가 과합니다. `sync/atomic` 패키지가 하드웨어 명령 하나로 처리해요.",
        ),
        hint: super::tr(
            "Eight letters: Add + Int64.",
            "Восемь букв: Add + Int64.",
            "여덟 글자, Add + Int64예요.",
        ),
    },
    Quest {
        id: "go-83-range-chan", chapter_id: "concurrency", number: 83, xp_reward: 25,
        answers: &[&["range"]], placeholders: &[Some("range")],
        code: &[
            r#"for v {slot} ch {"#,
            r#"    fmt.Println(v)"#,
            r#"}"#,
        ],
        title: super::tr("Draining the Pipe", "Опустошить трубу", "파이프 비우기"),
        concept: super::tr("range over a channel", "range по каналу", "채널의 range"),
        lore: super::tr(
            "It receives until the channel is closed, then stops. If nobody closes it, the loop waits forever.",
            "Он получает, пока канал не закрыт, затем останавливается. Если никто не закроет, цикл будет ждать вечно.",
            "채널이 닫힐 때까지 받고 멈춥니다. 아무도 닫지 않으면 루프는 영원히 기다려요.",
        ),
        hint: super::tr(
            "Five letters: the same keyword used for slices.",
            "Пять букв: то же слово, что и для срезов.",
            "다섯 글자, 슬라이스에 쓰는 그 키워드예요.",
        ),
    },
    Quest {
        id: "go-84-defer-done", chapter_id: "concurrency", number: 84, xp_reward: 25,
        answers: &[&["defer"]], placeholders: &[Some("defer")],
        code: &[
            r#"var wg sync.WaitGroup"#,
            r#"wg.Add(1)"#,
            r#"go func() {"#,
            r#"    {slot} wg.Done()"#,
            r#"    fmt.Println("working")"#,
            r#"}"#,
            r#"wg.Wait()"#,
        ],
        title: super::tr("Always Report Back", "Всегда отчитываться", "항상 보고하기"),
        concept: super::tr("defer wg.Done()", "defer wg.Done()", "defer wg.Done()"),
        lore: super::tr(
            "Deferring `Done` guarantees the counter is decremented even if the goroutine panics or returns early.",
            "Отложенный `Done` гарантирует уменьшение счётчика, даже если горутина паникует или возвращается рано.",
            "`Done`을 지연하면 고루틴이 패닉하거나 일찍 반환해도 카운터가 줄어드는 것이 보장됩니다.",
        ),
        hint: super::tr(
            "Five letters: the postponement keyword.",
            "Пять букв: ключевое слово откладывания.",
            "다섯 글자, 미루는 키워드예요.",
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
        assert_eq!(QUESTS[0].title_for("en"), "Every File Belongs Somewhere");
    }

    #[test]
    fn catalog_is_consistent() {
        assert_eq!(CHAPTERS.len(), 7, "the Go world ships 7 chapters");
        assert_eq!(QUESTS.len(), 84, "the Go world ships 84 quests");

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
    "洞穴里的第一步", "控制流之河", "切片行囊", "函数工坊",
    "结构体之殿", "错误法庭", "Goroutine 巢穴",
];

pub static ZH_CHAPTER_DESCS: &[&str] = &[
    "package、import、func main、变量、基础类型与零值。",
    "带语句的 if、唯一的 for、没有穿透的 switch，以及 defer。",
    "make、append、len 与 cap、comma-ok 惯用法、copy 与 sort。",
    "多返回值、命名结果、可变参数、闭包、defer 与一等函数。",
    "type、struct、方法、指针接收者、嵌入、接口与类型 switch。",
    "作为值的 error、errors.New、用 %w 包装、errors.Is 与 As、panic 与 recover。",
    "go、通道、select、WaitGroup、Mutex，以及竞态检测器最爱的错误。",
];

pub static ZH_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "Go 在运行前会编译整个程序，所以每个错误都被早早抓住。它还会为未使用的变量训你一顿。",
    "Go 只有一个循环关键字，却干着三种循环的活。学会它的形状，你就再也不想 `while`。",
    "切片是一个小头部：指针、长度、容量。理解这三个数字，append 就不再让你惊讶。",
    "Go 函数可以一次返回多个值——错误就是这样在没有异常的情况下旅行。",
    "Go 没有类。它有结构体和方法，接口是隐式满足的——没有 `implements` 关键字。",
    "在 Go 里，错误是你返回的值，而不是你抛出的异常。这一个决定塑造了你写的每个 API。",
    "goroutine 很便宜，所以你必须想清楚数据归谁。通道负责传递，互斥锁负责守护。",
];

pub static ZH_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "构建通过。洞穴温暖，地鼠很满意。",
    "每条分支都交代清楚，没有东西漏出作用域。",
    "没有意外的重新分配，没有共享的底层数组。行囊很整齐。",
    "签名干净，清理被延迟，没有忘记的返回。",
    "圣殿立在组合之上，每个接口都靠行为而非声明来满足。",
    "退庭：错误被包装、检查并处理。",
    "没有死锁，没有竞态，每个 goroutine 都有交代。巢穴嗡嗡作响。",
];

pub static ZH_TITLES: &[&str] = &[
    "每个文件都有归属", "借用工具", "入口点", "对终端说话", "显式声明",
    "短声明", "永不改变的值", "默认整数", "不可变的文本", "真或假，别无其他",
    "零指针", "构建字符串", "第一个岔路", "另一岸", "唯一的循环",
    "走过集合", "许多门，一把钥匙", "给门命名", "什么都不匹配时", "离开循环",
    "跳过一块石头", "刻意的坠落", "稍后，但一定", "Go 中最常见的一行", "预留空间",
    "让切片生长", "它有多长？", "还剩多少空间？", "一行的切片", "带标签的货架",
    "移除标签", "有意的复制", "把东西排好", "编织丝线", "文本变数字",
    "键存在吗？", "给咒语命名", "交回结果", "一次两个结果", "给结果命名",
    "任意数量的参数", "会记忆的函数", "镜中之镜", "变量里的函数", "关上门",
    "那个我不需要", "立刻运行", "没有调用的函数", "给新形状命名", "蓝图",
    "给字段定类型", "属于它的行为", "改变原件", "王室血脉", "行为的契约",
    "在编译期证明", "真的是那个类型吗？", "一个 switch，多种形状", "诞生仪式", "如何自我介绍",
    "全新的错误", "带上下文的错误", "保留原因", "是这一个吗？", "给我细节",
    "敲响警报", "接住坠落", "无论如何，关掉它", "你自己的家族", "磁盘上的两个结果",
    "最后一句话", "没有消息就是好消息", "两枚硬币的线程", "goroutine 之间的管道", "建造管道",
    "发送一个值", "接收一个值", "封住管道", "谁准备好了", "等待团队",
    "一次一个", "一条指令，没有锁", "排空管道", "总是回报",
];

pub static ZH_CONCEPTS: &[&str] = &[
    "包", "导入", "函数与 main", "fmt.Println", "带类型的 var",
    "用 := 做类型推断", "常量", "整数类型", "字符串", "布尔值",
    "nil 与零值", "格式化字符串", "不带括号的条件", "else 分支", "三段式 for",
    "对切片与映射使用 range", "switch", "case 子句", "默认分支", "break",
    "continue", "显式 fallthrough", "延迟调用", "错误检查惯用法", "用 make 创建切片",
    "append", "len", "cap", "复合字面量", "映射",
    "delete", "copy", "排序", "strings.Join", "strconv.Atoi",
    "comma-ok 惯用法", "函数声明", "返回值", "多返回值", "命名返回值",
    "可变参数", "闭包", "递归", "函数类型", "用 defer 做清理",
    "空白标识符", "匿名函数", "方法值", "类型声明", "结构体类型",
    "结构体字段", "方法", "指针接收者", "嵌入", "接口",
    "接口满足检查", "类型断言", "类型 switch", "构造函数", "Stringer 接口",
    "哨兵错误", "格式化错误", "错误包装", "errors.Is", "errors.As",
    "panic", "recover", "延迟清理", "自定义错误类型", "(值, 错误) 模式",
    "log.Fatal", "返回 nil", "goroutine", "通道", "创建通道",
    "通道发送", "通道接收", "关闭通道", "select", "sync.WaitGroup",
    "互斥", "原子操作", "对通道使用 range", "defer wg.Done()",
];

pub static ZH_LORES: &[&str] = &[
    "Go 文件在一切之前先声明它的包。`package main` 很特别：它产出可执行文件。",
    "Go 语言很小，标准库很大。包外的一切都必须显式导入。",
    "程序从 `package main` 的 `main` 开始。声明它的关键字四个字母，用于每个函数。",
    "`fmt` 包负责格式化与打印。这个函数在参数之间加空格，并在末尾加换行。",
    "这个关键字在任何地方都能用，包括包级，并允许你显式写出类型。",
    "在函数里，你可以一次完成声明与赋值，让编译器推断类型。",
    "常量是编译期的值。它们可以有类型，也可以没有；没有类型的会随上下文适配。",
    "Go 有各种宽度的整数，但其中一个是计数与索引的自然选择。",
    "Go 字符串是不可变的字节序列，通常是 UTF-8。`len` 数的是字节，不是字符。",
    "Go 不会把数字或字符串强制变成布尔。条件必须是真正的布尔值。",
    "Go 里每个变量都从零值开始。对指针、切片、映射和接口，这个值有个名字。",
    "Println 负责写；这个兄弟改为返回格式化后的文本，你可以存下或发出去。",
    "条件外面没有括号——取而代之的是强制的中括号。这就是 Go 的全部风格。",
    "在 Go 里，`else` 必须与右花括号同一行。格式化器强制这一点，编译器也是。",
    "Go 只有一个循环关键字。三段就是 C 风格；只有条件就是 `while`；什么都没有就是无限。",
    "这个关键字给你索引和值，适用于切片、数组、映射、字符串和通道。",
    "Go 的 switch 默认不穿透，这消除了 C 里最常见的 bug。",
    "switch 的每条分支都以这个关键字和一个值开头。多个值可以共用一条分支。",
    "这条分支接住所有没有匹配任何 case 的值。它可选，但几乎总是好主意。",
    "它立刻离开最近的 `for` 或 `switch`。在 `select` 里则离开 select。",
    "不要打断循环——跳过这一轮剩下的部分，进入下一轮。",
    "Go 去掉了隐式穿透，把它保留为显式关键字——你必须主动要求。",
    "调用被压进栈里，在周围函数返回时执行——即使它 panic 了。",
    "真实 Go 代码每两行就有一行长这样。没有错误，意味着值等于那个「不存在」。",
    "这个内建函数创建带长度与容量的切片——避免反复重新分配的最便宜方式。",
    "它返回新的切片头部，所以你必须把结果赋回去。容量用尽时它会分配更大的数组。",
    "这个内建函数适用于字符串、切片、数组、映射和通道。对字符串它数字节。",
    "长度是你能读的；容量是在重新分配之前还能长多远。",
    "类型写在花括号前面。切片类型用空方括号加元素类型书写。",
    "映射类型写作 `map[KeyType]ValueType`。映射是引用类型，使用前必须创建。",
    "这个内建函数删除一个键。删除不存在的键是空操作，不是错误。",
    "切片不复制，它共享底层数组。这个内建函数复制 min(len(dst), len(src)) 个元素。",
    "标准库就地排序。自定义类型则传入一个 `less` 函数。",
    "`strings` 包是文本的工具箱。这个函数用分隔符把切片粘起来。",
    "ASCII 转整数：四个字母，两个结果。第二个结果是必须检查的错误。",
    "读取不存在的键会返回零值。第二个结果告诉你它是否真的在那里。",
    "参数类型写在名字之后，返回类型写在括号之后。像句子一样从左读到右。",
    "这个关键字立刻结束函数。Go 不会隐式返回最后一个表达式。",
    "Go 函数把值和错误并排返回。error 类型是一个只有单个方法的内建接口。",
    "命名结果是一个初始化为零值的变量；裸 `return` 把它送回去。类型仍然要写。",
    "类型前的三个点让参数变成一个切片，收集所有剩余参数。",
    "内层函数按引用捕获 `count`，所以这个变量比外层调用活得更久。",
    "每次调用都必须朝基线条件前进。Go 没有尾调用优化，深递归是真实的成本。",
    "函数类型用关键字、参数类型和结果类型书写——这种类型的值可以被调用。",
    "这是保证清理的惯用方式。函数返回时，被延迟的调用按相反顺序执行。",
    "Go 拒绝编译未使用的变量。当你必须忽略一个结果时，这一个字符明确地说明。",
    "函数字面量加上括号就能当场调用。适合小的作用域块。",
    "不带括号地写包函数，会产生一个可以传递、稍后调用的值。",
    "Go 没有类，但有具名类型。这个关键字引入结构体、接口或别名。",
    "结构体把字段分组。它是值类型：赋值会复制每个字段。",
    "字段先写名字，再写类型。每个字段都必须有类型，而且可以是任何类型。",
    "方法是带括号接收者的函数。接收者名字习惯上是一个短字母。",
    "值接收者操作的是副本。要修改结构体，接收者必须是指针——一个字符搞定。",
    "不写字段名而写类型名就是嵌入：外层结构体自动获得它的字段与方法。",
    "接口列出方法签名。任何拥有这些方法的类型都满足它——无需声明。",
    "赋给空白标识符会迫使编译器验证契约，而不创建可用的变量。",
    "类型断言从接口中取出具体值。双结果形式永远不会 panic。",
    "这种特殊的断言形式按动态类型分支，并在每条分支里绑定值。",
    "Go 没有构造器。惯例是名为 New 加类型名的函数，返回指针。",
    "一个方法就能让类型打印得漂亮：`fmt` 会先找它，再退回原始字段。",
    "这个函数创建一个带固定消息的简单错误。包级的那些被称为哨兵错误。",
    "它用格式字符串构建错误，这样你可以添加上下文而不丢失原始错误。",
    "格式字符串里的一个动词会包装错误，而不是把它压平成文本。",
    "它沿包装链行走，所以被包装的哨兵仍然匹配。永远不要用 `==` 比较错误。",
    "这个函数从链中取出具体的错误类型，好让你读取它的字段。",
    "panic 会展开栈并崩溃，除非被恢复。把它留给程序员的错误，而不是预期中的失败。",
    "它只在被延迟的函数里有效，并阻止 panic 让程序崩溃。",
    "即使之后的 panic 展开了函数，清理也会执行——这正是它被延迟的原因。",
    "任何拥有 `Error() string` 方法的类型都是错误。契约就这么多——不需要基类。",
    "几乎每个标准库调用都返回一个值和一个错误。两者在同一行抵达。",
    "它打印消息并以状态 1 退出。在库里它几乎总是错的工具；在 `main` 里通常没问题。",
    "只返回错误的函数，用返回「不存在」来报告成功。调用者会检查它。",
    "两个字母启动一个 goroutine——一个在运行时调度器上并发运行的函数。",
    "通道是带类型的管道。发送与接收同步，这使它成为协调工具，而不只是队列。",
    "通道是引用类型，必须创建。第二个参数是缓冲区大小。",
    "箭头指向通道内部。在无缓冲通道上，发送会阻塞直到有人接收。",
    "箭头现在指向通道外面。接收会阻塞，直到有值可用或通道被关闭。",
    "只有发送者应该关闭。接收者会看到剩余的值，然后是一个 `ok == false` 的零值。",
    "它同时等待多个通道操作，并执行第一个可以继续的。",
    "goroutine 的计数器：开始前 `Add`，结束时 `Done`，`Wait` 阻塞到归零。",
    "互斥锁守护共享状态。碰它之前加锁，尽快解锁——通常用 `defer`。",
    "对单个计数器来说互斥锁太重；`sync/atomic` 包用一条硬件指令完成。",
    "它一直接收直到通道关闭，然后停止。如果没人关闭，循环会永远等待。",
    "延迟 `Done` 保证即使 goroutine panic 或提前返回，计数器也会减一。",
];

pub static ZH_HINTS: &[&str] = &[
    "七个字母：每个文件顶部的声明。",
    "六个字母：\"fmt\" 前面的关键字。",
    "四个字母：«function» 的缩写。",
    "七个字母：Print + ln（line）。",
    "三个字母：声明的长形式。",
    "两个字符：冒号和等号。",
    "五个字母：var 的兄弟。",
    "三个字母：与平台同宽的有符号整数。",
    "六个字母：文本的类型。",
    "四个字母：布尔类型。",
    "三个字母：不存在的值。",
    "七个字母：S + printf。",
    "两个字母，后面跟条件。",
    "右花括号后面的四个字母。",
    "三个字母：循环关键字。",
    "五个字母：range 关键字。",
    "六个字母：分支关键字。",
    "四个字母：分支标签。",
    "七个字母：其他情况发生时。",
    "五个字母：打碎循环。",
    "八个字母：继续下一个。",
    "十一个字母：fall + through。",
    "五个字母：推迟到返回。",
    "三个字母：没有错误。",
    "四个字母：创建切片、映射或通道。",
    "六个字母：在末尾添加。",
    "三个字母：长度内建函数。",
    "三个字母：容量内建函数。",
    "五个字符：空方括号加元素类型。",
    "三个字母：字典类型的关键字。",
    "六个字母：删除一个键。",
    "四个字母：复制元素。",
    "四个字母：排序包。",
    "四个字母：把东西拼起来。",
    "四个字母：ASCII 转整数。",
    "两个字母：布尔值的惯用名。",
    "四个字母：函数关键字。",
    "六个字母：把值交回去。",
    "五个字母：内建的错误类型。",
    "三个字母：整数类型。",
    "三个字符：三个点。",
    "两个字符：自增。",
    "一个字符：减法。",
    "四个字母：开启函数类型的关键字。",
    "五个字母：推迟关闭。",
    "一个字符：下划线。",
    "开启匿名函数的那个关键字。",
    "三个字母：格式化包。",
    "四个字母：声明关键字。",
    "六个字母：记录类型的关键字。",
    "六个字母：文本类型。",
    "四个字母，首字母大写：片段里的方法名。",
    "一个字符：指针标记。",
    "四个字母：被嵌入的类型。",
    "九个字母：方法集合的关键字。",
    "一个字符：你永远不用的标识符。",
    "两个字符：短声明。",
    "四个字母：括号里的关键字。",
    "三个字母：惯用的前缀。",
    "六个字母，首字母大写：`fmt` 寻找的方法。",
    "三个字母：errors 包里的构造器。",
    "六个字母：Error + f（formatted）。",
    "两个字符：百分号和 w。",
    "两个字母：同一性检查。",
    "两个字母：类型提取。",
    "五个字母：拉起无法恢复的警报。",
    "七个字母：panic 之后重获控制。",
    "五个字母：推迟的关键字。",
    "十一个字母：片段里的类型名。",
    "两个字符：声明并赋值。",
    "五个字母：日志的终局级别。",
    "三个字母：完全没有错误。",
    "两个字母：调用前的关键字。",
    "四个字母：通道关键字。",
    "两个字符：声明并赋值。",
    "两个字符：指向通道的箭头。",
    "两个字符：声明并赋值接收到的值。",
    "五个字母：封住通道。",
    "六个字母：多路复用关键字。",
    "十四个字符：包 + 类型。",
    "十个字符：包 + 类型。",
    "八个字母：Add + Int64。",
    "五个字母：与切片相同的那个关键字。",
    "五个字母：推迟的关键字。",
];

// ---------------------------------------------------------------------------
// Vietnamese editions (indexed by quest.number - 1)
// ---------------------------------------------------------------------------

pub static VI_TITLES: &[&str] = &[
    "Mỗi tệp đều có chỗ thuộc về", "Mượn công cụ", "Điểm vào", "Nói với terminal",
    "Khai báo tường minh", "Khai báo ngắn", "Giá trị không bao giờ đổi",
    "Số nguyên mặc định", "Văn bản bất biến", "Đúng hay sai, không gì khác",
    "Con trỏ rỗng", "Dựng chuỗi",
    "Ngã rẽ đầu tiên", "Bờ bên kia", "Vòng lặp duy nhất", "Bước qua tập hợp",
    "Nhiều cửa, một chìa", "Đặt tên cho cửa", "Khi không khớp gì cả", "Rời vòng lặp",
    "Nhảy qua một hòn đá", "Cú rơi có chủ đích", "Sau này, nhưng chắc chắn",
    "Dòng phổ biến nhất trong Go",
    "Dành sẵn chỗ", "Cho slice lớn lên", "Nó dài bao nhiêu?", "Còn bao nhiêu chỗ?",
    "Lát cắt một dòng", "Kệ hàng có nhãn", "Bỏ nhãn đi", "Sao chép có chủ đích",
    "Sắp xếp mọi thứ", "Dệt sợi chỉ", "Văn bản thành số", "Khoá có tồn tại không?",
    "Đặt tên cho câu chú", "Trả lại kết quả", "Hai kết quả một lần", "Đặt tên cho kết quả",
    "Số lượng tham số bất kỳ", "Hàm biết ghi nhớ", "Gương trong gương", "Hàm trong biến",
    "Đóng cánh cửa", "Cái tôi không cần", "Chạy ngay lập tức", "Hàm không có lời gọi",
    "Đặt tên cho hình dạng mới", "Bản thiết kế", "Định kiểu cho trường",
    "Hành vi thuộc về nó", "Thay đổi bản gốc", "Dòng máu hoàng gia",
    "Khế ước của hành vi", "Chứng minh ngay lúc biên dịch", "Có đúng là kiểu đó không?",
    "Một switch, nhiều hình dạng",
    "Nghi lễ ra đời", "Cách tự giới thiệu", "Một lỗi hoàn toàn mới", "Lỗi có ngữ cảnh",
    "Giữ lại nguyên nhân", "Có phải cái này không?", "Cho tôi chi tiết",
    "Rung chuông báo động", "Bắt lấy cú rơi", "Dù thế nào, hãy đóng nó",
    "Gia tộc của riêng bạn",
    "Hai kết quả trên đĩa", "Lời cuối cùng", "Không có tin tức là tin tốt",
    "Tuyến của hai đồng xu", "Đường ống giữa các goroutine", "Xây đường ống",
    "Gửi một giá trị", "Nhận một giá trị", "Niêm phong đường ống",
    "Ai đã sẵn sàng", "Chờ cả đội", "Mỗi lần một người", "Một chỉ thị, không khoá",
    "Xả cạn đường ống", "Luôn báo cáo lại",
];

pub static VI_CONCEPTS: &[&str] = &[
    "Package", "Import", "Hàm và main", "fmt.Println",
    "var có kiểu", "Suy kiểu bằng :=", "Hằng số", "Các kiểu số nguyên",
    "Chuỗi", "Giá trị logic", "nil và giá trị zero", "Định dạng chuỗi",
    "Điều kiện không ngoặc", "Nhánh else", "Vòng for ba phần", "range trên slice và map",
    "switch", "Mệnh đề case", "Nhánh mặc định", "break",
    "continue", "fallthrough tường minh", "Lời gọi trì hoãn", "Mẫu kiểm tra lỗi",
    "Tạo slice bằng make", "append", "len", "cap", "Composite literal",
    "Map", "delete", "copy", "Sắp xếp", "strings.Join", "strconv.Atoi", "Mẫu comma-ok",
    "Khai báo hàm", "Giá trị trả về", "Nhiều giá trị trả về", "Giá trị trả về có tên",
    "Tham số biến thiên", "Closure", "Đệ quy", "Kiểu hàm",
    "Dọn dẹp bằng defer", "Định danh trống", "Hàm ẩn danh", "Giá trị phương thức",
    "Khai báo kiểu", "Kiểu struct", "Trường của struct", "Phương thức",
    "Receiver con trỏ", "Nhúng", "Interface", "Kiểm tra thoả interface",
    "Type assertion", "Type switch", "Hàm khởi tạo", "Interface Stringer",
    "Lỗi sentinel", "Lỗi có định dạng", "Bọc lỗi", "errors.Is", "errors.As",
    "panic", "recover", "Dọn dẹp bằng defer", "Kiểu lỗi tuỳ biến",
    "Mẫu (giá trị, lỗi)", "log.Fatal", "Trả về nil",
    "goroutine", "Channel", "Tạo channel", "Gửi vào channel", "Nhận từ channel",
    "Đóng channel", "select", "sync.WaitGroup", "Mutex", "Thao tác nguyên tử",
    "range trên channel", "defer wg.Done()",
];

pub static VI_LORES: &[&str] = &[
    "Tệp Go khai báo package của mình trước mọi thứ. `package main` rất đặc biệt: nó tạo ra tệp thực thi.",
    "Ngôn ngữ Go nhỏ, thư viện chuẩn thì lớn. Mọi thứ ngoài package đều phải import tường minh.",
    "Chương trình bắt đầu từ `main` trong `package main`. Từ khóa khai báo nó có bốn chữ cái và dùng cho mọi hàm.",
    "Package `fmt` lo định dạng và in. Hàm này thêm dấu cách giữa các tham số và xuống dòng ở cuối.",
    "Từ khóa này dùng được ở mọi nơi, kể cả cấp package, và cho phép bạn viết kiểu ra tường minh.",
    "Trong hàm, bạn có thể khai báo và gán trong một lần, để trình biên dịch suy ra kiểu.",
    "Hằng số là giá trị lúc biên dịch. Chúng có thể có kiểu hoặc không; loại không kiểu sẽ thích ứng theo ngữ cảnh.",
    "Go có số nguyên đủ độ rộng, nhưng một loại là lựa chọn tự nhiên cho đếm và chỉ số.",
    "Chuỗi Go là dãy byte bất biến, thường là UTF-8. `len` đếm byte, không đếm ký tự.",
    "Go không ép số hay chuỗi thành boolean. Điều kiện phải là giá trị logic thật sự.",
    "Mọi biến trong Go khởi đầu bằng giá trị zero. Với con trỏ, slice, map và interface, giá trị đó có một cái tên.",
    "Println lo việc ghi; người anh em này trả về văn bản đã định dạng để bạn lưu lại hoặc gửi đi.",
    "Không có ngoặc quanh điều kiện — thay vào đó là ngoặc nhọn bắt buộc. Đó là toàn bộ phong cách Go.",
    "Trong Go, `else` phải nằm cùng dòng với ngoặc nhọn đóng. Trình định dạng ép điều này, trình biên dịch cũng vậy.",
    "Go chỉ có một từ khóa vòng lặp. Ba phần là kiểu C; chỉ điều kiện là `while`; không gì cả là vô hạn.",
    "Từ khóa này trao cho bạn chỉ số và giá trị, đúng cho slice, mảng, map, chuỗi và channel.",
    "switch của Go mặc định không rơi xuống, điều đó xoá bỏ lỗi phổ biến nhất của C.",
    "Mỗi nhánh switch mở đầu bằng từ khóa này và một giá trị. Nhiều giá trị có thể dùng chung một nhánh.",
    "Nhánh này hứng mọi giá trị không khớp case nào. Nó tuỳ chọn, nhưng gần như luôn là ý hay.",
    "Nó rời `for` hoặc `switch` gần nhất ngay lập tức. Trong `select` thì nó rời select.",
    "Đừng cắt ngang vòng lặp — bỏ qua phần còn lại của vòng này và sang vòng sau.",
    "Go bỏ cơ chế rơi xuống ngầm, giữ nó lại như một từ khóa tường minh — bạn phải chủ động yêu cầu.",
    "Lời gọi được đẩy vào ngăn xếp và chạy khi hàm bao quanh trả về — kể cả khi nó panic.",
    "Mã Go thật có một dòng như thế này mỗi hai dòng. Không có lỗi nghĩa là giá trị bằng «không tồn tại».",
    "Hàm có sẵn này tạo slice với độ dài và sức chứa — cách rẻ nhất để tránh cấp phát lại liên tục.",
    "Nó trả về header slice mới, nên bạn phải gán kết quả lại. Khi hết sức chứa, nó cấp mảng lớn hơn.",
    "Hàm có sẵn này đúng cho chuỗi, slice, mảng, map và channel. Với chuỗi nó đếm byte.",
    "Độ dài là thứ bạn đọc được; sức chứa là còn lớn được bao xa trước khi cấp phát lại.",
    "Kiểu viết trước ngoặc nhọn. Kiểu slice viết bằng ngoặc vuông rỗng cộng kiểu phần tử.",
    "Kiểu map viết là `map[KeyType]ValueType`. Map là kiểu tham chiếu, phải tạo trước khi dùng.",
    "Hàm có sẵn này xoá một khoá. Xoá khoá không tồn tại là vô hại, không phải lỗi.",
    "Slice không sao chép, nó chia sẻ mảng nền. Hàm có sẵn này chép min(len(dst), len(src)) phần tử.",
    "Thư viện chuẩn sắp xếp tại chỗ. Với kiểu tuỳ biến, truyền vào một hàm `less`.",
    "Package `strings` là hộp đồ nghề cho văn bản. Hàm này dán slice lại bằng dấu phân cách.",
    "ASCII sang số nguyên: bốn chữ cái, hai kết quả. Kết quả thứ hai là lỗi buộc phải kiểm tra.",
    "Đọc một khoá không tồn tại trả về giá trị zero. Kết quả thứ hai cho biết nó có thật sự ở đó không.",
    "Kiểu tham số viết sau tên, kiểu trả về viết sau ngoặc. Đọc từ trái sang phải như một câu.",
    "Từ khóa này kết thúc hàm ngay. Go không tự động trả về biểu thức cuối cùng.",
    "Hàm Go trả về giá trị và lỗi song song. Kiểu error là interface có sẵn với đúng một phương thức.",
    "Kết quả có tên là một biến khởi tạo bằng giá trị zero; `return` trần gửi nó đi. Kiểu vẫn phải viết.",
    "Ba dấu chấm trước kiểu biến tham số thành một slice, gom mọi tham số còn lại.",
    "Hàm bên trong bắt `count` theo tham chiếu, nên biến này sống lâu hơn lời gọi ngoài.",
    "Mỗi lời gọi phải tiến về điều kiện dừng. Go không tối ưu đệ quy đuôi, đệ quy sâu là chi phí thật.",
    "Kiểu hàm viết bằng từ khóa, kiểu tham số và kiểu kết quả — giá trị của kiểu đó gọi được.",
    "Đây là cách bảo đảm dọn dẹp. Khi hàm trả về, các lời gọi bị trì hoãn chạy theo thứ tự ngược.",
    "Go từ chối biên dịch biến không dùng. Khi buộc phải bỏ qua một kết quả, ký tự này nói rõ điều đó.",
    "Hàm literal cộng ngoặc là gọi được ngay tại chỗ. Hợp cho những khối nhỏ trong phạm vi.",
    "Viết hàm package không kèm ngoặc sẽ tạo ra một giá trị truyền đi được, gọi sau.",
    "Go không có lớp, nhưng có kiểu có tên. Từ khóa này giới thiệu struct, interface hoặc bí danh.",
    "Struct nhóm các trường lại. Nó là kiểu giá trị: gán là sao chép từng trường.",
    "Trường viết tên trước, kiểu sau. Mỗi trường đều phải có kiểu, và kiểu nào cũng được.",
    "Phương thức là hàm có receiver trong ngoặc. Tên receiver theo lệ là một chữ cái ngắn.",
    "Receiver giá trị làm việc trên bản sao. Muốn sửa struct, receiver phải là con trỏ — một ký tự là đủ.",
    "Viết tên kiểu mà không viết tên trường là nhúng: struct ngoài tự có trường và phương thức của nó.",
    "Interface liệt kê chữ ký phương thức. Kiểu nào có đủ các phương thức đó là thoả — không cần khai báo.",
    "Gán vào định danh trống buộc trình biên dịch kiểm tra khế ước mà không tạo biến dùng được.",
    "Type assertion lấy giá trị cụ thể ra khỏi interface. Dạng hai kết quả không bao giờ panic.",
    "Dạng assertion đặc biệt này rẽ nhánh theo kiểu động và ràng buộc giá trị trong từng nhánh.",
    "Go không có hàm khởi tạo. Lệ là hàm tên New cộng tên kiểu, trả về con trỏ.",
    "Một phương thức là đủ để kiểu in ra đẹp: `fmt` tìm nó trước, rồi mới lùi về các trường thô.",
    "Hàm này tạo lỗi đơn giản với thông điệp cố định. Những lỗi cấp package như vậy gọi là sentinel.",
    "Nó dựng lỗi bằng chuỗi định dạng, để bạn thêm ngữ cảnh mà không làm mất lỗi gốc.",
    "Một động từ trong chuỗi định dạng sẽ bọc lỗi thay vì ép nó thành văn bản phẳng.",
    "Nó đi dọc chuỗi bọc, nên sentinel bị bọc vẫn khớp. Đừng bao giờ so sánh lỗi bằng `==`.",
    "Hàm này lấy kiểu lỗi cụ thể ra khỏi chuỗi, để bạn đọc được các trường của nó.",
    "panic mở ngăn xếp và làm sập chương trình, trừ khi được phục hồi. Hãy để nó cho lỗi của lập trình viên, không phải thất bại dự kiến.",
    "Nó chỉ có tác dụng trong hàm bị trì hoãn, và ngăn panic làm sập chương trình.",
    "Việc dọn dẹp vẫn chạy kể cả khi panic sau đó mở ngăn xếp — chính vì thế nó được trì hoãn.",
    "Kiểu nào có phương thức `Error() string` đều là lỗi. Khế ước chỉ có thế — không cần lớp cơ sở.",
    "Gần như mọi lời gọi thư viện chuẩn trả về một giá trị và một lỗi. Cả hai tới trên cùng một dòng.",
    "Nó in thông điệp và thoát với mã 1. Trong thư viện nó gần như luôn là công cụ sai; trong `main` thì thường ổn.",
    "Hàm chỉ trả về lỗi thì báo thành công bằng cách trả về «không tồn tại». Nơi gọi sẽ kiểm tra.",
    "Hai chữ cái khởi động một goroutine — một hàm chạy song song trên bộ điều phối của runtime.",
    "Channel là đường ống có kiểu. Gửi và nhận đồng bộ, điều đó khiến nó thành công cụ phối hợp chứ không chỉ là hàng đợi.",
    "Channel là kiểu tham chiếu, phải được tạo. Tham số thứ hai là kích thước bộ đệm.",
    "Mũi tên chỉ vào trong channel. Trên channel không đệm, gửi sẽ chặn cho tới khi có người nhận.",
    "Mũi tên giờ chỉ ra ngoài. Nhận sẽ chặn cho tới khi có giá trị hoặc channel bị đóng.",
    "Chỉ người gửi mới nên đóng. Người nhận sẽ thấy các giá trị còn lại, rồi một giá trị zero với `ok == false`.",
    "Nó chờ nhiều thao tác channel cùng lúc và chạy cái đầu tiên sẵn sàng.",
    "Bộ đếm cho goroutine: `Add` trước khi bắt đầu, `Done` khi kết thúc, `Wait` chặn tới khi về không.",
    "Mutex canh giữ trạng thái chia sẻ. Khoá trước khi chạm, mở khoá càng sớm càng tốt — thường bằng `defer`.",
    "Với một bộ đếm đơn lẻ, mutex là quá nặng; package `sync/atomic` làm xong bằng một chỉ thị phần cứng.",
    "Nó nhận mãi cho tới khi channel đóng, rồi dừng. Nếu không ai đóng, vòng lặp chờ mãi mãi.",
    "Trì hoãn `Done` bảo đảm bộ đếm vẫn giảm một kể cả khi goroutine panic hay trả về sớm.",
];

pub static VI_HINTS: &[&str] = &[
    "Bảy chữ cái: khai báo ở đầu mỗi tệp.",
    "Sáu chữ cái: từ khóa đứng trước chuỗi trong ngoặc kép.",
    "Bốn chữ cái: viết tắt của «function».",
    "Bảy chữ cái: Print + ln (line).",
    "Ba chữ cái: dạng khai báo đầy đủ.",
    "Hai ký tự: dấu hai chấm và dấu bằng.",
    "Năm chữ cái: anh em của var.",
    "Ba chữ cái: số nguyên có dấu cùng độ rộng với nền tảng.",
    "Sáu chữ cái: kiểu của văn bản.",
    "Bốn chữ cái: kiểu logic.",
    "Ba chữ cái: giá trị không tồn tại.",
    "Bảy chữ cái: S + printf.",
    "Hai chữ cái, theo sau là điều kiện.",
    "Bốn chữ cái đứng sau ngoặc nhọn đóng.",
    "Ba chữ cái: từ khóa vòng lặp.",
    "Năm chữ cái: từ khóa range.",
    "Sáu chữ cái: từ khóa rẽ nhánh.",
    "Bốn chữ cái: nhãn của nhánh.",
    "Bảy chữ cái: khi mọi trường hợp khác xảy ra.",
    "Năm chữ cái: đập vỡ vòng lặp.",
    "Tám chữ cái: đi tiếp vòng sau.",
    "Mười một chữ cái: fall + through.",
    "Năm chữ cái: hoãn tới lúc trả về.",
    "Ba chữ cái: không có lỗi.",
    "Bốn chữ cái: tạo slice, map hoặc channel.",
    "Sáu chữ cái: thêm vào cuối.",
    "Ba chữ cái: hàm có sẵn tính độ dài.",
    "Ba chữ cái: hàm có sẵn tính sức chứa.",
    "Năm ký tự: ngoặc vuông rỗng cộng kiểu phần tử.",
    "Ba chữ cái: từ khóa của kiểu từ điển.",
    "Sáu chữ cái: xoá một khoá.",
    "Bốn chữ cái: sao chép phần tử.",
    "Bốn chữ cái: package sắp xếp.",
    "Bốn chữ cái: dán mọi thứ lại với nhau.",
    "Bốn chữ cái: ASCII sang số nguyên.",
    "Hai chữ cái: tên quen thuộc cho giá trị logic.",
    "Bốn chữ cái: từ khóa hàm.",
    "Sáu chữ cái: trao giá trị lại.",
    "Năm chữ cái: kiểu lỗi có sẵn.",
    "Ba chữ cái: kiểu số nguyên.",
    "Ba ký tự: ba dấu chấm.",
    "Hai ký tự: tự tăng.",
    "Một ký tự: phép trừ.",
    "Bốn chữ cái: từ khóa mở đầu kiểu hàm.",
    "Năm chữ cái: trì hoãn việc đóng.",
    "Một ký tự: dấu gạch dưới.",
    "Từ khóa mở đầu hàm ẩn danh.",
    "Ba chữ cái: package định dạng.",
    "Bốn chữ cái: từ khóa khai báo.",
    "Sáu chữ cái: từ khóa của kiểu bản ghi.",
    "Sáu chữ cái: kiểu của văn bản.",
    "Bốn chữ cái, chữ đầu viết hoa: tên phương thức trong đoạn mã.",
    "Một ký tự: dấu con trỏ.",
    "Bốn chữ cái: kiểu được nhúng.",
    "Chín chữ cái: từ khóa của tập phương thức.",
    "Một ký tự: định danh bạn không bao giờ dùng.",
    "Hai ký tự: khai báo ngắn.",
    "Bốn chữ cái: từ khóa trong ngoặc.",
    "Ba chữ cái: tiền tố theo lệ.",
    "Sáu chữ cái, chữ đầu viết hoa: phương thức mà `fmt` tìm.",
    "Ba chữ cái: hàm dựng trong package errors.",
    "Sáu chữ cái: Error + f (formatted).",
    "Hai ký tự: dấu phần trăm và chữ w.",
    "Hai chữ cái: kiểm tra danh tính.",
    "Hai chữ cái: lấy kiểu ra.",
    "Năm chữ cái: gióng lên báo động không thể cứu.",
    "Bảy chữ cái: lấy lại quyền điều khiển sau panic.",
    "Năm chữ cái: từ khóa trì hoãn.",
    "Mười một chữ cái: tên kiểu trong đoạn mã.",
    "Hai ký tự: khai báo và gán.",
    "Năm chữ cái: mức cuối của log.",
    "Ba chữ cái: hoàn toàn không có lỗi.",
    "Hai chữ cái: từ khóa trước lời gọi.",
    "Bốn chữ cái: từ khóa channel.",
    "Hai ký tự: khai báo và gán.",
    "Hai ký tự: mũi tên chỉ vào channel.",
    "Hai ký tự: khai báo và gán giá trị nhận được.",
    "Năm chữ cái: niêm phong channel.",
    "Sáu chữ cái: từ khóa ghép nhiều kênh.",
    "Mười bốn ký tự: package + kiểu.",
    "Mười ký tự: package + kiểu.",
    "Tám chữ cái: Add + Int64.",
    "Năm chữ cái: đúng từ khóa như với slice.",
    "Năm chữ cái: từ khóa trì hoãn.",
];

pub static VI_CHAPTER_TITLES: &[&str] = &[
    "Những bước đầu trong hang", "Dòng sông điều khiển", "Hành trang slice",
    "Xưởng của hàm", "Đền thờ struct", "Toà án lỗi", "Tổ goroutine",
];

pub static VI_CHAPTER_DESCS: &[&str] = &[
    "package, import, func main, biến, kiểu cơ bản và giá trị zero.",
    "if có câu lệnh, for duy nhất, switch không rơi xuống, và defer.",
    "make, append, len và cap, mẫu comma-ok, copy và sort.",
    "Nhiều giá trị trả về, kết quả có tên, tham số biến thiên, closure, defer và hàm hạng nhất.",
    "type, struct, phương thức, receiver con trỏ, nhúng, interface và type switch.",
    "error như một giá trị, errors.New, bọc bằng %w, errors.Is và As, panic và recover.",
    "go, channel, select, WaitGroup, Mutex, và những lỗi mà trình dò đua tranh yêu thích.",
];

pub static VI_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "🐹: «Go biên dịch cả chương trình trước khi chạy, nên mọi lỗi bị bắt từ sớm. Nó còn mắng bạn vì biến không dùng.»",
    "🐹: «Go chỉ có một từ khóa vòng lặp mà làm được việc của ba. Học hình dạng của nó, bạn sẽ không muốn while nữa.»",
    "🐹: «Slice là một header nhỏ: con trỏ, độ dài, sức chứa. Hiểu ba con số đó, append sẽ không còn làm bạn bất ngờ.»",
    "🐹: «Hàm Go trả về nhiều giá trị một lúc — lỗi đi lại theo cách đó mà không cần ngoại lệ.»",
    "🐹: «Go không có lớp. Nó có struct và phương thức, interface được thoả ngầm — không có từ khóa implements.»",
    "🐹: «Trong Go, lỗi là giá trị bạn trả về, không phải ngoại lệ bạn ném. Một quyết định đó định hình mọi API bạn viết.»",
    "🐹: «goroutine rất rẻ, nên bạn buộc phải nghĩ rõ dữ liệu thuộc về ai. Channel lo chuyển giao, mutex lo canh giữ.»",
];

pub static VI_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "🐹✨: «Build thành công. Hang ấm, chuột đồng hài lòng.»",
    "🐹✨: «Mọi nhánh đều rõ ràng, không gì rò ra ngoài phạm vi.»",
    "🐹✨: «Không cấp phát lại bất ngờ, không mảng nền chia sẻ. Hành trang gọn gàng.»",
    "🐹✨: «Chữ ký sạch, dọn dẹp được trì hoãn, không quên lệnh return nào.»",
    "🐹✨: «Đền thờ đứng trên sự kết hợp, mọi interface được thoả bằng hành vi chứ không bằng khai báo.»",
    "🐹✨: «Bế mạc: lỗi đã được bọc, kiểm tra và xử lý.»",
    "🐹✨: «Không deadlock, không đua tranh, mọi goroutine đều có lời giải trình. Tổ ong rì rầm.»",
];

// ---------------------------------------------------------------------------
// Japanese (ja) tables — parallel arrays indexed by `number - 1`.
// ---------------------------------------------------------------------------

pub static JA_TITLES: &[&str] = &[
    "すべてのファイルには居場所がある",
    "道具を借りる",
    "入口",
    "ターミナルに語る",
    "明示的な宣言",
    "短い宣言",
    "決して変わらない値",
    "既定の整数",
    "不変のテキスト",
    "真か偽か、それだけ",
    "ゼロのポインタ",
    "文字列を組み立てる",
    "最初の分岐",
    "もう一方の岸",
    "ただひとつのループ",
    "コレクションを歩く",
    "多くの扉、ひとつの鍵",
    "扉に名を与える",
    "どれにも当てはまらないとき",
    "ループを離れる",
    "石をひとつ飛ばす",
    "意図した落下",
    "確実に、あとで",
    "Go で最もよく見る一行",
    "場所を確保する",
    "スライスを伸ばす",
    "どれくらいの長さ？",
    "あとどれだけ入る？",
    "一行のスライス",
    "ラベルの付いた棚",
    "ラベルを外す",
    "意図してコピーする",
    "順に並べる",
    "糸を織る",
    "テキストを数値に",
    "その鍵はあった？",
    "呪文に名を与える",
    "結果を返す",
    "同時に2つの結果",
    "結果に名を与える",
    "いくつでも引数を",
    "覚えている関数",
    "鏡の中の鏡",
    "変数の中の関数",
    "扉を閉じる",
    "それは要らない",
    "いますぐ実行する",
    "呼ばない関数",
    "新しい形に名を与える",
    "設計図",
    "フィールドに型を与える",
    "自分自身の振る舞い",
    "元を変える",
    "王家の血筋",
    "振る舞いの契約",
    "コンパイル時に証明する",
    "本当にその型？",
    "ひとつの switch、多くの形",
    "誕生の儀式",
    "自己紹介の仕方",
    "まっさらなエラー",
    "文脈を持つエラー",
    "原因を保つ",
    "これかな？",
    "詳細をください",
    "警報を鳴らす",
    "落下を受け止める",
    "何があっても閉じる",
    "自分の一族",
    "ディスクから2つの結果",
    "最後の言葉",
    "便りがないのは良い便り",
    "2枚の硬貨でひとつのスレッド",
    "ゴルーチンのあいだの管",
    "管を作る",
    "値を送る",
    "値を受け取る",
    "管を封じる",
    "準備できたもの",
    "チームを待つ",
    "一度にひとつ",
    "ひと命令、ロックなし",
    "管を空にする",
    "必ず報告を",
];

pub static JA_CONCEPTS: &[&str] = &[
    "パッケージ",
    "インポート",
    "関数と main",
    "fmt.Println",
    "型付きの var",
    ":= による型推論",
    "定数",
    "整数型",
    "文字列",
    "真偽値",
    "nil とゼロ値",
    "書式付き文字列",
    "括弧なしの条件分岐",
    "else の枝",
    "3部構成の for",
    "スライスとマップの range",
    "switch",
    "case 節",
    "default の枝",
    "break",
    "continue",
    "明示的な fallthrough",
    "遅延呼び出し",
    "エラー確認の作法",
    "スライスの make",
    "append",
    "len",
    "cap",
    "複合リテラル",
    "マップ",
    "delete",
    "copy",
    "並べ替え",
    "strings.Join",
    "strconv.Atoi",
    "カンマ ok の作法",
    "関数宣言",
    "戻り値",
    "複数の戻り値",
    "名前付き戻り値",
    "可変長引数",
    "クロージャ",
    "再帰",
    "関数型",
    "後片付けの defer",
    "ブランク識別子",
    "無名関数",
    "メソッド値",
    "型宣言",
    "構造体",
    "構造体のフィールド",
    "メソッド",
    "ポインタレシーバ",
    "埋め込み",
    "インターフェース",
    "インターフェース充足の確認",
    "型アサーション",
    "型スイッチ",
    "コンストラクタ関数",
    "Stringer インターフェース",
    "センチネルエラー",
    "書式付きエラー",
    "エラーのラップ",
    "errors.Is",
    "errors.As",
    "panic",
    "recover",
    "遅延の後片付け",
    "独自のエラー型",
    "(値, エラー) の作法",
    "log.Fatal",
    "nil を返す",
    "ゴルーチン",
    "チャネル",
    "チャネルの作成",
    "チャネルへの送信",
    "チャネルからの受信",
    "チャネルを閉じる",
    "select",
    "sync.WaitGroup",
    "相互排除",
    "アトミック操作",
    "チャネルの range",
    "defer wg.Done()",
];

pub static JA_LORES: &[&str] = &[
    "Go のファイルは何より先にパッケージを宣言します。package main は特別で、実行ファイルを生みます。",
    "Go は小さな言語と大きな標準ライブラリを持ちます。パッケージの外にあるものは明示的にインポートします。",
    "プログラムは package main の main から始まります。それを宣言するキーワードは4文字で、すべての関数に使います。",
    "fmt パッケージは整形して出力します。この関数は引数のあいだに空白を入れ、末尾に改行を加えます。",
    "このキーワードはパッケージレベルを含むどこでも使え、型を明示できます。",
    "関数の中では宣言と代入を一度に行い、型はコンパイラに推論させられます。",
    "定数はコンパイル時の値です。型付きと型なしがあり、型なしは文脈に合わせて適応します。",
    "Go にはサイズ付きの整数がありますが、数えたり添字に使うのに自然なものがひとつあります。",
    "Go の文字列は不変のバイト列で、通常は UTF-8 です。len は文字数ではなくバイト数を数えます。",
    "Go は数値や文字列を真偽値に変換しません。条件は本物の真偽値でなければなりません。",
    "Go のすべての変数はゼロ値から始まります。ポインタ、スライス、マップ、インターフェースではその値に名前があります。",
    "Println は書き出します。この兄弟は整形したテキストを返すので、保存したり送ったりできます。",
    "条件を丸括弧で囲みません。代わりに波括弧が必須です。これが Go の流儀そのものです。",
    "Go では else は閉じ波括弧と同じ行に置かねばなりません。フォーマッタもコンパイラもそれを強制します。",
    "Go のループキーワードはひとつ。3部なら C 風、条件だけなら while、単独なら無限ループです。",
    "このキーワードは添字と値を与え、スライス、配列、マップ、文字列、チャネルで使えます。",
    "Go の switch は既定でフォールスルーしないので、C で最もよくあるバグが消えます。",
    "switch の各枝はこのキーワードと値で始まります。複数の値をひとつの枝に並べられます。",
    "この枝はどの case にも当てはまらなかったすべての値を受け止めます。任意ですが、ほぼ常に良い考えです。",
    "最も近い for か switch を即座に抜けます。select の中では select を抜けます。",
    "ループを壊さず、この反復の残りを飛ばして次へ進みます。",
    "Go は暗黙のフォールスルーを廃し、明示的なキーワードとして残しました。自分で求めなければ起こりません。",
    "呼び出しはスタックに積まれ、囲む関数が戻るときに走ります。panic のときでも。",
    "実際の Go では一行おきにこれが現れます。エラーなしは、値が「存在しない」と等しいことを意味します。",
    "この組み込み関数は長さと容量を持つスライスを作ります。再割り当てを避ける最も安い方法です。",
    "新しいスライスヘッダを返すので、結果を必ず代入し直します。容量が尽きるとより大きな配列を確保します。",
    "この組み込み関数は文字列、スライス、配列、マップ、チャネルで使えます。文字列ではバイト数を数えます。",
    "長さは読める範囲、容量は再割り当てなしで伸ばせる範囲です。",
    "型は波括弧の前に置きます。スライス型は空の角括弧と要素型で書きます。",
    "マップ型は map[キー型]値型 と書きます。マップは参照型で、使う前に作る必要があります。",
    "この組み込み関数はキーを取り除きます。存在しないキーの削除は無操作で、エラーではありません。",
    "スライスはコピーせず、背後の配列を共有します。この組み込み関数は min(len(dst), len(src)) 個をコピーします。",
    "標準ライブラリはその場で並べ替えます。独自の型には less 関数を渡します。",
    "strings パッケージはテキストの道具箱です。この関数は区切り文字でスライスを貼り合わせます。",
    "ASCII から整数へ。4文字で結果は2つ。2番目は必ず確認するエラーです。",
    "存在しないキーを読むとゼロ値が返ります。2番目の結果が、本当にあったかを教えます。",
    "引数の型は名前のあと、戻り値の型は括弧のあとに来ます。文のように左から右へ読めます。",
    "このキーワードは関数を即座に終えます。Go には最後の式を暗黙に返す仕組みはありません。",
    "Go の関数は値とエラーを並べて返します。error 型はメソッドをひとつ持つ組み込みインターフェースです。",
    "名前付きの結果はゼロ値で初期化された変数で、裸の return がそれを返します。型はやはり書く必要があります。",
    "型の前に3つの点を置くと、その引数は残りすべてを集めるスライスになります。",
    "内側の関数は count を参照で捕まえるので、変数は外側の呼び出しより長く生きます。",
    "各呼び出しは基底条件へ近づかねばなりません。Go に末尾呼び出し最適化はないので、深い再帰は実際のコストです。",
    "関数型はキーワード、引数の型、結果の型で書きます。その型の値は呼び出せます。",
    "後片付けを保証する定番の方法です。遅延呼び出しは関数が戻るとき逆順に走ります。",
    "Go は未使用の変数をコンパイルしません。結果を無視したいとき、この1文字が明示します。",
    "関数リテラルは括弧を足せばその場で呼べます。小さなスコープの塊に便利です。",
    "パッケージ関数を括弧なしで名指しすると、渡してあとで呼べる値になります。",
    "Go にクラスはありませんが、名前付きの型があります。このキーワードが構造体、インターフェース、別名を導入します。",
    "構造体はフィールドをまとめます。値型なので、代入はすべてのフィールドをコピーします。",
    "フィールドは名前が先、型が後です。すべてのフィールドに型が必要で、どんな型でもかまいません。",
    "メソッドは括弧内にレシーバを持つ関数です。レシーバ名は慣習的に短い1文字です。",
    "値レシーバはコピーを扱います。構造体を変更するにはレシーバがポインタである必要があり、1文字でそれができます。",
    "フィールド名なしで型名を書くと埋め込みになり、外側の構造体はそのフィールドとメソッドを自動で得ます。",
    "インターフェースはメソッドの署名を並べます。そのメソッドを持つ型は宣言なしで満たします。",
    "ブランク識別子へ代入すると、使える変数を作らずにコンパイラへ契約を検証させられます。",
    "型アサーションはインターフェースから具体的な値を取り出します。2結果の形なら panic しません。",
    "この特別なアサーション形式は動的な型で分岐し、各枝で値を束縛します。",
    "Go にコンストラクタはありません。慣習は New + 型名の関数で、ポインタを返します。",
    "メソッドひとつで型はきれいに表示されます。fmt は生のフィールドに落ちる前にそれを探します。",
    "この関数は固定メッセージの単純なエラーを作ります。パッケージレベルのものはセンチネルエラーと呼ばれます。",
    "書式文字列でエラーを組み立てるので、元を失わずに文脈を足せます。",
    "書式文字列の1つの動詞が、エラーをテキストに潰さず包みます。",
    "ラップの連鎖を辿るので、包まれたセンチネルも一致します。エラーを == で比べてはいけません。",
    "この関数は連鎖から具体的なエラー型を取り出すので、そのフィールドを読めます。",
    "panic はスタックを巻き戻し、recover されなければクラッシュします。想定内の失敗ではなく、プログラマの誤りに取っておきましょう。",
    "遅延関数の中だけで働き、panic がプログラムを落とすのを止めます。",
    "あとで panic が関数を巻き戻しても後片付けは走ります。だからこそ遅延させるのです。",
    "Error() string メソッドを持つ型はどれもエラーです。契約はそれだけ。基底クラスは要りません。",
    "標準ライブラリのほぼすべての呼び出しは値とエラーを返します。どちらも同じ行で受け取ります。",
    "メッセージを出力してステータス1で終了します。ライブラリではほぼ常に間違いで、main ではたいてい問題ありません。",
    "エラーだけを返す関数は、存在しない値を返して成功を伝えます。呼び出し側が確認します。",
    "2文字でゴルーチンが始まります。ランタイムのスケジューラ上で並行に走る関数です。",
    "チャネルは型付きの管です。送受信が同期するので、単なる待ち行列ではなく調整の道具になります。",
    "チャネルは参照型で、必ず作る必要があります。第2引数はバッファの大きさです。",
    "矢印はチャネルの内側を指します。バッファなしのチャネルでは、誰かが受信するまで送信はブロックします。",
    "矢印はチャネルの外側を指します。値が来るかチャネルが閉じるまで受信はブロックします。",
    "閉じるのは送信側だけです。受信側は残りの値を受け取り、その後は ok == false のゼロ値を見ます。",
    "複数のチャネル操作を同時に待ち、進められる最初のものを実行します。",
    "ゴルーチンのカウンタ。始める前に Add、終わったら Done、ゼロまで待つ Wait。",
    "ミューテックスは共有状態を守ります。触る前にロックし、できるだけ早く解除します。ふつうは defer で。",
    "単一のカウンタにミューテックスは過剰です。sync/atomic パッケージならハードウェア命令ひとつで済みます。",
    "チャネルが閉じるまで受信し、その後止まります。誰も閉じなければループは永遠に待ちます。",
    "Done を遅延させれば、ゴルーチンが panic しても早期 return してもカウンタが減ることが保証されます。",
];

pub static JA_HINTS: &[&str] = &[
    "7文字。すべてのファイルの先頭にある宣言。",
    "6文字。\"fmt\" の前にあるキーワード。",
    "4文字。「function」の略。",
    "7文字。Print + ln（line）。",
    "3文字。宣言の長い形。",
    "2文字。コロンとイコール。",
    "5文字。var の兄弟。",
    "3文字。プラットフォーム依存の符号付き整数。",
    "6文字。テキストの型。",
    "4文字。真偽値の型。",
    "3文字。存在しない値。",
    "7文字。S + printf。",
    "2文字のあとに条件。",
    "閉じ波括弧のあとの4文字。",
    "3文字。ループのキーワード。",
    "5文字。range キーワード。",
    "6文字。分岐のキーワード。",
    "4文字。枝のラベル。",
    "7文字。そうでない場合に起こること。",
    "5文字。ループを砕きます。",
    "8文字。次のものへ進む。",
    "11文字。fall + through。",
    "5文字。return まで先延ばしにします。",
    "3文字。エラーなし。",
    "4文字。スライス、マップ、チャネルを作ります。",
    "6文字。末尾に足します。",
    "3文字。長さの組み込み関数。",
    "3文字。容量の組み込み関数。",
    "5文字。空の角括弧と要素型。",
    "3文字。辞書型のキーワード。",
    "6文字。キーを取り除きます。",
    "4文字。要素を複製します。",
    "4文字。並べ替えのパッケージ。",
    "4文字。組み合わせます。",
    "4文字。ASCII to integer。",
    "2文字。真偽値の慣習的な名前。",
    "4文字。関数のキーワード。",
    "6文字。値を返します。",
    "5文字。組み込みの error 型。",
    "3文字。整数型。",
    "3文字。3つの点。",
    "2文字。インクリメント。",
    "1文字。減算。",
    "4文字。関数型を始めるキーワード。",
    "5文字。閉じるのを先延ばしにします。",
    "1文字。アンダースコア。",
    "無名関数を始めるキーワード。",
    "3文字。整形のパッケージ。",
    "4文字。宣言のキーワード。",
    "6文字。レコード型のキーワード。",
    "6文字。テキストの型。",
    "4文字、大文字始まり。例のメソッド名。",
    "1文字。ポインタの印。",
    "4文字。埋め込まれた型。",
    "9文字。メソッド集合のキーワード。",
    "1文字。決して使わない識別子。",
    "2文字。短い宣言。",
    "4文字。括弧の中のキーワード。",
    "3文字。慣習的な接頭辞。",
    "6文字、大文字始まり。fmt が探すメソッド。",
    "3文字。errors パッケージのコンストラクタ。",
    "6文字。Error + f（formatted）。",
    "2文字。パーセントと w。",
    "2文字。同一性の確認。",
    "2文字。型の取り出し。",
    "5文字。取り返しのつかない警報を上げます。",
    "7文字。panic のあと制御を取り戻します。",
    "5文字。先延ばしのキーワード。",
    "11文字。例の型名。",
    "2文字。宣言して代入。",
    "5文字。最後のログレベル。",
    "3文字。エラーがまったくない。",
    "2文字。呼び出しの前のキーワード。",
    "4文字。チャネルのキーワード。",
    "2文字。宣言して代入。",
    "2文字。チャネルへ向かう矢印。",
    "2文字。受け取った値を宣言して代入。",
    "5文字。チャネルを封じます。",
    "6文字。多重化のキーワード。",
    "14文字。パッケージ + 型。",
    "10文字。パッケージ + 型。",
    "8文字。Add + Int64。",
    "5文字。スライスで使うのと同じキーワード。",
    "5文字。先延ばしのキーワード。",
];

pub static JA_CHAPTER_TITLES: &[&str] = &[
    "巣穴の最初の一歩",
    "制御の流れの川",
    "スライスの革袋",
    "関数の工房",
    "構造体の神殿",
    "エラーの法廷",
    "ゴルーチンの巣穴",
];

pub static JA_CHAPTER_DESCS: &[&str] = &[
    "package、import、func main、変数、基本型、ゼロ値。",
    "文付きの if、ただひとつの for、フォールスルーしない switch、そして defer。",
    "make、append、len と cap、カンマ ok の作法のマップ、copy、sort。",
    "複数の戻り値、名前付き結果、可変長引数、クロージャ、defer、第一級関数。",
    "type、struct、メソッド、ポインタレシーバ、埋め込み、インターフェース、型スイッチ。",
    "値としての error、errors.New、%w によるラップ、errors.Is と As、panic と recover。",
    "go、チャネル、select、WaitGroup、Mutex、そしてレース検出器が好む間違い。",
];

pub static JA_CHAPTER_MASCOT_INITIAL: &[&str] = &[
    "🐹：「Go は実行前にプログラム全体をコンパイルするので、誤りは早く捕まります。未使用の変数も叱られます。」",
    "🐹：「Go のループキーワードはひとつで、3つの働きをします。その形を覚えれば while が恋しくなりません。」",
    "🐹：「スライスは小さなヘッダです。ポインタ、長さ、容量。この3つを理解すれば append は驚かせなくなります。」",
    "🐹：「Go の関数は複数の値を一度に返せます。例外なしでエラーを運ぶ方法がこれです。」",
    "🐹：「Go にクラスはありません。構造体とメソッドがあり、インターフェースは暗黙に満たされます。implements キーワードはありません。」",
    "🐹：「Go ではエラーは投げる例外ではなく、返す値です。そのひとつの決定が、書くすべての API を形づくります。」",
    "🐹：「ゴルーチンは安いからこそ、誰がデータを所有するかを考えねばなりません。チャネルは渡し、ミューテックスは守ります。」",
];

pub static JA_CHAPTER_MASCOT_SUCCESS: &[&str] = &[
    "🐹✨：「ビルド成功。巣穴は暖かく、Gopher も満足です。」",
    "🐹✨：「すべての分岐が説明され、スコープの外へ漏れたものはありません。」",
    "🐹✨：「再割り当ての驚きも、共有された配列もなし。整った革袋。」",
    "🐹✨：「きれいな署名、遅延の後片付け、忘れた return なし。」",
    "🐹✨：「神殿は合成の上に立ち、すべてのインターフェースは宣言ではなく振る舞いで満たされます。」",
    "🐹✨：「事件は却下。エラーは包まれ、調べられ、処理されました。」",
    "🐹✨：「デッドロックなし、レースなし、すべてのゴルーチンが説明済み。巣穴は賑わっています。」",
];
