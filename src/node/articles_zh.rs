//! Chinese (Simplified) editions of the Node.js Codex articles.

use crate::node::articles::Article;

pub const ZH_BASICS: Article = Article {
    chapter_id: "basics",
    lang: "zh",
    title: "控制台与基础：let、const 与值",
    paragraphs: &[
        r#"<p>Node.js 不是一个新语言，而是一个<b>运行时</b>：它把 Chrome 的 V8 引擎从浏览器里拿出来，配上文件系统、网络、进程这些「浏览器不给你」的能力。所以你写的仍然是 JavaScript——同一套语法、同一套类型系统、同一套怪癖。区别在于它现在能读写磁盘、能监听端口、能活到你把进程杀掉为止。</p>"#,
        r#"<h3>运行时，而不是框架</h3>"#,
        r#"<p>这一点值得先说清楚，因为它解释了 Node 的很多设计。浏览器里的 JavaScript 有一个全局对象叫 <code class="tp">window</code>，还有一个 <code class="tp">document</code>；Node 里没有这两个，取而代之的是 <code class="tp">globalThis</code> 和一批模块：<code class="tp">fs</code>、<code class="tp">path</code>、<code class="tp">http</code>、<code class="tp">process</code>。任何依赖 <code class="tp">document</code> 的代码在 Node 里都会立刻报错。</p>"#,
        r#"<pre><code>// hello.js
console.log("Hello, Ferris!");
console.log(process.version);
console.log(process.platform);
</code></pre>"#,
        r#"<p>用 <code class="tp">node hello.js</code> 运行。注意 <code class="tp">console.log</code> 在这里写的是<b>标准输出</b>，不是浏览器的开发者控制台——两者同名，行为相似，但去向不同。这也是为什么 Node 程序可以用管道接到别的命令上。</p>"#,
        r#"<h3>let 与 const，以及不该再用的 var</h3>"#,
        r#"<p><code class="kw">let</code> 声明可重新赋值的变量，<code class="kw">const</code> 声明不可重新赋值的绑定。<code class="kw">var</code> 是 ES5 时代的遗留：它函数作用域、会变量提升、允许重复声明，这三个特性组合起来制造了大量 bug。现代代码里不该再出现 <code class="kw">var</code>。</p>"#,
        r#"<pre><code>let energy = 100;
energy = 90;              // 可以

const name = "Ferris";
name = "Bot";             // TypeError: Assignment to constant variable

const list = [1, 2];
list.push(3);             // 完全可以！
console.log(list);        // [1, 2, 3]
</code></pre>"#,
        r#"<p>最后两行是关键：<code class="kw">const</code> 锁住的是<b>绑定</b>，不是<b>值</b>。你不能让 <code class="tp">list</code> 指向另一个数组，但你可以随意修改那个数组的内容。需要真正不可变，得用 <code class="tp">Object.freeze()</code>（而且它只冻结一层）。</p>"#,
        r#"<h3>七种原始类型，一个对象类型</h3>"#,
        r#"<p>JavaScript 的类型很少：<code class="tp">string</code>、<code class="tp">number</code>、<code class="tp">boolean</code>、<code class="tp">undefined</code>、<code class="tp">null</code>、<code class="tp">symbol</code>、<code class="tp">bigint</code> 是原始值，其余一切都是 <code class="tp">object</code>（包括数组和函数）。原始值按值传递，对象按引用传递。</p>"#,
        r#"<pre><code>console.log(typeof "hi");        // string
console.log(typeof 42);          // number
console.log(typeof true);        // boolean
console.log(typeof undefined);   // undefined
console.log(typeof null);        // object  ← 历史遗留的 bug
console.log(typeof []);          // object  ← 数组也是对象
console.log(typeof function(){});// function
</code></pre>"#,
        r#"<p><code class="tp">typeof null === "object"</code> 是 1995 年第一个版本就存在的错误，因为修它会破坏太多既有代码，所以永远留着了。要判断 <code class="tp">null</code>，用 <code class="tp">value === null</code>。要判断数组，用 <code class="tp">Array.isArray(value)</code>，别用 <code class="tp">typeof</code>。</p>"#,
        r#"<h3>数字只有一种</h3>"#,
        r#"<p>JavaScript 没有整数类型和浮点类型之分——所有数字都是 64 位 IEEE-754 双精度浮点数。这带来两个后果：一是 <code class="tp">0.1 + 0.2 !== 0.3</code>，二是安全整数上限是 2^53 - 1。要精确的十进制运算得用库，要超大整数得用 <code class="tp">BigInt</code>。</p>"#,
        r#"<pre><code>console.log(0.1 + 0.2);          // 0.30000000000000004
console.log(0.1 + 0.2 === 0.3);  // false

console.log(7 / 2);              // 3.5
console.log(Math.floor(7 / 2));  // 3
console.log(7 % 2);              // 1

console.log(parseInt("42px"));   // 42
console.log(Number("42px"));     // NaN
console.log(Number.isNaN(NaN));  // true
</code></pre>"#,
        r#"<p><code class="tp">parseInt</code> 会从左往右读到第一个非数字字符就停，所以 <code class="tp">"42px"</code> 得到 <code class="tp">42</code>；<code class="tp">Number()</code> 要求整串都是合法数字，否则得到 <code class="tp">NaN</code>。选哪个取决于你想宽容还是严格。另外 <code class="tp">NaN === NaN</code> 是 <code class="kw">false</code>，判断它必须用 <code class="tp">Number.isNaN()</code>。</p>"#,
        r#"<h3>模板字符串</h3>"#,
        r#"<p>反引号包围的字符串可以跨行、可以插值、可以嵌套。插值写在 <code class="tp">${}</code> 里，里面可以是任意表达式。它比 <code class="tp">+</code> 拼接清楚得多，因为没有引号与加号的视觉噪音。</p>"#,
        r#"<pre><code>const name = "Ferris";
const power = 42;

console.log(`${name} 的力量是 ${power}`);
console.log(`两倍是 ${power * 2}`);

const multi = `第一行
第二行`;
console.log(multi);
</code></pre>"#,
        r#"<p>跨行能力有个副作用：缩进会被保留。写在函数里、缩进四格的多行模板字符串，每一行都会带上那四个空格。用 <code class="tp">.trim()</code> 或把内容顶格写，都能解决。</p>"#,
        r#"<h3>null、undefined 与真值</h3>"#,
        r#"<p><code class="tp">undefined</code> 是「还没赋值」，<code class="tp">null</code> 是「明确地没有值」。语言自己产生的空缺是 <code class="tp">undefined</code>（未定义的变量、缺失的属性、没有 <code class="kw">return</code> 的函数）；<code class="tp">null</code> 必须由你亲手写出来。两者都是假值。</p>"#,
        r#"<pre><code>let a;
console.log(a);                  // undefined

const obj = {};
console.log(obj.missing);        // undefined

console.log(Boolean(0));         // false
console.log(Boolean(""));        // false
console.log(Boolean("0"));       // true  ← 非空字符串
console.log(Boolean([]));        // true  ← 空数组也是真！
console.log(Boolean({}));        // true
</code></pre>"#,
        r#"<p>最后两行是 JavaScript 最反直觉的地方之一：空数组和空对象都是<b>真值</b>。所以 <code class="kw">if (arr)</code> 永远成立，哪怕数组是空的；要判断「有没有元素」，必须写 <code class="tp">arr.length &gt; 0</code>。这个坑每年都在制造 bug。</p>"#,
        r#"<h3>永远用严格相等</h3>"#,
        r#"<p><code class="tp">==</code> 会做类型转换，<code class="tp">===</code> 不会。转换规则复杂到没有人能完整记住：<code class="tp">"" == 0</code> 是 <code class="kw">true</code>，<code class="tp">null == undefined</code> 是 <code class="kw">true</code>，<code class="tp">[] == false</code> 也是 <code class="kw">true</code>。用 <code class="tp">===</code>，把类型问题暴露在它发生的地方。</p>"#,
        r#"<pre><code>console.log(1 == "1");    // true   ← 偷偷转换
console.log(1 === "1");   // false  ← 类型不同

console.log(null == undefined);    // true
console.log(null === undefined);   // false

console.log(NaN === NaN);          // false
</code></pre>"#,
        r#"<p>唯一的例外是 <code class="tp">x == null</code>，它同时匹配 <code class="tp">null</code> 和 <code class="tp">undefined</code>，在某些代码库里被当作简写使用。除此之外，请一律用 <code class="tp">===</code>。</p>"#,
        r#"<p>这一章的工具不多，但每一条都会在后面反复出现：<code class="kw">const</code> 优先、<code class="kw">===</code> 优先、判断数组用 <code class="tp">Array.isArray</code>、判断空用长度而不是真值。下一章让程序开始做选择与重复。</p>"#,
    ],
};

