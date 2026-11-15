//! Chapter 4 — The Callback Forge (functions, closures, this).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "functions",
        lang: "en",
        title: "The Callback Forge: Functions, Closures and this",
        paragraphs: &[
            r#"<p>In JavaScript a function is not a special construct bolted onto the language — it is a value, like a number or a string. You can store it in a variable, put it in an array, pass it to another function and return it. Almost every idiom in modern JavaScript, from callbacks to hooks, exists because of that one decision.</p>"#,
            r#"<h3>Functions are values</h3>"#,
            r#"<p>A function declaration creates a binding. A function expression creates a value. The difference is hoisting: declarations are lifted to the top of their scope and can be called before the line that defines them; expressions cannot.</p>"#,
            r#"<pre><code>console.log(greet("Ferris"));   // works — declaration is hoisted

function greet(name) {
  return "Hello, " + name;
}

const later = function (name) { return "Hi, " + name; };
const arrow = (name) =&gt; `Hey, ${name}`;

console.log([greet, later, arrow].map((fn) =&gt; fn("Ferris")));
</code></pre>"#,
            r#"<h3>Declarations, expressions and arrows</h3>"#,
            r#"<p>Arrow functions are shorter, but the real difference is <code class="kw">this</code>. A normal function gets its own <code class="kw">this</code> at call time; an arrow function has no <code class="kw">this</code> at all and uses the one from the surrounding scope. That is why arrows are perfect for callbacks and wrong for object methods.</p>"#,
            r#"<pre><code>const crab = {
  name: "Ferris",
  wave() {
    return `${this.name} waves`;        // this = crab
  },
  waveArrow: () =&gt; `${this?.name} waves`, // this = module scope
};

console.log(crab.wave());       // "Ferris waves"
console.log(crab.waveArrow());  // "undefined waves"
</code></pre>"#,
            r#"<p>Arrow functions also cannot be constructors, have no <code class="tp">arguments</code> object, and cannot be generators. Those are not limitations to work around; they are the reason arrows are predictable.</p>"#,
            r#"<h3>Parameters: defaults and rest</h3>"#,
            r#"<p>Default values are evaluated at call time, left to right, and only when the argument is <code class="kw">undefined</code>. That makes them safe for objects and arrays, unlike the old habit of checking inside the body.</p>"#,
            r#"<pre><code>function greet(name, greeting = "Hello", punctuation = "!") {
  return `${greeting}, ${name}${punctuation}`;
}

function total(...numbers) {
  return numbers.reduce((a, b) =&gt; a + b, 0);
}

console.log(greet("Ferris"));      // "Hello, Ferris!"
console.log(total(1, 2, 3));       // 6
</code></pre>"#,
            r#"<p>Rest parameters produce a real array, unlike the array-like <code class="tp">arguments</code> object. They also must come last, and they replace the old <code class="tp">Array.prototype.slice.call(arguments)</code> dance entirely.</p>"#,
            r#"<h3>Closures</h3>"#,
            r#"<p>A closure is a function that remembers the scope where it was created, even after that scope has returned. This is how counters, factories and private state work without classes.</p>"#,
            r#"<pre><code>function makeCounter() {
  let count = 0;
  return () =&gt; {
    count += 1;
    return count;
  };
}

const tick = makeCounter();
console.log(tick(), tick(), tick());   // 1 2 3
</code></pre>"#,
            r#"<p>The classic bug is capturing a loop variable with <code class="kw">var</code>: every closure sees the final value. <code class="kw">let</code> fixes it because each iteration gets a fresh binding — one of the clearest practical wins of block scoping.</p>"#,
            r#"<pre><code>for (var i = 0; i &lt; 3; i++) setTimeout(() =&gt; console.log(i)); // 3 3 3
for (let j = 0; j &lt; 3; j++) setTimeout(() =&gt; console.log(j)); // 0 1 2
</code></pre>"#,
            r#"<h3>Callbacks and higher-order functions</h3>"#,
            r#"<p>A higher-order function takes a function or returns one. <code class="tp">map</code>, <code class="tp">filter</code> and <code class="tp">setTimeout</code> are all higher-order. Writing your own is the moment the language stops feeling like a list of statements.</p>"#,
            r#"<pre><code>function repeat(times, action) {
  for (let i = 0; i &lt; times; i++) action(i);
}

repeat(3, (i) =&gt; console.log("step", i));

