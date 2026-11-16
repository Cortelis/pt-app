//! Japanese editions of the Node.js Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Japanese.

use crate::node::articles::Article;

pub const JA_CH01: Article = Article {
    chapter_id: "basics",
    lang: "ja",
    title: "ターミナルの最初の一歩：console、let、const",
    paragraphs: &[
        r#"<p>Node.js は言語ではありません。ランタイムです。Chrome の V8 エンジンを、OS と話すライブラリ — ファイル、ソケット、タイマー、プロセス — で包んだものです。言語は JavaScript で、最初の驚きは実行にほとんど儀式が要らないことです。ビルド手順も、main 関数も、クラスの包みもありません。一行のファイルが完全なプログラムです。</p>"#,
        r#"<h3>言語ではなくランタイム</h3>"#,
        r#"<p><code class="tp">node app.js</code> を実行すると、V8 がファイルをバイトコードにコンパイルし、単一スレッドで実行します。非同期のすべて — ディスク、ネットワーク、タイマー — は libuv に委ねられ、OS 自身のイベント機構を使って、準備ができたときに呼び戻します。この単一スレッドが Node の効率と、最も有名な失敗モードの源です。長い同期ループがひとつあれば、全員が止まります。</p>"#,
        r#"<pre><code>// hello.js
console.log("Hello, Ferris!");
console.log(process.version);
</code></pre>"#,
        r#"<p>2つのグローバルがすでにあります。出力の <code class="tp">console</code> と、実行中プログラムのすべてを表す <code class="tp">process</code> です。引数なしで <code class="tp">node</code> を起動すれば REPL に JavaScript を直接打てますし、<code class="tp">node --watch app.js</code> はファイル変更でプロセスを再起動します。nodemon の必要性のほとんどを消す小さな便利です。</p>"#,
        r#"<h3>let、const、そして var の静かな死</h3>"#,
        r#"<p><code class="kw">var</code> は関数スコープで、宣言前に読めてしまう形で巻き上げられます（エラーではなく <code class="kw">undefined</code> が返ります）。<code class="kw">let</code> と <code class="kw">const</code> はブロックスコープで、<i>一時的デッドゾーン</i>に住みます。宣言前に触れれば確実に <code class="tp">ReferenceError</code> です。そのエラーは贈り物で、黙ったバグを大きな声のバグに変えます。</p>"#,
        r#"<pre><code>const name = "Ferris";     // cannot be rebound
let energy = 100;         // can be reassigned
energy += 50;

{
  let inner = 1;          // invisible outside this block
}
// console.log(inner);    // ReferenceError
</code></pre>"#,
        r#"<p><code class="kw">const</code> が禁じるのは<i>再束縛</i>で、変更ではありません。定数の配列にも push でき、定数のオブジェクトにもプロパティを足せます。本当の不変性が欲しいならオブジェクトを凍結しますが、それも浅いものです。実用的な規則は単純です。まず <code class="kw">const</code> で始め、再代入が本当にアルゴリズムの一部であるときだけ <code class="kw">let</code> に切り替える。</p>"#,
        r#"<h3>7つのプリミティブと1つの演算子</h3>"#,
        r#"<p>JavaScript のプリミティブ型は7つです。<code class="kw">string</code>、<code class="kw">number</code>、<code class="kw">boolean</code>、<code class="kw">null</code>、<code class="kw">undefined</code>、<code class="kw">symbol</code>、<code class="kw">bigint</code>。それ以外 — 配列、関数、日付、正規表現 — はすべてオブジェクトです。<code class="kw">typeof</code> は値の型を報告し、歴史的な例外が2つあり、それは暗記するしかありません。</p>"#,
        r#"<pre><code>console.log(typeof 42);        // "number"
console.log(typeof "crab");    // "string"
console.log(typeof true);      // "boolean"
console.log(typeof undefined); // "undefined"
console.log(typeof null);      // "object"  — a 1995 bug, frozen forever
console.log(typeof []);        // "object"  — arrays are objects
</code></pre>"#,
        r#"<p><code class="tp">null</code> の件は誰も擁護しない設計ではなく、最初の実装のバグで、ウェブを壊さずには直せませんでした。配列の件はもっと面白い。<code class="tp">Array.isArray()</code> が存在するのは、<code class="kw">typeof</code> が配列とオブジェクトを見分けられないからです。</p>"#,
        r#"<h3>数値は倍精度、それだけ</h3>"#,
        r#"<p>日常の JavaScript に整数型はありません。すべての数値は IEEE-754 の倍精度で、整数が正確なのは 2<sup>53</sup> まで、小数はいつもの2進の仕方で近似されます。<code class="tp">0.1 + 0.2</code> は <code class="tp">0.3</code> ではなく、願っても変わりません。お金には整数のセントか10進ライブラリを使いましょう。</p>"#,
        r#"<pre><code>console.log(0.1 + 0.2);            // 0.30000000000000004
console.log(Number.isInteger(5));  // true
console.log(Number("7"));          // 7
console.log(parseInt("42px", 10)); // 42 — stops at the first non-digit
console.log(Number("42px"));       // NaN — the whole string must parse
</code></pre>"#,
        r#"<p><code class="tp">parseInt</code> と <code class="tp">Number</code> の違いは、「読めるところまで読む」と「全部か無か」の違いです。<code class="tp">NaN</code> は型としては数値で、値としては毒です。自分自身と等しくないので、信頼できる検査は <code class="tp">Number.isNaN(x)</code> だけです。</p>"#,
        r#"<h3>文字列とテンプレートリテラル</h3>"#,
        r#"<p>文字列は UTF-16 コード単位の不変シーケンスです。不変とは、どの操作も新しい文字列を返すこと。コード単位とは、絵文字が <code class="tp">length</code> では2と数えられることです。テンプレートリテラル — バッククォート — は、連結なしの埋め込みと複数行テキストを許します。</p>"#,
        r#"<pre><code>const name = "Ferris";
const greeting = `Hello, ${name}!
Welcome to the oasis.`;

console.log(greeting.length);
console.log("🦀".length);        // 2 — two UTF-16 units
console.log([..."🦀"].length);   // 1 — one code point
</code></pre>"#,
        r#"<p>最後の組は、文字数カウンタが人間と食い違ったときに思い出してください。スプレッド演算子での反復はコードポイントを歩き、添字と <code class="tp">length</code> はコード単位を歩きます。</p>"#,
        r#"<h3>null、undefined、そして空の形</h3>"#,
        r#"<p><code class="kw">undefined</code> は誰も何も代入しなかったときの値です。引数の欠落、プロパティの欠落、未初期化の束縛。<code class="kw">null</code> は誰かが意図的に「何もなし」を代入したときの値です。どちらも偽で、どちらもプロパティを読めばクラッシュします。オプショナルチェイニングが存在する理由が、まさにそれです。</p>"#,
        r#"<pre><code>let a;                    // undefined
const b = null;           // null, on purpose

console.log(a === undefined); // true
console.log(b === null);      // true
console.log(Boolean(a), Boolean(b)); // false false
console.log(b?.name);         // undefined, no crash
</code></pre>"#,
        r#"<p>真偽値は話のもう半分です。<code class="tp">0</code>、<code class="tp">""</code>、<code class="tp">NaN</code>、<code class="kw">null</code>、<code class="kw">undefined</code> は偽。空の配列と空のオブジェクトは<i>真</i>で、これは誰もが一度は驚きます。検査が本当に「空のコレクションか」を意味するなら、型変換に頼らず明示的に書きましょう。</p>"#,
        r#"<h3>初日が実際に教えること</h3>"#,
        r#"<p>束縛は安く、できるだけ狭くすべきです。型は動的ですが無法ではなく、<code class="kw">typeof</code> がほとんどの問いに答え、明示的な変換がほとんどの事故を防ぎます。そしてランタイムは決して止めてはならない単一スレッドです。非同期の章を支配する規則です。フェリスなら習慣をひとつ足すでしょう。すべての断片を実行し、わざと壊してみること。エラーメッセージこそ本当のドキュメントです。</p>"#,
    ],
};



