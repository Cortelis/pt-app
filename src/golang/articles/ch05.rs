//! Chapter 5 — Temple of Structs (methods, embedding, interfaces).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "structs",
        lang: "en",
        title: "Temple of Structs: Methods, Embedding and Interfaces",
        paragraphs: &[
            r#"<p>Go has no classes, no inheritance and no `implements` keyword. What it has is structs, methods with receivers, embedding and interfaces satisfied implicitly. That combination produces a style closer to composition than to hierarchy — and it is the reason Go code tends to stay flat.</p>"#,
            r#"<h3>Structs are values</h3>"#,
            r#"<p>A struct groups named fields. It is a value type: assignment copies every field, and passing it to a function copies it again. That is not an implementation detail — it is the semantics you reason with.</p>"#,
            r#"<pre><code>type Crab struct {
    Name   string
    Energy int
}

a := Crab{Name: "Ferris", Energy: 100}
b := a                  // a full copy
b.Energy = 50
fmt.Println(a.Energy)   // 100
</code></pre>"#,
            r#"<p>Because structs are values, a zero struct is valid and useful: <code class="tp">var c Crab</code> has empty strings and zero numbers. Design types so their zero value is ready to use and you rarely need a constructor.</p>"#,
            r#"<h3>Methods and receivers</h3>"#,
            r#"<p>A method is a function with a receiver. The receiver may be a value (works on a copy) or a pointer (works on the original). The rule of thumb: use a pointer receiver when the method mutates, when the struct is large, or when consistency with other methods matters.</p>"#,
            r#"<pre><code>func (c Crab) Wave() string     { return c.Name + " waves" }
func (c *Crab) Spend(n int)     { c.Energy -= n }

c := Crab{Name: "Ferris", Energy: 100}
c.Spend(30)
fmt.Println(c.Energy)           // 70
fmt.Println(c.Wave())           // Ferris waves
</code></pre>"#,
            r#"<p>Go automatically takes the address when you call a pointer method on an addressable value, which is why <code class="tp">c.Spend(30)</code> works without an explicit <code class="tp">&amp;</code>. The same method on a non-addressable value — a map element, for example — does not compile.</p>"#,
            r#"<h3>Embedding is composition, not inheritance</h3>"#,
            r#"<p>Writing a type name without a field name embeds it. The outer struct gains the inner type's fields and methods, promoted as if they were its own — but there is no subtype relationship.</p>"#,
            r#"<pre><code>type Crab struct{ Name string }

func (c Crab) Wave() string { return c.Name + " waves" }

type KingCrab struct {
    Crab
    Crown bool
}

k := KingCrab{Crab: Crab{Name: "Ferris"}, Crown: true}
fmt.Println(k.Wave())        // promoted method
fmt.Println(k.Name)          // promoted field
</code></pre>"#,
            r#"<p>Embedding is the Go answer to code reuse. Because it is composition, the outer type can override a promoted method simply by defining its own, and the inner value stays accessible by its type name.</p>"#,
            r#"<h3>Interfaces are satisfied implicitly</h3>"#,
            r#"<p>An interface lists method signatures. Any type that has those methods satisfies it — no declaration, no registration. That is why interfaces in Go are usually small and defined by the consumer.</p>"#,
            r#"<pre><code>type Waver interface {
    Wave() string
}

func greet(w Waver) string { return w.Wave() }

var c Crab = Crab{Name: "Ferris"}
fmt.Println(greet(c))        // Ferris waves
fmt.Println(greet(KingCrab{Crab: c})) // also works
</code></pre>"#,
            r#"<p>The convention is one or two methods per interface: <code class="tp">Stringer</code>, <code class="tp">error</code>, <code class="tp">io.Reader</code>, <code class="tp">io.Writer</code>. Small interfaces compose; large ones are hard to satisfy and hard to mock.</p>"#,
            r#"<h3>Type assertions and type switches</h3>"#,
            r#"<p>An interface value holds a concrete type. A type assertion extracts it; the two-result form reports whether it succeeded instead of panicking. A type switch handles several possibilities at once.</p>"#,
            r#"<pre><code>var v any = Crab{Name: "Ferris"}

c, ok := v.(Crab)
fmt.Println(c.Name, ok)      // Ferris true

switch x := v.(type) {
case Crab:
    fmt.Println("crab", x.Name)
case KingCrab:
    fmt.Println("king", x.Crown)
default:
    fmt.Println("unknown")
}
</code></pre>"#,
            r#"<p>The empty interface <code class="tp">any</code> accepts everything, which makes it the escape hatch of the type system. Use it at boundaries — JSON, logging, generic containers — and convert back as soon as possible.</p>"#,
            r#"<h3>Constructors and Stringer</h3>"#,
            r#"<p>Go has no constructors. The convention is a function named <code class="tp">NewX</code> that returns a ready value, usually a pointer when the type has mutable state.</p>"#,
            r#"<pre><code>func NewCrab(name string) *Crab {
    return &amp;Crab{Name: name, Energy: 100}
}

