//! Chapter 2 — Rivers of Logic (branches, equality, loops).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "flow",
        lang: "en",
        title: "Rivers of Logic: Branches, Equality and Loops",
        paragraphs: &[
            r#"<p>Control flow is where a script stops being a list of statements and starts being a program. JavaScript's version is small — a handful of keywords — but it carries two traps that have bitten every generation of developers: loose equality and the truthiness of empty containers.</p>"#,
            r#"<h3>Everything is an expression</h3>"#,
            r#"<p>Most control-flow constructs in JavaScript produce a value. A ternary returns one of two branches; an assignment returns the assigned value; even <code class="tp">&&</code> returns an operand. Statements like <code class="kw">if</code> and <code class="kw">for</code> do not, which is why they cannot be used where a value is expected. Knowing which is which keeps you from writing contortions.</p>"#,
            r#"<pre><code>const energy = 80;
const mood = energy > 50 ? "strong" : "tired";

if (energy > 50) {
  console.log("strong");
} else {
  console.log("tired");
}
</code></pre>"#,
            r#"<h3>Truthiness, and the two equals signs</h3>"#,
            r#"<p><code class="kw">if</code> does not require a boolean. It coerces whatever you give it: <code class="tp">0</code>, <code class="tp">""</code>, <code class="tp">NaN</code>, <code class="kw">null</code> and <code class="kw">undefined</code> are falsy, and so is the bigint zero. Empty arrays and objects are truthy — the single most common surprise in the language.</p>"#,
            r#"<pre><code>console.log(Boolean([]));      // true  — empty array is truthy!
console.log(Boolean({}));      // true
console.log([].length === 0);  // the honest check

console.log(1 == "1");         // true  — coercion
console.log(1 === "1");        // false — different types
console.log(null == undefined);  // true
console.log(null === undefined); // false
</code></pre>"#,
            r#"<p>The rule is not «always use ===» as a slogan but as a consequence: loose equality runs a conversion algorithm with a table of special cases, and no human remembers the table correctly. Strict equality compares type and value, and it is the only one you can reason about locally. The one legitimate use of <code class="tp">==</code> is <code class="tp">x == null</code>, which is true for both <code class="kw">null</code> and <code class="kw">undefined</code>.</p>"#,
            r#"<h3>&& and || return operands, not booleans</h3>"#,
            r#"<p>This is a feature, not a quirk. <code class="tp">a || b</code> evaluates to <code class="tp">a</code> when <code class="tp">a</code> is truthy, otherwise <code class="tp">b</code>. That makes it the classic default-value operator — and the reason a default of <code class="tp">0</code> or <code class="tp">""</code> silently does not apply. <code class="tp">??</code> fixes exactly that case: it falls back only for <code class="kw">null</code> and <code class="kw">undefined</code>.</p>"#,
            r#"<pre><code>const name = input || "anonymous";   // "" also falls back
const count = input ?? 0;            // 0 and "" are kept
const user = data &amp;&amp; data.user;      // safe access before optional chaining

console.log(0 || "default");         // "default"
console.log(0 ?? "default");         // 0
</code></pre>"#,
            r#"<p><code class="tp">&amp;&amp;</code> is the mirror image: it returns the first falsy operand, or the last one if everything is truthy. Before optional chaining existed, <code class="tp">user &amp;&amp; user.name</code> was the standard guard against reading a property of <code class="kw">null</code>. Today <code class="tp">user?.name</code> says the same thing more clearly.</p>"#,
            r#"<h3>Three loops and one impostor</h3>"#,
            r#"<p><code class="kw">while</code> checks before each iteration; <code class="kw">do...while</code> checks after, so the body always runs at least once. The classic <code class="kw">for</code> has three slots — initialise, test, update — and remains the right tool when you need an index or a countdown.</p>"#,
            r#"<pre><code>let n = 3;
while (n &gt; 0) { console.log(n); n--; }

do {
  console.log("at least once");
} while (false);

for (let i = 0; i &lt; 3; i++) {
  console.log(i);
}
</code></pre>"#,
            r#"<p>For arrays, <code class="kw">for...of</code> walks values and respects the iteration protocol, so it works with strings, maps, sets and generators. <code class="kw">for...in</code> walks <i>keys</i> — and not just the object's own keys, but inherited enumerable ones too, which is why it should never be used on arrays.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
for (const spell of spells) console.log(spell);   // values
for (const index in spells) console.log(index);   // "0", "1" — keys as strings

for (const [i, spell] of spells.entries()) {
  console.log(i, spell);
}
</code></pre>"#,
            r#"<h3>switch, fallthrough and the missing break</h3>"#,
            r#"<p><code class="kw">switch</code> compares with strict equality and jumps to the matching <code class="kw">case</code>. Without <code class="kw">break</code>, execution falls through into the next case — occasionally useful, usually a bug. Grouping cases by omitting <code class="break">break</code> deliberately is a legitimate idiom; forgetting it is not.</p>"#,
            r#"<pre><code>function label(command) {
  switch (command) {
    case "go":
    case "walk":
      return "moving";
    case "stop":
      return "waiting";
    default:
      return "unknown";
  }
}
</code></pre>"#,
            r#"<p>Because each <code class="kw">case</code> is just a label, the switch expression is compared once and the cases are tested in order. That makes <code class="kw">switch (true)</code> a compact way to express a range chain, though an <code class="kw">if</code> ladder is usually clearer for ranges.</p>"#,
            r#"<h3>break, continue and labels</h3>"#,
            r#"<p><code class="kw">break</code> leaves the nearest loop or switch; <code class="kw">continue</code> skips to the next iteration. Nested loops need a label to break out of both at once — a rare but genuinely useful feature that many developers never learn.</p>"#,
            r#"<pre><code>outer: for (let i = 0; i &lt; 3; i++) {
  for (let j = 0; j &lt; 3; j++) {
    if (i + j === 3) break outer;
    console.log(i, j);
  }
}

