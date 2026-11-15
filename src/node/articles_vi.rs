//! Vietnamese editions of the Node.js Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Vietnamese.

use crate::node::articles::Article;

pub const VI_CH01: Article = Article {
    chapter_id: "basics",
    lang: "vi",
    title: "Những bước đầu trong terminal",
    paragraphs: &[
            r#"<p>Node.js không phải một ngôn ngữ mới mà là một <b>runtime</b>: nó mang động cơ V8 của Chrome ra khỏi trình duyệt và gắn thêm những thứ trình duyệt không cho bạn — hệ tệp, mạng, tiến trình. Bạn vẫn viết JavaScript, nhưng giờ nó đọc ghi được đĩa và lắng nghe được cổng mạng.</p>"#,
            r#"<pre><code>// hello.js
console.log("Hello, Ferris!");
console.log(process.version);
</code></pre>"#,
            r#"<h3>Runtime, không phải framework</h3>"#,
            r#"<pre><code>const name = "Ferris";     // cannot be rebound
let energy = 100;         // can be reassigned
energy += 50;

{
  let inner = 1;          // invisible outside this block
}
// console.log(inner);    // ReferenceError
</code></pre>"#,
            r#"<p>Điều này giải thích nhiều thiết kế của Node. JavaScript trong trình duyệt có <code class="tp">window</code> và <code class="tp">document</code>; Node không có hai thứ đó, thay vào đó là <code class="tp">globalThis</code> và một loạt module: <code class="tp">fs</code>, <code class="tp">path</code>, <code class="tp">http</code>, <code class="tp">process</code>. Code nào phụ thuộc <code class="tp">document</code> sẽ chết ngay trong Node.</p>"#,
            r#"<pre><code>console.log(typeof 42);        // "number"
console.log(typeof "crab");    // "string"
console.log(typeof true);      // "boolean"
console.log(typeof undefined); // "undefined"
console.log(typeof null);      // "object"  — a 1995 bug, frozen forever
console.log(typeof []);        // "object"  — arrays are objects
</code></pre>"#,
            r#"<p><code class="tp">console.log</code> ở đây ghi ra <b>stdout</b>, không phải console của trình duyệt — cùng tên, hành vi tương tự, nhưng đích khác. Đó cũng là lý do chương trình Node nối được vào ống lệnh của hệ điều hành.</p>"#,
            r#"<pre><code>console.log(0.1 + 0.2);            // 0.30000000000000004
console.log(Number.isInteger(5));  // true
console.log(Number("7"));          // 7
console.log(parseInt("42px", 10)); // 42 — stops at the first non-digit
console.log(Number("42px"));       // NaN — the whole string must parse
</code></pre>"#,
            r#"<h3>let và const, và var nên bỏ</h3>"#,
            r#"<pre><code>const name = "Ferris";
const greeting = `Hello, ${name}!
Welcome to the oasis.`;

console.log(greeting.length);
console.log("🦀".length);        // 2 — two UTF-16 units
console.log([..."🦀"].length);   // 1 — one code point
</code></pre>"#,
            r#"<p><code class="kw">let</code> khai báo biến gán lại được, <code class="kw">const</code> khai báo ràng buộc không gán lại được. <code class="kw">var</code> là di sản ES5: phạm vi hàm, được nâng lên đầu, cho phép khai báo trùng — ba tính chất cộng lại sinh ra rất nhiều lỗi. Code hiện đại không nên còn <code class="kw">var</code>.</p>"#,
            r#"<pre><code>let a;                    // undefined
const b = null;           // null, on purpose

console.log(a === undefined); // true
console.log(b === null);      // true
console.log(Boolean(a), Boolean(b)); // false false
console.log(b?.name);         // undefined, no crash
</code></pre>"#,
            r#"<p>Điểm quan trọng nhất: <code class="kw">const</code> khoá <b>ràng buộc</b>, không khoá <b>giá trị</b>. Bạn không thể trỏ <code class="tp">list</code> sang mảng khác, nhưng sửa nội dung mảng thì hoàn toàn được. Muốn bất biến thật, phải dùng <code class="tp">Object.freeze()</code> — và nó cũng chỉ đóng băng một lớp.</p>"#,
            r#"<h3>Bảy kiểu nguyên thuỷ, một kiểu đối tượng</h3>"#,
            r#"<p>JavaScript có ít kiểu: <code class="tp">string</code>, <code class="tp">number</code>, <code class="tp">boolean</code>, <code class="tp">undefined</code>, <code class="tp">null</code>, <code class="tp">symbol</code>, <code class="tp">bigint</code> là giá trị nguyên thuỷ; còn lại đều là <code class="tp">object</code>, kể cả mảng và hàm. Nguyên thuỷ truyền theo giá trị, đối tượng truyền theo tham chiếu.</p>"#,
            r#"<p><code class="tp">typeof null === "object"</code> là lỗi có từ phiên bản đầu năm 1995. Sửa nó sẽ phá vỡ quá nhiều code đang chạy, nên nó tồn tại mãi. Muốn kiểm tra <code class="tp">null</code>, dùng <code class="tp">value === null</code>; muốn kiểm tra mảng, dùng <code class="tp">Array.isArray(value)</code>.</p>"#,
            r#"<h3>Chỉ có một kiểu số</h3>"#,
            r#"<p>JavaScript không phân biệt số nguyên và số thực — mọi số đều là số thực 64 bit IEEE-754. Hệ quả: <code class="tp">0.1 + 0.2 !== 0.3</code>, và số nguyên an toàn dừng ở 2^53 - 1. Cần số thập phân chính xác thì dùng thư viện; cần số nguyên khổng lồ thì dùng <code class="tp">BigInt</code>.</p>"#,
            r#"<p><code class="tp">parseInt</code> đọc từ trái sang tới ký tự không phải số đầu tiên rồi dừng, nên <code class="tp">"42px"</code> cho <code class="tp">42</code>. <code class="tp">Number()</code> đòi cả chuỗi hợp lệ, nếu không thì <code class="tp">NaN</code>. Chọn cái nào là chọn giữa dễ dãi và nghiêm khắc.</p>"#,
            r#"<h3>Template literal</h3>"#,
            r#"<p>Chuỗi trong dấu huyền xuống dòng được, nội suy được, lồng nhau được. Biểu thức đặt trong <code class="tp">${}</code>. Nó rõ hơn nhiều so với nối bằng <code class="tp">+</code> vì không có nhiễu dấu ngoặc và dấu cộng.</p>"#,
            r#"<p>Khả năng xuống dòng có tác dụng phụ: thụt lề được giữ nguyên. Một template nhiều dòng viết trong hàm có thụt lề bốn dấu cách sẽ mang theo bốn dấu cách mỗi dòng. Dùng <code class="tp">.trim()</code> hoặc viết sát lề trái để tránh.</p>"#,
            r#"<h3>null, undefined và chân lý</h3>"#,
            r#"<p><code class="tp">undefined</code> là «chưa gán», <code class="tp">null</code> là «cố ý không có giá trị». Ngôn ngữ tự sinh ra <code class="tp">undefined</code> (biến chưa khai báo, thuộc tính thiếu, hàm không <code class="kw">return</code>); <code class="tp">null</code> phải do bạn viết ra. Cả hai đều là giả.</p>"#,
            r#"<p>Điểm phản trực giác nhất: mảng rỗng và đối tượng rỗng đều là <b>đúng</b>. Nên <code class="kw">if (arr)</code> luôn đúng dù mảng rỗng; muốn hỏi «có phần tử không», phải viết <code class="tp">arr.length &gt; 0</code>. Cái bẫy này sinh ra lỗi mỗi năm.</p>"#,
    ],
};

