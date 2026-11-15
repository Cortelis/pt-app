//! Simplified Chinese editions of the Rust codex articles.
//!
//! Kept in a separate module so the three-language `ARTICLES` table stays
//! untouched. `find_article` prefers these when `lang == "zh"`.

use crate::articles::Article;

pub const ZH_BASICS: Article = Article {
    chapter_id: "basics",
    lang: "zh",
    title: "记忆花园的基础",
    paragraphs: &[
        r#"<p>欢迎，旅人。这一章是整座费里斯花园的土壤。Rust 之所以出名，是因为它承诺<i>没有垃圾回收器的内存安全</i>；而这个承诺不是在运行时兑现的，而是在<b>编译期</b>：凡是可能泄漏、重复释放或悬垂使用的程序，编译器直接拒绝构建。在你去线程里屠龙、用结构体堆城堡之前，先要学会三件朴素的事：关键字、表达式类型，以及“默认不可变”的思维方式。</p>"#,
        r#"<h3>默认不可变</h3>"#,
        r#"<p>在大多数语言里，变量是一个可以随便续杯的碗。Rust 把默认值反了过来：<code class="kw">let</code> 把名字<b>不可变地</b>绑定到值上。重新赋值是编译错误——<code class="kw">cannot assign twice to immutable variable</code>。为什么？因为不可变性在 bug 出生之前就消灭了整类问题：没有意外覆盖，没有通过共享引用偷偷修改，编译器也能在确知绑定不变时做更激进的优化。</p>"#,
        r#"<p>可变并非被禁止，而是必须<b>显式</b>。关键字 <code class="kw">mut</code> 在大声宣布意图：「这里会变」。纪律很严格：每一个可变绑定都是一次有意的选择，值得一个看得见的关键字。</p>"#,
        r#"<pre><code>let name = "Ferris";      // 不可变
let mut energy = 100;     // 可变
energy += 50;             // 允许

// name = "Bo";           // error: cannot assign twice
</code></pre>"#,
        r#"<h3>一切皆表达式</h3>"#,
        r#"<p>Rust 是一门<i>面向表达式</i>的语言：几乎一切都计算出一个值。<code class="kw">let</code> 语句把值绑定到名字；块 <code class="tp">{ … }</code> 的值是它最后一个表达式；连 <code class="kw">if</code> 和 <code class="kw">match</code> 都返回值。带分号的语句会丢弃自己的值，求值为单元类型 <code class="kw">()</code>——Rust 对「什么都没有」的礼貌说法。</p>"#,
        r#"<pre><code>let harvest = {
    let seeds = 3;
    seeds * 4          // 没有分号：这就是块的值
};                     // harvest == 12
</code></pre>"#,
        r#"<p>初学者的经典陷阱就藏在这个分号里：在函数体最后一行加上 <code class="tp">;</code>，返回类型会悄悄变成 <code class="kw">()</code>，然后编译器抱怨「类型不匹配」。当一条错误第一眼看不懂时，先找找多余的分号——它是花园里最常见的幽灵。</p>"#,
        r#"<h3>基本类型速览</h3>"#,
        r#"<p>整数分有符号与无符号两族，各有八种宽度：从 <code class="kw">i8</code>/<code class="kw">u8</code> 到 <code class="kw">i128</code>/<code class="kw">u128</code>，再加上用于索引的机器字长 <code class="kw">isize</code>/<code class="kw">usize</code>。默认是 <code class="kw">i32</code>——上下文没有更好建议时编译器会选它。</p>"#,
        r#"<p>浮点有两种宽度：<code class="kw">f32</code> 与 <code class="kw">f64</code>（默认，也是 95% 情况下的正确选择）。<code class="kw">bool</code> 严格只有 <code class="kw">true</code> 或 <code class="kw">false</code>——没有“真值数字”混进来。<code class="kw">char</code> 不是字节：它是一个完整的 <b>Unicode 标量</b>，所以 <code class="tp">'Ф'</code>、<code class="tp">'한'</code> 和 <code class="tp">'🦀'</code> 都是合法的单字符。空元组 <code class="kw">()</code>（「单元」）表示「没有有意义的值」。</p>"#,
        r#"<pre><code>let level: u8 = 7;          // 0..=255
let price: f64 = 12.5;      // 默认浮点
let awake: bool = true;     // 严格 true | false
let crab: char = '🦀';      // 完整 Unicode 标量，4 字节
</code></pre>"#,
        r#"<h3>遮蔽与可变</h3>"#,
        r#"<p>初学者常把<i>遮蔽</i>和<i>可变</i>混为一谈。遮蔽什么也没改：<code class="kw">let y = y + 1;</code> 创造了一个全新的绑定，旧的还在，只是被挡住了。它甚至可以改变类型：文本变成数字，数字变成布尔。数据流保持线性、可审计：每一次变换都有自己的声明。而可变则是原地改写同一个单元。</p>"#,
        r#"<p>当一个值要经过多个阶段时，遮蔽特别好用：把字符串解析成数字并保留同一个名字，原地换算单位，或者用更友好的类型复用循环变量。因为每个阶段都是新绑定，编译器记得每个阶段的确切类型，代码读起来像日记——一行一次变换。</p>"#,
        r#"<pre><code>let input = "42";
let input = input.parse::&lt;i32&gt;().unwrap();  // 现在是 i32
let input = input * 2;                        // 还是 i32
</code></pre>"#,
        r#"<h3>所有权的三条黄金法则</h3>"#,
        r#"<ul><li>1. 每个值在任意时刻只有一个<b>所有者</b>。</li><li>2. 所有者离开作用域时，值被<b>丢弃</b>（内存自动释放，没有 GC）。</li><li>3. 赋值或传参会让值<b>移动</b>；旧名字随即失效。</li></ul>"#,
        r#"<p>移动语义让新手害怕、让老手欢喜。<code class="kw">String</code> 把字节放在堆上；悄悄复制它会滋生 use-after-free，所以除非你明确要求，Rust 拒绝复制。当你真的需要一份平行副本时，调用 <code class="kw">.clone()</code>，并为每一个被复制的字节付出代价。想让多个读者看同一份数据？你很快就会遇到 <code class="kw">&amp;</code> 引用。</p>"#,
        r#"<p>移动发生在每次赋值、每次传参和每次返回——不只是 <code class="kw">String</code>。按值接收 <code class="kw">String</code> 的函数会成为它的新所有者，调用方的名字在调用点死亡。把值返回则把所有权交还。这就是 Rust 数据流的分层契约，而编译器机械地执行它——不需要运行时的看门狗。</p>"#,
        r#"<h3>Copy 与 Clone</h3>"#,
        r#"<p>小而平坦的值（<code class="kw">i32</code>、<code class="kw">f64</code>、<code class="kw">bool</code>、<code class="kw">char</code>，以及由它们组成的元组）带有特殊的 <code class="kw">Copy</code> 标记：赋值会悄悄复制，因为逐位复制不可能造成内存错误。所有基于堆的类型都需要显式的 <code class="kw">.clone()</code>：那一次停顿就是诚实的代价——你清楚看到昂贵的复制发生在哪里。</p>"#,
        r#"<pre><code>let n = 42;
let m = n;          // Copy：n 仍然可用
let s = String::from("Ferris");
let t = s.clone();  // 显式复制：s 仍然可用
// let u = s;       // 会移动 s——s 在这里死亡
</code></pre>"#,
        r#"<h3>借用与借用检查器</h3>"#,
        r#"<p>借用让你在不交出所有权的前提下临时访问数据。<code class="kw">&amp;T</code> 是共享（只读）借用，可以有任意多个；<code class="kw">&amp;mut T</code> 是独占（可写）借用，同一时刻只能有一个。两者不能同时存在——这就是「别名 XOR 可变性」，Rust 内存安全的核心教条。</p>"#,
        r#"<pre><code>let mut garden = String::from("roses");
let view = &amp;garden;            // 只读借用
println!("{}", view);

let editor = &amp;mut garden;      // 独占借用
editor.push_str(" and ferns");
// println!("{}", view);       // 错误：view 还活着
</code></pre>"#,
        r#"<p>借用检查器不是敌人，而是一位极其较真的图书管理员：它确保没有人在你写字时翻同一页。它带来的回报是：数据竞态在编译期就不可能存在。刚开始你会和它吵架；熟悉之后，你会把它当成免费的正确性证明。</p>"#,
        r#"<h3>切片：零成本的内存视图</h3>"#,
        r#"<p>切片是对一段连续元素的引用，不拥有数据、不复制数据。<code class="kw">&amp;str</code> 是字符串切片，<code class="kw">&amp;[T]</code> 是任意元素类型的切片。它们在运行时是一个「胖指针」：地址加长度。</p>"#,
        r#"<pre><code>let text = String::from("Ferris Garden");
let name: &amp;str = &amp;text[0..6];   // "Ferris"
let nums = [10, 20, 30, 40];
let pair: &amp;[i32] = &amp;nums[1..3]; // [20, 30]
</code></pre>"#,
        r#"<p>切片让函数可以接受「任何长得像字符串的东西」：参数写成 <code class="kw">&amp;str</code>，既能接收 <code class="kw">&amp;String</code>，也能接收字面量。这是 Rust API 设计里最常用的一个技巧，也让零成本抽象落到了实处。</p>"#,
        r#"<p>这一章的内容看似琐碎，却决定了后面十章的手感：默认不可变让你少想状态，表达式让代码更紧凑，所有权与借用让内存安全成为编译期的事实而不是运行时的祈祷。费里斯会补一句：把每个例子亲手敲一遍，然后故意弄坏它——编译器的报错是这座花园里最好的老师。</p>"#,
    ],
};

