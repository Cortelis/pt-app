//! Chapter 5 — Tides of Async (promises, async/await, event loop).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "async",
        lang: "en",
        title: "Tides of Async: Promises, async/await and the Event Loop",
        paragraphs: &[
            r#"<p>Node.js runs your JavaScript on one thread. That sounds like a limitation until you realise what it buys: no locks, no data races in ordinary code, and a programming model where waiting for the network costs almost nothing. The price is that everything asynchronous has to be expressed explicitly — with callbacks, promises or <code class="kw">async</code>/<code class="kw">await</code>.</p>"#,
            r#"<h3>One thread, one loop</h3>"#,
            r#"<p>V8 executes your code on a call stack. When the stack empties, the event loop takes the next task from a queue and runs it. I/O is handed to libuv, which uses the operating system's own readiness notifications; when the data arrives, a callback is queued. Nothing in your program ever blocks on a socket — unless you write a synchronous loop that refuses to yield.</p>"#,
            r#"<pre><code>console.log("1");
setTimeout(() =&gt; console.log("2"), 0);
console.log("3");
// 1 3 2 — the timer callback runs after the current stack
</code></pre>"#,
            r#"<p>That ordering is the whole model in three lines. <code class="tp">setTimeout(..., 0)</code> does not mean «now»; it means «after the current synchronous work finishes and the timers phase comes around». A <code class="kw">while (true)</code> loop anywhere prevents that phase from ever happening.</p>"#,
            r#"<h3>Callbacks and the error-first convention</h3>"#,
            r#"<p>The oldest asynchronous API in Node passes an error as the first argument and the result as the second. It is a convention, not a language feature, and it is still everywhere in the standard library.</p>"#,
            r#"<pre><code>const fs = require("node:fs");

fs.readFile("notes.txt", "utf8", (err, text) =&gt; {
  if (err) {
    console.error("failed:", err.message);
    return;
  }
  console.log(text);
});
</code></pre>"#,
            r#"<p>Nesting several of these produces the «pyramid of doom»: each step indented one level deeper, error handling repeated at every level. Promises were invented to make the sequence flat and the errors catchable in one place.</p>"#,
            r#"<h3>Promises: a receipt for a future value</h3>"#,
            r#"<p>A promise is in one of three states: pending, fulfilled or rejected. Once settled it never changes. <code class="tp">.then</code> registers a handler for fulfillment, <code class="tp">.catch</code> for rejection, and both return a <i>new</i> promise, which is what makes chaining work.</p>"#,
            r#"<pre><code>function loadUser(id) {
  return new Promise((resolve, reject) =&gt; {
    setTimeout(() =&gt; {
      if (id &lt;= 0) reject(new Error("bad id"));
      else resolve({ id, name: "Ferris" });
    }, 100);
  });
}

loadUser(1)
  .then((user) =&gt; user.name)
  .then((name) =&gt; console.log(name))
  .catch((err) =&gt; console.error(err.message))
  .finally(() =&gt; console.log("done"));
</code></pre>"#,
            r#"<p>An error thrown inside a <code class="tp">then</code> automatically rejects the next promise in the chain, so a single <code class="tp">catch</code> at the end handles every step. <code class="tp">finally</code> runs on both paths and passes the value through untouched.</p>"#,
            r#"<h3>async and await</h3>"#,
            r#"<p><code class="kw">async</code> wraps the return value in a promise; <code class="kw">await</code> pauses the function until that promise settles, without blocking the thread. Inside an async function you can use ordinary <code class="kw">try</code>/<code class="kw">catch</code> — that is the entire reason the syntax exists.</p>"#,
            r#"<pre><code>async function show(id) {
  try {
    const user = await loadUser(id);
    console.log(user.name);
  } catch (err) {
    console.error("failed:", err.message);
  } finally {
    console.log("done");
  }
}
</code></pre>"#,
            r#"<p>The trap is accidental sequencing. Two independent awaits run one after the other, doubling the wall-clock time for no reason. Start both, then await both.</p>"#,
            r#"<pre><code>// slow: 200 ms
