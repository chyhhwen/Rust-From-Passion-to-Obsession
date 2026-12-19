# Day 14｜背景載入：AsyncComputeTaskPool

[← Day 13](../day13/README.md)｜[課程總覽](../README.md)｜[Day 15 →](../day15/README.md)

> 第二週：方塊世界　·　預計 1.5 小時

## 今天的目標

- 知道為什麼生地形、算光、做網格不能在系統裡直接做：一幀做太多事，畫面會卡住。
- 用 `AsyncComputeTaskPool` 把工作交給背景執行緒，每一幀用 `poll_once` 看一眼做好了沒有。
- 讓區塊跟著你載入、卸下：近的先讀、同時只讀幾塊、卸下時多留幾圈，最後畫出一個跟著相機長出來的世界。

## 生活小故事：餐廳的廚房

一家小餐廳只有一個服務生。客人點了炒飯，服務生走進廚房，自己炒完再端出來。這段時間外面的客人沒人招呼，想加水、想結帳都只能等。

後來老闆請了一個廚師。服務生把單子夾在出菜口就回到外場，一邊招呼客人，一邊每隔一陣子瞄一眼出菜口：菜好了就端出去，還沒好就繼續做別的事，不會站在出菜口等。

點單太多時，廚師一次只接四張單，其他的先排著；近的桌子先上菜。客人走了，桌子不馬上收，因為客人常常只是去一下洗手間。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 服務生自己進廚房炒 | 在系統裡直接生地形、做網格，這一幀卡住 |
| 單子夾在出菜口 | `pool.spawn(...)` 交給背景，拿到一個 `Task` |
| 瞄一眼出菜口，沒好就走 | `block_on(poll_once(task))`：做好了 `Some`，沒好 `None` |
| 站在出菜口等 | `block_on(task)`：一直等到做好，跟自己炒一樣卡 |
| 廚師一次只接四張單 | 同時只讀 `LOAD_TASKS` 塊 |
| 近的桌子先上菜 | 缺的區塊照距離排序，近的先讀 |
| 客人走了不馬上收桌子 | 卸下時多留 2 圈，在邊界來回走不會一直重讀 |

## 原理

### 1. 先看它壞掉：一幀做完

第 13 天題 3 在 `setup` 裡一次生 49 塊、算光、做網格，程式開起來前會停一下，沒人注意。可是之後你一邊走，新的區塊一邊要載入，如果也在系統裡直接做，就是遊戲玩到一半整個停住。

題 1 量了兩種寫法。一塊要做的事是生地形、算光、做網格：

```text
在主執行緒做：1 幀做完 49 塊（19463 面），最長的一幀 67 ms
交給背景做：263 幀做完 49 塊（19463 面），最長的一幀 1 ms
背景有 1 條執行緒
```

60 fps 一幀只有 16.7 ms。在主執行緒做，那一幀花了 67 ms，畫面停了四幀。交給背景做，每一幀都不到幾毫秒，主執行緒照常跑，區塊陸續到齊。（毫秒和幀數每次跑都不一樣，量了 4 次：一幀做完 40–67 ms，背景 263–396 幀。）

### 2. 交給背景

Bevy 有三個執行緒池，`AsyncComputeTaskPool` 是給「花幾幀都沒關係」的重活用的：

```rust
let pool = AsyncComputeTaskPool::get();
let task: Task<usize> = pool.spawn(async move { work(cp) });
```

- `spawn` 馬上回傳一個 `Task`，工作在背景執行緒上跑。
- `async move { ... }` 是要做的事。`move` 把用到的東西（這裡是 `cp`）帶進去，因為它可能比這個系統活得久。
- `Task` 要自己收好（放進資源），每一幀看一眼：

```rust
match block_on(poll_once(task)) {
    Some(faces) => { /* 做好了 */ }
    None => { /* 還沒好，下一幀再看 */ }
}
```

`poll_once` 只問一次「好了嗎」，`block_on` 讓這個問題在這裡得到答案。兩個合起來就是「瞄一眼，不等」。

題 1 印的「背景有 1 條執行緒」：Bevy 預設給 `AsyncComputeTaskPool` 四分之一的核心，最少 1 條、最多 4 條（`bevy_app` 的 `task_pool_plugin.rs`）。這台雲端主機 4 核，所以只有 1 條，49 塊是一塊一塊排隊做的；你的電腦核心多，會快一些。

### 3. 背景拿不到世界

背景執行緒跟主執行緒同時跑，主執行緒的世界可能正在改。Rust 不讓你把 `Res<Map>` 借進背景：

```rust
let task = pool.spawn(async move {
    let mut pad = Pad::copy(&map.0, cp); // 在背景抄
    // ……
});
```

