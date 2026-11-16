//! Japanese editions of the Rust Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Japanese.

use crate::articles::Article;

pub const JA_CH01: Article = Article {
    chapter_id: "basics",
    lang: "ja",
    title: "記憶の庭の基礎",
    paragraphs: &[
        r#"<p>ようこそ、旅人さん。この章は、<b>Ferris Garden</b> のすべてが育つ土壌です。Rust は「ガベージコレクタなしのメモリ安全性」を約束して名を上げました。その約束は実行時ではなく、<b>コンパイル時</b>に守られます。リークや use-after-free、二重解放を起こしうるプログラムを、コンパイラがそもそもビルドしないのです。スレッドで竜と戦い、構造体の城を築く前に、まず3つの素朴な道具を手になじませましょう。キーワード、式の型、そして「まず不変」という考え方です。</p>"#,
        r#"<h3>既定は不変</h3>"#,
        r#"<p>多くの言語では、変数は自由に注ぎ足せる器です。Rust はその既定をひっくり返します。<code class="kw">let</code> は名前を値に<b>不変</b>に結びつけます。再代入はコンパイルエラー — <code class="kw">cannot assign twice to immutable variable</code> です。なぜか。不変性はバグの一族を生まれる前に消すからです。うっかりした上書きも、共有参照を通じた予期せぬ変更も起こらず、束縛が変わらないと分かればコンパイラはより強く最適化できます。</p>"#,
        r#"<p>変更が禁じられているのではなく、<b>明示的</b>なのです。<code class="kw">mut</code> というキーワードは「ここは変わる」という意図を叫びます。規律は厳格です。可変の束縛はすべて意図的な選択であり、目に見えるキーワードに値するのです。</p>"#,
        r#"<h3>すべては式</h3>"#,
        r#"<p>Rust は<i>式指向</i>の言語です。ほとんどすべてが値を計算します。<code class="kw">let</code> 文は値を名前に結びつけ、ブロック <code class="tp">{ … }</code> は最後の式の値になり、<code class="kw">if</code> や <code class="kw">match</code> さえ値を返します。文のあとにセミコロン <code class="tp">;</code> を置くと値は捨てられ、ユニット型 <code class="kw">()</code> になります。Rust 流の「何もなし」です。</p>"#,
        r#"<pre><code>let harvest = {
    let seeds = 3;
    seeds * 4          // no semicolon: this is the block's value
};                     // harvest == 12
</code></pre>"#,
        r#"<p>初心者がはまる罠は、そのセミコロンに潜んでいます。関数本体の最後の行に <code class="tp">;</code> を足すと、戻り値の型が黙って <code class="kw">()</code> に変わり、コンパイラは「型が合わない」と訴えます。エラーが一見意味不明なときは、まずはぐれたセミコロンを探しましょう。庭でいちばんよく出る幽霊です。</p>"#,
        r#"<h3>プリミティブ型の第一巡</h3>"#,
        r#"<p>整数には符号付きと符号なしの一族があり、それぞれ8つの幅があります。<code class="kw">i8</code>/<code class="kw">u8</code> から <code class="kw">i128</code>/<code class="kw">u128</code> まで、さらに添字に使うマシン依存の <code class="kw">isize</code>/<code class="kw">usize</code> があります。既定は <code class="kw">i32</code> — 文脈がより良い型を示さないとき、コンパイラが選ぶ汎用の型です。</p>"#,
        r#"<p>浮動小数点は2つの幅があります。<code class="kw">f32</code> と <code class="kw">f64</code>（既定で、95% の場面で正解）。<code class="kw">bool</code> は厳密に <code class="kw">true</code> か <code class="kw">false</code> で、真とみなされる数値が紛れ込むことはありません。<code class="kw">char</code> はバイトではなく、完全な <b>Unicode スカラー値</b>です。だから <code class="tp">'Ф'</code>、<code class="tp">'한'</code>、<code class="tp">'🦀'</code> はすべて正しい1文字です。空のタプル <code class="kw">()</code>（ユニット）は「意味のある値がない」を表す型です。</p>"#,
        r#"<pre><code>let level: u8 = 7;          // 0..=255
let price: f64 = 12.5;      // default float
let awake: bool = true;     // strictly true | false
let crab: char = '🦀';      // full Unicode scalar, 4 bytes
</code></pre>"#,
        r#"<h3>シャドーイングと変更</h3>"#,
        r#"<p>初心者は<i>シャドーイング</i>と<i>変更</i>を混同しがちです。シャドーイングは何も変更しません。<code class="kw">let y = y + 1;</code> はまったく新しい束縛を作り、古いものは無傷のまま隠れます。型を変えることさえできます。テキストが数値になり、数値が真偽値になる。データの流れは直線的で追跡可能なままです。変換ごとに宣言があるからです。変更はその反対で、同じセルをその場で書き換えます。</p>"#,
        r#"<p>シャドーイングが輝くのは、値が段階を経るときです。文字列を数値にパースして同じ名前を保つ、単位をその場で変換する、ループ変数をより扱いやすい型で作り直す。各段階が新しい束縛なので、コンパイラは段階ごとの正確な型を覚えており、コードは日記のように読めます。変換ごとに一行です。</p>"#,
        r#"<h3>所有権の3つの黄金律</h3>"#,
        r#"<ul><li>1. どの値にも、いつでもちょうどひとりの<b>所有者</b>がいる。</li><li>2. 所有者がスコープを抜けると、値は<b>ドロップ</b>される（GC なしで自動的にメモリが解放される）。</li><li>3. 代入や受け渡しは値を<b>ムーブ</b>する。古い名前は使えなくなる。</li></ul>"#,
        r#"<p>ムーブの意味論は初心者を怖がらせ、熟練者を喜ばせます。<code class="kw">String</code> はバイト列をヒープに持ちます。黙ってコピーすれば use-after-free を育てるので、Rust は頼まない限りコピーしません。本当に並行するコピーが必要なら <code class="kw">.clone()</code> を呼び、複製したバイトの代価を払います。同じデータを複数の読み手で見たい？ まもなく <code class="kw">&amp;</code> 参照と出会います。</p>"#,
        r#"<p>ムーブは代入、関数引数、戻り値のすべてで起こります。<code class="kw">String</code> だけの話ではありません。<code class="kw">String</code> を値で受け取る関数は新しい所有者になり、呼び出し側の名前は呼び出し地点で死にます。値を返せば所有権が戻ります。これが Rust のデータフローの「重なった契約」の全体で、コンパイラが機械的に守ります。実行時の番犬は要りません。</p>"#,
        r#"<h3>Copy と Clone</h3>"#,
        r#"<p>小さく素朴な値（<code class="kw">i32</code>、<code class="kw">f64</code>、<code class="kw">bool</code>、<code class="kw">char</code>、それらのタプル）は特別な <code class="kw">Copy</code> の印を持ちます。代入は黙って複製します。ビット単位のコピーではメモリのバグを作れないからです。ヒープを使うものはすべて明示的な <code class="kw">.clone()</code> が要ります。その一呼吸が正直さの代価で、高価な複製がどこで起きるかが見えます。</p>"#,
        r#"<pre><code>let n = 42;
let m = n;          // Copy: n is still alive
let s = String::from("Ferris");
let t = s.clone();  // explicit: s is still alive
// let u = s;       // would MOVE s — s dies here
</code></pre>"#,
        r#"<h3>借用と借用チェッカー</h3>"#,
        r#"<p>参照は、借りた領域への一時的な鍵です。教義は<b>別名か、変更か</b>。読み手（<code class="kw">&amp;T</code>）は何個でも、書き手（<code class="kw">&amp;mut T</code>）は同時にひとつだけ。両方は決して許されません。このひとつの規則がデータ競合を根元から溶かします。スレッドの章はこれに強く頼ります。</p>"#,
        r#"<pre><code>let mut mana = String::from("full");
let r1 = &amp;mana;
mana.push('?');      // ✗ E0502: r1 is still read below
println!("{r1}");    // last use of r1
// swap the two lines above — and the code compiles!
</code></pre>"#,
        r#"<p>現代の Rust は時間軸を緩めます。<b>非字句的ライフタイム</b>により、借用は閉じ波括弧ではなく<i>最後の使用</i>で終わります。<code class="kw">println!</code> を <code class="kw">push</code> の上へ移せばコンパイルが通ります。コンパイラは波括弧の範囲ではなく、実際の使用を追っているのです。チェッカーと一日議論すれば、その規律は檻ではなくガードレールに感じられてきます。</p>"#,
        r#"<h3>スライス：コピーではなく眺め</h3>"#,
        r#"<p>最後の部品は <code class="kw">&amp;str</code> — バイト列の窓を指す<i>ファットポインタ</i> <code class="tp">(ptr, len)</code> です。スライスはヒープに触れずにデータの一部を読みます。割り当てゼロ、ライフタイム検査つき。これがイテレータの章への入場券です。まず眺め、必要なときだけコピーする。</p>"#,
        r#"<p>スライスは境界検査という安全の習慣も教えます。終端を越えた添字はゴミを読む代わりに <code class="kw">index out of bounds</code> で panic します。外れる可能性のあるアクセスには <code class="kw">.get(i)</code> を使いましょう。<code class="kw">Option&lt;T&gt;</code> を返します。この形は次の章で日常の反射になります。</p>"#,
        r#"<h3>文字列：&amp;str と String</h3>"#,
        r#"<p>2つの文字列型は、誰もが一度だけ混乱します。<code class="kw">String</code> は<b>所有された</b>ヒープのバッファで、伸ばし、縮め、書き換えられます。<code class="kw">&amp;str</code> は誰かが所有するバイト列への<b>借用の</b>眺めです。文字列リテラルが典型で、コード中の <code class="tp">"Ferris"</code> はバイナリに焼き込まれた <code class="kw">&amp;'static str</code> です。読むだけの関数には <code class="kw">&amp;str</code> を渡し、所有して変更する場所では <code class="kw">String</code> を保ちます。</p>"#,
        r#"<h3>タプル、配列、分割代入</h3>"#,
        r#"<p>タプル <code class="kw">(T, U)</code> は異なる型の固定された組を束ね、配列 <code class="tp">[T; N]</code> は同じ型の値をちょうど <code class="kw">N</code> 個、スタック上に持ちます。どちらも美しく分割できます。<code class="kw">let (a, b) = pair;</code> や <code class="kw">let [first, .., last] = arr;</code> で、メソッドの雑音なしに部品に名前を付けられます。配列はコンパイル時に長さを知っており、長さが違えば別の型です。</p>"#,
        r#"<pre><code>let potion = ("heal", 40);          // (&amp;str, i32)
let (name, power) = potion;         // destructure
let cells = [1, 2, 3];              // [i32; 3]
let mid = cells[1];                 // bounds-checked
</code></pre>"#,
        r#"<h3>const、static、キャスト</h3>"#,
        r#"<p>コンパイル時の定数は <code class="kw">const</code> に住みます。使われた場所にインライン展開され、型注釈が必須です。名前は SCREAMING_SNAKE_CASE（<code class="tp">MAX_CHARGE</code>）。<code class="kw">static</code> は長生きの兄弟で、プログラム実行中ずっとひとつの値です。グローバルな設定に便利で、命名規則は同じです。</p>"#,
        r#"<p>プリミティブ間のキャストは <code class="kw">as</code> を使い、<b>設計上、情報が失われます</b>。<code class="kw">f64</code> → <code class="kw">i64</code> はゼロ方向へ切り捨て、大きな数を小さな型に押し込むと巻き戻ります。オーバーフローの挙動はビルドで異なります。debug は panic、release は黙って巻き戻る。<code class="kw">as</code> は習慣ではなく、コメント付きの意図的な判断として扱いましょう。</p>"#,
        r#"<h3>コンパイラの手紙を読む</h3>"#,
        r#"<p>Rust のエラーメッセージは教材です。それぞれにエラーコード（<code class="tp">E0384</code> など）、問題の範囲、そして多くの場合、正確な修正を示す<i>提案行</i>が付きます。師からの手紙として読みましょう。わざとコードを壊してメッセージを研究するのは、正当で楽しい訓練法です。この庭のどのクエストもそれを勧めています。</p>"#,
        r#"<h3>日々の道具箱</h3>"#,
        r#"<p>この章は日常の道具一式も詰め込んでいます。<code class="kw">i32</code>/<code class="kw">f64</code>/<code class="kw">bool</code> の型、タプル <code class="kw">(T, U)</code>、固定長配列 <code class="tp">[T; N]</code>、コンパイル時定数 <code class="kw">const</code>、そして <code class="kw">as</code> による明示的なプリミティブ変換。どれもロケット科学ではありませんが、毎日登場します。自分のペースでクエストを歩き、指に覚えさせましょう。</p>"#,
        r#"<p>この章の実践的な儀式：各クエストのあと、自分の解答を<i>壊して</i>みましょう。不変の値に再代入する、文字列を2回ムーブする、終端を越えて添字する。コンパイラがそれぞれの罪を止めるのを見るほうが、100段落の理論より多くを教えてくれます。</p>"#,
        r#"<p>各クエストをゆっくり歩きましょう。ヒントを読む前に答えを打ち、フィードバックが緑になって庭が息づくのを感じてください。基礎 + クエスト = 第一段階の完了です。次の章では <code class="kw">match</code> と議論し、ループへ手を伸ばします。</p>"#,
        r#"<div class="article-banner">土は整いました。12のクエストがこの基礎を反射に変えます。ゆっくり歩いてください。庭は速さより辛抱に報います。</div>"#,
    ],
};