/// Japanese edition of a chapter, if it has been translated yet.
pub fn find_ja(chapter_id: &str) -> Option<&'static Article> {
    JA_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}

pub const JA_CH02: Article = Article {
    chapter_id: "flow",
    lang: "ja",
    title: "論理の川：分岐、厳密等価、ループ",
    paragraphs: &[
        r#"<p>制御の流れは、スクリプトが文の並びをやめてプログラムになるところです。JavaScript のそれは小さく、キーワードもひと握りですが、あらゆる世代の開発者を噛んできた2つの罠を連れています。緩い等価と、空のコンテナの真偽値です。</p>"#,
        r#"<h3>すべては式</h3>"#,
        r#"<p>JavaScript の制御構文の多くは値を生みます。三項演算子は2つの枝のどちらかを返し、代入は代入した値を返し、<code class="tp">&&</code> さえオペランドを返します。<code class="kw">if</code> や <code class="kw">for</code> のような文は返さないので、値が期待される場所には使えません。どちらがどちらかを知っていれば、無理なねじれを書かずに済みます。</p>"#,
        r#"<pre><code>const energy = 80;
const mood = energy > 50 ? "strong" : "tired";

if (energy > 50) {
  console.log("strong");
} else {
  console.log("tired");
}
</code></pre>"#,
        r#"<h3>真偽値と、2種類のイコール</h3>"#,
        r#"<p><code class="kw">if</code> は真偽値を要求しません。与えられたものを変換します。<code class="tp">0</code>、<code class="tp">""</code>、<code class="tp">NaN</code>、<code class="kw">null</code>、<code class="kw">undefined</code> は偽で、bigint のゼロも偽です。空の配列とオブジェクトは真で、これが言語で最もよくある驚きです。</p>"#,
        r#"<pre><code>console.log(Boolean([]));      // true  — empty array is truthy!
console.log(Boolean({}));      // true
console.log([].length === 0);  // the honest check

console.log(1 == "1");         // true  — coercion
console.log(1 === "1");        // false — different types
console.log(null == undefined);  // true
console.log(null === undefined); // false
</code></pre>"#,
        r#"<p>「常に === を使え」は標語ではなく帰結です。緩い等価は特殊ケースの表を持つ変換アルゴリズムを走らせ、その表を正確に覚えている人間はいません。厳密等価は型と値を比べ、局所的に推論できる唯一のものです。<code class="tp">==</code> の正当な用途は <code class="tp">x == null</code> ひとつだけで、これは <code class="kw">null</code> と <code class="kw">undefined</code> の両方で真になります。</p>"#,
        r#"<h3>&& と || は真偽値ではなくオペランドを返す</h3>"#,
        r#"<p>これは奇妙な癖ではなく機能です。<code class="tp">a || b</code> は <code class="tp">a</code> が真なら <code class="tp">a</code>、そうでなければ <code class="tp">b</code> になります。だから古典的な既定値演算子になるのですが、既定値が <code class="tp">0</code> や <code class="tp">""</code> のとき黙って適用されない理由でもあります。<code class="tp">??</code> はまさにその場合を直します。<code class="kw">null</code> と <code class="kw">undefined</code> のときだけ代替します。</p>"#,
        r#"<pre><code>const name = input || "anonymous";   // "" also falls back
const count = input ?? 0;            // 0 and "" are kept
const user = data &amp;&amp; data.user;      // safe access before optional chaining

console.log(0 || "default");         // "default"
console.log(0 ?? "default");         // 0
</code></pre>"#,
        r#"<p><code class="tp">&amp;&amp;</code> は鏡像です。最初の偽のオペランド、すべて真なら最後のオペランドを返します。オプショナルチェイニングができる前は、<code class="tp">user &amp;&amp; user.name</code> が <code class="kw">null</code> のプロパティ読み取りを防ぐ定番でした。いまは <code class="tp">user?.name</code> が同じことをもっと明確に言います。</p>"#,
        r#"<h3>3つのループと1人の偽者</h3>"#,
        r#"<p><code class="kw">while</code> は毎回の反復前に検査し、<code class="kw">do...while</code> は後に検査するので本体は必ず一度は走ります。古典的な <code class="kw">for</code> は3つのスロット — 初期化、判定、更新 — を持ち、添字やカウントダウンが要るときの正しい道具であり続けます。</p>"#,
        r#"<pre><code>let n = 3;
while (n &gt; 0) { console.log(n); n--; }

do {
  console.log("at least once");
} while (false);

for (let i = 0; i &lt; 3; i++) {
  console.log(i);
}
</code></pre>"#,
        r#"<p>配列には <code class="kw">for...of</code> が値を歩き、反復プロトコルに従うので、文字列、マップ、集合、ジェネレータでも動きます。<code class="kw">for...in</code> は<i>キー</i>を歩きます。しかもオブジェクト自身のキーだけでなく、継承した列挙可能なキーまで。だから配列には決して使うべきではありません。</p>"#,
        r#"<pre><code>const spells = ["fire", "ice"];
for (const spell of spells) console.log(spell);   // values
for (const index in spells) console.log(index);   // "0", "1" — keys as strings

for (const [i, spell] of spells.entries()) {
  console.log(i, spell);
}
</code></pre>"#,
        r#"<h3>switch、フォールスルー、そして忘れた break</h3>"#,
        r#"<p><code class="kw">switch</code> は厳密等価で比べ、一致する <code class="kw">case</code> へ飛びます。<code class="kw">break</code> がなければ、実行は次の case へ流れ落ちます。たまに便利で、たいていはバグです。<code class="break">break</code> を意図的に省いて case をまとめるのは正当な作法ですが、忘れるのはそうではありません。</p>"#,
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
        r#"<p>各 <code class="kw">case</code> はただのラベルなので、switch の式は一度だけ比べられ、case は順に試されます。だから <code class="kw">switch (true)</code> は範囲の連鎖を簡潔に表せますが、範囲には <code class="kw">if</code> のはしごのほうがたいてい明確です。</p>"#,
        r#"<h3>break、continue、ラベル</h3>"#,
        r#"<p><code class="kw">break</code> は最も近いループか switch を離れ、<code class="kw">continue</code> は次の反復へ飛びます。入れ子のループで両方から一度に抜けるにはラベルが要ります。珍しいけれど本当に役立つ機能で、多くの開発者は決して覚えません。</p>"#,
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
        r#"<p>ラベルは、本体が長いときにループへ名前を付ける唯一の方法でもあります。控えめに使いましょう。ラベル付き break は、入れ子構造が意図的であるという強い表明です。</p>"#,
        r#"<h3>三項演算子は玩具ではない</h3>"#,
        r#"<p>条件演算子は言語で唯一の式レベルの分岐で、だから JSX、テンプレートリテラル、配列の初期化の中で正しい選択になります。読みやすさの規則は単純です。どちらかの枝にコメントが要るなら、<code class="kw">if</code> を使いましょう。</p>"#,
        r#"<pre><code>const label = (n) =&gt; (n === 1 ? "item" : "items");
const html = `&lt;span&gt;${count} ${label(count)}&lt;/span&gt;`;
</code></pre>"#,
        r#"<p>最後にこの章をまとめる習慣がひとつ。深い入れ子より早期 return を好むことです。不可能な場合を先に処理してから一直線に進む関数は、散文のように読め、制御の流れは階段でなくなります。</p>"#,
    ],
};