const user = await loadUser(1);
const bag = await loadBag(1);

// fast: ~100 ms
const [u, b] = await Promise.all([loadUser(1), loadBag(1)]);
</code></pre>"#,
            r#"<h3>The combinators</h3>"#,
            r#"<p><code class="tp">Promise.all</code> waits for all and rejects on the first failure. <code class="tp">allSettled</code> waits for all and never rejects, returning statuses. <code class="tp">race</code> settles with the first settled promise — the classic timeout trick. <code class="tp">any</code> resolves with the first success and rejects only if all fail.</p>"#,
            r#"<pre><code>const results = await Promise.allSettled([loadUser(1), loadUser(-1)]);
// [{status:"fulfilled",...}, {status:"rejected",...}]

const timeout = new Promise((_, reject) =&gt;
  setTimeout(() =&gt; reject(new Error("timeout")), 500));
const user = await Promise.race([loadUser(1), timeout]);
</code></pre>"#,
            r#"<h3>Microtasks and macrotasks</h3>"#,
            r#"<p>Promise callbacks and <code class="tp">queueMicrotask</code> go into the microtask queue, which is drained completely after every macrotask (timers, I/O). That is why a resolved promise runs before a <code class="tp">setTimeout(..., 0)</code> scheduled earlier, and why an infinite chain of microtasks can starve timers.</p>"#,
            r#"<pre><code>setTimeout(() =&gt; console.log("timeout"), 0);
Promise.resolve().then(() =&gt; console.log("promise"));
console.log("sync");
// sync, promise, timeout
</code></pre>"#,
            r#"<p>Understanding this ordering is not academic: it explains why state updates seem to lag, why a <code class="tp">finally</code> runs before a timer, and why a recursive promise chain can freeze a process just as effectively as a busy loop.</p>"#,
            r#"<h3>Timers and fetch</h3>"#,
            r#"<p><code class="tp">setTimeout</code> schedules a callback after a minimum delay; <code class="tp">setInterval</code> repeats it; <code class="tp">setImmediate</code> runs after the current poll phase. All three return handles you can clear. None of them is precise — the operating system and the event loop decide when the callback actually runs.</p>"#,
            r#"<pre><code>const id = setInterval(() =&gt; console.log("tick"), 1000);
setTimeout(() =&gt; clearInterval(id), 3500);