/// Japanese edition of a chapter, if it has been translated yet.
pub fn find_ja(chapter_id: &str) -> Option<&'static Article> {
    JA_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}

pub const JA_CH02: Article = Article {
    chapter_id: "flow",
    lang: "ja",
    title: "流れと関数のルーン",
    paragraphs: &[
        r#"<p>決して議論しないプログラムは石です。この章は、プログラムに<b>意思決定</b>を教えます。分岐し、振り分け、繰り返す。主役は <code class="kw">match</code> — Rust のパターンマッチ機関で、競合言語の if/else よりはるかに強力です。</p>"#,
        r#"<h3>if は値を返す</h3>"#,
        r#"<p>分岐は見慣れたものですが、Rust はひとひねり加えます。<code class="kw">if</code> は文ではなく<b>式</b>です。値を計算するので、<code class="kw">let status = if awake { "up" } else { "asleep" };</code> と書けます。三項演算子の曲芸は不要で、両方の枝は同じ型を保ち、コードは文のように読めます。</p>"#,
        r#"<pre><code>let mood = if hunger &gt; 8 { "grumpy" } else { "sunny" };
</code></pre>"#,
        r#"<p>厳しい規則がひとつ。条件は本物の <code class="kw">bool</code> でなければなりません。Rust に truthy はありません。<code class="tp">if 1 { … }</code> はコンパイルを拒否されます。<code class="kw">i32</code> と <code class="kw">bool</code> は別の種だからです。厳しい？ ええ。でも「うっかり真」の値が入り込まないということでもあります。どの条件も、意味したとおりにしか語りません。</p>"#,
        r#"<h3>match：パターンの祭壇</h3>"#,
        r#"<p><code class="kw">match</code> は値を<b>パターン</b>の並びと照らし、最初に合った腕を実行します。好きになるための3つの規則：</p>"#,
        r#"<ul><li><b>網羅性</b>：腕を忘れることは許されません。「non-exhaustive patterns」がビルドを止めます。</li><li><b>中身の分解</b>：腕は内側の値をその場で束縛できます — <code class="kw">Ok(n) =&gt; println!("{}", n)</code>。</li><li><b>範囲の腕</b>：<code class="kw">1..=5</code> は数値の廊下ごと一致し、<code class="kw">_</code> は残りすべてを受け止める網です。</li></ul>"#,
        r#"<p>ワイルドカード <code class="kw">_</code> と網羅性検査が合わさって、コンパイラはあなた専属の監査人になります。あとで列挙型に異形を足せば、腕を書くまで守られていない <code class="kw">match</code> はすべてコンパイルを拒みます。だから Rust では巨大なリファクタリングが怖くありません。</p>"#,
        r#"<pre><code>match scroll {
    0              =&gt; println!("empty"),
    1..=9          =&gt; println!("a few pages"),
    n @ 10..=99    =&gt; println!("{n} pages"),
    _              =&gt; println!("a tome!"),
}
</code></pre>"#,
        r#"<h3>パターンの動物園</h3>"#,
        r#"<p>パターンはそれ自体が言語です。リテラルは自分自身に一致し（<code class="kw">0</code>）、範囲は廊下に一致し（<code class="kw">1..=9</code>）、タプルと構造体はその場で分解され（<code class="kw">(a, b)</code>、<code class="tp">Guardian { spear, .. }</code>）、列挙型の異形は中身に一致し（<code class="kw">Some(x)</code>）、<code class="kw">_</code> は名付けたくないものを丁寧に無視します。ひとつの <code class="kw">match</code> が if 文のはしご全体を置き換えられます。</p>"#,
        r#"<p>2つの拡張がパターンを外科的にします。<b>ガード</b>は腕に条件を足します。<code class="kw">n if n &gt; 10 =&gt; …</code> は追加の検査が通ったときだけ発火します。そして <code class="kw">n @ 10..=99</code> は範囲に一致させつつ、値を名前に<b>束縛</b>します。取り出しと命名をひと息に。</p>"#,
        r#"<pre><code>match point {
    (0, y)                  =&gt; println!("on the Y axis: {y}"),
    (x, y) if x == y        =&gt; println!("diagonal"),
    (x, y)                  =&gt; println!("somewhere: {x}, {y}"),
}
</code></pre>"#,
        r#"<h3>if let：軽い儀式</h3>"#,
        r#"<p><i>ひとつ</i>のパターンだけが気になるとき、<code class="kw">match</code> は一音のために全管弦楽団を呼ぶようなものです。<code class="kw">if let Some(key) = relic { … }</code> は気になる場合だけを開き、残りは黙っておきます。クエスト31はまさにこの作法を鍛えます。<code class="kw">Option</code> と <code class="kw">Result</code> の日常道具です。</p>"#,
        r#"<h3>while let：列を空にする</h3>"#,
        r#"<p>ループする兄弟は、パターンが合い続けるあいだ繰り返します。<code class="kw">while let Some(msg) = rx.recv() { … }</code> はチャネルが尽きるまでメッセージを消費します。スタック、待ち行列、イテレータを、手書きのカウンタなしで空にする定番の方法です。</p>"#,
        r#"<h3>ループ：loop、while、for</h3>"#,
        r#"<p>Rust は3つの回し方を与えます。<code class="kw">loop</code> は<i>無限かもしれない</i>ループで、それについて正直です。抜けるのは <code class="kw">break</code> だけで、しかも<b>値を返せます</b>（<code class="kw">let fuel = loop { break 42; };</code>）。<code class="kw">while</code> は毎回の周回前に条件を見直します。<code class="kw">for</code> は<b>イテレータと範囲</b>（<code class="kw">1..=5</code>、<code class="tp">vec.iter()</code>）を歩きます。定番の既定で、off-by-one の指も手作業の添字検査も要りません。</p>"#,
        r#"<p>入れ子のループには実用的な疑問が湧きます。どの <code class="kw">break</code> がどのループを抜けるのか。Rust は<b>ラベル</b>で答えます。<code class="kw">'outer: loop { … }</code> は内側深くから <code class="kw">break 'outer;</code> で抜けられます。ラベルは <code class="kw">continue</code> にも効きます。真偽値フラグの踊りは不要です。</p>"#,
        r#"<pre><code>'outer: for pot in pots {
    for seed in seeds {
        if seed.spoiled { continue 'outer; }
    }
    println!("{} planted", pot);
}
</code></pre>"#,
        r#"<h3>for と3つのイテレータ</h3>"#,
        r#"<p><code class="kw">for</code> は静かに3つのイテレータのどれかを呼びます。<code class="kw">for x in vec</code> は値を<b>ムーブ</b>して取り出し（ベクタは消費されます）、<code class="kw">for x in vec.iter()</code> は <code class="kw">&amp;T</code> を返し（読み取り専用の覗き見）、<code class="kw">for x in vec.iter_mut()</code> は <code class="kw">&amp;mut T</code> を返します（書き換えの免許）。どの味を選ぶかを意識するかどうかが、うっかりムーブのバグと潔い一巡の差になります。</p>"#,
        r#"<h3>fn、引数、戻り値</h3>"#,
        r#"<p><code class="kw">fn</code> は呪文を宣言します。名前、型付きの引数リスト、そして戻り値の型を告げる <code class="kw">-&gt;</code> の矢です。本体の最後の式は暗黙に返されます。ほとんどの場合 <code class="kw">return</code> は要りません。Rust の流儀は<b>動詞ひとつ</b>を好みます。<code class="kw">fn charge(price: i32) -&gt; i32</code>。</p>"#,
        r#"<p>なぜ Rust の関数は引数の型を省略しないのか。ジェネリックな推論は <code class="kw">let</code> だけのものだからです。関数の署名はモジュール間の<b>契約の境界</b>で、本体を覗かずに読めなければなりません。</p>"#,
        r#"<p><code class="kw">-&gt;</code> のない関数は <code class="kw">()</code> を返します。これは形式ではなく事実です。<code class="kw">println!</code> が文として自由に置けるのはそのおかげで、セミコロンを忘れると関数の戻り値が「変わる」ことも説明できます。署名の型は雄弁で、戻り値の型も例外ではありません。</p>"#,
        r#"<h3>早期 return と ? の中継</h3>"#,
        r#"<p>関数の途中の <code class="kw">return</code> はまったく合法です。関数の先頭に早期の門番（「無効なら今すぐ抜ける」）を置けば、本筋は平らなままです。第8章で出会う矢じり <code class="kw">?</code> は同じ考えを圧縮したものです。「エラーがあれば上へ返し、なければ成功値を開く」。</p>"#,
        r#"<h3>関数も値</h3>"#,
        r#"<p><code class="kw">fn</code> は変数に住み、引数として旅できます。<code class="kw">let f: fn(i32) -&gt; i32 = double;</code>。これはイテレータの章で本格的に探検する<b>クロージャ</b>の国への最初の味見ですが、いまでも振る舞いをデータのように渡せます。コールバックや戦略とは、まさにそれです。</p>"#,
        r#"<pre><code>fn double(n: i32) -&gt; i32 { n * 2 }

fn apply(f: fn(i32) -&gt; i32, v: i32) -&gt; i32 {
    f(v)
}
</code></pre>"#,
        r#"<h3>まとめ上げる</h3>"#,
        r#"<p>これらのルーンを習得すれば、<i>何でも</i>組み立てられます。<code class="kw">fn</code> の呪文がメッセージを交わし、<code class="kw">match</code> がデータを振り分け、<code class="kw">for</code> が棚を歩きます。以降の章は、装飾が豪華になるだけで同じ踊りです。構造体のフィールドが match の腕を流れ、スレッドが動詞を受け取り、ファイルが (?) の中継で io を渡ります。</p>"#,
        r#"<p>盗む価値のあるスタイルの覚え書き：ひとつのことだけをする<b>小さな動詞名</b>の関数を好む。最後の式に暗黙の return を任せる。引数リストは短く保つ。5つも引数を求める関数は、たぶん構造体になるべきです。一年後の未来のあなたが、このコードを読んで感謝してくれるでしょう。</p>"#,
        r#"<p>いちばん不慣れなルーンから始めましょう。多くの人にとっては分解を伴う <code class="kw">match</code> です。クエストの答えを手で打ち、一度壊してコンパイラの言葉を読み、次のクエストでその上に積み上げてください。構造体の広間で会いましょう。</p>"#,
        r#"<div class="article-banner">分岐、パターン、ループ、呪文 — すべての Rust プログラムの4つの歯車です。12のクエストが、それを筋肉の記憶に変えるのを待っています。</div>"#,
    ],
};



pub const JA_CH03: Article = Article {
    chapter_id: "forms",
    lang: "ja",
    title: "構造体と列挙型の広間",
    paragraphs: &[
        r#"<p>スカラーだけでは、できることに限りがあります。現実の領域には形があります。槍と盾を持つ守護者、許された状態を持つ門、存在するかどうか分からない遺物。Rust は<b>直積型</b>（構造体）、<b>直和型</b>（列挙型）、そして不在のための特別な大使 <code class="kw">Option&lt;T&gt;</code> を与えます。この章は、生の値が<i>あなた自身の型</i>に変わる鍛冶場です。</p>"#,
        r#"<h3>struct：データの型</h3>"#,
        r#"<p><code class="kw">struct Guardian { spear: u16, shield: u16 }</code> は名前付きのフィールド群を鋳造します。ドットで読み、<code class="kw">..base</code> 構文で部分的に更新し、そして何より <code class="kw">impl</code> ブロックで振る舞いを結びつけます。レシーバ <code class="kw">&amp;self</code> は読み取り専用、<code class="kw">&amp;mut self</code> は変更を許し、<code class="kw">self</code> は消費します（まれですが、正直です）。</p>"#,
        r#"<pre><code>struct Guardian {
    spear: u16,
    shield: u16,
}

let mut hero = Guardian { spear: 12, shield: 30 };
hero.shield -= 5;      // field access through the dot
</code></pre>"#,
        r#"<h3>タプル構造体と newtype パターン</h3>"#,
        r#"<p>名前付きフィールドがない構造体は<b>タプル構造体</b>になります。<code class="kw">struct Meters(f64);</code>。最小限に見えますが、これは Rust で最も強い習慣のひとつ、<i>newtype パターン</i>です。<code class="kw">struct Meters(f64)</code> と <code class="kw">struct Seconds(f64)</code> は別の型なので、コンパイラは距離と時間を足すことを決して許しません。実行時コストはゼロ、コンパイル時の安全は完全です。</p>"#,
        r#"<h3>derive：無料の道具箱</h3>"#,
        r#"<p>どの型にも値する振る舞い — 表示、比較、複製 — を手書きする必要はありません。構造体や列挙型の上に <code class="kw">#[derive(Debug, Clone, PartialEq, Default)]</code> を置けば、コンパイラが定型コードを書いてくれます。<code class="tp">Debug</code> は <code class="tp">{:?}</code> 表示を、<code class="kw">Clone</code> は <code class="kw">.clone()</code> を、<code class="kw">PartialEq</code> は値どうしの <code class="kw">==</code> を、<code class="kw">Default</code> は <code class="tp">Guardian::default()</code> を可能にします。この章のクエストは、この一行に大きく頼っています。</p>"#,
        r#"<pre><code>#[derive(Debug, Clone, PartialEq, Default)]
struct Relic {
    name: String,
    power: u8,
}

let r1 = Relic::default();
let r2 = r1.clone();
println!("{:?}", r1 == r2);   // true
</code></pre>"#,
        r#"<h3>impl：メソッドとレシーバ</h3>"#,
        r#"<p><code class="kw">impl Guardian { … }</code> は型に振る舞いを結びつけます。最初の引数 — <b>レシーバ</b> — が、メソッドがデータにどう触れてよいかを決めます。<code class="kw">&amp;self</code> は読み、<code class="kw">&amp;mut self</code> は変更し、<code class="kw">self</code> は値を丸ごと消費します（まれですが正直です。<code class="tp">into_*</code> 変換を思い出してください）。メソッドはドットで呼びます。<code class="kw">hero.sharpen()</code>。</p>"#,
        r#"<pre><code>struct Guardian { spear: u16, shield: u16 }

impl Guardian {
    fn new(spear: u16, shield: u16) -&gt; Self {   // associated fn
        Self { spear, shield }
    }
    fn total(&amp;self) -&gt; u16 { self.spear + self.shield }  // borrows
    fn buff(&amp;mut self) { self.spear += 1; }              // mutates
}

let mut hero = Guardian::new(12, 30);
hero.buff();
println!("{}", hero.total());    // 43
</code></pre>"#,
        r#"<p><code class="kw">impl</code> が分かれているのは、Rust にクラス名の裏に隠れたコンストラクタがない理由です。構築は普通の関連関数 <code class="kw">Guardian::new()</code>（レシーバがないことに注目）で、振る舞いはデータに絡み合わず、その隣の部屋で育ちます。</p>"#,
        r#"<h3>構造体更新構文と部分ムーブ</h3>"#,
        r#"<p><code class="kw">let hero2 = Guardian { spear: 40, ..hero };</code> は <code class="kw">hero</code> から残りのフィールドをすべてコピーします。注意：<code class="kw">..hero</code> は取ったフィールドを<b>ムーブ</b>します。構造体が <code class="kw">String</code> のようなヒープ型を持つ場合、元は部分的にムーブされて使えなくなります。ただの数値なら、すべてのフィールドが <code class="kw">Copy</code> なので、同じ行が完全コピーの近道になります。</p>"#,
        r#"<h3>enum：合法な直和型</h3>"#,
        r#"<p><code class="kw">enum GateStatus { Locked, Guarded, Open }</code> は許された状態の有限集合を宣言し、各異形は独自の<b>中身</b>を持てます。<code class="kw">Ready(i32)</code>、<code class="kw">Failed(String)</code>、<code class="kw">Open { key: u8 }</code>。ひとつの型、いくつもの形。これが Rust モデリングの心臓部です。「これらのうちのひとつ」を型システムそのもので表せば、不正な状態はそもそも構築できません。</p>"#,
        r#"<pre><code>enum Door {
    Locked,
    Guarded(Guardian),
    Open { visits: u32 },
}

