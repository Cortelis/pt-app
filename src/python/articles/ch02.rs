//! Chapter 2 — Rivers of Control Flow (branches, loops, match).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "flow",
        lang: "en",
        title: "Rivers of Control Flow: Branches, Loops and Pattern Gates",
        paragraphs: &[
            r#"<p>A program without control flow is a straight line: it does one thing, then the next, then stops. Control flow is what gives a program a <i>shape</i> — decisions, repetition, early exits. Python's version of this is deliberately small: one branching keyword family, two loop keywords, and a single unusual rule that governs everything — indentation is syntax.</p>"#,
            r#"<h3>Indentation is syntax</h3>"#,
            r#"<p>Most languages delimit blocks with braces. Python uses the indentation itself. A colon at the end of a line opens a block, and every following line indented deeper belongs to it until the indentation drops back. Four spaces is the convention (PEP 8), and consistency is not cosmetic: mixing tabs and spaces raises <code class="tp">TabError</code>, and inconsistent widths raise <code class="tp">IndentationError</code> before your program ever runs.</p>"#,
            r#"<pre><code>energy = 80
if energy &gt; 50:
    print("Strong")     # inside the if
    print("Ready")      # still inside
print("Always")         # outside — dedented
</code></pre>"#,
            r#"<p>Because a block cannot be empty, Python has <code class="kw">pass</code> — a statement that does nothing. It exists so you can sketch a branch or a class before filling it in. A colon followed by nothing at all is a syntax error, and that is the compiler being helpful rather than pedantic.</p>"#,
            r#"<h3>if, elif, else</h3>"#,
            r#"<p>An <code class="kw">if</code> chain is evaluated from top to bottom and <b>exactly one</b> branch runs: the first whose condition is true. Everything after it is skipped, even if later conditions would also be true. This makes ordering a design decision, not a detail — put the most specific condition first.</p>"#,
            r#"<pre><code>score = 72
if score &gt;= 90:
    rank = "archmage"
elif score &gt;= 70:
    rank = "adept"
elif score &gt;= 40:
    rank = "apprentice"
else:
    rank = "novice"
print(rank)          # adept
</code></pre>"#,
            r#"<p>When both branches only <i>choose a value</i>, the conditional expression is shorter and often clearer: <code class="tp">rank = "adept" if score &gt;= 70 else "novice"</code>. Use it when it fits on one readable line; reach for the full statement as soon as a branch needs more than one action.</p>"#,
            r#"<h3>Truthiness inside conditions</h3>"#,
            r#"<p>Conditions do not require booleans. Python evaluates any object for truth: empty containers and zero are false, non-empty and non-zero are true. So <code class="kw">if items:</code> means «if there is at least one item», and <code class="kw">if not name:</code> means «if the name is empty or None». Writing <code class="tp">if flag == True:</code> is redundant — and worse, it silently accepts any object that happens to equal <code class="kw">True</code>.</p>"#,
            r#"<pre><code>items = []
if not items:
    print("empty satchel")

name = "Ferris"
if name:
    print("named")
</code></pre>"#,
            r#"<h3>and, or, not — and the value they actually return</h3>"#,
            r#"<p>Python's boolean operators <b>short-circuit</b> and return one of their operands, not a coerced boolean. <code class="tp">a and b</code> returns <code class="tp">a</code> if <code class="tp">a</code> is falsy, otherwise <code class="tp">b</code>. <code class="tp">a or b</code> returns <code class="tp">a</code> if <code class="tp">a</code> is truthy, otherwise <code class="tp">b</code>. This is why the «default value» idiom works: <code class="tp">name = raw or "anonymous"</code>.</p>"#,
            r#"<pre><code>print(0 or "default")        # default
print("Ferris" or "default") # Ferris
print(True and "yes")        # yes

x = 5
print(0 &lt; x &lt; 10)            # True — chained comparison
</code></pre>"#,
            r#"<p>Short-circuiting is also a safety mechanism: in <code class="tp">if user and user.is_active:</code> the second part never runs when <code class="tp">user</code> is <code class="kw">None</code>. That is not a hack — it is the documented evaluation order, and idiomatic Python relies on it constantly.</p>"#,
            r#"<h3>while: repeat while a condition holds</h3>"#,
            r#"<p><code class="kw">while</code> re-checks its condition before every iteration. If nothing inside the body changes that condition, the loop never ends — the classic infinite loop. A common and readable pattern is <code class="kw">while True:</code> with an explicit <code class="kw">break</code>: the exit condition lives where the decision is actually made.</p>"#,
            r#"<pre><code>count = 3
while count &gt; 0:
    print(count)
    count -= 1

while True:
    answer = input("continue? ")
    if answer == "no":
        break
</code></pre>"#,
            r#"<h3>for is not a counting loop</h3>"#,
            r#"<p>In Python, <code class="kw">for</code> walks through an <i>iterable</i> — a list, a string, a file, a range, a generator. It does not count to a number. <code class="tp">range(stop)</code> produces 0..stop-1 lazily; <code class="tp">range(start, stop, step)</code> gives you full control, including counting down with a negative step.</p>"#,
            r#"<pre><code>for step in range(3):
    print(step)              # 0 1 2

for n in range(10, 0, -3):
    print(n)                 # 10 7 4 1

for letter in "crab":
    print(letter)
</code></pre>"#,
            r#"<p>Because <code class="kw">for</code> iterates over values, you rarely need an index. When you do, <code class="kw">enumerate()</code> gives you the index and the value together, and <code class="kw">zip()</code> walks two sequences in parallel. Both are covered in the collections chapter, but the habit starts here: if you catch yourself writing <code class="tp">for i in range(len(items))</code>, there is almost always a cleaner way.</p>"#,
            r#"<h3>break, continue, and the loop's else</h3>"#,
            r#"<p><code class="kw">break</code> leaves the loop immediately. <code class="kw">continue</code> jumps to the next iteration, skipping the rest of the body. And Python adds a feature many languages lack: an <code class="kw">else</code> clause on the loop that runs only when the loop finished <b>without</b> hitting a <code class="kw">break</code>. It reads as «if we never found what we were looking for».</p>"#,
            r#"<pre><code>for n in range(2, 10):
    if n % 7 == 0:
        print("found", n)
        break
else:
    print("no multiple of 7 in range")

for n in range(5):
    if n % 2 == 0:
        continue
    print(n)                 # 1 3
</code></pre>"#,
            r#"<h3>match / case: the pattern gate</h3>"#,
            r#"<p>Since Python 3.10, <code class="kw">match</code> performs <i>structural pattern matching</i>. It is not a renamed switch: it can destructure sequences and mappings, bind names, and guard each branch with an <code class="kw">if</code>. The wildcard <code class="tp">_</code> matches anything and is the idiomatic default branch.</p>"#,
            r#"<pre><code>command = ("move", 3)
match command:
    case ("move", steps):
        print(f"walking {steps}")
    case ("jump", height) if height &gt; 2:
        print("high jump")
    case _:
        print("waiting")
</code></pre>"#,
            r#"<p>One caution: a <code class="kw">case</code> that names a bare variable matches <i>everything</i> and binds it — it behaves like a catch-all, not like a comparison with a constant. Constants must be written as literals or dotted names (<code class="tp">Color.RED</code>), which is exactly the kind of subtlety that makes a short experiment worth more than a long explanation.</p>"#,
            r#"<p>The real skill of this chapter is not memorising keywords — there are only a handful. It is keeping nesting shallow. When a branch ends with <code class="kw">return</code>, <code class="kw">continue</code> or <code class="kw">break</code>, the code after it does not need to be indented further. Flatten early, and control flow reads like a river instead of a staircase.</p>"#,
        ],
    },
    Article {
        chapter_id: "flow",
        lang: "ru",
        title: "Реки управления потоком: ветки, циклы и врата образцов",
        paragraphs: &[
            r#"<p>Программа без управления потоком — прямая линия: сделала одно, потом другое, остановилась. Управление потоком придаёт программе <i>форму</i>: решения, повторения, досрочные выходы. Версия этого в Python намеренно небольшая: одно семейство ветвлений, два ключевых слова циклов и одно необычное правило, которое управляет всем, — отступы и есть синтаксис.</p>"#,
            r#"<h3>Отступы — это синтаксис</h3>"#,
            r#"<p>Большинство языков ограничивают блоки скобками. Python использует сам отступ. Двоеточие в конце строки открывает блок, и каждая следующая строка с большим отступом принадлежит ему, пока отступ не вернётся назад. Четыре пробела — соглашение (PEP 8), и единообразие здесь не косметика: смешение табуляции и пробелов даёт <code class="tp">TabError</code>, а несогласованная ширина — <code class="tp">IndentationError</code> ещё до запуска программы.</p>"#,
            r#"<pre><code>energy = 80
if energy &gt; 50:
    print("Strong")     # внутри if
    print("Ready")      # всё ещё внутри
print("Always")         # снаружи — отступ снят
</code></pre>"#,
            r#"<p>Поскольку блок не может быть пустым, в Python есть <code class="kw">pass</code> — инструкция, которая ничего не делает. Она нужна, чтобы набросать ветку или класс до заполнения. Двоеточие и полное отсутствие тела — синтаксическая ошибка, и это не педантизм, а забота компилятора.</p>"#,
            r#"<h3>if, elif, else</h3>"#,
            r#"<p>Цепочка <code class="kw">if</code> проверяется сверху вниз, и выполняется <b>ровно одна</b> ветка — первая, чьё условие истинно. Всё после неё пропускается, даже если следующие условия тоже были бы истинны. Поэтому порядок — проектное решение, а не деталь: самое специфичное условие идёт первым.</p>"#,
            r#"<pre><code>score = 72
if score &gt;= 90:
    rank = "archmage"
elif score &gt;= 70:
    rank = "adept"
elif score &gt;= 40:
    rank = "apprentice"
else:
    rank = "novice"
print(rank)          # adept
</code></pre>"#,
            r#"<p>Когда обе ветки лишь <i>выбирают значение</i>, условное выражение короче и часто яснее: <code class="tp">rank = "adept" if score &gt;= 70 else "novice"</code>. Используй его, пока оно помещается в одну читаемую строку; переходи к полной инструкции, как только ветке нужно больше одного действия.</p>"#,
            r#"<h3>Истинность внутри условий</h3>"#,
            r#"<p>Условия не требуют булевых значений. Python оценивает на истинность любой объект: пустые коллекции и ноль ложны, непустые и ненулевые истинны. Значит, <code class="kw">if items:</code> означает «если есть хотя бы один элемент», а <code class="kw">if not name:</code> — «если имя пустое или None». Писать <code class="tp">if flag == True:</code> избыточно — и хуже: такой код молча принимает любой объект, который оказался равен <code class="kw">True</code>.</p>"#,
            r#"<pre><code>items = []
if not items:
    print("empty satchel")

name = "Ferris"
if name:
    print("named")
</code></pre>"#,
            r#"<h3>and, or, not — и что они на самом деле возвращают</h3>"#,
            r#"<p>Логические операторы Python <b>замыкаются</b> и возвращают один из своих операндов, а не приведённый к bool результат. <code class="tp">a and b</code> вернёт <code class="tp">a</code>, если <code class="tp">a</code> ложно, иначе <code class="tp">b</code>. <code class="tp">a or b</code> вернёт <code class="tp">a</code>, если <code class="tp">a</code> истинно, иначе <code class="tp">b</code>. Именно поэтому работает идиома значения по умолчанию: <code class="tp">name = raw or "anonymous"</code>.</p>"#,
            r#"<pre><code>print(0 or "default")        # default
print("Ferris" or "default") # Ferris
print(True and "yes")        # yes

x = 5
print(0 &lt; x &lt; 10)            # True — цепочка сравнений
</code></pre>"#,
            r#"<p>Замыкание — ещё и механизм безопасности: в <code class="tp">if user and user.is_active:</code> вторая часть не выполнится, если <code class="tp">user</code> равен <code class="kw">None</code>. Это не хак, а задокументированный порядок вычисления, на который идиоматический Python опирается постоянно.</p>"#,
            r#"<h3>while: повторять, пока условие держится</h3>"#,
            r#"<p><code class="kw">while</code> перепроверяет условие перед каждой итерацией. Если внутри ничто это условие не меняет, цикл не закончится — классический бесконечный цикл. Частый и читаемый приём — <code class="kw">while True:</code> с явным <code class="kw">break</code>: условие выхода живёт там, где реально принимается решение.</p>"#,
            r#"<pre><code>count = 3
while count &gt; 0:
    print(count)
    count -= 1

while True:
    answer = input("continue? ")
    if answer == "no":
        break
</code></pre>"#,
            r#"<h3>for — не счётный цикл</h3>"#,
            r#"<p>В Python <code class="kw">for</code> идёт по <i>итерируемому объекту</i> — списку, строке, файлу, range, генератору. Он не считает до числа. <code class="tp">range(stop)</code> лениво порождает 0..stop-1; <code class="tp">range(start, stop, step)</code> даёт полный контроль, включая обратный отсчёт с отрицательным шагом.</p>"#,
            r#"<pre><code>for step in range(3):
    print(step)              # 0 1 2

for n in range(10, 0, -3):
    print(n)                 # 10 7 4 1

for letter in "crab":
    print(letter)
</code></pre>"#,
            r#"<p>Поскольку <code class="kw">for</code> идёт по значениям, индекс нужен редко. Когда нужен — <code class="kw">enumerate()</code> даёт индекс и значение вместе, а <code class="kw">zip()</code> идёт по двум последовательностям параллельно. Оба разбираются в главе о коллекциях, но привычка начинается здесь: если ты пишешь <code class="tp">for i in range(len(items))</code>, почти всегда есть способ чище.</p>"#,
            r#"<h3>break, continue и else у цикла</h3>"#,
            r#"<p><code class="kw">break</code> немедленно покидает цикл. <code class="kw">continue</code> переходит к следующей итерации, пропуская остаток тела. И Python добавляет то, чего нет во многих языках: ветку <code class="kw">else</code> у цикла, которая выполняется, только если цикл завершился <b>без</b> <code class="kw">break</code>. Читается как «если мы так и не нашли то, что искали».</p>"#,
            r#"<pre><code>for n in range(2, 10):
    if n % 7 == 0:
        print("found", n)
        break
else:
    print("no multiple of 7 in range")

for n in range(5):
    if n % 2 == 0:
        continue
    print(n)                 # 1 3
</code></pre>"#,
            r#"<h3>match / case: врата образцов</h3>"#,
            r#"<p>Начиная с Python 3.10 <code class="kw">match</code> выполняет <i>структурное сопоставление с образцом</i>. Это не переименованный switch: он умеет разбирать последовательности и отображения, связывать имена и защищать ветку через <code class="kw">if</code>. Джокер <code class="tp">_</code> совпадает с чем угодно и является идиоматичной веткой по умолчанию.</p>"#,
            r#"<pre><code>command = ("move", 3)
match command:
    case ("move", steps):
        print(f"walking {steps}")
    case ("jump", height) if height &gt; 2:
        print("high jump")
    case _:
        print("waiting")
</code></pre>"#,
            r#"<p>Одна осторожность: ветка <code class="kw">case</code>, называющая голую переменную, совпадает <i>со всем</i> и связывает её — она ведёт себя как перехват всего, а не как сравнение с константой. Константы надо писать литералами или именами с точкой (<code class="tp">Color.RED</code>), и это как раз та тонкость, ради которой короткий эксперимент стоит больше длинного объяснения.</p>"#,
            r#"<p>Настоящий навык этой главы — не запоминание ключевых слов, их всего горсть. Навык — держать вложенность мелкой. Когда ветка заканчивается <code class="kw">return</code>, <code class="kw">continue</code> или <code class="kw">break</code>, код после неё не нужно сдвигать вправо. Выпрямляй рано, и управление потоком будет читаться как река, а не как лестница.</p>"#,
        ],
    },
    Article {
        chapter_id: "flow",
        lang: "ko",
        title: "제어 흐름의 강: 분기, 반복, 패턴의 문",
        paragraphs: &[
            r#"<p>제어 흐름이 없는 프로그램은 직선입니다. 하나 하고, 다음 하고, 멈춥니다. 제어 흐름은 프로그램에 <i>형태</i>를 줍니다. 결정, 반복, 조기 종료 같은 것들이죠. Python의 버전은 의도적으로 작습니다. 분기 키워드 한 가족, 반복 키워드 두 개, 그리고 모든 것을 지배하는 특이한 규칙 하나 — 들여쓰기가 곧 문법입니다.</p>"#,
            r#"<h3>들여쓰기가 문법이다</h3>"#,
            r#"<p>대부분의 언어는 중괄호로 블록을 구분합니다. Python은 들여쓰기 자체를 씁니다. 줄 끝의 콜론이 블록을 열고, 더 깊게 들여쓴 다음 줄들이 들여쓰기가 돌아올 때까지 그 블록에 속합니다. 네 칸이 관례(PEP 8)이고, 일관성은 미관 문제가 아닙니다. 탭과 스페이스를 섞으면 <code class="tp">TabError</code>, 폭이 어긋나면 실행 전에 <code class="tp">IndentationError</code>가 납니다.</p>"#,
            r#"<pre><code>energy = 80
if energy &gt; 50:
    print("Strong")     # if 안
    print("Ready")      # 여전히 안
print("Always")         # 바깥 — 들여쓰기 해제
</code></pre>"#,
            r#"<p>블록은 비워 둘 수 없으므로 Python에는 <code class="kw">pass</code>가 있습니다. 아무것도 하지 않는 문장이죠. 분기나 클래스를 채우기 전에 스케치할 때 씁니다. 콜론만 쓰고 아무것도 쓰지 않으면 문법 오류입니다. 이는 깐깐함이 아니라 컴파일러의 친절입니다.</p>"#,
            r#"<h3>if, elif, else</h3>"#,
            r#"<p><code class="kw">if</code> 연쇄는 위에서 아래로 평가되고, <b>정확히 하나</b>의 분기만 실행됩니다. 조건이 참인 첫 번째 분기죠. 그 뒤는 모두 건너뜁니다. 뒤의 조건도 참일 수 있더라도요. 그래서 순서는 세부 사항이 아니라 설계 결정입니다. 가장 구체적인 조건을 먼저 두세요.</p>"#,
            r#"<pre><code>score = 72
if score &gt;= 90:
    rank = "archmage"
elif score &gt;= 70:
    rank = "adept"
elif score &gt;= 40:
    rank = "apprentice"
else:
    rank = "novice"
print(rank)          # adept
</code></pre>"#,
            r#"<p>두 분기가 그저 <i>값을 고르는</i> 일만 한다면 조건 표현식이 더 짧고 대개 더 명확합니다. <code class="tp">rank = "adept" if score &gt;= 70 else "novice"</code>처럼요. 한 줄로 읽힐 때 쓰고, 분기에 동작이 두 개 이상 필요해지는 순간 전체 문장으로 넘어가세요.</p>"#,
            r#"<h3>조건 안의 참/거짓</h3>"#,
            r#"<p>조건에 불리언이 꼭 필요한 것은 아닙니다. Python은 모든 객체를 참/거짓으로 평가합니다. 빈 컨테이너와 0은 거짓, 비어 있지 않은 것과 0이 아닌 것은 참입니다. 그래서 <code class="kw">if items:</code>는 '항목이 하나라도 있으면', <code class="kw">if not name:</code>은 '이름이 비었거나 None이면'을 뜻합니다. <code class="tp">if flag == True:</code>는 군더더기이고, 더 나쁘게는 <code class="kw">True</code>와 같은 어떤 객체든 조용히 받아들입니다.</p>"#,
            r#"<pre><code>items = []
if not items:
    print("empty satchel")

name = "Ferris"
if name:
    print("named")
</code></pre>"#,
            r#"<h3>and, or, not — 그리고 실제로 돌려주는 값</h3>"#,
            r#"<p>Python의 논리 연산자는 <b>단락 평가</b>를 하며, bool로 강제 변환한 값이 아니라 피연산자 중 하나를 돌려줍니다. <code class="tp">a and b</code>는 <code class="tp">a</code>가 거짓이면 <code class="tp">a</code>, 아니면 <code class="tp">b</code>입니다. <code class="tp">a or b</code>는 <code class="tp">a</code>가 참이면 <code class="tp">a</code>, 아니면 <code class="tp">b</code>입니다. 기본값 관용구가 그래서 동작합니다. <code class="tp">name = raw or "anonymous"</code>.</p>"#,
            r#"<pre><code>print(0 or "default")        # default
print("Ferris" or "default") # Ferris
print(True and "yes")        # yes

x = 5
print(0 &lt; x &lt; 10)            # True — 연쇄 비교
</code></pre>"#,
            r#"<p>단락 평가는 안전장치이기도 합니다. <code class="tp">if user and user.is_active:</code>에서 <code class="tp">user</code>가 <code class="kw">None</code>이면 두 번째 부분은 실행되지 않습니다. 요령이 아니라 문서화된 평가 순서이고, 관용적인 Python이 늘 이것에 기대고 있습니다.</p>"#,
            r#"<h3>while: 조건이 유지되는 동안 반복</h3>"#,
            r#"<p><code class="kw">while</code>은 매 반복 전에 조건을 다시 확인합니다. 본문에서 그 조건을 바꾸지 않으면 루프는 끝나지 않습니다. 고전적인 무한 루프죠. 흔하고 읽기 좋은 패턴은 <code class="kw">while True:</code>와 명시적 <code class="kw">break</code>입니다. 종료 조건이 실제 결정이 내려지는 자리에 살게 됩니다.</p>"#,
            r#"<pre><code>count = 3
while count &gt; 0:
    print(count)
    count -= 1

while True:
    answer = input("continue? ")
    if answer == "no":
        break
</code></pre>"#,
            r#"<h3>for는 세는 루프가 아니다</h3>"#,
            r#"<p>Python의 <code class="kw">for</code>는 <i>이터러블</i>을 따라갑니다. 리스트, 문자열, 파일, range, 제너레이터 모두요. 숫자까지 세지 않습니다. <code class="tp">range(stop)</code>은 0..stop-1을 게으르게 만들고, <code class="tp">range(start, stop, step)</code>은 음수 단계로 거꾸로 세는 것까지 포함해 완전한 제어를 줍니다.</p>"#,
            r#"<pre><code>for step in range(3):
    print(step)              # 0 1 2

for n in range(10, 0, -3):
    print(n)                 # 10 7 4 1

for letter in "crab":
    print(letter)
</code></pre>"#,
            r#"<p><code class="kw">for</code>가 값 위를 걷기 때문에 인덱스는 거의 필요 없습니다. 필요할 때는 <code class="kw">enumerate()</code>가 인덱스와 값을 함께 주고, <code class="kw">zip()</code>은 두 시퀀스를 나란히 걷습니다. 둘 다 컬렉션 장에서 다루지만 습관은 여기서 시작됩니다. <code class="tp">for i in range(len(items))</code>를 쓰고 있다면 거의 항상 더 깔끔한 방법이 있습니다.</p>"#,
            r#"<h3>break, continue, 그리고 루프의 else</h3>"#,
            r#"<p><code class="kw">break</code>는 루프를 즉시 떠납니다. <code class="kw">continue</code>는 다음 반복으로 건너뛰며 본문 나머지를 생략합니다. 그리고 Python에는 많은 언어에 없는 기능이 있습니다. 루프에 붙는 <code class="kw">else</code> 절로, <code class="kw">break</code>에 걸리지 않고 루프가 끝났을 때만 실행됩니다. '찾던 것을 끝내 못 찾았다면'이라고 읽힙니다.</p>"#,
            r#"<pre><code>for n in range(2, 10):
    if n % 7 == 0:
        print("found", n)
        break
else:
    print("no multiple of 7 in range")

for n in range(5):
    if n % 2 == 0:
        continue
    print(n)                 # 1 3
</code></pre>"#,
            r#"<h3>match / case: 패턴의 문</h3>"#,
            r#"<p>Python 3.10부터 <code class="kw">match</code>는 <i>구조적 패턴 매칭</i>을 수행합니다. 이름만 바꾼 switch가 아닙니다. 시퀀스와 매핑을 분해하고, 이름을 묶고, <code class="kw">if</code>로 분기를 보호할 수 있습니다. 와일드카드 <code class="tp">_</code>는 무엇이든 맞으며 관용적인 기본 분기입니다.</p>"#,
            r#"<pre><code>command = ("move", 3)
match command:
    case ("move", steps):
        print(f"walking {steps}")
    case ("jump", height) if height &gt; 2:
        print("high jump")
    case _:
        print("waiting")
</code></pre>"#,
            r#"<p>주의할 점이 하나 있습니다. 맨 변수 이름을 쓰는 <code class="kw">case</code>는 <i>모든 것</i>과 일치하며 그 값을 묶습니다. 상수와의 비교가 아니라 포괄 분기처럼 동작합니다. 상수는 리터럴이나 점이 있는 이름(<code class="tp">Color.RED</code>)으로 써야 합니다. 긴 설명보다 짧은 실험이 더 값진 종류의 미묘함입니다.</p>"#,
            r#"<p>이 장의 진짜 기술은 키워드 암기가 아닙니다. 몇 개 되지도 않죠. 진짜 기술은 중첩을 얕게 유지하는 것입니다. 분기가 <code class="kw">return</code>, <code class="kw">continue</code>, <code class="kw">break</code>로 끝난다면 그 뒤 코드를 더 들여쓸 필요가 없습니다. 일찍 평평하게 펴면 제어 흐름이 계단이 아니라 강처럼 읽힙니다.</p>"#,
        ],
    },
];
