//! Japanese editions of the Python Codex articles.
//!
//! Code blocks are reused verbatim from the English editions — code, string
//! literals and comments are never translated. Only the prose is Japanese.

use crate::python::articles::Article;

pub const JA_CH01: Article = Article {
    chapter_id: "first-steps",
    lang: "ja",
    title: "森の最初の一歩：print、名前、数値",
    paragraphs: &[
        r#"<p>どの言語にも玄関がありますが、Python のそれはひときわ低いのです。ビルド手順も、ヘッダファイルも、忘れるセミコロンもありません。一行書いて、ファイルを実行して、結果を見る。この即時性は玩具の機能ではなく、Python がデータサイエンス、スクリプト、教育、そしてバックエンドサービスの既定言語になった理由です。この章は、何かが起こる前に必要な最初の4つの道具 — <b>出力</b>、<b>名前</b>、<b>数値</b>、<b>テキスト</b> — を扱います。</p>"#,
        r#"<h3>Python ファイルはどう動くか</h3>"#,
        r#"<p><code class="tp">.py</code> ファイルは<i>モジュール</i>です。実行すると、インタープリタはトップレベルの文を上から順に実行します。必須の <code class="kw">main</code> 関数も定型句もなく、最初の実行可能な行が入口です。関数やクラスは <code class="kw">def</code> や <code class="kw">class</code> の文が走ったときに<i>定義される</i>だけで、呼ぶまで中の何も実行されません。</p>"#,
        r#"<pre><code># greet.py
print("Hello, Ferris!")
print("The grove is open.")
</code></pre>"#,
        r#"<p><code class="tp">python greet.py</code> で実行すれば、両方の行が端末に現れます。インタープリタはファイルをメモリ上でバイトコードにコンパイルし（インポート時は <code class="tp">__pycache__</code> にキャッシュします）、仮想マシンがそのバイトコードを命令ごとに歩きます。この層は見えませんが、存在を知ると2つのことが説明できます。Python が密な数値ループで C より遅い理由と、エラーがリンカのメッセージではなく行番号と<i>トレースバック</i>で報告される理由です。</p>"#,
        r#"<h3>print() は文ではなく関数</h3>"#,
        r#"<p>Python 3 では <code class="kw">print</code> は普通の組み込み関数です。関数は引数を受け取るので、地味に役立つ2つがあります。<code class="tp">sep</code> は値のあいだに何を置くか、<code class="tp">end</code> は最後のあとに何を置くかを変えます。既定では <code class="tp">sep</code> は空白ひとつ、<code class="tp">end</code> は改行です。</p>"#,
        r#"<pre><code>print("Ferris", "Garden", sep=" &amp; ")     # Ferris &amp; Garden
print("loading", end="...")
print("done")                            # loading...done
</code></pre>"#,
        r#"<p>どの関数も何かを返し、<code class="kw">print</code> は <code class="kw">None</code> を返します。だから <code class="tp">result = print("hi")</code> は役に立つものを何も保存しません。あとでログ行に <code class="tp">None</code> が現れる間違いです。<code class="kw">print</code> は戻り値ではなく、副作用（標準出力への書き込み）のために存在します。</p>"#,
        r#"<h3>名前は箱ではなくラベル</h3>"#,
        r#"<p><code class="tp">energy = 100</code> という文は、100 を <i>energy</i> という容器にコピーするのではありません。整数オブジェクトを作り（または再利用し）、名前をそれに結びつけます。名前を結び直せば、別のオブジェクトを指すだけです。この区別は数値では見えませんが、変更可能なオブジェクトが登場すると、言語で最も有名な初心者バグの源になります。</p>"#,
        r#"<pre><code>a = [1, 2, 3]
b = a            # the SAME list, two labels
b.append(4)
print(a)         # [1, 2, 3, 4]  — a changed too

c = a.copy()     # a new list with the same contents
c.append(5)
print(a)         # [1, 2, 3, 4]  — untouched
</code></pre>"#,
        r#"<p>代入は決してコピーしません。結びつけるだけです。独立したオブジェクトが欲しいなら、明示的に求めねばなりません。<code class="tp">.copy()</code>、<code class="tp">list(x)</code>、<code class="tp">dict(x)</code>、入れ子なら <code class="tp">copy.deepcopy(x)</code>。これが腹に落ちれば、「なぜもう一方の変数まで変わった？」というバグの一族が消えます。</p>"#,
        r#"<h3>数値：int、float、そしてあいだの演算子</h3>"#,
        r#"<p>初日に知る価値のある数値型は3つです。<code class="kw">int</code> は任意精度で、メモリが許す限り大きくなり、オーバーフローしません。<code class="kw">float</code> は64ビットの IEEE-754 倍精度です。<code class="kw">complex</code> もありますが、科学技術計算以外ではめったに見ません。除算は割り切れても常に float を返します。<code class="tp">//</code> は切り捨て除算、<code class="tp">%</code> はそれと対になる余りです。</p>"#,
        r#"<pre><code>print(7 / 2)      # 3.5   — true division
print(7 // 2)     # 3     — floor division
print(7 % 2)      # 1     — remainder
print(2 ** 10)    # 1024  — exponentiation
print(10 ** 30)   # a 31-digit int, no overflow
</code></pre>"#,
        r#"<p>float は2進の分数なので、ほとんどの10進値は正確に表せません。<code class="tp">0.1 + 0.2</code> は <code class="tp">0.30000000000000004</code> と表示されます。これは正しい挙動で、バグではありません。float は許容誤差つきで比べる（<code class="tp">math.isclose</code>）か、正確な10進計算が要るなら — お金など — <code class="kw">decimal.Decimal</code> か整数のセントを使いましょう。</p>"#,
        r#"<h3>テキストは数値ではない</h3>"#,
        r#"<p>外の世界から来るもの — コマンドライン引数、ユーザーが打った行、JSON ファイルのフィールド — はすべて <code class="kw">str</code> で届きます。文字列に整数を足すと <code class="tp">TypeError</code> になります。Python は推測を拒みます。<code class="kw">int()</code>、<code class="kw">float()</code>、<code class="kw">str()</code> で明示的に変換し、どの変換も失敗しうる。エラー処理が重要になる最初の場所です。</p>"#,
        r#"<pre><code>age_text = "7"
print(age_text + "1")        # "71"  — concatenation!
print(int(age_text) + 1)     # 8     — arithmetic

print(type(3.14))            # &lt;class 'float'&gt;
print(int("abc"))            # ValueError
</code></pre>"#,
        r#"<p>メッセージを組み立てるなら、f-string が現代の既定です。リテラルの前に <code class="kw">f</code> を付け、波括弧の中に式を置きます。実行時に評価され、関数も呼べ、コロンのあとに書式指定子も受け付けます（<code class="tp">{price:.2f}</code>）。一度きりのデバッグ行でない限り、<code class="tp">+</code> の連結より好みましょう。文の形が見えたままになります。</p>"#,
        r#"<h3>真、None、そして空の形</h3>"#,
        r#"<p>Python の真偽値はちょうど2つで、どちらも大文字です。<code class="kw">True</code> と <code class="kw">False</code>。しかしほぼすべてのオブジェクトは真偽を試せます。空文字列、空リスト、空辞書、<code class="kw">0</code>、<code class="kw">0.0</code>、<code class="kw">None</code> は偽で、それ以外は真です。だから <code class="kw">if items:</code> が定番で、<code class="kw">if len(items) &gt; 0:</code> は雑音なのです。</p>"#,
        r#"<pre><code>print(bool(""))       # False
print(bool("0"))      # True  — non-empty text!
print(bool([]))       # False

treasure = None
print(treasure is None)   # True — compare identity, not equality
</code></pre>"#,
        r#"<p><code class="kw">None</code> はシングルトンです。インタープリタに <code class="kw">None</code> オブジェクトはちょうど1つしかなく、<code class="kw">is</code> が正しい比較です。等値（<code class="tp">==</code>）もたまたま動きますが、<code class="kw">is</code> は意図を正確に示し、独自の <code class="tp">__eq__</code> に騙されません。</p>"#,
        r#"<h3>訪れた人と話す</h3>"#,
        r#"<p><code class="kw">input()</code> はプロンプトを表示し、一行を待ち、末尾の改行を取り除いて文字列を返します。訪れた人が数字を打っても、常に文字列です。数値が欲しいゲームは変換し、不正な入力でも生き残りたいゲームは変換エラーを捕まえます。次の章が向かうのは、まさにそこです。</p>"#,
        r#"<pre><code>name = input("What is your name? ")
print(f"Welcome, {name}!")

raw = input("How many coins? ")
coins = int(raw)          # may raise ValueError
print(coins * 2)
</code></pre>"#,
        r#"<p>最初の章の道具箱はこれで全部です。出力を書き、名前に結びつけ、計算し、テキストを変換し、何が真かを知る。フェリスならもうひとつ付け加えるでしょう。すべての例をコピーせず、自分の手で打つこと。文法の筋肉の記憶は、百段落を読むより価値があります。インタープリタは辛抱強い先生で、毎回必ず行番号を教えてくれます。</p>"#,
    ],
};



/// Japanese edition of a chapter, if it has been translated yet.
pub fn find_ja(chapter_id: &str) -> Option<&'static Article> {
    JA_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)
}