pub const JA_CH03: Article = Article {
    chapter_id: "collections",
    lang: "ja",
    title: "配列の暦：配列、オブジェクト、Set、Map",
    paragraphs: &[
        r#"<p>ほとんどすべての JavaScript プログラムは帳簿づけです。ユーザーのリスト、設定のマップ、ジョブの待ち行列。言語は2頭の働き者 — 配列と素のオブジェクト — と、2つの専門コンテナ <code class="kw">Set</code> と <code class="kw">Map</code> を与えます。正しい選択は、どの操作が速くなければならないか、順序が重要かどうかに尽きます。</p>"#,
        r#"<h3>配列は数値キーのオブジェクト</h3>"#,
        r#"<p>配列はキーが添字であるオブジェクトで、特別な <code class="tp">length</code> プロパティとメソッド満載のプロトタイプを持ちます。柔軟さと罠の両方がそこから来ます。<code class="kw">typeof []</code> は <code class="tp">"object"</code> で、2要素の配列の添字10に代入すれば、8つの穴を持つ疎な配列ができます。</p>"#,
        r#"<pre><code>const spells = ["fire", "ice"];
console.log(Array.isArray(spells));  // true
console.log(spells.length);          // 2

spells[4] = "wind";
console.log(spells.length);          // 5 — three holes
console.log(spells);                 // ["fire", "ice", &lt;2 empty items&gt;, "wind"]
</code></pre>"#,
        r#"<p>穴は奇妙に振る舞います。<code class="tp">map</code> は飛ばし、<code class="tp">forEach</code> も飛ばしますが、<code class="tp">join</code> は空文字列に変えます。疎な配列は避けましょう。キー付きの保存が要るなら <code class="kw">Map</code> を使います。</p>"#,
        r#"<h3>変更するメソッドとしないメソッド</h3>"#,
        r#"<p>「なぜもう一方の変数まで変わった？」の最も一般的な源は変更メソッドです。<code class="tp">push</code>、<code class="tp">pop</code>、<code class="tp">shift</code>、<code class="tp">unshift</code>、<code class="tp">splice</code>、<code class="tp">sort</code>、<code class="tp">reverse</code> は配列をその場で変えます。<code class="tp">slice</code>、<code class="tp">concat</code>、<code class="tp">map</code>、<code class="tp">filter</code>、スプレッドは新しい配列を返します。</p>"#,
        r#"<pre><code>const a = [3, 1, 2];
const b = a.sort();          // sorts IN PLACE and returns the same array
console.log(a === b);        // true — same object!

const c = [...a].sort();     // a copy, sorted separately
console.log(a === c);        // false

const d = a.slice(0, 2);     // new array, a untouched
</code></pre>"#,
        r#"<p><code class="tp">sort</code> は独自の警告に値します。比較関数なしでは要素を文字列に変換するので、<code class="tp">[10, 9, 1].sort()</code> は <code class="tp">[1, 10, 9]</code> になります。数値には必ず <code class="tp">(a, b) =&gt; a - b</code> を渡しましょう。</p>"#,
        r#"<h3>map、filter、reduce</h3>"#,
        r#"<p>この3つが手書きループのほとんどを置き換えます。<code class="tp">map</code> は一対一に変換し、<code class="tp">filter</code> は一致するものを残し、<code class="tp">reduce</code> は配列をひとつの値に畳みます。どれも変更せず、連鎖できます。</p>"#,
        r#"<pre><code>const nums = [1, 2, 3, 4];

const doubled = nums.map((n) =&gt; n * 2);        // [2, 4, 6, 8]
const evens = nums.filter((n) =&gt; n % 2 === 0);  // [2, 4]
const sum = nums.reduce((acc, n) =&gt; acc + n, 0); // 10
</code></pre>"#,
        r#"<p><code class="tp">reduce</code> は強力で、最も誤用されやすいものです。初期値なしでは最初の要素をアキュムレータに使い、空配列で例外を投げます。初期値があればどの入力でも予測できます。種は必ず渡しましょう。</p>"#,
        r#"<pre><code>const bag = ["rope", "torch", "rope"];
const counts = bag.reduce((acc, item) =&gt; {
  acc[item] = (acc[item] || 0) + 1;
  return acc;
}, {});                        // { rope: 2, torch: 1 }
</code></pre>"#,
        r#"<h3>スプレッド、レスト、浅いコピー</h3>"#,
        r#"<p>3つの点は配列やオブジェクトを1段だけコピーします。プリミティブには十分で、入れ子には不十分です。内側のオブジェクトは共有されたままです。入れ子が重要なら <code class="tp">structuredClone()</code>（Node 17+）かライブラリを使いましょう。</p>"#,
        r#"<pre><code>const original = { name: "Ferris", tags: ["crab"] };
const copy = { ...original };
copy.tags.push("garden");

console.log(original.tags);      // ["crab", "garden"] — shared!

const deep = structuredClone(original);
deep.tags.push("safe");
console.log(original.tags);      // ["crab", "garden"] — untouched
</code></pre>"#,
        r#"<p>同じ3つの点が、関数の署名では逆に働き、引数を配列に集めます。同じ構文、反対の向き。絶えず元を取ってくれる小さな言語設計です。</p>"#,
        r#"<h3>オブジェクトと分割代入</h3>"#,
        r#"<p>オブジェクトは JavaScript データの共通語です。分割代入はプロパティをローカル名に引き出し、既定値と改名もできます。オプションオブジェクトを受け取る定番の方法です。</p>"#,
        r#"<pre><code>const bag = { coins: 10, gems: 3, owner: "Ferris" };
const { coins, gems = 0, owner: who } = bag;
console.log(coins, gems, who);   // 10 3 Ferris

function draw({ x = 0, y = 0, color = "black" } = {}) {
  return `${color} at ${x},${y}`;
}
console.log(draw({ x: 1, y: 2 })); // "black at 1,2"
</code></pre>"#,
        r#"<p><code class="tp">Object.keys</code>、<code class="tp">values</code>、<code class="tp">entries</code> はオブジェクトを反復できる配列に変え、<code class="tp">Object.fromEntries</code> が戻します。合わせれば、オブジェクト→配列→オブジェクトの往復が一行になります。</p>"#,
        r#"<pre><code>const prices = { rope: 5, torch: 8 };
const cheap = Object.entries(prices)
  .filter(([, price]) =&gt; price &lt; 6)
  .map(([name]) =&gt; name);       // ["rope"]

console.log(Object.fromEntries([["a", 1]])); // { a: 1 }
</code></pre>"#,
        r#"<h3>Set と Map</h3>"#,
        r#"<p><code class="kw">Set</code> は一意な値を保存し、「これを見たか？」に定数時間で答えます。<code class="kw">Map</code> は任意のキー型 — オブジェクトも含む — を持つ辞書で、挿入順を保ちます。どちらも反復可能で <code class="tp">size</code> を持ち、大きなコレクションの所属判定では配列に勝ります。</p>"#,
        r#"<pre><code>const seen = new Set();
seen.add("a"); seen.add("a");
console.log(seen.size);          // 1
console.log(seen.has("a"));      // true

const cache = new Map();
cache.set("user:1", { name: "Ferris" });
console.log(cache.get("user:1").name); // Ferris

console.log([...new Set([1, 1, 2])]); // [1, 2] — dedupe
</code></pre>"#,
        r#"<p>固定の形を持つレコードにはオブジェクトで十分です。<code class="kw">Map</code> が勝つのは、キーが動的、挿入順が重要、オブジェクトをキーにしたい場合です。重複除去だけなら <code class="tp">[...new Set(items)]</code> が最短の正解です。</p>"#,
        r#"<p>実用的なまとめ：順序と反復には配列、名前付きフィールドにはオブジェクト、一意性には集合、キー検索にはマップ。最初に意図して選べば、後から書くどんな賢いループより性能を節約でき、次の読み手に意図が見えます。</p>"#,
    ],
};



