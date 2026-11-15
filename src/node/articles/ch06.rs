//! Chapter 6 — The Package Bazaar (modules, npm, fs, process).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "modules",
        lang: "en",
        title: "The Package Bazaar: Modules, npm and the Process",
        paragraphs: &[
            r#"<p>A single JavaScript file stops being manageable somewhere around two hundred lines. Modules are the language's answer: each file gets its own scope, exposes exactly what it chooses, and imports what it needs by name. Node has two module systems living side by side, and knowing which one you are in prevents most of the confusing errors in this area.</p>"#,
            r#"<h3>A module is a file with a boundary</h3>"#,
            r#"<p>In CommonJS every file is wrapped in a function with five parameters: <code class="tp">exports</code>, <code class="tp">require</code>, <code class="tp">module</code>, <code class="tp">__filename</code> and <code class="tp">__dirname</code>. That wrapper is why top-level variables do not leak into other files. <code class="tp">module.exports</code> is the object the importer receives.</p>"#,
            r#"<pre><code>// bag.js
const coins = 10;
function add(n) { return coins + n; }

module.exports = { coins, add };

// app.js
const bag = require("./bag.js");
console.log(bag.add(5));      // 15
</code></pre>"#,
            r#"<p><code class="tp">require</code> resolves in a fixed order: core modules first (<code class="tp">"node:fs"</code>), then relative paths, then <code class="tp">node_modules</code> walking upwards. The resolved file is executed once and cached in <code class="tp">require.cache</code>; later requires return the same object. That caching is why a module-level counter is shared by every importer — sometimes useful, often a surprise.</p>"#,
            r#"<h3>CommonJS versus ESM</h3>"#,
            r#"<p>ES modules are the standard. They are static — imports are resolved before execution — which lets bundlers tree-shake and lets the engine detect mistakes early. CommonJS is dynamic: <code class="tp">require</code> is a function call and can happen anywhere.</p>"#,
            r#"<pre><code>// bag.mjs
export const coins = 10;
export function add(n) { return coins + n; }
export default function describe() { return "a bag"; }

// app.mjs
import describe, { coins, add } from "./bag.mjs";
console.log(describe(), add(5));
</code></pre>"#,
            r#"<p>Which one runs depends on the file extension (<code class="tp">.mjs</code> is always ESM, <code class="tp">.cjs</code> always CommonJS) and on <code class="tp">"type": "module"</code> in <code class="tp">package.json</code>. In ESM there is no <code class="tp">require</code>, no <code class="tp">__dirname</code> and no <code class="tp">__filename</code>; you derive them from <code class="tp">import.meta.url</code>. ESM also supports top-level <code class="kw">await</code>, which CommonJS never did.</p>"#,
            r#"<pre><code>import { fileURLToPath } from "node:url";
import path from "node:path";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const data = await readJson("./data.json");   // top-level await
</code></pre>"#,
            r#"<h3>npm and package.json</h3>"#,
            r#"<p>npm is three things at once: a registry, a command-line client and a manifest format. The manifest is the contract — it names the package, declares its entry point, its scripts and its dependencies. A lockfile pins the exact tree so two machines install the same bytes.</p>"#,
            r#"<pre><code>{
  "name": "ferris-garden",
  "version": "0.3.0",
  "type": "module",
  "main": "./src/index.js",
  "scripts": {
    "start": "node src/index.js",
    "test": "node --test"
  },
  "dependencies": { "express": "^4.19.0" },
  "devDependencies": { "eslint": "^9.0.0" }
}
</code></pre>"#,
            r#"<p><code class="tp">dependencies</code> are needed at runtime; <code class="tp">devDependencies</code> only while developing. The caret in <code class="tp">^4.19.0</code> allows minor updates but not a new major version — a compromise between «never update» and «break on Tuesday». <code class="tp">npm ci</code> installs exactly what the lockfile says and is the right command in CI.</p>"#,
            r#"<h3>path and fs</h3>"#,
            r#"<p>Never build paths with string concatenation. <code class="kw">path.join</code> normalises separators for the current platform, <code class="kw">path.resolve</code> produces an absolute path, and <code class="kw">path.parse</code> splits a path into its parts.</p>"#,
            r#"<pre><code>import path from "node:path";
