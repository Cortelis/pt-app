//! Japanese editions of the Go Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Japanese.

use crate::golang::articles::Article;

pub const JA_CH01: Article = Article {
    chapter_id: "basics",
    lang: "ja",
    title: "巣穴の最初の一歩：package、var、型、ゼロ値",
    paragraphs: &[
        r#"<p>Go は Google で、ある種の痛みを解くために設計されました。大きなコードベース、多くのエンジニア、遅いビルド。結果は、強い意見を持つ小さな言語です。ひとつの整形スタイル、ひとつのループキーワード、例外なし、クラスなし。インタープリタのように感じられるほど速くコンパイルし、疑わしいだけのコードはコンパイルを拒みます。</p>"#,
        r#"<h3>コンパイルされる静的型付け言語</h3>"#,
        r#"<p>すべての Go プログラムは単一のネイティブバイナリにコンパイルされます。型はコンパイル時に検査され、未使用の変数とインポートは警告ではなくエラーで、できたバイナリにはインストールすべき実行時依存がありません。だから Go はコマンドラインツールとネットワークサービスで人気です。配るファイルはひとつ、性能は予測可能。</p>"#,
        r#"<pre><code>package main

import "fmt"

func main() {
    fmt.Println("Hello, Ferris!")
}
</code></pre>"#,
        r#"<p>ファイルはパッケージから始まります。<code class="tp">package main</code> は特別で、実行可能なプログラムを宣言し、<code class="tp">func main</code> が実行の開始点です。それ以外のパッケージ名は、他のパッケージがインポートできるライブラリになります。</p>"#,
        r#"<h3>var、:=、そして宣言の形</h3>"#,
        r#"<p>Go は左から右へ読みます。名前が先、型が後です。<code class="kw">var</code> はどこでも使え、型を明示できます。<code class="tp">:=</code> は関数の中だけで使え、値から型を推論します。どちらも宣言で、違いはどこまで書き下したいかです。</p>"#,
        r#"<pre><code>var energy int = 100      // explicit
var name = "Ferris"       // inferred, package level allowed
level := 7                // short form, functions only

energy, level = level, energy   // multiple assignment, swaps
</code></pre>"#,
        r#"<p>多重代入は芸ではありません。関数が値とエラーを並べて返す方法であり、2つの変数を一時変数なしで入れ替える方法です。右辺は代入の前に評価されるので、<code class="tp">a, b = b, a</code> は明確に定義されます。</p>"#,
        r#"<h3>型とゼロ値</h3>"#,
        r#"<p>Go の組み込み型は少ないものです。複数の幅の符号付き・符号なし整数、<code class="tp">float32</code>/<code class="tp">float64</code>、<code class="tp">complex</code>、<code class="tp">bool</code>、<code class="tp">string</code>、そして <code class="tp">byte</code>（<code class="tp">uint8</code> の別名）と <code class="tp">rune</code>（<code class="tp">int32</code> の別名で、Unicode コードポイント1つ）。</p>"#,
        r#"<pre><code>var i int        // 0
var f float64    // 0
var s string     // ""
var b bool       // false
var p *int       // nil

fmt.Println(i, f, s, b, p)
</code></pre>"#,
        r#"<p>すべての変数は<i>ゼロ値</i>で初期化されます。安全な Go に未初期化メモリはありません。静かですが深い設計判断です。ゼロで埋まった構造体は妥当で、nil のスライスは読み取りも追加もでき、安全のためにコンストラクタを書く必要はありません。</p>"#,
        r#"<h3>定数と iota</h3>"#,
        r#"<p><code class="kw">const</code> はコンパイル時の値を宣言します。型なし定数は型付きより柔軟です。文脈に適応するので、定数 <code class="tp">100</code> は変換なしで <code class="tp">int</code> にも <code class="tp">float64</code> にも <code class="tp">byte</code> にもなれます。</p>"#,
        r#"<pre><code>const Name = "Ferris"
const Pi = 3.14159

const (
    StatusIdle = iota   // 0
    StatusBusy          // 1
    StatusDone          // 2
)
</code></pre>"#,
        r#"<p><code class="tp">iota</code> は <code class="kw">const</code> ブロックごとにリセットされるカウンタです。魔法の数値なしで列挙を読めるようにするために存在し、<code class="tp">StatusIdle Status = iota</code> の作法は実際の Go コードの至るところにあります。</p>"#,
        r#"<h3>整形は好みの問題ではない</h3>"#,
        r#"<p><code class="tp">gofmt</code> はファイルを唯一の正しい配置に書き換えます。字下げはタブ、条件を囲む括弧はなし、波括弧は同じ行。すべての Go プログラマが実行し、すべてのエディタが保存時に実行します。その結果、見知らぬ人の Go コードが見慣れたものになります。</p>"#,
        r#"<pre><code>go fmt ./...
go vet ./...
go run main.go
go build -o garden .
</code></pre>"#,
        r#"<p><code class="tp">go vet</code> はコンパイラが許してしまう誤りを捕まえます。動詞が違う <code class="tp">Printf</code>、自己代入、失われた cancel 関数。フォーマッタと合わせて、最小限で普遍的に合意された道具立てになります。設定ファイルも議論も要りません。</p>"#,
        r#"<h3>文字列はバイト、rune は文字</h3>"#,
        r#"<p>Go の文字列は不変のバイト列で、慣習的に UTF-8 です。<code class="tp">len</code> はバイトを数え、<code class="tp">range</code> は rune を復号します。ASCII では両者が一致するので、その差は後になって噛みつきます。</p>"#,
        r#"<pre><code>s := "🦀"
fmt.Println(len(s))          // 4 bytes
for i, r := range s {
    fmt.Println(i, r)        // 0 129408
}

fmt.Println(string([]rune(s)[0])) // the crab
</code></pre>"#,
        r#"<p>文字列の添字は文字ではなく <code class="tp">byte</code> を返します。文字が必要なら <code class="tp">[]rune</code> に変換するか <code class="kw">range</code> で反復しましょう。ASCII の性能が必要なら、バイトがまさに正解です。</p>"#,
        r#"<h3>初日が教えること</h3>"#,
        r#"<p>使う近くで宣言し、関数の中では <code class="tp">:=</code> を好み、ゼロ値に仕事をさせ、フォーマッタは何も考えずに走らせる。コンパイラが厳しいのは意図的です。未使用の変数は症状であって、迷惑ではありません。フェリスなら習慣をひとつ足すでしょう。エラーメッセージを注意深く読むこと。Go のものは短く、字義どおりで、ほとんど常に正しいのです。</p>"#,
    ],
};



