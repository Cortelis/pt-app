//! Chapter 5 — Scrolls of Text (slicing, methods, f-strings, Unicode).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "strings",
        lang: "en",
        title: "Scrolls of Text: Slicing, Methods and Format Specs",
        paragraphs: &[
            r#"<p>Text is the oldest interface in computing and still the most common one. Logs, JSON, CSV, HTML, error messages, user input — everything arrives as text and most of it leaves as text. Python's <code class="kw">str</code> type is unusually capable out of the box: slicing, dozens of methods, and one of the nicest formatting languages in any mainstream language. This chapter is a tour of the parts you will actually use.</p>"#,
            r#"<h3>Immutable sequences of Unicode code points</h3>"#,
            r#"<p>A string is an immutable sequence. You cannot assign to <code class="tp">s[0]</code>; every «modification» returns a new string. Indexing yields a one-character string, not a number — Python has no separate character type. <code class="tp">len()</code> counts code points, which is not the same as bytes: <code class="tp">len("🦀")</code> is 1, while its UTF-8 encoding occupies 4 bytes.</p>"#,
            r#"<pre><code>name = "Ferris"
print(name[0], name[-1])     # F s
print(len(name))             # 6
print(len("🦀".encode()))     # 4 — bytes, not characters

# name[0] = "f"              # TypeError: immutable
upper = name.upper()         # a new string
</code></pre>"#,
            r#"<p>Immutability has a performance consequence worth knowing early: building a string with <code class="tp">+=</code> inside a loop copies the whole accumulated text on every iteration, which is quadratic. Collect the pieces in a list and call <code class="tp">"".join(parts)</code> once. CPython optimises some simple cases, but the join version is always correct and always clear.</p>"#,
            r#"<h3>Slicing, and why negative indexes are pleasant</h3>"#,
            r#"<p>Slicing works exactly as it does for lists: <code class="tp">s[start:stop:step]</code>, with any part optional. Because indexes may be negative, «everything except the last character» is <code class="tp">s[:-1]</code> and «the last three» is <code class="tp">s[-3:]</code>. Reversing a string is <code class="tp">s[::-1]</code> — a slice, not a method.</p>"#,
            r#"<pre><code>word = "garden"
print(word[1:4])       # "ard"
print(word[:3])        # "gar"
print(word[-2:])       # "en"
print(word[::-1])      # "nedrag"
print(word[::2])       # "grdn"
</code></pre>"#,
            r#"<h3>The method family you actually use</h3>"#,
            r#"<p>There are around forty string methods; a dozen cover almost all real work. Case methods (<code class="tp">upper</code>, <code class="tp">lower</code>, <code class="tp">title</code>, <code class="tp">capitalize</code>) return new strings. <code class="tp">casefold()</code> is the aggressive cousin of <code class="tp">lower()</code> and is the correct choice for case-insensitive comparison, because it handles characters like the German ß.</p>"#,
            r#"<pre><code>raw = "  Ferris the Crab  "
print(raw.strip())              # "Ferris the Crab"
print(raw.lstrip())             # strips the left side only
print(raw.lower().count("r"))   # 3

print("straße".casefold())      # "strasse"
print("a-b-c".replace("-", "+"))
</code></pre>"#,
            r#"<p>Searching has two flavours. <code class="tp">find()</code> returns -1 when the substring is absent; <code class="tp">index()</code> raises <code class="tp">ValueError</code> instead. Neither is «better» — they encode different expectations. For prefixes and suffixes, <code class="tp">startswith()</code> and <code class="tp">endswith()</code> accept a tuple of candidates, which replaces a whole chain of <code class="tp">or</code> comparisons.</p>"#,
            r#"<pre><code>path = "notes.txt"
print(path.endswith((".txt", ".md")))   # True
print("hello ferris".find("ferris"))    # 6
print("hello ferris".count("l"))        # 2
</code></pre>"#,
            r#"<h3>split and join: the round trip</h3>"#,
            r#"<p><code class="tp">split(sep)</code> cuts a string into a list; <code class="tp">join(iterable)</code> glues a list back into a string. Note the asymmetry: <code class="tp">split</code> is a method <i>of the string</i>, while <code class="tp">join</code> is a method <i>of the separator</i>. It reads oddly the first time and then becomes second nature.</p>"#,
            r#"<pre><code>line = "fire,ice,wind"
parts = line.split(",")         # ['fire', 'ice', 'wind']
print(" + ".join(parts))        # fire + ice + wind

print("a  b   c".split())       # ['a', 'b', 'c'] — any whitespace
print("a  b".split(" "))        # ['a', '', 'b'] — exact separator
</code></pre>"#,
            r#"<p>The difference between <code class="tp">split()</code> and <code class="tp">split(" ")</code> is the classic surprise: with no argument, runs of whitespace collapse and empty strings disappear; with an explicit separator, every separator produces a field, including empty ones. For real CSV data, use the <code class="kw">csv</code> module — quoted commas will break naive splitting, and no amount of cleverness fixes that reliably.</p>"#,
            r#"<h3>f-strings and format specs</h3>"#,
            r#"<p>An f-string evaluates expressions inside braces at runtime. After a colon, a format spec controls presentation: width, alignment, fill character, precision, sign, thousands separator and type. The mini-language is shared with <code class="tp">str.format()</code>, so everything you learn here also works there.</p>"#,
            r#"<pre><code>price = 1234.5
name = "crab"
print(f"{name:&gt;10}|")        # right-aligned in 10 columns
print(f"{name:*^10}|")       # centered, padded with *
print(f"{price:,.2f}")       # 1,234.50
print(f"{0.875:.1%}")        # 87.5%
print(f"{42:08b}")           # 00101010 — binary, zero-padded
</code></pre>"#,
            r#"<p>Two practical rules. First, keep expressions inside braces simple — an f-string is a formatting tool, not a place for a nested algorithm. Second, when the same format spec repeats, extract it into a variable and use a nested field: <code class="tp">f"{value:{spec}}"</code>. That is also how dynamic precision works.</p>"#,
            r#"<h3>Escapes, raw strings and multiline text</h3>"#,
            r#"<p>Backslash introduces escapes: <code class="tp">\n</code> newline, <code class="tp">\t</code> tab, <code class="tp">\\</code> a literal backslash, <code class="tp">\u2764</code> a Unicode code point. When you do not want any interpretation — Windows paths, regular expressions — prefix the literal with <code class="kw">r</code> and it becomes a raw string. Triple quotes allow real newlines inside a literal.</p>"#,
            r#"<pre><code>print("line1\nline2")
print("C:\\temp\\new")        # escaped backslashes
print(r"C:\temp\new")        # raw: exactly as written

poem = """Roses are red,
Violets are blue."""
</code></pre>"#,
            r#"<p>A raw string still cannot end with a single backslash, because the backslash would escape the closing quote. And a triple-quoted string used as a docstring keeps its indentation, which is why docstring conventions care about where the closing quotes sit. Both are small details that only bite once, but they bite hard.</p>"#,
            r#"<h3>Unicode, bytes and encoding</h3>"#,
            r#"<p>Python 3 draws a hard line between <code class="kw">str</code> (text, a sequence of code points) and <code class="kw">bytes</code> (raw octets). Files and sockets speak bytes; your program speaks text. <code class="tp">encode()</code> converts text to bytes, <code class="tp">decode()</code> converts back, and UTF-8 is the default in almost every modern context. Mixing the two raises <code class="tp">TypeError</code>, which is a feature: the boundary is explicit.</p>"#,
            r#"<pre><code>text = "Привет, 🦀"
data = text.encode("utf-8")     # bytes
print(len(text), len(data))      # 9 characters, 14 bytes
print(data.decode("utf-8"))      # back to text

print("e" == "é")               # False
import unicodedata
print(unicodedata.normalize("NFC", "e\u0301") == "é")   # True
</code></pre>"#,
            r#"<p>That last pair matters more than it looks. The same visible character can be encoded as one code point or as a base letter plus a combining accent, and the two strings compare unequal. Normalisation (NFC) is the fix, and it is why user-facing identifiers and search keys should be normalised before comparison. Text is easy to slice and surprisingly deep to get exactly right.</p>"#,
            r#"<p>The working checklist for this chapter: slice instead of looping over indexes, prefer <code class="tp">join</code> over <code class="tp">+=</code> in loops, know whether you want <code class="tp">find</code> or <code class="tp">index</code>, use f-strings for every message you build, and keep the text/bytes boundary explicit. Those five habits cover the overwhelming majority of real string work.</p>"#,
        ],
    },
    Article {
        chapter_id: "strings",
        lang: "ru",
        title: "Свитки текста: срезы, методы и спецификаторы формата",
        paragraphs: &[
            r#"<p>Текст — древнейший интерфейс в вычислениях и до сих пор самый частый. Логи, JSON, CSV, HTML, сообщения об ошибках, пользовательский ввод — всё приходит текстом и почти всё уходит текстом. Тип <code class="kw">str</code> в Python необычно богат «из коробки»: срезы, десятки методов и один из самых приятных языков форматирования среди мейнстримных языков. Эта глава — обзор того, что ты действительно будешь использовать.</p>"#,
            r#"<h3>Неизменяемые последовательности кодовых точек Unicode</h3>"#,
            r#"<p>Строка — неизменяемая последовательность. Присвоить в <code class="tp">s[0]</code> нельзя; любая «модификация» возвращает новую строку. Индексация даёт строку из одного символа, а не число — отдельного типа «символ» в Python нет. <code class="tp">len()</code> считает кодовые точки, и это не то же самое, что байты: <code class="tp">len("🦀")</code> равно 1, а в UTF-8 этот символ занимает 4 байта.</p>"#,
            r#"<pre><code>name = "Ferris"
print(name[0], name[-1])     # F s
print(len(name))             # 6
print(len("🦀".encode()))     # 4 — байты, не символы

# name[0] = "f"              # TypeError: неизменяемо
upper = name.upper()         # новая строка
</code></pre>"#,
            r#"<p>У неизменяемости есть последствие для производительности, которое стоит знать сразу: сборка строки через <code class="tp">+=</code> в цикле копирует весь накопленный текст на каждой итерации — это квадратично. Собирай куски в список и один раз вызывай <code class="tp">"".join(parts)</code>. CPython оптимизирует некоторые простые случаи, но версия с join всегда корректна и всегда понятна.</p>"#,
            r#"<h3>Срезы и почему отрицательные индексы приятны</h3>"#,
            r#"<p>Срезы работают так же, как у списков: <code class="tp">s[start:stop:step]</code>, любая часть необязательна. Поскольку индексы могут быть отрицательными, «всё, кроме последнего символа» — это <code class="tp">s[:-1]</code>, а «последние три» — <code class="tp">s[-3:]</code>. Разворот строки — <code class="tp">s[::-1]</code>, срез, а не метод.</p>"#,
            r#"<pre><code>word = "garden"
print(word[1:4])       # "ard"
print(word[:3])        # "gar"
print(word[-2:])       # "en"
print(word[::-1])      # "nedrag"
print(word[::2])       # "grdn"
</code></pre>"#,
            r#"<h3>Семейство методов, которое реально нужно</h3>"#,
            r#"<p>Методов у строк около сорока; дюжина покрывает почти всю реальную работу. Методы регистра (<code class="tp">upper</code>, <code class="tp">lower</code>, <code class="tp">title</code>, <code class="tp">capitalize</code>) возвращают новые строки. <code class="tp">casefold()</code> — агрессивный родственник <code class="tp">lower()</code> и правильный выбор для сравнения без учёта регистра, потому что справляется с символами вроде немецкой ß.</p>"#,
            r#"<pre><code>raw = "  Ferris the Crab  "
print(raw.strip())              # "Ferris the Crab"
print(raw.lstrip())             # снимает только слева
print(raw.lower().count("r"))   # 3

print("straße".casefold())      # "strasse"
print("a-b-c".replace("-", "+"))
</code></pre>"#,
            r#"<p>У поиска два вкуса. <code class="tp">find()</code> возвращает -1, если подстроки нет; <code class="tp">index()</code> вместо этого бросает <code class="tp">ValueError</code>. Ни один не «лучше» — они кодируют разные ожидания. Для префиксов и суффиксов <code class="tp">startswith()</code> и <code class="tp">endswith()</code> принимают кортеж вариантов, что заменяет целую цепочку сравнений через <code class="tp">or</code>.</p>"#,
            r#"<pre><code>path = "notes.txt"
print(path.endswith((".txt", ".md")))   # True
print("hello ferris".find("ferris"))    # 6
print("hello ferris".count("l"))        # 2
</code></pre>"#,
            r#"<h3>split и join: путешествие туда и обратно</h3>"#,
            r#"<p><code class="tp">split(sep)</code> режет строку в список; <code class="tp">join(iterable)</code> склеивает список обратно в строку. Обрати внимание на асимметрию: <code class="tp">split</code> — метод <i>строки</i>, а <code class="tp">join</code> — метод <i>разделителя</i>. В первый раз читается странно, потом становится естественным.</p>"#,
            r#"<pre><code>line = "fire,ice,wind"
parts = line.split(",")         # ['fire', 'ice', 'wind']
print(" + ".join(parts))        # fire + ice + wind

print("a  b   c".split())       # ['a', 'b', 'c'] — любые пробелы
print("a  b".split(" "))        # ['a', '', 'b'] — точный разделитель
</code></pre>"#,
            r#"<p>Разница между <code class="tp">split()</code> и <code class="tp">split(" ")</code> — классический сюрприз: без аргумента серии пробелов схлопываются и пустые строки исчезают; с явным разделителем каждый разделитель даёт поле, включая пустые. Для настоящих CSV используй модуль <code class="kw">csv</code>: запятые внутри кавычек сломают наивное разбиение, и никакая хитрость не исправит это надёжно.</p>"#,
            r#"<h3>f-строки и спецификаторы формата</h3>"#,
            r#"<p>f-строка вычисляет выражения в фигурных скобках во время выполнения. После двоеточия спецификатор формата управляет представлением: ширина, выравнивание, символ заполнения, точность, знак, разделитель тысяч и тип. Этот мини-язык общий со <code class="tp">str.format()</code>, так что всё выученное работает и там.</p>"#,
            r#"<pre><code>price = 1234.5
name = "crab"
print(f"{name:&gt;10}|")        # выравнивание вправо в 10 колонках
print(f"{name:*^10}|")       # по центру, заполнение *
print(f"{price:,.2f}")       # 1,234.50
print(f"{0.875:.1%}")        # 87.5%
print(f"{42:08b}")           # 00101010 — двоичное, с нулями
</code></pre>"#,
            r#"<p>Два практических правила. Первое: держи выражения в скобках простыми — f-строка инструмент форматирования, а не место для вложенного алгоритма. Второе: если один и тот же спецификатор повторяется, вынеси его в переменную и используй вложенное поле: <code class="tp">f"{value:{spec}}"</code>. Так же работает динамическая точность.</p>"#,
            r#"<h3>Escape-последовательности, сырые строки и многострочный текст</h3>"#,
            r#"<p>Обратный слэш вводит escape: <code class="tp">\n</code> перевод строки, <code class="tp">\t</code> табуляция, <code class="tp">\\</code> буквальный обратный слэш, <code class="tp">\u2764</code> кодовая точка Unicode. Когда никакой интерпретации не нужно — пути Windows, регулярные выражения — поставь перед литералом <code class="kw">r</code>, и он станет сырой строкой. Тройные кавычки позволяют настоящие переводы строк внутри литерала.</p>"#,
            r#"<pre><code>print("line1\nline2")
print("C:\\temp\\new")        # экранированные слэши
print(r"C:\temp\new")        # сырая: ровно как написано

poem = """Roses are red,
Violets are blue."""
</code></pre>"#,
            r#"<p>Сырая строка всё равно не может заканчиваться одиночным обратным слэшем: он экранирует закрывающую кавычку. А тройная строка, использованная как docstring, сохраняет отступы — поэтому соглашения о docstring'ах заботятся о том, где стоят закрывающие кавычки. Обе детали кусаются лишь однажды, но кусаются больно.</p>"#,
            r#"<h3>Unicode, байты и кодировка</h3>"#,
            r#"<p>Python 3 жёстко разделяет <code class="kw">str</code> (текст, последовательность кодовых точек) и <code class="kw">bytes</code> (сырые октеты). Файлы и сокеты говорят байтами; твоя программа говорит текстом. <code class="tp">encode()</code> превращает текст в байты, <code class="tp">decode()</code> — обратно, а UTF-8 по умолчанию почти везде в современном мире. Смешение двух типов даёт <code class="tp">TypeError</code>, и это плюс: граница явная.</p>"#,
            r#"<pre><code>text = "Привет, 🦀"
data = text.encode("utf-8")     # байты
print(len(text), len(data))      # 9 символов, 14 байт
print(data.decode("utf-8"))      # снова текст

print("e" == "é")               # False
import unicodedata
print(unicodedata.normalize("NFC", "e\u0301") == "é")   # True
</code></pre>"#,
            r#"<p>Последняя пара важнее, чем кажется. Один и тот же видимый символ может быть закодирован одной кодовой точкой или базовой буквой плюс комбинирующим акцентом, и такие строки сравниваются как неравные. Лечится нормализацией (NFC), и именно поэтому пользовательские идентификаторы и поисковые ключи стоит нормализовать перед сравнением. Текст легко резать и удивительно глубоко делать правильно.</p>"#,
            r#"<p>Рабочий чек-лист главы: режь срезами вместо циклов по индексам, предпочитай <code class="tp">join</code> вместо <code class="tp">+=</code> в циклах, знай, нужен тебе <code class="tp">find</code> или <code class="tp">index</code>, используй f-строки для каждого собираемого сообщения и держи границу текст/байты явной. Эти пять привычек покрывают подавляющее большинство реальной работы со строками.</p>"#,
        ],
    },
    Article {
        chapter_id: "strings",
        lang: "ko",
        title: "문자의 두루마리: 슬라이싱, 메서드, 서식 지정자",
        paragraphs: &[
            r#"<p>텍스트는 컴퓨팅에서 가장 오래된 인터페이스이고 여전히 가장 흔합니다. 로그, JSON, CSV, HTML, 오류 메시지, 사용자 입력 — 모든 것이 텍스트로 오고 대부분 텍스트로 나갑니다. Python의 <code class="kw">str</code>은 기본 상태에서 유난히 유능합니다. 슬라이싱, 수십 개의 메서드, 그리고 주류 언어 중 손꼽히게 편한 서식 언어를 갖췄죠. 이 장은 실제로 쓰게 될 부분들을 둘러봅니다.</p>"#,
            r#"<h3>유니코드 코드 포인트의 불변 시퀀스</h3>"#,
            r#"<p>문자열은 불변 시퀀스입니다. <code class="tp">s[0]</code>에 대입할 수 없고, 모든 '수정'은 새 문자열을 돌려줍니다. 인덱싱은 숫자가 아니라 한 글자 문자열을 줍니다. Python에는 별도의 문자 타입이 없습니다. <code class="tp">len()</code>은 코드 포인트를 세는데, 이는 바이트 수와 다릅니다. <code class="tp">len("🦀")</code>는 1이지만 UTF-8 인코딩으로는 4바이트를 차지합니다.</p>"#,
            r#"<pre><code>name = "Ferris"
print(name[0], name[-1])     # F s
print(len(name))             # 6
print(len("🦀".encode()))     # 4 — 문자 아니라 바이트

# name[0] = "f"              # TypeError: 불변
upper = name.upper()         # 새 문자열
</code></pre>"#,
            r#"<p>불변성에는 일찍 알아 둘 성능상의 결과가 있습니다. 반복문 안에서 <code class="tp">+=</code>로 문자열을 만들면 매 반복마다 누적된 전체 텍스트를 복사하므로 제곱 시간이 됩니다. 조각을 리스트에 모으고 마지막에 <code class="tp">"".join(parts)</code>를 한 번 호출하세요. CPython은 일부 단순한 경우를 최적화하지만, join 버전은 언제나 정확하고 언제나 명확합니다.</p>"#,
            r#"<h3>슬라이싱, 그리고 음수 인덱스가 편한 이유</h3>"#,
            r#"<p>슬라이싱은 리스트와 똑같이 동작합니다. <code class="tp">s[start:stop:step]</code>이고 어느 부분이든 생략할 수 있습니다. 인덱스가 음수일 수 있으므로 '마지막 글자만 빼고 전부'는 <code class="tp">s[:-1]</code>, '마지막 세 글자'는 <code class="tp">s[-3:]</code>입니다. 문자열 뒤집기는 <code class="tp">s[::-1]</code> — 메서드가 아니라 슬라이스입니다.</p>"#,
            r#"<pre><code>word = "garden"
print(word[1:4])       # "ard"
print(word[:3])        # "gar"
print(word[-2:])       # "en"
print(word[::-1])      # "nedrag"
print(word[::2])       # "grdn"
</code></pre>"#,
            r#"<h3>실제로 쓰는 메서드 가족</h3>"#,
            r#"<p>문자열 메서드는 마흔 개쯤 되지만, 열두 개면 실무의 거의 전부를 덮습니다. 대소문자 메서드(<code class="tp">upper</code>, <code class="tp">lower</code>, <code class="tp">title</code>, <code class="tp">capitalize</code>)는 새 문자열을 돌려줍니다. <code class="tp">casefold()</code>는 <code class="tp">lower()</code>의 공격적인 사촌이고 대소문자 무시 비교의 올바른 선택입니다. 독일어 ß 같은 문자를 처리하니까요.</p>"#,
            r#"<pre><code>raw = "  Ferris the Crab  "
print(raw.strip())              # "Ferris the Crab"
print(raw.lstrip())             # 왼쪽만 제거
print(raw.lower().count("r"))   # 3

print("straße".casefold())      # "strasse"
print("a-b-c".replace("-", "+"))
</code></pre>"#,
            r#"<p>검색에는 두 가지 맛이 있습니다. <code class="tp">find()</code>는 부분 문자열이 없으면 -1을 돌려주고, <code class="tp">index()</code>는 대신 <code class="tp">ValueError</code>를 던집니다. 어느 쪽이 '더 좋다'가 아니라 서로 다른 기대를 담고 있을 뿐입니다. 접두사와 접미사에는 <code class="tp">startswith()</code>와 <code class="tp">endswith()</code>가 후보 튜플을 받아, <code class="tp">or</code> 비교 연쇄를 통째로 대체합니다.</p>"#,
            r#"<pre><code>path = "notes.txt"
print(path.endswith((".txt", ".md")))   # True
print("hello ferris".find("ferris"))    # 6
print("hello ferris".count("l"))        # 2
</code></pre>"#,
            r#"<h3>split과 join: 왕복 여행</h3>"#,
            r#"<p><code class="tp">split(sep)</code>는 문자열을 리스트로 자르고, <code class="tp">join(iterable)</code>은 리스트를 다시 문자열로 붙입니다. 비대칭에 주목하세요. <code class="tp">split</code>은 <i>문자열의</i> 메서드이고, <code class="tp">join</code>은 <i>구분자의</i> 메서드입니다. 처음엔 이상하게 읽히고 곧 자연스러워집니다.</p>"#,
            r#"<pre><code>line = "fire,ice,wind"
parts = line.split(",")         # ['fire', 'ice', 'wind']
print(" + ".join(parts))        # fire + ice + wind

print("a  b   c".split())       # ['a', 'b', 'c'] — 모든 공백
print("a  b".split(" "))        # ['a', '', 'b'] — 정확한 구분자
</code></pre>"#,
            r#"<p><code class="tp">split()</code>과 <code class="tp">split(" ")</code>의 차이는 고전적인 놀라움입니다. 인자가 없으면 연속 공백이 하나로 합쳐지고 빈 문자열이 사라집니다. 명시적 구분자를 주면 구분자마다 필드가 생기고 빈 필드도 포함됩니다. 진짜 CSV에는 <code class="kw">csv</code> 모듈을 쓰세요. 따옴표 안의 쉼표가 단순 분할을 깨뜨리고, 어떤 요령으로도 안정적으로 고칠 수 없습니다.</p>"#,
            r#"<h3>f-string과 서식 지정자</h3>"#,
            r#"<p>f-string은 중괄호 안의 식을 런타임에 평가합니다. 콜론 뒤의 서식 지정자는 표현을 제어합니다. 너비, 정렬, 채움 문자, 정밀도, 부호, 천 단위 구분, 타입입니다. 이 미니 언어는 <code class="tp">str.format()</code>과 공유되므로 여기서 배운 것은 거기서도 통합니다.</p>"#,
            r#"<pre><code>price = 1234.5
name = "crab"
print(f"{name:&gt;10}|")        # 10칸에서 오른쪽 정렬
print(f"{name:*^10}|")       # 가운데 정렬, *로 채움
print(f"{price:,.2f}")       # 1,234.50
print(f"{0.875:.1%}")        # 87.5%
print(f"{42:08b}")           # 00101010 — 2진수, 0 채움
</code></pre>"#,
            r#"<p>실용 규칙 두 가지. 첫째, 중괄호 안의 식은 단순하게 유지하세요. f-string은 서식 도구이지 중첩 알고리즘의 자리가 아닙니다. 둘째, 같은 서식 지정자가 반복되면 변수로 빼고 중첩 필드를 쓰세요. <code class="tp">f"{value:{spec}}"</code>입니다. 동적 정밀도도 같은 방식입니다.</p>"#,
            r#"<h3>이스케이프, 원시 문자열, 여러 줄 텍스트</h3>"#,
            r#"<p>역슬래시는 이스케이프를 시작합니다. <code class="tp">\n</code> 줄바꿈, <code class="tp">\t</code> 탭, <code class="tp">\\</code> 문자 그대로의 역슬래시, <code class="tp">\u2764</code> 유니코드 코드 포인트입니다. 어떤 해석도 원하지 않을 때 — Windows 경로, 정규식 — 리터럴 앞에 <code class="kw">r</code>을 붙이면 원시 문자열이 됩니다. 삼중 따옴표는 리터럴 안에 실제 줄바꿈을 허용합니다.</p>"#,
            r#"<pre><code>print("line1\nline2")
print("C:\\temp\\new")        # 이스케이프된 역슬래시
print(r"C:\temp\new")        # 원시: 쓴 그대로

poem = """Roses are red,
Violets are blue."""
</code></pre>"#,
            r#"<p>원시 문자열도 역슬래시 하나로 끝날 수는 없습니다. 그 역슬래시가 닫는 따옴표를 이스케이프하기 때문입니다. 그리고 독스트링으로 쓴 삼중 문자열은 들여쓰기를 그대로 유지합니다. 독스트링 관례가 닫는 따옴표의 위치를 신경 쓰는 이유죠. 둘 다 한 번만 물지만, 한 번 물면 아프게 문다고 합니다.</p>"#,
            r#"<h3>유니코드, 바이트, 인코딩</h3>"#,
            r#"<p>Python 3는 <code class="kw">str</code>(텍스트, 코드 포인트의 시퀀스)과 <code class="kw">bytes</code>(원시 옥텟)를 엄격히 나눕니다. 파일과 소켓은 바이트로 말하고, 당신의 프로그램은 텍스트로 말합니다. <code class="tp">encode()</code>는 텍스트를 바이트로, <code class="tp">decode()</code>는 반대로 바꾸며, UTF-8이 현대의 거의 모든 맥락에서 기본값입니다. 둘을 섞으면 <code class="tp">TypeError</code>가 납니다. 경계가 명시적이라는 점에서 장점입니다.</p>"#,
            r#"<pre><code>text = "Привет, 🦀"
data = text.encode("utf-8")     # 바이트
print(len(text), len(data))      # 9자, 14바이트
print(data.decode("utf-8"))      # 다시 텍스트

print("e" == "é")               # False
import unicodedata
print(unicodedata.normalize("NFC", "e\u0301") == "é")   # True
</code></pre>"#,
            r#"<p>마지막 쌍은 보기보다 중요합니다. 같은 눈에 보이는 문자라도 하나의 코드 포인트로 인코딩될 수도 있고, 기본 문자 더하기 결합 악센트로 인코딩될 수도 있습니다. 두 문자열은 같지 않다고 비교됩니다. 정규화(NFC)가 해법이고, 사용자 대상 식별자와 검색 키를 비교 전에 정규화해야 하는 이유입니다. 텍스트는 자르기 쉽고 정확히 다루기는 놀랍게 깊습니다.</p>"#,
            r#"<p>이 장의 실무 체크리스트입니다. 인덱스 루프 대신 슬라이스를 쓰고, 반복문에서 <code class="tp">+=</code> 대신 <code class="tp">join</code>을 쓰고, <code class="tp">find</code>가 필요한지 <code class="tp">index</code>가 필요한지 알고, 만드는 모든 메시지에 f-string을 쓰고, 텍스트/바이트 경계를 명시적으로 유지하세요. 이 다섯 습관이 실제 문자열 작업의 압도적 다수를 덮습니다.</p>"#,
        ],
    },
];