pub const VI_CH02: Article = Article {
    chapter_id: "flow",
    lang: "vi",
    title: "Dòng sông logic",
    paragraphs: &[
            r#"<p>Cú pháp điều khiển của JavaScript vay từ C, nhưng sau hơn hai mươi năm đã mọc thêm vài hình dạng riêng: phạm vi khối, nhãn nhảy, <code class="kw">for...of</code>, và một bộ quy tắc chân lý rất dễ dùng sai. Chương này làm rõ chúng.</p>"#,
            r#"<pre><code>const energy = 80;
const mood = energy > 50 ? "strong" : "tired";

if (energy > 50) {
  console.log("strong");
} else {
  console.log("tired");
}
</code></pre>"#,
            r#"<h3>if / else if / else</h3>"#,
            r#"<pre><code>console.log(Boolean([]));      // true  — empty array is truthy!
console.log(Boolean({}));      // true
console.log([].length === 0);  // the honest check

console.log(1 == "1");         // true  — coercion
console.log(1 === "1");        // false — different types
console.log(null == undefined);  // true
console.log(null === undefined); // false
</code></pre>"#,
            r#"<p>Điều kiện trong ngoặc tròn, khối lệnh trong ngoặc nhọn. Khác Python, thụt lề ở đây không có nghĩa — ngoặc nhọn mới quyết định. Một dòng thì bỏ ngoặc được, nhưng <b>đừng</b> bỏ: thêm một dòng mà quên ngoặc là tai nạn kinh điển.</p>"#,
            r#"<pre><code>const name = input || "anonymous";   // "" also falls back
const count = input ?? 0;            // 0 and "" are kept
const user = data &amp;&amp; data.user;      // safe access before optional chaining

console.log(0 || "default");         // "default"
console.log(0 ?? "default");         // 0
</code></pre>"#,
            r#"<p>JavaScript <b>không</b> có so sánh chuỗi: <code class="tp">0 &lt; x &lt; 10</code> hợp lệ nhưng sai nghĩa — nó tính <code class="tp">0 &lt; x</code> ra boolean rồi so boolean với 10, kết quả luôn đúng. Phải viết <code class="tp">x &gt; 0 &amp;&amp; x &lt; 10</code>.</p>"#,
            r#"<pre><code>let n = 3;
while (n &gt; 0) { console.log(n); n--; }

do {
  console.log("at least once");
} while (false);

for (let i = 0; i &lt; 3; i++) {
  console.log(i);
}
</code></pre>"#,
            r#"<h3>Toán tử ba ngôi và ngắt mạch</h3>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
for (const spell of spells) console.log(spell);   // values
for (const index in spells) console.log(index);   // "0", "1" — keys as strings

for (const [i, spell] of spells.entries()) {
  console.log(i, spell);
}
</code></pre>"#,
            r#"<p><code class="tp">cond ? a : b</code> là biểu thức, đặt được ở mọi nơi cần giá trị. Nó hợp cho «chọn một trong hai» đơn giản; lồng ba tầng thì nên đổi sang <code class="kw">if</code> hoặc bảng tra.</p>"#,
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
            r#"<p><code class="tp">||</code> trả về vế phải khi vế trái là giả, nên <code class="tp">0</code> và <code class="tp">""</code> cũng bị thay. <code class="tp">??</code> (nullish coalescing, ES2020) chỉ thay khi vế trái là <code class="tp">null</code> hoặc <code class="tp">undefined</code> — đây mới là ngữ nghĩa «giá trị mặc định» mà bạn thường muốn.</p>"#,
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
            r#"<h3>switch và rơi xuống có chủ ý</h3>"#,
            r#"<pre><code>const label = (n) =&gt; (n === 1 ? "item" : "items");
const html = `&lt;span&gt;${count} ${label(count)}&lt;/span&gt;`;
</code></pre>"#,
            r#"<p><code class="kw">switch</code> so nghiêm ngặt từng <code class="kw">case</code>, khớp thì chạy tới <code class="kw">break</code>. Quên <code class="kw">break</code> sẽ «rơi» sang nhánh sau — thỉnh thoảng hữu ích (nhiều giá trị dùng chung logic), nhưng phần lớn là lỗi.</p>"#,
            r#"<p><code class="kw">case</code> dùng <code class="tp">===</code>, nên <code class="tp">case "1"</code> không khớp số <code class="tp">1</code>. Và sau <code class="kw">case</code> phải là biểu thức, không viết được khoảng. Cần kiểm tra khoảng thì <code class="kw">if/else</code> hợp hơn.</p>"#,
            r#"<h3>Bốn kiểu for</h3>"#,
            r#"<p>JavaScript có bốn cách lặp, mỗi cách một việc: <code class="tp">for(;;)</code> đếm, <code class="kw">for...of</code> duyệt <b>giá trị</b>, <code class="kw">for...in</code> duyệt <b>tên khoá</b>, <code class="tp">forEach</code> là phương thức của mảng. Dùng sai chỗ sẽ ra kết quả kỳ quái.</p>"#,
            r#"<p><code class="kw">for...in</code> duyệt cả thuộc tính <b>thừa hưởng</b> và có thể liệt kê; với mảng nó cho chỉ số dạng chuỗi <code class="tp">"0"</code>, <code class="tp">"1"</code>. Duyệt mảng hãy dùng <code class="kw">for...of</code> hoặc <code class="tp">forEach</code>.</p>"#,
            r#"<h3>while và do...while</h3>"#,
            r#"<p><code class="kw">while</code> kiểm tra trước rồi chạy, có thể không chạy lần nào; <code class="kw">do...while</code> chạy trước rồi kiểm tra, ít nhất một lần. Cái sau hợp với «phải thử ít nhất một lần», như đọc dữ liệu cho tới khi hợp lệ.</p>"#,
            r#"<p>JavaScript có <code class="tp">++</code> và <code class="tp">--</code>, và <code class="tp">i++</code> khác <code class="tp">++i</code>: cái đầu trả giá trị cũ rồi tăng, cái sau tăng rồi trả. Trong câu lệnh riêng chúng như nhau; trong biểu thức thì khác.</p>"#,
            r#"<h3>break, continue và nhãn</h3>"#,
    ],
};