/// Japanese edition of a chapter, if it has been translated yet.
pub fn find_ja(chapter_id: &str) -> Option<&'static Article> {
    JA_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}

pub const JA_CH02: Article = Article {
    chapter_id: "flow",
    lang: "ja",
    title: "制御の流れの川：if、for、switch、defer",
    paragraphs: &[
        r#"<p>Go の制御の流れは意図的に小さいものです。ループキーワードはひとつ、三項演算子なし、<code class="tp">while</code> なし、フォールスルーしない <code class="tp">switch</code>。機能不足に見えるものは取引です。同じことを書く方法が少なければ、読み間違える方法も少なくなります。</p>"#,
        r#"<h3>if は自分の変数を宣言できる</h3>"#,
        r#"<p><code class="kw">if</code> は短い文で始められ、その変数は枝の中だけで生きます。エラー変数を使う検査の中に閉じ込める定番の方法です。</p>"#,
        r#"<pre><code>if data, err := os.ReadFile("notes.txt"); err != nil {
    fmt.Println("failed:", err)
} else {
    fmt.Println(len(data), "bytes")
}
// data and err are gone here
</code></pre>"#,
        r#"<p>条件を囲む括弧はなく、一行でも波括弧は必須です。同じ形が <code class="kw">switch</code> でも使えるので、Go のコードに長生きする一時変数はほとんどありません。</p>"#,
        r#"<h3>for が唯一のループ</h3>"#,
        r#"<p>ひとつのキーワードが3つの古典的ループを覆います。3部なら C 風の <code class="kw">for</code>、条件だけなら <code class="kw">while</code>、何もなければ無限ループです。</p>"#,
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
        r#"<p><code class="kw">do...while</code> はありませんが、効果は簡単です。ループの前に本体を一度実行します。ループ変数がループのスコープに閉じるので、クロージャは正しく捕まえます。他の言語が後から patch せねばならなかった問題です。</p>"#,
        r#"<h3>range は構造を歩く</h3>"#,
        r#"<p><code class="kw">range</code> はスライスと配列には添字と値のコピー、マップにはキーと値、文字列にはバイト位置と rune、チャネルには値だけを生みます。</p>"#,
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
        r#"<p>2つの細部が重要です。値は<i>コピー</i>なので、変更してもスライスには触れません。そしてマップの反復順は意図的にランダム化されるので、それに依存するコードは言語が隠すことを拒むバグです。</p>"#,
        r#"<pre><code>items := []string{"fire", "ice"}
for _, v := range items {
    v = strings.ToUpper(v)      // changes the copy only
}
fmt.Println(items)              // unchanged

for i := range items {
    items[i] = strings.ToUpper(items[i])   // this one works
}
</code></pre>"#,
        r#"<h3>switch、罠なし</h3>"#,
        r#"<p>case は既定でフォールスルーしないので、古典的な <code class="kw">break</code> 忘れのバグは起こりえません。フォールスルーが欲しければ明示的に求めます。式のない <code class="kw">switch</code> は if/else-if 連鎖をきれいに書く方法です。</p>"#,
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
        r#"<p>複数の値をカンマで区切ってひとつの case に並べられます。型スイッチは同じキーワードを特別なアサーション形式で使います。構造体の章の主題です。</p>"#,
        r#"<h3>defer：忘れられない後片付け</h3>"#,
        r#"<p>遅延呼び出しはスタックに積まれ、囲む関数が戻るときに逆順で実行されます。panic のときでも。ファイルを閉じ、ミューテックスを解除し、タイマーを止める標準的な方法です。</p>"#,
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
        r#"<p>2つの微妙さがあります。引数は実行時ではなく <code class="kw">defer</code> の瞬間に評価され、呼び出しは後入れ先出しで走ります。だから <code class="tp">mu.Lock()</code> の直後に <code class="tp">defer mu.Unlock()</code> と書く組が正しく、読みやすくなります。</p>"#,
        r#"<pre><code>for i := 0; i &lt; 3; i++ {
    defer fmt.Println(i)     // prints 2, 1, 0
}
</code></pre>"#,
        r#"<h3>ラベル、まれだが役に立つ</h3>"#,
        r#"<p>ラベルは <code class="kw">break</code> や <code class="kw">continue</code> の対象を外側のループにします。2段抜けるためだけに存在する真偽値フラグの、きれいな代替です。</p>"#,
        r#"<pre><code>outer:
for i := 0; i &lt; 3; i++ {
    for j := 0; j &lt; 3; j++ {
        if i+j == 3 {
            break outer
        }
    }
}
</code></pre>"#,
        r#"<p>入れ子が本当に2段のときにラベルを使いましょう。3段必要なら、その関数は分割を望んでいます。Go の制御の流れは、この庭の他の言語と同じく、早期 return する小さな関数に報います。</p>"#,
        r#"<p>この章を一文で：条件の中で宣言し、ひとつのキーワードでループし、フォールスルーなしで分岐し、すべての後片付けを defer する。書くほとんどすべての手続き的 Go を覆う4つの規則です。</p>"#,
    ],
};



pub const JA_CH03: Article = Article {
    chapter_id: "collections",
    lang: "ja",
    title: "スライスの革袋：配列、スライス、マップ",
    paragraphs: &[
        r#"<p>Go には知っておくべきコンテナが3つあります。配列（固定長で、直接はめったに使わない）、スライス（働き者）、マップ（キー検索）。スライスヘッダ — ポインタ、長さ、容量 — の理解が、この章で最も役立つ知識です。コピー、別名、そして <code class="tp">append</code> のコストを説明してくれるからです。</p>"#,
        r#"<h3>配列は値、スライスは眺め</h3>"#,
        r#"<p>配列は型の一部である固定長を持ちます。配列の代入はすべての要素をコピーします。スライスは背後の配列を指す小さなヘッダなので、代入はデータではなくヘッダをコピーします。</p>"#,
        r#"<pre><code>var a [3]int = [3]int{1, 2, 3}
b := a                  // a full copy
b[0] = 99
fmt.Println(a[0])       // 1

s := []int{1, 2, 3}
t := s                  // same backing array
t[0] = 99
fmt.Println(s[0])       // 99
</code></pre>"#,
        r#"<p>参照ベースの言語から来た人が Go の値意味論に驚く最初の場所です。スライスはポインタを含むので参照のように振る舞いますが、ヘッダ自体はコピーされます。</p>"#,
        r#"<h3>長さと容量</h3>"#,
        r#"<p><code class="tp">len</code> は読める要素数です。<code class="tp">cap</code> はランタイムが新しい配列を確保する前に収まる数です。スライスは容量までしか伸ばせないので、<code class="tp">s[:cap(s)]</code> は合法で <code class="tp">s[:cap(s)+1]</code> は panic します。</p>"#,
        r#"<pre><code>s := make([]int, 2, 5)
fmt.Println(len(s), cap(s))   // 2 5

s = s[:4]                     // legal: within capacity
fmt.Println(len(s), cap(s))   // 4 5

// s = s[:6]                  // panic: beyond capacity
</code></pre>"#,
        r#"<p><code class="tp">make([]T, 0, n)</code> で事前確保するのは、要素数が分かっているときの定番の最適化です。何度もの再確保が一度の確保になります。</p>"#,
        r#"<h3>append と再確保の規則</h3>"#,
        r#"<p><code class="tp">append</code> は新しいヘッダを返します。容量が足りれば既存の配列に書き、足りなければより大きな配列を確保してコピーします。結果を代入し忘れるのは、コンパイラが捕まえられない古典的なバグです。</p>"#,
        r#"<pre><code>nums := []int{1, 2}
nums = append(nums, 3)     // correct
fmt.Println(nums)          // [1 2 3]

append(nums, 4)            // compiles, result discarded
fmt.Println(nums)          // still [1 2 3]
</code></pre>"#,
        r#"<p>背後の配列は共有されうるので、部分スライスへの append が、別のスライスからまだ見えているデータを上書きすることがあります。それが問題になるときは、組み込みの <code class="tp">copy</code> か新しい <code class="tp">make</code> で明示的にコピーしましょう。</p>"#,
        r#"<pre><code>base := []int{1, 2, 3, 4}
head := base[:2]
tail := append(head, 99)      // may overwrite base[2]

fmt.Println(base)             // [1 2 99 4] — surprising!
</code></pre>"#,
        r#"<h3>マップとカンマ ok の作法</h3>"#,
        r#"<p>マップは型付きのキーと値を持つハッシュテーブルです。存在しないキーを読むとゼロ値が返るので、「無い」と「あるがゼロ」を見分けるには2結果の形を使います。</p>"#,
        r#"<pre><code>bag := map[string]int{"coins": 10}

fmt.Println(bag["gems"])         // 0 — missing

v, ok := bag["gems"]
fmt.Println(v, ok)               // 0 false

if _, ok := bag["coins"]; ok {
    fmt.Println("has coins")
}
</code></pre>"#,
        r#"<p>マップは書く前に作る必要があります。nil のマップは読み取りは平気ですが、代入で panic します。反復順は意図的にランダム化されるので、安定した順序を得るにはキーを並べ替えるしかありません。</p>"#,
        r#"<pre><code>keys := make([]string, 0, len(bag))
for k := range bag {
    keys = append(keys, k)
}
sort.Strings(keys)
for _, k := range keys {
    fmt.Println(k, bag[k])
}
</code></pre>"#,
        r#"<h3>削除とコピー</h3>"#,
        r#"<p><code class="tp">delete</code> はキーを取り除き、無ければ何もしません。<code class="tp">copy</code> はスライス間で要素を複製し、コピーした数を返します。2つの長さの小さいほうです。</p>"#,
        r#"<pre><code>delete(bag, "coins")
fmt.Println(len(bag))          // 0

dst := make([]int, 2)
n := copy(dst, []int{1, 2, 3})
fmt.Println(n, dst)            // 2 [1 2]
</code></pre>"#,
        r#"<p>スライスから要素を除くには、両側をつなげます。<code class="tp">s = append(s[:i], s[i+1:]...)</code>。末尾がずれ、背後の配列の最後のスロットが重複して残ります。無害ですが、要素が大きいときは知っておく価値があります。</p>"#,
        r#"<h3>並べ替えとテキスト</h3>"#,
        r#"<p><code class="tp">sort</code> パッケージはその場で並べ替えます。<code class="tp">sort.Ints</code> と <code class="tp">sort.Strings</code> がよくある場合を覆い、それ以外は <code class="tp">sort.Slice</code> に less 関数を渡します。</p>"#,
        r#"<pre><code>nums := []int{3, 1, 2}
sort.Ints(nums)                 // [1 2 3]

people := []string{"Ferris", "Bo"}
sort.Slice(people, func(i, j int) bool {
    return len(people[i]) &lt; len(people[j])
})
</code></pre>"#,
        r#"<p><code class="tp">strings</code> と <code class="tp">strconv</code> がテキスト仕事の大半を担います。<code class="tp">Split</code>、<code class="tp">Join</code>、<code class="tp">Contains</code>、<code class="tp">TrimSpace</code>、<code class="tp">Atoi</code>、<code class="tp">Itoa</code>、<code class="tp">ParseFloat</code>。失敗しうる変換はどれもエラーを返し、無視するのはコンパイラが代わりにしない判断です。</p>"#,
        r#"<pre><code>parts := strings.Split("fire,ice", ",")
fmt.Println(strings.Join(parts, " + "))

n, err := strconv.Atoi("42")
if err != nil {
    fmt.Println("not a number")
}
fmt.Println(n + 1)
</code></pre>"#,
        r#"<p>革袋は整理されました。固定の記録には配列、並びにはスライス、検索にはマップ、残りは標準ライブラリ。操作で選びましょう。末尾に足す、キーで引く、マップで重複を除く。そうすればコードが自分を説明します。</p>"#,
    ],
};