const res = await fetch("https://example.com/data.json");
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const data = await res.json();
</code></pre>"#,
            r#"<p>Note the explicit <code class="tp">res.ok</code> check: <code class="tp">fetch</code> rejects on network failure, not on HTTP error statuses. A 404 resolves happily and hands you a response whose body is probably an error page. Checking <code class="tp">ok</code> is not defensive paranoia; it is the contract.</p>"#,
            r#"<p>The mental model to keep: one thread, a stack, two queues and a loop that never sleeps. Every asynchronous bug — a missing <code class="kw">await</code>, a forgotten <code class="tp">return</code> inside <code class="tp">then</code>, an unhandled rejection — is easier to find once you can picture which queue the work is sitting in.</p>"#,
        ],
    },
    Article {
        chapter_id: "async",
        lang: "ru",
        title: "Приливы асинхронности: промисы, async/await и Event Loop",
        paragraphs: &[
            r#"<p>Node.js выполняет ваш JavaScript в одном потоке. Это звучит как ограничение, пока не поймёшь, что оно даёт: никаких блокировок, никаких гонок данных в обычном коде и модель программирования, где ожидание сети почти ничего не стоит. Цена — всё асинхронное приходится выражать явно: колбэками, промисами или <code class="kw">async</code>/<code class="kw">await</code>.</p>"#,
            r#"<h3>Один поток, один цикл</h3>"#,
            r#"<p>V8 выполняет код на стеке вызовов. Когда стек пуст, Event Loop берёт следующую задачу из очереди и запускает её. Ввод-вывод передаётся libuv, который использует уведомления готовности самой ОС; когда данные пришли, колбэк ставится в очередь. Ничто в программе не блокируется на сокете — если только ты не написал синхронный цикл, который отказывается уступать.</p>"#,
            r#"<pre><code>console.log("1");
setTimeout(() =&gt; console.log("2"), 0);
console.log("3");
// 1 3 2 — колбэк таймера выполняется после текущего стека
</code></pre>"#,
            r#"<p>Этот порядок — вся модель в трёх строках. <code class="tp">setTimeout(..., 0)</code> не значит «сейчас»; он значит «когда текущая синхронная работа закончится и дойдёт до фазы таймеров». Любой <code class="kw">while (true)</code> где угодно не даст этой фазе наступить.</p>"#,
            r#"<h3>Колбэки и соглашение «ошибка первая»</h3>"#,
            r#"<p>Древнейший асинхронный API Node передаёт ошибку первым аргументом, а результат вторым. Это соглашение, а не возможность языка, и оно до сих пор повсюду в стандартной библиотеке.</p>"#,
            r#"<pre><code>const fs = require("node:fs");

fs.readFile("notes.txt", "utf8", (err, text) =&gt; {
  if (err) {
    console.error("failed:", err.message);
    return;
  }
  console.log(text);
});
</code></pre>"#,
            r#"<p>Вложение нескольких таких вызовов даёт «пирамиду судьбы»: каждый шаг сдвинут на уровень глубже, обработка ошибок повторяется на каждом уровне. Промисы придумали, чтобы сделать последовательность плоской, а ошибки ловить в одном месте.</p>"#,
            r#"<h3>Промисы: квитанция на будущее значение</h3>"#,
            r#"<p>Промис находится в одном из трёх состояний: ожидание, исполнен, отклонён. Разрешившись, он не меняется. <code class="tp">.then</code> регистрирует обработчик исполнения, <code class="tp">.catch</code> — отказа, и оба возвращают <i>новый</i> промис, что и делает цепочки возможными.</p>"#,
            r#"<pre><code>function loadUser(id) {
  return new Promise((resolve, reject) =&gt; {
    setTimeout(() =&gt; {
      if (id &lt;= 0) reject(new Error("bad id"));
      else resolve({ id, name: "Ferris" });
    }, 100);
  });
}

loadUser(1)
  .then((user) =&gt; user.name)
  .then((name) =&gt; console.log(name))
  .catch((err) =&gt; console.error(err.message))
  .finally(() =&gt; console.log("done"));
</code></pre>"#,
            r#"<p>Ошибка, брошенная внутри <code class="tp">then</code>, автоматически отклоняет следующий промис в цепочке, поэтому один <code class="tp">catch</code> в конце обрабатывает каждый шаг. <code class="tp">finally</code> выполняется на обоих путях и пропускает значение дальше нетронутым.</p>"#,
            r#"<h3>async и await</h3>"#,
            r#"<p><code class="kw">async</code> оборачивает возвращаемое значение в промис; <code class="kw">await</code> приостанавливает функцию до разрешения промиса, не блокируя поток. Внутри асинхронной функции можно использовать обычный <code class="kw">try</code>/<code class="kw">catch</code> — ради этого синтаксис и существует.</p>"#,
            r#"<pre><code>async function show(id) {
  try {
    const user = await loadUser(id);
    console.log(user.name);
  } catch (err) {
    console.error("failed:", err.message);
  } finally {
    console.log("done");
  }
}
</code></pre>"#,
            r#"<p>Ловушка — случайная последовательность. Два независимых await идут один за другим, удваивая время выполнения без причины. Запусти оба, потом дождись обоих.</p>"#,
            r#"<pre><code>// медленно: 200 мс
const user = await loadUser(1);
const bag = await loadBag(1);

// быстро: ~100 мс
const [u, b] = await Promise.all([loadUser(1), loadBag(1)]);
</code></pre>"#,
            r#"<h3>Комбинаторы</h3>"#,
            r#"<p><code class="tp">Promise.all</code> ждёт всех и отклоняется при первом сбое. <code class="tp">allSettled</code> ждёт всех и никогда не отклоняется, возвращая статусы. <code class="tp">race</code> завершается первым завершившимся промисом — классический трюк с таймаутом. <code class="tp">any</code> разрешается первым успехом и отклоняется, только если провалились все.</p>"#,
            r#"<pre><code>const results = await Promise.allSettled([loadUser(1), loadUser(-1)]);