pub const JA_CH02: Article = Article {
    chapter_id: "flow",
    lang: "ja",
    title: "制御の流れの川",
    paragraphs: &[
        r#"<p>制御の流れのないプログラムは一本の直線です。ひとつやって、次をやって、止まる。制御の流れはプログラムに<i>形</i>を与えます。判断、繰り返し、早期脱出。Python のそれは意図的に小さいものです。分岐のキーワード一族、2つのループキーワード、そしてすべてを支配するひとつの珍しい規則 — インデントが文法であること。</p>"#,
        r#"<h3>インデントは文法</h3>"#,
        r#"<p>多くの言語は波括弧でブロックを区切ります。Python はインデントそのものを使います。行末のコロンがブロックを開き、より深く字下げされた後続の行が、字下げが戻るまでそれに属します。4つの空白が慣習（PEP 8）で、一貫性は見た目の問題ではありません。タブと空白を混ぜれば <code class="tp">TabError</code>、幅が不揃いなら <code class="tp">IndentationError</code> が、プログラムが走る前に出ます。</p>"#,
        r#"<pre><code>energy = 80
if energy &gt; 50:
    print("Strong")     # inside the if
    print("Ready")      # still inside
print("Always")         # outside — dedented
</code></pre>"#,
        r#"<p>ブロックは空にできないので、Python には <code class="kw">pass</code> があります。何もしない文です。分岐やクラスを、中身を書く前に下書きするために存在します。コロンのあとに何もないのは構文エラーで、それはコンパイラが意地悪ではなく親切なのです。</p>"#,
        r#"<h3>if、elif、else</h3>"#,
        r#"<p><code class="kw">if</code> の連鎖は上から下へ評価され、<b>ちょうど1つ</b>の枝だけが走ります。条件が真になった最初の枝です。そのあとは、後の条件も真でも飛ばされます。だから順序は細部ではなく設計判断です。最も具体的な条件を先に置きましょう。</p>"#,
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
        r#"<p>両方の枝が<i>値を選ぶ</i>だけなら、条件式のほうが短く、たいてい明確です。<code class="tp">rank = "adept" if score &gt;= 70 else "novice"</code>。読みやすい一行に収まるときに使い、枝が複数の動作を要した瞬間に完全な文へ戻りましょう。</p>"#,
        r#"<h3>条件の中の真偽値</h3>"#,
        r#"<p>条件に真偽値は必須ではありません。Python はどんなオブジェクトも真偽として評価します。空のコンテナとゼロは偽、空でないものと非ゼロは真です。だから <code class="kw">if items:</code> は「少なくとも1つあるなら」、<code class="kw">if not name:</code> は「名前が空か None なら」を意味します。<code class="tp">if flag == True:</code> は冗長で、さらに悪いことに <code class="kw">True</code> と等しい任意のオブジェクトを黙って受け入れます。</p>"#,
        r#"<pre><code>items = []
if not items:
    print("empty satchel")

name = "Ferris"
if name:
    print("named")
</code></pre>"#,
        r#"<h3>and、or、not — そして実際に返す値</h3>"#,
        r#"<p>Python の論理演算子は<b>短絡</b>し、真偽値に変換した結果ではなく、オペランドのどちらかを返します。<code class="tp">a and b</code> は <code class="tp">a</code> が偽なら <code class="tp">a</code>、そうでなければ <code class="tp">b</code>。<code class="tp">a or b</code> は <code class="tp">a</code> が真なら <code class="tp">a</code>、そうでなければ <code class="tp">b</code>。「既定値」の作法が動くのはこのためです。<code class="tp">name = raw or "anonymous"</code>。</p>"#,
        r#"<pre><code>print(0 or "default")        # default
print("Ferris" or "default") # Ferris
print(True and "yes")        # yes

x = 5
print(0 &lt; x &lt; 10)            # True — chained comparison
</code></pre>"#,
        r#"<p>短絡は安全装置でもあります。<code class="tp">if user and user.is_active:</code> では、<code class="tp">user</code> が <code class="kw">None</code> なら後半は決して走りません。これは裏技ではなく、文書化された評価順序で、定番の Python はそれに常に頼っています。</p>"#,
        r#"<h3>while：条件が成り立つあいだ繰り返す</h3>"#,
        r#"<p><code class="kw">while</code> は毎回の反復前に条件を見直します。本体の中でその条件を変えなければ、ループは終わりません。古典的な無限ループです。よく使われ読みやすい形は、明示的な <code class="kw">break</code> を伴う <code class="kw">while True:</code> です。終了条件が、判断が実際に行われる場所に住みます。</p>"#,
        r#"<pre><code>count = 3
while count &gt; 0:
    print(count)
    count -= 1

while True:
    answer = input("continue? ")
    if answer == "no":
        break
</code></pre>"#,
        r#"<h3>for は数えるループではない</h3>"#,
        r#"<p>Python の <code class="kw">for</code> は<i>イテラブル</i>を歩きます。リスト、文字列、ファイル、range、ジェネレータ。数まで数えるのではありません。<code class="tp">range(stop)</code> は 0..stop-1 を遅延生成し、<code class="tp">range(start, stop, step)</code> は負の step で逆算も含め、完全に制御できます。</p>"#,
        r#"<pre><code>for step in range(3):
    print(step)              # 0 1 2

for n in range(10, 0, -3):
    print(n)                 # 10 7 4 1

for letter in "crab":
    print(letter)
</code></pre>"#,
        r#"<p><code class="kw">for</code> は値を反復するので、添字はめったに要りません。必要なときは <code class="kw">enumerate()</code> が添字と値を一緒に与え、<code class="kw">zip()</code> が2つの列を並行して歩きます。どちらもコレクションの章で扱いますが、習慣はここから始まります。<code class="tp">for i in range(len(items))</code> と書きそうになったら、ほぼ常にもっと Clean な方法があります。</p>"#,
        r#"<h3>break、continue、そしてループの else</h3>"#,
        r#"<p><code class="kw">break</code> はループを即座に離れます。<code class="kw">continue</code> は次の反復へ飛び、本体の残りを飛ばします。そして Python には、多くの言語にない機能があります。ループの <code class="kw">else</code> 節で、ループが <code class="kw">break</code> に<b>当たらずに</b>終わったときだけ走ります。「探しものが見つからなかったなら」と読めます。</p>"#,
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
        r#"<h3>match / case：パターンの門</h3>"#,
        r#"<p>Python 3.10 から、<code class="kw">match</code> は<i>構造的パターンマッチ</i>を行います。名前を変えた switch ではありません。シーケンスやマッピングを分解し、名前に束縛し、各枝を <code class="kw">if</code> で守れます。ワイルドカード <code class="tp">_</code> は何にでも一致し、定番の既定枝です。</p>"#,
        r#"<pre><code>command = ("move", 3)
match command:
    case ("move", steps):
        print(f"walking {steps}")
    case ("jump", height) if height &gt; 2:
        print("high jump")
    case _:
        print("waiting")
</code></pre>"#,
        r#"<p>注意がひとつ。裸の変数名を書いた <code class="kw">case</code> は<i>何にでも</i>一致して束縛します。定数との比較ではなく、catch-all のように振る舞うのです。定数はリテラルかドット名（<code class="tp">Color.RED</code>）で書かねばなりません。短い実験が長い説明より価値を持つ、まさにそういう微妙さです。</p>"#,
        r#"<p>この章の本当の技は、キーワードを暗記することではありません。数えるほどしかありません。入れ子を浅く保つことです。枝が <code class="kw">return</code>、<code class="kw">continue</code>、<code class="kw">break</code> で終わるなら、そのあとのコードをさらに字下げする必要はありません。早く平らにすれば、制御の流れは階段ではなく川のように読めます。</p>"#,
    ],
};