pub const ZH_FLOW: Article = Article {
    chapter_id: "flow",
    lang: "zh",
    title: "流程与函数的符文",
    paragraphs: &[
        r#"<p>控制流决定程序往哪里走，函数决定程序如何被复用。Rust 在这两件事上都很克制：分支只有 <code class="kw">if</code> 和 <code class="kw">match</code>，循环只有 <code class="kw">loop</code>、<code class="kw">while</code> 和 <code class="kw">for</code>，而函数是一等公民，签名里写清每一个类型。</p>"#,
        r#"<h3>if 是表达式</h3>"#,
        r#"<p>条件不需要括号，但花括号是必须的。更重要的是，<code class="kw">if</code> 会返回一个值，所以可以直接用它初始化变量——前提是每个分支的类型一致。</p>"#,
        r#"<pre><code>let energy = 80;
let mood = if energy &gt; 50 { "strong" } else { "tired" };
println!("{}", mood);
</code></pre>"#,
        r#"<p>如果某个分支忘了返回值（比如多写了一个分号），类型就会变成 <code class="kw">()</code>，编译器会抱怨分支类型不一致。这不是刁难，而是让你在写下的那一刻就想清楚「这个分支产出什么」。</p>"#,
        r#"<h3>match 与模式</h3>"#,
        r#"<p><code class="kw">match</code> 把一个值与一系列模式逐一比较，执行第一个匹配的分支。它必须是<b>穷尽</b>的：编译器会检查你是否覆盖了所有可能。这正是 Rust 让人安心的地方——新增一个枚举变体，所有忘记处理它的 <code class="kw">match</code> 都会立刻报错。</p>"#,
        r#"<pre><code>enum Gate { Locked, Guarded, Open }

let gate = Gate::Locked;
let label = match gate {
    Gate::Locked =&gt; "sealed",
    Gate::Guarded =&gt; "watched",
    Gate::Open =&gt; "free",
};
</code></pre>"#,
        r#"<p>模式可以解构：<code class="tp">Some(x)</code> 取出值，<code class="tp">Ok(v)</code> 取出成功的结果，元组和结构体也能按位置或字段拆开。下划线 <code class="tp">_</code> 是通配符，接住所有还没被认领的情况。</p>"#,
        r#"<pre><code>let pair = (3, 5);
match pair {
    (0, 0) =&gt; println!("origin"),
    (x, 0) =&gt; println!("on x axis at {}", x),
    (x, y) =&gt; println!("at {},{}", x, y),
}
</code></pre>"#,
        r#"<p>范围模式让数字区间变得简洁：<code class="tp">1..=5</code> 匹配 1 到 5（含 5），<code class="tp">6..</code> 匹配 6 及以上。配合守卫条件 <code class="kw">if</code>，一个分支可以表达相当复杂的规则。</p>"#,
        r#"<pre><code>match score {
    90..=100 =&gt; "archmage",
    70..=89 =&gt; "adept",
    0..=69 =&gt; "novice",
    _ =&gt; "impossible",
}
</code></pre>"#,
        r#"<h3>三种循环</h3>"#,
        r#"<p><code class="kw">loop</code> 是无限循环，只能靠 <code class="kw">break</code> 离开；它还可以带一个值：<code class="tp">break 42</code> 会让整个 <code class="kw">loop</code> 表达式求值为 42。<code class="kw">while</code> 在每轮之前检查条件。<code class="kw">for</code> 遍历迭代器，是最常用也最安全的一种——它不可能越界。</p>"#,
        r#"<pre><code>let mut n = 3;
while n &gt; 0 {
    println!("{}", n);
    n -= 1;
}

for i in 0..3 {
    println!("{}", i);
}

let answer = loop {
    break 42;
};
</code></pre>"#,
        r#"<p>范围 <code class="tp">0..3</code> 是左闭右开，<code class="tp">0..=3</code> 是闭区间。遍历集合时优先用 <code class="kw">for</code> 而不是下标循环：前者不会越界，也更容易被优化。</p>"#,
        r#"<h3>函数与签名</h3>"#,
        r#"<p>函数用 <code class="kw">fn</code> 声明，参数必须写类型，返回类型写在箭头之后。没有箭头就是返回 <code class="kw">()</code>。函数体最后一个表达式就是返回值——不要加分号。</p>"#,
        r#"<pre><code>fn double(n: i32) -&gt; i32 {
    n * 2
}

fn greet(name: &amp;str) {
    println!("Hello, {}", name);
}
</code></pre>"#,
        r#"<p>参数是移动还是借用，取决于类型：按值传 <code class="kw">String</code> 会移动，传 <code class="kw">&amp;str</code> 只是借用。把「我只读」写进签名，调用方就不必交出所有权——这是 Rust API 设计的基本礼貌。</p>"#,
        r#"<h3>提前返回与 ? 运算符</h3>"#,
        r#"<p>函数里可以用 <code class="kw">return</code> 提前离开。处理错误时，<code class="tp">?</code> 运算符会在失败时立刻把错误向上返回，成功时取出值——它让「快乐路径」保持线性，不必层层缩进。</p>"#,
        r#"<pre><code>fn parse_age(text: &amp;str) -&gt; Result&lt;u8, std::num::ParseIntError&gt; {
    let age: u8 = text.trim().parse()?;
    Ok(age)
}
</code></pre>"#,
        r#"<p><code class="tp">?</code> 只能用在返回 <code class="kw">Result</code> 或 <code class="kw">Option</code> 的函数里，并且错误类型要能转换。它看起来像异常，但本质完全不同：错误是返回值，调用者看得见、也必须处理。</p>"#,
        r#"<h3>闭包</h3>"#,
        r#"<p>闭包是能捕获环境的匿名函数：<code class="tp">|x| x + 1</code>。它有三种捕获方式——不可变借用、可变借用、取得所有权——编译器会自动选择最宽松的那种，必要时用 <code class="kw">move</code> 强制取得所有权。</p>"#,
        r#"<pre><code>let factor = 3;
let triple = |n| n * factor;
println!("{}", triple(7));

let owned = move |n: i32| n + factor;
</code></pre>"#,
        r#"<p>闭包在迭代器链里无处不在：<code class="tp">map</code>、<code class="tp">filter</code>、<code class="tp">sort_by_key</code> 都接受闭包。它们通常会被内联，所以「用闭包」并不等于「性能更差」。</p>"#,
        r#"<h3>把逻辑拆小</h3>"#,
        r#"<p>Rust 没有异常，也没有隐式的空值，所以函数的边界特别清晰：输入是什么、输出是什么、可能失败在哪里，签名里都写着。把复杂的 <code class="kw">match</code> 拆成几个小函数，每个函数只做一件事，比在一个巨型函数里嵌套五层要容易读得多。</p>"#,
        r#"<pre><code>fn classify(score: u32) -&gt; &amp;'static str {
    match score {
        90.. =&gt; "archmage",
        70.. =&gt; "adept",
        _ =&gt; "novice",
    }
}
</code></pre>"#,
        r#"<p>这一章的工具都不难，难的是习惯：用表达式而不是语句，用 <code class="kw">match</code> 而不是一串 <code class="kw">if</code>，用 <code class="kw">for</code> 而不是下标，用 <code class="tp">?</code> 而不是层层嵌套。养成之后，代码会自然地变短、变清楚。</p>"#,
    ],
};

pub const ZH_STRUCTS: Article = Article {
    chapter_id: "forms",
    lang: "zh",
    title: "结构与枚举的殿堂",
    paragraphs: &[
        r#"<p>数据需要形状。Rust 给你两种：<code class="kw">struct</code> 把多个字段绑在一个名字下，<code class="kw">enum</code> 表示「若干可能之一」。两者都是值类型，都可以带方法，也都能被模式匹配拆开。</p>"#,
        r#"<h3>结构体</h3>"#,
        r#"<p>结构体把相关的值放在一起，并给每个字段一个名字。字段名让代码自解释——<code class="tp">point.x</code> 比 <code class="tp">point.0</code> 清楚得多。结构体默认不可变，要修改字段，绑定本身必须是 <code class="kw">mut</code>。</p>"#,
        r#"<pre><code>struct Guardian {
    name: String,
    power: u16,
    shield: u16,
}

let mut g = Guardian { name: String::from("Ferris"), power: 42, shield: 10 };
g.power += 1;
</code></pre>"#,
        r#"<p>创建实例时必须写全所有字段，除非用更新语法 <code class="tp">..other</code> 从另一个实例继承剩下的字段。这个语法会移动未被复制的字段，所以之后原实例可能部分失效。</p>"#,
        r#"<pre><code>let upgraded = Guardian {
    power: 99,
    ..g
};
// g.name 已被移动，g 不能再整体使用
</code></pre>"#,
        r#"<h3>元组结构与单元结构</h3>"#,
        r#"<p>字段没有名字的结构体叫元组结构体，用 <code class="tp">.0</code>、<code class="tp">.1</code> 访问。它适合「新类型」模式：用一个薄包装区分含义相同但不可混用的值，比如把 <code class="kw">f64</code> 包成 <code class="kw">Meters</code>。完全没有字段的结构体叫单元结构体，常用来实现标记 trait。</p>"#,
        r#"<pre><code>struct Meters(f64);
struct Seconds(f64);

fn walk(d: Meters) { /* ... */ }
// walk(Seconds(3.0)); // 类型不匹配，编译失败
</code></pre>"#,
        r#"<h3>方法与 impl</h3>"#,
        r#"<p>方法写在 <code class="kw">impl</code> 块里，第一个参数是 <code class="kw">self</code>、<code class="kw">&amp;self</code> 或 <code class="kw">&amp;mut self</code>。只读方法用 <code class="kw">&amp;self</code>，修改用 <code class="kw">&amp;mut self</code>，消耗自身用 <code class="kw">self</code>。签名就是文档：调用者一眼知道会不会被拿走。</p>"#,
        r#"<pre><code>impl Guardian {
    fn power(&amp;self) -&gt; u16 { self.power }

    fn train(&amp;mut self) {
        self.power += 1;
    }

    fn into_name(self) -&gt; String { self.name }
}
</code></pre>"#,
        r#"<p>关联函数不带 <code class="kw">self</code>，用 <code class="tp">Type::function()</code> 调用，常用来做构造器：<code class="tp">Guardian::new("Ferris")</code>。Rust 没有构造函数语法，这就是全部惯例。</p>"#,
        r#"<h3>枚举：有限的可能性</h3>"#,
        r#"<p>枚举列出所有合法的变体。与 C 的枚举不同，Rust 的变体可以携带数据：每个变体都是独立的形状。这让枚举成为表达「之一」的强大工具，而不是一组整数常量。</p>"#,
        r#"<pre><code>enum Gate {
    Locked,
    Guarded(u8),
    Open { since: u32 },
}
</code></pre>"#,
        r#"<p><code class="kw">Option&lt;T&gt;</code> 就是标准库里的枚举：<code class="tp">Some(value)</code> 或 <code class="tp">None</code>。Rust 没有 null，缺失被显式建模成一个类型，编译器因此能强制你处理它。</p>"#,
        r#"<pre><code>fn find_name(id: u32) -&gt; Option&lt;&amp;'static str&gt; {
    if id == 1 { Some("Ferris") } else { None }
}

