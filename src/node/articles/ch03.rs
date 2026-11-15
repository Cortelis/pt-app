//! Chapter 3 — The Array Almanac (arrays, objects, sets).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "collections",
        lang: "en",
        title: "The Array Almanac: Arrays, Objects, Sets and Maps",
        paragraphs: &[
            r#"<p>Almost every JavaScript program is bookkeeping: a list of users, a map of settings, a queue of jobs. The language gives you two workhorses — arrays and plain objects — plus two specialised containers, <code class="kw">Set</code> and <code class="kw">Map</code>. Choosing the right one is mostly about which operation must be fast and whether order matters.</p>"#,
            r#"<h3>Arrays are objects with numeric keys</h3>"#,
            r#"<p>An array is an object whose keys are indices, with a special <code class="tp">length</code> property and a prototype full of methods. That explains both its flexibility and its traps: <code class="kw">typeof []</code> is <code class="tp">"object"</code>, and assigning to index 10 of a two-element array creates a sparse array with eight holes.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
console.log(Array.isArray(spells));  // true
console.log(spells.length);          // 2

spells[4] = "wind";
console.log(spells.length);          // 5 — three holes
console.log(spells);                 // ["fire", "ice", &lt;2 empty items&gt;, "wind"]
</code></pre>"#,
            r#"<p>Holes behave strangely: <code class="tp">map</code> skips them, <code class="tp">forEach</code> skips them, but <code class="tp">join</code> turns them into empty strings. Avoid sparse arrays entirely; if you need keyed storage, use a <code class="kw">Map</code>.</p>"#,
            r#"<h3>Mutating and non-mutating methods</h3>"#,
            r#"<p>The most common source of «why did my other variable change?» is a mutating method. <code class="tp">push</code>, <code class="tp">pop</code>, <code class="tp">shift</code>, <code class="tp">unshift</code>, <code class="tp">splice</code>, <code class="tp">sort</code> and <code class="tp">reverse</code> change the array in place. <code class="tp">slice</code>, <code class="tp">concat</code>, <code class="tp">map</code>, <code class="tp">filter</code> and the spread operator return new arrays.</p>"#,
            r#"<pre><code>const a = [3, 1, 2];
const b = a.sort();          // sorts IN PLACE and returns the same array
console.log(a === b);        // true — same object!

const c = [...a].sort();     // a copy, sorted separately
console.log(a === c);        // false

const d = a.slice(0, 2);     // new array, a untouched
</code></pre>"#,
            r#"<p><code class="tp">sort</code> deserves its own warning: without a comparator it converts elements to strings, so <code class="tp">[10, 9, 1].sort()</code> gives <code class="tp">[1, 10, 9]</code>. Always pass <code class="tp">(a, b) =&gt; a - b</code> for numbers.</p>"#,
            r#"<h3>map, filter, reduce</h3>"#,
            r#"<p>These three replace most manual loops. <code class="tp">map</code> transforms one-to-one, <code class="tp">filter</code> keeps what matches, and <code class="tp">reduce</code> collapses the array into a single value. All three are non-mutating and chainable.</p>"#,
            r#"<pre><code>const nums = [1, 2, 3, 4];

const doubled = nums.map((n) =&gt; n * 2);        // [2, 4, 6, 8]
const evens = nums.filter((n) =&gt; n % 2 === 0);  // [2, 4]
const sum = nums.reduce((acc, n) =&gt; acc + n, 0); // 10
</code></pre>"#,
            r#"<p><code class="tp">reduce</code> is the powerful one and the easiest to misuse. Without an initial value it uses the first element as the accumulator, which throws on an empty array; with an initial value it is predictable for every input. Pass the seed, always.</p>"#,
            r#"<pre><code>const bag = ["rope", "torch", "rope"];
const counts = bag.reduce((acc, item) =&gt; {
  acc[item] = (acc[item] || 0) + 1;
  return acc;
}, {});                        // { rope: 2, torch: 1 }
</code></pre>"#,
            r#"<h3>Spread, rest and the shallow copy</h3>"#,
            r#"<p>Three dots copy an array or an object one level deep. That is enough for primitives and not enough for nested structures: the inner objects are still shared. When nesting matters, use <code class="tp">structuredClone()</code> (available in Node 17+) or a library.</p>"#,
            r#"<pre><code>const original = { name: "Ferris", tags: ["crab"] };
const copy = { ...original };
copy.tags.push("garden");

console.log(original.tags);      // ["crab", "garden"] — shared!

const deep = structuredClone(original);
deep.tags.push("safe");
console.log(original.tags);      // ["crab", "garden"] — untouched
</code></pre>"#,
            r#"<p>The same three dots work in reverse in a function signature, gathering arguments into an array. Same syntax, opposite direction — a small piece of language design that pays for itself constantly.</p>"#,
            r#"<h3>Objects and destructuring</h3>"#,
            r#"<p>Objects are the lingua franca of JavaScript data. Destructuring pulls properties into local names, with defaults and renaming, and it is the idiomatic way to accept an options object.</p>"#,
            r#"<pre><code>const bag = { coins: 10, gems: 3, owner: "Ferris" };
const { coins, gems = 0, owner: who } = bag;
console.log(coins, gems, who);   // 10 3 Ferris

function draw({ x = 0, y = 0, color = "black" } = {}) {
  return `${color} at ${x},${y}`;
}
console.log(draw({ x: 1, y: 2 })); // "black at 1,2"
</code></pre>"#,
            r#"<p><code class="tp">Object.keys</code>, <code class="tp">values</code> and <code class="tp">entries</code> turn an object into an array you can iterate; <code class="tp">Object.fromEntries</code> turns it back. Together they make the object-to-array-to-object round trip a one-liner.</p>"#,
            r#"<pre><code>const prices = { rope: 5, torch: 8 };
const cheap = Object.entries(prices)
  .filter(([, price]) =&gt; price &lt; 6)
  .map(([name]) =&gt; name);       // ["rope"]

console.log(Object.fromEntries([["a", 1]])); // { a: 1 }
</code></pre>"#,
            r#"<h3>Set and Map</h3>"#,
            r#"<p>A <code class="kw">Set</code> stores unique values and answers «have I seen this?» in constant time. A <code class="kw">Map</code> is a dictionary with any key type — including objects — and preserves insertion order. Both are iterable, both have <code class="tp">size</code>, and both beat arrays for membership tests on large collections.</p>"#,
            r#"<pre><code>const seen = new Set();
seen.add("a"); seen.add("a");
console.log(seen.size);          // 1
console.log(seen.has("a"));      // true

const cache = new Map();
cache.set("user:1", { name: "Ferris" });
console.log(cache.get("user:1").name); // Ferris

console.log([...new Set([1, 1, 2])]); // [1, 2] — dedupe
</code></pre>"#,
            r#"<p>Objects are still fine for records with a fixed shape; <code class="kw">Map</code> wins when keys are dynamic, when insertion order matters, or when you need object keys. And when you only need deduplication, <code class="tp">[...new Set(items)]</code> is the shortest correct answer.</p>"#,
            r#"<p>The practical summary: arrays for order and iteration, objects for named fields, sets for uniqueness, maps for keyed lookup. Choosing deliberately at the start saves more performance than any clever loop written later — and it makes the intent visible to the next reader.</p>"#,
        ],
    },
    Article {
        chapter_id: "collections",
        lang: "ru",
        title: "Альманах массивов: массивы, объекты, множества и словари",
        paragraphs: &[
            r#"<p>Почти любая программа на JavaScript — это учёт: список пользователей, словарь настроек, очередь задач. Язык даёт двух рабочих лошадок — массивы и простые объекты — плюс два специализированных контейнера: <code class="kw">Set</code> и <code class="kw">Map</code>. Выбор между ними — это в основном вопрос, какая операция должна быть быстрой и важен ли порядок.</p>"#,
            r#"<h3>Массивы — это объекты с числовыми ключами</h3>"#,
            r#"<p>Массив — объект, ключи которого являются индексами, со специальным свойством <code class="tp">length</code> и прототипом, полным методов. Это объясняет и гибкость, и ловушки: <code class="kw">typeof []</code> равно <code class="tp">"object"</code>, а присваивание в индекс 10 массиву из двух элементов создаёт разреженный массив с восемью дырами.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
console.log(Array.isArray(spells));  // true
console.log(spells.length);          // 2

spells[4] = "wind";
console.log(spells.length);          // 5 — три дыры
console.log(spells);                 // ["fire", "ice", &lt;2 empty items&gt;, "wind"]
</code></pre>"#,
            r#"<p>Дыры ведут себя странно: <code class="tp">map</code> их пропускает, <code class="tp">forEach</code> пропускает, а <code class="tp">join</code> превращает в пустые строки. Разреженных массивов лучше избегать вовсе; если нужен доступ по ключу — бери <code class="kw">Map</code>.</p>"#,
            r#"<h3>Мутирующие и не мутирующие методы</h3>"#,
            r#"<p>Самый частый источник вопроса «почему изменилась другая переменная?» — мутирующий метод. <code class="tp">push</code>, <code class="tp">pop</code>, <code class="tp">shift</code>, <code class="tp">unshift</code>, <code class="tp">splice</code>, <code class="tp">sort</code> и <code class="tp">reverse</code> меняют массив на месте. <code class="tp">slice</code>, <code class="tp">concat</code>, <code class="tp">map</code>, <code class="tp">filter</code> и spread возвращают новые массивы.</p>"#,
            r#"<pre><code>const a = [3, 1, 2];
const b = a.sort();          // сортирует НА МЕСТЕ и возвращает тот же массив
console.log(a === b);        // true — один и тот же объект!

const c = [...a].sort();     // копия, отсортированная отдельно
console.log(a === c);        // false

const d = a.slice(0, 2);     // новый массив, a не тронут
</code></pre>"#,
            r#"<p><code class="tp">sort</code> заслуживает отдельного предупреждения: без компаратора он приводит элементы к строкам, поэтому <code class="tp">[10, 9, 1].sort()</code> даёт <code class="tp">[1, 10, 9]</code>. Для чисел всегда передавай <code class="tp">(a, b) =&gt; a - b</code>.</p>"#,
            r#"<h3>map, filter, reduce</h3>"#,
            r#"<p>Эти три заменяют большинство ручных циклов. <code class="tp">map</code> преобразует один-к-одному, <code class="tp">filter</code> оставляет подходящее, <code class="tp">reduce</code> сворачивает массив в одно значение. Все три не мутируют и выстраиваются в цепочки.</p>"#,
            r#"<pre><code>const nums = [1, 2, 3, 4];

const doubled = nums.map((n) =&gt; n * 2);        // [2, 4, 6, 8]
const evens = nums.filter((n) =&gt; n % 2 === 0);  // [2, 4]
const sum = nums.reduce((acc, n) =&gt; acc + n, 0); // 10
</code></pre>"#,
            r#"<p><code class="tp">reduce</code> — мощный и легче всего применяемый неправильно. Без начального значения он берёт первый элемент как аккумулятор, что падает на пустом массиве; с начальным значением он предсказуем для любого входа. Передавай seed всегда.</p>"#,
            r#"<pre><code>const bag = ["rope", "torch", "rope"];
const counts = bag.reduce((acc, item) =&gt; {
  acc[item] = (acc[item] || 0) + 1;
  return acc;
}, {});                        // { rope: 2, torch: 1 }
</code></pre>"#,
            r#"<h3>Spread, rest и поверхностная копия</h3>"#,
            r#"<p>Три точки копируют массив или объект на один уровень. Этого достаточно для примитивов и недостаточно для вложенных структур: внутренние объекты всё ещё общие. Когда вложенность важна, используй <code class="tp">structuredClone()</code> (есть в Node 17+) или библиотеку.</p>"#,
            r#"<pre><code>const original = { name: "Ferris", tags: ["crab"] };
const copy = { ...original };
copy.tags.push("garden");

console.log(original.tags);      // ["crab", "garden"] — общий массив!

const deep = structuredClone(original);
deep.tags.push("safe");
console.log(original.tags);      // ["crab", "garden"] — не тронут
</code></pre>"#,
            r#"<p>Те же три точки работают наоборот в сигнатуре функции, собирая аргументы в массив. Один синтаксис, противоположное направление — маленькое решение языка, которое окупается постоянно.</p>"#,
            r#"<h3>Объекты и деструктуризация</h3>"#,
            r#"<p>Объекты — лингва франка данных в JavaScript. Деструктуризация вытаскивает свойства в локальные имена, со значениями по умолчанию и переименованием, и это идиоматический способ принимать объект опций.</p>"#,
            r#"<pre><code>const bag = { coins: 10, gems: 3, owner: "Ferris" };
const { coins, gems = 0, owner: who } = bag;
console.log(coins, gems, who);   // 10 3 Ferris

function draw({ x = 0, y = 0, color = "black" } = {}) {
  return `${color} at ${x},${y}`;
}
console.log(draw({ x: 1, y: 2 })); // "black at 1,2"
</code></pre>"#,
            r#"<p><code class="tp">Object.keys</code>, <code class="tp">values</code> и <code class="tp">entries</code> превращают объект в массив, по которому можно итерироваться; <code class="tp">Object.fromEntries</code> превращает обратно. Вместе они делают путешествие объект → массив → объект однострочным.</p>"#,
            r#"<pre><code>const prices = { rope: 5, torch: 8 };
const cheap = Object.entries(prices)
  .filter(([, price]) =&gt; price &lt; 6)
  .map(([name]) =&gt; name);       // ["rope"]

console.log(Object.fromEntries([["a", 1]])); // { a: 1 }
</code></pre>"#,
            r#"<h3>Set и Map</h3>"#,
            r#"<p><code class="kw">Set</code> хранит уникальные значения и отвечает на «я это уже видел?» за константное время. <code class="kw">Map</code> — словарь с ключами любого типа, включая объекты, и сохраняет порядок вставки. Оба итерируемы, у обоих есть <code class="tp">size</code>, и оба бьют массивы в проверках вхождения на больших коллекциях.</p>"#,
            r#"<pre><code>const seen = new Set();
seen.add("a"); seen.add("a");
console.log(seen.size);          // 1
console.log(seen.has("a"));      // true

const cache = new Map();
cache.set("user:1", { name: "Ferris" });
console.log(cache.get("user:1").name); // Ferris

console.log([...new Set([1, 1, 2])]); // [1, 2] — дедупликация
</code></pre>"#,
            r#"<p>Объекты по-прежнему хороши для записей с фиксированной формой; <code class="kw">Map</code> выигрывает, когда ключи динамические, когда важен порядок вставки или когда нужны ключи-объекты. А когда нужна только дедупликация, <code class="tp">[...new Set(items)]</code> — самый короткий правильный ответ.</p>"#,
            r#"<p>Практическое резюме: массивы для порядка и итерации, объекты для именованных полей, множества для уникальности, словари для доступа по ключу. Осознанный выбор в начале экономит больше производительности, чем любой хитрый цикл, написанный потом, — и делает намерение видимым для следующего читателя.</p>"#,
        ],
    },
    Article {
        chapter_id: "collections",
        lang: "ko",
        title: "배열 연감: 배열, 객체, 집합, 맵",
        paragraphs: &[
            r#"<p>거의 모든 JavaScript 프로그램은 장부 작업입니다. 사용자 목록, 설정 사전, 작업 큐 같은 것들이죠. 언어는 두 마리의 일꾼 — 배열과 평범한 객체 — 과 두 개의 특화된 컨테이너 <code class="kw">Set</code>, <code class="kw">Map</code>을 줍니다. 무엇을 고르느냐는 대개 어떤 연산이 빨라야 하는지, 순서가 중요한지의 문제예요.</p>"#,
            r#"<h3>배열은 숫자 키를 가진 객체다</h3>"#,
            r#"<p>배열은 키가 인덱스인 객체이고, 특별한 <code class="tp">length</code> 속성과 메서드가 가득한 프로토타입을 가집니다. 그래서 유연함과 함정이 동시에 설명돼요. <code class="kw">typeof []</code>는 <code class="tp">"object"</code>이고, 원소 두 개짜리 배열의 인덱스 10에 대입하면 구멍 여덟 개가 있는 희소 배열이 됩니다.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
console.log(Array.isArray(spells));  // true
console.log(spells.length);          // 2

spells[4] = "wind";
console.log(spells.length);          // 5 — 구멍 세 개
console.log(spells);                 // ["fire", "ice", &lt;2 empty items&gt;, "wind"]
</code></pre>"#,
            r#"<p>구멍은 이상하게 동작합니다. <code class="tp">map</code>은 건너뛰고, <code class="tp">forEach</code>도 건너뛰지만, <code class="tp">join</code>은 빈 문자열로 바꿔요. 희소 배열은 아예 피하세요. 키 기반 저장이 필요하면 <code class="kw">Map</code>을 쓰면 됩니다.</p>"#,
            r#"<h3>변경하는 메서드와 변경하지 않는 메서드</h3>"#,
            r#"<p>'왜 다른 변수가 바뀌었지?'의 가장 흔한 원인은 변경 메서드입니다. <code class="tp">push</code>, <code class="tp">pop</code>, <code class="tp">shift</code>, <code class="tp">unshift</code>, <code class="tp">splice</code>, <code class="tp">sort</code>, <code class="tp">reverse</code>는 배열을 제자리에서 바꿉니다. <code class="tp">slice</code>, <code class="tp">concat</code>, <code class="tp">map</code>, <code class="tp">filter</code>, 스프레드는 새 배열을 돌려줘요.</p>"#,
            r#"<pre><code>const a = [3, 1, 2];
const b = a.sort();          // 제자리 정렬 후 같은 배열 반환
console.log(a === b);        // true — 같은 객체!

const c = [...a].sort();     // 복사본을 따로 정렬
console.log(a === c);        // false

const d = a.slice(0, 2);     // 새 배열, a는 그대로
</code></pre>"#,
            r#"<p><code class="tp">sort</code>는 따로 경고할 만합니다. 비교 함수가 없으면 원소를 문자열로 바꿔서 <code class="tp">[10, 9, 1].sort()</code>가 <code class="tp">[1, 10, 9]</code>가 됩니다. 숫자에는 항상 <code class="tp">(a, b) =&gt; a - b</code>를 넘기세요.</p>"#,
            r#"<h3>map, filter, reduce</h3>"#,
            r#"<p>이 셋이 수작업 반복문 대부분을 대체합니다. <code class="tp">map</code>은 일대일 변환, <code class="tp">filter</code>는 조건에 맞는 것만 유지, <code class="tp">reduce</code>는 배열을 하나의 값으로 접습니다. 셋 다 변경하지 않고 체이닝됩니다.</p>"#,
            r#"<pre><code>const nums = [1, 2, 3, 4];

const doubled = nums.map((n) =&gt; n * 2);        // [2, 4, 6, 8]
const evens = nums.filter((n) =&gt; n % 2 === 0);  // [2, 4]
const sum = nums.reduce((acc, n) =&gt; acc + n, 0); // 10
</code></pre>"#,
            r#"<p><code class="tp">reduce</code>는 강력하고 가장 잘못 쓰기 쉬운 메서드입니다. 초깃값이 없으면 첫 원소를 누산기로 쓰는데, 빈 배열에서 터져요. 초깃값이 있으면 어떤 입력에도 예측 가능합니다. seed는 항상 넘기세요.</p>"#,
            r#"<pre><code>const bag = ["rope", "torch", "rope"];
const counts = bag.reduce((acc, item) =&gt; {
  acc[item] = (acc[item] || 0) + 1;
  return acc;
}, {});                        // { rope: 2, torch: 1 }
</code></pre>"#,
            r#"<h3>스프레드, 나머지, 얕은 복사</h3>"#,
            r#"<p>점 세 개는 배열이나 객체를 한 단계 깊이로 복사합니다. 원시 값에는 충분하고 중첩 구조에는 부족해요. 안쪽 객체는 여전히 공유됩니다. 중첩이 중요할 때는 <code class="tp">structuredClone()</code>(Node 17+)이나 라이브러리를 쓰세요.</p>"#,
            r#"<pre><code>const original = { name: "Ferris", tags: ["crab"] };
const copy = { ...original };
copy.tags.push("garden");

console.log(original.tags);      // ["crab", "garden"] — 공유!

const deep = structuredClone(original);
deep.tags.push("safe");
console.log(original.tags);      // ["crab", "garden"] — 그대로
</code></pre>"#,
            r#"<p>같은 점 세 개가 함수 시그니처에서는 반대 방향으로 동작해 인자를 배열로 모읍니다. 같은 문법, 반대 방향 — 끊임없이 값을 하는 작은 설계입니다.</p>"#,
            r#"<h3>객체와 구조 분해</h3>"#,
            r#"<p>객체는 JavaScript 데이터의 공통어입니다. 구조 분해는 속성을 지역 이름으로 꺼내며 기본값과 이름 변경을 지원하고, 옵션 객체를 받는 관용적 방법이에요.</p>"#,
            r#"<pre><code>const bag = { coins: 10, gems: 3, owner: "Ferris" };
const { coins, gems = 0, owner: who } = bag;
console.log(coins, gems, who);   // 10 3 Ferris

function draw({ x = 0, y = 0, color = "black" } = {}) {
  return `${color} at ${x},${y}`;
}
console.log(draw({ x: 1, y: 2 })); // "black at 1,2"
</code></pre>"#,
            r#"<p><code class="tp">Object.keys</code>, <code class="tp">values</code>, <code class="tp">entries</code>는 객체를 순회 가능한 배열로 바꾸고, <code class="tp">Object.fromEntries</code>는 되돌립니다. 함께 쓰면 객체 → 배열 → 객체 왕복이 한 줄이 돼요.</p>"#,
            r#"<pre><code>const prices = { rope: 5, torch: 8 };
const cheap = Object.entries(prices)
  .filter(([, price]) =&gt; price &lt; 6)
  .map(([name]) =&gt; name);       // ["rope"]

console.log(Object.fromEntries([["a", 1]])); // { a: 1 }
</code></pre>"#,
            r#"<h3>Set과 Map</h3>"#,
            r#"<p><code class="kw">Set</code>은 유일한 값을 저장하고 '이걸 전에 봤나?'에 상수 시간으로 답합니다. <code class="kw">Map</code>은 객체를 포함한 어떤 타입이든 키로 쓰는 사전이고 삽입 순서를 지켜요. 둘 다 이터러블이고 <code class="tp">size</code>가 있으며, 큰 컬렉션의 포함 검사에서 배열을 이깁니다.</p>"#,
            r#"<pre><code>const seen = new Set();
seen.add("a"); seen.add("a");
console.log(seen.size);          // 1
console.log(seen.has("a"));      // true

const cache = new Map();
cache.set("user:1", { name: "Ferris" });
console.log(cache.get("user:1").name); // Ferris

console.log([...new Set([1, 1, 2])]); // [1, 2] — 중복 제거
</code></pre>"#,
            r#"<p>객체는 여전히 고정된 형태의 레코드에 좋습니다. <code class="kw">Map</code>은 키가 동적이거나, 삽입 순서가 중요하거나, 객체 키가 필요할 때 이겨요. 중복 제거만 필요하다면 <code class="tp">[...new Set(items)]</code>가 가장 짧은 정답입니다.</p>"#,
            r#"<p>실용 요약입니다. 배열은 순서와 반복, 객체는 이름 있는 필드, 집합은 유일성, 맵은 키 기반 조회에 쓰세요. 처음에 의도적으로 고르면 나중에 짜는 어떤 영리한 루프보다 성능을 더 아끼고, 다음 읽는 사람에게 의도가 보입니다.</p>"#,
        ],
    },
];