func (c Crab) String() string {
    return "🦀 " + c.Name
}

fmt.Println(NewCrab("Ferris"))   // 🦀 Ferris
</code></pre>"#,
            r#"<p>Implementing <code class="tp">String() string</code> plugs the type into <code class="tp">fmt</code>: every print, every <code class="tp">%v</code>, every log line uses it. One method, and the type stops looking like a raw struct.</p>"#,
            r#"<p>The temple is built from small pieces: a struct with a clear zero value, a few methods with honest receivers, embedding for reuse, and one-method interfaces at the boundaries. No hierarchy, no base classes — and therefore very little that can break when the program grows.</p>"#,
        ],
    },
    Article {
        chapter_id: "structs",
        lang: "ru",
        title: "Храм структур: методы, встраивание и интерфейсы",
        paragraphs: &[
            r#"<p>В Go нет классов, наследования и слова `implements`. Есть структуры, методы с получателями, встраивание и интерфейсы, удовлетворяемые неявно. Эта комбинация даёт стиль ближе к композиции, чем к иерархии, — и именно поэтому код Go обычно остаётся плоским.</p>"#,
            r#"<h3>Структуры — это значения</h3>"#,
            r#"<p>Структура группирует именованные поля. Это тип-значение: присваивание копирует каждое поле, передача в функцию копирует снова. Это не деталь реализации, а семантика, с которой ты рассуждаешь.</p>"#,
            r#"<pre><code>type Crab struct {
    Name   string
    Energy int
}

a := Crab{Name: "Ferris", Energy: 100}
b := a                  // полная копия
b.Energy = 50
fmt.Println(a.Energy)   // 100
</code></pre>"#,
            r#"<p>Поскольку структуры — значения, нулевая структура валидна и полезна: у <code class="tp">var c Crab</code> пустые строки и нулевые числа. Проектируй типы так, чтобы нулевое значение было готово к использованию, и конструктор почти не понадобится.</p>"#,
            r#"<h3>Методы и получатели</h3>"#,
            r#"<p>Метод — функция с получателем. Получатель может быть значением (работа с копией) или указателем (работа с оригиналом). Правило: бери указатель, когда метод изменяет, когда структура большая или когда важна согласованность с другими методами.</p>"#,
            r#"<pre><code>func (c Crab) Wave() string     { return c.Name + " waves" }
func (c *Crab) Spend(n int)     { c.Energy -= n }

c := Crab{Name: "Ferris", Energy: 100}
c.Spend(30)
fmt.Println(c.Energy)           // 70
fmt.Println(c.Wave())           // Ferris waves
</code></pre>"#,
            r#"<p>Go автоматически берёт адрес, когда ты вызываешь указательный метод у адресуемого значения, поэтому <code class="tp">c.Spend(30)</code> работает без явного <code class="tp">&amp;</code>. Тот же метод у неадресуемого значения — например, элемента словаря — не скомпилируется.</p>"#,
            r#"<h3>Встраивание — композиция, а не наследование</h3>"#,
            r#"<p>Имя типа без имени поля встраивает его. Внешняя структура получает поля и методы внутреннего типа, продвинутые как свои, — но отношения подтипа нет.</p>"#,
            r#"<pre><code>type Crab struct{ Name string }

func (c Crab) Wave() string { return c.Name + " waves" }

type KingCrab struct {
    Crab
    Crown bool
}

k := KingCrab{Crab: Crab{Name: "Ferris"}, Crown: true}
fmt.Println(k.Wave())        // продвинутый метод
fmt.Println(k.Name)          // продвинутое поле
</code></pre>"#,
            r#"<p>Встраивание — ответ Go на переиспользование кода. Поскольку это композиция, внешний тип может переопределить продвинутый метод, просто определив свой, а внутреннее значение остаётся доступным по имени типа.</p>"#,
            r#"<h3>Интерфейсы удовлетворяются неявно</h3>"#,
            r#"<p>Интерфейс перечисляет сигнатуры методов. Любой тип с этими методами его удовлетворяет — без объявления и регистрации. Поэтому интерфейсы в Go обычно маленькие и определяются потребителем.</p>"#,
            r#"<pre><code>type Waver interface {
    Wave() string
}

func greet(w Waver) string { return w.Wave() }

