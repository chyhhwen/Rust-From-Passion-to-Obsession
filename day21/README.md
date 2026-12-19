# Day 21｜在背景寫檔

[← Day 20](../day20/README.md)｜[課程總覽](../README.md)｜[Day 22 →](../day22/README.md)

> 第三週：動起來　·　預計 1.5 小時

## 今天的目標

- 量出在主執行緒寫檔會讓畫面停多久，把寫檔交給一條背景執行緒。
- 用 `LazyLock<Mutex<…>>` 做一份全程式共用的待寫清單，`Condvar` 讓背景執行緒沒事就睡、有事才醒。
- 處理三件跟背景寫檔一起來的事：還沒寫完就要讀、寫不進去要重試、別的執行緒 panic 讓鎖「中毒」。

## 生活小故事：郵局的寄件櫃台

公司每天傍晚要寄十幾封信。以前小芳自己跑郵局，一封一封排隊，排完回來電話已經響了好幾通。

後來公司請了一個跑腿的阿伯。小芳把信丟進門口的待寄籃就回座位，阿伯看到籃子裡有信就拿去寄，籃子空了就坐著喝茶，不用一直跑來看。

有一天客戶打來問：「我剛剛要你們改的合約，改好了嗎？」小芳去檔案櫃找，找到的是舊版，因為新版還在籃子裡沒寄出去。從此她找東西都先看一眼籃子。

阿伯有時候到了郵局，窗口關了，寄不出去。他會把信帶回來放在旁邊，下次去郵局時一起帶去。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 小芳自己跑郵局 | 在主執行緒寫檔，這一幀停住 |
| 待寄籃 | `QUEUE`：共用的待寫清單 |
| 跑腿的阿伯 | 背景的寫檔執行緒 |
| 籃子空了就喝茶 | `CHANGED.wait()`：沒事就睡 |
| 丟信進籃子順便喊一聲 | `CHANGED.notify_all()` |
| 先看一眼籃子再找檔案櫃 | `read` 先看清單再讀硬碟 |
| 寄不出去的帶回來，下次一起寄 | `failed`：下次有東西要存時再試 |

## 原理

### 1. 寫檔為什麼要放到背景

第 20 天存一塊只要寫一個一千多 bytes 的小檔。題 1 量了這台雲端主機：

```text
這台電腦寫一個小檔：平均 16 微秒
```

很快。可是 voxel-Bevy 的註解寫著：「寫一個小檔大約 1 毫秒（防毒、OneDrive 都會看一眼），自動存檔一次十幾個檔，在主執行緒寫就會頓一下。」玩家的電腦上，每個新寫的檔都可能被防毒軟體掃一遍。題 1 讓每個檔多等 1 毫秒來模擬：

```text
在主執行緒存 16 塊：這一幀花了 18.8 ms
交給背景：這一幀花了 0.01 ms
背景寫完 16 個檔，一共 20.3 ms
```

（毫秒每次跑都不一樣。）在主執行緒存，那一幀就超過 16.7 ms，掉了一幀。交給背景，主執行緒只是把資料放進通道，0.01 ms 就回來了；背景照樣花 20 ms 寫完，可是那段時間畫面照常跑。

題 1 用的是標準函式庫的 `mpsc` 通道：`tx.send(工作)` 放進去，背景執行緒 `rx.recv()` 一件一件拿。

### 2. 一份全程式共用的清單

voxel-Bevy 存檔的地方很多：區塊卸下時、自動存檔時、關遊戲時、換世界時，都在不同的系統、甚至不同的檔案裡。它沒有把通道傳來傳去，而是做了一份全程式共用的清單：

```rust
static QUEUE: LazyLock<Mutex<VecDeque<Job>>> = LazyLock::new(Mutex::default);
static CHANGED: Condvar = Condvar::new();
```

- `static`：整個程式只有一份，哪裡都拿得到。
- `LazyLock`：第一次用到時才建立（`VecDeque` 不能在編譯時就建好）。
- `Mutex`：一次只有一個執行緒能改清單。
- `Condvar`（條件變數）：讓背景執行緒「等到清單有變再叫我」。

背景執行緒的迴圈：

```rust
loop {
    let mut q = queue();
    let (path, bytes) = loop {
        match q.front() {
            Some(j) => break j.clone(),
            None => q = CHANGED.wait(q).unwrap_or_else(|e| e.into_inner()),
        }
    };
    drop(q);                 // 寫檔的時候不要拿著鎖
    write(&path, &bytes);
    queue().pop_front();     // 寫完才拿掉
    CHANGED.notify_all();
}
```

`CHANGED.wait(q)` 會放開鎖、睡覺，被 `notify_all` 叫醒時再拿回鎖。不用 `wait` 的話，背景執行緒只能一直 `loop` 檢查清單，CPU 跑滿一個核心。

