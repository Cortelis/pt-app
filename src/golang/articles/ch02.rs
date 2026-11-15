//! Chapter 2 — Rivers of Control Flow (if, for, switch, defer).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "flow",
        lang: "en",
        title: "Rivers of Control Flow: if, for, switch and defer",
        paragraphs: &[
            r#"<p>Go's control flow is deliberately tiny. There is one loop keyword, no ternary operator, no `while`, and a `switch` that does not fall through. What looks like a lack of features is a trade: fewer ways to write the same thing means fewer ways to misread it.</p>"#,
            r#"<h3>if can declare its own variable</h3>"#,
            r#"<p>An <code class="kw">if</code> may start with a short statement whose variables live only inside the branch. This is the idiomatic way to keep an error variable scoped to the check that uses it.</p>"#,
            r#"<pre><code>if data, err := os.ReadFile("notes.txt"); err != nil {
    fmt.Println("failed:", err)
} else {
    fmt.Println(len(data), "bytes")
}
// data and err are gone here
</code></pre>"#,
            r#"<p>No parentheses around the condition; braces are mandatory even for one line. The same shape works for <code class="kw">switch</code>, which is why Go code rarely has long-lived temporary variables.</p>"#,
            r#"<h3>for is the only loop</h3>"#,
            r#"<p>One keyword covers three classic loops. With three parts it is a C-style <code class="kw">for</code>; with only a condition it is a <code class="kw">while</code>; with nothing it is infinite.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {        // classic
    fmt.Println(i)
}

count := 3
for count &gt; 0 {                 // while
    count--
}

for {                           // infinite, exit with break
    break
}
</code></pre>"#,
            r#"<p>There is no <code class="kw">do...while</code>, but the effect is easy: run the body once before the loop. And because the loop variable is scoped to the loop, closures capture it correctly — a problem other languages had to patch.</p>"#,
            r#"<h3>range walks the structure</h3>"#,
            r#"<p><code class="kw">range</code> produces an index and a copy of the value for slices and arrays, a key and value for maps, a byte offset and a rune for strings, and only values for channels.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for i, v := range items {
    fmt.Println(i, v)
}

for key, value := range map[string]int{"coins": 10} {
    fmt.Println(key, value)
}

for i, r := range "🦀" {
    fmt.Println(i, r)      // 0 129408 — byte offset, rune
}
</code></pre>"#,
            r#"<p>Two details matter. The value is a <i>copy</i>, so mutating it does not touch the slice; and map iteration order is randomised on purpose, so code that depends on it is a bug the language refuses to hide.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for _, v := range items {
    v = strings.ToUpper(v)      // changes the copy only
}
fmt.Println(items)              // unchanged

for i := range items {
    items[i] = strings.ToUpper(items[i])   // this one works
}
</code></pre>"#,
            r#"<h3>switch, without the trap</h3>"#,
            r#"<p>Cases do not fall through by default, so the classic missing-<code class="kw">break</code> bug cannot happen. If you want the fall-through, you ask for it explicitly. A <code class="kw">switch</code> with no expression is a clean way to write an if/else-if chain.</p>"#,
            r#"<pre><code>switch {
case energy &gt; 80:
    fmt.Println("full")
case energy &gt; 40:
    fmt.Println("okay")
default:
    fmt.Println("tired")
}

switch command {
case "go", "walk":
    fmt.Println("moving")
case "stop":
    fmt.Println("waiting")
}
</code></pre>"#,
            r#"<p>Several values may share a case, separated by commas. Type switches use the same keyword with a special assertion form — the subject of the structs chapter.</p>"#,
            r#"<h3>defer: cleanup you cannot forget</h3>"#,
            r#"<p>A deferred call is pushed onto a stack and executed when the surrounding function returns, in reverse order, even if it panics. It is the standard way to close files, unlock mutexes and stop timers.</p>"#,
            r#"<pre><code>func read(path string) error {
    f, err := os.Open(path)
    if err != nil {
        return err
    }
    defer f.Close()          // runs when read returns

    // ... use f
    return nil
}
</code></pre>"#,
            r#"<p>Two subtleties: the arguments are evaluated at the moment of <code class="kw">defer</code>, not at execution, and the calls run last-in-first-out. That makes the pair <code class="tp">defer mu.Unlock()</code> immediately after <code class="tp">mu.Lock()</code> correct and readable.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {
    defer fmt.Println(i)     // prints 2, 1, 0
}
</code></pre>"#,
            r#"<h3>Labels, rarely but usefully</h3>"#,
            r#"<p>A label lets <code class="kw">break</code> or <code class="kw">continue</code> target an outer loop. It is the clean alternative to a boolean flag that exists only to escape two levels.</p>"#,
            r#"<pre><code>outer:
for i := 0; i &lt; 3; i++ {
    for j := 0; j &lt; 3; j++ {
        if i+j == 3 {
            break outer
        }
    }
}
</code></pre>"#,
            r#"<p>Use labels when the nesting is genuinely two levels deep; if you need three, the function probably wants to be split. Go's control flow rewards small functions with early returns, exactly like the other languages in this garden.</p>"#,
            r#"<p>The chapter in one sentence: declare inside the condition, loop with one keyword, switch without fall-through, and defer every cleanup. Four rules that cover almost every line of imperative Go you will ever write.</p>"#,
        ],
    },
    Article {
        chapter_id: "flow",
        lang: "ru",
        title: "Реки управления потоком: if, for, switch и defer",
        paragraphs: &[
            r#"<p>Управление потоком в Go намеренно крошечное. Одно ключевое слово цикла, нет тернарного оператора, нет `while`, а `switch` не проваливается. То, что выглядит нехваткой возможностей, — сделка: меньше способов написать одно и то же значит меньше способов прочитать это неправильно.</p>"#,
            r#"<h3>if умеет объявлять переменную</h3>"#,
            r#"<p><code class="kw">if</code> может начинаться с короткой инструкции, переменные которой живут только внутри ветки. Это идиоматический способ держать переменную ошибки в области той проверки, которая её использует.</p>"#,
            r#"<pre><code>if data, err := os.ReadFile("notes.txt"); err != nil {
    fmt.Println("failed:", err)
} else {
    fmt.Println(len(data), "bytes")
}
// data и err здесь уже не существуют
</code></pre>"#,
            r#"<p>Никаких скобок вокруг условия; фигурные скобки обязательны даже для одной строки. Та же форма работает для <code class="kw">switch</code>, поэтому в Go редко бывают долгоживущие временные переменные.</p>"#,
            r#"<h3>for — единственный цикл</h3>"#,
            r#"<p>Одно слово покрывает три классических цикла. С тремя частями это <code class="kw">for</code> в стиле C; только с условием — <code class="kw">while</code>; совсем без ничего — бесконечный.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {        // классический
    fmt.Println(i)
}

count := 3
for count &gt; 0 {                 // while
    count--
}

for {                           // бесконечный, выход через break
    break
}
</code></pre>"#,
            r#"<p><code class="kw">do...while</code> нет, но эффект легко получить: выполни тело один раз перед циклом. А поскольку переменная цикла ограничена циклом, замыкания захватывают её правильно — проблему, которую другим языкам пришлось латать.</p>"#,
            r#"<h3>range идёт по структуре</h3>"#,
            r#"<p><code class="kw">range</code> даёт индекс и копию значения для срезов и массивов, ключ и значение для словарей, смещение в байтах и руну для строк и только значения для каналов.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for i, v := range items {
    fmt.Println(i, v)
}

for key, value := range map[string]int{"coins": 10} {
    fmt.Println(key, value)
}

for i, r := range "🦀" {
    fmt.Println(i, r)      // 0 129408 — смещение и руна
}
</code></pre>"#,
            r#"<p>Две детали важны. Значение — это <i>копия</i>, поэтому изменение её не трогает срез; и порядок обхода словаря намеренно случайный, поэтому код, зависящий от него, — баг, который язык отказывается скрывать.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for _, v := range items {
    v = strings.ToUpper(v)      // меняет только копию
}
fmt.Println(items)              // без изменений

for i := range items {
    items[i] = strings.ToUpper(items[i])   // а это работает
}
</code></pre>"#,
            r#"<h3>switch без ловушки</h3>"#,
            r#"<p>Ветки не проваливаются по умолчанию, поэтому классический баг с забытым <code class="kw">break</code> невозможен. Если провал нужен, о нём просят явно. <code class="kw">switch</code> без выражения — чистый способ написать цепочку if/else-if.</p>"#,
            r#"<pre><code>switch {
case energy &gt; 80:
    fmt.Println("full")
case energy &gt; 40:
    fmt.Println("okay")
default:
    fmt.Println("tired")
}

