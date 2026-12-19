# Day 24｜傳輸層：不用伺服器的 WebRTC

[← Day 23](../day23/README.md)｜[課程總覽](../README.md)｜[Day 25 →](../day25/README.md)

> 第四週：連線和效能　·　預計 2 小時

## 今天的目標

- 把「我在哪、怎麼確認是我」裝進一行 120 字的**互傳碼**：聊天軟體貼得過去，貼壞了認得出來。
- 用 str0m（純 Rust 的 WebRTC）在一條執行緒裡跑一條連線，遊戲只透過 `send` / `poll` 跟它說話。
- 在同一台電腦開兩個視窗，用剪貼簿互傳碼連起來，看得到對方的方塊在動。

前兩天用兩個 channel 假裝網路；今天是真的網路封包。

## 生活小故事：第一次跟網友見面

小婷要跟網友阿華第一次見面。兩個人沒有共同的朋友可以介紹，只能自己在聊天軟體上講好：

- 「我在捷運站 2 號出口」（地址）
- 「見面時你說『芒果』，我回『鳳梨』」（暗號）
- 「我會穿黃色外套，上面有一個貓的徽章」（認人的特徵，別人冒充不來）

阿華回她一模一樣格式的一段話。兩個人都把對方的話貼到記事本，到了現場照著找人、對暗號、看徽章，對上了才開始聊天。

聊天的時候，重要的事（約下次幾點見）一定要說清楚、對方點頭才算；閒聊（「你看那隻狗」）沒聽到就算了，不用再講一次。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 在聊天軟體講好 | 互傳碼：邀請碼、回覆碼 |
| 地址 | 候選位址（IP 和埠） |
| 暗號 | ICE 的帳號、密碼 |
| 貓的徽章 | DTLS 憑證的指紋 |
| 重要的事要點頭 | `'r'` 通道：一定到、照順序 |
| 閒聊沒聽到就算了 | `'u'` 通道：位置，掉了下一筆就補上 |

## 原理

### 1. 兩台電腦直接連，要先講好什麼

WebRTC 讓兩台電腦直接傳資料，不經過遊戲伺服器。可是連之前，雙方要先知道三件事：

1. **到哪裡找對方**：對方的 IP 和 UDP 埠（候選位址，candidate）。
2. **暗號**：ICE 的帳號（ufrag）和密碼（pwd）。兩邊互打招呼時用它證明「我就是你要連的那個人」。
3. **指紋**：對方加密憑證的 SHA-256。握手時對方拿出憑證，指紋對不上就是有人冒充。

瀏覽器把這些寫在一份叫 SDP 的文字裡，通常靠一台「信令伺服器」轉交。voxel-Bevy 沒有伺服器，所以讓玩家自己用聊天軟體互傳。

### 2. 互傳碼

SDP 太長了，不適合叫玩家複製貼上。題 1 用 str0m 做一份真的連線資料，比一比：

```text
帳號 16 字、密碼 22 字、指紋 32 bytes
邀請碼 120 字，開頭是 V1
同一份資料寫成 SDP：585 字、18 行
```

互傳碼只放上面三件事和名字，排成 bytes，最後加一個「全部加起來」的 byte，再用 base64url 寫成文字：

| 內容 | 大小 |
| --- | --- |
| 版本 1、是不是回覆碼 | 1 byte |
| 帳號、密碼 | 各 1 byte 長度 + 文字 |
| 指紋 | 32 bytes |
| 位址 | 1 byte 個數 + 每個 4 bytes IP、2 bytes 埠 |
| 名字（最多 10 字） | 1 byte 長度 + 文字 |
| 加總 | 1 byte |

base64url 用的 64 個字是英文字母、數字、`-` 和 `_`，沒有 `+`、`/`、`=`：網址和聊天軟體都不會把它們改掉，雙擊也能整段選起來。

聊天軟體常常在長字串中間插換行，有人會只複製一半。`unpack` 先拿掉所有空白，再檢查加總：

```text
中間夾了 6 個換行還讀得回來：true
改掉第 30 個字：Err("這不是互傳碼，請整段複製再貼一次")
每個字都換成另外 63 種：7434 種改法，0 種讀出錯的內容，15 種讀出來跟原本一樣
少了最後 10 個字：Err("這不是互傳碼，請整段複製再貼一次")
貼成網址：Err("這不是互傳碼，請整段複製再貼一次")
```