pub const ZH_FLOW: Article = Article {
    chapter_id: "flow",
    lang: "zh",
    title: "岔路与循环：条件、分支与迭代",
    paragraphs: &[
        r#"<p>JavaScript 的控制流语法借自 C，但经过二十多年演化，长出了几个自己的形状：块级作用域、标签跳转、<code class="kw">for...of</code>、以及一套容易被误用的真假判断。这一章把它们理清楚。</p>"#,
        r#"<h3>if / else if / else</h3>"#,
        r#"<p>条件写在圆括号里，代码块用花括号。和 Python 不同，缩进在这里没有语义，花括号才决定结构。单行可以省略花括号，但<b>不要</b>省——加一行代码时忘了补括号是经典事故。</p>"#,
        r#"<pre><code>const energy = 42;

if (energy &gt; 80) {
  console.log("状态：充沛");
} else if (energy &gt; 30) {
  console.log("状态：尚可");
} else {
  console.log("状态：疲惫");
}
</code></pre>"#,
        r#"<p>比较用 <code class="tp">&gt;</code>、<code class="tp">&lt;</code>、<code class="tp">&gt;=</code>、<code class="tp">&lt;=</code>、<code class="tp">===</code>、<code class="tp">!==</code>。JavaScript <b>没有</b>链式比较：<code class="tp">0 &lt; x &lt; 10</code> 是合法的，但它先算 <code class="tp">0 &lt; x</code> 得到布尔值，再拿布尔值和 10 比较，结果永远是 <code class="kw">true</code>。要写成 <code class="tp">x &gt; 0 &amp;&amp; x &lt; 10</code>。</p>"#,
        r#"<h3>三元表达式与短路</h3>"#,
        r#"<p>三元运算符 <code class="tp">cond ? a : b</code> 是表达式，可以出现在任何需要值的地方。它适合「二选一」的简单情形；嵌套三层就该改成 <code class="kw">if</code> 或查表了。</p>"#,
        r#"<pre><code>const score = 72;
const label = score &gt;= 60 ? "通过" : "未通过";
console.log(label);                       // 通过

const name = inputName || "匿名";
const safe = inputName ?? "匿名";
</code></pre>"#,
        r#"<p><code class="tp">||</code> 在左值为假时返回右值，所以 <code class="tp">0</code> 和 <code class="tp">""</code> 都会被替换掉。<code class="tp">??</code>（空值合并，ES2020）只在左值为 <code class="tp">null</code> 或 <code class="tp">undefined</code> 时才替换——这才是「默认值」通常想要的语义。</p>"#,
        r#"<h3>switch 与故意的穿透</h3>"#,
        r#"<p><code class="kw">switch</code> 用严格相等逐个比较 <code class="kw">case</code>，匹配后执行到 <code class="kw">break</code> 为止。忘了 <code class="kw">break</code> 会「穿透」到下一个分支——这偶尔有用（多个值共享逻辑），但绝大多数时候是 bug。</p>"#,
        r#"<pre><code>const role = "admin";

switch (role) {
  case "admin":
  case "owner":          // 故意穿透：两者同样处理
    console.log("完全权限");
    break;
  case "member":
    console.log("读写权限");
    break;
  default:
    console.log("只读权限");
}
</code></pre>"#,
        r#"<p><code class="tp">switch</code> 用的是 <code class="tp">===</code>，所以 <code class="tp">case "1"</code> 不匹配数字 <code class="tp">1</code>。另外 <code class="kw">case</code> 后面必须是表达式，不能写范围。需要范围判断时，<code class="kw">if/else</code> 链更合适。</p>"#,
        r#"<h3>四种 for</h3>"#,
        r#"<p>JavaScript 有四种循环写法，各管一件事：<code class="tp">for(;;)</code> 管计数，<code class="kw">for...of</code> 遍历<b>值</b>，<code class="kw">for...in</code> 遍历<b>键名</b>，<code class="tp">forEach</code> 是数组方法。用错场景会得到诡异结果。</p>"#,
        r#"<pre><code>for (let i = 0; i &lt; 3; i++) console.log(i);   // 0 1 2

for (const ch of "abc") console.log(ch);      // a b c

const obj = { a: 1, b: 2 };
for (const key in obj) console.log(key);      // a b

[10, 20].forEach((v, i) =&gt; console.log(i, v));
</code></pre>"#,
        r#"<p><code class="kw">for...in</code> 会遍历<b>继承来的可枚举属性</b>，对数组用它会拿到字符串下标 <code class="tp">"0"</code>、<code class="tp">"1"</code>。遍历数组请用 <code class="kw">for...of</code> 或 <code class="tp">forEach</code>。这是初学者最常见的混淆之一。</p>"#,
        r#"<h3>while 与 do...while</h3>"#,
        r#"<p><code class="kw">while</code> 先判断再执行，可能一次都不执行；<code class="kw">do...while</code> 先执行再判断，至少执行一次。后者适合「至少要试一次」的场景，比如读取输入直到合法。</p>"#,
        r#"<pre><code>let fuel = 3;
while (fuel &gt; 0) {
  console.log("剩余燃料:", fuel);
  fuel -= 1;
}

let n = 0;
do {
  console.log("至少执行一次", n);
  n++;
} while (n &lt; 0);
</code></pre>"#,
        r#"<p>JavaScript 有 <code class="tp">++</code> 和 <code class="tp">--</code>，也有 <code class="tp">+=</code>、<code class="tp">-=</code>。但注意 <code class="tp">i++</code> 和 <code class="tp">++i</code> 的区别：前者返回旧值再自增，后者先自增再返回。在独立语句里两者等价，在表达式里不等价。</p>"#,
        r#"<h3>break、continue 与标签</h3>"#,
        r#"<p><code class="kw">break</code> 跳出当前循环，<code class="kw">continue</code> 进入下一轮。嵌套循环里想跳出<b>外层</b>，JavaScript 提供了标签语法——这是它相对少见的一个特性，但确实好用。</p>"#,
        r#"<pre><code>outer: for (let i = 0; i &lt; 3; i++) {
  for (let j = 0; j &lt; 3; j++) {
    if (i * j === 2) {
      console.log("找到了", i, j);
      break outer;
    }
  }
}
</code></pre>"#,
        r#"<p>标签可以贴在 <code class="kw">for</code>、<code class="kw">while</code>、<code class="kw">switch</code> 前面，<code class="tp">break label</code> 会跳到那个语句之后。多数情况下，把内层抽成函数并 <code class="kw">return</code> 更清楚——但知道这个语法存在，读别人代码时不会愣住。</p>"#,
        r#"<h3>块级作用域</h3>"#,
        r#"<p><code class="kw">let</code> 和 <code class="kw">const</code> 是<b>块级</b>作用域：花括号就是边界。这解决了一个老问题——用 <code class="kw">var</code> 时，循环里创建的函数共享同一个变量，全部拿到最后的值。</p>"#,
        r#"<pre><code>const fns = [];
for (var i = 0; i &lt; 3; i++) fns.push(() =&gt; i);
console.log(fns.map(f =&gt; f()));   // [3, 3, 3]

const fns2 = [];
for (let j = 0; j &lt; 3; j++) fns2.push(() =&gt; j);
console.log(fns2.map(f =&gt; f()));  // [0, 1, 2]
</code></pre>"#,
        r#"<p>第二段之所以正确，是因为 <code class="kw">let</code> 在每一轮迭代都创建一个<b>新的绑定</b>。<code class="kw">var</code> 只有一个，函数捕获的是同一个变量。这个例子是把 <code class="kw">var</code> 逐出代码库的最有力理由。</p>"#,
        r#"<p>控制流的语法本身不难，难的是记住 JavaScript 的那几个陷阱：没有链式比较、<code class="kw">for...in</code> 遍历键、空数组是真值、<code class="tp">var</code> 会共享绑定。躲开它们，剩下的就是熟练度问题。下一章看容器。</p>"#,
    ],
};