let gate = Door::Guarded(hero);
</code></pre>"#,
        r#"<p>列挙型は読める<b>状態機械</b>です。宣言した状態しか存在せず、遷移は <code class="kw">match</code> で起こり、各状態は必要なデータだけを持ちます。文書を <code class="kw">Draft | Ready(String) | Published { date: String }</code> とモデル化すれば、「日付のない公開済み草稿」は瞬時に不可能になります。その値は構築できないのです。</p>"#,
        r#"<h3>Option：不在を明示する</h3>"#,
        r#"<p>多くの言語は不在を、計算に黙って忍び込む幽霊（null）で表します。Rust はそれを符号化します。<code class="kw">Option&lt;T&gt;</code> は <code class="kw">Some(値)</code> か <code class="kw">None</code> のどちらかで、コンパイラは値を使う前に<b>両方を認めること</b>を強制します。ここの Option クエストは3つの作法を鍛えます。</p>"#,
        r#"<ul><li><code class="kw">if let Some(x) = relic { … }</code> — 軽い条件付きの取り出し。</li><li><code class="kw">match relic { Some(n) =&gt; …, None =&gt; … }</code> — 正式な儀式。</li><li><code class="kw">relic.unwrap_or(0)</code> — 手早い代替の硬貨。</li></ul>"#,
        r#"<p>不在が値になれば、他の値と同じように変換できます。<b>コンビネータ</b>の一族が儀式を短く保ちます。<code class="kw">relic.map(|r| r.power)</code> は <code class="kw">Option&lt;Relic&gt;</code> を <code class="kw">Option&lt;u8&gt;</code> にし、<code class="kw">and_then</code> は次の失敗しうる段階を連ね、<code class="kw">unwrap_or_else(|| fallback)</code> は必要なときだけ既定値を計算します。中身はどれも変装した <code class="kw">match</code> です。</p>"#,
        r#"<pre><code>let relic: Option&lt;Relic&gt; = Some(Relic { name: "🦀".into(), power: 9 });

let power = relic
    .map(|r| r.power)          // Option&lt;u8&gt;
    .filter(|p| *p &gt; 5)        // keep the strong ones
    .unwrap_or(0);             // 9
</code></pre>"#,
        r#"<p><code class="kw">unwrap()</code> は存在しますが無作法です。None で panic します。この庭では unwrap を<i>下書き</i>として扱います。例や手早い実験の中なら問題ありませんが、実際のコードでは <code class="kw">unwrap_or</code>、<code class="kw">?</code>、match を好みます。第8章でこの教義は公式になります。</p>"#,
        r#"<h3>Result：失敗のための兄弟</h3>"#,
        r#"<p><code class="kw">Option</code> は「あるか？」に答えますが、なぜ無いのかは語りません。その兄弟 <code class="kw">Result&lt;T, E&gt;</code> は <code class="kw">Err</code> の腕にエラーの中身を運びます。<code class="kw">Ok(値)</code> か <code class="kw">Err(理由)</code>。公式の出会いは第8章ですが、ここでも形は見慣れているはずです。失敗に適用した、同じ列挙型の考え方だからです。</p>"#,
        r#"<h3>不正な状態を表現不可能に</h3>"#,
        r#"<p>この章の両半分は、ひとつの設計戒律に仕えます。<b>不正な状態を表現不可能にせよ</b>。値は正でなければならない — 各段階で <code class="kw">i32</code> を検査する代わりに <code class="kw">u16</code> を使う。フィールドは無いことがある — 空文字の約束事ではなく <code class="kw">Option</code> を使う。状態はちょうど3つ — 3つの真偽値ではなく列挙型を宣言する。そうすればコンパイラは、夜も週末も無料で働く、あなたの領域の番人になります。</p>"#,
        r#"<h3>なぜこれが大事なのか</h3>"#,
        r#"<p>実際の Rust コードを見てください。<code class="tp">Vec&lt;Item&gt;</code>、<code class="tp">Option&lt;Config&gt;</code>、<code class="tp">Result&lt;Reply, Error&gt;</code> — 構造体と列挙型の上のジェネリックな殻です。この章を習得し損ねれば、イテレータもチャネルもファイルも雑音に読めます。習得すれば、それらは透明なガラスになります。</p>"#,
        r#"<p>この広間の訓練の儀式：自分の一日の何かを列挙型でモデル化してみましょう。コーヒーの注文、電車の切符、ゲームの状態。コンパイラにありえない異形をすべて拒否させ、次に3つの構造体を newtype に変えます。以下のクエストは、struct、impl、Option、default をひとつずつ案内します。</p>"#,
        r#"<div class="article-banner">広間が待っています。守護者をひとつ構造体にし、門の異形を3つ封じ、遺物をひとつ開きましょう。次の章の扉はもっと楽に開きます。</div>"#,
    ],
};



pub const JA_CH04: Article = Article {
    chapter_id: "collections",
    lang: "ja",
    title: "コレクションの宝物庫",
    paragraphs: &[
        r#"<p>スカラーと構造体は<i>ひとつ</i>のものしか持ちません。本物の冒険は<b>棚</b>を必要とします。伸び縮みする巻物の書庫、『この鍵は見たか？』に答える台帳。この章は宝物庫を開きます。<code class="kw">Vec&lt;T&gt;</code> — 伸びる配列、<code class="kw">map</code>・<code class="kw">filter</code>・<code class="kw">collect</code> のイテレータ錬金術、そしてキーと値の台帳 <code class="kw">HashMap&lt;K, V&gt;</code>。コレクションは所有権が<i>実用的</i>になるところです。棚が中身を所有し、借用が誰が触れてよいかを決めます。</p>"#,
        r#"<h3>Vec：伸びる棚</h3>"#,
        r#"<p><code class="kw">Vec&lt;T&gt;</code> はヒープに確保された連続配列で、すべての要素を所有します。3つの数を知っています。容量（確保した部屋）、長さ（使った部屋）、ヒープバッファへのポインタ。容量を超えると Vec は<b>再確保</b>します。より大きなバッファを確保し、全要素を移し、古いものを解放します。<code class="kw">Vec::with_capacity(n)</code> があるのはそのためです。一度確保して、引っ越しを避けましょう。</p>"#,
        r#"<p>作る儀式は2つ。<code class="kw">Vec::new()</code> は空から始め、型は使用から推論されます。<code class="kw">vec![1, 2, 3]</code> は値を並べてベクタを作ります。どの Rust プログラマも千回は打つ印です。どちらも同じものにコンパイルされます。マクロは行儀のよい糖衣にすぎません。</p>"#,
        r#"<pre><code>let mut shelf: Vec&lt;String&gt; = Vec::new();
shelf.push("Memory Avengers".to_string());
let scrolls = vec![1, 2, 3];          // [i32; 3] in a Vec&lt;i32&gt;
</code></pre>"#,
        r#"<p><code class="kw">push</code> は末尾に加え（償却 O(1)）、<code class="kw">pop</code> は最後の要素を取り除いて <code class="kw">Option&lt;T&gt;</code> として<b>返します</b>。棚にあったなら <code class="kw">Some(値)</code>、空なら <code class="kw">None</code>。Option を返すのはコレクションの教義を縮めたものです。「何もないかもしれない」が null ではなく型に符号化されています。pop には <code class="kw">mut</code> が要ります。取り除きは変更だからです。</p>"#,
        r#"<pre><code>let mut stack = vec![10, 20, 30];
let top = stack.pop();      // Some(30)
stack.push(40);             // [10, 20, 40]
let len = stack.len();      // 3
</code></pre>"#,
        r#"<p><code class="kw">len()</code> はただの覗き見です。Vec は常に自分の長さを知っているので、コストはかかりません。添字 <code class="kw">shelf[0]</code> は最初の巻を読み、範囲外なら<b>panic</b> します。Rust はすべての添字を実行時に検査し、黙ってゴミを読むことはありません。検査つきで読みたいなら <code class="kw">shelf.get(2)</code> が <code class="kw">Option&lt;&amp;T&gt;</code> を返します。クラッシュの代わりに礼儀正しい <code class="kw">Some</code>/<code class="kw">None</code> です。目安：範囲が証明済みなら添字、そうでなければ <code class="kw">get()</code>。</p>"#,
        r#"<h3>棚を借りる：定番の罠</h3>"#,
        r#"<p>借用チェッカーが生まれた理由の衝突がここにあります。<code class="kw">let first = &amp;shelf[0];</code> は1要素の読み取り借用を取り、<code class="kw">shelf.push(x)</code> は棚全体の <code class="kw">&amp;mut</code> を必要とします。push は<b>再確保</b>しうるからで、そうなれば未完了の参照はすべて無効になります。<code class="kw">&amp;shelf[0]</code> を <code class="kw">push</code> をまたいで保持するとコンパイルエラー（E0502）です。値を取り出すか、変更のあとで借用し直しましょう。コンパイラが道案内してくれます。</p>"#,
        r#"<pre><code>let mut shelf = vec![1, 2, 3];
let first = shelf[0];       // Copy out the value — no borrow held
shelf.push(4);              // fine: nothing borrows the shelf
println!("{first}");
</code></pre>"#,
        r#"<h3>イテレータ：流れ作業</h3>"#,
        r#"<p>どのコレクションも<b>イテレータ</b>を渡します。項目をひとつずつ流すコンベアです。<code class="kw">vec.iter()</code> は <code class="kw">&amp;T</code>（読み取り）、<code class="kw">vec.iter_mut()</code> は <code class="kw">&amp;mut T</code>（書き換え）、<code class="kw">vec.into_iter()</code> は所有された <code class="kw">T</code>（Vec を消費）を流します。魔法はイテレータが<i>遅延</i>なことです。何かが引くまで何も起きません。<code class="kw">map</code> や <code class="kw">filter</code> のようなアダプタはコンベアを包むだけです。<b>消費者</b> — <code class="kw">collect</code>、<code class="kw">sum</code>、<code class="kw">for</code> — が機械を動かします。</p>"#,
        r#"<p><code class="kw">map</code> は各項目を変換します。<code class="kw">nums.iter().map(|n| n * 2)</code> は2倍の値を流す新しいコンベアです。<code class="kw">filter</code> は篩います。<code class="kw">nums.iter().filter(|&amp;&amp;n| n % 2 == 0)</code> は偶数だけを残します（<code class="kw">&amp;</code> が2つなのは、クロージャがイテレータの返す参照への参照を受け取るためです。一度覚えれば済む型です）。自由につなげましょう。<code class="kw">filter</code> のあとの <code class="kw">map</code> は文のように読め、余分なコストもかかりません。中間のベクタは作られないのです。</p>"#,
        r#"<pre><code>let nums = vec![1, 2, 3, 4, 5, 6];
let evens_doubled: Vec&lt;i32&gt; = nums
    .iter()
    .filter(|&amp;&amp;n| n % 2 == 0)
    .map(|n| n * 2)
    .collect();               // [4, 8, 12]
</code></pre>"#,
        r#"<p><code class="kw">sum()</code> はコンベアをひとつの合計へ空にします。<code class="kw">nums.iter().sum::&lt;i32&gt;()</code>。ターボフィッシュ <code class="tp">::&lt;i32&gt;</code> が型を名指しするのは、整数の型が分からない空のコンベアには自明な合計型がないからです。コンパイラは推測を拒みます。単純な足し算でない畳み込みには <code class="kw">fold(init, |acc, x| …)</code> で種を渡せます。すべての reducer の祖母です。</p>"#,
        r#"<p><code class="kw">collect()</code> は流れ作業の行き先標識です。流れを新しいコンテナへ注ぎます。<b>目標の型が形を決めます</b>。<code class="kw">collect::&lt;Vec&lt;i32&gt;&gt;()</code> はベクタを作り、<code class="kw">collect::&lt;String&gt;()</code> は文字を貼り合わせ、<code class="kw">collect::&lt;HashSet&lt;_&gt;&gt;()</code> は集合へ重複除去します。多くの場合、注釈は変数に載ります。<code class="kw">let squared: Vec&lt;i32&gt; = …collect();</code> — 行き先を宣言し、パイプラインに満たさせましょう。</p>"#,
        r#"<h3>HashMap：台帳</h3>"#,
        r#"<p><code class="kw">HashMap&lt;K, V&gt;</code> はキーを値に対応づけ、ほぼ O(1) で引けます。キーはハッシュ可能で、<code class="kw">insert</code> の規則に従って所有されるか借用されます。<code class="kw">map.insert(String::from("mana"), 90)</code> はキーと値の両方をマップへ<b>ムーブ</b>します。マップが所有者になるのです。<code class="kw">String</code> キーの HashMap がよく登場するのはそのためです。台帳は自分のラベルを所有します。</p>"#,
        r#"<pre><code>use std::collections::HashMap;

let mut mana = HashMap::new();
mana.insert(String::from("fire"), 40);
mana.insert(String::from("frost"), 60);
let fire = mana.get("fire");         // Some(&amp;40) — a borrow, not a copy
</code></pre>"#,
        r#"<p>読むのは借用です。<code class="kw">get("fire")</code> は <code class="kw">Option&lt;&amp;V&gt;</code> を返します。マップへの参照で、キーがないかもしれないので Option に守られています。書くのには作法があります。素の <code class="kw">insert</code> は<b>上書き</b>し、古い値を返します。<code class="kw">entry(key).or_insert(0)</code> は upsert です。「なければ挿入し、その項目を変更用に返す」。entry API はこうしてカウンタや集計を生みます。</p>"#,
        r#"<pre><code>let mut counts: HashMap&lt;String, i32&gt; = HashMap::new();
for word in ["garden", "garden", "rust"] {
    *counts.entry(word.to_string()).or_insert(0) += 1;
}
// {"garden": 2, "rust": 1}
</code></pre>"#,
        r#"<p>台帳の習慣があと2つ。反復はタプルを返します。<code class="kw">for (key, value) in &amp;mana { … }</code> — 順序は<i>不定</i>です（ハッシュマップに順番に歩く行はありません。並べた出力が要るならキーを集めて並べ替えます）。そして <code class="kw">HashSet&lt;T&gt;</code> は、値が存在しないふりをした HashMap です。「これを見たか？」の判定に最適です。</p>"#,
        r#"<h3>どのコンテナをいつ？</h3>"#,
        r#"<ul><li>順序つきリスト、添字、スタック — <code class="kw">Vec&lt;T&gt;</code>（90% はこれ）。</li><li>キーで引く、数える、中身つきで重複除去 — <code class="kw">HashMap&lt;K, V&gt;</code>。</li><li>所属判定だけ、中身なし — <code class="kw">HashSet&lt;T&gt;</code>。</li><li>コンパイル時に分かる固定長 — 素の配列 <code class="tp">[T; N]</code> がスタックに残ります。</li></ul>"#,
        r#"<h3>コレクションの所有権台帳</h3>"#,
        r#"<p>コレクションは所有権を<b>見える</b>ようにします。push は値を内へムーブし、pop は外へムーブし、反復は借用（<code class="kw">iter</code>）と消費（<code class="kw">into_iter</code>）のどちらかを選びます。コンパイラがコレクションのループについて文句を言うとき、エラーをこの台帳に翻訳すれば、修正はたいてい自然に決まります。残したい少数は clone し、読むだけのものは借用し、残りはコレクションに所有させましょう。</p>"#,
        r#"<p>訓練の儀式：以前のクエストの解答を3通りで作り直します。<code class="kw">for</code> と添字、<code class="kw">while let Some(x) = vec.pop()</code>、そして <code class="kw">map</code>/<code class="kw">filter</code>/<code class="kw">collect</code> の完全なパイプライン。出力は同じ、3つの方言です。Rust の熟練者が最初に手を伸ばすのはパイプライン版です。理由が分かったはずです。</p>"#,
        r#"<div class="article-banner">宝物庫の規則：コレクションは中身を所有し、イテレータはそれを貸し出し、collect() は借りた流れがふたたび所有されたコンテナになる税関です。</div>"#,
    ],
};