switch command {
case "go", "walk":
    fmt.Println("moving")
case "stop":
    fmt.Println("waiting")
}
</code></pre>"#,
            r#"<p>Несколько значений могут делить одну ветку через запятую. Переключатели типов используют то же слово с особой формой утверждения — об этом в главе о структурах.</p>"#,
            r#"<h3>defer: очистка, которую нельзя забыть</h3>"#,
            r#"<p>Отложенный вызов кладётся в стек и выполняется при возврате окружающей функции, в обратном порядке, даже если она паникует. Это стандартный способ закрывать файлы, разблокировать мьютексы и останавливать таймеры.</p>"#,
            r#"<pre><code>func read(path string) error {
    f, err := os.Open(path)
    if err != nil {
        return err
    }
    defer f.Close()          // выполнится при возврате read

    // ... используем f
    return nil
}
</code></pre>"#,
            r#"<p>Две тонкости: аргументы вычисляются в момент <code class="kw">defer</code>, а не при выполнении, и вызовы идут в порядке LIFO. Поэтому пара <code class="tp">defer mu.Unlock()</code> сразу после <code class="tp">mu.Lock()</code> корректна и читаема.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {
    defer fmt.Println(i)     // печатает 2, 1, 0
}
</code></pre>"#,
            r#"<h3>Метки — редко, но полезно</h3>"#,
            r#"<p>Метка позволяет <code class="kw">break</code> или <code class="kw">continue</code> целиться во внешний цикл. Это чистая альтернатива булеву флагу, который существует только чтобы выйти на два уровня.</p>"#,
            r#"<pre><code>outer:
for i := 0; i &lt; 3; i++ {
    for j := 0; j &lt; 3; j++ {
        if i+j == 3 {
            break outer
        }
    }
}
</code></pre>"#,
            r#"<p>Используй метки, когда вложенность действительно на два уровня; если нужно три, функцию, вероятно, пора разделить. Управление потоком в Go вознаграждает маленькие функции с ранними возвратами — как и в остальных языках этого сада.</p>"#,
            r#"<p>Глава в одном предложении: объявляй внутри условия, повторяй одним ключевым словом, переключайся без провала и откладывай каждую очистку. Четыре правила, покрывающие почти каждую строку императивного Go, которую ты когда-либо напишешь.</p>"#,
        ],
    },
    Article {
        chapter_id: "flow",
        lang: "ko",
        title: "제어 흐름의 강: if, for, switch, defer",
        paragraphs: &[
            r#"<p>Go의 제어 흐름은 의도적으로 아주 작습니다. 반복 키워드 하나, 삼항 연산자 없음, `while` 없음, 폴스루하지 않는 `switch`. 기능이 부족해 보이는 것은 거래입니다. 같은 것을 쓰는 방법이 적으면 잘못 읽는 방법도 적어져요.</p>"#,
            r#"<h3>if는 변수를 선언할 수 있다</h3>"#,
            r#"<p><code class="kw">if</code>는 짧은 문장으로 시작할 수 있고, 그 변수는 분기 안에서만 삽니다. 오류 변수를 그것을 사용하는 검사 범위에 두는 관용적 방법이에요.</p>"#,
            r#"<pre><code>if data, err := os.ReadFile("notes.txt"); err != nil {
    fmt.Println("failed:", err)
} else {
    fmt.Println(len(data), "bytes")
}
// data와 err는 여기서 사라짐
</code></pre>"#,
            r#"<p>조건에 괄호가 없고, 한 줄이어도 중괄호는 필수입니다. 같은 모양이 <code class="kw">switch</code>에도 쓰여서 Go 코드에는 오래 사는 임시 변수가 드물어요.</p>"#,
            r#"<h3>for는 유일한 반복문</h3>"#,
            r#"<p>키워드 하나가 세 가지 고전 반복문을 덮습니다. 세 부분이면 C 스타일 <code class="kw">for</code>, 조건만 있으면 <code class="kw">while</code>, 아무것도 없으면 무한 루프예요.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {        // 고전적
    fmt.Println(i)
}

count := 3
for count &gt; 0 {                 // while
    count--
}