pub const ZH_COLLECTIONS: Article = Article {
    chapter_id: "collections",
    lang: "zh",
    title: "容器：数组、对象与 Map/Set",
    paragraphs: &[
        r#"<p>JavaScript 只有一种真正的容器：对象。数组是对象，函数是对象，<code class="kw">Map</code> 和 <code class="kw">Set</code> 也是对象。理解这一点，很多「为什么这里行为奇怪」的疑问都会自己解开。但实际写代码时，你会用到四种明显不同的形状：数组、普通对象、<code class="kw">Map</code>、<code class="kw">Set</code>。</p>"#,
        r#"<h3>数组是带数字下标的对象</h3>"#,
        r#"<p>数组的下标从 0 开始，<code class="tp">length</code> 自动维护。它有大量方法，但<b>哪些改原数组、哪些返回新数组</b>必须分清楚——这是 JavaScript 里最容易造成意外副作用的地方。</p>"#,
        r#"<pre><code>const garden = ["蕨类", "苔藓", "藤蔓"];

console.log(garden[0]);        // 蕨类
console.log(garden.at(-1));    // 藤蔓   —— 负索引
console.log(garden.length);    // 3

garden.push("地衣");           // 末尾追加
console.log(garden);           // ['蕨类','苔藓','藤蔓','地衣']
</code></pre>"#,
        r#"<p><code class="tp">at(-1)</code> 是 ES2022 新增的，用来替代 <code class="tp">arr[arr.length - 1]</code>。老代码里到处都是后者，新代码用前者更清楚。注意 <code class="tp">arr[-1]</code> 是 <code class="kw">undefined</code>——它被当成普通属性名，不是下标。</p>"#,
        r#"<h3>不改原数组的方法</h3>"#,
        r#"<p><code class="tp">map</code>、<code class="tp">filter</code>、<code class="tp">slice</code>、<code class="tp">concat</code>、<code class="tp">flat</code> 都返回<b>新数组</b>，原数组不变。函数式风格的代码几乎只用这些，因为它们可组合、可测试、不会在远处产生副作用。</p>"#,
        r#"<pre><code>const nums = [1, 2, 3, 4, 5, 6];

const doubled = nums.map(n =&gt; n * 2);
console.log(doubled);            // [2,4,6,8,10,12]

const evens = nums.filter(n =&gt; n % 2 === 0);
console.log(evens);              // [2,4,6]

const sliced = nums.slice(1, 3);
console.log(sliced);             // [2,3]

console.log(nums);               // [1,2,3,4,5,6]  原样
</code></pre>"#,
        r#"<p><code class="tp">slice</code> 的第二个参数是<b>不包含</b>的终点，和 Python 一样。<code class="tp">splice</code> 名字很像，但它是破坏性的——删改原数组并返回被删的元素。这两个名字只差一个字母，含义却相反，值得用笔写一遍。</p>"#,
        r#"<h3>改原数组的方法</h3>"#,
        r#"<p><code class="tp">push</code>/<code class="tp">pop</code> 在尾部操作，<code class="tp">shift</code>/<code class="tp">unshift</code> 在头部操作，<code class="tp">splice</code> 在任意位置删改，<code class="tp">sort</code> 和 <code class="tp">reverse</code> 原地重排，<code class="tp">fill</code> 填充。它们全部返回原数组（<code class="tp">push</code> 返回新长度），所以可以链式调用——这也是它们容易埋雷的原因。</p>"#,
        r#"<pre><code>const a = [3, 1, 2];
a.sort();                 // 原地排序
console.log(a);           // [1, 2, 3]

const b = [10, 9, 100];
b.sort();                 // 默认按字符串比较！
console.log(b);           // [10, 100, 9]  ← 不是你以为的

b.sort((x, y) =&gt; x - y);  // 正确：给比较函数
console.log(b);           // [9, 10, 100]
</code></pre>"#,
        r#"<p><code class="tp">sort()</code> 不带参数时把元素转成字符串再按字典序比较，所以 <code class="tp">100</code> 排在 <code class="tp">9</code> 前面。数字排序必须传 <code class="tp">(a, b) =&gt; a - b</code>。这个坑几乎每个人都踩过一次。</p>"#,
        r#"<h3>对象：键值对</h3>"#,
        r#"<p>普通对象用花括号写，键是字符串或 Symbol，值任意。读不存在的属性得到 <code class="kw">undefined</code>，不会报错。可选链 <code class="tp">?.</code> 让深层访问变安全，空值合并 <code class="tp">??</code> 提供默认值。</p>"#,
        r#"<pre><code>const stock = { 铁: 12, 木: 30 };

console.log(stock["铁"]);          // 12
console.log(stock.金);             // undefined

stock.石 = 5;                      // 新增
delete stock.木;                   // 删除
console.log(Object.keys(stock));   // ['铁', '石']

const deep = { a: { b: { c: 1 } } };
console.log(deep?.a?.b?.c);        // 1
console.log(deep?.x?.y ?? "缺失"); // 缺失
</code></pre>"#,
        r#"<p><code class="tp">?.</code> 只在左值为 <code class="tp">null</code> 或 <code class="tp">undefined</code> 时短路，返回 <code class="kw">undefined</code>。它不会掩盖 <code class="tp">0</code> 或空字符串。这一点让它比 <code class="tp">&amp;&amp;</code> 链更精确。</p>"#,
        r#"<h3>解构与展开</h3>"#,
        r#"<p>解构让你从数组或对象里直接取出值并命名；展开运算符 <code class="tp">...</code> 把可迭代对象摊开。两者组合起来，可以写出非常干净的「取一部分、改一部分、其余不变」的代码。</p>"#,
        r#"<pre><code>const [first, ...rest] = [1, 2, 3, 4];
console.log(first, rest);            // 1 [2,3,4]

const { name, power = 10 } = { name: "Ferris" };
console.log(name, power);            // Ferris 10

const base = { a: 1, b: 2 };
const next = { ...base, b: 99 };
console.log(next);                   // { a: 1, b: 99 }
console.log(base);                   // { a: 1, b: 2 }  原对象没变
</code></pre>"#,
        r#"<p>对象展开是<b>浅拷贝</b>：内层对象仍然是共享引用。要深拷贝，用 <code class="tp">structuredClone(obj)</code>（Node 17+ 内置），或者 <code class="tp">JSON.parse(JSON.stringify(obj))</code>（有日期和 <code class="kw">undefined</code> 会出问题）。</p>"#,
        r#"<h3>Map 与 Set</h3>"#,
        r#"<p><code class="kw">Map</code> 是真正的键值容器：键可以是任何类型（包括对象），保持插入顺序，有 <code class="tp">size</code> 属性。<code class="kw">Set</code> 是去重集合，成员判断是平均 O(1)。普通对象在「键是字符串」时够用，但键是对象、或需要频繁增删时，<code class="kw">Map</code> 更合适。</p>"#,
        r#"<pre><code>const m = new Map();
m.set("铁", 12);
m.set({ id: 1 }, "对象也能当键");

console.log(m.get("铁"));      // 12
console.log(m.size);           // 2
console.log(m.has("木"));      // false

const s = new Set([1, 2, 2, 3]);
console.log(s);                // Set(3) { 1, 2, 3 }
console.log(s.has(2));         // true
console.log([...s]);           // [1, 2, 3]
</code></pre>"#,
        r#"<p><code class="kw">Set</code> 用 <b>SameValueZero</b> 比较成员，所以 <code class="tp">NaN</code> 能去重（和 <code class="tp">===</code> 不同），而两个内容相同的对象<b>不会</b>被合并——它们是不同的引用。去重对象数组需要按某个字段做 <code class="kw">Map</code>。</p>"#,
        r#"<h3>遍历容器</h3>"#,
        r#"<p>数组用 <code class="kw">for...of</code> 或 <code class="tp">forEach</code>；对象用 <code class="tp">Object.entries()</code> 配合解构；<code class="kw">Map</code> 和 <code class="kw">Set</code> 本身就是可迭代的，<code class="kw">for...of</code> 直接可用。<code class="tp">forEach</code> 不能 <code class="kw">break</code>，需要提前退出就用 <code class="kw">for...of</code>。</p>"#,
        r#"<pre><code>const obj = { a: 1, b: 2 };
for (const [k, v] of Object.entries(obj)) {
  console.log(k, v);            // a 1 / b 2
}

const m = new Map([["x", 1], ["y", 2]]);
for (const [k, v] of m) {
  console.log(k, v);            // x 1 / y 2
}
</code></pre>"#,
        r#"<p>选择容器的口诀：有序列表 → 数组；固定字段的记录 → 对象；任意键的查找表 → <code class="kw">Map</code>；只关心「有没有」→ <code class="kw">Set</code>。把 <code class="tp">map</code>/<code class="tp">filter</code>/<code class="tp">reduce</code> 用熟，再记住 <code class="tp">sort</code> 的比较函数，容器这一块就通了。</p>"#,
        r#"<p>最后一个提醒：<code class="tp">Array(3)</code> 造出的是三个空槽的数组，<code class="tp">[undefined, undefined, undefined]</code> 才是三个 <code class="kw">undefined</code> 元素。前者用 <code class="tp">map</code> 会跳过空槽，行为非常反直觉。要造填充数组，用 <code class="tp">Array.from({ length: 3 }, () =&gt; 0)</code>。</p>"#,
    ],
};