// [{status:"fulfilled",...}, {status:"rejected",...}]

const timeout = new Promise((_, reject) =&gt;
  setTimeout(() =&gt; reject(new Error("timeout")), 500));
const user = await Promise.race([loadUser(1), timeout]);
</code></pre>"#,
            r#"<h3>Микрозадачи и макрозадачи</h3>"#,
            r#"<p>Колбэки промисов и <code class="tp">queueMicrotask</code> попадают в очередь микрозадач, которая опустошается полностью после каждой макрозадачи (таймеры, ввод-вывод). Поэтому разрешённый промис выполняется раньше <code class="tp">setTimeout(..., 0)</code>, запланированного ранее, и поэтому бесконечная цепочка микрозадач может заморить таймеры.</p>"#,
            r#"<pre><code>setTimeout(() =&gt; console.log("timeout"), 0);
Promise.resolve().then(() =&gt; console.log("promise"));
console.log("sync");
// sync, promise, timeout
</code></pre>"#,
            r#"<p>Понимать этот порядок не академично: он объясняет, почему обновления состояния словно запаздывают, почему <code class="tp">finally</code> выполняется раньше таймера и почему рекурсивная цепочка промисов может заморозить процесс так же надёжно, как занятый цикл.</p>"#,
            r#"<h3>Таймеры и fetch</h3>"#,
            r#"<p><code class="tp">setTimeout</code> планирует колбэк после минимальной задержки; <code class="tp">setInterval</code> повторяет его; <code class="tp">setImmediate</code> выполняется после текущей фазы опроса. Все три возвращают хэндлы, которые можно очистить. Ни один не точен — когда колбэк действительно выполнится, решают ОС и Event Loop.</p>"#,
            r#"<pre><code>const id = setInterval(() =&gt; console.log("tick"), 1000);
setTimeout(() =&gt; clearInterval(id), 3500);