pub const VI_CH03: Article = Article {
    chapter_id: "collections",
    lang: "vi",
    title: "Niên giám của mảng",
    paragraphs: &[
            r#"<p>JavaScript chỉ có một container thật: đối tượng. Mảng là đối tượng, hàm là đối tượng, <code class="kw">Map</code> và <code class="kw">Set</code> cũng là đối tượng. Hiểu điều đó thì nhiều câu hỏi «vì sao hành vi lạ thế» tự tan. Nhưng khi viết code, bạn sẽ dùng bốn hình dạng khác nhau: mảng, đối tượng thường, <code class="kw">Map</code>, <code class="kw">Set</code>.</p>"#,
            r#"<pre><code>const spells = ["fire", "ice"];
console.log(Array.isArray(spells));  // true
console.log(spells.length);          // 2

spells[4] = "wind";
console.log(spells.length);          // 5 — three holes
console.log(spells);                 // ["fire", "ice", &lt;2 empty items&gt;, "wind"]
</code></pre>"#,
            r#"<h3>Mảng là đối tượng có chỉ số</h3>"#,
            r#"<pre><code>const a = [3, 1, 2];
const b = a.sort();          // sorts IN PLACE and returns the same array
console.log(a === b);        // true — same object!

const c = [...a].sort();     // a copy, sorted separately
console.log(a === c);        // false

const d = a.slice(0, 2);     // new array, a untouched
</code></pre>"#,
            r#"<p>Chỉ số bắt đầu từ 0, <code class="tp">length</code> tự cập nhật. Mảng có rất nhiều phương thức, nhưng phải phân biệt rõ <b>cái nào sửa mảng gốc, cái nào trả mảng mới</b> — đây là nơi tác dụng phụ ngoài ý sinh ra nhiều nhất.</p>"#,
            r#"<pre><code>const nums = [1, 2, 3, 4];

const doubled = nums.map((n) =&gt; n * 2);        // [2, 4, 6, 8]
const evens = nums.filter((n) =&gt; n % 2 === 0);  // [2, 4]
const sum = nums.reduce((acc, n) =&gt; acc + n, 0); // 10
</code></pre>"#,
            r#"<p><code class="tp">at(-1)</code> là ES2022, thay cho <code class="tp">arr[arr.length - 1]</code>. Lưu ý <code class="tp">arr[-1]</code> là <code class="kw">undefined</code> — nó bị coi là tên thuộc tính, không phải chỉ số.</p>"#,
            r#"<pre><code>const bag = ["rope", "torch", "rope"];
const counts = bag.reduce((acc, item) =&gt; {
  acc[item] = (acc[item] || 0) + 1;
  return acc;
}, {});                        // { rope: 2, torch: 1 }
</code></pre>"#,
            r#"<h3>Những phương thức không sửa mảng gốc</h3>"#,
            r#"<pre><code>const original = { name: "Ferris", tags: ["crab"] };
const copy = { ...original };
copy.tags.push("garden");

console.log(original.tags);      // ["crab", "garden"] — shared!

const deep = structuredClone(original);
deep.tags.push("safe");
console.log(original.tags);      // ["crab", "garden"] — untouched
</code></pre>"#,
            r#"<p><code class="tp">map</code>, <code class="tp">filter</code>, <code class="tp">slice</code>, <code class="tp">concat</code>, <code class="tp">flat</code> đều trả <b>mảng mới</b>. Code phong cách hàm gần như chỉ dùng những cái này, vì chúng ghép được, kiểm thử được, và không tạo tác dụng phụ ở nơi khác.</p>"#,
            r#"<pre><code>const bag = { coins: 10, gems: 3, owner: "Ferris" };
const { coins, gems = 0, owner: who } = bag;
console.log(coins, gems, who);   // 10 3 Ferris

function draw({ x = 0, y = 0, color = "black" } = {}) {
  return `${color} at ${x},${y}`;
}
console.log(draw({ x: 1, y: 2 })); // "black at 1,2"
</code></pre>"#,
            r#"<p><code class="tp">slice</code> có tham số thứ hai là điểm <b>không</b> tính, giống Python. <code class="tp">splice</code> nghe rất giống nhưng lại phá huỷ — nó xoá sửa mảng gốc và trả về phần bị xoá. Hai cái tên chỉ khác một chữ cái mà nghĩa ngược nhau.</p>"#,
            r#"<pre><code>const prices = { rope: 5, torch: 8 };
const cheap = Object.entries(prices)
  .filter(([, price]) =&gt; price &lt; 6)
  .map(([name]) =&gt; name);       // ["rope"]

console.log(Object.fromEntries([["a", 1]])); // { a: 1 }
</code></pre>"#,
            r#"<h3>Những phương thức sửa mảng gốc</h3>"#,
            r#"<pre><code>const seen = new Set();
seen.add("a"); seen.add("a");
console.log(seen.size);          // 1
console.log(seen.has("a"));      // true

const cache = new Map();
cache.set("user:1", { name: "Ferris" });
console.log(cache.get("user:1").name); // Ferris

console.log([...new Set([1, 1, 2])]); // [1, 2] — dedupe
</code></pre>"#,
            r#"<p><code class="tp">push</code>/<code class="tp">pop</code> ở cuối, <code class="tp">shift</code>/<code class="tp">unshift</code> ở đầu, <code class="tp">splice</code> ở giữa, <code class="tp">sort</code> và <code class="tp">reverse</code> sắp xếp tại chỗ, <code class="tp">fill</code> điền. Chúng trả về chính mảng (trừ <code class="tp">push</code> trả độ dài mới), nên nối chuỗi được — cũng là lý do chúng dễ gài bẫy.</p>"#,
            r#"<p><code class="tp">sort()</code> không tham số chuyển phần tử thành chuỗi rồi so từ điển, nên <code class="tp">100</code> đứng trước <code class="tp">9</code>. Sắp xếp số phải truyền <code class="tp">(a, b) =&gt; a - b</code>. Gần như ai cũng từng vấp một lần.</p>"#,
            r#"<h3>Đối tượng: cặp khoá–giá trị</h3>"#,
            r#"<p>Đối tượng thường viết bằng ngoặc nhọn, khoá là chuỗi hoặc Symbol. Đọc thuộc tính không tồn tại cho <code class="kw">undefined</code>, không báo lỗi. Chuỗi tuỳ chọn <code class="tp">?.</code> làm việc truy cập sâu an toàn, <code class="tp">??</code> cho giá trị mặc định.</p>"#,
            r#"<p><code class="tp">?.</code> chỉ ngắt mạch khi vế trái là <code class="tp">null</code> hoặc <code class="tp">undefined</code>, và trả <code class="kw">undefined</code>. Nó không che <code class="tp">0</code> hay chuỗi rỗng, nên chính xác hơn chuỗi <code class="tp">&amp;&amp;</code>.</p>"#,
            r#"<h3>Bóc gói và trải</h3>"#,
            r#"<p>Bóc gói cho phép lấy giá trị ra khỏi mảng hoặc đối tượng và đặt tên; toán tử trải <code class="tp">...</code> mở một đối tượng lặp ra. Ghép hai thứ lại là viết được code «lấy một phần, đổi một phần, giữ phần còn lại» rất gọn.</p>"#,
            r#"<p>Trải đối tượng là <b>sao chép nông</b>: đối tượng lồng bên trong vẫn chia sẻ tham chiếu. Muốn sao sâu, dùng <code class="tp">structuredClone(obj)</code> (Node 17+) hoặc <code class="tp">JSON.parse(JSON.stringify(obj))</code> — cách sau có vấn đề với ngày tháng và <code class="kw">undefined</code>.</p>"#,
            r#"<h3>Map và Set</h3>"#,
    ],
};

