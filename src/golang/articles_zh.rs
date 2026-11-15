//! Chinese (Simplified) editions of the Go Codex articles.

use crate::golang::articles::Article;

pub const ZH_BASICS: Article = Article {
    chapter_id: "basics",
    lang: "zh",
    title: "包、变量与格式化输出",
    paragraphs: &[
        r#"<p>Go 的设计目标很明确：<b>让大型团队的代码可读、可维护、编译快</b>。为此它砍掉了大量特性——没有类继承、没有运算符重载、没有异常、没有宏、没有可选参数。剩下的东西少而规整，几乎没有「同一件事的三种写法」。这一章从最小的可运行单元开始。</p>"#,
        r#"<h3>每个文件都有归属</h3>"#,
        r#"<p>Go 源文件的第一行必须是 <code class="kw">package</code> 声明。同一个目录下的所有文件必须属于同一个包。<code class="kw">package main</code> 是特殊包：它会被编译成可执行程序，而且必须包含一个 <code class="kw">func main()</code>。其他包是库，不能被直接运行。</p>"#,
        r#"<pre><code>package main

import "fmt"

func main() {
    fmt.Println("Hello, Ferris!")
}
</code></pre>"#,
        r#"<p>用 <code class="tp">go run main.go</code> 直接运行，用 <code class="tp">go build</code> 产出二进制。Go 编译出的是<b>静态链接</b>的单文件可执行程序——不依赖运行时、不依赖虚拟机，拷到同架构的机器上就能跑。这是它部署体验极好的原因。</p>"#,
        r#"<h3>import 的规矩</h3>"#,
        r#"<p><code class="kw">import</code> 必须被使用，否则编译失败。这不是风格建议，是<b>编译错误</b>。同样，声明了却没用到的局部变量也是编译错误。Go 用这种方式强制代码保持干净——代价是从别的语言迁过来时会频繁看到「declared and not used」。</p>"#,
        r#"<pre><code>import (
    "fmt"
    "strings"
)

// 未使用的 import 会导致：
// imported and not used: "strings"
</code></pre>"#,
        r#"<p>多个导入写成括号块是惯例。<code class="tp">goimports</code> 或 <code class="tp">gofmt</code> 会自动排序并删除未使用的项——几乎所有 Go 项目都在保存时跑它。</p>"#,
        r#"<h3>变量声明</h3>"#,
        r#"<p>Go 有三种声明变量的方式：<code class="kw">var</code> 显式声明、<code class="tp">:=</code> 短声明（带类型推断）、以及包级 <code class="kw">var</code> 块。<code class="tp">:=</code> 只能在函数内部使用，而且左边至少要有一个新变量。</p>"#,
        r#"<pre><code>var name string = "Ferris"
var power = 42              // 类型推断为 int
age := 7                    // 只能在函数内

var (
    hp    int
    alive bool
)
fmt.Println(name, power, age, hp, alive)
</code></pre>"#,
        r#"<p>未显式初始化的变量会得到<b>零值</b>：数字是 <code class="tp">0</code>，字符串是 <code class="tp">""</code>，布尔是 <code class="tp">false</code>，指针和接口是 <code class="kw">nil</code>，切片和映射是 <code class="kw">nil</code>。Go 里没有「未定义」这种状态——这消除了整整一类 bug。</p>"#,
        r#"<h3>常量与 iota</h3>"#,
        r#"<p><code class="kw">const</code> 声明编译期常量，必须是能在编译时算出的值。<code class="kw">iota</code> 在 <code class="kw">const</code> 块里从 0 开始，每行加一，用来写枚举非常方便。</p>"#,
        r#"<pre><code>const Pi = 3.14159

const (
    StatusIdle = iota   // 0
    StatusRun           // 1
    StatusStop          // 2
)

fmt.Println(Pi, StatusIdle, StatusRun, StatusStop)
</code></pre>"#,
        r#"<p><code class="tp">iota</code> 的值是它在 <code class="kw">const</code> 块中的<b>行号</b>（从 0 开始），不是「第几个常量」。如果某一行用了表达式，后面的行会重复该表达式。这个机制在标准库的位标志里用得很多。</p>"#,
        r#"<h3>类型是严格的</h3>"#,
        r#"<p>Go 是静态强类型语言，而且<b>不做隐式数值转换</b>。<code class="tp">int</code> 和 <code class="tp">int64</code> 是两个不同的类型，不能直接相加，必须显式转换。这看起来很啰嗦，但它让「精度悄悄丢失」这类问题不可能发生。</p>"#,
        r#"<pre><code>var a int = 10
var b int64 = 20

// fmt.Println(a + b)      // 编译错误：类型不匹配
fmt.Println(int64(a) + b)  // 22

var f float64 = 3.9
fmt.Println(int(f))        // 截断为 3，不是四舍五入
</code></pre>"#,
        r#"<p>常用类型：<code class="tp">int</code>（平台相关，通常 64 位）、<code class="tp">int8/16/32/64</code>、<code class="tp">uint</code> 系列、<code class="tp">float32/64</code>、<code class="tp">string</code>、<code class="tp">bool</code>、<code class="tp">byte</code>（<code class="tp">uint8</code> 的别名）、<code class="tp">rune</code>（<code class="tp">int32</code> 的别名，表示一个 Unicode 码点）。</p>"#,
        r#"<h3>字符串与 rune</h3>"#,
        r#"<p>Go 的字符串是<b>不可变的字节序列</b>，默认按 UTF-8 编码。这意味着 <code class="tp">len(s)</code> 返回的是<b>字节数</b>，不是字符数。要按字符处理，得先转成 <code class="tp">[]rune</code>。</p>"#,
        r#"<pre><code>s := "花园"
fmt.Println(len(s))            // 6 —— 六个字节
fmt.Println(len([]rune(s)))    // 2 —— 两个字符

for i, r := range s {
    fmt.Println(i, string(r))  // i 是字节偏移
}
</code></pre>"#,
        r#"<p>注意 <code class="kw">range</code> 遍历字符串时，索引是<b>字节偏移</b>，而值是 <code class="tp">rune</code>。对于纯 ASCII 两者一致，一旦有中文或表情符号就会错开。这个细节在处理用户输入时非常容易踩。</p>"#,
        r#"<h3>fmt 的动词</h3>"#,
        r#"<p><code class="tp">fmt.Println</code> 加空格和换行，<code class="tp">fmt.Printf</code> 用格式串，<code class="tp">fmt.Sprintf</code> 返回字符串而不打印。格式动词里最常用的几个：<code class="tp">%v</code> 默认格式、<code class="tp">%+v</code> 带字段名、<code class="tp">%T</code> 类型、<code class="tp">%d</code> 十进制、<code class="tp">%s</code> 字符串、<code class="tp">%q</code> 带引号的字符串、<code class="tp">%f</code> 浮点、<code class="tp">%t</code> 布尔。</p>"#,
        r#"<pre><code>name, power := "Ferris", 42.5

fmt.Printf("%s 的力量是 %.1f\n", name, power)
fmt.Printf("%v %T\n", power, power)      // 42.5 float64
fmt.Printf("%q\n", name)                 // "Ferris"
fmt.Println(fmt.Sprintf("%d", 7))        // 7
</code></pre>"#,
        r#"<p><code class="tp">%v</code> 是「万能」动词，调试时最方便；<code class="tp">%+v</code> 对结构体会连字段名一起打印，比 <code class="tp">%v</code> 有用得多。<code class="tp">%T</code> 打印类型，在不确定接口里装的是什么时是首选工具。</p>"#,
        r#"<h3>gofmt：没有格式争论</h3>"#,
        r#"<p>Go 自带格式化工具 <code class="tp">gofmt</code>，它定义了唯一的官方代码风格：制表符缩进、花括号不换行、导入分组排序。所有 Go 代码看起来都像同一个人写的，因为<b>确实</b>是同一个工具排的。这消灭了代码评审里最常见也最无意义的争论。</p>"#,
        r#"<pre><code>gofmt -w .
go vet ./...
go test ./...
</code></pre>"#,
        r#"<p>这三条命令几乎是每个 Go 项目的日常：格式化、静态检查、跑测试。把它们配进编辑器保存时自动执行，你就再也不用想风格问题了。</p>"#,
        r#"<p>这一章的内容都很朴素，但它们是后面所有东西的地基：包决定可见性，零值决定默认行为，类型严格决定你必须想清楚数据形状，<code class="tp">gofmt</code> 决定你不需要想风格。下一章看控制流——Go 只有一种循环，但它够用。</p>"#,
    ],
};

