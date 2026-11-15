//! Chapter 4 — Workshop of Functions (def, scope, closures, decorators).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "functions",
        lang: "en",
        title: "Workshop of Functions: Names, Scope and Decorators",
        paragraphs: &[
            r#"<p>A function is the smallest unit of reuse a language offers. It gives a name to a piece of work, hides the details behind that name, and lets the same logic run with different inputs. Python treats functions as ordinary objects — you can store them in lists, pass them to other functions, return them, and attach attributes to them. That single design decision is what makes decorators, callbacks and <code class="tp">sorted(key=...)</code> feel natural rather than bolted on.</p>"#,
            r#"<h3>def, call, return</h3>"#,
            r#"<p><code class="kw">def</code> creates a function object and binds it to a name. Nothing inside the body runs until you call it. <code class="kw">return</code> hands a value back and ends the call immediately; a function that reaches its last line without a return hands back <code class="kw">None</code>. That is not an error — it is a design choice, and it is why a missing <code class="kw">return</code> so often shows up later as <code class="tp">None</code> in output.</p>"#,
            r#"<pre><code>def double(n):
    return n * 2

def greet(name):
    print(f"Hello, {name}!")     # returns None

print(double(21))                # 42
print(greet("Ferris"))           # prints, then None
</code></pre>"#,
            r#"<p>Because functions are objects, a name is only a label. <code class="tp">alias = double</code> creates a second name for the same function; <code class="tp">double = 5</code> rebinds the name and leaves the original function object alive wherever else it is referenced. Functions have attributes too: <code class="tp">__name__</code>, <code class="tp">__doc__</code>, and whatever you attach yourself.</p>"#,
            r#"<h3>Parameters: positional, keyword, default</h3>"#,
            r#"<p>Arguments can be passed by position or by name. Default values make a parameter optional. The trap is that <b>defaults are evaluated once</b>, at definition time — not on every call. A mutable default therefore becomes shared state between calls, one of the most famous bugs in the language.</p>"#,
            r#"<pre><code>def add(item, bucket=[]):        # BUG: shared list
    bucket.append(item)
    return bucket

print(add(1))                    # [1]
print(add(2))                    # [1, 2]  — not [2]!

def add_ok(item, bucket=None):   # the idiom
    if bucket is None:
        bucket = []
    bucket.append(item)
    return bucket
</code></pre>"#,
            r#"<p>Use <code class="kw">None</code> as the sentinel and build the mutable object inside the body. The same rule explains why <code class="kw">def f(x=now())</code> freezes the timestamp at import time. Beyond defaults, two markers shape the signature: a bare <code class="tp">*</code> makes everything after it keyword-only, and a bare <code class="tp">/</code> makes everything before it positional-only.</p>"#,
            r#"<h3>*args and **kwargs</h3>"#,
            r#"<p>One star collects extra positional arguments into a tuple; two stars collect extra keyword arguments into a dict. The names <code class="tp">args</code> and <code class="tp">kwargs</code> are convention, not syntax — what matters is the star. The same stars unpack at the call site, which is how one function forwards its arguments to another without knowing their shape.</p>"#,
            r#"<pre><code>def total(*numbers):
    return sum(numbers)

def show(**options):
    for key, value in options.items():
        print(key, value)

print(total(1, 2, 3))            # 6
show(color="orange", size=3)

pair = (4, 5)
print(total(*pair))              # 9 — unpacking at the call
</code></pre>"#,
            r#"<p>Forwarding is the real use case: <code class="tp">def wrapper(*args, **kwargs): return func(*args, **kwargs)</code> passes anything through untouched. This pattern is the backbone of decorators, and it is also how libraries keep their signatures flexible without breaking callers when they add parameters.</p>"#,
            r#"<h3>Scope: the LEGB rule</h3>"#,
            r#"<p>When Python looks up a name it searches four scopes in order: <b>L</b>ocal, <b>E</b>nclosing, <b>G</b>lobal, <b>B</b>uilt-in. Assignment inside a function creates a local name by default. To modify a module-level name you must declare <code class="kw">global</code>; to modify a name from an enclosing function you must declare <code class="kw">nonlocal</code>. Reading needs no declaration — only writing does.</p>"#,
            r#"<pre><code>score = 0

def add_point():
    global score          # without this: UnboundLocalError
    score += 1

def counter():
    count = 0
    def step():
        nonlocal count    # without this: UnboundLocalError
        count += 1
        return count
    return step
</code></pre>"#,
            r#"<p><code class="tp">UnboundLocalError</code> confuses beginners precisely because the name exists globally. The explanation is that <code class="kw">global</code>/<code class="kw">nonlocal</code> are about <i>binding</i>, and any assignment in a function makes the name local for the whole function body — including lines that run before the assignment. Prefer passing values in and returning them out; globals are a shared whiteboard that every function can scribble on.</p>"#,
            r#"<h3>Closures</h3>"#,
            r#"<p>An inner function that references a variable from its enclosing function is a <i>closure</i>. The variable does not disappear when the outer call ends: the function object keeps a reference to the cell. This is how factories and counters are built without classes.</p>"#,
            r#"<pre><code>def multiplier(factor):
    def apply(n):
        return n * factor      # `factor` lives in the closure
    return apply

triple = multiplier(3)
print(triple(7))               # 21
</code></pre>"#,
            r#"<p>Closures also explain the classic late-binding loop bug: lambdas created in a loop all see the <i>final</i> value of the loop variable, because they close over the variable, not over its value at creation time. The fix is a default argument — <code class="tp">lambda n, i=i: i</code> — which binds the current value immediately.</p>"#,
            r#"<h3>Decorators</h3>"#,
            r#"<p>A decorator is a function that takes a function and returns a replacement. The <code class="tp">@</code> syntax is pure sugar: <code class="tp">@logger</code> above <code class="kw">def cast()</code> means <code class="tp">cast = logger(cast)</code>. Use <code class="tp">functools.wraps</code> on the wrapper so the original name and docstring survive — otherwise debugging becomes a hunt through anonymous wrappers.</p>"#,
            r#"<pre><code>import functools

def logger(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("calling", func.__name__)
        return func(*args, **kwargs)
    return wrapper

@logger
def cast(spell):
    return f"casting {spell}"

print(cast("fire"))
</code></pre>"#,
            r#"<p>A decorator that takes its own arguments needs one more layer: the outer function receives the configuration and returns the actual decorator. That is why library decorators sometimes look like <code class="tp">@retry(times=3)</code> and sometimes like <code class="tp">@staticmethod</code> — one is a decorator factory, the other is a plain decorator.</p>"#,
            r#"<h3>Recursion</h3>"#,
            r#"<p>A recursive function calls itself on a smaller version of the problem. Two things must be true: there is a <b>base case</b> that returns without recursing, and every call moves strictly closer to it. Python does not optimise tail calls, and the default recursion limit is around a thousand frames, so deep recursion raises <code class="tp">RecursionError</code> rather than overflowing the C stack.</p>"#,
            r#"<pre><code>def factorial(n):
    if n &lt;= 1:            # base case
        return 1
    return n * factorial(n - 1)

print(factorial(5))       # 120
</code></pre>"#,
            r#"<p>For linear problems a loop is usually clearer and cheaper. Recursion earns its place on structures that are themselves recursive — trees, nested JSON, directory walks, parser grammars — where an iterative version would need an explicit stack and a lot more code.</p>"#,
            r#"<h3>Docstrings and functions as values</h3>"#,
            r#"<p>The first string inside a function becomes its docstring, available as <code class="tp">__doc__</code> and shown by <code class="tp">help()</code>. Write it for the next reader: what the function does, what it expects, what it returns. Type hints in the signature are documentation too, and they are checked by tools rather than by the interpreter.</p>"#,
            r#"<pre><code>def area(width: float, height: float) -&gt; float:
    """Return the area of a rectangle."""
    return width * height

print(area.__doc__)
print(sorted(["crab", "garden", "fig"], key=len))
</code></pre>"#,
            r#"<p>That last line is the payoff of first-class functions: <code class="kw">sorted</code> accepts a function as its <code class="tp">key</code> and calls it once per element. The same idea powers <code class="kw">map</code>, <code class="kw">filter</code>, callbacks in GUIs, and every plugin system you will ever meet. Once you can pass behaviour around as a value, a large class of designs becomes expressible in a few lines.</p>"#,
        ],
    },
    Article {
        chapter_id: "functions",
        lang: "ru",
        title: "Мастерская функций: имена, области видимости и декораторы",
        paragraphs: &[
            r#"<p>Функция — мельчайшая единица переиспользования, которую предлагает язык. Она даёт имя куску работы, прячет детали за этим именем и позволяет одной и той же логике работать с разными входами. Python обращается с функциями как с обычными объектами: их можно класть в списки, передавать в другие функции, возвращать и вешать на них атрибуты. Именно это решение делает декораторы, колбэки и <code class="tp">sorted(key=...)</code> естественными, а не прикрученными сбоку.</p>"#,
            r#"<h3>def, вызов, return</h3>"#,
            r#"<p><code class="kw">def</code> создаёт объект-функцию и связывает его с именем. Ничто внутри тела не выполняется, пока ты не вызовешь функцию. <code class="kw">return</code> возвращает значение и немедленно завершает вызов; функция, дошедшая до последней строки без return, возвращает <code class="kw">None</code>. Это не ошибка, а проектное решение — и поэтому забытый <code class="kw">return</code> так часто всплывает позже как <code class="tp">None</code> в выводе.</p>"#,
            r#"<pre><code>def double(n):
    return n * 2

def greet(name):
    print(f"Hello, {name}!")     # возвращает None

print(double(21))                # 42
print(greet("Ferris"))           # печатает, затем None
</code></pre>"#,
            r#"<p>Поскольку функции — объекты, имя лишь ярлык. <code class="tp">alias = double</code> создаёт второе имя для той же функции; <code class="tp">double = 5</code> перепривязывает имя и оставляет исходный объект-функцию живым везде, где на него ещё ссылаются. У функций есть и атрибуты: <code class="tp">__name__</code>, <code class="tp">__doc__</code> и всё, что ты повесишь сам.</p>"#,
            r#"<h3>Параметры: позиционные, именованные, по умолчанию</h3>"#,
            r#"<p>Аргументы можно передавать по позиции или по имени. Значения по умолчанию делают параметр необязательным. Ловушка в том, что <b>значения по умолчанию вычисляются один раз</b>, при определении, а не при каждом вызове. Изменяемое значение по умолчанию становится общим состоянием между вызовами — одна из самых известных ошибок в языке.</p>"#,
            r#"<pre><code>def add(item, bucket=[]):        # БАГ: общий список
    bucket.append(item)
    return bucket

print(add(1))                    # [1]
print(add(2))                    # [1, 2]  — не [2]!

def add_ok(item, bucket=None):   # идиома
    if bucket is None:
        bucket = []
    bucket.append(item)
    return bucket
</code></pre>"#,
            r#"<p>Используй <code class="kw">None</code> как маркер и создавай изменяемый объект внутри тела. То же правило объясняет, почему <code class="kw">def f(x=now())</code> замораживает время импорта. Помимо значений по умолчанию сигнатуру формируют два маркера: голая <code class="tp">*</code> делает всё после себя только именованным, а голая <code class="tp">/</code> делает всё до себя только позиционным.</p>"#,
            r#"<h3>*args и **kwargs</h3>"#,
            r#"<p>Одна звезда собирает лишние позиционные аргументы в кортеж; две звезды собирают лишние именованные в словарь. Имена <code class="tp">args</code> и <code class="tp">kwargs</code> — соглашение, а не синтаксис; важна звезда. Те же звёзды распаковывают при вызове — так функция передаёт свои аргументы дальше, не зная их формы.</p>"#,
            r#"<pre><code>def total(*numbers):
    return sum(numbers)

def show(**options):
    for key, value in options.items():
        print(key, value)

print(total(1, 2, 3))            # 6
show(color="orange", size=3)

pair = (4, 5)
print(total(*pair))              # 9 — распаковка при вызове
</code></pre>"#,
            r#"<p>Настоящий сценарий — проброс: <code class="tp">def wrapper(*args, **kwargs): return func(*args, **kwargs)</code> передаёт что угодно без изменений. Этот шаблон — основа декораторов, и он же позволяет библиотекам расширять сигнатуры, не ломая вызывающий код.</p>"#,
            r#"<h3>Области видимости: правило LEGB</h3>"#,
            r#"<p>Ища имя, Python проходит четыре области по порядку: <b>L</b>ocal, <b>E</b>nclosing, <b>G</b>lobal, <b>B</b>uilt-in. Присваивание внутри функции по умолчанию создаёт локальное имя. Чтобы изменить имя уровня модуля, нужно объявить <code class="kw">global</code>; чтобы изменить имя из объемлющей функции — <code class="kw">nonlocal</code>. Чтение объявления не требует, только запись.</p>"#,
            r#"<pre><code>score = 0

def add_point():
    global score          # без этого: UnboundLocalError
    score += 1

def counter():
    count = 0
    def step():
        nonlocal count    # без этого: UnboundLocalError
        count += 1
        return count
    return step
</code></pre>"#,
            r#"<p><code class="tp">UnboundLocalError</code> сбивает новичков именно потому, что имя существует глобально. Объяснение: <code class="kw">global</code>/<code class="kw">nonlocal</code> — про <i>связывание</i>, и любое присваивание в функции делает имя локальным для всего тела, включая строки, которые выполняются до присваивания. Предпочитай передавать значения внутрь и возвращать наружу; глобальные переменные — общая доска, на которой может писать любая функция.</p>"#,
            r#"<h3>Замыкания</h3>"#,
            r#"<p>Внутренняя функция, ссылающаяся на переменную объемлющей функции, — это <i>замыкание</i>. Переменная не исчезает, когда внешний вызов завершается: объект-функция держит ссылку на ячейку. Так строят фабрики и счётчики без классов.</p>"#,
            r#"<pre><code>def multiplier(factor):
    def apply(n):
        return n * factor      # `factor` живёт в замыкании
    return apply

triple = multiplier(3)
print(triple(7))               # 21
</code></pre>"#,
            r#"<p>Замыкания объясняют и классический баг позднего связывания: лямбды, созданные в цикле, все видят <i>последнее</i> значение переменной цикла, потому что замыкаются на переменную, а не на её значение в момент создания. Лечится аргументом по умолчанию — <code class="tp">lambda n, i=i: i</code>, — который связывает текущее значение сразу.</p>"#,
            r#"<h3>Декораторы</h3>"#,
            r#"<p>Декоратор — функция, которая принимает функцию и возвращает замену. Синтаксис <code class="tp">@</code> — чистый сахар: <code class="tp">@logger</code> над <code class="kw">def cast()</code> означает <code class="tp">cast = logger(cast)</code>. Ставь <code class="tp">functools.wraps</code> на обёртку, чтобы исходные имя и docstring выжили — иначе отладка превращается в охоту за анонимными обёртками.</p>"#,
            r#"<pre><code>import functools

def logger(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("calling", func.__name__)
        return func(*args, **kwargs)
    return wrapper

@logger
def cast(spell):
    return f"casting {spell}"

print(cast("fire"))
</code></pre>"#,
            r#"<p>Декоратору со своими аргументами нужен ещё один слой: внешняя функция принимает конфигурацию и возвращает собственно декоратор. Поэтому библиотечные декораторы выглядят то как <code class="tp">@retry(times=3)</code>, то как <code class="tp">@staticmethod</code>: первый — фабрика декораторов, второй — обычный декоратор.</p>"#,
            r#"<h3>Рекурсия</h3>"#,
            r#"<p>Рекурсивная функция вызывает себя на меньшей версии задачи. Должны выполняться два условия: есть <b>базовый случай</b>, возвращающийся без рекурсии, и каждый вызов строго приближает к нему. Python не оптимизирует хвостовые вызовы, а предел рекурсии по умолчанию — около тысячи кадров, поэтому глубокая рекурсия даёт <code class="tp">RecursionError</code>, а не переполнение стека C.</p>"#,
            r#"<pre><code>def factorial(n):
    if n &lt;= 1:            # базовый случай
        return 1
    return n * factorial(n - 1)

print(factorial(5))       # 120
</code></pre>"#,
            r#"<p>Для линейных задач цикл обычно яснее и дешевле. Рекурсия оправдана на структурах, которые сами рекурсивны: деревья, вложенный JSON, обход каталогов, грамматики парсеров — там итеративная версия потребовала бы явного стека и куда больше кода.</p>"#,
            r#"<h3>Docstring'и и функции как значения</h3>"#,
            r#"<p>Первая строка внутри функции становится её docstring'ом: доступна как <code class="tp">__doc__</code> и показывается <code class="tp">help()</code>. Пиши её для следующего читателя: что функция делает, что ожидает, что возвращает. Аннотации типов в сигнатуре — тоже документация, но их проверяют инструменты, а не интерпретатор.</p>"#,
            r#"<pre><code>def area(width: float, height: float) -&gt; float:
    """Return the area of a rectangle."""
    return width * height

print(area.__doc__)
print(sorted(["crab", "garden", "fig"], key=len))
</code></pre>"#,
            r#"<p>Последняя строка — это и есть выгода от функций как объектов: <code class="kw">sorted</code> принимает функцию в качестве <code class="tp">key</code> и вызывает её для каждого элемента. Та же идея питает <code class="kw">map</code>, <code class="kw">filter</code>, колбэки в GUI и любую систему плагинов, которую ты встретишь. Как только поведение можно передавать как значение, огромный класс архитектур выражается в несколько строк.</p>"#,
        ],
    },
    Article {
        chapter_id: "functions",
        lang: "ko",
        title: "함수의 공방: 이름, 범위, 데코레이터",
        paragraphs: &[
            r#"<p>함수는 언어가 제공하는 가장 작은 재사용 단위입니다. 작업 덩어리에 이름을 주고, 그 이름 뒤로 세부를 감추고, 같은 논리를 다른 입력으로 실행하게 합니다. Python은 함수를 평범한 객체로 다룹니다. 리스트에 담고, 다른 함수에 넘기고, 반환하고, 속성을 붙일 수 있습니다. 이 한 가지 설계 결정이 데코레이터와 콜백, <code class="tp">sorted(key=...)</code>를 자연스럽게 만듭니다.</p>"#,
            r#"<h3>def, 호출, return</h3>"#,
            r#"<p><code class="kw">def</code>는 함수 객체를 만들고 이름에 묶습니다. 본문 안의 어떤 것도 호출 전에는 실행되지 않습니다. <code class="kw">return</code>은 값을 돌려주고 호출을 즉시 끝냅니다. return 없이 마지막 줄에 도달한 함수는 <code class="kw">None</code>을 돌려줍니다. 오류가 아니라 설계 선택이고, 그래서 return을 빠뜨린 함수가 나중에 출력에서 <code class="tp">None</code>으로 자주 나타납니다.</p>"#,
            r#"<pre><code>def double(n):
    return n * 2

def greet(name):
    print(f"Hello, {name}!")     # None을 돌려줌

print(double(21))                # 42
print(greet("Ferris"))           # 출력 후 None
</code></pre>"#,
            r#"<p>함수가 객체이므로 이름은 이름표일 뿐입니다. <code class="tp">alias = double</code>은 같은 함수에 두 번째 이름을 만들고, <code class="tp">double = 5</code>는 이름을 다시 묶으면서 원래 함수 객체는 다른 참조가 있는 한 살아 있습니다. 함수에는 속성도 있습니다. <code class="tp">__name__</code>, <code class="tp">__doc__</code>, 그리고 직접 붙인 것들입니다.</p>"#,
            r#"<h3>매개변수: 위치, 키워드, 기본값</h3>"#,
            r#"<p>인자는 위치로도 이름으로도 전달할 수 있습니다. 기본값은 매개변수를 선택 사항으로 만듭니다. 함정은 <b>기본값이 정의 시점에 한 번만 평가</b>된다는 점입니다. 호출마다가 아닙니다. 그래서 변경 가능한 기본값은 호출 사이에 공유 상태가 됩니다. 이 언어에서 가장 유명한 버그 중 하나죠.</p>"#,
            r#"<pre><code>def add(item, bucket=[]):        # 버그: 공유 리스트
    bucket.append(item)
    return bucket

print(add(1))                    # [1]
print(add(2))                    # [1, 2]  — [2]가 아님!

def add_ok(item, bucket=None):   # 관용구
    if bucket is None:
        bucket = []
    bucket.append(item)
    return bucket
</code></pre>"#,
            r#"<p><code class="kw">None</code>을 표식으로 쓰고 변경 가능한 객체는 본문 안에서 만드세요. 같은 규칙이 <code class="kw">def f(x=now())</code>가 임포트 시각을 고정하는 이유도 설명합니다. 기본값 외에 두 표식이 시그니처를 만듭니다. 맨 <code class="tp">*</code>는 뒤를 키워드 전용으로, 맨 <code class="tp">/</code>는 앞을 위치 전용으로 만듭니다.</p>"#,
            r#"<h3>*args와 **kwargs</h3>"#,
            r#"<p>별표 하나는 남는 위치 인자를 튜플로 모으고, 별표 둘은 남는 키워드 인자를 딕셔너리로 모읍니다. <code class="tp">args</code>와 <code class="tp">kwargs</code>라는 이름은 관례일 뿐 문법이 아닙니다. 중요한 것은 별표입니다. 같은 별표가 호출 지점에서 풀어내기도 합니다. 함수가 자기 인자의 모양을 모른 채 다른 함수로 넘기는 방법이죠.</p>"#,
            r#"<pre><code>def total(*numbers):
    return sum(numbers)

def show(**options):
    for key, value in options.items():
        print(key, value)

print(total(1, 2, 3))            # 6
show(color="orange", size=3)

pair = (4, 5)
print(total(*pair))              # 9 — 호출 시 풀기
</code></pre>"#,
            r#"<p>진짜 쓰임은 전달입니다. <code class="tp">def wrapper(*args, **kwargs): return func(*args, **kwargs)</code>는 무엇이든 그대로 넘깁니다. 이 패턴이 데코레이터의 척추이고, 라이브러리가 호출자를 깨뜨리지 않고 시그니처를 확장하는 방법이기도 합니다.</p>"#,
            r#"<h3>범위: LEGB 규칙</h3>"#,
            r#"<p>이름을 찾을 때 Python은 네 범위를 순서대로 봅니다. <b>L</b>ocal, <b>E</b>nclosing, <b>G</b>lobal, <b>B</b>uilt-in입니다. 함수 안의 대입은 기본적으로 지역 이름을 만듭니다. 모듈 수준 이름을 바꾸려면 <code class="kw">global</code>, 감싸는 함수의 이름을 바꾸려면 <code class="kw">nonlocal</code>을 선언해야 합니다. 읽기에는 선언이 필요 없고 쓰기에만 필요합니다.</p>"#,
            r#"<pre><code>score = 0

def add_point():
    global score          # 없으면 UnboundLocalError
    score += 1

def counter():
    count = 0
    def step():
        nonlocal count    # 없으면 UnboundLocalError
        count += 1
        return count
    return step
</code></pre>"#,
            r#"<p><code class="tp">UnboundLocalError</code>가 초보자를 헷갈리게 하는 이유는 이름이 전역에 존재하기 때문입니다. 설명은 이렇습니다. <code class="kw">global</code>/<code class="kw">nonlocal</code>은 <i>바인딩</i>에 관한 것이고, 함수 안의 어떤 대입이든 그 이름을 함수 본문 전체에서 지역으로 만듭니다. 대입보다 먼저 실행되는 줄까지 포함해서요. 값을 안으로 넘기고 밖으로 돌려받는 편이 좋습니다. 전역 변수는 모든 함수가 낙서할 수 있는 공용 화이트보드입니다.</p>"#,
            r#"<h3>클로저</h3>"#,
            r#"<p>감싸는 함수의 변수를 참조하는 안쪽 함수가 <i>클로저</i>입니다. 바깥 호출이 끝나도 변수는 사라지지 않습니다. 함수 객체가 셀에 대한 참조를 들고 있기 때문입니다. 클래스 없이 팩토리와 카운터를 만드는 방법입니다.</p>"#,
            r#"<pre><code>def multiplier(factor):
    def apply(n):
        return n * factor      # `factor`는 클로저에 산다
    return apply

triple = multiplier(3)
print(triple(7))               # 21
</code></pre>"#,
            r#"<p>클로저는 고전적인 늦은 바인딩 루프 버그도 설명합니다. 루프 안에서 만든 람다들은 모두 루프 변수의 <i>마지막</i> 값을 봅니다. 변수에 클로저를 걸었지, 생성 시점의 값에 건 것이 아니기 때문입니다. 해결책은 기본 인자입니다. <code class="tp">lambda n, i=i: i</code>는 현재 값을 즉시 묶습니다.</p>"#,
            r#"<h3>데코레이터</h3>"#,
            r#"<p>데코레이터는 함수를 받아 대체물을 돌려주는 함수입니다. <code class="tp">@</code> 문법은 순수한 설탕입니다. <code class="kw">def cast()</code> 위의 <code class="tp">@logger</code>는 <code class="tp">cast = logger(cast)</code>를 뜻합니다. 래퍼에 <code class="tp">functools.wraps</code>를 붙여 원래 이름과 독스트링을 지키세요. 그러지 않으면 디버깅이 익명 래퍼를 쫓는 일이 됩니다.</p>"#,
            r#"<pre><code>import functools

def logger(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("calling", func.__name__)
        return func(*args, **kwargs)
    return wrapper

@logger
def cast(spell):
    return f"casting {spell}"

print(cast("fire"))
</code></pre>"#,
            r#"<p>자기 인자를 받는 데코레이터에는 층이 하나 더 필요합니다. 바깥 함수가 설정을 받고 실제 데코레이터를 돌려주는 구조죠. 라이브러리 데코레이터가 어떤 때는 <code class="tp">@retry(times=3)</code>처럼, 어떤 때는 <code class="tp">@staticmethod</code>처럼 보이는 이유입니다. 하나는 데코레이터 팩토리, 다른 하나는 평범한 데코레이터입니다.</p>"#,
            r#"<h3>재귀</h3>"#,
            r#"<p>재귀 함수는 문제의 더 작은 버전에서 자기 자신을 호출합니다. 두 가지가 성립해야 합니다. 재귀 없이 반환하는 <b>기저 조건</b>이 있어야 하고, 모든 호출이 그곳에 엄격히 가까워져야 합니다. Python은 꼬리 호출을 최적화하지 않고 기본 재귀 한도가 약 천 프레임이라, 깊은 재귀는 C 스택 넘침이 아니라 <code class="tp">RecursionError</code>를 냅니다.</p>"#,
            r#"<pre><code>def factorial(n):
    if n &lt;= 1:            # 기저 조건
        return 1
    return n * factorial(n - 1)

print(factorial(5))       # 120
</code></pre>"#,
            r#"<p>선형 문제에는 대개 루프가 더 명확하고 쌉니다. 재귀는 스스로 재귀적인 구조에서 값을 합니다. 트리, 중첩 JSON, 디렉터리 순회, 파서 문법 같은 것들이죠. 반복 버전은 명시적 스택과 훨씬 많은 코드를 요구했을 겁니다.</p>"#,
            r#"<h3>독스트링과 값으로서의 함수</h3>"#,
            r#"<p>함수 안의 첫 문자열이 독스트링이 되어 <code class="tp">__doc__</code>으로 접근되고 <code class="tp">help()</code>에 보입니다. 다음 읽는 사람을 위해 쓰세요. 무엇을 하고, 무엇을 기대하고, 무엇을 돌려주는지. 시그니처의 타입 힌트도 문서입니다. 다만 인터프리터가 아니라 도구가 검사합니다.</p>"#,
            r#"<pre><code>def area(width: float, height: float) -&gt; float:
    """Return the area of a rectangle."""
    return width * height

print(area.__doc__)
print(sorted(["crab", "garden", "fig"], key=len))
</code></pre>"#,
            r#"<p>마지막 줄이 일등 시민 함수의 보상입니다. <code class="kw">sorted</code>는 함수를 <code class="tp">key</code>로 받아 원소마다 한 번씩 호출합니다. 같은 아이디어가 <code class="kw">map</code>, <code class="kw">filter</code>, GUI 콜백, 그리고 앞으로 만날 모든 플러그인 시스템을 움직입니다. 행동을 값으로 넘길 수 있게 되면 거대한 설계 부류가 몇 줄로 표현됩니다.</p>"#,
        ],
    },
];