pub const JA_CH04: Article = Article {
    chapter_id: "functions",
    lang: "ja",
    title: "コールバックの鍛冶場：関数、クロージャ、this",
    paragraphs: &[
        r#"<p>JavaScript では関数は言語に後付けされた特別な構文ではなく、数値や文字列と同じ値です。変数にしまい、配列に入れ、他の関数へ渡し、返せます。現代 JavaScript のほとんどすべての作法 — コールバックからフックまで — は、そのひとつの判断のおかげで存在します。</p>"#,
        r#"<h3>関数は値</h3>"#,
        r#"<p>関数宣言は束縛を作り、関数式は値を作ります。違いは巻き上げです。宣言はスコープの先頭へ持ち上げられ、定義行より前に呼べます。式は呼べません。</p>"#,
        r#"<pre><code>console.log(greet("Ferris"));   // works — declaration is hoisted

function greet(name) {
  return "Hello, " + name;
}

const later = function (name) { return "Hi, " + name; };
const arrow = (name) =&gt; `Hey, ${name}`;

console.log([greet, later, arrow].map((fn) =&gt; fn("Ferris")));
</code></pre>"#,
        r#"<h3>宣言、式、アロー</h3>"#,
        r#"<p>アロー関数は短いですが、本当の違いは <code class="kw">this</code> です。普通の関数は呼び出し時に自分の <code class="kw">this</code> を得ます。アロー関数は <code class="kw">this</code> をまったく持たず、周囲のスコープのものを使います。だからアローはコールバックに最適で、オブジェクトのメソッドには間違いなのです。</p>"#,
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
        r#"<p>アロー関数はコンストラクタにもなれず、<code class="tp">arguments</code> オブジェクトも持たず、ジェネレータにもなれません。それは回避すべき制限ではなく、アローが予測可能である理由です。</p>"#,
        r#"<h3>引数：既定値とレスト</h3>"#,
        r#"<p>既定値は呼び出し時に、左から右へ、引数が <code class="kw">undefined</code> のときだけ評価されます。だから本体の中で検査する古い習慣と違い、オブジェクトや配列にも安全です。</p>"#,
        r#"<pre><code>function greet(name, greeting = "Hello", punctuation = "!") {
  return `${greeting}, ${name}${punctuation}`;
}

function total(...numbers) {
  return numbers.reduce((a, b) =&gt; a + b, 0);
}

console.log(greet("Ferris"));      // "Hello, Ferris!"
console.log(total(1, 2, 3));       // 6
</code></pre>"#,
        r#"<p>レスト引数は本物の配列を作ります。配列風の <code class="tp">arguments</code> オブジェクトとは違います。最後に置かねばならず、<code class="tp">Array.prototype.slice.call(arguments)</code> の踊りを完全に置き換えます。</p>"#,
        r#"<h3>クロージャ</h3>"#,
        r#"<p>クロージャは、作られたスコープを覚えている関数です。そのスコープが戻ったあとでも。カウンタ、工場、クラスなしの私有状態はこうして動きます。</p>"#,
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
        r#"<p>古典的なバグは <code class="kw">var</code> でループ変数を捕まえることです。すべてのクロージャが最終値を見ます。<code class="kw">let</code> が直します。各反復が新しい束縛を得るからです。ブロックスコープの最も明快な実利のひとつです。</p>"#,
        r#"<pre><code>for (var i = 0; i &lt; 3; i++) setTimeout(() =&gt; console.log(i)); // 3 3 3
for (let j = 0; j &lt; 3; j++) setTimeout(() =&gt; console.log(j)); // 0 1 2
</code></pre>"#,
        r#"<h3>コールバックと高階関数</h3>"#,
        r#"<p>高階関数は関数を受け取るか、返します。<code class="tp">map</code>、<code class="tp">filter</code>、<code class="tp">setTimeout</code> はすべて高階です。自分で書いた瞬間、言語が文の並びではなくなります。</p>"#,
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
        r#"<p>コールバックは Node で最も古い非同期の作法でもあります。<code class="tp">fs.readFile(path, cb)</code> はファイルの準備ができたときに呼びます。様式としては動きますが、いくつも入れ子にすると有名なピラミッドになります。それを平らにするために Promise があり、それが次の章の主題です。</p>"#,
        r#"<h3>this、call、apply、bind</h3>"#,
        r#"<p><code class="kw">this</code> は定義場所ではなく呼び出し方で決まります。メソッドとして呼べばオブジェクト、strict モードで単独に呼べば <code class="kw">undefined</code>、<code class="tp">new</code> で呼べば新しいインスタンスです。</p>"#,
        r#"<pre><code>function who() { return this?.name ?? "nobody"; }

const crab = { name: "Ferris", who };
console.log(crab.who());        // "Ferris"
console.log(who());             // "nobody"

const bound = who.bind(crab);
console.log(bound());           // "Ferris"
console.log(who.call(crab));    // "Ferris"
</code></pre>"#,
        r#"<p><code class="tp">bind</code> は <code class="kw">this</code> を固定した新しい関数を返し、<code class="tp">call</code> と <code class="tp">apply</code> は明示的な文脈で即座に呼びます。メソッドをコールバックとして渡したときに <code class="kw">this</code> を失うのが、この領域で最もよくあるバグです。修正はアローか bind かラッパーです。</p>"#,
        r#"<h3>純粋関数と副作用</h3>"#,
        r#"<p>純粋関数は同じ入力に同じ出力を返し、外に何も触れません。テストしやすく、キャッシュしやすく、考えやすい。すべての関数が純粋になれるわけではありません。ファイル書き込みは定義上副作用です。それでも副作用を端へ押しやれば、プログラムの真ん中は正直でいられます。</p>"#,
        r#"<pre><code>// pure
const add = (a, b) =&gt; a + b;

// impure: depends on and changes the outside world
let total = 0;
function addToTotal(n) {
  total += n;
  return total;
}
</code></pre>"#,
        r#"<p>鍛冶場の比喩は文字通りです。関数は一度作って何度も使う道具です。明確な名前、狭い仕事、隠れた依存なし。そうすれば残りのプログラムは、声に出して読める道具の呼び出しの並びになります。</p>"#,
    ],
};