「讀出來跟原本一樣」的 15 種都是改最後一個字：最後一個字只有 2 個位元有用，另外 4 個位元改了也不影響內容。加總只是 1 個 byte，偶爾會有兩處改動互相抵消；我用 200 張亂數的碼、每個字換掉一次測，大約 2500 種改法有 1 種沒抓到。抓不到也不危險：後面握手時帳號、密碼、指紋任何一個不對，連線就會失敗。

讀的時候要防壞掉的碼：每讀一個 byte 都先檢查還有沒有，用 `get` 不用 `[]`。讀過頭回 `Err`，不能 panic（昨天的「不要相信對方」）。

### 3. str0m：自己不碰網路的 WebRTC

str0m 是 sans-IO 的設計：它不開網路、不開執行緒、不看時鐘，只做「算」的部分。你要自己：

- 開一個 UDP socket；
- 把收到的封包餵給它（`Input::Receive`），沒收到時也要告訴它時間到了（`Input::Timeout`）；
- 一直問它 `poll_output`：它會說「幫我把這個封包送去那裡」（`Transmit`）、「發生了這件事」（`Event`），最後說「在這個時間之前再叫我」（`Timeout`）。

```rust
loop {
    // 1. 遊戲那邊要送的訊息，寫進通道
    // 2. str0m 想送的封包送出去，發生的事轉給遊戲
    let timeout = loop {
        match rtc.poll_output()? {
            Output::Transmit(t) => { sock.send_to(&t.contents, t.destination); }
            Output::Event(e) => { /* 通道開了、收到資料… */ }
            Output::Timeout(t) => break t,
        }
    };
    // 3. 等封包，最多等到 timeout
    match sock.recv_from(&mut buf) {
        Ok(..) => rtc.handle_input(Input::Receive(..))?,
        Err(_) => rtc.handle_input(Input::Timeout(Instant::now()))?,
    }
}
```

這個迴圈會一直跑，所以放在自己的執行緒（第 21 天）。遊戲那邊拿到的是 `Peer`：

| `Peer` 的方法 | 做什麼 |
| --- | --- |
| `Peer::offer(名字)` | 房主：開一條連線，做邀請碼 |
| `Peer::answer(邀請碼, 名字)` | 客人：拿邀請碼，做回覆碼 |
| `code()` | 自己的碼做好了沒 |
| `accept(回覆碼)` | 房主：貼上客人的回覆碼，開始連 |
| `send(文字, fast)` | 送一則訊息，`fast` 走 `'u'` |
| `poll()` | 拿這段時間發生的事：`Open`、`Text`、`Closed` |

`Peer` 和執行緒之間是兩個 channel：一個送指令進去，一個把事件拿出來。丟掉 `Peer`，指令的 channel 就斷了，執行緒看到 `Disconnected` 就關掉連線、結束。

拿到對方的碼之後，`connect` 告訴 str0m 四件事：

- 對方的帳號密碼（`set_remote_ice_credentials`）和指紋（`set_remote_fingerprint`）；
- 誰管 ICE：房主（`set_ice_controlling(true)`）；
- 誰主動開始加密握手：客人主動（`start_dtls(true)`），房主等著（`false`）；
- 兩條通道，編號事先講好（`negotiated: Some(0)`、`Some(1)`），不用再多一來一回。

### 4. 兩條通道

| 通道 | 設定 | 拿來送 |
| --- | --- | --- |
| `'r'` | 預設：一定到、照順序 | 聊天、改方塊、區塊、打招呼 |
| `'u'` | `ordered: false`、重送 0 次 | 位置、動畫：每一幀都在送，掉一筆下一筆就補上 |

如果位置也走 `'r'`，掉了一個封包，後面的位置都要排隊等它重送，畫面上的人就會頓一下再「跳」過去。

題 2 在同一個程式開房主和客人兩條連線：

```text
小明的邀請碼：120 字
小華讀到邀請碼：是 小明 開的房間，要連 1 個位址
小明讀到回覆碼：是 小華 回的，answer = true
通道開了：小明 true、小華 true
從開房間到連上：1 秒內
小華收到：哈囉
小明收到：你好
走 'u' 的位置：{"t":"pos","x":1.5}
```

### 5. 先看它壞掉：太大的訊息、不告而別

昨天說一則訊息最多 64 KB。今天實際送一則 70000 bytes 的：

```text
送 70000 bytes：（什麼都沒收到）
再送一則短的：還在嗎
```

`Peer` 在執行緒裡先擋掉超過 `MAX_MSG` 的，丟掉不送，後面的訊息照常。如果不擋，直接交給 str0m 會怎樣？我把那行檢查拿掉，每次 `write` 都印出來：