match find_name(1) {
    Some(name) =&gt; println!("found {}", name),
    None =&gt; println!("missing"),
}
</code></pre>"#,
        r#"<h3>if let 与 while let</h3>"#,
        r#"<p>当你只关心一个变体时，<code class="kw">if let</code> 比完整的 <code class="kw">match</code> 更轻。<code class="kw">while let</code> 则在模式仍然匹配时持续循环，常用于弹出栈或读取迭代器。</p>"#,
        r#"<pre><code>if let Some(name) = find_name(1) {
    println!("{}", name);
}

let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{}", top);
}
</code></pre>"#,
        r#"<p>注意 <code class="kw">if let</code> 不会检查穷尽性：没匹配的情况被悄悄忽略。当「其他情况」也需要处理时，老老实实用 <code class="kw">match</code>。</p>"#,
        r#"<h3>用枚举代替布尔标志</h3>"#,
        r#"<p>两个布尔值能表达四种状态，但读代码的人要在脑子里做真值表。一个四变体的枚举把状态写清楚，而且 <code class="kw">match</code> 会强迫你处理每一种。</p>"#,
        r#"<pre><code>enum Status { Idle, Running, Paused, Done }

fn label(s: Status) -&gt; &amp;'static str {
    match s {
        Status::Idle =&gt; "idle",
        Status::Running =&gt; "running",
        Status::Paused =&gt; "paused",
        Status::Done =&gt; "done",
    }
}
</code></pre>"#,
        r#"<h3>派生常用 trait</h3>"#,
        r#"<p>大多数结构体和枚举都想要 <code class="kw">Debug</code>（能用 <code class="tp">{:?}</code> 打印）和 <code class="kw">Clone</code>（能显式复制）。<code class="kw">#[derive(...)]</code> 一行就能生成这些实现；<code class="kw">PartialEq</code> 让 <code class="tp">==</code> 可用。</p>"#,
        r#"<pre><code>#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

let p = Point { x: 1, y: 2 };
println!("{:?}", p);
</code></pre>"#,
        r#"<p>派生不是魔法：它按字段逐个实现。所以 <code class="kw">Clone</code> 的代价等于复制所有字段，<code class="kw">PartialEq</code> 会逐个比较。知道这一点，你就不会在热路径上无意中做昂贵的复制。</p>"#,
        r#"<h3>把数据形状想清楚</h3>"#,
        r#"<p>写 Rust 的时间大多花在「这个状态应该长什么样」上，而不是写循环。把非法状态从类型里排除掉——用枚举代替布尔组合，用新类型代替裸数字——后面的代码会顺很多。编译器会替你把守这些形状。</p>"#,
        r#"<p>这一章的核心不是语法，而是建模：结构体表达「同时拥有」，枚举表达「其中之一」，<code class="kw">Option</code> 表达「可能没有」。三者组合起来，几乎能描述任何领域模型，而且不需要运行时检查。</p>"#,
    ],
};

pub const ZH_COLLECTIONS: Article = Article {
    chapter_id: "collections",
    lang: "zh",
    title: "收藏之库",
    paragraphs: &[
        r#"<p>程序大部分时间在整理一堆东西：列表、键值对、去重后的集合。Rust 标准库给了三种主力容器：<code class="kw">Vec&lt;T&gt;</code>、<code class="kw">HashMap&lt;K, V&gt;</code>，以及迭代器。它们都遵循所有权规则，所以「谁拥有元素」始终清楚。</p>"#,
        r#"<h3>Vec：可增长的数组</h3>"#,
        r#"<p><code class="kw">Vec&lt;T&gt;</code> 在堆上持有连续元素，长度可变。它在栈上是一个三元组：指针、长度、容量。超过容量时，它会分配更大的数组并搬过去，所以预先 <code class="tp">with_capacity</code> 能省掉多次搬运。</p>"#,
        r#"<pre><code>let mut spells = Vec::new();
spells.push("fire");
spells.push("ice");

let nums = vec![1, 2, 3];
println!("{} {}", spells.len(), nums.len());
</code></pre>"#,
        r#"<p><code class="tp">vec!</code> 宏是最常用的构造方式。<code class="kw">push</code> 在末尾追加，<code class="kw">pop</code> 取出末尾并返回 <code class="kw">Option&lt;T&gt;</code>——空的时候是 <code class="kw">None</code>，不会 panic。</p>"#,
        r#"<pre><code>let mut stack = vec![1, 2];
assert_eq!(stack.pop(), Some(2));
assert_eq!(stack.pop(), Some(1));
assert_eq!(stack.pop(), None);
</code></pre>"#,
        r#"<h3>索引与 get</h3>"#,
        r#"<p>下标访问 <code class="tp">v[i]</code> 越界会 panic；<code class="tp">v.get(i)</code> 返回 <code class="kw">Option&lt;&amp;T&gt;</code>，越界时是 <code class="kw">None</code>。前者适合「我确信它存在」的场合，后者适合外部输入。</p>"#,
        r#"<pre><code>let v = vec![10, 20, 30];
println!("{}", v[1]);

match v.get(5) {
    Some(x) =&gt; println!("{}", x),
    None =&gt; println!("out of range"),
}
</code></pre>"#,
        r#"<p>注意 <code class="kw">&amp;v[i]</code> 借出的是引用，而 <code class="tp">v[i]</code> 在元素是 <code class="kw">Copy</code> 时会复制。对 <code class="kw">String</code> 这类非 Copy 类型，直接下标会尝试移动，通常编译不过——用 <code class="kw">&amp;v[i]</code> 或 <code class="tp">.get()</code>。</p>"#,
        r#"<h3>HashMap</h3>"#,
        r#"<p><code class="kw">HashMap&lt;K, V&gt;</code> 用哈希表存键值对，平均常数时间查找。键必须实现 <code class="kw">Eq</code> 和 <code class="kw">Hash</code>。和 Vec 一样，它拥有自己的键和值。</p>"#,
        r#"<pre><code>use std::collections::HashMap;

let mut bag = HashMap::new();
bag.insert("coins", 10);
bag.insert("gems", 3);

println!("{:?}", bag.get("coins"));
</code></pre>"#,
        r#"<p><code class="tp">get</code> 返回 <code class="kw">Option&lt;&amp;V&gt;</code>。<code class="tp">entry</code> API 更适合「有就改、没有就插」的场景，它只做一次查找。</p>"#,
        r#"<pre><code>let mut counts = HashMap::new();
for word in ["crab", "garden", "crab"] {
    *counts.entry(word).or_insert(0) += 1;
}
println!("{:?}", counts);
</code></pre>"#,
        r#"<h3>迭代器：map、filter、collect</h3>"#,
        r#"<p>迭代器是惰性的：<code class="tp">map</code> 和 <code class="tp">filter</code> 只是搭好管道，真正推动它的是消费函数，比如 <code class="tp">collect</code>、<code class="tp">sum</code>、<code class="tp">for_each</code>。这种惰性让多次变换可以融合成一次遍历。</p>"#,
        r#"<pre><code>let nums = vec![1, 2, 3, 4];
let doubled: Vec&lt;i32&gt; = nums.iter().map(|n| n * 2).collect();
let evens: Vec&lt;&amp;i32&gt; = nums.iter().filter(|n| **n % 2 == 0).collect();
</code></pre>"#,
        r#"<p><code class="tp">collect</code> 的目标类型由上下文决定：写 <code class="tp">Vec&lt;_&gt;</code> 就收集成向量，写 <code class="tp">HashMap&lt;_, _&gt;</code> 就收集成字典。类型标注在这里不是噪音，而是让编译器知道你想要什么。</p>"#,
        r#"<pre><code>use std::collections::HashMap;

let pairs = vec![("a", 1), ("b", 2)];
let map: HashMap&lt;&amp;str, i32&gt; = pairs.into_iter().collect();
</code></pre>"#,
        r#"<h3>iter、iter_mut 与 into_iter</h3>"#,
        r#"<p>三个方法决定「借还是拿」：<code class="tp">iter()</code> 借出 <code class="kw">&amp;T</code>，<code class="tp">iter_mut()</code> 借出 <code class="kw">&amp;mut T</code>，<code class="tp">into_iter()</code> 取得所有权并产出 <code class="kw">T</code>。在 <code class="kw">for</code> 循环里，<code class="tp">&amp;v</code>、<code class="tp">&amp;mut v</code>、<code class="tp">v</code> 分别对应这三种。</p>"#,
        r#"<pre><code>let mut v = vec![1, 2, 3];

for x in &amp;v { print!("{} ", x); }
for x in &amp;mut v { *x += 1; }
for x in v { print!("{} ", x); }   // v 被消费
</code></pre>"#,
        r#"<p>一旦 <code class="tp">into_iter</code> 消费了容器，原变量就不能再用。编译器会拦住你——这正是它比「运行时才发现」更好的地方。</p>"#,
        r#"<h3>切片与排序</h3>"#,
        r#"<p><code class="tp">&amp;v[1..3]</code> 得到切片，不复制元素。<code class="tp">sort()</code> 原地排序，要求元素实现 <code class="kw">Ord</code>；<code class="tp">sort_by_key</code> 接受一个键函数，适合按字段排序。</p>"#,
        r#"<pre><code>let mut words = vec!["crab", "garden", "fig"];
words.sort_by_key(|w| w.len());
println!("{:?}", words);
</code></pre>"#,
        r#"<p>排序是稳定排序：相等元素保持原有顺序。需要自定义比较时用 <code class="tp">sort_by</code>，它接受一个返回 <code class="kw">Ordering</code> 的闭包。</p>"#,
        r#"<h3>选择容器</h3>"#,
        r#"<p>按操作选容器：顺序与遍历用 <code class="kw">Vec</code>，按键查找用 <code class="kw">HashMap</code>，去重用 <code class="kw">HashSet</code>，固定长度用数组。选对了，性能与可读性一起变好；选错了，后面要花十倍力气补救。</p>"#,
        r#"<p>还有一点常被忽略：容器拥有自己的元素。把 <code class="kw">String</code> 放进 <code class="kw">Vec</code> 就是把所有权交出去；想保留原变量，就放 <code class="kw">&amp;str</code> 或克隆。所有权规则在容器里同样生效，没有例外。</p>"#,
    ],
};

