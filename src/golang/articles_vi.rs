//! Vietnamese editions of the Go Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Vietnamese.

use crate::golang::articles::Article;

pub const VI_CH01: Article = Article {
    chapter_id: "basics",
    lang: "vi",
    title: "Những bước đầu trong hang",
    paragraphs: &[
            r#"<p>Mục tiêu thiết kế của Go rất rõ: <b>làm cho code của nhóm lớn dễ đọc, dễ bảo trì, biên dịch nhanh</b>. Vì thế nó cắt bỏ nhiều thứ — không kế thừa lớp, không nạp chồng toán tử, không ngoại lệ, không macro, không tham số tuỳ chọn. Những gì còn lại ít mà đều tăm tắp.</p>"#,
            r#"<pre><code>package main

import "fmt"

func main() {
    fmt.Println("Hello, Ferris!")
}
</code></pre>"#,
            r#"<h3>Mỗi tệp đều có chỗ thuộc về</h3>"#,
            r#"<pre><code>var energy int = 100      // explicit
var name = "Ferris"       // inferred, package level allowed
level := 7                // short form, functions only

energy, level = level, energy   // multiple assignment, swaps
</code></pre>"#,
            r#"<p>Dòng đầu tiên của tệp Go phải là khai báo <code class="kw">package</code>. Mọi tệp trong cùng thư mục phải cùng một package. <code class="kw">package main</code> là đặc biệt: nó được biên dịch thành chương trình chạy được và phải có <code class="kw">func main()</code>.</p>"#,
            r#"<pre><code>var i int        // 0
var f float64    // 0
var s string     // ""
var b bool       // false
var p *int       // nil

fmt.Println(i, f, s, b, p)
</code></pre>"#,
            r#"<p>Go biên dịch ra một tệp thực thi <b>liên kết tĩnh</b> — không phụ thuộc runtime, không máy ảo, chép sang máy cùng kiến trúc là chạy. Đó là lý do việc triển khai Go rất dễ chịu.</p>"#,
            r#"<pre><code>const Name = "Ferris"
const Pi = 3.14159

const (
    StatusIdle = iota   // 0
    StatusBusy          // 1
    StatusDone          // 2
)
</code></pre>"#,
            r#"<h3>Quy tắc của import</h3>"#,
            r#"<pre><code>go fmt ./...
go vet ./...
go run main.go
go build -o garden .
</code></pre>"#,
            r#"<p><code class="kw">import</code> phải được dùng, nếu không là lỗi biên dịch. Tương tự, biến cục bộ khai báo mà không dùng cũng là lỗi. Go dùng cách này để buộc code sạch — cái giá là người mới sẽ thấy «declared and not used» liên tục.</p>"#,
            r#"<pre><code>s := "🦀"
fmt.Println(len(s))          // 4 bytes
for i, r := range s {
    fmt.Println(i, r)        // 0 129408
}

fmt.Println(string([]rune(s)[0])) // the crab
</code></pre>"#,
            r#"<p>Nhiều import viết trong ngoặc là quy ước. <code class="tp">gofmt</code> và <code class="tp">goimports</code> tự sắp xếp và xoá import thừa; gần như dự án Go nào cũng chạy chúng khi lưu tệp.</p>"#,
            r#"<h3>Khai báo biến</h3>"#,
            r#"<p>Có ba cách: <code class="kw">var</code> khai báo tường minh, <code class="tp">:=</code> khai báo ngắn (suy kiểu), và khối <code class="kw">var</code> ở cấp package. <code class="tp">:=</code> chỉ dùng trong hàm, và bên trái phải có ít nhất một biến mới.</p>"#,
            r#"<p>Biến không khởi tạo nhận <b>giá trị zero</b>: số là <code class="tp">0</code>, chuỗi là <code class="tp">""</code>, bool là <code class="tp">false</code>, con trỏ và interface là <code class="kw">nil</code>, slice và map là <code class="kw">nil</code>. Go không có trạng thái «chưa xác định» — điều đó xoá cả một lớp lỗi.</p>"#,
            r#"<h3>Hằng số và iota</h3>"#,
            r#"<p><code class="kw">const</code> khai báo hằng lúc biên dịch, giá trị phải tính được khi biên dịch. <code class="kw">iota</code> trong khối <code class="kw">const</code> bắt đầu từ 0 và tăng một mỗi dòng, rất tiện để viết enum.</p>"#,
            r#"<p>Giá trị của <code class="tp">iota</code> là <b>số dòng</b> trong khối, không phải «hằng thứ mấy». Nếu một dòng dùng biểu thức, các dòng sau lặp lại biểu thức đó. Cơ chế này được thư viện chuẩn dùng nhiều cho cờ bit.</p>"#,
            r#"<h3>Kiểu là nghiêm ngặt</h3>"#,
            r#"<p>Go là ngôn ngữ kiểu tĩnh mạnh và <b>không chuyển đổi số ngầm</b>. <code class="tp">int</code> và <code class="tp">int64</code> là hai kiểu khác nhau, không cộng trực tiếp được, phải chuyển tường minh. Trông phiền nhưng nó làm cho «mất độ chính xác âm thầm» không thể xảy ra.</p>"#,
            r#"<p>Các kiểu hay dùng: <code class="tp">int</code> (phụ thuộc nền tảng, thường 64 bit), <code class="tp">int8/16/32/64</code>, họ <code class="tp">uint</code>, <code class="tp">float32/64</code>, <code class="tp">string</code>, <code class="tp">bool</code>, <code class="tp">byte</code> (bí danh của <code class="tp">uint8</code>) và <code class="tp">rune</code> (bí danh của <code class="tp">int32</code>, biểu diễn một điểm mã Unicode).</p>"#,
            r#"<h3>Chuỗi và rune</h3>"#,
            r#"<p>Chuỗi Go là <b>dãy byte bất biến</b>, mặc định UTF-8. Nghĩa là <code class="tp">len(s)</code> trả về <b>số byte</b>, không phải số ký tự. Muốn xử lý theo ký tự, phải chuyển sang <code class="tp">[]rune</code>.</p>"#,
            r#"<p>Lưu ý <code class="kw">range</code> trên chuỗi: chỉ số là <b>vị trí byte</b>, còn giá trị là <code class="tp">rune</code>. Với ASCII hai thứ trùng nhau, nhưng có tiếng Việt hay emoji là lệch ngay. Chi tiết này rất dễ vấp khi xử lý dữ liệu người dùng.</p>"#,
    ],
};

