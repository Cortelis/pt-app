//! Chapter 1 — First Steps in the Grove (print, names, numbers, text, truth).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "first-steps",
        lang: "en",
        title: "First Steps in the Grove: print, Names and Numbers",
        paragraphs: &[
            r#"<p>Every language has a front door, and Python's is unusually low. There is no build step, no header file, no semicolon to forget. You write a line, you run the file, you see the result. That immediacy is not a toy feature — it is the reason Python became the default language of data science, scripting, teaching and, increasingly, backend services. This chapter is about the first four tools you need before anything else can happen: <b>output</b>, <b>names</b>, <b>numbers</b> and <b>text</b>.</p>"#,
            r#"<h3>How a Python file actually runs</h3>"#,
            r#"<p>A <code class="tp">.py</code> file is a <i>module</i>. When you run it, the interpreter executes its top-level statements from top to bottom, in order. There is no mandatory <code class="kw">main</code> function and no boilerplate: the first executable line is the entry point. Functions and classes are only <i>defined</i> when their <code class="kw">def</code> or <code class="kw">class</code> statement runs; nothing inside them executes until you call them.</p>"#,
            r#"<pre><code># greet.py
print("Hello, Ferris!")
print("The grove is open.")
</code></pre>"#,
            r#"<p>Run it with <code class="tp">python greet.py</code> and both lines appear in the terminal. The interpreter compiles the file to bytecode in memory (and caches it in <code class="tp">__pycache__</code> when imported), then a virtual machine walks that bytecode instruction by instruction. You never see this layer, but knowing it exists explains two things: why Python is slower than C for tight numeric loops, and why errors are reported with a line number and a <i>traceback</i> instead of a linker message.</p>"#,
            r#"<h3>print() is a function, not a statement</h3>"#,
            r#"<p>In Python 3, <code class="kw">print</code> is an ordinary built-in function. That matters because functions accept arguments, and two of them are quietly useful: <code class="tp">sep</code> changes what goes between the values, and <code class="tp">end</code> changes what goes after the last one. By default <code class="tp">sep</code> is a single space and <code class="tp">end</code> is a newline.</p>"#,
            r#"<pre><code>print("Ferris", "Garden", sep=" &amp; ")     # Ferris &amp; Garden
print("loading", end="...")
print("done")                            # loading...done
</code></pre>"#,
            r#"<p>Every function returns something, and <code class="kw">print</code> returns <code class="kw">None</code>. This is why <code class="tp">result = print("hi")</code> stores nothing useful — a mistake that shows up later as <code class="tp">None</code> in a log line. <code class="kw">print</code> exists for its side effect (writing to standard output), not for its return value.</p>"#,
            r#"<h3>Names are labels, not boxes</h3>"#,
            r#"<p>The statement <code class="tp">energy = 100</code> does not copy 100 into a container called <i>energy</i>. It creates (or reuses) an integer object and attaches the name to it. Rebinding the name simply points it at another object. This distinction is invisible for numbers, but it becomes the source of the most famous beginner bug in the language once mutable objects appear.</p>"#,
            r#"<pre><code>a = [1, 2, 3]
b = a            # the SAME list, two labels
b.append(4)
print(a)         # [1, 2, 3, 4]  — a changed too

c = a.copy()     # a new list with the same contents
c.append(5)
print(a)         # [1, 2, 3, 4]  — untouched
</code></pre>"#,
            r#"<p>Assignment never copies. It binds. If you want an independent object you must ask for one explicitly: <code class="tp">.copy()</code>, <code class="tp">list(x)</code>, <code class="tp">dict(x)</code> or <code class="tp">copy.deepcopy(x)</code> for nested structures. Once this clicks, a whole family of «why did my other variable change?» bugs disappears.</p>"#,
            r#"<h3>Numbers: int, float and the operators between them</h3>"#,
            r#"<p>Python has three numeric types worth knowing on day one. <code class="kw">int</code> is arbitrary precision — it grows as large as memory allows, with no overflow. <code class="kw">float</code> is a 64-bit IEEE-754 double. <code class="kw">complex</code> exists but rarely appears outside scientific code. Division always produces a float, even when it divides evenly; <code class="tp">//</code> is floor division, and <code class="tp">%</code> is the remainder that pairs with it.</p>"#,
            r#"<pre><code>print(7 / 2)      # 3.5   — true division
print(7 // 2)     # 3     — floor division
print(7 % 2)      # 1     — remainder
print(2 ** 10)    # 1024  — exponentiation
print(10 ** 30)   # a 31-digit int, no overflow
</code></pre>"#,
            r#"<p>Floats are binary fractions, so most decimal values cannot be represented exactly. <code class="tp">0.1 + 0.2</code> prints <code class="tp">0.30000000000000004</code>, and that is correct behaviour, not a bug. Compare floats with a tolerance (<code class="tp">math.isclose</code>) or, when exact decimal arithmetic matters — money, for instance — use <code class="kw">decimal.Decimal</code> or integer cents.</p>"#,
            r#"<h3>Text is not a number</h3>"#,
            r#"<p>Anything that arrives from the outside world — a command-line argument, a line typed by the user, a field from a JSON file — arrives as <code class="kw">str</code>. Adding a string to an integer raises <code class="tp">TypeError</code>; Python refuses to guess. You convert explicitly with <code class="kw">int()</code>, <code class="kw">float()</code> or <code class="kw">str()</code>, and each conversion can fail, which is the first place where error handling will matter.</p>"#,
            r#"<pre><code>age_text = "7"
print(age_text + "1")        # "71"  — concatenation!
print(int(age_text) + 1)     # 8     — arithmetic

print(type(3.14))            # &lt;class 'float'&gt;
print(int("abc"))            # ValueError
</code></pre>"#,
            r#"<p>For building messages, f-strings are the modern default: prefix the literal with <code class="kw">f</code> and put expressions inside braces. They are evaluated at runtime, they can call functions, and they accept format specifiers after a colon (<code class="tp">{price:.2f}</code>). For anything that is not a one-off debug line, prefer them over <code class="tp">+</code> concatenation — they keep the shape of the sentence visible.</p>"#,
            r#"<h3>Truth, None and the shape of emptiness</h3>"#,
            r#"<p>Python has exactly two boolean values, and both are capitalized: <code class="kw">True</code> and <code class="kw">False</code>. But almost every object can be tested for truth: empty strings, empty lists, empty dicts, <code class="kw">0</code>, <code class="kw">0.0</code> and <code class="kw">None</code> are falsy, everything else is truthy. That is why <code class="kw">if items:</code> is idiomatic and <code class="kw">if len(items) &gt; 0:</code> is noise.</p>"#,
            r#"<pre><code>print(bool(""))       # False
print(bool("0"))      # True  — non-empty text!
print(bool([]))       # False

treasure = None
print(treasure is None)   # True — compare identity, not equality
</code></pre>"#,
            r#"<p><code class="kw">None</code> is a singleton: there is exactly one <code class="kw">None</code> object in the interpreter, and <code class="kw">is</code> is the correct comparison. Equality (<code class="tp">==</code>) happens to work for <code class="kw">None</code>, but <code class="kw">is</code> states your intent precisely and cannot be fooled by a custom <code class="tp">__eq__</code>.</p>"#,
            r#"<h3>Talking to the visitor</h3>"#,
            r#"<p><code class="kw">input()</code> prints its prompt, waits for a line, strips the trailing newline and returns a string — always a string, even when the visitor typed digits. A game that wants a number must convert, and a game that wants to survive bad input must catch the conversion error. That is exactly where the next chapters are heading.</p>"#,
            r#"<pre><code>name = input("What is your name? ")
print(f"Welcome, {name}!")

raw = input("How many coins? ")
coins = int(raw)          # may raise ValueError
print(coins * 2)
</code></pre>"#,
            r#"<p>That is the whole toolbox for the first chapter: write output, bind names, do arithmetic, convert text, and know what counts as true. Ferris would add one more rule: type every example yourself instead of copying it. Muscle memory for syntax is worth more than a hundred read paragraphs, and the interpreter is a patient teacher — it will tell you the line number every single time.</p>"#,
        ],
    },
    Article {
        chapter_id: "first-steps",
        lang: "ru",
        title: "Первые шаги в роще: print, имена и числа",
        paragraphs: &[
            r#"<p>У каждого языка есть входная дверь, и у Python она необычно низкая. Нет шага сборки, нет заголовочных файлов, нет точки с запятой, которую можно забыть. Ты пишешь строку, запускаешь файл, видишь результат. Эта мгновенность — не игрушечная особенность: именно из-за неё Python стал языком по умолчанию для анализа данных, скриптов, преподавания и, всё чаще, серверной разработки. Эта глава — о первых четырёх инструментах, без которых ничего дальше не случится: <b>вывод</b>, <b>имена</b>, <b>числа</b> и <b>текст</b>.</p>"#,
            r#"<h3>Как на самом деле выполняется файл Python</h3>"#,
            r#"<p>Файл <code class="tp">.py</code> — это <i>модуль</i>. Когда ты его запускаешь, интерпретатор выполняет инструкции верхнего уровня сверху вниз, по порядку. Обязательной функции <code class="kw">main</code> и обязательного каркаса нет: первая исполняемая строка и есть точка входа. Функции и классы лишь <i>определяются</i> в момент, когда срабатывает их <code class="kw">def</code> или <code class="kw">class</code>; внутри ничего не выполняется, пока ты их не вызовешь.</p>"#,
            r#"<pre><code># greet.py
print("Hello, Ferris!")
print("The grove is open.")
</code></pre>"#,
            r#"<p>Запусти <code class="tp">python greet.py</code> — и обе строки появятся в терминале. Интерпретатор компилирует файл в байткод в памяти (и кэширует его в <code class="tp">__pycache__</code>, если файл импортируют), а затем виртуальная машина проходит этот байткод инструкция за инструкцией. Ты этого слоя не видишь, но знание о нём объясняет две вещи: почему Python медленнее C в плотных числовых циклах и почему ошибки приходят с номером строки и <i>traceback</i>, а не с сообщением линковщика.</p>"#,
            r#"<h3>print() — это функция, а не инструкция</h3>"#,
            r#"<p>В Python 3 <code class="kw">print</code> — обычная встроенная функция. Это важно, потому что функции принимают аргументы, и два из них тихо полезны: <code class="tp">sep</code> меняет то, что стоит между значениями, а <code class="tp">end</code> — то, что идёт после последнего. По умолчанию <code class="tp">sep</code> — один пробел, а <code class="tp">end</code> — перевод строки.</p>"#,
            r#"<pre><code>print("Ferris", "Garden", sep=" &amp; ")     # Ferris &amp; Garden
print("loading", end="...")
print("done")                            # loading...done
</code></pre>"#,
            r#"<p>Любая функция что-то возвращает, и <code class="kw">print</code> возвращает <code class="kw">None</code>. Поэтому <code class="tp">result = print("hi")</code> не сохраняет ничего полезного — ошибка, которая позже всплывает как <code class="tp">None</code> в логе. <code class="kw">print</code> существует ради побочного эффекта (записи в стандартный вывод), а не ради возвращаемого значения.</p>"#,
            r#"<h3>Имена — это ярлыки, а не коробки</h3>"#,
            r#"<p>Инструкция <code class="tp">energy = 100</code> не копирует 100 в контейнер с именем <i>energy</i>. Она создаёт (или переиспользует) объект-число и привязывает к нему имя. Переприсваивание просто указывает именем на другой объект. Для чисел эта разница невидима, но она становится источником самой известной ошибки новичка, как только появляются изменяемые объекты.</p>"#,
            r#"<pre><code>a = [1, 2, 3]
b = a            # ТОТ ЖЕ список, два ярлыка
b.append(4)
print(a)         # [1, 2, 3, 4]  — a тоже изменился

c = a.copy()     # новый список с тем же содержимым
c.append(5)
print(a)         # [1, 2, 3, 4]  — не тронут
</code></pre>"#,
            r#"<p>Присваивание никогда не копирует. Оно связывает. Если нужен независимый объект, его надо попросить явно: <code class="tp">.copy()</code>, <code class="tp">list(x)</code>, <code class="tp">dict(x)</code> или <code class="tp">copy.deepcopy(x)</code> для вложенных структур. Как только это укладывается в голове, целое семейство ошибок «почему изменилась другая переменная?» исчезает.</p>"#,
            r#"<h3>Числа: int, float и операторы между ними</h3>"#,
            r#"<p>В первый день достаточно трёх числовых типов. <code class="kw">int</code> — произвольной точности: он растёт, пока хватает памяти, и не переполняется. <code class="kw">float</code> — 64-битное число IEEE-754 двойной точности. <code class="kw">complex</code> существует, но вне научного кода встречается редко. Деление всегда даёт float, даже если делится нацело; <code class="tp">//</code> — целочисленное деление, а <code class="tp">%</code> — остаток, который с ним в паре.</p>"#,
            r#"<pre><code>print(7 / 2)      # 3.5   — истинное деление
print(7 // 2)     # 3     — целочисленное
print(7 % 2)      # 1     — остаток
print(2 ** 10)    # 1024  — степень
print(10 ** 30)   # 31-значное int, без переполнения
</code></pre>"#,
            r#"<p>Float — это двоичные дроби, поэтому большинство десятичных значений не представимы точно. <code class="tp">0.1 + 0.2</code> печатает <code class="tp">0.30000000000000004</code>, и это корректное поведение, а не баг. Сравнивай float с допуском (<code class="tp">math.isclose</code>) или, когда нужна точная десятичная арифметика — например, для денег — используй <code class="kw">decimal.Decimal</code> либо целые копейки.</p>"#,
            r#"<h3>Текст — это не число</h3>"#,
            r#"<p>Всё, что приходит из внешнего мира — аргумент командной строки, строка, набранная пользователем, поле из JSON-файла — приходит как <code class="kw">str</code>. Сложение строки с целым числом вызывает <code class="tp">TypeError</code>; Python отказывается угадывать. Ты преобразуешь явно через <code class="kw">int()</code>, <code class="kw">float()</code> или <code class="kw">str()</code>, и каждое преобразование может упасть — это первое место, где понадобится обработка ошибок.</p>"#,
            r#"<pre><code>age_text = "7"
print(age_text + "1")        # "71"  — конкатенация!
print(int(age_text) + 1)     # 8     — арифметика

print(type(3.14))            # &lt;class 'float'&gt;
print(int("abc"))            # ValueError
</code></pre>"#,
            r#"<p>Для сборки сообщений современный стандарт — f-строки: поставь <code class="kw">f</code> перед литералом и впиши выражения в фигурные скобки. Они вычисляются во время выполнения, могут вызывать функции и принимают спецификаторы формата после двоеточия (<code class="tp">{price:.2f}</code>). Для всего, что не является одноразовой отладочной строкой, предпочитай их склейке через <code class="tp">+</code>: они сохраняют форму фразы видимой.</p>"#,
            r#"<h3>Истина, None и форма пустоты</h3>"#,
            r#"<p>В Python ровно два булевых значения, и оба с большой буквы: <code class="kw">True</code> и <code class="kw">False</code>. Но почти любой объект можно проверить на истинность: пустая строка, пустой список, пустой словарь, <code class="kw">0</code>, <code class="kw">0.0</code> и <code class="kw">None</code> ложны, всё остальное истинно. Поэтому <code class="kw">if items:</code> — идиоматично, а <code class="kw">if len(items) &gt; 0:</code> — шум.</p>"#,
            r#"<pre><code>print(bool(""))       # False
print(bool("0"))      # True  — непустой текст!
print(bool([]))       # False

treasure = None
print(treasure is None)   # True — сравниваем идентичность, не равенство
</code></pre>"#,
            r#"<p><code class="kw">None</code> — синглтон: в интерпретаторе существует ровно один объект <code class="kw">None</code>, и правильное сравнение — <code class="kw">is</code>. Равенство (<code class="tp">==</code>) для <code class="kw">None</code> случайно работает, но <code class="kw">is</code> точно выражает намерение и не может быть обмануто пользовательским <code class="tp">__eq__</code>.</p>"#,
            r#"<h3>Разговор с гостем</h3>"#,
            r#"<p><code class="kw">input()</code> печатает приглашение, ждёт строку, отбрасывает завершающий перевод строки и возвращает строку — всегда строку, даже если гость набрал цифры. Игра, которой нужно число, обязана преобразовать; игра, которая хочет выжить при плохом вводе, обязана поймать ошибку преобразования. Именно туда ведут следующие главы.</p>"#,
            r#"<pre><code>name = input("What is your name? ")
print(f"Welcome, {name}!")

raw = input("How many coins? ")
coins = int(raw)          # может вызвать ValueError
print(coins * 2)
</code></pre>"#,
            r#"<p>Вот и весь набор инструментов первой главы: писать вывод, связывать имена, считать, преобразовывать текст и знать, что считается истинным. Феррис добавил бы одно правило: набирай каждый пример сам, а не копируй. Мышечная память на синтаксис стоит дороже сотни прочитанных абзацев, а интерпретатор — терпеливый учитель: он каждый раз называет номер строки.</p>"#,
        ],
    },
    Article {
        chapter_id: "first-steps",
        lang: "ko",
        title: "숲의 첫걸음: print, 이름, 숫자",
        paragraphs: &[
            r#"<p>모든 언어에는 현관문이 있고, Python의 문턱은 유난히 낮습니다. 빌드 단계도, 헤더 파일도, 잊어버릴 세미콜론도 없습니다. 한 줄 쓰고, 파일을 실행하고, 결과를 봅니다. 이 즉시성은 장난감 같은 기능이 아니라, Python이 데이터 과학과 스크립트, 교육, 그리고 점점 더 많은 백엔드 서비스의 기본 언어가 된 이유입니다. 이 장은 그 무엇보다 먼저 필요한 네 가지 도구, 즉 <b>출력</b>, <b>이름</b>, <b>숫자</b>, <b>텍스트</b>에 관한 이야기입니다.</p>"#,
            r#"<h3>Python 파일은 실제로 어떻게 실행될까</h3>"#,
            r#"<p><code class="tp">.py</code> 파일은 <i>모듈</i>입니다. 실행하면 인터프리터가 최상위 문장을 위에서 아래로 순서대로 수행합니다. 필수 <code class="kw">main</code> 함수도, 상용구도 없습니다. 첫 실행 문장이 곧 진입점입니다. 함수와 클래스는 <code class="kw">def</code>나 <code class="kw">class</code> 문이 실행되는 순간 <i>정의</i>될 뿐이고, 호출하기 전에는 내부가 실행되지 않습니다.</p>"#,
            r#"<pre><code># greet.py
print("Hello, Ferris!")
print("The grove is open.")
</code></pre>"#,
            r#"<p><code class="tp">python greet.py</code>로 실행하면 두 줄이 터미널에 나타납니다. 인터프리터는 파일을 메모리에서 바이트코드로 컴파일하고(임포트될 때는 <code class="tp">__pycache__</code>에 캐시합니다), 가상 머신이 그 바이트코드를 명령 하나씩 따라갑니다. 이 계층은 보이지 않지만, 두 가지를 설명해 줍니다. Python이 촘촘한 수치 반복문에서 C보다 느린 이유, 그리고 오류가 링커 메시지가 아니라 줄 번호와 <i>트레이스백</i>으로 보고되는 이유입니다.</p>"#,
            r#"<h3>print()는 문장이 아니라 함수</h3>"#,
            r#"<p>Python 3에서 <code class="kw">print</code>는 평범한 내장 함수입니다. 함수라는 것은 인자를 받는다는 뜻이고, 그중 두 가지가 조용히 유용합니다. <code class="tp">sep</code>는 값 사이에 들어갈 것을, <code class="tp">end</code>는 마지막 값 뒤에 올 것을 바꿉니다. 기본값은 각각 공백 하나와 줄바꿈입니다.</p>"#,
            r#"<pre><code>print("Ferris", "Garden", sep=" &amp; ")     # Ferris &amp; Garden
print("loading", end="...")
print("done")                            # loading...done
</code></pre>"#,
            r#"<p>모든 함수는 무언가를 돌려주고, <code class="kw">print</code>는 <code class="kw">None</code>을 돌려줍니다. 그래서 <code class="tp">result = print("hi")</code>는 쓸모 있는 값을 저장하지 못합니다. 나중에 로그에 <code class="tp">None</code>이 찍히는 실수로 돌아오죠. <code class="kw">print</code>는 반환값이 아니라 부수 효과(표준 출력에 쓰기)를 위해 존재합니다.</p>"#,
            r#"<h3>이름은 상자가 아니라 이름표</h3>"#,
            r#"<p><code class="tp">energy = 100</code>은 100을 <i>energy</i>라는 컨테이너에 복사하지 않습니다. 정수 객체를 만들고(또는 재사용하고) 그 객체에 이름을 붙입니다. 이름을 다시 대입하면 이름표가 다른 객체를 가리킬 뿐입니다. 숫자에서는 이 차이가 보이지 않지만, 변경 가능한 객체가 등장하는 순간 이 언어에서 가장 유명한 초보자 버그의 원인이 됩니다.</p>"#,
            r#"<pre><code>a = [1, 2, 3]
b = a            # 같은 리스트, 이름표 두 개
b.append(4)
print(a)         # [1, 2, 3, 4]  — a도 바뀜

c = a.copy()     # 같은 내용을 담은 새 리스트
c.append(5)
print(a)         # [1, 2, 3, 4]  — 그대로
</code></pre>"#,
            r#"<p>대입은 절대 복사하지 않습니다. 결속할 뿐입니다. 독립적인 객체가 필요하면 명시적으로 요청해야 합니다. <code class="tp">.copy()</code>, <code class="tp">list(x)</code>, <code class="tp">dict(x)</code>, 중첩 구조라면 <code class="tp">copy.deepcopy(x)</code>입니다. 이 감각이 잡히면 "왜 다른 변수가 바뀌었지?"라는 버그 가족이 통째로 사라집니다.</p>"#,
            r#"<h3>숫자: int, float, 그리고 그 사이의 연산자</h3>"#,
            r#"<p>첫날 알아야 할 숫자 타입은 세 가지입니다. <code class="kw">int</code>는 임의 정밀도라서 메모리가 허락하는 한 계속 커지고 넘치지 않습니다. <code class="kw">float</code>는 64비트 IEEE-754 배정도입니다. <code class="kw">complex</code>도 있지만 과학 코드 밖에서는 드뭅니다. 나눗셈은 나누어떨어져도 항상 float를 만들고, <code class="tp">//</code>는 몫 나눗셈, <code class="tp">%</code>는 그와 짝을 이루는 나머지입니다.</p>"#,
            r#"<pre><code>print(7 / 2)      # 3.5   — 진짜 나눗셈
print(7 // 2)     # 3     — 몫
print(7 % 2)      # 1     — 나머지
print(2 ** 10)    # 1024  — 거듭제곱
print(10 ** 30)   # 31자리 int, 넘치지 않음
</code></pre>"#,
            r#"<p>float는 이진 분수이므로 대부분의 십진 값을 정확히 표현하지 못합니다. <code class="tp">0.1 + 0.2</code>는 <code class="tp">0.30000000000000004</code>를 출력하며, 이는 버그가 아니라 올바른 동작입니다. float는 허용 오차로 비교하고(<code class="tp">math.isclose</code>), 정확한 십진 연산이 필요한 경우 — 예를 들어 돈 — 에는 <code class="kw">decimal.Decimal</code>이나 정수 센트를 쓰세요.</p>"#,
            r#"<h3>텍스트는 숫자가 아니다</h3>"#,
            r#"<p>바깥 세계에서 오는 모든 것 — 명령줄 인자, 사용자가 입력한 줄, JSON 파일의 필드 — 은 <code class="kw">str</code>로 도착합니다. 문자열에 정수를 더하면 <code class="tp">TypeError</code>가 납니다. Python은 추측을 거부합니다. <code class="kw">int()</code>, <code class="kw">float()</code>, <code class="kw">str()</code>로 명시적으로 변환해야 하고, 각 변환은 실패할 수 있습니다. 오류 처리가 필요해지는 첫 지점입니다.</p>"#,
            r#"<pre><code>age_text = "7"
print(age_text + "1")        # "71"  — 이어 붙이기!
print(int(age_text) + 1)     # 8     — 산술

print(type(3.14))            # &lt;class 'float'&gt;
print(int("abc"))            # ValueError
</code></pre>"#,
            r#"<p>메시지를 조립할 때 현대적인 기본값은 f-string입니다. 리터럴 앞에 <code class="kw">f</code>를 붙이고 중괄호 안에 식을 넣으세요. 런타임에 평가되고, 함수를 호출할 수 있으며, 콜론 뒤에 서식 지정자를 받습니다(<code class="tp">{price:.2f}</code>). 일회성 디버그 줄이 아니라면 <code class="tp">+</code> 연결보다 f-string을 선호하세요. 문장의 형태가 눈에 보입니다.</p>"#,
            r#"<h3>참, None, 그리고 비어 있음의 형태</h3>"#,
            r#"<p>Python에는 정확히 두 개의 불리언 값이 있고 둘 다 대문자로 시작합니다: <code class="kw">True</code>와 <code class="kw">False</code>. 그러나 거의 모든 객체를 참/거짓으로 검사할 수 있습니다. 빈 문자열, 빈 리스트, 빈 딕셔너리, <code class="kw">0</code>, <code class="kw">0.0</code>, <code class="kw">None</code>은 거짓이고 나머지는 참입니다. 그래서 <code class="kw">if items:</code>가 관용적이고 <code class="kw">if len(items) &gt; 0:</code>은 군더더기입니다.</p>"#,
            r#"<pre><code>print(bool(""))       # False
print(bool("0"))      # True  — 비어 있지 않은 텍스트!
print(bool([]))       # False

treasure = None
print(treasure is None)   # True — 동등성이 아니라 동일성 비교
</code></pre>"#,
            r#"<p><code class="kw">None</code>은 싱글턴입니다. 인터프리터에는 <code class="kw">None</code> 객체가 정확히 하나뿐이고, 올바른 비교는 <code class="kw">is</code>입니다. <code class="kw">None</code>에 <code class="tp">==</code>를 써도 우연히 동작하지만, <code class="kw">is</code>는 의도를 정확히 말하고 사용자 정의 <code class="tp">__eq__</code>에 속지 않습니다.</p>"#,
            r#"<h3>방문자와 대화하기</h3>"#,
            r#"<p><code class="kw">input()</code>은 프롬프트를 출력하고, 한 줄을 기다리고, 끝의 줄바꿈을 떼고, 문자열을 돌려줍니다. 방문자가 숫자를 입력했어도 언제나 문자열입니다. 숫자가 필요한 게임은 변환해야 하고, 잘못된 입력에서 살아남으려는 게임은 변환 오류를 잡아야 합니다. 다음 장들이 향하는 곳이 바로 그곳입니다.</p>"#,
            r#"<pre><code>name = input("What is your name? ")
print(f"Welcome, {name}!")

raw = input("How many coins? ")
coins = int(raw)          # ValueError가 날 수 있음
print(coins * 2)
</code></pre>"#,
            r#"<p>첫 장의 도구 상자는 이것으로 전부입니다. 출력을 쓰고, 이름을 묶고, 계산하고, 텍스트를 변환하고, 무엇이 참인지 아는 것. 페리스라면 규칙을 하나 더 보탤 겁니다. 예제를 복사하지 말고 직접 타이핑하라고요. 문법에 대한 근육 기억은 백 개의 문단보다 값지고, 인터프리터는 인내심 많은 선생님이라 매번 줄 번호를 알려 줍니다.</p>"#,
        ],
    },
];
