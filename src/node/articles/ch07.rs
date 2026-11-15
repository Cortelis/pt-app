//! Chapter 7 — Temple of Prototypes (classes, this, inheritance).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "oop",
        lang: "en",
        title: "Temple of Prototypes: Classes, this and Composition",
        paragraphs: &[
            r#"<p>JavaScript's object system is unusual: there are no classes at the machine level, only objects that delegate to other objects. The <code class="kw">class</code> keyword, added in 2015, is syntax over that mechanism — pleasant syntax, but syntax nonetheless. Understanding the prototype underneath is what makes <code class="kw">this</code>, inheritance and <code class="tp">instanceof</code> stop being magic.</p>"#,
            r#"<h3>Prototypes, not classes</h3>"#,
            r#"<p>Every object has an internal link to another object: its prototype. When you read a property that the object does not have, JavaScript follows the link, then the next one, until it finds the property or reaches <code class="kw">null</code>. That chain is the whole inheritance system.</p>"#,
            r#"<pre><code>const crab = { wave() { return "hello"; } };
const king = Object.create(crab);
king.crown = true;

console.log(king.wave());     // "hello" — found on the prototype
console.log(king.crown);      // true — own property
console.log(Object.getPrototypeOf(king) === crab); // true
</code></pre>"#,
            r#"<p>This is delegation, not copying. A thousand instances share one method object, which is why adding a method to a prototype affects every existing instance — powerful, and occasionally a source of surprise in long-running processes.</p>"#,
            r#"<h3>Classes and constructors</h3>"#,
            r#"<p>A class declaration creates a function plus a prototype object and wires them together. <code class="kw">new</code> creates an object, links it to the prototype, runs the constructor with <code class="kw">this</code> bound to the new object, and returns it.</p>"#,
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
            r#"<p>Methods live on <code class="tp">Crab.prototype</code>, not on the instance. That is why <code class="tp">Object.keys(ferris)</code> shows only <code class="tp">name</code>, and why comparing two instances with the same data still gives <code class="kw">false</code> — objects compare by identity unless you define <code class="tp">equals</code> yourself.</p>"#,
            r#"<h3>Private fields</h3>"#,
            r#"<p>For years privacy was a naming convention: an underscore meant «do not touch». Since ES2022 a hash makes it real — the field is inaccessible outside the class body, and even <code class="tp">JSON.stringify</code> cannot see it.</p>"#,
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
            r#"<h3>Inheritance and super</h3>"#,
            r#"<p><code class="kw">extends</code> links two prototypes and sets up the constructor chain. A subclass constructor must call <code class="tp">super()</code> before touching <code class="kw">this</code> — the parent has to build the object first.</p>"#,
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
            r#"<p>Inheritance is a strong claim: «this is a kind of that». It is worth reserving for genuine is-a relationships. A <code class="tp">Logger</code> that extends <code class="tp">EventEmitter</code> makes sense; a <code class="tp">User</code> that extends <code class="tp">Database</code> does not — that is a has-a, and composition expresses it better.</p>"#,
            r#"<h3>Getters, setters and static members</h3>"#,
            r#"<p>A getter is a method that reads like a property; a setter is a method that runs on assignment. They are the natural place for validation and derived values, and they keep the call site clean.</p>"#,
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
            r#"<p>Static members belong to the class, not to instances: <code class="tp">Bag.empty()</code> is a factory, and <code class="tp">Math.max</code> is the same idea in the standard library. Returning <code class="kw">this</code> from mutating methods enables chaining, which reads well for builders and badly for everything else.</p>"#,
            r#"<h3>this in practice</h3>"#,
            r#"<p><code class="kw">this</code> is determined at call time. Four rules cover almost everything: a method call binds the object, a plain call binds <code class="kw">undefined</code> in strict mode, <code class="kw">new</code> binds the fresh instance, and <code class="tp">call</code>/<code class="tp">apply</code>/<code class="tp">bind</code> bind explicitly. Arrow functions skip all of it and inherit.</p>"#,
            r#"<pre><code>class Counter {
  count = 0;

  tick() { this.count += 1; }

  start() {
    setInterval(() =&gt; this.tick(), 1000);  // arrow keeps this
  }
}
</code></pre>"#,
            r#"<p>That example is the most common real-world case: a method passed as a callback loses its object unless you wrap it in an arrow, bind it, or define it as a class field with an arrow initialiser. The error message — «cannot read properties of undefined» — is the same every time.</p>"#,
            r#"<h3>instanceof, toString and the rest of the protocol</h3>"#,
            r#"<p><code class="kw">instanceof</code> walks the prototype chain, so a subclass instance is also an instance of its parent. <code class="tp">toString</code> is consulted by string conversion and template literals; <code class="tp">valueOf</code> by numeric conversion. Implementing them makes your object behave like a built-in.</p>"#,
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
            r#"<h3>Composition and factories</h3>"#,
            r#"<p>Most of the time you do not need a class at all. A factory function returning an object with closures gives you privacy, composition and no <code class="kw">this</code> to lose. Classes are the right tool when you need many instances of the same shape, <code class="tp">instanceof</code> checks, or integration with a framework that expects them.</p>"#,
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
            r#"<p>The temple is built on delegation, not on class declarations. Once you can see the prototype chain behind the sugar, the choice between a class, a factory and a plain object becomes a design decision rather than a matter of habit — and that is the point of the whole chapter.</p>"#,
        ],
    },
    Article {
        chapter_id: "oop",
        lang: "ru",
        title: "Храм прототипов: классы, this и композиция",
        paragraphs: &[
            r#"<p>Объектная система JavaScript необычна: на уровне машины классов нет, есть объекты, делегирующие другим объектам. Ключевое слово <code class="kw">class</code>, добавленное в 2015 году, — синтаксис над этим механизмом. Приятный синтаксис, но всё же синтаксис. Понимание прототипа под ним — то, что перестаёт делать <code class="kw">this</code>, наследование и <code class="tp">instanceof</code> магией.</p>"#,
            r#"<h3>Прототипы, а не классы</h3>"#,
            r#"<p>У каждого объекта есть внутренняя ссылка на другой объект — его прототип. Когда ты читаешь свойство, которого у объекта нет, JavaScript идёт по ссылке, затем по следующей, пока не найдёт свойство или не дойдёт до <code class="kw">null</code>. Эта цепочка и есть вся система наследования.</p>"#,
            r#"<pre><code>const crab = { wave() { return "hello"; } };
const king = Object.create(crab);
king.crown = true;

console.log(king.wave());     // "hello" — найдено в прототипе
console.log(king.crown);      // true — собственное свойство
console.log(Object.getPrototypeOf(king) === crab); // true
</code></pre>"#,
            r#"<p>Это делегирование, а не копирование. Тысяча экземпляров делят один объект методов, поэтому добавление метода в прототип влияет на все существующие экземпляры — мощно и иногда неожиданно в долгоживущих процессах.</p>"#,
            r#"<h3>Классы и конструкторы</h3>"#,
            r#"<p>Объявление класса создаёт функцию плюс объект-прототип и связывает их. <code class="kw">new</code> создаёт объект, связывает его с прототипом, запускает конструктор с <code class="kw">this</code>, привязанным к новому объекту, и возвращает его.</p>"#,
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
            r#"<p>Методы живут в <code class="tp">Crab.prototype</code>, а не в экземпляре. Поэтому <code class="tp">Object.keys(ferris)</code> показывает только <code class="tp">name</code>, и поэтому два экземпляра с одинаковыми данными всё равно дают <code class="kw">false</code> — объекты сравниваются по идентичности, если ты сам не определил <code class="tp">equals</code>.</p>"#,
            r#"<h3>Приватные поля</h3>"#,
            r#"<p>Годами приватность была соглашением об именах: подчёркивание значило «не трогай». С ES2022 решётка делает её настоящей — поле недоступно вне тела класса, и даже <code class="tp">JSON.stringify</code> его не видит.</p>"#,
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
            r#"<h3>Наследование и super</h3>"#,
            r#"<p><code class="kw">extends</code> связывает два прототипа и настраивает цепочку конструкторов. Конструктор подкласса обязан вызвать <code class="tp">super()</code> до обращения к <code class="kw">this</code> — родитель должен сначала построить объект.</p>"#,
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
            r#"<p>Наследование — сильное утверждение: «это есть вид того». Его стоит беречь для настоящих отношений is-a. <code class="tp">Logger</code>, расширяющий <code class="tp">EventEmitter</code>, имеет смысл; <code class="tp">User</code>, расширяющий <code class="tp">Database</code>, — нет: это has-a, и композиция выражает его лучше.</p>"#,
            r#"<h3>Геттеры, сеттеры и статические члены</h3>"#,
            r#"<p>Геттер — метод, который читается как свойство; сеттер — метод, который выполняется при присваивании. Это естественное место для валидации и вычисляемых значений, и они сохраняют место вызова чистым.</p>"#,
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
            r#"<p>Статические члены принадлежат классу, а не экземплярам: <code class="tp">Bag.empty()</code> — фабрика, а <code class="tp">Math.max</code> — та же идея в стандартной библиотеке. Возврат <code class="kw">this</code> из мутирующих методов включает цепочки, которые хорошо читаются у билдеров и плохо — везде ещё.</p>"#,
            r#"<h3>this на практике</h3>"#,
            r#"<p><code class="kw">this</code> определяется во время вызова. Четыре правила покрывают почти всё: вызов метода привязывает объект, обычный вызов в строгом режиме привязывает <code class="kw">undefined</code>, <code class="kw">new</code> привязывает свежий экземпляр, а <code class="tp">call</code>/<code class="tp">apply</code>/<code class="tp">bind</code> привязывают явно. Стрелочные функции всё это пропускают и наследуют.</p>"#,
            r#"<pre><code>class Counter {
  count = 0;

  tick() { this.count += 1; }

  start() {
    setInterval(() =&gt; this.tick(), 1000);  // стрелка сохраняет this
  }
}
</code></pre>"#,
            r#"<p>Этот пример — самый частый реальный случай: метод, переданный как колбэк, теряет объект, если не обернуть его стрелкой, не привязать через bind или не определить как поле класса со стрелочным инициализатором. Сообщение об ошибке — «cannot read properties of undefined» — всегда одно и то же.</p>"#,
            r#"<h3>instanceof, toString и остальной протокол</h3>"#,
            r#"<p><code class="kw">instanceof</code> идёт по цепочке прототипов, поэтому экземпляр подкласса — ещё и экземпляр родителя. <code class="tp">toString</code> используется при преобразовании в строку и в шаблонных строках; <code class="tp">valueOf</code> — при числовом преобразовании. Реализовав их, объект ведёт себя как встроенный.</p>"#,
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
            r#"<h3>Композиция и фабрики</h3>"#,
            r#"<p>В большинстве случаев класс вообще не нужен. Фабричная функция, возвращающая объект с замыканиями, даёт приватность, композицию и отсутствие <code class="kw">this</code>, который можно потерять. Классы — правильный инструмент, когда нужно много экземпляров одной формы, проверки <code class="tp">instanceof</code> или интеграция с фреймворком, который их ожидает.</p>"#,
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
            r#"<p>Храм построен на делегировании, а не на объявлениях классов. Когда за сахаром видна цепочка прототипов, выбор между классом, фабрикой и простым объектом становится проектным решением, а не делом привычки — в этом и смысл всей главы.</p>"#,
        ],
    },
    Article {
        chapter_id: "oop",
        lang: "ko",
        title: "프로토타입의 신전: 클래스, this, 합성",
        paragraphs: &[
            r#"<p>JavaScript의 객체 시스템은 독특합니다. 기계 수준에는 클래스가 없고, 다른 객체에 위임하는 객체만 있어요. 2015년에 추가된 <code class="kw">class</code> 키워드는 그 메커니즘 위의 문법입니다. 즐거운 문법이지만 어쨌든 문법이죠. 그 아래의 프로토타입을 이해하면 <code class="kw">this</code>, 상속, <code class="tp">instanceof</code>가 마법이기를 그칩니다.</p>"#,
            r#"<h3>클래스가 아니라 프로토타입</h3>"#,
            r#"<p>모든 객체에는 다른 객체를 가리키는 내부 링크가 있습니다. 프로토타입이에요. 객체에 없는 속성을 읽으면 JavaScript가 링크를 따라가고, 그다음 링크를 따라가며 속성을 찾거나 <code class="kw">null</code>에 닿을 때까지 갑니다. 그 체인이 상속 시스템의 전부입니다.</p>"#,
            r#"<pre><code>const crab = { wave() { return "hello"; } };
const king = Object.create(crab);
king.crown = true;

console.log(king.wave());     // "hello" — 프로토타입에서 찾음
console.log(king.crown);      // true — 자신의 속성
console.log(Object.getPrototypeOf(king) === crab); // true
</code></pre>"#,
            r#"<p>이것은 복사가 아니라 위임입니다. 수천 개의 인스턴스가 메서드 객체 하나를 공유하므로, 프로토타입에 메서드를 추가하면 기존 인스턴스 모두에 영향을 줍니다. 강력하고, 오래 사는 프로세스에서는 가끔 놀라움이 됩니다.</p>"#,
            r#"<h3>클래스와 생성자</h3>"#,
            r#"<p>클래스 선언은 함수와 프로토타입 객체를 만들고 둘을 연결합니다. <code class="kw">new</code>는 객체를 만들고 프로토타입에 연결한 뒤, <code class="kw">this</code>를 새 객체에 묶어 생성자를 실행하고 그 객체를 반환해요.</p>"#,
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
            r#"<p>메서드는 인스턴스가 아니라 <code class="tp">Crab.prototype</code>에 있습니다. 그래서 <code class="tp">Object.keys(ferris)</code>에는 <code class="tp">name</code>만 보이고, 같은 데이터를 가진 두 인스턴스를 비교해도 <code class="kw">false</code>가 나와요. 직접 <code class="tp">equals</code>를 정의하지 않는 한 객체는 동일성으로 비교됩니다.</p>"#,
            r#"<h3>비공개 필드</h3>"#,
            r#"<p>오랫동안 프라이버시는 이름 관례였습니다. 밑줄은 '건드리지 마'를 뜻했죠. ES2022부터 샵이 그것을 진짜로 만듭니다. 필드는 클래스 본문 밖에서 접근할 수 없고, <code class="tp">JSON.stringify</code>도 볼 수 없어요.</p>"#,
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
            r#"<h3>상속과 super</h3>"#,
            r#"<p><code class="kw">extends</code>는 두 프로토타입을 연결하고 생성자 체인을 설정합니다. 서브클래스 생성자는 <code class="kw">this</code>를 만지기 전에 <code class="tp">super()</code>를 호출해야 해요. 부모가 먼저 객체를 만들어야 하니까요.</p>"#,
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
            r#"<p>상속은 강한 주장입니다. '이것은 저것의 한 종류다'라는 주장이죠. 진짜 is-a 관계에 아껴 쓰세요. <code class="tp">EventEmitter</code>를 확장하는 <code class="tp">Logger</code>는 말이 되지만, <code class="tp">Database</code>를 확장하는 <code class="tp">User</code>는 아닙니다. 그것은 has-a이고 합성이 더 잘 표현해요.</p>"#,
            r#"<h3>게터, 세터, 정적 멤버</h3>"#,
            r#"<p>게터는 속성처럼 읽히는 메서드이고, 세터는 대입 시 실행되는 메서드입니다. 검증과 계산된 값의 자연스러운 자리이고, 호출 지점을 깨끗하게 유지해요.</p>"#,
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
            r#"<p>정적 멤버는 인스턴스가 아니라 클래스에 속합니다. <code class="tp">Bag.empty()</code>는 팩토리이고, <code class="tp">Math.max</code>는 표준 라이브러리의 같은 아이디어예요. 변경 메서드에서 <code class="kw">this</code>를 반환하면 체이닝이 가능한데, 빌더에는 잘 읽히고 나머지에는 나쁘게 읽힙니다.</p>"#,
            r#"<h3>실전의 this</h3>"#,
            r#"<p><code class="kw">this</code>는 호출 시점에 정해집니다. 네 가지 규칙이 거의 전부를 덮어요. 메서드 호출은 객체를, 엄격 모드의 단독 호출은 <code class="kw">undefined</code>를, <code class="kw">new</code>는 새 인스턴스를, <code class="tp">call</code>/<code class="tp">apply</code>/<code class="tp">bind</code>는 명시적으로 묶습니다. 화살표 함수는 이 모든 것을 건너뛰고 상속해요.</p>"#,
            r#"<pre><code>class Counter {
  count = 0;

  tick() { this.count += 1; }

  start() {
    setInterval(() =&gt; this.tick(), 1000);  // 화살표가 this를 유지
  }
}
</code></pre>"#,
            r#"<p>이 예제가 가장 흔한 실무 사례입니다. 콜백으로 넘긴 메서드는 화살표로 감싸거나 bind하거나 화살표 초기화를 가진 클래스 필드로 정의하지 않으면 객체를 잃어요. 오류 메시지 — 'cannot read properties of undefined' — 는 언제나 같습니다.</p>"#,
            r#"<h3>instanceof, toString, 나머지 프로토콜</h3>"#,
            r#"<p><code class="kw">instanceof</code>는 프로토타입 체인을 따라가므로 서브클래스 인스턴스는 부모의 인스턴스이기도 합니다. <code class="tp">toString</code>은 문자열 변환과 템플릿 리터럴이, <code class="tp">valueOf</code>는 숫자 변환이 참조해요. 둘을 구현하면 객체가 내장 타입처럼 동작합니다.</p>"#,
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
            r#"<h3>합성과 팩토리</h3>"#,
            r#"<p>대개 클래스가 전혀 필요 없습니다. 클로저를 가진 객체를 돌려주는 팩토리 함수는 프라이버시와 합성을 주고, 잃어버릴 <code class="kw">this</code>도 없어요. 클래스는 같은 모양의 인스턴스가 많이 필요하거나, <code class="tp">instanceof</code> 검사가 필요하거나, 그것을 기대하는 프레임워크와 통합할 때 올바른 도구입니다.</p>"#,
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
            r#"<p>신전은 클래스 선언이 아니라 위임 위에 세워집니다. 설탕 뒤의 프로토타입 체인이 보이면 클래스, 팩토리, 평범한 객체 사이의 선택이 습관이 아니라 설계 결정이 됩니다. 이 장 전체의 요점이죠.</p>"#,
        ],
    },
];