pub const ZH_FLOW: Article = Article {
    chapter_id: "flow",
    lang: "zh",
    title: "条件与循环：只有一种 for",
    paragraphs: &[
        r#"<p>Go 的控制流语法少得惊人：一个 <code class="kw">if</code>、一个 <code class="kw">for</code>、一个 <code class="kw">switch</code>、一个 <code class="kw">select</code>。没有 <code class="kw">while</code>，没有 <code class="kw">do-while</code>，没有三元运算符。这种极简不是省事，而是<b>减少选择</b>——读代码的人不需要在三种循环里辨认意图。</p>"#,
        r#"<h3>if 与它的初始化语句</h3>"#,
        r#"<p>Go 的 <code class="kw">if</code> 不需要括号包住条件，但花括号<b>必须</b>写，而且左花括号不能换行（因为分号自动插入规则）。<code class="kw">if</code> 还允许在条件前写一条初始化语句，用分号隔开——这是 Go 很有辨识度的写法。</p>"#,
        r#"<pre><code>energy := 42

if energy &gt; 80 {
    fmt.Println("充沛")
} else if energy &gt; 30 {
    fmt.Println("尚可")
} else {
    fmt.Println("疲惫")
}

if v := energy * 2; v &gt; 80 {
    fmt.Println("翻倍后充足:", v)
}
</code></pre>"#,
        r#"<p>第二种写法里，<code class="tp">v</code> 的作用域只在这个 <code class="kw">if/else</code> 链内部。这个特性在处理错误时极其常用：<code class="kw">if err := do(); err != nil { ... }</code>，让 <code class="tp">err</code> 的生命周期刚好覆盖它需要的地方。</p>"#,
        r#"<h3>switch 不会穿透</h3>"#,
        r#"<p>Go 的 <code class="kw">switch</code> 默认<b>不穿透</b>：每个 <code class="kw">case</code> 结束就跳出，不需要 <code class="kw">break</code>。想穿透得显式写 <code class="kw">fallthrough</code>。而且 <code class="kw">case</code> 可以是任意表达式，不必是常量。</p>"#,
        r#"<pre><code>switch role := "admin"; role {
case "admin", "owner":
    fmt.Println("完全权限")
case "member":
    fmt.Println("读写权限")
default:
    fmt.Println("只读权限")
}

score := 72
switch {
case score &gt;= 90:
    fmt.Println("A")
case score &gt;= 60:
    fmt.Println("B")
default:
    fmt.Println("C")
}
</code></pre>"#,
        r#"<p>不带表达式的 <code class="kw">switch</code>（第二个例子）等价于 <code class="kw">switch true</code>，每个 <code class="kw">case</code> 就是一个布尔条件。它比长长的 <code class="kw">if/else if</code> 链更整齐，是 Go 里表达多分支的惯用方式。</p>"#,
        r#"<h3>for 的三种形态</h3>"#,
        r#"<p>Go 只有 <code class="kw">for</code>，但它能表达所有循环：三段式、仅条件（相当于 <code class="kw">while</code>）、以及无限循环。遍历集合用 <code class="kw">for ... range</code>。</p>"#,
        r#"<pre><code>for i := 0; i &lt; 3; i++ {
    fmt.Println(i)          // 0 1 2
}

n := 3
for n &gt; 0 {                 // 相当于 while
    n--
}

for {                       // 无限循环
    break
}
</code></pre>"#,
        r#"<p>三段式里三个部分都可以省略：<code class="tp">for ; i &lt; 3; </code> 是合法的。但省略条件就变成无限循环，必须靠 <code class="kw">break</code> 或 <code class="kw">return</code> 退出。写无限循环时，请确认退出路径存在且可达。</p>"#,
        r#"<h3>range 与它的两个值</h3>"#,
        r#"<p><code class="kw">range</code> 对切片返回下标和元素，对映射返回键和值，对字符串返回字节偏移和 <code class="tp">rune</code>，对通道返回接收到的值。只要一个值时用 <code class="tp">_</code> 丢弃另一个。</p>"#,
        r#"<pre><code>nums := []int{10, 20, 30}
for i, v := range nums {
    fmt.Println(i, v)
}

m := map[string]int{"a": 1}
for k, v := range m {
    fmt.Println(k, v)
}

for _, v := range nums {
    fmt.Println(v)          // 只要值
}
</code></pre>"#,
        r#"<p>映射的遍历顺序是<b>随机的</b>，Go 故意这样设计，防止你依赖某个顺序。需要有序输出时，先把键取出来排序再遍历。</p>"#,
        r#"<h3>range 的变量复用陷阱</h3>"#,
        r#"<p>在 Go 1.22 之前，<code class="kw">range</code> 的两个变量在整个循环中是<b>同一个</b>，每轮只是重新赋值。所以把 <code class="tp">&amp;v</code> 存进切片，会得到一堆指向同一个地址的指针。Go 1.22 起每轮创建新变量，这个坑被官方修掉了——但你在老代码里仍会看到它。</p>"#,
        r#"<pre><code>var ptrs []*int
for _, v := range []int{1, 2, 3} {
    ptrs = append(ptrs, &amp;v)
}

// Go 1.21 及更早：三个指针都指向 3
// Go 1.22 及以后：分别是 1、2、3
for _, p := range ptrs {
    fmt.Print(*p, " ")
}
</code></pre>"#,
        r#"<p>如果你需要兼容旧版本，标准做法是在循环体里加一行 <code class="tp">v := v</code>，显式复制一份。这行代码看起来毫无意义，但它曾经是无数并发 bug 的解法。</p>"#,
        r#"<h3>break、continue 与标签</h3>"#,
        r#"<p><code class="kw">break</code> 跳出当前循环或 <code class="kw">switch</code>，<code class="kw">continue</code> 进入下一轮。要跳出外层循环，Go 用<b>标签</b>：标签写在循环前面，<code class="tp">break label</code> 直接跳出那一层。</p>"#,
        r#"<pre><code>outer:
for i := 0; i &lt; 3; i++ {
    for j := 0; j &lt; 3; j++ {
        if i*j == 2 {
            fmt.Println("找到", i, j)
            break outer
        }
    }
}
</code></pre>"#,
        r#"<p>标签必须紧贴在 <code class="kw">for</code>、<code class="kw">switch</code> 或 <code class="kw">select</code> 之前，中间不能有空行或注释。未使用的标签是编译错误——和其他未使用的东西一样。</p>"#,
        r#"<h3>没有三元运算符</h3>"#,
        r#"<p>Go 刻意不提供 <code class="tp">?:</code>。理由是这个表达式常常让代码变难读，而 <code class="kw">if/else</code> 多写三行就能表达得更清楚。所以你需要一个值时，只能老老实实写：</p>"#,
        r#"<pre><code>label := "未通过"
if score &gt;= 60 {
    label = "通过"
}

// 或者抽成一个小函数
func pick(cond bool, a, b string) string {
    if cond {
        return a
    }
    return b
}
</code></pre>"#,
        r#"<p>第二种写法在需要「在表达式位置做选择」时很实用，而且它是可测试的。Go 社区普遍接受这种「多写几行换可读性」的取舍。</p>"#,
        r#"<p>控制流这一章的关键词是<b>克制</b>：一种循环、不穿透的 switch、没有三元。少几种写法，就少几种读代码时的判断成本。下一章看容器——切片和映射是 Go 里最重要的两种数据结构。</p>"#,
    ],
};

pub const ZH_COLLECTIONS: Article = Article {
    chapter_id: "collections",
    lang: "zh",
    title: "数组、切片与映射",
    paragraphs: &[
        r#"<p>Go 有三种「一组东西」：数组、切片、映射。日常写代码几乎只用后两种——数组因为长度是类型的一部分，用途很窄。理解切片底层的三要素（指针、长度、容量），是避免一整类诡异 bug 的关键。</p>"#,
        r#"<h3>数组：长度是类型的一部分</h3>"#,
        r#"<p><code class="tp">[3]int</code> 和 <code class="tp">[4]int</code> 是<b>不同的类型</b>，不能互相赋值。数组是值类型：赋值和传参都会<b>复制整个数组</b>。长度必须在编译期确定。这三个特性组合起来，让数组在 Go 里更像「固定大小的值」，而不是「容器」。</p>"#,
        r#"<pre><code>var a [3]int
a[0] = 10
fmt.Println(a)          // [10 0 0]

b := [3]int{1, 2, 3}
c := [...]int{1, 2, 3}  // 让编译器数长度
fmt.Println(b == c)     // true —— 数组可以比较

d := b                  // 复制
d[0] = 99
fmt.Println(b[0], d[0]) // 1 99
</code></pre>"#,
        r#"<p>最后两行说明了值语义：<code class="tp">d := b</code> 复制了整个数组，改 <code class="tp">d</code> 不影响 <code class="tp">b</code>。这和大多少语言里「数组是引用」的直觉相反，值得亲手试一次。</p>"#,
        r#"<h3>切片：数组的窗口</h3>"#,
        r#"<p>切片由三部分组成：指向底层数组的<b>指针</b>、当前<b>长度</b>、到数组末尾的<b>容量</b>。<code class="tp">len()</code> 和 <code class="tp">cap()</code> 分别返回后两者。切片本身是值类型（复制的是这三要素），但它指向的底层数组是共享的。</p>"#,
        r#"<pre><code>s := []int{10, 20, 30, 40, 50}
fmt.Println(len(s), cap(s))    // 5 5

t := s[1:3]                    // 左闭右开
fmt.Println(t)                 // [20 30]
fmt.Println(len(t), cap(t))    // 2 4  ← 容量到原数组末尾

t[0] = 99
fmt.Println(s)                 // [10 99 30 40 50]  ← 原切片也变了
</code></pre>"#,
        r#"<p>最后两行是切片最容易咬人的地方：<code class="tp">s[1:3]</code> 没有复制数据，它只是开了一个窗口。改窗口里的元素，原切片看得见。<code class="tp">cap(t)</code> 是 4 而不是 2，因为从下标 1 到底层数组末尾还有 4 个位置。</p>"#,
        r#"<h3>append 与扩容</h3>"#,
        r#"<p><code class="tp">append</code> 在切片末尾加元素。如果容量够，它直接在原数组上写；如果不够，它<b>分配一个新数组</b>、复制旧数据、返回新切片。这个「有时共享、有时不共享」的行为，是最隐蔽的 bug 来源之一。</p>"#,
        r#"<pre><code>a := make([]int, 2, 4)     // 长度 2，容量 4
a[0], a[1] = 1, 2

b := append(a, 3)          // 容量够，共享底层数组
b[0] = 99
fmt.Println(a[0])          // 99 —— 被改了！

c := make([]int, 2, 2)     // 容量刚好
c[0], c[1] = 1, 2
d := append(c, 3)          // 容量不够，新数组
d[0] = 99
fmt.Println(c[0])          // 1 —— 没被改
</code></pre>"#,
        r#"<p>规避的办法很简单：如果你需要一份独立的切片，用 <code class="tp">slices.Clone(s)</code> 或 <code class="tp">append([]int(nil), s...)</code> 显式复制。别依赖 <code class="tp">append</code> 的扩容行为。</p>"#,
        r#"<h3>nil 切片是合法的</h3>"#,
        r#"<p>零值切片是 <code class="kw">nil</code>，长度和容量都是 0。它可以被 <code class="kw">range</code>、可以 <code class="tp">append</code>、可以 <code class="tp">len()</code>，行为和一个空切片几乎一样。所以 Go 里很少需要「先初始化一个空切片」——直接 <code class="kw">var s []int</code> 就够了。</p>"#,
        r#"<pre><code>var s []int
fmt.Println(s == nil, len(s))   // true 0

s = append(s, 1)                // 完全合法
fmt.Println(s)                  // [1]

for _, v := range s {
    fmt.Println(v)
}
</code></pre>"#,
        r#"<p>唯一的区别在 JSON 序列化：<code class="kw">nil</code> 切片编码成 <code class="tp">null</code>，空切片编码成 <code class="tp">[]</code>。如果你的 API 消费者期望数组，记得用 <code class="tp">make([]int, 0)</code> 初始化。</p>"#,
        r#"<h3>映射</h3>"#,
        r#"<p>映射是哈希表，用 <code class="tp">map[K]V</code> 声明。键必须可比较（数字、字符串、指针、结构体），切片和映射不能做键。读取不存在的键返回<b>值类型的零值</b>，不报错——所以要用「逗号 ok」形式判断存在性。</p>"#,
        r#"<pre><code>stock := map[string]int{"铁": 12, "木": 30}

fmt.Println(stock["铁"])        // 12
fmt.Println(stock["金"])        // 0  ← 零值，不报错

v, ok := stock["金"]
fmt.Println(v, ok)              // 0 false

stock["石"] = 5                 // 新增
delete(stock, "木")             // 删除
fmt.Println(len(stock))         // 2
</code></pre>"#,
        r#"<p>映射必须用 <code class="tp">make</code> 或字面量初始化才能写入。声明一个 <code class="kw">nil</code> 映射然后赋值会 panic——这是 Go 里少数会在运行时炸掉的操作，务必注意。</p>"#,
        r#"<pre><code>var m map[string]int
// m["a"] = 1        // panic: assignment to entry in nil map

m = make(map[string]int)
m["a"] = 1           // 正常
</code></pre>"#,
        r#"<p>读取 <code class="kw">nil</code> 映射是安全的（返回零值），只有写入会 panic。所以「声明但没初始化」的映射在只读路径上不会暴露问题，直到某天有人往里写——这类 bug 往往在测试覆盖不到的路径上才出现。</p>"#,
        r#"<h3>映射不是并发安全的</h3>"#,
        r#"<p>多个 goroutine 同时读写同一个映射会直接崩溃（运行时会检测并报 <code class="tp">concurrent map writes</code>）。要并发访问，用 <code class="tp">sync.RWMutex</code> 保护，或者用 <code class="tp">sync.Map</code>（适合读多写少、键集合稳定的场景）。</p>"#,
        r#"<pre><code>var (
    mu    sync.RWMutex
    cache = map[string]int{}
)

mu.Lock()
cache["k"] = 1
mu.Unlock()

mu.RLock()
v := cache["k"]
mu.RUnlock()
</code></pre>"#,
        r#"<p>不要因为「可能并发」就无脑加锁——锁本身有成本，而且会掩盖设计问题。先想清楚这块数据到底被谁访问，再决定同步策略。</p>"#,
        r#"<h3>遍历顺序与常用操作</h3>"#,
        r#"<p>映射遍历顺序是随机的。需要有序时，取键、排序、再按序取值。Go 1.21 起 <code class="tp">slices</code> 和 <code class="tp">maps</code> 包提供了大量泛型工具，很多手写循环可以省掉。</p>"#,
        r#"<pre><code>m := map[string]int{"b": 2, "a": 1, "c": 3}

keys := make([]string, 0, len(m))
for k := range m {
    keys = append(keys, k)
}
slices.Sort(keys)

for _, k := range keys {
    fmt.Println(k, m[k])       // a 1 / b 2 / c 3
}
</code></pre>"#,
        r#"<p><code class="tp">make([]string, 0, len(m))</code> 预先分配了容量，避免 <code class="tp">append</code> 过程中反复扩容。这个习惯在处理大量数据时能明显减少分配次数。</p>"#,
        r#"<p>选容器的口诀：固定长度、值语义 → 数组（很少用）；绝大多数「列表」→ 切片；按键查找 → 映射。记住切片的三要素和 <code class="tp">append</code> 的扩容规则，容器这一块就不会再有意外。下一章看函数——Go 的多返回值是它最独特的语法之一。</p>"#,
    ],
};