```text
write 70000 -> Err(Sctp(Proto(ErrOutboundPacketTooLarge)))
write 70000 -> Err(Sctp(Proto(ErrOutboundPacketTooLarge)))
write 70000 -> Err(Sctp(Proto(ErrOutboundPacketTooLarge)))
```

3 秒內印了 1754 次。那則太大的訊息卡在佇列最前面，每一圈都試、每一圈都失敗，排在它後面的「還在嗎」永遠送不出去：整條 `'r'` 通道就這樣塞死了。

另一個：客人直接把遊戲關掉，房主要多久才知道？

```text
小華按離開，小明收到：bye
小華直接關掉遊戲，小明 21 秒後才看到：（斷了：網路斷了）
```

對方關掉時不會送任何「我走了」的封包，房主只能等 ICE 一直收不到回應，大約 20 秒後才判定斷線。所以離開前先送一則 `{"t":"bye"}`：對方馬上就知道。

可是「送 bye，然後馬上丟掉 `Peer`」不行。兩個指令幾乎同時進到 channel，執行緒在同一圈把它們讀出來：bye 先排進佇列，接著看到 channel 斷了，就關掉連線，bye 還沒寫出去。題 3 是送完 bye 等 20 幀才結束。

### 6. 兩個視窗、剪貼簿

題 3 是真的兩個程式。互傳碼用 `arboard` 放進剪貼簿：

```rust
let mut c = arboard::Clipboard::new()?;
c.set_text(code)?;          // 複製
let text = c.get_text()?;   // 貼上
```

流程跟 voxel-Bevy 一樣：

1. 房主開視窗，邀請碼做好就複製到剪貼簿。
2. 客人開視窗，按 V 貼上邀請碼；回覆碼做好就複製到剪貼簿。
3. 房主按 V 貼上回覆碼，就連上了。

我在 Xvfb 裡用 xdotool 按 V，兩邊印出的是：

```text
小明：邀請碼做好了（120 字），已經複製到剪貼簿：請朋友在他的視窗按 V
小華：讀到 小明 的碼，開始連
小華：回覆碼做好了（120 字），已經複製到剪貼簿：回到房主的視窗按 V
小明：讀到 小華 的碼，開始連
小明：連上了
小華：連上了
```

在 Linux（X11）上，剪貼簿的內容其實放在「複製的那個程式」裡，別人貼上時才跟它要。所以 `Clipboard` 要一直留著（放在資源裡），程式關掉，剪貼簿裡的碼也就沒了。

自動測試沒人可以按 V：設了 `MINI_SHOT` 時，房主自己用 `std::process::Command` 再開一個客人（同一個執行檔、參數 `guest`），碼改成寫在暫存資料夾的檔案裡。寫檔用第 20 天的「先寫暫存檔再改名」，對方才不會讀到寫一半的碼。

![題 3 的截圖：房主的視窗，藍色是自己，橘色是客人](screenshots/q3.png)

### 7. 同一台電腦、區網、網際網路

這三題的位址都是 `127.0.0.1`，只有同一台電腦連得到。voxel-Bevy 多做了兩件事：

- **區網**：問作業系統「要連外面的話會走哪張網卡」（`local_ip`，對 8.8.8.8 `connect` 一個 UDP socket，不真的送封包），用那張網卡的 IP。
- **網際網路**：家裡的電腦在路由器後面，朋友看到的是路由器的位址。問 STUN 伺服器「你看到的我是哪個位址和埠」，也寫進互傳碼（候選位址的種類 `srflx`）。

有些路由器會擋掉從外面來的 UDP。這時要一台 TURN 伺服器幫忙轉送，voxel-Bevy 沒有，所以等 25 秒連不上就說「兩邊的網路可能互相擋住了」。

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。這一天的程式幾乎都在 `src/net/rtc.rs`，它跟 Bevy 無關，可以單獨測。

第 19–26 行：

```rust
const B64U: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
pub const CAND_T: [&str; 4] = ["host", "srflx", "prflx", "relay"];
pub const SETUP: [&str; 3] = ["actpass", "active", "passive"];
/// 網頁版的 STUN 伺服器(拿到自己在外面看到的位址)。
const STUN: [&str; 2] = ["stun.l.google.com:19302", "stun1.l.google.com:19302"];
/// 對方沒在 SDP 說可以收多大,str0m 就照 64 KB 算:比這大的訊息送不出去。
pub const MAX_MSG: usize = 64 * 1024;
```

第 67 行 `pack`、第 110 行 `unpack` 跟題 1 是同一個格式，多了三樣：