const res = await fetch("https://example.com/data.json");
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const data = await res.json();
</code></pre>"#,
            r#"<p>Обрати внимание на явную проверку <code class="tp">res.ok</code>: <code class="tp">fetch</code> отклоняется при сетевой ошибке, а не при HTTP-статусе ошибки. 404 разрешается счастливо и отдаёт ответ, тело которого, вероятно, страница ошибки. Проверка <code class="tp">ok</code> — не защитная паранойя, а контракт.</p>"#,
            r#"<p>Модель, которую стоит держать в голове: один поток, стек, две очереди и цикл, который никогда не спит. Любой асинхронный баг — забытый <code class="kw">await</code>, забытый <code class="tp">return</code> внутри <code class="tp">then</code>, необработанный отказ — искать легче, когда представляешь, в какой очереди сидит работа.</p>"#,
        ],
    },
    Article {
        chapter_id: "async",
        lang: "ko",
        title: "비동기의 물결: 프로미스, async/await, 이벤트 루프",
        paragraphs: &[
            r#"<p>Node.js는 JavaScript를 단일 스레드에서 실행합니다. 제약처럼 들리지만 무엇을 주는지 알면 달라져요. 잠금이 없고, 평범한 코드에 데이터 경쟁이 없고, 네트워크를 기다리는 비용이 거의 들지 않는 모델입니다. 대가는 모든 비동기를 명시적으로 표현해야 한다는 것 — 콜백, 프로미스, 또는 <code class="kw">async</code>/<code class="kw">await</code>로요.</p>"#,
            r#"<h3>하나의 스레드, 하나의 루프</h3>"#,
            r#"<p>V8은 콜 스택에서 코드를 실행합니다. 스택이 비면 이벤트 루프가 큐에서 다음 작업을 꺼내 실행해요. I/O는 libuv에 넘어가고, libuv는 운영체제의 준비 알림을 씁니다. 데이터가 도착하면 콜백이 큐에 들어갑니다. 프로그램의 어떤 부분도 소켓에서 블록되지 않아요. 양보하지 않는 동기 루프를 직접 쓰지 않는 한요.</p>"#,
            r#"<pre><code>console.log("1");
setTimeout(() =&gt; console.log("2"), 0);
console.log("3");
// 1 3 2 — 타이머 콜백은 현재 스택 이후에 실행
</code></pre>"#,
            r#"<p>이 순서가 세 줄로 표현된 전체 모델입니다. <code class="tp">setTimeout(..., 0)</code>은 '지금'이 아니라 '현재 동기 작업이 끝나고 타이머 단계가 돌아왔을 때'를 뜻해요. 어디든 <code class="kw">while (true)</code> 루프가 있으면 그 단계는 영원히 오지 않습니다.</p>"#,
            r#"<h3>콜백과 에러 우선 규약</h3>"#,
            r#"<p>Node의 가장 오래된 비동기 API는 오류를 첫 인자로, 결과를 두 번째로 넘깁니다. 언어 기능이 아니라 관례이고, 지금도 표준 라이브러리 곳곳에 있어요.</p>"#,
            r#"<pre><code>const fs = require("node:fs");

fs.readFile("notes.txt", "utf8", (err, text) =&gt; {
  if (err) {
    console.error("failed:", err.message);
    return;
  }
  console.log(text);
});
</code></pre>"#,
            r#"<p>이런 호출을 여러 개 중첩하면 '운명의 피라미드'가 됩니다. 단계마다 한 단계씩 더 들여쓰고, 오류 처리가 모든 층에서 반복되죠. 프로미스는 그 순서를 평평하게 만들고 오류를 한곳에서 잡기 위해 생겼습니다.</p>"#,
            r#"<h3>프로미스: 미래 값의 영수증</h3>"#,
            r#"<p>프로미스는 대기, 이행, 거부 중 하나의 상태입니다. 한 번 확정되면 바뀌지 않아요. <code class="tp">.then</code>은 이행 처리기를, <code class="tp">.catch</code>는 거부 처리기를 등록하고, 둘 다 <i>새</i> 프로미스를 돌려줍니다. 체이닝이 가능한 이유죠.</p>"#,
            r#"<pre><code>function loadUser(id) {
  return new Promise((resolve, reject) =&gt; {
    setTimeout(() =&gt; {
      if (id &lt;= 0) reject(new Error("bad id"));
      else resolve({ id, name: "Ferris" });
    }, 100);
  });
}

loadUser(1)
  .then((user) =&gt; user.name)
  .then((name) =&gt; console.log(name))
  .catch((err) =&gt; console.error(err.message))
  .finally(() =&gt; console.log("done"));
</code></pre>"#,
            r#"<p><code class="tp">then</code> 안에서 던진 오류는 체인의 다음 프로미스를 자동으로 거부하므로, 끝의 <code class="tp">catch</code> 하나가 모든 단계를 처리합니다. <code class="tp">finally</code>는 양쪽 경로에서 실행되고 값은 그대로 통과시켜요.</p>"#,
            r#"<h3>async와 await</h3>"#,
            r#"<p><code class="kw">async</code>는 반환값을 프로미스로 감싸고, <code class="kw">await</code>는 그 프로미스가 확정될 때까지 함수를 멈추되 스레드는 막지 않습니다. async 함수 안에서는 평범한 <code class="kw">try</code>/<code class="kw">catch</code>를 쓸 수 있어요. 이 문법이 존재하는 이유 전부입니다.</p>"#,
            r#"<pre><code>async function show(id) {
  try {
    const user = await loadUser(id);
    console.log(user.name);
  } catch (err) {
    console.error("failed:", err.message);
  } finally {
    console.log("done");
  }
}
</code></pre>"#,
            r#"<p>함정은 우발적 순차 실행입니다. 독립적인 두 await가 차례로 돌면 이유 없이 벽시계 시간이 두 배가 돼요. 둘을 시작하고 둘을 기다리세요.</p>"#,
            r#"<pre><code>// 느림: 200ms