pub const ZH_STRINGS: Article = Article {
    chapter_id: "strings",
    lang: "zh",
    title: "字符串卷轴",
    paragraphs: &[
        r#"<p>文本是最古老的接口，也是最容易出错的地方。Rust 把字符串分成两种：<code class="kw">String</code>（拥有、可增长、堆上）与 <code class="kw">&amp;str</code>（借用、只读、可以是字面量）。理解这两者的分工，就理解了 Rust 文本处理的大半。</p>"#,
        r#"<h3>String 与 &str</h3>"#,
        r#"<p><code class="kw">String</code> 拥有自己的字节，可以追加、修改、扩容。<code class="kw">&amp;str</code> 只是借来的一段 UTF-8 字节，不拥有任何东西。函数参数优先用 <code class="kw">&amp;str</code>：它既能接收 <code class="kw">&amp;String</code>，也能接收字面量，调用方不必交出所有权。</p>"#,
        r#"<pre><code>fn greet(name: &amp;str) {
    println!("Hello, {}", name);
}

let owned = String::from("Ferris");
greet(&amp;owned);
greet("literal");
</code></pre>"#,
        r#"<p>从 <code class="kw">&amp;str</code> 得到 <code class="kw">String</code> 有三种常见方式：<code class="tp">to_string()</code>、<code class="tp">String::from()</code>、<code class="tp">.into()</code>。它们都会分配堆内存。反过来，<code class="kw">&amp;String</code> 可以自动退化为 <code class="kw">&amp;str</code>，所以传参时几乎总是写 <code class="kw">&amp;str</code>。</p>"#,
        r#"<pre><code>let a = "ferris".to_string();
let b = String::from("ferris");
let c: String = "ferris".into();
</code></pre>"#,
        r#"<h3>拼接与格式化</h3>"#,
        r#"<p><code class="tp">push_str</code> 追加一段文本，<code class="tp">push</code> 追加一个字符。它们都修改原字符串，所以变量必须是 <code class="kw">mut</code>。<code class="tp">+</code> 运算符会取得左操作数的所有权，右操作数必须是 <code class="kw">&amp;str</code>——这是它较少被使用的原因。</p>"#,
        r#"<pre><code>let mut s = String::from("Ferris");
s.push_str(" the crab");
s.push('!');
println!("{}", s);
</code></pre>"#,
        r#"<p><code class="tp">format!</code> 是最常用的拼接方式：它借用所有参数，返回一个全新的 <code class="kw">String</code>，不会消耗任何输入。需要把多个值拼成一句话时，优先用它。</p>"#,
        r#"<pre><code>let name = "Ferris";
let level = 7;
let line = format!("{} is level {}", name, level);
</code></pre>"#,
        r#"<h3>切片与边界</h3>"#,
        r#"<p>字符串切片按<b>字节</b>索引。因为 UTF-8 是变长编码，切在字符中间会 panic。安全做法是用 <code class="tp">char_indices</code> 找到合法边界，或者干脆按字符迭代。</p>"#,
        r#"<pre><code>let s = "Привет";
// let bad = &amp;s[0..1];      // panic：切在多字节字符中间
let ok = &amp;s[0..2];          // "П"

for (i, ch) in s.char_indices() {
    println!("{} {}", i, ch);
}
</code></pre>"#,
        r#"<p><code class="tp">len()</code> 返回字节数，<code class="tp">chars().count()</code> 返回字符数。对中文、俄文或 emoji，这两个数字差别很大。做「最多 20 个字」这类限制时，想清楚你要的是字节还是字符。</p>"#,
        r#"<h3>常用方法</h3>"#,
        r#"<p>文本处理大多靠一小撮方法：<code class="tp">trim</code> 去两端空白，<code class="tp">split</code> 按分隔符切开，<code class="tp">replace</code> 替换所有出现，<code class="tp">starts_with</code>/<code class="tp">ends_with</code> 检查前后缀，<code class="tp">to_uppercase</code>/<code class="tp">to_lowercase</code> 改大小写。</p>"#,
        r#"<pre><code>let raw = "  Ferris, the crab  ";
let clean = raw.trim();
let parts: Vec&lt;&amp;str&gt; = clean.split(", ").collect();
println!("{:?}", parts);
println!("{}", clean.replace("crab", "crab 🦀"));
</code></pre>"#,
        r#"<p>这些方法都返回新的 <code class="kw">&amp;str</code> 或 <code class="kw">String</code>，不会修改原值。字符串是不可变的，所以「修改」永远意味着「产生新的」——这让借用检查变得简单。</p>"#,
        r#"<h3>查找</h3>"#,
        r#"<p><code class="tp">find</code> 返回 <code class="kw">Option&lt;usize&gt;</code>（字节位置），<code class="tp">contains</code> 返回布尔，<code class="tp">count</code> 统计出现次数。注意 <code class="tp">find</code> 的位置是字节偏移，不是字符序号。</p>"#,
        r#"<pre><code>let text = "hello ferris";
println!("{:?}", text.find("ferris"));   // Some(6)
println!("{}", text.contains("crab"));   // false
println!("{}", text.matches('l').count());
</code></pre>"#,
        r#"<h3>解析与转换</h3>"#,
        r#"<p><code class="tp">parse()</code> 把文本变成数字或其他类型，返回 <code class="kw">Result</code>。类型由上下文推断，所以常写成 <code class="tp">"42".parse::&lt;i32&gt;()</code>。失败时是 <code class="tp">ParseIntError</code>，可以用 <code class="tp">?</code> 往上抛。</p>"#,
        r#"<pre><code>let n: i32 = "42".parse().unwrap();
let f: f64 = "3.14".parse().unwrap();
</code></pre>"#,
        r#"<p><code class="tp">to_string()</code> 与 <code class="tp">format!</code> 走的是 <code class="kw">Display</code> trait；<code class="tp">{:?}</code> 走的是 <code class="kw">Debug</code>。自定义类型想被打印，就得实现其中之一——下一章会细讲。</p>"#,
        r#"<h3>字节与字符</h3>"#,
        r#"<p>需要处理二进制或非 UTF-8 数据时，用 <code class="kw">&amp;[u8]</code> 或 <code class="kw">Vec&lt;u8&gt;</code>，再用 <code class="tp">std::str::from_utf8</code> 校验。不要假设「字符串就是字节数组」——Rust 的类型系统正是在阻止这个假设。</p>"#,
        r#"<pre><code>let bytes = b"crab";
let text = std::str::from_utf8(bytes).unwrap();
println!("{}", text);
</code></pre>"#,
        r#"<p>字符串的不可变性、UTF-8 的变长编码、以及 String/&amp;str 的分工，三件事一起构成了 Rust 文本处理的心智模型。记住它们，剩下的只是查方法名。</p>"#,
        r#"<p>最后一条实用建议：函数参数写 <code class="kw">&amp;str</code>，返回值需要拥有时写 <code class="kw">String</code>，拼接用 <code class="tp">format!</code>，切片前先确认边界。这四条能避免九成的字符串麻烦。</p>"#,
    ],
};

pub const ZH_TRAITS: Article = Article {
    chapter_id: "traits",
    lang: "zh",
    title: "trait 与泛型的工艺",
    paragraphs: &[
        r#"<p>trait 是 Rust 的「契约」：它声明一组方法，任何类型只要实现了这些方法，就承诺提供这些行为。泛型则是「对类型的参数化」：同一段代码服务许多类型，而在编译期为每个具体类型生成专门的版本，没有运行时开销。</p>"#,
        r#"<h3>声明与实现</h3>"#,
        r#"<p>trait 里写方法签名，可以带默认实现。<code class="kw">impl Trait for Type</code> 为具体类型签署契约。默认实现让实现者只写需要定制的部分，其余的自动继承。</p>"#,
        r#"<pre><code>trait Waver {
    fn wave(&amp;self) -&gt; String;

    fn greet(&amp;self) -&gt; String {
        format!("{}!", self.wave())
    }
}

struct Crab;
impl Waver for Crab {
    fn wave(&amp;self) -&gt; String { String::from("hello") }
}
</code></pre>"#,
        r#"<p>trait 方法默认不能有 <code class="kw">self</code> 以外的东西？不对——它们可以有任意参数，也可以返回任意类型。真正需要注意的是：trait 方法不能返回 <code class="kw">Self</code> 以外的泛型组合，除非加上 <code class="kw">where Self: Sized</code>。</p>"#,
        r#"<h3>泛型函数</h3>"#,
        r#"<p>泛型参数写在尖括号里，通常用 <code class="kw">T</code>。约束可以写在参数上，也可以用 <code class="kw">where</code> 子句集中在签名之后。编译器会为每个实际类型单态化（monomorphize）一份代码。</p>"#,
        r#"<pre><code>fn largest&lt;T: PartialOrd&gt;(items: &amp;[T]) -&gt; &amp;T {
    let mut max = &amp;items[0];
    for item in &amp;items[1..] {
        if item &gt; max { max = item; }
    }
    max
}
</code></pre>"#,
        r#"<p>单态化意味着泛型不是「装箱 + 虚调用」，而是为每个类型生成专用代码。代价是编译时间与二进制体积，收益是运行时零开销——这就是「零成本抽象」的含义。</p>"#,
        r#"<pre><code>fn pair&lt;T, U&gt;(a: T, b: U) -&gt; (T, U) {
    (a, b)
}