pub const JA_CH04: Article = Article {
    chapter_id: "functions",
    lang: "ja",
    title: "関数の工房：複数の戻り値、クロージャ、defer",
    paragraphs: &[
        r#"<p>Go の関数は素朴に見えます。キーワード、名前、型付きの引数、型付きの結果。面白いのは、何を返せるか、何を捕まえられるか、何を先延ばしにできるかです。複数の結果、クロージャ、<code class="kw">defer</code>。定番の Go のほとんどは、この3つに住んでいます。</p>"#,
        r#"<h3>関数は値</h3>"#,
        r#"<p>関数は第一級の値です。変数にしまえ、引数として渡せ、返せます。関数型はキーワード、引数の型、結果の型で書きます。</p>"#,
        r#"<pre><code>func add(a, b int) int { return a + b }

var op func(int, int) int = add
fmt.Println(op(2, 3))          // 5

func apply(f func(int, int) int, a, b int) int {
    return f(a, b)
}
fmt.Println(apply(add, 4, 5))  // 9
</code></pre>"#,
        r#"<p>これが Go のコールバック、ミドルウェア、戦略パターンのすべての基礎です。継承に手を伸ばす必要はなく、振る舞いを渡します。</p>"#,
        r#"<h3>複数の結果</h3>"#,
        r#"<p>関数は複数の値を返せます。慣習として最後はエラーで、呼び出し側はすぐ確認します。Go が制御の流れを隠さずに例外を置き換える方法です。</p>"#,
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
        r#"<p>呼び出し側は、<code class="tp">_</code> で目に見えて捨てない限り、エラーをうっかり無視できません。判断が明示されるのです。その可視性が、Go のエラー様式の論拠のすべてです。</p>"#,
        r#"<h3>名前付き戻り値</h3>"#,
        r#"<p>結果には名前を付けられます。名前付きの結果はゼロ値で初期化された変数で、裸の <code class="kw">return</code> が現在の値を返します。署名が明確になるときに使い、タイピングを省く手段にはしないこと。</p>"#,
        r#"<pre><code>func split(sum int) (x, y int) {
    x = sum * 4 / 9
    y = sum - x
    return
}

fmt.Println(split(17))         // 7 10
</code></pre>"#,
        r#"<p>名前付きの結果は <code class="kw">defer</code> にも参加します。遅延関数が、呼び出し側が見る前に読んだり変更したりできます。出ていくときにエラーへ文脈を足すのに便利です。</p>"#,
        r#"<h3>可変長引数</h3>"#,
        r#"<p>型の前に3つの点を置くと、最後の引数が残りすべてを集めるスライスになります。呼び出し側では同じ3つの点が、スライスを引数へ展開します。</p>"#,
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
        r#"<p><code class="tp">fmt.Println</code> は可変長で、<code class="tp">append</code> も精神としてはそうです。関数の中のスライスは普通のスライスなので、<code class="tp">...</code> で渡し直すのは無料です。</p>"#,
        r#"<h3>クロージャ</h3>"#,
        r#"<p>関数リテラルは周囲のスコープの変数を捕まえられます。捕まえた変数はコピーではなく共有なので、クロージャは呼び出しのあいだ状態を保てます。</p>"#,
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
        r#"<p>Go 1.22 からループ変数は反復ごとに別物なので、ループ内で作ったクロージャは別々の値を捕まえます。それ以前は、すべてのクロージャが最終値を見ました。他の言語も直さねばならなかった古典的なバグです。</p>"#,
        r#"<pre><code>funcs := make([]func(), 0, 3)
for i := 0; i &lt; 3; i++ {
    funcs = append(funcs, func() { fmt.Println(i) })
}
for _, f := range funcs {
    f()                        // 0 1 2
}
</code></pre>"#,
        r#"<h3>defer、静かな働き者</h3>"#,
        r#"<p>遅延呼び出しは関数が戻るときに逆順で走ります。引数は即座に評価されるので、<code class="tp">defer f.Close()</code> の形は、あとで変数が代入し直されても正しいファイルを捕まえます。</p>"#,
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
        r#"<p>2つの規則が遅延コードを正直に保ちます。長いループの中で defer しないこと（関数が戻るまでスタックが伸びます）、遅延メソッド呼び出しはレシーバを即座に評価することを覚えておくこと。どちらも、知っていればコードレビューで見えます。</p>"#,
        r#"<h3>メソッドはレシーバ付きの関数</h3>"#,
        r#"<p>メソッドは、最初の引数が名前の前に書かれた関数です。そのレシーバは値にもポインタにもなれ、選択が元を変更するかどうかを決めます。</p>"#,
        r#"<pre><code>type Counter struct{ n int }

func (c *Counter) Inc()      { c.n++ }
func (c Counter) Value() int { return c.n }

var c Counter
c.Inc()
fmt.Println(c.Value())        // 1
</code></pre>"#,
        r#"<p>メソッド値（括弧なしの <code class="tp">c.Inc</code>）は、そのレシーバに束縛された普通の関数値です。ゴルーチンやコールバックへ渡すのが簡単になります。</p>"#,
        r#"<p>工房の規則：関数は小さく、エラーは最後に返し、結果の名前は役立つときだけ付け、すべての後片付けを defer する。Go の様式の残りは、この4つの習慣から従います。</p>"#,
    ],
};