pub const ZH_FUNCTIONS: Article = Article {
    chapter_id: "functions",
    lang: "zh",
    title: "函数、方法与多返回值",
    paragraphs: &[
        r#"<p>Go 的函数有几个别处少见的特点：可以有<b>多个返回值</b>、可以有<b>命名返回值</b>、函数是<b>一等值</b>、而且可以为类型定义<b>方法</b>。这些设计共同支撑了 Go 最核心的错误处理风格——把错误当成一个普通返回值。</p>"#,
        r#"<h3>基本形态</h3>"#,
        r#"<p>参数和返回值都要写类型，相同类型的相邻参数可以合并声明。函数体必须用花括号，且左花括号不能换行。</p>"#,
        r#"<pre><code>func add(a, b int) int {
    return a + b
}

func greet(name string) string {
    return "你好，" + name
}

fmt.Println(add(2, 3), greet("Ferris"))
</code></pre>"#,
        r#"<p><code class="tp">a, b int</code> 表示两个参数都是 <code class="tp">int</code>，不是「a 是 int，b 是别的」。这个简写很常用，但初读时容易误解。</p>"#,
        r#"<h3>多返回值</h3>"#,
        r#"<p>Go 的函数可以返回任意多个值。这不是语法糖，而是语言的核心设计：错误处理靠它、<code class="tp">map</code> 的存在性检查靠它、类型断言靠它。调用方用多重赋值接收。</p>"#,
        r#"<pre><code>func divmod(a, b int) (int, int) {
    return a / b, a % b
}

q, r := divmod(7, 2)
fmt.Println(q, r)              // 3 1

// 只要一个值时用 _ 丢弃
q2, _ := divmod(9, 3)
fmt.Println(q2)                // 3
</code></pre>"#,
        r#"<p>返回值类型写在参数括号之后。多个返回值要加括号：<code class="tp">(int, int)</code>。单个返回值不需要括号。<code class="tp">_</code> 是空白标识符，用来显式丢弃不需要的值——Go 不允许「声明了不用」，但 <code class="tp">_</code> 不算声明。</p>"#,
        r#"<h3>命名返回值</h3>"#,
        r#"<p>可以给返回值起名字，它们会在函数开始时被初始化为零值，并且可以被 <code class="kw">return</code> 直接返回。好处是文档性更强；坏处是容易让人误以为可以省略 <code class="kw">return</code> 的值而失去可读性。</p>"#,
        r#"<pre><code>func stats(nums []int) (sum int, count int) {
    for _, n := range nums {
        sum += n
        count++
    }
    return                  // 裸返回：返回当前的 sum 和 count
}

s, c := stats([]int{1, 2, 3})
fmt.Println(s, c)           // 6 3
</code></pre>"#,
        r#"<p>裸 <code class="kw">return</code> 只适合很短、很简单的函数。在超过十几行的函数里，它会迫使读者往上翻去找返回值叫什么。多数团队的约定是：命名返回值用于文档，但显式写出 <code class="kw">return sum, count</code>。</p>"#,
        r#"<h3>函数是一等值</h3>"#,
        r#"<p>函数可以赋给变量、作为参数、作为返回值。类型写作 <code class="tp">func(int) int</code>。这让「策略模式」不需要接口和结构体，一个函数参数就够了。</p>"#,
        r#"<pre><code>func apply(nums []int, f func(int) int) []int {
    out := make([]int, len(nums))
    for i, n := range nums {
        out[i] = f(n)
    }
    return out
}

double := func(n int) int { return n * 2 }
fmt.Println(apply([]int{1, 2, 3}, double))   // [2 4 6]
fmt.Println(apply([]int{1, 2, 3}, func(n int) int { return n * n }))
// [1 4 9]
</code></pre>"#,
        r#"<p>匿名函数可以立即调用，也可以闭包捕获外部变量。Go 的闭包捕获的是<b>变量</b>而不是值，所以在循环里创建闭包要小心——这和前面 <code class="kw">range</code> 变量复用的是同一个问题。</p>"#,
        r#"<h3>可变参数</h3>"#,
        r#"<p>最后一个参数写成 <code class="tp">...T</code> 就变成可变参数，函数内部它就是一个 <code class="tp">[]T</code>。调用时可以传零个、一个或多个值，也可以传一个切片并加 <code class="tp">...</code> 展开。</p>"#,
        r#"<pre><code>func sum(nums ...int) int {
    total := 0
    for _, n := range nums {
        total += n
    }
    return total
}