function once(fn) {
  let called = false;
  return (...args) =&gt; {
    if (called) return undefined;
    called = true;
    return fn(...args);
  };
}
</code></pre>"#,
            r#"<p>Callbacks are also the oldest asynchronous idiom in Node: <code class="tp">fs.readFile(path, cb)</code> calls you when the file is ready. The style works, but nesting several of them produces the famous pyramid. Promises exist to flatten it — the subject of the next chapter.</p>"#,
            r#"<h3>this, call, apply and bind</h3>"#,
            r#"<p><code class="kw">this</code> is decided by how a function is called, not where it is defined. Called as a method, it is the object; called standalone in strict mode, it is <code class="kw">undefined</code>; called with <code class="tp">new</code>, it is the fresh instance.</p>"#,
            r#"<pre><code>function who() { return this?.name ?? "nobody"; }

const crab = { name: "Ferris", who };
console.log(crab.who());        // "Ferris"
console.log(who());             // "nobody"

const bound = who.bind(crab);
console.log(bound());           // "Ferris"
console.log(who.call(crab));    // "Ferris"
</code></pre>"#,
            r#"<p><code class="tp">bind</code> returns a new function with <code class="kw">this</code> fixed; <code class="tp">call</code> and <code class="tp">apply</code> invoke immediately with an explicit context. Losing <code class="kw">this</code> when passing a method as a callback is the single most common bug in this area — the fix is an arrow, a bind, or a wrapper.</p>"#,
            r#"<h3>Pure functions and side effects</h3>"#,
            r#"<p>A pure function returns the same output for the same input and touches nothing outside itself. It is easier to test, easier to cache and easier to reason about. Not every function can be pure — writing to a file is a side effect by definition — but pushing side effects to the edges keeps the middle of a program honest.</p>"#,
            r#"<pre><code>// pure
const add = (a, b) =&gt; a + b;

// impure: depends on and changes the outside world
let total = 0;
function addToTotal(n) {
  total += n;
  return total;
}
</code></pre>"#,
            r#"<p>The forge metaphor is literal: a function is a tool you build once and use many times. Give it a clear name, a narrow job and no hidden dependencies, and the rest of the program becomes a list of tool calls you can read out loud.</p>"#,
        ],
    },
    Article {
        chapter_id: "functions",
        lang: "ru",
        title: "Кузница колбэков: функции, замыкания и this",
        paragraphs: &[
            r#"<p>В JavaScript функция — не особая конструкция, прикрученная к языку, а значение, как число или строка. Её можно положить в переменную, в массив, передать в другую функцию и вернуть. Почти вся идиоматика современного JavaScript — от колбэков до хуков — существует из-за этого одного решения.</p>"#,
            r#"<h3>Функции — это значения</h3>"#,
            r#"<p>Объявление функции создаёт привязку. Функциональное выражение создаёт значение. Разница в поднятии: объявления поднимаются в начало области и могут быть вызваны до строки, где определены; выражения — нет.</p>"#,
            r#"<pre><code>console.log(greet("Ferris"));   // работает — объявление поднято

function greet(name) {
  return "Hello, " + name;
}

const later = function (name) { return "Hi, " + name; };
const arrow = (name) =&gt; `Hey, ${name}`;

console.log([greet, later, arrow].map((fn) =&gt; fn("Ferris")));
</code></pre>"#,
            r#"<h3>Объявления, выражения и стрелки</h3>"#,
            r#"<p>Стрелочные функции короче, но настоящая разница — в <code class="kw">this</code>. Обычная функция получает свой <code class="kw">this</code> при вызове; у стрелочной <code class="kw">this</code> нет вовсе, она берёт его из окружающей области. Поэтому стрелки идеальны для колбэков и неправильны для методов объекта.</p>"#,
            r#"<pre><code>const crab = {
  name: "Ferris",
  wave() {
    return `${this.name} waves`;        // this = crab
  },
  waveArrow: () =&gt; `${this?.name} waves`, // this = область модуля
};

console.log(crab.wave());       // "Ferris waves"
console.log(crab.waveArrow());  // "undefined waves"
</code></pre>"#,
            r#"<p>Стрелки ещё и не могут быть конструкторами, у них нет объекта <code class="tp">arguments</code>, и они не бывают генераторами. Это не ограничения, которые надо обходить, а причина, по которой стрелки предсказуемы.</p>"#,
            r#"<h3>Параметры: значения по умолчанию и rest</h3>"#,
            r#"<p>Значения по умолчанию вычисляются во время вызова, слева направо и только когда аргумент равен <code class="kw">undefined</code>. Поэтому они безопасны для объектов и массивов, в отличие от старой привычки проверять внутри тела.</p>"#,
            r#"<pre><code>function greet(name, greeting = "Hello", punctuation = "!") {
  return `${greeting}, ${name}${punctuation}`;
}

