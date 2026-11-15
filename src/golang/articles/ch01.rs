//! Chapter 1 — First Steps in the Burrow (packages, variables, types).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "basics",
        lang: "en",
        title: "First Steps in the Burrow: Packages, Variables and Zero Values",
        paragraphs: &[
            r#"<p>Go was designed at Google to solve a specific kind of pain: large codebases, many engineers, slow builds. The result is a small language with strong opinions — one formatting style, one loop keyword, no exceptions, no classes. It compiles fast enough to feel interpreted, and it refuses to compile code that would be merely suspicious.</p>"#,
            r#"<h3>A compiled, statically typed language</h3>"#,
            r#"<p>Every Go program is compiled to a single native binary. Types are checked at compile time, unused variables and imports are errors rather than warnings, and the resulting binary has no runtime dependency to install. That combination is why Go is popular for command-line tools and network services: one file to ship, predictable performance.</p>"#,
            r#"<pre><code>package main

import "fmt"

func main() {
    fmt.Println("Hello, Ferris!")
}
</code></pre>"#,
            r#"<p>The file starts with its package. <code class="tp">package main</code> is special: it declares an executable program, and <code class="tp">func main</code> is where execution begins. Any other package name produces a library that other packages can import.</p>"#,
            r#"<h3>var, := and the shape of a declaration</h3>"#,
            r#"<p>Go reads left to right: name first, type second. <code class="kw">var</code> works everywhere and allows an explicit type; <code class="tp">:=</code> works only inside functions and infers the type from the value. Both are declarations — the difference is how much you want to spell out.</p>"#,
            r#"<pre><code>var energy int = 100      // explicit
var name = "Ferris"       // inferred, package level allowed
level := 7                // short form, functions only

energy, level = level, energy   // multiple assignment, swaps
</code></pre>"#,
            r#"<p>Multiple assignment is not a party trick: it is how functions return a value and an error side by side, and how two variables swap without a temporary. The right-hand side is evaluated before anything is assigned, so <code class="tp">a, b = b, a</code> is well defined.</p>"#,
            r#"<h3>Types and zero values</h3>"#,
            r#"<p>Go has a small set of built-in types: signed and unsigned integers of several widths, <code class="tp">float32</code>/<code class="tp">float64</code>, <code class="tp">complex</code>, <code class="tp">bool</code>, <code class="tp">string</code>, plus <code class="tp">byte</code> (an alias for <code class="tp">uint8</code>) and <code class="tp">rune</code> (an alias for <code class="tp">int32</code>, one Unicode code point).</p>"#,
            r#"<pre><code>var i int        // 0
var f float64    // 0
var s string     // ""
var b bool       // false
var p *int       // nil

fmt.Println(i, f, s, b, p)
</code></pre>"#,
            r#"<p>Every variable is initialised to its <i>zero value</i> — there is no such thing as uninitialised memory in safe Go. This is a quiet but profound design choice: a struct full of zeroes is valid, a nil slice is usable for reading and appending, and code does not need constructors just to be safe.</p>"#,
            r#"<h3>Constants and iota</h3>"#,
            r#"<p><code class="kw">const</code> declares a compile-time value. Untyped constants are more flexible than typed ones: they adapt to the context, so a constant <code class="tp">100</code> can be used as an <code class="tp">int</code>, a <code class="tp">float64</code> or a <code class="tp">byte</code> without conversion.</p>"#,
            r#"<pre><code>const Name = "Ferris"
const Pi = 3.14159

const (
    StatusIdle = iota   // 0
    StatusBusy          // 1
    StatusDone          // 2
)
</code></pre>"#,
            r#"<p><code class="tp">iota</code> is a counter that resets in every <code class="kw">const</code> block. It exists to make enumerations readable without magic numbers, and the idiom <code class="tp">StatusIdle Status = iota</code> is everywhere in real Go code.</p>"#,
            r#"<h3>Formatting is not a matter of taste</h3>"#,
            r#"<p><code class="tp">gofmt</code> rewrites your file into the one true layout: tabs for indentation, no parentheses around conditions, braces on the same line. Every Go programmer runs it, every editor runs it on save, and the result is that Go code from strangers looks familiar.</p>"#,
            r#"<pre><code>go fmt ./...
go vet ./...
go run main.go
go build -o garden .
</code></pre>"#,
            r#"<p><code class="tp">go vet</code> catches the mistakes the compiler tolerates: a <code class="tp">Printf</code> with the wrong verb, a self-assignment, a lost cancel function. Together with the formatter it forms a minimal, universally agreed toolchain — no configuration files, no debates.</p>"#,
            r#"<h3>Strings are bytes, runes are characters</h3>"#,
            r#"<p>A Go string is an immutable byte slice, conventionally UTF-8. <code class="tp">len</code> counts bytes; <code class="tp">range</code> decodes runes. For ASCII the two agree, which is exactly why the difference bites later.</p>"#,
            r#"<pre><code>s := "🦀"
fmt.Println(len(s))          // 4 bytes
for i, r := range s {
    fmt.Println(i, r)        // 0 129408
}

fmt.Println(string([]rune(s)[0])) // the crab
</code></pre>"#,
            r#"<p>Indexing a string gives a <code class="tp">byte</code>, not a character. When you need characters, convert to <code class="tp">[]rune</code> or iterate with <code class="kw">range</code>; when you need performance on ASCII, bytes are exactly right.</p>"#,
            r#"<h3>What the first day teaches</h3>"#,
            r#"<p>Declare close to use, prefer <code class="tp">:=</code> inside functions, let zero values do their job, and run the formatter without thinking about it. The compiler is strict on purpose: an unused variable is a symptom, not a nuisance. Ferris would add one habit — read the error messages carefully, because Go's are short, literal and almost always right.</p>"#,
        ],
    },
    Article {
        chapter_id: "basics",
        lang: "ru",
        title: "Первые шаги в норе: пакеты, переменные и нулевые значения",
        paragraphs: &[
            r#"<p>Go придумали в Google, чтобы решить конкретную боль: большие кодовые базы, много инженеров, медленные сборки. Результат — маленький язык с сильными мнениями: один стиль форматирования, одно ключевое слово цикла, никаких исключений, никаких классов. Он компилируется достаточно быстро, чтобы казаться интерпретируемым, и отказывается компилировать код, который вызывает лишь подозрение.</p>"#,
            r#"<h3>Компилируемый статически типизированный язык</h3>"#,
            r#"<p>Каждая программа Go компилируется в один нативный бинарник. Типы проверяются на этапе компиляции, неиспользуемые переменные и импорты — ошибки, а не предупреждения, а у готового бинарника нет зависимостей для установки. Поэтому Go популярен для консольных инструментов и сетевых сервисов: один файл для доставки, предсказуемая производительность.</p>"#,
            r#"<pre><code>package main

import "fmt"

func main() {
    fmt.Println("Hello, Ferris!")
}
</code></pre>"#,
            r#"<p>Файл начинается с пакета. <code class="tp">package main</code> особенный: он объявляет исполняемую программу, а <code class="tp">func main</code> — точка начала выполнения. Любое другое имя пакета производит библиотеку, которую могут импортировать другие пакеты.</p>"#,
            r#"<h3>var, := и форма объявления</h3>"#,
            r#"<p>Go читается слева направо: сначала имя, потом тип. <code class="kw">var</code> работает везде и позволяет указать тип явно; <code class="tp">:=</code> работает только внутри функций и выводит тип из значения. Оба — объявления; разница в том, насколько подробно ты хочешь всё прописать.</p>"#,
            r#"<pre><code>var energy int = 100      // явно
var name = "Ferris"       // вывод типа, можно на уровне пакета
level := 7                // короткая форма, только в функциях

energy, level = level, energy   // множественное присваивание, обмен
</code></pre>"#,
            r#"<p>Множественное присваивание — не фокус: так функции возвращают значение и ошибку рядом, и так две переменные меняются местами без временной. Правая часть вычисляется до присваивания, поэтому <code class="tp">a, b = b, a</code> определено корректно.</p>"#,
            r#"<h3>Типы и нулевые значения</h3>"#,
            r#"<p>У Go небольшой набор встроенных типов: знаковые и беззнаковые целые нескольких размеров, <code class="tp">float32</code>/<code class="tp">float64</code>, <code class="tp">complex</code>, <code class="tp">bool</code>, <code class="tp">string</code>, плюс <code class="tp">byte</code> (псевдоним <code class="tp">uint8</code>) и <code class="tp">rune</code> (псевдоним <code class="tp">int32</code>, одна кодовая точка Unicode).</p>"#,
            r#"<pre><code>var i int        // 0
var f float64    // 0
var s string     // ""
var b bool       // false
var p *int       // nil

fmt.Println(i, f, s, b, p)
</code></pre>"#,
            r#"<p>Каждая переменная инициализирована своим <i>нулевым значением</i> — неинициализированной памяти в безопасном Go не существует. Это тихое, но глубокое решение: структура из нулей валидна, nil-срез пригоден для чтения и append, а код не нуждается в конструкторах только ради безопасности.</p>"#,
            r#"<h3>Константы и iota</h3>"#,
            r#"<p><code class="kw">const</code> объявляет значение времени компиляции. Нетипизированные константы гибче типизированных: они подстраиваются под контекст, поэтому константу <code class="tp">100</code> можно использовать как <code class="tp">int</code>, <code class="tp">float64</code> или <code class="tp">byte</code> без преобразования.</p>"#,
            r#"<pre><code>const Name = "Ferris"
const Pi = 3.14159

const (
    StatusIdle = iota   // 0
    StatusBusy          // 1
    StatusDone          // 2
)
</code></pre>"#,
            r#"<p><code class="tp">iota</code> — счётчик, который сбрасывается в каждом блоке <code class="kw">const</code>. Он существует, чтобы перечисления были читаемыми без магических чисел, и идиома <code class="tp">StatusIdle Status = iota</code> встречается в реальном Go повсюду.</p>"#,
            r#"<h3>Форматирование — не вопрос вкуса</h3>"#,
            r#"<p><code class="tp">gofmt</code> переписывает файл в единственную верную раскладку: табуляция для отступов, никаких скобок вокруг условий, фигурные скобки на той же строке. Каждый программист Go запускает его, каждый редактор запускает при сохранении, и в итоге чужой Go-код выглядит знакомым.</p>"#,
            r#"<pre><code>go fmt ./...
go vet ./...
go run main.go
go build -o garden .
</code></pre>"#,
            r#"<p><code class="tp">go vet</code> ловит ошибки, которые компилятор терпит: <code class="tp">Printf</code> с неправильным глаголом, самоприсваивание, потерянный cancel. Вместе с форматтером он образует минимальный общепринятый инструментарий — без конфигов и споров.</p>"#,
            r#"<h3>Строки — байты, руны — символы</h3>"#,
            r#"<p>Строка Go — неизменяемый срез байтов, обычно UTF-8. <code class="tp">len</code> считает байты; <code class="tp">range</code> декодирует руны. Для ASCII они совпадают — именно поэтому разница кусает позже.</p>"#,
            r#"<pre><code>s := "🦀"
fmt.Println(len(s))          // 4 байта
for i, r := range s {
    fmt.Println(i, r)        // 0 129408
}

fmt.Println(string([]rune(s)[0])) // краб
</code></pre>"#,
            r#"<p>Индексация строки даёт <code class="tp">byte</code>, а не символ. Когда нужны символы, преобразуй в <code class="tp">[]rune</code> или итерируй через <code class="kw">range</code>; когда нужна производительность на ASCII, байты — то, что надо.</p>"#,
            r#"<h3>Чему учит первый день</h3>"#,
            r#"<p>Объявляй рядом с использованием, предпочитай <code class="tp">:=</code> внутри функций, позволяй нулевым значениям делать работу и запускай форматтер не думая. Компилятор строг намеренно: неиспользуемая переменная — симптом, а не придирка. Феррис добавил бы привычку: читай сообщения об ошибках внимательно, потому что у Go они короткие, буквальные и почти всегда правы.</p>"#,
        ],
    },
    Article {
        chapter_id: "basics",
        lang: "ko",
        title: "굴 속의 첫걸음: 패키지, 변수, 제로 값",
        paragraphs: &[
            r#"<p>Go는 특정한 고통을 해결하려고 Google에서 만들어졌습니다. 큰 코드베이스, 많은 엔지니어, 느린 빌드죠. 결과는 강한 의견을 가진 작은 언어입니다. 하나의 서식 스타일, 하나의 반복 키워드, 예외 없음, 클래스 없음. 인터프리터처럼 느껴질 만큼 빠르게 컴파일되고, 의심스러운 코드는 컴파일을 거부해요.</p>"#,
            r#"<h3>컴파일되는 정적 타입 언어</h3>"#,
            r#"<p>모든 Go 프로그램은 하나의 네이티브 바이너리로 컴파일됩니다. 타입은 컴파일 시점에 검사되고, 쓰지 않는 변수와 임포트는 경고가 아니라 오류예요. 결과 바이너리에는 설치할 런타임 의존성이 없습니다. 그래서 Go가 CLI 도구와 네트워크 서비스에 인기 있는 거죠. 파일 하나로 배포하고, 성능을 예측할 수 있어요.</p>"#,
            r#"<pre><code>package main

import "fmt"

func main() {
    fmt.Println("Hello, Ferris!")
}
</code></pre>"#,
            r#"<p>파일은 패키지로 시작합니다. <code class="tp">package main</code>은 특별해서 실행 프로그램을 선언하고, <code class="tp">func main</code>이 실행 시작점이에요. 다른 패키지 이름은 다른 패키지가 임포트할 수 있는 라이브러리를 만듭니다.</p>"#,
            r#"<h3>var, := 그리고 선언의 모양</h3>"#,
            r#"<p>Go는 왼쪽에서 오른쪽으로 읽습니다. 이름 먼저, 타입 나중이죠. <code class="kw">var</code>는 어디서나 동작하고 타입을 명시할 수 있으며, <code class="tp">:=</code>는 함수 안에서만 동작하고 값에서 타입을 추론합니다. 둘 다 선언이고, 차이는 얼마나 자세히 쓰고 싶은가입니다.</p>"#,
            r#"<pre><code>var energy int = 100      // 명시적
var name = "Ferris"       // 추론, 패키지 수준 가능
level := 7                // 짧은 형식, 함수 안에서만

energy, level = level, energy   // 다중 대입, 교환
</code></pre>"#,
            r#"<p>다중 대입은 묘기가 아닙니다. 함수가 값과 오류를 나란히 반환하는 방법이고, 두 변수를 임시 변수 없이 바꾸는 방법이에요. 오른쪽이 대입 전에 평가되므로 <code class="tp">a, b = b, a</code>는 잘 정의됩니다.</p>"#,
            r#"<h3>타입과 제로 값</h3>"#,
            r#"<p>Go의 내장 타입은 작습니다. 여러 크기의 부호 있는·없는 정수, <code class="tp">float32</code>/<code class="tp">float64</code>, <code class="tp">complex</code>, <code class="tp">bool</code>, <code class="tp">string</code>, 그리고 <code class="tp">byte</code>(<code class="tp">uint8</code>의 별칭)와 <code class="tp">rune</code>(<code class="tp">int32</code>의 별칭, 유니코드 코드 포인트 하나)입니다.</p>"#,
            r#"<pre><code>var i int        // 0
var f float64    // 0
var s string     // ""
var b bool       // false
var p *int       // nil

fmt.Println(i, f, s, b, p)
</code></pre>"#,
            r#"<p>모든 변수는 자기 <i>제로 값</i>으로 초기화됩니다. 안전한 Go에는 초기화되지 않은 메모리가 없어요. 조용하지만 깊은 설계 결정입니다. 0으로 채워진 구조체가 유효하고, nil 슬라이스는 읽기와 append에 쓸 수 있으며, 안전을 위해 생성자를 만들 필요가 없습니다.</p>"#,
            r#"<h3>상수와 iota</h3>"#,
            r#"<p><code class="kw">const</code>는 컴파일 시점 값을 선언합니다. 타입 없는 상수는 타입 있는 것보다 유연해요. 문맥에 맞춰지므로 상수 <code class="tp">100</code>을 변환 없이 <code class="tp">int</code>, <code class="tp">float64</code>, <code class="tp">byte</code>로 쓸 수 있습니다.</p>"#,
            r#"<pre><code>const Name = "Ferris"
const Pi = 3.14159

const (
    StatusIdle = iota   // 0
    StatusBusy          // 1
    StatusDone          // 2
)
</code></pre>"#,
            r#"<p><code class="tp">iota</code>는 모든 <code class="kw">const</code> 블록에서 초기화되는 카운터입니다. 마법 숫자 없이 열거형을 읽기 좋게 만들기 위해 존재하고, <code class="tp">StatusIdle Status = iota</code> 관용구는 실제 Go 코드 어디에나 있어요.</p>"#,
            r#"<h3>서식은 취향의 문제가 아니다</h3>"#,
            r#"<p><code class="tp">gofmt</code>는 파일을 유일한 올바른 배치로 다시 씁니다. 들여쓰기는 탭, 조건에 괄호 없음, 중괄호는 같은 줄. 모든 Go 프로그래머가 실행하고, 모든 편집기가 저장 시 실행하며, 그 결과 낯선 사람의 Go 코드도 익숙하게 보입니다.</p>"#,
            r#"<pre><code>go fmt ./...
go vet ./...
go run main.go
go build -o garden .
</code></pre>"#,
            r#"<p><code class="tp">go vet</code>는 컴파일러가 용인하는 실수를 잡습니다. 잘못된 동사를 쓴 <code class="tp">Printf</code>, 자기 대입, 잃어버린 cancel 같은 것들이죠. 포매터와 함께 최소한의 보편적 도구 체인을 이룹니다. 설정 파일도, 논쟁도 없어요.</p>"#,
            r#"<h3>문자열은 바이트, 룬은 문자</h3>"#,
            r#"<p>Go 문자열은 불변 바이트 슬라이스이고 보통 UTF-8입니다. <code class="tp">len</code>은 바이트를 세고, <code class="kw">range</code>는 룬을 디코딩해요. ASCII에서는 둘이 일치하기 때문에 차이가 나중에 물게 됩니다.</p>"#,
            r#"<pre><code>s := "🦀"
fmt.Println(len(s))          // 4바이트
for i, r := range s {
    fmt.Println(i, r)        // 0 129408
}

fmt.Println(string([]rune(s)[0])) // 게
</code></pre>"#,
            r#"<p>문자열을 인덱싱하면 문자가 아니라 <code class="tp">byte</code>가 나옵니다. 문자가 필요하면 <code class="tp">[]rune</code>으로 변환하거나 <code class="kw">range</code>로 순회하세요. ASCII 성능이 필요하면 바이트가 정답이고요.</p>"#,
            r#"<h3>첫날이 가르치는 것</h3>"#,
            r#"<p>사용 직전에 선언하고, 함수 안에서는 <code class="tp">:=</code>를 선호하고, 제로 값이 제 일을 하게 두고, 포매터는 생각 없이 실행하세요. 컴파일러는 의도적으로 엄격합니다. 쓰지 않는 변수는 귀찮음이 아니라 증상이에요. 페리스라면 습관을 하나 보탤 겁니다. 오류 메시지를 주의 깊게 읽으라고요. Go의 메시지는 짧고 문자 그대로이며 거의 항상 옳습니다.</p>"#,
        ],
    },
];