pub const JA_CH03: Article = Article {
    chapter_id: "collections",
    lang: "ja",
    title: "収集家の革袋：リスト・タプル・辞書・集合",
    paragraphs: &[
        r#"<p>プログラムの大半は帳簿づけです。たくさんのものを、ある順序で保ち、すばやく見つけ直す。コンテナの選択が、どの操作を無料に感じ、どれを高価に感じるかを決めます。そしてその選択は、誰かがプロファイリングするずっと前に行われます。Python には4つの組み込みコンテナがあり、それぞれ違う性格を持っています。<b>list</b>、<b>tuple</b>、<b>dict</b>、<b>set</b> です。</p>"#,
        r#"<h3>リスト：順序つき、変更可能、末尾は安い</h3>"#,
        r#"<p>リストは参照の動的配列です。末尾への追加は償却定数時間で、ときどき配列を再確保してコピーしますが、多数の追加で平均すれば安いままです。<i>先頭</i>への挿入や削除は線形です。後続の要素がすべてずれるからです。待ち行列が要るなら <code class="kw">collections.deque</code>、高速な所属判定が要るなら集合が答えです。</p>"#,
        r#"<pre><code>spells = ["fire", "ice"]
spells.append("wind")        # ["fire", "ice", "wind"]
spells.insert(0, "earth")    # O(n) — shifts everything
last = spells.pop()          # "wind", list is shorter now
print(len(spells), spells[0])
</code></pre>"#,
        r#"<p>戻り値に注意。変更するメソッドはたいてい <code class="kw">None</code> を返します。<code class="tp">spells.sort()</code> はその場で並べ替え、何も返しません。<code class="tp">sorted(spells)</code> は新しいリストを返し、元はそのままです。<code class="tp">reverse()</code> / <code class="tp">reversed()</code> も同じ関係です。<code class="tp">spells = spells.sort()</code> は <code class="kw">None</code> を手に入れる古典的な方法です。</p>"#,
        r#"<h3>添字、スライス、そしてコピーの問題</h3>"#,
        r#"<p>添字は0から始まり、負の値も受け取って末尾から数えます。スライス <code class="tp">start:stop:step</code> は<b>新しいリスト</b>を返します。だから <code class="tp">a[:]</code> が浅いコピーの最短手段です。<code class="tp">start</code> を省けば「最初から」、<code class="tp">stop</code> を省けば「最後まで」、step が -1 なら逆方向に歩きます。</p>"#,
        r#"<pre><code>letters = ["a", "b", "c", "d", "e"]
print(letters[0], letters[-1])    # a e
print(letters[1:3])               # ['b', 'c']
print(letters[::2])               # ['a', 'c', 'e']
print(letters[::-1])              # reversed copy
copy = letters[:]                 # shallow copy
</code></pre>"#,
        r#"<p>「浅い」が重要な言葉です。新しいリストは自分のスロットを持ちますが、中のオブジェクトは共有されます。文字列や数値のリストでは見えませんが、リストのリストでは、入れ子の行を編集すると両方のコピーで変わります。入れ子が1段より深いときの非常口が <code class="kw">copy.deepcopy()</code> です。</p>"#,
        r#"<h3>タプル：不変の記録</h3>"#,
        r#"<p>タプルは不変のシーケンスです。追加も削除も再代入もできません。だから概念的にはひとつのものである値に最適です。座標、RGB 色、データベースの行、複数の結果を返す関数。不変性はタプルをハッシュ可能にもするので（中身がハッシュ可能なら）、辞書のキーや集合の要素になれます。</p>"#,
        r#"<pre><code>point = (3, 5)
x, y = point                  # unpacking
first, *rest = (1, 2, 3, 4)   # first=1, rest=[2, 3]

a, b = 1, 2
a, b = b, a                   # swap without a temp variable
</code></pre>"#,
        r#"<p>タプルを作るのは括弧ではなくカンマです。<code class="tp">single = (42,)</code> は1要素のタプル、<code class="tp">single = (42)</code> は括弧に入った数値42にすぎません。その末尾のカンマは、すべての Python プログラマを少なくとも一度は混乱させています。</p>"#,
        r#"<h3>辞書：ラベルの付いた棚</h3>"#,
        r#"<p>辞書はキーを値に対応づけるハッシュテーブルで、検索、挿入、削除が平均定数時間です。Python 3.7 からは<b>挿入順序も保つ</b>ので、順序つきマッピングとしても使えます。キーはハッシュ可能（文字列、数値、ハッシュ可能なタプル）で、値は何でもかまいません。</p>"#,
        r#"<pre><code>bag = {"coins": 10, "gems": 3}
bag["rope"] = 1                 # insert or overwrite
print(bag.get("torch", 0))      # 0 — no KeyError
print(bag["coins"])             # KeyError if missing

for key, value in bag.items():
    print(key, value)
</code></pre>"#,
        r#"<p><code class="tp">bag["torch"]</code> と <code class="tp">bag.get("torch")</code> の違いは哲学的です。角括弧はキーの存在を主張し、<code class="tp">get</code> は無いかもしれないと認めます。キーの不在が聞きたいバグなら角括弧、不在が普通の状態なら <code class="tp">get</code> を使いましょう。カウンタには <code class="kw">collections.Counter</code> と <code class="kw">collections.defaultdict</code> が定型句を丸ごと消してくれます。</p>"#,
        r#"<h3>集合：契約による一意性</h3>"#,
        r#"<p>集合は一意なハッシュ可能要素を順序なしで保存し、所属判定は定数時間です。「これを見たことがあるか？」と、あらゆる重複除去の問いに正しい答えです。集合は名前の由来になった数学も支えます。和、積、差、対称差です。</p>"#,
        r#"<pre><code>votes = ["a", "b", "a", "c"]
unique = set(votes)                 # {'a', 'b', 'c'}
print("b" in unique)                # True — O(1)

fire = {"ice", "fire"}
water = {"water", "ice"}
print(fire &amp; water)                  # {'ice'}
print(fire | water)                  # union
</code></pre>"#,
        r#"<p>集合は順序を持たないので、反復で得られる順序に頼ってはいけません。安定した順序<i>つきで</i>重複除去したいときは <code class="tp">list(dict.fromkeys(votes))</code> が定番の技です。辞書のキーは一意で、挿入順を保ちます。</p>"#,
        r#"<h3>内包表記：ひとつの式でコンテナを作る</h3>"#,
        r#"<p>内包表記はイテラブルから直接リスト、集合、辞書を作り、必要なら絞り込みます。独立した言語機能というより「map と filter」の簡潔な記法で、明快さでも速度でも append ループにたいてい勝ります。</p>"#,
        r#"<pre><code>squares = [n * n for n in range(5)]
evens = [n for n in range(10) if n % 2 == 0]
lengths = {word: len(word) for word in ["crab", "garden"]}
unique = {n % 3 for n in range(10)}
</code></pre>"#,
        r#"<p>読みやすさの限界は現実にあります。<code class="kw">for</code> ひとつと <code class="kw">if</code> ひとつなら快適、入れ子のループ2つはもうパズルです。内包表記を読むのに3行必要なときは、ループで書きましょう。戻ってくるたびに1分の解読を要するなら、密度は美徳ではありません。</p>"#,
        r#"<h3>別名、浅いコピー、深いコピー</h3>"#,
        r#"<p>入れ子のコンテナでコピーが面白くなります。<code class="tp">grid[:]</code> は外側のリストをコピーしますが、内側の行はすべて共有します。だから <code class="tp">copy[0].append(9)</code> は <code class="tp">grid[0]</code> も変えます。<code class="tp">[[0] * 3] * 3</code> でグリッドを作る古典的な罠は、<i>ひとつの</i>行への参照を3つ作ります。</p>"#,
        r#"<pre><code>grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)          # [[1,0,0],[1,0,0],[1,0,0]] — all three!

grid = [[0] * 3 for _ in range(3)]   # three real rows
</code></pre>"#,
        r#"<p>コンテナを選ぶことは、どの操作を速くするかを選ぶことです。所属判定と重複除去は集合か辞書、順序と位置アクセスはリスト、固定の記録はタプル（あとでデータクラス）。これを最初に正しく決めれば、後から当てるどんなマイクロ最適化より性能を節約でき、コードは解いている問題のように読めます。</p>"#,
    ],
};