let p = pair(1, "crab");
</code></pre>"#,
        r#"<h3>where 子句</h3>"#,
        r#"<p>约束一多，签名就会变得难读。<code class="kw">where</code> 把约束挪到后面，让参数列表保持清爽。它和写在尖括号里完全等价，只是更好读。</p>"#,
        r#"<pre><code>fn describe&lt;T&gt;(item: T) -&gt; String
where
    T: std::fmt::Display + Clone,
{
    format!("{}", item.clone())
}
</code></pre>"#,
        r#"<h3>trait 对象与 dyn</h3>"#,
        r#"<p>泛型在编译期决定类型；<code class="kw">dyn Trait</code> 把决定推迟到运行时。后者用虚表（vtable）做动态派发，允许同一个容器里放不同具体类型——代价是一次间接调用和一层指针。</p>"#,
        r#"<pre><code>trait Spell { fn cast(&amp;self) -&gt; String; }

struct Fire;
impl Spell for Fire {
    fn cast(&amp;self) -&gt; String { String::from("fsssh") }
}

let spells: Vec&lt;Box&lt;dyn Spell&gt;&gt; = vec![Box::new(Fire)];
for s in &amp;spells { println!("{}", s.cast()); }
</code></pre>"#,
        r#"<p>选择规则很简单：类型在编译期已知、追求性能，用泛型；需要异构集合或插件式扩展，用 <code class="kw">dyn</code>。两者都能与所有权配合，只是 <code class="kw">dyn</code> 通常要放在 <code class="kw">Box</code>、<code class="kw">Rc</code> 或 <code class="kw">Arc</code> 后面。</p>"#,
        r#"<h3>常用标准 trait</h3>"#,
        r#"<p>标准库定义了一批「人人都该实现」的 trait：<code class="kw">Clone</code> 复制、<code class="kw">Copy</code> 隐式复制、<code class="kw">PartialEq</code> 相等、<code class="kw">Ord</code> 排序、<code class="kw">Display</code> 面向人的打印、<code class="kw">Debug</code> 面向开发者的打印、<code class="kw">Default</code> 默认值、<code class="kw">From</code>/<code class="kw">Into</code> 转换。</p>"#,
        r#"<pre><code>#[derive(Clone, PartialEq, Debug, Default)]
struct Bag { coins: u32 }
</code></pre>"#,
        r#"<p>派生宏能自动实现大部分，但要知道它们按字段逐个工作：<code class="kw">Clone</code> 会克隆每个字段，<code class="kw">PartialEq</code> 会逐个比较。字段里有昂贵的类型时，派生出来的实现也就昂贵。</p>"#,
        r#"<h3>From 与 Into</h3>"#,
        r#"<p>实现 <code class="kw">From&lt;A&gt; for B</code> 就自动获得 <code class="kw">Into&lt;B&gt; for A</code>。这是 Rust 转换的惯例：库作者实现 <code class="kw">From</code>，使用者调用 <code class="tp">.into()</code>。它让 API 既能接受精确类型，也能接受「能转成它的东西」。</p>"#,
        r#"<pre><code>struct Celsius(f64);

impl From&lt;f64&gt; for Celsius {
    fn from(v: f64) -&gt; Self { Celsius(v) }
}

let c: Celsius = 21.5.into();
</code></pre>"#,
        r#"<h3>trait 约束与孤儿规则</h3>"#,
        r#"<p>你只能为「自己 crate 里的类型」或「自己 crate 里的 trait」实现 trait，不能给外部类型实现外部 trait——这叫孤儿规则，它保证不同库之间不会互相覆盖实现。</p>"#,
        r#"<pre><code>// 允许：Trait 是本地的
impl MyTrait for Vec&lt;i32&gt; { /* ... */ }

// 不允许：Display 和 Vec 都来自外部
// impl std::fmt::Display for Vec&lt;i32&gt; { }
</code></pre>"#,
        r#"<p>需要绕开时，用新类型包装：<code class="tp">struct Wrapper(Vec&lt;i32&gt;)</code>，再为包装类型实现。这也顺便把「语义」写进了类型。</p>"#,
        r#"<h3>默认实现与 supertrait</h3>"#,
        r#"<p>trait 可以要求另一个 trait 作为前提：<code class="tp">trait Pretty: Display</code> 意味着实现 <code class="kw">Pretty</code> 的类型必须先实现 <code class="kw">Display</code>。这叫 supertrait，用来表达「更强的契约」。</p>"#,
        r#"<pre><code>trait Pretty: std::fmt::Display {
    fn pretty(&amp;self) -&gt; String {
        format!("✨ {}", self)
    }
}
</code></pre>"#,
        r#"<p>trait 与泛型是 Rust 表达抽象的两种方式：前者描述「能做什么」，后者描述「对什么类型都成立」。两者结合，就能写出既通用又零开销的库——这也是 Rust 生态里最常见的设计手法。</p>"#,
        r#"<p>最后提醒一句：不要为了「看起来架构」而引入 trait。一个只有一种实现的 trait 往往是噪音；等到真的出现第二种实现，再抽出来也不迟。</p>"#,
    ],
};

pub const ZH_FORMATTING: Article = Article {
    chapter_id: "formatting",
    lang: "zh",
    title: "Display 与 Debug 之镜",
    paragraphs: &[
        r#"<p>程序总要向人展示自己：日志、错误消息、终端输出。Rust 把这件事故意做成两套：<code class="kw">Display</code> 面向用户，<code class="kw">Debug</code> 面向开发者。前者要求你手写，后者可以派生。理解两者的分工，输出就不会又乱又难看。</p>"#,
        r#"<h3>Display 与 Debug</h3>"#,
        r#"<p><code class="kw">Display</code> 用 <code class="tp">{}</code> 打印，是给人看的：句子通顺、格式友好。<code class="kw">Debug</code> 用 <code class="tp">{:?}</code> 打印，是给开发者看的：字段、引号、结构一目了然。标准库的容器只实现 <code class="kw">Debug</code>，因为「好看的展示」需要领域知识。</p>"#,
        r#"<pre><code>#[derive(Debug)]
struct Crab { name: String, energy: u8 }

let c = Crab { name: "Ferris".into(), energy: 100 };
println!("{:?}", c);   // Crab { name: "Ferris", energy: 100 }
</code></pre>"#,
        r#"<p>派生 <code class="kw">Debug</code> 是零成本的开发便利，但不要把它当成用户界面。给终端用户看的消息应该实现 <code class="kw">Display</code>，因为 <code class="tp">{:?}</code> 会暴露内部字段名，既不美观也可能泄露信息。</p>"#,
        r#"<h3>手写 Display</h3>"#,
        r#"<p>实现 <code class="kw">Display</code> 只需要一个方法：把内容写进 <code class="kw">fmt::Formatter</code>，返回 <code class="kw">fmt::Result</code>。最省事的方式是调用 <code class="tp">write!</code>，它和 <code class="tp">format!</code> 语法相同，但写入给定的目标。</p>"#,
        r#"<pre><code>use std::fmt;

impl fmt::Display for Crab {
    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {
        write!(f, "🦀 {} ({} energy)", self.name, self.energy)
    }
}
</code></pre>"#,
        r#"<p>返回 <code class="kw">fmt::Result</code> 而不是直接 panic，是因为格式化可能失败（比如写入 IO 出错）。用 <code class="tp">?</code> 把错误传出去即可，绝大多数情况下它不会发生。</p>"#,
        r#"<h3>格式说明符</h3>"#,
        r#"<p>花括号里冒号之后是一套小小的格式语言：宽度、对齐、填充、精度、进制、符号。它和 Python 的 format 很像，学一次到处能用。</p>"#,
        r#"<pre><code>println!("{:&gt;8}|", "crab");   //     crab|
println!("{:*^8}|", "crab");   // **crab**|
println!("{:08}", 42);         // 00000042
println!("{:.2}", 3.14159);    // 3.14
println!("{:b}", 42);          // 101010
</code></pre>"#,
        r#"<p>注意对齐的默认值：数字默认右对齐，字符串默认左对齐。所以 <code class="tp">{:8}</code> 对字符串是左对齐，要右对齐必须写 <code class="tp">{:&gt;8}</code>。这是初学者最常踩的一个小坑。</p>"#,
        r#"<pre><code>println!("[{:8}]", 42);      // [      42]
println!("[{:8}]", "crab");  // [crab    ]
println!("[{:&gt;8}]", "crab");// [    crab]
</code></pre>"#,
        r#"<h3>命名参数与位置参数</h3>"#,
        r#"<p>格式串里可以按位置引用参数（<code class="tp">{0}</code>），也可以按名字引用（<code class="tp">{name}</code>）。名字来自同一作用域的变量，或调用时显式给出的键值对。</p>"#,
        r#"<pre><code>let name = "Ferris";
println!("{name} is {0} years old", 7);

println!("{who} waves", who = name);
</code></pre>"#,
        r#"<p>内联变量（<code class="tp">{name}</code>）是 Rust 2021 之后的写法，省掉了重复的 <code class="tp">name = name</code>。它让日志行短很多，也更不容易写错。</p>"#,
        r#"<h3>Pretty Debug</h3>"#,
        r#"<p><code class="tp">{:#?}</code> 会按缩进展开结构，适合打印嵌套数据。它和 <code class="tp">{:?}</code> 是同一个 trait 的两种模式，不需要额外实现。</p>"#,
        r#"<pre><code>#[derive(Debug)]
struct Garden { name: String, beds: Vec&lt;u8&gt; }

println!("{:#?}", Garden { name: "home".into(), beds: vec![1, 2] });
</code></pre>"#,
        r#"<h3>为错误实现 Display</h3>"#,
        r#"<p>自定义错误类型必须实现 <code class="kw">Display</code>（<code class="kw">Error</code> trait 要求它）。这条消息会出现在日志和用户界面上，所以它应该说明「发生了什么」，而不是「哪个字段为空」。</p>"#,
        r#"<pre><code>#[derive(Debug)]
struct GardenError { plot: u32 }

impl fmt::Display for GardenError {
    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {
        write!(f, "plot {} is already taken", self.plot)
    }
}

impl std::error::Error for GardenError {}
</code></pre>"#,
        r#"<p><code class="tp">#[derive(Debug)]</code> 加上手写的 <code class="kw">Display</code>，就是一个合格的自定义错误：开发者看 <code class="tp">{:?}</code>，用户看 <code class="tp">{}</code>，两者互不干扰。</p>"#,
        r#"<h3>日志与调试输出</h3>"#,
        r#"<p><code class="tp">println!</code> 写标准输出，<code class="tp">eprintln!</code> 写标准错误。日志应该走后者，或者用 <code class="kw">tracing</code>/<code class="kw">log</code> 这样的库——它们能带上时间、级别和目标模块。</p>"#,
        r#"<pre><code>eprintln!("warning: {} plots left", 3);
</code></pre>"#,
        r#"<p>不要在生产代码里留下 <code class="tp">dbg!</code>。它很方便，但输出到 stderr 且格式固定，属于开发期工具。提交前搜一遍，删掉。</p>"#,
        r#"<h3>格式化性能</h3>"#,
        r#"<p><code class="tp">format!</code> 会分配一个新的 <code class="kw">String</code>；如果只是写出去，直接用 <code class="tp">write!</code>/<code class="tp">writeln!</code> 到已有的缓冲区，能省掉一次分配。热路径上的日志尤其值得注意。</p>"#,
        r#"<pre><code>use std::fmt::Write;

let mut out = String::new();
write!(&amp;mut out, "{}: {}", "level", 7).unwrap();
</code></pre>"#,
        r#"<p>格式化是程序与人之间的接口。花十分钟把 <code class="kw">Display</code> 写清楚，比在日志里猜半天要划算得多。费里斯的原则是：错误消息要能让人知道下一步该做什么。</p>"#,
    ],
};