pub const JA_CH05: Article = Article {
    chapter_id: "structs",
    lang: "ja",
    title: "構造体の神殿：メソッド、埋め込み、インターフェース",
    paragraphs: &[
        r#"<p>Go にクラスも継承も <code class="tp">implements</code> キーワードもありません。あるのは構造体、レシーバ付きのメソッド、埋め込み、そして暗黙に満たされるインターフェースです。その組み合わせが、階層よりも合成に近い様式を生みます。Go のコードが平坦に保たれる理由です。</p>"#,
        r#"<h3>構造体は値</h3>"#,
        r#"<p>構造体は名前付きのフィールドをまとめます。値型なので、代入はすべてのフィールドをコピーし、関数へ渡せばまたコピーされます。実装の細部ではなく、推論の基礎となる意味論です。</p>"#,
        r#"<pre><code>type Crab struct {
    Name   string
    Energy int
}

a := Crab{Name: "Ferris", Energy: 100}
b := a                  // a full copy
b.Energy = 50
fmt.Println(a.Energy)   // 100
</code></pre>"#,
        r#"<p>構造体は値なので、ゼロの構造体は妥当で役に立ちます。<code class="tp">var c Crab</code> は空文字列とゼロの数値を持ちます。ゼロ値がそのまま使えるように型を設計すれば、コンストラクタはめったに要りません。</p>"#,
        r#"<h3>メソッドとレシーバ</h3>"#,
        r#"<p>メソッドはレシーバ付きの関数です。レシーバは値（コピーを扱う）にもポインタ（元を扱う）にもなれます。目安：変更するとき、構造体が大きいとき、他のメソッドとの一貫性が要るときはポインタレシーバ。</p>"#,
        r#"<pre><code>func (c Crab) Wave() string     { return c.Name + " waves" }
func (c *Crab) Spend(n int)     { c.Energy -= n }

c := Crab{Name: "Ferris", Energy: 100}
c.Spend(30)
fmt.Println(c.Energy)           // 70
fmt.Println(c.Wave())           // Ferris waves
</code></pre>"#,
        r#"<p>アドレス可能な値に対してポインタメソッドを呼ぶと、Go は自動でアドレスを取ります。だから <code class="tp">c.Spend(30)</code> が明示的な <code class="tp">&amp;</code> なしで動きます。アドレス不可能な値（たとえばマップの要素）では、同じメソッドはコンパイルできません。</p>"#,
        r#"<h3>埋め込みは合成で、継承ではない</h3>"#,
        r#"<p>フィールド名なしで型名を書くと埋め込みになります。外側の構造体は内側の型のフィールドとメソッドを得て、自分のものであるかのように昇格します。ただしサブタイプ関係はありません。</p>"#,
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
        r#"<p>埋め込みは Go のコード再利用の答えです。合成なので、外側の型は自分のメソッドを定義するだけで昇格したメソッドを上書きでき、内側の値は型名で引き続き触れます。</p>"#,
        r#"<h3>インターフェースは暗黙に満たされる</h3>"#,
        r#"<p>インターフェースはメソッドの署名を並べます。そのメソッドを持つ型はどれでも満たします。宣言も登録も要りません。だから Go のインターフェースはたいてい小さく、消費者側で定義されます。</p>"#,
        r#"<pre><code>type Waver interface {
    Wave() string
}

