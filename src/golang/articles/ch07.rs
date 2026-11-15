//! Chapter 7 — The Goroutine Warren (goroutines, channels, sync).

use super::Article;

pub static ARTICLES: &[Article] = &[
    Article {
        chapter_id: "concurrency",
        lang: "en",
        title: "The Goroutine Warren: Channels, select and sync",
        paragraphs: &[
            r#"<p>Concurrency is Go's headline feature, and the design is unusually opinionated: goroutines instead of threads, channels instead of shared memory by default, and a runtime scheduler that multiplexes thousands of goroutines onto a handful of OS threads. The slogan is «do not communicate by sharing memory; share memory by communicating».</p>"#,
            r#"<h3>Goroutines are cheap</h3>"#,
            r#"<p>Two letters start one. A goroutine begins with a tiny stack that grows as needed, so spawning a hundred thousand is normal. The scheduler switches them cooperatively at safe points — function calls, channel operations, blocking syscalls.</p>"#,
            r#"<pre><code>go func() {
    fmt.Println("from another goroutine")
}()

fmt.Println("from main")
time.Sleep(10 * time.Millisecond)   // bad: just for the demo
</code></pre>"#,
            r#"<p>That sleep is the first lesson: <code class="kw">main</code> does not wait for goroutines. When <code class="tp">main</code> returns, the program exits and every goroutine dies mid-sentence. Waiting must be explicit — with a channel, a WaitGroup, or a context.</p>"#,
            r#"<h3>Channels</h3>"#,
            r#"<p>A channel is a typed pipe. Sending and receiving synchronise: an unbuffered send blocks until someone receives, and a receive blocks until someone sends. That synchronisation is the feature, not an inconvenience.</p>"#,
            r#"<pre><code>ch := make(chan int)

go func() {
    ch &lt;- 42            // blocks until received
}()

fmt.Println(&lt;-ch)      // 42
</code></pre>"#,
            r#"<p>A buffered channel holds a fixed number of values before blocking. Buffering decouples producer and consumer a little, but it also hides backpressure — use it deliberately, not to avoid thinking.</p>"#,
            r#"<pre><code>ch := make(chan string, 2)
ch &lt;- "fire"
ch &lt;- "ice"
close(ch)

for v := range ch {
    fmt.Println(v)      // fire, ice
}
</code></pre>"#,
            r#"<p>Only the sender closes a channel, and only when no more values will come. Receiving from a closed channel returns the zero value immediately; the two-result form reports whether the channel is still open.</p>"#,
            r#"<pre><code>v, ok := &lt;-ch
if !ok {
    fmt.Println("channel closed")
}
</code></pre>"#,
            r#"<h3>select multiplexes</h3>"#,
            r#"<p><code class="kw">select</code> waits on several channel operations and runs the first that can proceed. A <code class="kw">default</code> branch makes it non-blocking; a timer branch implements a timeout.</p>"#,
            r#"<pre><code>select {
case v := &lt;-fast:
    fmt.Println("fast:", v)
case v := &lt;-slow:
    fmt.Println("slow:", v)
case &lt;-time.After(500 * time.Millisecond):
    fmt.Println("timeout")
}
</code></pre>"#,
            r#"<p>If several cases are ready, one is chosen at random — which is exactly what you want for fairness, and exactly what makes tests flaky if they assume an order.</p>"#,
            r#"<h3>WaitGroup and Mutex</h3>"#,
            r#"<p>When the coordination is «wait for all of them», a WaitGroup is simpler than a channel per worker. <code class="tp">Add</code> before starting, <code class="tp">Done</code> when finished (deferred), <code class="tp">Wait</code> to block.</p>"#,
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
            r#"<p>When goroutines must touch shared state, a mutex is the smallest correct tool. Lock, mutate, unlock — and defer the unlock so an early return cannot leave it locked.</p>"#,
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
            r#"<p>For a single counter, <code class="tp">sync/atomic</code> is faster: one hardware instruction, no lock. Reach for atomics only for simple numeric state; anything more complex wants a mutex or a channel.</p>"#,
            r#"<pre><code>var hits int64

func hit() {
    atomic.AddInt64(&amp;hits, 1)
}
</code></pre>"#,
            r#"<h3>The race detector is not optional</h3>"#,
            r#"<p>Run tests with <code class="tp">-race</code>. It instruments memory access and reports data races with both stacks, which turns a heisenbug into a line number. It is slower, so use it in CI and when debugging — but use it.</p>"#,
            r#"<pre><code>go test -race ./...
go run -race main.go
</code></pre>"#,
            r#"<p>A race is not a logic error you can reason away: two goroutines accessing the same memory, at least one writing, without synchronisation. The detector finds the ones that happen to occur during the run; the absence of a report is evidence, not proof.</p>"#,
            r#"<h3>Patterns worth knowing</h3>"#,
            r#"<p>The worker pool is the classic: N goroutines read jobs from one channel and write results to another. The pipeline chains stages with channels. Fan-out/fan-in multiplies workers and merges results. All three are the same three primitives arranged differently.</p>"#,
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
            r#"<p>Two pitfalls deserve names. A goroutine that blocks forever on a channel nobody reads is a leak; a program where every goroutine waits for another is a deadlock, and Go detects it with a panic. Both are design errors, not runtime accidents.</p>"#,
            r#"<p>The warren hums when ownership is clear: one goroutine owns a piece of state, everyone else sends messages. Channels for handover, mutexes for short critical sections, WaitGroup for completion, context for cancellation. Four tools, and the whole model is yours.</p>"#,
        ],
    },
    Article {
        chapter_id: "concurrency",
        lang: "ru",
        title: "Нора горутин: каналы, select и sync",
        paragraphs: &[
            r#"<p>Конкурентность — главная особенность Go, и дизайн необычно принципиален: горутины вместо потоков, каналы вместо общей памяти по умолчанию и планировщик рантайма, который мультиплексирует тысячи горутин на несколько потоков ОС. Лозунг: «не общайтесь через общую память — делите память через общение».</p>"#,
            r#"<h3>Горутины дешевы</h3>"#,
            r#"<p>Две буквы запускают одну. Горутина начинается с крошечного стека, который растёт по необходимости, поэтому сто тысяч — норма. Планировщик переключает их кооперативно в безопасных точках: вызовы функций, операции с каналами, блокирующие системные вызовы.</p>"#,
            r#"<pre><code>go func() {
    fmt.Println("from another goroutine")
}()

fmt.Println("from main")
time.Sleep(10 * time.Millisecond)   // плохо: только для демонстрации
</code></pre>"#,
            r#"<p>Этот sleep — первый урок: <code class="kw">main</code> не ждёт горутины. Когда <code class="tp">main</code> возвращается, программа выходит, и каждая горутина умирает на полуслове. Ожидание должно быть явным — канал, WaitGroup или context.</p>"#,
            r#"<h3>Каналы</h3>"#,
            r#"<p>Канал — типизированная труба. Отправка и получение синхронизируются: небуферизованная отправка блокируется, пока кто-то не получит, а получение — пока кто-то не отправит. Эта синхронизация и есть возможность, а не неудобство.</p>"#,
            r#"<pre><code>ch := make(chan int)

go func() {
    ch &lt;- 42            // блокируется до получения
}()

fmt.Println(&lt;-ch)      // 42
</code></pre>"#,
            r#"<p>Буферизованный канал держит фиксированное число значений до блокировки. Буфер немного развязывает производителя и потребителя, но и скрывает обратное давление — используй его осознанно, а не чтобы не думать.</p>"#,
            r#"<pre><code>ch := make(chan string, 2)
ch &lt;- "fire"
ch &lt;- "ice"
close(ch)

for v := range ch {
    fmt.Println(v)      // fire, ice
}
</code></pre>"#,
            r#"<p>Закрывает канал только отправитель и только когда значений больше не будет. Получение из закрытого канала сразу даёт нулевое значение; форма с двумя результатами сообщает, открыт ли канал.</p>"#,
            r#"<pre><code>v, ok := &lt;-ch
if !ok {
    fmt.Println("channel closed")
}
</code></pre>"#,
            r#"<h3>select мультиплексирует</h3>"#,
            r#"<p><code class="kw">select</code> ждёт несколько операций с каналами и выполняет первую, которая может продолжиться. Ветка <code class="kw">default</code> делает его неблокирующим; ветка с таймером реализует таймаут.</p>"#,
            r#"<pre><code>select {
case v := &lt;-fast:
    fmt.Println("fast:", v)
case v := &lt;-slow:
    fmt.Println("slow:", v)
case &lt;-time.After(500 * time.Millisecond):
    fmt.Println("timeout")
}
</code></pre>"#,
            r#"<p>Если готовы несколько веток, одна выбирается случайно — именно это нужно для справедливости и именно это делает тесты нестабильными, если они предполагают порядок.</p>"#,
            r#"<h3>WaitGroup и Mutex</h3>"#,
            r#"<p>Когда координация — «дождаться всех», WaitGroup проще, чем канал на каждого работника. <code class="tp">Add</code> до запуска, <code class="tp">Done</code> по завершении (отложенно), <code class="tp">Wait</code> для блокировки.</p>"#,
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
            r#"<p>Когда горутины должны трогать общее состояние, мьютекс — самый маленький корректный инструмент. Заблокируй, измени, разблокируй — и откладывай разблокировку, чтобы ранний возврат не оставил замок закрытым.</p>"#,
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
            r#"<p>Для одного счётчика <code class="tp">sync/atomic</code> быстрее: одна инструкция процессора, без замка. Бери атомики только для простого числового состояния; всё сложнее хочет мьютекс или канал.</p>"#,
            r#"<pre><code>var hits int64

