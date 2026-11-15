//! Chapter 4 — Workshop of Functions (returns, variadics, closures).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "functions",
        lang: "en",
        title: "Workshop of Functions: Multiple Results, Closures and defer",
        paragraphs: &[
            r#"<p>Go functions look plain: a keyword, a name, typed parameters, typed results. The interesting parts are what they can return, what they can capture, and what they can postpone. Those three features — multiple results, closures and <code class="kw">defer</code> — are where most idiomatic Go lives.</p>"#,
            r#"<h3>Functions are values</h3>"#,
            r#"<p>A function is a first-class value: it can be stored in a variable, passed as an argument and returned. A function type is written with the keyword, the parameter types and the result types.</p>"#,
            r#"<pre><code>func add(a, b int) int { return a + b }

var op func(int, int) int = add
fmt.Println(op(2, 3))          // 5

func apply(f func(int, int) int, a, b int) int {
    return f(a, b)
}
fmt.Println(apply(add, 4, 5))  // 9
</code></pre>"#,
            r#"<p>That is the whole basis of callbacks, middleware and strategy patterns in Go. There is no inheritance to reach for; you pass behaviour.</p>"#,
            r#"<h3>Multiple results</h3>"#,
            r#"<p>A function may return several values. By convention the last one is an error, and the caller checks it immediately. This is how Go replaces exceptions without hiding control flow.</p>"#,
            r#"<pre><code>func div(a, b int) (int, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}

q, err := div(10, 2)
if err != nil {
    log.Fatal(err)
}
fmt.Println(q)                 // 5
</code></pre>"#,
            r#"<p>The caller cannot accidentally ignore the error without visibly discarding it with <code class="tp">_</code>, which makes the decision explicit. That visibility is the entire argument for Go's error style.</p>"#,
            r#"<h3>Named results</h3>"#,
            r#"<p>Results may be named. A named result is a variable initialised to its zero value; a bare <code class="kw">return</code> sends the current values back. Use it when it makes the signature clearer, not as a way to avoid typing.</p>"#,
            r#"<pre><code>func split(sum int) (x, y int) {
    x = sum * 4 / 9
    y = sum - x
    return
}

fmt.Println(split(17))         // 7 10
</code></pre>"#,
            r#"<p>Named results also participate in <code class="kw">defer</code>: a deferred function can read and modify them before the caller sees them, which is useful for adding context to errors on the way out.</p>"#,
            r#"<h3>Variadic parameters</h3>"#,
            r#"<p>Three dots before the type make the last parameter a slice that collects every remaining argument. At the call site the same three dots expand a slice back into arguments.</p>"#,
            r#"<pre><code>func total(nums ...int) int {
    sum := 0
    for _, n := range nums {
        sum += n
    }
    return sum
}

fmt.Println(total(1, 2, 3))    // 6
nums := []int{4, 5}
fmt.Println(total(nums...))    // 9
</code></pre>"#,
            r#"<p><code class="tp">fmt.Println</code> is variadic, and so is <code class="tp">append</code> in spirit. The slice inside the function is a normal slice, so passing it on with <code class="tp">...</code> is free.</p>"#,
            r#"<h3>Closures</h3>"#,
            r#"<p>A function literal can capture variables from the surrounding scope. The captured variable is shared, not copied, so the closure can keep state between calls.</p>"#,
            r#"<pre><code>func counter() func() int {
    count := 0
    return func() int {
        count++
        return count
    }
}

tick := counter()
fmt.Println(tick(), tick(), tick())   // 1 2 3
</code></pre>"#,
            r#"<p>Since Go 1.22 the loop variable is per-iteration, so closures created inside a loop capture distinct values. Before that change, every closure saw the final value — the classic bug that other languages also had to fix.</p>"#,
            r#"<pre><code>funcs := make([]func(), 0, 3)
for i := 0; i &lt; 3; i++ {
    funcs = append(funcs, func() { fmt.Println(i) })
}
for _, f := range funcs {
    f()                        // 0 1 2
}
</code></pre>"#,
            r#"<h3>defer, the quiet workhorse</h3>"#,
            r#"<p>A deferred call runs when the function returns, in reverse order. Arguments are evaluated immediately, which is why the pattern <code class="tp">defer f.Close()</code> captures the right file even if the variable is reassigned later.</p>"#,
            r#"<pre><code>func copyFile(src, dst string) error {
    in, err := os.Open(src)
    if err != nil {
        return err
    }
    defer in.Close()

    out, err := os.Create(dst)
    if err != nil {
        return err
    }
    defer out.Close()

    _, err = io.Copy(out, in)
    return err
}
</code></pre>"#,
            r#"<p>Two rules keep deferred code honest: do not defer inside a long loop (the stack grows until the function returns), and remember that a deferred method call evaluates the receiver immediately. Both are visible in a code review once you know them.</p>"#,
            r#"<h3>Methods are functions with a receiver</h3>"#,
            r#"<p>A method is a function whose first parameter is written before the name. That receiver can be a value or a pointer, and the choice decides whether the method mutates the original.</p>"#,
            r#"<pre><code>type Counter struct{ n int }