pub const VI_CH04: Article = Article {
    chapter_id: "functions",
    lang: "vi",
    title: "Xưởng của callback",
    paragraphs: &[
            r#"<p>Hàm trong JavaScript «nặng» hơn ở hầu hết ngôn ngữ: nó là đối tượng, truyền đi được, trả về được, gắn thuộc tính được; nó bắt biến ở nơi định nghĩa thành closure; và nó có <code class="kw">this</code> do <b>cách gọi</b> quyết định. Ba điều đó là nơi mạnh nhất và cũng là nơi dễ sai nhất.</p>"#,
            r#"<pre><code>console.log(greet("Ferris"));   // works — declaration is hoisted

function greet(name) {
  return "Hello, " + name;
}

const later = function (name) { return "Hi, " + name; };
const arrow = (name) =&gt; `Hey, ${name}`;

console.log([greet, later, arrow].map((fn) =&gt; fn("Ferris")));
</code></pre>"#,
            r#"<h3>Ba cách viết</h3>"#,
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
            r#"<p>Khai báo hàm được nâng lên (gọi được trước khi định nghĩa), biểu thức hàm thì không, hàm mũi tên cũng không. Hàm mũi tên không có <code class="kw">this</code> và <code class="kw">arguments</code> riêng, không dùng làm constructor được.</p>"#,
            r#"<pre><code>function greet(name, greeting = "Hello", punctuation = "!") {
  return `${greeting}, ${name}${punctuation}`;
}

function total(...numbers) {
  return numbers.reduce((a, b) =&gt; a + b, 0);
}

console.log(greet("Ferris"));      // "Hello, Ferris!"
console.log(total(1, 2, 3));       // 6
</code></pre>"#,
            r#"<p>Hàm mũi tên bỏ <code class="kw">return</code> và ngoặc nhọn khi chỉ có một biểu thức; muốn trả về object literal thì phải bọc ngoặc tròn: <code class="tp">() =&gt; ({ a: 1 })</code>, nếu không ngoặc nhọn bị hiểu là thân hàm.</p>"#,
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
            r#"<h3>Tham số, arguments và mặc định</h3>"#,
            r#"<pre><code>for (var i = 0; i &lt; 3; i++) setTimeout(() =&gt; console.log(i)); // 3 3 3
for (let j = 0; j &lt; 3; j++) setTimeout(() =&gt; console.log(j)); // 0 1 2
</code></pre>"#,
            r#"<p>JavaScript không kiểm tra số tham số: thiếu thì <code class="kw">undefined</code>, thừa thì bị bỏ qua (nhưng vẫn thấy trong <code class="kw">arguments</code>). ES6 thêm tham số mặc định và tham số còn lại, làm việc này kiểm soát được.</p>"#,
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
            r#"<p>Mặc định chỉ áp dụng khi đối số là <code class="kw">undefined</code>; truyền <code class="kw">null</code> không kích hoạt. Khác biệt này hay sinh lỗi, nhất là khi tầng trên dùng <code class="kw">null</code> để nói «không có». Muốn bắt cả hai, viết <code class="tp">name ?? "khách"</code>.</p>"#,
            r#"<pre><code>function who() { return this?.name ?? "nobody"; }

const crab = { name: "Ferris", who };
console.log(crab.who());        // "Ferris"
console.log(who());             // "nobody"

const bound = who.bind(crab);
console.log(bound());           // "Ferris"
console.log(who.call(crab));    // "Ferris"
</code></pre>"#,
            r#"<h3>Closure</h3>"#,
            r#"<pre><code>// pure
const add = (a, b) =&gt; a + b;

// impure: depends on and changes the outside world
let total = 0;
function addToTotal(n) {
  total += n;
  return total;
}
</code></pre>"#,
            r#"<p>Closure là «hàm nhớ môi trường nơi nó sinh ra». Mỗi lần gọi hàm ngoài, một bộ biến mới được tạo, và hàm trong bắt lấy bộ của riêng nó. Điều này làm nên «trạng thái riêng tư» và «hàm nhà máy».</p>"#,
            r#"<p>Hai closure tạo từ hai lần gọi khác nhau giữ hai biến độc lập. Đây chính là nền của mẫu module: giấu trạng thái trong closure, chỉ lộ ra các hàm thao tác trên nó.</p>"#,
            r#"<h3>this và bốn cách ràng buộc</h3>"#,
            r#"<p><code class="kw">this</code> không do nơi định nghĩa mà do <b>cách gọi</b>: gọi như phương thức → đối tượng đó; gọi như hàm thường → <code class="kw">undefined</code> ở chế độ nghiêm ngặt; qua <code class="tp">call</code>/<code class="tp">apply</code>/<code class="tp">bind</code> → thứ bạn chỉ định; qua <code class="kw">new</code> → đối tượng mới.</p>"#,
            r#"<p>Khi truyền phương thức đi làm callback, <code class="kw">this</code> gần như chắc chắn mất. Ba cách sửa: <code class="tp">bind</code>, hàm mũi tên, hoặc viết phương thức dưới dạng trường mũi tên.</p>"#,
            r#"<h3>Khác biệt thật của hàm mũi tên</h3>"#,
            r#"<p>Hàm mũi tên <b>không có <code class="kw">this</code> riêng</b>: nó thừa hưởng từ phạm vi ngoài. Nên trong callback, mũi tên thường đúng là thứ bạn muốn; còn khi định nghĩa phương thức cho đối tượng, mũi tên sẽ trỏ sai.</p>"#,
            r#"<h3>Hàm bậc cao</h3>"#,
            r#"<p>Hàm nhận hàm hoặc trả về hàm gọi là hàm bậc cao. <code class="tp">map</code>, <code class="tp">filter</code>, <code class="tp">reduce</code> đều là. Tự viết cũng dễ, và đó là cách chính để «tách cấu trúc lặp ra khỏi logic cụ thể».</p>"#,
    ],
};