pub const JA_CH05: Article = Article {
    chapter_id: "async",
    lang: "ja",
    title: "非同期の潮汐：Promise、async/await、イベントループ",
    paragraphs: &[
        r#"<p>Node.js はあなたの JavaScript を1本のスレッドで走らせます。制限に聞こえますが、何を得ているかを知れば変わります。ロックも、普通のコードでのデータ競合もなく、ネットワークを待つコストがほぼゼロのプログラミングモデルです。代価は、非同期のすべてを明示的に表現せねばならないこと。コールバック、Promise、あるいは <code class="kw">async</code>/<code class="kw">await</code> で。</p>"#,
        r#"<h3>ひとつのスレッド、ひとつのループ</h3>"#,
        r#"<p>V8 は呼び出しスタックであなたのコードを実行します。スタックが空になると、イベントループが待ち行列から次のタスクを取り出して走らせます。I/O は libuv に渡され、OS 自身の準備通知を使います。データが届けばコールバックが待ち行列に入ります。ソケットでブロックすることは決してありません — 譲らない同期ループを書かない限り。</p>"#,
        r#"<pre><code>console.log("1");
setTimeout(() =&gt; console.log("2"), 0);
console.log("3");
// 1 3 2 — the timer callback runs after the current stack
</code></pre>"#,
        r#"<p>この順序がモデルのすべてを3行で示しています。<code class="tp">setTimeout(..., 0)</code> は「いま」ではなく、「現在の同期処理が終わり、タイマーの段が巡ってきたら」という意味です。<code class="kw">while (true)</code> ループがどこかにあれば、その段は永遠に来ません。</p>"#,
        r#"<h3>コールバックとエラー第一の作法</h3>"#,
        r#"<p>Node で最も古い非同期 API は、第1引数にエラー、第2引数に結果を渡します。言語機能ではなく慣習で、それでも標準ライブラリの至るところにあります。</p>"#,
        r#"<pre><code>const fs = require("node:fs");

fs.readFile("notes.txt", "utf8", (err, text) =&gt; {
  if (err) {
    console.error("failed:", err.message);
    return;
  }
  console.log(text);
});
</code></pre>"#,
        r#"<p>これをいくつも入れ子にすると「破滅のピラミッド」になります。段ごとに一段深く字下げされ、エラー処理が各段で繰り返されます。Promise は、流れを平らにし、エラーを一箇所で捕まえるために生まれました。</p>"#,
        r#"<h3>Promise：未来の値の領収書</h3>"#,
        r#"<p>Promise は pending、fulfilled、rejected のいずれかです。決着したら変わりません。<code class="tp">.then</code> は成功のハンドラを、<code class="tp">.catch</code> は失敗のハンドラを登録し、どちらも<i>新しい</i> Promise を返します。だから連鎖が成り立ちます。</p>"#,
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
        r#"<p><code class="tp">then</code> の中で投げられたエラーは、自動的に連鎖の次の Promise を拒否します。だから最後に <code class="tp">catch</code> ひとつで全段を扱えます。<code class="tp">finally</code> は両方の道で走り、値をそのまま通します。</p>"#,
        r#"<h3>async と await</h3>"#,
        r#"<p><code class="kw">async</code> は戻り値を Promise で包み、<code class="kw">await</code> はスレッドを止めずに関数をその Promise が決着するまで止めます。async 関数の中では普通の <code class="kw">try</code>/<code class="kw">catch</code> が使えます。構文が存在する理由は、それだけです。</p>"#,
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
        r#"<p>罠は意図しない直列化です。独立した2つの await を順に走らせると、理由もなく実時間が倍になります。両方を始めてから、両方を待ちましょう。</p>"#,
        r#"<pre><code>// slow: 200 ms
const user = await loadUser(1);
const bag = await loadBag(1);

// fast: ~100 ms
const [u, b] = await Promise.all([loadUser(1), loadBag(1)]);
</code></pre>"#,
        r#"<h3>コンビネータ</h3>"#,
        r#"<p><code class="tp">Promise.all</code> は全部を待ち、最初の失敗で拒否します。<code class="tp">allSettled</code> は全部を待ち、決して拒否せず、状態を返します。<code class="tp">race</code> は最初に決着した Promise で決まります。古典的なタイムアウトの技です。<code class="tp">any</code> は最初の成功で解決し、全部失敗したときだけ拒否します。</p>"#,
        r#"<pre><code>const results = await Promise.allSettled([loadUser(1), loadUser(-1)]);
// [{status:"fulfilled",...}, {status:"rejected",...}]

const timeout = new Promise((_, reject) =&gt;
  setTimeout(() =&gt; reject(new Error("timeout")), 500));
const user = await Promise.race([loadUser(1), timeout]);
</code></pre>"#,
        r#"<h3>マイクロタスクとマクロタスク</h3>"#,
        r#"<p>Promise のコールバックと <code class="tp">queueMicrotask</code> はマイクロタスク待ち行列に入り、マクロタスク（タイマー、I/O）のたびに完全に空にされます。だから解決済みの Promise が、先に予約した <code class="tp">setTimeout(..., 0)</code> より先に走るのです。無限のマイクロタスク連鎖がタイマーを飢えさせる理由でもあります。</p>"#,
        r#"<pre><code>setTimeout(() =&gt; console.log("timeout"), 0);
Promise.resolve().then(() =&gt; console.log("promise"));
console.log("sync");
// sync, promise, timeout
</code></pre>"#,
        r#"<p>この順序の理解は学問ではありません。状態更新が遅れて見える理由、<code class="tp">finally</code> がタイマーより先に走る理由、再帰的な Promise 連鎖がビジーループと同じくらい確実にプロセスを凍らせる理由を説明します。</p>"#,
        r#"<h3>タイマーと fetch</h3>"#,
        r#"<p><code class="tp">setTimeout</code> は最小の遅延のあとにコールバックを予約し、<code class="tp">setInterval</code> は繰り返し、<code class="tp">setImmediate</code> は現在のポーリング段のあとに走ります。どれもクリアできるハンドルを返します。どれも正確ではありません。実際に走る時刻は OS とイベントループが決めます。</p>"#,
        r#"<pre><code>const id = setInterval(() =&gt; console.log("tick"), 1000);
setTimeout(() =&gt; clearInterval(id), 3500);

const res = await fetch("https://example.com/data.json");
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const data = await res.json();
</code></pre>"#,
        r#"<p><code class="tp">res.ok</code> の明示的な確認に注意。<code class="tp">fetch</code> が拒否するのはネットワーク障害で、HTTP のエラーステータスではありません。404 は嬉しそうに解決し、本文がたぶんエラーページのレスポンスを渡します。<code class="tp">ok</code> の確認は防御的な偏執ではなく、契約です。</p>"#,
        r#"<p>保つべきメンタルモデル：ひとつのスレッド、ひとつのスタック、2つの待ち行列、決して眠らないループ。非同期のバグ — <code class="kw">await</code> の欠落、<code class="tp">then</code> の中の忘れた <code class="tp">return</code>、未処理の拒否 — は、仕事がどの待ち行列に座っているかを思い描ければ、ずっと見つけやすくなります。</p>"#,
    ],
};