pub const JA_CH05: Article = Article {
    chapter_id: "strings",
    lang: "ja",
    title: "文字列の巻物",
    paragraphs: &[
        r#"<p>数値は正直ですが、テキストは<i>ずる賢い</i>ものです。数値はスタック上の固定サイズですが、文字列は伸び、縮み、縫い合わされ、書き換えられる物語です。この章は巻物を広げます。<code class="kw">String</code> と <code class="tp">&amp;str</code> の二文字列の教義、<code class="kw">push_str</code> で伸ばし、<code class="kw">format!</code> で組み立て、そして手入れ道具 — <code class="kw">trim</code>、<code class="kw">to_uppercase</code>、<code class="kw">chars</code>、<code class="kw">split</code>、<code class="kw">replace</code>。これらを習得すれば、テキストは謎ではなくなります。</p>"#,
        r#"<h3>2つの文字列：所有された巻物と借用の眺め</h3>"#,
        r#"<p><code class="kw">String</code> は<b>所有された</b>、伸びる、ヒープ上のテキストです。金庫にしまう巻物です。<code class="tp">&amp;str</code>（文字列スライス）は、どこか別の場所にあるテキストへの<b>借用の眺め</b>で、巻物を指すしおりです。<code class="tp">"garden"</code> のようなリテラルは <code class="tp">&amp;str</code> です。文字はプログラムのメモリに焼き込まれ、リテラルはその窓にすぎません。だから <code class="tp">&amp;str</code> は伸びられません。眺めには、伸びる場所がないのです。</p>"#,
        r#"<pre><code>let owned: String = String::from("fairy dust");  // heap scroll
let view: &amp;str = "fairy dust";                   // literal = &amp;str
let borrowed: &amp;str = &amp;owned;                     // view onto the scroll
</code></pre>"#,
        r#"<p>2つの世界を結ぶ橋：<code class="kw">to_string()</code> はどんな借用の眺めからも新しい所有された <code class="kw">String</code> を作り、<code class="kw">String::from("…")</code> は同じことをする年上の兄弟です。どちらも<b>文字をコピー</b>して新しいヒープバッファに置きます。眺めは古い場所を指したまま、String が新しい場所を所有します。戻すのは無料です。<code class="tp">&amp;some_string</code> は <code class="tp">&amp;str</code> へ自動で参照外しされ（deref 強制）、<code class="tp">&amp;str</code> を取る関数が <code class="tp">&amp;String</code> も快く受け取る理由がこれです。</p>"#,
        r#"<pre><code>let view = "garden";
let word = view.to_string();          // &amp;str -&gt; String (copies)
let magic = String::from("sparkle");  // same rite, older incantation
</code></pre>"#,
        r#"<h3>巻物を伸ばす：push_str と push</h3>"#,
        r#"<p><code class="kw">String</code> は Vec のように伸びます（実際、衣装を着たバイトの Vec です）。<code class="kw">push_str(text)</code> はスライス全体を、<code class="kw">push('c')</code> は1文字を足します。どちらも <code class="kw">mut</code> が要ります。伸ばすことは変更です。裏でバッファが再確保されることがあり、巻物はただ長くなり、push の<b>前</b>に取った借用の眺めは無効になります。宝物庫の棚の罠、ふたたびです。</p>"#,
        r#"<pre><code>let mut spell = String::from("abra");
spell.push_str("cadabra");   // append a slice
spell.push('!');             // append one char
// spell == "abracadabra!"
</code></pre>"#,
        r#"<h3>format!：作曲家</h3>"#,
        r#"<p><code class="kw">format!</code> はテキストを組み立てる礼儀正しい方法です。テンプレートと値を受け取り、<b>まったく新しい String を作ります</b>。借用の争いも、入力を変更することもありません。位置指定の <code class="tp">{}</code> は引数を順に消費し、<code class="tp">{name}</code> のようなインライン捕捉はスコープから名前で変数を取ります。同じ小さな言語が <code class="kw">println!</code> も動かします。一度覚えれば、どこでも使えます。</p>"#,
        r#"<pre><code>let name = "Ferris";
let level = 7;
let banner = format!("{} reached level {}!", name, level);
let banner2 = format!("{name} reached {level}!");  // inline captures
</code></pre>"#,
        r#"<h3>手入れ道具：trim と大文字小文字</h3>"#,
        r#"<p><code class="kw">trim()</code> は空白（スペース、タブ、改行）を<b>両端</b>から削り、<code class="tp">&amp;str</code> を返します。同じ巻物へのより狭い眺めなので、コストはかかりません。中央には触れません。<code class="tp">"a  b".trim()</code> は二重の空白を保ちます。ユーザー入力を判定前に整えるのに最適です。大文字小文字は逆方向へ動きます。<code class="kw">to_uppercase()</code> / <code class="kw">to_lowercase()</code> は眺めではありません。バイト長が変わることがあるので（İ は2バイト！）、<b>新しい String</b> を作ります。</p>"#,
        r#"<pre><code>let raw = "  RustGarden  ";
let clean = raw.trim();           // "RustGarden" (&amp;str view)
let loud = clean.to_uppercase();  // "RUSTGARDEN" (new String)
</code></pre>"#,
        r#"<h3>chars：文字のコンベア</h3>"#,
        r#"<p>String はバイト列（UTF-8）で、1文字は1〜4バイトになります。だから <code class="tp">s[0]</code> の添字は禁止です。0番目のバイトが文字とは限りません。テキストを<i>論理的に</i>歩くには <code class="kw">chars()</code> を使います。<code class="kw">char</code> をひとつずつ流します。<code class="kw">nth(n)</code> は n 番目の文字を覗き（<code class="kw">Option</code> — 尽きているかもしれません）、<code class="kw">count()</code> は文字数を数えます。<i>バイト数ではありません</i>。String の <code class="kw">len()</code> は<b>バイト数</b>を数えます。キリル文字やハングルはその差を鮮やかにします。「краб」は4文字ですが8バイトです。</p>"#,
        r#"<pre><code>let runes = "crab";
for c in runes.chars() { /* 'c', 'r', 'a', 'b' */ }
let third = runes.chars().nth(2);   // Some('a')
let glyph_count = runes.chars().count();  // 4, not bytes
</code></pre>"#,
        r#"<h3>split：縫い目をほどく</h3>"#,
        r#"<p><code class="kw">split(sep)</code> は区切り文字に沿って眺めを切り分け、<code class="tp">&amp;str</code> の眺めを流す遅延イテレータを渡します。棚が欲しいときは <code class="kw">Vec&lt;&amp;str&gt;</code> へ集めます。<code class="kw">split_whitespace()</code> は空白の連なりで分割し、空の断片を決して返さない兄弟です。断片は<b>眺め</b>であってコピーではありません。所有されたテキストが必要なときだけ <code class="kw">String</code> へ集めましょう。</p>"#,
        r#"<pre><code>let scroll = "mana,spell,garden";
let parts: Vec&lt;&amp;str&gt; = scroll.split(',').collect();
// ["mana", "spell", "garden"]

let words: Vec&lt;&amp;str&gt; = "a b  c".split_whitespace().collect();
// ["a", "b", "c"]
</code></pre>"#,
        r#"<p><code class="kw">replace(from, to)</code> はインクの書き換え器です。<code class="tp">from</code> のすべての出現が <code class="tp">to</code> になり、結果は<b>新しい String</b> です。元の巻物は決して触られません。trim や lowercase と自由につなげます。String を生む各段階が、所有権を次へ渡します。</p>"#,
        r#"<pre><code>let toast = "old spell";
let fresh = toast.replace("old", "new");  // "new spell" (new String)
// toast still reads "old spell": replace never edits in place
</code></pre>"#,
        r#"<h3>どの文字列型をいつ？</h3>"#,
        r#"<ul><li>保存、成長、所有 — <code class="kw">String</code>。</li><li>読むだけの関数引数 — <code class="tp">&amp;str</code> を受ける（呼び出し側はリテラルも <code class="tp">&amp;String</code> も渡せます）。</li><li>部品から組み立てる — <code class="kw">format!</code>（新しい String を作る）。</li><li>ユーザーに見える文字を数える — <code class="kw">chars().count()</code>。保存量を数える — <code class="kw">len()</code>。</li><li>テキストを切り分ける — <code class="kw">split</code>/<code class="kw">split_whitespace</code> + <code class="kw">collect</code>。</li></ul>"#,
        r#"<h3>テキストの所有権台帳</h3>"#,
        r#"<p>二文字列の教義は、所有権の章がテキストの衣装を着ただけです。<code class="kw">String::from</code> と <code class="kw">to_string</code> は<b>新しい所有へコピー</b>し、<code class="tp">&amp;str</code> は<b>借用</b>し、String を値で渡すと<b>ムーブ</b>し、<code class="tp">&amp;String</code> を値で受け取ると呼び出し側は手ぶらになります。コンパイラがテキストのパズルについて文句を言うとき、台帳に尋ねましょう。この文字を所有しているのは誰で、ただ眺めているだけなのは誰か。</p>"#,
        r#"<p>訓練の儀式：一文を取り、trim し、小文字にし、単語へ分割し、<code class="kw">format!</code> で番号つきの一行に戻し、各段階で文字数を数えます。使うメソッドはすべてこの章のルーンです。一度通せば、API の雑学ではなく工房に感じられてきます。</p>"#,
        r#"<div class="article-banner">巻物の規則：&amp;str は借用の眺め、String は所有された巻物。trim と split は眺めを貸し、to_uppercase、format!、replace は新しい巻物を作ります。</div>"#,
    ],
};