pub const ZH_ERRORS: Article = Article {
    chapter_id: "errors",
    lang: "zh",
    title: "Result 与错误的试炼",
    paragraphs: &[
        r#"<p>Rust 没有异常。会失败的操作返回 <code class="kw">Result&lt;T, E&gt;</code>：成功是 <code class="tp">Ok(value)</code>，失败是 <code class="tp">Err(error)</code>。这不是「更啰嗦的异常」，而是一种设计：失败是值，必须被看见、被处理。</p>"#,
        r#"<h3>Result 的形状</h3>"#,
        r#"<p><code class="kw">Result</code> 是一个枚举，两个变体都带数据。编译器不会让你忘记 <code class="kw">Err</code>——除非你显式地 <code class="tp">unwrap</code> 或忽略，而这两件事在代码审查里一眼可见。</p>"#,
        r#"<pre><code>fn parse_age(text: &amp;str) -&gt; Result&lt;u8, std::num::ParseIntError&gt; {
    text.trim().parse()
}

match parse_age("42") {
    Ok(age) =&gt; println!("age {}", age),
    Err(e) =&gt; println!("bad input: {}", e),
}
</code></pre>"#,
        r#"<h3>? 运算符</h3>"#,
        r#"<p><code class="tp">?</code> 在 <code class="kw">Ok</code> 时取出值，在 <code class="kw">Err</code> 时立刻返回错误。它让「快乐路径」保持线性，不必层层 <code class="kw">match</code>。前提是函数的返回类型能容纳这个错误。</p>"#,
        r#"<pre><code>fn load(path: &amp;str) -&gt; Result&lt;String, std::io::Error&gt; {
    let text = std::fs::read_to_string(path)?;
    Ok(text)
}
</code></pre>"#,
        r#"<p>错误类型不匹配时，<code class="tp">?</code> 会自动调用 <code class="kw">From</code> 做转换。所以自定义错误实现 <code class="tp">From&lt;io::Error&gt;</code> 之后，就能在同一个函数里用 <code class="tp">?</code> 处理 IO 错误。</p>"#,
        r#"<pre><code>#[derive(Debug)]
enum LoadError {
    Io(std::io::Error),
    Empty,
}

impl From&lt;std::io::Error&gt; for LoadError {
    fn from(e: std::io::Error) -&gt; Self { LoadError::Io(e) }
}
</code></pre>"#,
        r#"<h3>unwrap 与 expect</h3>"#,
        r#"<p><code class="tp">unwrap()</code> 在 <code class="kw">Err</code> 时 panic，<code class="tp">expect("...")</code> 在 panic 时带上你的说明。它们适合「我确信这里不会失败」的场合——比如测试、原型，或已经验证过的常量解析。</p>"#,
        r#"<pre><code>let port: u16 = "8080".parse().expect("hard-coded port must parse");
</code></pre>"#,
        r#"<p>在库代码里，<code class="tp">unwrap</code> 是一种「把问题丢给调用者」的方式，而且丢得很粗暴。除非真的不可能失败，否则返回 <code class="kw">Result</code> 更礼貌。</p>"#,
        r#"<h3>组合子</h3>"#,
        r#"<p><code class="kw">Result</code> 自带一批组合子：<code class="tp">map</code> 变换成功值，<code class="tp">map_err</code> 变换错误，<code class="tp">and_then</code> 串联可能失败的操作，<code class="tp">unwrap_or</code> 提供默认值。</p>"#,
        r#"<pre><code>let n: i32 = "42".parse().unwrap_or(0);
let doubled = "21".parse::&lt;i32&gt;().map(|n| n * 2);
</code></pre>"#,
        r#"<p><code class="tp">and_then</code> 是「链式失败」的关键：前一步成功才执行下一步，任何一步失败就短路。它和 <code class="tp">?</code> 表达的是同一件事，只是风格不同。</p>"#,
        r#"<pre><code>fn read_number(path: &amp;str) -&gt; Result&lt;i32, String&gt; {
    std::fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|text| text.trim().parse().map_err(|e: std::num::ParseIntError| e.to_string()))
}
</code></pre>"#,
        r#"<h3>Option 与 Result</h3>"#,
        r#"<p><code class="kw">Option</code> 表示「可能没有」，<code class="kw">Result</code> 表示「可能失败，并且有原因」。两者可以互转：<code class="tp">ok_or</code> 把 <code class="kw">None</code> 变成 <code class="kw">Err</code>，<code class="tp">ok()</code> 把 <code class="kw">Err</code> 丢掉。</p>"#,
        r#"<pre><code>fn find(id: u32) -&gt; Option&lt;String&gt; { None }

let name = find(1).ok_or("not found")?;
</code></pre>"#,
        r#"<p>选择哪一个取决于语义：缺失是正常状态，用 <code class="kw">Option</code>；缺失是错误，用 <code class="kw">Result</code>。把两者混用，调用者就得猜。</p>"#,
        r#"<h3>panic 与 catch_unwind</h3>"#,
        r#"<p><code class="tp">panic!</code> 用于「程序员的错误」：数组越界、断言失败、不可能的状态。它会展开栈（默认）并终止当前线程。库不应该用 panic 表达可预期的失败。</p>"#,
        r#"<pre><code>fn checked_div(a: i32, b: i32) -&gt; i32 {
    assert!(b != 0, "division by zero is a bug here");
    a / b
}
</code></pre>"#,
        r#"<p><code class="tp">catch_unwind</code> 能捕获 panic，但它只适合「隔离故障」，不适合当异常处理用。panic 之后程序状态可能不一致，继续跑要非常小心。</p>"#,
        r#"<h3>自定义错误</h3>"#,
        r#"<p>一个合格的自定义错误：实现 <code class="kw">Debug</code>、<code class="kw">Display</code> 和 <code class="kw">Error</code>。需要携带上下文时，加字段；需要包装底层错误时，实现 <code class="tp">From</code> 并保留 <code class="tp">source()</code>。</p>"#,
        r#"<pre><code>#[derive(Debug)]
struct PlotTaken { plot: u32 }

impl std::fmt::Display for PlotTaken {
    fn fmt(&amp;self, f: &amp;mut std::fmt::Formatter&lt;'_&gt;) -&gt; std::fmt::Result {
        write!(f, "plot {} is taken", self.plot)
    }
}

impl std::error::Error for PlotTaken {}
</code></pre>"#,
        r#"<p>错误消息写给「半夜被叫起来的人」：说清发生了什么、涉及哪个值、下一步该做什么。堆栈会告诉他位置，消息要告诉他原因。</p>"#,
        r#"<p>这一章的心态转变最重要：把错误当成普通的返回值，而不是「异常情况」。一旦接受这一点，函数签名会变得诚实，调用点会变得清楚，而 <code class="tp">?</code> 会让代码依然很短。</p>"#,
    ],
};