func (c *Counter) Inc()      { c.n++ }
func (c Counter) Value() int { return c.n }

var c Counter
c.Inc()
fmt.Println(c.Value())        // 1
</code></pre>"#,
            r#"<p>Method values (<code class="tp">c.Inc</code> without parentheses) are ordinary function values bound to that receiver, which makes them easy to pass to a goroutine or a callback.</p>"#,
            r#"<p>The workshop rule: keep functions small, return errors last, name results only when it helps, and defer every cleanup. Everything else in Go's style follows from those four habits.</p>"#,
        ],
    },
    Article {
        chapter_id: "functions",
        lang: "ru",
        title: "Мастерская функций: несколько результатов, замыкания и defer",
        paragraphs: &[
            r#"<p>Функции Go выглядят просто: ключевое слово, имя, типизированные параметры, типизированные результаты. Интересное в том, что они могут вернуть, что захватить и что отложить. Эти три возможности — несколько результатов, замыкания и <code class="kw">defer</code> — и есть место, где живёт большая часть идиоматического Go.</p>"#,
            r#"<h3>Функции — это значения</h3>"#,
            r#"<p>Функция — полноценное значение: её можно положить в переменную, передать аргументом и вернуть. Тип функции пишется ключевым словом, типами параметров и типами результатов.</p>"#,
            r#"<pre><code>func add(a, b int) int { return a + b }

var op func(int, int) int = add
fmt.Println(op(2, 3))          // 5

func apply(f func(int, int) int, a, b int) int {
    return f(a, b)
}
fmt.Println(apply(add, 4, 5))  // 9
</code></pre>"#,
            r#"<p>Это вся основа колбэков, middleware и стратегий в Go. Наследования, к которому можно потянуться, нет — ты передаёшь поведение.</p>"#,
            r#"<h3>Несколько результатов</h3>"#,
            r#"<p>Функция может вернуть несколько значений. По соглашению последнее — ошибка, и вызывающий проверяет её сразу. Так Go заменяет исключения, не скрывая поток управления.</p>"#,
            r#"<pre><code>func div(a, b int) (int, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}

q, err := div(10, 2)
if err != nil {
    log.Fatal(err)
}
fmt.Println(q)                 // 5
</code></pre>"#,
            r#"<p>Вызывающий не может случайно проигнорировать ошибку, не отбросив её видимо через <code class="tp">_</code>, — решение становится явным. Эта видимость и есть весь аргумент в пользу стиля ошибок Go.</p>"#,
            r#"<h3>Именованные результаты</h3>"#,
            r#"<p>Результаты можно назвать. Именованный результат — переменная, инициализированная нулевым значением; голый <code class="kw">return</code> возвращает текущие значения. Используй это, когда сигнатура становится яснее, а не чтобы меньше печатать.</p>"#,
            r#"<pre><code>func split(sum int) (x, y int) {
    x = sum * 4 / 9
    y = sum - x
    return
}

fmt.Println(split(17))         // 7 10
</code></pre>"#,
            r#"<p>Именованные результаты участвуют и в <code class="kw">defer</code>: отложенная функция может прочитать и изменить их до того, как их увидит вызывающий, — полезно, чтобы добавить контекст к ошибке на выходе.</p>"#,
            r#"<h3>Вариадические параметры</h3>"#,
            r#"<p>Три точки перед типом делают последний параметр срезом, собирающим все оставшиеся аргументы. В месте вызова те же три точки разворачивают срез обратно в аргументы.</p>"#,
            r#"<pre><code>func total(nums ...int) int {
    sum := 0
    for _, n := range nums {
        sum += n
    }
    return sum
}

fmt.Println(total(1, 2, 3))    // 6
nums := []int{4, 5}
fmt.Println(total(nums...))    // 9
</code></pre>"#,
            r#"<p><code class="tp">fmt.Println</code> вариадичен, и <code class="tp">append</code> по духу тоже. Срез внутри функции — обычный срез, поэтому передать его дальше через <code class="tp">...</code> бесплатно.</p>"#,
            r#"<h3>Замыкания</h3>"#,
            r#"<p>Литерал функции может захватывать переменные окружающей области. Захваченная переменная общая, а не скопированная, поэтому замыкание хранит состояние между вызовами.</p>"#,
            r#"<pre><code>func counter() func() int {
    count := 0
    return func() int {
        count++
        return count
    }
}

