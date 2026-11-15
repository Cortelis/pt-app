//! Chapter 3 — The Slice Satchel (slices, maps, strings).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "collections",
        lang: "en",
        title: "The Slice Satchel: Arrays, Slices and Maps",
        paragraphs: &[
            r#"<p>Go gives you three containers worth knowing: arrays (fixed size, rarely used directly), slices (the workhorse) and maps (keyed lookup). Understanding the slice header — a pointer, a length and a capacity — is the single most useful piece of knowledge in this chapter, because it explains copying, aliasing and the cost of <code class="tp">append</code>.</p>"#,
            r#"<h3>Arrays are values, slices are views</h3>"#,
            r#"<p>An array has a fixed length that is part of its type. Assigning an array copies every element. A slice is a small header pointing at an underlying array, so assigning a slice copies the header, not the data.</p>"#,
            r#"<pre><code>var a [3]int = [3]int{1, 2, 3}
b := a                  // a full copy
b[0] = 99
fmt.Println(a[0])       // 1

s := []int{1, 2, 3}
t := s                  // same backing array
t[0] = 99
fmt.Println(s[0])       // 99
</code></pre>"#,
            r#"<p>This is the first place where Go's value semantics surprise people coming from reference-based languages. A slice behaves like a reference because it contains a pointer, but the header itself is copied.</p>"#,
            r#"<h3>Length and capacity</h3>"#,
            r#"<p><code class="tp">len</code> is how many elements you can read. <code class="tp">cap</code> is how many fit before the runtime must allocate a new array. Slicing can only extend up to capacity, which is why <code class="tp">s[:cap(s)]</code> is legal and <code class="tp">s[:cap(s)+1]</code> panics.</p>"#,
            r#"<pre><code>s := make([]int, 2, 5)
fmt.Println(len(s), cap(s))   // 2 5

s = s[:4]                     // legal: within capacity
fmt.Println(len(s), cap(s))   // 4 5

// s = s[:6]                  // panic: beyond capacity
</code></pre>"#,
            r#"<p>Preallocating with <code class="tp">make([]T, 0, n)</code> is the standard optimisation when you know how many items are coming: it turns many reallocations into one allocation.</p>"#,
            r#"<h3>append and the reallocation rule</h3>"#,
            r#"<p><code class="tp">append</code> returns a new header. If capacity allows, it writes into the existing array; otherwise it allocates a bigger one and copies. Forgetting to assign the result is a classic bug that the compiler cannot catch.</p>"#,
            r#"<pre><code>nums := []int{1, 2}
nums = append(nums, 3)     // correct
fmt.Println(nums)          // [1 2 3]

append(nums, 4)            // compiles, result discarded
fmt.Println(nums)          // still [1 2 3]
</code></pre>"#,
            r#"<p>Because the backing array may be shared, appending to a sub-slice can overwrite data that another slice still sees. When that matters, copy explicitly with the builtin <code class="tp">copy</code> or a fresh <code class="tp">make</code>.</p>"#,
            r#"<pre><code>base := []int{1, 2, 3, 4}
head := base[:2]
tail := append(head, 99)      // may overwrite base[2]

fmt.Println(base)             // [1 2 99 4] — surprising!
</code></pre>"#,
            r#"<h3>Maps and the comma-ok idiom</h3>"#,
            r#"<p>A map is a hash table with typed keys and values. Reading a missing key returns the zero value, so the two-result form is how you tell «absent» from «present but zero».</p>"#,
            r#"<pre><code>bag := map[string]int{"coins": 10}

fmt.Println(bag["gems"])         // 0 — missing

v, ok := bag["gems"]
fmt.Println(v, ok)               // 0 false

if _, ok := bag["coins"]; ok {
    fmt.Println("has coins")
}
</code></pre>"#,
            r#"<p>Maps must be created before writing; a nil map panics on assignment but reads fine. Iteration order is randomised deliberately, so sorting keys is the only way to get a stable order.</p>"#,
            r#"<pre><code>keys := make([]string, 0, len(bag))
for k := range bag {
    keys = append(keys, k)
}
sort.Strings(keys)
for _, k := range keys {
    fmt.Println(k, bag[k])
}
</code></pre>"#,
            r#"<h3>Deleting and copying</h3>"#,
            r#"<p><code class="tp">delete</code> removes a key and does nothing if the key is absent. <code class="tp">copy</code> duplicates elements between slices and returns how many were copied — the minimum of the two lengths.</p>"#,
            r#"<pre><code>delete(bag, "coins")
fmt.Println(len(bag))          // 0

dst := make([]int, 2)
n := copy(dst, []int{1, 2, 3})
fmt.Println(n, dst)            // 2 [1 2]
</code></pre>"#,
            r#"<p>To remove an element from a slice, append the two halves: <code class="tp">s = append(s[:i], s[i+1:]...)</code>. It shifts the tail and leaves the last slot duplicated in the backing array — harmless, but worth knowing when the elements are large.</p>"#,
            r#"<h3>Sorting and text</h3>"#,
            r#"<p>The <code class="tp">sort</code> package sorts in place. <code class="tp">sort.Ints</code> and <code class="tp">sort.Strings</code> cover the common cases; <code class="tp">sort.Slice</code> takes a less function for everything else.</p>"#,
            r#"<pre><code>nums := []int{3, 1, 2}
sort.Ints(nums)                 // [1 2 3]

people := []string{"Ferris", "Bo"}
sort.Slice(people, func(i, j int) bool {
    return len(people[i]) &lt; len(people[j])
})
</code></pre>"#,
            r#"<p>The <code class="tp">strings</code> and <code class="tp">strconv</code> packages do most text work: <code class="tp">Split</code>, <code class="tp">Join</code>, <code class="tp">Contains</code>, <code class="tp">TrimSpace</code>, <code class="tp">Atoi</code>, <code class="tp">Itoa</code>, <code class="tp">ParseFloat</code>. Each conversion that can fail returns an error, and ignoring it is a decision the compiler will not make for you.</p>"#,
            r#"<pre><code>parts := strings.Split("fire,ice", ",")
fmt.Println(strings.Join(parts, " + "))

n, err := strconv.Atoi("42")
if err != nil {
    fmt.Println("not a number")
}
fmt.Println(n + 1)
</code></pre>"#,
            r#"<p>The satchel is organised: arrays for fixed records, slices for sequences, maps for lookup, and the standard library for the rest. Choose by operation — append at the end, index by key, deduplicate with a map — and the code documents itself.</p>"#,
        ],
    },
    Article {
        chapter_id: "collections",
        lang: "ru",
        title: "Сумка со срезами: массивы, срезы и словари",
        paragraphs: &[
            r#"<p>Go даёт три контейнера, которые стоит знать: массивы (фиксированный размер, напрямую редко используются), срезы (рабочая лошадка) и словари (доступ по ключу). Понимание заголовка среза — указатель, длина и ёмкость — самое полезное знание этой главы, потому что оно объясняет копирование, псевдонимы и стоимость <code class="tp">append</code>.</p>"#,
            r#"<h3>Массивы — значения, срезы — представления</h3>"#,
            r#"<p>У массива фиксированная длина, входящая в тип. Присваивание массива копирует каждый элемент. Срез — маленький заголовок, указывающий на базовый массив, поэтому присваивание среза копирует заголовок, а не данные.</p>"#,
            r#"<pre><code>var a [3]int = [3]int{1, 2, 3}
b := a                  // полная копия
b[0] = 99
fmt.Println(a[0])       // 1

s := []int{1, 2, 3}
t := s                  // тот же базовый массив
t[0] = 99
fmt.Println(s[0])       // 99
</code></pre>"#,
            r#"<p>Это первое место, где семантика значений Go удивляет людей из языков со ссылками. Срез ведёт себя как ссылка, потому что содержит указатель, но сам заголовок копируется.</p>"#,
            r#"<h3>Длина и ёмкость</h3>"#,
            r#"<p><code class="tp">len</code> — сколько элементов можно прочитать. <code class="tp">cap</code> — сколько помещается до того, как рантайм выделит новый массив. Срез можно расширять только до ёмкости, поэтому <code class="tp">s[:cap(s)]</code> легально, а <code class="tp">s[:cap(s)+1]</code> паникует.</p>"#,
            r#"<pre><code>s := make([]int, 2, 5)
fmt.Println(len(s), cap(s))   // 2 5

s = s[:4]                     // легально: в пределах ёмкости
fmt.Println(len(s), cap(s))   // 4 5

// s = s[:6]                  // паника: за пределами ёмкости
</code></pre>"#,
            r#"<p>Предвыделение через <code class="tp">make([]T, 0, n)</code> — стандартная оптимизация, когда известно, сколько элементов будет: она превращает множество перевыделений в одно.</p>"#,
            r#"<h3>append и правило перевыделения</h3>"#,
            r#"<p><code class="tp">append</code> возвращает новый заголовок. Если ёмкость позволяет, он пишет в существующий массив; иначе выделяет больший и копирует. Забыть присвоить результат — классический баг, который компилятор не поймает.</p>"#,
            r#"<pre><code>nums := []int{1, 2}
nums = append(nums, 3)     // правильно
fmt.Println(nums)          // [1 2 3]

append(nums, 4)            // компилируется, результат отброшен
fmt.Println(nums)          // по-прежнему [1 2 3]
</code></pre>"#,
            r#"<p>Поскольку базовый массив может быть общим, append в подсрез может перезаписать данные, которые видит другой срез. Когда это важно, копируй явно через <code class="tp">copy</code> или новый <code class="tp">make</code>.</p>"#,
            r#"<pre><code>base := []int{1, 2, 3, 4}
head := base[:2]
tail := append(head, 99)      // может перезаписать base[2]

fmt.Println(base)             // [1 2 99 4] — сюрприз!
</code></pre>"#,
            r#"<h3>Словари и идиома comma-ok</h3>"#,
            r#"<p>Словарь — хеш-таблица с типизированными ключами и значениями. Чтение отсутствующего ключа даёт нулевое значение, поэтому форма с двумя результатами и отличает «нет» от «есть, но ноль».</p>"#,
            r#"<pre><code>bag := map[string]int{"coins": 10}

fmt.Println(bag["gems"])         // 0 — нет ключа

v, ok := bag["gems"]
fmt.Println(v, ok)               // 0 false

if _, ok := bag["coins"]; ok {
    fmt.Println("has coins")
}
</code></pre>"#,
            r#"<p>Словари нужно создавать до записи; nil-словарь паникует при присваивании, но читается нормально. Порядок обхода намеренно случайный, поэтому сортировка ключей — единственный способ получить стабильный порядок.</p>"#,
            r#"<pre><code>keys := make([]string, 0, len(bag))
for k := range bag {
    keys = append(keys, k)
}
sort.Strings(keys)
for _, k := range keys {
    fmt.Println(k, bag[k])
}
</code></pre>"#,
            r#"<h3>Удаление и копирование</h3>"#,
            r#"<p><code class="tp">delete</code> удаляет ключ и ничего не делает, если ключа нет. <code class="tp">copy</code> дублирует элементы между срезами и возвращает, сколько скопировано — минимум из двух длин.</p>"#,
            r#"<pre><code>delete(bag, "coins")
fmt.Println(len(bag))          // 0

dst := make([]int, 2)
n := copy(dst, []int{1, 2, 3})
fmt.Println(n, dst)            // 2 [1 2]
</code></pre>"#,
            r#"<p>Чтобы удалить элемент из среза, сложи две половины: <code class="tp">s = append(s[:i], s[i+1:]...)</code>. Это сдвигает хвост и оставляет последний слот продублированным в базовом массиве — безвредно, но полезно знать, когда элементы большие.</p>"#,
            r#"<h3>Сортировка и текст</h3>"#,
            r#"<p>Пакет <code class="tp">sort</code> сортирует на месте. <code class="tp">sort.Ints</code> и <code class="tp">sort.Strings</code> покрывают частые случаи; <code class="tp">sort.Slice</code> принимает функцию less для всего остального.</p>"#,
            r#"<pre><code>nums := []int{3, 1, 2}
sort.Ints(nums)                 // [1 2 3]

people := []string{"Ferris", "Bo"}
sort.Slice(people, func(i, j int) bool {
    return len(people[i]) &lt; len(people[j])
})
</code></pre>"#,
            r#"<p>Пакеты <code class="tp">strings</code> и <code class="tp">strconv</code> делают большую часть работы с текстом: <code class="tp">Split</code>, <code class="tp">Join</code>, <code class="tp">Contains</code>, <code class="tp">TrimSpace</code>, <code class="tp">Atoi</code>, <code class="tp">Itoa</code>, <code class="tp">ParseFloat</code>. Каждое преобразование, которое может упасть, возвращает ошибку, и игнорировать её — решение, которое компилятор за тебя не примет.</p>"#,
            r#"<pre><code>parts := strings.Split("fire,ice", ",")
fmt.Println(strings.Join(parts, " + "))

n, err := strconv.Atoi("42")
if err != nil {
    fmt.Println("not a number")
}
fmt.Println(n + 1)
</code></pre>"#,
            r#"<p>Сумка в порядке: массивы для фиксированных записей, срезы для последовательностей, словари для поиска, а остальное — стандартная библиотека. Выбирай по операции — append в конец, индекс по ключу, дедупликация через словарь — и код будет документировать себя.</p>"#,
        ],
    },
    Article {
        chapter_id: "collections",
        lang: "ko",
        title: "슬라이스 주머니: 배열, 슬라이스, 맵",
        paragraphs: &[
            r#"<p>Go는 알아 둘 세 가지 컨테이너를 줍니다. 배열(고정 크기, 직접 쓰는 일은 드묾), 슬라이스(일꾼), 맵(키 조회)이죠. 슬라이스 헤더 — 포인터, 길이, 용량 — 를 이해하는 것이 이 장에서 가장 유용한 지식입니다. 복사, 별칭, <code class="tp">append</code>의 비용을 설명해 주니까요.</p>"#,
            r#"<h3>배열은 값, 슬라이스는 뷰</h3>"#,
            r#"<p>배열은 길이가 타입의 일부인 고정 크기입니다. 배열을 대입하면 모든 원소가 복사돼요. 슬라이스는 기반 배열을 가리키는 작은 헤더라서, 슬라이스를 대입하면 데이터가 아니라 헤더가 복사됩니다.</p>"#,
            r#"<pre><code>var a [3]int = [3]int{1, 2, 3}
b := a                  // 완전한 복사
b[0] = 99
fmt.Println(a[0])       // 1

s := []int{1, 2, 3}
t := s                  // 같은 기반 배열
t[0] = 99
fmt.Println(s[0])       // 99
</code></pre>"#,
            r#"<p>참조 기반 언어에서 온 사람이 Go의 값 의미론에 놀라는 첫 지점입니다. 슬라이스는 포인터를 담고 있어 참조처럼 동작하지만, 헤더 자체는 복사돼요.</p>"#,
            r#"<h3>길이와 용량</h3>"#,
            r#"<p><code class="tp">len</code>은 읽을 수 있는 원소 수, <code class="tp">cap</code>은 런타임이 새 배열을 할당하기 전까지 담을 수 있는 수입니다. 슬라이싱은 용량까지만 확장되므로 <code class="tp">s[:cap(s)]</code>는 합법이고 <code class="tp">s[:cap(s)+1]</code>은 패닉이에요.</p>"#,
            r#"<pre><code>s := make([]int, 2, 5)
fmt.Println(len(s), cap(s))   // 2 5

s = s[:4]                     // 합법: 용량 이내
fmt.Println(len(s), cap(s))   // 4 5

// s = s[:6]                  // 패닉: 용량 초과
</code></pre>"#,
            r#"<p>앞으로 들어올 개수를 알 때 <code class="tp">make([]T, 0, n)</code>으로 미리 할당하는 것이 표준 최적화입니다. 여러 번의 재할당이 한 번으로 줄어요.</p>"#,
            r#"<h3>append와 재할당 규칙</h3>"#,
            r#"<p><code class="tp">append</code>는 새 헤더를 반환합니다. 용량이 허락하면 기존 배열에 쓰고, 아니면 더 큰 배열을 할당해 복사해요. 결과를 다시 대입하지 않는 것이 컴파일러가 잡지 못하는 고전적 버그입니다.</p>"#,
            r#"<pre><code>nums := []int{1, 2}
nums = append(nums, 3)     // 올바름
fmt.Println(nums)          // [1 2 3]

append(nums, 4)            // 컴파일되지만 결과는 버려짐
fmt.Println(nums)          // 여전히 [1 2 3]
</code></pre>"#,
            r#"<p>기반 배열이 공유될 수 있으므로 부분 슬라이스에 append하면 다른 슬라이스가 보는 데이터를 덮어쓸 수 있습니다. 중요할 때는 <code class="tp">copy</code>나 새 <code class="tp">make</code>로 명시적으로 복사하세요.</p>"#,
            r#"<pre><code>base := []int{1, 2, 3, 4}
head := base[:2]
tail := append(head, 99)      // base[2]를 덮어쓸 수 있음

fmt.Println(base)             // [1 2 99 4] — 놀라움!
</code></pre>"#,
            r#"<h3>맵과 comma-ok 관용구</h3>"#,
            r#"<p>맵은 타입이 있는 키와 값을 가진 해시 테이블입니다. 없는 키를 읽으면 제로 값이 나오므로, 두 결과 형태가 '없음'과 '있지만 0'을 구별해요.</p>"#,
            r#"<pre><code>bag := map[string]int{"coins": 10}

fmt.Println(bag["gems"])         // 0 — 없음

v, ok := bag["gems"]
fmt.Println(v, ok)               // 0 false

if _, ok := bag["coins"]; ok {
    fmt.Println("has coins")
}
</code></pre>"#,
            r#"<p>맵은 쓰기 전에 만들어야 합니다. nil 맵은 대입에서 패닉하지만 읽기는 괜찮아요. 순회 순서는 의도적으로 무작위라, 키를 정렬하는 것만이 안정적인 순서를 줍니다.</p>"#,
            r#"<pre><code>keys := make([]string, 0, len(bag))
for k := range bag {
    keys = append(keys, k)
}
sort.Strings(keys)
for _, k := range keys {
    fmt.Println(k, bag[k])
}
</code></pre>"#,
            r#"<h3>삭제와 복사</h3>"#,
            r#"<p><code class="tp">delete</code>는 키를 지우고, 키가 없으면 아무 일도 하지 않습니다. <code class="tp">copy</code>는 슬라이스 사이에서 원소를 복사하고 복사한 개수(두 길이 중 작은 쪽)를 돌려줘요.</p>"#,
            r#"<pre><code>delete(bag, "coins")
fmt.Println(len(bag))          // 0

dst := make([]int, 2)
n := copy(dst, []int{1, 2, 3})
fmt.Println(n, dst)            // 2 [1 2]
</code></pre>"#,
            r#"<p>슬라이스에서 원소를 지우려면 두 조각을 붙입니다. <code class="tp">s = append(s[:i], s[i+1:]...)</code>이죠. 꼬리가 밀리고 마지막 칸이 기반 배열에 중복으로 남습니다. 무해하지만 원소가 클 때는 알아 둘 만해요.</p>"#,
            r#"<h3>정렬과 텍스트</h3>"#,
            r#"<p><code class="tp">sort</code> 패키지는 제자리에서 정렬합니다. <code class="tp">sort.Ints</code>와 <code class="tp">sort.Strings</code>가 흔한 경우를 덮고, <code class="tp">sort.Slice</code>는 나머지를 위해 less 함수를 받아요.</p>"#,
            r#"<pre><code>nums := []int{3, 1, 2}
sort.Ints(nums)                 // [1 2 3]

people := []string{"Ferris", "Bo"}
sort.Slice(people, func(i, j int) bool {
    return len(people[i]) &lt; len(people[j])
})
</code></pre>"#,
            r#"<p><code class="tp">strings</code>와 <code class="tp">strconv</code> 패키지가 텍스트 작업의 대부분을 합니다. <code class="tp">Split</code>, <code class="tp">Join</code>, <code class="tp">Contains</code>, <code class="tp">TrimSpace</code>, <code class="tp">Atoi</code>, <code class="tp">Itoa</code>, <code class="tp">ParseFloat</code>이죠. 실패할 수 있는 변환은 오류를 반환하고, 그것을 무시하는 것은 컴파일러가 대신 내려 주지 않는 결정입니다.</p>"#,
            r#"<pre><code>parts := strings.Split("fire,ice", ",")
fmt.Println(strings.Join(parts, " + "))

n, err := strconv.Atoi("42")
if err != nil {
    fmt.Println("not a number")
}
fmt.Println(n + 1)
</code></pre>"#,
            r#"<p>주머니가 정리됐습니다. 배열은 고정 레코드, 슬라이스는 시퀀스, 맵은 조회, 나머지는 표준 라이브러리입니다. 연산으로 고르세요. 끝에 추가, 키로 인덱싱, 맵으로 중복 제거. 그러면 코드가 스스로를 문서화합니다.</p>"#,
        ],
    },
];
