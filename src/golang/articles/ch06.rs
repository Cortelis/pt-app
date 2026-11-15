//! Chapter 6 — Court of Errors (error values, wrapping, panic).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "errors",
        lang: "en",
        title: "Court of Errors: Values, Wrapping and the Case Against Exceptions",
        paragraphs: &[
            r#"<p>Go treats failure as a normal result. A function that can fail returns an error as its last value, and the caller decides what to do. There is no `try`, no `catch`, no stack unwinding for expected problems — and that is a deliberate trade: more lines at the call site, far fewer surprises at a distance.</p>"#,
            r#"<h3>error is an interface</h3>"#,
            r#"<p>The built-in <code class="tp">error</code> type is an interface with a single method: <code class="tp">Error() string</code>. Anything implementing it is an error. That is the whole contract, which is why custom error types are cheap.</p>"#,
            r#"<pre><code>type GardenError struct{ Plot int }

func (e GardenError) Error() string {
    return fmt.Sprintf("plot %d is already taken", e.Plot)
}

var err error = GardenError{Plot: 7}
fmt.Println(err)                 // plot 7 is already taken
</code></pre>"#,
            r#"<p>A nil error means success. The idiom is always the same: call, check, return early. The repetition is the point — every failure path is visible in the code that can fail.</p>"#,
            r#"<h3>Sentinel errors</h3>"#,
            r#"<p>A sentinel error is a package-level value used for comparison. <code class="tp">io.EOF</code> and <code class="tp">sql.ErrNoRows</code> are the famous ones: callers can recognise a specific condition without parsing a message.</p>"#,
            r#"<pre><code>var ErrClosed = errors.New("the gate is closed")

func open(gate string) error {
    if gate == "closed" {
        return ErrClosed
    }
    return nil
}

if err := open("closed"); errors.Is(err, ErrClosed) {
    fmt.Println("gate is closed")
}
</code></pre>"#,
            r#"<p>Sentinel errors work best when the condition is part of the package's contract. For everything else, wrapping gives more context and keeps the chain inspectable.</p>"#,
            r#"<h3>Wrapping with %w</h3>"#,
            r#"<p><code class="tp">fmt.Errorf</code> with the <code class="tp">%w</code> verb wraps an error: the message gains context and the original stays reachable. Without <code class="tp">%w</code> you are formatting a string and losing the chain.</p>"#,
            r#"<pre><code>func load(path string) error {
    data, err := os.ReadFile(path)
    if err != nil {
        return fmt.Errorf("load %s: %w", path, err)
    }
    _ = data
    return nil
}
</code></pre>"#,
            r#"<p>The resulting message reads like a path: «load notes.txt: open notes.txt: no such file or directory». The chain is what <code class="tp">errors.Is</code> and <code class="tp">errors.As</code> walk, so a wrapped sentinel still matches.</p>"#,
            r#"<pre><code>err := load("notes.txt")

if errors.Is(err, fs.ErrNotExist) {
    fmt.Println("no such file")
}

var pathErr *fs.PathError
if errors.As(err, &amp;pathErr) {
    fmt.Println("path:", pathErr.Path)
}
</code></pre>"#,
            r#"<p><code class="tp">Is</code> compares by identity through the chain; <code class="tp">As</code> extracts a concrete type. Never compare errors with <code class="tp">==</code> unless you know there is no wrapping — the comparison silently fails for wrapped values.</p>"#,
            r#"<h3>panic and recover</h3>"#,
            r#"<p>A panic unwinds the stack, running deferred calls, and crashes unless something recovers. It is for programmer errors and impossible states — an index out of range, a nil map write, a broken invariant — not for «file not found».</p>"#,
            r#"<pre><code>func mustPositive(n int) int {
    if n &lt;= 0 {
        panic("n must be positive")
    }
    return n
}

func safe() (err error) {
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("recovered: %v", r)
        }
    }()
    mustPositive(-1)
    return nil
}
</code></pre>"#,
            r#"<p>Recovery belongs at the boundary of a goroutine or an HTTP handler, where a crash would take down more than one request. Recovering in the middle of business logic hides bugs instead of handling them.</p>"#,
            r#"<h3>Custom errors with data</h3>"#,
            r#"<p>When the caller needs details, define a type with fields and implement <code class="tp">Error()</code>. Then <code class="tp">errors.As</code> gives access to the data without string parsing.</p>"#,
            r#"<pre><code>type ValidationError struct {
    Field string
    Value any
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("%s has an invalid value: %v", e.Field, e.Value)
}