function total(...numbers) {
  return numbers.reduce((a, b) =&gt; a + b, 0);
}

console.log(greet("Ferris"));      // "Hello, Ferris!"
console.log(total(1, 2, 3));       // 6
</code></pre>"#,
            r#"<p>Rest-параметры дают настоящий массив, в отличие от «похожего на массив» объекта <code class="tp">arguments</code>. Они ещё и обязаны идти последними, и полностью заменяют старый танец с <code class="tp">Array.prototype.slice.call(arguments)</code>.</p>"#,
            r#"<h3>Замыкания</h3>"#,
            r#"<p>Замыкание — функция, которая помнит область, где была создана, даже после того, как эта область завершилась. Так работают счётчики, фабрики и приватное состояние без классов.</p>"#,
            r#"<pre><code>function makeCounter() {
  let count = 0;
  return () =&gt; {
    count += 1;
    return count;
  };
}

const tick = makeCounter();
console.log(tick(), tick(), tick());   // 1 2 3
</code></pre>"#,
            r#"<p>Классический баг — захват переменной цикла через <code class="kw">var</code>: все замыкания видят последнее значение. <code class="kw">let</code> это исправляет, потому что каждая итерация получает свежую привязку — одна из самых наглядных практических побед блочной области.</p>"#,
            r#"<pre><code>for (var i = 0; i &lt; 3; i++) setTimeout(() =&gt; console.log(i)); // 3 3 3
for (let j = 0; j &lt; 3; j++) setTimeout(() =&gt; console.log(j)); // 0 1 2
</code></pre>"#,
            r#"<h3>Колбэки и функции высшего порядка</h3>"#,
            r#"<p>Функция высшего порядка принимает функцию или возвращает её. <code class="tp">map</code>, <code class="tp">filter</code> и <code class="tp">setTimeout</code> — все высшего порядка. Написать свою — момент, когда язык перестаёт быть списком инструкций.</p>"#,
            r#"<pre><code>function repeat(times, action) {
  for (let i = 0; i &lt; times; i++) action(i);
}

repeat(3, (i) =&gt; console.log("step", i));

function once(fn) {
  let called = false;
  return (...args) =&gt; {
    if (called) return undefined;
    called = true;
    return fn(...args);
  };
}
</code></pre>"#,
            r#"<p>Колбэки — ещё и древнейшая асинхронная идиома Node: <code class="tp">fs.readFile(path, cb)</code> вызывает тебя, когда файл готов. Стиль работает, но вложение нескольких даёт знаменитую пирамиду. Промисы существуют, чтобы её выпрямить, — об этом следующая глава.</p>"#,
            r#"<h3>this, call, apply и bind</h3>"#,
            r#"<p><code class="kw">this</code> определяется тем, как функцию вызвали, а не тем, где её определили. Вызванная как метод — это объект; вызванная отдельно в строгом режиме — <code class="kw">undefined</code>; вызванная с <code class="tp">new</code> — свежий экземпляр.</p>"#,
            r#"<pre><code>function who() { return this?.name ?? "nobody"; }

const crab = { name: "Ferris", who };
console.log(crab.who());        // "Ferris"
console.log(who());             // "nobody"

const bound = who.bind(crab);
console.log(bound());           // "Ferris"
console.log(who.call(crab));    // "Ferris"
</code></pre>"#,
            r#"<p><code class="tp">bind</code> возвращает новую функцию с зафиксированным <code class="kw">this</code>; <code class="tp">call</code> и <code class="tp">apply</code> вызывают немедленно с явным контекстом. Потеря <code class="kw">this</code> при передаче метода как колбэка — самый частый баг в этой области; лечится стрелкой, bind или обёрткой.</p>"#,
            r#"<h3>Чистые функции и побочные эффекты</h3>"#,
            r#"<p>Чистая функция возвращает тот же результат для того же входа и ничего вне себя не трогает. Её легче тестировать, кэшировать и понимать. Не каждая функция может быть чистой — запись в файл по определению побочный эффект, — но выталкивание эффектов к краям держит середину программы честной.</p>"#,
            r#"<pre><code>// чистая