import { readFile, writeFile } from "node:fs/promises";

const file = path.join("data", "bag.json");
const text = await readFile(file, "utf8");
await writeFile(file, JSON.stringify({ coins: 10 }, null, 2), "utf8");
</code></pre>"#,
            r#"<p>The <code class="tp">fs/promises</code> API returns promises, so it composes with <code class="kw">await</code> and <code class="tp">try</code>/<code class="tp">catch</code>. The callback API still exists and is not wrong — it is simply older. For files larger than memory, reach for streams instead of reading everything at once.</p>"#,
            r#"<pre><code>import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";

const lines = createInterface({
  input: createReadStream("huge.log"),
  crlfDelay: Infinity,
});

for await (const line of lines) {
  if (line.includes("ERROR")) console.log(line);
}
</code></pre>"#,
            r#"<h3>process: the program itself</h3>"#,
            r#"<p>The <code class="kw">process</code> object exposes the environment, the arguments, the working directory and the exit code. Configuration comes from environment variables; secrets never belong in the repository.</p>"#,
            r#"<pre><code>const port = Number(process.env.PORT ?? 3000);
const [, , ...args] = process.argv;      // skip node and the script path

if (args.includes("--verbose")) {
  console.log("verbose mode");
}

process.exitCode = 1;                     // graceful non-zero exit
</code></pre>"#,
            r#"<p>Prefer setting <code class="tp">process.exitCode</code> over calling <code class="tp">process.exit()</code>: the latter terminates immediately and can cut off pending writes to stdout. The process exits on its own once the event loop has nothing left to do.</p>"#,
            r#"<h3>JSON, the universal envelope</h3>"#,
            r#"<p>JSON is not JavaScript, even though it looks like it. Keys must be double-quoted, comments are illegal, and <code class="kw">undefined</code> and functions disappear silently during serialisation. Parse it defensively: a malformed file throws <code class="tp">SyntaxError</code>.</p>"#,
            r#"<pre><code>const text = await readFile("bag.json", "utf8");