func greet(w Waver) string { return w.Wave() }

var c Crab = Crab{Name: "Ferris"}
fmt.Println(greet(c))        // Ferris waves
fmt.Println(greet(KingCrab{Crab: c})) // also works
</code></pre>"#,
        r#"<p>慣習はインターフェースあたり1つか2つのメソッドです。<code class="tp">Stringer</code>、<code class="tp">error</code>、<code class="tp">io.Reader</code>、<code class="tp">io.Writer</code>。小さなインターフェースは合成でき、大きなものは満たすのも模擬するのも難しくなります。</p>"#,
        r#"<h3>型アサーションと型スイッチ</h3>"#,
        r#"<p>インターフェース値は具体的な型を抱えます。型アサーションがそれを取り出し、2結果の形は panic せずに成功したかを報告します。型スイッチは複数の可能性を一度に扱います。</p>"#,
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
        r#"<p>空のインターフェース <code class="tp">any</code> は何でも受け入れるので、型システムの非常口になります。境界 — JSON、ログ、汎用コンテナ — で使い、できるだけ早く元の型に戻しましょう。</p>"#,
        r#"<h3>コンストラクタと Stringer</h3>"#,
        r#"<p>Go にコンストラクタはありません。慣習は <code class="tp">NewX</code> という名前の関数で、使える状態の値を返します。型が変更可能な状態を持つなら、たいていポインタです。</p>"#,
        r#"<pre><code>func NewCrab(name string) *Crab {
    return &amp;Crab{Name: name, Energy: 100}
}

func (c Crab) String() string {
    return "🦀 " + c.Name
}

fmt.Println(NewCrab("Ferris"))   // 🦀 Ferris
</code></pre>"#,
        r#"<p><code class="tp">String() string</code> を実装すると、型が <code class="tp">fmt</code> に接続されます。すべての表示、すべての <code class="tp">%v</code>、すべてのログ行がそれを使います。メソッドひとつで、型は生の構造体に見えなくなります。</p>"#,
        r#"<p>神殿は小さな部品から建ちます。明確なゼロ値を持つ構造体、正直なレシーバのいくつかのメソッド、再利用のための埋め込み、境界の1メソッドインターフェース。階層も基底クラスもなく、だからプログラムが育っても壊れるものがほとんどありません。</p>"#,
    ],
};