const add = (a, b) =&gt; a + b;

// нечистая: зависит от внешнего мира и меняет его
let total = 0;
function addToTotal(n) {
  total += n;
  return total;
}
</code></pre>"#,
            r#"<p>Метафора кузницы буквальна: функция — инструмент, который делают один раз и используют много. Дай ему ясное имя, узкую работу и никаких скрытых зависимостей — и остальная программа станет списком вызовов, который можно прочитать вслух.</p>"#,
        ],
    },
    Article {
        chapter_id: "functions",
        lang: "ko",
        title: "콜백의 공방: 함수, 클로저, this",
        paragraphs: &[
            r#"<p>JavaScript에서 함수는 언어에 덧붙은 특별한 구성이 아니라 숫자나 문자열 같은 값입니다. 변수에 담고, 배열에 넣고, 다른 함수에 넘기고, 반환할 수 있어요. 콜백부터 훅까지 현대 JavaScript의 거의 모든 관용구가 이 한 가지 결정에서 나옵니다.</p>"#,
            r#"<h3>함수는 값이다</h3>"#,
            r#"<p>함수 선언은 바인딩을 만들고, 함수 표현식은 값을 만듭니다. 차이는 호이스팅이에요. 선언은 스코프 맨 위로 올라가 정의 줄보다 먼저 호출할 수 있지만, 표현식은 그럴 수 없습니다.</p>"#,
            r#"<pre><code>console.log(greet("Ferris"));   // 동작 — 선언이 호이스팅됨

function greet(name) {
  return "Hello, " + name;
}

const later = function (name) { return "Hi, " + name; };
const arrow = (name) =&gt; `Hey, ${name}`;

console.log([greet, later, arrow].map((fn) =&gt; fn("Ferris")));
</code></pre>"#,
            r#"<h3>선언, 표현식, 화살표</h3>"#,
            r#"<p>화살표 함수는 더 짧지만 진짜 차이는 <code class="kw">this</code>입니다. 일반 함수는 호출 시점에 자기 <code class="kw">this</code>를 받고, 화살표 함수는 <code class="kw">this</code>가 아예 없어 주변 스코프의 것을 씁니다. 그래서 화살표는 콜백에 완벽하고 객체 메서드에는 틀립니다.</p>"#,
            r#"<pre><code>const crab = {
  name: "Ferris",
  wave() {
    return `${this.name} waves`;        // this = crab
  },
  waveArrow: () =&gt; `${this?.name} waves`, // this = 모듈 스코프
};

console.log(crab.wave());       // "Ferris waves"
console.log(crab.waveArrow());  // "undefined waves"
</code></pre>"#,
            r#"<p>화살표 함수는 생성자도 될 수 없고, <code class="tp">arguments</code> 객체도 없고, 제너레이터도 될 수 없습니다. 우회해야 할 제약이 아니라 화살표가 예측 가능한 이유예요.</p>"#,
            r#"<h3>매개변수: 기본값과 나머지</h3>"#,
            r#"<p>기본값은 호출 시점에, 왼쪽에서 오른쪽으로, 인자가 <code class="kw">undefined</code>일 때만 평가됩니다. 그래서 본문 안에서 검사하던 옛 습관과 달리 객체와 배열에 안전해요.</p>"#,
            r#"<pre><code>function greet(name, greeting = "Hello", punctuation = "!") {
  return `${greeting}, ${name}${punctuation}`;
}

function total(...numbers) {
  return numbers.reduce((a, b) =&gt; a + b, 0);
}

console.log(greet("Ferris"));      // "Hello, Ferris!"
console.log(total(1, 2, 3));       // 6
</code></pre>"#,
            r#"<p>나머지 매개변수는 배열 비슷한 <code class="tp">arguments</code> 객체와 달리 진짜 배열을 만듭니다. 또 마지막에 와야 하고, <code class="tp">Array.prototype.slice.call(arguments)</code> 춤을 완전히 대체해요.</p>"#,
            r#"<h3>클로저</h3>"#,
            r#"<p>클로저는 자신이 만들어진 스코프를 기억하는 함수입니다. 그 스코프가 반환된 뒤에도요. 카운터, 팩토리, 클래스 없는 비공개 상태가 이렇게 동작합니다.</p>"#,
            r#"<pre><code>function makeCounter() {
  let count = 0;
  return () =&gt; {
    count += 1;
    return count;
  };
}