let bag;
try {
  bag = JSON.parse(text);
} catch (err) {
  console.error("invalid JSON:", err.message);
  bag = { coins: 0 };
}
</code></pre>"#,
            r#"<p>For configuration files that humans edit, that try/catch is not optional — it is the difference between a helpful message and a stack trace at startup. For machine-written caches, a corrupt file usually means «rebuild it», which is a different recovery strategy entirely.</p>"#,
            r#"<p>The bazaar is open: modules keep the code partitioned, npm brings the world's packages, <code class="kw">fs</code> and <code class="kw">path</code> touch the disk safely, and <code class="kw">process</code> connects the program to its environment. A Node project that respects these four boundaries stays readable long after the first sprint.</p>"#,
        ],
    },
    Article {
        chapter_id: "modules",
        lang: "ru",
        title: "Базар пакетов: модули, npm и процесс",
        paragraphs: &[
            r#"<p>Один файл JavaScript перестаёт быть управляемым где-то на двухсотой строке. Модули — ответ языка: каждый файл получает собственную область, выставляет ровно то, что выбрал, и импортирует нужное по имени. В Node две модульные системы живут бок о бок, и понимание, в какой ты находишься, предотвращает большинство путаных ошибок в этой области.</p>"#,
            r#"<h3>Модуль — это файл с границей</h3>"#,
            r#"<p>В CommonJS каждый файл обёрнут в функцию с пятью параметрами: <code class="tp">exports</code>, <code class="tp">require</code>, <code class="tp">module</code>, <code class="tp">__filename</code> и <code class="tp">__dirname</code>. Эта обёртка — причина, по которой переменные верхнего уровня не протекают в другие файлы. <code class="tp">module.exports</code> — объект, который получает импортирующий.</p>"#,
            r#"<pre><code>// bag.js
const coins = 10;
function add(n) { return coins + n; }

module.exports = { coins, add };

// app.js
const bag = require("./bag.js");
console.log(bag.add(5));      // 15
</code></pre>"#,
            r#"<p><code class="tp">require</code> разрешается в фиксированном порядке: сначала ядро (<code class="tp">"node:fs"</code>), затем относительные пути, затем <code class="tp">node_modules</code> вверх по дереву. Найденный файл выполняется один раз и кэшируется в <code class="tp">require.cache</code>; последующие require возвращают тот же объект. Поэтому счётчик уровня модуля общий для всех импортёров — иногда полезно, часто неожиданно.</p>"#,
            r#"<h3>CommonJS против ESM</h3>"#,
            r#"<p>ES-модули — стандарт. Они статические: импорты разрешаются до выполнения, что позволяет сборщикам трясти дерево, а движку — рано замечать ошибки. CommonJS динамичен: <code class="tp">require</code> — вызов функции, он может быть где угодно.</p>"#,
            r#"<pre><code>// bag.mjs
export const coins = 10;
export function add(n) { return coins + n; }
export default function describe() { return "a bag"; }

// app.mjs
import describe, { coins, add } from "./bag.mjs";
console.log(describe(), add(5));
</code></pre>"#,
            r#"<p>Какая система запустится, зависит от расширения (<code class="tp">.mjs</code> — всегда ESM, <code class="tp">.cjs</code> — всегда CommonJS) и от <code class="tp">"type": "module"</code> в <code class="tp">package.json</code>. В ESM нет <code class="tp">require</code>, нет <code class="tp">__dirname</code> и <code class="tp">__filename</code>; их получают из <code class="tp">import.meta.url</code>. ESM ещё и поддерживает <code class="kw">await</code> верхнего уровня, чего CommonJS никогда не умел.</p>"#,
            r#"<pre><code>import { fileURLToPath } from "node:url";
import path from "node:path";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const data = await readJson("./data.json");   // await верхнего уровня
</code></pre>"#,
            r#"<h3>npm и package.json</h3>"#,
            r#"<p>npm — это три вещи сразу: реестр, клиент командной строки и формат манифеста. Манифест и есть контракт: он называет пакет, объявляет точку входа, скрипты и зависимости. Lockfile фиксирует точное дерево, чтобы две машины поставили одни и те же байты.</p>"#,
            r#"<pre><code>{
  "name": "ferris-garden",
  "version": "0.3.0",
  "type": "module",
  "main": "./src/index.js",
  "scripts": {
    "start": "node src/index.js",
    "test": "node --test"
  },
  "dependencies": { "express": "^4.19.0" },
  "devDependencies": { "eslint": "^9.0.0" }
}
</code></pre>"#,
            r#"<p><code class="tp">dependencies</code> нужны во время выполнения; <code class="tp">devDependencies</code> — только при разработке. Каретка в <code class="tp">^4.19.0</code> разрешает минорные обновления, но не новый мажор — компромисс между «никогда не обновлять» и «сломаться во вторник». <code class="tp">npm ci</code> ставит ровно то, что в lockfile, и это правильная команда в CI.</p>"#,
            r#"<h3>path и fs</h3>"#,
            r#"<p>Никогда не собирай пути конкатенацией строк. <code class="kw">path.join</code> нормализует разделители под текущую платформу, <code class="kw">path.resolve</code> даёт абсолютный путь, <code class="kw">path.parse</code> разбирает путь на части.</p>"#,
            r#"<pre><code>import path from "node:path";
import { readFile, writeFile } from "node:fs/promises";

const file = path.join("data", "bag.json");
const text = await readFile(file, "utf8");
await writeFile(file, JSON.stringify({ coins: 10 }, null, 2), "utf8");
</code></pre>"#,
            r#"<p>API <code class="tp">fs/promises</code> возвращает промисы, поэтому сочетается с <code class="kw">await</code> и <code class="tp">try</code>/<code class="tp">catch</code>. Колбэк-API всё ещё существует и не неправилен — он просто старше. Для файлов больше памяти бери потоки, а не читай всё сразу.</p>"#,
            r#"<pre><code>import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";

const lines = createInterface({
  input: createReadStream("huge.log"),
  crlfDelay: Infinity,
});

for await (const line of lines) {
  if (line.includes("ERROR")) console.log(line);
}
</code></pre>"#,
            r#"<h3>process: сама программа</h3>"#,
            r#"<p>Объект <code class="kw">process</code> показывает окружение, аргументы, рабочий каталог и код выхода. Конфигурация приходит из переменных окружения; секретам не место в репозитории.</p>"#,
            r#"<pre><code>const port = Number(process.env.PORT ?? 3000);
const [, , ...args] = process.argv;      // пропускаем node и путь к скрипту

if (args.includes("--verbose")) {
  console.log("verbose mode");
}

process.exitCode = 1;                     // мягкий ненулевой выход
</code></pre>"#,
            r#"<p>Предпочитай устанавливать <code class="tp">process.exitCode</code>, а не вызывать <code class="tp">process.exit()</code>: второй завершает немедленно и может обрезать незавершённую запись в stdout. Процесс завершится сам, когда в Event Loop не останется работы.</p>"#,
            r#"<h3>JSON, универсальный конверт</h3>"#,
            r#"<p>JSON — не JavaScript, хотя выглядит похоже. Ключи обязаны быть в двойных кавычках, комментарии запрещены, а <code class="kw">undefined</code> и функции молча исчезают при сериализации. Разбирай его защитно: битый файл бросает <code class="tp">SyntaxError</code>.</p>"#,
            r#"<pre><code>const text = await readFile("bag.json", "utf8");

let bag;
try {
  bag = JSON.parse(text);
} catch (err) {
  console.error("invalid JSON:", err.message);
  bag = { coins: 0 };
}
</code></pre>"#,
            r#"<p>Для конфигурационных файлов, которые правят люди, этот try/catch не опционален — это разница между полезным сообщением и стектрейсом при запуске. Для машинных кэшей битый файл обычно значит «пересобери его», а это совсем другая стратегия восстановления.</p>"#,
            r#"<p>Базар открыт: модули держат код разделённым, npm приносит пакеты мира, <code class="kw">fs</code> и <code class="kw">path</code> безопасно трогают диск, а <code class="kw">process</code> соединяет программу со средой. Проект на Node, уважающий эти четыре границы, остаётся читаемым надолго после первого спринта.</p>"#,
        ],
    },
    Article {
        chapter_id: "modules",
        lang: "ko",
        title: "패키지 시장: 모듈, npm, 프로세스",
        paragraphs: &[
            r#"<p>JavaScript 파일 하나는 200줄 근처에서 관리 불가능해집니다. 모듈이 언어의 답이에요. 각 파일은 자기 스코프를 갖고, 선택한 것만 노출하고, 필요한 것을 이름으로 가져옵니다. Node에는 두 모듈 시스템이 나란히 살고 있고, 지금 어느 쪽에 있는지 아는 것만으로 이 영역의 혼란스러운 오류 대부분을 막을 수 있어요.</p>"#,
            r#"<h3>모듈은 경계가 있는 파일이다</h3>"#,
            r#"<p>CommonJS에서 모든 파일은 다섯 매개변수를 가진 함수로 감싸입니다. <code class="tp">exports</code>, <code class="tp">require</code>, <code class="tp">module</code>, <code class="tp">__filename</code>, <code class="tp">__dirname</code>이죠. 이 래퍼 덕분에 최상위 변수가 다른 파일로 새지 않습니다. <code class="tp">module.exports</code>가 가져오는 쪽이 받는 객체예요.</p>"#,
            r#"<pre><code>// bag.js
const coins = 10;
function add(n) { return coins + n; }

module.exports = { coins, add };

// app.js
const bag = require("./bag.js");
console.log(bag.add(5));      // 15
</code></pre>"#,
            r#"<p><code class="tp">require</code>는 정해진 순서로 해석합니다. 코어 모듈(<code class="tp">"node:fs"</code>), 상대 경로, 그다음 위로 올라가며 <code class="tp">node_modules</code>입니다. 찾은 파일은 한 번 실행되고 <code class="tp">require.cache</code>에 캐시되며, 이후 require는 같은 객체를 돌려줘요. 모듈 수준 카운터가 모든 임포터에게 공유되는 이유입니다. 때로 유용하고 자주 놀랍죠.</p>"#,
            r#"<h3>CommonJS와 ESM</h3>"#,
            r#"<p>ES 모듈이 표준입니다. 정적이라 임포트가 실행 전에 해석되고, 그래서 번들러가 트리 셰이킹을 하고 엔진이 실수를 일찍 잡아냅니다. CommonJS는 동적이에요. <code class="tp">require</code>는 함수 호출이라 어디에나 올 수 있습니다.</p>"#,
            r#"<pre><code>// bag.mjs
export const coins = 10;
export function add(n) { return coins + n; }
export default function describe() { return "a bag"; }

// app.mjs
import describe, { coins, add } from "./bag.mjs";
console.log(describe(), add(5));
</code></pre>"#,
            r#"<p>어느 쪽이 실행되는지는 확장자(<code class="tp">.mjs</code>는 항상 ESM, <code class="tp">.cjs</code>는 항상 CommonJS)와 <code class="tp">package.json</code>의 <code class="tp">"type": "module"</code>에 달려 있어요. ESM에는 <code class="tp">require</code>도, <code class="tp">__dirname</code>도, <code class="tp">__filename</code>도 없습니다. <code class="tp">import.meta.url</code>에서 구해야 하죠. ESM은 최상위 <code class="kw">await</code>도 지원하는데, CommonJS는 결코 못 했습니다.</p>"#,
            r#"<pre><code>import { fileURLToPath } from "node:url";
import path from "node:path";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const data = await readJson("./data.json");   // 최상위 await
</code></pre>"#,
            r#"<h3>npm과 package.json</h3>"#,
            r#"<p>npm은 세 가지입니다. 레지스트리, 명령줄 클라이언트, 매니페스트 형식이에요. 매니페스트가 계약입니다. 패키지 이름, 진입점, 스크립트, 의존성을 선언하죠. Lockfile은 정확한 트리를 고정해 두 기계가 같은 바이트를 설치하게 합니다.</p>"#,
            r#"<pre><code>{
  "name": "ferris-garden",
  "version": "0.3.0",
  "type": "module",
  "main": "./src/index.js",
  "scripts": {
    "start": "node src/index.js",
    "test": "node --test"
  },
  "dependencies": { "express": "^4.19.0" },
  "devDependencies": { "eslint": "^9.0.0" }
}
</code></pre>"#,
            r#"<p><code class="tp">dependencies</code>는 런타임에 필요하고, <code class="tp">devDependencies</code>는 개발 중에만 필요합니다. <code class="tp">^4.19.0</code>의 캐럿은 마이너 업데이트를 허용하되 새 메이저는 막아요. '절대 업데이트하지 않기'와 '화요일에 깨지기' 사이의 타협이죠. <code class="tp">npm ci</code>는 lockfile 그대로 설치하며 CI에서 올바른 명령입니다.</p>"#,
            r#"<h3>path와 fs</h3>"#,
            r#"<p>경로를 문자열 연결로 만들지 마세요. <code class="kw">path.join</code>은 현재 플랫폼에 맞게 구분자를 정규화하고, <code class="kw">path.resolve</code>는 절대 경로를 만들고, <code class="kw">path.parse</code>는 경로를 조각으로 나눕니다.</p>"#,
            r#"<pre><code>import path from "node:path";
import { readFile, writeFile } from "node:fs/promises";

const file = path.join("data", "bag.json");
const text = await readFile(file, "utf8");
await writeFile(file, JSON.stringify({ coins: 10 }, null, 2), "utf8");
</code></pre>"#,
            r#"<p><code class="tp">fs/promises</code> API는 프로미스를 돌려주므로 <code class="kw">await</code>, <code class="tp">try</code>/<code class="tp">catch</code>와 잘 맞습니다. 콜백 API도 여전히 있고 틀리지 않았어요. 다만 더 오래됐을 뿐입니다. 메모리보다 큰 파일에는 전부 읽지 말고 스트림을 쓰세요.</p>"#,
            r#"<pre><code>import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";

const lines = createInterface({
  input: createReadStream("huge.log"),
  crlfDelay: Infinity,
});

for await (const line of lines) {
  if (line.includes("ERROR")) console.log(line);
}
</code></pre>"#,
            r#"<h3>process: 프로그램 그 자체</h3>"#,
            r#"<p><code class="kw">process</code> 객체는 환경, 인자, 작업 디렉터리, 종료 코드를 노출합니다. 설정은 환경 변수에서 오고, 비밀은 저장소에 두지 않아요.</p>"#,
            r#"<pre><code>const port = Number(process.env.PORT ?? 3000);
const [, , ...args] = process.argv;      // node와 스크립트 경로를 건너뜀

if (args.includes("--verbose")) {
  console.log("verbose mode");
}

process.exitCode = 1;                     // 부드러운 0 아닌 종료
</code></pre>"#,
            r#"<p><code class="tp">process.exit()</code>를 부르기보다 <code class="tp">process.exitCode</code>를 설정하는 편이 좋습니다. 전자는 즉시 종료해서 대기 중인 stdout 쓰기를 잘라낼 수 있어요. 이벤트 루프에 할 일이 없어지면 프로세스는 스스로 종료됩니다.</p>"#,
            r#"<h3>JSON, 보편적인 봉투</h3>"#,
            r#"<p>JSON은 JavaScript가 아닙니다. 비슷하게 생겼을 뿐이죠. 키는 큰따옴표여야 하고, 주석은 불법이며, <code class="kw">undefined</code>와 함수는 직렬화에서 조용히 사라집니다. 방어적으로 파싱하세요. 잘못된 파일은 <code class="tp">SyntaxError</code>를 던집니다.</p>"#,
            r#"<pre><code>const text = await readFile("bag.json", "utf8");

let bag;
try {
  bag = JSON.parse(text);
} catch (err) {
  console.error("invalid JSON:", err.message);
  bag = { coins: 0 };
}
</code></pre>"#,
            r#"<p>사람이 편집하는 설정 파일에서 이 try/catch는 선택이 아닙니다. 도움이 되는 메시지와 시작 시점의 스택 트레이스 사이의 차이예요. 기계가 쓰는 캐시라면 손상된 파일은 대개 '다시 만들라'는 뜻이고, 그것은 전혀 다른 복구 전략입니다.</p>"#,
            r#"<p>시장이 열렸습니다. 모듈은 코드를 분할하고, npm은 세상의 패키지를 가져오고, <code class="kw">fs</code>와 <code class="kw">path</code>는 디스크를 안전하게 만지고, <code class="kw">process</code>는 프로그램을 환경과 연결합니다. 이 네 경계를 존중하는 Node 프로젝트는 첫 스프린트가 한참 지나도 읽을 만하게 남습니다.</p>"#,
        ],
    },
];