pub const JA_CH06: Article = Article {
    chapter_id: "modules",
    lang: "ja",
    title: "パッケージの市場：require、ESM、npm、fs",
    paragraphs: &[
        r#"<p>ひとつの JavaScript ファイルは、200行あたりで扱いにくくなります。モジュールが言語の答えです。各ファイルが自分のスコープを持ち、選んだものだけを公開し、必要なものを名前で取り込みます。Node には2つのモジュールシステムが並んで生きており、どちらにいるかを知っていれば、この領域の混乱するエラーのほとんどを防げます。</p>"#,
        r#"<h3>モジュールは境界を持つファイル</h3>"#,
        r#"<p>CommonJS ではすべてのファイルが5つの引数を持つ関数で包まれます。<code class="tp">exports</code>、<code class="tp">require</code>、<code class="tp">module</code>、<code class="tp">__filename</code>、<code class="tp">__dirname</code>。その包みがあるから、トップレベルの変数が他のファイルへ漏れません。<code class="tp">module.exports</code> が取り込む側の受け取るオブジェクトです。</p>"#,
        r#"<pre><code>// bag.js
const coins = 10;
function add(n) { return coins + n; }

module.exports = { coins, add };

// app.js
const bag = require("./bag.js");
console.log(bag.add(5));      // 15
</code></pre>"#,
        r#"<p><code class="tp">require</code> は決まった順で解決します。まずコアモジュール（<code class="tp">"node:fs"</code>）、次に相対パス、次に上へ辿りながら <code class="tp">node_modules</code>。解決されたファイルは一度だけ実行され、<code class="tp">require.cache</code> にキャッシュされます。以後の require は同じオブジェクトを返します。モジュールレベルのカウンタがすべての取り込み側で共有されるのはそのためで、ときに便利、しばしば驚きです。</p>"#,
        r#"<h3>CommonJS 対 ESM</h3>"#,
        r#"<p>ES モジュールが標準です。静的で、import は実行前に解決されます。だからバンドラはツリーシェイクでき、エンジンは誤りを早く見つけられます。CommonJS は動的です。<code class="tp">require</code> は関数呼び出しで、どこでも起こせます。</p>"#,
        r#"<pre><code>// bag.mjs
export const coins = 10;
export function add(n) { return coins + n; }
export default function describe() { return "a bag"; }

// app.mjs
import describe, { coins, add } from "./bag.mjs";
console.log(describe(), add(5));
</code></pre>"#,
        r#"<p>どちらが走るかは拡張子（<code class="tp">.mjs</code> は常に ESM、<code class="tp">.cjs</code> は常に CommonJS）と <code class="tp">package.json</code> の <code class="tp">"type": "module"</code> で決まります。ESM には <code class="tp">require</code> も <code class="tp">__dirname</code> も <code class="tp">__filename</code> もありません。<code class="tp">import.meta.url</code> から導きます。ESM はトップレベル <code class="kw">await</code> も許し、CommonJS には決してなかったものです。</p>"#,
        r#"<pre><code>import { fileURLToPath } from "node:url";
import path from "node:path";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const data = await readJson("./data.json");   // top-level await
</code></pre>"#,
        r#"<h3>npm と package.json</h3>"#,
        r#"<p>npm は3つを同時に担います。レジストリ、コマンドラインクライアント、マニフェスト形式。マニフェストが契約で、パッケージ名、入口、スクリプト、依存を宣言します。ロックファイルが正確な木を固定し、2台のマシンが同じバイトをインストールします。</p>"#,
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
        r#"<p><code class="tp">dependencies</code> は実行時に必要で、<code class="tp">devDependencies</code> は開発中だけ必要です。<code class="tp">^4.19.0</code> のキャレットはマイナー更新を許し、メジャーの更新は許しません。「決して更新しない」と「火曜日に壊れる」の妥協です。<code class="tp">npm ci</code> はロックファイルのとおりにインストールし、CI で使うべきコマンドです。</p>"#,
        r#"<h3>path と fs</h3>"#,
        r#"<p>パスを文字列連結で組み立てないこと。<code class="kw">path.join</code> は現在のプラットフォームの区切りに正規化し、<code class="kw">path.resolve</code> は絶対パスを作り、<code class="kw">path.parse</code> はパスを部品に分けます。</p>"#,
        r#"<pre><code>import path from "node:path";
import { readFile, writeFile } from "node:fs/promises";

const file = path.join("data", "bag.json");
const text = await readFile(file, "utf8");
await writeFile(file, JSON.stringify({ coins: 10 }, null, 2), "utf8");
</code></pre>"#,
        r#"<p><code class="tp">fs/promises</code> は Promise を返すので、<code class="kw">await</code> と <code class="tp">try</code>/<code class="tp">catch</code> と組めます。コールバック API も残っていて間違いではありません。ただ古いだけです。メモリより大きなファイルには、全部読まずにストリームを使いましょう。</p>"#,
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
        r#"<h3>process：プログラム自身</h3>"#,
        r#"<p><code class="kw">process</code> オブジェクトは環境、引数、作業ディレクトリ、終了コードを公開します。設定は環境変数から来て、秘密情報は決してリポジトリに置きません。</p>"#,
        r#"<pre><code>const port = Number(process.env.PORT ?? 3000);
const [, , ...args] = process.argv;      // skip node and the script path

if (args.includes("--verbose")) {
  console.log("verbose mode");
}

process.exitCode = 1;                     // graceful non-zero exit
</code></pre>"#,
        r#"<p><code class="tp">process.exit()</code> を呼ぶより <code class="tp">process.exitCode</code> を設定するのを好みましょう。前者は即座に終了し、stdout への未完了の書き込みを切り落としかねません。イベントループに仕事がなくなれば、プロセスは自分で終わります。</p>"#,
        r#"<h3>JSON、万能の封筒</h3>"#,
        r#"<p>JSON は JavaScript ではありません。見た目は似ていますが。キーは二重引用符で囲む必要があり、コメントは違法で、<code class="kw">undefined</code> と関数は直列化のあいだに静かに消えます。防御的に解析しましょう。壊れたファイルは <code class="tp">SyntaxError</code> を投げます。</p>"#,
        r#"<pre><code>const text = await readFile("bag.json", "utf8");

let bag;
try {
  bag = JSON.parse(text);
} catch (err) {
  console.error("invalid JSON:", err.message);
  bag = { coins: 0 };
}
</code></pre>"#,
        r#"<p>人間が編集する設定ファイルでは、その try/catch は任意ではありません。親切なメッセージと、起動時のスタックトレースの差です。機械が書くキャッシュなら、壊れたファイルはたいてい「作り直す」を意味し、まったく別の回復戦略になります。</p>"#,
        r#"<p>市場は開いています。モジュールがコードを区切り、npm が世界のパッケージを運び、<code class="kw">fs</code> と <code class="kw">path</code> がディスクに安全に触れ、<code class="kw">process</code> がプログラムを環境につなぎます。この4つの境界を尊重する Node プロジェクトは、最初のスプリントのずっと後まで読みやすく保たれます。</p>"#,
    ],
};