pub const VI_CH05: Article = Article {
    chapter_id: "async",
    lang: "vi",
    title: "Thuỷ triều bất đồng bộ",
    paragraphs: &[
            r#"<p>Lời hứa cốt lõi của Node là «dùng một tuyến xử lý nhiều việc đồng thời». Nghe như phép thuật, nhưng thực ra chỉ là một quy tắc: <b>đừng bao giờ chặn</b>. Mọi việc tốn thời gian đều giao cho hệ điều hành hoặc thread pool, tuyến chính tiếp tục làm việc khác.</p>"#,
            r#"<pre><code>console.log("1");
setTimeout(() =&gt; console.log("2"), 0);
console.log("3");
// 1 3 2 — the timer callback runs after the current stack
</code></pre>"#,
            r#"<h3>Một tuyến và vòng lặp sự kiện</h3>"#,
            r#"<pre><code>const fs = require("node:fs");

fs.readFile("notes.txt", "utf8", (err, text) =&gt; {
  if (err) {
    console.error("failed:", err.message);
    return;
  }
  console.log(text);
});
</code></pre>"#,
            r#"<p>JavaScript chỉ có một ngăn xếp thực thi, nên mỗi lúc chỉ chạy một đoạn code. Vòng lặp sự kiện lấy callback từ hàng đợi khi ngăn xếp rỗng. Macro-task (hẹn giờ, callback IO) đi từng vòng; micro-task (<code class="tp">.then</code> của Promise, <code class="tp">queueMicrotask</code>) được xả hết ở cuối mỗi vòng.</p>"#,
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
            r#"<p><code class="tp">setTimeout(..., 0)</code> không phải «ngay lập tức» mà là «macro-task kế tiếp»; callback Promise là micro-task, chạy ngay sau macro-task hiện tại và trước mọi hẹn giờ. Hiểu «micro trước macro» là dự đoán được thứ tự của gần như mọi đoạn code bất đồng bộ.</p>"#,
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
            r#"<h3>Callback và cái hố của nó</h3>"#,
            r#"<pre><code>// slow: 200 ms
const user = await loadUser(1);
const bag = await loadBag(1);

// fast: ~100 ms
const [u, b] = await Promise.all([loadUser(1), loadBag(1)]);
</code></pre>"#,
            r#"<p>API Node thời đầu đều dùng callback: <code class="tp">fs.readFile(path, (err, data) =&gt; {})</code>. Quy ước là «lỗi trước» — tham số đầu luôn là lỗi. Quy ước tốt, nhưng lồng vài tầng là code mọc sang phải thành kim tự tháp.</p>"#,
            r#"<pre><code>const results = await Promise.allSettled([loadUser(1), loadUser(-1)]);
// [{status:"fulfilled",...}, {status:"rejected",...}]

const timeout = new Promise((_, reject) =&gt;
  setTimeout(() =&gt; reject(new Error("timeout")), 500));
const user = await Promise.race([loadUser(1), timeout]);
</code></pre>"#,
            r#"<p>Vấn đề không chỉ là xấu. Xử lý lỗi bị lặp ba lần, quên một chữ <code class="kw">return</code> là luồng chạy tiếp, và không bắt được bằng <code class="kw">try/catch</code> vì ngoại lệ xảy ra ở ngăn xếp khác. Promise sinh ra để giải quyết đúng chỗ này.</p>"#,
            r#"<pre><code>setTimeout(() =&gt; console.log("timeout"), 0);
Promise.resolve().then(() =&gt; console.log("promise"));
console.log("sync");
// sync, promise, timeout
</code></pre>"#,
            r#"<h3>Ba trạng thái của Promise</h3>"#,
            r#"<pre><code>const id = setInterval(() =&gt; console.log("tick"), 1000);
setTimeout(() =&gt; clearInterval(id), 3500);

const res = await fetch("https://example.com/data.json");
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const data = await res.json();
</code></pre>"#,
            r#"<p>Promise là hộp chứa «giá trị tương lai», trạng thái chỉ đi một chiều: <b>pending → fulfilled</b> hoặc <b>pending → rejected</b>. <code class="tp">.then</code> đăng ký xử lý thành công, <code class="tp">.catch</code> xử lý thất bại, <code class="tp">.finally</code> chạy dù thế nào.</p>"#,
            r#"<p><code class="tp">.then</code> trả về Promise <b>mới</b>, nên nối chuỗi được. Nếu callback trả về một giá trị, nó thành đầu vào của <code class="tp">.then</code> kế; nếu trả về Promise, nó được tự động mở ra. Quy tắc này làm chuỗi trở nên tự nhiên.</p>"#,
            r#"<h3>async/await</h3>"#,
            r#"<p>Hàm <code class="kw">async</code> luôn trả về Promise; <code class="kw">await</code> tạm dừng hàm, chờ Promise xong rồi lấy giá trị. Nó không thêm cơ chế mới, chỉ viết chuỗi <code class="tp">.then</code> theo dạng trông như đồng bộ — nên bạn dùng được <code class="kw">try/catch</code>.</p>"#,
            r#"<p>Lưu ý hai <code class="kw">await</code> liên tiếp là <b>tuần tự</b>: cái thứ hai chờ cái thứ nhất. Nếu hai việc độc lập, đây là lãng phí. Đổi sang <code class="tp">Promise.all</code> thì tổng thời gian từ «tổng hai» thành «max hai».</p>"#,
            r#"<h3>Xử lý lỗi</h3>"#,
            r#"<p>Ngoại lệ trong hàm <code class="kw">async</code> trở thành Promise bị từ chối. Bọc <code class="kw">await</code> trong <code class="kw">try/catch</code> là bắt được; quên bọc thì thành «unhandled rejection», và Node mặc định sẽ kết thúc tiến trình.</p>"#,
            r#"<p>Dòng <code class="kw">throw err</code> ở cuối khối catch rất quan trọng: chỉ xử lý mã lỗi bạn hiểu, còn lại để nó nổi lên. Nuốt hết mọi thứ là giấu bug đi.</p>"#,
            r#"<h3>Đồng thời: all và allSettled</h3>"#,
    ],
};