pub const JA_CH06: Article = Article {
    chapter_id: "traits",
    lang: "ja",
    title: "トレイトとジェネリクスの技",
    paragraphs: &[
        r#"<p>これまでの構造体はどれも孤独でした。<code class="kw">struct</code> は自分のフィールドを知り、それが経歴のすべてでした。工房は構造体に<b>約束</b>を教えます。<code class="kw">trait</code> は能力の契約です。「ここに署名したものは複製でき、比較でき、表示できる」。ジェネリクスは、多くの素材に合うひとつの設計図を書く工房の方法です。この2つが合わさって、Rust は厳格さ<i>と</i>柔軟さを同時に保ちます。</p>"#,
        r#"<h3>契約：トレイトを定義する</h3>"#,
        r#"<p>トレイトは本体のないメソッドの<b>署名</b>を並べます。証明ではなく約束です。型は <code class="kw">impl TraitFor Type</code> ブロックで契約に署名し、実際の本体を満たします。署名すれば、その型のメソッドはドット記法で呼べ、トレイトが要求される場所でその型を使えるようになります。</p>"#,
        r#"<pre><code>trait Enchantable {
    fn power(&amp;self) -&gt; i32;              // promise, no body
    fn describe(&amp;self) -&gt; String {       // default body allowed
        format!("power: {}", self.power())
    }
}

struct Wand { charges: i32 }

impl Enchantable for Wand {
    fn power(&amp;self) -&gt; i32 { self.charges }   // proof
}
</code></pre>"#,
        r#"<p>約束には2つの速度があることに注目してください。<code class="kw">power</code> は本体がないので、署名者は<b>必ず</b>書きます。<code class="kw">describe</code> は<b>既定の本体</b>を携えているので、署名者は無料で受け取ります（上書きもできます）。既定メソッドのおかげで、トレイトは小さくても役に立ちます。必須の約束が少しと、無料の道具箱がひとそろいです。</p>"#,
        r#"<h3>impl Trait：契約による配管</h3>"#,
        r#"<p>型を書く場所に <code class="kw">impl TraitName</code> と書くと、「この契約に署名した任意の型」を意味します。<b>引数</b>ならすべての署名者を受け入れ、<b>戻り値</b>なら署名者を返すと約束しつつ正確な型は隠します（関数ごとに具体的な型はひとつ。条件によって別の型を返すには、後述の <code class="kw">dyn</code> が要ります）。シラバスを隠したジェネリクスです。</p>"#,
        r#"<pre><code>fn announce(item: &amp;impl Enchantable) -&gt; String {
    item.describe()   // works for Wand, Ring, anything signed
}
</code></pre>"#,
        r#"<h3>Clone と Copy：複製の契約</h3>"#,
        r#"<p><code class="kw">Clone</code> は明示的で目に見える複製を約束します。<code class="kw">x.clone()</code> は本物のメソッド呼び出しで、コードレビューで指させます。<code class="kw">Copy</code> は代入のたびに無言で無料の複製を約束します。スタック上の型（整数、浮動小数点、真偽値、char、およびそれらのタプルや配列）だけが許されます。<code class="kw">Copy</code> の型はすべて <code class="kw">Clone</code> ですが、逆は成り立ちません。Copy はより厳しく、より静かな兄弟です。借用チェッカーの安堵は、この2つでできています。</p>"#,
        r#"<pre><code>#[derive(Clone)]
struct Spell { name: String, mana: i32 }

let a = Spell { name: "frost".into(), mana: 30 };
let b = a.clone();     // explicit duplicate; `a` still owns its text
let n = 7;
let m = n;             // i32 is Copy: silent, `n` still usable
</code></pre>"#,
        r#"<h3>PartialEq と Eq：比較の契約</h3>"#,
        r#"<p><code class="kw">PartialEq</code> は <code class="tp">==</code>/<code class="tp">!=</code> 演算子が使えることを約束します（<code class="tp">==</code> が展開される先が <code class="kw">eq</code> メソッドです）。「部分」なのは、等値比較を拒む値を持つ型があるからです。<code class="tp">f32::NAN == NAN</code> は false です。<code class="kw">Eq</code> はより厳しい印で、「すべての値が正直に比較できる」ことを示します。整数は得ますが、浮動小数点は得ません。ほとんどの構造体は <code class="kw">#[derive(PartialEq, Eq)]</code> と書くだけで、フィールドごとの比較が生成されます。</p>"#,
        r#"<pre><code>#[derive(PartialEq, Eq)]
struct Rune { glyph: char, tier: i32 }

let a = Rune { glyph: 'α', tier: 2 };
let b = Rune { glyph: 'α', tier: 2 };
let same = a == b;     // true — field by field
</code></pre>"#,
        r#"<h3>ジェネリクス：文字 T</h3>"#,
        r#"<p>ジェネリック関数は名前の前に <code class="tp">&lt;T&gt;</code> を押し、<code class="kw">T</code> を「呼び出し側が決める何らかの型」として語ります。ソース上では何も複製されませんが、コンパイラは<b>単相化</b>を行います。実際に使われた具体的な T ごとに、関数の専用コピーをコンパイル時に刻むのです。Rust のジェネリクスは実行時コストがゼロです。代償は、裸の <code class="kw">T</code> が<i>何もできない</i>こと。メソッドを呼ぶには T がトレイトに署名する必要があります。<code class="tp">&lt;T: Enchantable&gt;</code>。</p>"#,
        r#"<pre><code>fn biggest&lt;T: PartialOrd&gt;(list: &amp;[T]) -&gt; Option&lt;&amp;T&gt; {
    if list.is_empty() { return None; }
    let mut best = &amp;list[0];
    for item in &amp;list[1..] {
        if item &gt; best { best = item; }
    }
    Some(best)
}
</code></pre>"#,
        r#"<p>ジェネリックな<b>構造体</b>も名前の上に同じ文字を載せます。<code class="tp">Pair&lt;T&gt;</code> は T を2つ持ち、<code class="tp">Pair&lt;K, V&gt;</code> は異なる型のキーと値を持ちます。宝物庫の <code class="kw">Vec&lt;T&gt;</code> や <code class="kw">HashMap&lt;K, V&gt;</code> が書かれているのは、まさにこの形です。ひとつの設計図、多くの素材、リポジトリ内のコード重複なし、実行時の動的ディスパッチもなし。</p>"#,
        r#"<pre><code>struct Pair&lt;T&gt; { left: T, right: T }

let glyphs = Pair { left: 'α', right: 'ω' };
let levels = Pair { left: 3, right: 9 };   // same blueprint, other T
</code></pre>"#,
        r#"<h3>Display：表示の契約</h3>"#,
        r#"<p><code class="kw">println!</code>/<code class="kw">format!</code> の <code class="tp">{}</code> は <code class="kw">std::fmt::Display</code> を要求します。人間が読める出力です。自動ではありません。自分で署名し、<code class="kw">write!</code> でフォーマッタに書きます。署名は儀式のように見えますが、一度ゆっくり読む価値があります。フォーマッタから借用したメソッドで、<code class="kw">fmt::Result</code> を返さねばなりません。</p>"#,
        r#"<pre><code>use std::fmt;

impl fmt::Display for Wand {
    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {
        write!(f, "Wand({} charges)", self.charges)
    }
}
// println!("{}", wand) now speaks politely
</code></pre>"#,
        r#"<h3>dyn Trait：舞台裏の通行証</h3>"#,
        r#"<p>ジェネリクスと <code class="kw">impl Trait</code> は<b>コンパイル時</b>に解決されます（静的ディスパッチ。正確なメソッドが刻み込まれます）。<code class="kw">dyn Trait</code> は実行時の形です。<i>トレイトオブジェクト</i> — 誰が署名したかは後で決まり、vtable を通じて到達します。ポインタと間接参照のコストがかかり、ボックス化なしでは関数から別の型を返せませんが、<code class="kw">Vec&lt;Box&lt;dyn Enchantable&gt;&gt;</code> ひとつに杖も指輪も錫杖も並べられます。原則：既定はジェネリクス、型の集合が本当に開いているときだけ <code class="kw">dyn</code>。</p>"#,
        r#"<pre><code>let shelf: Vec&lt;Box&lt;dyn Enchantable&gt;&gt; = vec![
    Box::new(Wand { charges: 3 }),
    Box::new(Staff { runes: 9 }),
];
for item in &amp;shelf {
    println!("{}", item.describe());  // vtable call at runtime
}
</code></pre>"#,
        r#"<h3>where：礼儀正しい制約台帳</h3>"#,
        r#"<p><code class="tp">&lt;&gt;</code> の並びが重くなると — ジェネリクスが2つ、それぞれに境界が2つ — 署名が溺れます。<code class="kw">where</code> はすべての制約を署名の後ろの読みやすい台帳へ移します。意味は同じです。同じ規則、より清潔な脚本で、実際の大きな署名はほぼ常にこれを使います。</p>"#,
        r#"<pre><code>fn archive&lt;T, U&gt;(item: T, ledger: U)
where
    T: Enchantable + Clone,
    U: fmt::Display,
{
    // constraints live here, readable at a glance
}
</code></pre>"#,
        r#"<h3>どの道具をいつ？</h3>"#,
        r#"<ul><li>多くの型で振る舞いを共有 — <code class="kw">trait</code> を定義し、<code class="kw">impl … for</code> で署名。</li><li>「署名者なら誰でも、正確な型は隠す」 — 引数・戻り値の <code class="kw">impl Trait</code>。</li><li>値の複製 — <code class="kw">Clone</code>（明示）か <code class="kw">Copy</code>（無言、スタックのみ）。</li><li>値の比較 — <code class="kw">PartialEq</code>（正直な全順序には <code class="kw">Eq</code> も）。</li><li>ひとつの設計図、多くの型、実行時コストゼロ — ジェネリクス <code class="tp">&lt;T&gt;</code>。</li><li>異なる署名者の寄せ集め — <code class="kw">Box&lt;dyn Trait&gt;</code>。</li></ul>"#,
        r#"<p>工房の静かな秘密：これまで使ってきた標準ライブラリの超能力 — <code class="kw">.clone()</code>、<code class="tp">==</code>、<code class="tp">{}</code> 表示、<code class="kw">Vec&lt;T&gt;</code> — はすべてトレイトかジェネリクスでした。第1章からずっと他人の契約に署名してきたのです。いまや契約は、あなたが書く番です。</p>"#,
        r#"<div class="article-banner">工房の規則：トレイトは約束、impl ブロックは証明、ジェネリクスはコンパイル時に刻まれる設計図、dyn は招待客が自由なときの舞台裏通行証です。</div>"#,
    ],
};