var vErr ValidationError
if errors.As(err, &amp;vErr) {
    fmt.Println("bad field:", vErr.Field)
}
</code></pre>"#,
            r#"<p>A common pattern is a base error type with an <code class="tp">Unwrap() error</code> method, so a whole family of errors can be matched with <code class="tp">errors.Is</code> while still carrying specific data.</p>"#,
            r#"<h3>The discipline</h3>"#,
            r#"<p>Three habits make error handling pleasant instead of noisy. Handle the error where you have enough context to act; otherwise wrap it and return. Never log and return — that produces duplicate noise. And make messages lowercase, without trailing punctuation, because they will be concatenated into longer chains.</p>"#,
            r#"<pre><code>// good: context added, chain preserved
return fmt.Errorf("decoding bag: %w", err)

// bad: logged and returned — the caller will log it again
log.Println(err)
return err
</code></pre>"#,
            r#"<p>The court is not adversarial. Errors are values, they travel openly, and every caller sees them. That is more typing than an exception and less guessing than a stack trace — the trade Go deliberately chose.</p>"#,
        ],
    },
    Article {
        chapter_id: "errors",
        lang: "ru",
        title: "Суд ошибок: значения, обёртки и доводы против исключений",
        paragraphs: &[
            r#"<p>Go относится к сбою как к обычному результату. Функция, которая может упасть, возвращает ошибку последним значением, и вызывающий решает, что делать. Нет `try`, нет `catch`, нет раскрутки стека для ожидаемых проблем — и это осознанная сделка: больше строк в месте вызова, куда меньше сюрпризов на расстоянии.</p>"#,
            r#"<h3>error — это интерфейс</h3>"#,
            r#"<p>Встроенный тип <code class="tp">error</code> — интерфейс с одним методом: <code class="tp">Error() string</code>. Всё, что его реализует, является ошибкой. Вот весь контракт, поэтому свои типы ошибок дешевы.</p>"#,
            r#"<pre><code>type GardenError struct{ Plot int }

func (e GardenError) Error() string {
    return fmt.Sprintf("plot %d is already taken", e.Plot)
}

var err error = GardenError{Plot: 7}
fmt.Println(err)                 // plot 7 is already taken
</code></pre>"#,
            r#"<p>nil-ошибка означает успех. Идиома всегда одна: вызвать, проверить, вернуться рано. Повторение и есть смысл — каждый путь сбоя виден в коде, который может упасть.</p>"#,
            r#"<h3>Сентинельные ошибки</h3>"#,
            r#"<p>Сентинельная ошибка — значение уровня пакета для сравнения. <code class="tp">io.EOF</code> и <code class="tp">sql.ErrNoRows</code> знамениты: вызывающий узнаёт конкретное условие, не разбирая сообщение.</p>"#,
            r#"<pre><code>var ErrClosed = errors.New("the gate is closed")

func open(gate string) error {
    if gate == "closed" {
        return ErrClosed
    }
    return nil
}

if err := open("closed"); errors.Is(err, ErrClosed) {
    fmt.Println("gate is closed")
}
</code></pre>"#,
            r#"<p>Сентинельные ошибки лучше всего работают, когда условие — часть контракта пакета. Для всего остального обёртка даёт больше контекста и сохраняет цепочку проверяемой.</p>"#,
            r#"<h3>Обёртка через %w</h3>"#,
            r#"<p><code class="tp">fmt.Errorf</code> с глаголом <code class="tp">%w</code> оборачивает ошибку: сообщение получает контекст, а оригинал остаётся достижимым. Без <code class="tp">%w</code> ты форматируешь строку и теряешь цепочку.</p>"#,
            r#"<pre><code>func load(path string) error {
    data, err := os.ReadFile(path)
    if err != nil {
        return fmt.Errorf("load %s: %w", path, err)
    }
    _ = data
    return nil
}
</code></pre>"#,
            r#"<p>Итоговое сообщение читается как путь: «load notes.txt: open notes.txt: no such file or directory». Цепочку проходят <code class="tp">errors.Is</code> и <code class="tp">errors.As</code>, поэтому обёрнутая сентинельная ошибка всё равно совпадает.</p>"#,
            r#"<pre><code>err := load("notes.txt")

if errors.Is(err, fs.ErrNotExist) {
    fmt.Println("no such file")
}

var pathErr *fs.PathError
if errors.As(err, &amp;pathErr) {
    fmt.Println("path:", pathErr.Path)
}
</code></pre>"#,
            r#"<p><code class="tp">Is</code> сравнивает по идентичности вдоль цепочки; <code class="tp">As</code> извлекает конкретный тип. Никогда не сравнивай ошибки через <code class="tp">==</code>, если не уверен, что обёрток нет — сравнение молча не сработает для обёрнутых значений.</p>"#,
            r#"<h3>panic и recover</h3>"#,
            r#"<p>Паника раскручивает стек, выполняя отложенные вызовы, и роняет программу, если никто не восстановит. Она для ошибок программиста и невозможных состояний — выход за границы, запись в nil-словарь, нарушенный инвариант, — а не для «файл не найден».</p>"#,
            r#"<pre><code>func mustPositive(n int) int {
    if n &lt;= 0 {
        panic("n must be positive")
    }
    return n
}