for (let i = 0; i &lt; 5; i++) {
  if (i % 2 === 0) continue;
  console.log(i);          // 1 3
}
</code></pre>"#,
            r#"<p>Labels are also the only way to name a loop for readability when the body is long. Use them sparingly: a labelled break is a strong statement that the nested structure is intentional.</p>"#,
            r#"<h3>The ternary is not a toy</h3>"#,
            r#"<p>The conditional operator is the only expression-level branch in the language, which makes it the correct choice inside JSX, template literals and array initialisers. The readability rule is simple: if either branch needs a comment, use an <code class="kw">if</code>.</p>"#,
            r#"<pre><code>const label = (n) =&gt; (n === 1 ? "item" : "items");
const html = `&lt;span&gt;${count} ${label(count)}&lt;/span&gt;`;
</code></pre>"#,
            r#"<p>One last habit ties this chapter together: prefer early returns to deep nesting. A function that handles the impossible cases first and then proceeds linearly reads like prose, and the control flow stops being a staircase.</p>"#,
        ],
    },
    Article {
        chapter_id: "flow",
        lang: "ru",
        title: "Реки логики: ветки, равенство и циклы",
        paragraphs: &[
            r#"<p>Управление потоком — это место, где скрипт перестаёт быть списком инструкций и становится программой. Версия в JavaScript невелика — горсть ключевых слов, — но несёт две ловушки, кусавшие каждое поколение разработчиков: нестрогое равенство и истинность пустых контейнеров.</p>"#,
            r#"<h3>Всё есть выражение</h3>"#,
            r#"<p>Большинство конструкций управления потоком в JavaScript производят значение. Тернарный оператор возвращает одну из веток; присваивание возвращает присвоенное значение; даже <code class="tp">&amp;&amp;</code> возвращает операнд. Инструкции вроде <code class="kw">if</code> и <code class="kw">for</code> — нет, поэтому их нельзя использовать там, где ожидается значение. Понимание этой разницы избавляет от лишних изворотов.</p>"#,
            r#"<pre><code>const energy = 80;
const mood = energy > 50 ? "strong" : "tired";

if (energy > 50) {
  console.log("strong");
} else {
  console.log("tired");
}
</code></pre>"#,
            r#"<h3>Истинность и два знака равенства</h3>"#,
            r#"<p><code class="kw">if</code> не требует булева значения. Он приводит всё, что дашь: <code class="tp">0</code>, <code class="tp">""</code>, <code class="tp">NaN</code>, <code class="kw">null</code> и <code class="kw">undefined</code> ложны, как и bigint-ноль. Пустые массивы и объекты истинны — самый частый сюрприз в языке.</p>"#,
            r#"<pre><code>console.log(Boolean([]));      // true  — пустой массив истинен!
console.log(Boolean({}));      // true
console.log([].length === 0);  // честная проверка

console.log(1 == "1");         // true  — приведение
console.log(1 === "1");        // false — разные типы
console.log(null == undefined);  // true
console.log(null === undefined); // false
</code></pre>"#,
            r#"<p>Правило «всегда используй ===» — не лозунг, а следствие: нестрогое равенство запускает алгоритм приведения с таблицей особых случаев, и никто эту таблицу не помнит правильно. Строгое сравнивает тип и значение, и только его можно рассуждать локально. Единственное законное применение <code class="tp">==</code> — <code class="tp">x == null</code>, истинное и для <code class="kw">null</code>, и для <code class="kw">undefined</code>.</p>"#,
            r#"<h3>&amp;&amp; и || возвращают операнды, а не булевы значения</h3>"#,
            r#"<p>Это возможность, а не причуда. <code class="tp">a || b</code> вычисляется в <code class="tp">a</code>, если <code class="tp">a</code> истинно, иначе в <code class="tp">b</code>. Отсюда классический оператор значения по умолчанию — и потому значение по умолчанию <code class="tp">0</code> или <code class="tp">""</code> молча не применяется. <code class="tp">??</code> исправляет именно этот случай: он подставляет запасное только для <code class="kw">null</code> и <code class="kw">undefined</code>.</p>"#,
            r#"<pre><code>const name = input || "anonymous";   // "" тоже заменится
const count = input ?? 0;            // 0 и "" сохраняются
const user = data &amp;&amp; data.user;      // безопасный доступ до optional chaining

console.log(0 || "default");         // "default"
console.log(0 ?? "default");         // 0
</code></pre>"#,
            r#"<p><code class="tp">&amp;&amp;</code> — зеркальное отражение: возвращает первый ложный операнд или последний, если всё истинно. До появления optional chaining <code class="tp">user &amp;&amp; user.name</code> был стандартной защитой от чтения свойства у <code class="kw">null</code>. Сегодня <code class="tp">user?.name</code> говорит то же самое яснее.</p>"#,
            r#"<h3>Три цикла и один самозванец</h3>"#,
            r#"<p><code class="kw">while</code> проверяет перед каждой итерацией; <code class="kw">do...while</code> — после, поэтому тело выполнится хотя бы раз. Классический <code class="kw">for</code> имеет три слота — инициализация, проверка, обновление — и остаётся правильным инструментом, когда нужен индекс или обратный отсчёт.</p>"#,
            r#"<pre><code>let n = 3;
while (n &gt; 0) { console.log(n); n--; }

do {
  console.log("at least once");
} while (false);

for (let i = 0; i &lt; 3; i++) {
  console.log(i);
}
</code></pre>"#,
            r#"<p>Для массивов <code class="kw">for...of</code> идёт по значениям и уважает протокол итерации, поэтому работает со строками, map, set и генераторами. <code class="kw">for...in</code> идёт по <i>ключам</i> — и не только собственным, но и унаследованным перечисляемым, поэтому его нельзя применять к массивам.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
for (const spell of spells) console.log(spell);   // значения
for (const index in spells) console.log(index);   // "0", "1" — ключи строками

for (const [i, spell] of spells.entries()) {
  console.log(i, spell);
}
</code></pre>"#,
            r#"<h3>switch, провал и забытый break</h3>"#,
            r#"<p><code class="kw">switch</code> сравнивает строгим равенством и прыгает к подходящему <code class="kw">case</code>. Без <code class="kw">break</code> выполнение проваливается в следующий case — иногда полезно, обычно баг. Группировка случаев через намеренный пропуск <code class="kw">break</code> — законная идиома; забыть его — нет.</p>"#,
            r#"<pre><code>function label(command) {
  switch (command) {
    case "go":
    case "walk":
      return "moving";
    case "stop":
      return "waiting";
    default:
      return "unknown";
  }
}
</code></pre>"#,
            r#"<p>Поскольку каждый <code class="kw">case</code> — просто метка, выражение switch вычисляется один раз, а случаи проверяются по порядку. Поэтому <code class="kw">switch (true)</code> — компактный способ выразить цепочку диапазонов, хотя для диапазонов обычно яснее лестница <code class="kw">if</code>.</p>"#,
            r#"<h3>break, continue и метки</h3>"#,
            r#"<p><code class="kw">break</code> покидает ближайший цикл или switch; <code class="kw">continue</code> переходит к следующей итерации. Вложенным циклам нужна метка, чтобы выйти из обоих сразу, — редкая, но по-настоящему полезная возможность, которую многие так и не узнают.</p>"#,
            r#"<pre><code>outer: for (let i = 0; i &lt; 3; i++) {
  for (let j = 0; j &lt; 3; j++) {
    if (i + j === 3) break outer;
    console.log(i, j);
  }
}