pub const VI_CH02: Article = Article {
    chapter_id: "flow",
    lang: "vi",
    title: "Dòng sông điều khiển",
    paragraphs: &[
            r#"<p>Cú pháp điều khiển của Go ít đến ngạc nhiên: một <code class="kw">if</code>, một <code class="kw">for</code>, một <code class="kw">switch</code>, một <code class="kw">select</code>. Không <code class="kw">while</code>, không <code class="kw">do-while</code>, không toán tử ba ngôi. Sự tối giản này không phải lười — nó <b>giảm số lựa chọn</b>.</p>"#,
            r#"<pre><code>if data, err := os.ReadFile("notes.txt"); err != nil {
    fmt.Println("failed:", err)
} else {
    fmt.Println(len(data), "bytes")
}
// data and err are gone here
</code></pre>"#,
            r#"<h3>if và câu lệnh khởi tạo</h3>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {        // classic
    fmt.Println(i)
}

count := 3
for count &gt; 0 {                 // while
    count--
}

for {                           // infinite, exit with break
    break
}
</code></pre>"#,
            r#"<p><code class="kw">if</code> không cần ngoặc quanh điều kiện, nhưng ngoặc nhọn <b>bắt buộc</b>, và ngoặc mở không được xuống dòng. <code class="kw">if</code> còn cho phép viết một câu lệnh khởi tạo trước điều kiện, ngăn bằng dấu chấm phẩy — nét rất riêng của Go.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for i, v := range items {
    fmt.Println(i, v)
}

for key, value := range map[string]int{"coins": 10} {
    fmt.Println(key, value)
}

for i, r := range "🦀" {
    fmt.Println(i, r)      // 0 129408 — byte offset, rune
}
</code></pre>"#,
            r#"<p>Biến khai báo trong câu lệnh khởi tạo chỉ sống trong chuỗi <code class="kw">if/else</code> đó. Tính chất này cực hữu ích khi xử lý lỗi: <code class="kw">if err := do(); err != nil { ... }</code> giữ <code class="tp">err</code> đúng trong phạm vi cần.</p>"#,
            r#"<pre><code>items := []string{"fire", "ice"}
for _, v := range items {
    v = strings.ToUpper(v)      // changes the copy only
}
fmt.Println(items)              // unchanged

for i := range items {
    items[i] = strings.ToUpper(items[i])   // this one works
}
</code></pre>"#,
            r#"<h3>switch không rơi xuống</h3>"#,
            r#"<pre><code>switch {
case energy &gt; 80:
    fmt.Println("full")
case energy &gt; 40:
    fmt.Println("okay")
default:
    fmt.Println("tired")
}

switch command {
case "go", "walk":
    fmt.Println("moving")
case "stop":
    fmt.Println("waiting")
}
</code></pre>"#,
            r#"<p><code class="kw">switch</code> của Go mặc định <b>không rơi</b>: mỗi <code class="kw">case</code> xong là thoát, không cần <code class="kw">break</code>. Muốn rơi phải viết <code class="kw">fallthrough</code> tường minh. Và <code class="kw">case</code> nhận biểu thức bất kỳ, không chỉ hằng.</p>"#,
            r#"<pre><code>func read(path string) error {
    f, err := os.Open(path)
    if err != nil {
        return err
    }
    defer f.Close()          // runs when read returns

    // ... use f
    return nil
}
</code></pre>"#,
            r#"<p><code class="kw">switch</code> không có biểu thức tương đương <code class="kw">switch true</code>, mỗi <code class="kw">case</code> là một điều kiện boolean. Nó gọn hơn chuỗi <code class="kw">if/else if</code> dài và là cách viết quen thuộc của Go cho nhiều nhánh.</p>"#,
            r#"<pre><code>for i := 0; i &lt; 3; i++ {
    defer fmt.Println(i)     // prints 2, 1, 0
}
</code></pre>"#,
            r#"<h3>Ba dạng của for</h3>"#,
            r#"<pre><code>outer:
for i := 0; i &lt; 3; i++ {
    for j := 0; j &lt; 3; j++ {
        if i+j == 3 {
            break outer
        }
    }
}
</code></pre>"#,
            r#"<p>Go chỉ có <code class="kw">for</code> nhưng diễn đạt được mọi kiểu lặp: ba phần, chỉ điều kiện (tương đương <code class="kw">while</code>), và vô hạn. Duyệt tập hợp thì dùng <code class="kw">for ... range</code>.</p>"#,
            r#"<p>Trong dạng ba phần, cả ba đều bỏ được. Nhưng bỏ điều kiện là vòng vô hạn, phải thoát bằng <code class="kw">break</code> hoặc <code class="kw">return</code>. Khi viết vòng vô hạn, hãy chắc chắn đường thoát tồn tại và tới được.</p>"#,
            r#"<h3>range và hai giá trị</h3>"#,
            r#"<p><code class="kw">range</code> trên slice trả chỉ số và phần tử, trên map trả khoá và giá trị, trên chuỗi trả vị trí byte và <code class="tp">rune</code>, trên channel trả giá trị nhận được. Chỉ cần một giá trị thì dùng <code class="tp">_</code> để bỏ cái kia.</p>"#,
            r#"<p>Thứ tự duyệt map là <b>ngẫu nhiên</b>, Go cố ý làm vậy để bạn không phụ thuộc vào một thứ tự cụ thể. Cần đầu ra có thứ tự thì lấy khoá ra, sắp xếp, rồi duyệt.</p>"#,
            r#"<h3>Bẫy biến range</h3>"#,
            r#"<p>Trước Go 1.22, hai biến của <code class="kw">range</code> là <b>một biến duy nhất</b> được gán lại mỗi vòng. Nên lấy <code class="tp">&amp;v</code> bỏ vào slice sẽ được một loạt con trỏ cùng địa chỉ. Go 1.22 sửa lỗi này — nhưng code cũ vẫn còn.</p>"#,
            r#"<p>Nếu cần tương thích ngược, cách chuẩn là thêm một dòng <code class="tp">v := v</code> trong thân vòng để sao chép tường minh. Dòng này trông vô nghĩa nhưng từng là lời giải cho vô số lỗi đồng thời.</p>"#,
            r#"<h3>break, continue và nhãn</h3>"#,
    ],
};

pub const VI_CH03: Article = Article {
    chapter_id: "collections",
    lang: "vi",
    title: "Hành trang slice",
    paragraphs: &[
            r#"<p>Go có ba thứ để giữ «một nhóm»: mảng, slice và map. Hằng ngày gần như chỉ dùng hai thứ sau — mảng ít dùng vì độ dài là một phần của kiểu. Hiểu ba thành phần bên dưới slice là hiểu vì sao append đôi khi làm bạn bất ngờ.</p>"#,
            r#"<pre><code>var a [3]int = [3]int{1, 2, 3}
b := a                  // a full copy
b[0] = 99
fmt.Println(a[0])       // 1

s := []int{1, 2, 3}
t := s                  // same backing array
t[0] = 99
fmt.Println(s[0])       // 99
</code></pre>"#,
            r#"<h3>Mảng: độ dài là một phần của kiểu</h3>"#,
            r#"<pre><code>s := make([]int, 2, 5)
fmt.Println(len(s), cap(s))   // 2 5

s = s[:4]                     // legal: within capacity
fmt.Println(len(s), cap(s))   // 4 5

// s = s[:6]                  // panic: beyond capacity
</code></pre>"#,
            r#"<p><code class="tp">[3]int</code> và <code class="tp">[4]int</code> là <b>hai kiểu khác nhau</b>, không gán cho nhau được. Mảng là kiểu giá trị: gán và truyền tham số đều <b>sao chép toàn bộ</b>. Ba tính chất này khiến mảng trong Go giống «một giá trị cố định» hơn là «container».</p>"#,
            r#"<pre><code>nums := []int{1, 2}
nums = append(nums, 3)     // correct
fmt.Println(nums)          // [1 2 3]

append(nums, 4)            // compiles, result discarded
fmt.Println(nums)          // still [1 2 3]
</code></pre>"#,
            r#"<p>Hệ quả là <code class="tp">d := b</code> sao chép cả mảng, sửa <code class="tp">d</code> không ảnh hưởng <code class="tp">b</code>. Điều này ngược với trực giác «mảng là tham chiếu» ở nhiều ngôn ngữ, đáng thử một lần để nhớ.</p>"#,
            r#"<pre><code>base := []int{1, 2, 3, 4}
head := base[:2]
tail := append(head, 99)      // may overwrite base[2]

fmt.Println(base)             // [1 2 99 4] — surprising!
</code></pre>"#,
            r#"<h3>Slice: cửa sổ trên mảng</h3>"#,
            r#"<pre><code>bag := map[string]int{"coins": 10}

fmt.Println(bag["gems"])         // 0 — missing

v, ok := bag["gems"]
fmt.Println(v, ok)               // 0 false

if _, ok := bag["coins"]; ok {
    fmt.Println("has coins")
}
</code></pre>"#,
            r#"<p>Slice gồm ba phần: con trỏ tới mảng nền, <b>độ dài</b> hiện tại, và <b>sức chứa</b> tới cuối mảng. <code class="tp">len()</code> và <code class="tp">cap()</code> trả hai số sau. Bản thân slice là kiểu giá trị (ba thành phần được sao chép), nhưng mảng nền thì chia sẻ.</p>"#,
            r#"<pre><code>keys := make([]string, 0, len(bag))
for k := range bag {
    keys = append(keys, k)
}
sort.Strings(keys)
for _, k := range keys {
    fmt.Println(k, bag[k])
}
</code></pre>"#,
            r#"<p><code class="tp">s[1:3]</code> không sao chép dữ liệu, nó chỉ mở một cửa sổ. Sửa phần tử trong cửa sổ thì slice gốc thấy. Và <code class="tp">cap</code> của cửa sổ tính tới cuối mảng nền, không phải tới cuối cửa sổ.</p>"#,
            r#"<pre><code>delete(bag, "coins")
fmt.Println(len(bag))          // 0

dst := make([]int, 2)
n := copy(dst, []int{1, 2, 3})
fmt.Println(n, dst)            // 2 [1 2]
</code></pre>"#,
            r#"<h3>append và việc cấp phát lại</h3>"#,
            r#"<pre><code>nums := []int{3, 1, 2}
sort.Ints(nums)                 // [1 2 3]

people := []string{"Ferris", "Bo"}
sort.Slice(people, func(i, j int) bool {
    return len(people[i]) &lt; len(people[j])
})
</code></pre>"#,
            r#"<p><code class="tp">append</code> thêm vào cuối. Nếu còn sức chứa, nó ghi thẳng vào mảng nền; nếu hết, nó <b>cấp mảng mới</b>, sao dữ liệu, và trả slice mới. Hành vi «khi thì chia sẻ, khi thì không» này là nguồn lỗi khó thấy nhất.</p>"#,
            r#"<pre><code>parts := strings.Split("fire,ice", ",")
fmt.Println(strings.Join(parts, " + "))

n, err := strconv.Atoi("42")
if err != nil {
    fmt.Println("not a number")
}
fmt.Println(n + 1)
</code></pre>"#,
            r#"<p>Cách tránh rất đơn giản: cần một bản độc lập thì sao chép tường minh bằng <code class="tp">slices.Clone(s)</code> hoặc <code class="tp">append([]int(nil), s...)</code>. Đừng dựa vào hành vi cấp phát của <code class="tp">append</code>.</p>"#,
            r#"<h3>Slice nil là hợp lệ</h3>"#,
            r#"<p>Slice zero là <code class="kw">nil</code>, độ dài và sức chứa đều 0. Nó duyệt được bằng <code class="kw">range</code>, <code class="tp">append</code> được, <code class="tp">len()</code> được — hành vi gần như slice rỗng. Nên trong Go hiếm khi cần «khởi tạo slice rỗng trước».</p>"#,
            r#"<p>Khác biệt duy nhất đáng kể là khi mã hoá JSON: slice <code class="kw">nil</code> thành <code class="tp">null</code>, slice rỗng thành <code class="tp">[]</code>. Nếu bên nhận mong mảng, hãy khởi tạo bằng <code class="tp">make([]int, 0)</code>.</p>"#,
            r#"<h3>Map</h3>"#,
            r#"<p>Map là bảng băm, khai báo <code class="tp">map[K]V</code>. Khoá phải so sánh được (số, chuỗi, con trỏ, struct); slice và map không làm khoá được. Đọc khoá không tồn tại trả <b>giá trị zero</b>, không báo lỗi — nên phải dùng dạng «comma ok» để biết có thật hay không.</p>"#,
            r#"<p>Map phải được tạo bằng <code class="tp">make</code> hoặc literal thì mới ghi được. Khai báo map <code class="kw">nil</code> rồi gán sẽ panic — một trong số ít thao tác làm chương trình chết lúc chạy trong Go.</p>"#,
    ],
};