pub const ZH_POINTERS: Article = Article {
    chapter_id: "pointers",
    lang: "zh",
    title: "心智宫殿：智能指针",
    paragraphs: &[
        r#"<p>有些数据不能只属于一个地方：树节点要被父与子同时引用，缓存要被多处共享，链表要在运行时增长。Rust 用一组「智能指针」来处理这些情况——它们拥有数据，并在 <code class="kw">Drop</code> 时负责释放。</p>"#,
        r#"<h3>Box：最朴素的堆分配</h3>"#,
        r#"<p><code class="kw">Box&lt;T&gt;</code> 把值放到堆上，栈上只留一个指针。它只有一个所有者，用途却很多：递归类型、巨大的结构体、把 <code class="kw">dyn Trait</code> 装起来。</p>"#,
        r#"<pre><code>enum List {
    Cons(i32, Box&lt;List&gt;),
    Nil,
}

let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
</code></pre>"#,
        r#"<p>递归类型必须有间接层，否则编译器无法计算大小。<code class="kw">Box</code> 提供了这一层：<code class="kw">List</code> 的大小等于一个 <code class="kw">i32</code> 加一个指针，与递归深度无关。</p>"#,
        r#"<h3>Deref 与 Drop</h3>"#,
        r#"<p>智能指针之所以「智能」，是因为它们实现了两个 trait：<code class="kw">Deref</code> 让它们能像引用一样使用，<code class="kw">Drop</code> 让它们在离开作用域时清理资源。<code class="tp">*boxed</code> 取出值，<code class="tp">&amp;*boxed</code> 借用值。</p>"#,
        r#"<pre><code>let boxed = Box::new(42);
println!("{}", *boxed);
println!("{}", boxed.to_string());
</code></pre>"#,
        r#"<p><code class="kw">Drop</code> 按声明顺序的逆序执行，而且一定会执行——即使发生 panic。这让「资源获取即初始化」（RAII）在 Rust 里成为默认，而不是需要 <code class="kw">finally</code> 的例外。</p>"#,
        r#"<h3>Rc：单线程共享所有权</h3>"#,
        r#"<p><code class="kw">Rc&lt;T&gt;</code> 用引用计数让多个所有者共享同一份数据。每次 <code class="tp">clone</code> 只增加计数，不复制数据；最后一个 <code class="kw">Rc</code> 被丢弃时，数据才释放。</p>"#,
        r#"<pre><code>use std::rc::Rc;

let a = Rc::new(String::from("shared"));
let b = Rc::clone(&amp;a);
println!("{} {}", a, b);
println!("{}", Rc::strong_count(&amp;a));   // 2
</code></pre>"#,
        r#"<p><code class="kw">Rc</code> 不是线程安全的：计数不是原子操作。跨线程共享要用 <code class="kw">Arc</code>。编译器会在你试图把 <code class="kw">Rc</code> 送进线程时拦住你——这正是「零成本」的另一面：不为不需要的同步付费。</p>"#,
        r#"<h3>RefCell：运行时借用检查</h3>"#,
        r#"<p>有时你确实需要在「不可变引用」内部修改数据，比如在 <code class="kw">Rc</code> 共享的节点里更新状态。<code class="kw">RefCell&lt;T&gt;</code> 把借用检查从编译期挪到运行时：<code class="tp">borrow()</code> 和 <code class="tp">borrow_mut()</code> 会在违规时 panic。</p>"#,
        r#"<pre><code>use std::cell::RefCell;

let cell = RefCell::new(1);
*cell.borrow_mut() += 1;
println!("{}", cell.borrow());   // 2
</code></pre>"#,
        r#"<p><code class="kw">Rc&lt;RefCell&lt;T&gt;&gt;</code> 是单线程共享可变状态的经典组合：多个所有者，且都能修改。代价是运行时检查，以及一旦违规就 panic——所以在用之前要想清楚借用规则。</p>"#,
        r#"<pre><code>use std::{cell::RefCell, rc::Rc};

let shared = Rc::new(RefCell::new(vec![1]));
let clone = Rc::clone(&amp;shared);
clone.borrow_mut().push(2);
println!("{:?}", shared.borrow());   // [1, 2]
</code></pre>"#,
        r#"<h3>Weak：打破循环引用</h3>"#,
        r#"<p>两个 <code class="kw">Rc</code> 互相指向，计数永远不会归零，内存就泄漏了。<code class="kw">Weak&lt;T&gt;</code> 是「不增加计数」的弱引用，用 <code class="tp">upgrade()</code> 尝试升级成 <code class="kw">Rc</code>。</p>"#,
        r#"<pre><code>use std::rc::{Rc, Weak};

struct Node {
    next: Option&lt;Rc&lt;Node&gt;&gt;,
    prev: Option&lt;Weak&lt;Node&gt;&gt;,
}
</code></pre>"#,
        r#"<p>双向链表是典型例子：<code class="tp">next</code> 用 <code class="kw">Rc</code>，<code class="tp">prev</code> 用 <code class="kw">Weak</code>。这样父节点拥有子节点，子节点只是「记得」父节点，不会形成计数环。</p>"#,
        r#"<h3>Arc 与 Mutex</h3>"#,
        r#"<p>跨线程共享用 <code class="kw">Arc&lt;T&gt;</code>：原子引用计数，<code class="tp">clone</code> 的代价略高但线程安全。要修改共享数据，再套一层 <code class="kw">Mutex</code> 或 <code class="kw">RwLock</code>。</p>"#,
        r#"<pre><code>use std::sync::{Arc, Mutex};

let shared = Arc::new(Mutex::new(0));
let clone = Arc::clone(&amp;shared);
*clone.lock().unwrap() += 1;
println!("{}", *shared.lock().unwrap());
</code></pre>"#,
        r#"<p><code class="tp">lock()</code> 返回一个守卫（guard），它在离开作用域时自动解锁。忘记解锁是不可能的——这正是 RAII 的好处。锁中毒（poisoning）会在持锁线程 panic 后出现，<code class="tp">unwrap</code> 会把它暴露出来。</p>"#,
        r#"<h3>选择哪一种</h3>"#,
        r#"<p>决策树很简单：单一所有者用 <code class="kw">Box</code>；单线程多所有者用 <code class="kw">Rc</code>；需要内部可变再加 <code class="kw">RefCell</code>；跨线程用 <code class="kw">Arc</code>，需要修改再加 <code class="kw">Mutex</code>。能用借用解决时，就不要用智能指针——引用永远比计数便宜。</p>"#,
        r#"<pre><code>// 优先：借用
fn total(items: &amp;[i32]) -&gt; i32 { items.iter().sum() }

// 不得已：共享所有权
// Rc&lt;RefCell&lt;Vec&lt;i32&gt;&gt;&gt; 或 Arc&lt;Mutex&lt;Vec&lt;i32&gt;&gt;&gt;
</code></pre>"#,
        r#"<p>智能指针不是「高级特性」，而是所有权模型在特殊场景下的补丁。理解了它们各自解决什么问题，你就不会在不需要的时候引入它们——这本身就是 Rust 功力的一部分。</p>"#,
        r#"<p>最后提醒：<code class="kw">Rc</code> 和 <code class="kw">RefCell</code> 让编译器少管一些事，但把责任交给了运行时。每引入一个，都要问一句「我真的需要吗」。</p>"#,
    ],
};

pub const ZH_THREADS: Article = Article {
    chapter_id: "threads",
    lang: "zh",
    title: "线程合唱团",
    paragraphs: &[
        r#"<p>并发让程序同时做多件事，也让 bug 变得难以复现。Rust 的承诺是：数据竞态在编译期就被排除。这不是靠运行时锁，而是靠所有权与 <code class="kw">Send</code>/<code class="kw">Sync</code> 两个标记 trait。</p>"#,
        r#"<h3>spawn 与 join</h3>"#,
        r#"<p><code class="tp">thread::spawn</code> 接受一个闭包，在新线程里运行它，返回 <code class="kw">JoinHandle</code>。<code class="tp">join()</code> 等待线程结束并取回返回值——包括它是否 panic。</p>"#,
        r#"<pre><code>use std::thread;

let handle = thread::spawn(|| {
    21 * 2
});

let answer = handle.join().unwrap();
println!("{}", answer);   // 42
</code></pre>"#,
        r#"<p>主线程结束时进程就退出，不会等待其他线程。所以要么 <code class="tp">join</code>，要么用通道或 <code class="kw">Arc</code> 来协调——否则工作线程可能被半路掐断。</p>"#,
        r#"<h3>move 闭包</h3>"#,
        r#"<p>闭包默认借用环境，但线程可能比当前栈帧活得更久，所以借用不安全。<code class="kw">move</code> 强制闭包取得捕获值的所有权，把数据搬进线程。</p>"#,
        r#"<pre><code>let name = String::from("Ferris");
let handle = thread::spawn(move || {
    println!("hello {}", name);
});
handle.join().unwrap();
// name 已被移动，这里不能再用
</code></pre>"#,
        r#"<p>这也是为什么 <code class="kw">move</code> 在并发代码里到处都是：它不是「性能优化」，而是「让借用检查器满意」的必要声明。</p>"#,
        r#"<h3>通道：mpsc</h3>"#,
        r#"<p><code class="kw">std::sync::mpsc</code> 提供多生产者、单消费者通道。<code class="tp">send</code> 把值送进去，<code class="tp">recv</code> 取出来。<code class="kw">Sender</code> 可以克隆，<code class="kw">Receiver</code> 不行。</p>"#,
        r#"<pre><code>use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

for i in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || {
        tx.send(i).unwrap();
    });
}
drop(tx);

for value in rx {
    println!("{}", value);
}
</code></pre>"#,
        r#"<p>原版 <code class="kw">tx</code> 必须被丢弃，否则 <code class="kw">rx</code> 的迭代永远不会结束——因为还有发送者活着。这个小细节是 mpsc 最常见的坑。</p>"#,
        r#"<h3>Arc 与 Mutex 共享状态</h3>"#,
        r#"<p>要在多个线程间共享可变状态，用 <code class="kw">Arc&lt;Mutex&lt;T&gt;&gt;</code>。<code class="kw">Arc</code> 负责「多所有者」，<code class="kw">Mutex</code> 负责「一次一个」。锁的守卫在离开作用域时自动释放。</p>"#,
        r#"<pre><code>use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..4 {
    let c = Arc::clone(&amp;counter);
    handles.push(thread::spawn(move || {
        *c.lock().unwrap() += 1;
    }));
}
for h in handles { h.join().unwrap(); }
println!("{}", *counter.lock().unwrap());   // 4
</code></pre>"#,
        r#"<p>锁的粒度要小：只在真正访问共享数据时持有，不要跨 <code class="tp">await</code> 或耗时操作持有。否则并发退化成串行，甚至死锁。</p>"#,
        r#"<h3>Send 与 Sync</h3>"#,
        r#"<p><code class="kw">Send</code> 表示类型可以安全地转移给另一个线程；<code class="kw">Sync</code> 表示类型的引用可以安全地共享。<code class="kw">Rc</code> 两者都不是，<code class="kw">Arc</code> 两者都是。编译器用这两个标记检查跨线程传递。</p>"#,
        r#"<pre><code>use std::rc::Rc;