pub const JA_CH07: Article = Article {
    chapter_id: "formatting",
    lang: "ja",
    title: "Display と Debug の鏡",
    paragraphs: &[
        r#"<p>出力は法廷です。値が現れて語ります。Rust は自己表現の2つの気分を区別します。<code class="kw">Display</code> はエンドユーザー向けの<b>礼儀正しい顔</b>、<code class="kw">println!("{}", x)</code>。<code class="kw">Debug</code> は開発者向けの<b>正直な告白者</b>、<code class="kw">println!("{:?}", x)</code> です。</p>"#,
        r#"<h3>なぜ2つのトレイト？</h3>"#,
        r#"<p>観客が違うからです。ユーザーは <code class="tp">4°C</code> を望み、開発者は <code class="tp">Temperature { celsius: Some(4), scale: C }</code> を望みます。内部をユーザーに見せるのは情報漏れ、開発者から隠すのは拷問です。2つのトレイトなら、争いは起きません。</p>"#,
        r#"<h3>マクロ一族：println!、eprintln!、format!、write!</h3>"#,
        r#"<p>整形はすべて同じエンジンを通り、変わるのは行き先だけです。<code class="kw">println!</code> は改行つきで端末へ、<code class="kw">eprintln!</code> はエラー出力へ、<code class="kw">format!</code> は黙って <code class="kw">String</code> を渡し、<code class="kw">write!</code> はフォーマッタを受け取る何にでも注ぎます。文法を一度覚えれば、一族すべてが従います。</p>"#,
        r#"<pre><code>let coin = 42;

let label = format!("coin = {}", coin);   // string built in memory
println!("{label}");                     // to stdout
eprintln!("warning: {label}");           // to stderr
</code></pre>"#,
        r#"<h3>位置指定と名前付き引数</h3>"#,
        r#"<p>波括弧の中には独自の文法があります。<code class="tp">{}</code> は次の引数を取り、<code class="tp">{0}</code>/<code class="tp">{1}</code> は位置で引数を指します（同じ値を2度出せます）。<code class="tp">{name}</code> は環境から直接取り込んだ変数に結びつきます。インライン捕捉（<code class="kw">println!("{x}")</code>）が現代の Rust 流です。雑音が減り、引数も減ります。</p>"#,
        r#"<pre><code>let (x, y) = (3, 7);

println!("{0} + {1} = {0}", x, y);  // 3 + 7 = 3
println!("{x} sits at {y}");       // inline capture
println!("{:&gt;5}|", x);             // field width 5, right-aligned
</code></pre>"#,
        r#"<p>波括弧自体も表示できます。2つ重ねてエスケープします。<code class="tp">{{</code> は <code class="tp">{</code>、<code class="tp">}}</code> は <code class="tp">}</code> を出します。だから <code class="kw">println!("{{}} = {{code}}")</code> は <code class="tp">{} = {code}</code> と表示されます。JSON や波括弧そのものを見せるテンプレートは、毎日この技に頼っています。</p>"#,
        r#"<h3>Debug と derive の魔法</h3>"#,
        r#"<p>Debug の出力は機械的なので、Rust は<i>derive</i> を許します。<code class="kw">#[derive(Debug)]</code> はコンパイラに全フィールドを自動で表示する術を教え、<code class="kw">{:?}</code> がそれを呼びます。構造が深いときは <code class="kw">{:#?}</code> を好みましょう。字下げつきの整形表示が、入れ子の瓦礫を読める棚に変えます。</p>"#,
        r#"<pre><code>#[derive(Debug)]
struct Relic { name: String, power: u8 }

let vault = vec![
    Relic { name: "rune".into(), power: 3 },
    Relic { name: "gem".into(), power: 9 },
];

println!("{:?}", vault);   // [Relic { name: "rune", power: 3 }, …]
println!("{:#?}", vault);  // pretty: one field per line
</code></pre>"#,
        r#"<h3>Display と Debug：どちらをいつ</h3>"#,
        r#"<p>使える羅針盤：<b>Debug は自分のため、Display は相手のため</b>。Debug はログ、失敗したテスト、状態のスナップショット — 開発者が消費するものすべてに。どこでも derive しましょう（コンテナを通しても無料で合成されます）。Display はユーザー向けの文字列 — UI の行、レポートの列、CLI の出力。手で、一度、意図して書きます。両方に値する型なら両方を与えましょう。別の契約であって、敵同士ではありません。</p>"#,
        r#"<h3>Display：あなた自身の声</h3>"#,
        r#"<p>Display は derive できません。<i>あなたが</i>その型をどう呼びたいかを誰も推測できないからです。<code class="kw">fmt::Display</code> を一度実装すれば、あらゆる文脈のすべての <code class="kw">{}</code> がそれに従います。道具は <code class="kw">write!(f, "…", parts)</code>。整形したテキストをフォーマッタに注ぎ、<code class="tp">fmt::Result</code> を返します。</p>"#,
        r#"<pre><code>use std::fmt;

struct Temperature { celsius: f64 }

impl fmt::Display for Temperature {
    fn fmt(&amp;self, f: &amp;mut fmt::Formatter&lt;'_&gt;) -&gt; fmt::Result {
        write!(f, "{}°C", self.celsius)
    }
}
</code></pre>"#,
        r#"<h3>指定子の書式：{:.2}、{:&gt;8}、{:08}</h3>"#,
        r#"<p><code class="kw">{}</code> の中の小さな言語は指定子の言語です。<code class="tp">{:.2}</code> は小数桁を固定し、<code class="tp">{:&gt;8}</code> は幅8の中で右揃え、<code class="tp">{:&lt;8}</code> は左揃え、<code class="tp">{:08}</code> は儀礼的な幅までゼロで埋めます（ID に最適）。この4つの記号を習得すれば、出力は職業的な台帳に見えます。</p>"#,
        r#"<p>フィールドには3つの追加ギアがあります。<b>埋め文字と整列</b>（<code class="tp">{:&gt;8}</code>、<code class="tp">{:&lt;8}</code>、<code class="tp">{:^8}</code> — 右・左・中央。埋め文字は矢印の前に書きます。<code class="tp">{:*^8}</code> は星で飾ります）、<b>符号</b>（<code class="tp">{:+}</code> は正の数にも + を強制）、<b>ゼロ埋め幅</b>（<code class="tp">{:08}</code> — <code class="tp">00042</code> のような識別子に最適）。</p>"#,
        r#"<pre><code>println!("{:+}", 5);      // +5
println!("{:08}", 42);    // 00000042
println!("{:b}", 9);      // 1001
println!("{:x}", 255);    // ff
println!("{:o}", 8);      // 10
println!("{:e}", 1234.5); // 1.2345e3
</code></pre>"#,
        r#"<h3>おすすめの訓練ループ</h3>"#,
        r#"<ul><li><code class="kw">#[derive(Debug)]</code> のクエストを、derive が呼吸のように感じるまで打つ。</li><li>次に Display の実装をひとつ手で書き、<code class="kw">write!</code> を使う。筋肉の記憶になるまで。</li><li>最後に小さな言語のクエスト：{:.2}、{:&gt;8}、{:08}。</li></ul>"#,
        r#"<p>小さな習慣で章を閉じましょう。デバッグのために中間値を表示するときは、一度 <code class="tp">{:#?}</code> に切り替えて、その解剖を声に出して読みます。そして自分が所有する型 — 温度、ポーション、レシート — に Display を実装し、<code class="kw">+</code> で文字列を手縫いするのはやめましょう。整形は言語です。意図して話しましょう。</p>"#,
        r#"<div class="article-banner">鏡の章を終えれば、ログは「ランダムな雑音」ではなく<i>法廷の記録</i>になります。</div>"#,
    ],
};



pub const JA_CH08: Article = Article {
    chapter_id: "errors",
    lang: "ja",
    title: "Result とエラーの試練",
    paragraphs: &[
        r#"<p>多くの言語は失敗を例外や null の裏に隠します。Rust はラベルの貼られた箱に入れて、あなたに手渡します。この章は試練を走らせます。<code class="kw">Result&lt;T, E&gt;</code> — 正直な戻り値、<code class="kw">match</code> の法廷、近道（<code class="kw">unwrap</code>、<code class="kw">expect</code>、<code class="kw">unwrap_or</code>）、<code class="kw">?</code> 演算子の中継棒、罪状を翻訳する <code class="kw">map_err</code>、そして失敗が日常的に出会う場所 <code class="kw">std::io</code> です。</p>"#,
        r#"<h3>Result：正直な評決</h3>"#,
        r#"<p><code class="kw">Result&lt;T, E&gt;</code> はちょうど2つの腕を持つ列挙型です。<code class="kw">Ok(値)</code> — 成功し、これが品物です。<code class="kw">Err(エラー)</code> — 失敗し、これが起訴状です。例外と違い、失敗は<b>型の署名の中</b>にあります。呼び出し側は見なかったふりができません。コンパイラは <code class="kw">T</code> の値が手に触れる前に、判断を強制します。</p>"#,
        r#"<pre><code>enum Result&lt;T, E&gt; {
    Ok(T),
    Err(E),
}

fn parse_level(text: &amp;str) -&gt; Result&lt;i32, std::num::ParseIntError&gt; {
    text.parse::&lt;i32&gt;()   // may fail: the type says so up front
}
</code></pre>"#,
        r#"<h3>match：法廷</h3>"#,
        r#"<p>Result を扱う正直な方法は <code class="kw">match</code> です。両方の腕を覆わねばならないので、エラーが検分されずに逃げることはできません。腕の中では中身はあなたのものです。<code class="tp">Ok(x)</code> パターンが値を、<code class="tp">Err(e)</code> がエラーを束縛します。儀式ゼロの形で、標準ライブラリのドキュメントが最初に示す形でもあります。</p>"#,
        r#"<pre><code>match parse_level("42") {
    Ok(level) =&gt; println!("welcome, level {level}"),
    Err(e) =&gt; println!("the scroll is corrupt: {e}"),
}
</code></pre>"#,
        r#"<h3>unwrap と expect：近道</h3>"#,
        r#"<p><code class="kw">unwrap()</code> は「Ok だと分かっている。値をくれ」と言い、間違っていれば<b>panic</b> してスレッドを既定のメッセージで落とします。<code class="kw">expect("文脈")</code> は同じ賭けに証言を添えます。あなたのテキストが panic 時に表示され、謎のクラッシュがパンくずの道になります。どちらもテスト、試作、デモでは正当です。実際の制御フローでは、次の読み手が支払う借用証書になります。</p>"#,
        r#"<pre><code>let good = parse_level("42").unwrap();        // panics if Err
let better = parse_level("42").expect("level scroll must parse");
// panic: level scroll must parse: invalid digit found in string
</code></pre>"#,
        r#"<h3>? 演算子：中継棒</h3>"#,
        r#"<p>自身が Result を返す関数の中で、<code class="kw">?</code> は法廷の礼儀正しい略記です。「Ok なら値を渡して続行。Err なら<b>いま、この関数からエラーを返す</b>」。1記号での伝播で、エラーは手を加えられずに呼び出しスタックを上り、誰かが実際に裁くと決めるまで旅を続けます。<code class="kw">?</code> の連なりはまっすぐな道のように読めます。</p>"#,
        r#"<pre><code>fn read_level(path: &amp;str) -&gt; Result&lt;i32, std::io::Error&gt; {
    let text = std::fs::read_to_string(path)?;   // Err? return now
    let level = text.trim().parse::&lt;i32&gt;().ok().ok_or(std::io::Error::new(
        std::io::ErrorKind::InvalidData, "bad level"))?;
    Ok(level)
}
</code></pre>"#,
        r#"<h3>unwrap_or：執行官の既定値</h3>"#,
        r#"<p>エラーが裁判に値しないこともあります。既定値で続行するのです。<code class="kw">unwrap_or(fallback)</code> は Err のとき代替値を入れ、<code class="kw">unwrap_or_else(|| …)</code> は必要になったときだけ遅延して作り、<code class="kw">unwrap_or_default()</code> は型にゼロ値を求めます。この3つは「失敗するかもしれない」を「礼儀正しく失敗する」に変えます。設定の読み取り、キャッシュの照会、まともな既定値があるものすべてに最適です。</p>"#,
        r#"<pre><code>let level = parse_level(user_input).unwrap_or(1);      // default 1
let level2 = parse_level(user_input).unwrap_or_else(|e| {
    println!("warn: {e}");
    1
});
</code></pre>"#,
        r#"<h3>map_err：罪状を翻訳する</h3>"#,
        r#"<p>層ごとにエラーの方言が違うとき、<code class="kw">map_err</code> は Ok をそのままに Err の腕を書き換えます。<code class="kw">result.map_err(|e| MyError::from(e))</code>。あなたの領域のエラーと、呼び出し先が返したライブラリのエラーのあいだのアダプタです。クロージャひとつ、儀式なし。静かな兄弟 <code class="kw">map</code> は Ok の腕に同じことをします。成功値をその場で変換します。</p>"#,
        r#"<pre><code>let level: Result&lt;i32, String&gt; =
    parse_level("7x").map_err(|e| format!("bad scroll: {e}"));
</code></pre>"#,
        r#"<h3>std::io：失敗が日常に住む場所</h3>"#,
        r#"<p>ファイルシステムと入力の操作は <code class="kw">io::Result&lt;T&gt;</code>、つまり <code class="kw">Result&lt;T, io::Error&gt;</code> を返します。ファイルは存在せず、ディスクは満杯になり、権限は噛みつくからです。この章のクエストの試練は、衣装を着た <code class="kw">io::Error</code> の扱いです。違う反応が必要なら <code class="kw">ErrorKind</code>（NotFound？ PermissionDenied？）を調べ、不要なら <code class="kw">?</code> で上へ流しましょう。</p>"#,
        r#"<pre><code>use std::fs;

match fs::read_to_string("garden.log") {
    Ok(text) =&gt; println!("{} bytes of gossip", text.len()),
    Err(e) if e.kind() == std::io::ErrorKind::NotFound =&gt; {
        println!("no log yet — first visit?");
    }
    Err(e) =&gt; return Err(e),   // everything else: pass upward
}
</code></pre>"#,
        r#"<h3>失敗の作法</h3>"#,
        r#"<ul><li>ライブラリのコード：想定内の失敗で<b>決して</b> panic しない。<code class="kw">Result</code> を返し、判断は呼び出し側に任せる。</li><li>テストとスクリプト：<code class="kw">unwrap</code>/<code class="kw">expect</code> でよい。panic は<i>テストが大きな声で失敗している</i>だけ。</li><li>最上位（main、リクエストハンドラ）：ログを取って縮退するか、<code class="kw">?</code> で礼儀正しく答えるハンドラへ伝播する。</li><li>代替値を選ぶのは判断 — <code class="kw">unwrap_or</code> はそれを見えるようにし、<code class="kw">unwrap</code> はクラッシュに変える。</li></ul>"#,
        r#"<p>哲学をひと息に：Rust には<b>バグ</b>（壊れた不変条件、回復不能な状態）のための panic と、<b>天気</b>（無いファイル、不正な入力、満杯のディスク）のための Result があります。2つを混同するのが原罪で、試練は反射で見分けられるようにします。</p>"#,
        r#"<p>訓練の儀式：以前の <code class="kw">unwrap</code> を使ったクエストを取り、3通りに書き直します。完全な <code class="kw">match</code>、独自エラーつきの <code class="kw">?</code> の連鎖、そして <code class="kw">unwrap_or</code> の既定値。同じ振る舞い、3つの観客 — 法廷、中継競走、肩すかしです。</p>"#,
        r#"<div class="article-banner">試練の規則：失敗は署名の一部 — Ok と Err はどちらも正統な答え、? は中継棒を渡し、unwrap は自分の仕事を見せられるようにしておくべき賭けです。</div>"#,
    ],
};