`Arc<Vec<u8>>` 讓清單裡的資料可以複製一份「指標」給寫檔的執行緒，不用真的複製一千多個 bytes。

### 3. 先看它壞掉：還沒寫完就讀

你挖了一格，區塊交給背景存；你走遠又走回來，那塊被卸下又讀進來。如果背景還沒寫完，硬碟上還是舊的：

```text
存了一次，(5, 20, 5) 挖過了嗎：Some(false)
挖掉 (5, 20, 5)，交給背景存：花了 126 微秒
馬上直接讀硬碟：挖過了嗎 Some(false)
馬上先看清單再讀：挖過了嗎 Some(true)
```

直接讀硬碟，挖的洞不見了。修法是讀之前先看清單：清單裡還有這個檔，就用清單裡最新的那份。這也是為什麼背景執行緒「寫完才從清單拿掉」：正在寫的那一份也要讀得到。

```text
又填回去：清單裡 2 份，先看清單再讀：挖過了嗎 Some(false)
flush 等了 61 ms，清單剩 0 份；硬碟上：挖過了嗎 Some(false)
```

同一塊改了兩次，清單裡有兩份，從後面往前找，拿最新的。`flush` 等清單空了才回來：關遊戲、換世界之前要呼叫它，不然程式結束時還沒寫的就沒了。

### 4. 寫不進去

硬碟滿了、檔案被別的程式佔住、資料夾不能寫，`write` 都會回傳錯誤。背景執行緒不能 panic（沒有人會看到，之後的存檔全部不會寫），也不能把它丟掉（玩家的東西就沒了）。題 3 的做法跟 voxel-Bevy 一樣：多試幾次；還是不行就放進 `failed`，下次有東西要存時放回清單再試。

```text
  寫不進去 blocked/c_0_0.bin：entity already exists
flush 之後：等著寫 0 個，寫不進去的 1 個
又存了一塊之後：等著寫 0 個，寫不進去的 0 個
硬碟上有：["blocked/c_0_0.bin", "ok/c_1_0.bin", "ok/c_2_0.bin"]
```

`blocked` 被一個檔案佔住了名字，底下的資料夾建不起來（Linux 上的訊息是 entity already exists）。把它拿掉，下一次存檔時一起補寫成功。

### 5. 中毒的鎖

一個執行緒拿著 `Mutex` 的時候 panic 了，Rust 會把這把鎖標成「中毒」（poisoned）：裡面的資料可能改到一半。之後 `lock()` 都會回傳 `Err`：

```text
那條執行緒 panic 了：true
鎖中毒了：true
直接 lock().unwrap() 會：panic
用 into_inner 拿回來照樣存：true
```

如果到處都寫 `lock().unwrap()`，一個地方出事，之後每個存檔都跟著 panic。待寫清單就算改到一半也還能用（頂多多寫一次），所以 voxel-Bevy 的 `queue()` 用 `unwrap_or_else(|e| e.into_inner())` 把資料拿回來繼續用。

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。

`src/storage/save.rs` 第 152–157 行的註解：

```rust
// ---- 寫檔 ----
//
// 寫一個小檔大約 1 毫秒(防毒、OneDrive 都會看一眼),自動存檔一次十幾個檔,在主執行緒寫就會頓一下。
// 所以遊戲中都用 `chunk_later`、`text_later`:照順序排進清單,由背景的一條執行緒寫。還沒寫完的,`load_chunk`、
// `load_text` 會先看清單,不會讀到舊的。要確定都寫完了才能做的事(關遊戲、換世界、重開)先呼叫 `flush`。
```

第 177–190 行就是題 3 的 `Queue`、`QUEUE`、`CHANGED`、`queue()`。第 203–213 行的 `later` 用 `Once` 在第一次存檔時才開執行緒，並且把 `failed` 放回清單：

```rust
fn later(path: PathBuf, data: Data) {
    static START: Once = Once::new();
    START.call_once(|| {
        std::thread::Builder::new().name("save".into()).spawn(writer).expect("開得了存檔的執行緒");
    });
    let q = &mut *queue();
    // 上次寫不進去的再試一次(同一個檔有新的就不用舊的了)
    q.jobs.extend(std::mem::take(&mut q.failed).into_iter().filter(|j| j.0 != path));
    q.jobs.push_back((path, Arc::new(data)));
    CHANGED.notify_all();
}
```

替執行緒取名字（`"save"`），當掉時的訊息和除錯器裡就看得出是哪一條。

第 215–245 行的 `writer` 跟題 3 一樣，寫失敗多試 4 次、每次隔 40 毫秒（「防毒、OneDrive 偶爾會佔住檔案一下子」），還是不行就用 `bevy::log::error!` 記下來、放進 `failed`。