use std::thread;

let rc = Rc::new(1);
// thread::spawn(move || println!("{}", rc));  // 错误：Rc 不是 Send
</code></pre>"#,
        r#"<p>大多数类型自动实现这两个 trait，只有包含裸指针或非线程安全内部状态的类型例外。你几乎不需要手写它们——编译器会替你判断。</p>"#,
        r#"<h3>Scoped threads</h3>"#,
        r#"<p>Rust 1.63 引入了 <code class="tp">thread::scope</code>，允许线程借用栈上的数据：作用域结束时会自动 join 所有线程。它省掉了 <code class="kw">Arc</code> 和 <code class="kw">move</code> 的样板代码。</p>"#,
        r#"<pre><code>let data = vec![1, 2, 3];
std::thread::scope(|s| {
    s.spawn(|| println!("{:?}", data));
    s.spawn(|| println!("{}", data.len()));
});
// 作用域结束，线程已全部结束
</code></pre>"#,
        r#"<p>能借用就不要共享所有权：<code class="tp">scope</code> 往往比 <code class="kw">Arc</code> 更清晰，也更便宜。</p>"#,
        r#"<h3>死锁与竞态</h3>"#,
        r#"<p>Rust 消灭的是数据竞态，不是死锁。两个线程以相反顺序获取两把锁，就会互相等待。避免方法很朴素：固定加锁顺序，或者只持有一把锁。</p>"#,
        r#"<pre><code>// 危险：A 先锁 a 再锁 b，B 先锁 b 再锁 a
// 安全：所有线程都按 a → b 的顺序
</code></pre>"#,
        r#"<p>另一个常见问题是「锁中毒」：持锁线程 panic 后，<code class="tp">lock()</code> 返回 <code class="kw">Err</code>。可以选择恢复（取出内部值）或直接 panic——但要知道自己在做什么。</p>"#,
        r#"<h3>什么时候该并发</h3>"#,
        r#"<p>并发不是免费的：线程有创建成本，锁有竞争成本，调试成本更高。CPU 密集任务用线程池（如 <code class="kw">rayon</code>），IO 密集任务用异步运行时（如 <code class="kw">tokio</code>），只有在确实需要时才手写线程。</p>"#,
        r#"<p>这一章的核心不是 API，而是心态：先想清楚「谁拥有数据、谁需要修改、谁需要等待」，再选择工具。Rust 的类型系统会帮你验证这个设计，但设计本身得你来想。</p>"#,
    ],
};

pub const ZH_FILES: Article = Article {
    chapter_id: "files",
    lang: "zh",
    title: "文件档案馆",
    paragraphs: &[
        r#"<p>程序最终要和磁盘打交道：读配置、写日志、保存状态。Rust 的 <code class="kw">std::fs</code> 与 <code class="kw">std::io</code> 把这件事做得既明确又安全——每个可能失败的操作都返回 <code class="kw">Result</code>。</p>"#,
        r#"<h3>读整个文件</h3>"#,
        r#"<p><code class="tp">fs::read_to_string</code> 把整个文件读成一个 <code class="kw">String</code>，要求内容是合法 UTF-8。二进制文件用 <code class="tp">fs::read</code> 得到 <code class="kw">Vec&lt;u8&gt;</code>。</p>"#,
        r#"<pre><code>use std::fs;

let text = fs::read_to_string("notes.txt")?;
let bytes = fs::read("logo.png")?;
</code></pre>"#,
        r#"<p>两个函数都会在文件不存在或权限不足时返回 <code class="kw">io::Error</code>。用 <code class="tp">?</code> 往上抛，或者 <code class="tp">match</code> 出具体的 <code class="kw">ErrorKind</code> 来处理「文件不存在」这种可预期的情况。</p>"#,
        r#"<pre><code>use std::io::ErrorKind;

match fs::read_to_string("notes.txt") {
    Ok(text) =&gt; println!("{}", text),
    Err(e) if e.kind() == ErrorKind::NotFound =&gt; println!("no file"),
    Err(e) =&gt; return Err(e.into()),
}
</code></pre>"#,
        r#"<h3>写文件</h3>"#,
        r#"<p><code class="tp">fs::write</code> 一次写入全部内容，会覆盖已有文件。<code class="tp">fs::OpenOptions</code> 提供更细的控制：追加、只读、创建等。</p>"#,
        r#"<pre><code>fs::write("notes.txt", "Ferris was here\n")?;

use std::fs::OpenOptions;
use std::io::Write;

let mut file = OpenOptions::new()
    .create(true)
    .append(true)
    .open("log.txt")?;
writeln!(file, "tick")?;
</code></pre>"#,
        r#"<p>追加模式不会截断文件，适合日志。注意 <code class="tp">writeln!</code> 需要 <code class="kw">use std::io::Write</code>——这个 trait 提供方法，忘了导入会得到「方法不存在」的错误。</p>"#,
        r#"<h3>File 与 BufReader</h3>"#,
        r#"<p>需要逐行读取时，<code class="tp">File::open</code> 配合 <code class="kw">BufReader</code> 是标准做法。缓冲区把多次小读取合并成少量系统调用，性能差别很大。</p>"#,
        r#"<pre><code>use std::fs::File;
use std::io::{BufRead, BufReader};

let file = File::open("notes.txt")?;
let reader = BufReader::new(file);

for line in reader.lines() {
    println!("{}", line?);
}
</code></pre>"#,
        r#"<p><code class="tp">lines()</code> 会去掉换行符，并把每一行包在 <code class="kw">Result</code> 里——因为读取本身可能失败。用 <code class="kw">for</code> 加 <code class="tp">?</code> 是最常见的写法。</p>"#,
        r#"<h3>路径：Path 与 PathBuf</h3>"#,
        r#"<p>不要用字符串拼接路径。<code class="kw">Path</code> 是借用的路径切片，<code class="kw">PathBuf</code> 是拥有所有权的路径缓冲区。<code class="tp">join</code> 会正确处理分隔符。</p>"#,
        r#"<pre><code>use std::path::{Path, PathBuf};

let base = Path::new("data");
let file: PathBuf = base.join("bag.json");
println!("{}", file.display());

println!("{:?}", file.extension());
println!("{:?}", file.parent());
</code></pre>"#,
        r#"<p><code class="tp">display()</code> 把路径转成可打印的形式。路径在 Unix 上不保证是 UTF-8，所以 <code class="kw">Path</code> 不实现 <code class="kw">Display</code>——<code class="tp">display()</code> 是一个有损但方便的适配器。</p>"#,
        r#"<h3>元数据与目录</h3>"#,
        r#"<p><code class="tp">fs::metadata</code> 返回文件大小、类型、修改时间等信息，不打开内容。<code class="tp">fs::create_dir_all</code> 递归创建目录，已存在时不会报错。</p>"#,
        r#"<pre><code>let meta = fs::metadata("notes.txt")?;
println!("{} bytes", meta.len());
println!("is file: {}", meta.is_file());

fs::create_dir_all("data/cache")?;
</code></pre>"#,
        r#"<p>遍历目录用 <code class="tp">fs::read_dir</code>，它返回一个迭代器，每一项都是 <code class="kw">Result&lt;DirEntry&gt;</code>——因为读取目录项本身也可能失败。</p>"#,
        r#"<pre><code>for entry in fs::read_dir("data")? {
    let entry = entry?;
    println!("{}", entry.path().display());
}
</code></pre>"#,
        r#"<h3>删除与错误处理</h3>"#,
        r#"<p><code class="tp">fs::remove_file</code> 删除文件，<code class="tp">fs::remove_dir_all</code> 递归删除目录。后者非常危险：路径写错就是灾难。生产代码里应该先校验路径，或者干脆不要用它。</p>"#,
        r#"<pre><code>fs::remove_file("notes.txt")?;
// fs::remove_dir_all("data")?;   // 慎用
</code></pre>"#,
        r#"<p>文件操作的错误处理值得认真对待：区分「不存在」「无权限」「磁盘满」，给用户不同的提示。把 <code class="kw">io::Error</code> 一股脑打印成「出错了」，等于什么也没说。</p>"#,
        r#"<h3>临时文件与原子写入</h3>"#,
        r#"<p>写重要数据时，先写临时文件再重命名，可以避免「写到一半崩溃」留下半个文件。重命名在同一文件系统内是原子的。</p>"#,
        r#"<pre><code>let tmp = "notes.txt.tmp";
fs::write(tmp, data)?;
fs::rename(tmp, "notes.txt")?;
</code></pre>"#,
        r#"<p>这是很多数据库和编辑器的做法：读者要么看到旧文件，要么看到完整的新文件，不会看到中间状态。</p>"#,
        r#"<h3>标准输入输出</h3>"#,
        r#"<p><code class="kw">std::io::stdin</code> 用来读用户输入，通常配合 <code class="tp">read_line</code>。<code class="kw">stdout</code> 与 <code class="kw">stderr</code> 则分别用于正常输出与错误输出。</p>"#,
        r#"<pre><code>use std::io;

let mut line = String::new();
io::stdin().read_line(&amp;mut line)?;
println!("you typed: {}", line.trim());
</code></pre>"#,
        r#"<p>这一章的 API 很多，但模式只有一个：每个操作都返回 <code class="kw">Result</code>，用 <code class="tp">?</code> 串起来，用 <code class="kw">match</code> 处理真正需要区分的错误。把这条模式用熟，文件操作就不再可怕。</p>"#,
        r#"<p>费里斯最后提醒一句：文件是外部世界，外部世界会变。写代码时假设「文件随时可能消失」，你的程序就会稳得多。</p>"#,
    ],
};

/// All Chinese editions currently available. Chapters without an entry fall
/// back to the English article.
pub static ZH_ARTICLES: &[Article] = &[
    ZH_BASICS, ZH_FLOW, ZH_STRUCTS, ZH_COLLECTIONS, ZH_STRINGS,
    ZH_TRAITS, ZH_FORMATTING, ZH_ERRORS, ZH_POINTERS, ZH_THREADS, ZH_FILES,
];