- 位址可以是 `xxxx.local`（瀏覽器為了隱私把 IP 藏起來的名字），存成 16 bytes；
- `setup`：跟網頁版（瀏覽器）連的時候，誰主動握手要看對方寫的是 `actpass`、`active` 還是 `passive`；
- `V0` 開頭的碼：網頁版的資料裝不進 V1 格式時，把整份 SDP 用 JSON 包起來。桌面版自己做的一定裝得進 V1，只需要讀得懂 V0。

第 207–212 行 `Peer`，`ev` 一樣包了 `Mutex`（常見錯誤第一個）。第 263–265 行 `Drop` 送 `Cmd::Close`。第 268 行 `local_ip`、第 276 行 `stun`。第 315 行 `run` 是題 2 的迴圈；第 356–361 行：

```rust
Ok(Cmd::Send(fast, bin, data)) => {
    let ch = if fast { u.as_mut() } else { r.as_mut() };
    match ch {
        Some(c) if open && data.len() <= MAX_MSG => {
            if fast && c.queue.len() > 64 { c.queue.pop_front(); }
            c.queue.push_back((bin, data));
        }
```

`'u'` 的佇列超過 64 則就丟最舊的：位置舊了就沒用了。第 373–400 行是題 2 的 `connect`；第 401 行 25 秒連不上就放棄。

`src/net/mp.rs` 第 464–484 行 `copy`、`paste`：設了環境變數 `VOXEL_NET_TEST`（第 438 行）時，碼改寫成資料夾裡的 `out.txt`、讀 `in.txt`，跟題 3 的測試模式一樣的想法。

第 595–599 行房主關房間：

```rust
pub fn close_room(&mut self) {
    for l in &self.links {
        send(l, &json!({"t": "bye", "why": "bye"}), false);
    }
    self.links.clear();
```

送完 bye 馬上 `clear()`，每條 `Peer` 都被丟掉，就是第 5 節說的情況。我把 voxel-Bevy 的 `rtc.rs` 原封不動拿出來，照這個順序測（送 bye、馬上丟掉 `Peer`）：

```text
21.6s 斷了 網路斷了
```

中間等 200 毫秒再丟掉，就變成：

```text
0.0s 收到 {"t":"bye","why":"bye"}
```

所以照現在的寫法，房主關房間時，客人大約 20 秒後看到「網路斷了」，而不是「房主關了房間」。這可以當 Day 30 的練習：讓 `run` 收到 `Close` 時，先把佇列裡的訊息寫出去、把封包送完，再關掉。

## 常見錯誤

### `Receiver` 不能放進資源

```text
error[E0277]: `std::sync::mpsc::Receiver<Ev>` cannot be shared between threads safely
  --> day24/examples/q3.rs:60:10
   |
60 | #[derive(Resource)]
   |          ^^^^^^^^ `std::sync::mpsc::Receiver<Ev>` cannot be shared between threads safely
   |
   = help: within `Net`, the trait `Sync` is not implemented for `std::sync::mpsc::Receiver<Ev>`
note: required because it appears within the type `Peer`
  --> day24/examples/q2.rs:40:5
   |
38 | pub struct Peer {
39 |     cmd: mpsc::Sender<Cmd>,
40 |     ev: mpsc::Receiver<Ev>,
   |     ^^^^^^^^^^^^^^^^^^^^^^ required by this field
```

Bevy 的資源可能同時被好幾條執行緒的系統讀（`Res<Net>`），所以要 `Sync`。`Receiver` 一次只能一個人收，不是 `Sync`。包一層 `Mutex<Receiver<Ev>>`，`poll` 時 `lock()` 再收。（`Sender` 從 Rust 1.72 起是 `Sync`，不用包。）

### 兩邊都主動握手

把 `start_dtls(!we_offer)` 寫成兩邊都 `true`：兩邊都在等對方回應自己的開場白，誰也不理誰。

```text
10.0s 小華：（斷了：連不上對方）
10.0s 小明：（斷了：連不上對方）
```

沒有錯誤訊息，只是一直連不上，最後被自己的計時器判斷失敗。一邊主動、一邊被動要講好；跟瀏覽器連時就看 SDP 裡的 `a=setup:`。

### 指紋不對

指紋放錯（測試時我把對方的指紋換成 32 個 0）：

```text
0.0s 小華：（斷了：連線出錯：remote sdp: remote fingerprint no match）
10.0s 小明：（斷了：連不上對方）
```