```text
error[E0521]: borrowed data escapes outside of function
    |
138 |   fn start_meshing(mut ch: ResMut<Chunks>, map: Res<Map>, me: Single<&Transform, With<Me>>) {
    |                                            --- `map` is only valid in the function body
...
155 | |             let mut pad = Pad::copy(&map.0, cp);
    | |__________`map` escapes the function body here
    |            argument requires that `'1` must outlive `'static`
```

做法是**在主執行緒先抄一份**（第 13 天的 `Pad`：這一塊加四周各 16 格），把抄好的帶進背景。抄 48 × 64 × 48 格很快，算光和做網格才慢：

```rust
let pad = Pad::copy(&map.0, cp); // 主執行緒：抄
let task = pool.spawn(async move {
    let mut pad = pad;
    pad.light();                  // 背景：算光
    build(&pad, 1.0)              // 背景：做網格
});
```

這就是昨天的 `Area` 今天搬進 `src/light.rs` 時改成以一塊為中心的原因：每一塊可以分開抄、分開算。

### 4. 跟著你：要讀哪些、先讀哪些、什麼時候卸下

題 2 讓區塊跟著你。每一幀做三件事：

1. **收**：背景讀好的放進世界。
2. **讀**：算出你周圍該有、但還沒有的，照距離排好，最多 `LOAD_TASKS` 塊交給背景。
3. **卸**：太遠的拿掉。

要讀的範圍是「看得到的，再加旁邊一圈」：畫一塊要它旁邊八塊都在（光會跨區塊），所以看得到的邊上那塊，它外面那一圈也要先讀。

```text
要載入的範圍：61 塊（看得到的 29 塊，加旁邊一圈）
最先開始讀的 6 塊：[(0, 0), (-1, 0), (0, -1), (0, 1), (1, 0), (-1, -1)]
```

`(距離², 座標)` 這樣的 tuple 排序，先比距離，一樣近再比座標，每次跑順序都一樣。

### 5. 先看它壞掉：一離開就卸下

最直覺的卸下規則是「不在要讀的範圍裡就卸」。題 2 讓你往東走 6 塊，再在第 6、7 塊的邊界來回走 10 趟：

```text
不想要了就卸下：往東走 6 塊，讀了 115 塊、卸下 54 塊；再來回走 10 趟，又讀了 180 塊、卸下 180 塊
多留 2 圈才卸下：往東走 6 塊，讀了 115 塊、卸下 36 塊；再來回走 10 趟，又讀了 9 塊、卸下 9 塊
```

一離開就卸，每跨一次邊界就有 9 塊卸下、下一步又讀回來：10 趟 180 塊。多留 2 圈，只有第一次走到第 7 塊時讀了新的 9 塊，之後都還在。代價是多佔一點記憶體。

### 6. 一邊飛一邊畫

題 3 把題 2 的載入接上背景做網格：

- 一塊讀好了，它和旁邊八塊都標成「要重畫」（`pending`）。旁邊多了一塊，光和邊上的面都可能變。
- 每一幀從 `pending` 裡挑看得到、而且旁邊八塊都讀好的，近的先，最多 `MESH_TASKS` 塊抄一份 `Pad` 交給背景。
- 畫好的換掉舊的實體。畫到一半被卸下的，丟掉不用。

從上面往下看，看得到的 29 塊：

![題 3 的截圖：從高空往下看，載入的區塊排成一個圓](screenshots/q3.png)

四邊凸出來的是 (±3, 0)、(0, ±3)：3² + 0² = 9 剛好算看得到。

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。

`src/main.rs` 第 68–73 行：

```rust
pub(crate) const VIEW: i32 = 8;
/// 同時在背景讀(或生成)幾個區塊
const LOAD_TASKS: usize = 16;
/// 同時在背景畫幾個區塊
const MESH_TASKS: usize = 12;
```

視距 8 塊，載入的範圍大約 200 塊。

`src/voxel/chunks.rs` 第 21–41 行的 `in_view`、`wanted`、`around`、`whole` 跟題 2、題 3 一字不差，題目就是從這裡抄的。

第 86–145 行的 `stream_chunks` 是題 2 的 `stream`，多了兩件事：讀的時候先看存檔有沒有（第 44–46 行 `read_chunk`，第 20 天），卸下時改過的區塊要存起來（`chunk.dirty`）。收的那一段：

```rust
ch.loads.retain(|&cp, task| {
    let (dx, dz) = from(cp);
    if !wanted(dx, dz) {
        return false; // 讀到一半你走遠了
    }
    match block_on(poll_once(task)) {
        Some(c) => {
            got.push((cp, c));
            false
        }
        None => true,
    }
});
```

`retain` 回傳 `false` 就把這個 `Task` 從表裡拿掉。拿掉的 `Task` 被丟掉，背景還沒做的工作就取消了，所以「讀到一半你走遠了」不會浪費時間。卸下的範圍是 `(VIEW + 3)²`，比要讀的多 2 圈，跟題 2 一樣。

第 177–206 行的 `start_meshing`、第 219–251 行的 `finish_meshing` 是題 3 那兩個系統。抄 `Pad` 在主執行緒，算光和做網格在背景：