pub const JA_CH04: Article = Article {
    chapter_id: "functions",
    lang: "ja",
    title: "関数の工房：def、クロージャ、デコレータ",
    paragraphs: &[
        r#"<p>関数は、言語が与える再利用の最小単位です。仕事の塊に名前を与え、その名前の裏に細部を隠し、同じ論理を違う入力で走らせます。Python は関数を普通のオブジェクトとして扱います。リストにしまい、他の関数へ渡し、返し、属性を付けられます。そのひとつの設計判断が、デコレータやコールバック、<code class="tp">sorted(key=...)</code> を、後付けではなく自然なものにしています。</p>"#,
        r#"<h3>def、呼び出し、return</h3>"#,
        r#"<p><code class="kw">def</code> は関数オブジェクトを作り、名前に結びつけます。本体の中は呼ぶまで走りません。<code class="kw">return</code> は値を返して呼び出しを即座に終えます。return なしで最後の行に達した関数は <code class="kw">None</code> を返します。それはエラーではなく設計判断で、return を忘れると後で出力に <code class="tp">None</code> が現れる理由です。</p>"#,
        r#"<pre><code>def double(n):
    return n * 2

def greet(name):
    print(f"Hello, {name}!")     # returns None

print(double(21))                # 42
print(greet("Ferris"))           # prints, then None
</code></pre>"#,
        r#"<p>関数はオブジェクトなので、名前はただのラベルです。<code class="tp">alias = double</code> は同じ関数にもうひとつの名前を作り、<code class="tp">double = 5</code> は名前を結び直して、元の関数オブジェクトは参照されている場所で生き続けます。関数には属性もあります。<code class="tp">__name__</code>、<code class="tp">__doc__</code>、そして自分で付けたものすべてです。</p>"#,
        r#"<h3>引数：位置、キーワード、既定値</h3>"#,
        r#"<p>引数は位置でも名前でも渡せます。既定値は引数を任意にします。罠は、<b>既定値が定義時に一度だけ評価される</b>ことです。呼び出しごとではありません。だから変更可能な既定値は呼び出し間の共有状態になり、言語で最も有名なバグのひとつになります。</p>"#,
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
        r#"<p>番人には <code class="kw">None</code> を使い、変更可能なオブジェクトは本体の中で作りましょう。同じ規則が、<code class="kw">def f(x=now())</code> がインポート時に時刻を固定する理由も説明します。既定値のほか、2つの記号が署名を形づくります。裸の <code class="tp">*</code> はそれ以降をキーワード専用にし、裸の <code class="tp">/</code> はそれ以前を位置専用にします。</p>"#,
        r#"<h3>*args と **kwargs</h3>"#,
        r#"<p>星ひとつは余分な位置引数をタプルに集め、星ふたつは余分なキーワード引数を辞書に集めます。<code class="tp">args</code> と <code class="tp">kwargs</code> は慣習的な名前で、文法ではありません。大事なのは星です。同じ星が呼び出し側で展開もします。ある関数が、形を知らずに引数を別の関数へ転送する方法です。</p>"#,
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
        r#"<p>本命の用途は転送です。<code class="tp">def wrapper(*args, **kwargs): return func(*args, **kwargs)</code> は何でもそのまま通します。この形はデコレータの背骨で、ライブラリが引数を増やしても呼び出し側を壊さず署名を柔軟に保つ方法でもあります。</p>"#,
        r#"<h3>スコープ：LEGB 規則</h3>"#,
        r#"<p>Python が名前を探すときは4つのスコープを順に調べます。<b>L</b>ocal、<b>E</b>nclosing、<b>G</b>lobal、<b>B</b>uilt-in。関数内の代入は既定でローカル名を作ります。モジュールレベルの名前を変更するには <code class="kw">global</code> を、外側の関数の名前を変更するには <code class="kw">nonlocal</code> を宣言します。読むのに宣言は要らず、書くときにだけ要ります。</p>"#,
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
        r#"<p><code class="tp">UnboundLocalError</code> が初心者を混乱させるのは、名前がグローバルに存在するからです。説明はこうです。<code class="kw">global</code>/<code class="kw">nonlocal</code> は<i>束縛</i>の話で、関数内の代入はその関数本体の全体で名前をローカルにします。代入より前に走る行も含めて。値は引数で入れ、戻り値で出すのを好みましょう。グローバルは全関数が落書きできる共有ホワイトボードです。</p>"#,
        r#"<h3>クロージャ</h3>"#,
        r#"<p>外側の関数の変数を参照する内側の関数が<i>クロージャ</i>です。外側の呼び出しが終わっても変数は消えません。関数オブジェクトがセルへの参照を保つからです。クラスなしで工場やカウンタを作る方法がこれです。</p>"#,
        r#"<pre><code>def multiplier(factor):
    def apply(n):
        return n * factor      # `factor` lives in the closure
    return apply

triple = multiplier(3)
print(triple(7))               # 21
</code></pre>"#,
        r#"<p>クロージャは、古典的な遅延束縛のループバグも説明します。ループ内で作ったラムダはすべてループ変数の<i>最終</i>値を見ます。作成時の値ではなく変数を閉じ込めるからです。修正は既定引数です。<code class="tp">lambda n, i=i: i</code> が現在の値を即座に束縛します。</p>"#,
        r#"<h3>デコレータ</h3>"#,
        r#"<p>デコレータは関数を受け取り、置き換えを返す関数です。<code class="tp">@</code> 構文は純粋な糖衣で、<code class="kw">def cast()</code> の上の <code class="tp">@logger</code> は <code class="tp">cast = logger(cast)</code> を意味します。ラッパーに <code class="tp">functools.wraps</code> を使い、元の名前と docstring を残しましょう。さもないとデバッグは無名のラッパーを探す旅になります。</p>"#,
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
        r#"<p>自分自身の引数を取るデコレータは、もう一層必要です。外側の関数が設定を受け取り、実際のデコレータを返します。ライブラリのデコレータが <code class="tp">@retry(times=3)</code> に見えたり <code class="tp">@staticmethod</code> に見えたりするのはそのためです。片方はデコレータ工場、もう片方は普通のデコレータです。</p>"#,
        r#"<h3>再帰</h3>"#,
        r#"<p>再帰関数は問題のより小さな版で自分を呼びます。2つが成り立たねばなりません。再帰せずに返す<b>基底条件</b>があり、各呼び出しがそれへ厳密に近づくこと。Python は末尾呼び出しを最適化せず、既定の再帰上限は約千フレームなので、深い再帰は C スタックを溢れさせる代わりに <code class="tp">RecursionError</code> を出します。</p>"#,
        r#"<pre><code>def factorial(n):
    if n &lt;= 1:            # base case
        return 1
    return n * factorial(n - 1)

print(factorial(5))       # 120
</code></pre>"#,
        r#"<p>線形な問題にはループのほうがたいてい明確で安いものです。再帰が居場所を得るのは、それ自体が再帰的な構造 — 木、入れ子 JSON、ディレクトリ走査、パーサの文法 — で、反復版なら明示的なスタックと大量のコードが要る場面です。</p>"#,
        r#"<h3>docstring と、値としての関数</h3>"#,
        r#"<p>関数の中の最初の文字列が docstring になり、<code class="tp">__doc__</code> として読め、<code class="tp">help()</code> が表示します。次の読み手のために書きましょう。何をするか、何を期待するか、何を返すか。署名の型ヒントも文書で、インタープリタではなくツールが検査します。</p>"#,
        r#"<pre><code>def area(width: float, height: float) -&gt; float:
    """Return the area of a rectangle."""
    return width * height

print(area.__doc__)
print(sorted(["crab", "garden", "fig"], key=len))
</code></pre>"#,
        r#"<p>最後の行が第一級関数の報酬です。<code class="kw">sorted</code> は関数を <code class="tp">key</code> として受け取り、要素ごとに一度呼びます。同じ考えが <code class="kw">map</code>、<code class="kw">filter</code>、GUI のコールバック、そして出会うすべてのプラグイン機構を動かします。振る舞いを値として渡せれば、多くの設計が数行で表現できます。</p>"#,
    ],
};



