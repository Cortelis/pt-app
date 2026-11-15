//! Chapter 1 — First Steps in the Terminal (console, bindings, types).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "basics",
        lang: "en",
        title: "First Steps in the Terminal: Bindings, Primitives and Types",
        paragraphs: &[
            r#"<p>Node.js is not a language. It is a runtime: the V8 engine from Chrome, wrapped in a library that talks to the operating system — files, sockets, timers, processes. The language is JavaScript, and the first surprise is how little ceremony is required to run it. No build step, no main function, no class wrapper. A file with one line is a complete program.</p>"#,
            r#"<h3>A runtime, not a language</h3>"#,
            r#"<p>When you run <code class="tp">node app.js</code>, V8 compiles the file to bytecode and executes it on a single thread. Everything asynchronous — disk, network, timers — is delegated to libuv, which uses the operating system's own event mechanisms and calls you back when something is ready. That single thread is the source of both Node's efficiency and its most famous failure mode: one long synchronous loop blocks everyone.</p>"#,
            r#"<pre><code>// hello.js
console.log("Hello, Ferris!");
console.log(process.version);
</code></pre>"#,
            r#"<p>Two globals are already there: <code class="tp">console</code> for output and <code class="tp">process</code> for everything about the running program. You can also type JavaScript directly into the REPL by running <code class="tp">node</code> with no arguments, and <code class="tp">node --watch app.js</code> restarts the process when the file changes — a small convenience that removes most of the need for nodemon.</p>"#,
            r#"<h3>let, const and the quiet death of var</h3>"#,
            r#"<p><code class="kw">var</code> is function-scoped and hoisted in a way that lets you read a variable before its declaration (you get <code class="kw">undefined</code>, not an error). <code class="kw">let</code> and <code class="kw">const</code> are block-scoped and live in a <i>temporal dead zone</i>: touching them before the declaration is a hard <code class="tp">ReferenceError</code>. That error is a gift — it turns a silent bug into a loud one.</p>"#,
            r#"<pre><code>const name = "Ferris";     // cannot be rebound
let energy = 100;         // can be reassigned
energy += 50;

{
  let inner = 1;          // invisible outside this block
}
// console.log(inner);    // ReferenceError
</code></pre>"#,
            r#"<p><code class="kw">const</code> prevents <i>rebinding</i>, not mutation. A constant array can still be pushed into; a constant object can still gain properties. If you want real immutability you must freeze the object, and even then only shallowly. The practical rule is simple: start with <code class="kw">const</code>, switch to <code class="kw">let</code> only when reassignment is genuinely part of the algorithm.</p>"#,
            r#"<h3>Seven primitives and one operator</h3>"#,
            r#"<p>JavaScript has seven primitive types: <code class="kw">string</code>, <code class="kw">number</code>, <code class="kw">boolean</code>, <code class="kw">null</code>, <code class="kw">undefined</code>, <code class="kw">symbol</code> and <code class="kw">bigint</code>. Everything else — arrays, functions, dates, regular expressions — is an object. <code class="kw">typeof</code> reports the type of a value, with two historic exceptions you simply have to memorise.</p>"#,
            r#"<pre><code>console.log(typeof 42);        // "number"
console.log(typeof "crab");    // "string"
console.log(typeof true);      // "boolean"
console.log(typeof undefined); // "undefined"
console.log(typeof null);      // "object"  — a 1995 bug, frozen forever
console.log(typeof []);        // "object"  — arrays are objects
</code></pre>"#,
            r#"<p>The <code class="tp">null</code> case is not a design choice anyone defends; it is a bug from the first implementation that could not be fixed without breaking the web. The array case is more interesting: <code class="tp">Array.isArray()</code> exists precisely because <code class="kw">typeof</code> cannot tell an array from an object.</p>"#,
            r#"<h3>Numbers are doubles, and that is that</h3>"#,
            r#"<p>There is no integer type in everyday JavaScript. Every number is an IEEE-754 double, which means integers are exact only up to 2<sup>53</sup> and decimals are approximate in the usual binary way. <code class="tp">0.1 + 0.2</code> is not <code class="tp">0.3</code>, and no amount of wishing changes it. For money, store integer cents or use a decimal library.</p>"#,
            r#"<pre><code>console.log(0.1 + 0.2);            // 0.30000000000000004
console.log(Number.isInteger(5));  // true
console.log(Number("7"));          // 7
console.log(parseInt("42px", 10)); // 42 — stops at the first non-digit
console.log(Number("42px"));       // NaN — the whole string must parse
</code></pre>"#,
            r#"<p>The difference between <code class="tp">parseInt</code> and <code class="tp">Number</code> is the difference between «read as much as you can» and «all or nothing». <code class="tp">NaN</code> is a number by type and poisoned by value: it is not equal to itself, so the only reliable test is <code class="tp">Number.isNaN(x)</code>.</p>"#,
            r#"<h3>Strings and template literals</h3>"#,
            r#"<p>Strings are immutable sequences of UTF-16 code units. Immutable means every operation returns a new string; code units mean that an emoji may count as two when you ask for <code class="tp">length</code>. Template literals — backticks — allow interpolation and multi-line text without concatenation.</p>"#,
            r#"<pre><code>const name = "Ferris";
const greeting = `Hello, ${name}!
Welcome to the oasis.`;

console.log(greeting.length);
console.log("🦀".length);        // 2 — two UTF-16 units
console.log([..."🦀"].length);   // 1 — one code point
</code></pre>"#,
            r#"<p>That last pair is worth remembering the next time a character counter disagrees with a human. Iterating a string with the spread operator walks code points; indexing and <code class="tp">length</code> walk code units.</p>"#,
            r#"<h3>null, undefined and the shape of emptiness</h3>"#,
            r#"<p><code class="kw">undefined</code> is what you get when nobody assigned anything: a missing parameter, a missing property, an uninitialised binding. <code class="kw">null</code> is what you get when somebody deliberately assigned «nothing». Both are falsy, and both will crash you if you read a property from them — which is exactly why optional chaining exists.</p>"#,
            r#"<pre><code>let a;                    // undefined
const b = null;           // null, on purpose

console.log(a === undefined); // true
console.log(b === null);      // true
console.log(Boolean(a), Boolean(b)); // false false
console.log(b?.name);         // undefined, no crash
</code></pre>"#,
            r#"<p>Truthiness is the other half of the story: <code class="tp">0</code>, <code class="tp">""</code>, <code class="tp">NaN</code>, <code class="kw">null</code> and <code class="kw">undefined</code> are falsy; empty arrays and empty objects are <i>truthy</i>, which surprises everyone once. When a check really means «is this an empty collection», say so explicitly instead of relying on coercion.</p>"#,
            r#"<h3>What the first day actually teaches</h3>"#,
            r#"<p>Bindings are cheap and should be as narrow as possible. Types are dynamic but not lawless: <code class="kw">typeof</code> answers most questions, and explicit conversions prevent most accidents. And the runtime is a single thread that must never be blocked — a rule that will dominate the async chapter. Ferris would add one habit: run every snippet, then break it on purpose. The error messages are the real documentation.</p>"#,
        ],
    },
    Article {
        chapter_id: "basics",
        lang: "ru",
        title: "Первые шаги в терминале: привязки, примитивы и типы",
        paragraphs: &[
            r#"<p>Node.js — не язык. Это рантайм: движок V8 из Chrome, обёрнутый библиотекой, которая говорит с операционной системой — файлами, сокетами, таймерами, процессами. Язык — JavaScript, и первое удивление в том, сколько мало церемоний нужно, чтобы его запустить. Нет шага сборки, нет функции main, нет обёртки-класса. Файл из одной строки — уже целая программа.</p>"#,
            r#"<h3>Рантайм, а не язык</h3>"#,
            r#"<p>Когда ты запускаешь <code class="tp">node app.js</code>, V8 компилирует файл в байткод и выполняет его в одном потоке. Всё асинхронное — диск, сеть, таймеры — делегируется libuv, который использует механизмы событий самой ОС и вызывает тебя, когда что-то готово. Этот единственный поток — источник и эффективности Node, и его самой известной беды: один долгий синхронный цикл блокирует всех.</p>"#,
            r#"<pre><code>// hello.js
console.log("Hello, Ferris!");
console.log(process.version);
</code></pre>"#,
            r#"<p>Два глобала уже на месте: <code class="tp">console</code> для вывода и <code class="tp">process</code> для всего о работающей программе. Можно набирать JavaScript прямо в REPL, запустив <code class="tp">node</code> без аргументов, а <code class="tp">node --watch app.js</code> перезапускает процесс при изменении файла — мелочь, которая убирает почти всю нужду в nodemon.</p>"#,
            r#"<h3>let, const и тихая смерть var</h3>"#,
            r#"<p><code class="kw">var</code> имеет функциональную область и поднимается так, что переменную можно прочитать до объявления (получишь <code class="kw">undefined</code>, а не ошибку). <code class="kw">let</code> и <code class="kw">const</code> имеют блочную область и живут в <i>временной мёртвой зоне</i>: обращение до объявления — жёсткий <code class="tp">ReferenceError</code>. Эта ошибка — подарок: она превращает тихий баг в громкий.</p>"#,
            r#"<pre><code>const name = "Ferris";     // нельзя переприсвоить
let energy = 100;         // можно переназначить
energy += 50;

{
  let inner = 1;          // не видно за пределами блока
}
// console.log(inner);    // ReferenceError
</code></pre>"#,
            r#"<p><code class="kw">const</code> запрещает <i>перепривязку</i>, а не мутацию. В константный массив по-прежнему можно push, константный объект по-прежнему может обзавестись свойством. Если нужна настоящая неизменяемость, объект надо заморозить — и даже тогда лишь поверхностно. Практическое правило простое: начинай с <code class="kw">const</code>, переходи на <code class="kw">let</code> только когда переназначение действительно часть алгоритма.</p>"#,
            r#"<h3>Семь примитивов и один оператор</h3>"#,
            r#"<p>В JavaScript семь примитивных типов: <code class="kw">string</code>, <code class="kw">number</code>, <code class="kw">boolean</code>, <code class="kw">null</code>, <code class="kw">undefined</code>, <code class="kw">symbol</code> и <code class="kw">bigint</code>. Всё остальное — массивы, функции, даты, регулярки — объекты. <code class="kw">typeof</code> сообщает тип значения, с двумя историческими исключениями, которые придётся просто запомнить.</p>"#,
            r#"<pre><code>console.log(typeof 42);        // "number"
console.log(typeof "crab");    // "string"
console.log(typeof true);      // "boolean"
console.log(typeof undefined); // "undefined"
console.log(typeof null);      // "object"  — баг 1995 года, замороженный навсегда
console.log(typeof []);        // "object"  — массивы это объекты
</code></pre>"#,
            r#"<p>Случай с <code class="tp">null</code> никто не защищает как проектное решение: это баг первой реализации, который нельзя исправить, не сломав веб. Случай с массивом интереснее: <code class="tp">Array.isArray()</code> существует именно потому, что <code class="kw">typeof</code> не отличает массив от объекта.</p>"#,
            r#"<h3>Числа — это double, и точка</h3>"#,
            r#"<p>В повседневном JavaScript нет целочисленного типа. Каждое число — double по IEEE-754, значит целые точны лишь до 2<sup>53</sup>, а десятичные приблизительны обычным двоичным образом. <code class="tp">0.1 + 0.2</code> — не <code class="tp">0.3</code>, и никакие пожелания этого не изменят. Для денег храни целые копейки или бери десятичную библиотеку.</p>"#,
            r#"<pre><code>console.log(0.1 + 0.2);            // 0.30000000000000004
console.log(Number.isInteger(5));  // true
console.log(Number("7"));          // 7
console.log(parseInt("42px", 10)); // 42 — останавливается на первом не-цифре
console.log(Number("42px"));       // NaN — вся строка должна разобраться
</code></pre>"#,
            r#"<p>Разница между <code class="tp">parseInt</code> и <code class="tp">Number</code> — это разница между «прочитай сколько сможешь» и «всё или ничего». <code class="tp">NaN</code> по типу число, а по значению — яд: он не равен сам себе, поэтому единственная надёжная проверка — <code class="tp">Number.isNaN(x)</code>.</p>"#,
            r#"<h3>Строки и шаблонные литералы</h3>"#,
            r#"<p>Строки — неизменяемые последовательности UTF-16 code units. Неизменяемые значит, что любая операция возвращает новую строку; code units значит, что эмодзи может посчитаться за два, когда ты спросишь <code class="tp">length</code>. Шаблонные литералы — обратные кавычки — позволяют подстановку и многострочный текст без конкатенации.</p>"#,
            r#"<pre><code>const name = "Ferris";
const greeting = `Hello, ${name}!
Welcome to the oasis.`;

console.log(greeting.length);
console.log("🦀".length);        // 2 — две единицы UTF-16
console.log([..."🦀"].length);   // 1 — одна кодовая точка
</code></pre>"#,
            r#"<p>Эту пару стоит вспомнить, когда счётчик символов не согласится с человеком. Итерация строки через spread идёт по кодовым точкам; индексация и <code class="tp">length</code> — по единицам кода.</p>"#,
            r#"<h3>null, undefined и форма пустоты</h3>"#,
            r#"<p><code class="kw">undefined</code> — это когда никто ничего не присваивал: отсутствующий параметр, отсутствующее свойство, неинициализированная привязка. <code class="kw">null</code> — когда кто-то намеренно присвоил «ничего». Оба ложны, и оба уронят тебя, если прочитать у них свойство — именно поэтому существует optional chaining.</p>"#,
            r#"<pre><code>let a;                    // undefined
const b = null;           // null, намеренно

console.log(a === undefined); // true
console.log(b === null);      // true
console.log(Boolean(a), Boolean(b)); // false false
console.log(b?.name);         // undefined, без падения
</code></pre>"#,
            r#"<p>Истинность — вторая половина истории: <code class="tp">0</code>, <code class="tp">""</code>, <code class="tp">NaN</code>, <code class="kw">null</code> и <code class="kw">undefined</code> ложны; пустые массивы и пустые объекты <i>истинны</i>, что однажды удивляет каждого. Когда проверка действительно означает «эта коллекция пуста», скажи это явно, а не полагайся на приведение.</p>"#,
            r#"<h3>Чему учит первый день</h3>"#,
            r#"<p>Привязки дешевы и должны быть как можно уже. Типы динамические, но не беззаконные: <code class="kw">typeof</code> отвечает на большинство вопросов, а явные преобразования предотвращают большинство аварий. И рантайм — один поток, который нельзя блокировать; это правило будет главным в главе об асинхронности. Феррис добавил бы привычку: запускай каждый сниппет, а потом ломай его нарочно. Сообщения об ошибках — настоящая документация.</p>"#,
        ],
    },
    Article {
        chapter_id: "basics",
        lang: "ko",
        title: "터미널의 첫걸음: 바인딩, 원시 타입, 타입",
        paragraphs: &[
            r#"<p>Node.js는 언어가 아닙니다. 런타임이에요. Chrome의 V8 엔진을 운영체제 — 파일, 소켓, 타이머, 프로세스 — 와 대화하는 라이브러리로 감싼 것입니다. 언어는 JavaScript이고, 첫 번째 놀라움은 실행에 필요한 의식이 얼마나 적은가입니다. 빌드 단계도, main 함수도, 클래스 래퍼도 없어요. 한 줄짜리 파일이 완전한 프로그램입니다.</p>"#,
            r#"<h3>언어가 아니라 런타임</h3>"#,
            r#"<p><code class="tp">node app.js</code>를 실행하면 V8이 파일을 바이트코드로 컴파일해 단일 스레드에서 실행합니다. 비동기적인 모든 것 — 디스크, 네트워크, 타이머 — 은 libuv에 위임되고, libuv는 운영체제의 이벤트 메커니즘을 써서 준비가 되면 당신을 호출합니다. 이 단일 스레드가 Node의 효율성과 가장 유명한 약점의 근원이에요. 하나의 긴 동기 루프가 모두를 막습니다.</p>"#,
            r#"<pre><code>// hello.js
console.log("Hello, Ferris!");
console.log(process.version);
</code></pre>"#,
            r#"<p>두 개의 전역이 이미 있습니다. 출력을 위한 <code class="tp">console</code>, 실행 중인 프로그램에 대한 모든 것을 담은 <code class="tp">process</code>입니다. 인자 없이 <code class="tp">node</code>를 실행하면 REPL에서 바로 JavaScript를 입력할 수 있고, <code class="tp">node --watch app.js</code>는 파일이 바뀌면 프로세스를 재시작합니다. nodemon이 거의 필요 없어지는 작은 편의죠.</p>"#,
            r#"<h3>let, const, 그리고 var의 조용한 죽음</h3>"#,
            r#"<p><code class="kw">var</code>는 함수 범위이고, 선언 전에 읽어도 <code class="kw">undefined</code>가 나오는 방식으로 호이스팅됩니다(오류가 아니라요). <code class="kw">let</code>과 <code class="kw">const</code>는 블록 범위이고 <i>일시적 사각지대</i>에 있습니다. 선언 전에 건드리면 확실한 <code class="tp">ReferenceError</code>가 나죠. 이 오류는 선물입니다. 조용한 버그를 시끄러운 버그로 바꿔 주니까요.</p>"#,
            r#"<pre><code>const name = "Ferris";     // 다시 묶을 수 없음
let energy = 100;         // 재대입 가능
energy += 50;

{
  let inner = 1;          // 이 블록 밖에서는 보이지 않음
}
// console.log(inner);    // ReferenceError
</code></pre>"#,
            r#"<p><code class="kw">const</code>는 <i>재바인딩</i>을 막지 변경을 막지는 않습니다. 상수 배열에도 push할 수 있고, 상수 객체에도 속성을 추가할 수 있어요. 진짜 불변성이 필요하면 객체를 freeze해야 하고, 그마저도 얕습니다. 실용 규칙은 간단해요. <code class="kw">const</code>로 시작하고, 재대입이 정말 알고리즘의 일부일 때만 <code class="kw">let</code>으로 바꾸세요.</p>"#,
            r#"<h3>일곱 개의 원시 타입과 하나의 연산자</h3>"#,
            r#"<p>JavaScript에는 일곱 가지 원시 타입이 있습니다. <code class="kw">string</code>, <code class="kw">number</code>, <code class="kw">boolean</code>, <code class="kw">null</code>, <code class="kw">undefined</code>, <code class="kw">symbol</code>, <code class="kw">bigint</code>입니다. 나머지 — 배열, 함수, 날짜, 정규식 — 는 모두 객체예요. <code class="kw">typeof</code>는 값의 타입을 알려 주고, 외워야 하는 두 가지 역사적 예외가 있습니다.</p>"#,
            r#"<pre><code>console.log(typeof 42);        // "number"
console.log(typeof "crab");    // "string"
console.log(typeof true);      // "boolean"
console.log(typeof undefined); // "undefined"
console.log(typeof null);      // "object"  — 1995년 버그, 영원히 고정
console.log(typeof []);        // "object"  — 배열도 객체
</code></pre>"#,
            r#"<p><code class="tp">null</code>의 경우는 누구도 설계 의도라고 옹호하지 않습니다. 첫 구현의 버그이고, 웹을 깨지 않고는 고칠 수 없죠. 배열의 경우는 더 흥미롭습니다. <code class="tp">Array.isArray()</code>가 존재하는 이유가 바로 <code class="kw">typeof</code>가 배열과 객체를 구별하지 못하기 때문입니다.</p>"#,
            r#"<h3>숫자는 double, 그게 전부</h3>"#,
            r#"<p>일상적인 JavaScript에는 정수 타입이 없습니다. 모든 숫자는 IEEE-754 double이라 정수는 2<sup>53</sup>까지만 정확하고, 소수는 늘 그렇듯 이진 근사입니다. <code class="tp">0.1 + 0.2</code>는 <code class="tp">0.3</code>이 아니고, 바람으로 바뀌지 않아요. 돈이라면 정수 센트로 저장하거나 십진 라이브러리를 쓰세요.</p>"#,
            r#"<pre><code>console.log(0.1 + 0.2);            // 0.30000000000000004
console.log(Number.isInteger(5));  // true
console.log(Number("7"));          // 7
console.log(parseInt("42px", 10)); // 42 — 첫 비숫자에서 멈춤
console.log(Number("42px"));       // NaN — 문자열 전체가 파싱되어야 함
</code></pre>"#,
            r#"<p><code class="tp">parseInt</code>와 <code class="tp">Number</code>의 차이는 '읽을 수 있는 만큼 읽기'와 '전부 아니면 전무'의 차이입니다. <code class="tp">NaN</code>은 타입으로는 숫자이고 값으로는 독이에요. 자기 자신과 같지 않으므로 유일하게 믿을 수 있는 검사는 <code class="tp">Number.isNaN(x)</code>입니다.</p>"#,
            r#"<h3>문자열과 템플릿 리터럴</h3>"#,
            r#"<p>문자열은 UTF-16 코드 단위의 불변 시퀀스입니다. 불변이라는 것은 모든 연산이 새 문자열을 돌려준다는 뜻이고, 코드 단위라는 것은 <code class="tp">length</code>를 물으면 이모지가 두 개로 셀 수 있다는 뜻이에요. 템플릿 리터럴 — 백틱 — 은 연결 없이 보간과 여러 줄 텍스트를 허용합니다.</p>"#,
            r#"<pre><code>const name = "Ferris";
const greeting = `Hello, ${name}!
Welcome to the oasis.`;

console.log(greeting.length);
console.log("🦀".length);        // 2 — UTF-16 단위 두 개
console.log([..."🦀"].length);   // 1 — 코드 포인트 하나
</code></pre>"#,
            r#"<p>문자 수 세는 도구가 사람과 의견이 다를 때 이 쌍을 기억하세요. 스프레드로 문자열을 순회하면 코드 포인트를 걷고, 인덱싱과 <code class="tp">length</code>는 코드 단위를 걷습니다.</p>"#,
            r#"<h3>null, undefined, 그리고 비어 있음의 형태</h3>"#,
            r#"<p><code class="kw">undefined</code>는 아무도 아무것도 대입하지 않았을 때 나옵니다. 빠진 매개변수, 빠진 속성, 초기화되지 않은 바인딩이죠. <code class="kw">null</code>은 누군가 의도적으로 '아무것도 아님'을 대입했을 때입니다. 둘 다 거짓이고, 둘 다 속성을 읽으면 터집니다. 옵셔널 체이닝이 존재하는 이유예요.</p>"#,
            r#"<pre><code>let a;                    // undefined
const b = null;           // null, 의도적으로

console.log(a === undefined); // true
console.log(b === null);      // true
console.log(Boolean(a), Boolean(b)); // false false
console.log(b?.name);         // undefined, 터지지 않음
</code></pre>"#,
            r#"<p>참/거짓은 이야기의 나머지 절반입니다. <code class="tp">0</code>, <code class="tp">""</code>, <code class="tp">NaN</code>, <code class="kw">null</code>, <code class="kw">undefined</code>는 거짓이고, 빈 배열과 빈 객체는 <i>참</i>입니다. 누구나 한 번은 놀라는 부분이죠. 검사가 정말 '이 컬렉션이 비었나'를 뜻한다면 강제 변환에 기대지 말고 명시적으로 쓰세요.</p>"#,
            r#"<h3>첫날이 실제로 가르치는 것</h3>"#,
            r#"<p>바인딩은 싸고, 가능한 한 좁아야 합니다. 타입은 동적이지만 무법은 아니에요. <code class="kw">typeof</code>가 대부분의 질문에 답하고, 명시적 변환이 대부분의 사고를 막습니다. 그리고 런타임은 반드시 막지 말아야 하는 단일 스레드입니다. 비동기 장을 지배할 규칙이죠. 페리스라면 습관을 하나 보탤 겁니다. 모든 스니펫을 실행하고, 일부러 망가뜨려 보라고요. 오류 메시지가 진짜 문서입니다.</p>"#,
        ],
    },
];