for {                           // 무한, break로 탈출
    break
}
</code></pre>"#,
            r#"<p><code class="kw">do...while</code>은 없지만 효과는 쉽습니다. 루프 전에 본문을 한 번 실행하면 돼요. 루프 변수가 루프 범위에 있으므로 클로저가 그것을 올바르게 캡처합니다. 다른 언어가 나중에 고쳐야 했던 문제죠.</p>"#,
            r#"<h3>range는 구조를 걷는다</h3>"#,
            r#"<p><code class="kw">range</code>는 슬라이스와 배열에 인덱스와 값의 복사본을, 맵에 키와 값을, 문자열에 바이트 오프셋과 룬을, 채널에 값만 줍니다.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for i, v := range items {
    fmt.Println(i, v)
}

for key, value := range map[string]int{"coins": 10} {
    fmt.Println(key, value)
}

for i, r := range "🦀" {
    fmt.Println(i, r)      // 0 129408 — 오프셋과 룬
}
</code></pre>"#,
            r#"<p>두 가지가 중요합니다. 값은 <i>복사본</i>이라 변경해도 슬라이스에 영향이 없고, 맵 순회 순서는 의도적으로 무작위라 그것에 의존하는 코드는 언어가 숨기기를 거부하는 버그예요.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for _, v := range items {
    v = strings.ToUpper(v)      // 복사본만 바뀜
}
fmt.Println(items)              // 그대로

for i := range items {
    items[i] = strings.ToUpper(items[i])   // 이건 동작
}
</code></pre>"#,
            r#"<h3>함정 없는 switch</h3>"#,
            r#"<p>분기는 기본적으로 폴스루하지 않아서 고전적인 <code class="kw">break</code> 누락 버그가 불가능합니다. 폴스루가 필요하면 명시적으로 요청해요. 식이 없는 <code class="kw">switch</code>는 if/else-if 연쇄를 쓰는 깔끔한 방법입니다.</p>"#,
            r#"<pre><code>switch {
case energy &gt; 80:
    fmt.Println("full")
case energy &gt; 40:
    fmt.Println("okay")
default:
    fmt.Println("tired")
}

switch command {
case "go", "walk":
    fmt.Println("moving")
case "stop":
    fmt.Println("waiting")
}
</code></pre>"#,
            r#"<p>여러 값을 쉼표로 한 분기에 둘 수 있습니다. 타입 스위치는 같은 키워드에 특별한 단언 형태를 씁니다. 구조체 장의 주제예요.</p>"#,
            r#"<h3>defer: 잊을 수 없는 정리</h3>"#,
            r#"<p>지연된 호출은 스택에 쌓이고 주변 함수가 반환될 때 역순으로 실행됩니다. 패닉이 나도요. 파일 닫기, 뮤텍스 해제, 타이머 중지의 표준 방법이에요.</p>"#,
            r#"<pre><code>func read(path string) error {
    f, err := os.Open(path)
    if err != nil {
        return err
    }
    defer f.Close()          // read가 반환될 때 실행

    // ... f 사용
    return nil
}
</code></pre>"#,
            r#"<p>두 가지 미묘함이 있습니다. 인자는 실행 시점이 아니라 <code class="kw">defer</code> 시점에 평가되고, 호출은 LIFO로 실행돼요. 그래서 <code class="tp">mu.Lock()</code> 직후의 <code class="tp">defer mu.Unlock()</code>이 올바르고 읽기 좋습니다.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {
    defer fmt.Println(i)     // 2, 1, 0 출력
}
</code></pre>"#,
            r#"<h3>레이블, 드물지만 유용하게</h3>"#,
            r#"<p>레이블은 <code class="kw">break</code>나 <code class="kw">continue</code>가 바깥 루프를 향하게 합니다. 두 단계를 빠져나가기 위해 존재하는 불리언 플래그보다 깔끔한 대안이에요.</p>"#,
            r#"<pre><code>outer:
for i := 0; i &lt; 3; i++ {
    for j := 0; j &lt; 3; j++ {
        if i+j == 3 {
            break outer
        }
    }
}
</code></pre>"#,
            r#"<p>중첩이 정말 두 단계일 때 레이블을 쓰세요. 세 단계가 필요하면 함수를 나눌 때입니다. Go의 제어 흐름은 이 정원의 다른 언어들처럼 이른 반환을 가진 작은 함수를 좋아해요.</p>"#,
            r#"<p>한 문장으로 정리하면 이렇습니다. 조건 안에서 선언하고, 하나의 키워드로 반복하고, 폴스루 없이 분기하고, 모든 정리를 defer하세요. 앞으로 쓰게 될 명령형 Go의 거의 모든 줄을 덮는 네 가지 규칙입니다.</p>"#,
        ],
    },
];
