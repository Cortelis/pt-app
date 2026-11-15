//! Vietnamese editions of the Python Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Vietnamese.

use crate::python::articles::Article;

pub const VI_CH01: Article = Article {
    chapter_id: "first-steps",
    lang: "vi",
    title: "Những bước đầu trong rừng cây",
    paragraphs: &[
            r#"<p>Mỗi ngôn ngữ có một cửa vào, và cửa của Python thấp lạ thường. Không bước biên dịch, không tệp tiêu đề, không dấu chấm phẩy để quên. Bạn viết một dòng, chạy tệp, và thấy kết quả. Chương này nói về bốn công cụ đầu tiên: <b>xuất</b>, <b>tên</b>, <b>số</b> và <b>văn bản</b>.</p>"#,
            r#"<pre><code># greet.py
print("Hello, Ferris!")
print("The grove is open.")
</code></pre>"#,
            r#"<h3>Một tệp Python chạy như thế nào</h3>"#,
            r#"<pre><code>print("Ferris", "Garden", sep=" &amp; ")     # Ferris &amp; Garden
print("loading", end="...")
print("done")                            # loading...done
</code></pre>"#,
            r#"<p>Tệp <code class="tp">.py</code> là một <i>module</i>. Khi chạy, trình thông dịch thực thi các câu lệnh cấp cao nhất từ trên xuống. Không có hàm <code class="kw">main</code> bắt buộc: dòng chạy được đầu tiên chính là điểm vào. Hàm và lớp chỉ được <i>định nghĩa</i> khi câu lệnh <code class="kw">def</code> hay <code class="kw">class</code> của chúng chạy.</p>"#,
            r#"<pre><code>a = [1, 2, 3]
b = a            # the SAME list, two labels
b.append(4)
print(a)         # [1, 2, 3, 4]  — a changed too

c = a.copy()     # a new list with the same contents
c.append(5)
print(a)         # [1, 2, 3, 4]  — untouched
</code></pre>"#,
            r#"<h3>print() là hàm, không phải câu lệnh</h3>"#,
            r#"<pre><code>print(7 / 2)      # 3.5   — true division
print(7 // 2)     # 3     — floor division
print(7 % 2)      # 1     — remainder
print(2 ** 10)    # 1024  — exponentiation
print(10 ** 30)   # a 31-digit int, no overflow
</code></pre>"#,
            r#"<p>Trong Python 3, <code class="kw">print</code> là một hàm có sẵn. Điều đó quan trọng vì hàm nhận tham số, và hai trong số đó rất hữu ích: <code class="tp">sep</code> đổi dấu ngăn giữa các giá trị, <code class="tp">end</code> đổi thứ in sau giá trị cuối. Mặc định là một dấu cách và một ký tự xuống dòng.</p>"#,
            r#"<pre><code>age_text = "7"
print(age_text + "1")        # "71"  — concatenation!
print(int(age_text) + 1)     # 8     — arithmetic

print(type(3.14))            # &lt;class 'float'&gt;
print(int("abc"))            # ValueError
</code></pre>"#,
            r#"<p>Mọi hàm đều trả về một cái gì đó, và <code class="kw">print</code> trả về <code class="kw">None</code>. Vì thế <code class="tp">result = print("hi")</code> không lưu được gì hữu ích — lỗi này sẽ hiện ra sau, dưới dạng một dòng <code class="tp">None</code> trong log. <code class="kw">print</code> tồn tại vì <b>tác dụng phụ</b> của nó, không phải vì giá trị trả về.</p>"#,
            r#"<pre><code>print(bool(""))       # False
print(bool("0"))      # True  — non-empty text!
print(bool([]))       # False

treasure = None
print(treasure is None)   # True — compare identity, not equality
</code></pre>"#,
            r#"<h3>Tên là nhãn, không phải hộp</h3>"#,
            r#"<pre><code>name = input("What is your name? ")
print(f"Welcome, {name}!")

raw = input("How many coins? ")
coins = int(raw)          # may raise ValueError
print(coins * 2)
</code></pre>"#,
            r#"<p>Câu lệnh <code class="tp">energy = 100</code> không sao chép 100 vào một hộp tên <i>energy</i>. Nó tạo một đối tượng số nguyên và gắn cái tên vào đó. Gán lại chỉ là trỏ cái tên sang đối tượng khác. Khác biệt này vô hình với số, nhưng thành nguồn của lỗi nổi tiếng nhất trong ngôn ngữ khi đối tượng thay đổi được xuất hiện.</p>"#,
            r#"<h3>Số: int, float và các toán tử</h3>"#,
            r#"<p>Python có ba kiểu số đáng biết ngay từ đầu. <code class="kw">int</code> có độ chính xác tuỳ ý — lớn đến mức bộ nhớ cho phép, không tràn. <code class="kw">float</code> là số thực 64 bit IEEE-754. Phép chia luôn cho số thực, kể cả khi chia hết; <code class="tp">//</code> là chia lấy phần nguyên, <code class="tp">%</code> là phần dư đi kèm.</p>"#,
            r#"<p>Số thực là phân số nhị phân, nên hầu hết giá trị thập phân không biểu diễn chính xác được. <code class="tp">0.1 + 0.2</code> in ra <code class="tp">0.30000000000000004</code>, và đó là hành vi đúng, không phải lỗi. Hãy so sánh số thực bằng dung sai (<code class="tp">math.isclose</code>), hoặc dùng <code class="kw">decimal.Decimal</code> khi cần chính xác — ví dụ với tiền.</p>"#,
            r#"<h3>Văn bản không phải số</h3>"#,
            r#"<p>Mọi thứ đến từ bên ngoài — tham số dòng lệnh, một dòng người dùng gõ, một trường trong tệp JSON — đều đến dưới dạng <code class="kw">str</code>. Cộng chuỗi với số nguyên sẽ ném <code class="tp">TypeError</code>; Python từ chối đoán. Bạn chuyển đổi tường minh bằng <code class="kw">int()</code>, <code class="kw">float()</code> hoặc <code class="kw">str()</code>, và mỗi lần chuyển đều có thể thất bại.</p>"#,
            r#"<p>Để dựng thông điệp, f-string là lựa chọn hiện đại: thêm <code class="kw">f</code> trước literal và đặt biểu thức trong ngoặc nhọn. Chúng được tính lúc chạy, gọi được hàm, và nhận chỉ định dạng sau dấu hai chấm (<code class="tp">{price:.2f}</code>).</p>"#,
            r#"<h3>Chân lý, None và hình dạng của rỗng</h3>"#,
            r#"<p>Python có đúng hai giá trị logic, và cả hai đều viết hoa chữ đầu: <code class="kw">True</code> và <code class="kw">False</code>. Nhưng gần như mọi đối tượng đều kiểm tra được chân lý: chuỗi rỗng, danh sách rỗng, dict rỗng, <code class="kw">0</code>, <code class="kw">0.0</code> và <code class="kw">None</code> là giả, còn lại là đúng. Vì thế <code class="kw">if items:</code> là cách viết tự nhiên.</p>"#,
            r#"<p><code class="kw">None</code> là thực thể duy nhất của «không có giá trị», kiểu <code class="tp">NoneType</code>. Hãy kiểm tra nó bằng <code class="kw">is</code> chứ không phải <code class="kw">==</code>: <code class="kw">is</code> so danh tính, mà <code class="kw">None</code> chỉ có một trong cả tiến trình.</p>"#,
            r#"<h3>Chú thích và thói quen đầu tiên</h3>"#,
    ],
};

pub const VI_CH02: Article = Article {
    chapter_id: "flow",
    lang: "vi",
    title: "Dòng sông điều khiển",
    paragraphs: &[
            r#"<p>Cho tới giờ chương trình chỉ là một đường thẳng. Chương trình thật phải chọn ở ngã rẽ và lặp lại cho tới khi xong việc. Python diễn đạt điều đó rất mộc: không ngoặc quanh điều kiện, không <code class="tp">do</code>, không <code class="tp">switch</code>. Chỉ có <code class="kw">if</code>, <code class="kw">while</code>, <code class="kw">for</code>, và <b>thụt lề</b>.</p>"#,
            r#"<pre><code>energy = 80
if energy &gt; 50:
    print("Strong")     # inside the if
    print("Ready")      # still inside
print("Always")         # outside — dedented
</code></pre>"#,
            r#"<h3>if là ngã rẽ có điều kiện</h3>"#,
            r#"<pre><code>score = 72
if score &gt;= 90:
    rank = "archmage"
elif score &gt;= 70:
    rank = "adept"
elif score &gt;= 40:
    rank = "apprentice"
else:
    rank = "novice"
print(rank)          # adept
</code></pre>"#,
            r#"<p>Sau <code class="kw">if</code> là một biểu thức; nếu đúng thì khối bên dưới chạy. <code class="kw">elif</code> và <code class="kw">else</code> là phần nối tuỳ chọn, thử từ trên xuống, nhánh đầu tiên đúng sẽ chạy và thoát khỏi cả cấu trúc. Không cần ngoặc — đây là thiết kế có chủ ý để code đọc như tiếng người.</p>"#,
            r#"<pre><code>items = []
if not items:
    print("empty satchel")

name = "Ferris"
if name:
    print("named")
</code></pre>"#,
            r#"<p>Python cho phép so sánh chuỗi: <code class="tp">0 &lt; x &lt; 10</code> hợp lệ và nghĩa đúng như trong toán học. Đây là điểm Python khác C và JavaScript, nơi biểu thức đó sẽ cho kết quả vô nghĩa.</p>"#,
            r#"<pre><code>print(0 or "default")        # default
print("Ferris" or "default") # Ferris
print(True and "yes")        # yes

x = 5
print(0 &lt; x &lt; 10)            # True — chained comparison
</code></pre>"#,
            r#"<h3>Thụt lề chính là cú pháp</h3>"#,
            r#"<pre><code>count = 3
while count &gt; 0:
    print(count)
    count -= 1

while True:
    answer = input("continue? ")
    if answer == "no":
        break
</code></pre>"#,
            r#"<p>Ở hầu hết ngôn ngữ, thụt lề chỉ để người đọc dễ nhìn; ở Python, thụt lề <b>quyết định cấu trúc</b>. Các câu lệnh trong cùng một khối phải có cùng mức thụt, thường là bốn dấu cách. Trộn tab với dấu cách hoặc thiếu một mức sẽ cho <code class="tp">IndentationError</code> hoặc hành vi sai hoàn toàn.</p>"#,
            r#"<pre><code>for step in range(3):
    print(step)              # 0 1 2

for n in range(10, 0, -3):
    print(n)                 # 10 7 4 1

for letter in "crab":
    print(letter)
</code></pre>"#,
            r#"<p>Ranh giới khối được đánh dấu bằng <b>sự thay đổi</b> mức thụt: sâu hơn là bắt đầu khối, nông hơn là kết thúc. Vì thế một khối phải có ít nhất một câu lệnh — khối rỗng thì viết <code class="kw">pass</code>, một chỗ giữ chỗ hợp lệ.</p>"#,
            r#"<pre><code>for n in range(2, 10):
    if n % 7 == 0:
        print("found", n)
        break
else:
    print("no multiple of 7 in range")

for n in range(5):
    if n % 2 == 0:
        continue
    print(n)                 # 1 3
</code></pre>"#,
            r#"<h3>while: lặp khi còn đúng</h3>"#,
            r#"<pre><code>command = ("move", 3)
match command:
    case ("move", steps):
        print(f"walking {steps}")
    case ("jump", height) if height &gt; 2:
        print("high jump")
    case _:
        print("waiting")
</code></pre>"#,
            r#"<p><code class="kw">while</code> lặp khi điều kiện còn đúng. Nó hợp với «không biết lặp bao nhiêu lần, chỉ biết khi nào dừng». Nguy hiểm cũng ở đó: nếu điều kiện không bao giờ sai, bạn có vòng lặp vô hạn. Hãy kiểm tra ngay rằng trong thân vòng có thứ gì đó đẩy điều kiện về phía kết thúc.</p>"#,
            r#"<p>Python không có <code class="tp">++</code> và <code class="tp">--</code>. Đây là cái bẫy quen thuộc với người từ C, Java hay JavaScript. Hãy dùng <code class="tp">+= 1</code> và <code class="tp">-= 1</code>.</p>"#,
            r#"<h3>for: duyệt, không đếm</h3>"#,
            r#"<p><code class="kw">for</code> của Python là vòng <b>duyệt</b>, không phải vòng đếm. Nó lấy lần lượt từng phần tử của một đối tượng lặp, gán cho một cái tên, rồi chạy khối. Đối tượng lặp có thể là danh sách, chuỗi, dict, tệp, generator.</p>"#,
            r#"<p>Muốn lặp số lần cố định, dùng <code class="kw">range</code>. Nó sinh dãy một cách lười, không chiếm bộ nhớ — <code class="tp">range(10**9)</code> không tạo ra một tỉ số nguyên.</p>"#,
            r#"<h3>Ba dạng của range</h3>"#,
            r#"<p><code class="tp">range(stop)</code> đếm từ 0 tới <code class="tp">stop - 1</code>; <code class="tp">range(start, stop)</code> từ <code class="tp">start</code>; <code class="tp">range(start, stop, step)</code> thêm bước nhảy. <b>Điểm kết thúc không bao giờ được tính</b> — đây là quy ước nửa khoảng của Python, và lát cắt cũng vậy.</p>"#,
            r#"<p>Khi cần chỉ số, đừng viết <code class="tp">for i in range(len(items))</code>. Cách tự nhiên hơn là <code class="kw">enumerate</code>, cho cả chỉ số lẫn giá trị và không sai khi độ dài thay đổi.</p>"#,
            r#"<h3>break, continue và for-else</h3>"#,
    ],
};

pub const VI_CH03: Article = Article {
    chapter_id: "collections",
    lang: "vi",
    title: "Hành trang của người sưu tập",
    paragraphs: &[
            r#"<p>Một biến chỉ nhớ được một chuyện. Chương trình thật cần nhớ một dãy, một nhóm, một bảng. Python có bốn container dựng sẵn phủ gần hết nhu cầu: <code class="kw">list</code> (có thứ tự, thay đổi được), <code class="kw">tuple</code> (có thứ tự, không đổi), <code class="kw">dict</code> (ánh xạ khoá–giá trị) và <code class="kw">set</code> (không thứ tự, không trùng).</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
spells.append("wind")        # ["fire", "ice", "wind"]
spells.insert(0, "earth")    # O(n) — shifts everything
last = spells.pop()          # "wind", list is shorter now
print(len(spells), spells[0])
</code></pre>"#,
            r#"<h3>list: dãy thay đổi được</h3>"#,
            r#"<pre><code>letters = ["a", "b", "c", "d", "e"]
print(letters[0], letters[-1])    # a e
print(letters[1:3])               # ['b', 'c']
print(letters[::2])               # ['a', 'c', 'e']
print(letters[::-1])              # reversed copy
copy = letters[:]                 # shallow copy
</code></pre>"#,
            r#"<p>Danh sách viết bằng ngoặc vuông, phần tử theo thứ tự chèn, thêm bớt sửa được bất cứ lúc nào. Chỉ số bắt đầu từ 0; chỉ số âm đếm từ cuối, <code class="tp">-1</code> là phần tử cuối.</p>"#,
            r#"<pre><code>point = (3, 5)
x, y = point                  # unpacking
first, *rest = (1, 2, 3, 4)   # first=1, rest=[2, 3]

a, b = 1, 2
a, b = b, a                   # swap without a temp variable
</code></pre>"#,
            r#"<p>Các phương thức nên nhớ: <code class="tp">append</code> thêm một, <code class="tp">extend</code> nối một dãy, <code class="tp">insert</code> chèn vào vị trí, <code class="tp">remove</code> xoá theo giá trị, <code class="tp">pop</code> lấy ra và xoá, <code class="tp">index</code> tìm vị trí, <code class="tp">count</code> đếm. Lưu ý <code class="tp">sort</code> và <code class="tp">reverse</code> trả về <code class="kw">None</code> — chúng sửa chính danh sách.</p>"#,
            r#"<pre><code>bag = {"coins": 10, "gems": 3}
bag["rope"] = 1                 # insert or overwrite
print(bag.get("torch", 0))      # 0 — no KeyError
print(bag["coins"])             # KeyError if missing

for key, value in bag.items():
    print(key, value)
</code></pre>"#,
            r#"<h3>tuple: dãy không đổi</h3>"#,
            r#"<pre><code>votes = ["a", "b", "a", "c"]
unique = set(votes)                 # {'a', 'b', 'c'}
print("b" in unique)                # True — O(1)

fire = {"ice", "fire"}
water = {"water", "ice"}
print(fire &amp; water)                  # {'ice'}
print(fire | water)                  # union
</code></pre>"#,
            r#"<p>Tuple viết bằng ngoặc tròn, tạo xong không sửa được. Giá trị của nó không nằm ở «tiết kiệm bộ nhớ» mà ở <b>lời hứa không đổi</b>: đặt được vào set, làm khoá dict, truyền qua hàm mà không sợ ai đó sửa. Tuple một phần tử phải có dấu phẩy: <code class="tp">(1,)</code> chứ không phải <code class="tp">(1)</code>.</p>"#,
            r#"<pre><code>squares = [n * n for n in range(5)]
evens = [n for n in range(10) if n % 2 == 0]
lengths = {word: len(word) for word in ["crab", "garden"]}
unique = {n % 3 for n in range(10)}
</code></pre>"#,
            r#"<p>Bóc gói là chỗ tuple hữu ích nhất. Nó làm việc «trả về nhiều giá trị» trở nên tự nhiên: hàm <code class="tp">return x, y</code>, nơi gọi <code class="tp">a, b = f()</code>. Bên dưới, thứ được trả về đúng là một tuple.</p>"#,
            r#"<pre><code>grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)          # [[1,0,0],[1,0,0],[1,0,0]] — all three!

grid = [[0] * 3 for _ in range(3)]   # three real rows
</code></pre>"#,
            r#"<h3>dict: ánh xạ khoá–giá trị</h3>"#,
            r#"<p>Dict ánh xạ <b>khoá</b> sang <b>giá trị</b>, tra cứu trung bình O(1). Khoá phải băm được — chuỗi, số, tuple thì được; list và dict thì không. Từ Python 3.7, dict giữ thứ tự chèn; đây là đặc tả ngôn ngữ, không còn là chi tiết cài đặt.</p>"#,
            r#"<p>Truy cập bằng ngoặc vuông với khoá không tồn tại sẽ ném <code class="tp">KeyError</code>; dùng <code class="tp">.get()</code> thì trả <code class="kw">None</code> hoặc giá trị mặc định bạn chọn. Để đếm số lần xuất hiện, <code class="tp">.get(word, 0) + 1</code> là cách rõ nhất; để gộp hai dict, dùng toán tử <code class="tp">|</code> (3.9+) hoặc <code class="tp">.update()</code>.</p>"#,
            r#"<h3>set: khử trùng lặp và phép tập hợp</h3>"#,
            r#"<p>Set là container không thứ tự, không trùng. Hai công dụng rất rõ: <b>khử trùng lặp</b> và <b>kiểm tra thành viên</b> (trung bình O(1), nhanh hơn nhiều so với <code class="kw">in</code> trên list). Nó cũng hỗ trợ giao, hợp, hiệu, hiệu đối xứng.</p>"#,
            r#"<p>Set rỗng chỉ viết được là <code class="tp">set()</code> — <code class="tp">{}</code> là dict rỗng, đây là cái bẫy đầu tiên của người mới. Phần tử của set cũng phải băm được, nên không đặt list vào được.</p>"#,
            r#"<h3>Comprehension: dựng container trong một bước</h3>"#,
            r#"<p>Comprehension là cú pháp đặc trưng nhất của Python: trong một cặp ngoặc vuông, viết «làm gì với mỗi phần tử» và «giữ những phần tử nào», thế là có danh sách. Nó nhanh hơn, ngắn hơn và rõ hơn cách «tạo list rỗng rồi append».</p>"#,
            r#"<p>Bản ngoặc tròn <code class="tp">(n for n in nums)</code> cho <b>generator</b>: tính lười, không chiếm bộ nhớ, nhưng chỉ duyệt được một lần. Bản ngoặc nhọn <code class="tp">{n for n in nums}</code> cho set. Ba loại ngoặc, ba loại container.</p>"#,
            r#"<h3>Lát cắt</h3>"#,
            r#"<p>Cú pháp là <code class="tp">seq[start:stop:step]</code>, điểm kết thúc không được tính. Cả ba phần đều bỏ được. Bước âm thì đi ngược. Lát cắt đúng cho list, chuỗi và tuple.</p>"#,
    ],
};

pub const VI_CH04: Article = Article {
    chapter_id: "functions",
    lang: "vi",
    title: "Xưởng của hàm",
    paragraphs: &[
            r#"<p>Hàm là cách gói một đoạn logic, đặt tên cho nó và dùng lại. Giá trị không chỉ ở «viết ít hơn» mà ở <b>cái tên</b>: một đoạn logic có tên thì bàn luận được, kiểm thử được, thay thế được; không có tên thì chỉ có thể sao chép.</p>"#,
            r#"<pre><code>def double(n):
    return n * 2

def greet(name):
    print(f"Hello, {name}!")     # returns None

print(double(21))                # 42
print(greet("Ferris"))           # prints, then None
</code></pre>"#,
            r#"<h3>def và giá trị trả về</h3>"#,
            r#"<pre><code>def add(item, bucket=[]):        # BUG: shared list
    bucket.append(item)
    return bucket

print(add(1))                    # [1]
print(add(2))                    # [1, 2]  — not [2]!

def add_ok(item, bucket=None):   # the idiom
    if bucket is None:
        bucket = []
    bucket.append(item)
    return bucket
</code></pre>"#,
            r#"<p>Dùng <code class="kw">def</code> để định nghĩa, tham số trong ngoặc, thân hàm thụt lề. Hàm không có <code class="kw">return</code> trả về <code class="kw">None</code>; hàm có <code class="kw">return</code> kết thúc ngay khi gặp nó.</p>"#,
            r#"<pre><code>def total(*numbers):
    return sum(numbers)

def show(**options):
    for key, value in options.items():
        print(key, value)

print(total(1, 2, 3))            # 6
show(color="orange", size=3)

pair = (4, 5)
print(total(*pair))              # 9 — unpacking at the call
</code></pre>"#,
            r#"<p><code class="kw">return</code> trả về nhiều giá trị bằng cách viết dấu phẩy — thực chất là một tuple. Nơi gọi bóc gói được: <code class="tp">a, b = f()</code>. Điều này khiến «tiện thể trả về trạng thái» không cần thêm kiểu dữ liệu.</p>"#,
            r#"<pre><code>score = 0

def add_point():
    global score          # without this: UnboundLocalError
    score += 1

def counter():
    count = 0
    def step():
        nonlocal count    # without this: UnboundLocalError
        count += 1
        return count
    return step
</code></pre>"#,
            r#"<h3>Bốn loại tham số</h3>"#,
            r#"<pre><code>def multiplier(factor):
    def apply(n):
        return n * factor      # `factor` lives in the closure
    return apply

triple = multiplier(3)
print(triple(7))               # 21
</code></pre>"#,
            r#"<p>Tham số của Python linh hoạt hơn hầu hết ngôn ngữ, theo thứ tự: vị trí, mặc định, <code class="tp">*args</code>, chỉ-từ-khoá, <code class="tp">**kwargs</code>. Hai loại đầu dùng hằng ngày; ba loại sau xuất hiện khi viết thư viện hoặc hàm bọc.</p>"#,
            r#"<pre><code>import functools

def logger(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("calling", func.__name__)
        return func(*args, **kwargs)
    return wrapper

@logger
def cast(spell):
    return f"casting {spell}"

print(cast("fire"))
</code></pre>"#,
            r#"<p><code class="tp">*extras</code> gom các tham số vị trí dư vào một tuple; <code class="tp">**meta</code> gom các tham số từ khoá dư vào một dict; còn tham số viết sau <code class="tp">*extras</code> trở thành <b>chỉ-từ-khoá</b>, buộc nơi gọi phải viết tên. Thiết kế này làm API khó bị dùng sai hơn.</p>"#,
            r#"<pre><code>def factorial(n):
    if n &lt;= 1:            # base case
        return 1
    return n * factorial(n - 1)

print(factorial(5))       # 120
</code></pre>"#,
            r#"<h3>Cái bẫy của tham số mặc định</h3>"#,
            r#"<pre><code>def area(width: float, height: float) -&gt; float:
    """Return the area of a rectangle."""
    return width * height

print(area.__doc__)
print(sorted(["crab", "garden", "fig"], key=len))
</code></pre>"#,
            r#"<p>Giá trị mặc định chỉ được tính <b>một lần</b> lúc định nghĩa hàm, không phải mỗi lần gọi. Vì thế đối tượng thay đổi được (list, dict, set) làm mặc định sẽ được chia sẻ giữa các lần gọi. Đây là cái bẫy nổi tiếng nhất của Python, và nó không báo lỗi — chỉ lặng lẽ tích luỹ dữ liệu.</p>"#,
            r#"<p>Cách sửa rất đơn giản: mặc định là <code class="kw">None</code>, trong thân hàm kiểm tra rồi tạo mới. Bất cứ chỗ nào mặc định là <code class="tp">[]</code>, <code class="tp">{}</code> hay <code class="tp">set()</code> đều đáng dừng lại nhìn.</p>"#,
            r#"<h3>Phạm vi: LEGB</h3>"#,
            r#"<p>Python tìm tên theo bốn tầng: <b>L</b>ocal, <b>E</b>nclosing, <b>G</b>lobal, <b>B</b>uiltin. Tìm thấy là dừng. Gán trong hàm tạo ràng buộc cục bộ, nên «đọc rồi ghi cùng tên» sẽ lỗi.</p>"#,
            r#"<p>Sửa biến toàn cục cần khai báo <code class="kw">global</code>; sửa biến của hàm ngoài cần <code class="kw">nonlocal</code>. Nhưng cách tốt hơn thường là <b>không</b> làm vậy: truyền trạng thái vào bằng tham số và trả ra bằng giá trị. Trạng thái toàn cục thay đổi được là nơi sinh ra mọi lỗi kỳ quái.</p>"#,
            r#"<h3>Hàm là công dân hạng nhất</h3>"#,
            r#"<p>Trong Python, hàm là đối tượng: gán vào biến, đặt vào list, truyền làm tham số, trả về từ hàm. Đó là «hàm hạng nhất», và nó làm cho <code class="tp">sorted(key=...)</code>, <code class="tp">map</code>, callback trở nên tự nhiên.</p>"#,
            r#"<p><code class="kw">lambda</code> là hàm ẩn danh, chỉ viết được <b>một biểu thức</b>, không có câu lệnh. Nó hợp cho «dùng tạm», như khoá sắp xếp. Nếu logic dài hơn một dòng, hãy viết <code class="kw">def</code> và đặt tên — đọc được quan trọng hơn ngắn.</p>"#,
            r#"<h3>Decorator: thêm hành vi mà không sửa thân hàm</h3>"#,
    ],
};

pub const VI_CH05: Article = Article {
    chapter_id: "strings",
    lang: "vi",
    title: "Cuộn giấy văn bản",
    paragraphs: &[
            r#"<p>Chuỗi là kênh duy nhất giữa chương trình và con người. Log, thông báo lỗi, giao diện, tên tệp, thân yêu cầu HTTP — mọi thứ bạn đọc được đều là chuỗi. Mô hình chuỗi của Python rất sạch: <b>dãy điểm mã Unicode bất biến</b>.</p>"#,
            r#"<pre><code>name = "Ferris"
print(name[0], name[-1])     # F s
print(len(name))             # 6
print(len("🦀".encode()))     # 4 — bytes, not characters

# name[0] = "f"              # TypeError: immutable
upper = name.upper()         # a new string
</code></pre>"#,
            r#"<h3>str là dãy điểm mã Unicode</h3>"#,
            r#"<pre><code>word = "garden"
print(word[1:4])       # "ard"
print(word[:3])        # "gar"
print(word[-2:])       # "en"
print(word[::-1])      # "nedrag"
print(word[::2])       # "grdn"
</code></pre>"#,
            r#"<p>Trong Python 3, <code class="kw">str</code> là văn bản, <code class="kw">bytes</code> là byte. Phân biệt này cứng: không nối trực tiếp byte với văn bản, phải mã hoá hoặc giải mã tường minh. Trông phiền, nhưng nó xoá bỏ cả một lớp lỗi «vì sao tiếng Việt thành ký tự lạ».</p>"#,
            r#"<pre><code>raw = "  Ferris the Crab  "
print(raw.strip())              # "Ferris the Crab"
print(raw.lstrip())             # strips the left side only
print(raw.lower().count("r"))   # 3

print("straße".casefold())      # "strasse"
print("a-b-c".replace("-", "+"))
</code></pre>"#,
            r#"<p><code class="tp">len()</code> đếm <b>điểm mã</b>, không phải byte và cũng không phải «chữ nhìn thấy». Với tiếng Việt có dấu, một chữ có thể là một điểm mã hoặc hai (ký tự gốc cộng dấu kết hợp), nên <code class="tp">len()</code> có thể lớn hơn trực giác.</p>"#,
            r#"<pre><code>path = "notes.txt"
print(path.endswith((".txt", ".md")))   # True
print("hello ferris".find("ferris"))    # 6
print("hello ferris".count("l"))        # 2
</code></pre>"#,
            r#"<h3>Chỉ số và lát cắt</h3>"#,
            r#"<pre><code>line = "fire,ice,wind"
parts = line.split(",")         # ['fire', 'ice', 'wind']
print(" + ".join(parts))        # fire + ice + wind

print("a  b   c".split())       # ['a', 'b', 'c'] — any whitespace
print("a  b".split(" "))        # ['a', '', 'b'] — exact separator
</code></pre>"#,
            r#"<p>Chuỗi hỗ trợ chỉ số và lát cắt như list, cũng từ 0, cũng cho chỉ số âm, cũng không tính điểm kết thúc. Vì bất biến, lát cắt luôn trả về chuỗi mới, chuỗi gốc không đổi.</p>"#,
            r#"<pre><code>price = 1234.5
name = "crab"
print(f"{name:&gt;10}|")        # right-aligned in 10 columns
print(f"{name:*^10}|")       # centered, padded with *
print(f"{price:,.2f}")       # 1,234.50
print(f"{0.875:.1%}")        # 87.5%
print(f"{42:08b}")           # 00101010 — binary, zero-padded
</code></pre>"#,
            r#"<p>Tất cả phương thức chuỗi đều như vậy — chúng <b>trả về giá trị mới</b>, không sửa tại chỗ. Nên viết <code class="tp">s.upper()</code> trên một dòng riêng là vô nghĩa; bạn phải gán lại hoặc dùng kết quả.</p>"#,
            r#"<pre><code>print("line1\nline2")
print("C:\\temp\\new")        # escaped backslashes
print(r"C:\temp\new")        # raw: exactly as written

poem = """Roses are red,
Violets are blue."""
</code></pre>"#,
            r#"<h3>Những phương thức dùng nhiều nhất</h3>"#,
            r#"<pre><code>text = "Привет, 🦀"
data = text.encode("utf-8")     # bytes
print(len(text), len(data))      # 9 characters, 14 bytes
print(data.decode("utf-8"))      # back to text

print("e" == "é")               # False
import unicodedata
print(unicodedata.normalize("NFC", "e\u0301") == "é")   # True
</code></pre>"#,
            r#"<p><code class="tp">strip()</code> bỏ khoảng trắng hai đầu (có cả <code class="tp">lstrip</code>/<code class="tp">rstrip</code>); <code class="tp">replace</code> thay mọi chỗ xuất hiện; <code class="tp">find</code> trả chỉ số hoặc <code class="tp">-1</code>, còn <code class="tp">index</code> ném <code class="tp">ValueError</code> khi không thấy. Chọn cái nào là quyết định về ngữ nghĩa.</p>"#,
            r#"<h3>Tách và nối</h3>"#,
            r#"<p><code class="tp">split()</code> không tham số tách theo <b>mọi khoảng trắng</b> và bỏ chuỗi rỗng — thường là thứ bạn muốn với dữ liệu người dùng. Có tham số thì tách chính xác theo dấu phân cách, và dấu liên tiếp tạo ra chuỗi rỗng. <code class="tp">join</code> là phép ngược, chú ý hướng gọi: dấu phân cách đứng trước.</p>"#,
            r#"<p>Mỗi dòng đọc từ tệp đều mang theo <code class="tp">\n</code> ở cuối. Quên <code class="tp">.strip()</code> là phép so sánh của bạn sẽ không bao giờ đúng — đây là lỗi kinh điển đầu tiên khi đọc tệp văn bản.</p>"#,
            r#"<h3>f-string và chỉ định dạng</h3>"#,
            r#"<p>f-string ra đời từ 3.6 và giờ là cách mặc định để dựng thông điệp. Nó ngắn hơn, nhanh hơn, rõ hơn <code class="tp">%</code> và <code class="tp">.format()</code>, vì biểu thức nằm ngay chỗ nó xuất hiện. Sau dấu hai chấm là chỉ định dạng: độ rộng, căn lề, độ chính xác, cơ số, dấu phân cách nghìn.</p>"#,
            r#"<p>Dạng tổng quát là <code class="tp">[[fill]align][sign][width][,][.precision][type]</code>. Nhớ vài cái hay dùng là đủ: <code class="tp">.2f</code> hai chữ số thập phân, <code class="tp">:&gt;8</code> căn phải rộng 8, <code class="tp">:,</code> phân cách nghìn, <code class="tp">:.1%</code> phần trăm một chữ số.</p>"#,
            r#"<h3>Mã hoá: khi nào phải xử lý tường minh</h3>"#,
            r#"<p><code class="tp">open()</code> của Python 3 dùng bảng mã của nền tảng, trên Windows thường là GBK chứ không phải UTF-8. Nghĩa là cùng một tệp có thể đọc được trên máy này và lỗi trên máy khác. Hãy <b>luôn</b> ghi rõ <code class="tp">encoding="utf-8"</code>.</p>"#,
    ],
};

pub const VI_CH06: Article = Article {
    chapter_id: "oop",
    lang: "vi",
    title: "Đền thờ của lớp",
    paragraphs: &[
            r#"<p>Lớp là công cụ buộc <b>dữ liệu</b> và <b>hành vi trên dữ liệu đó</b> lại với nhau. Nó không phải nghi thức hướng đối tượng, mà là cách tổ chức: khi bạn thấy vài hàm luôn phải truyền cùng một nhóm biến, đó là dấu hiệu có một lớp đang chờ.</p>"#,
            r#"<pre><code>class Crab:
    species = "crab"            # class attribute, shared

    def __init__(self, name):
        self.name = name        # instance attribute

a = Crab("Ferris")
b = Crab("Pinchy")
print(a.species, b.species)     # crab crab
print(a.name, b.name)           # Ferris Pinchy
</code></pre>"#,
            r#"<h3>class và instance</h3>"#,
            r#"<pre><code>class Bag:
    def __init__(self, items=None):
        self.items = list(items) if items else []

    def add(self, item):
        self.items.append(item)
        return self

bag = Bag(["rope"]).add("torch")
print(bag.items)                # ['rope', 'torch']
</code></pre>"#,
            r#"<p><code class="kw">class</code> định nghĩa một kiểu; gọi nó cho ra instance. Thuộc tính lớp thuộc về lớp và mọi instance chia sẻ; thuộc tính instance gắn qua <code class="tp">self</code> trong <code class="tp">__init__</code> và mỗi instance có bản riêng. Khác biệt này là gốc của nhiều lỗi «vì sao mọi đối tượng đều đổi».</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self, name):
        self.name = name

    def wave(self):                     # instance method
        return f"{self.name} waves"

    @classmethod
    def from_text(cls, text):           # alternative constructor
        return cls(text.strip().title())

    @staticmethod
    def is_valid(name):                 # plain helper
        return bool(name)

print(Crab.from_text("  ferris ").name)   # Ferris
print(Crab.is_valid(""))                  # False
</code></pre>"#,
            r#"<p>Lưu ý: nếu bạn viết <code class="tp">g.kind = "bot"</code>, đó là tạo <b>thuộc tính instance</b> che thuộc tính lớp, các instance khác không đổi. Muốn đổi giá trị dùng chung, phải gán <code class="tp">Guardian.kind = "bot"</code>.</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self, name):
        self.name = name

    def greet(self):
        return f"hi, {self.name}"

class KingCrab(Crab):
    def __init__(self, name, crown=True):
        super().__init__(name)          # run the parent's setup
        self.crown = crown

    def greet(self):
        return super().greet() + " 👑"

print(KingCrab("Ferris").greet())        # hi, Ferris 👑
</code></pre>"#,
            r#"<h3>__init__ và self</h3>"#,
            r#"<pre><code>class Bag:
    def __init__(self, items):
        self.items = list(items)

    def __len__(self):
        return len(self.items)

    def __getitem__(self, index):
        return self.items[index]

    def __eq__(self, other):
        return isinstance(other, Bag) and self.items == other.items

bag = Bag([1, 2, 3])
print(len(bag), bag[0], bag == Bag([1, 2, 3]))   # 3 1 True
</code></pre>"#,
            r#"<p><code class="tp">__init__</code> không phải hàm khởi tạo mà là <b>phương thức khởi tạo giá trị</b>: đối tượng đã được <code class="tp">__new__</code> tạo ra, <code class="tp">__init__</code> chỉ điền nội dung. Nó không nên trả về gì (trả về khác <code class="kw">None</code> sẽ ném <code class="tp">TypeError</code>).</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self):
        self._energy = 100

    @property
    def energy(self):
        return self._energy

    @energy.setter
    def energy(self, value):
        if value &lt; 0:
            raise ValueError("energy cannot be negative")
        self._energy = value

crab = Crab()
crab.energy = 50
print(crab.energy)          # 50
</code></pre>"#,
            r#"<p><code class="tp">self</code> chính là instance, là tham số đầu tiên của phương thức, do Python tự truyền vào. <code class="tp">c.bump()</code> thực chất gọi <code class="tp">Counter.bump(c)</code>. Tên <code class="tp">self</code> chỉ là quy ước, nhưng đừng là người đầu tiên phá nó.</p>"#,
            r#"<pre><code>from dataclasses import dataclass, field

@dataclass
class Crab:
    name: str
    energy: int = 100
    spells: list = field(default_factory=list)

a = Crab("Ferris")
b = Crab("Ferris")
print(a)                 # Crab(name='Ferris', energy=100, spells=[])
print(a == b)            # True — compares by value
</code></pre>"#,
            r#"<h3>Ba loại phương thức</h3>"#,
            r#"<p>Phương thức instance nhận <code class="tp">self</code>; phương thức lớp trang trí bằng <code class="tp">@classmethod</code>, nhận lớp (theo lệ gọi là <code class="tp">cls</code>), hay dùng làm «hàm khởi tạo thay thế»; phương thức tĩnh trang trí bằng <code class="tp">@staticmethod</code>, không nhận <code class="tp">self</code> cũng không nhận <code class="tp">cls</code>.</p>"#,
            r#"<p>Chọn loại nào? Cần dữ liệu instance → instance. Cần tạo instance hoặc đọc trạng thái lớp → lớp. Không cần cả hai → tĩnh (hoặc viết hàm ở cấp module cho gọn).</p>"#,
            r#"<h3>Thuộc tính và @property</h3>"#,
            r#"<p>Python không có từ khoá <code class="kw">private</code>. Quy ước là thêm một gạch dưới để nói «dùng nội bộ», hai gạch dưới thì kích hoạt đổi tên, nhưng không có bảo vệ thật. Muốn kiểm soát đọc ghi, dùng <code class="tp">@property</code> để biến phương thức thành thuộc tính.</p>"#,
            r#"<p><code class="tp">@property</code> cho nơi gọi viết <code class="tp">a.balance</code> thay vì <code class="tp">a.get_balance()</code> — đọc như dữ liệu nhưng bên dưới có thể là logic. Giá trị lớn nhất của nó là <b>tiến hoá được</b>: bắt đầu bằng thuộc tính thường, sau này cần kiểm tra thì đổi thành property, code nơi gọi không phải sửa một dòng.</p>"#,
            r#"<h3>Kế thừa và super()</h3>"#,
            r#"<p>Kế thừa khai báo bằng <code class="tp">class Child(Parent)</code>. Lớp con thừa hưởng phương thức, ghi đè được, và gọi được bản của lớp cha qua <code class="tp">super()</code>. Python hỗ trợ đa kế thừa, thứ tự phân giải (MRO) do thuật toán C3 quyết định, xem được bằng <code class="tp">Cls.__mro__</code>.</p>"#,
            r#"<p><code class="tp">super()</code> không phải bí danh của «lớp cha» mà là «lớp kế tiếp trong MRO». Với đơn kế thừa hai thứ tương đương; với đa kế thừa khác biệt này rất quan trọng. Quên gọi <code class="tp">super().__init__()</code> là lỗi phổ biến nhất của lớp con.</p>"#,
            r#"<h3>Dataclass: bớt code nhàm chán</h3>"#,
            r#"<p>Nếu toàn bộ việc của lớp là «chứa vài trường», viết tay <code class="tp">__init__</code>, <code class="tp">__repr__</code>, <code class="tp">__eq__</code> là lãng phí. <code class="tp">@dataclass</code> sinh hộ chúng, và còn sinh được cả sắp xếp và bản bất biến.</p>"#,
    ],
};

pub const VI_CH07: Article = Article {
    chapter_id: "errors",
    lang: "vi",
    title: "Toà án ngoại lệ",
    paragraphs: &[
            r#"<p>Chương trình sẽ thất bại. Tệp không tồn tại, mạng đứt, người dùng gõ «abc» trong khi bạn cần số. Câu trả lời của Python là <b>ngoại lệ</b>: lỗi không phải giá trị trả về mà là luồng điều khiển, nổi lên theo ngăn xếp gọi cho tới khi có <code class="kw">except</code> bắt lấy, hoặc làm sập chương trình và in traceback.</p>"#,
            r#"<pre><code>Traceback (most recent call last):
  File "garden.py", line 7, in &lt;module&gt;
    plant("oak")
  File "garden.py", line 3, in plant
    return soil[name]
KeyError: 'oak'
</code></pre>"#,
            r#"<h3>try / except / else / finally</h3>"#,
            r#"<pre><code>def parse(text):
    try:
        value = int(text)
    except ValueError:
        print("not a number")
        return None
    else:
        print("parsed fine")     # only on success
        return value
    finally:
        print("done")            # always

print(parse("42"))
print(parse("abc"))
</code></pre>"#,
            r#"<p><code class="kw">try</code> bọc đoạn có thể thất bại, <code class="kw">except</code> bắt loại ngoại lệ cụ thể, <code class="kw">else</code> chạy khi không có ngoại lệ, <code class="kw">finally</code> chạy dù thế nào. Phân công rõ: <code class="kw">else</code> cho «việc chỉ nên làm khi thành công», <code class="kw">finally</code> cho «việc phải dọn dẹp».</p>"#,
            r#"<pre><code>try:
    data = int("abc")
except ValueError as err:       # bind the object
    print("bad value:", err)
except (TypeError, KeyError):   # several types, one handler
    print("bad shape")
except Exception as err:        # last resort, still named
    print("unexpected:", type(err).__name__)
</code></pre>"#,
            r#"<p>Chú ý: trong <code class="kw">try</code> chỉ nên đặt một hai dòng <b>thật sự có thể thất bại</b>. Nhét cả thân hàm vào đó là bạn không còn biết ngoại lệ đến từ bước nào, và dễ bắt nhầm thứ mình không muốn bắt.</p>"#,
            r#"<pre><code>def withdraw(balance, amount):
    if amount &lt;= 0:
        raise ValueError(f"amount must be positive, got {amount}")
    if amount &gt; balance:
        raise ValueError(f"insufficient funds: {balance} &lt; {amount}")
    return balance - amount

try:
    withdraw(10, 50)
except ValueError as err:
    print("refused:", err)
</code></pre>"#,
            r#"<h3>Chỉ bắt thứ bạn xử lý được</h3>"#,
            r#"<pre><code>class GardenError(Exception):
    """Base class for all garden failures."""

class PlotTaken(GardenError):
    def __init__(self, plot):
        super().__init__(f"plot {plot} is already taken")
        self.plot = plot

try:
    raise PlotTaken(7)
except GardenError as err:
    print(type(err).__name__, err, err.plot)
</code></pre>"#,
            r#"<p><code class="kw">except:</code> trần hoặc <code class="kw">except Exception:</code> sẽ nuốt <b>mọi thứ</b>, kể cả <code class="tp">NameError</code> do bạn gõ sai tên biến. Kết quả là chương trình lặng lẽ làm sai, còn bạn mất ba ngày tìm lỗi.</p>"#,
            r#"<pre><code>def mean(values):
    assert values, "mean() of an empty sequence"
    return sum(values) / len(values)

print(mean([1, 2, 3]))       # 2.0
</code></pre>"#,
            r#"<p><code class="kw">as exc</code> gắn đối tượng ngoại lệ vào một cái tên để bạn đọc <code class="tp">args</code>, <code class="tp">filename</code>… Muốn ném lại, dùng <code class="kw">raise</code> trần — nó giữ nguyên traceback gốc; <code class="kw">raise exc</code> thì đặt lại vị trí traceback, thường không phải điều bạn muốn.</p>"#,
            r#"<pre><code>with open("notes.txt", "w", encoding="utf-8") as file:
    file.write("Ferris was here\n")

class Gate:
    def __enter__(self):
        print("open")
        return self
    def __exit__(self, exc_type, exc, tb):
        print("close")
        return False        # False = do not swallow exceptions

with Gate():
    print("inside")
</code></pre>"#,
            r#"<h3>Ngoại lệ tự định nghĩa</h3>"#,
            r#"<pre><code>from pathlib import Path
import json

path = Path("data") / "bag.json"
path.parent.mkdir(parents=True, exist_ok=True)

with path.open("w", encoding="utf-8") as fh:
    json.dump({"coins": 10}, fh)

with path.open(encoding="utf-8") as fh:
    bag = json.load(fh)

text = json.dumps(bag)          # dict -&gt; str
same = json.loads(text)         # str -&gt; dict
</code></pre>"#,
            r#"<p>Khi module của bạn có kiểu thất bại riêng, định nghĩa lớp ngoại lệ riêng rõ hơn nhiều so với trả mã lỗi. Kế thừa <code class="tp">Exception</code> (không phải <code class="tp">BaseException</code>), đặt một lớp gốc có nghĩa, và nơi gọi bắt được theo độ chi tiết mong muốn.</p>"#,
            r#"<pre><code># EAFP
try:
    coins = bag["coins"]
except KeyError:
    coins = 0

# LBYL — more lines, two lookups, still racy in concurrent code
if "coins" in bag:
    coins = bag["coins"]
else:
    coins = 0
</code></pre>"#,
            r#"<p>Một lớp gốc cho phép vừa bắt chính xác (<code class="tp">except SeedMissing</code>) vừa bắt thô (<code class="tp">except GardenError</code>), mà nơi gọi không cần biết chi tiết nội bộ. Đây là cách chuẩn khi thiết kế thư viện.</p>"#,
            r#"<h3>with: giao việc dọn dẹp cho ngôn ngữ</h3>"#,
            r#"<p>Mở tệp, lấy khoá, mở kết nối — đều phải giải phóng, kể cả khi giữa chừng có ngoại lệ. Viết <code class="kw">try/finally</code> tay làm được nhưng dễ sót. <code class="kw">with</code> biến điều đó thành bảo đảm cú pháp: ra khỏi khối là <code class="tp">__exit__</code> chắc chắn chạy.</p>"#,
            r#"<p>Mọi đối tượng có <code class="tp">__enter__</code> và <code class="tp">__exit__</code> đều dùng được với <code class="kw">with</code> — gọi là context manager. Tự viết rất dễ: dùng <code class="tp">contextlib.contextmanager</code> trang trí một generator, phần trước <code class="kw">yield</code> là vào, phần sau là ra.</p>"#,
            r#"<h3>Ba điều khi đọc tệp</h3>"#,
            r#"<p>Một, luôn dùng <code class="kw">with</code>. Hai, luôn ghi <code class="tp">encoding="utf-8"</code>. Ba, duyệt tệp theo từng dòng thay vì <code class="tp">.read()</code> cả tệp — cách đầu dùng bộ nhớ hằng số, cách sau ăn hết bộ nhớ với tệp lớn.</p>"#,
            r#"<p>Và nhớ <code class="tp">line.strip()</code>. Iterator tệp trả về mỗi dòng kèm <code class="tp">\n</code> ở cuối; không xử lý thì phép đếm của bạn dư một ký tự và phép so sánh không bao giờ đúng.</p>"#,
    ],
};

pub const VI_CH08: Article = Article {
    chapter_id: "pythonic",
    lang: "vi",
    title: "Con đường Python chính hiệu",
    paragraphs: &[
            r#"<p>«Pythonic» không phải từ huyền bí. Nó nghĩa là <b>viết thuận theo ý đồ thiết kế của ngôn ngữ</b>: dùng chân lý thay vì độ dài, dùng duyệt thay vì chỉ số, dùng bóc gói thay vì biến tạm, dùng thư viện chuẩn thay vì vòng lặp tự viết.</p>"#,
            r#"<pre><code>spells = ["fire", "ice"]
it = iter(spells)         # iterator
print(next(it))           # fire
print(next(it))           # ice
print(next(it, "none"))   # none — default instead of StopIteration

for spell in spells:      # exactly the protocol above
    print(spell)
</code></pre>"#,
            r#"<h3>Dùng chân lý, đừng so với rỗng</h3>"#,
            r#"<pre><code>def countdown(n):
    while n &gt; 0:
        yield n
        n -= 1

print(list(countdown(3)))     # [3, 2, 1]

def read_lines(path):
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            yield line.rstrip()
</code></pre>"#,
            r#"<p>Container rỗng, chuỗi rỗng, <code class="kw">0</code>, <code class="kw">None</code> đều là giả. Nên khi hỏi «có nội dung không», chỉ cần <code class="kw">if items:</code>. Viết <code class="kw">if len(items) &gt; 0:</code> là dư ba lớp: gọi hàm, so sánh, và đọc thêm hai từ.</p>"#,
            r#"<pre><code>total = sum(n * n for n in range(10))        # lazy
names = ", ".join(w.upper() for w in ["a", "b"])
first_big = next(n for n in range(100) if n % 17 == 0)
</code></pre>"#,
            r#"<p>Nhưng hãy phân biệt hai câu hỏi: <code class="kw">if x:</code> hỏi «x có phải chân lý», <code class="kw">if x is not None:</code> hỏi «x có được gán hay không». Khi <code class="kw">0</code> và <code class="tp">""</code> là giá trị hợp lệ, bạn buộc phải dùng cách thứ hai.</p>"#,
            r#"<pre><code>parts = ["1", "2", "3"]
print(list(map(int, parts)))                  # [1, 2, 3]
print([int(p) for p in parts])                # same, more explicit

print(list(filter(None, [0, 1, "", "x"])))    # [1, 'x']
print([x for x in [0, 1, "", "x"] if x])      # same
</code></pre>"#,
            r#"<h3>enumerate và zip thay cho chỉ số</h3>"#,
            r#"<pre><code>words = ["Crab", "garden", "fig"]
print(sorted(words, key=str.lower))
print(sorted(words, key=len, reverse=True))

people = [("Ferris", 3), ("Pinchy", 1)]
print(sorted(people, key=lambda p: p[1]))

from operator import itemgetter
print(sorted(people, key=itemgetter(1)))
</code></pre>"#,
            r#"<p>Khi cần chỉ số, <code class="tp">for i in range(len(x))</code> là cách viết kém tự nhiên nhất. Nó chậm, dài, và sai nếu bạn sửa danh sách trong lúc duyệt. <code class="kw">enumerate</code> cho cả chỉ số lẫn giá trị; <code class="kw">zip</code> đi song song nhiều dãy.</p>"#,
            r#"<pre><code>numbers = [2, 4, 6]
print(all(n % 2 == 0 for n in numbers))   # True
print(any(n &gt; 5 for n in numbers))        # True

print(all([]))    # True  — vacuously true
print(any([]))    # False
</code></pre>"#,
            r#"<p><code class="kw">zip</code> dừng ở dãy ngắn nhất, không báo lỗi — thường là điều bạn muốn, nhưng nếu bạn tin hai dãy bằng nhau thì hãy kiểm tra. Từ Python 3.10 có <code class="tp">zip(a, b, strict=True)</code>, lệch độ dài là ném ngoại lệ.</p>"#,
            r#"<pre><code>line = "ferris"
if (n := len(line)) &gt; 3:
    print("long name:", n)

while (chunk := fh.read(1024)):
    process(chunk)
</code></pre>"#,
            r#"<h3>Bóc gói</h3>"#,
            r#"<pre><code>first, *middle, last = [1, 2, 3, 4, 5]
print(first, middle, last)      # 1 [2, 3, 4] 5

(a, b), (c, d) = (1, 2), (3, 4)
print(a, b, c, d)

def draw(x, y, *, color="black"):
    return f"{color} at {x},{y}"

draw(1, 2, color="red")
</code></pre>"#,
            r#"<p>Bóc gói biến «lấy vài giá trị ra khỏi container» thành một dòng. Nó hỗ trợ lồng nhau, hỗ trợ dấu sao gom phần còn lại, hỗ trợ hoán đổi biến, và dùng được trong lời gọi hàm.</p>"#,
            r#"<pre><code># garden.py
def main():
    print("garden is running")

if __name__ == "__main__":
    main()
</code></pre>"#,
            r#"<p>Dấu sao chỉ xuất hiện một lần (nếu không sẽ không xác định được ranh giới), nhưng đặt được ở bất kỳ vị trí nào. Cú pháp này đặc biệt tiện khi phân tích tham số dòng lệnh, tách trường giao thức, hay xử lý «n phần tử đầu + phần còn lại».</p>"#,
            r#"<h3>Generator: dãy không chiếm bộ nhớ</h3>"#,
            r#"<p>Đổi ngoặc vuông của comprehension thành ngoặc tròn là bạn có generator: tính lười, mỗi lần chỉ sinh một giá trị, xử lý được cả dãy vô hạn. Cái giá là chỉ duyệt được một lần — muốn dùng lại phải <code class="tp">list()</code> để vật chất hoá.</p>"#,
            r#"<p>Đây là nguồn bối rối điển hình nhất về generator: một lần <code class="tp">sum()</code> là cạn nó, nên <code class="tp">list()</code> sau đó ra rỗng. Generator là đường ống dùng một lần, không phải container.</p>"#,
            r#"<h3>Thư viện chuẩn ở ngay đó</h3>"#,
            r#"<p>Trước khi tự viết vòng lặp, hãy nghĩ xem thư viện chuẩn có sẵn không: <code class="tp">collections.Counter</code> đếm tần suất, <code class="tp">defaultdict</code> gom nhóm, <code class="tp">itertools</code> tổ hợp và hoán vị, <code class="tp">functools.lru_cache</code> cache, <code class="tp">heapq</code> hàng đợi ưu tiên, <code class="tp">bisect</code> chèn có thứ tự.</p>"#,
            r#"<p><code class="tp">Counter</code> thay cả ba dòng «tạo dict + vòng lặp + get mặc định». <code class="tp">defaultdict</code> xoá code mẫu «khoá chưa có thì tạo list rỗng». Đây không phải khoe kỹ thuật, mà là để người đọc bớt phải phân tích một lớp logic.</p>"#,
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
    VI_CH08,

];

/// The Vietnamese edition of one chapter, if it exists.
pub fn find_vi(chapter_id: &str) -> Option<&'static Article> {
    VI_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}