pub const ZH_FUNCTIONS: Article = Article {
    chapter_id: "functions",
    lang: "zh",
    title: "函数、闭包与 this",
    paragraphs: &[
        r#"<p>JavaScript 的函数比大多数语言更「重」：它们是对象，可以被传递、被返回、被赋属性；它们捕获定义处的变量，形成闭包；它们还有一个由<b>调用方式</b>决定的 <code class="kw">this</code>。这三点是这个语言最强大、也最容易出错的地方。</p>"#,
        r#"<h3>三种写法</h3>"#,
        r#"<p>函数声明会被提升（可以在定义之前调用），函数表达式不会，箭头函数也不会。箭头函数没有自己的 <code class="kw">this</code> 和 <code class="kw">arguments</code>，不能用作构造函数。日常选择：需要 <code class="kw">this</code> 或提升 → 声明；作为回调 → 箭头。</p>"#,
        r#"<pre><code>function add(a, b) { return a + b; }        // 声明

const sub = function (a, b) { return a - b; };  // 表达式

const mul = (a, b) =&gt; a * b;               // 箭头

console.log(add(2, 3), sub(5, 2), mul(3, 4));
// 5 3 12
</code></pre>"#,
        r#"<p>箭头函数在只有一个表达式时省略 <code class="kw">return</code> 和花括号；返回对象字面量时必须用括号包住：<code class="tp">() =&gt; ({ a: 1 })</code>，否则花括号会被当成函数体。</p>"#,
        r#"<h3>参数、arguments 与默认值</h3>"#,
        r#"<p>JavaScript 不检查参数个数：少传得到 <code class="kw">undefined</code>，多传被忽略（但能在 <code class="kw">arguments</code> 里看到）。ES6 加了默认参数和剩余参数，让这件事变得可控。</p>"#,
        r#"<pre><code>function greet(name = "陌生人", ...tags) {
  console.log(name, tags);
}

greet();                       // 陌生人 []
greet("Ferris", "a", "b");     // Ferris ['a','b']

function old() {
  console.log(arguments.length);
}
old(1, 2, 3);                  // 3
</code></pre>"#,
        r#"<p>默认参数只在实参是 <code class="kw">undefined</code> 时生效，传 <code class="kw">null</code> 不会触发默认值。这个区别经常导致 bug——尤其是当上游用 <code class="kw">null</code> 表示「没有」时。想两种都兜住，得写 <code class="tp">name ?? "陌生人"</code>。</p>"#,
        r#"<h3>闭包</h3>"#,
        r#"<p>闭包是「函数记住了它出生时的环境」。每次调用外层函数，都会创建一套新的变量，内层函数各自捕获自己那一套。这让「私有状态」和「工厂函数」成为可能。</p>"#,
        r#"<pre><code>function counter() {
  let n = 0;
  return () =&gt; ++n;
}

const c1 = counter();
const c2 = counter();
console.log(c1(), c1(), c2());   // 1 2 1