pub const VI_CH04: Article = Article {
    chapter_id: "functions",
    lang: "vi",
    title: "Xưởng của hàm",
    paragraphs: &[
            r#"<p>Hàm trong Go có vài nét ít gặp: <b>nhiều giá trị trả về</b>, <b>kết quả có tên</b>, hàm là <b>giá trị hạng nhất</b>, và có thể định nghĩa <b>phương thức</b> cho kiểu. Những nét này cùng nhau tạo nên phong cách xử lý lỗi đặc trưng của Go.</p>"#,
            r#"<pre><code>func add(a, b int) int { return a + b }

var op func(int, int) int = add
fmt.Println(op(2, 3))          // 5

func apply(f func(int, int) int, a, b int) int {
    return f(a, b)
}
fmt.Println(apply(add, 4, 5))  // 9
</code></pre>"#,
            r#"<h3>Dạng cơ bản</h3>"#,
            r#"<pre><code>func div(a, b int) (int, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}

q, err := div(10, 2)
if err != nil {
    log.Fatal(err)
}
fmt.Println(q)                 // 5
</code></pre>"#,
            r#"<p>Tham số và giá trị trả về đều phải ghi kiểu; các tham số liền nhau cùng kiểu thì viết gọn được. Thân hàm bắt buộc có ngoặc nhọn, ngoặc mở không được xuống dòng.</p>"#,
            r#"<pre><code>func split(sum int) (x, y int) {
    x = sum * 4 / 9
    y = sum - x
    return
}

fmt.Println(split(17))         // 7 10
</code></pre>"#,
            r#"<p><code class="tp">a, b int</code> nghĩa là cả hai tham số đều là <code class="tp">int</code>, không phải «a là int còn b là kiểu khác». Cách viết gọn này rất hay dùng nhưng lần đầu đọc dễ hiểu nhầm.</p>"#,
            r#"<pre><code>func total(nums ...int) int {
    sum := 0
    for _, n := range nums {
        sum += n
    }
    return sum
}

fmt.Println(total(1, 2, 3))    // 6
nums := []int{4, 5}
fmt.Println(total(nums...))    // 9
</code></pre>"#,
            r#"<h3>Nhiều giá trị trả về</h3>"#,
            r#"<pre><code>func counter() func() int {
    count := 0
    return func() int {
        count++
        return count
    }
}

tick := counter()
fmt.Println(tick(), tick(), tick())   // 1 2 3
</code></pre>"#,
            r#"<p>Hàm Go trả về bao nhiêu giá trị cũng được. Đây không phải đường cú pháp mà là thiết kế lõi: xử lý lỗi dựa vào nó, kiểm tra tồn tại của map dựa vào nó, type assertion dựa vào nó. Nơi gọi nhận bằng phép gán nhiều vế.</p>"#,
            r#"<pre><code>funcs := make([]func(), 0, 3)