pub const JA_CH07: Article = Article {
    chapter_id: "oop",
    lang: "ja",
    title: "プロトタイプの神殿：クラス、this、継承",
    paragraphs: &[
        r#"<p>JavaScript のオブジェクトシステムは珍しいものです。機械のレベルにクラスはなく、他のオブジェクトへ委譲するオブジェクトだけがあります。2015年に加わった <code class="kw">class</code> はその機構の上の構文で、快い構文ですが、構文にすぎません。下にあるプロトタイプを理解すれば、<code class="kw">this</code>、継承、<code class="tp">instanceof</code> が魔法でなくなります。</p>"#,
        r#"<h3>クラスではなくプロトタイプ</h3>"#,
        r#"<p>すべてのオブジェクトは別のオブジェクトへの内部リンクを持ちます。プロトタイプです。オブジェクトが持たないプロパティを読むと、JavaScript はリンクを辿り、さらに次を辿り、見つけるか <code class="kw">null</code> に達するまで続けます。その連鎖が継承システムのすべてです。</p>"#,
        r#"<pre><code>const crab = { wave() { return "hello"; } };
const king = Object.create(crab);
king.crown = true;

console.log(king.wave());     // "hello" — found on the prototype
console.log(king.crown);      // true — own property
console.log(Object.getPrototypeOf(king) === crab); // true
</code></pre>"#,
        r#"<p>これはコピーではなく委譲です。千のインスタンスがひとつのメソッドオブジェクトを共有します。だからプロトタイプにメソッドを足すと、既存のすべてのインスタンスに影響します。強力で、長時間動くプロセスではときに驚きの源になります。</p>"#,
        r#"<h3>クラスとコンストラクタ</h3>"#,
        r#"<p>クラス宣言は関数とプロトタイプオブジェクトを作り、結びつけます。<code class="kw">new</code> はオブジェクトを作り、プロトタイプにリンクし、<code class="kw">this</code> を新しいオブジェクトに束縛してコンストラクタを走らせ、それを返します。</p>"#,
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
        r#"<p>メソッドはインスタンスではなく <code class="tp">Crab.prototype</code> に住みます。だから <code class="tp">Object.keys(ferris)</code> は <code class="tp">name</code> だけを示し、同じデータを持つ2つのインスタンスを比べても <code class="kw">false</code> になります。自分で <code class="tp">equals</code> を定義しない限り、オブジェクトは同一性で比べられます。</p>"#,
        r#"<h3>プライベートフィールド</h3>"#,
        r#"<p>長いあいだ、私有性は命名の慣習でした。アンダースコアは「触るな」を意味しました。ES2022 からはハッシュがそれを本物にします。フィールドはクラス本体の外から到達できず、<code class="tp">JSON.stringify</code> さえ見えません。</p>"#,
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
        r#"<h3>継承と super</h3>"#,
        r#"<p><code class="kw">extends</code> は2つのプロトタイプを結び、コンストラクタの連鎖を用意します。サブクラスのコンストラクタは <code class="kw">this</code> に触れる前に <code class="tp">super()</code> を呼ばねばなりません。親が先にオブジェクトを組み立てる必要があるからです。</p>"#,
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
        r#"<p>継承は強い主張です。「これはあれの一種だ」。本物の is-a 関係のために取っておく価値があります。<code class="tp">EventEmitter</code> を継承する <code class="tp">Logger</code> は筋が通ります。<code class="tp">Database</code> を継承する <code class="tp">User</code> は通りません。それは has-a で、合成のほうがよく表せます。</p>"#,
        r#"<h3>ゲッター、セッター、静的メンバー</h3>"#,
        r#"<p>ゲッターはプロパティのように読めるメソッド、セッターは代入時に走るメソッドです。検証と派生値の自然な場所で、呼び出し側を清潔に保ちます。</p>"#,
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
        r#"<p>静的メンバーはインスタンスではなくクラスに属します。<code class="tp">Bag.empty()</code> は工場で、<code class="tp">Math.max</code> も標準ライブラリの同じ考えです。変更するメソッドが <code class="kw">this</code> を返すと連鎖ができ、ビルダーには読みやすく、それ以外には読みにくくなります。</p>"#,
        r#"<h3>実践の this</h3>"#,
        r#"<p><code class="kw">this</code> は呼び出し時に決まります。4つの規則でほぼすべてを覆えます。メソッド呼び出しはオブジェクトを束縛し、素の呼び出しは strict モードで <code class="kw">undefined</code> を束縛し、<code class="kw">new</code> は新しいインスタンスを束縛し、<code class="tp">call</code>/<code class="tp">apply</code>/<code class="tp">bind</code> は明示的に束縛します。アロー関数はすべてを飛ばして継承します。</p>"#,
        r#"<pre><code>class Counter {
  count = 0;

  tick() { this.count += 1; }

  start() {
    setInterval(() =&gt; this.tick(), 1000);  // arrow keeps this
  }
}
</code></pre>"#,
        r#"<p>この例は実世界で最もよくある場合です。コールバックとして渡されたメソッドは、アローで包むか、bind するか、アローの初期化子を持つクラスフィールドとして定義しない限り、オブジェクトを失います。エラーメッセージは毎回同じ、「cannot read properties of undefined」です。</p>"#,
        r#"<h3>instanceof、toString、そしてプロトコルの残り</h3>"#,
        r#"<p><code class="kw">instanceof</code> はプロトタイプチェーンを辿るので、サブクラスのインスタンスは親のインスタンスでもあります。<code class="tp">toString</code> は文字列変換とテンプレートリテラルが参照し、<code class="tp">valueOf</code> は数値変換が参照します。実装すれば、オブジェクトは組み込み型のように振る舞います。</p>"#,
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
        r#"<h3>合成と工場</h3>"#,
        r#"<p>ほとんどの場合、クラスはまったく要りません。クロージャを持つオブジェクトを返す工場関数は、私有性と合成を与え、失う <code class="kw">this</code> もありません。クラスが正しい道具なのは、同じ形のインスタンスがたくさん要る、<code class="tp">instanceof</code> 検査が要る、それを前提とするフレームワークと統合する場合です。</p>"#,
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
        r#"<p>神殿はクラス宣言ではなく委譲の上に建っています。糖衣の後ろのプロトタイプチェーンが見えれば、クラス、工場、素のオブジェクトの選択は習慣ではなく設計判断になります。それがこの章のすべての要点です。</p>"#,
    ],
};

pub static JA_ARTICLES: &[Article] = &[JA_CH01, JA_CH02, JA_CH03, JA_CH04, JA_CH05, JA_CH06, JA_CH07];