fmt.Println(sum())              // 0
fmt.Println(sum(1, 2, 3))       // 6

xs := []int{4, 5}
fmt.Println(sum(xs...))         // 9
</code></pre>"#,
        r#"<p>一个函数只能有一个可变参数，而且必须在最后。标准库里 <code class="tp">fmt.Println</code> 就是 <code class="tp">func(a ...any)</code>，所以它能接受任意类型任意数量的参数。</p>"#,
        r#"<h3>方法与接收者</h3>"#,
        r#"<p>Go 没有类，但可以给任意<b>同一包内定义的类型</b>加方法。方法就是带「接收者」的函数，接收者写在 <code class="kw">func</code> 和名字之间。接收者可以是值，也可以是指针。</p>"#,
        r#"<pre><code>type Counter struct {
    n int
}

func (c Counter) Value() int { return c.n }      // 值接收者：拿到副本

func (c *Counter) Inc() { c.n++ }                // 指针接收者：能改

c := Counter{}
c.Inc()
c.Inc()
fmt.Println(c.Value())          // 2
</code></pre>"#,
        r#"<p>选择哪种接收者？需要修改状态、或结构体较大（避免复制）→ 指针；只读且结构体小 → 值。但同一个类型的方法集最好<b>统一</b>，否则接口实现会变得难以预测——这是 Go 里最常见的设计失误之一。</p>"#,
        r#"<h3>defer：把清理推迟到返回</h3>"#,
        r#"<p><code class="kw">defer</code> 把一次调用推迟到函数返回时执行，多个 <code class="kw">defer</code> 按<b>后进先出</b>顺序运行。它是 Go 里替代 <code class="kw">try/finally</code> 的机制，用于关闭文件、释放锁、记录耗时。</p>"#,
        r#"<pre><code>func read(path string) (string, error) {
    f, err := os.Open(path)
    if err != nil {
        return "", err
    }
    defer f.Close()             // 函数返回时一定执行

    data, err := io.ReadAll(f)
    return string(data), err
}
</code></pre>"#,
        r#"<p><code class="kw">defer</code> 的参数在<b>声明时</b>求值，而不是执行时。所以 <code class="tp">defer fmt.Println(i)</code> 打印的是当时的值。要延迟求值，用闭包：<code class="tp">defer func() { fmt.Println(i) }()</code>。</p>"#,
        r#"<p>函数是 Go 里最基本的复用单位，而多返回值 + <code class="kw">defer</code> 这两个特性，正好构成了错误处理和资源管理的完整方案。下一章看结构体与接口——Go 的「面向对象」长什么样。</p>"#,
    ],
};

pub const ZH_STRUCTS: Article = Article {
    chapter_id: "structs",
    lang: "zh",
    title: "结构体、指针与接口",
    paragraphs: &[
        r#"<p>Go 没有类，也没有继承。它用<b>结构体</b>装数据，用<b>方法</b>给数据加行为，用<b>接口</b>表达抽象，用<b>组合</b>替代继承。这套组合比传统 OOP 简单得多，而且它在编译期就解决了「谁实现了什么」的问题。</p>"#,
        r#"<h3>定义与初始化</h3>"#,
        r#"<p>结构体用 <code class="kw">type</code> 加 <code class="kw">struct</code> 定义。字段名首字母大写表示<b>导出</b>（包外可见），小写表示包内私有。这个规则适用于所有标识符——Go 没有 <code class="kw">public</code> 关键字。</p>"#,
        r#"<pre><code>type Guardian struct {
    Name  string
    Power int
    alive bool        // 包内私有
}

g := Guardian{Name: "Ferris", Power: 42}
fmt.Println(g.Name)             // Ferris
fmt.Printf("%+v\n", g)          // {Name:Ferris Power:42 alive:false}
</code></pre>"#,
        r#"<p>初始化有几种写法：按字段名（推荐，加字段不会破坏）、按位置（脆弱，字段顺序一变就错）、以及 <code class="kw">new(Guardian)</code>（返回指针，字段全是零值）。日常请用按字段名的写法。</p>"#,
        r#"<h3>指针：什么时候用 *</h3>"#,
        r#"<p>结构体是值类型，赋值和传参都会复制。想让函数修改原对象、或者结构体很大不想复制，就用指针。<code class="tp">&amp;g</code> 取地址，<code class="tp">*p</code> 解引用。Go 会自动解引用，所以 <code class="tp">p.Name</code> 和 <code class="tp">(*p).Name</code> 等价。</p>"#,
        r#"<pre><code>func boost(g *Guardian) {
    g.Power *= 2          // 自动解引用，不用写 (*g).Power
}

g := Guardian{Name: "Ferris", Power: 21}
boost(&amp;g)
fmt.Println(g.Power)      // 42

func noop(g Guardian) {
    g.Power = 0           // 改的是副本
}
noop(g)
fmt.Println(g.Power)      // 42 —— 没变
</code></pre>"#,
        r#"<p>注意 <code class="kw">nil</code> 指针解引用会 panic，而且 Go <b>没有</b>空安全机制。所有返回指针的函数都可能返回 <code class="kw">nil</code>，调用方必须自己检查。这是 Go 里最常见的运行时崩溃来源。</p>"#,
        r#"<h3>嵌入：组合而不是继承</h3>"#,
        r#"<p>结构体可以嵌入另一个类型（不带字段名），被嵌入类型的字段和方法会被<b>提升</b>到外层。这看起来像继承，但本质是组合：外层结构体拥有一个内层实例，只是访问时可以省略中间那层。</p>"#,
        r#"<pre><code>type Entity struct {
    Name string
}

func (e Entity) Describe() string {
    return "实体 " + e.Name
}

type Monster struct {
    Entity              // 嵌入，没有字段名
    HP     int
}

m := Monster{Entity: Entity{Name: "史莱姆"}, HP: 20}
fmt.Println(m.Name)          // 提升的字段
fmt.Println(m.Describe())    // 提升的方法
</code></pre>"#,
        r#"<p>提升是「语法糖」而不是「继承」：<code class="tp">m.Name</code> 实际访问的是 <code class="tp">m.Entity.Name</code>。如果外层定义同名字段或方法，会<b>遮蔽</b>内层的，但内层依然存在，可以通过 <code class="tp">m.Entity.Name</code> 访问。</p>"#,
        r#"<h3>接口：隐式实现</h3>"#,
        r#"<p>Go 的接口是方法集合。一个类型只要<b>拥有</b>接口要求的全部方法，就自动实现了它——不需要写 <code class="kw">implements</code>。这叫结构化类型，它让接口可以被事后定义：你先写类型，后来发现几个类型有共同行为，再抽一个接口出来，不用改任何已有代码。</p>"#,
        r#"<pre><code>type Speaker interface {
    Speak() string
}