func safe() (err error) {
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("recovered: %v", r)
        }
    }()
    mustPositive(-1)
    return nil
}
</code></pre>"#,
            r#"<p>Восстановление уместно на границе горутины или HTTP-обработчика, где падение унесёт больше одного запроса. Восстановление в середине бизнес-логики прячет баги вместо того, чтобы их обрабатывать.</p>"#,
            r#"<h3>Свои ошибки с данными</h3>"#,
            r#"<p>Когда вызывающему нужны подробности, определи тип с полями и реализуй <code class="tp">Error()</code>. Тогда <code class="tp">errors.As</code> даёт доступ к данным без разбора строк.</p>"#,
            r#"<pre><code>type ValidationError struct {
    Field string
    Value any
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("%s has an invalid value: %v", e.Field, e.Value)
}

var vErr ValidationError
if errors.As(err, &amp;vErr) {
    fmt.Println("bad field:", vErr.Field)
}
</code></pre>"#,
            r#"<p>Частый шаблон — базовый тип ошибки с методом <code class="tp">Unwrap() error</code>, чтобы целое семейство ошибок совпадало через <code class="tp">errors.Is</code> и при этом несло конкретные данные.</p>"#,
            r#"<h3>Дисциплина</h3>"#,
            r#"<p>Три привычки делают обработку ошибок приятной, а не шумной. Обрабатывай там, где хватает контекста действовать; иначе оберни и верни. Никогда не логируй и не возвращай одновременно — это даёт двойной шум. И пиши сообщения со строчной буквы, без точки в конце: их будут склеивать в длинные цепочки.</p>"#,
            r#"<pre><code>// хорошо: контекст добавлен, цепочка сохранена
return fmt.Errorf("decoding bag: %w", err)

// плохо: залогировано и возвращено — вызывающий залогирует снова
log.Println(err)
return err
</code></pre>"#,
            r#"<p>Суд не состязательный. Ошибки — значения, они путешествуют открыто, и каждый вызывающий их видит. Это больше печати, чем исключение, и меньше догадок, чем стектрейс, — сделка, которую Go выбрал осознанно.</p>"#,
        ],
    },
    Article {
        chapter_id: "errors",
        lang: "ko",
        title: "오류의 법정: 값, 감싸기, 예외에 반대하는 이유",
        paragraphs: &[
            r#"<p>Go는 실패를 평범한 결과로 취급합니다. 실패할 수 있는 함수는 오류를 마지막 값으로 반환하고 호출자가 무엇을 할지 정해요. `try`도 `catch`도, 예상된 문제를 위한 스택 풀기도 없습니다. 의도된 거래죠. 호출 지점의 줄은 늘고, 멀리서 오는 놀라움은 크게 줄어듭니다.</p>"#,
            r#"<h3>error는 인터페이스다</h3>"#,
            r#"<p>내장 <code class="tp">error</code> 타입은 메서드 하나짜리 인터페이스입니다. <code class="tp">Error() string</code>이죠. 그것을 구현한 무엇이든 오류예요. 계약이 이게 전부라 사용자 정의 오류 타입이 쌉니다.</p>"#,
            r#"<pre><code>type GardenError struct{ Plot int }

func (e GardenError) Error() string {
    return fmt.Sprintf("plot %d is already taken", e.Plot)
}

var err error = GardenError{Plot: 7}
fmt.Println(err)                 // plot 7 is already taken
</code></pre>"#,
            r#"<p>nil 오류는 성공을 뜻합니다. 관용구는 늘 같아요. 호출하고, 확인하고, 일찍 반환하세요. 반복이 요점입니다. 실패 경로마다 실패할 수 있는 코드에 보입니다.</p>"#,
            r#"<h3>센티널 오류</h3>"#,
            r#"<p>센티널 오류는 비교에 쓰는 패키지 수준 값입니다. <code class="tp">io.EOF</code>와 <code class="tp">sql.ErrNoRows</code>가 유명하죠. 호출자가 메시지를 파싱하지 않고 특정 조건을 알아볼 수 있어요.</p>"#,
            r#"<pre><code>var ErrClosed = errors.New("the gate is closed")

func open(gate string) error {
    if gate == "closed" {
        return ErrClosed
    }
    return nil
}

if err := open("closed"); errors.Is(err, ErrClosed) {
    fmt.Println("gate is closed")
}
</code></pre>"#,
            r#"<p>센티널 오류는 조건이 패키지 계약의 일부일 때 가장 잘 동작합니다. 나머지에는 감싸기가 더 많은 문맥을 주고 체인을 검사 가능하게 유지해요.</p>"#,
            r#"<h3>%w로 감싸기</h3>"#,
            r#"<p><code class="tp">fmt.Errorf</code>에 <code class="tp">%w</code> 동사를 쓰면 오류를 감쌉니다. 메시지는 문맥을 얻고 원본은 도달 가능하게 남아요. <code class="tp">%w</code>가 없으면 문자열을 서식할 뿐 체인을 잃습니다.</p>"#,
            r#"<pre><code>func load(path string) error {
    data, err := os.ReadFile(path)
    if err != nil {
        return fmt.Errorf("load %s: %w", path, err)
    }
    _ = data
    return nil
}
</code></pre>"#,
            r#"<p>결과 메시지는 경로처럼 읽힙니다. 'load notes.txt: open notes.txt: no such file or directory'처럼요. 체인은 <code class="tp">errors.Is</code>와 <code class="tp">errors.As</code>가 걷고, 그래서 감싼 센티널도 여전히 일치합니다.</p>"#,
            r#"<pre><code>err := load("notes.txt")

if errors.Is(err, fs.ErrNotExist) {
    fmt.Println("no such file")
}

var pathErr *fs.PathError
if errors.As(err, &amp;pathErr) {
    fmt.Println("path:", pathErr.Path)
}
</code></pre>"#,
            r#"<p><code class="tp">Is</code>는 체인을 따라 동일성으로 비교하고, <code class="tp">As</code>는 구체 타입을 꺼냅니다. 감싸기가 없다고 확신하지 않는 한 오류를 <code class="tp">==</code>로 비교하지 마세요. 감싼 값에서는 조용히 실패합니다.</p>"#,
            r#"<h3>panic과 recover</h3>"#,
            r#"<p>패닉은 스택을 풀며 지연 호출을 실행하고, 아무도 복구하지 않으면 프로그램을 종료합니다. 프로그래머의 실수와 불가능한 상태 — 범위 초과, nil 맵 쓰기, 깨진 불변식 — 를 위한 것이지 '파일 없음'을 위한 것이 아니에요.</p>"#,
            r#"<pre><code>func mustPositive(n int) int {
    if n &lt;= 0 {
        panic("n must be positive")
    }
    return n
}