func hit() {
    atomic.AddInt64(&amp;hits, 1)
}
</code></pre>"#,
            r#"<h3>Race detector не опционален</h3>"#,
            r#"<p>Запускай тесты с <code class="tp">-race</code>. Он инструментирует доступ к памяти и сообщает о гонках данных с двумя стеками, превращая хейзенбаг в номер строки. Он медленнее, поэтому используй его в CI и при отладке — но используй.</p>"#,
            r#"<pre><code>go test -race ./...
go run -race main.go
</code></pre>"#,
            r#"<p>Гонка — не логическая ошибка, которую можно отговорить: две горутины обращаются к одной памяти, хотя бы одна пишет, без синхронизации. Детектор находит те, что случились во время прогона; отсутствие отчёта — свидетельство, а не доказательство.</p>"#,
            r#"<h3>Паттерны, которые стоит знать</h3>"#,
            r#"<p>Пул работников — классика: N горутин читают задачи из одного канала и пишут результаты в другой. Конвейер связывает этапы каналами. Fan-out/fan-in размножает работников и сливает результаты. Все три — те же три примитива, расположенные иначе.</p>"#,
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
            r#"<p>Две ловушки заслуживают имён. Горутина, навсегда заблокированная на канале, который никто не читает, — утечка; программа, где каждая горутина ждёт другую, — дедлок, и Go обнаруживает его паникой. Оба — ошибки проектирования, а не случайности рантайма.</p>"#,
            r#"<p>Нора гудит, когда владение ясно: одна горутина владеет куском состояния, остальные шлют сообщения. Каналы для передачи, мьютексы для коротких критических секций, WaitGroup для завершения, context для отмены. Четыре инструмента — и вся модель твоя.</p>"#,
        ],
    },
    Article {
        chapter_id: "concurrency",
        lang: "ko",
        title: "고루틴 굴: 채널, select, sync",
        paragraphs: &[
            r#"<p>동시성은 Go의 대표 기능이고 설계는 유난히 단호합니다. 스레드 대신 고루틴, 기본적으로 공유 메모리 대신 채널, 수천 개의 고루틴을 몇 개의 OS 스레드에 멀티플렉싱하는 런타임 스케줄러. 구호는 '메모리를 공유해서 통신하지 말고, 통신해서 메모리를 공유하라'입니다.</p>"#,
            r#"<h3>고루틴은 싸다</h3>"#,
            r#"<p>두 글자가 하나를 시작합니다. 고루틴은 필요에 따라 자라는 작은 스택으로 시작해서 십만 개도 평범해요. 스케줄러는 함수 호출, 채널 연산, 블로킹 시스템 콜 같은 안전 지점에서 협력적으로 전환합니다.</p>"#,
            r#"<pre><code>go func() {
    fmt.Println("from another goroutine")
}()

fmt.Println("from main")
time.Sleep(10 * time.Millisecond)   // 나쁨: 데모용일 뿐
</code></pre>"#,
            r#"<p>이 sleep이 첫 교훈입니다. <code class="kw">main</code>은 고루틴을 기다리지 않아요. <code class="tp">main</code>이 반환되면 프로그램이 종료되고 모든 고루틴이 문장 중간에 죽습니다. 기다림은 명시적이어야 해요. 채널, WaitGroup, 또는 context로요.</p>"#,
            r#"<h3>채널</h3>"#,
            r#"<p>채널은 타입이 있는 파이프입니다. 송신과 수신이 동기화돼요. 버퍼 없는 송신은 누군가 받을 때까지, 수신은 누군가 보낼 때까지 블록합니다. 그 동기화가 기능이지 불편이 아니에요.</p>"#,
            r#"<pre><code>ch := make(chan int)

go func() {
    ch &lt;- 42            // 받을 때까지 블록
}()

fmt.Println(&lt;-ch)      // 42
</code></pre>"#,
            r#"<p>버퍼 있는 채널은 블록 전에 정해진 개수를 담습니다. 버퍼는 생산자와 소비자를 조금 분리하지만 역압을 숨기기도 해요. 생각을 피하려고가 아니라 의도적으로 쓰세요.</p>"#,
            r#"<pre><code>ch := make(chan string, 2)
ch &lt;- "fire"
ch &lt;- "ice"
close(ch)

for v := range ch {
    fmt.Println(v)      // fire, ice
}
</code></pre>"#,
            r#"<p>채널은 송신자만 닫고, 더 이상 값이 오지 않을 때만 닫습니다. 닫힌 채널에서 받으면 제로 값이 즉시 나오고, 두 결과 형태는 채널이 열려 있는지 알려줘요.</p>"#,
            r#"<pre><code>v, ok := &lt;-ch
if !ok {
    fmt.Println("channel closed")
}
</code></pre>"#,
            r#"<h3>select는 멀티플렉싱한다</h3>"#,
            r#"<p><code class="kw">select</code>는 여러 채널 연산을 기다리고 진행 가능한 첫 번째를 실행합니다. <code class="kw">default</code> 분기는 비블로킹으로 만들고, 타이머 분기는 타임아웃을 구현해요.</p>"#,
            r#"<pre><code>select {
case v := &lt;-fast:
    fmt.Println("fast:", v)
case v := &lt;-slow:
    fmt.Println("slow:", v)
case &lt;-time.After(500 * time.Millisecond):
    fmt.Println("timeout")
}
</code></pre>"#,
            r#"<p>여러 분기가 준비되면 하나가 무작위로 선택됩니다. 공정성에는 정확히 맞고, 순서를 가정하는 테스트에는 정확히 나쁘죠.</p>"#,
            r#"<h3>WaitGroup과 Mutex</h3>"#,
            r#"<p>조율이 '모두 기다리기'라면 WaitGroup이 워커마다 채널을 두는 것보다 간단합니다. 시작 전 <code class="tp">Add</code>, 끝나면 <code class="tp">Done</code>(지연), 막으려면 <code class="tp">Wait</code>.</p>"#,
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
            r#"<p>고루틴이 공유 상태를 만져야 할 때 뮤텍스가 가장 작은 올바른 도구입니다. 잠그고, 바꾸고, 풀어요. 그리고 풀기를 지연해서 이른 반환이 잠금을 남기지 않게 하세요.</p>"#,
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
            r#"<p>카운터 하나에는 <code class="tp">sync/atomic</code>이 더 빠릅니다. 하드웨어 명령 하나, 잠금 없음. 원자 연산은 단순한 숫자 상태에만 쓰고, 더 복잡한 것은 뮤텍스나 채널을 원해요.</p>"#,
            r#"<pre><code>var hits int64