for i := 0; i &lt; 3; i++ {
    funcs = append(funcs, func() { fmt.Println(i) })
}
for _, f := range funcs {
    f()                        // 0 1 2
}
</code></pre>"#,
            r#"<p>Kiểu trả về viết sau ngoặc tham số; nhiều giá trị thì bọc ngoặc. <code class="tp">_</code> là định danh trống, dùng để bỏ giá trị không cần — Go không cho khai báo rồi không dùng, nhưng <code class="tp">_</code> không tính là khai báo.</p>"#,
            r#"<pre><code>func copyFile(src, dst string) error {
    in, err := os.Open(src)
    if err != nil {
        return err
    }
    defer in.Close()

    out, err := os.Create(dst)
    if err != nil {
        return err
    }
    defer out.Close()

    _, err = io.Copy(out, in)
    return err
}
</code></pre>"#,
            r#"<h3>Kết quả có tên</h3>"#,
            r#"<pre><code>type Counter struct{ n int }

func (c *Counter) Inc()      { c.n++ }
func (c Counter) Value() int { return c.n }

var c Counter
c.Inc()
fmt.Println(c.Value())        // 1
</code></pre>"#,
            r#"<p>Có thể đặt tên cho giá trị trả về; chúng được khởi tạo bằng giá trị zero và <code class="kw">return</code> trần sẽ trả chúng. Lợi là tài liệu hoá rõ hơn; hại là dễ khiến người đọc phải dò ngược lên tìm tên.</p>"#,
            r#"<p><code class="kw">return</code> trần chỉ hợp với hàm rất ngắn. Trong hàm dài hơn chục dòng, nên viết rõ <code class="kw">return sum, count</code> dù đã đặt tên. Đây là quy ước phổ biến trong cộng đồng Go.</p>"#,
            r#"<h3>Hàm là giá trị hạng nhất</h3>"#,
            r#"<p>Hàm gán được vào biến, truyền được làm tham số, trả về được. Kiểu viết là <code class="tp">func(int) int</code>. Nhờ đó «mẫu chiến lược» không cần interface và struct, chỉ cần một tham số hàm.</p>"#,
            r#"<p>Hàm ẩn danh gọi ngay được, và closure bắt được biến bên ngoài. Go bắt <b>biến</b> chứ không bắt giá trị, nên tạo closure trong vòng lặp cần cẩn thận — cùng vấn đề với biến <code class="kw">range</code> ở chương trước.</p>"#,
            r#"<h3>Tham số biến thiên</h3>"#,
            r#"<p>Tham số cuối viết <code class="tp">...T</code> là tham số biến thiên; bên trong hàm nó chính là <code class="tp">[]T</code>. Gọi được với không, một hay nhiều giá trị, hoặc truyền slice kèm <code class="tp">...</code> để trải ra.</p>"#,
            r#"<p>Một hàm chỉ có một tham số biến thiên và nó phải đứng cuối. <code class="tp">fmt.Println</code> trong thư viện chuẩn chính là <code class="tp">func(a ...any)</code>, nên nó nhận được mọi kiểu với mọi số lượng.</p>"#,
            r#"<h3>Phương thức và receiver</h3>"#,
    ],
};

pub const VI_CH05: Article = Article {
    chapter_id: "structs",
    lang: "vi",
    title: "Đền thờ struct",
    paragraphs: &[
            r#"<p>Go không có lớp và không có kế thừa. Nó có <b>struct</b> để chứa dữ liệu, <b>phương thức</b> để thêm hành vi, <b>interface</b> để diễn đạt trừu tượng, và <b>nhúng</b> để thay kế thừa. Bộ này đơn giản hơn OOP cổ điển nhiều.</p>"#,
            r#"<pre><code>type Crab struct {
    Name   string
    Energy int
}

a := Crab{Name: "Ferris", Energy: 100}
b := a                  // a full copy
b.Energy = 50
fmt.Println(a.Energy)   // 100
</code></pre>"#,
            r#"<h3>Định nghĩa và khởi tạo</h3>"#,
            r#"<pre><code>func (c Crab) Wave() string     { return c.Name + " waves" }
func (c *Crab) Spend(n int)     { c.Energy -= n }

c := Crab{Name: "Ferris", Energy: 100}
c.Spend(30)
fmt.Println(c.Energy)           // 70
fmt.Println(c.Wave())           // Ferris waves
</code></pre>"#,
            r#"<p>Struct khai báo bằng <code class="kw">type</code> cộng <code class="kw">struct</code>. Tên trường viết hoa là <b>xuất</b> (ngoài package thấy được), viết thường là nội bộ. Quy tắc này áp cho mọi định danh — Go không có từ khoá <code class="kw">public</code>.</p>"#,
            r#"<pre><code>type Crab struct{ Name string }

func (c Crab) Wave() string { return c.Name + " waves" }

type KingCrab struct {
    Crab
    Crown bool
}

k := KingCrab{Crab: Crab{Name: "Ferris"}, Crown: true}
fmt.Println(k.Wave())        // promoted method
fmt.Println(k.Name)          // promoted field
</code></pre>"#,
            r#"<p>Có vài cách khởi tạo: theo tên trường (nên dùng, thêm trường không phá code), theo vị trí (dễ vỡ, đổi thứ tự là sai), và <code class="kw">new(Guardian)</code> (trả con trỏ, mọi trường là zero). Hằng ngày hãy dùng cách đầu.</p>"#,
            r#"<pre><code>type Waver interface {
    Wave() string
}

func greet(w Waver) string { return w.Wave() }

var c Crab = Crab{Name: "Ferris"}
fmt.Println(greet(c))        // Ferris waves
fmt.Println(greet(KingCrab{Crab: c})) // also works
</code></pre>"#,
            r#"<h3>Con trỏ: khi nào dùng *</h3>"#,
            r#"<pre><code>var v any = Crab{Name: "Ferris"}

c, ok := v.(Crab)
fmt.Println(c.Name, ok)      // Ferris true