func safe() (err error) {
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("recovered: %v", r)
        }
    }()
    mustPositive(-1)
    return nil
}
</code></pre>"#,
            r#"<p>복구는 고루틴이나 HTTP 핸들러의 경계에 어울립니다. 거기서의 충돌은 요청 하나보다 많이 무너뜨리니까요. 비즈니스 로직 한가운데서 복구하면 버그를 처리하는 대신 숨기게 됩니다.</p>"#,
            r#"<h3>데이터를 가진 사용자 오류</h3>"#,
            r#"<p>호출자가 세부를 필요로 하면 필드를 가진 타입을 정의하고 <code class="tp">Error()</code>를 구현하세요. 그러면 <code class="tp">errors.As</code>가 문자열 파싱 없이 데이터에 접근하게 합니다.</p>"#,
            r#"<pre><code>type ValidationError struct {
    Field string
    Value any
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("%s has an invalid value: %v", e.Field, e.Value)
}

var vErr ValidationError
if errors.As(err, &amp;vErr) {
    fmt.Println("bad field:", vErr.Field)
}
</code></pre>"#,
            r#"<p>흔한 패턴은 <code class="tp">Unwrap() error</code> 메서드를 가진 기반 오류 타입입니다. 오류 가족 전체가 <code class="tp">errors.Is</code>로 매칭되면서 구체 데이터도 나를 수 있어요.</p>"#,
            r#"<h3>규율</h3>"#,
            r#"<p>세 가지 습관이 오류 처리를 시끄럽지 않고 즐겁게 만듭니다. 행동할 문맥이 있는 곳에서 처리하고, 아니면 감싸서 반환하세요. 로그를 남기고 반환하지 마세요. 중복 소음이 됩니다. 메시지는 소문자로 시작하고 끝에 마침표를 찍지 마세요. 더 긴 체인에 이어 붙을 테니까요.</p>"#,
            r#"<pre><code>// 좋음: 문맥 추가, 체인 보존
return fmt.Errorf("decoding bag: %w", err)

// 나쁨: 로그 후 반환 — 호출자가 또 로그를 남김
log.Println(err)
return err
</code></pre>"#,
            r#"<p>법정은 대립적이지 않습니다. 오류는 값이고, 공개적으로 이동하며, 모든 호출자가 봅니다. 예외보다 타이핑이 많고 스택 트레이스보다 추측이 적은 — Go가 의도적으로 고른 거래예요.</p>"#,
        ],
    },
];