func hit() {
    atomic.AddInt64(&amp;hits, 1)
}
</code></pre>"#,
            r#"<h3>레이스 탐지기는 선택이 아니다</h3>"#,
            r#"<p>테스트를 <code class="tp">-race</code>로 실행하세요. 메모리 접근을 계측하고 데이터 레이스를 두 스택과 함께 보고해서 하이젠버그를 줄 번호로 바꿔 줍니다. 느리니 CI와 디버깅에서 쓰세요. 그래도 쓰세요.</p>"#,
            r#"<pre><code>go test -race ./...
go run -race main.go
</code></pre>"#,
            r#"<p>레이스는 논리로 설득할 수 있는 오류가 아닙니다. 두 고루틴이 같은 메모리에 접근하고, 최소 하나가 쓰고, 동기화가 없는 상태예요. 탐지기는 실행 중 우연히 일어난 것을 찾습니다. 보고가 없다는 것은 증거이지 증명이 아니에요.</p>"#,
            r#"<h3>알아 둘 패턴</h3>"#,
            r#"<p>워커 풀이 고전입니다. N개의 고루틴이 한 채널에서 작업을 읽고 다른 채널에 결과를 씁니다. 파이프라인은 단계를 채널로 연결해요. 팬아웃/팬인은 워커를 늘리고 결과를 합칩니다. 셋 다 같은 세 원시 요소를 다르게 배치한 것입니다.</p>"#,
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
            r#"<p>두 함정에는 이름이 필요합니다. 아무도 읽지 않는 채널에서 영원히 블록된 고루틴은 누수이고, 모든 고루틴이 서로를 기다리는 프로그램은 교착이며 Go가 패닉으로 잡아냅니다. 둘 다 런타임 사고가 아니라 설계 오류예요.</p>"#,
            r#"<p>소유권이 명확할 때 굴이 활기찹니다. 한 고루틴이 상태의 한 조각을 소유하고 나머지는 메시지를 보내요. 전달에는 채널, 짧은 임계 구역에는 뮤텍스, 완료에는 WaitGroup, 취소에는 context. 도구 넷이면 모델 전체가 당신 것입니다.</p>"#,
        ],
    },
];