for (let i = 0; i &lt; 5; i++) {
  if (i % 2 === 0) continue;
  console.log(i);          // 1 3
}
</code></pre>"#,
            r#"<p>Метки — ещё и единственный способ назвать цикл для читаемости, когда тело длинное. Пользуйся ими скупо: помеченный break — сильное заявление о том, что вложенность намеренна.</p>"#,
            r#"<h3>Тернарный оператор — не игрушка</h3>"#,
            r#"<p>Условный оператор — единственная ветка уровня выражения в языке, поэтому это правильный выбор внутри JSX, шаблонных строк и инициализаторов массивов. Правило читаемости простое: если хоть одной ветке нужен комментарий, используй <code class="kw">if</code>.</p>"#,
            r#"<pre><code>const label = (n) =&gt; (n === 1 ? "item" : "items");
const html = `&lt;span&gt;${count} ${label(count)}&lt;/span&gt;`;
</code></pre>"#,
            r#"<p>Последняя привычка связывает главу воедино: предпочитай ранние возвраты глубокой вложенности. Функция, которая сначала обрабатывает невозможные случаи, а потом идёт линейно, читается как проза, и управление потоком перестаёт быть лестницей.</p>"#,
        ],
    },
    Article {
        chapter_id: "flow",
        lang: "ko",
        title: "논리의 강: 분기, 동등성, 반복문",
        paragraphs: &[
            r#"<p>제어 흐름은 스크립트가 문장 목록에서 프로그램으로 바뀌는 지점입니다. JavaScript의 버전은 작습니다. 키워드 몇 개뿐이죠. 하지만 모든 세대의 개발자를 물어 온 두 가지 함정을 안고 있어요. 느슨한 동등성과 빈 컨테이너의 참/거짓입니다.</p>"#,
            r#"<h3>모든 것이 식이다</h3>"#,
            r#"<p>JavaScript의 제어 흐름 구성 대부분은 값을 만들어 냅니다. 삼항 연산자는 두 분기 중 하나를 돌려주고, 대입은 대입된 값을 돌려주며, <code class="tp">&amp;&amp;</code>조차 피연산자를 돌려줘요. <code class="kw">if</code>와 <code class="kw">for</code> 같은 문은 값을 만들지 않아서 값이 필요한 자리에 쓸 수 없습니다. 이 차이를 알면 불필요한 꼼수를 피할 수 있어요.</p>"#,
            r#"<pre><code>const energy = 80;
const mood = energy > 50 ? "strong" : "tired";

if (energy > 50) {
  console.log("strong");
} else {
  console.log("tired");
}
</code></pre>"#,
            r#"<h3>참/거짓과 두 가지 등호</h3>"#,
            r#"<p><code class="kw">if</code>는 불리언을 요구하지 않습니다. 주는 것을 강제 변환하죠. <code class="tp">0</code>, <code class="tp">""</code>, <code class="tp">NaN</code>, <code class="kw">null</code>, <code class="kw">undefined</code>는 거짓이고 bigint 0도 마찬가지입니다. 빈 배열과 빈 객체는 참이에요. 이 언어에서 가장 흔한 놀라움입니다.</p>"#,
            r#"<pre><code>console.log(Boolean([]));      // true  — 빈 배열은 참!
console.log(Boolean({}));      // true
console.log([].length === 0);  // 정직한 검사

console.log(1 == "1");         // true  — 강제 변환
console.log(1 === "1");        // false — 다른 타입
console.log(null == undefined);  // true
console.log(null === undefined); // false
</code></pre>"#,
            r#"<p>'항상 ===를 써라'는 구호가 아니라 결과입니다. 느슨한 동등성은 특수 사례 표를 가진 변환 알고리즘을 돌리고, 그 표를 정확히 기억하는 사람은 없어요. 일치 연산자는 타입과 값을 비교하며 지역적으로 추론할 수 있는 유일한 선택입니다. <code class="tp">==</code>의 유일한 정당한 용도는 <code class="tp">x == null</code>이고, 이는 <code class="kw">null</code>과 <code class="kw">undefined</code> 모두에 참입니다.</p>"#,
            r#"<h3>&amp;&amp;와 ||는 불리언이 아니라 피연산자를 돌려준다</h3>"#,
            r#"<p>이것은 기능이지 변덕이 아닙니다. <code class="tp">a || b</code>는 <code class="tp">a</code>가 참이면 <code class="tp">a</code>, 아니면 <code class="tp">b</code>로 평가돼요. 그래서 고전적인 기본값 연산자가 되고, 그래서 기본값 <code class="tp">0</code>이나 <code class="tp">""</code>가 조용히 적용되지 않습니다. <code class="tp">??</code>가 바로 그 경우를 고칩니다. <code class="kw">null</code>과 <code class="kw">undefined</code>에만 대체값을 써요.</p>"#,
            r#"<pre><code>const name = input || "anonymous";   // ""도 대체됨
const count = input ?? 0;            // 0과 ""는 유지
const user = data &amp;&amp; data.user;      // optional chaining 이전의 안전한 접근

console.log(0 || "default");         // "default"
console.log(0 ?? "default");         // 0
</code></pre>"#,
            r#"<p><code class="tp">&amp;&amp;</code>는 거울상입니다. 첫 번째 거짓 피연산자, 모두 참이면 마지막 피연산자를 돌려줘요. optional chaining이 없던 시절 <code class="tp">user &amp;&amp; user.name</code>이 <code class="kw">null</code>의 속성을 읽지 않는 표준 방어였습니다. 오늘은 <code class="tp">user?.name</code>이 같은 말을 더 명확히 합니다.</p>"#,
            r#"<h3>세 개의 반복문과 한 명의 사기꾼</h3>"#,
            r#"<p><code class="kw">while</code>은 매 반복 전에 검사하고, <code class="kw">do...while</code>은 후에 검사하므로 본문이 최소 한 번은 실행됩니다. 고전적 <code class="kw">for</code>는 초기화·검사·갱신 세 칸을 가지며, 인덱스나 카운트다운이 필요할 때 여전히 올바른 도구예요.</p>"#,
            r#"<pre><code>let n = 3;
while (n &gt; 0) { console.log(n); n--; }

do {
  console.log("at least once");
} while (false);

for (let i = 0; i &lt; 3; i++) {
  console.log(i);
}
</code></pre>"#,
            r#"<p>배열에는 <code class="kw">for...of</code>가 값을 걷고 이터레이션 프로토콜을 존중하므로 문자열, map, set, 제너레이터와도 동작합니다. <code class="kw">for...in</code>은 <i>키</i>를 걷는데, 자신의 키뿐 아니라 상속된 열거 가능 키까지 걷기 때문에 배열에는 절대 쓰면 안 됩니다.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
for (const spell of spells) console.log(spell);   // 값
for (const index in spells) console.log(index);   // "0", "1" — 문자열 키

for (const [i, spell] of spells.entries()) {
  console.log(i, spell);
}
</code></pre>"#,
            r#"<h3>switch, 폴스루, 잊힌 break</h3>"#,
            r#"<p><code class="kw">switch</code>는 일치 연산자로 비교하고 맞는 <code class="kw">case</code>로 점프합니다. <code class="kw">break</code>가 없으면 다음 case로 흘러내려가죠. 가끔 유용하고 대개 버그입니다. <code class="break">break</code>를 일부러 생략해 case를 묶는 것은 정당한 관용구이고, 잊는 것은 아닙니다.</p>"#,
            r#"<pre><code>function label(command) {
  switch (command) {
    case "go":
    case "walk":
      return "moving";
    case "stop":
      return "waiting";
    default:
      return "unknown";
  }
}
</code></pre>"#,
            r#"<p>각 <code class="kw">case</code>가 그저 레이블이므로 switch 식은 한 번 평가되고 case는 순서대로 검사됩니다. 그래서 <code class="kw">switch (true)</code>는 범위 연쇄를 표현하는 압축된 방법이 되지만, 범위에는 대개 <code class="kw">if</code> 사다리가 더 명확해요.</p>"#,
            r#"<h3>break, continue, 레이블</h3>"#,
            r#"<p><code class="kw">break</code>는 가장 가까운 반복문이나 switch를 떠나고, <code class="kw">continue</code>는 다음 반복으로 건너뜁니다. 중첩 반복문에서 둘을 한 번에 빠져나가려면 레이블이 필요합니다. 드물지만 정말 유용한 기능이고, 많은 개발자가 배우지 않고 지나가죠.</p>"#,
            r#"<pre><code>outer: for (let i = 0; i &lt; 3; i++) {
  for (let j = 0; j &lt; 3; j++) {
    if (i + j === 3) break outer;
    console.log(i, j);
  }
}