function multiplier(factor) {
  return (x) =&gt; x * factor;
}
const triple = multiplier(3);
console.log(triple(5));          // 15
</code></pre>"#,
        r#"<p><code class="tp">c1</code> 和 <code class="tp">c2</code> 各自持有独立的 <code class="tp">n</code>，因为它们是两次调用的产物。这正是「模块模式」的基础：把状态藏在闭包里，只暴露操作它的函数。</p>"#,
        r#"<h3>this 的四种绑定</h3>"#,
        r#"<p><code class="kw">this</code> 不由定义位置决定，而由<b>调用方式</b>决定。四种情况：作为方法调用 → 那个对象；作为普通函数调用 → 严格模式下是 <code class="kw">undefined</code>，非严格模式是全局对象；用 <code class="tp">call</code>/<code class="tp">apply</code>/<code class="tp">bind</code> → 你指定的；用 <code class="kw">new</code> → 新创建的对象。</p>"#,
        r#"<pre><code>const user = {
  name: "Ferris",
  hello() {
    console.log(this.name);
  },
};

user.hello();                  // Ferris

const fn = user.hello;
fn();                          // undefined（严格模式）或报错

const bound = user.hello.bind(user);
bound();                       // Ferris
</code></pre>"#,
        r#"<p>第二行之所以失效，是因为 <code class="tp">this</code> 在调用时才确定，而 <code class="tp">fn()</code> 是一次普通调用。把方法当回调传出去时，这个坑几乎必然出现。解法有三个：<code class="tp">bind</code>、箭头函数、或者把方法写成箭头函数字段。</p>"#,
        r#"<h3>箭头函数的真正差别</h3>"#,
        r#"<p>箭头函数<b>没有自己的 <code class="kw">this</code></b>：它继承外层作用域的 <code class="kw">this</code>。所以在回调里用箭头函数，往往正是你想要的；而给对象定义方法时用箭头函数，<code class="kw">this</code> 会指向外层而不是那个对象。</p>"#,
        r#"<pre><code>const timer = {
  seconds: 0,
  startBroken() {
    setInterval(function () {
      this.seconds++;          // this 不是 timer
    }, 1000);
  },
  startFixed() {
    setInterval(() =&gt; {
      this.seconds++;          // this 是 timer
    }, 1000);
  },
};
</code></pre>"#,
        r#"<p><code class="tp">startBroken</code> 里的普通函数会得到自己的 <code class="kw">this</code>（在定时器回调里通常是全局对象或 <code class="kw">undefined</code>），所以 <code class="tp">this.seconds</code> 不是 <code class="tp">timer.seconds</code>。换成箭头函数，<code class="kw">this</code> 就从 <code class="tp">startFixed</code> 继承下来。</p>"#,
        r#"<h3>高阶函数</h3>"#,
        r#"<p>接受函数或返回函数的函数叫高阶函数。<code class="tp">map</code>、<code class="tp">filter</code>、<code class="tp">reduce</code> 都是。自己写一个也不难，而且它是「把重复结构抽出来」的主要手段。</p>"#,
        r#"<pre><code>function retry(times, fn) {
  return (...args) =&gt; {
    let lastError;
    for (let i = 0; i &lt; times; i++) {
      try {
        return fn(...args);
      } catch (err) {
        lastError = err;
      }
    }
    throw lastError;
  };
}

const flaky = retry(3, () =&gt; {
  if (Math.random() &lt; 0.7) throw new Error("又失败了");
  return "成功";
});
</code></pre>"#,
        r#"<p><code class="tp">retry</code> 把「重试几次」这件横切的事抽了出来，被包装的函数完全不需要知道它的存在。这种「函数装饰函数」的模式，在 JavaScript 里比在多数语言里更常见，因为函数就是普通值。</p>"#,
        r#"<h3>纯函数与副作用</h3>"#,
        r#"<p>同样的输入永远给同样的输出、且不修改外部状态的函数叫纯函数。纯函数好测试、好组合、好并行。这不是要求你写全纯的代码——IO 必然有副作用——而是要求你<b>把副作用集中在边缘</b>，核心逻辑保持纯。</p>"#,
        r#"<pre><code>// 不纯：修改了传入的数组
function addItem(cart, item) {
  cart.push(item);
  return cart;
}

// 纯：返回新数组
function addItemPure(cart, item) {
  return [...cart, item];
}
</code></pre>"#,
        r#"<p>第二版慢一点点（复制了数组），但它让调用方可以放心地把 <code class="tp">cart</code> 用在别处。在 React 这类依赖「引用变化」判断更新的框架里，这甚至是<b>必须</b>的。</p>"#,
        r#"<p>函数是 JavaScript 的基本单位。把「捕获什么」「<code class="kw">this</code> 指向谁」「有没有副作用」这三件事想清楚，剩下的复杂度就有了边界。下一章进入这门语言最独特的部分：异步。</p>"#,
    ],
};

pub const ZH_ASYNC: Article = Article {
    chapter_id: "async",
    lang: "zh",
    title: "异步：事件循环、Promise 与 async/await",
    paragraphs: &[
        r#"<p>Node 的核心承诺是「用单线程处理大量并发」。这句话听起来像魔法，其实只是一条规则：<b>永远不要阻塞</b>。所有耗时的操作——读文件、查数据库、发 HTTP 请求——都交给操作系统或线程池，主线程继续处理别的事，等结果回来再执行回调。理解这套机制，是写 Node 的分水岭。</p>"#,
        r#"<h3>单线程与事件循环</h3>"#,
        r#"<p>JavaScript 只有一个执行栈，所以同一时刻只跑一段代码。事件循环负责在栈空的时候，从队列里取出回调来执行。宏任务（定时器、IO 回调）走一轮一轮的循环，微任务（Promise 的 <code class="tp">.then</code>、<code class="tp">queueMicrotask</code>）在每一轮结束时清空。</p>"#,
        r#"<pre><code>console.log("1");

setTimeout(() =&gt; console.log("2"), 0);

Promise.resolve().then(() =&gt; console.log("3"));

console.log("4");

// 输出顺序：1 4 3 2
</code></pre>"#,
        r#"<p>这个顺序经常考人。<code class="tp">setTimeout(..., 0)</code> 不是「立刻」，而是「下一个宏任务」；Promise 回调是微任务，会在当前宏任务结束后立刻执行，早于任何定时器。理解「微任务优先于宏任务」，就能预测绝大多数异步代码的输出顺序。</p>"#,
        r#"<h3>回调与它的深渊</h3>"#,
        r#"<p>早期 Node 的异步 API 全是回调：<code class="tp">fs.readFile(path, (err, data) =&gt; {})</code>。约定是「错误优先」——第一个参数永远是错误。这个约定很好，但嵌套几层之后，代码会向右生长成金字塔。</p>"#,
        r#"<pre><code>fs.readFile("a.txt", (err, a) =&gt; {
  if (err) return done(err);
  fs.readFile("b.txt", (err, b) =&gt; {
    if (err) return done(err);
    fs.readFile("c.txt", (err, c) =&gt; {
      if (err) return done(err);
      done(null, a + b + c);
    });
  });
});
</code></pre>"#,
        r#"<p>问题不只是难看。错误处理被复制了三遍，任何一处漏写 <code class="kw">return</code> 都会让流程继续往下跑；而且无法用 <code class="kw">try/catch</code> 捕获，因为异常发生在另一个调用栈里。Promise 就是为解决这个而生的。</p>"#,
        r#"<h3>Promise 的三种状态</h3>"#,
        r#"<p>Promise 是一个「未来会有值」的容器，状态只能是 <b>pending → fulfilled</b> 或 <b>pending → rejected</b>，且一旦改变就不可逆。<code class="tp">.then</code> 注册成功回调，<code class="tp">.catch</code> 注册失败回调，<code class="tp">.finally</code> 无论如何都执行。</p>"#,
        r#"<pre><code>const p = new Promise((resolve, reject) =&gt; {
  setTimeout(() =&gt; resolve(42), 100);
});