清單裡放的不是 bytes，是整個區塊（`Data::Chunk(Chunk)`）：連 RLE 壓縮都在背景做，主執行緒只是把區塊搬進清單。

第 248–253 行 `flush`、第 256–259 行 `waiting`、第 262–267 行 `read` 跟題 2 一樣。`src/storage/savegame.rs` 第 174、199、264 行在重開世界、替整個資料夾改名、關遊戲之前呼叫 `flush()`，第 199 行的註解是「要把整個資料夾改名，不能還有檔案在寫」。

## 常見錯誤

### 同一個敘述裡拿兩次鎖

寫題 2、題 3 的時候真的發生過：

```rust
println!("清單 {} 份，挖過了嗎 {:?}", queue().len(), dug(read(&path)));
```

`queue()` 回傳的 `MutexGuard` 是一個暫時值，活到整個 `println!` 結束才放開。後面的 `read` 又要拿同一把鎖，就永遠等下去：程式卡住，沒有任何錯誤訊息。`Mutex` 不能同一個執行緒拿兩次。先 `let n = queue().len();`，鎖在這一行結束就放開了，再印。

### 拿著鎖寫檔

`writer` 如果拿著鎖寫檔，寫一個檔的那 1 毫秒（或防毒掃描的更久）裡，主執行緒要排新的工作、要讀清單，全部都得等，背景寫檔就白做了。拿到要寫的那一份就 `drop(q)`，寫完再拿一次鎖改清單。

### 關遊戲沒有 flush

背景執行緒在程式結束時會直接被砍掉，清單裡還沒寫的就沒了。關遊戲、回主畫面、換世界之前都要 `flush()`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

`src/save.rs` 是昨天的存檔格式（`encode`、`decode`、`write`、`save_chunk`、`load_chunk`）。今天三題都不開視窗，會在系統的暫存資料夾裡開資料夾，跑完會刪掉。

### 題 1：交給背景寫

寫 `start_writer`：開一個 `mpsc::channel`，`spawn` 一條執行緒一件一件寫，送的那一頭都丟掉了就結束，回傳寫了幾個。參考解答的輸出（數字每次不一樣）：

```text
這台電腦寫一個小檔：平均 16 微秒
在主執行緒存 16 塊：這一幀花了 18.8 ms
交給背景：這一幀花了 0.01 ms
背景寫完 16 個檔，一共 20.3 ms
```

### 題 2：排隊的存檔

寫 `later`、`writer`、`waiting`。參考解答的輸出（微秒和毫秒每次不一樣）：

```text
存了一次，(5, 20, 5) 挖過了嗎：Some(false)
挖掉 (5, 20, 5)，交給背景存：花了 126 微秒
馬上直接讀硬碟：挖過了嗎 Some(false)
馬上先看清單再讀：挖過了嗎 Some(true)
又填回去：清單裡 2 份，先看清單再讀：挖過了嗎 Some(false)
flush 等了 61 ms，清單剩 0 份；硬碟上：挖過了嗎 Some(false)
```

想一想：為什麼 `flush` 等了大約 60 ms？

### 題 3（挑戰）：寫不進去和中毒的鎖

寫 `later`（先把 `failed` 放回清單）和 `writer`（失敗就重試，還是不行就放進 `failed`）。參考解答的輸出（中間會有一段 panic 的訊息，那是故意的）：

```text
  寫不進去 blocked/c_0_0.bin：entity already exists
flush 之後：等著寫 0 個，寫不進去的 1 個
又存了一塊之後：等著寫 0 個，寫不進去的 0 個
硬碟上有：["blocked/c_0_0.bin", "ok/c_1_0.bin", "ok/c_2_0.bin"]
那條執行緒 panic 了：true
鎖中毒了：true
直接 lock().unwrap() 會：panic
用 into_inner 拿回來照樣存：true
```

## 小結

- 寫檔交給背景執行緒，主執行緒只要把東西放進清單；`Condvar` 讓背景沒事就睡。
- 還沒寫完的要讀得到：讀之前先看清單，寫完才從清單拿掉；關遊戲前 `flush`。
- 寫不進去的留著下次再試；鎖中毒了用 `into_inner` 拿回來；同一個敘述裡不要拿兩次鎖。

## 延伸閱讀

- [Rust 程式設計語言：無懼並行](https://rust-lang.tw/book-tw/ch16-00-concurrency.html)
- [Rust 標準函式庫：Condvar](https://doc.rust-lang.org/std/sync/struct.Condvar.html)、[LazyLock](https://doc.rust-lang.org/std/sync/struct.LazyLock.html)
- [Rust 標準函式庫：Mutex 的 poisoning](https://doc.rust-lang.org/std/sync/struct.Mutex.html#poisoning)