switch x := v.(type) {
case Crab:
    fmt.Println("crab", x.Name)
case KingCrab:
    fmt.Println("king", x.Crown)
default:
    fmt.Println("unknown")
}
</code></pre>"#,
            r#"<p>Struct là kiểu giá trị, gán và truyền đều sao chép. Muốn hàm sửa được đối tượng gốc, hoặc struct lớn không muốn sao chép, thì dùng con trỏ. <code class="tp">&amp;g</code> lấy địa chỉ, <code class="tp">*p</code> giải tham chiếu; Go tự giải tham chiếu nên <code class="tp">p.Name</code> tương đương <code class="tp">(*p).Name</code>.</p>"#,
            r#"<pre><code>func NewCrab(name string) *Crab {
    return &amp;Crab{Name: name, Energy: 100}
}

func (c Crab) String() string {
    return "🦀 " + c.Name
}

fmt.Println(NewCrab("Ferris"))   // 🦀 Ferris
</code></pre>"#,
            r#"<p>Lưu ý: giải tham chiếu con trỏ <code class="kw">nil</code> sẽ panic, và Go <b>không</b> có cơ chế an toàn null. Mọi hàm trả con trỏ đều có thể trả <code class="kw">nil</code>, nơi gọi phải tự kiểm tra. Đây là nguồn crash lúc chạy phổ biến nhất trong Go.</p>"#,
            r#"<h3>Nhúng: kết hợp chứ không phải kế thừa</h3>"#,
            r#"<p>Struct nhúng được một kiểu khác (không đặt tên trường); trường và phương thức của kiểu được nhúng được <b>nâng lên</b> struct ngoài. Trông như kế thừa nhưng bản chất là kết hợp: struct ngoài sở hữu một instance bên trong, chỉ là truy cập được rút gọn.</p>"#,
            r#"<p>Nâng lên là đường cú pháp, không phải kế thừa: <code class="tp">m.Name</code> thực chất là <code class="tp">m.Entity.Name</code>. Nếu struct ngoài định nghĩa trùng tên, nó <b>che</b> bản bên trong, nhưng bản bên trong vẫn còn và truy cập được qua đường đầy đủ.</p>"#,
            r#"<h3>Interface: hiện thực ngầm</h3>"#,
            r#"<p>Interface là tập phương thức. Kiểu nào <b>có</b> đủ các phương thức đó là tự động thoả — không cần viết <code class="kw">implements</code>. Đây là kiểu cấu trúc, và nó cho phép định nghĩa interface <i>sau</i>: viết kiểu trước, phát hiện vài kiểu có hành vi chung, rồi tách interface ra mà không phải sửa code cũ.</p>"#,
            r#"<p>Cả hai kiểu trong ví dụ đều không tuyên bố mình thoả interface, trình biên dịch tự xác nhận. Đây là nét thanh lịch nhất của Go và cũng là khác biệt lớn so với Java hay C#.</p>"#,
            r#"<h3>Interface nhỏ, ghép lại thành lớn</h3>"#,
            r#"<p>Câu nói nổi tiếng của cộng đồng Go là «interface càng nhỏ càng tốt». <code class="tp">io.Reader</code> chỉ một phương thức, <code class="tp">io.Writer</code> một, <code class="tp">fmt.Stringer</code> một. Nhỏ thì dễ hiện thực, dễ ghép, dễ mock.</p>"#,
            r#"<p>Đây cũng là lý do «định nghĩa interface theo nhu cầu» phổ biến trong Go: <b>bên dùng</b> khai báo thứ nó cần, chứ không phải bên cung cấp tuyên bố thứ nó có.</p>"#,
            r#"<h3>Interface rỗng và type assertion</h3>"#,
            r#"<p><code class="tp">interface{}</code> (hay <code class="tp">any</code>) không có phương thức nào, nên <b>mọi kiểu</b> đều thoả. Nó dùng để chứa «giá trị bất kỳ», cái giá là khi lấy ra phải khẳng định kiểu.</p>"#,
            r#"<p>Dạng một giá trị <code class="tp">v.(int)</code> panic khi sai; dạng hai giá trị <code class="tp">v, ok := v.(int)</code> thì không. Gần như luôn nên dùng dạng hai giá trị. <code class="kw">switch x := v.(type)</code> là cách sạch nhất để xử lý <code class="tp">any</code>.</p>"#,
    ],
};

pub const VI_CH06: Article = Article {
    chapter_id: "errors",
    lang: "vi",
    title: "Toà án lỗi",
    paragraphs: &[
            r#"<p>Go không có ngoại lệ. Lỗi là một <b>giá trị trả về</b> bình thường, kiểu là interface dựng sẵn <code class="tp">error</code>. Nghĩa là mọi lời gọi có thể thất bại đều buộc phải xử lý ngay trong code — trình biên dịch không quyết định thay bạn.</p>"#,
            r#"<pre><code>type GardenError struct{ Plot int }

func (e GardenError) Error() string {
    return fmt.Sprintf("plot %d is already taken", e.Plot)
}

var err error = GardenError{Plot: 7}
fmt.Println(err)                 // plot 7 is already taken
</code></pre>"#,
            r#"<h3>error chỉ là một interface</h3>"#,
            r#"<pre><code>var ErrClosed = errors.New("the gate is closed")

func open(gate string) error {
    if gate == "closed" {
        return ErrClosed
    }
    return nil
}

if err := open("closed"); errors.Is(err, ErrClosed) {
    fmt.Println("gate is closed")
}
</code></pre>"#,
            r#"<p>Định nghĩa chỉ một dòng: <code class="tp">type error interface { Error() string }</code>. Kiểu nào có <code class="tp">Error() string</code> đều là lỗi. Quy ước: lỗi là giá trị trả về <b>cuối cùng</b>, thành công thì là <code class="kw">nil</code>.</p>"#,
            r#"<pre><code>func load(path string) error {
    data, err := os.ReadFile(path)
    if err != nil {
        return fmt.Errorf("load %s: %w", path, err)
    }
    _ = data
    return nil
}
</code></pre>"#,
            r#"<p><code class="kw">if err != nil</code> xuất hiện vô số lần trong code Go. Nó không phải code mẫu mà là <b>điểm quyết định</b>: trả về? thử lại? hạ cấp? Ai coi nó là nhiễu thường viết ra code không có manh mối khi sự cố xảy ra.</p>"#,
            r#"<pre><code>err := load("notes.txt")

if errors.Is(err, fs.ErrNotExist) {
    fmt.Println("no such file")
}

var pathErr *fs.PathError
if errors.As(err, &amp;pathErr) {
    fmt.Println("path:", pathErr.Path)
}
</code></pre>"#,
            r#"<h3>Tạo và bọc lỗi</h3>"#,
            r#"<pre><code>func mustPositive(n int) int {
    if n &lt;= 0 {
        panic("n must be positive")
    }
    return n
}

