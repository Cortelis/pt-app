//! Vietnamese editions of the Rust Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Vietnamese.

use crate::articles::Article;

pub const VI_CH01: Article = Article {
    chapter_id: "basics",
    lang: "vi",
    title: "Nền tảng của Khu vườn ký ức",
    paragraphs: &[
            r#"<p>Chào mừng, lữ khách. Chương này là lớp đất mà mọi thứ khác trong Ferris Garden mọc lên từ đó. Rust nổi tiếng vì độ khó, nhưng phần lớn độ khó đó chỉ là <b>một ý tưởng duy nhất</b> được áp dụng rất nhất quán: giá trị có chủ, và quyền truy cập được kiểm tra ngay lúc biên dịch.</p>"#,
            r#"<pre><code>let harvest = {
    let seeds = 3;
    seeds * 4          // no semicolon: this is the block's value
};                     // harvest == 12
</code></pre>"#,
            r#"<p>Một cách nghĩ hữu ích: Rust kiểm tra <b>hình dạng</b> của dữ liệu, không chỉ kiểu. Một <code class="tp">String</code> đã bị di chuyển không còn «hình dạng» hợp lệ để dùng, và trình biên dịch thấy điều đó.</p>"#,
            r#"<pre><code>let level: u8 = 7;          // 0..=255
let price: f64 = 12.5;      // default float
let awake: bool = true;     // strictly true | false
let crab: char = '🦀';      // full Unicode scalar, 4 bytes
</code></pre>"#,
            r#"<h3>Bất biến là mặc định</h3>"#,
            r#"<pre><code>let n = 42;
let m = n;          // Copy: n is still alive
let s = String::from(\"Ferris\");
let t = s.clone();  // explicit: s is still alive
// let u = s;       // would MOVE s — s dies here
</code></pre>"#,
            r#"<p>Vì vậy phần lớn lỗi Rust là lỗi <i>thiết kế</i> chứ không phải lỗi cú pháp. Khi trình biên dịch phàn nàn, nó thường đang nói: «quyền sở hữu ở đây chưa rõ».</p>"#,
            r#"<pre><code>let mut mana = String::from(\"full\");
let r1 = &amp;mana;
mana.push('?');      // ✗ E0502: r1 is still read below
println!(\"{r1}\");    // last use of r1
// swap the two lines above — and the code compiles!
</code></pre>"#,
            r#"<p>Trong hầu hết ngôn ngữ, biến là cái bát bạn rót lại thoải mái. Rust lật ngược mặc định: <code class="kw">let</code> buộc một cái tên vào một giá trị, và cái tên đó <b>không</b> đổi được. Muốn đổi phải nói ra. Đây không phải sự khắt khe hình thức — nó là thông tin: người đọc biết ngay chỗ nào trạng thái thật sự thay đổi.</p>"#,
            r#"<pre><code>let potion = (\"heal\", 40);          // (&amp;str, i32)
let (name, power) = potion;         // destructure
let cells = [1, 2, 3];              // [i32; 3]
let mid = cells[1];                 // bounds-checked
</code></pre>"#,
            r#"<p>Hãy thử đọc thông điệp lỗi từ dưới lên: dòng cuối là kết luận, phần trên là bằng chứng. Rust là một trong số ít ngôn ngữ mà thông điệp lỗi thật sự dạy được điều gì đó.</p>"#,
            r#"<p>Đột biến không bị cấm, nó chỉ phải <b>tường minh</b>. Từ khóa <code class="kw">mut</code> tuyên bố ý định: «chỗ này SẼ thay đổi». Một tệp Rust tốt thường có rất ít <code class="kw">mut</code>, và mỗi lần xuất hiện là một chỗ đáng để đọc kỹ.</p>"#,
            r#"<p>Một thói quen tốt từ ngày đầu: đừng thêm <code class="tp">.clone()</code> để dập lỗi mượn. Hãy hiểu vì sao trình biên dịch phản đối — sửa đúng chỗ rẻ hơn nhiều so với sao chép dữ liệu khắp nơi.</p>"#,
            r#"<h3>Mọi thứ đều là biểu thức</h3>"#,
            r#"<p>Về kiểu số: mặc định <code class="tp">i32</code> cho số nguyên và <code class="tp">f64</code> cho số thực là lựa chọn đúng trong 95% trường hợp. Chỉ đổi khi bạn có lý do cụ thể về bộ nhớ hoặc giao thức.</p>"#,
            r#"<p>Rust hướng biểu thức: gần như mọi cấu trúc đều <b>cho ra một giá trị</b>. Một khối <code class="tp">{ ... }</code> là biểu thức; giá trị của nó là dòng cuối, miễn là dòng đó không có dấu chấm phẩy. Đây là lý do <code class="kw">if</code> dùng được ở vế phải của phép gán, và cũng là lý do dấu chấm phẩy thừa trong thân hàm lại đổi kiểu trả về thành <code class="tp">()</code>.</p>"#,
            r#"<p>Cuối cùng, hãy nhớ rằng <code class="tp">unsafe</code> không phải «tắt kiểm tra» mà là «tôi tự chịu trách nhiệm về phần này». Cả chương này không cần tới nó, và đó là điều bình thường.</p>"#,
            r#"<h3>Ba quy tắc vàng của quyền sở hữu</h3>"#,
            r#"<p>Nếu bạn chỉ nhớ được một câu từ chương này, hãy nhớ: giá trị có một chủ, mượn là tạm thời, và trình biên dịch là người gác cổng — không phải kẻ thù.</p>"#,
            r#"<p>1. Mỗi giá trị có đúng <b>một</b> chủ sở hữu tại mỗi thời điểm. 2. Khi chủ rời phạm vi, giá trị bị <code class="tp">drop</code> — bộ nhớ được trả lại, tệp được đóng. 3. Không có chủ thứ hai, nên không có ai giải phóng nhầm. Ba câu này thay thế toàn bộ bộ thu gom rác.</p>"#,
            r#"<p>Ngữ nghĩa di chuyển làm người mới sợ và người cũ thích. <code class="tp">String</code> giữ byte trên heap; sao chép ngầm sẽ tạo hai chủ cho một vùng nhớ, nên Rust <b>di chuyển</b> thay vì sao chép. Sau khi di chuyển, cái tên cũ không dùng được nữa — và trình biên dịch nói điều đó ngay, chứ không để bạn phát hiện lúc chạy.</p>"#,
            r#"<p>Di chuyển xảy ra ở mọi phép gán, mọi tham số truyền vào và mọi giá trị trả về — không chỉ với <code class="tp">String</code>. Một hàm nhận <code class="tp">Vec&lt;T&gt;</code> theo giá trị là hàm <b>lấy</b> vector đó; muốn giữ lại, truyền tham chiếu hoặc gọi <code class="tp">.clone()</code> một cách có ý thức.</p>"#,
            r#"<h3>Mượn và trình kiểm tra mượn</h3>"#,
            r#"<p>Tham chiếu là chìa khóa tạm thời mở vào lãnh thổ đã mượn. Giáo lý gói trong bốn chữ: <b>bí danh XOR biến thiên</b>. Bao nhiêu tham chiếu chỉ đọc cũng được, hoặc đúng một tham chiếu ghi, nhưng không bao giờ cả hai cùng lúc. Nhờ vậy đua dữ liệu là bất khả — không phải «khó xảy ra», mà là không biểu diễn được.</p>"#,
            r#"<p>Rust hiện đại làm dịu mốc thời gian: với Non-Lexical Lifetimes, một lần mượn kết thúc ở <b>lần dùng cuối</b>, không phải ở ngoặc nhọn đóng. Nên đoạn code trông như vi phạm quy tắc vẫn biên dịch được — vì trình kiểm tra mượn giỏi hơn vẻ ngoài của nó.</p>"#,
    ],
};

pub const VI_CH02: Article = Article {
    chapter_id: "flow",
    lang: "vi",
    title: "Rune của luồng và hàm",
    paragraphs: &[
            r#"<p>Một chương trình không phải đường thẳng. Nó rẽ nhánh, lặp lại, và gói các bước thành hàm có tên. Rust giữ phần này nhỏ: <code class="kw">if</code>, <code class="kw">match</code>, ba kiểu vòng lặp, và <code class="kw">fn</code>. Nhưng vì mọi thứ là biểu thức, cách chúng kết hợp lại phong phú hơn vẻ ngoài.</p>"#,
            r#"<pre><code>let mood = if hunger &gt; 8 { \"grumpy\" } else { \"sunny\" };
</code></pre>"#,
            r#"<h3>if là biểu thức</h3>"#,
            r#"<pre><code>match scroll {
    0              =&gt; println!(\"empty\"),
    1..=9          =&gt; println!(\"a few pages\"),
    n @ 10..=99    =&gt; println!(\"{n} pages\"),
    _              =&gt; println!(\"a tome!\"),
}
</code></pre>"#,
            r#"<p>Một chi tiết dễ bỏ qua: <code class="kw">match</code> không có <code class="kw">fallthrough</code>. Mỗi nhánh là một biểu thức độc lập, và nhánh đầu tiên khớp sẽ thắng — không có chuyện «rơi» sang nhánh sau như C.</p>"#,
            r#"<pre><code>match point {
    (0, y)                  =&gt; println!(\"on the Y axis: {y}\"),
    (x, y) if x == y        =&gt; println!(\"diagonal\"),
    (x, y)                  =&gt; println!(\"somewhere: {x}, {y}\"),
}
</code></pre>"#,
            r#"<p>Không có ngoặc quanh điều kiện, và ngoặc nhọn là bắt buộc. Điều kiện phải là <code class="tp">bool</code> thật sự — Rust không coi số khác 0 hay chuỗi khác rỗng là đúng. Vì <code class="kw">if</code> cho ra giá trị, bạn viết được <code class="tp">let x = if c { 1 } else { 2 };</code>, miễn là cả hai nhánh cùng kiểu.</p>"#,
            r#"<pre><code>'outer: for pot in pots {
    for seed in seeds {
        if seed.spoiled { continue 'outer; }
    }
    println!(\"{} planted\", pot);
}
</code></pre>"#,
            r#"<h3>match: so khớp có kiểm tra đầy đủ</h3>"#,
            r#"<pre><code>fn double(n: i32) -&gt; i32 { n * 2 }

fn apply(f: fn(i32) -&gt; i32, v: i32) -&gt; i32 {
    f(v)
}
</code></pre>"#,
            r#"<p>Mẫu trong <code class="kw">match</code> mạnh hơn bạn tưởng: có thể khớp khoảng <code class="tp">1..=5</code>, ràng buộc giá trị <code class="tp">n @ 1..=5</code>, hoặc bóc struct và enum cùng lúc. Đây là công cụ, không chỉ là cú pháp thay <code class="kw">switch</code>.</p>"#,
            r#"<p><code class="kw">match</code> so giá trị với từng mẫu theo thứ tự và chạy nhánh đầu tiên khớp. Điểm mạnh không phải cú pháp mà là <b>tính đầy đủ</b>: trình biên dịch biết mọi trường hợp và từ chối biên dịch nếu bạn bỏ sót. Thêm một biến thể vào <code class="kw">enum</code> là mọi <code class="kw">match</code> thiếu nhánh sẽ gãy ngay — đó là tính năng, không phải phiền toái.</p>"#,
            r#"<h3>Ba kiểu vòng lặp</h3>"#,
            r#"<p>Với <code class="kw">if let</code>, hãy nhớ nó chỉ xử lý <b>một</b> mẫu. Khi cần hai nhánh trở lên, <code class="kw">match</code> rõ ràng hơn — và trình biên dịch sẽ kiểm tra đầy đủ giúp bạn.</p>"#,
            r#"<p><code class="kw">loop</code> quay mãi cho tới khi <code class="kw">break</code>, và <code class="kw">break</code> có thể <b>trả về giá trị</b>: <code class="tp">let n = loop { break 42; };</code>. <code class="kw">while</code> kiểm tra điều kiện trước mỗi vòng. <code class="kw">for</code> bước qua một iterator — và trong Rust, <code class="kw">for</code> là lựa chọn mặc định vì nó an toàn nhất.</p>"#,
            r#"<h3>Hàm và giá trị trả về</h3>"#,
            r#"<p>Nhãn vòng lặp (<code class="tp">'outer: loop</code>) là cách thoát khỏi nhiều tầng lặp mà không cần cờ trạng thái. Dùng tiết kiệm, nhưng khi cần thì nó gọn hơn hẳn.</p>"#,
            r#"<p><code class="kw">fn</code> khai báo hàm, kiểu tham số viết sau tên, kiểu trả về sau mũi tên <code class="tp">-&gt;</code>. Giá trị trả về là biểu thức cuối cùng <b>không có</b> dấu chấm phẩy; thêm dấu chấm phẩy là đổi nghĩa thành «trả về <code class="tp">()</code>». Đây là lỗi đầu tiên của gần như mọi người học Rust.</p>"#,
            r#"<p>Hàm không trả gì thì trả <code class="tp">()</code>, viết tắt là bỏ hẳn kiểu. Không có «trả về ngầm» kiểu ngôn ngữ kịch bản: nếu bạn cần thoát giữa hàm, bạn phải dùng <code class="kw">return</code> tường minh hoặc để biểu thức cuối làm việc đó.</p>"#,
            r#"<p>Một lưu ý về hiệu năng: <code class="kw">for</code> trên một iterator thường được tối ưu tốt hơn vòng <code class="kw">while</code> với chỉ số, vì trình biên dịch loại bỏ được kiểm tra biên khi nó chứng minh được an toàn.</p>"#,
            r#"<h3>Tham chiếu trong tham số</h3>"#,
            r#"<p>Tham số nên nhận <code class="tp">&amp;str</code> thay vì <code class="tp">String</code>, và <code class="tp">&amp;[T]</code> thay vì <code class="tp">Vec&lt;T&gt;</code>, khi hàm chỉ cần đọc. Nguyên tắc này — do deref coercion hỗ trợ — khiến hàm dùng được với cả giá trị sở hữu lẫn tham chiếu, mà không phải clone gì.</p>"#,
            r#"<p>Hàm trong Rust không có tham số mặc định, nên đừng cố mô phỏng bằng <code class="tp">Option</code> cho mọi thứ. Một hàm có ba tham số <code class="tp">Option</code> là dấu hiệu nên có một struct cấu hình.</p>"#,
            r#"<h3>Đệ quy và chi phí</h3>"#,
            r#"<p>Rust cho phép đệ quy nhưng không tối ưu đệ quy đuôi. Mỗi lời gọi chiếm một khung ngăn xếp thật, nên đệ quy sâu trên dữ liệu lớn sẽ tràn ngăn xếp. Khi độ sâu không kiểm soát được, hãy viết vòng lặp với ngăn xếp tường minh.</p>"#,
    ],
};

pub const VI_CH03: Article = Article {
    chapter_id: "forms",
    lang: "vi",
    title: "Điện thờ cấu trúc và enum",
    paragraphs: &[
            r#"<p>Dữ liệu cần hình dạng. Rust cho hai công cụ: <code class="kw">struct</code> buộc nhiều trường dưới một cái tên, và <code class="kw">enum</code> nói «một trong số các khả năng». Cả hai đều là kiểu giá trị, đều mang được phương thức, và đều bị so khớp mẫu bóc ra.</p>"#,
            r#"<pre><code>struct Guardian {\n    spear: u16,\n    shield: u16,\n}\n\nlet mut hero = Guardian { spear: 12, shield: 30 };\nhero.shield -= 5;      // field access through the dot\n</code></pre>"#,
            r#"<h3>Struct</h3>"#,
            r#"<pre><code>#[derive(Debug, Clone, PartialEq, Default)]\nstruct Relic {\n    name: String,\n    power: u8,\n}\n\nlet r1 = Relic::default();\nlet r2 = r1.clone();\nprintln!(\"{:?}\", r1 == r2);   // true\n</code></pre>"#,
            r#"<p>Một điểm dễ nhầm: <code class="kw">impl</code> có thể nằm ở tệp khác với khai báo struct, miễn là cùng crate. Điều này cho phép tách phần «dữ liệu» và phần «hành vi» nếu tệp quá dài.</p>"#,
            r#"<pre><code>struct Guardian { spear: u16, shield: u16 }\n\nimpl Guardian {\n    fn new(spear: u16, shield: u16) -&gt; Self {   // associated fn\n        Self { spear, shield }\n    }\n    fn total(&amp;self) -&gt; u16 { self.spear + self.shield }  // borrows\n    fn buff(&amp;mut self) { self.spear += 1; }              // mutates\n}\n\nlet mut hero = Guardian::new(12, 30);\nhero.buff();\nprintln!(\"{}\", hero.total());    // 43\n</code></pre>"#,
            r#"<p>Struct gom các giá trị liên quan và đặt tên cho từng trường. Tên trường làm code tự giải thích — <code class="tp">point.x</code> rõ hơn <code class="tp">point.0</code> nhiều. Struct mặc định bất biến; muốn sửa trường thì chính ràng buộc phải là <code class="kw">mut</code>.</p>"#,
            r#"<pre><code>enum Door {\n    Locked,\n    Guarded(Guardian),\n    Open { visits: u32 },\n}\n\nlet gate = Door::Guarded(hero);\n</code></pre>"#,
            r#"<p>Có ba loại struct: có tên trường, tuple struct (<code class="tp">struct Point(f64, f64);</code>) và unit struct không có gì. Loại thứ hai hữu ích khi bạn muốn một kiểu mới bọc một giá trị mà không cần tên trường — và nó vẫn tạo ra kiểu riêng, nên không trộn lẫn với <code class="tp">f64</code> trần.</p>"#,
            r#"<pre><code>let relic: Option&lt;Relic&gt; = Some(Relic { name: \"🦀\".into(), power: 9 });\n\nlet power = relic\n    .map(|r| r.power)          // Option&lt;u8&gt;\n    .filter(|p| *p &gt; 5)        // keep the strong ones\n    .unwrap_or(0);             // 9\n</code></pre>"#,
            r#"<p>Về bộ nhớ: struct không có con trỏ thì nằm gọn trên ngăn xếp, và kích thước của nó được biết lúc biên dịch. Đây là lý do Rust không cần «object header» như ngôn ngữ hướng đối tượng cổ điển.</p>"#,
            r#"<h3>Cú pháp cập nhật</h3>"#,
            r#"<p><code class="tp">..base</code> sao chép các trường còn lại từ một instance cho sẵn. Cẩn thận: nếu trường là kiểu không <code class="tp">Copy</code>, nó bị <b>di chuyển</b> khỏi <code class="tp">base</code>, và <code class="tp">base</code> không dùng tiếp được. Trình biên dịch sẽ nói rõ nếu bạn cố.</p>"#,
            r#"<p>Enum có dữ liệu chiếm kích thước bằng biến thể lớn nhất cộng một thẻ phân biệt. Với <code class="tp">Option&lt;&amp;T&gt;</code>, Rust tận dụng giá trị null của con trỏ nên không tốn thêm byte nào — gọi là tối ưu hóa niche.</p>"#,
            r#"<h3>impl: hành vi sống cùng dữ liệu</h3>"#,
            r#"<p><code class="kw">impl</code> gắn phương thức vào kiểu. Phương thức nhận <code class="tp">&amp;self</code> để đọc, <code class="tp">&amp;mut self</code> để sửa, hoặc <code class="tp">self</code> để tiêu thụ. Chọn đúng dạng receiver là một phần của thiết kế API, không phải chi tiết kỹ thuật.</p>"#,
            r#"<p>Khi thiết kế enum, hãy để trình biên dịch giúp: nếu một biến thể chỉ dùng được ở một trạng thái, hãy tách thành enum riêng. Kiểu càng hẹp, càng ít trạng thái sai có thể xảy ra.</p>"#,
            r#"<h3>Enum: một trong số các khả năng</h3>"#,
            r#"<p><code class="kw">enum</code> định nghĩa kiểu chỉ có hữu hạn biến thể hợp lệ. Khác enum của C, biến thể Rust <b>mang được dữ liệu</b>: <code class="tp">Ready(42)</code>, <code class="tp">Failed { code: u16 }</code>. Nhờ vậy trạng thái không hợp lệ không biểu diễn được — bạn không thể có «đang tải nhưng đã có dữ liệu» nếu kiểu không cho phép.</p>"#,
            r#"<p><code class="kw">impl</code> cũng dùng được cho trait của thư viện chuẩn, như <code class="tp">Display</code> hay <code class="tp">From</code>. Đó là cách bạn làm cho kiểu của mình hoà nhập với hệ sinh thái thay vì tự phát minh API riêng.</p>"#,
            r#"<p><code class="tp">Option&lt;T&gt;</code> chính là một enum với hai biến thể: <code class="tp">Some(value)</code> và <code class="tp">None</code>. Nó biến sự thiếu vắng thành kiểu, nên trình biên dịch buộc bạn xử lý trường hợp không có giá trị. Không có <code class="kw">null</code> trong Rust, và đó là lý do một nhóm lỗi biến mất hoàn toàn.</p>"#,
            r#"<h3>if let và while let</h3>"#,
            r#"<p>Cuối cùng: đừng ngại tạo nhiều struct nhỏ. Một struct mười trường thường nên tách thành hai hoặc ba — và mỗi mảnh sẽ dễ kiểm tra, dễ đọc, dễ tái sử dụng hơn.</p>"#,
            r#"<p><code class="kw">if let</code> bóc một mẫu ra chỉ trong một dòng: <code class="tp">if let Some(x) = opt { ... }</code>. <code class="kw">while let</code> lặp chừng nào mẫu còn khớp — rất hợp để rút cạn một ngăn xếp hay một iterator. Khi chỉ quan tâm một biến thể, đây là dạng ngắn gọn nhất.</p>"#,
            r#"<h3>Dẫn xuất (derive)</h3>"#,
    ],
};

pub const VI_CH04: Article = Article {
    chapter_id: "collections",
    lang: "vi",
    title: "Kho lưu trữ",
    paragraphs: &[
            r#"<p>Một giá trị đơn lẻ chỉ nhớ được một chuyện. Chương trình thật cần danh sách, bảng tra, và tập hợp. Rust đưa ba container chính: <code class="tp">Vec&lt;T&gt;</code>, <code class="tp">HashMap&lt;K, V&gt;</code> và <code class="tp">HashSet&lt;T&gt;</code> — cộng với iterator, thứ biến việc xử lý chúng thành biểu thức thay vì vòng lặp.</p>"#,
            r#"<pre><code>let mut shelf: Vec&lt;String&gt; = Vec::new();
shelf.push(\"Memory Avengers\".to_string());
let scrolls = vec![1, 2, 3];          // [i32; 3] in a Vec&lt;i32&gt;
</code></pre>"#,
            r#"<h3>Vec: mảng lớn lên được</h3>"#,
            r#"<pre><code>let mut stack = vec![10, 20, 30];
let top = stack.pop();      // Some(30)
stack.push(40);             // [10, 20, 40]
let len = stack.len();      // 3
</code></pre>"#,
            r#"<p>Một điểm về <code class="tp">Vec</code>: <code class="tp">push</code> có thể làm con trỏ tới phần tử cũ trở nên không hợp lệ, vì mảng có thể được cấp phát lại. Đây là lý do trình kiểm tra mượn không cho bạn giữ <code class="tp">&amp;v[0]</code> trong khi <code class="tp">push</code>.</p>"#,
            r#"<pre><code>let mut shelf = vec![1, 2, 3];
let first = shelf[0];       // Copy out the value — no borrow held
shelf.push(4);              // fine: nothing borrows the shelf
println!(\"{first}\");
</code></pre>"#,
            r#"<p><code class="tp">Vec&lt;T&gt;</code> giữ ba con số: con trỏ tới heap, độ dài, và sức chứa. <code class="tp">push</code> thêm vào cuối và có thể cấp phát lại; <code class="tp">len</code> là số phần tử thật; <code class="tp">capacity</code> là chỗ đã dành. Hiểu ba con số này là hiểu vì sao <code class="tp">with_capacity</code> đôi khi quan trọng.</p>"#,
            r#"<pre><code>let nums = vec![1, 2, 3, 4, 5, 6];
let evens_doubled: Vec&lt;i32&gt; = nums
    .iter()
    .filter(|&amp;&amp;n| n % 2 == 0)
    .map(|n| n * 2)
    .collect();               // [4, 8, 12]
</code></pre>"#,
            r#"<p>Chỉ số âm không tồn tại. <code class="tp">v[i]</code> panic nếu vượt biên; <code class="tp">v.get(i)</code> trả về <code class="tp">Option&lt;&amp;T&gt;</code> và không bao giờ panic. Chọn cái nào là quyết định về ngữ nghĩa: vượt biên là bug lập trình, hay là dữ liệu bất thường cần xử lý?</p>"#,
            r#"<pre><code>use std::collections::HashMap;

let mut mana = HashMap::new();
mana.insert(String::from(\"fire\"), 40);
mana.insert(String::from(\"frost\"), 60);
let fire = mana.get(\"fire\");         // Some(&amp;40) — a borrow, not a copy
</code></pre>"#,
            r#"<p>Với <code class="tp">HashMap</code>, hãy nhớ rằng thứ tự duyệt là <b>không xác định</b>. Nếu cần thứ tự ổn định, dùng <code class="tp">BTreeMap</code> hoặc sắp xếp khóa trước khi duyệt — đừng dựa vào may mắn.</p>"#,
            r#"<pre><code>let mut counts: HashMap&lt;String, i32&gt; = HashMap::new();
for word in [\"garden\", \"garden\", \"rust\"] {
    *counts.entry(word.to_string()).or_insert(0) += 1;
}
// {\"garden\": 2, \"rust\": 1}
</code></pre>"#,
            r#"<h3>HashMap</h3>"#,
            r#"<p><code class="tp">HashMap&lt;K, V&gt;</code> lưu cặp khóa–giá trị, tra cứu trung bình O(1). Khóa phải cài <code class="tp">Eq</code> và <code class="tp">Hash</code>. Đọc khóa thiếu trả về <code class="tp">Option</code> qua <code class="tp">get</code>; ghi đè bằng <code class="tp">insert</code>; chỉ thêm khi chưa có bằng <code class="tp">entry().or_insert()</code>.</p>"#,
            r#"<p><code class="tp">Vec::drain</code> và <code class="tp">retain</code> là hai công cụ ít người biết nhưng rất hữu ích: cái đầu lấy ra một đoạn, cái sau giữ lại theo điều kiện — cả hai đều tránh cấp phát mới.</p>"#,
            r#"<p><code class="tp">entry</code> là API đáng học nhất của <code class="tp">HashMap</code>: nó giải quyết «tra một lần, sửa hoặc chèn» mà không tra hai lần. Đếm tần suất, gom nhóm, khởi tạo lười — cả ba đều viết gọn bằng <code class="tp">entry</code>.</p>"#,
            r#"<h3>Iterator: trái tim của vòng lặp Rust</h3>"#,
            r#"<p>Khi cần tra cứu theo khóa mà khóa là số nguyên nhỏ, một <code class="tp">Vec</code> đánh chỉ số trực tiếp thường nhanh hơn <code class="tp">HashMap</code> nhiều. Đây là tối ưu cổ điển và vẫn đúng.</p>"#,
            r#"<p>Mọi container đều cho iterator qua <code class="tp">.iter()</code>, <code class="tp">.iter_mut()</code> hoặc <code class="tp">.into_iter()</code>. Ba cái này khác nhau ở quyền sở hữu: mượn đọc, mượn ghi, hay lấy luôn. Chọn sai là nguồn gốc của nửa số lỗi mượn trong code mới.</p>"#,
            r#"<p><code class="tp">map</code> biến đổi, <code class="tp">filter</code> giữ lại, <code class="tp">fold</code> gộp, <code class="tp">collect</code> hiện thực hoá. Chuỗi iterator thường <b>nhanh hơn</b> vòng lặp viết tay vì trình biên dịch loại bỏ được lớp trung gian — nhưng chỉ khi bạn không <code class="tp">collect</code> ở giữa chừng.</p>"#,
            r#"<p>Iterator có thể <b>ngắn mạch</b>: <code class="tp">any</code>, <code class="tp">all</code>, <code class="tp">find</code> dừng ngay khi có kết quả. Dùng chúng thay cho vòng lặp có cờ — code ngắn hơn và ý định rõ hơn.</p>"#,
            r#"<h3>Lười biếng</h3>"#,
            r#"<p>Iterator trong Rust là lười: không có gì chạy cho tới khi có thứ gọi <code class="tp">next</code>, <code class="tp">collect</code>, <code class="tp">sum</code> hay một vòng <code class="kw">for</code>. Điều này cho phép mô tả một đường ống xử lý rồi quyết định cách tiêu thụ nó sau.</p>"#,
            r#"<p>Một lưu ý cuối: <code class="tp">collect</code> có thể nhắm tới nhiều đích khác nhau — <code class="tp">Vec</code>, <code class="tp">HashMap</code>, <code class="tp">String</code>, thậm chí <code class="tp">Result</code>. Cùng một chuỗi iterator, nhiều cách vật chất hoá.</p>"#,
            r#"<h3>Chi phí cấp phát</h3>"#,
    ],
};

pub const VI_CH05: Article = Article {
    chapter_id: "strings",
    lang: "vi",
    title: "Cuộn giấy chuỗi",
    paragraphs: &[
            r#"<p>Chuỗi là giao diện cổ nhất giữa người và máy. Trong Rust, chúng cũng là chỗ tập trung nhiều khái niệm nhất: quyền sở hữu, mượn, UTF-8, và chi phí cấp phát. Hiểu chuỗi Rust là hiểu Rust.</p>"#,
            r#"<pre><code>let owned: String = String::from(\"fairy dust\");  // heap scroll
let view: &amp;str = \"fairy dust\";                   // literal = &amp;str
let borrowed: &amp;str = &amp;owned;                     // view onto the scroll
</code></pre>"#,
            r#"<h3>Hai kiểu, một sự thật</h3>"#,
            r#"<pre><code>let view = \"garden\";
let word = view.to_string();          // &amp;str -&gt; String (copies)
let magic = String::from(\"sparkle\");  // same rite, older incantation
</code></pre>"#,
            r#"<p><code class="tp">String</code> sở hữu một bộ đệm byte trên heap, lớn lên được. <code class="tp">&amp;str</code> là một cửa sổ mượn vào bất kỳ chuỗi UTF-8 hợp lệ nào — có thể là literal nằm trong binary, có thể là một phần của <code class="tp">String</code>. Cả hai <b>luôn</b> là UTF-8 hợp lệ; đây là bất biến mà kiểu đảm bảo.</p>"#,
            r#"<pre><code>let mut spell = String::from(\"abra\");
spell.push_str(\"cadabra\");   // append a slice
spell.push('!');             // append one char
// spell == \"abracadabra!\"
</code></pre>"#,
            r#"<p>Vì vậy bạn không thể index <code class="tp">s[0]</code> để lấy ký tự. Một ký tự có thể chiếm 1 đến 4 byte, và cắt giữa chừng sẽ tạo ra chuỗi không hợp lệ. Rust từ chối làm việc đó ngay lúc biên dịch thay vì để bạn phát hiện lúc chạy.</p>"#,
            r#"<pre><code>let name = \"Ferris\";
let level = 7;
let banner = format!(\"{} reached level {}!\", name, level);
let banner2 = format!(\"{name} reached {level}!\");  // inline captures
</code></pre>"#,
            r#"<p>Một chi tiết thực dụng: <code class="tp">&amp;str</code> trong tham số hàm gần như luôn đúng, kể cả khi bạn có <code class="tp">String</code>, vì <code class="tp">&amp;String</code> tự chuyển thành <code class="tp">&amp;str</code>. Đây là quy tắc giúp API linh hoạt mà không phải clone.</p>"#,
            r#"<pre><code>let raw = \"  RustGarden  \";
let clean = raw.trim();           // \"RustGarden\" (&amp;str view)
let loud = clean.to_uppercase();  // \"RUSTGARDEN\" (new String)
</code></pre>"#,
            r#"<h3>Duyệt chuỗi</h3>"#,
            r#"<pre><code>let runes = \"crab\";
for c in runes.chars() { /* 'c', 'r', 'a', 'b' */ }
let third = runes.chars().nth(2);   // Some('a')
let glyph_count = runes.chars().count();  // 4, not bytes
</code></pre>"#,
            r#"<p>Ba cách duyệt, ba mục đích khác nhau: <code class="tp">.bytes()</code> cho byte thô, <code class="tp">.chars()</code> cho <code class="tp">char</code> (một điểm mã Unicode), và <code class="tp">.char_indices()</code> cho cả vị trí byte lẫn ký tự. Chọn đúng cách là điều kiện để xử lý tiếng Việt và tiếng Trung đúng.</p>"#,
            r#"<pre><code>let scroll = \"mana,spell,garden\";
let parts: Vec&lt;&amp;str&gt; = scroll.split(',').collect();
// [\"mana\", \"spell\", \"garden\"]

let words: Vec&lt;&amp;str&gt; = \"a b  c\".split_whitespace().collect();
// [\"a\", \"b\", \"c\"]
</code></pre>"#,
            r#"<h3>Cắt và ghép</h3>"#,
            r#"<pre><code>let toast = \"old spell\";
let fresh = toast.replace(\"old\", \"new\");  // \"new spell\" (new String)
// toast still reads \"old spell\": replace never edits in place
</code></pre>"#,
            r#"<p>Slice chuỗi <code class="tp">&amp;s[a..b]</code> cắt theo <b>byte</b>, và panic nếu rơi vào giữa một ký tự. Đây là cái bẫy lớn nhất với văn bản không phải ASCII. An toàn hơn: dùng <code class="tp">char_indices</code> để tìm ranh giới, hoặc các API như <code class="tp">split_whitespace</code>.</p>"#,
            r#"<p>Khi cần sửa nhiều lần, hãy dùng <code class="tp">String</code> và các phương thức tại chỗ như <code class="tp">push_str</code>, <code class="tp">insert_str</code>, <code class="tp">truncate</code>. Chúng tránh cấp phát mới và giữ code dễ đọc.</p>"#,
            r#"<p>Ghép chuỗi có hai con đường. <code class="tp">push_str</code> và <code class="tp">push</code> sửa tại chỗ, rẻ. Toán tử <code class="tp">+</code> lấy quyền sở hữu vế trái và trả về <code class="tp">String</code> mới — dùng trong vòng lặp sẽ tạo cấp phát liên tục. <code class="tp">format!</code> thì luôn tạo chuỗi mới nhưng đọc rõ nhất.</p>"#,
            r#"<h3>Định dạng</h3>"#,
            r#"<p>Macro <code class="tp">format!</code> dùng cùng ngôn ngữ định dạng với <code class="tp">println!</code>: <code class="tp">{}</code> cho <code class="tp">Display</code>, <code class="tp">{:?}</code> cho <code class="tp">Debug</code>, <code class="tp">{:.2}</code> cho độ chính xác, <code class="tp">{:&gt;8}</code> cho căn lề. Nó trả về <code class="tp">String</code> thay vì in ra.</p>"#,
            r#"<h3>So sánh và tìm kiếm</h3>"#,
            r#"<p>Với tìm kiếm phức tạp, regex là công cụ đúng — nhưng hãy biên dịch một lần và tái sử dụng. Biên dịch regex trong vòng lặp là một trong những lỗi hiệu năng phổ biến nhất.</p>"#,
            r#"<p>So sánh chuỗi so theo byte, tức là theo thứ tự từ điển Unicode. <code class="tp">==</code> so nội dung, không so danh tính. Tìm kiếm dùng <code class="tp">contains</code>, <code class="tp">starts_with</code>, <code class="tp">find</code> — cái cuối trả về <b>vị trí byte</b>, không phải chỉ số ký tự.</p>"#,
            r#"<h3>Chuyển đổi</h3>"#,
    ],
};

pub const VI_CH06: Article = Article {
    chapter_id: "traits",
    lang: "vi",
    title: "Nghề của trait và tổng quát",
    paragraphs: &[
            r#"<p>Rust không có kế thừa. Nó có <b>trait</b> — một bản khế ước liệt kê những phương thức mà kiểu phải cung cấp — và <b>kiểu tổng quát</b>, cho phép viết một hàm dùng được cho nhiều kiểu miễn là chúng tôn trọng khế ước đó.</p>"#,
            r#"<pre><code>trait Enchantable {\n    fn power(&amp;self) -&gt; i32;              // promise, no body\n    fn describe(&amp;self) -&gt; String {       // default body allowed\n        format!(\"power: {}\", self.power())\n    }\n}\n\nstruct Wand { charges: i32 }\n\nimpl Enchantable for Wand {\n    fn power(&amp;self) -&gt; i32 { self.charges }   // proof\n}\n</code></pre>"#,
            r#"<h3>Khai báo và hiện thực</h3>"#,
            r#"<pre><code>fn announce(item: &amp;impl Enchantable) -&gt; String {\n    item.describe()   // works for Wand, Ring, anything signed\n}\n</code></pre>"#,
            r#"<p><code class="kw">trait</code> khai báo chữ ký phương thức, có thể kèm cài đặt mặc định. <code class="kw">impl Trait for Type</code> ký khế ước cho một kiểu cụ thể. Khác interface của Java, Rust cho phép hiện thực trait cho kiểu bạn không sở hữu — miễn là trait hoặc kiểu thuộc crate của bạn (quy tắc orphan).</p>"#,
            r#"<pre><code>#[derive(Clone)]\nstruct Spell { name: String, mana: i32 }\n\nlet a = Spell { name: \"frost\".into(), mana: 30 };\nlet b = a.clone();     // explicit duplicate; `a` still owns its text\nlet n = 7;\nlet m = n;             // i32 is Copy: silent, `n` still usable\n</code></pre>"#,
            r#"<h3>Trait như ràng buộc</h3>"#,
            r#"<pre><code>#[derive(PartialEq, Eq)]\nstruct Rune { glyph: char, tier: i32 }\n\nlet a = Rune { glyph: 'α', tier: 2 };\nlet b = Rune { glyph: 'α', tier: 2 };\nlet same = a == b;     // true — field by field\n</code></pre>"#,
            r#"<p><code class="tp">fn largest&lt;T: PartialOrd&gt;(items: &amp;[T]) -&gt; &amp;T</code> nói: hàm này dùng được với mọi <code class="tp">T</code> so sánh được. Trình biên dịch sinh một bản chuyên biệt cho mỗi kiểu dùng tới — gọi là monomorphization — nên không có chi phí lúc chạy.</p>"#,
            r#"<pre><code>fn biggest&lt;T: PartialOrd&gt;(list: &amp;[T]) -&gt; Option&lt;&amp;T&gt; {\n    if list.is_empty() { return None; }\n    let mut best = &amp;list[0];\n    for item in &amp;list[1..] {\n        if item &gt; best { best = item; }\n    }\n    Some(best)\n}\n</code></pre>"#,
            r#"<p>Một mẹo thiết kế: nếu bạn cần một trait chỉ để gọi một phương thức trong test, hãy cân nhắc dùng closure thay thế. Closure là kiểu tổng quát tự nhiên và không cần khai báo gì.</p>"#,
            r#"<pre><code>struct Pair&lt;T&gt; { left: T, right: T }\n\nlet glyphs = Pair { left: 'α', right: 'ω' };\nlet levels = Pair { left: 3, right: 9 };   // same blueprint, other T\n</code></pre>"#,
            r#"<p>Đây là điểm khác biệt cốt lõi với <code class="kw">dyn</code>: tổng quát là <b>tĩnh</b>, biết hết lúc biên dịch, nhanh như code viết tay cho từng kiểu. Cái giá là thời gian biên dịch và kích thước binary tăng theo số kiểu.</p>"#,
            r#"<pre><code>use std::fmt;\n\nimpl fmt::Display for Wand {\n    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {\n        write!(f, \"Wand({} charges)\", self.charges)\n    }\n}\n// println!(\"{}\", wand) now speaks politely\n</code></pre>"#,
            r#"<h3>dyn Trait: phân phối động</h3>"#,
            r#"<pre><code>let shelf: Vec&lt;Box&lt;dyn Enchantable&gt;&gt; = vec![\n    Box::new(Wand { charges: 3 }),\n    Box::new(Staff { runes: 9 }),\n];\nfor item in &amp;shelf {\n    println!(\"{}\", item.describe());  // vtable call at runtime\n}\n</code></pre>"#,
            r#"<p>Khi cần một danh sách chứa nhiều kiểu khác nhau cùng thoả một trait, dùng <code class="tp">Box&lt;dyn Trait&gt;</code>. Lời gọi phương thức đi qua bảng hàm ảo (vtable) — chậm hơn một chút, nhưng cho phép mở rộng lúc chạy và giữ binary nhỏ.</p>"#,
            r#"<pre><code>fn archive&lt;T, U&gt;(item: T, ledger: U)\nwhere\n    T: Enchantable + Clone,\n    U: fmt::Display,\n{\n    // constraints live here, readable at a glance\n}\n</code></pre>"#,
            r#"<p>Quy tắc chọn: mặc định dùng tổng quát; chỉ dùng <code class="kw">dyn</code> khi thật sự cần tập hợp không đồng nhất hoặc muốn giảm thời gian biên dịch. Nhiều người mới dùng <code class="kw">dyn</code> quá sớm và mất đi lợi ích lớn nhất của Rust.</p>"#,
            r#"<h3>Trait chuẩn nên biết</h3>"#,
            r#"<p>Về <code class="tp">impl Trait</code> trong vị trí trả về: nó che giấu kiểu cụ thể, hữu ích khi kiểu đó phức tạp hoặc là chi tiết nội bộ. Nhưng nó cũng khiến người gọi không viết được tên kiểu — dùng có ý thức.</p>"#,
            r#"<p><code class="tp">Debug</code> để in khi gỡ lỗi, <code class="tp">Display</code> để in cho người dùng, <code class="tp">Clone</code> để sao chép tường minh, <code class="tp">Copy</code> cho kiểu sao chép ngầm, <code class="tp">PartialEq</code>/<code class="tp">Eq</code> cho so sánh, <code class="tp">Hash</code> cho khóa <code class="tp">HashMap</code>, <code class="tp">Default</code> cho giá trị mặc định, <code class="tp">From</code>/<code class="tp">Into</code> cho chuyển đổi.</p>"#,
            r#"<h3>From và Into</h3>"#,
            r#"<p>Cài <code class="tp">From&lt;A&gt; for B</code> là tự động có <code class="tp">Into&lt;B&gt; for A</code>. Đây là cách viết hàm nhận nhiều kiểu đầu vào mà không cần nạp chồng: <code class="tp">fn open&lt;P: Into&lt;PathBuf&gt;&gt;(p: P)</code>. Dùng <code class="tp">From</code> khi định nghĩa, <code class="tp">Into</code> khi ràng buộc.</p>"#,
            r#"<h3>Toán tử và trait</h3>"#,
    ],
};

pub const VI_CH07: Article = Article {
    chapter_id: "formatting",
    lang: "vi",
    title: "Gương Display và Debug",
    paragraphs: &[
            r#"<p>Có hai câu hỏi khác nhau khi in một giá trị: «người dùng cần thấy gì» và «lập trình viên cần thấy gì». Rust trả lời bằng hai trait riêng — <code class="tp">Display</code> và <code class="tp">Debug</code> — và không cho phép lẫn lộn chúng.</p>"#,
            r#"<pre><code>let coin = 42;\n\nlet label = format!(\"coin = {}\", coin);   // string built in memory\nprintln!(\"{label}\");                     // to stdout\neprintln!(\"warning: {label}\");           // to stderr\n</code></pre>"#,
            r#"<h3>Display: dành cho người đọc</h3>"#,
            r#"<pre><code>let (x, y) = (3, 7);\n\nprintln!(\"{0} + {1} = {0}\", x, y);  // 3 + 7 = 3\nprintln!(\"{x} sits at {y}\");       // inline capture\nprintln!(\"{:&gt;5}|\", x);             // field width 5, right-aligned\n</code></pre>"#,
            r#"<p>Một chi tiết về hiệu năng: <code class="tp">format!</code> luôn cấp phát một <code class="tp">String</code> mới. Trong đường dẫn nóng, hãy ghi trực tiếp vào bộ đệm bằng <code class="tp">write!</code> thay vì tạo chuỗi trung gian.</p>"#,
            r#"<pre><code>#[derive(Debug)]\nstruct Relic { name: String, power: u8 }\n\nlet vault = vec![\n    Relic { name: \"rune\".into(), power: 3 },\n    Relic { name: \"gem\".into(), power: 9 },\n];\n\nprintln!(\"{:?}\", vault);   // [Relic { name: \"rune\", power: 3 }, …]\nprintln!(\"{:#?}\", vault);  // pretty: one field per line\n</code></pre>"#,
            r#"<p><code class="tp">Display</code> là cái được gọi bởi <code class="tp">{}</code>. Nó không derive được: chỉ bạn biết cách trình bày kiểu của mình cho người dùng. Cài đặt thường chỉ là một lời gọi <code class="tp">write!</code> vào formatter.</p>"#,
            r#"<pre><code>use std::fmt;\n\nstruct Temperature { celsius: f64 }\n\nimpl fmt::Display for Temperature {\n    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {\n        write!(f, \"{}°C\", self.celsius)\n    }\n}\n</code></pre>"#,
            r#"<h3>Debug: dành cho lập trình viên</h3>"#,
            r#"<pre><code>println!(\"{:+}\", 5);      // +5\nprintln!(\"{:08}\", 42);    // 00000042\nprintln!(\"{:b}\", 9);      // 1001\nprintln!(\"{:x}\", 255);    // ff\nprintln!(\"{:o}\", 8);      // 10\nprintln!(\"{:e}\", 1234.5); // 1.2345e3\n</code></pre>"#,
            r#"<p>Với log, hãy dùng crate như <code class="tp">tracing</code> hoặc <code class="tp">log</code> thay vì <code class="tp">println!</code>. Chúng cho bạn mức log, cấu trúc, và khả năng tắt trong bản phát hành.</p>"#,
            r#"<p><code class="tp">Debug</code> là cái được gọi bởi <code class="tp">{:?}</code>, và derive được. Nó nên cho thấy cấu trúc bên trong, kể cả những trường người dùng không cần biết. <code class="tp">{:#?}</code> in cùng dữ liệu với thụt lề — công cụ gỡ lỗi mạnh nhất mà bạn có sẵn.</p>"#,
            r#"<p>Nguyên tắc: mọi kiểu công khai nên cài <code class="tp">Debug</code>. Nó gần như miễn phí và là thứ đầu tiên bạn cần khi có sự cố. Thiếu nó, bạn sẽ phải viết code in tay — và đó là lúc bug sinh ra.</p>"#,
            r#"<p>Và nhớ rằng <code class="tp">Display</code> là bề mặt công khai: một khi người dùng thấy nó, thay đổi định dạng là thay đổi hành vi. Hãy coi nó như một phần của API.</p>"#,
            r#"<h3>write! và fmt::Result</h3>"#,
            r#"<p>Cài <code class="tp">Display</code> nghĩa là viết vào một <code class="tp">Formatter</code> và trả về <code class="tp">fmt::Result</code>. Dùng <code class="tp">write!</code> chứ không phải <code class="tp">print!</code>: bạn đang ghi vào bộ đệm của người gọi, không phải ra stdout.</p>"#,
            r#"<p>Một mẹo nhỏ: khi cài <code class="tp">Debug</code> bằng tay cho struct lớn, hãy dùng <code class="tp">debug_struct</code> thay vì tự ghép chuỗi — nó xử lý đúng <code class="tp">{:#?}</code> và giữ định dạng nhất quán.</p>"#,
            r#"<h3>Định dạng số</h3>"#,
            r#"<p><code class="tp">{:.2}</code> hai chữ số thập phân, <code class="tp">{:08}</code> đệm số 0 cho đủ tám, <code class="tp">{:&gt;8}</code> căn phải trong tám ký tự, <code class="tp">{:&lt;8}</code> căn trái, <code class="tp">{:^8}</code> căn giữa, <code class="tp">{:b}</code> nhị phân, <code class="tp">{:x}</code> thập lục phân, <code class="tp">{:,}</code> phân cách hàng nghìn.</p>"#,
            r#"<p>Cuối cùng: đừng tối ưu định dạng trước khi đo. Phần lớn thời gian của một chương trình nằm ở IO và thuật toán, không ở chỗ nối chuỗi.</p>"#,
            r#"<p>Có thể đặt tên cho tham số để câu lệnh dễ đọc: <code class="tp">{name}</code> với <code class="tp">name = ...</code> truyền vào. Và có thể truy cập trường trực tiếp: <code class="tp">{0.x}</code>. Những chi tiết này làm chuỗi định dạng dài vẫn đọc được.</p>"#,
            r#"<h3>In có màu</h3>"#,
            r#"<p>Nhưng cũng đừng bỏ qua những chỗ rõ ràng lãng phí, như <code class="tp">format!</code> trong vòng lặp chỉ để nối hai chuỗi — đó là chỗ dễ sửa và dễ thấy kết quả.</p>"#,
            r#"<p>Rust chuẩn không có màu. Terminal hiểu mã ANSI, nên thư viện như <code class="tp">owo-colors</code> chỉ là lớp bọc quanh các chuỗi thoát. Nhớ kiểm tra xem stdout có phải terminal không, để không làm hỏng log khi bị chuyển hướng vào tệp.</p>"#,
            r#"<h3>Định dạng tùy biến</h3>"#,
    ],
};

pub const VI_CH08: Article = Article {
    chapter_id: "errors",
    lang: "vi",
    title: "Thử thách Result và lỗi",
    paragraphs: &[
            r#"<p>Rust không có ngoại lệ. Lỗi là một giá trị, thường là biến thể <code class="tp">Err</code> của <code class="tp">Result&lt;T, E&gt;</code>. Nghĩa là mọi lời gọi có thể thất bại đều buộc bạn quyết định — không có đường nào để lỗi lặng lẽ đi qua.</p>"#,
            r#"<pre><code>enum Result&lt;T, E&gt; {\n    Ok(T),\n    Err(E),\n}\n\nfn parse_level(text: &amp;str) -&gt; Result&lt;i32, std::num::ParseIntError&gt; {\n    text.parse::&lt;i32&gt;()   // may fail: the type says so up front\n}\n</code></pre>"#,
            r#"<h3>Result là một enum</h3>"#,
            r#"<pre><code>match parse_level(\"42\") {\n    Ok(level) =&gt; println!(\"welcome, level {level}\"),\n    Err(e) =&gt; println!(\"the scroll is corrupt: {e}\"),\n}\n</code></pre>"#,
            r#"<p><code class="tp">Result&lt;T, E&gt;</code> có đúng hai biến thể: <code class="tp">Ok(T)</code> và <code class="tp">Err(E)</code>. Vì là enum, <code class="kw">match</code> buộc bạn xử lý cả hai. Đây là toàn bộ cơ chế — không có phép thuật nào khác.</p>"#,
            r#"<pre><code>let good = parse_level(\"42\").unwrap();        // panics if Err\nlet better = parse_level(\"42\").expect(\"level scroll must parse\");\n// panic: level scroll must parse: invalid digit found in string\n</code></pre>"#,
            r#"<p>Một điểm về <code class="tp">?</code> trong <code class="kw">main</code>: nếu <code class="tp">main</code> trả về <code class="tp">Result&lt;(), E&gt;</code>, bạn dùng được <code class="tp">?</code> ở cấp cao nhất — rất tiện cho công cụ nhỏ.</p>"#,
            r#"<pre><code>fn read_level(path: &amp;str) -&gt; Result&lt;i32, std::io::Error&gt; {\n    let text = std::fs::read_to_string(path)?;   // Err? return now\n    let level = text.trim().parse::&lt;i32&gt;().ok().ok_or(std::io::Error::new(\n        std::io::ErrorKind::InvalidData, \"bad level\"))?;\n    Ok(level)\n}\n</code></pre>"#,
            r#"<h3>Toán tử ?</h3>"#,
            r#"<pre><code>let level = parse_level(user_input).unwrap_or(1);      // default 1\nlet level2 = parse_level(user_input).unwrap_or_else(|e| {\n    println!(\"warn: {e}\");\n    1\n});\n</code></pre>"#,
            r#"<p><code class="tp">?</code> làm hai việc: nếu là <code class="tp">Ok</code>, nó bóc giá trị ra và đi tiếp; nếu là <code class="tp">Err</code>, nó <b>trả về sớm</b> với lỗi đó, sau khi chuyển kiểu qua <code class="tp">From</code>. Đây là lý do hàm dùng <code class="tp">?</code> phải có kiểu trả về là <code class="tp">Result</code>.</p>"#,
            r#"<pre><code>let level: Result&lt;i32, String&gt; =\n    parse_level(\"7x\").map_err(|e| format!(\"bad scroll: {e}\"));\n</code></pre>"#,
            r#"<p>Phép chuyển qua <code class="tp">From</code> là chi tiết quan trọng: nếu hàm của bạn trả <code class="tp">Box&lt;dyn Error&gt;</code> hoặc một enum lỗi riêng có cài <code class="tp">From</code>, <code class="tp">?</code> tự đóng gói lỗi con thành lỗi của bạn. Đó là cách lan truyền lỗi mà không mất thông tin.</p>"#,
            r#"<pre><code>use std::fs;\n\nmatch fs::read_to_string(\"garden.log\") {\n    Ok(text) =&gt; println!(\"{} bytes of gossip\", text.len()),\n    Err(e) if e.kind() == std::io::ErrorKind::NotFound =&gt; {\n        println!(\"no log yet — first visit?\");\n    }\n    Err(e) =&gt; return Err(e),   // everything else: pass upward\n}\n</code></pre>"#,
            r#"<p>Với lỗi từ nhiều nguồn, hãy nhóm theo tầng: lỗi IO, lỗi phân tích, lỗi nghiệp vụ. Mỗi tầng có enum riêng, và tầng trên bọc tầng dưới bằng <code class="tp">From</code>. Cấu trúc này giữ cho thông điệp lỗi có nghĩa.</p>"#,
            r#"<h3>unwrap, expect, và khi nào dùng</h3>"#,
            r#"<p><code class="tp">unwrap</code> panic nếu gặp <code class="tp">Err</code>; <code class="tp">expect</code> panic kèm thông điệp của bạn. Trong code thử nghiệm và trong test, chúng hoàn toàn ổn. Trong thư viện, gần như không bao giờ — vì bạn đang quyết định thay người gọi.</p>"#,
            r#"<p>Ngoại lệ hợp lý: khi bạn đã chứng minh được bất biến ngay trước đó, và <code class="tp">expect</code> ghi lại lý do. Ví dụ sau khi kiểm tra <code class="tp">!v.is_empty()</code>, <code class="tp">v.first().expect("vừa kiểm tra khác rỗng")</code> là chấp nhận được.</p>"#,
            r#"<p>Đừng dùng <code class="tp">String</code> làm kiểu lỗi. Nó mất hết khả năng phân biệt, và người gọi chỉ còn cách so sánh chuỗi — thứ gãy ngay khi bạn sửa một chữ.</p>"#,
            r#"<h3>Tự định nghĩa kiểu lỗi</h3>"#,
            r#"<p>Một enum lỗi cho mỗi module là cách tốt nhất: mỗi biến thể là một chế độ thất bại, và người gọi <code class="kw">match</code> được để quyết định. Thư viện như <code class="tp">thiserror</code> sinh hộ phần nhàm chán; <code class="tp">anyhow</code> phù hợp cho ứng dụng nơi bạn chỉ cần mang ngữ cảnh.</p>"#,
            r#"<p>Quy tắc chọn: <b>thư viện</b> → kiểu lỗi cụ thể, để người dùng phân biệt được. <b>Ứng dụng</b> → <code class="tp">anyhow::Error</code> hoặc tương đương, vì bạn chỉ cần đọc và log. Trộn hai mục đích trong một kiểu lỗi là sai lầm phổ biến.</p>"#,
            r#"<p>Khi viết test cho đường lỗi, hãy kiểm tra cả <b>loại</b> lỗi chứ không chỉ thông điệp. Điều đó giữ cho việc phân loại lỗi trung thực theo thời gian.</p>"#,
            r#"<h3>Ngữ cảnh</h3>"#,
            r#"<p>Một lỗi tốt trả lời ba câu: chuyện gì xảy ra, ở đâu, và tiếp theo nên làm gì. «không mở được tệp» chưa đủ; «mở /etc/app.yaml thất bại: quyền bị từ chối» mới đủ. Thêm ngữ cảnh ở mỗi tầng, nhưng đừng lặp lại điều tầng dưới đã nói.</p>"#,
    ],
};

pub const VI_CH09: Article = Article {
    chapter_id: "pointers",
    lang: "vi",
    title: "Cung điện tâm trí: con trỏ thông minh",
    paragraphs: &[
            r#"<p>Rust không cho bạn quản lý bộ nhớ bằng tay, nhưng cũng không giấu nó đi. Thay vào đó nó đưa ra một bộ <b>con trỏ thông minh</b> — mỗi loại trả lời một câu hỏi khác nhau về quyền sở hữu, chia sẻ và thay đổi.</p>"#,
            r#"<pre><code>enum List {\n    Node(i32, Box&lt;List&gt;),\n    Empty,                 // recursion stops here\n}\n</code></pre>"#,
            r#"<p>Một điểm dễ bỏ qua: <code class="tp">Box&lt;T&gt;</code> có thể chuyển thành <code class="tp">Rc&lt;T&gt;</code> mà không sao chép dữ liệu, vì cả hai đều là con trỏ tới cùng một vùng heap. Rust cho phép điều đó qua <code class="tp">From</code>.</p>"#,
            r#"<pre><code>trait Beast { fn cry(&amp;self) -&gt; String; }\n\nstruct Crab;\nimpl Beast for Crab { fn cry(&amp;self) -&gt; String { \"🦀\".into() } }\n\nlet zoo: Vec&lt;Box&lt;dyn Beast&gt;&gt; = vec![Box::new(Crab)];\nfor b in &amp;zoo { println!(\"{}\", b.cry()); }\n</code></pre>"#,
            r#"<h3>Box: đưa lên heap</h3>"#,
            r#"<pre><code>let s = Rc::new(RefCell::new(String::from(\"scroll\")));\n\nlet mut w1 = s.borrow_mut();\nw1.push_str(\"!\");\n\nlet r1 = s.borrow();   // ✗ panics: BorrowMutError\n</code></pre>"#,
            r#"<p>Với <code class="tp">RefCell</code>, hãy nhớ rằng <code class="tp">borrow</code> lồng nhau quá hai tầng là dấu hiệu xấu. Nếu bạn cần điều đó, gần như chắc chắn có cách tách dữ liệu sạch hơn.</p>"#,
            r#"<p><code class="tp">Box&lt;T&gt;</code> giữ giá trị trên heap và chỉ để lại một con trỏ trên ngăn xếp. Dùng khi giá trị quá lớn để chuyển đi chuyển lại, khi cần kiểu đệ quy (như cây), hoặc khi cần <code class="tp">Box&lt;dyn Trait&gt;</code>.</p>"#,
            r#"<p><code class="tp">Cell&lt;T&gt;</code> là người anh em nhẹ hơn của <code class="tp">RefCell</code> cho kiểu <code class="tp">Copy</code>: nó sao chép giá trị ra thay vì cho mượn. Rẻ hơn và không panic.</p>"#,
            r#"<h3>Rc: nhiều chủ, một tuyến</h3>"#,
            r#"<p>Khi dùng <code class="tp">Arc</code> trong struct, hãy cân nhắc <code class="tp">Arc&lt;str&gt;</code> thay vì <code class="tp">Arc&lt;String&gt;</code> — nó nhỏ hơn và tránh một lớp gián tiếp.</p>"#,
            r#"<p><code class="tp">Rc&lt;T&gt;</code> đếm số chủ sở hữu. <code class="tp">Rc::clone</code> chỉ tăng bộ đếm, không sao chép dữ liệu. Khi bộ đếm về 0, giá trị bị drop. Nó <b>không</b> an toàn đa tuyến — dùng <code class="tp">Arc</code> khi cần chia sẻ giữa các tuyến.</p>"#,
            r#"<p>Một mẫu hay gặp trong code bất đồng bộ: <code class="tp">Arc&lt;Mutex&lt;T&gt;&gt;</code> chia sẻ giữa các task. Nhưng nếu mỗi task cần dữ liệu riêng, hãy tách trước khi chia sẻ — nó luôn nhanh hơn.</p>"#,
            r#"<p>Lưu ý quan trọng: <code class="tp">Rc</code> chỉ cho phép chia sẻ <b>bất biến</b>. Muốn sửa dữ liệu được chia sẻ, bạn cần <code class="tp">Rc&lt;RefCell&lt;T&gt;&gt;</code> — và đó là lúc bạn nên dừng lại và hỏi liệu thiết kế có đang đi sai đường.</p>"#,
            r#"<p>Về <code class="tp">Weak</code>: hãy dùng nó cho quan hệ «ngược» trong cây hoặc đồ thị. Quan hệ «xuôi» giữ <code class="tp">Rc</code>/<code class="tp">Arc</code> mạnh, quan hệ «ngược» giữ yếu — đó là quy tắc ngăn vòng.</p>"#,
            r#"<h3>RefCell: kiểm tra mượn lúc chạy</h3>"#,
            r#"<p>Đừng quên rằng <code class="tp">Rc</code> không <code class="tp">Send</code>: nó không qua được ranh giới tuyến. Nếu bạn cần chia sẻ đa tuyến, <code class="tp">Arc</code> là lựa chọn duy nhất trong bộ chuẩn.</p>"#,
            r#"<p><code class="tp">RefCell&lt;T&gt;</code> chuyển quy tắc mượn từ lúc biên dịch sang lúc chạy. <code class="tp">borrow()</code> và <code class="tp">borrow_mut()</code> hoạt động như bình thường, nhưng vi phạm sẽ <b>panic</b> thay vì lỗi biên dịch. Đây là van an toàn, không phải công cụ thường ngày.</p>"#,
            r#"<p>Và nếu bạn thấy mình cần <code class="tp">Rc&lt;RefCell&lt;Vec&lt;T&gt;&gt;&gt;</code>, hãy thử một arena: một <code class="tp">Vec&lt;T&gt;</code> cộng chỉ số. Nó nhanh hơn, đơn giản hơn, và không có vòng.</p>"#,
            r#"<h3>Vòng tham chiếu</h3>"#,
            r#"<p>Cuối cùng: con trỏ thông minh là công cụ để diễn đạt ý định, không phải để lách trình kiểm tra mượn. Nếu bạn đang lách, thiết kế đang nói với bạn điều gì đó.</p>"#,
            r#"<p><code class="tp">Rc</code> có thể tạo vòng: A giữ B, B giữ A, bộ đếm không bao giờ về 0, bộ nhớ rò rỉ. <code class="tp">Weak&lt;T&gt;</code> giải quyết bằng cách giữ tham chiếu không sở hữu — dùng cho «cha giữ con, con trỏ yếu về cha».</p>"#,
            r#"<h3>Arc và Mutex</h3>"#,
            r#"<p><code class="tp">Arc&lt;T&gt;</code> là bản nguyên tử của <code class="tp">Rc</code>, dùng được giữa các tuyến. Nhưng <code class="tp">Arc</code> một mình vẫn chỉ cho đọc; muốn ghi từ nhiều tuyến, ghép với <code class="tp">Mutex&lt;T&gt;</code> hoặc <code class="tp">RwLock&lt;T&gt;</code>.</p>"#,
            r#"<h3>Chi phí thật</h3>"#,
    ],
};

pub const VI_CH10: Article = Article {
    chapter_id: "threads",
    lang: "vi",
    title: "Dàn hợp xướng tuyến",
    paragraphs: &[
            r#"<p>Đa tuyến là chỗ Rust toả sáng nhất. Không phải vì nó có API đẹp hơn — mà vì trình biên dịch <b>từ chối</b> những chương trình có thể gây đua dữ liệu. Nếu code biên dịch được, bạn đã loại bỏ một nhóm lỗi mà ngôn ngữ khác chỉ phát hiện lúc chạy.</p>"#,
            r#"<pre><code>use std::thread;\n\nlet lore = String::from(\"Ferris\");\n\nlet handle = thread::spawn(move || {\n    format!(\"songs of {lore}\")       // lore moved in\n});\nprintln!(\"{}\", handle.join().unwrap());\n</code></pre>"#,
            r#"<h3>spawn và join</h3>"#,
            r#"<pre><code>let mut plans = vec![\"seeds\", \"water\"];\n\nthread::scope(|s| {\n    s.spawn(|| {\n        plans.push(\"sun\");          // &amp;mut borrow, safe inside scope\n        println!(\"{}\", plans.len());\n    });\n    s.spawn(|| println!(\"assistant idle\"));\n});                  // both threads joined here\nprintln!(\"{plans:?}\");\n</code></pre>"#,
            r#"<p>Một điểm về <code class="tp">Mutex</code>: <code class="tp">lock()</code> trả về <code class="tp">Result</code> vì khóa có thể bị «đầu độc» nếu một tuyến panic khi đang giữ nó. Trong phần lớn code, <code class="tp">unwrap</code> ở đây chấp nhận được.</p>"#,
            r#"<pre><code>let (tx, rx) = mpsc::channel::&lt;String&gt;();\nlet rx = Arc::new(Mutex::new(rx));\n\nfor id in 0..3 {\n    let rx = Arc::clone(&amp;rx);\n    thread::spawn(move || loop {\n        match rx.lock().unwrap().recv() {\n            Ok(job) =&gt; println!(\"worker {id}: {job}\"),\n            Err(_) =&gt; break,        // channel closed: exit\n        }\n    });\n}\nfor i in 0..6 { tx.send(format!(\"job #{i}\")).unwrap(); }\ndrop(tx);                            // close the corridor\n</code></pre>"#,
            r#"<p><code class="tp">thread::spawn</code> nhận một closure và chạy nó trên tuyến mới. Nó trả về <code class="tp">JoinHandle</code>; gọi <code class="tp">.join()</code> để chờ và lấy kết quả. Nếu không join, tuyến vẫn chạy tới hết hoặc tới khi chương trình thoát.</p>"#,
            r#"<h3>move: chuyển quyền vào closure</h3>"#,
            r#"<p>Với dữ liệu chỉ đọc sau khi khởi tạo, <code class="tp">Arc&lt;T&gt;</code> là đủ — không cần khóa. Đây là trường hợp phổ biến nhất và cũng là trường hợp nhanh nhất.</p>"#,
            r#"<p>Closure bắt biến theo tham chiếu mặc định, nhưng một tuyến mới có thể sống lâu hơn phạm vi đã tạo ra nó. Vì vậy Rust yêu cầu <code class="kw">move</code> — chuyển quyền sở hữu vào closure. Đây không phải tuỳ chọn mà là điều kiện để an toàn.</p>"#,
            r#"<h3>Kênh: chuyển dữ liệu thay vì chia sẻ</h3>"#,
            r#"<p><code class="tp">AtomicUsize</code> và họ hàng cho bạn bộ đếm không cần khóa. Với một biến đếm đơn giản, chúng nhanh hơn <code class="tp">Mutex</code> đáng kể.</p>"#,
            r#"<p><code class="tp">mpsc</code> là «nhiều người gửi, một người nhận». Kênh chuyển <b>quyền sở hữu</b> giá trị qua ranh giới tuyến, nên sau khi gửi, bên gửi không dùng lại được. Chính ràng buộc đó làm đua dữ liệu trở nên bất khả.</p>"#,
            r#"<p>Đây là câu thần chú của Go nhưng Rust thực thi nó bằng kiểu: «đừng chia sẻ bộ nhớ để giao tiếp, hãy giao tiếp để chia sẻ bộ nhớ». Khi bạn gửi một <code class="tp">String</code> qua kênh, chỉ còn một chủ — và trình biên dịch biết điều đó.</p>"#,
            r#"<p>Hãy cẩn thận với thứ tự khóa khi dùng nhiều <code class="tp">Mutex</code>: hai tuyến khóa theo thứ tự ngược nhau sẽ deadlock. Một quy ước toàn cục về thứ tự là cách phòng ngừa rẻ nhất.</p>"#,
            r#"<h3>Chia sẻ trạng thái</h3>"#,
            r#"<p>Khi thật sự cần trạng thái chung, dùng <code class="tp">Arc&lt;Mutex&lt;T&gt;&gt;</code>. <code class="tp">Arc</code> cho phép nhiều chủ qua các tuyến, <code class="tp">Mutex</code> đảm bảo chỉ một người sửa tại một thời điểm. Khóa được nhả tự động khi guard ra khỏi phạm vi — kể cả khi panic.</p>"#,
            r#"<p>Khi cần giới hạn số việc song song, hãy dùng semaphore hoặc channel có dung lượng. Đừng tạo một nghìn tuyến rồi hy vọng hệ điều hành chịu được.</p>"#,
            r#"<h3>RwLock</h3>"#,
            r#"<p><code class="tp">RwLock</code> cho nhiều độc giả hoặc một người ghi, giống <code class="tp">RefCell</code> nhưng an toàn đa tuyến. Nó tốt khi đọc nhiều hơn ghi rõ rệt; với tỉ lệ cân bằng, <code class="tp">Mutex</code> thường nhanh hơn vì đơn giản hơn.</p>"#,
            r#"<p>Và nhớ rằng <code class="tp">join()</code> trả về <code class="tp">Result</code>: nếu tuyến con panic, bạn nhận được lỗi thay vì giá trị. Đó là cách panic lan truyền có kiểm soát.</p>"#,
            r#"<h3>Send và Sync</h3>"#,
            r#"<p>Hai trait đánh dấu này là nền của toàn bộ câu chuyện: <code class="tp">Send</code> nghĩa là giá trị chuyển được sang tuyến khác, <code class="tp">Sync</code> nghĩa là tham chiếu tới nó chia sẻ được. Hầu hết kiểu có cả hai; <code class="tp">Rc</code> thì không — và đó là lý do nó không dùng được giữa các tuyến.</p>"#,
            r#"<p>Một mẫu hay dùng: chia dữ liệu thành các đoạn, mỗi tuyến xử lý một đoạn, rồi gộp kết quả. Nó tránh được hầu hết nhu cầu đồng bộ.</p>"#,
            r#"<h3>Scoped threads</h3>"#,
    ],
};

pub const VI_CH11: Article = Article {
    chapter_id: "files",
    lang: "vi",
    title: "Kho lưu trữ tệp",
    paragraphs: &[
            r#"<p>Cuối cùng, chương trình phải chạm vào thế giới thật: đọc tệp, ghi tệp, và xử lý mọi thứ có thể sai trên đường. Chương này là nơi <code class="tp">Result</code>, <code class="tp">?</code> và quyền sở hữu gặp nhau trong công việc hằng ngày.</p>"#,
            r#"<pre><code>use std::fs;\n\nlet scroll = fs::read_to_string(\"garden.txt\")?;\nprintln!(\"{}\", scroll);   // the whole file, one gulp\n</code></pre>"#,
            r#"<h3>Đọc cả tệp</h3>"#,
            r#"<pre><code>use std::fs;\n\nfs::write(\"garden.txt\", \"planted: 3 ferns\\n\")?;   // create or overwrite\n</code></pre>"#,
            r#"<p><code class="tp">fs::read_to_string</code> đọc trọn tệp vào một <code class="tp">String</code> và trả về <code class="tp">Result</code>. Nó tiện cho tệp cấu hình nhỏ. Với tệp lớn, nó nạp tất cả vào bộ nhớ — hãy dùng <code class="tp">BufReader</code> và đọc từng dòng thay vì.</p>"#,
            r#"<pre><code>use std::fs::File;\n\nlet mut ledger = File::create(\"ledger.txt\")?;   // fresh, truncated\n</code></pre>"#,
            r#"<h3>Ghi tệp</h3>"#,
            r#"<pre><code>use std::io::Write;\n\nlet mut ledger = File::create(\"ledger.txt\")?;\nledger.write_all(b\"day 1: planted ferns\\n\")?;\nledger.write_all(b\"day 2: ferns thrive\\n\")?;\n</code></pre>"#,
            r#"<p>Một điểm thực dụng: <code class="tp">fs::read_dir</code> không sắp xếp kết quả. Nếu bạn cần thứ tự ổn định — cho test hoặc cho đầu ra — hãy thu thập rồi sắp xếp theo đường dẫn.</p>"#,
            r#"<pre><code>use std::fs::File;\nuse std::io::{self, BufRead};\n\nlet reader = BufReader::new(File::open(\"garden.log\")?);\nfor line in reader.lines() {\n    let line = line?;\n    println!(\"row: {line}\");\n}\n</code></pre>"#,
            r#"<p><code class="tp">fs::write</code> ghi đè toàn bộ nội dung trong một lời gọi. Với nhiều lần ghi, mở <code class="tp">File</code> và dùng <code class="tp">write_all</code> hoặc <code class="tp">BufWriter</code>. Nhớ rằng ghi có thể thất bại giữa chừng — đĩa đầy, quyền, mạng — nên luôn kiểm tra <code class="tp">Result</code>.</p>"#,
            r#"<pre><code>use std::io::BufRead;\n\nlet mut name = String::new();\nlet bytes = reader.read_line(&amp;mut name)?;   // includes '\\n'\nlet name = name.trim().to_string();         // polite version\n</code></pre>"#,
            r#"<h3>Đường dẫn</h3>"#,
            r#"<pre><code>use std::fs;\n\nlet meta = fs::metadata(\"garden.txt\")?;\nprintln!(\"{} bytes, file? {}\", meta.len(), meta.is_file());\n</code></pre>"#,
            r#"<p><code class="tp">Path</code> và <code class="tp">PathBuf</code> là kiểu cho đường dẫn, tương ứng <code class="tp">&amp;str</code> và <code class="tp">String</code>. Dùng <code class="tp">Path::join</code> thay vì ghép chuỗi, vì nó biết dấu phân cách của nền tảng và xử lý đúng các trường hợp biên.</p>"#,
            r#"<pre><code>use std::fs;\n\nif fs::metadata(\"tmp_scroll.txt\").is_ok() {\n    fs::remove_file(\"tmp_scroll.txt\")?;   // gone, no second chances\n}\n</code></pre>"#,
            r#"<h3>Metadata</h3>"#,
            r#"<p>Khi làm việc với tệp cấu hình, hãy tách việc đọc khỏi việc phân tích: đọc ra chuỗi, rồi phân tích. Hai bước riêng cho hai loại lỗi riêng, và thông điệp sẽ rõ hơn nhiều.</p>"#,
            r#"<p><code class="tp">fs::metadata</code> cho kích thước, thời gian sửa, và loại tệp mà không mở nội dung. <code class="tp">fs::read_dir</code> liệt kê thư mục và trả về iterator các <code class="tp">Result</code> — vì một mục có thể không đọc được trong khi những mục khác vẫn ổn.</p>"#,
            r#"<h3>Đường dẫn tương đối</h3>"#,
            r#"<p>Đường dẫn tương đối phụ thuộc thư mục làm việc hiện tại, thứ thay đổi tuỳ cách chương trình được chạy. Với công cụ CLI, hãy dùng đường dẫn tuyệt đối hoặc neo vào vị trí tệp thực thi để hành vi ổn định.</p>"#,
            r#"<h3>Ngữ cảnh cho lỗi IO</h3>"#,
            r#"<p>Với tệp lớn, <code class="tp">BufReader</code> là bắt buộc nếu bạn đọc từng dòng: đọc không đệm sẽ gọi syscall cho mỗi byte và chậm hơn hàng trăm lần.</p>"#,
            r#"<p><code class="tp">std::io::Error</code> chỉ nói «cái gì», không nói «ở đâu». Hãy bọc bằng <code class="tp">?</code> cùng một lớp ngữ cảnh — hoặc <code class="tp">anyhow::Context</code> — để thông điệp cuối cùng có cả đường dẫn. Đây là khác biệt giữa log hữu ích và log vô dụng.</p>"#,
            r#"<h3>Ghi an toàn</h3>"#,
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
    VI_CH09,
    VI_CH10,
    VI_CH11,

];

/// The Vietnamese edition of one chapter, if it exists.
pub fn find_vi(chapter_id: &str) -> Option<&'static Article> {
    VI_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}
