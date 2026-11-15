//! Chapter 3 — The Collector's Satchel (lists, tuples, dicts, sets).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "collections",
        lang: "en",
        title: "The Collector's Satchel: Lists, Tuples, Dicts and Sets",
        paragraphs: &[
            r#"<p>Programs are mostly bookkeeping: many things, kept in some order, found again quickly. The choice of container decides which operations feel free and which feel expensive, and that choice is made long before anyone profiles the code. Python gives you four built-in containers, each with a distinct personality: <b>list</b>, <b>tuple</b>, <b>dict</b> and <b>set</b>.</p>"#,
            r#"<h3>Lists: ordered, mutable, cheap at the end</h3>"#,
            r#"<p>A list is a dynamic array of references. Appending is amortised constant time — occasionally the array reallocates and copies, but averaged over many appends it stays cheap. Inserting or deleting at the <i>front</i> is linear, because every following element must shift. If you need a queue, use <code class="kw">collections.deque</code>; if you need fast membership tests, a set is the answer.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
spells.append("wind")        # ["fire", "ice", "wind"]
spells.insert(0, "earth")    # O(n) — shifts everything
last = spells.pop()          # "wind", list is shorter now
print(len(spells), spells[0])
</code></pre>"#,
            r#"<p>Watch the return values: mutating methods usually return <code class="kw">None</code>. <code class="tp">spells.sort()</code> sorts in place and gives nothing back, while <code class="tp">sorted(spells)</code> returns a new list and leaves the original alone. The same pair exists for <code class="tp">reverse()</code> / <code class="tp">reversed()</code>. Writing <code class="tp">spells = spells.sort()</code> is a classic way to end up with <code class="kw">None</code>.</p>"#,
            r#"<h3>Indexing, slicing, and the copy question</h3>"#,
            r#"<p>Indexes start at 0 and accept negatives, counting from the end. A slice <code class="tp">start:stop:step</code> returns a <b>new list</b> — which makes <code class="tp">a[:]</code> the shortest way to make a shallow copy. Omitting <code class="tp">start</code> means «from the beginning», omitting <code class="tp">stop</code> means «to the end», and a step of -1 walks backwards.</p>"#,
            r#"<pre><code>letters = ["a", "b", "c", "d", "e"]
print(letters[0], letters[-1])    # a e
print(letters[1:3])               # ['b', 'c']
print(letters[::2])               # ['a', 'c', 'e']
print(letters[::-1])              # reversed copy
copy = letters[:]                 # shallow copy
</code></pre>"#,
            r#"<p>«Shallow» is the important word. The new list has its own slots, but the objects inside are shared. For a list of strings or numbers that is invisible; for a list of lists it means editing a nested row edits it in both copies. <code class="kw">copy.deepcopy()</code> is the escape hatch when nesting goes deeper than one level.</p>"#,
            r#"<h3>Tuples: the immutable record</h3>"#,
            r#"<p>A tuple is an immutable sequence. You cannot append, remove or reassign — which makes it perfect for values that are conceptually one thing: a coordinate, an RGB colour, a database row, a function returning several results. Immutability also makes a tuple hashable (when its contents are), so tuples can be dictionary keys and set members.</p>"#,
            r#"<pre><code>point = (3, 5)
x, y = point                  # unpacking
first, *rest = (1, 2, 3, 4)   # first=1, rest=[2, 3]

a, b = 1, 2
a, b = b, a                   # swap without a temp variable
</code></pre>"#,
            r#"<p>Parentheses are not what makes a tuple — the comma is. <code class="tp">single = (42,)</code> is a one-element tuple; <code class="tp">single = (42)</code> is just the number 42 in parentheses. That trailing comma has confused every Python programmer at least once.</p>"#,
            r#"<h3>Dictionaries: the labelled shelf</h3>"#,
            r#"<p>A dict is a hash table mapping keys to values, with average constant-time lookup, insertion and deletion. Since Python 3.7 it also <b>preserves insertion order</b>, so it doubles as an ordered mapping. Keys must be hashable — strings, numbers, tuples of hashables — while values may be anything at all.</p>"#,
            r#"<pre><code>bag = {"coins": 10, "gems": 3}
bag["rope"] = 1                 # insert or overwrite
print(bag.get("torch", 0))      # 0 — no KeyError
print(bag["coins"])             # KeyError if missing

for key, value in bag.items():
    print(key, value)
</code></pre>"#,
            r#"<p>The difference between <code class="tp">bag["torch"]</code> and <code class="tp">bag.get("torch")</code> is philosophical: brackets assert the key exists, <code class="tp">get</code> admits it might not. Use brackets when a missing key is a bug you want to hear about, and <code class="tp">get</code> when absence is a normal state. For counters, <code class="kw">collections.Counter</code> and <code class="kw">collections.defaultdict</code> remove the boilerplate entirely.</p>"#,
            r#"<h3>Sets: uniqueness by contract</h3>"#,
            r#"<p>A set stores unique hashable elements with no order and constant-time membership tests. It is the right answer to «have I seen this before?» and to every deduplication question. Sets also support the mathematics they are named after: union, intersection, difference, symmetric difference.</p>"#,
            r#"<pre><code>votes = ["a", "b", "a", "c"]
unique = set(votes)                 # {'a', 'b', 'c'}
print("b" in unique)                # True — O(1)

fire = {"ice", "fire"}
water = {"water", "ice"}
print(fire &amp; water)                  # {'ice'}
print(fire | water)                  # union
</code></pre>"#,
            r#"<p>Because sets are unordered, iterating one gives an order you should never rely on. When you need deduplication <i>with</i> stable order, <code class="tp">list(dict.fromkeys(votes))</code> is the standard trick: dictionary keys are unique and keep insertion order.</p>"#,
            r#"<h3>Comprehensions: build the container in one expression</h3>"#,
            r#"<p>A comprehension builds a list, set or dict directly from an iterable, optionally filtering. It is not a separate language feature so much as a compact notation for «map and filter», and it usually beats an append loop on both clarity and speed.</p>"#,
            r#"<pre><code>squares = [n * n for n in range(5)]
evens = [n for n in range(10) if n % 2 == 0]
lengths = {word: len(word) for word in ["crab", "garden"]}
unique = {n % 3 for n in range(10)}
</code></pre>"#,
            r#"<p>The readability limit is real: one <code class="kw">for</code> and one <code class="kw">if</code> is comfortable, two nested loops is already a puzzle. When a comprehension needs three lines to read, write the loop instead. Dense code is not a virtue if it costs a minute of decoding every time someone returns to it.</p>"#,
            r#"<h3>Aliasing, shallow and deep</h3>"#,
            r#"<p>Nested containers are where copying gets interesting. <code class="tp">grid[:]</code> copies the outer list but shares every inner row, so <code class="tp">copy[0].append(9)</code> also changes <code class="tp">grid[0]</code>. The classic trap of building a grid with <code class="tp">[[0] * 3] * 3</code> produces three references to <i>one</i> row.</p>"#,
            r#"<pre><code>grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)          # [[1,0,0],[1,0,0],[1,0,0]] — all three!

grid = [[0] * 3 for _ in range(3)]   # three real rows
</code></pre>"#,
            r#"<p>Choosing a container is really choosing which operation must be fast. Membership tests and deduplication want a set or a dict. Order and positional access want a list. A fixed record wants a tuple (or a dataclass, later). Getting this right at the start saves more performance than any micro-optimisation applied afterwards — and it makes the code read like the problem it solves.</p>"#,
        ],
    },
    Article {
        chapter_id: "collections",
        lang: "ru",
        title: "Сумка собирателя: списки, кортежи, словари и множества",
        paragraphs: &[
            r#"<p>Программы — это по большей части учёт: много вещей, хранящихся в каком-то порядке и быстро находимых снова. Выбор контейнера решает, какие операции будут бесплатными, а какие дорогими, и происходит этот выбор задолго до того, как кто-нибудь запустит профайлер. Python даёт четыре встроенных контейнера, у каждого свой характер: <b>list</b>, <b>tuple</b>, <b>dict</b> и <b>set</b>.</p>"#,
            r#"<h3>Списки: упорядоченные, изменяемые, дешёвые в конце</h3>"#,
            r#"<p>Список — динамический массив ссылок. Добавление в конец амортизированно константно: иногда массив перевыделяется и копируется, но в среднем по многим добавлениям это дёшево. Вставка или удаление в <i>начале</i> линейны, потому что все последующие элементы сдвигаются. Нужна очередь — бери <code class="kw">collections.deque</code>; нужны быстрые проверки вхождения — множество.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
spells.append("wind")        # ["fire", "ice", "wind"]
spells.insert(0, "earth")    # O(n) — сдвигает всё
last = spells.pop()          # "wind", список стал короче
print(len(spells), spells[0])
</code></pre>"#,
            r#"<p>Следи за возвращаемыми значениями: изменяющие методы обычно возвращают <code class="kw">None</code>. <code class="tp">spells.sort()</code> сортирует на месте и ничего не возвращает, а <code class="tp">sorted(spells)</code> возвращает новый список, оставляя исходный в покое. Та же пара есть у <code class="tp">reverse()</code> / <code class="tp">reversed()</code>. Написать <code class="tp">spells = spells.sort()</code> — классический способ получить <code class="kw">None</code>.</p>"#,
            r#"<h3>Индексы, срезы и вопрос копирования</h3>"#,
            r#"<p>Индексы начинаются с 0 и принимают отрицательные значения, считая с конца. Срез <code class="tp">start:stop:step</code> возвращает <b>новый список</b>, поэтому <code class="tp">a[:]</code> — самый короткий способ сделать поверхностную копию. Пропущенный <code class="tp">start</code> значит «с начала», пропущенный <code class="tp">stop</code> — «до конца», а шаг -1 идёт назад.</p>"#,
            r#"<pre><code>letters = ["a", "b", "c", "d", "e"]
print(letters[0], letters[-1])    # a e
print(letters[1:3])               # ['b', 'c']
print(letters[::2])               # ['a', 'c', 'e']
print(letters[::-1])              # копия в обратном порядке
copy = letters[:]                 # поверхностная копия
</code></pre>"#,
            r#"<p>«Поверхностная» — важное слово. У нового списка свои ячейки, но объекты внутри общие. Для списка строк или чисел это незаметно; для списка списков это значит, что правка вложенной строки правит её в обеих копиях. <code class="kw">copy.deepcopy()</code> — аварийный выход, когда вложенность глубже одного уровня.</p>"#,
            r#"<h3>Кортежи: неизменяемая запись</h3>"#,
            r#"<p>Кортеж — неизменяемая последовательность. Нельзя добавить, удалить или переприсвоить — и это делает его идеальным для значений, которые по смыслу являются одной вещью: координата, цвет RGB, строка из базы, несколько результатов функции. Неизменяемость ещё и делает кортеж хешируемым (если содержимое хешируемо), поэтому кортежи годятся в ключи словаря и элементы множества.</p>"#,
            r#"<pre><code>point = (3, 5)
x, y = point                  # распаковка
first, *rest = (1, 2, 3, 4)   # first=1, rest=[2, 3]

a, b = 1, 2
a, b = b, a                   # обмен без временной переменной
</code></pre>"#,
            r#"<p>Кортеж делает не скобка, а запятая. <code class="tp">single = (42,)</code> — кортеж из одного элемента; <code class="tp">single = (42)</code> — просто число 42 в скобках. Эта хвостовая запятая хоть раз сбила с толку каждого питониста.</p>"#,
            r#"<h3>Словари: полка с ярлыками</h3>"#,
            r#"<p>Словарь — хеш-таблица, отображающая ключи в значения, со средним константным временем поиска, вставки и удаления. С Python 3.7 он ещё и <b>сохраняет порядок вставки</b>, поэтому годится и как упорядоченное отображение. Ключи должны быть хешируемыми — строки, числа, кортежи из хешируемых, — а значения могут быть любыми.</p>"#,
            r#"<pre><code>bag = {"coins": 10, "gems": 3}
bag["rope"] = 1                 # вставка или перезапись
print(bag.get("torch", 0))      # 0 — без KeyError
print(bag["coins"])             # KeyError, если ключа нет

for key, value in bag.items():
    print(key, value)
</code></pre>"#,
            r#"<p>Разница между <code class="tp">bag["torch"]</code> и <code class="tp">bag.get("torch")</code> философская: скобки утверждают, что ключ есть, <code class="tp">get</code> допускает, что его может не быть. Бери скобки, когда отсутствие ключа — баг, о котором ты хочешь узнать, и <code class="tp">get</code>, когда отсутствие — нормальное состояние. Для счётчиков <code class="kw">collections.Counter</code> и <code class="kw">collections.defaultdict</code> убирают всю обвязку.</p>"#,
            r#"<h3>Множества: уникальность по контракту</h3>"#,
            r#"<p>Множество хранит уникальные хешируемые элементы без порядка и с константной проверкой вхождения. Это правильный ответ на вопрос «я это уже видел?» и на любую задачу дедупликации. Множества поддерживают и ту математику, в честь которой названы: объединение, пересечение, разность, симметрическую разность.</p>"#,
            r#"<pre><code>votes = ["a", "b", "a", "c"]
unique = set(votes)                 # {'a', 'b', 'c'}
print("b" in unique)                # True — O(1)

fire = {"ice", "fire"}
water = {"water", "ice"}
print(fire &amp; water)                  # {'ice'}
print(fire | water)                  # объединение
</code></pre>"#,
            r#"<p>Поскольку множества неупорядочены, обход даёт порядок, на который нельзя полагаться. Когда нужна дедупликация <i>с</i> устойчивым порядком, стандартный трюк — <code class="tp">list(dict.fromkeys(votes))</code>: ключи словаря уникальны и сохраняют порядок вставки.</p>"#,
            r#"<h3>Включения: собрать контейнер одним выражением</h3>"#,
            r#"<p>Включение строит список, множество или словарь прямо из итерируемого объекта, при необходимости с фильтром. Это не столько отдельная возможность языка, сколько компактная запись «map и filter», и она обычно выигрывает у цикла с append и по ясности, и по скорости.</p>"#,
            r#"<pre><code>squares = [n * n for n in range(5)]
evens = [n for n in range(10) if n % 2 == 0]
lengths = {word: len(word) for word in ["crab", "garden"]}
unique = {n % 3 for n in range(10)}
</code></pre>"#,
            r#"<p>Предел читаемости реален: один <code class="kw">for</code> и один <code class="kw">if</code> — комфортно, два вложенных цикла — уже головоломка. Если включение требует трёх строк, чтобы его прочитать, напиши цикл. Плотный код не добродетель, если каждый возврат к нему стоит минуты расшифровки.</p>"#,
            r#"<h3>Псевдонимы, поверхностное и глубокое</h3>"#,
            r#"<p>Вложенные контейнеры — вот где копирование становится интересным. <code class="tp">grid[:]</code> копирует внешний список, но делится каждой внутренней строкой, поэтому <code class="tp">copy[0].append(9)</code> меняет и <code class="tp">grid[0]</code>. Классическая ловушка — строить сетку через <code class="tp">[[0] * 3] * 3</code>: получаются три ссылки на <i>одну</i> строку.</p>"#,
            r#"<pre><code>grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)          # [[1,0,0],[1,0,0],[1,0,0]] — все три!

grid = [[0] * 3 for _ in range(3)]   # три настоящие строки
</code></pre>"#,
            r#"<p>Выбор контейнера — это выбор того, какая операция должна быть быстрой. Проверки вхождения и дедупликация хотят множество или словарь. Порядок и доступ по позиции хотят список. Фиксированная запись хочет кортеж (или датакласс, позже). Правильный выбор в начале экономит больше производительности, чем любая микрооптимизация потом, — и заставляет код читаться как задача, которую он решает.</p>"#,
        ],
    },
    Article {
        chapter_id: "collections",
        lang: "ko",
        title: "수집가의 주머니: 리스트, 튜플, 딕셔너리, 집합",
        paragraphs: &[
            r#"<p>프로그램은 대부분 장부 작업입니다. 많은 것을 어떤 순서로 보관하고, 다시 빨리 찾는 일이죠. 컨테이너 선택이 어떤 연산은 공짜처럼, 어떤 연산은 비싸게 만듭니다. 그리고 그 선택은 누군가 프로파일러를 돌리기 훨씬 전에 이미 끝나 있습니다. Python은 성격이 뚜렷한 네 가지 내장 컨테이너를 줍니다. <b>list</b>, <b>tuple</b>, <b>dict</b>, <b>set</b>입니다.</p>"#,
            r#"<h3>리스트: 순서가 있고 변경 가능하며 끝에서 싸다</h3>"#,
            r#"<p>리스트는 참조의 동적 배열입니다. 끝에 추가하는 것은 분할 상환 상수 시간입니다. 가끔 배열을 재할당해 복사하지만, 많은 추가를 평균 내면 여전히 쌉니다. <i>앞쪽</i>에 삽입하거나 삭제하는 것은 선형입니다. 뒤따르는 모든 요소를 밀어야 하니까요. 큐가 필요하면 <code class="kw">collections.deque</code>, 빠른 포함 검사가 필요하면 집합이 답입니다.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
spells.append("wind")        # ["fire", "ice", "wind"]
spells.insert(0, "earth")    # O(n) — 전부 밀어냄
last = spells.pop()          # "wind", 리스트가 짧아짐
print(len(spells), spells[0])
</code></pre>"#,
            r#"<p>반환값을 보세요. 변경 메서드는 대개 <code class="kw">None</code>을 돌려줍니다. <code class="tp">spells.sort()</code>는 제자리에서 정렬하고 아무것도 주지 않으며, <code class="tp">sorted(spells)</code>는 새 리스트를 주고 원본은 그대로 둡니다. <code class="tp">reverse()</code> / <code class="tp">reversed()</code>도 같은 짝입니다. <code class="tp">spells = spells.sort()</code>라고 쓰면 <code class="kw">None</code>을 얻는 고전적인 방법이 됩니다.</p>"#,
            r#"<h3>인덱스, 슬라이스, 그리고 복사 문제</h3>"#,
            r#"<p>인덱스는 0에서 시작하고 음수를 받아 끝에서부터 셉니다. 슬라이스 <code class="tp">start:stop:step</code>은 <b>새 리스트</b>를 돌려줍니다. 그래서 <code class="tp">a[:]</code>가 얕은 복사를 만드는 가장 짧은 방법입니다. <code class="tp">start</code>를 생략하면 '처음부터', <code class="tp">stop</code>을 생략하면 '끝까지', 단계 -1은 거꾸로 걷습니다.</p>"#,
            r#"<pre><code>letters = ["a", "b", "c", "d", "e"]
print(letters[0], letters[-1])    # a e
print(letters[1:3])               # ['b', 'c']
print(letters[::2])               # ['a', 'c', 'e']
print(letters[::-1])              # 뒤집힌 복사본
copy = letters[:]                 # 얕은 복사
</code></pre>"#,
            r#"<p>'얕은'이 중요한 단어입니다. 새 리스트는 자기 칸을 가지지만 안의 객체는 공유합니다. 문자열이나 숫자 리스트에서는 보이지 않지만, 리스트의 리스트에서는 안쪽 행을 고치면 두 복사본 모두에서 고쳐집니다. 중첩이 한 단계보다 깊어지면 <code class="kw">copy.deepcopy()</code>가 비상구입니다.</p>"#,
            r#"<h3>튜플: 변경 불가능한 레코드</h3>"#,
            r#"<p>튜플은 변경 불가능한 시퀀스입니다. 추가도, 삭제도, 재대입도 안 됩니다. 그래서 개념적으로 하나인 값에 완벽합니다. 좌표, RGB 색, 데이터베이스 행, 여러 결과를 돌려주는 함수 같은 것들이죠. 불변성은 튜플을 해시 가능하게도 만듭니다(내용이 해시 가능할 때). 그래서 튜플은 딕셔너리 키와 집합 원소가 될 수 있습니다.</p>"#,
            r#"<pre><code>point = (3, 5)
x, y = point                  # 언패킹
first, *rest = (1, 2, 3, 4)   # first=1, rest=[2, 3]

a, b = 1, 2
a, b = b, a                   # 임시 변수 없이 교환
</code></pre>"#,
            r#"<p>튜플을 만드는 것은 괄호가 아니라 쉼표입니다. <code class="tp">single = (42,)</code>는 원소 하나짜리 튜플이고, <code class="tp">single = (42)</code>는 괄호로 감싼 숫자 42일 뿐입니다. 이 마지막 쉼표는 모든 Python 프로그래머를 적어도 한 번은 헷갈리게 했습니다.</p>"#,
            r#"<h3>딕셔너리: 이름표가 붙은 선반</h3>"#,
            r#"<p>딕셔너리는 키를 값에 매핑하는 해시 테이블이고, 평균 상수 시간에 조회·삽입·삭제를 합니다. Python 3.7부터는 <b>삽입 순서를 보존</b>하므로 순서 있는 매핑으로도 쓸 수 있습니다. 키는 해시 가능해야 하고(문자열, 숫자, 해시 가능한 것들의 튜플), 값은 무엇이든 됩니다.</p>"#,
            r#"<pre><code>bag = {"coins": 10, "gems": 3}
bag["rope"] = 1                 # 삽입 또는 덮어쓰기
print(bag.get("torch", 0))      # 0 — KeyError 없음
print(bag["coins"])             # 없으면 KeyError

for key, value in bag.items():
    print(key, value)
</code></pre>"#,
            r#"<p><code class="tp">bag["torch"]</code>와 <code class="tp">bag.get("torch")</code>의 차이는 철학적입니다. 대괄호는 키가 있다고 단언하고, <code class="tp">get</code>은 없을 수도 있음을 인정합니다. 키가 없는 것이 듣고 싶은 버그라면 대괄호를, 없는 것이 정상 상태라면 <code class="tp">get</code>을 쓰세요. 카운터에는 <code class="kw">collections.Counter</code>와 <code class="kw">collections.defaultdict</code>가 상용구를 통째로 없애 줍니다.</p>"#,
            r#"<h3>집합: 계약에 의한 유일성</h3>"#,
            r#"<p>집합은 유일한 해시 가능 원소를 순서 없이 저장하고, 포함 검사를 상수 시간에 합니다. '이걸 전에 봤나?'라는 질문과 모든 중복 제거 문제의 정답입니다. 집합은 이름값을 하는 수학 연산도 지원합니다. 합집합, 교집합, 차집합, 대칭 차집합입니다.</p>"#,
            r#"<pre><code>votes = ["a", "b", "a", "c"]
unique = set(votes)                 # {'a', 'b', 'c'}
print("b" in unique)                # True — O(1)

fire = {"ice", "fire"}
water = {"water", "ice"}
print(fire &amp; water)                  # {'ice'}
print(fire | water)                  # 합집합
</code></pre>"#,
            r#"<p>집합은 순서가 없으므로 순회에서 나오는 순서에 기대면 안 됩니다. 순서를 <i>유지하며</i> 중복을 제거해야 할 때 표준 요령은 <code class="tp">list(dict.fromkeys(votes))</code>입니다. 딕셔너리 키는 유일하고 삽입 순서를 지키니까요.</p>"#,
            r#"<h3>컴프리헨션: 한 표현식으로 컨테이너 만들기</h3>"#,
            r#"<p>컴프리헨션은 이터러블에서 리스트·집합·딕셔너리를 바로 만듭니다. 필요하면 필터도 붙입니다. 별도의 언어 기능이라기보다 'map과 filter'의 압축 표기이고, 대개 append 루프보다 명확성과 속도 모두에서 낫습니다.</p>"#,
            r#"<pre><code>squares = [n * n for n in range(5)]
evens = [n for n in range(10) if n % 2 == 0]
lengths = {word: len(word) for word in ["crab", "garden"]}
unique = {n % 3 for n in range(10)}
</code></pre>"#,
            r#"<p>가독성의 한계는 실재합니다. <code class="kw">for</code> 하나와 <code class="kw">if</code> 하나는 편안하고, 중첩 루프 두 개는 이미 퍼즐입니다. 컴프리헨션이 읽히는 데 세 줄이 필요하면 루프를 쓰세요. 다시 볼 때마다 해독에 1분이 드는 코드는 빽빽함이 미덕이 아닙니다.</p>"#,
            r#"<h3>별칭, 얕은 복사와 깊은 복사</h3>"#,
            r#"<p>중첩 컨테이너에서 복사가 흥미로워집니다. <code class="tp">grid[:]</code>는 바깥 리스트만 복사하고 안쪽 행은 모두 공유합니다. 그래서 <code class="tp">copy[0].append(9)</code>는 <code class="tp">grid[0]</code>도 바꿉니다. <code class="tp">[[0] * 3] * 3</code>으로 격자를 만드는 고전적 함정은 <i>하나의</i> 행에 대한 참조 세 개를 만듭니다.</p>"#,
            r#"<pre><code>grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)          # [[1,0,0],[1,0,0],[1,0,0]] — 전부!

grid = [[0] * 3 for _ in range(3)]   # 진짜 행 세 개
</code></pre>"#,
            r#"<p>컨테이너 선택은 어떤 연산이 빨라야 하는지의 선택입니다. 포함 검사와 중복 제거는 집합이나 딕셔너리를 원합니다. 순서와 위치 접근은 리스트를 원합니다. 고정된 레코드는 튜플(또는 나중에 데이터클래스)을 원합니다. 처음에 이것을 맞추면 나중에 붙이는 어떤 미세 최적화보다 성능을 더 많이 아끼고, 코드가 푸는 문제처럼 읽히게 됩니다.</p>"#,
        ],
    },
];