func safe() (err error) {
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("recovered: %v", r)
        }
    }()
    mustPositive(-1)
    return nil
}
</code></pre>"#,
            r#"<p><code class="tp">errors.New</code> tạo lỗi đơn giản, <code class="tp">fmt.Errorf</code> có định dạng. Động từ <code class="tp">%w</code> <b>bọc</b> lỗi gốc để sau này <code class="tp">errors.Is</code> / <code class="tp">errors.As</code> còn nhận ra; <code class="tp">%v</code> chỉ ghép chữ và làm đứt chuỗi.</p>"#,
            r#"<pre><code>type ValidationError struct {
    Field string
    Value any
}

func (e ValidationError) Error() string {
    return fmt.Sprintf("%s has an invalid value: %v", e.Field, e.Value)
}

var vErr ValidationError
if errors.As(err, &amp;vErr) {
    fmt.Println("bad field:", vErr.Field)
}
</code></pre>"#,
            r#"<p>Khác biệt này rất quan trọng. Với <code class="tp">%w</code>, tầng trên kiểm tra được «có phải nguyên nhân này không» để quyết định thử lại hay bỏ. Với <code class="tp">%v</code>, lỗi thành một chuỗi và ngoài việc in ra thì không làm gì được.</p>"#,
            r#"<pre><code>// good: context added, chain preserved
return fmt.Errorf("decoding bag: %w", err)

// bad: logged and returned — the caller will log it again
log.Println(err)
return err
</code></pre>"#,
            r#"<h3>Lỗi sentinel và lỗi tuỳ biến</h3>"#,
            r#"<p>«Lỗi sentinel» là giá trị lỗi xuất khẩu ở cấp package, nơi gọi so bằng <code class="tp">errors.Is</code>. <code class="tp">io.EOF</code> và <code class="tp">sql.ErrNoRows</code> là ví dụ. Khi cần mang thêm thông tin, định nghĩa kiểu lỗi riêng.</p>"#,
            r#"<p><code class="tp">errors.As</code> đi dọc chuỗi bọc để tìm <b>kiểu cụ thể</b> và gán vào biến của bạn; <code class="tp">errors.Is</code> đi dọc chuỗi để so <b>giá trị cụ thể</b>. Cả hai đều hỗ trợ nhiều tầng bọc.</p>"#,
            r#"<h3>panic không phải ngoại lệ</h3>"#,
            r#"<p><code class="kw">panic</code> dừng ngay luồng bình thường của goroutine, mở ngăn xếp, chạy mọi <code class="kw">defer</code> đã đăng ký, rồi làm chết chương trình. <code class="kw">recover</code> chỉ dùng được trong <code class="kw">defer</code>, để bắt panic và tiếp tục.</p>"#,
            r#"<p><code class="kw">recover</code> phải được gọi trực tiếp trong hàm của <code class="kw">defer</code>; gọi gián tiếp không có tác dụng. Và phải dùng kết quả trả về có tên thì mới sửa được giá trị trả về trong <code class="kw">defer</code>.</p>"#,
            r#"<h3>Khi nào nên panic</h3>"#,
            r#"<p>Quy tắc rất đơn giản: <b>thất bại dự kiến dùng error, lỗi lập trình không cứu được dùng panic</b>. Tệp không tồn tại, mạng timeout, dữ liệu sai — đều là error. Tràn mảng, giải tham chiếu nil, nhánh không thể tới — có thể là panic.</p>"#,
            r#"<p>Code thư viện gần như không nên panic, vì nó cướp quyền quyết định của nơi gọi. Mẫu <code class="tp">MustXxx</code> là ngoại lệ có kiểm soát: nó nói rõ «hỏng là panic», dùng cho khởi tạo cấp package.</p>"#,
            r#"<h3>Ngữ cảnh cho lỗi</h3>"#,
            r#"<p>Một lỗi tốt trả lời ba câu: chuyện gì xảy ra, ở đâu, và tiếp theo nên làm gì. «open failed» chưa đủ; «đọc cấu hình /etc/app.yaml thất bại: quyền bị từ chối» mới đủ.</p>"#,
    ],
};