主動握手的客人一拿到房主的憑證就發現對不上，馬上斷掉；房主等不到下文，10 秒後放棄。這正是指紋的用途：就算有人攔截了互傳碼、搶先連過來，他拿不出指紋對得上的憑證。

### 太大的訊息塞住整條通道

第 5 節：太大的訊息交給 str0m 會一直失敗、卡在佇列最前面，後面的都送不出去。送之前就擋掉（或像昨天那樣拆小）。

### 送完 bye 馬上關掉

第 5 節和「對照 voxel-Bevy」：指令還在執行緒的 channel 裡，連線就關了。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3 -- host`、`cargo run --bin q3 -- guest` | `cargo run --example q3 -- host`、`cargo run --example q3 -- guest` |

今天的 `Cargo.toml` 多了 `str0m` 和 `arboard`。題 2 用 `#[path = "q1.rs"] mod q1;` 拿題 1 的 `pack` / `unpack`，題 3 用同樣的方法拿題 2 的 `Peer`：題 1 要先寫完，題 2 才跑得起來。昨天的三題沒有搬進 `src/`。

### 題 1：互傳碼

寫 `pack` 和 `unpack`。帳號、密碼、指紋是 str0m 每次亂數做的，所以 SDP 的字數每次可能差一兩個字。參考解答的輸出：

```text
帳號 16 字、密碼 22 字、指紋 32 bytes
邀請碼 120 字，開頭是 V1
同一份資料寫成 SDP：585 字、18 行
中間夾了 6 個換行還讀得回來：true
改掉第 30 個字：Err("這不是互傳碼，請整段複製再貼一次")
每個字都換成另外 63 種：7434 種改法，0 種讀出錯的內容，15 種讀出來跟原本一樣
少了最後 10 個字：Err("這不是互傳碼，請整段複製再貼一次")
貼成網址：Err("這不是互傳碼，請整段複製再貼一次")
回覆碼：answer = true，名字留下 "一二三四五六七八九十"
```

### 題 2：一條真的 WebRTC 連線

寫 `Peer::start` 和 `connect`。最後一行要等 20 秒左右。參考解答的輸出：

```text
小明的邀請碼：120 字
小華讀到邀請碼：是 小明 開的房間，要連 1 個位址
小明讀到回覆碼：是 小華 回的，answer = true
通道開了：小明 true、小華 true
從開房間到連上：1 秒內
小華收到：哈囉
小明收到：你好
走 'u' 的位置：{"t":"pos","x":1.5}
送 70000 bytes：（什麼都沒收到）
再送一則短的：還在嗎
小華按離開，小明收到：bye
小華直接關掉遊戲，小明 21 秒後才看到：（斷了：網路斷了）
```

### 題 3（挑戰）：兩個視窗連起來

寫 `take_code` 和 `talk`。`MINI_SHOT=shot.png cargo run --example q3`：房主自己開客人視窗、用檔案互傳碼，收到客人的位置 30 次就截圖，然後兩邊都關掉。參考解答的輸出：

```text
小明：邀請碼做好了（120 字）
小明：讀到 小華 的碼，開始連
小明：連上了
小明：收到 小華 的位置 30 次了
```

再開兩個終端機，一個 `-- host`、一個 `-- guest`，照第 6 節的流程按 V；方向鍵移動自己的方塊，對方的視窗裡會看到它動。在房主的視窗先按 V（剪貼簿裡還是自己的邀請碼）要看到：

```text
小明：這是邀請碼，不是回覆碼：請朋友貼你的邀請碼，再把他給的回覆碼貼回來
```

## 小結

- 直接連線前要先交換位址、暗號和指紋；voxel-Bevy 把它們裝進 120 字的互傳碼，讓玩家用聊天軟體互傳，不用伺服器。
- str0m 不碰網路：你開 socket、餵封包、照它說的時間叫它。整個迴圈放在自己的執行緒，遊戲透過 `Peer` 的 `send` / `poll` 跟它說話；放進 Bevy 資源的東西要 `Sync`。
- `'r'` 一定到、照順序，`'u'` 掉了就算了；太大的訊息先擋掉，離開前先說 bye，而且要等它送出去。

## 延伸閱讀

- [str0m 的文件](https://docs.rs/str0m/0.26.0/str0m/)（英文）：sans-IO 的迴圈怎麼寫
- [WebRTC for the Curious](https://webrtcforthecurious.com/)（英文）：信令、ICE、DTLS、SCTP 各在做什麼
- [arboard 的 `Clipboard`](https://docs.rs/arboard/3/arboard/struct.Clipboard.html)（英文）：Linux 上剪貼簿的內容放在最後複製的那個程式裡