const tick = makeCounter();
console.log(tick(), tick(), tick());   // 1 2 3
</code></pre>"#,
            r#"<p>고전적인 버그는 <code class="kw">var</code>로 루프 변수를 캡처하는 것입니다. 모든 클로저가 마지막 값을 봐요. <code class="kw">let</code>이 고칩니다. 반복마다 새 바인딩을 받으니까요. 블록 스코프의 가장 명확한 실용적 승리 중 하나입니다.</p>"#,
            r#"<pre><code>for (var i = 0; i &lt; 3; i++) setTimeout(() =&gt; console.log(i)); // 3 3 3
for (let j = 0; j &lt; 3; j++) setTimeout(() =&gt; console.log(j)); // 0 1 2
</code></pre>"#,
            r#"<h3>콜백과 고차 함수</h3>"#,
            r#"<p>고차 함수는 함수를 받거나 돌려줍니다. <code class="tp">map</code>, <code class="tp">filter</code>, <code class="tp">setTimeout</code>이 모두 고차 함수예요. 직접 하나를 작성하는 순간 언어가 문장 목록에서 벗어납니다.</p>"#,
            r#"<pre><code>function repeat(times, action) {
  for (let i = 0; i &lt; times; i++) action(i);
}

repeat(3, (i) =&gt; console.log("step", i));

function once(fn) {
  let called = false;
  return (...args) =&gt; {
    if (called) return undefined;
    called = true;
    return fn(...args);
  };
}
</code></pre>"#,
            r#"<p>콜백은 Node에서 가장 오래된 비동기 관용구이기도 합니다. <code class="tp">fs.readFile(path, cb)</code>는 파일이 준비되면 당신을 부르죠. 스타일은 동작하지만 여러 개를 중첩하면 유명한 피라미드가 됩니다. 프로미스는 그것을 펴기 위해 존재해요. 다음 장의 주제입니다.</p>"#,
            r#"<h3>this, call, apply, bind</h3>"#,
            r#"<p><code class="kw">this</code>는 함수가 어디에 정의됐는지가 아니라 어떻게 호출됐는지로 정해집니다. 메서드로 호출되면 객체, 엄격 모드에서 단독 호출되면 <code class="kw">undefined</code>, <code class="tp">new</code>와 함께면 새 인스턴스입니다.</p>"#,
            r#"<pre><code>function who() { return this?.name ?? "nobody"; }

const crab = { name: "Ferris", who };
console.log(crab.who());        // "Ferris"
console.log(who());             // "nobody"

const bound = who.bind(crab);
console.log(bound());           // "Ferris"
console.log(who.call(crab));    // "Ferris"
</code></pre>"#,
            r#"<p><code class="tp">bind</code>는 <code class="kw">this</code>를 고정한 새 함수를 돌려주고, <code class="tp">call</code>과 <code class="tp">apply</code>는 명시적 문맥으로 즉시 호출합니다. 메서드를 콜백으로 넘길 때 <code class="kw">this</code>를 잃는 것이 이 영역의 가장 흔한 버그이고, 화살표·bind·래퍼로 고칩니다.</p>"#,
            r#"<h3>순수 함수와 부수 효과</h3>"#,
            r#"<p>순수 함수는 같은 입력에 같은 출력을 돌려주고 바깥을 건드리지 않습니다. 테스트하기 쉽고, 캐시하기 쉽고, 이해하기 쉬워요. 모든 함수가 순수할 수는 없지만(파일 쓰기는 정의상 부수 효과입니다), 효과를 가장자리로 밀어내면 프로그램의 중심이 정직해집니다.</p>"#,
            r#"<pre><code>// 순수
const add = (a, b) =&gt; a + b;

// 불순: 바깥 세계에 의존하고 그것을 바꿈
let total = 0;
function addToTotal(n) {
  total += n;
  return total;
}
</code></pre>"#,
            r#"<p>공방 비유는 문자 그대로입니다. 함수는 한 번 만들어 여러 번 쓰는 도구예요. 명확한 이름, 좁은 역할, 숨은 의존성 없음을 주면 나머지 프로그램은 소리 내어 읽을 수 있는 도구 호출 목록이 됩니다.</p>"#,
        ],
    },
];