type Crab struct{ Name string }
func (c Crab) Speak() string { return "咔哒" }

type Bot struct{ ID int }
func (b Bot) Speak() string { return "哔" }

func announce(s Speaker) {
    fmt.Println(s.Speak())
}

announce(Crab{Name: "Ferris"})   // 咔哒
announce(Bot{ID: 7})             // 哔
</code></pre>"#,
        r#"<p><code class="tp">Crab</code> 和 <code class="tp">Bot</code> 都没有声明自己实现 <code class="tp">Speaker</code>，编译器自动确认了这一点。这是 Go 最优雅的设计之一，也是它和 Java/C# 最大的区别。</p>"#,
        r#"<h3>小接口，组合成大接口</h3>"#,
        r#"<p>Go 社区的名言是「接口越小越好」。标准库里的 <code class="tp">io.Reader</code> 只有一个方法，<code class="tp">io.Writer</code> 只有一个，<code class="tp">fmt.Stringer</code> 只有一个。小接口容易实现、容易组合、也容易 mock。需要更大的能力时，用嵌入把几个小接口拼起来。</p>"#,
        r#"<pre><code>type Reader interface {
    Read(p []byte) (n int, err error)
}

type Writer interface {
    Write(p []byte) (n int, err error)
}

type ReadWriter interface {
    Reader
    Writer
}
</code></pre>"#,
        r#"<p>这也是为什么「按需定义接口」在 Go 里很常见：<b>使用方</b>定义它需要什么，而不是<b>实现方</b>声明它提供什么。一个函数只需要 <code class="tp">Read</code>，就只接受 <code class="tp">io.Reader</code>，而不是某个具体类型。</p>"#,
        r#"<h3>空接口与类型断言</h3>"#,
        r#"<p><code class="tp">interface{}</code>（或 <code class="tp">any</code>）没有任何方法，所以<b>所有类型</b>都实现了它。它用来装「任意值」，代价是取出来时必须断言类型。</p>"#,
        r#"<pre><code>var v any = 42

n, ok := v.(int)
fmt.Println(n, ok)          // 42 true

s, ok := v.(string)
fmt.Println(s, ok)          // "" false

switch x := v.(type) {
case int:
    fmt.Println("整数", x)
case string:
    fmt.Println("字符串", x)
default:
    fmt.Println("其他")
}
</code></pre>"#,
        r#"<p>单值形式的类型断言 <code class="tp">v.(int)</code> 在失败时会 panic；双值形式 <code class="tp">v, ok := v.(int)</code> 不会。几乎永远该用双值形式。<code class="kw">switch x := v.(type)</code> 是类型分支，是处理 <code class="tp">any</code> 最干净的写法。</p>"#,
        r#"<h3>指针接收者与接口的陷阱</h3>"#,
        r#"<p>如果方法用的是<b>指针接收者</b>，那么只有 <code class="tp">*T</code> 实现了接口，<code class="tp">T</code> 没有。把 <code class="tp">T</code> 的值传给需要该接口的函数会编译失败。这个错误信息往往让人困惑，但原因很直接：值不可寻址时，编译器无法取它的地址。</p>"#,
        r#"<pre><code>type Counter struct{ n int }

func (c *Counter) Inc() { c.n++ }

type Incer interface{ Inc() }

var _ Incer = &amp;Counter{}   // 可以
// var _ Incer = Counter{}  // 编译错误

var _ Incer = &amp;Counter{}   // 编译期断言：*Counter 实现了 Incer
</code></pre>"#,
        r#"<p><code class="tp">var _ Incer = (*Counter)(nil)</code> 这种写法叫「编译期接口断言」，用来在代码里固定「这个类型必须实现这个接口」。它没有运行时成本，但能在重构时立刻报错。</p>"#,
        r#"<p>结构体装数据、方法加行为、接口表达抽象、嵌入做组合——这四件事构成了 Go 的全部「面向对象」。它比继承体系简单，也比它更难写错。下一章看错误处理，那是 Go 最有争议也最有特色的部分。</p>"#,
    ],
};

pub const ZH_ERRORS: Article = Article {
    chapter_id: "errors",
    lang: "zh",
    title: "错误处理：error、panic 与恢复",
    paragraphs: &[
        r#"<p>Go 没有异常。错误是一个普通的<b>返回值</b>，类型是内置接口 <code class="tp">error</code>。这意味着每个可能失败的调用都必须在代码里显式处理——编译器不会替你决定，也不会让错误悄悄穿过。这种设计被很多人嫌啰嗦，但它是 Go 代码可靠性高的主要原因之一。</p>"#,
        r#"<h3>error 就是一个接口</h3>"#,
        r#"<p><code class="tp">error</code> 的定义只有一行：<code class="tp">type error interface { Error() string }</code>。任何实现了 <code class="tp">Error() string</code> 的类型都是错误。约定是：错误值作为<b>最后一个</b>返回值，成功时为 <code class="kw">nil</code>。</p>"#,
        r#"<pre><code>func divmod(a, b int) (int, int, error) {
    if b == 0 {
        return 0, 0, errors.New("除数不能为零")
    }
    return a / b, a % b, nil
}

q, r, err := divmod(7, 0)
if err != nil {
    fmt.Println("出错:", err)     // 出错: 除数不能为零
    return
}
fmt.Println(q, r)
</code></pre>"#,
        r#"<p><code class="kw">if err != nil</code> 这一行会在 Go 代码里出现无数次。它不是样板代码，而是<b>决策点</b>：这里要不要返回？要不要重试？要不要降级？把它当成噪音的人，写出的代码往往在出问题时毫无线索。</p>"#,
        r#"<h3>创建与包装错误</h3>"#,
        r#"<p><code class="tp">errors.New</code> 创建简单错误，<code class="tp">fmt.Errorf</code> 带格式化。<code class="tp">%w</code> 动词会<b>包装</b>原错误，保留它以便后续用 <code class="tp">errors.Is</code> / <code class="tp">errors.As</code> 检查。<code class="tp">%v</code> 只是把文字拼进去，链条就断了。</p>"#,
        r#"<pre><code>base := errors.New("连接失败")

wrapped := fmt.Errorf("读取配置时: %w", base)
fmt.Println(errors.Is(wrapped, base))    // true

plain := fmt.Errorf("读取配置时: %v", base)
fmt.Println(errors.Is(plain, base))      // false
</code></pre>"#,
        r#"<p>这个区别至关重要。用 <code class="tp">%w</code>，上层可以用 <code class="tp">errors.Is</code> 判断「是不是这个原因」，从而决定重试还是放弃；用 <code class="tp">%v</code>，错误变成一段字符串，除了打印什么也做不了。</p>"#,
        r#"<h3>哨兵错误与自定义错误</h3>"#,
        r#"<p>「哨兵错误」是包级导出的错误值，调用方用 <code class="tp">errors.Is</code> 比较。<code class="tp">io.EOF</code>、<code class="tp">sql.ErrNoRows</code> 都是。需要携带更多信息时，定义自己的错误类型。</p>"#,
        r#"<pre><code>var ErrNotFound = errors.New("未找到")

type ValidationError struct {
    Field string
    Msg   string
}

func (e *ValidationError) Error() string {
    return e.Field + ": " + e.Msg
}

func find(id int) error {
    if id &lt;= 0 {
        return &amp;ValidationError{Field: "id", Msg: "必须为正"}
    }
    return ErrNotFound
}

err := find(-1)
var ve *ValidationError
if errors.As(err, &amp;ve) {
    fmt.Println("字段错误:", ve.Field)   // 字段错误: id
}
</code></pre>"#,
        r#"<p><code class="tp">errors.As</code> 沿包装链查找<b>特定类型</b>并把值赋给你的变量；<code class="tp">errors.Is</code> 沿链比较<b>特定值</b>。两者都支持多层包装，这是 Go 1.13 引入错误包装后最重要的能力。</p>"#,
        r#"<h3>panic 不是异常</h3>"#,
        r#"<p><code class="kw">panic</code> 会立刻中止当前 goroutine 的正常流程，开始展开栈，执行所有已注册的 <code class="kw">defer</code>，然后让程序崩溃。<code class="kw">recover</code> 只能在 <code class="kw">defer</code> 里调用，用来接住 panic 并恢复执行。</p>"#,
        r#"<pre><code>func safeDiv(a, b int) (result int, err error) {
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("恢复自 panic: %v", r)
        }
    }()
    return a / b, nil            // b 为 0 时 panic
}

