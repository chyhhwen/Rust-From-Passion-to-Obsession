# Day 2｜App、系統和排程

[← Day 1](../day01/README.md)｜[課程總覽](../README.md)｜[Day 3 →](../day03/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 知道系統就是普通的函式：參數寫什麼，Bevy 就給它什麼。
- 用 `Startup`、`Update`、`Last` 決定系統什麼時候跑。
- 親眼看到沒排順序的系統亂跑，再用 `.chain()`、`.after()` 排好；用 `.run_if()` 讓系統有條件才跑。

## 生活小故事：班上的值日生

小明的班上每節下課都有值日生：一個擦黑板，一個在黑板角落寫日期，一個關窗戶。開學第一天，老師另外交代一件只做一次的事：每個人把名牌貼在桌上。

老師沒說誰先做，三個值日生就各做各的。關窗戶跟擦黑板誰先誰後都沒差，但有一天，寫日期的同學先寫好了，擦黑板的同學才走過來，順手把日期也擦掉了。

老師後來規定：擦黑板的人做完，寫日期的人才能動手。另外，下雨天才需要有人去走廊收傘；放學時，最後一個走的人負責關燈。

| 故事裡 | Bevy 裡 |
| --- | --- |
| 下課鐘每響一次 | 一幀：`app.update()` 跑一次 |
| 值日生 | 系統：一個普通的函式 |
| 開學第一天貼名牌 | `Startup`：第一幀跑一次 |
| 每節下課都要做的事 | `Update`：每一幀都跑 |
| 最後一個走的人關燈 | `Last`：每一幀最後才跑 |
| 老師沒說誰先做 | 沒排順序的系統，順序由 Bevy 決定 |
| 擦完黑板才寫日期 | `.chain()`、`.after()`、`.before()` |
| 下雨天才去收傘 | `.run_if()` |

## 原理

### 1. 系統就是函式

```rust
use bevy::diagnostic::FrameCount;

fn tick(frames: Res<FrameCount>) {
    println!("第 {} 幀", frames.0);
}
```

`tick` 沒有什麼特別的：一個普通的 Rust 函式。特別的是它的參數。`Res<FrameCount>` 的意思是「我要讀 `FrameCount` 這份資源」，Bevy 每一幀呼叫 `tick` 之前，會先去找 `FrameCount`、包成 `Res` 交給它。

你不用自己呼叫系統，也不用自己把資料傳進去。你只要用參數的型別說「我需要什麼」，剩下的 Bevy 做。系統可以收的參數有固定的幾種，這一週會一個一個遇到：

| 參數 | 意思 | 哪天講 |
| --- | --- | --- |
| `Res<T>`、`ResMut<T>` | 讀、改一份資源 | 第 4 天 |
| `Query<...>` | 找出有某些元件的實體 | 第 3 天 |
| `Commands` | 生出、拿掉實體（第 1 天放相機用過） | 第 3 天 |
| `Local<T>` | 只有這個系統自己的變數，跨幀會留著 | 第 4 天 |
| `MessageWriter<T>` | 送出一則訊息（第 1 天送 `AppExit` 用過） | 今天 |

寫了不在這張表上的型別（例如 `u32`），編譯就會失敗，見「常見錯誤」。

### 2. 排程：什麼時候跑

`add_systems` 的第一個參數是**排程**（schedule），說這個系統在每一幀的哪個時候跑。簡化過的一幀長這樣：

```text
第一幀才跑：Startup
每一幀都跑：PreUpdate → Update → PostUpdate → Last
```

- `Startup`：只在第一幀跑一次，用來放相機、讀設定、生出世界。
- `Update`：每一幀都跑，遊戲的規則幾乎都放這裡。
- `PreUpdate`、`PostUpdate`：Bevy 自己在這兩段處理輸入、算位置；除非要插在它們前後，不然不用碰。
- `Last`：每一幀最後才跑，適合放「這一幀做完了，記一下」的事，例如印幀數、關視窗前存檔。

`app.update()` 是「跑一幀」：第一次會先跑 `Startup`，再跑其他的。`app.run()` 則是一直跑，直到有人送出 `AppExit`。

今天的題目都不開視窗，用的是 `MinimalPlugins`：只有時間、幀數和工作執行緒。不用等視窗、不用 Xvfb，在終端機就看得到結果。

### 3. 先看它壞掉：沒排順序的系統

題 2 有三個系統，每個只印一行：

```rust
fn read_keys() { println!("1. 讀鍵盤"); }
fn move_player() { println!("2. 移動"); }
fn draw() { println!("3. 畫畫面"); }

app.add_plugins(MinimalPlugins).add_systems(Update, (draw, move_player, read_keys));
```

照理說一個遊戲每一幀應該「先讀鍵盤、再移動、最後畫畫面」。我們故意把 tuple 排成 `(draw, move_player, read_keys)`，跑起來是：

```text
--- 第 0 幀
2. 移動
3. 畫畫面
1. 讀鍵盤
--- 第 1 幀
2. 移動
3. 畫畫面
1. 讀鍵盤
--- 第 2 幀
3. 畫畫面
1. 讀鍵盤
2. 移動
```

順序既不是我們寫的那樣，也不是我們想要的那樣，連第 2 幀都跟前兩幀不一樣。我把同一個程式連跑 6 次，有 2 次第 0 幀印的是「2、1、3」。

原因是 Bevy 會用好幾條執行緒同時跑系統。三個系統沒有碰同一份資料，Bevy 就認為它們誰先誰後都可以，交給哪條執行緒先拿到就先跑。**tuple 裡寫的順序，不是執行的順序。**

在真的遊戲裡，這會變成很難抓的 bug：有時候這一幀移動用的是上一幀的按鍵，角色就慢一幀才反應；換一台核心數不同的電腦，問題可能出現、也可能消失。

### 4. 排好順序：`.chain()`、`.after()`、`.before()`

```rust
// 寫法一：.chain() 讓 tuple 照寫的順序一個接一個跑
app.add_systems(Update, (read_keys, move_player, draw).chain());

// 寫法二：分開加，用 .after() 說「我要排在誰後面」
app.add_systems(Update, (read_keys, move_player).chain());
app.add_systems(Update, draw.after(move_player));
```

- `.chain()`：tuple 裡的系統照寫的順序跑。
- `a.after(b)`：`a` 等 `b` 跑完才跑；`a.before(b)` 反過來。

只有**需要**順序的才排。排了順序的系統就不能同時跑，排得太多，Bevy 就只能一個一個跑，用不到多核心。第 4 天會看到 voxel-Bevy 為了讓系統能一起跑做了什麼，第 27 天會量它有沒有差。

### 5. 有條件才跑：`.run_if()`

```rust
app.add_systems(Last, fps_log.run_if(|| std::env::var_os("MINI_FPS").is_some()));
```

`.run_if()` 收一個回傳 `bool` 的函式（這裡是閉包），每一幀先問它，`true` 才跑這個系統。這個條件函式自己也可以收系統參數，例如 `|stage: Res<Stage>| *stage == Stage::Play`，第 6 天會用到。

Bevy 也準備了一些現成的條件，例如 `on_timer(Duration::from_secs(1))` 是「每過 1 秒才是 `true`」。

## 對照 voxel-Bevy

`main.rs` 第 456–494 行是 voxel-Bevy 所有的系統。中間那段（第 457–488 行）節錄如下：

```rust
.add_systems(Startup, (setup, mobview::setup, dropview::setup, fx::setup, weather::setup))
.add_systems(
    Update,
    (
        // 主畫面和載入：進遊戲之前只有它、天空、區塊和村民在動，其他的都等進去了才跑
        title::tick.run_if(not(playing)),
        (netui::typing, grab_cursor, petui::type_name, ui::keys, ui::panel_mouse, look).chain().run_if(playing),
        (stream_chunks, clock).chain(),
        (movement, interact, jobs::cast, combat_ui).chain().run_if(playing),
        simulate,
        // ……
    )
        .chain(),
)
```

注意最外層 tuple 最後的 `.chain()`：voxel-Bevy 的 `Update` 幾乎全部照寫的順序跑。好處是不會有第 3 節那種 bug；代價是系統不能同時跑。裡面每一小組再各自 `.run_if(playing)`：還在主畫面時（`not(playing)`）只有主畫面、天空和區塊在動。

不在這個大 tuple 裡的系統，就用 `.after()`、`.before()` 插進去（第 489–490 行）：

```rust
.add_systems(Update, sites::tick.after(stream_chunks).before(simulate))
.add_systems(Update, (shrine::tick, shrine::land).chain().after(stream_chunks).before(movement))
```

`sites::tick` 是「有人走近就蓋村子」，要在區塊載入（`stream_chunks`）之後、模擬世界（`simulate`）之前。

其他排程也都用到了（第 454–455、492–494 行）：

```rust
.add_systems(PreUpdate, wings::cam_restore)
.add_systems(PostUpdate, wings::cam_apply.before(bevy::transform::TransformSystems::Propagate))
.add_systems(Last, save_on_exit)
.add_systems(Last, fps_log.run_if(|| std::env::var_os("VOXEL_FPS").is_some()))
```

- 戴翅膀飛的時候，相機要拉到背後。它在 `PreUpdate` 把相機還原、在 `PostUpdate` 再拉到背後，而且要趕在 Bevy 算出最終位置（`TransformSystems::Propagate`）之前。
- `save_on_exit`：關視窗前存檔，放在 `Last`。
- `fps_log`：`VOXEL_FPS=1 cargo run` 才每秒印一行幀數。題 3 就是它的簡化版，原本的版本（第 500–512 行）還多算了平均、最慢一幀和超過 33 毫秒的幀數，第 27 天會用到。

## 常見錯誤

### 參數不是系統參數

```rust
fn tick(n: u32) {
    println!("{n}");
}
```

```text
error[E0277]: `fn(u32) {tick}` does not describe a valid system configuration
   --> day02/examples/zz1.rs:3:72
    |
  3 | fn main() { App::new().add_plugins(MinimalPlugins).add_systems(Update, tick).run(); }
    |                                                    -----------         ^^^^ invalid system configuration
    |                                                    |
    |                                                    required by a bound introduced by this call
    |
    = help: the trait `IntoSystem<(), (), _>` is not implemented for fn item `fn(u32) {tick}`
```

後面還有幾十行 `help:` 列出別的型別，可以不用看。重點是第一行：Bevy 不知道要拿什麼東西當 `u32` 傳給它。檢查每個參數是不是原理第 1 節那張表上的型別。

### 要的資源不存在

`FrameCount` 是 `MinimalPlugins`、`DefaultPlugins` 裡的 `FrameCountPlugin` 放進去的。忘了加外掛就直接 `app.update()`：

```text
thread 'TaskPool (1)' (15388) panicked at /root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_ecs-0.20.1/src/error/handler.rs:128:1:
Encountered an error in system `zz2::tick`: Parameter `Res<FrameCount>` failed validation: Resource does not exist
If this is an expected state, wrap the parameter in `Option<T>` and handle `None` when it happens, or wrap the parameter in `If<T>` to skip the system when it happens.
```

這個錯誤要跑起來才看得到，編譯不會擋。訊息說得很清楚：哪個系統（`zz2::tick`）、哪個參數（`Res<FrameCount>`）。

這門課在根目錄的 `Cargo.toml` 替 Bevy 開了 `debug` 功能。沒開的話，同一個錯誤只會印：

```text
Encountered an error in system `<Enable the debug feature to see the name>`: Parameter `<Enable the debug feature to see the name>` failed validation: Resource does not exist
```

你自己開新專案時，可以在 `Cargo.toml` 寫 `bevy = { version = "0.20.1", features = ["debug"] }`。

### 順序繞成一圈

```rust
app.add_systems(Update, (a.after(b), b.after(a)));
```

```text
Error when initializing schedule Update: schedule has 1 before/after cycle(s):
cycle 1: system `a` must run before itself
system `a`
 ... which must run before system `b`
 ... which must run before system `a`
```

`a` 要在 `b` 後面，`b` 又要在 `a` 後面，誰都不能先跑。這也是跑起來才發現。照訊息列的那一圈，拿掉其中一個 `.after()`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `MINI_FPS=1 cargo run --bin q3` | `MINI_FPS=1 cargo run --example q3` |

### 題 1：開始時跑一次、每一幀跑一次

寫兩個系統，再在 `build()` 裡把它們加進 App：

- `hello`：加進 `Startup`，印「世界準備好了」。
- `tick`：加進 `Update`，印「第 N 幀」，`N` 是 `frames.0`。

`main` 會呼叫三次 `app.update()`。參考解答的輸出：

```text
世界準備好了
第 0 幀
第 1 幀
第 2 幀
```

想一想：為什麼第一幀印的是 0，不是 1？（提示：`FrameCount` 在哪個排程加一？）

### 題 2：讓三個系統照順序跑

先不要改，直接 `cargo run --bin q2` 幾次，看看三行的順序。再用 `.chain()`，或 `.chain()` 加 `.after()`，讓每一幀都照「讀鍵盤 → 移動 → 畫畫面」的順序。參考解答的輸出：

```text
--- 第 0 幀
1. 讀鍵盤
2. 移動
3. 畫畫面
--- 第 1 幀
1. 讀鍵盤
2. 移動
3. 畫畫面
--- 第 2 幀
1. 讀鍵盤
2. 移動
3. 畫畫面
```

只看一次輸出不能證明順序對了：沒排好的時候，也可能剛好印對。多跑幾次都一樣才算。

### 題 3（挑戰）：有設 `MINI_FPS` 才每秒印一次幀數

這一題用 `app.run()` 一直跑，`stop_after_3s` 會在 3 秒後送出 `AppExit`。你要寫兩件事：

- `fps_log`：用 `Local<(u32, f32)>` 記「這一秒跑了幾幀、過了幾秒」，每一幀加上 `time.delta_secs()`，滿 1 秒就印 `[fps] 60 幀/秒` 這樣的一行，再把 `acc` 歸零（`*acc = default();`）。
- `build()`：把 `fps_log` 加進 `Last`，用 `.run_if()` 讓它只在環境變數 `MINI_FPS` 有設的時候跑。

Windows 的 PowerShell 要先打 `$env:MINI_FPS=1`，再 `cargo run --bin q3`。

參考解答的輸出（`MinimalPlugins` 設成每秒最多 60 幀）：

```text
[fps] 60 幀/秒
[fps] 59 幀/秒
跑完 3 秒
```

沒設 `MINI_FPS` 時只會印「跑完 3 秒」。想一想：第 3 秒的 `[fps]` 為什麼沒有印出來？

## 小結

- 系統是普通的函式，參數的型別告訴 Bevy 它需要什麼。
- `Startup` 只跑一次，`Update` 每一幀跑，`Last` 每一幀最後跑；`app.update()` 跑一幀，`app.run()` 一直跑到 `AppExit`。
- tuple 裡寫的順序不是執行的順序。需要順序的用 `.chain()`、`.after()`、`.before()` 排好；`.run_if()` 讓系統有條件才跑。

## 延伸閱讀

- [Bevy 官方 Quick Start：ECS](https://bevy.org/learn/quick-start/getting-started/ecs/)
- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `IntoScheduleConfigs`，看 `chain`、`after`、`run_if` 的說明