pub const JA_CH05: Article = Article {
    chapter_id: "strings",
    lang: "ja",
    title: "テキストの巻物：スライス、分割、f-string",
    paragraphs: &[
        r#"<p>テキストはコンピューティングで最も古いインターフェースで、いまも最も一般的です。ログ、JSON、CSV、HTML、エラーメッセージ、ユーザー入力 — すべてがテキストで届き、大半がテキストで去ります。Python の <code class="kw">str</code> は標準で驚くほど有能です。スライス、数十のメソッド、そして主流言語でも指折りの書式言語。この章は、実際に使う部分を巡ります。</p>"#,
        r#"<h3>Unicode コードポイントの不変シーケンス</h3>"#,
        r#"<p>文字列は不変のシーケンスです。<code class="tp">s[0]</code> に代入はできず、「変更」はすべて新しい文字列を返します。添字は数値ではなく1文字の文字列を返します。Python に独立した文字型はありません。<code class="tp">len()</code> はコードポイントを数え、バイト数とは違います。<code class="tp">len("🦀")</code> は1ですが、UTF-8 では4バイトを占めます。</p>"#,
        r#"<pre><code>name = "Ferris"
print(name[0], name[-1])     # F s
print(len(name))             # 6
print(len("🦀".encode()))     # 4 — bytes, not characters

# name[0] = "f"              # TypeError: immutable
upper = name.upper()         # a new string
</code></pre>"#,
        r#"<p>不変性には早く知る価値のある性能上の帰結があります。ループの中で <code class="tp">+=</code> で文字列を組み立てると、反復のたびに蓄積全体をコピーし、二次のコストになります。断片をリストに集め、最後に <code class="tp">"".join(parts)</code> を一度呼びましょう。CPython は単純な場合を最適化しますが、join 版は常に正しく、常に明確です。</p>"#,
        r#"<h3>スライス、そして負の添字が快い理由</h3>"#,
        r#"<p>スライスはリストとまったく同じです。<code class="tp">s[start:stop:step]</code> で、どの部分も省略できます。添字は負でもよいので、「最後の1文字以外すべて」は <code class="tp">s[:-1]</code>、「最後の3文字」は <code class="tp">s[-3:]</code>。文字列の逆順は <code class="tp">s[::-1]</code> で、メソッドではなくスライスです。</p>"#,
        r#"<pre><code>word = "garden"
print(word[1:4])       # "ard"
print(word[:3])        # "gar"
print(word[-2:])       # "en"
print(word[::-1])      # "nedrag"
print(word[::2])       # "grdn"
</code></pre>"#,
        r#"<h3>実際に使うメソッド一族</h3>"#,
        r#"<p>文字列メソッドは40ほどありますが、12ほどで実際の仕事のほぼすべてを覆えます。大小変換（<code class="tp">upper</code>、<code class="tp">lower</code>、<code class="tp">title</code>、<code class="tp">capitalize</code>）は新しい文字列を返します。<code class="tp">casefold()</code> は <code class="tp">lower()</code> の攻めた従兄弟で、大小を無視した比較の正しい選択です。ドイツ語の ß のような文字も扱えます。</p>"#,
        r#"<pre><code>raw = "  Ferris the Crab  "
print(raw.strip())              # "Ferris the Crab"
print(raw.lstrip())             # strips the left side only
print(raw.lower().count("r"))   # 3

print("straße".casefold())      # "strasse"
print("a-b-c".replace("-", "+"))
</code></pre>"#,
        r#"<p>検索には2つの味があります。<code class="tp">find()</code> は部分文字列が無いとき -1 を返し、<code class="tp">index()</code> は <code class="tp">ValueError</code> を出します。どちらが「上」でもなく、期待の違いを符号化しています。接頭辞と接尾辞には <code class="tp">startswith()</code> と <code class="tp">endswith()</code> が候補のタプルを受け取り、<code class="tp">or</code> 比較の連鎖を丸ごと置き換えます。</p>"#,
        r#"<pre><code>path = "notes.txt"
print(path.endswith((".txt", ".md")))   # True
print("hello ferris".find("ferris"))    # 6
print("hello ferris".count("l"))        # 2
</code></pre>"#,
        r#"<h3>split と join：往復</h3>"#,
        r#"<p><code class="tp">split(sep)</code> は文字列をリストに切り、<code class="tp">join(iterable)</code> はリストを文字列に貼り戻します。非対称性に注意。<code class="tp">split</code> は<i>文字列の</i>メソッドで、<code class="tp">join</code> は<i>区切り文字の</i>メソッドです。最初は奇妙に読め、すぐに当たり前になります。</p>"#,
        r#"<pre><code>line = "fire,ice,wind"
parts = line.split(",")         # ['fire', 'ice', 'wind']
print(" + ".join(parts))        # fire + ice + wind

print("a  b   c".split())       # ['a', 'b', 'c'] — any whitespace
print("a  b".split(" "))        # ['a', '', 'b'] — exact separator
</code></pre>"#,
        r#"<p><code class="tp">split()</code> と <code class="tp">split(" ")</code> の違いが古典的な驚きです。引数なしなら空白の連なりが畳まれ、空文字列は消えます。明示的な区切りなら、区切りごとにフィールドが生まれ、空も含まれます。本物の CSV には <code class="kw">csv</code> モジュールを使いましょう。引用符つきのカンマは素朴な分割を壊し、どんな工夫でも確実には直せません。</p>"#,
        r#"<h3>f-string と書式指定</h3>"#,
        r#"<p>f-string は波括弧の中の式を実行時に評価します。コロンのあとの書式指定が表示を制御します。幅、整列、埋め文字、精度、符号、桁区切り、型。<code class="tp">str.format()</code> と同じ小さな言語なので、ここで覚えたことはそちらでも動きます。</p>"#,
        r#"<pre><code>price = 1234.5
name = "crab"
print(f"{name:&gt;10}|")        # right-aligned in 10 columns
print(f"{name:*^10}|")       # centered, padded with *
print(f"{price:,.2f}")       # 1,234.50
print(f"{0.875:.1%}")        # 87.5%
print(f"{42:08b}")           # 00101010 — binary, zero-padded
</code></pre>"#,
        r#"<p>実用的な規則が2つ。まず、波括弧の中の式は単純に保つこと。f-string は整形の道具で、入れ子のアルゴリズムを書く場所ではありません。次に、同じ書式指定が繰り返されるなら変数に取り出し、入れ子のフィールドを使います。<code class="tp">f"{value:{spec}}"</code>。動的な精度もこうして実現します。</p>"#,
        r#"<h3>エスケープ、生文字列、複数行テキスト</h3>"#,
        r#"<p>バックスラッシュはエスケープを導きます。<code class="tp">\n</code> 改行、<code class="tp">\t</code> タブ、<code class="tp">\\</code> 文字としてのバックスラッシュ、<code class="tp">\u2764</code> Unicode コードポイント。解釈を一切望まないとき — Windows のパス、正規表現 — はリテラルの前に <code class="kw">r</code> を付ければ生文字列になります。三重引用符はリテラル内の実際の改行を許します。</p>"#,
        r#"<pre><code>print("line1\nline2")
print("C://temp//new")        # escaped backslashes
print(r"C:/temp/new")        # raw: exactly as written

poem = """Roses are red,
Violets are blue."""
</code></pre>"#,
        r#"<p>生文字列はバックスラッシュ1つで終われません。閉じ引用符をエスケープしてしまうからです。また docstring に使う三重引用符文字列は字下げを保つので、閉じ引用符をどこに置くかが作法で重視されます。どちらも一度しか噛まない細部ですが、強く噛みます。</p>"#,
        r#"<h3>Unicode、bytes、エンコーディング</h3>"#,
        r#"<p>Python 3 は <code class="kw">str</code>（テキスト、コードポイントの列）と <code class="kw">bytes</code>（生のオクテット）のあいだに固い線を引きます。ファイルとソケットはバイトを話し、あなたのプログラムはテキストを話します。<code class="tp">encode()</code> はテキストをバイトに、<code class="tp">decode()</code> は戻します。現代のほぼすべての文脈で UTF-8 が既定です。混ぜれば <code class="tp">TypeError</code> が出ます。これは機能で、境界が明示されるのです。</p>"#,
        r#"<pre><code>text = "Привет, 🦀"
data = text.encode("utf-8")     # bytes
print(len(text), len(data))      # 9 characters, 14 bytes
print(data.decode("utf-8"))      # back to text

print("e" == "é")               # False
import unicodedata
print(unicodedata.normalize("NFC", "e\u0301") == "é")   # True
</code></pre>"#,
        r#"<p>最後の組は見た目より重要です。同じ見える文字が、1つのコードポイントでも、基底文字と結合アクセントでも符号化でき、2つの文字列は等しくありません。正規化（NFC）が修正で、ユーザー向けの識別子や検索キーを比較前に正規化すべき理由です。テキストは切りやすく、正確に扱うのは驚くほど深いのです。</p>"#,
        r#"<p>この章の実用作業チェックリスト：添字ループではなくスライス、ループでは <code class="tp">+=</code> より <code class="tp">join</code>、<code class="tp">find</code> と <code class="tp">index</code> のどちらが欲しいかを知る、組み立てるメッセージには必ず f-string、テキストとバイトの境界を明示する。この5つの習慣で、実際の文字列仕事の圧倒的大部分を覆えます。</p>"#,
    ],
};