res, err := safeDiv(1, 0)
fmt.Println(res, err)            // 0 恢复自 panic: runtime error: integer divide by zero
</code></pre>"#,
        r#"<p>注意 <code class="kw">recover</code> 必须直接在 <code class="kw">defer</code> 的函数里调用，间接调用无效。而且用命名返回值 <code class="tp">err</code> 才能在 <code class="kw">defer</code> 里修改返回值——这是命名返回值少数真正必要的场景。</p>"#,
        r#"<h3>什么时候该 panic</h3>"#,
        r#"<p>规则很简单：<b>可预期的失败用 error，不可恢复的编程错误用 panic</b>。文件不存在、网络超时、输入非法——都是 error。数组越界、<code class="kw">nil</code> 解引用、不可能到达的分支——可以是 panic。库代码几乎不该 panic，因为它把「怎么处理」的决定权从调用方手里抢走了。</p>"#,
        r#"<pre><code>// 库函数：返回 error
func Parse(s string) (Config, error) {
    if s == "" {
        return Config{}, errors.New("空输入")
    }
    // ...
}

// 初始化阶段：可以 panic
func MustParse(s string) Config {
    c, err := Parse(s)
    if err != nil {
        panic(err)               // 配置错误就该在启动时炸掉
    }
    return c
}
</code></pre>"#,
        r#"<p><code class="tp">MustXxx</code> 是 Go 的惯用命名：它表示「失败就 panic」，用于包级变量的初始化。标准库的 <code class="tp">regexp.MustCompile</code>、<code class="tp">template.Must</code> 都是这个模式。它让「启动时就该发现的问题」不会拖到运行时。</p>"#,
        r#"<h3>错误的上下文</h3>"#,
        r#"<p>好的错误消息应该回答三个问题：<b>发生了什么</b>、<b>在哪发生的</b>、<b>下一步能做什么</b>。「open failed」不合格；「读取配置 /etc/app.yaml 失败: 权限不足（需要 root）」合格。</p>"#,
        r#"<pre><code>f, err := os.Open(path)
if err != nil {
    return fmt.Errorf("打开配置文件 %q: %w", path, err)
}
</code></pre>"#,
        r#"<p>注意每层只加<b>自己知道</b>的信息。底层已经说了「权限不足」，上层就不该重复，只需要补充「在做什么」。层层重复同样的文字，会让最终的错误消息长得无法阅读。</p>"#,
        r#"<p>错误处理是 Go 最被误解的部分。它不是「语言没有异常所以只能这样」，而是一个明确的设计选择：让失败路径和成功路径一样显式、一样可读、一样被测试。下一章看并发——Go 真正的主场。</p>"#,
    ],
};

pub const ZH_CONCURRENCY: Article = Article {
    chapter_id: "concurrency",
    lang: "zh",
    title: "并发：goroutine、channel 与同步",
    paragraphs: &[
        r#"<p>并发是 Go 存在的理由之一。它没有把线程暴露给你，而是提供了 <b>goroutine</b>——一个由运行时调度的轻量执行单元，初始栈只有几 KB，可以同时存在几十万个。配合 <b>channel</b>，它把「通信」变成语言层面的原语，而不是一堆锁和条件变量。</p>"#,
        r#"<h3>go 关键字</h3>"#,
        r#"<p>在函数调用前加 <code class="kw">go</code>，它就在新的 goroutine 里运行，调用方立刻继续。goroutine 没有返回值，也没有 ID，不能被外部取消或等待——这些都得靠 channel 或 <code class="tp">sync</code> 包自己实现。</p>"#,
        r#"<pre><code>func work(n int) {
    fmt.Println("任务", n)
}

go work(1)               // 不等待，立刻继续
time.Sleep(10 * time.Millisecond)
fmt.Println("主函数结束")
</code></pre>"#,
        r#"<p>这里的 <code class="kw">Sleep</code> 是为了让 <code class="tp">work</code> 有机会跑完——<b>这是坏示范</b>。主函数返回时，所有还在运行的 goroutine 会被直接终止，不会等待。真实代码必须用 <code class="tp">sync.WaitGroup</code> 或 channel 来同步。</p>"#,
        r#"<h3>WaitGroup：等待一组任务</h3>"#,
        r#"<p><code class="tp">sync.WaitGroup</code> 是一个计数器：<code class="tp">Add(n)</code> 增加，<code class="tp">Done()</code> 减少，<code class="tp">Wait()</code> 阻塞到归零。三个方法配合起来，就是「等所有任务完成」的标准写法。</p>"#,
        r#"<pre><code>var wg sync.WaitGroup

for i := 0; i &lt; 3; i++ {
    wg.Add(1)
    go func(n int) {
        defer wg.Done()
        fmt.Println("任务", n)
    }(i)
}

wg.Wait()
fmt.Println("全部完成")
</code></pre>"#,
        r#"<p>注意 <code class="tp">i</code> 是作为参数传进去的，不是闭包捕获。Go 1.22 之前捕获会得到同一个变量，所有 goroutine 都打印 3；1.22 起每轮新建变量，捕获也安全了。但显式传参永远是最清楚的做法。</p>"#,
        r#"<h3>channel：goroutine 之间的管道</h3>"#,
        r#"<p>channel 用 <code class="tp">make(chan T)</code> 创建，<code class="tp">&lt;-</code> 发送和接收。默认是<b>无缓冲</b>的：发送会阻塞直到有人接收，接收会阻塞直到有人发送。这个「同步交接」的语义，让 channel 天然适合做协调。</p>"#,
        r#"<pre><code>ch := make(chan int)

go func() {
    ch &lt;- 42             // 阻塞，直到有人接收
}()

v := &lt;-ch                // 接收
fmt.Println(v)           // 42
</code></pre>"#,
        r#"<p>方向可以标注：<code class="tp">chan&lt;- int</code> 只能发送，<code class="tp">&lt;-chan int</code> 只能接收。函数签名里标注方向是好习惯，它让「谁负责发、谁负责收」在类型上就写清楚了。</p>"#,
        r#"<h3>缓冲与关闭</h3>"#,
        r#"<p><code class="tp">make(chan int, 3)</code> 创建容量为 3 的缓冲通道：前三次发送不会阻塞。<code class="kw">close(ch)</code> 表示「不会再有值了」，接收方用 <code class="tp">v, ok := &lt;-ch</code> 判断通道是否已关闭。</p>"#,
        r#"<pre><code>ch := make(chan int, 3)
ch &lt;- 1
ch &lt;- 2
close(ch)

for v := range ch {      // range 会在关闭后自动结束
    fmt.Println(v)       // 1 2
}

v, ok := &lt;-ch
fmt.Println(v, ok)       // 0 false —— 已关闭
</code></pre>"#,
        r#"<p>规则要记牢：<b>只有发送方该关闭通道</b>，接收方关闭会导致 panic；向已关闭的通道发送也会 panic；重复关闭同样 panic。关闭不是「清理」，而是「我保证不再发了」这个语义声明。</p>"#,
        r#"<h3>select：多路等待</h3>"#,
        r#"<p><code class="kw">select</code> 同时等待多个 channel 操作，哪个先就绪就走哪个。它是 Go 并发的调度中心：超时、取消、多路复用都靠它。</p>"#,
        r#"<pre><code>select {
case v := &lt;-ch1:
    fmt.Println("收到", v)
case ch2 &lt;- 42:
    fmt.Println("发出去了")
case &lt;-time.After(time.Second):
    fmt.Println("超时")
default:
    fmt.Println("都没就绪")
}
</code></pre>"#,
        r#"<p><code class="kw">default</code> 让 <code class="kw">select</code> 变成非阻塞：没有任何 case 就绪时立刻走 <code class="kw">default</code>。没有 <code class="kw">default</code> 时它会一直阻塞。<code class="tp">time.After</code> 返回一个到点才发值的 channel，是实现超时的标准手法。</p>"#,
        r#"<h3>用 channel 传递所有权</h3>"#,
        r#"<p>Go 的格言是：「不要通过共享内存来通信，而要通过通信来共享内存。」意思是把数据<b>交给</b>另一个 goroutine，而不是让两边同时读写同一块内存。前者只需要一个 channel，后者需要锁。</p>"#,
        r#"<pre><code>func producer(out chan&lt;- int) {
    for i := 1; i &lt;= 3; i++ {
        out &lt;- i
    }
    close(out)
}