p.then(v =&gt; console.log("值", v))     // 值 42
 .catch(e =&gt; console.log("错", e))
 .finally(() =&gt; console.log("结束"));

Promise.reject(new Error("坏了"))
  .catch(e =&gt; console.log(e.message));   // 坏了
</code></pre>"#,
        r#"<p><code class="tp">.then</code> 返回的是<b>新</b> Promise，所以可以链式调用。如果回调返回一个值，它成为下一个 <code class="tp">.then</code> 的输入；如果返回一个 Promise，会被自动展开（等待它完成）。这个展开规则让链式调用非常自然。</p>"#,
        r#"<h3>async/await</h3>"#,
        r#"<p><code class="kw">async</code> 函数总是返回 Promise；<code class="kw">await</code> 暂停函数执行，等 Promise 完成，然后把值取出来。它没有引入新机制，只是把 <code class="tp">.then</code> 链写成了看起来同步的样子——所以你能用 <code class="kw">try/catch</code> 了。</p>"#,
        r#"<pre><code>async function load() {
  const a = await fs.promises.readFile("a.txt", "utf8");
  const b = await fs.promises.readFile("b.txt", "utf8");
  return a + b;
}

load()
  .then(text =&gt; console.log(text.length))
  .catch(err =&gt; console.error(err));
</code></pre>"#,
        r#"<p>注意两个 <code class="kw">await</code> 是<b>串行</b>的：第二个读文件要等第一个完成。如果两者互不依赖，这纯属浪费时间。改成 <code class="tp">Promise.all</code> 就能并行，总耗时从「两者之和」变成「两者最大值」。</p>"#,
        r#"<h3>错误处理</h3>"#,
        r#"<p><code class="kw">async</code> 函数里抛出的异常会变成 rejected Promise。用 <code class="kw">try/catch</code> 包住 <code class="kw">await</code> 就能捕获；忘了包，异常会变成「未处理的 Promise 拒绝」，在 Node 里默认会终止进程。</p>"#,
        r#"<pre><code>async function safeLoad(path) {
  try {
    return await fs.promises.readFile(path, "utf8");
  } catch (err) {
    if (err.code === "ENOENT") return null;
    throw err;                     // 不认识的就往上抛
  }
}
</code></pre>"#,
        r#"<p>最后那行 <code class="kw">throw err</code> 很重要：只处理你认识的错误码，其余的让它继续冒泡。把一切都吞掉，等于把 bug 藏起来。另外 <code class="tp">try</code> 块里只放 <code class="kw">await</code> 那一行，别把整个函数体塞进去。</p>"#,
        r#"<h3>并发：Promise.all 与 allSettled</h3>"#,
        r#"<p><code class="tp">Promise.all</code> 等全部成功，任意一个失败就整体失败（快速失败）；<code class="tp">Promise.allSettled</code> 等全部结束，不管成功失败，返回每个结果的状态；<code class="tp">Promise.race</code> 取第一个结束的；<code class="tp">Promise.any</code> 取第一个成功的。</p>"#,
        r#"<pre><code>const results = await Promise.all([
  fetchUser(1),
  fetchUser(2),
  fetchUser(3),
]);
console.log(results.length);       // 3

const settled = await Promise.allSettled([
  fetchUser(1),
  Promise.reject(new Error("失败")),
]);
console.log(settled[1].status);    // rejected
</code></pre>"#,
        r#"<p>批量请求用 <code class="tp">allSettled</code> 往往更合适：一个失败不该让其余全部作废。<code class="tp">Promise.all</code> 适合「全都必须有」的场景，比如一个页面依赖的三个配置项。</p>"#,
        r#"<h3>几个反复出现的陷阱</h3>"#,
        r#"<p>第一，<b>忘了 await</b>：<code class="tp">async</code> 函数不 <code class="kw">await</code> 就调用，返回的是 Promise，而你以为拿到的是值。第二，<b>在 <code class="tp">forEach</code> 里 await</b>：<code class="tp">forEach</code> 不会等待回调，循环会在所有异步开始后就结束。要用 <code class="kw">for...of</code> 或 <code class="tp">Promise.all(map(...))</code>。第三，<b>并行忘了限制</b>：一次性发起一万个请求会把对方打垮，也需要限流。</p>"#,
        r#"<pre><code>// 错：forEach 不等待
items.forEach(async (item) =&gt; {
  await save(item);
});
console.log("完成");    // 实际上还没完成

// 对：串行
for (const item of items) {
  await save(item);
}

// 对：并行
await Promise.all(items.map(item =&gt; save(item)));
</code></pre>"#,
        r#"<p>串行和并行怎么选？看依赖与压力。有先后依赖必须串行；互相独立且数量可控就并行；数量很大就分批并行（每批 10 个），这是实践中最稳的折中。</p>"#,
        r#"<p>异步不是 Node 的附加特性，而是它的<b>基本形态</b>。把「微任务优先」「<code class="tp">async</code> 返回 Promise」「<code class="tp">forEach</code> 不等待」这三条刻进肌肉记忆，绝大多数异步 bug 都能提前避开。下一章看模块系统——代码如何组织成可复用的单位。</p>"#,
    ],
};