tick := counter()
fmt.Println(tick(), tick(), tick())   // 1 2 3
</code></pre>"#,
            r#"<p>С Go 1.22 переменная цикла своя на каждой итерации, поэтому замыкания, созданные в цикле, захватывают разные значения. До этого изменения все замыкания видели последнее — классический баг, который пришлось исправлять и другим языкам.</p>"#,
            r#"<pre><code>funcs := make([]func(), 0, 3)
for i := 0; i &lt; 3; i++ {
    funcs = append(funcs, func() { fmt.Println(i) })
}
for _, f := range funcs {
    f()                        // 0 1 2
}
</code></pre>"#,
            r#"<h3>defer, тихая рабочая лошадка</h3>"#,
            r#"<p>Отложенный вызов выполняется при возврате функции, в обратном порядке. Аргументы вычисляются сразу, поэтому шаблон <code class="tp">defer f.Close()</code> захватывает правильный файл, даже если переменную позже переназначат.</p>"#,
            r#"<pre><code>func copyFile(src, dst string) error {
    in, err := os.Open(src)
    if err != nil {
        return err
    }
    defer in.Close()

    out, err := os.Create(dst)
    if err != nil {
        return err
    }
    defer out.Close()

    _, err = io.Copy(out, in)
    return err
}
</code></pre>"#,
            r#"<p>Два правила держат отложенный код честным: не откладывай внутри длинного цикла (стек растёт до возврата функции) и помни, что отложенный вызов метода вычисляет получателя сразу. Оба видны на код-ревью, если их знать.</p>"#,
            r#"<h3>Методы — функции с получателем</h3>"#,
            r#"<p>Метод — функция, первый параметр которой написан перед именем. Получатель может быть значением или указателем, и этот выбор решает, изменяет ли метод оригинал.</p>"#,
            r#"<pre><code>type Counter struct{ n int }

func (c *Counter) Inc()      { c.n++ }
func (c Counter) Value() int { return c.n }

var c Counter
c.Inc()
fmt.Println(c.Value())        // 1
</code></pre>"#,
            r#"<p>Значения методов (<code class="tp">c.Inc</code> без скобок) — обычные функции, привязанные к этому получателю, поэтому их легко передать горутине или колбэку.</p>"#,
            r#"<p>Правило мастерской: держи функции маленькими, возвращай ошибку последней, называй результаты только когда это помогает и откладывай каждую очистку. Всё остальное в стиле Go следует из этих четырёх привычек.</p>"#,
        ],
    },
    Article {
        chapter_id: "functions",
        lang: "ko",
        title: "함수의 공방: 다중 결과, 클로저, defer",
        paragraphs: &[
            r#"<p>Go 함수는 소박해 보입니다. 키워드, 이름, 타입 있는 매개변수, 타입 있는 결과. 흥미로운 부분은 무엇을 반환하고, 무엇을 캡처하고, 무엇을 미룰 수 있는가입니다. 다중 결과, 클로저, <code class="kw">defer</code> — 관용적 Go의 대부분이 사는 곳이에요.</p>"#,
            r#"<h3>함수는 값이다</h3>"#,
            r#"<p>함수는 일등 값입니다. 변수에 담고, 인자로 넘기고, 반환할 수 있어요. 함수 타입은 키워드, 매개변수 타입, 결과 타입으로 씁니다.</p>"#,
            r#"<pre><code>func add(a, b int) int { return a + b }

var op func(int, int) int = add
fmt.Println(op(2, 3))          // 5

func apply(f func(int, int) int, a, b int) int {
    return f(a, b)
}
fmt.Println(apply(add, 4, 5))  // 9
</code></pre>"#,
            r#"<p>Go의 콜백, 미들웨어, 전략 패턴의 기반이 전부 이것입니다. 기댈 상속이 없으니 행동을 넘기면 돼요.</p>"#,
            r#"<h3>다중 결과</h3>"#,
            r#"<p>함수는 값을 여러 개 반환할 수 있습니다. 관례상 마지막이 오류이고 호출자가 즉시 확인해요. Go가 제어 흐름을 숨기지 않고 예외를 대체하는 방법입니다.</p>"#,
            r#"<pre><code>func div(a, b int) (int, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}

q, err := div(10, 2)
if err != nil {
    log.Fatal(err)
}
fmt.Println(q)                 // 5
</code></pre>"#,
            r#"<p>호출자는 <code class="tp">_</code>로 눈에 띄게 버리지 않고는 오류를 실수로 무시할 수 없습니다. 결정이 명시적이 되죠. 그 가시성이 Go 오류 스타일의 모든 근거예요.</p>"#,
            r#"<h3>이름 있는 결과</h3>"#,
            r#"<p>결과에 이름을 줄 수 있습니다. 이름 있는 결과는 제로 값으로 초기화된 변수이고, 맨 <code class="kw">return</code>이 현재 값을 돌려줘요. 타이핑을 줄이려고가 아니라 시그니처가 더 명확해질 때 쓰세요.</p>"#,
            r#"<pre><code>func split(sum int) (x, y int) {
    x = sum * 4 / 9
    y = sum - x
    return
}

fmt.Println(split(17))         // 7 10
</code></pre>"#,
            r#"<p>이름 있는 결과는 <code class="kw">defer</code>에도 참여합니다. 지연된 함수가 호출자보다 먼저 읽고 고칠 수 있어서, 나가는 길에 오류에 문맥을 더할 때 유용해요.</p>"#,
            r#"<h3>가변 인자</h3>"#,
            r#"<p>타입 앞의 점 세 개가 마지막 매개변수를 남은 인자를 모으는 슬라이스로 만듭니다. 호출 지점에서는 같은 점 세 개가 슬라이스를 다시 인자로 펼쳐요.</p>"#,
            r#"<pre><code>func total(nums ...int) int {
    sum := 0
    for _, n := range nums {
        sum += n
    }
    return sum
}