pub const VI_CH07: Article = Article {
    chapter_id: "concurrency",
    lang: "vi",
    title: "Tổ goroutine",
    paragraphs: &[
            r#"<p>Đồng thời là lý do Go tồn tại. Nó không đưa thread ra cho bạn mà cung cấp <b>goroutine</b> — đơn vị thực thi nhẹ do runtime điều phối, ngăn xếp ban đầu chỉ vài KB, có thể tồn tại hàng trăm nghìn cái cùng lúc.</p>"#,
            r#"<pre><code>go func() {
    fmt.Println("from another goroutine")
}()

fmt.Println("from main")
time.Sleep(10 * time.Millisecond)   // bad: just for the demo
</code></pre>"#,
            r#"<h3>Từ khoá go</h3>"#,
            r#"<pre><code>ch := make(chan int)

go func() {
    ch &lt;- 42            // blocks until received
}()

fmt.Println(&lt;-ch)      // 42
</code></pre>"#,
            r#"<p>Thêm <code class="kw">go</code> trước lời gọi hàm là nó chạy trên goroutine mới, nơi gọi tiếp tục ngay. Goroutine không có giá trị trả về, không có ID, không huỷ được từ ngoài — những việc đó phải làm bằng channel hoặc package <code class="tp">sync</code>.</p>"#,
            r#"<pre><code>ch := make(chan string, 2)
ch &lt;- "fire"
ch &lt;- "ice"
close(ch)

for v := range ch {
    fmt.Println(v)      // fire, ice
}
</code></pre>"#,
            r#"<p>Khi hàm main trả về, mọi goroutine còn chạy bị dừng ngay, không chờ. Nên code thật phải đồng bộ bằng <code class="tp">sync.WaitGroup</code> hoặc channel, không bao giờ dùng <code class="tp">time.Sleep</code> để «chờ cho nó chạy xong».</p>"#,
            r#"<pre><code>v, ok := &lt;-ch
if !ok {
    fmt.Println("channel closed")
}
</code></pre>"#,
            r#"<h3>WaitGroup: chờ một nhóm việc</h3>"#,
            r#"<pre><code>select {
case v := &lt;-fast:
    fmt.Println("fast:", v)
case v := &lt;-slow:
    fmt.Println("slow:", v)
case &lt;-time.After(500 * time.Millisecond):
    fmt.Println("timeout")
}
</code></pre>"#,
            r#"<p><code class="tp">sync.WaitGroup</code> là bộ đếm: <code class="tp">Add(n)</code> tăng, <code class="tp">Done()</code> giảm, <code class="tp">Wait()</code> chặn tới khi về 0. Ba phương thức này hợp lại thành cách chuẩn để «chờ mọi việc xong».</p>"#,
            r#"<pre><code>var wg sync.WaitGroup

for i := 0; i &lt; 3; i++ {
    wg.Add(1)
    go func(n int) {
        defer wg.Done()
        fmt.Println("worker", n)
    }(i)
}

wg.Wait()
</code></pre>"#,
            r#"<p>Lưu ý truyền biến vòng lặp vào goroutine như tham số thay vì bắt qua closure. Trước Go 1.22, closure bắt cùng một biến nên mọi goroutine thấy giá trị cuối; từ 1.22 thì an toàn, nhưng truyền tham số vẫn là cách rõ nhất.</p>"#,
            r#"<pre><code>var (
    mu      sync.Mutex
    counter int
)

func increment() {
    mu.Lock()
    defer mu.Unlock()
    counter++
}
</code></pre>"#,
            r#"<h3>Channel: ống dẫn giữa các goroutine</h3>"#,
            r#"<pre><code>var hits int64

func hit() {
    atomic.AddInt64(&amp;hits, 1)
}
</code></pre>"#,
            r#"<p>Channel tạo bằng <code class="tp">make(chan T)</code>, gửi và nhận bằng <code class="tp">&lt;-</code>. Mặc định là <b>không đệm</b>: gửi sẽ chặn cho tới khi có người nhận, nhận sẽ chặn cho tới khi có người gửi. Ngữ nghĩa «bàn giao đồng bộ» này khiến channel tự nhiên để phối hợp.</p>"#,
            r#"<pre><code>go test -race ./...
go run -race main.go
</code></pre>"#,
            r#"<p>Có thể ghi hướng: <code class="tp">chan&lt;- int</code> chỉ gửi, <code class="tp">&lt;-chan int</code> chỉ nhận. Ghi hướng trong chữ ký hàm là thói quen tốt, vì nó nói rõ ai gửi ai nhận ngay ở kiểu.</p>"#,
            r#"<pre><code>jobs := make(chan int, 10)
results := make(chan int, 10)

for w := 0; w &lt; 3; w++ {
    go func() {
        for j := range jobs {
            results &lt;- j * 2
        }
    }()
}

for i := 0; i &lt; 5; i++ { jobs &lt;- i }
close(jobs)

for i := 0; i &lt; 5; i++ { fmt.Println(&lt;-results) }
</code></pre>"#,
            r#"<h3>Đệm và đóng</h3>"#,
            r#"<p><code class="tp">make(chan int, 3)</code> tạo channel có đệm 3: ba lần gửi đầu không chặn. <code class="kw">close(ch)</code> báo «không còn giá trị nào nữa», phía nhận dùng <code class="tp">v, ok := &lt;-ch</code> để biết đã đóng chưa.</p>"#,
            r#"<p>Quy tắc phải nhớ: <b>chỉ bên gửi nên đóng</b>; đóng từ phía nhận sẽ panic; gửi vào channel đã đóng cũng panic; đóng hai lần cũng vậy. Đóng không phải «dọn dẹp» mà là tuyên bố «tôi cam kết không gửi nữa».</p>"#,
            r#"<h3>select: chờ nhiều đường</h3>"#,
            r#"<p><code class="kw">select</code> chờ nhiều thao tác channel cùng lúc, cái nào sẵn sàng trước thì chạy. Nó là trung tâm điều phối của Go: timeout, huỷ, ghép nhiều nguồn đều dựa vào nó.</p>"#,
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