const user = await loadUser(1);
const bag = await loadBag(1);

// 빠름: ~100ms
const [u, b] = await Promise.all([loadUser(1), loadBag(1)]);
</code></pre>"#,
            r#"<h3>조합기</h3>"#,
            r#"<p><code class="tp">Promise.all</code>은 모두를 기다리고 첫 실패에서 거부합니다. <code class="tp">allSettled</code>는 모두를 기다리고 절대 거부하지 않으며 상태를 돌려줘요. <code class="tp">race</code>는 가장 먼저 확정된 프로미스로 끝납니다. 타임아웃의 고전적인 요령이죠. <code class="tp">any</code>는 첫 성공으로 이행하고 모두 실패해야 거부합니다.</p>"#,
            r#"<pre><code>const results = await Promise.allSettled([loadUser(1), loadUser(-1)]);
// [{status:"fulfilled",...}, {status:"rejected",...}]

const timeout = new Promise((_, reject) =&gt;
  setTimeout(() =&gt; reject(new Error("timeout")), 500));
const user = await Promise.race([loadUser(1), timeout]);
</code></pre>"#,
            r#"<h3>마이크로태스크와 매크로태스크</h3>"#,
            r#"<p>프로미스 콜백과 <code class="tp">queueMicrotask</code>는 마이크로태스크 큐에 들어가고, 이 큐는 매크로태스크(타이머, I/O)마다 완전히 비워집니다. 그래서 이행된 프로미스가 먼저 예약된 <code class="tp">setTimeout(..., 0)</code>보다 먼저 실행되고, 끝없는 마이크로태스크 체인이 타이머를 굶길 수 있어요.</p>"#,
            r#"<pre><code>setTimeout(() =&gt; console.log("timeout"), 0);
Promise.resolve().then(() =&gt; console.log("promise"));
console.log("sync");
// sync, promise, timeout
</code></pre>"#,
            r#"<p>이 순서를 이해하는 것은 학문적이지 않습니다. 상태 업데이트가 늦어 보이는 이유, <code class="tp">finally</code>가 타이머보다 먼저 도는 이유, 재귀 프로미스 체인이 바쁜 루프만큼 프로세스를 얼릴 수 있는 이유를 설명해 줘요.</p>"#,
            r#"<h3>타이머와 fetch</h3>"#,
            r#"<p><code class="tp">setTimeout</code>은 최소 지연 후 콜백을 예약하고, <code class="tp">setInterval</code>은 반복하며, <code class="tp">setImmediate</code>는 현재 폴 단계 이후에 실행됩니다. 셋 다 취소할 수 있는 핸들을 돌려줘요. 어느 것도 정확하지 않습니다. 콜백이 실제로 언제 도는지는 운영체제와 이벤트 루프가 정해요.</p>"#,
            r#"<pre><code>const id = setInterval(() =&gt; console.log("tick"), 1000);
setTimeout(() =&gt; clearInterval(id), 3500);

const res = await fetch("https://example.com/data.json");
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const data = await res.json();
</code></pre>"#,
            r#"<p><code class="tp">res.ok</code> 검사에 주목하세요. <code class="tp">fetch</code>는 네트워크 실패에서 거부하고 HTTP 오류 상태에서는 거부하지 않습니다. 404는 기쁘게 이행되고, 본문이 아마 오류 페이지인 응답을 건네줘요. <code class="tp">ok</code> 검사는 방어적 편집증이 아니라 계약입니다.</p>"#,
            r#"<p>기억할 정신 모델은 이것입니다. 하나의 스레드, 스택, 두 개의 큐, 그리고 잠들지 않는 루프. 모든 비동기 버그 — 빠진 <code class="kw">await</code>, <code class="tp">then</code> 안의 빠진 <code class="tp">return</code>, 처리되지 않은 거부 — 는 작업이 어느 큐에 앉아 있는지 그릴 수 있으면 더 쉽게 찾힙니다.</p>"#,
        ],
    },
];