pub const VI_CH06: Article = Article {
    chapter_id: "modules",
    lang: "vi",
    title: "Chợ của package",
    paragraphs: &[
            r#"<p>Khi chương trình lớn lên, việc đầu tiên là chia nhỏ. Node có hai hệ module: CommonJS lâu đời (<code class="tp">require</code>) và ES Modules theo chuẩn (<code class="kw">import</code>). Chúng cùng tồn tại nhiều năm, và hiểu khác biệt giúp bạn không lạc trong bất kỳ mã nguồn nào.</p>"#,
            r#"<pre><code>// bag.js
const coins = 10;
function add(n) { return coins + n; }

module.exports = { coins, add };

// app.js
const bag = require("./bag.js");
console.log(bag.add(5));      // 15
</code></pre>"#,
            r#"<h3>CommonJS</h3>"#,
            r#"<pre><code>// bag.mjs
export const coins = 10;
export function add(n) { return coins + n; }
export default function describe() { return "a bag"; }

// app.mjs
import describe, { coins, add } from "./bag.mjs";
console.log(describe(), add(5));
</code></pre>"#,
            r#"<p>CommonJS dùng <code class="tp">require()</code> nạp đồng bộ và <code class="tp">module.exports</code> để xuất. Đây là hệ nguyên bản của Node và là mặc định cho tệp <code class="tp">.js</code> khi không có cấu hình thêm. Việc nạp xảy ra lúc <b>chạy</b>, nên đặt được trong <code class="kw">if</code>, ghép đường dẫn động được.</p>"#,
            r#"<pre><code>import { fileURLToPath } from "node:url";
import path from "node:path";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const data = await readJson("./data.json");   // top-level await
</code></pre>"#,
            r#"<p>Module chỉ được thực thi một lần: lần <code class="tp">require</code> đầu chạy và cache kết quả, các lần sau nhận cùng một đối tượng xuất. Đây vừa là tối ưu hiệu năng vừa là cách làm singleton.</p>"#,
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
            r#"<h3>ES Modules</h3>"#,
            r#"<pre><code>import path from "node:path";
import { readFile, writeFile } from "node:fs/promises";

const file = path.join("data", "bag.json");
const text = await readFile(file, "utf8");
await writeFile(file, JSON.stringify({ coins: 10 }, null, 2), "utf8");
</code></pre>"#,
            r#"<p>ESM dùng <code class="kw">import</code>/<code class="kw">export</code>, là chuẩn ngôn ngữ. Nó nạp <b>tĩnh</b>: import phải ở cấp cao nhất, đường dẫn phải là literal, nên công cụ đóng gói thấy được toàn bộ đồ thị phụ thuộc trước khi chạy. Nhờ đó tree-shaking mới khả thi.</p>"#,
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
            r#"<p><code class="tp">export default</code> mỗi module chỉ một, phía nhập đặt tên tuỳ ý; xuất có tên thì nhiều, phía nhập phải khớp tên (đổi được bằng <code class="tp">as</code>). Trộn cả hai là hợp lệ, nhưng nên thống nhất một phong cách.</p>"#,
            r#"<pre><code>const port = Number(process.env.PORT ?? 3000);
const [, , ...args] = process.argv;      // skip node and the script path

if (args.includes("--verbose")) {
  console.log("verbose mode");
}

process.exitCode = 1;                     // graceful non-zero exit
</code></pre>"#,
            r#"<h3>Khác biệt thực tế</h3>"#,
            r#"<pre><code>const text = await readFile("bag.json", "utf8");

let bag;
try {
  bag = JSON.parse(text);
} catch (err) {
  console.error("invalid JSON:", err.message);
  bag = { coins: 0 };
}
</code></pre>"#,
            r#"<p>Ngoài cú pháp, vài khác biệt hay cắn: trong ESM, <code class="tp">this</code> ở cấp cao nhất là <code class="kw">undefined</code> (CommonJS là <code class="tp">module.exports</code>); ESM tự bật chế độ nghiêm ngặt; import của ESM là <b>ràng buộc sống</b>, bên xuất đổi giá trị thì bên nhập thấy.</p>"#,
            r#"<p>Trong ESM, giá trị nhập phản ánh thay đổi của bên xuất; trong CommonJS, bên nhập nhận bản sao tại thời điểm xuất. Khác biệt này rất quan trọng khi viết module đếm hoặc module cấu hình.</p>"#,
            r#"<h3>package.json quyết định mọi thứ</h3>"#,
            r#"<p>Thư mục có <code class="tp">package.json</code> là một gói. Trường <code class="tp">type</code> quyết định tệp <code class="tp">.js</code> được hiểu theo hệ nào: <code class="tp">"module"</code> là ESM, mặc định là CommonJS. Đuôi <code class="tp">.mjs</code> luôn là ESM, <code class="tp">.cjs</code> luôn là CommonJS.</p>"#,
            r#"<p>Các lệnh trong <code class="tp">scripts</code> chạy bằng <code class="tp">npm run</code> và tự thêm <code class="tp">node_modules/.bin</code> vào PATH, nên công cụ cài cục bộ gọi được bằng tên. <code class="tp">engines</code> chỉ là tuyên bố, không cưỡng chế — nhưng là tín hiệu quan trọng cho người cùng làm.</p>"#,
            r#"<h3>Module dựng sẵn</h3>"#,
            r#"<p>Node có sẵn nhiều module, không cần cài: <code class="tp">fs</code>, <code class="tp">path</code>, <code class="tp">os</code>, <code class="tp">http</code>, <code class="tp">crypto</code>, <code class="tp">events</code>, <code class="tp">process</code>. Node mới khuyến nghị thêm tiền tố <code class="tp">node:</code> để phân biệt rõ với gói bên thứ ba.</p>"#,
            r#"<p><code class="tp">fs/promises</code> là bản Promise, dễ dùng hơn nhiều so với bản callback. <code class="tp">fs.readFile</code> cũ vẫn tồn tại nhưng code mới gần như không nên dùng. <code class="tp">path.join</code> lo việc ghép và xử lý dấu phân cách, an toàn hơn tự nối chuỗi.</p>"#,
            r#"<h3>Đường dẫn và môi trường</h3>"#,
    ],
};