pub const JA_CH09: Article = Article {
    chapter_id: "pointers",
    lang: "ja",
    title: "心の宮殿：スマートポインタ",
    paragraphs: &[
        r#"<p>Rust の値の部屋は、<b>スタック</b>（安く、速く、スコープつき）か<b>ヒープ</b>（大きく、共有され、長生き）にあります。所有者はヒープを直接管理します。<b>スマートポインタ</b>を通じて。心の宮殿の監視員たちで、それぞれが厳格な作法のもとで数え、共有し、守ります。どれも所有権を倒すのではなく、所有権の異なる<i>実装</i>なのです。</p>"#,
        r#"<h3>Box：ヒープの個室</h3>"#,
        r#"<p><code class="kw">Box&lt;T&gt;</code> は <code class="kw">T</code> をヒープに確保し、ひとつのポインタを所有者として包みます。ひとつの値、ひとりの所有者、スコープの終わりに削除。普通の用途は、スタックに置きたくない大きな構造体、コンパイル時にサイズが分からねばならない再帰型、そして<b>トレイトオブジェクト</b> <code class="kw">Box&lt;dyn Trait&gt;</code> — 任意の具体型をひとつの契約の裏に隠します。</p>"#,
        r#"<pre><code>enum List {
    Node(i32, Box&lt;List&gt;),
    Empty,                 // recursion stops here
}
</code></pre>"#,
        r#"<p>この例で Box が必須なのはなぜでしょう。再帰型はそうでなければ自分のサイズを知る必要があり、そのサイズは自分自身に依存します。コンパイラが推測を拒む無限後退です。<code class="kw">Box</code> が循環を断ちます。ポインタは1マシンワードで、<code class="kw">List</code> のサイズは再び計算可能になります。連結リストの <code class="kw">Box&lt;Node&gt;</code>、ファイル木、あらゆる木の世界の背後にある型です。</p>"#,
        r#"<p>参照外しはこの宮殿の主役です。<code class="kw">*pointer</code> は値までまっすぐ掘ります。Box は <code class="kw">Deref</code> を実装するので、<code class="kw">(*ptr).method()</code> ではなく <code class="kw">ptr.method()</code> と書けます。自動参照外しがメソッド呼び出しに透過的に働きます。</p>"#,
        r#"<p>覚える価値のあるメモリの解剖：<code class="kw">Box</code> 自体はスタックにあり、幅はポインタひとつ分。守っている <code class="kw">T</code> はヒープに住みます。Box がスコープを抜けると <code class="kw">Drop</code> がヒープの部屋を自動で解放します。手動の <code class="kw">free()</code> も、リークもなし。所有者がデストラクタです。</p>"#,
        r#"<h3>Box&lt;dyn Trait&gt;：契約の収集家</h3>"#,
        r#"<p>コレクションが、ひとつの契約に従う<i>異なる</i>型を抱えねばならないことがあります。具体型はサイズが違うので、コンテナには均一な形が必要です。<b>トレイトオブジェクト</b>です。<code class="kw">Box&lt;dyn Beast&gt;</code> はファットポインタ — データと vtable — で、動的ディスパッチが実行時にどの <code class="kw">cry()</code> を呼ぶか決めます。コストは間接参照ひとつ、得るものは差し替え可能な振る舞いです。</p>"#,
        r#"<pre><code>trait Beast { fn cry(&amp;self) -&gt; String; }

struct Crab;
impl Beast for Crab { fn cry(&amp;self) -&gt; String { "🦀".into() } }

let zoo: Vec&lt;Box&lt;dyn Beast&gt;&gt; = vec![Box::new(Crab)];
for b in &amp;zoo { println!("{}", b.cry()); }
</code></pre>"#,
        r#"<h3>Rc：所有者の台帳</h3>"#,
        r#"<p>読めるデータを複数の所有者で共有する — シングルスレッドの文脈で — のが <code class="kw">Rc&lt;T&gt;</code>（参照カウント）の仕事です。<code class="kw">Rc::clone(&amp;scroll)</code> はバイトをコピーしません。所有者カウンタを増やすだけです。<code class="kw">Rc::strong_count(&amp;scroll)</code> は、いま何個の台帳の名前が値を持っているかを教えます。最後のひとつが去れば、データはドロップされます。</p>"#,
        r#"<h3>Cell と RefCell：内部変更</h3>"#,
        r#"<p><i>共有セル</i>の一族は、ひとつの規則を曲げます。共有ハンドルを通じた変更です。<code class="kw">Cell&lt;T&gt;</code> は素朴な <code class="kw">Copy</code> 値に仕えます。<code class="tp">.set()</code> は置き換え、<code class="tp">.get()</code> は読み、借用は一切ありません。<code class="kw">RefCell&lt;T&gt;</code> はそれ以外すべてに仕えます。借用検査の帳簿をコンパイル時から実行時へ移すのです。</p>"#,
        r#"<pre><code>let s = Rc::new(RefCell::new(String::from("scroll")));

let mut w1 = s.borrow_mut();
w1.push_str("!");

let r1 = s.borrow();   // ✗ panics: BorrowMutError
</code></pre>"#,
        r#"<p><b>RefCell はほぼ常に Rc と組になります</b>。Rc だけでは内部変更を提供できません。不変の台帳は決して <code class="kw">&amp;mut</code> 借用を渡さないからです。セルが代わりに実行時検査つきの変更を与えます。<code class="kw">borrow()</code>（読み手は何人でも）と <code class="kw">borrow_mut()</code>（書き手はちょうどひとり）。規則がフレームの途中で破られれば<b>panic</b> します。</p>"#,
        r#"<h3>「実行時検査」は罪ではなく贈り物</h3>"#,
        r#"<p>借用コンパイラの規則は見事ですが静的です。データ構造によっては（双方向リスト、共有キャッシュ、オブザーバ）、ライフタイムの契約をコンパイル時に証明できません。RefCell はその義務を実行時へ移し、Rust の規律を保ちます。規則を破れば panic が裁きます。決定的で、スタックから追いやすいのです。</p>"#,
        r#"<h3>循環と Weak の非常口</h3>"#,
        r#"<p>カウント式の所有には正直な弱点がひとつあります。互いを指す2つの値は決してゼロにならず、どちらも永遠に漏れます。非常口は <code class="kw">Weak&lt;T&gt;</code> — <code class="kw">Rc::downgrade(&amp;rc)</code> で作る、所有しない従兄弟です。<code class="kw">Weak</code> は値を生かし続けません。<code class="kw">upgrade()</code> が礼儀正しく尋ね、<code class="kw">Option&lt;Rc&lt;T&gt;&gt;</code> を返します。親 → 子のリンクは <code class="kw">Rc</code>、子 → 親は <code class="kw">Weak</code>。宮殿に幽霊部屋は残りません。</p>"#,
        r#"<h3>正しいポインタを選ぶ</h3>"#,
        r#"<ul><li>単一の所有者、ヒープが必要 — <code class="kw">Box&lt;T&gt;</code>。</li><li>複数の所有者、読み取り専用 — <code class="kw">Rc&lt;T&gt;</code>。</li><li>複数の所有者、内部変更 — <code class="kw">Rc&lt;RefCell&lt;T&gt;&gt;</code>。</li><li>スレッドがどこかにいる — <code class="kw">Arc</code>、書き込みには <code class="kw">Mutex</code>（第10章）。</li></ul>"#,
        r#"<h3>スレッドが入ってくる場所</h3>"#,
        r#"<p>Rc + RefCell は厳密にシングルスレッドです。カウンタは原子的ではありません。スレッドの章では台帳を <code class="kw">Arc</code> に、金庫を <code class="kw">Mutex</code> に格上げします。同じ心理、新しいエンジンです。まずここで宮殿の土台を固めましょう。Box、Rc、RefCell の違いは第10章のアルファベットです。</p>"#,
        r#"<p>訓練の儀式：以前のクエストの解答を作り直し、<code class="kw">Vec</code> が <code class="kw">Box&lt;dyn Something&gt;</code> を抱えるようにします。ひとつのリストが3つの種を受け入れるのを見ましょう。次に RefCell をわざと2回変更借用し、panic を声に出して読み、一書き手の規則を破っている行を見つけて直します。ポインタは、その規則が自分の経験になった瞬間から怖くなくなります。</p>"#,
        r#"<div class="article-banner">宮殿の碑文：Box は所有し、Rc は所有者を数え、RefCell は内側の改訂を守る。</div>"#,
    ],
};