var c Crab = Crab{Name: "Ferris"}
fmt.Println(greet(c))        // Ferris waves
fmt.Println(greet(KingCrab{Crab: c})) // тоже работает
</code></pre>"#,
            r#"<p>Соглашение — один-два метода на интерфейс: <code class="tp">Stringer</code>, <code class="tp">error</code>, <code class="tp">io.Reader</code>, <code class="tp">io.Writer</code>. Маленькие интерфейсы компонуются; большие трудно удовлетворить и трудно подменить.</p>"#,
            r#"<h3>Утверждения типов и переключатели</h3>"#,
            r#"<p>Значение интерфейса хранит конкретный тип. Утверждение типа его извлекает; форма с двумя результатами сообщает об успехе вместо паники. Переключатель типов обрабатывает несколько возможностей сразу.</p>"#,
            r#"<pre><code>var v any = Crab{Name: "Ferris"}

c, ok := v.(Crab)
fmt.Println(c.Name, ok)      // Ferris true

switch x := v.(type) {
case Crab:
    fmt.Println("crab", x.Name)
case KingCrab:
    fmt.Println("king", x.Crown)
default:
    fmt.Println("unknown")
}
</code></pre>"#,
            r#"<p>Пустой интерфейс <code class="tp">any</code> принимает всё, что делает его аварийным выходом из системы типов. Используй его на границах — JSON, логирование, обобщённые контейнеры — и преобразуй обратно как можно скорее.</p>"#,
            r#"<h3>Конструкторы и Stringer</h3>"#,
            r#"<p>В Go нет конструкторов. Соглашение — функция с именем <code class="tp">NewX</code>, возвращающая готовое значение, обычно указатель, если у типа есть изменяемое состояние.</p>"#,
            r#"<pre><code>func NewCrab(name string) *Crab {
    return &amp;Crab{Name: name, Energy: 100}
}

func (c Crab) String() string {
    return "🦀 " + c.Name
}

fmt.Println(NewCrab("Ferris"))   // 🦀 Ferris
</code></pre>"#,
            r#"<p>Реализация <code class="tp">String() string</code> подключает тип к <code class="tp">fmt</code>: каждая печать, каждый <code class="tp">%v</code>, каждая строка лога используют её. Один метод — и тип перестаёт выглядеть сырой структурой.</p>"#,
            r#"<p>Храм собран из маленьких частей: структура с ясным нулевым значением, несколько методов с честными получателями, встраивание для переиспользования и однометодные интерфейсы на границах. Ни иерархии, ни базовых классов — и поэтому почти нечему ломаться, когда программа растёт.</p>"#,
        ],
    },
    Article {
        chapter_id: "structs",
        lang: "ko",
        title: "구조체의 신전: 메서드, 임베딩, 인터페이스",
        paragraphs: &[
            r#"<p>Go에는 클래스도, 상속도, `implements` 키워드도 없습니다. 있는 것은 구조체, 리시버가 있는 메서드, 임베딩, 그리고 암묵적으로 만족되는 인터페이스예요. 이 조합이 계층보다 합성에 가까운 스타일을 만들고, 그래서 Go 코드가 평평하게 유지됩니다.</p>"#,
            r#"<h3>구조체는 값이다</h3>"#,
            r#"<p>구조체는 이름 있는 필드를 묶습니다. 값 타입이라 대입하면 모든 필드가 복사되고, 함수에 넘기면 또 복사돼요. 구현 세부가 아니라 추론의 근거가 되는 의미론입니다.</p>"#,
            r#"<pre><code>type Crab struct {
    Name   string
    Energy int
}

a := Crab{Name: "Ferris", Energy: 100}
b := a                  // 완전한 복사
b.Energy = 50
fmt.Println(a.Energy)   // 100
</code></pre>"#,
            r#"<p>구조체가 값이므로 제로 구조체가 유효하고 유용합니다. <code class="tp">var c Crab</code>은 빈 문자열과 0을 가져요. 제로 값이 바로 쓸 수 있게 타입을 설계하면 생성자가 거의 필요 없습니다.</p>"#,
            r#"<h3>메서드와 리시버</h3>"#,
            r#"<p>메서드는 리시버가 있는 함수입니다. 리시버는 값(복사본에서 동작)이나 포인터(원본에서 동작)일 수 있어요. 경험칙은 이렇습니다. 변경하거나, 구조체가 크거나, 다른 메서드와 일관성이 중요할 때 포인터를 쓰세요.</p>"#,
            r#"<pre><code>func (c Crab) Wave() string     { return c.Name + " waves" }
func (c *Crab) Spend(n int)     { c.Energy -= n }

c := Crab{Name: "Ferris", Energy: 100}
c.Spend(30)
fmt.Println(c.Energy)           // 70
fmt.Println(c.Wave())           // Ferris waves
</code></pre>"#,
            r#"<p>주소를 얻을 수 있는 값에서 포인터 메서드를 호출하면 Go가 자동으로 주소를 취합니다. 그래서 <code class="tp">c.Spend(30)</code>이 명시적 <code class="tp">&amp;</code> 없이 동작해요. 주소를 얻을 수 없는 값(예: 맵 원소)에서는 같은 메서드가 컴파일되지 않습니다.</p>"#,
            r#"<h3>임베딩은 상속이 아니라 합성</h3>"#,
            r#"<p>필드 이름 없이 타입 이름을 쓰면 임베딩됩니다. 바깥 구조체는 안쪽 타입의 필드와 메서드를 자기 것처럼 승격해 얻지만, 하위 타입 관계는 아니에요.</p>"#,
            r#"<pre><code>type Crab struct{ Name string }

func (c Crab) Wave() string { return c.Name + " waves" }

type KingCrab struct {
    Crab
    Crown bool
}

k := KingCrab{Crab: Crab{Name: "Ferris"}, Crown: true}
fmt.Println(k.Wave())        // 승격된 메서드
fmt.Println(k.Name)          // 승격된 필드
</code></pre>"#,
            r#"<p>임베딩은 코드 재사용에 대한 Go의 답입니다. 합성이므로 바깥 타입이 자기 메서드를 정의해 승격된 메서드를 덮어쓸 수 있고, 안쪽 값은 타입 이름으로 계속 접근할 수 있어요.</p>"#,
            r#"<h3>인터페이스는 암묵적으로 만족된다</h3>"#,
            r#"<p>인터페이스는 메서드 시그니처를 나열합니다. 그 메서드를 가진 타입은 선언이나 등록 없이 만족해요. 그래서 Go의 인터페이스는 대개 작고 소비자가 정의합니다.</p>"#,
            r#"<pre><code>type Waver interface {
    Wave() string
}