pub const VI_CH07: Article = Article {
    chapter_id: "oop",
    lang: "vi",
    title: "Đền thờ nguyên mẫu",
    paragraphs: &[
            r#"<p>Hướng đối tượng của JavaScript khác số đông. Nó không có khái niệm «lớp» suốt hai mươi năm, chỉ có <b>chuỗi nguyên mẫu</b>; cú pháp <code class="kw">class</code> thêm năm 2015 không đổi cơ chế bên dưới, chỉ làm cách viết gần với ngôn ngữ phổ thông hơn.</p>"#,
            r#"<pre><code>const crab = { wave() { return "hello"; } };
const king = Object.create(crab);
king.crown = true;

console.log(king.wave());     // "hello" — found on the prototype
console.log(king.crown);      // true — own property
console.log(Object.getPrototypeOf(king) === crab); // true
</code></pre>"#,
            r#"<h3>Cú pháp class</h3>"#,
            r#"<pre><code>class Crab {
  constructor(name) {
    this.name = name;
  }

  wave() {
    return `${this.name} waves`;
  }
}

const ferris = new Crab("Ferris");
console.log(ferris.wave());
console.log(Object.getPrototypeOf(ferris) === Crab.prototype); // true
</code></pre>"#,
            r#"<p><code class="kw">class</code> là khai báo, không được nâng lên (phải định nghĩa trước khi dùng). Trong thân lớp viết được constructor, phương thức thường, phương thức tĩnh, getter/setter và trường riêng tư. Phương thức mặc định không đếm được (non-enumerable), khác với viết bằng object literal.</p>"#,
            r#"<pre><code>class Crab {
  #energy = 100;

  get energy() { return this.#energy; }

  spend(n) {
    this.#energy = Math.max(0, this.#energy - n);
    return this.#energy;
  }
}

const crab = new Crab();
console.log(crab.energy);   // 100
console.log(crab.#energy);  // SyntaxError
</code></pre>"#,
            r#"<p><code class="kw">new</code> làm bốn việc: tạo đối tượng rỗng, trỏ nguyên mẫu của nó vào <code class="tp">Guardian.prototype</code>, chạy constructor với <code class="kw">this</code> là đối tượng đó, và trả về nó. Quên <code class="kw">new</code> trên lớp là ném <code class="tp">TypeError</code> ngay — an toàn hơn so với hàm thường.</p>"#,
            r#"<pre><code>class KingCrab extends Crab {
  constructor(name, crown = true) {
    super(name);
    this.crown = crown;
  }

  wave() {
    return super.wave() + " 👑";
  }
}

console.log(new KingCrab("Ferris").wave()); // "Ferris waves 👑"
</code></pre>"#,
            r#"<h3>Trường của instance</h3>"#,
            r#"<pre><code>class Bag {
  #items = [];

  get size() { return this.#items.length; }

  add(item) {
    if (!item) throw new Error("empty item");
    this.#items.push(item);
    return this;
  }

  static empty() { return new Bag(); }
}

console.log(Bag.empty().add("rope").size); // 1
</code></pre>"#,
            r#"<p>Trường viết được ngay trong thân lớp, không cần dồn hết vào constructor. Chúng khởi tạo lúc tạo đối tượng, theo thứ tự viết. Trường riêng tư dùng tiền tố <code class="tp">#</code> và riêng tư thật — truy cập từ ngoài là lỗi cú pháp, không phải <code class="kw">undefined</code>.</p>"#,
            r#"<pre><code>class Counter {
  count = 0;

  tick() { this.count += 1; }

  start() {
    setInterval(() =&gt; this.tick(), 1000);  // arrow keeps this
  }
}
</code></pre>"#,
            r#"<p>Tính riêng tư của <code class="tp">#</code> được bảo đảm ở mức <b>biên dịch</b>: bộ phân tích từ chối truy cập từ ngoài lớp, không cách nào vòng qua. Khác hoàn toàn với quy ước gạch dưới — cái đó chỉ là phép lịch sự.</p>"#,
            r#"<pre><code>class Crab {
  constructor(name) { this.name = name; }
  toString() { return `🦀 ${this.name}`; }
  valueOf() { return this.name.length; }
}