```rust
let pad = light::Pad::copy(&world, cp);
let task = pool.spawn(async move {
    let mut pad = pad;
    pad.light();
    mesh::build(&pad)
});
```

它的網格分不透明和半透明兩份（第 239 行），所以一塊有兩個實體；水和玻璃那份加了 `NotShadowCaster`，不擋太陽。

## 常見錯誤

### 忘了 move

```text
error[E0373]: async block may outlive the current function, but it borrows `cp`, which is owned by the current function
  --> day14/examples/q1.rs:61:39
   |
61 |         loads.0.insert(cp, pool.spawn(async { work(cp) }));
   |                                       ^^^^^        -- `cp` is borrowed here
   |                                       |
   |                                       may outlive borrowed value `cp`
help: to force the async block to take ownership of `cp` (and any other referenced variables), use the `move` keyword
```

照它說的加 `move`。

### 用 block_on(task) 等它做完

把 `block_on(poll_once(task))` 寫成 `block_on(task)`，編譯得過，可是主執行緒會站在那裡等：

```text
交給背景做：1 幀做完 49 塊（19463 面），最長的一幀 66 ms
```

跟在主執行緒自己做一樣卡，還多了交來交去的功夫。

### Task 沒收好

`pool.spawn(...)` 回傳的 `Task` 如果沒存起來，這一行結束它就被丟掉，工作跟著取消，結果永遠不會來。要放進資源（`HashMap<ChunkPos, Task<…>>`），每一幀拿出來看。

### 旁邊還沒讀好就畫

不檢查 `whole` 就畫，邊上那塊沒讀到的會當成石頭（第 11 天），等它讀好又要重畫一次。不會錯，只是白做；voxel-Bevy 的註解說以前就是這樣，「旁邊每多一塊就整個重畫」。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

`src/light.rs` 是昨天的光，改成以一塊為中心的 `Pad`（跟 voxel-Bevy 一樣）；`src/mesh.rs` 的 `build` 改吃 `Pad`；`src/tex.rs` 換成會乘上光的 `LitMaterial`。題 1、題 2 不開視窗，用 `app.update()` 一幀一幀跑。

### 題 1：交給背景做

寫 `start_loads` 和 `finish_loads`：第一幀把 49 塊都交給背景，之後每一幀看一眼，做好的算進 `Done`。參考解答的輸出（毫秒和幀數每次不一樣）：

```text
在主執行緒做：1 幀做完 49 塊（19463 面），最長的一幀 67 ms
交給背景做：263 幀做完 49 塊（19463 面），最長的一幀 1 ms
背景有 1 條執行緒
```

想一想：`work` 只把一塊放進世界，旁邊沒載入的當成石頭。跟旁邊都載入時比，畫出來的面會多還是少？

### 題 2：跟著你載入

寫 `stream`：收讀好的、讀缺的（照距離排，最多 `LOAD_TASKS` 塊）、卸太遠的（看 `keep_more` 決定用哪個規則）。`main` 每走一步就等到周圍都讀好。參考解答的輸出：

```text
要載入的範圍：61 塊（看得到的 29 塊，加旁邊一圈）
最先開始讀的 6 塊：[(0, 0), (-1, 0), (0, -1), (0, 1), (1, 0), (-1, -1)]
不想要了就卸下：往東走 6 塊，讀了 115 塊、卸下 54 塊；再來回走 10 趟，又讀了 180 塊、卸下 180 塊
多留 2 圈才卸下：往東走 6 塊，讀了 115 塊、卸下 36 塊；再來回走 10 趟，又讀了 9 塊、卸下 9 塊
```

### 題 3（挑戰）：一邊飛一邊畫

`stream` 寫好了（題 2 的，多了標記重畫和拿掉實體）。你要寫 `start_meshing` 和 `finish_meshing`。開起來從高空往下看，點一下畫面抓住滑鼠，按 W 往前飛，新的區塊會一塊一塊出現。`MINI_SHOT=shot.png` 會在看得到的都畫好之後截圖再結束。參考解答的輸出：

```text
看得到的 29 塊都畫好了，一共讀了 61 塊
```

截圖就是原理第 6 節那張。

想一想：`finish_meshing` 為什麼要檢查「這塊還在世界裡嗎」？

## 小結

- 重活交給 `AsyncComputeTaskPool::get().spawn(async move { ... })`，`Task` 收進資源，每一幀用 `block_on(poll_once(task))` 看一眼，不等。
- 背景拿不到世界：在主執行緒抄一份需要的（`Pad`）帶進去。
- 跟著你載入：近的先、同時只讀幾塊、卸下時多留幾圈；旁邊八塊都讀好了才畫。

## 延伸閱讀

- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `AsyncComputeTaskPool`、`Task`、`poll_once`、`TaskPoolPlugin`
- [The Rust Programming Language：Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)（英文）