pub const JA_CH06: Article = Article {
    chapter_id: "oop",
    lang: "ja",
    title: "クラスの神殿：クラス、self、継承、ダンダー",
    paragraphs: &[
        r#"<p>オブジェクト指向は、過大評価と過小評価を同時に受けます。宗教ではなく、時代遅れでもありません。ひとつの問題のためのひとつの道具です。<i>状態</i>と、<i>その状態に属する振る舞い</i>を同じ場所に保ち、プログラムを辞書を渡し合う関数の山ではなく、協働するものの集まりとして読めるようにします。Python のそれは驚くほど軽量です。インターフェースも、アクセス修飾子も、クラス名を付けねばならないコンストラクタもありません。</p>"#,
        r#"<h3>クラスは設計図、オブジェクトはもの</h3>"#,
        r#"<p><code class="kw">class</code> 文は他の文と同じように実行されます。クラスオブジェクトを作り、名前に結びつけます。クラスを呼べばインスタンスができます。クラス本体で定義した属性はクラスに属して共有され、<code class="kw">self</code> を通じて代入した属性は個々のインスタンスに属します。</p>"#,
        r#"<pre><code>class Crab:
    species = "crab"            # class attribute, shared

    def __init__(self, name):
        self.name = name        # instance attribute

a = Crab("Ferris")
b = Crab("Pinchy")
print(a.species, b.species)     # crab crab
print(a.name, b.name)           # Ferris Pinchy
</code></pre>"#,
        r#"<p>属性の探索はインスタンス、クラス、基底クラスの順です。その順序が古典的なバグを説明します。<code class="tp">__init__</code> の <code class="tp">self.items = []</code> は各インスタンスに自分のリストを与え、クラス本体の <code class="tp">items = []</code> は全員に同じものを与えます。変更可能な属性をオブジェクトごとにしたいなら、<code class="tp">__init__</code> の中で作らねばなりません。</p>"#,
        r#"<h3>__init__ と self</h3>"#,
        r#"<p><code class="tp">__init__</code> は初期化子で、コンストラクタではありません。走るときオブジェクトはすでに存在し、仕事はそれを妥当な状態にすることです。<code class="kw">self</code> はインスタンスで、最初の引数として自動で渡されます。名前は慣習にすぎませんが、きわめて強い慣習で、外れると他のすべての Python プログラマにとって読みにくくなります。</p>"#,
        r#"<pre><code>class Bag:
    def __init__(self, items=None):
        self.items = list(items) if items else []

    def add(self, item):
        self.items.append(item)
        return self

bag = Bag(["rope"]).add("torch")
print(bag.items)                # ['rope', 'torch']
</code></pre>"#,
        r#"<p><code class="tp">None</code> の既定値と防御的な <code class="tp">list(items)</code> に注目。前者は変更可能な既定値の罠を避け、後者は呼び出し側のリストがオブジェクトに別名で入るのを防ぎます。<code class="tp">add</code> が <code class="kw">self</code> を返すとメソッド連鎖ができ、ビルダーには快く、使いすぎると混乱します。</p>"#,
        r#"<h3>3つのメソッドの味</h3>"#,
        r#"<p><b>インスタンスメソッド</b>は <code class="kw">self</code> を受け取り、ひとつのオブジェクトを扱います。<b>クラスメソッド</b>はクラス（<code class="kw">cls</code>）を受け取り、代替コンストラクタとしてよく使われます。<b>静的メソッド</b>はどちらも受け取らず、クラス内に名前空間を置いただけの関数です。型に論理的に属するが状態を要さない補助に便利です。</p>"#,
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
        r#"<h3>継承と super()</h3>"#,
        r#"<p>継承は<i>is-a</i> の関係を表します。<code class="tp">KingCrab</code> は <code class="tp">Crab</code> なので、その振る舞いを再利用し上書きできます。<code class="tp">super()</code> はメソッド解決順序で次の実装を呼び、サブクラスが親の初期化子を置き換えるのではなく拡張する方法です。</p>"#,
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
        r#"<p>Python は多重継承を許し、MRO（C3 線形化）が、複数の親が同じ名前を定義したときどれが勝つかを決めます。実際には、深い階層やダイヤモンド図は、重複を減らす以上に混乱のコストを払わせます。定番の助言は<b>合成</b>を好むことです。継承する代わりに、必要な協働者をオブジェクトに持たせます。「has-a」は「is-a」より長持ちします。</p>"#,
        r#"<h3>ダンダーメソッド：構文の背後のプロトコル</h3>"#,
        r#"<p>二重アンダースコアのメソッドは魔法ではありません。組み込みの構文や関数が呼ぶフックです。<code class="tp">print()</code> は <code class="tp">__str__</code>、<code class="tp">len()</code> は <code class="tp">__len__</code>、<code class="tp">==</code> は <code class="tp">__eq__</code>、<code class="tp">[]</code> は <code class="tp">__getitem__</code>、<code class="tp">for</code> は <code class="tp">__iter__</code> を呼びます。いくつか実装すれば、オブジェクトは組み込み型のように感じられます。</p>"#,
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
        r#"<p><code class="tp">__str__</code> と <code class="tp">__repr__</code> はよく混同されます。<code class="tp">__str__</code> は <code class="tp">print()</code> が使う人間向けの顔、<code class="tp">__repr__</code> はデバッガやコンテナが使う、曖昧さのない、できれば再構築可能な形です。片方だけ実装するなら <code class="tp">__repr__</code> を。既定の <code class="tp">__str__</code> はそれに落ちます。</p>"#,
        r#"<h3>プロパティ：脳を持つ属性</h3>"#,
        r#"<p>プロパティは、裏でコードを走らせつつ、属性のように読ませます。あとから検証を足しても、すべての呼び出し地点を <code class="tp">obj.x</code> から <code class="tp">obj.get_x()</code> に変えずに済む方法です。ゲッターは <code class="tp">@property</code>、セッターは <code class="tp">@x.setter</code> で装飾します。</p>"#,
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
        r#"<p>先頭のアンダースコア1つは約束で、強制ではありません。「これは内部」と他のプログラマに告げます。Python に私有フィールドはなく、それは意図的です。言語は鍵のかかった扉より、慣習と文書を信頼します。振る舞いが必要なときにプロパティを使い、「念のため」に全フィールドを包まないこと。プロパティはコードで、コードにはコストがあります。</p>"#,
        r#"<h3>データクラス：もう書かなくていい定型句</h3>"#,
        r#"<p>主にデータを持つクラスには、<code class="tp">@dataclass</code> が注釈から <code class="tp">__init__</code>、<code class="tp">__repr__</code>、<code class="tp">__eq__</code> を生成します。<code class="tp">frozen=True</code> を足せばインスタンスは不変でハッシュ可能になり、<code class="tp">order=True</code> で比較演算子も現れます。</p>"#,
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
        r#"<p><code class="tp">field(default_factory=list)</code> に注目。データクラスが変更可能な既定値を禁じるのは関数と同じ理由で、factory が各インスタンスに新しいリストを与える公認の方法です。第4章と同じ教訓が、新しい衣装でやって来ています。</p>"#,
        r#"<p>クラスを最も健全に使う方法は、小さく保ち、パターンではなく問題領域のものにちなんで名付けることです。<code class="tp">Crab</code>、<code class="tp">Bag</code>、<code class="tp">Spellbook</code>。15のメソッドがあり、ひとことで言える単一の責任がないなら、それはたぶんトレンチコートを着た3つのクラスです。メソッド1つで状態がないなら、それは関数であるべきでした。</p>"#,
    ],
};