for (let i = 0; i &lt; 5; i++) {
  if (i % 2 === 0) continue;
  console.log(i);          // 1 3
}
</code></pre>"#,
            r#"<p>레이블은 본문이 길 때 반복문에 이름을 붙이는 유일한 방법이기도 합니다. 아껴 쓰세요. 레이블이 붙은 break는 중첩 구조가 의도적이라는 강한 선언이니까요.</p>"#,
            r#"<h3>삼항 연산자는 장난감이 아니다</h3>"#,
            r#"<p>조건 연산자는 언어에서 유일한 식 수준 분기라서 JSX, 템플릿 리터럴, 배열 초기화 안에서 올바른 선택입니다. 가독성 규칙은 간단해요. 어느 한쪽 분기에 주석이 필요하다면 <code class="kw">if</code>를 쓰세요.</p>"#,
            r#"<pre><code>const label = (n) =&gt; (n === 1 ? "item" : "items");
const html = `&lt;span&gt;${count} ${label(count)}&lt;/span&gt;`;
</code></pre>"#,
            r#"<p>이 장을 하나로 묶는 마지막 습관은 깊은 중첩보다 이른 반환을 선호하는 것입니다. 불가능한 경우를 먼저 처리하고 나서 선형으로 진행하는 함수는 산문처럼 읽히고, 제어 흐름은 계단이기를 그칩니다.</p>"#,
        ],
    },
];
