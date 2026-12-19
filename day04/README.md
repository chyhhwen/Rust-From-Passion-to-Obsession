# Day 4｜Resource：遊戲狀態放哪裡

[← Day 3](../day03/README.md)｜[課程總覽](../README.md)｜[Day 5 →](../day05/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 用 `#[derive(Resource)]` 定義整個遊戲只有一份的資料，用 `Res`、`ResMut` 讀和改。
- 用 `Local` 放只有一個系統自己用、跨幀要留著的變數。
- 親眼量到：兩個系統拿同一份資源就不能一起跑，拆開之後快一倍。

## 生活小故事：辦公室的白板

小明的公司把所有事情都寫在會議室的一塊大白板上：今天的會議、誰請假、這個月的業績、冰箱裡的便當是誰的。要改任何一項，都要進會議室拿白板筆。

會議室一次只能進一個人。業務要改業績、人資要改請假名單，兩件事根本不相干，人資還是得在門口等業務改完。

後來公司把白板拆成三塊：業績一塊放業務部、請假一塊放人資、便當一塊貼冰箱上。從此大家各改各的，不用排隊。

至於小明自己桌上的便利貼，「今天已經喝了幾杯咖啡」，只有他自己看、自己改，也不用掛到哪塊白板上。

| 故事裡 | Bevy 裡 |
| --- | --- |
| 全公司只有一塊的白板 | 資源（`Resource`）：整個遊戲只有一份 |
| 進去看白板 | `Res<T>`：只讀 |
| 拿白板筆改 | `ResMut<T>`：要改 |
| 會議室一次只能進一個人 | 有人在改的資源，別的系統不能同時碰 |
| 把白板拆成三塊 | 一份大資源拆成好幾份，系統只拿自己要的 |
| 桌上的便利貼 | `Local<T>`：只有這個系統自己的變數 |

## 原理

### 1. 資源：整個遊戲只有一份

```rust
#[derive(Resource)]
struct Clock {
    day: u32,
    tod: f32,
}
```

昨天的元件掛在實體上，一個實體一份；資源不掛在任何實體上，整個遊戲就這一份。時間、天氣、整個方塊世界、存檔設定，都是資源。

放進去有兩種寫法：

```rust
app.insert_resource(Clock { day: 1, tod: 0.25 }); // 自己給值
app.init_resource::<Clock>();                     // 用 Default 做一份
```

系統裡用 `Res<Clock>` 讀、`ResMut<Clock>` 改：

```rust
fn tick(mut clock: ResMut<Clock>) {
    clock.tod += 0.25;
}
```

`ResMut<Clock>` 用起來就像 `&mut Clock`，可以直接 `.tod += ...`。參數前面的 `mut` 不能少，因為要透過它改東西。

### 2. 先看它壞掉：一份大資源讓系統排隊

剛開始寫遊戲，最自然的做法是把所有狀態塞進一個 `Game`：

```rust
#[derive(Resource, Default)]
struct Game {
    tod: f32,
    rain: bool,
}

fn clock(mut g: ResMut<Game>) {
    sleep(Duration::from_millis(100)); // 假裝這要算 100 毫秒
    g.tod += 0.1;
}

fn weather(mut g: ResMut<Game>) {
    sleep(Duration::from_millis(100)); // 假裝這也要算 100 毫秒
    g.rain = !g.rain;
}

app.add_systems(Update, (clock, weather));
```

`clock` 只改時間、`weather` 只改天氣，兩件事不相干，又沒有 `.chain()`，照理說 Bevy 會用兩條執行緒同時跑（第 2 天）。跑 5 幀量一下：

```text
5 幀花了 1.01 秒
```

每幀 200 毫秒：兩個系統一個等另一個。因為兩個都拿 `ResMut<Game>`，Bevy 只看得到「兩個都要改 `Game`」，看不到它們改的是不同欄位，為了不讓兩邊同時改同一份資料，只好讓它們排隊。

把 `Game` 拆成 `Clock` 和 `Weather`，各自只拿自己的：

```text
5 幀花了 0.51 秒
```

每幀 100 毫秒，兩個系統真的同時跑了。我在 4 核心的雲端主機上各跑 3 次，拆開前三次都是 1.01 秒、拆開後三次都是 0.51 秒。

Bevy 決定誰能同時跑的規則很簡單：**兩個系統只要有一邊要改某份資源（或某種元件），另一邊又碰到它，就不能同時跑。** 只讀的 `Res` 可以很多個一起讀。

### 3. 系統只拿自己要的

所以寫系統的習慣是：

- 要讀就拿 `Res`，真的要改才拿 `ResMut`。
- 資源依「誰會一起改」來切，不要什麼都塞在同一份裡。
- 用不到的資源就不要放在參數裡，就算只是 `Res`，也會讓 Bevy 以為你需要它。

這不只關係到快慢。參數列就是這個系統的說明書：看到 `fn weather(w: ResMut<Weather>)`，就知道它只會動天氣，不用讀內容也知道它不會把時間改壞。

### 4. `Local`：只有自己看得到的變數

```rust
fn autosave(mut frames: Local<u32>, clock: Res<Clock>) {
    *frames += 1;
    if frames.is_multiple_of(4) {
        println!("存檔：第 {} 天", clock.day);
    }
}
```

`Local<u32>` 是這個系統自己的變數：一開始是 `u32` 的預設值 0，跨幀會留著，別的系統看不到。兩個系統各自寫 `Local<u32>`，是兩個不同的變數。

什麼時候用 `Local`、什麼時候用資源？只有這個系統在乎的，例如「上次存檔是幾幀前」，用 `Local`；別的系統也要看的，例如「現在幾點」，用資源。

## 對照 voxel-Bevy

voxel-Bevy 一開始就是第 2 節的寫法。README 的改動紀錄寫著 ECS 第 1 段（commit `92c3f72`）：

> 改成 ECS 第 1 段：原本一個大的 `Game` 拆成 21 份 Bevy 資源，原本 30 個系統都拿整個 `Game`，現在剩 10 個，其他只拿自己要的。

時間和天氣就是其中一份，`main.rs` 第 196–214 行：

```rust
/// 時間和天氣
#[derive(Resource)]
pub struct Clock {
    pub day: u32,
    pub tod: f32,
    pub weather: u8,
    pub rng: u32,
    // ……
}
```

`tod` 是 0 到 1，0.5 是中午，跟題 1 一樣。README 的截圖說明裡 `VOXEL_TOD=0.5` 是中午、`VOXEL_TOD=0.268` 是早上 6 點多，用的就是這個數字。

拆完之後 `Game` 還在，但意思變了。README「開發」那段寫：

> 新系統只拿自己要的資源。`Game` 是全部資源的組合，只給 `movement`、`interact`、`mp::system` 這些串起整個遊戲的系統用；拿太多 Bevy 就沒辦法讓系統一起跑。

「全部資源的組合」怎麼做，就是明天的 SystemParam。

`Local` 在 voxel-Bevy 裡也很常見。第 2 天看過的 `fps_log`（`main.rs` 第 500 行）用 `Local<(u32, f32, f32, u32, f32)>` 記這一秒的幀數、總時間、最慢一幀等五個數字，只有它自己要看，所以不放進資源。

## 常見錯誤

### 用 `Res` 去改

```text
error[E0594]: cannot assign to data in dereference of `bevy::bevy_ecs::change_detection::Res<'_, Clock>`
 --> day04/examples/zz1.rs:3:30
  |
3 | fn tick(clock: Res<Clock>) { clock.tod += 0.25; }
  |                              ^^^^^^^^^^^^^^^^^ cannot assign
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `bevy::bevy_ecs::change_detection::Res<'_, Clock>`
```

`Res` 只能讀。要改就換成 `mut clock: ResMut<Clock>`，兩個地方都要改：型別，還有參數前面的 `mut`。

### 忘了 `#[derive(Resource)]`

```text
error[E0277]: `Clock` is not a `Resource`
   --> day04/examples/zz2.rs:3:20
    |
  3 | fn tick(mut clock: ResMut<Clock>) { clock.tod += 0.25; }
    |                    ^^^^^^^^^^^^^ invalid `Resource`
    |
help: the trait `Resource` is not implemented for `Clock`
   --> day04/examples/zz2.rs:2:20
    |
  2 | #[derive(Default)] struct Clock { tod: f32 }
    |                    ^^^^^^^^^^^^
    = note: consider annotating `Clock` with `#[derive(Resource)]`
```

跟昨天忘了 `#[derive(Component)]` 的錯誤長得很像，看 `note:` 那行。

### 忘了放進 App

型別有 `#[derive(Resource)]`，但忘了 `init_resource` 或 `insert_resource`，編譯會過，跑起來才停在第 2 天看過的 `Resource does not exist`。訊息會說是哪個系統的哪個參數。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：一個遊戲時鐘

`Clock` 已經定義好了，`Default` 是第 1 天早上 6 點。寫三件事：

- `tick`：每一幀 `tod` 加 0.25（6 個小時）；大於等於 1 的時候減 1、`day` 加 1。
- `report`：印出「第 1 天 12:00」這樣的一行。小時是 `(clock.tod * 24.0) as u32`，`{:02}` 補成兩位數。
- `build()`：用 `init_resource` 放進 `Clock`，把 `tick` 加進 `Update`、`report` 加進 `Last`。

參考解答的輸出：

```text
第 1 天 12:00
第 1 天 18:00
第 2 天 00:00
第 2 天 06:00
第 2 天 12:00
```

### 題 2：兩個不相干的系統，為什麼不能一起跑

先直接跑一次，記下 5 幀花了幾秒。再把 `Game` 拆成 `Clock`、`Weather` 兩份資源，讓 `clock` 只拿 `Clock`、`weather` 只拿 `Weather`，再跑一次。

```text
5 幀花了 1.01 秒      ← 拆開前
5 幀花了 0.51 秒      ← 拆開後
```

你的電腦上數字可能差一點，但拆開後應該接近一半。做完之後試試看：

- 把 `weather` 的參數改回 `ResMut<Clock>`（雖然它沒用到），時間會變回來嗎？
- 改成 `Res<Clock>` 呢？兩個都只讀的話呢？

### 題 3（挑戰）：每 4 幀自動存檔一次

寫 `autosave`：用 `Local<u32>` 數這是第幾幀，是 4 的倍數時印出「存檔：第 N 天 HH:00」。`count_frames` 也有一個 `Local<u32>`，用來證明兩個系統的 `Local` 是分開的。

提示：`*frames += 1;`，判斷倍數用 `frames.is_multiple_of(4)`。

參考解答的輸出（節錄）：

```text
count_frames 數到 1
count_frames 數到 2
count_frames 數到 3
存檔：第 2 天 06:00
count_frames 數到 4
……
count_frames 數到 7
存檔：第 3 天 06:00
count_frames 數到 8
```

想一想：真的遊戲用「每幾幀」存檔好嗎？voxel-Bevy 是「每 5 秒」（`main.rs` 第 444 行的 `AutoSave(Timer::from_seconds(5.0, TimerMode::Repeating))`），為什麼？

## 小結

- 資源是整個遊戲只有一份的資料：`#[derive(Resource)]` 定義，`init_resource`、`insert_resource` 放進去，`Res` 讀、`ResMut` 改。
- 兩個系統只要有一邊改某份資源、另一邊又碰到它，就不能同時跑。資源依「誰會一起改」來切，系統只拿自己要的。
- `Local<T>` 是系統自己的變數，跨幀會留著，別的系統看不到。

## 延伸閱讀

- [Bevy 官方 Quick Start：Resources](https://bevy.org/learn/quick-start/getting-started/resources/)
- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `Local`
