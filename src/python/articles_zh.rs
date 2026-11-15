//! Chinese (Simplified) editions of the Python Codex articles.
//!
//! Kept in a separate table so the EN/RU/KO groups in `articles/mod.rs`
//! stay untouched. `find_article(.., "zh")` consults this module first and
//! falls back to English only when a chapter has no Chinese edition here.

use crate::python::articles::Article;

pub const ZH_FIRST_STEPS: Article = Article {
    chapter_id: "first-steps",
    lang: "zh",
    title: "林间的第一步：print、名字与数字",
    paragraphs: &[
        r#"<p>每种语言都有一扇正门，而 Python 的门槛低得反常。没有构建步骤，没有头文件，也没有会忘记写的分号。你写一行，运行文件，就看到了结果。这种即时性不是玩具特性——它正是 Python 成为数据科学、脚本、教学以及越来越多后端服务默认语言的原因。本章讲的是在别的事情发生之前你必须先掌握的四个工具：<b>输出</b>、<b>名字</b>、<b>数字</b>和<b>文本</b>。</p>"#,
        r#"<h3>Python 文件到底是怎么运行的</h3>"#,
        r#"<p>一个 <code class="tp">.py</code> 文件就是一个<i>模块</i>。运行它时，解释器会从上到下按顺序执行它的顶层语句。没有强制的 <code class="kw">main</code> 函数，也没有模板代码：第一行可执行的代码就是入口。函数和类只有在 <code class="kw">def</code> 或 <code class="kw">class</code> 语句被执行时才被<i>定义</i>；在你调用它们之前，里面的任何内容都不会运行。</p>"#,
        r#"<pre><code># greet.py
print("Hello, Ferris!")
print("The grove is open.")
</code></pre>"#,
        r#"<p>用 <code class="tp">python greet.py</code> 运行，两行文字都会出现在终端里。解释器把文件编译成内存中的字节码（被 import 时还会缓存到 <code class="tp">__pycache__</code>），然后一台虚拟机逐条执行这些字节码。你永远看不到这一层，但知道它存在能解释两件事：为什么在紧凑的数值循环里 Python 比 C 慢，以及为什么报错会给出<b>行号</b>和一份<b>回溯（traceback）</b>，而不是链接器的消息。</p>"#,
        r#"<h3>print() 是函数，不是语句</h3>"#,
        r#"<p>在 Python 3 里，<code class="kw">print</code> 是一个普通的内置函数。这一点很重要，因为函数接受参数，而其中两个参数悄悄很有用：<code class="tp">sep</code> 改变值之间的分隔符，<code class="tp">end</code> 改变最后一个值之后输出的内容。默认情况下 <code class="tp">sep</code> 是一个空格，<code class="tp">end</code> 是一个换行符。</p>"#,
        r#"<pre><code>print("Ferris", "Garden", sep=" &amp; ")     # Ferris &amp; Garden
print("loading", end="...")
print("done")                            # loading...done
</code></pre>"#,
        r#"<p>每个函数都会返回点什么，而 <code class="kw">print</code> 返回的是 <code class="kw">None</code>。所以 <code class="tp">result = print("hi")</code> 存不下任何有用的东西——这个错误日后会以日志里出现一行 <code class="tp">None</code> 的形式暴露出来。<code class="kw">print</code> 存在的意义是它的<b>副作用</b>（写入标准输出），而不是它的返回值。</p>"#,
        r#"<h3>名字是标签，不是盒子</h3>"#,
        r#"<p><code class="tp">energy = 100</code> 这条语句并没有把 100 复制进一个叫 <i>energy</i> 的容器里。它创建（或复用一个）整数对象，然后把名字贴到那个对象上。重新绑定只是让名字指向另一个对象。这个区别在数字上看不出来，但一旦可变对象登场，它就会成为本语言最著名的初学者 bug 的来源。</p>"#,
        r#"<pre><code>a = [1, 2, 3]
b = a            # 同一个列表，两个标签
b.append(4)
print(a)         # [1, 2, 3, 4]  —— a 也变了

c = a.copy()     # 内容相同的新列表
c.append(5)
print(a)         # [1, 2, 3, 4]  —— 没被动过
</code></pre>"#,
        r#"<p>赋值从不复制，它只做绑定。如果你想要一个独立的对象，必须明确地索要一个：<code class="tp">.copy()</code>、<code class="tp">list(x)</code>、<code class="tp">dict(x)</code>，嵌套结构则用 <code class="tp">copy.deepcopy(x)</code>。这一点想通了，整整一族「为什么我另一个变量也变了」的 bug 就会消失。</p>"#,
        r#"<h3>数字：int、float 与它们之间的运算符</h3>"#,
        r#"<p>第一天就值得知道的数值类型有三个。<code class="kw">int</code> 是任意精度整数——内存允许多大它就多大，不会溢出。<code class="kw">float</code> 是 64 位 IEEE-754 双精度浮点数。<code class="kw">complex</code> 存在，但在科学计算之外很少露面。除法总是产生浮点数，即使除得尽；<code class="tp">//</code> 是向下取整除法，<code class="tp">%</code> 是与它配对的余数。</p>"#,
        r#"<pre><code>print(7 / 2)      # 3.5   —— 真除法
print(7 // 2)     # 3     —— 向下取整
print(7 % 2)      # 1     —— 余数
print(2 ** 10)    # 1024  —— 幂运算
print(10 ** 30)   # 一个 31 位的整数，没有溢出
</code></pre>"#,
        r#"<p>浮点数是二进制小数，因此大多数十进制值无法被精确表示。<code class="tp">0.1 + 0.2</code> 会打印出 <code class="tp">0.30000000000000004</code>，这是正确行为，不是 bug。比较浮点数要用容差（<code class="tp">math.isclose</code>）；而当精确的十进制运算很重要时——比如钱——请使用 <code class="kw">decimal.Decimal</code> 或以「分」为单位的整数。</p>"#,
        r#"<h3>文本不是数字</h3>"#,
        r#"<p>任何从外部世界进来的东西——命令行参数、用户输入的一行、JSON 文件里的一个字段——进来时都是 <code class="kw">str</code>。把字符串和整数相加会抛 <code class="tp">TypeError</code>；Python 拒绝猜测。你要用 <code class="kw">int()</code>、<code class="kw">float()</code> 或 <code class="kw">str()</code> 显式转换，而每种转换都可能失败，这就是错误处理第一次变得重要的地方。</p>"#,
        r#"<pre><code>age_text = "7"
print(age_text + "1")        # "71"  —— 这是拼接！
print(int(age_text) + 1)     # 8     —— 这才是算术

print(type(3.14))            # &lt;class 'float'&gt;
print(int("abc"))            # ValueError
</code></pre>"#,
        r#"<p>要拼消息，f-string 是现代默认选择：在字面量前加 <code class="kw">f</code>，把表达式放进花括号里。它们在运行时求值，可以调用函数，并且接受冒号后的格式说明（<code class="tp">{price:.2f}</code>）。除了临时调试，请优先用它们而不是 <code class="tp">+</code> 拼接——它们让句子的形状保持可见。</p>"#,
        r#"<h3>真值、None 与空的形式</h3>"#,
        r#"<p>Python 只有两个布尔值，而且都是首字母大写：<code class="kw">True</code> 和 <code class="kw">False</code>。但几乎每个对象都能被判定真假：空字符串、空列表、空字典、<code class="kw">0</code>、<code class="kw">0.0</code> 和 <code class="kw">None</code> 都是假，其余都是真。这就是为什么 <code class="kw">if items:</code> 是地道写法，而 <code class="kw">if len(items) &gt; 0:</code> 是噪音。</p>"#,
        r#"<pre><code>print(bool(""))       # False
print(bool("0"))      # True  —— 非空文本！
print(bool([]))       # False
print(bool([0]))      # True  —— 非空列表

value = None
print(value is None)  # True
</code></pre>"#,
        r#"<p><code class="kw">None</code> 是「没有值」的唯一实例，类型是 <code class="tp">NoneType</code>。判断它请用 <code class="kw">is</code> 而不是 <code class="kw">==</code>：<code class="kw">is</code> 比较身份，而 <code class="kw">None</code> 在整个进程里只有一个。至于 <code class="kw">0</code>、<code class="kw">""</code> 和 <code class="kw">None</code> 之间的区别，请务必在比较时想清楚——<code class="kw">if x is None</code> 和 <code class="kw">if not x</code> 问的是两个不同的问题。</p>"#,
        r#"<h3>注释，以及第一个好习惯</h3>"#,
        r#"<p>用 <code class="kw">#</code> 开头的注释解释<i>为什么</i>，而不是<i>做什么</i>。代码已经说明了它做什么；注释的价值在于记录那些看不见的约束：为什么这个上限是 4096、为什么这里必须重试、为什么这个字段可以为空。把「把 x 加一」写在注释里，只会让下一个读代码的人多花两秒。</p>"#,
        r#"<p>本章的工具都不复杂，真正的收获是四个习惯：用 f-string 而不是拼接；用 <code class="kw">is None</code> 而不是 <code class="kw">== None</code>；把赋值理解为贴标签而不是装盒子；以及在把外部文本当数字用之前，先想清楚转换失败时会发生什么。下一章我们让程序开始做选择。</p>"#,
    ],
};

pub const ZH_FLOW: Article = Article {
    chapter_id: "flow",
    lang: "zh",
    title: "岔路与小径：if、while 与 for",
    paragraphs: &[
        r#"<p>到目前为止，程序只是一条直线。真正的程序要在岔路口做选择，要重复做同一件事直到条件满足。Python 把这件事表达得异常朴素：没有括号包住条件，没有 <code class="tp">do</code>、<code class="tp">switch</code> 或 <code class="tp">for(i=0;i&lt;n;i++)</code>。只有 <code class="kw">if</code>、<code class="kw">while</code>、<code class="kw">for</code>，以及<b>缩进</b>。</p>"#,
        r#"<h3>if 是带条件的岔路</h3>"#,
        r#"<p><code class="kw">if</code> 后面跟一个表达式，表达式为真时执行它下面的代码块。<code class="kw">elif</code> 和 <code class="kw">else</code> 是可选的续接，从上到下依次尝试，第一个成立的分支执行完就跳出整个结构。条件里不需要括号——这是刻意的设计，让代码读起来更像英语。</p>"#,
        r#"<pre><code>energy = 42

if energy &gt; 80:
    print("状态：充沛")
elif energy &gt; 30:
    print("状态：尚可")
else:
    print("状态：疲惫")
</code></pre>"#,
        r#"<p>注意比较运算符：<code class="tp">&gt;</code>、<code class="tp">&lt;</code>、<code class="tp">&gt;=</code>、<code class="tp">&lt;=</code>、<code class="tp">==</code>、<code class="tp">!=</code>。等于号是<b>两个</b>等号；一个等号是赋值，写在条件里会直接语法错误。Python 还允许链式比较：<code class="tp">0 &lt; x &lt; 10</code> 完全合法，含义和数学里一样。</p>"#,
        r#"<h3>缩进就是语法</h3>"#,
        r#"<p>在大多数语言里，缩进只是给人看的排版；在 Python 里，缩进<b>决定程序结构</b>。同一个代码块里的语句必须拥有相同的缩进量，通常是四个空格。混用制表符和空格、或者少缩进一格，都会得到 <code class="tp">IndentationError</code> 或一段行为完全不对的代码。这看起来苛刻，但它消灭了「花括号匹配错位」这一整类 bug。</p>"#,
        r#"<pre><code>if True:
    print("在块内")
    print("也在块内")
print("在块外")
</code></pre>"#,
        r#"<p>代码块的边界由缩进的<b>变化</b>标记：缩进变深，块开始；缩进变浅，块结束。所以一个块至少要有一条语句——空块请写 <code class="kw">pass</code>，它是「什么也不做」的合法占位符。</p>"#,
        r#"<h3>while：条件为真就一直转</h3>"#,
        r#"<p><code class="kw">while</code> 在条件为真时反复执行代码块。它适合「不知道要循环多少次、只知道什么时候该停」的场景。危险也在这里：如果条件永远不变为假，你就得到了一个死循环。写 <code class="kw">while</code> 时，请立刻确认循环体里<b>有东西</b>在推动条件走向结束。</p>"#,
        r#"<pre><code>fuel = 3
while fuel &gt; 0:
    print("剩余燃料:", fuel)
    fuel -= 1
print("降落")
</code></pre>"#,
        r#"<p><code class="tp">fuel -= 1</code> 是 <code class="tp">fuel = fuel - 1</code> 的简写。Python 没有 <code class="tp">++</code> 和 <code class="tp">--</code> 运算符——这一点常让从 C、Java、JavaScript 过来的人踩坑。请用 <code class="tp">+= 1</code> 和 <code class="tp">-= 1</code>。</p>"#,
        r#"<h3>for：遍历，而不是计数</h3>"#,
        r#"<p>Python 的 <code class="kw">for</code> 是<b>遍历</b>循环，不是计数循环。它依次取出可迭代对象里的每一项，把它绑给一个名字，然后执行代码块。可迭代对象可以是列表、字符串、字典、文件、生成器——任何实现了迭代协议的东西。</p>"#,
        r#"<pre><code>for fruit in ["苹果", "梨", "李子"]:
    print(fruit)

for ch in "abc":
    print(ch)          # a  b  c  各一行
</code></pre>"#,
        r#"<p>要循环固定次数，请配 <code class="kw">range</code>。它产生的是惰性序列，不占内存，即使 <code class="tp">range(10**9)</code> 也不会真的造出十亿个整数。</p>"#,
        r#"<h3>range 的三种形态</h3>"#,
        r#"<p><code class="tp">range(stop)</code> 从 0 数到 <code class="tp">stop - 1</code>；<code class="tp">range(start, stop)</code> 从 <code class="tp">start</code> 数到 <code class="tp">stop - 1</code>；<code class="tp">range(start, stop, step)</code> 还指定步长。<b>终点永远不包含在内</b>——这是 Python 的半开区间惯例，切片也一样。</p>"#,
        r#"<pre><code>print(list(range(4)))          # [0, 1, 2, 3]
print(list(range(2, 5)))       # [2, 3, 4]
print(list(range(0, 10, 3)))   # [0, 3, 6, 9]
print(list(range(5, 0, -1)))   # [5, 4, 3, 2, 1]
</code></pre>"#,
        r#"<p>需要下标时，别写 <code class="tp">for i in range(len(items))</code>。更地道的做法是 <code class="kw">enumerate</code>，它同时给你下标和值，而且不会因为列表长度变化而出错。反过来，<code class="tp">range(len(x))</code> 只在需要按下标<i>修改</i>元素时才合理。</p>"#,
        r#"<h3>break、continue 与 for-else</h3>"#,
        r#"<p><code class="kw">break</code> 立刻跳出整个循环；<code class="kw">continue</code> 跳过本轮剩下的部分，直接进入下一轮。Python 还有一个别处少见的结构：<code class="kw">for ... else</code>，其中 <code class="kw">else</code> 分支只在循环<b>没有被 break 打断</b>时执行。它读起来像「没找到就……」。</p>"#,
        r#"<pre><code>for n in [4, 8, 15, 16]:
    if n % 2 == 1:
        print("找到奇数:", n)
        break
else:
    print("全是偶数")
</code></pre>"#,
        r#"<p>这里 <code class="tp">15</code> 是奇数，所以打印「找到奇数: 15」并跳出，<code class="kw">else</code> 不执行。如果把列表换成全偶数，循环自然结束，<code class="kw">else</code> 才会跑。这个结构一开始看着别扭，但它省掉了一个额外的标志变量。</p>"#,
        r#"<h3>条件表达式与布尔短路</h3>"#,
        r#"<p>Python 没有 <code class="tp">?:</code> 三元运算符，而是用更接近英语的写法：<code class="tp">A if cond else B</code>。它本身是一个<b>表达式</b>，可以放在赋值右边、函数参数里、f-string 里。</p>"#,
        r#"<pre><code>score = 72
label = "通过" if score &gt;= 60 else "未通过"
print(label)                      # 通过

name = user_name or "匿名"
print(name)                       # 空字符串时得到「匿名」
</code></pre>"#,
        r#"<p>第二行利用了短路求值：<code class="kw">and</code> 和 <code class="kw">or</code> 返回的是<b>操作数本身</b>，而不是布尔值。<code class="tp">a or b</code> 在 <code class="tp">a</code> 为假时返回 <code class="tp">b</code>，否则返回 <code class="tp">a</code>。这个特性让「默认值」写法很简洁，但也要求你记住：空列表、<code class="kw">0</code> 和空字符串都算假，可能不是你想要的结果。</p>"#,
        r#"<h3>结构模式匹配</h3>"#,
        r#"<p>Python 3.10 引入了 <code class="kw">match</code> 语句。它不是 C 的 <code class="tp">switch</code> 的翻版——它按<b>结构</b>匹配，可以解构序列、映射和类实例，还能绑定变量。<code class="tp">case _</code> 是兜底分支。</p>"#,
        r#"<pre><code>def describe(point):
    match point:
        case (0, 0):
            return "原点"
        case (x, 0):
            return f"x 轴上，x={x}"
        case (0, y):
            return f"y 轴上，y={y}"
        case (x, y):
            return f"普通点 ({x}, {y})"
        case _:
            return "不是二维点"

print(describe((0, 5)))    # y 轴上，y=5
</code></pre>"#,
        r#"<p>注意分支顺序：<code class="tp">(0, 0)</code> 必须写在 <code class="tp">(x, 0)</code> 之前，否则它永远轮不到。模式匹配是自上而下、第一个匹配即返回的，这一点和 <code class="kw">if/elif</code> 完全一致。</p>"#,
        r#"<p>本章的核心不是语法，而是选择：条件分支优先用 <code class="kw">if/elif</code>，次数未知的循环用 <code class="kw">while</code>，遍历集合用 <code class="kw">for</code>，需要下标就用 <code class="kw">enumerate</code>。把这些用顺手，你写出的代码会自然地短、清楚、少一层嵌套。</p>"#,
    ],
};

pub const ZH_COLLECTIONS: Article = Article {
    chapter_id: "collections",
    lang: "zh",
    title: "收藏之厅：列表、元组、字典与集合",
    paragraphs: &[
        r#"<p>单个变量只能记住一件事。真实程序要记住一串、一组、一张表。Python 内置了四种容器，覆盖了绝大多数需求：<code class="kw">list</code>（有序、可变）、<code class="kw">tuple</code>（有序、不可变）、<code class="kw">dict</code>（键值映射）、<code class="kw">set</code>（无序、去重）。选对容器，代码会短一半；选错容器，代码会慢十倍。</p>"#,
        r#"<h3>list：可变的序列</h3>"#,
        r#"<p>列表用方括号写，元素按插入顺序排列，可以随时增删改。它是 Python 里最常用的容器，也是「一列东西」的默认答案。索引从 0 开始，负索引从末尾倒数，<code class="tp">-1</code> 就是最后一个元素。</p>"#,
        r#"<pre><code>garden = ["蕨类", "苔藓", "藤蔓"]
print(garden[0])       # 蕨类
print(garden[-1])      # 藤蔓
print(len(garden))     # 3

garden.append("蕨类")  # 追加到末尾
garden[1] = "地衣"     # 按下标改写
print(garden)          # ['蕨类', '地衣', '藤蔓', '蕨类']
</code></pre>"#,
        r#"<p>常用方法值得记牢：<code class="tp">append</code> 加一个、<code class="tp">extend</code> 接一串、<code class="tp">insert</code> 插到指定位置、<code class="tp">remove</code> 按值删、<code class="tp">pop</code> 按下标取出并删除、<code class="tp">index</code> 查位置、<code class="tp">count</code> 数次数、<code class="tp">sort</code> 原地排序、<code class="tp">reverse</code> 原地反转。注意 <code class="tp">sort</code> 和 <code class="tp">reverse</code> 返回 <code class="kw">None</code>——它们改的是列表本身。</p>"#,
        r#"<h3>tuple：不可变的序列</h3>"#,
        r#"<p>元组用圆括号写，一旦创建就不能修改。它的价值不在「省内存」，而在于<b>承诺不变</b>：可以安全地放进集合、当作字典的键、在函数之间传递而不担心被谁改掉。只含一个元素的元组必须带逗号：<code class="tp">(1,)</code>，而不是 <code class="tp">(1)</code>——后者只是一个加了括号的整数。</p>"#,
        r#"<pre><code>point = (3, 7)
print(point[0])        # 3

x, y = point           # 解包
print(x + y)           # 10

single = (1,)          # 一个元素的元组
print(type(single))    # &lt;class 'tuple'&gt;
</code></pre>"#,
        r#"<p>解包是元组最有用的地方。它让「返回多个值」变得自然：函数直接 <code class="tp">return x, y</code>，调用方 <code class="tp">a, b = f()</code>。底层返回的其实就是一个元组。</p>"#,
        r#"<h3>dict：键值映射</h3>"#,
        r#"<p>字典把<b>键</b>映射到<b>值</b>，查找是平均 O(1) 的。键必须是可哈希的——字符串、数字、元组可以，列表和字典不行。Python 3.7 起，字典保证按插入顺序遍历，这不再是实现细节，而是语言规范。</p>"#,
        r#"<pre><code>stock = {"铁": 12, "木": 30}

print(stock["铁"])              # 12
print(stock.get("金"))          # None —— 键不存在也不报错
print(stock.get("金", 0))       # 0    —— 给个默认值

stock["石"] = 5                 # 新增
stock["铁"] += 1                # 修改
del stock["木"]                 # 删除
print(stock)                    # {'铁': 13, '石': 5}
</code></pre>"#,
        r#"<p>用方括号访问不存在的键会抛 <code class="tp">KeyError</code>；用 <code class="tp">.get()</code> 则返回 <code class="kw">None</code> 或你指定的默认值。要统计出现次数，<code class="tp">.get(word, 0) + 1</code> 是最直白的写法；要合并两个字典，用 <code class="tp">|</code> 运算符（3.9+）或 <code class="tp">.update()</code>。</p>"#,
        r#"<h3>set：去重与集合运算</h3>"#,
        r#"<p>集合是无序、不重复的容器。它的两个用途非常鲜明：<b>去重</b>，以及<b>成员判断</b>（平均 O(1)，比在列表里 <code class="kw">in</code> 快得多）。它还支持数学意义上的交、并、差、对称差。</p>"#,
        r#"<pre><code>tags = {"火", "水", "火", "风"}
print(tags)                       # {'火', '水', '风'} —— 去重了

a = {1, 2, 3}
b = {3, 4}
print(a &amp; b)                      # {3}        交集
print(a | b)                      # {1,2,3,4}  并集
print(a - b)                      # {1, 2}     差集
print(3 in a)                     # True
</code></pre>"#,
        r#"<p>空集合只能写 <code class="tp">set()</code>——<code class="tp">{}</code> 是空<b>字典</b>，这是初学者最常踩的一个坑。集合里的元素同样必须可哈希，所以不能放列表。</p>"#,
        r#"<h3>推导式：一步造出容器</h3>"#,
        r#"<p>推导式是 Python 最有辨识度的语法糖：在一对方括号里写「对每一项做什么」和「保留哪些项」，一步生成列表。它比「先建空列表再 append」更快、更短、也更清楚。</p>"#,
        r#"<pre><code>nums = [1, 2, 3, 4, 5, 6]

squares = [n * n for n in nums]
print(squares)                        # [1, 4, 9, 16, 25, 36]

evens = [n for n in nums if n % 2 == 0]
print(evens)                          # [2, 4, 6]

lengths = {w: len(w) for w in ["ab", "cde"]}
print(lengths)                        # {'ab': 2, 'cde': 3}
</code></pre>"#,
        r#"<p>圆括号版本 <code class="tp">(n for n in nums)</code> 得到的是<b>生成器</b>，惰性求值，不占内存，但只能遍历一次。花括号版本 <code class="tp">{n for n in nums}</code> 得到集合。三种括号，三种容器，值得记清。</p>"#,
        r#"<h3>切片：一次取一段</h3>"#,
        r#"<p>切片语法是 <code class="tp">seq[start:stop:step]</code>，终点不包含在内。三个部分都可以省略：省略 <code class="tp">start</code> 从头开始，省略 <code class="tp">stop</code> 到末尾，省略 <code class="tp">step</code> 就是 1。步长为负则反向走。切片对列表、字符串、元组都有效。</p>"#,
        r#"<pre><code>s = [10, 20, 30, 40, 50]

print(s[1:3])      # [20, 30]
print(s[:2])       # [10, 20]
print(s[3:])       # [40, 50]
print(s[::2])      # [10, 30, 50]
print(s[::-1])     # [50, 40, 30, 20, 10]  反转
</code></pre>"#,
        r#"<p>切片返回的是<b>新</b>列表，所以 <code class="tp">b = a[:]</code> 是一次浅拷贝。写 <code class="tp">a[::-1]</code> 反转不会改动 <code class="tp">a</code>，而 <code class="tp">a.reverse()</code> 会。这个区别在处理数据时经常是 bug 的来源。</p>"#,
        r#"<h3>几个反复出现的陷阱</h3>"#,
        r#"<p>第一，<b>浅拷贝</b>：<code class="tp">copy.copy()</code> 或切片只复制外层，内层还是共享的。嵌套列表请用 <code class="tp">copy.deepcopy()</code>。第二，<b>在遍历时修改</b>容器：这会跳过元素或抛 <code class="tp">RuntimeError</code>，正确做法是遍历副本（<code class="tp">for x in list(a):</code>）或先收集再删。第三，<b>可变默认参数</b>：<code class="tp">def f(x, acc=[])</code> 里的那个列表在多次调用之间是共享的，下一章会细讲。</p>"#,
        r#"<p>选容器的口诀：要顺序、要改 → 列表；要顺序、不改 → 元组；按键查 → 字典；只关心「有没有」→ 集合。把这四种用熟，再加上推导式和切片，你已经能处理九成的数据形状了。</p>"#,
    ],
};

pub const ZH_FUNCTIONS: Article = Article {
    chapter_id: "functions",
    lang: "zh",
    title: "锻造工坊：函数、参数与作用域",
    paragraphs: &[
        r#"<p>函数是把一段逻辑打包、命名、复用的手段。它的价值不只是「少写几遍」——更在于<b>命名</b>：一段有名字的逻辑可以被讨论、被测试、被替换，而一段没有名字的逻辑只能被复制。Python 的函数定义极简，但参数机制相当丰富，值得一次讲透。</p>"#,
        r#"<h3>def 与返回值</h3>"#,
        r#"<p>用 <code class="kw">def</code> 定义函数，参数写在括号里，冒号后面是缩进的函数体。没有 <code class="kw">return</code> 的函数返回 <code class="kw">None</code>；有 <code class="kw">return</code> 的函数在遇到它时立刻结束。</p>"#,
        r#"<pre><code>def heal(hp, amount):
    """把生命值加上 amount，但不超过 100。"""
    return min(hp + amount, 100)

print(heal(70, 50))    # 100
print(heal(70, 10))    # 80
</code></pre>"#,
        r#"<p><code class="kw">return</code> 可以一次返回多个值，写法是逗号分隔，实际返回一个元组：<code class="tp">return x, y</code>。调用方可以解包：<code class="tp">a, b = f()</code>。这让「顺便返回一个状态」变得不需要额外定义结构体。</p>"#,
        r#"<h3>参数的四种类别</h3>"#,
        r#"<p>Python 的参数比大多数语言灵活，按出现顺序依次是：位置参数、默认参数、<code class="tp">*args</code>、仅关键字参数、<code class="tp">**kwargs</code>。日常最常用的是前两种，后三种在写库和包装函数时才会频繁出现。</p>"#,
        r#"<pre><code>def craft(name, power=10, *extras, rarity="common", **meta):
    print(name, power, extras, rarity, meta)

craft("剑", 25, "宝石", "符文", rarity="rare", owner="ferris")
# 剑 25 ('宝石', '符文') rare {'owner': 'ferris'}
</code></pre>"#,
        r#"<p><code class="tp">*extras</code> 把多余的位置参数收成一个元组；<code class="tp">**meta</code> 把多余的关键字参数收成一个字典；而 <code class="tp">rarity</code> 写在 <code class="tp">*extras</code> 之后，就变成<b>仅关键字</b>参数，调用时必须写 <code class="tp">rarity=</code>，不能靠位置传。这个设计让 API 更难被误用。</p>"#,
        r#"<h3>默认参数的那个陷阱</h3>"#,
        r#"<p>默认值只在函数<b>定义时</b>求值一次，而不是每次调用时。所以可变对象（列表、字典、集合）作为默认值时，会在多次调用之间共享同一个实例。这是 Python 最著名的坑之一，而且它不会报错，只会悄悄累积数据。</p>"#,
        r#"<pre><code>def bad(item, bucket=[]):
    bucket.append(item)
    return bucket

print(bad("a"))    # ['a']
print(bad("b"))    # ['a', 'b']  —— 不是 ['b']！

def good(item, bucket=None):
    if bucket is None:
        bucket = []
    bucket.append(item)
    return bucket

print(good("a"))   # ['a']
print(good("b"))   # ['b']
</code></pre>"#,
        r#"<p>修法很简单：默认值写 <code class="kw">None</code>，函数体内判断并新建。凡是默认值是 <code class="tp">[]</code>、<code class="tp">{}</code> 或 <code class="tp">set()</code> 的地方，都值得停下来看一眼。</p>"#,
        r#"<h3>作用域：LEGB</h3>"#,
        r#"<p>Python 查找名字的顺序是四层，缩写 LEGB：<b>L</b>ocal（当前函数）、<b>E</b>nclosing（外层函数）、<b>G</b>lobal（模块）、<b>B</b>uiltin（内置）。找到就停。函数内部<b>赋值</b>会给一个名字创建局部绑定，所以「先读后写同名变量」会出错。</p>"#,
        r#"<pre><code>counter = 0

def bump():
    global counter
    counter += 1

bump()
print(counter)     # 1

def shadow():
    counter = 99   # 这是新的局部变量
    return counter

print(shadow())    # 99
print(counter)     # 1  —— 全局没变
</code></pre>"#,
        r#"<p>修改全局变量要显式声明 <code class="kw">global</code>，修改外层函数的变量要声明 <code class="kw">nonlocal</code>。但更好的做法通常是<b>不要</b>这么做：把状态作为参数传进去、作为返回值传出来，函数才可测试、可复用。全局可变状态是所有诡异 bug 的温床。</p>"#,
        r#"<h3>函数是一等公民</h3>"#,
        r#"<p>在 Python 里，函数是对象：可以赋给变量、放进列表、作为参数传递、作为返回值返回。这就是「一等函数」，它让 <code class="tp">sorted(key=...)</code>、<code class="tp">map</code>、回调这些模式变得自然。</p>"#,
        r#"<pre><code>def double(n):
    return n * 2

op = double                # 不加括号：函数本身
print(op(5))               # 10

nums = [3, 1, 2]
print(sorted(nums, key=lambda n: -n))   # [3, 2, 1]
print(list(map(double, nums)))          # [6, 2, 4]
</code></pre>"#,
        r#"<p><code class="kw">lambda</code> 是匿名函数，只能写<b>一个表达式</b>，不能有语句。它适合「临时用一下」的场合，比如排序的 key。如果逻辑超过一行，请写 <code class="kw">def</code> 并给它一个名字——可读性比字数重要。</p>"#,
        r#"<h3>装饰器：不改函数体就加行为</h3>"#,
        r#"<p>装饰器是一个接受函数、返回新函数的函数，用 <code class="tp">@</code> 语法应用。它的用途是横切关注点：计时、缓存、重试、权限检查、日志。理解它的关键，是明白 <code class="tp">@deco</code> 等价于 <code class="tp">f = deco(f)</code>。</p>"#,
        r#"<pre><code>import functools

def logged(fn):
    @functools.wraps(fn)
    def wrapper(*args, **kwargs):
        print("调用", fn.__name__)
        return fn(*args, **kwargs)
    return wrapper

@logged
def greet(name):
    return f"你好，{name}"

print(greet("Ferris"))
# 调用 greet
# 你好，Ferris
</code></pre>"#,
        r#"<p><code class="tp">@functools.wraps(fn)</code> 不是可选项。没有它，被包装的函数会丢掉原来的 <code class="tp">__name__</code> 和文档字符串，调试和日志里全变成 <code class="tp">wrapper</code>。这个细节很小，但它决定了你半夜看堆栈时能不能立刻定位。</p>"#,
        r#"<h3>文档字符串与类型提示</h3>"#,
        r#"<p>函数体第一行的字符串就是文档字符串（docstring），它会被 <code class="tp">help()</code> 和 IDE 读取。写清楚「做什么、参数是什么、返回什么、什么时候抛异常」，比写注释有用得多。类型提示则是可选的注解，运行时不检查，但能被 <code class="tp">mypy</code> 之类的工具验证。</p>"#,
        r#"<pre><code>def area(width: float, height: float) -&gt; float:
    """返回矩形的面积。

    width 和 height 都应为非负数。
    """
    return width * height

print(area(3, 4))        # 12
print(area("3", 4))      # 运行时不报错：'3333'
</code></pre>"#,
        r#"<p>最后一行说明了类型提示的边界：它<b>不</b>做运行时检查。<code class="tp">area("3", 4)</code> 会安静地返回 <code class="tp">'3333'</code>，因为字符串乘整数是重复。要真正校验，得自己写 <code class="kw">isinstance</code> 判断或使用 <code class="tp">pydantic</code> 这类库。</p>"#,
        r#"<p>函数是这门语言里最重要的抽象单位。把它写小、写纯（同样的输入给同样的输出、不偷偷改外部状态）、给它一个说人话的名字，剩下的复杂度就有了落脚点。下一章我们专门看字符串——那个每个人都以为已经会了、却总在细节上翻车的类型。</p>"#,
    ],
};

pub const ZH_STRINGS: Article = Article {
    chapter_id: "strings",
    lang: "zh",
    title: "文字织机：字符串与格式化",
    paragraphs: &[
        r#"<p>字符串是程序与人之间唯一的通道。日志、报错、界面、文件名、HTTP 请求体——所有你读得懂的东西都是字符串。Python 的字符串模型非常干净：<b>不可变的 Unicode 码点序列</b>。干净带来安全，也带来几个必须提前知道的性能与语义细节。</p>"#,
        r#"<h3>str 是 Unicode 码点序列</h3>"#,
        r#"<p>在 Python 3 里，<code class="kw">str</code> 就是文本，<code class="kw">bytes</code> 才是字节。这个区分是硬性的：不能把字节和文本直接拼在一起，必须显式编码或解码。这看起来麻烦，但它消灭了 Python 2 时代那一整类「为什么我的中文变成乱码」的问题。</p>"#,
        r#"<pre><code>text = "花园"
raw = text.encode("utf-8")
print(raw)                    # b'\xe8\x8a\xb1\xe5\x9b\xad'
print(len(text))              # 2   —— 两个字符
print(len(raw))               # 6   —— 六个字节
print(raw.decode("utf-8"))    # 花园
</code></pre>"#,
        r#"<p><code class="tp">len()</code> 数的是<b>码点</b>，不是字节，也不是「看起来的字」。带组合符的表情符号或某些语言的连字，可能由多个码点组成，此时 <code class="tp">len()</code> 会大于你的直觉。真正按「用户感知的字符」切分需要 <code class="tp">grapheme</code> 库——但那是边缘场景，日常 <code class="tp">len()</code> 足够。</p>"#,
        r#"<h3>索引与切片</h3>"#,
        r#"<p>字符串支持和列表一样的索引与切片，同样从 0 开始、支持负数、终点不含。因为不可变，切片永远返回新字符串，原字符串不会被改动。</p>"#,
        r#"<pre><code>s = "ferris"
print(s[0])       # f
print(s[-1])      # s
print(s[1:4])     # err
print(s[::-1])    # sirref
print(s.upper())  # FERRIS
print(s)          # ferris  —— 原串没变
</code></pre>"#,
        r#"<p>最后两行是重点：<code class="tp">upper()</code> 返回一个新字符串，<code class="tp">s</code> 本身不变。所有字符串方法都是这样——它们<b>返回新值</b>，从不原地修改。所以 <code class="tp">s.upper()</code> 单独写一行是没有意义的，你必须把它赋回去或用掉。</p>"#,
        r#"<h3>最常用的一批方法</h3>"#,
        r#"<p>下面这些方法覆盖了绝大多数文本处理需求。它们都返回新字符串或布尔值/数字，不会改动原串。</p>"#,
        r#"<pre><code>s = "  Ferris the Crab  "

print(s.strip())              # "Ferris the Crab"
print(s.lower())              # "  ferris the crab  "
print(s.replace("Crab", "Bot"))   # "  Ferris the Bot  "
print("abc".startswith("ab"))     # True
print("abc".endswith("bc"))       # True
print("a,b,c".split(","))         # ['a', 'b', 'c']
print("-".join(["a", "b"]))       # "a-b"
print("ab" in "crab")             # True
</code></pre>"#,
        r#"<p><code class="tp">strip()</code> 去两端空白（也有 <code class="tp">lstrip</code> / <code class="tp">rstrip</code>）；<code class="tp">replace</code> 默认替换全部出现；<code class="tp">find</code> 返回下标或 <code class="tp">-1</code>，<code class="tp">index</code> 则在找不到时抛 <code class="tp">ValueError</code>。选择哪一个，取决于「找不到」是正常情况还是异常情况。</p>"#,
        r#"<h3>分割与连接</h3>"#,
        r#"<p><code class="tp">split()</code> 不带参数时按<b>任意空白</b>分割并丢弃空串，这通常是处理用户输入时你想要的；带参数时按精确分隔符分割，连续分隔符会产生空串。<code class="tp">join</code> 是它的逆运算，注意它的调用方向：分隔符在前，可迭代对象在括号里。</p>"#,
        r#"<pre><code>print("a  b   c".split())        # ['a', 'b', 'c']
print("a,,b".split(","))         # ['a', '', 'b']

parts = ["2024", "11", "16"]
print("-".join(parts))           # 2024-11-16
</code></pre>"#,
        r#"<p>从文件读进来的每一行末尾都带着 <code class="tp">\n</code>。忘了 <code class="tp">.strip()</code>，你的比较就会永远失败——这是读取文本文件时最经典的第一个 bug。</p>"#,
        r#"<h3>f-string 与格式说明</h3>"#,
        r#"<p>f-string 在 3.6 引入，现在已是拼接消息的默认方式。它比 <code class="tp">%</code> 和 <code class="tp">.format()</code> 更短、更快、更清楚，因为表达式就写在它出现的位置。冒号后面是格式说明，控制宽度、对齐、精度、进制和千位分隔。</p>"#,
        r#"<pre><code>name, score = "Ferris", 0.8765

print(f"{name} 得分 {score:.2f}")     # Ferris 得分 0.88
print(f"{name:&gt;10}|")                #     Ferris|
print(f"{name:&lt;10}|")                # Ferris    |
print(f"{255:08b}")                   # 11111111
print(f"{1234567:,}")                 # 1,234,567
print(f"{0.25:.0%}")                  # 25%
</code></pre>"#,
        r#"<p>格式说明的通用形状是 <code class="tp">[[填充]对齐][符号][宽度][,][.精度][类型]</code>。记住最常用的几个就够：<code class="tp">.2f</code> 两位小数、<code class="tp">:&gt;8</code> 右对齐宽 8、<code class="tp">:,</code> 千位分隔、<code class="tp">:.1%</code> 百分比一位小数。f-string 里还能写表达式和调用：<code class="tp">{name.upper()}</code>、<code class="tp">{len(items)}</code>。</p>"#,
        r#"<h3>编码：什么时候必须显式处理</h3>"#,
        r#"<p>Python 3 的 <code class="tp">open()</code> 默认使用平台的编码，在 Windows 上常常是 GBK 而不是 UTF-8。这意味着同一份文件在不同机器上可能一个能读、一个报 <code class="tp">UnicodeDecodeError</code>。写文件时请<b>总是</b>显式指定 <code class="tp">encoding="utf-8"</code>。</p>"#,
        r#"<pre><code>with open("log.txt", "w", encoding="utf-8") as f:
    f.write("花园\n")

with open("log.txt", encoding="utf-8") as f:
    for line in f:
        print(line.rstrip())
</code></pre>"#,
        r#"<p>另一个常见错误是拿 <code class="tp">str</code> 和 <code class="tp">bytes</code> 比较：<code class="tp">"a" == b"a"</code> 永远是 <code class="kw">False</code>，不会报错，只会让你困惑。看到 <code class="tp">b'...'</code> 前缀，就说明那是字节，先解码再谈别的。</p>"#,
        r#"<h3>不可变带来的两个后果</h3>"#,
        r#"<p>第一，字符串可以作为字典的键、可以放进集合——因为不可变且可哈希。第二，<b>循环里拼接字符串是 O(n²)</b>：每次 <code class="tp">+=</code> 都新建一个字符串并复制全部内容。正确做法是把片段放进列表，最后 <code class="tp">"".join(parts)</code> 一次拼完。</p>"#,
        r#"<pre><code># 慢：每次 += 都复制
out = ""
for i in range(10000):
    out += str(i)

# 快：收集再连接
parts = []
for i in range(10000):
    parts.append(str(i))
out = "".join(parts)
</code></pre>"#,
        r#"<p>字符串还有一个常被忽略的事实：<code class="kw">in</code> 判断子串是 O(n·m) 的朴素搜索。在一个长文本里反复查找大量关键词时，正则或 <code class="tp">Aho-Corasick</code> 才是对的工具。日常用 <code class="kw">in</code> 完全没问题，只是别在热路径里对百万字文本循环它。</p>"#,
        r#"<p>把这一章压缩成三条：文本和字节分开、方法都返回新串、拼接用 <code class="tp">join</code>。做到这三点，文本处理就基本不会再出意外了。下一章我们进入类与对象——把数据和行为绑在一起。</p>"#,
    ],
};

pub const ZH_OOP: Article = Article {
    chapter_id: "oop",
    lang: "zh",
    title: "玻璃温室：类与对象",
    paragraphs: &[
        r#"<p>类是把<b>数据</b>和<b>操作这些数据的行为</b>绑在一起的工具。它不是「面向对象的仪式」，而是一种组织手段：当你发现几个函数总在传同一组变量时，那就是一个类在敲门。Python 的类系统极其轻量——没有访问修饰符、没有接口关键字、没有构造函数重载——但它的魔术方法让它比看上去强大得多。</p>"#,
        r#"<h3>class 与实例</h3>"#,
        r#"<p><code class="kw">class</code> 定义了一个类型，调用它就得到实例。类属性属于类本身、所有实例共享；实例属性在 <code class="tp">__init__</code> 里通过 <code class="tp">self</code> 绑定，每个实例各有一份。这个区别是很多「为什么所有对象都变了」问题的根源。</p>"#,
        r#"<pre><code>class Guardian:
    kind = "crab"              # 类属性，共享

    def __init__(self, name, power):
        self.name = name       # 实例属性，各自独立
        self.power = power

g = Guardian("Ferris", 42)
print(g.name, g.power, g.kind)   # Ferris 42 crab
print(Guardian.kind)             # crab
</code></pre>"#,
        r#"<p>注意 <code class="tp">kind</code> 在 <code class="tp">__init__</code> 里没有被赋值，所以它从类上读。如果写 <code class="tp">g.kind = "bot"</code>，那会创建一个<b>实例属性</b>遮蔽类属性，其他实例不受影响。要修改全体共享的值，得写 <code class="tp">Guardian.kind = "bot"</code>。</p>"#,
        r#"<h3>__init__ 与 self</h3>"#,
        r#"<p><code class="tp">__init__</code> 不是构造函数，而是<b>初始化方法</b>：对象已经由 <code class="tp">__new__</code> 创建好了，<code class="tp">__init__</code> 负责给它填内容。它不该返回值（返回非 <code class="kw">None</code> 会抛 <code class="tp">TypeError</code>）。</p>"#,
        r#"<pre><code>class Counter:
    def __init__(self, start=0):
        self.value = start

    def bump(self, step=1):
        self.value += step
        return self.value

c = Counter(10)
print(c.bump())      # 11
print(c.bump(5))     # 16
</code></pre>"#,
        r#"<p><code class="tp">self</code> 就是实例本身，是方法的第一个参数，由 Python 自动传入。<code class="tp">c.bump()</code> 实际调用的是 <code class="tp">Counter.bump(c)</code>。名字叫 <code class="tp">self</code> 只是约定，你可以叫别的——但没有人这么做，别做第一个。</p>"#,
        r#"<h3>三种方法</h3>"#,
        r#"<p>实例方法第一个参数是 <code class="tp">self</code>；类方法用 <code class="tp">@classmethod</code> 装饰，第一个参数是类本身（习惯叫 <code class="tp">cls</code>），常用于「替代构造器」；静态方法用 <code class="tp">@staticmethod</code> 装饰，不接收 <code class="tp">self</code> 也不接收 <code class="tp">cls</code>，只是挂在类命名空间下的普通函数。</p>"#,
        r#"<pre><code>class Temperature:
    def __init__(self, celsius):
        self.celsius = celsius

    @classmethod
    def from_fahrenheit(cls, f):
        return cls((f - 32) * 5 / 9)

    @staticmethod
    def is_freezing(c):
        return c &lt;= 0

t = Temperature.from_fahrenheit(212)
print(round(t.celsius, 1))          # 100.0
print(Temperature.is_freezing(-3))  # True
</code></pre>"#,
        r#"<p>该选哪个？需要访问实例数据 → 实例方法；需要创建实例或访问类状态 → 类方法；两者都不需要 → 静态方法（或者干脆写成模块级函数）。<code class="tp">from_fahrenheit</code> 这种「替代构造器」是类方法最经典的用法。</p>"#,
        r#"<h3>属性与 @property</h3>"#,
        r#"<p>Python 没有 <code class="kw">private</code> 关键字。约定是：名字前加一个下划线表示「内部使用」，加两个下划线会触发名字改写（name mangling），但都不是强制保护。要控制读写，用 <code class="tp">@property</code> 把方法伪装成属性。</p>"#,
        r#"<pre><code>class Account:
    def __init__(self, balance=0):
        self._balance = balance

    @property
    def balance(self):
        return self._balance

    @balance.setter
    def balance(self, value):
        if value &lt; 0:
            raise ValueError("余额不能为负")
        self._balance = value

a = Account(100)
print(a.balance)     # 100   —— 没有括号
a.balance = 50
print(a.balance)     # 50
a.balance = -1       # ValueError
</code></pre>"#,
        r#"<p><code class="tp">@property</code> 让调用方写 <code class="tp">a.balance</code> 而不是 <code class="tp">a.get_balance()</code>，读起来像数据，行为却可以是逻辑。它的最大价值是<b>可演进</b>：一开始用普通属性，日后需要校验时改成 property，调用方代码一行都不用动。</p>"#,
        r#"<h3>继承与 super()</h3>"#,
        r#"<p>继承用 <code class="tp">class Child(Parent)</code> 声明。子类自动获得父类的方法，可以覆写，也可以用 <code class="tp">super()</code> 调用父类实现。Python 支持多重继承，方法解析顺序（MRO）由 C3 线性化算法决定，可以用 <code class="tp">Cls.__mro__</code> 查看。</p>"#,
        r#"<pre><code>class Entity:
    def __init__(self, name):
        self.name = name

    def describe(self):
        return f"实体 {self.name}"

class Monster(Entity):
    def __init__(self, name, hp):
        super().__init__(name)
        self.hp = hp

    def describe(self):
        return super().describe() + f"，生命 {self.hp}"

print(Monster("史莱姆", 20).describe())
# 实体 史莱姆，生命 20
</code></pre>"#,
        r#"<p><code class="tp">super()</code> 不是「父类」的别名，而是「MRO 中的下一个类」。在单继承里两者等价，在多继承里这个区别至关重要。忘记调用 <code class="tp">super().__init__()</code> 是子类最常见的 bug——父类该初始化的字段会全部缺失，然后在别处抛 <code class="tp">AttributeError</code>。</p>"#,
        r#"<h3>数据类：少写样板</h3>"#,
        r#"<p>如果类的全部工作就是「装几个字段」，手写 <code class="tp">__init__</code>、<code class="tp">__repr__</code>、<code class="tp">__eq__</code> 纯属浪费。<code class="tp">@dataclass</code> 装饰器会替你生成它们，还能顺便生成排序和不可变版本。</p>"#,
        r#"<pre><code>from dataclasses import dataclass, field

@dataclass
class Item:
    name: str
    price: float = 0.0
    tags: list = field(default_factory=list)

a = Item("药水", 12.5)
b = Item("药水", 12.5)
print(a)            # Item(name='药水', price=12.5, tags=[])
print(a == b)       # True —— 按字段比较
</code></pre>"#,
        r#"<p>注意 <code class="tp">field(default_factory=list)</code>：可变默认值必须用工厂函数，这正是前一章那个「可变默认参数」陷阱在数据类里的对应写法。<code class="tp">@dataclass(frozen=True)</code> 则让实例不可变，同时变得可哈希。</p>"#,
        r#"<h3>魔术方法：让对象像内置类型</h3>"#,
        r#"<p>双下划线包围的方法（dunder）定义了对象在各种语法下的行为：<code class="tp">__str__</code> 决定 <code class="tp">print</code> 的输出，<code class="tp">__repr__</code> 决定调试显示，<code class="tp">__len__</code> 让 <code class="tp">len()</code> 可用，<code class="tp">__eq__</code> 定义相等，<code class="tp">__add__</code> 定义 <code class="tp">+</code>，<code class="tp">__iter__</code> 让它可被遍历。</p>"#,
        r#"<pre><code>class Bag:
    def __init__(self, items):
        self.items = list(items)

    def __len__(self):
        return len(self.items)

    def __iter__(self):
        return iter(self.items)

    def __repr__(self):
        return f"Bag({self.items!r})"

b = Bag(["剑", "盾"])
print(len(b))          # 2
print(list(b))         # ['剑', '盾']
print(b)               # Bag(['剑', '盾'])
</code></pre>"#,
        r#"<p>写 <code class="tp">__repr__</code> 的黄金标准是：理想情况下它应该是一段能重建该对象的代码。<code class="tp">Bag(['剑', '盾'])</code> 做到了，所以你在调试器里看到它就知道对象里到底有什么。相比之下默认的 <code class="tp">&lt;Bag object at 0x7f...&gt;</code> 什么信息都没有。</p>"#,
        r#"<p>类不是必需品。一个只有 <code class="tp">__init__</code> 和一个方法的类，往往一个函数加一个字典更清楚。类真正开始划算，是在你需要<b>多个实例各自持有状态</b>、或者需要<b>多态</b>（同一接口、不同实现）的时候。下一章处理错误——那些你无法避免、只能优雅应对的东西。</p>"#,
    ],
};

pub const ZH_ERRORS: Article = Article {
    chapter_id: "errors",
    lang: "zh",
    title: "破损与修补：异常、文件与资源",
    paragraphs: &[
        r#"<p>程序会失败。文件不存在、网络断开、用户输入了「abc」而你要的是数字。Python 的答案是<b>异常</b>：错误不是返回值，而是一种控制流，会沿着调用栈向上冒泡，直到被某个 <code class="kw">except</code> 接住，或者让程序崩溃并打印回溯。理解这套机制，是从「能写」到「能上生产」的分界线。</p>"#,
        r#"<h3>try / except / else / finally</h3>"#,
        r#"<p><code class="kw">try</code> 包住可能失败的代码，<code class="kw">except</code> 接住特定类型的异常，<code class="kw">else</code> 在没有异常时执行，<code class="kw">finally</code> 无论如何都执行。四块的分工很清楚：<code class="kw">else</code> 放「只有成功后才该做的事」，<code class="kw">finally</code> 放「必须清理的事」。</p>"#,
        r#"<pre><code>try:
    raw = input("数量: ")
    n = int(raw)
except ValueError:
    print("那不是数字")
else:
    print("你输入了", n)
finally:
    print("无论如何都会执行")
</code></pre>"#,
        r#"<p>注意 <code class="kw">try</code> 块里只该放<b>真的可能失败</b>的那一两行。如果把整个函数体都塞进去，你就无法判断异常到底来自哪一步，也容易接住你不想接的错。</p>"#,
        r#"<h3>只捕获你能处理的异常</h3>"#,
        r#"<p>裸的 <code class="kw">except:</code> 或 <code class="kw">except Exception:</code> 会吞掉<b>一切</b>，包括你打错变量名导致的 <code class="tp">NameError</code>、<code class="tp">KeyboardInterrupt</code>（在 Python 3 里它不继承 <code class="tp">Exception</code>，所以裸 except 仍能接住它）。结果就是程序安静地做错事，而你花三天找 bug。</p>"#,
        r#"<pre><code># 坏：什么都接
try:
    do_something()
except:
    pass

# 好：接具体的，并记录
try:
    do_something()
except FileNotFoundError as exc:
    print("找不到文件:", exc.filename)
except PermissionError:
    print("没有权限")
</code></pre>"#,
        r#"<p><code class="kw">as exc</code> 把异常对象绑到名字上，你可以读它的 <code class="tp">args</code>、<code class="tp">filename</code> 等属性。要重新抛出，用裸的 <code class="kw">raise</code>——它会保留原始回溯；<code class="kw">raise exc</code> 则会重置回溯的位置，通常不是你想要的。</p>"#,
        r#"<h3>自定义异常</h3>"#,
        r#"<p>当你的模块有自己的失败模式时，定义自己的异常类比返回错误码清楚得多。继承 <code class="tp">Exception</code>（不是 <code class="tp">BaseException</code>），给它一个有意义的基类，调用方就能按粒度捕获。</p>"#,
        r#"<pre><code>class GardenError(Exception):
    """本模块所有错误的基类。"""

class SeedMissing(GardenError):
    def __init__(self, name):
        super().__init__(f"缺少种子: {name}")
        self.name = name

def plant(name):
    if name not in SEEDS:
        raise SeedMissing(name)

try:
    plant("月光花")
except GardenError as exc:
    print(exc)          # 缺少种子: 月光花
</code></pre>"#,
        r#"<p>这样一个基类让你既能精确捕获（<code class="tp">except SeedMissing</code>），也能粗略捕获（<code class="tp">except GardenError</code>），而调用方不需要知道任何内部细节。这是设计库时的标准做法。</p>"#,
        r#"<h3>with：把清理交给语言</h3>"#,
        r#"<p>打开文件、拿锁、开连接——这些资源都必须被释放，即使中途抛了异常。手写 <code class="kw">try/finally</code> 能做到，但容易漏。<code class="kw">with</code> 语句把这件事变成语法保证：离开代码块时，<code class="tp">__exit__</code> 一定会被调用。</p>"#,
        r#"<pre><code>with open("notes.txt", "w", encoding="utf-8") as f:
    f.write("第一行\n")
# 这里 f 已经关闭，即使 write 抛异常也一样
</code></pre>"#,
        r#"<p>任何实现了 <code class="tp">__enter__</code> 和 <code class="tp">__exit__</code> 的对象都能用在 <code class="kw">with</code> 里，这叫上下文管理器。写自己的很简单，用 <code class="tp">contextlib.contextmanager</code> 装饰一个生成器即可，<code class="kw">yield</code> 之前是进入、之后是退出。</p>"#,
        r#"<h3>读文件的三件事</h3>"#,
        r#"<p>第一，永远用 <code class="kw">with</code>。第二，永远写 <code class="tp">encoding="utf-8"</code>。第三，逐行迭代文件对象，而不是 <code class="tp">.read()</code> 整个读进内存——前者对超大文件是常数内存，后者会把内存吃光。</p>"#,
        r#"<pre><code>total = 0
with open("data.txt", encoding="utf-8") as f:
    for line in f:
        line = line.strip()
        if not line:
            continue
        total += len(line)
print(total)
</code></pre>"#,
        r#"<p>注意 <code class="tp">line.strip()</code>。文件迭代器给出的每一行都带着行尾的 <code class="tp">\n</code>，不处理的话你的长度统计会多算一个字符，比较也会永远不相等。这是读文本文件时最常见的第一个 bug。</p>"#,
        r#"<h3>pathlib 取代字符串路径</h3>"#,
        r#"<p>用字符串拼路径会踩三个坑：Windows 用反斜杠、多余的分隔符、以及手动处理扩展名。<code class="tp">pathlib.Path</code> 用运算符重载把这一切解决了，而且它同时是跨平台的。</p>"#,
        r#"<pre><code>from pathlib import Path

base = Path("garden")
file = base / "notes" / "day1.txt"
print(file)                 # garden/notes/day1.txt

print(file.suffix)          # .txt
print(file.stem)            # day1
print(file.parent)          # garden/notes

base.mkdir(parents=True, exist_ok=True)
file.write_text("你好", encoding="utf-8")
print(file.read_text(encoding="utf-8"))
</code></pre>"#,
        r#"<p><code class="tp">parents=True</code> 会沿途创建所有缺失的父目录，<code class="tp">exist_ok=True</code> 让「目录已存在」不再抛异常。这两个参数一起用，才是「确保目录存在」的正确写法。</p>"#,
        r#"<h3>异常链：别丢掉原因</h3>"#,
        r#"<p>当你在 <code class="kw">except</code> 里抛出一个新异常时，Python 会自动把原异常挂到 <code class="tp">__context__</code> 上，回溯里显示「During handling of the above exception, another exception occurred」。要显式表达「因为 A 所以 B」，用 <code class="kw">raise ... from exc</code>。</p>"#,
        r#"<pre><code>def load_config(path):
    try:
        text = Path(path).read_text(encoding="utf-8")
    except OSError as exc:
        raise RuntimeError(f"配置读取失败: {path}") from exc
    return text
</code></pre>"#,
        r#"<p><code class="kw">from exc</code> 让回溯里出现「The above exception was the direct cause」，读者一眼就能看到根因。要主动切断链条，写 <code class="kw">raise ... from None</code>——但请慎用，它会让调试变难。</p>"#,
        r#"<p>把这一章浓缩成一句：<b>让异常向上冒泡，直到某一层真的知道该怎么办</b>。中间层最好的做法往往是什么都不做——加一个 <code class="kw">try</code> 然后 <code class="kw">pass</code>，只是把问题藏得更深。最后一章我们谈风格：怎样写出让人一看就懂的 Python。</p>"#,
    ],
};

pub const ZH_PYTHONIC: Article = Article {
    chapter_id: "pythonic",
    lang: "zh",
    title: "花园之道：Python 的惯用法",
    paragraphs: &[
        r#"<p>「Pythonic」不是一个玄学词，它指的是<b>顺着语言的设计意图写</b>：用真值而不是长度、用遍历而不是下标、用解包而不是临时变量、用标准库而不是手写循环。这样写出来的代码更短、更快、也更容易被其他 Python 程序员读懂——因为读的人不需要在脑子里翻译。</p>"#,
        r#"<h3>用真值，而不是和空值比较</h3>"#,
        r#"<p>空容器、空字符串、<code class="kw">0</code>、<code class="kw">None</code> 都是假。所以判断「有没有内容」时，直接 <code class="kw">if items:</code> 就够了。<code class="kw">if len(items) &gt; 0:</code> 是三重冗余：调用函数、比较、还要读两个词。</p>"#,
        r#"<pre><code>items = []

if items:                 # 地道
    print("有内容")

if len(items) &gt; 0:        # 啰嗦
    print("有内容")

if items is not None:     # 问的是另一个问题
    print("不是 None")
</code></pre>"#,
        r#"<p>但请分清两个问题：<code class="kw">if x:</code> 问「x 是不是真值」，<code class="kw">if x is not None:</code> 问「x 有没有被赋值」。当 <code class="kw">0</code> 和 <code class="kw">""</code> 是合法值时，你必须用后者。</p>"#,
        r#"<h3>用 enumerate 和 zip，而不是下标</h3>"#,
        r#"<p>需要下标时，<code class="tp">for i in range(len(x))</code> 是最常见的非地道写法。它慢、啰嗦，而且在遍历时修改列表会出错。<code class="kw">enumerate</code> 同时给你下标和值，<code class="kw">zip</code> 把多个序列并排走。</p>"#,
        r#"<pre><code>names = ["a", "b", "c"]

for i, name in enumerate(names, start=1):
    print(i, name)          # 1 a / 2 b / 3 c

scores = [90, 80, 70]
for name, score in zip(names, scores):
    print(name, score)
</code></pre>"#,
        r#"<p><code class="kw">zip</code> 在最短的序列耗尽时停止，不会报错——这通常是想要的，但如果你以为两个序列等长，请先 <code class="tp">assert len(a) == len(b)</code>。Python 3.10 起还可以写 <code class="tp">zip(a, b, strict=True)</code>，长度不一致就抛异常。</p>"#,
        r#"<h3>解包：把结构直接摊开</h3>"#,
        r#"<p>解包让「从容器里取出几个值」变成一行。它支持嵌套、支持星号收集剩余项、支持交换变量，还能用在函数调用里。</p>"#,
        r#"<pre><code>first, *rest = [1, 2, 3, 4]
print(first, rest)      # 1 [2, 3, 4]

a, b = b, a             # 交换，不需要临时变量

point = (3, 7)
x, y = point

head, *middle, tail = "abcde"
print(head, middle, tail)   # a ['b', 'c', 'd'] e
</code></pre>"#,
        r#"<p>星号只能出现一次（否则无法确定边界），但它可以在任意位置。这个语法在解析命令行、拆分协议字段、处理「前 n 个 + 其余」时特别顺手。</p>"#,
        r#"<h3>生成器：不占内存的序列</h3>"#,
        r#"<p>把列表推导式的方括号换成圆括号，你就得到了生成器：惰性求值，一次只产出一个值，可以处理无限序列。它的代价是只能遍历一次——想要重复用，得先 <code class="tp">list()</code> 物化。</p>"#,
        r#"<pre><code>def countdown(n):
    while n &gt; 0:
        yield n
        n -= 1

for n in countdown(3):
    print(n)            # 3 2 1

squares = (n * n for n in range(5))
print(sum(squares))     # 30
print(list(squares))    # [] —— 已经用完了
</code></pre>"#,
        r#"<p>最后两行是生成器最典型的困惑来源：<code class="tp">sum()</code> 把它耗尽了，所以后面的 <code class="tp">list()</code> 得到空列表。生成器是「一次性管道」，不是容器。</p>"#,
        r#"<h3>标准库就在那里</h3>"#,
        r#"<p>Python 的口号之一是「 batteries included」。在动手写循环之前，先想想标准库有没有现成的：<code class="tp">collections.Counter</code> 数频率，<code class="tp">defaultdict</code> 分组，<code class="tp">itertools</code> 组合与排列，<code class="tp">functools.lru_cache</code> 缓存，<code class="tp">heapq</code> 优先队列，<code class="tp">bisect</code> 有序插入。</p>"#,
        r#"<pre><code>from collections import Counter, defaultdict

words = "a b a c b a".split()
print(Counter(words))                 # Counter({'a': 3, 'b': 2, 'c': 1})
print(Counter(words).most_common(1))  # [('a', 3)]

groups = defaultdict(list)
for w in words:
    groups[w[0]].append(w)
print(dict(groups))                   # {'a': ['a', 'a'], 'b': ['b', 'b'], 'c': ['c']}
</code></pre>"#,
        r#"<p><code class="tp">Counter</code> 一行就替代了「建字典 + 循环 + <code class="tp">get</code> 默认值」的三行。<code class="tp">defaultdict</code> 则消灭了「键不存在就先建个空列表」的样板代码。这些不是炫技，是让读者少解析一层逻辑。</p>"#,
        r#"<h3>EAFP：先做，出错再处理</h3>"#,
        r#"<p>Python 社区偏好 EAFP（Easier to Ask Forgiveness than Permission）而不是 LBYL（Look Before You Leap）。意思是：直接做，用异常处理失败，而不是先检查一堆前置条件。原因很实在——检查和使用之间可能发生竞争，而且检查往往比直接做更慢。</p>"#,
        r#"<pre><code># LBYL：两次查找，还有竞态窗口
if "key" in data:
    value = data["key"]

# EAFP：一次查找
try:
    value = data["key"]
except KeyError:
    value = None

# 更简单：dict 自带 API
value = data.get("key")
</code></pre>"#,
        r#"<p>第三个版本才是真正的答案：能用 API 表达的意图，就别用控制流表达。<code class="tp">.get()</code>、<code class="tp">.setdefault()</code>、<code class="tp">os.makedirs(exist_ok=True)</code> 都属于这类「把常见意图变成一行」的设计。</p>"#,
        r#"<h3>命名与可读性</h3>"#,
        r#"<p>PEP 8 的命名约定不是审美问题，而是<b>让读者不靠上下文就能判断一个名字是什么</b>：<code class="tp">snake_case</code> 是变量和函数，<code class="tp">PascalCase</code> 是类，<code class="tp">UPPER_CASE</code> 是常量，前缀下划线表示内部使用。遵守它，别人读你的代码时大脑少做一次判断。</p>"#,
        r#"<pre><code># 差
def calc(d, n):
    r = 0
    for k in d:
        r += d[k] * n
    return r

# 好
def total_price(prices, quantity):
    """按单价表与数量计算总价。"""
    return sum(price * quantity for price in prices.values())
</code></pre>"#,
        r#"<p>第二个版本没有更快，但它把意图写在了名字里：读者不需要读循环体就知道它在算什么。加上一行文档字符串，函数就有了自解释的契约。</p>"#,
        r#"<p>还有一条常被忽略的原则：<b>扁平胜于嵌套</b>。三层 <code class="kw">if</code> 里套一个 <code class="kw">for</code>，读起来像在解谜。提前 <code class="kw">return</code>、用 <code class="kw">continue</code> 跳过、把内层抽成函数，都能把嵌套压回一层。</p>"#,
        r#"<p>最后，<code class="kw">import this</code> 会打印出「Python 之禅」——那十九条短句值得每年读一次。它们不是规则，而是一种取舍的倾向：明确胜于隐晦、简单胜于复杂、可读性算数。到这里，Python 世界的地图已经画完了。愿你的花园常青。</p>"#,
    ],
};

/// All Chinese editions of the Python Codex, in chapter order.
pub static ZH_ARTICLES: &[Article] = &[
    ZH_FIRST_STEPS,
    ZH_FLOW,
    ZH_COLLECTIONS,
    ZH_FUNCTIONS,
    ZH_STRINGS,
    ZH_OOP,
    ZH_ERRORS,
    ZH_PYTHONIC,
];

/// The Chinese edition of one chapter, if it exists.
pub fn find_zh(chapter_id: &str) -> Option<&'static Article> {
    ZH_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}