pub const ZH_MODULES: Article = Article {
    chapter_id: "modules",
    lang: "zh",
    title: "模块、包与 Node 运行时",
    paragraphs: &[
        r#"<p>程序变大之后，第一件事就是拆分。Node 有两套模块系统：老牌的 CommonJS（<code class="tp">require</code>）和标准的 ES Modules（<code class="kw">import</code>）。它们共存了很多年，理解两者的差别，能让你在任何一个代码库里都不迷路。</p>"#,
        r#"<h3>CommonJS</h3>"#,
        r#"<p>CommonJS 用 <code class="tp">require()</code> 同步加载，用 <code class="tp">module.exports</code> 导出。它是 Node 的原生方案，也是 <code class="tp">.js</code> 文件在没有额外配置时的默认。加载是<b>运行时</b>发生的，可以写在 <code class="kw">if</code> 里、可以动态拼路径。</p>"#,
        r#"<pre><code>// math.js
function add(a, b) { return a + b; }
module.exports = { add };

// main.js
const { add } = require("./math.js");
console.log(add(2, 3));        // 5

const all = require("./math.js");
console.log(all.add(1, 1));    // 2
</code></pre>"#,
        r#"<p>模块只会被执行一次：第一次 <code class="tp">require</code> 时运行并把结果缓存，之后都拿到同一份导出对象。这既是性能优化，也是「单例」的实现方式——两个模块 <code class="tp">require</code> 同一个配置模块，拿到的是同一个对象。</p>"#,
        r#"<h3>ES Modules</h3>"#,
        r#"<p>ESM 用 <code class="kw">import</code> / <code class="kw">export</code>，是语言标准。它的加载是<b>静态</b>的：导入必须写在顶层，路径必须是字面量，所以打包工具能在运行前就分析出依赖图。这让 tree-shaking 成为可能。</p>"#,
        r#"<pre><code>// math.mjs
export function add(a, b) { return a + b; }
export const PI = 3.14159;
export default function hello() { return "hi"; }

// main.mjs
import hello, { add, PI } from "./math.mjs";
console.log(add(1, 2), PI, hello());
</code></pre>"#,
        r#"<p><code class="tp">export default</code> 每个模块只能有一个，导入时名字随便起；具名导出可以有很多个，导入时名字必须对上（可以用 <code class="tp">as</code> 改名）。混用两者是合法的，但风格上建议统一。</p>"#,
        r#"<h3>两者的实际差别</h3>"#,
        r#"<p>除了语法，还有几个会咬人的区别：ESM 里 <code class="tp">this</code> 在顶层是 <code class="kw">undefined</code>（CommonJS 里是 <code class="tp">module.exports</code>）；ESM 自动启用严格模式；ESM 的导入是<b>活绑定</b>，导出方改了值，导入方看得到；CommonJS 拿到的是当时的值拷贝。</p>"#,
        r#"<pre><code>// counter.js (CommonJS)
let n = 0;
module.exports = { n, inc: () =&gt; n++ };

// counter.mjs (ESM)
export let n = 0;
export function inc() { n++; }
</code></pre>"#,
        r#"<p>在 ESM 版本里，导入方读到的 <code class="tp">n</code> 会随 <code class="tp">inc()</code> 变化；在 CommonJS 版本里，导入方拿到的是导出那一刻的 <code class="tp">0</code>，永远不变。这个差别在写计数器或配置模块时非常关键。</p>"#,
        r#"<h3>package.json 决定一切</h3>"#,
        r#"<p>一个目录里有 <code class="tp">package.json</code>，它就是一个包。其中 <code class="tp">type</code> 字段决定 <code class="tp">.js</code> 文件按哪套规则解释：<code class="tp">"module"</code> 是 ESM，<code class="tp">"commonjs"</code>（默认）是 CommonJS。<code class="tp">.mjs</code> 永远是 ESM，<code class="tp">.cjs</code> 永远是 CommonJS。</p>"#,
        r#"<pre><code>{
  "name": "ferris-garden",
  "version": "0.3.0",
  "type": "module",
  "main": "./src/index.js",
  "scripts": {
    "start": "node src/index.js",
    "test": "node --test"
  },
  "engines": { "node": "&gt;=18" }
}
</code></pre>"#,
        r#"<p><code class="tp">scripts</code> 里的命令用 <code class="tp">npm run start</code> 执行，它们会自动把 <code class="tp">node_modules/.bin</code> 加进 PATH，所以本地安装的工具可以直接写名字。<code class="tp">engines</code> 只是声明，不会强制检查——但它是给协作者的重要信号。</p>"#,
        r#"<h3>内置模块</h3>"#,
        r#"<p>Node 自带一批模块，不需要安装。最常用的几个：<code class="tp">fs</code>（文件）、<code class="tp">path</code>（路径）、<code class="tp">os</code>（系统信息）、<code class="tp">http</code>（服务器）、<code class="tp">crypto</code>（加密）、<code class="tp">events</code>（事件）、<code class="tp">process</code>（进程）。新版 Node 建议加 <code class="tp">node:</code> 前缀，一眼就能分辨内置与第三方。</p>"#,
        r#"<pre><code>import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import os from "node:os";

const file = path.join(os.tmpdir(), "notes.txt");
await writeFile(file, "你好", "utf8");
console.log(await readFile(file, "utf8"));
</code></pre>"#,
        r#"<p><code class="tp">fs/promises</code> 是 Promise 版本，比回调版本好用得多。老的 <code class="tp">fs.readFile</code> 仍然存在，但新代码几乎不该用它。<code class="tp">path.join</code> 负责拼接并处理分隔符，比手写字符串安全。</p>"#,
        r#"<h3>路径与环境</h3>"#,
        r#"<p>ESM 里没有 <code class="tp">__dirname</code> 和 <code class="tp">__filename</code>，需要用 <code class="tp">import.meta.url</code> 换算。这是从 CommonJS 迁移时最常卡住的地方。</p>"#,
        r#"<pre><code>import { fileURLToPath } from "node:url";
import path from "node:path";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

console.log(path.join(__dirname, "data.json"));
</code></pre>"#,
        r#"<p>环境变量通过 <code class="tp">process.env</code> 读取，值永远是字符串或 <code class="kw">undefined</code>。所以 <code class="tp">process.env.PORT</code> 拿到的是 <code class="tp">"3000"</code> 而不是 <code class="tp">3000</code>，做算术前要转换。敏感信息应该放在环境变量里，绝不提交到仓库。</p>"#,
        r#"<h3>依赖与锁文件</h3>"#,
        r#"<p><code class="tp">dependencies</code> 是运行时需要的包，<code class="tp">devDependencies</code> 只在开发时需要（测试框架、打包工具）。<code class="tp">package-lock.json</code> 锁定整棵依赖树的精确版本，<b>必须</b>提交——它保证你和同事、和 CI 装到完全一样的代码。</p>"#,
        r#"<pre><code>npm install            # 按 package.json 安装
npm install express    # 安装并写入 dependencies
npm install -D vitest  # 安装并写入 devDependencies
npm ci                 # 严格按锁文件安装（CI 用）
</code></pre>"#,
        r#"<p>版本号里的 <code class="tp">^1.2.3</code> 表示「1.x 里的最新」，<code class="tp">~1.2.3</code> 表示「1.2.x 里的最新」，精确版本就写 <code class="tp">1.2.3</code>。锁文件会让这些范围变成确定的版本，但只有提交了它才有效。</p>"#,
        r#"<p>模块系统看起来只是语法差异，实际上影响的是「依赖什么时候解析」「值是不是活的」「代码能不能被静态分析」。新项目请用 ESM，老项目别急着全量迁移——混用是可行的，但需要理解规则。最后一章我们看类与原型。</p>"#,
    ],
};

pub const ZH_OOP: Article = Article {
    chapter_id: "oop",
    lang: "zh",
    title: "类、原型与继承",
    paragraphs: &[
        r#"<p>JavaScript 的面向对象和别人不太一样。它没有「类」这个概念长达二十年，靠的是<b>原型链</b>；2015 年加的 <code class="kw">class</code> 语法并没有改变底层机制，只是让写法更接近主流语言。理解这一点，你才能解释那些「明明写了类，为什么行为这么怪」的时刻。</p>"#,
        r#"<h3>class 语法</h3>"#,
        r#"<p><code class="kw">class</code> 是一个声明，不会被提升（必须先定义再使用）。它里面可以写构造方法、普通方法、静态方法、getter/setter 和私有字段。方法默认是不可枚举的，这一点和用对象字面量写方法不同。</p>"#,
        r#"<pre><code>class Guardian {
  constructor(name, power) {
    this.name = name;
    this.power = power;
  }

  describe() {
    return `${this.name} 的力量是 ${this.power}`;
  }
}

const g = new Guardian("Ferris", 42);
console.log(g.describe());     // Ferris 的力量是 42
</code></pre>"#,
        r#"<p><code class="kw">new</code> 做了四件事：创建一个空对象、把它的原型指向 <code class="tp">Guardian.prototype</code>、以它为 <code class="kw">this</code> 执行构造函数、返回它（除非构造函数显式返回了一个对象）。忘记写 <code class="kw">new</code> 在类上会直接抛 <code class="tp">TypeError</code>——这是类比函数安全的地方。</p>"#,
        r#"<h3>实例字段</h3>"#,
        r#"<p>字段可以直接写在类体里，不必挤在构造函数中。它们在构造时初始化，顺序按书写顺序。私有字段用 <code class="tp">#</code> 前缀，是真正的私有——外部访问会语法错误，而不是拿到 <code class="kw">undefined</code>。</p>"#,
        r#"<pre><code>class Counter {
  count = 0;              // 实例字段
  #secret = "hidden";     // 私有字段

  bump() {
    this.count++;
    return this.count;
  }

  peek() {
    return this.#secret;
  }
}