func greet(w Waver) string { return w.Wave() }

var c Crab = Crab{Name: "Ferris"}
fmt.Println(greet(c))        // Ferris waves
fmt.Println(greet(KingCrab{Crab: c})) // 이것도 동작
</code></pre>"#,
            r#"<p>관례는 인터페이스당 메서드 하나나 둘입니다. <code class="tp">Stringer</code>, <code class="tp">error</code>, <code class="tp">io.Reader</code>, <code class="tp">io.Writer</code>처럼요. 작은 인터페이스는 합성되고, 큰 것은 만족시키기도 대체하기도 어렵습니다.</p>"#,
            r#"<h3>타입 단언과 타입 스위치</h3>"#,
            r#"<p>인터페이스 값은 구체 타입을 담습니다. 타입 단언이 그것을 꺼내고, 두 결과 형태는 패닉 대신 성공 여부를 알려줘요. 타입 스위치는 여러 가능성을 한 번에 처리합니다.</p>"#,
            r#"<pre><code>var v any = Crab{Name: "Ferris"}

c, ok := v.(Crab)
fmt.Println(c.Name, ok)      // Ferris true

switch x := v.(type) {
case Crab:
    fmt.Println("crab", x.Name)
case KingCrab:
    fmt.Println("king", x.Crown)
default:
    fmt.Println("unknown")
}
</code></pre>"#,
            r#"<p>빈 인터페이스 <code class="tp">any</code>는 모든 것을 받아서 타입 시스템의 비상구가 됩니다. 경계 — JSON, 로깅, 범용 컨테이너 — 에서 쓰고 가능한 한 빨리 되돌리세요.</p>"#,
            r#"<h3>생성자와 Stringer</h3>"#,
            r#"<p>Go에는 생성자가 없습니다. 관례는 <code class="tp">NewX</code>라는 함수가 준비된 값을 반환하는 것이고, 변경 가능한 상태가 있으면 보통 포인터를 반환해요.</p>"#,
            r#"<pre><code>func NewCrab(name string) *Crab {
    return &amp;Crab{Name: name, Energy: 100}
}

func (c Crab) String() string {
    return "🦀 " + c.Name
}

fmt.Println(NewCrab("Ferris"))   // 🦀 Ferris
</code></pre>"#,
            r#"<p><code class="tp">String() string</code>을 구현하면 타입이 <code class="tp">fmt</code>에 연결됩니다. 모든 출력, 모든 <code class="tp">%v</code>, 모든 로그 줄이 그것을 써요. 메서드 하나로 타입이 더 이상 날것의 구조체처럼 보이지 않습니다.</p>"#,
            r#"<p>신전은 작은 조각으로 지어집니다. 제로 값이 명확한 구조체, 정직한 리시버를 가진 몇 개의 메서드, 재사용을 위한 임베딩, 경계의 단일 메서드 인터페이스. 계층도 기반 클래스도 없으니 프로그램이 자라도 부서질 것이 거의 없어요.</p>"#,
        ],
    },
];