pub const JA_CH06: Article = Article {
    chapter_id: "errors",
    lang: "ja",
    title: "エラーの法廷：error、ラップ、panic、recover",
    paragraphs: &[
        r#"<p>Go は失敗を普通の結果として扱います。失敗しうる関数は最後の値としてエラーを返し、呼び出し側がどうするかを決めます。<code class="tp">try</code> も <code class="tp">catch</code> も、想定内の問題のためのスタック巻き戻しもありません。意図的な取引です。呼び出し側の行は増え、遠くでの驚きはずっと減ります。</p>"#,
        r#"<h3>error はインターフェース</h3>"#,
        r#"<p>組み込みの <code class="tp">error</code> 型はメソッドをひとつ持つインターフェースです。<code class="tp">Error() string</code>。これを実装するものは何でもエラーです。契約はそれだけなので、独自のエラー型は安く作れます。</p>"#,
        r#"<pre><code>type GardenError struct{ Plot int }

func (e GardenError) Error() string {
    return fmt.Sprintf("plot %d is already taken", e.Plot)
}

var err error = GardenError{Plot: 7}
fmt.Println(err)                 // plot 7 is already taken
</code></pre>"#,
        r#"<p>nil のエラーは成功を意味します。作法はいつも同じです。呼び、確認し、早期に返す。繰り返しが要点で、失敗の道がすべて、失敗しうるコードの中に見えます。</p>"#,
        r#"<h3>センチネルエラー</h3>"#,
        r#"<p>センチネルエラーは比較のために使うパッケージレベルの値です。<code class="tp">io.EOF</code> と <code class="tp">sql.ErrNoRows</code> が有名で、呼び出し側はメッセージを解析せずに特定の状態を認識できます。</p>"#,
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
        r#"<p>センチネルエラーは、その状態がパッケージの契約の一部であるときに最もよく働きます。それ以外には、ラップがより多くの文脈を与え、連鎖を検査可能に保ちます。</p>"#,
        r#"<h3>%w によるラップ</h3>"#,
        r#"<p><code class="tp">%w</code> 動詞を伴う <code class="tp">fmt.Errorf</code> はエラーを包みます。メッセージは文脈を得て、元のエラーは到達可能なままです。<code class="tp">%w</code> がなければ、文字列を整形して連鎖を失っています。</p>"#,
        r#"<pre><code>func load(path string) error {
    data, err := os.ReadFile(path)
    if err != nil {
        return fmt.Errorf("load %s: %w", path, err)
    }
    _ = data
    return nil
}
</code></pre>"#,
        r#"<p>できたメッセージは道のように読めます。「load notes.txt: open notes.txt: no such file or directory」。この連鎖を <code class="tp">errors.Is</code> と <code class="tp">errors.As</code> が辿るので、包まれたセンチネルも一致します。</p>"#,
        r#"<pre><code>err := load("notes.txt")

if errors.Is(err, fs.ErrNotExist) {
    fmt.Println("no such file")
}

var pathErr *fs.PathError
if errors.As(err, &amp;pathErr) {
    fmt.Println("path:", pathErr.Path)
}
</code></pre>"#,
        r#"<p><code class="tp">Is</code> は連鎖を通じて同一性で比べ、<code class="tp">As</code> は具体的な型を取り出します。ラップがないと確信できない限り、エラーを <code class="tp">==</code> で比べてはいけません。包まれた値では比較が黙って失敗します。</p>"#,
        r#"<h3>panic と recover</h3>"#,
        r#"<p>panic はスタックを巻き戻し、遅延呼び出しを走らせ、誰かが recover しない限りクラッシュします。プログラマの誤りとありえない状態 — 範囲外の添字、nil マップへの書き込み、壊れた不変条件 — のためのもので、「ファイルが見つからない」のためではありません。</p>"#,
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
        r#"<p>recover はゴルーチンや HTTP ハンドラの境界に属します。クラッシュが複数のリクエストを巻き込む場所です。業務ロジックの真ん中で recover すると、バグを扱うのではなく隠します。</p>"#,
        r#"<h3>データを持つ独自エラー</h3>"#,
        r#"<p>呼び出し側が詳細を必要とするときは、フィールドを持つ型を定義し <code class="tp">Error()</code> を実装します。そうすれば <code class="tp">errors.As</code> が文字列解析なしでデータへアクセスさせます。</p>"#,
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
        r#"<p>よくある形は、<code class="tp">Unwrap() error</code> メソッドを持つ基底のエラー型です。エラーの一族を <code class="tp">errors.Is</code> で照合しつつ、固有のデータを運べます。</p>"#,
        r#"<h3>規律</h3>"#,
        r#"<p>3つの習慣が、エラー処理を騒がしくなく快くします。行動できるだけの文脈がある場所で扱い、そうでなければ包んで返す。記録して返さないこと。雑音が重複します。そしてメッセージは小文字で、末尾の句読点なしに。より長い連鎖に連結されるからです。</p>"#,
        r#"<pre><code>// good: context added, chain preserved
return fmt.Errorf("decoding bag: %w", err)

// bad: logged and returned — the caller will log it again
log.Println(err)
return err
</code></pre>"#,
        r#"<p>法廷は敵対的ではありません。エラーは値で、公然と旅をし、すべての呼び出し側が見ます。例外よりタイピングが多く、スタックトレースより推測が少ない。Go が意図して選んだ取引です。</p>"#,
    ],
};



