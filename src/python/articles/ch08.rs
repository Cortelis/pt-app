//! Chapter 8 — The Pythonic Path (iterators, generators, idioms).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "pythonic",
        lang: "en",
        title: "The Pythonic Path: Iterators, Generators and Idioms",
        paragraphs: &[
            r#"<p>«Pythonic» is not a synonym for «clever». It means code that uses the language's own grain: iteration instead of index arithmetic, comprehensions instead of accumulator loops, laziness instead of building intermediate lists. Pythonic code tends to be shorter <i>and</i> easier to read, because it says what it means with the vocabulary every Python programmer already shares.</p>"#,
            r#"<h3>The iteration protocol</h3>"#,
            r#"<p><code class="kw">for</code> is sugar over a two-method protocol. An <i>iterable</i> implements <code class="tp">__iter__</code>, which returns an <i>iterator</i>; the iterator implements <code class="tp">__next__</code>, which returns the next value or raises <code class="tp">StopIteration</code>. Anything that follows this protocol can be looped over, unpacked, passed to <code class="tp">sum()</code>, or turned into a list.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
it = iter(spells)         # iterator
print(next(it))           # fire
print(next(it))           # ice
print(next(it, "none"))   # none — default instead of StopIteration

for spell in spells:      # exactly the protocol above
    print(spell)
</code></pre>"#,
            r#"<p>Iterators are <b>single-use</b>. Once exhausted they stay exhausted; looping again requires a fresh iterator. This is why a generator that worked the first time appears empty the second time — a bug that looks like data loss and is actually correct protocol behaviour.</p>"#,
            r#"<h3>Generators: functions that pause</h3>"#,
            r#"<p>A function containing <code class="kw">yield</code> becomes a generator function. Calling it does not run the body; it returns a generator object. Each <code class="tp">next()</code> runs until the next <code class="kw">yield</code>, hands the value out, and freezes the entire local state until resumed. That is lazy evaluation with ordinary control flow — no callbacks, no frameworks.</p>"#,
            r#"<pre><code>def countdown(n):
    while n &gt; 0:
        yield n
        n -= 1

print(list(countdown(3)))     # [3, 2, 1]

def read_lines(path):
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            yield line.rstrip()
</code></pre>"#,
            r#"<p>The memory win is the point: a generator can stream a ten-gigabyte file one line at a time, while a list of the same lines would not fit in RAM. Generators can also be infinite — <code class="tp">itertools.count()</code> never ends — and that is safe as long as the consumer stops early (<code class="tp">islice</code>, <code class="kw">break</code>, <code class="tp">next()</code>).</p>"#,
            r#"<p><code class="kw">yield from</code> delegates to a sub-iterator, flattening nested generators without a loop. It is the idiomatic way to compose streams, and it also forwards <code class="tp">send()</code> and exceptions, which matters for coroutine-style code.</p>"#,
            r#"<h3>Generator expressions</h3>"#,
            r#"<p>Swap the brackets of a list comprehension for parentheses and you get a generator expression: same syntax, lazy evaluation, no intermediate list. Use it when the consumer only needs one pass — <code class="tp">sum</code>, <code class="tp">any</code>, <code class="tp">max</code>, <code class="tp">"".join</code>.</p>"#,
            r#"<pre><code>total = sum(n * n for n in range(10))        # lazy
names = ", ".join(w.upper() for w in ["a", "b"])
first_big = next(n for n in range(100) if n % 17 == 0)
</code></pre>"#,
            r#"<p>Use a list when you need the values more than once, when you need <code class="tp">len()</code>, or when the comprehension is short enough that eager evaluation is simply easier to reason about. Laziness is a tool for large or infinite data, not a moral obligation.</p>"#,
            r#"<h3>map and filter versus comprehensions</h3>"#,
            r#"<p><code class="tp">map(func, iterable)</code> and <code class="tp">filter(pred, iterable)</code> are lazy and perfectly fine, but a comprehension usually reads better when the operation is an expression rather than a named function. Keep <code class="tp">map</code> for the case where the function already exists — <code class="tp">map(int, parts)</code> is hard to beat.</p>"#,
            r#"<pre><code>parts = ["1", "2", "3"]
print(list(map(int, parts)))                  # [1, 2, 3]
print([int(p) for p in parts])                # same, more explicit

print(list(filter(None, [0, 1, "", "x"])))    # [1, 'x']
print([x for x in [0, 1, "", "x"] if x])      # same
</code></pre>"#,
            r#"<h3>Sorting with keys</h3>"#,
            r#"<p><code class="tp">sorted()</code> and <code class="tp">list.sort()</code> are stable: equal elements keep their original relative order. The <code class="tp">key</code> argument takes a function applied once per element, and the results are compared — which is why <code class="tp">key=len</code> sorts by length and <code class="tp">key=str.lower</code> sorts case-insensitively.</p>"#,
            r#"<pre><code>words = ["Crab", "garden", "fig"]
print(sorted(words, key=str.lower))
print(sorted(words, key=len, reverse=True))

people = [("Ferris", 3), ("Pinchy", 1)]
print(sorted(people, key=lambda p: p[1]))

from operator import itemgetter
print(sorted(people, key=itemgetter(1)))
</code></pre>"#,
            r#"<p>For multi-criteria sorting, return a tuple from the key: <code class="tp">key=lambda p: (p.age, p.name)</code>. Because tuples compare element by element, this sorts by age and breaks ties by name — no custom comparator needed. Python 3 removed <code class="tp">cmp</code> for exactly this reason.</p>"#,
            r#"<h3>any and all: short-circuit thinking</h3>"#,
            r#"<p><code class="tp">any()</code> stops at the first truthy element; <code class="tp">all()</code> stops at the first falsy one. Both accept generator expressions, so the short-circuit actually saves work — the generator never produces the elements after the decision is made.</p>"#,
            r#"<pre><code>numbers = [2, 4, 6]
print(all(n % 2 == 0 for n in numbers))   # True
print(any(n &gt; 5 for n in numbers))        # True

print(all([]))    # True  — vacuously true
print(any([]))    # False
</code></pre>"#,
            r#"<p>The empty-case behaviour surprises people: <code class="tp">all([])</code> is <code class="kw">True</code> because there is no counterexample. That is not a quirk to memorise but a consequence of the definition — «every element satisfies P» is true when there are no elements.</p>"#,
            r#"<h3>The walrus operator</h3>"#,
            r#"<p><code class="tp">:=</code> assigns inside an expression and returns the value. It exists for one specific annoyance: computing something, testing it, and needing the value afterwards — which used to require either a double computation or an awkward pre-assignment outside the loop.</p>"#,
            r#"<pre><code>line = "ferris"
if (n := len(line)) &gt; 3:
    print("long name:", n)

while (chunk := fh.read(1024)):
    process(chunk)
</code></pre>"#,
            r#"<p>Use it sparingly. A walrus inside a comprehension can save a repeated call, but two walruses on one line turn readable code into a puzzle. The operator removes duplication; it should not remove clarity.</p>"#,
            r#"<h3>Unpacking, and the shape of data</h3>"#,
            r#"<p>Unpacking mirrors the structure of the data on the left of the equals sign. Star-unpacking collects «the rest» into a list, which is handy for head/tail processing, and nested patterns work as deep as the data goes.</p>"#,
            r#"<pre><code>first, *middle, last = [1, 2, 3, 4, 5]
print(first, middle, last)      # 1 [2, 3, 4] 5

(a, b), (c, d) = (1, 2), (3, 4)
print(a, b, c, d)

def draw(x, y, *, color="black"):
    return f"{color} at {x},{y}"

draw(1, 2, color="red")
</code></pre>"#,
            r#"<h3>Modules, __main__, and the shape of a project</h3>"#,
            r#"<p>Every <code class="tp">.py</code> file is a module, and <code class="kw">import</code> executes it once, caching the result in <code class="tp">sys.modules</code>. The <code class="tp">if __name__ == "__main__":</code> guard separates «run me directly» from «import me», so a module can be both a library and a script without side effects on import.</p>"#,
            r#"<pre><code># garden.py
def main():
    print("garden is running")

if __name__ == "__main__":
    main()
</code></pre>"#,
            r#"<p>The standard library is the real reason Python feels fast to write: <code class="kw">pathlib</code>, <code class="kw">json</code>, <code class="kw">csv</code>, <code class="kw">datetime</code>, <code class="kw">collections</code>, <code class="kw">itertools</code>, <code class="kw">functools</code>, <code class="kw">re</code>, <code class="kw">argparse</code>, <code class="kw">logging</code>, <code class="kw">unittest</code>. Before adding a dependency, check whether the battery is already included. For third-party packages, a virtual environment keeps each project's dependencies separate: <code class="tp">python -m venv .venv</code>, activate it, then <code class="tp">pip install</code>.</p>"#,
            r#"<p>If this chapter has one theme, it is <i>say it once</i>. Iterate over values, not indexes. Let the generator produce values when they are needed. Let the key function describe the sort. Let <code class="tp">any</code> stop as soon as the answer is known. Code written this way is shorter not because it is golfed, but because it stops repeating what the language already knows how to do — and that is the whole of the Pythonic path.</p>"#,
        ],
    },
    Article {
        chapter_id: "pythonic",
        lang: "ru",
        title: "Питонический путь: итераторы, генераторы и идиомы",
        paragraphs: &[
            r#"<p>«Питонический» — не синоним «хитроумного». Это код, который идёт по волокну самого языка: итерация вместо арифметики индексов, включения вместо циклов с аккумулятором, ленивость вместо построения промежуточных списков. Питонический код обычно короче <i>и</i> легче читается, потому что говорит то, что имеет в виду, словарём, который знаком каждому питонисту.</p>"#,
            r#"<h3>Протокол итерации</h3>"#,
            r#"<p><code class="kw">for</code> — это сахар над протоколом из двух методов. <i>Итерируемый объект</i> реализует <code class="tp">__iter__</code>, возвращающий <i>итератор</i>; итератор реализует <code class="tp">__next__</code>, который возвращает следующее значение или поднимает <code class="tp">StopIteration</code>. Всё, что следует этому протоколу, можно перебирать, распаковывать, передавать в <code class="tp">sum()</code> или превращать в список.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
it = iter(spells)         # итератор
print(next(it))           # fire
print(next(it))           # ice
print(next(it, "none"))   # none — значение по умолчанию

for spell in spells:      # ровно тот же протокол
    print(spell)
</code></pre>"#,
            r#"<p>Итераторы <b>одноразовые</b>. Исчерпавшись, они остаются исчерпанными; для нового прохода нужен новый итератор. Поэтому генератор, который сработал в первый раз, во второй выглядит пустым: баг, похожий на потерю данных, а на деле корректное поведение протокола.</p>"#,
            r#"<h3>Генераторы: функции, которые умеют паузу</h3>"#,
            r#"<p>Функция, содержащая <code class="kw">yield</code>, становится функцией-генератором. Вызов не выполняет тело, а возвращает объект-генератор. Каждый <code class="tp">next()</code> идёт до следующего <code class="kw">yield</code>, выдаёт значение и замораживает всё локальное состояние до возобновления. Это ленивое вычисление с обычным управлением потоком — без колбэков и фреймворков.</p>"#,
            r#"<pre><code>def countdown(n):
    while n &gt; 0:
        yield n
        n -= 1

print(list(countdown(3)))     # [3, 2, 1]

def read_lines(path):
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            yield line.rstrip()
</code></pre>"#,
            r#"<p>Выигрыш по памяти — в этом суть: генератор может потоково читать файл на десять гигабайт строку за строкой, а список тех же строк в память не влезет. Генераторы могут быть и бесконечными — <code class="tp">itertools.count()</code> не кончается никогда, — и это безопасно, пока потребитель останавливается рано (<code class="tp">islice</code>, <code class="kw">break</code>, <code class="tp">next()</code>).</p>"#,
            r#"<p><code class="kw">yield from</code> делегирует субитератору, разворачивая вложенные генераторы без цикла. Это идиоматический способ композиции потоков, и он ещё пробрасывает <code class="tp">send()</code> и исключения, что важно для кода в стиле корутин.</p>"#,
            r#"<h3>Генераторные выражения</h3>"#,
            r#"<p>Замени квадратные скобки спискового включения на круглые — получишь генераторное выражение: тот же синтаксис, ленивое вычисление, без промежуточного списка. Используй его, когда потребителю нужен один проход — <code class="tp">sum</code>, <code class="tp">any</code>, <code class="tp">max</code>, <code class="tp">"".join</code>.</p>"#,
            r#"<pre><code>total = sum(n * n for n in range(10))        # лениво
names = ", ".join(w.upper() for w in ["a", "b"])
first_big = next(n for n in range(100) if n % 17 == 0)
</code></pre>"#,
            r#"<p>Бери список, когда значения нужны больше одного раза, когда нужен <code class="tp">len()</code> или когда включение настолько короткое, что жадное вычисление просто проще осмыслить. Ленивость — инструмент для больших или бесконечных данных, а не моральная обязанность.</p>"#,
            r#"<h3>map и filter против включений</h3>"#,
            r#"<p><code class="tp">map(func, iterable)</code> и <code class="tp">filter(pred, iterable)</code> ленивы и вполне хороши, но включение обычно читается лучше, когда операция — выражение, а не именованная функция. Оставь <code class="tp">map</code> для случая, когда функция уже существует: <code class="tp">map(int, parts)</code> трудно превзойти.</p>"#,
            r#"<pre><code>parts = ["1", "2", "3"]
print(list(map(int, parts)))                  # [1, 2, 3]
print([int(p) for p in parts])                # то же, явнее

print(list(filter(None, [0, 1, "", "x"])))    # [1, 'x']
print([x for x in [0, 1, "", "x"] if x])      # то же
</code></pre>"#,
            r#"<h3>Сортировка по ключу</h3>"#,
            r#"<p><code class="tp">sorted()</code> и <code class="tp">list.sort()</code> устойчивы: равные элементы сохраняют исходный относительный порядок. Аргумент <code class="tp">key</code> принимает функцию, применяемую один раз к каждому элементу, и сравниваются результаты — поэтому <code class="tp">key=len</code> сортирует по длине, а <code class="tp">key=str.lower</code> — без учёта регистра.</p>"#,
            r#"<pre><code>words = ["Crab", "garden", "fig"]
print(sorted(words, key=str.lower))
print(sorted(words, key=len, reverse=True))

people = [("Ferris", 3), ("Pinchy", 1)]
print(sorted(people, key=lambda p: p[1]))

from operator import itemgetter
print(sorted(people, key=itemgetter(1)))
</code></pre>"#,
            r#"<p>Для сортировки по нескольким критериям возвращай из ключа кортеж: <code class="tp">key=lambda p: (p.age, p.name)</code>. Кортежи сравниваются поэлементно, поэтому сортировка идёт по возрасту, а ничьи разрешаются по имени — свой компаратор не нужен. Именно поэтому в Python 3 убрали <code class="tp">cmp</code>.</p>"#,
            r#"<h3>any и all: мышление коротким замыканием</h3>"#,
            r#"<p><code class="tp">any()</code> останавливается на первом истинном элементе; <code class="tp">all()</code> — на первом ложном. Оба принимают генераторные выражения, поэтому короткое замыкание реально экономит работу: генератор вообще не порождает элементы после принятого решения.</p>"#,
            r#"<pre><code>numbers = [2, 4, 6]
print(all(n % 2 == 0 for n in numbers))   # True
print(any(n &gt; 5 for n in numbers))        # True

print(all([]))    # True  — истинно по пустоте
print(any([]))    # False
</code></pre>"#,
            r#"<p>Поведение на пустом случае удивляет: <code class="tp">all([])</code> равно <code class="kw">True</code>, потому что контрпримера нет. Это не причуда для заучивания, а следствие определения: «каждый элемент удовлетворяет P» истинно, когда элементов нет.</p>"#,
            r#"<h3>Моржовый оператор</h3>"#,
            r#"<p><code class="tp">:=</code> присваивает внутри выражения и возвращает значение. Он существует ради одной конкретной досады: вычислить что-то, проверить это и потом нуждаться в значении — раньше это требовало либо двойного вычисления, либо неуклюжего присваивания перед циклом.</p>"#,
            r#"<pre><code>line = "ferris"
if (n := len(line)) &gt; 3:
    print("long name:", n)

while (chunk := fh.read(1024)):
    process(chunk)
</code></pre>"#,
            r#"<p>Используй его скупо. Морж внутри включения может сэкономить повторный вызов, но два моржа в одной строке превращают читаемый код в головоломку. Оператор убирает дублирование; он не должен убирать ясность.</p>"#,
            r#"<h3>Распаковка и форма данных</h3>"#,
            r#"<p>Распаковка повторяет структуру данных слева от знака равенства. Звёздная распаковка собирает «остальное» в список — удобно для обработки «голова и хвост», — а вложенные образцы работают на любую глубину данных.</p>"#,
            r#"<pre><code>first, *middle, last = [1, 2, 3, 4, 5]
print(first, middle, last)      # 1 [2, 3, 4] 5

(a, b), (c, d) = (1, 2), (3, 4)
print(a, b, c, d)

def draw(x, y, *, color="black"):
    return f"{color} at {x},{y}"

draw(1, 2, color="red")
</code></pre>"#,
            r#"<h3>Модули, __main__ и форма проекта</h3>"#,
            r#"<p>Каждый файл <code class="tp">.py</code> — модуль, и <code class="kw">import</code> выполняет его один раз, кэшируя результат в <code class="tp">sys.modules</code>. Защита <code class="tp">if __name__ == "__main__":</code> разделяет «запусти меня напрямую» и «импортируй меня», поэтому модуль может быть и библиотекой, и скриптом без побочных эффектов при импорте.</p>"#,
            r#"<pre><code># garden.py
def main():
    print("garden is running")

if __name__ == "__main__":
    main()
</code></pre>"#,
            r#"<p>Стандартная библиотека — настоящая причина, по которой на Python быстро писать: <code class="kw">pathlib</code>, <code class="kw">json</code>, <code class="kw">csv</code>, <code class="kw">datetime</code>, <code class="kw">collections</code>, <code class="kw">itertools</code>, <code class="kw">functools</code>, <code class="kw">re</code>, <code class="kw">argparse</code>, <code class="kw">logging</code>, <code class="kw">unittest</code>. Прежде чем добавлять зависимость, проверь, не входят ли батарейки в комплект. Для сторонних пакетов виртуальное окружение держит зависимости каждого проекта отдельно: <code class="tp">python -m venv .venv</code>, активировать, затем <code class="tp">pip install</code>.</p>"#,
            r#"<p>Если у этой главы одна тема, то это «скажи один раз». Итерируй по значениям, а не по индексам. Позволь генератору порождать значения тогда, когда они нужны. Позволь ключевой функции описать сортировку. Позволь <code class="tp">any</code> остановиться, как только ответ известен. Такой код короче не потому, что он «гольф», а потому что он перестаёт повторять то, что язык уже умеет, — в этом и весь питонический путь.</p>"#,
        ],
    },
    Article {
        chapter_id: "pythonic",
        lang: "ko",
        title: "파이썬다운 길: 이터레이터, 제너레이터, 관용구",
        paragraphs: &[
            r#"<p>'파이썬답다'는 '교묘하다'의 동의어가 아닙니다. 언어의 결을 따라가는 코드를 뜻합니다. 인덱스 산술 대신 이터레이션, 누적 루프 대신 컴프리헨션, 중간 리스트를 만드는 대신 게으름을 쓰는 것입니다. 파이썬다운 코드는 대개 더 짧고 <i>동시에</i> 더 읽기 쉽습니다. 모든 Python 프로그래머가 이미 공유하는 어휘로 의도를 말하기 때문입니다.</p>"#,
            r#"<h3>이터레이션 프로토콜</h3>"#,
            r#"<p><code class="kw">for</code>는 두 메서드 프로토콜 위의 설탕입니다. <i>이터러블</i>은 <code class="tp">__iter__</code>를 구현해 <i>이터레이터</i>를 돌려주고, 이터레이터는 <code class="tp">__next__</code>를 구현해 다음 값을 돌려주거나 <code class="tp">StopIteration</code>을 냅니다. 이 프로토콜을 따르는 것은 무엇이든 반복하고, 풀고, <code class="tp">sum()</code>에 넘기고, 리스트로 바꿀 수 있습니다.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
it = iter(spells)         # 이터레이터
print(next(it))           # fire
print(next(it))           # ice
print(next(it, "none"))   # none — StopIteration 대신 기본값

for spell in spells:      # 바로 위 프로토콜 그대로
    print(spell)
</code></pre>"#,
            r#"<p>이터레이터는 <b>일회용</b>입니다. 소진되면 소진된 채로 남고, 다시 반복하려면 새 이터레이터가 필요합니다. 처음에는 되던 제너레이터가 두 번째에 비어 보이는 이유입니다. 데이터 손실처럼 보이지만 실제로는 프로토콜의 올바른 동작입니다.</p>"#,
            r#"<h3>제너레이터: 멈출 줄 아는 함수</h3>"#,
            r#"<p><code class="kw">yield</code>를 포함한 함수는 제너레이터 함수가 됩니다. 호출해도 본문은 실행되지 않고 제너레이터 객체가 반환됩니다. <code class="tp">next()</code>마다 다음 <code class="kw">yield</code>까지 실행하고 값을 내보낸 뒤, 모든 지역 상태를 얼려 둡니다. 재개될 때까지요. 콜백도 프레임워크도 없는 게으른 평가입니다.</p>"#,
            r#"<pre><code>def countdown(n):
    while n &gt; 0:
        yield n
        n -= 1

print(list(countdown(3)))     # [3, 2, 1]

def read_lines(path):
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            yield line.rstrip()
</code></pre>"#,
            r#"<p>메모리 이득이 핵심입니다. 제너레이터는 10기가바이트 파일을 한 줄씩 흘려 읽을 수 있지만, 같은 줄들의 리스트는 램에 들어가지 않습니다. 제너레이터는 무한할 수도 있고(<code class="tp">itertools.count()</code>는 끝나지 않습니다), 소비자가 일찍 멈추는 한(<code class="tp">islice</code>, <code class="kw">break</code>, <code class="tp">next()</code>) 안전합니다.</p>"#,
            r#"<p><code class="kw">yield from</code>은 하위 이터레이터에 위임해 중첩 제너레이터를 루프 없이 펼칩니다. 흐름을 합성하는 관용적 방법이고, <code class="tp">send()</code>와 예외까지 전달하므로 코루틴 스타일 코드에서 중요합니다.</p>"#,
            r#"<h3>제너레이터 표현식</h3>"#,
            r#"<p>리스트 컴프리헨션의 대괄호를 소괄호로 바꾸면 제너레이터 표현식이 됩니다. 같은 문법, 게으른 평가, 중간 리스트 없음. 소비자가 한 번의 통과만 필요할 때 쓰세요. <code class="tp">sum</code>, <code class="tp">any</code>, <code class="tp">max</code>, <code class="tp">"".join</code> 같은 것들입니다.</p>"#,
            r#"<pre><code>total = sum(n * n for n in range(10))        # 게으름
names = ", ".join(w.upper() for w in ["a", "b"])
first_big = next(n for n in range(100) if n % 17 == 0)
</code></pre>"#,
            r#"<p>값을 두 번 이상 써야 하거나, <code class="tp">len()</code>이 필요하거나, 컴프리헨션이 짧아서 즉시 평가가 더 이해하기 쉬울 때는 리스트를 쓰세요. 게으름은 크거나 무한한 데이터를 위한 도구이지 도덕적 의무가 아닙니다.</p>"#,
            r#"<h3>map, filter 그리고 컴프리헨션</h3>"#,
            r#"<p><code class="tp">map(func, iterable)</code>과 <code class="tp">filter(pred, iterable)</code>은 게으르고 충분히 좋지만, 연산이 이름 있는 함수가 아니라 식일 때는 컴프리헨션이 대개 더 잘 읽힙니다. 함수가 이미 존재하는 경우에는 <code class="tp">map</code>을 남겨 두세요. <code class="tp">map(int, parts)</code>를 이기기는 어렵습니다.</p>"#,
            r#"<pre><code>parts = ["1", "2", "3"]
print(list(map(int, parts)))                  # [1, 2, 3]
print([int(p) for p in parts])                # 같지만 더 명시적

print(list(filter(None, [0, 1, "", "x"])))    # [1, 'x']
print([x for x in [0, 1, "", "x"] if x])      # 같음
</code></pre>"#,
            r#"<h3>키로 정렬하기</h3>"#,
            r#"<p><code class="tp">sorted()</code>와 <code class="tp">list.sort()</code>는 안정적입니다. 같은 값은 원래 상대 순서를 지킵니다. <code class="tp">key</code> 인자는 원소마다 한 번 적용되는 함수를 받고 그 결과를 비교합니다. 그래서 <code class="tp">key=len</code>은 길이로, <code class="tp">key=str.lower</code>는 대소문자 무시로 정렬합니다.</p>"#,
            r#"<pre><code>words = ["Crab", "garden", "fig"]
print(sorted(words, key=str.lower))
print(sorted(words, key=len, reverse=True))

people = [("Ferris", 3), ("Pinchy", 1)]
print(sorted(people, key=lambda p: p[1]))

from operator import itemgetter
print(sorted(people, key=itemgetter(1)))
</code></pre>"#,
            r#"<p>여러 기준으로 정렬하려면 키에서 튜플을 돌려주세요. <code class="tp">key=lambda p: (p.age, p.name)</code>입니다. 튜플은 원소별로 비교되므로 나이로 정렬하고 동점은 이름으로 깨 줍니다. 사용자 정의 비교자는 필요 없습니다. Python 3가 <code class="tp">cmp</code>를 없앤 이유가 바로 이것입니다.</p>"#,
            r#"<h3>any와 all: 단락 평가로 생각하기</h3>"#,
            r#"<p><code class="tp">any()</code>는 첫 참에서 멈추고, <code class="tp">all()</code>은 첫 거짓에서 멈춥니다. 둘 다 제너레이터 표현식을 받으므로 단락 평가가 실제로 일을 아낍니다. 결정이 내려진 뒤의 원소는 제너레이터가 아예 만들지 않습니다.</p>"#,
            r#"<pre><code>numbers = [2, 4, 6]
print(all(n % 2 == 0 for n in numbers))   # True
print(any(n &gt; 5 for n in numbers))        # True

print(all([]))    # True  — 공허하게 참
print(any([]))    # False
</code></pre>"#,
            r#"<p>빈 경우의 동작이 사람들을 놀라게 합니다. <code class="tp">all([])</code>는 <code class="kw">True</code>입니다. 반례가 없기 때문이죠. 암기할 변덕이 아니라 정의의 결과입니다. '모든 원소가 P를 만족한다'는 원소가 없을 때 참입니다.</p>"#,
            r#"<h3>바다코끼리 연산자</h3>"#,
            r#"<p><code class="tp">:=</code>는 식 안에서 대입하고 값을 돌려줍니다. 특정한 불편 하나를 위해 존재합니다. 무언가를 계산하고, 검사하고, 나중에 그 값이 필요한 경우입니다. 예전에는 두 번 계산하거나 루프 밖에서 어색하게 미리 대입해야 했습니다.</p>"#,
            r#"<pre><code>line = "ferris"
if (n := len(line)) &gt; 3:
    print("long name:", n)

while (chunk := fh.read(1024)):
    process(chunk)
</code></pre>"#,
            r#"<p>아껴 쓰세요. 컴프리헨션 안의 바다코끼리는 반복 호출을 줄여 주지만, 한 줄에 두 개가 있으면 읽히는 코드가 퍼즐이 됩니다. 이 연산자는 중복을 없애야 하고, 명확성을 없애서는 안 됩니다.</p>"#,
            r#"<h3>언패킹과 데이터의 형태</h3>"#,
            r#"<p>언패킹은 등호 왼쪽에서 데이터의 구조를 그대로 비춥니다. 별표 언패킹은 '나머지'를 리스트로 모아 머리/꼬리 처리에 편하고, 중첩 패턴은 데이터가 가는 만큼 깊이 동작합니다.</p>"#,
            r#"<pre><code>first, *middle, last = [1, 2, 3, 4, 5]
print(first, middle, last)      # 1 [2, 3, 4] 5

(a, b), (c, d) = (1, 2), (3, 4)
print(a, b, c, d)

def draw(x, y, *, color="black"):
    return f"{color} at {x},{y}"

draw(1, 2, color="red")
</code></pre>"#,
            r#"<h3>모듈, __main__, 그리고 프로젝트의 형태</h3>"#,
            r#"<p>모든 <code class="tp">.py</code> 파일은 모듈이고, <code class="kw">import</code>는 그것을 한 번 실행해 결과를 <code class="tp">sys.modules</code>에 캐시합니다. <code class="tp">if __name__ == "__main__":</code> 가드는 '직접 실행'과 '임포트'를 구분합니다. 그래서 모듈이 임포트 시 부수 효과 없이 라이브러리이자 스크립트가 될 수 있습니다.</p>"#,
            r#"<pre><code># garden.py
def main():
    print("garden is running")

if __name__ == "__main__":
    main()
</code></pre>"#,
            r#"<p>표준 라이브러리가 Python이 빠르게 느껴지는 진짜 이유입니다. <code class="kw">pathlib</code>, <code class="kw">json</code>, <code class="kw">csv</code>, <code class="kw">datetime</code>, <code class="kw">collections</code>, <code class="kw">itertools</code>, <code class="kw">functools</code>, <code class="kw">re</code>, <code class="kw">argparse</code>, <code class="kw">logging</code>, <code class="kw">unittest</code>. 의존성을 추가하기 전에 배터리가 이미 들어 있는지 확인하세요. 서드파티 패키지는 가상 환경으로 프로젝트마다 의존성을 분리합니다. <code class="tp">python -m venv .venv</code>로 만들고 활성화한 뒤 <code class="tp">pip install</code>입니다.</p>"#,
            r#"<p>이 장에 주제가 하나 있다면 '한 번만 말하라'입니다. 인덱스가 아니라 값을 반복하세요. 값이 필요할 때 제너레이터가 만들게 하세요. 키 함수가 정렬을 설명하게 하세요. 답이 밝혀지는 순간 <code class="tp">any</code>가 멈추게 하세요. 이렇게 쓴 코드가 짧은 이유는 골프를 쳐서가 아니라, 언어가 이미 아는 일을 반복하지 않기 때문입니다. 그것이 파이썬다운 길의 전부입니다.</p>"#,
        ],
    },
];