const crab = new Crab("Ferris");
console.log(`${crab}`);        // "🦀 Ferris"
console.log(crab + 1);         // 7
console.log(crab instanceof Crab); // true
</code></pre>"#,
            r#"<h3>Kế thừa và super</h3>"#,
            r#"<pre><code>function makeCounter(start = 0) {
  let count = start;
  return {
    tick: () =&gt; ++count,
    value: () =&gt; count,
  };
}

const c = makeCounter(10);
console.log(c.tick(), c.value()); // 11 11
</code></pre>"#,
            r#"<p><code class="kw">extends</code> thiết lập quan hệ kế thừa. <code class="kw">super()</code> gọi constructor của lớp cha và <b>phải gọi trước khi chạm <code class="kw">this</code></b>; <code class="tp">super.method()</code> gọi phương thức của lớp cha.</p>"#,
            r#"<p>Nếu lớp con chạm <code class="kw">this</code> trước <code class="kw">super()</code> sẽ nhận <code class="tp">ReferenceError</code>. Lý do rất trực tiếp: <code class="kw">this</code> do constructor lớp cha tạo ra, trước khi nó chạy thì chưa tồn tại.</p>"#,
            r#"<h3>getter, setter và thành viên tĩnh</h3>"#,
            r#"<p><code class="kw">get</code> và <code class="kw">set</code> cho phương thức được truy cập như thuộc tính, làm được kiểm tra hoặc tính toán. Thành viên <code class="kw">static</code> thuộc về lớp chứ không thuộc instance, hay dùng cho hàm nhà máy và hằng số.</p>"#,
            r#"<p>Hàm nhà máy kiểu <code class="tp">fromCents</code> là cách viết chuẩn cho «constructor thay thế»: phương thức tĩnh trả về instance. Nó rõ hơn nhiều so với để constructor nhận một loạt cờ boolean.</p>"#,
            r#"<h3>Chuỗi nguyên mẫu: sự thật dưới class</h3>"#,
            r#"<p>Mỗi đối tượng có một liên kết nội bộ tới nguyên mẫu của nó; tìm thuộc tính sẽ đi ngược lên chuỗi cho tới <code class="kw">null</code>. Phương thức được chia sẻ vì chúng nằm trên <code class="tp">Guardian.prototype</code>, không phải mỗi instance giữ một bản.</p>"#,
            r#"<p><code class="tp">hasOwnProperty</code> chỉ xét đối tượng đó, <code class="kw">in</code> đi cả chuỗi. Khác biệt này quan trọng khi duyệt: <code class="kw">for...in</code> liệt kê cả thuộc tính thừa hưởng, nên duyệt đối tượng thường phải dùng <code class="tp">Object.keys()</code>.</p>"#,
            r#"<h3>Kết hợp tốt hơn kế thừa</h3>"#,
    ],
};

pub static VI_ARTICLES: &[Article] = &[
    VI_CH01,
    VI_CH02,
    VI_CH03,
    VI_CH04,
    VI_CH05,
    VI_CH06,
    VI_CH07,

];

/// The Vietnamese edition of one chapter, if it exists.
pub fn find_vi(chapter_id: &str) -> Option<&'static Article> {
    VI_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}
