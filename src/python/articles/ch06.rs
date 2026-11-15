//! Chapter 6 — Temple of Classes (objects, inheritance, dunders, dataclasses).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "oop",
        lang: "en",
        title: "Temple of Classes: Objects, Inheritance and Dunder Protocols",
        paragraphs: &[
            r#"<p>Object-oriented programming gets oversold and undersold at the same time. It is not a religion, and it is not obsolete. It is one tool for one problem: keeping <i>state</i> and the <i>behaviour that belongs to that state</i> in the same place, so that a program can be read as a set of collaborating things instead of a pile of functions passing dictionaries around. Python's version of it is unusually light — no interfaces, no access modifiers, no constructors that must be named after the class.</p>"#,
            r#"<h3>A class is a blueprint; an object is a thing</h3>"#,
            r#"<p>The <code class="kw">class</code> statement executes like any other statement: it builds a class object and binds it to a name. Calling the class creates an instance. Attributes defined in the class body belong to the class and are shared; attributes assigned through <code class="kw">self</code> belong to the individual instance.</p>"#,
            r#"<pre><code>class Crab:
    species = "crab"            # class attribute, shared

    def __init__(self, name):
        self.name = name        # instance attribute

a = Crab("Ferris")
b = Crab("Pinchy")
print(a.species, b.species)     # crab crab
print(a.name, b.name)           # Ferris Pinchy
</code></pre>"#,
            r#"<p>Attribute lookup goes instance first, then the class, then the base classes. That order explains a classic bug: <code class="tp">self.items = []</code> in <code class="tp">__init__</code> gives every instance its own list, while <code class="tp">items = []</code> in the class body gives them all the same one. If a mutable attribute is meant to be per-object, it must be created inside <code class="tp">__init__</code>.</p>"#,
            r#"<h3>__init__ and self</h3>"#,
            r#"<p><code class="tp">__init__</code> is an initialiser, not a constructor: the object already exists when it runs, and its job is to put it into a valid state. <code class="kw">self</code> is the instance, passed automatically as the first argument. The name is only a convention — but an extremely strong one, and deviating from it makes your code harder for every other Python programmer to read.</p>"#,
            r#"<pre><code>class Bag:
    def __init__(self, items=None):
        self.items = list(items) if items else []

    def add(self, item):
        self.items.append(item)
        return self

bag = Bag(["rope"]).add("torch")
print(bag.items)                # ['rope', 'torch']
</code></pre>"#,
            r#"<p>Notice the <code class="tp">None</code> default and the defensive <code class="tp">list(items)</code>: the first avoids the mutable-default trap, the second prevents the caller's list from being aliased into the object. Returning <code class="kw">self</code> from <code class="tp">add</code> enables method chaining, which is pleasant for builders and confusing when overused.</p>"#,
            r#"<h3>Three flavours of method</h3>"#,
            r#"<p>An <b>instance method</b> receives <code class="kw">self</code> and works with one object. A <b>class method</b> receives the class (<code class="kw">cls</code>) and is typically used as an alternative constructor. A <b>static method</b> receives neither and is just a function namespaced inside the class — useful for helpers that logically belong to the type but need no state.</p>"#,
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
            r#"<h3>Inheritance and super()</h3>"#,
            r#"<p>Inheritance expresses an <i>is-a</i> relationship: a <code class="tp">KingCrab</code> is a <code class="tp">Crab</code>, so it may reuse and override its behaviour. <code class="tp">super()</code> calls the next implementation in the method resolution order, which is how a subclass extends rather than replaces its parent's initialiser.</p>"#,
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
            r#"<p>Python supports multiple inheritance, and the MRO (C3 linearisation) decides which parent wins when several define the same name. In practice, deep hierarchies and diamond diagrams cost more in confusion than they save in duplication. The usual advice is to prefer <b>composition</b>: give an object the collaborator it needs instead of inheriting from it. «Has-a» ages better than «is-a».</p>"#,
            r#"<h3>Dunder methods: the protocols behind the syntax</h3>"#,
            r#"<p>Double-underscore methods are not magic. They are the hooks that built-in syntax and functions call: <code class="tp">print()</code> calls <code class="tp">__str__</code>, <code class="tp">len()</code> calls <code class="tp">__len__</code>, <code class="tp">==</code> calls <code class="tp">__eq__</code>, <code class="tp">[]</code> calls <code class="tp">__getitem__</code>, <code class="tp">for</code> calls <code class="tp">__iter__</code>. Implementing a few of them makes your object feel like a native type.</p>"#,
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
            r#"<p><code class="tp">__str__</code> and <code class="tp">__repr__</code> are often confused. <code class="tp">__str__</code> is the human-friendly face used by <code class="tp">print()</code>; <code class="tp">__repr__</code> is the unambiguous, ideally reconstructable form used by the debugger and by containers. If you implement only one, implement <code class="tp">__repr__</code> — the default <code class="tp">__str__</code> falls back to it.</p>"#,
            r#"<h3>Properties: attributes with a brain</h3>"#,
            r#"<p>A property lets an attribute read like data while running code behind the scenes. That is how you add validation later without changing every call site from <code class="tp">obj.x</code> to <code class="tp">obj.get_x()</code>. The getter is decorated with <code class="tp">@property</code>, the setter with <code class="tp">@x.setter</code>.</p>"#,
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
            r#"<p>The single leading underscore is a promise, not enforcement: it tells other programmers «this is internal». Python has no private fields, and that is deliberate — the language trusts conventions and documentation over locked doors. Use properties when you need behaviour; do not wrap every field in one «just in case», because a property is code and code has a cost.</p>"#,
            r#"<h3>Dataclasses: the boilerplate you no longer write</h3>"#,
            r#"<p>For classes that mostly hold data, <code class="tp">@dataclass</code> generates <code class="tp">__init__</code>, <code class="tp">__repr__</code> and <code class="tp">__eq__</code> from the annotations. Add <code class="tp">frozen=True</code> and instances become immutable and hashable; add <code class="tp">order=True</code> and comparison operators appear.</p>"#,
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
            r#"<p>Note <code class="tp">field(default_factory=list)</code>: dataclasses forbid a mutable default for the same reason functions do, and the factory is the sanctioned way to give each instance a fresh list. This is the same lesson as chapter four, arriving in a new costume.</p>"#,
            r#"<p>The healthiest way to use classes is to keep them small and named after things in the problem domain — <code class="tp">Crab</code>, <code class="tp">Bag</code>, <code class="tp">Spellbook</code> — not after patterns. If a class has fifteen methods and no single responsibility you can state in one sentence, it is probably three classes wearing a trench coat. And if it has one method and no state, it should have been a function.</p>"#,
        ],
    },
    Article {
        chapter_id: "oop",
        lang: "ru",
        title: "Храм классов: объекты, наследование и dunder-протоколы",
        paragraphs: &[
            r#"<p>Объектно-ориентированное программирование одновременно переоценивают и недооценивают. Это не религия и не устаревшая практика. Это один инструмент для одной задачи: держать <i>состояние</i> и <i>поведение, принадлежащее этому состоянию</i>, в одном месте, чтобы программу можно было читать как набор сотрудничающих вещей, а не как кучу функций, передающих друг другу словари. Версия этого в Python необычно лёгкая: нет интерфейсов, нет модификаторов доступа, нет конструкторов, которые обязаны называться как класс.</p>"#,
            r#"<h3>Класс — чертёж; объект — вещь</h3>"#,
            r#"<p>Инструкция <code class="kw">class</code> выполняется как любая другая: строит объект-класс и связывает его с именем. Вызов класса создаёт экземпляр. Атрибуты, определённые в теле класса, принадлежат классу и разделяются; атрибуты, присвоенные через <code class="kw">self</code>, принадлежат конкретному экземпляру.</p>"#,
            r#"<pre><code>class Crab:
    species = "crab"            # атрибут класса, общий

    def __init__(self, name):
        self.name = name        # атрибут экземпляра

a = Crab("Ferris")
b = Crab("Pinchy")
print(a.species, b.species)     # crab crab
print(a.name, b.name)           # Ferris Pinchy
</code></pre>"#,
            r#"<p>Поиск атрибута идёт сначала в экземпляре, потом в классе, потом в базовых классах. Этот порядок объясняет классический баг: <code class="tp">self.items = []</code> в <code class="tp">__init__</code> даёт каждому экземпляру свой список, а <code class="tp">items = []</code> в теле класса даёт всем один и тот же. Если изменяемый атрибут должен быть своим у каждого объекта, его надо создавать внутри <code class="tp">__init__</code>.</p>"#,
            r#"<h3>__init__ и self</h3>"#,
            r#"<p><code class="tp">__init__</code> — инициализатор, а не конструктор: объект уже существует, когда он выполняется, и его работа — привести объект в корректное состояние. <code class="kw">self</code> — это экземпляр, автоматически переданный первым аргументом. Имя лишь соглашение, но соглашение крайне сильное: отклонение от него делает код труднее для любого другого питониста.</p>"#,
            r#"<pre><code>class Bag:
    def __init__(self, items=None):
        self.items = list(items) if items else []

    def add(self, item):
        self.items.append(item)
        return self

bag = Bag(["rope"]).add("torch")
print(bag.items)                # ['rope', 'torch']
</code></pre>"#,
            r#"<p>Обрати внимание на значение по умолчанию <code class="tp">None</code> и защитный <code class="tp">list(items)</code>: первое обходит ловушку изменяемого значения по умолчанию, второе не даёт списку вызывающего стать псевдонимом внутри объекта. Возврат <code class="kw">self</code> из <code class="tp">add</code> включает цепочку вызовов — приятно для билдеров и путано при злоупотреблении.</p>"#,
            r#"<h3>Три вкуса методов</h3>"#,
            r#"<p><b>Метод экземпляра</b> получает <code class="kw">self</code> и работает с одним объектом. <b>Метод класса</b> получает класс (<code class="kw">cls</code>) и обычно служит альтернативным конструктором. <b>Статический метод</b> не получает ни того ни другого и является просто функцией в пространстве имён класса — полезно для помощников, которые логически принадлежат типу, но состояния не требуют.</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self, name):
        self.name = name

    def wave(self):                     # метод экземпляра
        return f"{self.name} waves"

    @classmethod
    def from_text(cls, text):           # альтернативный конструктор
        return cls(text.strip().title())

    @staticmethod
    def is_valid(name):                 # обычный помощник
        return bool(name)

print(Crab.from_text("  ferris ").name)   # Ferris
print(Crab.is_valid(""))                  # False
</code></pre>"#,
            r#"<h3>Наследование и super()</h3>"#,
            r#"<p>Наследование выражает отношение <i>is-a</i>: <code class="tp">KingCrab</code> является <code class="tp">Crab</code>, поэтому может переиспользовать и переопределять его поведение. <code class="tp">super()</code> вызывает следующую реализацию в порядке разрешения методов — так подкласс расширяет инициализатор родителя, а не заменяет его целиком.</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self, name):
        self.name = name

    def greet(self):
        return f"hi, {self.name}"

class KingCrab(Crab):
    def __init__(self, name, crown=True):
        super().__init__(name)          # настройка родителя
        self.crown = crown

    def greet(self):
        return super().greet() + " 👑"

print(KingCrab("Ferris").greet())        # hi, Ferris 👑
</code></pre>"#,
            r#"<p>Python поддерживает множественное наследование, и MRO (линеаризация C3) решает, какой родитель победит, когда несколько определяют одно имя. На практике глубокие иерархии и ромбовидные схемы стоят больше путаницы, чем экономят дублирования. Обычный совет — предпочитать <b>композицию</b>: дать объекту нужного сотрудника вместо наследования от него. «Has-a» стареет лучше, чем «is-a».</p>"#,
            r#"<h3>Dunder-методы: протоколы за синтаксисом</h3>"#,
            r#"<p>Методы с двойными подчёркиваниями — не магия. Это крючки, которые вызывают встроенный синтаксис и функции: <code class="tp">print()</code> вызывает <code class="tp">__str__</code>, <code class="tp">len()</code> — <code class="tp">__len__</code>, <code class="tp">==</code> — <code class="tp">__eq__</code>, <code class="tp">[]</code> — <code class="tp">__getitem__</code>, <code class="kw">for</code> — <code class="tp">__iter__</code>. Реализовав несколько из них, ты делаешь объект похожим на встроенный тип.</p>"#,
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
            r#"<p><code class="tp">__str__</code> и <code class="tp">__repr__</code> часто путают. <code class="tp">__str__</code> — дружелюбное лицо для человека, его использует <code class="tp">print()</code>; <code class="tp">__repr__</code> — однозначная, в идеале воспроизводимая форма для отладчика и контейнеров. Если реализуешь только один — реализуй <code class="tp">__repr__</code>: <code class="tp">__str__</code> по умолчанию на него опирается.</p>"#,
            r#"<h3>Свойства: атрибуты с мозгами</h3>"#,
            r#"<p>Свойство позволяет атрибуту читаться как данные, а за кулисами выполнять код. Так можно добавить валидацию позже, не меняя все места вызова с <code class="tp">obj.x</code> на <code class="tp">obj.get_x()</code>. Геттер декорируется <code class="tp">@property</code>, сеттер — <code class="tp">@x.setter</code>.</p>"#,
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
            r#"<p>Одно ведущее подчёркивание — обещание, а не принуждение: оно говорит другим программистам «это внутреннее». Приватных полей в Python нет, и это осознанно: язык доверяет соглашениям и документации больше, чем запертым дверям. Используй свойства, когда нужно поведение; не оборачивай каждое поле «на всякий случай», потому что свойство — это код, а код имеет цену.</p>"#,
            r#"<h3>Датаклассы: шаблонный код, который больше не пишешь</h3>"#,
            r#"<p>Для классов, которые в основном хранят данные, <code class="tp">@dataclass</code> генерирует <code class="tp">__init__</code>, <code class="tp">__repr__</code> и <code class="tp">__eq__</code> из аннотаций. Добавь <code class="tp">frozen=True</code> — экземпляры станут неизменяемыми и хешируемыми; добавь <code class="tp">order=True</code> — появятся операторы сравнения.</p>"#,
            r#"<pre><code>from dataclasses import dataclass, field

@dataclass
class Crab:
    name: str
    energy: int = 100
    spells: list = field(default_factory=list)

a = Crab("Ferris")
b = Crab("Ferris")
print(a)                 # Crab(name='Ferris', energy=100, spells=[])
print(a == b)            # True — сравнение по значению
</code></pre>"#,
            r#"<p>Обрати внимание на <code class="tp">field(default_factory=list)</code>: датаклассы запрещают изменяемое значение по умолчанию по той же причине, что и функции, а фабрика — разрешённый способ дать каждому экземпляру свежий список. Тот же урок из четвёртой главы в новом костюме.</p>"#,
            r#"<p>Самый здоровый способ использовать классы — держать их маленькими и называть по вещам из предметной области: <code class="tp">Crab</code>, <code class="tp">Bag</code>, <code class="tp">Spellbook</code>, — а не по паттернам. Если у класса пятнадцать методов и нет одной ответственности, которую можно описать одним предложением, это, скорее всего, три класса в плаще. А если у него один метод и нет состояния, это должна была быть функция.</p>"#,
        ],
    },
    Article {
        chapter_id: "oop",
        lang: "ko",
        title: "클래스의 신전: 객체, 상속, 던더 프로토콜",
        paragraphs: &[
            r#"<p>객체 지향 프로그래밍은 동시에 과대평가되고 과소평가됩니다. 종교도 아니고 낡은 유물도 아닙니다. 하나의 문제를 위한 하나의 도구입니다. <i>상태</i>와 <i>그 상태에 속한 행동</i>을 같은 자리에 두어, 프로그램을 딕셔너리만 주고받는 함수 더미가 아니라 협력하는 사물들의 모음으로 읽히게 하는 것이죠. Python의 버전은 유난히 가볍습니다. 인터페이스도, 접근 제어자도, 클래스 이름을 따라야 하는 생성자도 없습니다.</p>"#,
            r#"<h3>클래스는 설계도, 객체는 사물</h3>"#,
            r#"<p><code class="kw">class</code> 문은 다른 문장처럼 실행됩니다. 클래스 객체를 만들어 이름에 묶습니다. 클래스를 호출하면 인스턴스가 생깁니다. 클래스 본문에 정의한 속성은 클래스에 속해 공유되고, <code class="kw">self</code>를 통해 대입한 속성은 개별 인스턴스에 속합니다.</p>"#,
            r#"<pre><code>class Crab:
    species = "crab"            # 클래스 속성, 공유

    def __init__(self, name):
        self.name = name        # 인스턴스 속성

a = Crab("Ferris")
b = Crab("Pinchy")
print(a.species, b.species)     # crab crab
print(a.name, b.name)           # Ferris Pinchy
</code></pre>"#,
            r#"<p>속성 조회는 인스턴스, 클래스, 기반 클래스 순서로 갑니다. 이 순서가 고전적인 버그를 설명합니다. <code class="tp">__init__</code> 안의 <code class="tp">self.items = []</code>는 인스턴스마다 자기 리스트를 주지만, 클래스 본문의 <code class="tp">items = []</code>는 모두에게 같은 리스트를 줍니다. 변경 가능한 속성이 객체마다 따로여야 한다면 <code class="tp">__init__</code> 안에서 만들어야 합니다.</p>"#,
            r#"<h3>__init__과 self</h3>"#,
            r#"<p><code class="tp">__init__</code>은 생성자가 아니라 초기화 메서드입니다. 실행될 때 객체는 이미 존재하고, 이 메서드의 일은 객체를 유효한 상태로 만드는 것입니다. <code class="kw">self</code>는 인스턴스이고 첫 인자로 자동 전달됩니다. 이름은 관례일 뿐이지만 매우 강한 관례이고, 벗어나면 다른 모든 Python 프로그래머가 코드를 읽기 어려워집니다.</p>"#,
            r#"<pre><code>class Bag:
    def __init__(self, items=None):
        self.items = list(items) if items else []

    def add(self, item):
        self.items.append(item)
        return self

bag = Bag(["rope"]).add("torch")
print(bag.items)                # ['rope', 'torch']
</code></pre>"#,
            r#"<p><code class="tp">None</code> 기본값과 방어적인 <code class="tp">list(items)</code>를 보세요. 첫 번째는 변경 가능한 기본값 함정을 피하고, 두 번째는 호출자의 리스트가 객체 안으로 별칭처럼 들어오는 것을 막습니다. <code class="tp">add</code>가 <code class="kw">self</code>를 돌려주면 메서드 연쇄가 가능해집니다. 빌더에는 즐겁고 남용하면 혼란스럽습니다.</p>"#,
            r#"<h3>세 가지 맛의 메서드</h3>"#,
            r#"<p><b>인스턴스 메서드</b>는 <code class="kw">self</code>를 받아 한 객체와 일합니다. <b>클래스 메서드</b>는 클래스(<code class="kw">cls</code>)를 받고 대개 대체 생성자로 쓰입니다. <b>정적 메서드</b>는 둘 다 받지 않고 클래스 이름공간 안에 든 평범한 함수입니다. 타입에 논리적으로 속하지만 상태가 필요 없는 도우미에 유용합니다.</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self, name):
        self.name = name

    def wave(self):                     # 인스턴스 메서드
        return f"{self.name} waves"

    @classmethod
    def from_text(cls, text):           # 대체 생성자
        return cls(text.strip().title())

    @staticmethod
    def is_valid(name):                 # 평범한 도우미
        return bool(name)

print(Crab.from_text("  ferris ").name)   # Ferris
print(Crab.is_valid(""))                  # False
</code></pre>"#,
            r#"<h3>상속과 super()</h3>"#,
            r#"<p>상속은 <i>is-a</i> 관계를 표현합니다. <code class="tp">KingCrab</code>은 <code class="tp">Crab</code>이므로 그 행동을 재사용하고 재정의할 수 있습니다. <code class="tp">super()</code>는 메서드 해석 순서에서 다음 구현을 호출합니다. 서브클래스가 부모의 초기화를 대체하지 않고 확장하는 방법이죠.</p>"#,
            r#"<pre><code>class Crab:
    def __init__(self, name):
        self.name = name

    def greet(self):
        return f"hi, {self.name}"

class KingCrab(Crab):
    def __init__(self, name, crown=True):
        super().__init__(name)          # 부모의 설정 실행
        self.crown = crown

    def greet(self):
        return super().greet() + " 👑"

print(KingCrab("Ferris").greet())        # hi, Ferris 👑
</code></pre>"#,
            r#"<p>Python은 다중 상속을 지원하고, MRO(C3 선형화)가 여러 부모가 같은 이름을 정의할 때 누가 이기는지 정합니다. 실무에서는 깊은 계층과 다이아몬드 도형이 중복을 아끼는 것보다 혼란을 더 많이 만듭니다. 흔한 조언은 <b>합성</b>을 선호하라는 것입니다. 상속받는 대신 필요한 협력자를 객체에 넣어 주세요. 'Has-a'가 'is-a'보다 오래갑니다.</p>"#,
            r#"<h3>던더 메서드: 문법 뒤의 프로토콜</h3>"#,
            r#"<p>이중 밑줄 메서드는 마법이 아닙니다. 내장 문법과 함수가 부르는 고리입니다. <code class="tp">print()</code>는 <code class="tp">__str__</code>, <code class="tp">len()</code>은 <code class="tp">__len__</code>, <code class="tp">==</code>는 <code class="tp">__eq__</code>, <code class="tp">[]</code>는 <code class="tp">__getitem__</code>, <code class="kw">for</code>는 <code class="tp">__iter__</code>를 부릅니다. 몇 개만 구현해도 객체가 내장 타입처럼 느껴집니다.</p>"#,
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
            r#"<p><code class="tp">__str__</code>과 <code class="tp">__repr__</code>은 자주 혼동됩니다. <code class="tp">__str__</code>은 사람에게 친절한 얼굴로 <code class="tp">print()</code>가 씁니다. <code class="tp">__repr__</code>은 모호하지 않고 가능하면 재구성 가능한 형태로 디버거와 컨테이너가 씁니다. 하나만 구현한다면 <code class="tp">__repr__</code>을 구현하세요. 기본 <code class="tp">__str__</code>이 그것을 따릅니다.</p>"#,
            r#"<h3>프로퍼티: 두뇌가 달린 속성</h3>"#,
            r#"<p>프로퍼티는 속성이 데이터처럼 읽히면서 뒤에서 코드를 실행하게 합니다. 나중에 모든 호출 지점을 <code class="tp">obj.x</code>에서 <code class="tp">obj.get_x()</code>로 바꾸지 않고도 검증을 추가할 수 있는 방법입니다. 게터에 <code class="tp">@property</code>, 세터에 <code class="tp">@x.setter</code>를 붙입니다.</p>"#,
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
            r#"<p>앞의 밑줄 하나는 강제가 아니라 약속입니다. 다른 프로그래머에게 '이건 내부용'이라고 말하는 것이죠. Python에는 비공개 필드가 없고, 그것은 의도된 선택입니다. 언어는 잠긴 문보다 관례와 문서를 신뢰합니다. 행동이 필요할 때 프로퍼티를 쓰고, '혹시 몰라서' 모든 필드를 감싸지는 마세요. 프로퍼티는 코드이고 코드에는 비용이 있습니다.</p>"#,
            r#"<h3>데이터클래스: 더 이상 쓰지 않는 상용구</h3>"#,
            r#"<p>주로 데이터를 담는 클래스에는 <code class="tp">@dataclass</code>가 애너테이션에서 <code class="tp">__init__</code>, <code class="tp">__repr__</code>, <code class="tp">__eq__</code>를 생성합니다. <code class="tp">frozen=True</code>를 더하면 인스턴스가 불변이고 해시 가능해지며, <code class="tp">order=True</code>를 더하면 비교 연산자가 생깁니다.</p>"#,
            r#"<pre><code>from dataclasses import dataclass, field

@dataclass
class Crab:
    name: str
    energy: int = 100
    spells: list = field(default_factory=list)

a = Crab("Ferris")
b = Crab("Ferris")
print(a)                 # Crab(name='Ferris', energy=100, spells=[])
print(a == b)            # True — 값으로 비교
</code></pre>"#,
            r#"<p><code class="tp">field(default_factory=list)</code>에 주목하세요. 데이터클래스는 함수와 같은 이유로 변경 가능한 기본값을 금지하고, 팩토리가 각 인스턴스에 새 리스트를 주는 공인된 방법입니다. 4장의 같은 교훈이 새 옷을 입고 돌아온 셈입니다.</p>"#,
            r#"<p>클래스를 가장 건강하게 쓰는 방법은 작게 유지하고 문제 영역의 사물 이름을 붙이는 것입니다. <code class="tp">Crab</code>, <code class="tp">Bag</code>, <code class="tp">Spellbook</code>처럼요. 패턴 이름이 아니라요. 메서드가 열다섯 개인데 한 문장으로 설명할 단일 책임이 없다면, 그것은 아마 트렌치코트를 입은 클래스 세 개입니다. 메서드 하나에 상태가 없다면 함수였어야 합니다.</p>"#,
        ],
    },
];