pub const JA_CH10: Article = Article {
    chapter_id: "threads",
    lang: "ja",
    title: "スレッドの合唱",
    paragraphs: &[
        r#"<p>ひとつの声はひとつの歌を歌えます。10の声は<i>10の歌を同時に</i>歌える — あるいは互いを雑音に溺れさせる。Rust の看板は、合唱団を<b>データ競合なしで</b>飛ばせることです。恐れ知らずは、すでに学んだ型が強制します。</p>"#,
        r#"<h3>データ競合とは正確に何か</h3>"#,
        r#"<p>材料は3つ。<b>2つ以上のスレッド</b>、<b>ひとつの共有メモリ位置</b>、そしてアクセスのあいだに同期のない<b>少なくとも1つの書き手</b>です。読みと書きの順序はスケジューラのルーレットになり、同じバイナリが実行のたびに違う答えを出し、バグは何ヶ月も隠れます。Rust の戦略は構造的です。材料を少なくともひとつ、コンパイル時に取り除き、競合をそもそも組み立てられなくします。</p>"#,
        r#"<h3>spawn と move</h3>"#,
        r#"<p><code class="kw">std::thread::spawn(|| …)</code> は新しいスレッドを灯し、その中でクロージャを走らせます。クロージャは環境の値を捕まえますが、既定では<b>借用</b>します。スレッドはその値を長く生きるかもしれません。<code class="kw">move</code> キーワードはクロージャに、触れるすべての<b>所有権</b>を強制的に持たせます。荷物は隊商と一緒に旅をします。だから安全な Rust では「スコープ後の使用」バグが起きないのです。</p>"#,
        r#"<pre><code>use std::thread;

let lore = String::from("Ferris");

let handle = thread::spawn(move || {
    format!("songs of {lore}")       // lore moved in
});
println!("{}", handle.join().unwrap());
</code></pre>"#,
        r#"<h3>スコープ付きスレッド：ムーブせずに借用</h3>"#,
        r#"<p><code class="kw">move</code> が無駄なこともあります。データはその間だけ借用すればよいのです。<code class="kw">std::thread::scope</code> は、生まれたスレッドがすべてスコープの終わり前に join されることをコンパイル時に保証します。だからクロージャは周囲の変数を安全に<b>借用</b>できます。<code class="kw">move</code> の厳格さと、普通の借用の快適さを結ぶ橋です。</p>"#,
        r#"<pre><code>let mut plans = vec!["seeds", "water"];

thread::scope(|s| {
    s.spawn(|| {
        plans.push("sun");          // &amp;mut borrow, safe inside scope
        println!("{}", plans.len());
    });
    s.spawn(|| println!("assistant idle"));
});                  // both threads joined here
println!("{plans:?}");
</code></pre>"#,
        r#"<h3>Send と Sync：国境の番人</h3>"#,
        r#"<p>2つのマーカートレイトがスレッドの国境を取り締まります。<code class="kw">Send</code> は値が別のスレッドへ<b>転送</b>されてよいことを、<code class="kw">Sync</code> は共有参照 <code class="kw">&amp;T</code> が複数スレッドから同時に<b>読まれて</b>よいことを示します。ほぼすべての素朴な型は自動で両方を満たします。</p>"#,
        r#"<p>台帳は古典を明かします。<code class="kw">Rc&lt;T&gt;</code> は<i>どちらでもありません</i>。カウンタが原子的でないからで、コンパイラはそれを国境の向こうへ密輸することを拒みます。しかし <code class="kw">Mutex&lt;T&gt;</code> はどんな <code class="kw">T</code> も Sync にし、<code class="kw">Arc&lt;T&gt;</code> は <code class="kw">T</code> 自身がそうなら Send + Sync です。ここでの安全は実行時の約束ではなく、型レベルの証明です。</p>"#,
        r#"<h3>join：得点を保つ</h3>"#,
        r#"<p><code class="kw">handle.join()</code> はスレッドの終了を待ち、結果を <code class="tp">Result</code> に包んで返します。スレッドは panic したかもしれません。join せずに捨てられたスレッドは、手綱を放した競走馬のようです。許されますが、結果は決して受け取れません。気にかけるハンドルは join しましょう。</p>"#,
        r#"<h3>Arc：原子的な台帳</h3>"#,
        r#"<p>ひとつの値を複数スレッドで共有するには <code class="kw">Arc&lt;T&gt;</code> が要ります。原子的に数える<b>変異体向けの Rc</b> です。<code class="kw">Arc::clone</code> は安価なままです。原子カウンタを増やすだけで、各スレッドは同じヒープ値への自分のハンドルを得ます。<code class="kw">Send</code>/<code class="kw">Sync</code> のマーカーが、安全に共有できるデータだけがこの扉を通ることを保証します。</p>"#,
        r#"<h3>Mutex：黄金の櫃</h3>"#,
        r#"<p>並行して読むのは安全ですが、<b>書く</b>には予約が要ります。<code class="kw">Mutex&lt;T&gt;</code> は黄金の櫃です。<code class="kw">lock()</code> はガードを返し、ガードが生きているあいだ扉はあなたのもの、<code class="kw">drop</code> で再び施錠されます。作法は <code class="kw">let mut gold = vault.lock().unwrap(); *gold += 100;</code>。<code class="kw">unwrap()</code> は（まれな）<i>毒された錠</i>を扱います。別のスレッドが中で panic した場合です。</p>"#,
        r#"<p><code class="kw">lock()</code> が <code class="tp">Result</code> を返すのはなぜでしょう。<i>毒</i>のためです。ガードを保持したままスレッドが panic すると、ミューテックスは毒されたと印され、守っていた状態が不整合かもしれません。<code class="kw">.unwrap()</code> は「どこかの panic はどこでもバグ」と宣言します。実用的な既定で、代わりにエラーを調べて半壊の状態を救う道もあります。</p>"#,
        r#"<h3>RwLock：閲覧室</h3>"#,
        r#"<p><code class="kw">RwLock&lt;T&gt;</code> は黄金の櫃を洗練します。<b>任意の数の読み取りガード</b>か<b>ちょうど1つの書き込みガード</b>を渡し、両方は決して渡しません。読みが書きの10倍なら、閲覧室は一扉の金庫を上回ります。作法は同じで、ダイヤルがひとつ増えるだけです。プロファイリングが読み手の待ち行列を示したときに使い、それより早く手を伸ばさないこと。</p>"#,
        r#"<h3>mpsc：メッセージの回廊</h3>"#,
        r#"<p>ミューテックスがスレッドを列に詰めるのに対し、<b>チャネル</b>は声が手紙を送るだけにします。<code class="kw">mpsc::channel()</code> — <i>multi-producer, single-consumer</i>。多くの <code class="kw">tx.send(msg)</code> 送信者と、ひとつの <code class="kw">rx.recv()</code> 受信者です。各メッセージの所有権はチャネルを<b>旅します</b>（またムーブ！）。だから競合は構造的に不可能です。選び方：状態には待ち行列、出来事にはチャネル。</p>"#,
        r#"<p>3つの習慣がチャネルを歌わせます。<b>最後の送信者をドロップすると回廊が閉じます</b>。<code class="kw">rx.recv()</code> は <code class="kw">Err</code> を返し、労働者は退勤時刻を知ります。<b>送信者を clone する</b>（<code class="kw">tx.clone()</code>）と生産者が増えます。安価で、共有状態はありません。そして <code class="kw">while let Ok(msg) = rx.recv()</code> のループ作法が、郵便が来なくなるまで消費し続けます。</p>"#,
        r#"<pre><code>let (tx, rx) = mpsc::channel::&lt;String&gt;();
let rx = Arc::new(Mutex::new(rx));

for id in 0..3 {
    let rx = Arc::clone(&amp;rx);
    thread::spawn(move || loop {
        match rx.lock().unwrap().recv() {
            Ok(job) =&gt; println!("worker {id}: {job}"),
            Err(_) =&gt; break,        // channel closed: exit
        }
    });
}
for i in 0..6 { tx.send(format!("job #{i}")).unwrap(); }
drop(tx);                            // close the corridor
</code></pre>"#,
        r#"<p>柵の向こうを一瞥して締めましょう。OS の<b>スレッド</b>は重い独唱者で、それぞれが自分のスタックを持ち、OS スケジューラが先制的に時間を配ります。<b>async/await</b> は、安価なタスクの大合唱を少数のスレッドに多重化し、協調的に待ちます。CPU 律速の仕事と学習にはスレッドが最適で、何万もの待機中のネットワーク接続には async が勝ります。第10章は前者を意図して教えます。概念は移植できます。</p>"#,
        r#"<h3>合唱団のチェックリスト</h3>"#,
        r#"<ul><li><code class="kw">move</code> で spawn していますか？（推奨！）</li><li>join 可能なハンドルはすべて join しましたか（意図的に detach しましたか）？</li><li>共有状態は <code class="kw">Arc&lt;Mutex&lt;T&gt;&gt;</code> で包まれていますか？</li><li>出来事の流れはチャネル経由になっていますか？</li></ul>"#,
        r#"<p>訓練の儀式：素朴な <code class="kw">i32</code> を2つの spawn したスレッドで共有しようとして、コンパイラに断られましょう。断りを2回読みます。次に <code class="kw">Arc&lt;Mutex&lt;i32&gt;&gt;</code> で包み、3つのスレッドから増やし、join します。拒絶から和音への移行が、この章のすべてをひとつの仕草にしています。</p>"#,
        r#"<div class="article-banner">コンパイラはうっかりした競合を、Arc/Mutex は不注意な競合を剪定します。この章のあと、並行性は合唱であり、路上の乱闘ではありません。</div>"#,
    ],
};



pub const JA_CH11: Article = Article {
    chapter_id: "files",
    lang: "ja",
    title: "ファイルの書庫",
    paragraphs: &[
        r#"<p>これまで書いたものはすべてプロセスとともに死にました。変数は蒸発し、Vec は溶け、ヒープは掃き清められます。書庫は、データがついにプログラムより<b>長生き</b>する場所です。実行と実行のあいだ残るファイルの棚です。この章は <code class="kw">std::fs</code> の棟を巡ります。<code class="kw">read_to_string</code> で一気読み、書き込みの兄弟 <code class="kw">fs::write</code>、ハンドル型 <code class="kw">File</code>、<code class="kw">BufReader</code> で辛抱強くバッファ読み、<code class="kw">metadata</code> で測り、消去の儀式 <code class="kw">remove_file</code>。</p>"#,
        r#"<h3>ファイル全体の儀式：fs::read_to_string</h3>"#,
        r#"<p>最も単純な呪文：パスを渡せば、ファイル全体が <code class="kw">String</code> で返る — あるいは <code class="kw">Result</code> の中の <code class="kw">io::Error</code>。割り当て1回、読み取り1回、儀式ゼロ。設定、シードデータ、クエストサイズの巻物に最適です。中に隠れた2つの失敗を忘れずに。ファイルが無い（NotFound）か、バイト列が正しい UTF-8 でない（InvalidData）か。どちらも Err で届きます。</p>"#,
        r#"<pre><code>use std::fs;

let scroll = fs::read_to_string("garden.txt")?;
println!("{}", scroll);   // the whole file, one gulp
</code></pre>"#,
        r#"<h3>書き込みの兄弟：fs::write</h3>"#,
        r#"<p><code class="kw">fs::write(path, bytes)</code> は鏡の儀式です。ファイルを<b>作成または切り詰め</b>、バッファ全体を注ぎます。切り詰めは重要で、既存のファイルは新しいバイトが着地する前に黙って空にされます。ここに優しい追記はありません（追記には後述の append オプションで File を開きます）。バイトとして読めるものなら何でも受け取り、<code class="tp">&amp;str</code> で問題ありません。</p>"#,
        r#"<pre><code>use std::fs;

fs::write("garden.txt", "planted: 3 ferns\n")?;   // create or overwrite
</code></pre>"#,
        r#"<h3>File：ハンドル</h3>"#,
        r#"<p><code class="kw">File</code> は中身ではなく<b>ハンドル</b>です。ディスク上のファイルへの開かれた通路で、カーソルと権限を持ちます。<code class="kw">File::open(path)</code> は読み取り専用で開き（無ければ NotFound）、<code class="kw">File::create(path)</code> は書き込み用に開く（または作り）切り詰めます。ハンドルは drop で自分を閉じます。close() を忘れる心配はありません。ただし閉じないハンドルは OS 資源を握り続けるので、スコープは短く保ちましょう。</p>"#,
        r#"<pre><code>use std::fs::File;

let mut ledger = File::create("ledger.txt")?;   // fresh, truncated
</code></pre>"#,
        r#"<p>ハンドルを通せば正確に書けます。<code class="kw">write_all(bytes)</code> はバッファ全体を押し込みます（素の <code class="kw">write</code> は部分的に書くことがあります。勤勉な人にはループ、それ以外には <code class="kw">write_all</code>）。複数回の <code class="kw">write_all</code> はカーソルが到達した位置に追記し、これがファイルを部品から組み立てる方法です。</p>"#,
        r#"<pre><code>use std::io::Write;

let mut ledger = File::create("ledger.txt")?;
ledger.write_all(b"day 1: planted ferns\n")?;
ledger.write_all(b"day 2: ferns thrive\n")?;
</code></pre>"#,
        r#"<h3>BufReader：辛抱強い読み手</h3>"#,
        r#"<p>バッファなしの読み取りは要求のたびに OS に尋ねます。小さな一口には高価です。<code class="kw">BufReader</code> はどんな読み手も快適なバッファで包みます。大きなシステムコール1回が食料庫を満たし、あとは行がメモリから給仕されます。<code class="kw">File</code> を包んで <code class="kw">lines()</code> を反復すれば、各行は <code class="kw">io::Result&lt;String&gt;</code> で届きます（改行は除かれます）。ログ解析や CSV 風ファイルの働き者です。</p>"#,
        r#"<pre><code>use std::fs::File;
use std::io::{self, BufRead};

let reader = BufReader::new(File::open("garden.log")?);
for line in reader.lines() {
    let line = line?;
    println!("row: {line}");
}
</code></pre>"#,
        r#"<p>対話的に半行ずつ — 問いかけ、訪れた人の返事 — には、同じ読み手の <code class="kw">read_line(&amp;mut buf)</code> が String に一行を<b>改行込み</b>で満たし、読んだバイト数を返します（終端では0）。あとで trim しましょう。改行も収穫の一部です。</p>"#,
        r#"<pre><code>use std::io::BufRead;

let mut name = String::new();
let bytes = reader.read_line(&amp;mut name)?;   // includes '\n'
let name = name.trim().to_string();         // polite version
</code></pre>"#,
        r#"<h3>metadata：測量の儀式</h3>"#,
        r#"<p><code class="kw">fs::metadata(path)</code> はファイルを開かずに身上書を返します。<code class="kw">len()</code> — バイト単位の大きさ、<code class="kw">is_file()</code>/<code class="kw">is_dir()</code> — これはどの棚か、更新時刻 — 最後に触られたのはいつか。先に metadata を読めば驚きを避けられます。空ファイルを飛ばす、ファイルのふりをしたディレクトリを拒む、UI に整ったサイズを出す。</p>"#,
        r#"<pre><code>use std::fs;

let meta = fs::metadata("garden.txt")?;
println!("{} bytes, file? {}", meta.len(), meta.is_file());
</code></pre>"#,
        r#"<h3>消去の儀式：remove_file</h3>"#,
        r#"<p><code class="kw">fs::remove_file(path)</code> はファイルを棚から外します。永久に。ゴミ箱も取り消しもなく、ファイルが無いかディレクトリなら礼儀正しく Err で失敗します。書庫は利用者への気配りを負います。これは間違ったパスが実際のデータを失わせる唯一の儀式なので、以下の作法は飾りではありません。</p>"#,
        r#"<pre><code>use std::fs;

if fs::metadata("tmp_scroll.txt").is_ok() {
    fs::remove_file("tmp_scroll.txt")?;   // gone, no second chances
}
</code></pre>"#,
        r#"<h3>書庫の作法</h3>"#,
        r#"<ul><li>ファイル全体の仕事 — まず <code class="kw">fs::read_to_string</code>/<code class="kw">fs::write</code>、ハンドルは次。</li><li>行単位や巨大ファイル — <code class="kw">BufReader</code>/<code class="kw">lines()</code>。4GB のログを String に飲み込まないこと。</li><li>追記 — <code class="kw">OpenOptions::new().append(true)</code> で開く。<code class="kw">fs::write</code> は追記しません。</li><li>どの儀式も <code class="kw">io::Result</code> を返す — 試練の章はすでに通った前提です。<code class="kw">?</code> を使い、必要なときは <code class="kw">ErrorKind</code> で match。</li><li>削除は永遠 — <code class="kw">remove_file</code> の前に確認し、ユーザー入力から組み立てたパスを検証なしで消さないこと。</li></ul>"#,
        r#"<p>書庫は、庭全体が築いてきた輪を閉じます。所有権はデータに誰が責任を持つかを教え、試練は現実が拒んだときどうするかを教え、ファイルはデータがついに RAM の外へ出て夜を越える場所です。責任をもって読み、書き、消せるプログラムは、もう玩具ではありません。ディスクの小さく礼儀正しい市民です。</p>"#,
        r#"<div class="article-banner">書庫の規則：read_to_string と fs::write は一気の儀式、File は持ち歩くハンドル、BufReader は包まれた辛抱、metadata は身上書、remove_file は二度ためらうべき唯一の儀式。</div>"#,
    ],
};

pub static JA_ARTICLES: &[Article] = &[JA_CH01, JA_CH02, JA_CH03, JA_CH04, JA_CH05, JA_CH06, JA_CH07, JA_CH08, JA_CH09, JA_CH10, JA_CH11];