const c = new Counter();
console.log(c.bump(), c.peek());   // 1 hidden
console.log(c.#secret);            // SyntaxError
</code></pre>"#,
        r#"<p><code class="tp">#secret</code> 的私有是<b>编译期</b>保证的：解析器直接拒绝类外部的访问，运行时无法绕过。这和「下划线前缀」的约定完全不同——后者只是礼貌，前者是语言强制。</p>"#,
        r#"<h3>继承与 super</h3>"#,
        r#"<p><code class="kw">extends</code> 建立继承关系。<code class="kw">super()</code> 调用父类构造函数，<b>必须在访问 <code class="kw">this</code> 之前</b>调用；<code class="tp">super.method()</code> 调用父类方法。子类不写构造函数时，会自动生成一个转发所有参数的版本。</p>"#,
        r#"<pre><code>class Entity {
  constructor(name) {
    this.name = name;
  }

  describe() {
    return `实体 ${this.name}`;
  }
}

class Monster extends Entity {
  constructor(name, hp) {
    super(name);            // 必须先调用
    this.hp = hp;
  }

  describe() {
    return `${super.describe()}，生命 ${this.hp}`;
  }
}

console.log(new Monster("史莱姆", 20).describe());
// 实体 史莱姆，生命 20
</code></pre>"#,
        r#"<p>如果子类构造函数里在 <code class="kw">super()</code> 之前访问 <code class="kw">this</code>，会得到 <code class="tp">ReferenceError</code>。原因是：<code class="kw">this</code> 由父类构造函数创建，在它运行之前根本不存在。这个错误信息看起来奇怪，但原因很直接。</p>"#,
        r#"<h3>getter、setter 与静态成员</h3>"#,
        r#"<p><code class="kw">get</code> 和 <code class="kw">set</code> 让方法以属性形式被访问，可以做校验或计算。静态成员用 <code class="kw">static</code> 声明，属于类本身而不是实例，常用于工厂方法和常量。</p>"#,
        r#"<pre><code>class Account {
  #balance = 0;

  get balance() {
    return this.#balance;
  }

  set balance(v) {
    if (v &lt; 0) throw new RangeError("余额不能为负");
    this.#balance = v;
  }

  static fromCents(cents) {
    const a = new Account();
    a.balance = cents / 100;
    return a;
  }
}

const a = Account.fromCents(1250);
console.log(a.balance);      // 12.5
a.balance = -1;              // RangeError
</code></pre>"#,
        r#"<p><code class="tp">fromCents</code> 是「替代构造器」的标准写法：静态方法 + 返回实例。它比让构造函数接受一堆布尔标志清楚得多。注意 getter 和 setter 是同一个属性名，不能重复声明两次。</p>"#,
        r#"<h3>原型链：class 下面的真相</h3>"#,
        r#"<p>每个对象都有一个内部链接指向它的原型，属性查找沿着这条链向上走，直到 <code class="kw">null</code>。方法之所以能被所有实例共享，是因为它们挂在 <code class="tp">Guardian.prototype</code> 上，而不是每个实例各存一份。</p>"#,
        r#"<pre><code>class Guardian {
  constructor(name) { this.name = name; }
  describe() { return this.name; }
}

const g = new Guardian("Ferris");

console.log(Object.getPrototypeOf(g) === Guardian.prototype);  // true
console.log(g.hasOwnProperty("name"));        // true
console.log(g.hasOwnProperty("describe"));    // false —— 在原型上
console.log("describe" in g);                 // true —— 沿链查找
</code></pre>"#,
        r#"<p><code class="tp">hasOwnProperty</code> 只看对象自己，<code class="kw">in</code> 会沿原型链。这个区别在遍历时很重要：<code class="kw">for...in</code> 会列出继承来的可枚举属性，所以遍历对象通常该用 <code class="tp">Object.keys()</code>。</p>"#,
        r#"<h3>组合优于继承</h3>"#,
        r#"<p>继承表达的是「是一种」，组合表达的是「有一个」。当层级超过两层，或者你发现自己在写「子类只是为了复用一段代码」时，组合几乎总是更好的选择——它更灵活，也不会因为父类改动而连锁崩溃。</p>"#,
        r#"<pre><code>// 继承：Guardian 被迫拥有 fly
class FlyingGuardian extends Guardian {
  fly() { return `${this.name} 起飞`; }
}

// 组合：能力是独立的对象
const canFly = {
  fly() { return `${this.name} 起飞`; },
};

class Scout {
  constructor(name) {
    this.name = name;
    Object.assign(this, canFly);
  }
}

console.log(new Scout("Ferris").fly());   // Ferris 起飞
</code></pre>"#,
        r#"<p><code class="tp">Object.assign(this, canFly)</code> 把方法混入实例。这是「混入（mixin）」的最简形式，比多重继承更容易推理，也不会造成菱形继承问题。</p>"#,
        r#"<h3>什么时候不该用类</h3>"#,
        r#"<p>类适合「多个实例各自持有状态」和「需要多态」。如果一个「类」只有一个方法、没有状态，它应该是一个函数；如果它只是装几个字段，一个对象字面量或 <code class="tp">Object.freeze()</code> 就够了。JavaScript 的函数和对象足够强，不必把一切都塞进类里。</p>"#,
        r#"<pre><code>// 不需要类
const config = Object.freeze({ port: 3000, host: "localhost" });

// 需要类：每个实例有独立状态
class RateLimiter {
  #hits = new Map();
  constructor(limit) { this.limit = limit; }
  allow(key) {
    const n = (this.#hits.get(key) ?? 0) + 1;
    this.#hits.set(key, n);
    return n &lt;= this.limit;
  }
}
</code></pre>"#,
        r#"<p>到这里，Node 这条线走完了：值、控制流、容器、函数、异步、模块、类。真正的掌握不来自记住语法，而来自知道<b>每种机制为什么存在</b>——异步是为了不阻塞，模块是为了可组合，类是为了把状态和行为绑在一起。知道原因，你就能在需要时正确地放弃它们。</p>"#,
    ],
};

pub static ZH_ARTICLES: &[Article] = &[
    ZH_BASICS,
    ZH_FLOW,
    ZH_COLLECTIONS,
    ZH_FUNCTIONS,
    ZH_ASYNC,
    ZH_MODULES,
    ZH_OOP,
];

pub fn find_zh(chapter_id: &str) -> Option<&'static Article> {
    ZH_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}