func main() {
    ch := make(chan int)
    go producer(ch)
    for v := range ch {
        fmt.Println(v)       // 1 2 3
    }
}
</code></pre>"#,
        r#"<p>这个模式里没有一把锁。生产者写完就关闭，消费者 <code class="kw">range</code> 到关闭为止。数据的所有权从生产者转移到消费者，同一时刻只有一方在访问它。</p>"#,
        r#"<h3>sync.Mutex 与竞态</h3>"#,
        r#"<p>有些状态天生需要共享——计数器、缓存、连接池。这时用 <code class="tp">sync.Mutex</code> 保护它。<code class="kw">go test -race</code> 能在测试时检测数据竞态，是 Go 工具链里最有价值的工具之一。</p>"#,
        r#"<pre><code>type Counter struct {
    mu sync.Mutex
    n  int
}

func (c *Counter) Inc() {
    c.mu.Lock()
    defer c.mu.Unlock()
    c.n++
}

func (c *Counter) Value() int {
    c.mu.Lock()
    defer c.mu.Unlock()
    return c.n
}
</code></pre>"#,
        r#"<p><code class="kw">defer</code> 解锁是必须的：任何提前 <code class="kw">return</code> 或 panic 都会导致锁永远不释放，后续所有 goroutine 全部卡死。把 <code class="kw">Lock</code> 和 <code class="kw">defer Unlock</code> 写在一起，是唯一可靠的写法。</p>"#,
        r#"<h3>context：取消与超时</h3>"#,
        r#"<p><code class="tp">context.Context</code> 是跨 goroutine 传递「取消信号、超时、请求范围的值」的标准机制。它通常是函数的第一个参数，命名为 <code class="tp">ctx</code>。下游所有阻塞操作都应该接受它。</p>"#,
        r#"<pre><code>ctx, cancel := context.WithTimeout(context.Background(), 2*time.Second)
defer cancel()

select {
case res := &lt;-doWork(ctx):
    fmt.Println("完成", res)
case &lt;-ctx.Done():
    fmt.Println("超时或被取消:", ctx.Err())
}
</code></pre>"#,
        r#"<p><code class="kw">defer cancel()</code> 不是可选的：即使超时先到，也必须调用 cancel 来释放 context 关联的定时器和子节点，否则会造成 goroutine 泄漏。静态检查工具 <code class="tp">go vet</code> 会专门提醒这一点。</p>"#,
        r#"<h3>goroutine 泄漏</h3>"#,
        r#"<p>goroutine 很便宜，但不是免费的。一个永远阻塞在 <code class="tp">ch &lt;- v</code> 或 <code class="tp">&lt;-ch</code> 上的 goroutine 会一直占着内存和栈，永远不会被回收。这就是泄漏——它不会报错，只会让内存曲线缓慢上升。</p>"#,
        r#"<pre><code>// 泄漏：没人接收，发送方永远阻塞
func leak() {
    ch := make(chan int)
    go func() { ch &lt;- 1 }()      // 永远卡在这里
}

// 正确：用带缓冲的通道或 select + ctx
func safe(ctx context.Context) {
    ch := make(chan int, 1)      // 缓冲 1，发送不会阻塞
    go func() { ch &lt;- 1 }()
    select {
    case &lt;-ch:
    case &lt;-ctx.Done():
    }
}
</code></pre>"#,
        r#"<p>每一个 <code class="kw">go</code> 关键字都该能回答一个问题：<b>这个 goroutine 什么时候结束</b>？答不上来，它就是泄漏的候选。生产环境可以用 <code class="tp">runtime.NumGoroutine()</code> 或 pprof 监控数量。</p>"#,
        r#"<p>并发到这里就讲完了。核心只有三句话：用 <code class="kw">go</code> 启动、用 channel 交接数据、用 context 传递取消。剩下的都是这三件事的组合。写并发代码时，先想清楚「谁拥有这份数据」，比先想「用哪种锁」重要得多。</p>"#,
    ],
};

pub static ZH_ARTICLES: &[Article] = &[
    ZH_BASICS,
    ZH_FLOW,
    ZH_COLLECTIONS,
    ZH_FUNCTIONS,
    ZH_STRUCTS,
    ZH_ERRORS,
    ZH_CONCURRENCY,
];

pub fn find_zh(chapter_id: &str) -> Option<&'static Article> {
    ZH_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}