fmt.Println(total(1, 2, 3))    // 6
nums := []int{4, 5}
fmt.Println(total(nums...))    // 9
</code></pre>"#,
            r#"<p><code class="tp">fmt.Println</code>이 가변 인자이고 <code class="tp">append</code>도 정신상 그렇습니다. 함수 안의 슬라이스는 평범한 슬라이스라 <code class="tp">...</code>로 넘기는 것은 공짜예요.</p>"#,
            r#"<h3>클로저</h3>"#,
            r#"<p>함수 리터럴은 주변 스코프의 변수를 캡처할 수 있습니다. 캡처된 변수는 복사가 아니라 공유되므로 클로저가 호출 사이에 상태를 유지해요.</p>"#,
            r#"<pre><code>func counter() func() int {
    count := 0
    return func() int {
        count++
        return count
    }
}

tick := counter()
fmt.Println(tick(), tick(), tick())   // 1 2 3
</code></pre>"#,
            r#"<p>Go 1.22부터 루프 변수는 반복마다 새로 생기므로 루프 안에서 만든 클로저가 서로 다른 값을 캡처합니다. 그 전에는 모든 클로저가 마지막 값을 봤어요. 다른 언어도 고쳐야 했던 고전적 버그죠.</p>"#,
            r#"<pre><code>funcs := make([]func(), 0, 3)
for i := 0; i &lt; 3; i++ {
    funcs = append(funcs, func() { fmt.Println(i) })
}
for _, f := range funcs {
    f()                        // 0 1 2
}
</code></pre>"#,
            r#"<h3>defer, 조용한 일꾼</h3>"#,
            r#"<p>지연된 호출은 함수가 반환될 때 역순으로 실행됩니다. 인자는 즉시 평가되므로 <code class="tp">defer f.Close()</code> 패턴이 나중에 변수가 재대입돼도 올바른 파일을 잡아요.</p>"#,
            r#"<pre><code>func copyFile(src, dst string) error {
    in, err := os.Open(src)
    if err != nil {
        return err
    }
    defer in.Close()

    out, err := os.Create(dst)
    if err != nil {
        return err
    }
    defer out.Close()

    _, err = io.Copy(out, in)
    return err
}
</code></pre>"#,
            r#"<p>두 규칙이 지연 코드를 정직하게 유지합니다. 긴 루프 안에서 defer하지 말고(함수가 반환될 때까지 스택이 자랍니다), 지연된 메서드 호출이 리시버를 즉시 평가한다는 것을 기억하세요. 알고 있으면 코드 리뷰에서 둘 다 보입니다.</p>"#,
            r#"<h3>메서드는 리시버가 있는 함수</h3>"#,
            r#"<p>메서드는 첫 매개변수를 이름 앞에 쓴 함수입니다. 리시버는 값이나 포인터일 수 있고, 그 선택이 원본을 변경하는지 결정해요.</p>"#,
            r#"<pre><code>type Counter struct{ n int }

func (c *Counter) Inc()      { c.n++ }
func (c Counter) Value() int { return c.n }

var c Counter
c.Inc()
fmt.Println(c.Value())        // 1
</code></pre>"#,
            r#"<p>메서드 값(<code class="tp">c.Inc</code>에서 괄호를 뺀 것)은 그 리시버에 묶인 평범한 함수 값이라 고루틴이나 콜백에 넘기기 쉽습니다.</p>"#,
            r#"<p>공방 규칙은 이렇습니다. 함수를 작게 유지하고, 오류를 마지막에 반환하고, 도움이 될 때만 결과에 이름을 붙이고, 모든 정리를 defer하세요. Go 스타일의 나머지는 이 네 습관에서 따라옵니다.</p>"#,
        ],
    },
];