pub const JA_CH07: Article = Article {
    chapter_id: "concurrency",
    lang: "ja",
    title: "ゴルーチンの巣穴：go、チャネル、select",
    paragraphs: &[
        r#"<p>並行性は Go の看板機能で、設計は驚くほど意見が強いものです。スレッドではなくゴルーチン、既定では共有メモリではなくチャネル、何千ものゴルーチンを少数の OS スレッドに多重化するランタイムスケジューラ。標語は「メモリを共有して通信するな。通信してメモリを共有せよ」。</p>"#,
        r#"<h3>ゴルーチンは安い</h3>"#,
        r#"<p>2文字で始まります。ゴルーチンは必要に応じて育つ小さなスタックで始まるので、10万個の生成も普通です。スケジューラは安全な地点 — 関数呼び出し、チャネル操作、ブロックするシステムコール — で協調的に切り替えます。</p>"#,
        r#"<pre><code>go func() {
    fmt.Println("from another goroutine")
}()

fmt.Println("from main")
time.Sleep(10 * time.Millisecond)   // bad: just for the demo
</code></pre>"#,
        r#"<p>その sleep が最初の教訓です。<code class="kw">main</code> はゴルーチンを待ちません。<code class="tp">main</code> が戻ればプログラムは終了し、すべてのゴルーチンは言葉の途中で死にます。待つことは明示されねばなりません。チャネル、WaitGroup、あるいはコンテキストで。</p>"#,
        r#"<h3>チャネル</h3>"#,
        r#"<p>チャネルは型付きの管です。送信と受信は同期します。バッファなしの送信は誰かが受信するまでブロックし、受信は誰かが送信するまでブロックします。その同期が機能であり、不便ではありません。</p>"#,
        r#"<pre><code>ch := make(chan int)

go func() {
    ch &lt;- 42            // blocks until received
}()

fmt.Println(&lt;-ch)      // 42
</code></pre>"#,
        r#"<p>バッファ付きチャネルは、ブロックする前に固定数の値を保持します。バッファは生産者と消費者を少し切り離しますが、背圧も隠します。考えるのを避けるためではなく、意図して使いましょう。</p>"#,
        r#"<pre><code>ch := make(chan string, 2)
ch &lt;- "fire"
ch &lt;- "ice"
close(ch)

for v := range ch {
    fmt.Println(v)      // fire, ice
}
</code></pre>"#,
        r#"<p>チャネルを閉じるのは送信者だけで、もう値が来ないときだけです。閉じたチャネルからの受信は即座にゼロ値を返し、2結果の形はまだ開いているかを報告します。</p>"#,
        r#"<pre><code>v, ok := &lt;-ch
if !ok {
    fmt.Println("channel closed")
}
</code></pre>"#,
        r#"<h3>select は多重化する</h3>"#,
        r#"<p><code class="kw">select</code> は複数のチャネル操作を待ち、進められる最初のものを実行します。<code class="kw">default</code> の枝は非ブロッキングにし、タイマーの枝はタイムアウトを実装します。</p>"#,
        r#"<pre><code>select {
case v := &lt;-fast:
    fmt.Println("fast:", v)
case v := &lt;-slow:
    fmt.Println("slow:", v)
case &lt;-time.After(500 * time.Millisecond):
    fmt.Println("timeout")
}
</code></pre>"#,
        r#"<p>複数の case が準備できていれば、ひとつがランダムに選ばれます。公平さにまさに望ましいことであり、順序を前提にしたテストが不安定になる理由でもあります。</p>"#,
        r#"<h3>WaitGroup と Mutex</h3>"#,
        r#"<p>調整が「全部を待つ」なら、WaitGroup はワーカーごとのチャネルより単純です。始める前に <code class="tp">Add</code>、終わったら（遅延で）<code class="tp">Done</code>、待つなら <code class="tp">Wait</code>。</p>"#,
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
        r#"<p>ゴルーチンが共有状態に触れねばならないとき、ミューテックスが最小の正しい道具です。ロックし、変更し、解除する。解除は defer にして、早期 return がロックしたままにしないようにしましょう。</p>"#,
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
        r#"<p>単一のカウンタには <code class="tp">sync/atomic</code> が速いです。ハードウェア命令ひとつ、ロックなし。アトミックは単純な数値状態にだけ使い、それ以上複雑なものはミューテックスかチャネルを望みます。</p>"#,
        r#"<pre><code>var hits int64

func hit() {
    atomic.AddInt64(&amp;hits, 1)
}
</code></pre>"#,
        r#"<h3>レース検出器は任意ではない</h3>"#,
        r#"<p>テストは <code class="tp">-race</code> で走らせましょう。メモリアクセスを計装し、データ競合を両方のスタックとともに報告します。ハイゼンバグが行番号になります。遅いので CI とデバッグで使いましょう。ただし、使いましょう。</p>"#,
        r#"<pre><code>go test -race ./...
go run -race main.go
</code></pre>"#,
        r#"<p>競合は推論で消せる論理エラーではありません。2つのゴルーチンが同じメモリにアクセスし、少なくとも1つが書き、同期がない。検出器は実行中にたまたま起きたものを見つけます。報告がないことは証拠であって、証明ではありません。</p>"#,
        r#"<h3>知っておくべきパターン</h3>"#,
        r#"<p>ワーカープールが古典です。N 個のゴルーチンがひとつのチャネルからジョブを読み、別のチャネルへ結果を書きます。パイプラインは段をチャネルでつなぎます。ファンアウト／ファンインはワーカーを増やし結果をまとめます。どれも同じ3つの基本要素を並べ替えたものです。</p>"#,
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
        r#"<p>2つの落とし穴には名前があります。誰も読まないチャネルで永遠にブロックするゴルーチンはリークです。すべてのゴルーチンが別のゴルーチンを待つプログラムはデッドロックで、Go は panic で検出します。どちらも実行時の事故ではなく設計の誤りです。</p>"#,
        r#"<p>所有が明確なとき、巣穴は賑わいます。ひとつのゴルーチンがある状態を所有し、他の全員がメッセージを送ります。受け渡しにはチャネル、短いクリティカルセクションにはミューテックス、完了には WaitGroup、キャンセルにはコンテキスト。4つの道具で、モデル全体があなたのものです。</p>"#,
    ],
};

pub static JA_ARTICLES: &[Article] = &[JA_CH01, JA_CH02, JA_CH03, JA_CH04, JA_CH05, JA_CH06, JA_CH07];