pub const JA_CH07: Article = Article {
    chapter_id: "errors",
    lang: "ja",
    title: "例外の法廷：try、raise、with",
    paragraphs: &[
        r#"<p>意味のあるプログラムは必ず失敗します。ファイルは無く、ネットワークは落ち、ユーザーは数値のところに文字を打ちます。問いは「失敗するか」ではなく、「失敗が見え、原因を特定でき、回復できるか」です。Python は例外で答えます。捕まえられるまで呼び出しスタックを上るオブジェクトです。トレースバックを読み、自分のエラーを出す術を覚えることが、謎めいて壊れるプログラムと、自分を説明するプログラムの差です。</p>"#,
        r#"<h3>トレースバックは地図であって、侮辱ではない</h3>"#,
        r#"<p>例外が捕まえられないと、Python はトレースバックを表示し、非ゼロのステータスで終了します。<b>下から上へ</b>読みましょう。最後の行が例外の型とメッセージ、その上の行が失敗した正確なソース行、さらに上のフレームが実行がそこへ至った道を示します。一番上はたいていあなたが書いていないライブラリのコードです。下から始めましょう。</p>"#,
        r#"<pre><code>Traceback (most recent call last):
  File "garden.py", line 7, in &lt;module&gt;
    plant("oak")
  File "garden.py", line 3, in plant
    return soil[name]
KeyError: 'oak'
</code></pre>"#,
        r#"<p>このトレースバックは3つを語ります。例外の型は <code class="tp">KeyError</code>、無いキーは <code class="tp">'oak'</code>、失敗した式は7行目から呼ばれた <code class="tp">soil[name]</code>。良いエラーメッセージはデバッグ一回分の価値があります。自分で出すときは、問題の値を含めましょう。</p>"#,
        r#"<h3>try、except、else、finally</h3>"#,
        r#"<p>4つの節には正確な役割があります。<code class="kw">try</code> は守るブロックを示します。<code class="kw">except</code> は一致する例外を扱います。<code class="kw">else</code> は try ブロックが例外<b>なしで</b>終わったときだけ走り、守るべきでない後続処理の正しい場所です。<code class="kw">finally</code> は、成功しても、失敗しても、途中で return しても、必ず走ります。</p>"#,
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
        r#"<p>後続処理を <code class="kw">try</code> の末尾ではなく <code class="kw">else</code> に置くのは重要です。そこから出た例外は同じハンドラに捕まり、本当のバグが誤解を招くメッセージの裏に隠れてしまうからです。</p>"#,
        r#"<h3>具体的に捕まえるか、捕まえないか</h3>"#,
        r#"<p>裸の <code class="kw">except:</code> は <code class="tp">KeyboardInterrupt</code> や <code class="tp">SystemExit</code> まで含めてすべてを捕まえ、クラッシュを黙った誤答に変えます。予想する例外を名指ししましょう。順序も重要です。ハンドラは上から下へ調べられるので、サブクラスは親より前に置かねばなりません。さもないと親が先に飲み込みます。</p>"#,
        r#"<pre><code>try:
    data = int("abc")
except ValueError as err:       # bind the object
    print("bad value:", err)
except (TypeError, KeyError):   # several types, one handler
    print("bad shape")
except Exception as err:        # last resort, still named
    print("unexpected:", type(err).__name__)
</code></pre>"#,
        r#"<p><code class="tp">except Exception</code> は、記録して続行せねばならない長時間動くサービスの最上位なら許されます。裸の <code class="tp">except:</code> はほぼ決して許されません。そして例外を記録せずに飲み込むのは、クラッシュより悪い。プログラムは壊れた状態で走り続け、理由の証拠が残りません。</p>"#,
        r#"<h3>raise：問題を告げる</h3>"#,
        r#"<p>例外インスタンスを伴う <code class="kw">raise</code> は通常の流れを止め、巻き戻しを始めます。<code class="kw">except</code> ブロックの中の裸の <code class="kw">raise</code> は、元のトレースバックのまま現在の例外を再送出します。記録して渡すだけのときに望む形です。<code class="tp">raise NewError(...) from err</code> は2つを連鎖させ、原因をトレースバックに残します。</p>"#,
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
        r#"<p>メッセージはインターフェースの一部です。「Insufficient funds: 10 &lt; 50」は何が起き、数値が何だったかを伝えます。「error」は何も伝えず、10分を奪います。文脈を足すためだけに捕まえるなら、<code class="tp">raise ... from err</code> で元の原因を失わないようにしましょう。</p>"#,
        r#"<h3>独自の例外</h3>"#,
        r#"<p>呼び出し側が<i>あなたの</i>失敗を他の失敗と区別する必要があるとき、独自の例外を定義します。<code class="kw">Exception</code> を継承し（<code class="kw">BaseException</code> は決して）、明確な名前を与え、領域の小さな階層を作ります。基底の <code class="tp">GardenError</code> と具体的な子たちです。呼び出し側は「庭からの何か」なら基底を、ひとつの正確な場合なら子を捕まえられます。</p>"#,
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
        r#"<p>構造化されたデータを例外に持たせる（<code class="tp">self.plot</code>）のは、文字列に埋め込むよりたいてい良い方法です。ハンドラがメッセージを解析せずに反応できるからです。メッセージは人間に読める形で、データは別に。どちらにも読み手がいます。</p>"#,
        r#"<h3>assert は不変条件のため、検証のためではない</h3>"#,
        r#"<p><code class="kw">assert</code> はデバッグの道具です。コードが正しければ成り立つはずのことを述べ、Python が <code class="tp">-O</code> で走ると<b>丸ごと削除されます</b>。ユーザー入力の検証やセキュリティ規則の強制に決して使わないこと。検査が消えるからです。実行時に常に成り立たねばならないものには、本物の例外を出しましょう。</p>"#,
        r#"<pre><code>def mean(values):
    assert values, "mean() of an empty sequence"
    return sum(values) / len(values)

print(mean([1, 2, 3]))       # 2.0
</code></pre>"#,
        r#"<h3>with：忘れられない後片付け</h3>"#,
        r#"<p>コンテキストマネージャは、本体が例外を出しても後片付けが走ることを保証します。ファイル、ロック、データベースのトランザクション、一時ディレクトリはすべて同じプロトコルを使います。入るときに <code class="tp">__enter__</code>、出るときに <code class="tp">__exit__</code>。例外で出る場合も含めて。<code class="kw">with open(...)</code> が趣味ではなく正しさの要件である理由です。</p>"#,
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
        r#"<p>小さな一度きりのマネージャなら、<code class="tp">contextlib.contextmanager</code> がジェネレータをコンテキストマネージャに変えます。<code class="kw">yield</code> の前が準備、後が後片付けで、yield を囲む <code class="tp">try/finally</code> が保証を守ります。クラスより短く、同じくらい正しい。</p>"#,
        r#"<h3>ファイル、パス、JSON</h3>"#,
        r#"<p><code class="tp">open()</code> はモード（<code class="tp">"r"</code>、<code class="tp">"w"</code>、<code class="tp">"a"</code>、バイナリなら <code class="tp">"b"</code>）と、テキストならエンコーディングを取ります。<code class="tp">encoding="utf-8"</code> は常に明示しましょう。プラットフォームの既定はどこでも UTF-8 ではなく、「自分のマシンでは動く」はまさにこのバグです。<code class="kw">pathlib.Path</code> はパスを文字列の曲芸ではなくメソッドを持つオブジェクトにします。</p>"#,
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
        r#"<p><code class="tp">s</code> の接尾辞が覚え方のすべてです。<code class="tp">load</code>/<code class="tp">dump</code> はファイルオブジェクト、<code class="tp">loads</code>/<code class="tp">dumps</code> は文字列を扱います。JSON 解析は壊れた入力で <code class="tp">json.JSONDecodeError</code>（<code class="tp">ValueError</code> のサブクラス）を出します。正確に捕まえ、外部ファイルは信頼できない入力として扱いましょう。</p>"#,
        r#"<h3>EAFP：許しを請うほうが簡単</h3>"#,
        r#"<p>Python 文化は「許可を求めるより許しを請うほうが簡単」を好みます。すべての前提を先に検査するのではなく、操作を試して例外を扱います。<code class="tp">try: value = bag["coins"] except KeyError:</code> は定番で競合しません。一方 <code class="tp">if "coins" in bag:</code> のあとに参照するのは仕事を二度し、途中で状態が変わればなお失敗しえます。</p>"#,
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
        r#"<p>検査が安く、失敗が高価か騒がしいときは、跳ぶ前に見る（LBYL）を使いましょう。フォームの検証などです。幸せな道が普通の道なら EAFP を使います。どちらでも、この章の冒頭の規則は成り立ちます。すべての失敗は、意味をもって扱われるか、人間が行動できるメッセージとともに表面化するべきです。</p>"#,
    ],
};



