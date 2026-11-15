//! Chapter 7 — Court of Exceptions (try/except, raise, files, JSON).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "errors",
        lang: "en",
        title: "Court of Exceptions: Failure as a First-Class Citizen",
        paragraphs: &[
            r#"<p>Every non-trivial program fails: files are missing, networks drop, users type letters where a number was expected. The question is never «will it fail» but «will the failure be visible, attributable and recoverable». Python answers with exceptions — objects that travel up the call stack until something catches them. Learning to read a traceback and to raise your own errors is the difference between a program that breaks mysteriously and one that explains itself.</p>"#,
            r#"<h3>A traceback is a map, not an insult</h3>"#,
            r#"<p>When an exception is not caught, Python prints a traceback and exits with a non-zero status. Read it <b>bottom-up</b>: the last line names the exception type and message, the line above it shows the exact source line that failed, and the frames above show how execution got there. The topmost frame is usually library code you did not write — start from the bottom.</p>"#,
            r#"<pre><code>Traceback (most recent call last):
  File "garden.py", line 7, in &lt;module&gt;
    plant("oak")
  File "garden.py", line 3, in plant
    return soil[name]
KeyError: 'oak'
</code></pre>"#,
            r#"<p>That traceback says three things: the exception type is <code class="tp">KeyError</code>, the missing key is <code class="tp">'oak'</code>, and the failing expression is <code class="tp">soil[name]</code> called from line 7. A good error message is worth a debugging session; when you raise your own, include the offending value.</p>"#,
            r#"<h3>try, except, else, finally</h3>"#,
            r#"<p>The four clauses have precise jobs. <code class="kw">try</code> marks the guarded block. <code class="kw">except</code> handles a matching exception. <code class="kw">else</code> runs only when the try block finished <b>without</b> an exception — the right place for follow-up work that should not be protected. <code class="kw">finally</code> always runs, whether the block succeeded, failed, or returned early.</p>"#,
            r#"<pre><code>def parse(text):
    try:
        value = int(text)
    except ValueError:
        print("not a number")
        return None
    else:
        print("parsed fine")     # only on success
        return value
    finally:
        print("done")            # always

print(parse("42"))
print(parse("abc"))
</code></pre>"#,
            r#"<p>Putting follow-up code in <code class="kw">else</code> rather than at the end of <code class="kw">try</code> matters: an exception raised there would otherwise be caught by the same handler, hiding a real bug behind a misleading message.</p>"#,
            r#"<h3>Catch specifically, or not at all</h3>"#,
            r#"<p>A bare <code class="kw">except:</code> catches everything, including <code class="tp">KeyboardInterrupt</code> and <code class="tp">SystemExit</code>, and turns a crash into a silent wrong answer. Name the exception you expect. Order matters too: handlers are checked top to bottom, so a subclass must come before its parent, otherwise the parent swallows it first.</p>"#,
            r#"<pre><code>try:
    data = int("abc")
except ValueError as err:       # bind the object
    print("bad value:", err)
except (TypeError, KeyError):   # several types, one handler
    print("bad shape")
except Exception as err:        # last resort, still named
    print("unexpected:", type(err).__name__)
</code></pre>"#,
            r#"<p><code class="tp">except Exception</code> is acceptable at the top of a long-running service where you must log and continue; a bare <code class="tp">except:</code> almost never is. And swallowing an exception without logging it is worse than crashing — the program keeps running with corrupted state and no evidence of why.</p>"#,
            r#"<h3>raise: announcing a problem</h3>"#,
            r#"<p><code class="kw">raise</code> with an exception instance stops normal flow and starts unwinding. Inside an <code class="kw">except</code> block, a bare <code class="kw">raise</code> re-raises the current exception with its original traceback, which is what you want when you only need to log and pass it on. <code class="tp">raise NewError(...) from err</code> chains the two, preserving the cause in the traceback.</p>"#,
            r#"<pre><code>def withdraw(balance, amount):
    if amount &lt;= 0:
        raise ValueError(f"amount must be positive, got {amount}")
    if amount &gt; balance:
        raise ValueError(f"insufficient funds: {balance} &lt; {amount}")
    return balance - amount

try:
    withdraw(10, 50)
except ValueError as err:
    print("refused:", err)
</code></pre>"#,
            r#"<p>The message is part of the interface. «Insufficient funds: 10 &lt; 50» tells the reader what happened and what the numbers were; «error» tells them nothing and costs them ten minutes. When you catch an exception only to add context, use <code class="tp">raise ... from err</code> so the original cause is not lost.</p>"#,
            r#"<h3>Custom exceptions</h3>"#,
            r#"<p>Define your own exception when callers need to distinguish <i>your</i> failures from everyone else's. Subclass <code class="kw">Exception</code> (never <code class="kw">BaseException</code>), give it a clear name, and build a small hierarchy for a domain: a base <code class="tp">GardenError</code> and specific children. Callers can then catch the base for «anything from the garden» or a child for one precise case.</p>"#,
            r#"<pre><code>class GardenError(Exception):
    """Base class for all garden failures."""

class PlotTaken(GardenError):
    def __init__(self, plot):
        super().__init__(f"plot {plot} is already taken")
        self.plot = plot

try:
    raise PlotTaken(7)
except GardenError as err:
    print(type(err).__name__, err, err.plot)
</code></pre>"#,
            r#"<p>Storing structured data on the exception (<code class="tp">self.plot</code>) is often better than encoding it into a string, because the handler can then react without parsing the message. Keep messages human-readable and data separate; both have readers.</p>"#,
            r#"<h3>assert is for invariants, not validation</h3>"#,
            r#"<p><code class="kw">assert</code> is a debugging tool. It states something that must be true if the code is correct, and it is <b>removed entirely</b> when Python runs with <code class="tp">-O</code>. Never use it to validate user input or to enforce a security rule — the check can vanish. For anything that must always hold at runtime, raise a real exception.</p>"#,
            r#"<pre><code>def mean(values):
    assert values, "mean() of an empty sequence"
    return sum(values) / len(values)

print(mean([1, 2, 3]))       # 2.0
</code></pre>"#,
            r#"<h3>with: cleanup you cannot forget</h3>"#,
            r#"<p>A context manager guarantees that cleanup runs, even when the body raises. Files, locks, database transactions and temporary directories all use the same protocol: <code class="tp">__enter__</code> on the way in, <code class="tp">__exit__</code> on the way out — including the exceptional way out. That is why <code class="kw">with open(...)</code> is not a stylistic preference but a correctness requirement.</p>"#,
            r#"<pre><code>with open("notes.txt", "w", encoding="utf-8") as file:
    file.write("Ferris was here\n")

class Gate:
    def __enter__(self):
        print("open")
        return self
    def __exit__(self, exc_type, exc, tb):
        print("close")
        return False        # False = do not swallow exceptions

with Gate():
    print("inside")
</code></pre>"#,
            r#"<p>For small one-off managers, <code class="tp">contextlib.contextmanager</code> turns a generator into a context manager: everything before <code class="kw">yield</code> is setup, everything after is teardown, and a <code class="tp">try/finally</code> around the yield keeps the guarantee. It is shorter than a class and just as correct.</p>"#,
            r#"<h3>Files, paths and JSON</h3>"#,
            r#"<p><code class="tp">open()</code> takes a mode — <code class="tp">"r"</code>, <code class="tp">"w"</code>, <code class="tp">"a"</code>, plus <code class="tp">"b"</code> for binary — and, for text, an encoding. Always pass <code class="tp">encoding="utf-8"</code> explicitly: the platform default is not UTF-8 everywhere, and «works on my machine» is exactly the bug this prevents. <code class="kw">pathlib.Path</code> gives you paths as objects with methods instead of string juggling.</p>"#,
            r#"<pre><code>from pathlib import Path
import json

path = Path("data") / "bag.json"
path.parent.mkdir(parents=True, exist_ok=True)

with path.open("w", encoding="utf-8") as fh:
    json.dump({"coins": 10}, fh)

with path.open(encoding="utf-8") as fh:
    bag = json.load(fh)

text = json.dumps(bag)          # dict -&gt; str
same = json.loads(text)         # str -&gt; dict
</code></pre>"#,
            r#"<p>The <code class="tp">s</code> suffix is the whole mnemonic: <code class="tp">load</code>/<code class="tp">dump</code> work with file objects, <code class="tp">loads</code>/<code class="tp">dumps</code> work with strings. JSON parsing raises <code class="tp">json.JSONDecodeError</code> on malformed input, which is a <code class="tp">ValueError</code> subclass — catch it precisely, and treat external files as untrusted input.</p>"#,
            r#"<h3>EAFP: easier to ask forgiveness</h3>"#,
            r#"<p>Python culture prefers «easier to ask forgiveness than permission»: try the operation and handle the exception, rather than checking every precondition first. <code class="tp">try: value = bag["coins"] except KeyError:</code> is idiomatic and race-free, while <code class="tp">if "coins" in bag:</code> followed by a lookup does the work twice and can still fail if the state changes in between.</p>"#,
            r#"<pre><code># EAFP
try:
    coins = bag["coins"]
except KeyError:
    coins = 0

# LBYL — more lines, two lookups, still racy in concurrent code
if "coins" in bag:
    coins = bag["coins"]
else:
    coins = 0
</code></pre>"#,
            r#"<p>Use look-before-you-leap when the check is cheap and the failure is expensive or noisy — validating a form, for instance. Use EAFP when the happy path is the common path. Either way, the rule from the beginning of this chapter holds: every failure should be either handled meaningfully or allowed to surface with a message a human can act on.</p>"#,
        ],
    },
    Article {
        chapter_id: "errors",
        lang: "ru",
        title: "Суд исключений: ошибка как полноправный гражданин",
        paragraphs: &[
            r#"<p>Любая нетривиальная программа падает: файлы отсутствуют, сеть рвётся, пользователи вводят буквы там, где ждали число. Вопрос никогда не в том, «упадёт ли она», а в том, «будет ли падение видимым, объяснимым и исправимым». Python отвечает исключениями — объектами, которые поднимаются по стеку вызовов, пока что-нибудь их не поймает. Умение читать traceback и поднимать собственные ошибки — это разница между программой, которая ломается загадочно, и программой, которая объясняет себя.</p>"#,
            r#"<h3>Traceback — это карта, а не оскорбление</h3>"#,
            r#"<p>Когда исключение не поймано, Python печатает traceback и выходит с ненулевым кодом. Читай его <b>снизу вверх</b>: последняя строка называет тип исключения и сообщение, строка выше показывает точную исходную строку, которая упала, а кадры выше — как выполнение туда дошло. Самый верхний кадр обычно библиотечный код, который ты не писал, — начинай с конца.</p>"#,
            r#"<pre><code>Traceback (most recent call last):
  File "garden.py", line 7, in &lt;module&gt;
    plant("oak")
  File "garden.py", line 3, in plant
    return soil[name]
KeyError: 'oak'
</code></pre>"#,
            r#"<p>Этот traceback говорит три вещи: тип исключения — <code class="tp">KeyError</code>, отсутствующий ключ — <code class="tp">'oak'</code>, а упавшее выражение — <code class="tp">soil[name]</code>, вызванное из строки 7. Хорошее сообщение об ошибке стоит целой сессии отладки; когда поднимаешь своё, включай в него провинившееся значение.</p>"#,
            r#"<h3>try, except, else, finally</h3>"#,
            r#"<p>У четырёх веток точные обязанности. <code class="kw">try</code> помечает охраняемый блок. <code class="kw">except</code> обрабатывает подходящее исключение. <code class="kw">else</code> выполняется, только если блок try завершился <b>без</b> исключения — правильное место для последующих действий, которые не нужно защищать. <code class="kw">finally</code> выполняется всегда: и при успехе, и при ошибке, и при досрочном возврате.</p>"#,
            r#"<pre><code>def parse(text):
    try:
        value = int(text)
    except ValueError:
        print("not a number")
        return None
    else:
        print("parsed fine")     # только при успехе
        return value
    finally:
        print("done")            # всегда

print(parse("42"))
print(parse("abc"))
</code></pre>"#,
            r#"<p>Помещать последующие действия в <code class="kw">else</code>, а не в конец <code class="kw">try</code>, важно: исключение, поднятое там, иначе поймает тот же обработчик и спрячет настоящий баг за вводящим в заблуждение сообщением.</p>"#,
            r#"<h3>Лови конкретно — или не лови вовсе</h3>"#,
            r#"<p>Голый <code class="kw">except:</code> ловит всё, включая <code class="tp">KeyboardInterrupt</code> и <code class="tp">SystemExit</code>, и превращает падение в тихий неверный ответ. Называй исключение, которое ждёшь. Порядок тоже важен: обработчики проверяются сверху вниз, поэтому подкласс должен идти раньше родителя, иначе родитель проглотит его первым.</p>"#,
            r#"<pre><code>try:
    data = int("abc")
except ValueError as err:       # связываем объект
    print("bad value:", err)
except (TypeError, KeyError):   # несколько типов, один обработчик
    print("bad shape")
except Exception as err:        # крайний случай, но именованный
    print("unexpected:", type(err).__name__)
</code></pre>"#,
            r#"<p><code class="tp">except Exception</code> допустим на верхнем уровне долго живущего сервиса, где нужно залогировать и продолжить; голый <code class="tp">except:</code> — почти никогда. А проглатывание исключения без записи в лог хуже падения: программа продолжает работать с испорченным состоянием и без следов того, почему.</p>"#,
            r#"<h3>raise: объявить проблему</h3>"#,
            r#"<p><code class="kw">raise</code> с экземпляром исключения останавливает нормальный поток и запускает раскрутку стека. Внутри блока <code class="kw">except</code> голый <code class="kw">raise</code> поднимает текущее исключение с исходным traceback — это то, что нужно, когда надо только залогировать и передать дальше. <code class="tp">raise NewError(...) from err</code> связывает два исключения, сохраняя причину в traceback.</p>"#,
            r#"<pre><code>def withdraw(balance, amount):
    if amount &lt;= 0:
        raise ValueError(f"amount must be positive, got {amount}")
    if amount &gt; balance:
        raise ValueError(f"insufficient funds: {balance} &lt; {amount}")
    return balance - amount

try:
    withdraw(10, 50)
except ValueError as err:
    print("refused:", err)
</code></pre>"#,
            r#"<p>Сообщение — часть интерфейса. «Insufficient funds: 10 &lt; 50» говорит читателю, что случилось и какие были числа; «error» не говорит ничего и стоит десяти минут. Когда ловишь исключение только чтобы добавить контекст, используй <code class="tp">raise ... from err</code>, чтобы исходная причина не потерялась.</p>"#,
            r#"<h3>Свои исключения</h3>"#,
            r#"<p>Определяй собственное исключение, когда вызывающему нужно отличать <i>твои</i> сбои от всех остальных. Наследуйся от <code class="kw">Exception</code> (никогда от <code class="kw">BaseException</code>), дай ясное имя и построй небольшую иерархию для предметной области: базовый <code class="tp">GardenError</code> и конкретные наследники. Тогда вызывающий поймает базу для «чего угодно из сада» или ребёнка для одного точного случая.</p>"#,
            r#"<pre><code>class GardenError(Exception):
    """Base class for all garden failures."""

class PlotTaken(GardenError):
    def __init__(self, plot):
        super().__init__(f"plot {plot} is already taken")
        self.plot = plot

try:
    raise PlotTaken(7)
except GardenError as err:
    print(type(err).__name__, err, err.plot)
</code></pre>"#,
            r#"<p>Хранить структурированные данные в исключении (<code class="tp">self.plot</code>) часто лучше, чем кодировать их в строку: обработчик сможет отреагировать, не разбирая сообщение. Держи сообщения человекочитаемыми, а данные отдельно — у обоих есть читатели.</p>"#,
            r#"<h3>assert — для инвариантов, не для валидации</h3>"#,
            r#"<p><code class="kw">assert</code> — инструмент отладки. Он утверждает то, что должно быть истинно, если код корректен, и <b>полностью удаляется</b>, когда Python запущен с <code class="tp">-O</code>. Никогда не используй его для проверки пользовательского ввода или защиты правила безопасности — проверка может исчезнуть. Для всего, что должно выполняться всегда, поднимай настоящее исключение.</p>"#,
            r#"<pre><code>def mean(values):
    assert values, "mean() of an empty sequence"
    return sum(values) / len(values)

print(mean([1, 2, 3]))       # 2.0
</code></pre>"#,
            r#"<h3>with: очистка, которую нельзя забыть</h3>"#,
            r#"<p>Контекстный менеджер гарантирует, что очистка выполнится, даже если тело поднимет исключение. Файлы, блокировки, транзакции баз данных и временные каталоги используют один протокол: <code class="tp">__enter__</code> на входе, <code class="tp">__exit__</code> на выходе — включая выход через исключение. Поэтому <code class="kw">with open(...)</code> — не стилистическое предпочтение, а требование корректности.</p>"#,
            r#"<pre><code>with open("notes.txt", "w", encoding="utf-8") as file:
    file.write("Ferris was here\n")

class Gate:
    def __enter__(self):
        print("open")
        return self
    def __exit__(self, exc_type, exc, tb):
        print("close")
        return False        # False = не глотать исключения

with Gate():
    print("inside")
</code></pre>"#,
            r#"<p>Для маленьких одноразовых менеджеров <code class="tp">contextlib.contextmanager</code> превращает генератор в контекстный менеджер: всё до <code class="kw">yield</code> — настройка, всё после — очистка, а <code class="tp">try/finally</code> вокруг yield сохраняет гарантию. Короче класса и так же корректно.</p>"#,
            r#"<h3>Файлы, пути и JSON</h3>"#,
            r#"<p><code class="tp">open()</code> принимает режим — <code class="tp">"r"</code>, <code class="tp">"w"</code>, <code class="tp">"a"</code>, плюс <code class="tp">"b"</code> для двоичного — и для текста кодировку. Всегда передавай <code class="tp">encoding="utf-8"</code> явно: платформенная по умолчанию не везде UTF-8, и «у меня работает» — ровно тот баг, который это предотвращает. <code class="kw">pathlib.Path</code> даёт пути как объекты с методами вместо жонглирования строками.</p>"#,
            r#"<pre><code>from pathlib import Path
import json

path = Path("data") / "bag.json"
path.parent.mkdir(parents=True, exist_ok=True)

with path.open("w", encoding="utf-8") as fh:
    json.dump({"coins": 10}, fh)

with path.open(encoding="utf-8") as fh:
    bag = json.load(fh)

text = json.dumps(bag)          # dict -&gt; str
same = json.loads(text)         # str -&gt; dict
</code></pre>"#,
            r#"<p>Суффикс <code class="tp">s</code> — вся мнемоника: <code class="tp">load</code>/<code class="tp">dump</code> работают с файловыми объектами, <code class="tp">loads</code>/<code class="tp">dumps</code> — со строками. Разбор JSON поднимает <code class="tp">json.JSONDecodeError</code> на битом вводе, а это подкласс <code class="tp">ValueError</code> — лови его точно и считай внешние файлы недоверенным вводом.</p>"#,
            r#"<h3>EAFP: проще попросить прощения</h3>"#,
            r#"<p>Культура Python предпочитает «проще попросить прощения, чем разрешения»: попробуй операцию и обработай исключение, вместо того чтобы проверять все предпосылки заранее. <code class="tp">try: value = bag["coins"] except KeyError:</code> идиоматично и свободно от гонок, а <code class="tp">if "coins" in bag:</code> с последующим обращением делает работу дважды и всё равно может упасть, если состояние изменится между проверкой и доступом.</p>"#,
            r#"<pre><code># EAFP
try:
    coins = bag["coins"]
except KeyError:
    coins = 0

# LBYL — больше строк, два обращения, в конкурентном коде всё равно гонка
if "coins" in bag:
    coins = bag["coins"]
else:
    coins = 0
</code></pre>"#,
            r#"<p>Смотри-прежде-чем-прыгнуть, когда проверка дешева, а сбой дорог или шумен — например, при валидации формы. Используй EAFP, когда счастливый путь и есть обычный. В любом случае правило из начала главы действует: каждый сбой должен быть либо осмысленно обработан, либо выпущен наружу с сообщением, по которому человек может действовать.</p>"#,
        ],
    },
    Article {
        chapter_id: "errors",
        lang: "ko",
        title: "예외의 법정: 실패를 일등 시민으로",
        paragraphs: &[
            r#"<p>사소하지 않은 모든 프로그램은 실패합니다. 파일이 없고, 네트워크가 끊기고, 사용자가 숫자 자리에 글자를 칩니다. 질문은 '실패할까'가 아니라 '실패가 보이고, 원인을 알 수 있고, 복구 가능할까'입니다. Python은 예외로 답합니다. 무언가 잡을 때까지 호출 스택을 타고 올라가는 객체죠. 트레이스백을 읽고 직접 오류를 일으키는 법을 아는 것이, 신비롭게 깨지는 프로그램과 스스로를 설명하는 프로그램의 차이입니다.</p>"#,
            r#"<h3>트레이스백은 모욕이 아니라 지도</h3>"#,
            r#"<p>예외가 잡히지 않으면 Python은 트레이스백을 출력하고 0이 아닌 상태로 종료합니다. <b>아래에서 위로</b> 읽으세요. 마지막 줄이 예외 타입과 메시지이고, 그 위 줄이 실패한 정확한 소스 줄이며, 더 위의 프레임들이 어떻게 거기까지 왔는지 보여 줍니다. 맨 위 프레임은 대개 당신이 쓰지 않은 라이브러리 코드입니다. 끝에서 시작하세요.</p>"#,
            r#"<pre><code>Traceback (most recent call last):
  File "garden.py", line 7, in &lt;module&gt;
    plant("oak")
  File "garden.py", line 3, in plant
    return soil[name]
KeyError: 'oak'
</code></pre>"#,
            r#"<p>이 트레이스백은 세 가지를 말합니다. 예외 타입은 <code class="tp">KeyError</code>, 빠진 키는 <code class="tp">'oak'</code>, 실패한 식은 7번 줄에서 호출된 <code class="tp">soil[name]</code>입니다. 좋은 오류 메시지는 디버깅 세션 하나의 값어치가 있습니다. 직접 예외를 일으킬 때 문제가 된 값을 꼭 넣으세요.</p>"#,
            r#"<h3>try, except, else, finally</h3>"#,
            r#"<p>네 절에는 정확한 역할이 있습니다. <code class="kw">try</code>는 보호할 블록을 표시합니다. <code class="kw">except</code>는 맞는 예외를 처리합니다. <code class="kw">else</code>는 try 블록이 예외 없이 끝났을 때만 실행됩니다. 보호할 필요가 없는 후속 작업의 자리죠. <code class="kw">finally</code>는 성공하든 실패하든, 일찍 반환하든 항상 실행됩니다.</p>"#,
            r#"<pre><code>def parse(text):
    try:
        value = int(text)
    except ValueError:
        print("not a number")
        return None
    else:
        print("parsed fine")     # 성공했을 때만
        return value
    finally:
        print("done")            # 항상

print(parse("42"))
print(parse("abc"))
</code></pre>"#,
            r#"<p>후속 코드를 <code class="kw">try</code> 끝이 아니라 <code class="kw">else</code>에 두는 것이 중요합니다. 그곳에서 난 예외는 그렇지 않으면 같은 처리기가 잡아서, 진짜 버그를 오해를 부르는 메시지 뒤에 숨깁니다.</p>"#,
            r#"<h3>구체적으로 잡거나, 아예 잡지 마라</h3>"#,
            r#"<p>맨 <code class="kw">except:</code>는 <code class="tp">KeyboardInterrupt</code>와 <code class="tp">SystemExit</code>까지 모두 잡아서, 충돌을 조용한 오답으로 바꿉니다. 예상하는 예외를 이름으로 쓰세요. 순서도 중요합니다. 처리기는 위에서 아래로 검사되므로 서브클래스가 부모보다 먼저 와야 합니다. 아니면 부모가 먼저 삼킵니다.</p>"#,
            r#"<pre><code>try:
    data = int("abc")
except ValueError as err:       # 객체 바인딩
    print("bad value:", err)
except (TypeError, KeyError):   # 여러 타입, 하나의 처리기
    print("bad shape")
except Exception as err:        # 최후의 수단, 그래도 이름 있음
    print("unexpected:", type(err).__name__)
</code></pre>"#,
            r#"<p><code class="tp">except Exception</code>은 로그를 남기고 계속해야 하는 장수 서비스의 최상위에서는 받아들일 만합니다. 맨 <code class="tp">except:</code>는 거의 절대 아닙니다. 그리고 로그 없이 예외를 삼키는 것은 충돌보다 나쁩니다. 프로그램이 손상된 상태로 계속 돌면서 이유에 대한 증거가 남지 않으니까요.</p>"#,
            r#"<h3>raise: 문제를 알리기</h3>"#,
            r#"<p>예외 인스턴스와 함께 <code class="kw">raise</code>하면 정상 흐름이 멈추고 스택이 풀리기 시작합니다. <code class="kw">except</code> 블록 안에서 맨 <code class="kw">raise</code>는 현재 예외를 원래 트레이스백과 함께 다시 일으킵니다. 로그만 남기고 넘겨야 할 때 원하는 동작이죠. <code class="tp">raise NewError(...) from err</code>는 둘을 연결해 원인을 트레이스백에 보존합니다.</p>"#,
            r#"<pre><code>def withdraw(balance, amount):
    if amount &lt;= 0:
        raise ValueError(f"amount must be positive, got {amount}")
    if amount &gt; balance:
        raise ValueError(f"insufficient funds: {balance} &lt; {amount}")
    return balance - amount

try:
    withdraw(10, 50)
except ValueError as err:
    print("refused:", err)
</code></pre>"#,
            r#"<p>메시지는 인터페이스의 일부입니다. 'Insufficient funds: 10 &lt; 50'은 무슨 일이 있었고 숫자가 얼마였는지 알려 줍니다. 'error'는 아무것도 알려 주지 않고 10분을 잡아먹습니다. 문맥만 더하려고 예외를 잡을 때는 <code class="tp">raise ... from err</code>를 써서 원인을 잃지 마세요.</p>"#,
            r#"<h3>사용자 정의 예외</h3>"#,
            r#"<p>호출자가 <i>당신의</i> 실패를 다른 모든 실패와 구별해야 할 때 자기 예외를 정의하세요. <code class="kw">Exception</code>을 상속하고(<code class="kw">BaseException</code>은 절대 아닙니다), 명확한 이름을 주고, 도메인용 작은 계층을 만드세요. 기반 <code class="tp">GardenError</code>와 구체적 자식들입니다. 그러면 호출자는 '정원에서 온 무엇이든'을 위해 기반을, 한 가지 정확한 경우를 위해 자식을 잡을 수 있습니다.</p>"#,
            r#"<pre><code>class GardenError(Exception):
    """Base class for all garden failures."""

class PlotTaken(GardenError):
    def __init__(self, plot):
        super().__init__(f"plot {plot} is already taken")
        self.plot = plot

try:
    raise PlotTaken(7)
except GardenError as err:
    print(type(err).__name__, err, err.plot)
</code></pre>"#,
            r#"<p>구조화된 데이터를 예외에 담는 것(<code class="tp">self.plot</code>)이 문자열에 인코딩하는 것보다 나은 경우가 많습니다. 처리기가 메시지를 파싱하지 않고 반응할 수 있으니까요. 메시지는 사람이 읽게, 데이터는 따로 두세요. 둘 다 읽는 사람이 있습니다.</p>"#,
            r#"<h3>assert는 불변식용이지 검증용이 아니다</h3>"#,
            r#"<p><code class="kw">assert</code>는 디버깅 도구입니다. 코드가 올바르다면 참이어야 할 것을 선언하고, Python이 <code class="tp">-O</code>로 실행되면 <b>완전히 제거</b>됩니다. 사용자 입력 검증이나 보안 규칙 강제에 절대 쓰지 마세요. 검사가 사라질 수 있습니다. 런타임에 항상 성립해야 하는 것은 진짜 예외를 일으키세요.</p>"#,
            r#"<pre><code>def mean(values):
    assert values, "mean() of an empty sequence"
    return sum(values) / len(values)

print(mean([1, 2, 3]))       # 2.0
</code></pre>"#,
            r#"<h3>with: 잊을 수 없는 정리</h3>"#,
            r#"<p>컨텍스트 관리자는 본문이 예외를 내도 정리가 실행되도록 보장합니다. 파일, 잠금, 데이터베이스 트랜잭션, 임시 디렉터리가 모두 같은 프로토콜을 씁니다. 들어갈 때 <code class="tp">__enter__</code>, 나올 때 <code class="tp">__exit__</code>이고, 예외로 나가는 경우도 포함됩니다. 그래서 <code class="kw">with open(...)</code>은 스타일 선호가 아니라 정확성 요구 사항입니다.</p>"#,
            r#"<pre><code>with open("notes.txt", "w", encoding="utf-8") as file:
    file.write("Ferris was here\n")

class Gate:
    def __enter__(self):
        print("open")
        return self
    def __exit__(self, exc_type, exc, tb):
        print("close")
        return False        # False = 예외를 삼키지 않음

with Gate():
    print("inside")
</code></pre>"#,
            r#"<p>작은 일회용 관리자에는 <code class="tp">contextlib.contextmanager</code>가 제너레이터를 컨텍스트 관리자로 바꿉니다. <code class="kw">yield</code> 앞은 설정, 뒤는 정리이고, yield를 감싼 <code class="tp">try/finally</code>가 보장을 지킵니다. 클래스보다 짧고 똑같이 정확합니다.</p>"#,
            r#"<h3>파일, 경로, JSON</h3>"#,
            r#"<p><code class="tp">open()</code>은 모드 — <code class="tp">"r"</code>, <code class="tp">"w"</code>, <code class="tp">"a"</code>, 이진이면 <code class="tp">"b"</code> 추가 — 와 텍스트용 인코딩을 받습니다. <code class="tp">encoding="utf-8"</code>을 항상 명시하세요. 플랫폼 기본값이 어디서나 UTF-8은 아니고, '내 컴퓨터에서는 되는데'가 바로 이걸로 막는 버그입니다. <code class="kw">pathlib.Path</code>는 문자열 곡예 대신 메서드를 가진 객체로 경로를 다룹니다.</p>"#,
            r#"<pre><code>from pathlib import Path
import json

path = Path("data") / "bag.json"
path.parent.mkdir(parents=True, exist_ok=True)

with path.open("w", encoding="utf-8") as fh:
    json.dump({"coins": 10}, fh)

with path.open(encoding="utf-8") as fh:
    bag = json.load(fh)

text = json.dumps(bag)          # dict -&gt; str
same = json.loads(text)         # str -&gt; dict
</code></pre>"#,
            r#"<p><code class="tp">s</code> 접미사가 전부입니다. <code class="tp">load</code>/<code class="tp">dump</code>는 파일 객체와, <code class="tp">loads</code>/<code class="tp">dumps</code>는 문자열과 일합니다. JSON 파싱은 잘못된 입력에서 <code class="tp">json.JSONDecodeError</code>를 내고, 이는 <code class="tp">ValueError</code>의 서브클래스입니다. 정확히 잡고, 외부 파일은 신뢰할 수 없는 입력으로 취급하세요.</p>"#,
            r#"<h3>EAFP: 용서를 구하는 편이 쉽다</h3>"#,
            r#"<p>Python 문화는 '허락보다 용서가 쉽다'를 선호합니다. 모든 전제를 먼저 검사하는 대신 연산을 시도하고 예외를 처리합니다. <code class="tp">try: value = bag["coins"] except KeyError:</code>는 관용적이고 경쟁 조건이 없습니다. 반면 <code class="tp">if "coins" in bag:</code> 뒤에 조회를 하면 일을 두 번 하고, 그 사이 상태가 바뀌면 여전히 실패할 수 있습니다.</p>"#,
            r#"<pre><code># EAFP
try:
    coins = bag["coins"]
except KeyError:
    coins = 0

# LBYL — 줄이 더 많고, 조회가 두 번, 동시성 코드에서는 여전히 경쟁
if "coins" in bag:
    coins = bag["coins"]
else:
    coins = 0
</code></pre>"#,
            r#"<p>검사가 싸고 실패가 비싸거나 시끄러울 때는 먼저 보기를 쓰세요. 예를 들어 폼 검증입니다. 행복한 경로가 흔한 경로일 때는 EAFP를 쓰세요. 어느 쪽이든 이 장 처음의 규칙은 유효합니다. 모든 실패는 의미 있게 처리되거나, 사람이 행동할 수 있는 메시지와 함께 표면으로 나와야 합니다.</p>"#,
        ],
    },
];