pub const JA_CH08: Article = Article {
    chapter_id: "pythonic",
    lang: "ja",
    title: "Python らしき道：イテレータ、ジェネレータ、内包表記",
    paragraphs: &[
        r#"<p>「Pythonic」は「巧妙」の同義語ではありません。言語自身の木目に沿ったコードという意味です。添字計算ではなく反復、蓄積ループではなく内包表記、中間リストを作らず遅延させること。Pythonic なコードは短く<i>かつ</i>読みやすくなる傾向があります。すべての Python プログラマが共有する語彙で、言いたいことを言うからです。</p>"#,
        r#"<h3>反復のプロトコル</h3>"#,
        r#"<p><code class="kw">for</code> は2つのメソッドのプロトコルの糖衣です。<i>イテラブル</i>は <code class="tp">__iter__</code> を実装し、<i>イテレータ</i>を返します。イテレータは <code class="tp">__next__</code> を実装し、次の値か <code class="tp">StopIteration</code> を返します。このプロトコルに従うものは何でも、ループでき、分解でき、<code class="tp">sum()</code> に渡せ、リストにできます。</p>"#,
        r#"<pre><code>spells = ["fire", "ice"]
it = iter(spells)         # iterator
print(next(it))           # fire
print(next(it))           # ice
print(next(it, "none"))   # none — default instead of StopIteration

for spell in spells:      # exactly the protocol above
    print(spell)
</code></pre>"#,
        r#"<p>イテレータは<b>一度きり</b>です。尽きたら尽きたままで、もう一度ループするには新しいイテレータが要ります。最初は動いたジェネレータが二度目に空に見えるのはこのためです。データ損失に見えて、実は正しいプロトコルの挙動です。</p>"#,
        r#"<h3>ジェネレータ：止まる関数</h3>"#,
        r#"<p><code class="kw">yield</code> を含む関数はジェネレータ関数になります。呼んでも本体は走らず、ジェネレータオブジェクトを返します。<code class="tp">next()</code> のたびに次の <code class="kw">yield</code> まで走り、値を渡し、再開までローカル状態を丸ごと凍結します。普通の制御フローで遅延評価する方法です。コールバックもフレームワークも要りません。</p>"#,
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
        r#"<p>本命はメモリの節約です。ジェネレータは10ギガバイトのファイルを一行ずつ流せますが、同じ行のリストは RAM に収まりません。ジェネレータは無限にもなれます。<code class="tp">itertools.count()</code> は終わりません。消費者が早く止まる限り（<code class="tp">islice</code>、<code class="kw">break</code>、<code class="tp">next()</code>）安全です。</p>"#,
        r#"<p><code class="kw">yield from</code> はサブイテレータへ委譲し、入れ子のジェネレータをループなしで平らにします。流れを合成する定番の方法で、<code class="tp">send()</code> や例外も転送するので、コルーチン風のコードでは重要です。</p>"#,
        r#"<h3>ジェネレータ式</h3>"#,
        r#"<p>リスト内包表記の角括弧を丸括弧に変えるとジェネレータ式になります。同じ構文、遅延評価、中間リストなし。消費者が一度の走査しか要らないときに使いましょう。<code class="tp">sum</code>、<code class="tp">any</code>、<code class="tp">max</code>、<code class="tp">"".join</code>。</p>"#,
        r#"<pre><code>total = sum(n * n for n in range(10))        # lazy
names = ", ".join(w.upper() for w in ["a", "b"])
first_big = next(n for n in range(100) if n % 17 == 0)
</code></pre>"#,
        r#"<p>値を二度以上使うとき、<code class="tp">len()</code> が要るとき、内包表記が短くて即時評価のほうが考えやすいときはリストを使いましょう。遅延は大きなデータや無限データのための道具で、道徳的義務ではありません。</p>"#,
        r#"<h3>map と filter 対 内包表記</h3>"#,
        r#"<p><code class="tp">map(func, iterable)</code> と <code class="tp">filter(pred, iterable)</code> は遅延でまったく問題ありませんが、操作が名前付き関数ではなく式なら、内包表記のほうがたいてい読みやすい。関数がすでに存在する場合のために <code class="tp">map</code> を取っておきましょう。<code class="tp">map(int, parts)</code> はなかなか勝てません。</p>"#,
        r#"<pre><code>parts = ["1", "2", "3"]
print(list(map(int, parts)))                  # [1, 2, 3]
print([int(p) for p in parts])                # same, more explicit

print(list(filter(None, [0, 1, "", "x"])))    # [1, 'x']
print([x for x in [0, 1, "", "x"] if x])      # same
</code></pre>"#,
        r#"<h3>キーで並べる</h3>"#,
        r#"<p><code class="tp">sorted()</code> と <code class="tp">list.sort()</code> は安定です。等しい要素は元の相対順を保ちます。<code class="tp">key</code> 引数は要素ごとに一度だけ適用される関数を取り、その結果が比較されます。だから <code class="tp">key=len</code> は長さで、<code class="tp">key=str.lower</code> は大小を無視して並べます。</p>"#,
        r#"<pre><code>words = ["Crab", "garden", "fig"]
print(sorted(words, key=str.lower))
print(sorted(words, key=len, reverse=True))

people = [("Ferris", 3), ("Pinchy", 1)]
print(sorted(people, key=lambda p: p[1]))

from operator import itemgetter
print(sorted(people, key=itemgetter(1)))
</code></pre>"#,
        r#"<p>複数条件の並べ替えには、キーからタプルを返します。<code class="tp">key=lambda p: (p.age, p.name)</code>。タプルは要素ごとに比べられるので、年齢で並べ、同点は名前で決めます。独自の比較関数は要りません。Python 3 が <code class="tp">cmp</code> を廃したのは、まさにこの理由です。</p>"#,
        r#"<h3>any と all：短絡で考える</h3>"#,
        r#"<p><code class="tp">any()</code> は最初の真で止まり、<code class="tp">all()</code> は最初の偽で止まります。どちらもジェネレータ式を受け取るので、短絡は実際に仕事を節約します。判断が下ったあとの要素は、ジェネレータが決して作りません。</p>"#,
        r#"<pre><code>numbers = [2, 4, 6]
print(all(n % 2 == 0 for n in numbers))   # True
print(any(n &gt; 5 for n in numbers))        # True

print(all([]))    # True  — vacuously true
print(any([]))    # False
</code></pre>"#,
        r#"<p>空の場合の挙動は人を驚かせます。<code class="tp">all([])</code> が <code class="kw">True</code> なのは、反例が存在しないからです。暗記すべき変な癖ではなく、定義の帰結です。「すべての要素が P を満たす」は、要素がないとき真です。</p>"#,
        r#"<h3>セイウチ演算子</h3>"#,
        r#"<p><code class="tp">:=</code> は式の中で代入し、値を返します。ある特定の煩わしさのために存在します。何かを計算し、それを試し、あとで値が必要になること。以前は二度計算するか、ループの外で不格好に事前代入するかでした。</p>"#,
        r#"<pre><code>line = "ferris"
if (n := len(line)) &gt; 3:
    print("long name:", n)

while (chunk := fh.read(1024)):
    process(chunk)
</code></pre>"#,
        r#"<p>控えめに使いましょう。内包表記の中のセイウチは繰り返し呼び出しを省けますが、一行に2つあれば読みやすいコードがパズルになります。演算子は重複を取り除くもので、明快さを取り除くものではありません。</p>"#,
        r#"<h3>分解と、データの形</h3>"#,
        r#"<p>分解はイコールの左でデータの構造を映します。星つき分解は「残り」をリストに集め、先頭と残りの処理に便利です。入れ子のパターンはデータの深さだけ効きます。</p>"#,
        r#"<pre><code>first, *middle, last = [1, 2, 3, 4, 5]
print(first, middle, last)      # 1 [2, 3, 4] 5

(a, b), (c, d) = (1, 2), (3, 4)
print(a, b, c, d)

def draw(x, y, *, color="black"):
    return f"{color} at {x},{y}"

draw(1, 2, color="red")
</code></pre>"#,
        r#"<h3>モジュール、__main__、プロジェクトの形</h3>"#,
        r#"<p>すべての <code class="tp">.py</code> ファイルはモジュールで、<code class="kw">import</code> は一度だけ実行し、結果を <code class="tp">sys.modules</code> にキャッシュします。<code class="tp">if __name__ == "__main__":</code> の門番が「直接実行」と「インポート」を分け、モジュールを副作用なしでライブラリにもスクリプトにもします。</p>"#,
        r#"<pre><code># garden.py
def main():
    print("garden is running")

if __name__ == "__main__":
    main()
</code></pre>"#,
        r#"<p>Python が速く書けると感じる本当の理由は標準ライブラリです。<code class="kw">pathlib</code>、<code class="kw">json</code>、<code class="kw">csv</code>、<code class="kw">datetime</code>、<code class="kw">collections</code>、<code class="kw">itertools</code>、<code class="kw">functools</code>、<code class="kw">re</code>、<code class="kw">argparse</code>、<code class="kw">logging</code>、<code class="kw">unittest</code>。依存を足す前に、電池が同梱されていないか確かめましょう。外部パッケージには仮想環境でプロジェクトごとに依存を分けます。<code class="tp">python -m venv .venv</code>、有効化して <code class="tp">pip install</code>。</p>"#,
        r#"<p>この章にひとつの主題があるとすれば、<i>一度だけ言う</i>ことです。添字ではなく値を反復する。必要になったときに値を生成させる。並べ替えはキー関数に語らせる。<code class="tp">any</code> は答えが分かった瞬間に止まらせる。こう書かれたコードが短いのは、ゴルフだからではなく、言語がすでに知っていることを繰り返すのをやめるからです。それが Pythonic の道のすべてです。</p>"#,
    ],
};

pub static JA_ARTICLES: &[Article] = &[JA_CH01, JA_CH02, JA_CH03, JA_CH04, JA_CH05, JA_CH06, JA_CH07, JA_CH08];
