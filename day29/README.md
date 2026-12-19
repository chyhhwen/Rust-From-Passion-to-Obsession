# Day 29｜專案日：完整的迷你方塊世界

[← Day 28](../day28/README.md)｜[課程總覽](../README.md)｜[Day 30 →](../day30/README.md)

> 結業　·　預計 3 小時

## 今天的目標

- 把四週做的東西接成一個完整的遊戲：走路、讀區塊、怪物、挖和放、存檔、天色、量幀數。
- 把一個越寫越長的檔，拆成「一件事一個檔」，`main.rs` 只負責接起來。
- 拆開之後，不碰視窗的部分可以單獨測試。

## 生活小故事：搬家打包

小婷要搬家。一開始她把東西全部丟進一個大紙箱：衣服、碗盤、書、充電線。到了新家，要找一條充電線就得把整箱倒出來。

第二次搬家，她一個房間一個箱子，箱子上寫「廚房」「書房」「衣櫃」，每個箱子裡再放一張清單。搬家工人照箱子上的字直接搬到對的房間，她只要在門口說「廚房的放這裡」。

要加一個新房間（嬰兒房），就多一個箱子、多一張清單，其他箱子都不用打開。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 一個大紙箱 | 一個 300 行的 `main.rs` |
| 一個房間一個箱子 | 一件事一個檔：`dig.rs`、`save.rs`、`fps.rs`、`shot.rs` |
| 箱子裡的清單 | 每個檔最後的 `Plugin`：要放哪些資源、哪些系統 |
| 在門口說「放這裡」 | `main.rs` 的 `add_plugins((...))` |
| 加一個房間 | 加一個檔、`main.rs` 多一行 |

## 原理

### 1. 四週接起來

今天的 `src/` 是前 28 天的參考解答：

| 模組 | 哪一天 | 做什麼 |
| --- | --- | --- |
| `world`、`block`、`terrain` | 8–10 | 區塊、方塊、地形 |
| `light`、`mesh`、`tex` | 11–13 | 光、網格、材質陣列 |
| `stream` | 14 | 背景讀區塊、背景畫 |
| `physics`、`walk` | 15–16 | 碰撞、走路、相機 |
| `path`、`mobs` | 17–18、26 | 找路、怪物 |
| `save` | 20–21 | 存檔格式、寫檔 |
| `sky` | 28 | 天色放在 storage buffer（今天搬進來） |

題 1 把它們接起來，再加上第 19 天的挖和放、第 21 天的存檔、第 27 天的 `fps_log`，全部寫在一個檔：

```rust
.add_plugins((StreamPlugin, WalkPlugin, MobsPlugin, SkyPlugin))
.insert_resource(SaveDir(dir))
.init_resource::<Edits>()
.add_systems(Startup, setup)
.add_systems(Update, (dig, shot))
.add_systems(Last, autosave)
.add_systems(Last, fps_log.run_if(|| std::env::var_os("MINI_FPS").is_some()))
```

`MINI_SHOT=shot.png` 時，自己往前走 128 步（2 秒），往下看挖 3 格、放 1 格，看得到的區塊都重畫好了才截圖：

```text
走完 128 步：腳在 (-7.70, 18.93, 21.70)
挖掉 [-9, 18, 22] 的草地
挖掉 [-10, 18, 22] 的泥土
挖掉 [-10, 17, 22] 的泥土
在 [-9, 19, 22] 放了石頭
挖了 3 格、放了 1 格，改過的區塊 1 塊
```

第 15、16 天說過，物理在 `FixedUpdate`、停在固定的步數，所以每次跑都走到同一個地方、挖到同樣的格子。

![題 1 的截圖：黃昏的山谷，兩隻怪物朝你走來](screenshots/q1.png)

挖或放之後要做三件事，少一件都會出問題：

1. 改世界（`map.0.set`）；
2. 把這一塊和旁邊的區塊排去重畫（光和面都會跨區塊，第 13 天）；
3. 記下這一塊改過了，等一下存檔（第 20 天只存改過的）。

### 2. 一個檔太長了

題 1 寫完是 300 多行。要改存檔的時候，得在挖方塊、量幀數、截圖中間找到存檔那幾行；`use` 也全部擠在最上面，看不出哪一行是給誰用的。

拆法：**一件事一個檔，每個檔最後一個 Plugin**。

```text
examples/q2/
  main.rs   接起來（50 行）
  dig.rs    挖和放（DigPlugin）
  save.rs   存檔（SavePlugin）
  fps.rs    量幀數（FpsPlugin）
  shot.rs   截圖（ShotPlugin）
```

`main.rs` 用 `mod dig;` 宣告，Rust 就會去讀同一個資料夾的 `dig.rs`。每個檔最後：

```rust
pub struct DigPlugin;

impl Plugin for DigPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Edits>().add_systems(Update, dig);
    }
}
```

Plugin 可以帶設定：存檔的資料夾放在 `SavePlugin { dir }` 裡，`main.rs` 決定存在哪，`save.rs` 不用知道。`ShotPlugin` 在沒設 `MINI_SHOT` 時什麼都不加：「只有測試才用的東西」整個關在一個檔裡。

拆完的 `main.rs`：

```rust
.add_plugins((StreamPlugin, WalkPlugin, MobsPlugin, SkyPlugin))
.add_plugins((
    dig::DigPlugin,
    save::SavePlugin { dir: std::env::temp_dir().join("mini-world-day29") },
    fps::FpsPlugin,
    shot::ShotPlugin,
))
```

檔案之間要用的東西才 `pub`：`shot.rs` 要呼叫 `dig::act`、讀 `Edits`，所以這兩個是 `pub`；`target`、`touches` 只有 `dig.rs` 自己用，就不加。`use crate::dig::Edits;` 的 `crate` 是這個執行檔本身（`examples/q2/`），`day29::` 才是 `src/` 那個函式庫。

拆完跑出來的輸出跟題 1 一模一樣：拆檔只是搬家，東西沒變。

### 3. 拆開之後才測得到

`dig.rs` 不碰視窗、不碰滑鼠（滑鼠的部分只在 `dig` 系統裡，`act` 只要地圖、玩家和面向）。題 3 用 `#[path]` 借題 2 的 `dig.rs`，在平地上測：

```rust
#[path = "../q2/dig.rs"]
mod dig;
```

```text
running 4 tests
test tests::cannot_place_inside_me ... ok
test tests::dig_then_place ... ok
test tests::edge_redraws_neighbor ... ok
test tests::nothing_in_the_sky ... ok
```

`edge_redraws_neighbor` 測的是上面說的第 2、3 件事：挖在 x = 15（區塊的邊上），自己那塊和隔壁那塊都要重畫，但只有自己那塊要存檔。在一個 300 行、全部擠在 `main` 附近的檔裡，這種測試很難寫。

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。

commit `a7efcef`（訊息寫「split main」）把 `src/main.rs` 從 3,512 行拆到 862 行，README 的更新紀錄寫著：

> 拆開 `main.rs`：從 3,512 行剩 862 行，移動、互動、區塊、時間天空、畫面文字、存檔、新手引導、截圖場景各自一個檔，程式內容沒改。

「程式內容沒改」跟題 2 一樣：拆檔只是搬家。後來又再整理成資料夾：現在 `src/` 有 73 個檔，`main.rs` 898 行。第 7–19 行：

```rust
// 一個資料夾一類,裡面有哪些檔看各自的 mod.rs
mod art;
mod audio;
mod dev;
mod gui;
mod item;
mod mob;
mod net;
mod place;
mod play;
mod sky;
mod storage;
mod voxel;
```

每個資料夾的 `mod.rs` 開頭一行說這一類是什麼，例如 `src/mob/mod.rs`：「會動的：怪物和 Boss、寵物和野生動物、村民，還有牠們畫在畫面上的樣子。」第 21–33 行再用 `use` 取短名字，到處寫 `crate::mobs`、`crate::world`，不用管檔案在哪個資料夾。

voxel-Bevy 跟題 2 不一樣的地方：它**沒有**每個檔一個 Plugin。系統搬到各自的檔，但全部在 `main()`（第 418 行起）裡用 `add_systems` 排好順序，第 457–488 行是一大串 `.chain()`：

```rust
(stream_chunks, clock).chain(),
(movement, interact, jobs::cast, combat_ui).chain().run_if(playing),
simulate,
(farming, tick_drops, mp::system, mobview::sync, dropview::sync).chain().run_if(playing),
(people::sync, start_meshing, finish_meshing).chain(),
```

兩種都可以，各有好處：

- **每個檔一個 Plugin**（題 2）：加一個功能只要加一個檔、`main.rs` 多一行；可是系統之間的先後順序分散在各個檔，要看整個一幀怎麼跑，得每個檔都打開。
- **順序全部寫在 `main()`**（voxel-Bevy）：一幀裡誰先誰後，在一個地方就看得完；遊戲有幾十個系統彼此有先後關係時，這比較不容易排錯。

## 常見錯誤

### 拆檔的時候順便改程式

拆檔和改程式混在一起，壞了不知道是哪一步弄壞的。先拆、跑一次確定輸出一樣（題 2 和題 1 的輸出逐行比對），再改。

### 每個東西都加 `pub`

全部 `pub` 等於沒拆：任何檔都能伸手進來改。先不加，編譯器說別的檔用不到時，才把那一個加上 `pub`。

### Plugin 裡忘了放資源

`DigPlugin` 只加了 `dig` 系統，忘了 `init_resource::<Edits>()`，第一次跑到 `dig` 就 panic：

```text
Encountered an error in system `q2::dig::dig`: Parameter `ResMut<Edits>` failed validation: Resource does not exist
```

每個 Plugin 自己用到的資源，自己放。

### `mod` 宣告了，檔名對不上

`mod dig;` 會找 `dig.rs` 或 `dig/mod.rs`。檔名打錯，錯誤訊息是 `file not found for module`，`help:` 會列出它找了哪兩個路徑。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo test --bin q3 -- --test-threads=1` | `cargo test --example q3 -- --test-threads=1` |

題 2、題 3 是資料夾：參考解答在 `examples/q2/`、`examples/q3/`，練習在 `src/bin/q2/`、`src/bin/q3/`。`src/` 多了 `sky.rs`（第 28 天題 2）。存檔放在暫存資料夾的 `mini-world-day29`。

### 題 1：完整的迷你方塊世界（一個檔）

寫 `act` 和 `autosave`。`MINI_SHOT=shot.png cargo run --example q1` 的輸出：

```text
走完 128 步：腳在 (-7.70, 18.93, 21.70)
挖掉 [-9, 18, 22] 的草地
挖掉 [-10, 18, 22] 的泥土
挖掉 [-10, 17, 22] 的泥土
在 [-9, 19, 22] 放了石頭
挖了 3 格、放了 1 格，改過的區塊 1 塊
```

### 題 2：拆成好幾個檔

系統和函式都已經搬到各自的檔了，你要寫四個檔最後的 `Plugin::build`。`MINI_SHOT=shot.png cargo run --example q2` 的輸出跟題 1 一樣：

```text
走完 128 步：腳在 (-7.70, 18.93, 21.70)
挖掉 [-9, 18, 22] 的草地
挖掉 [-10, 18, 22] 的泥土
挖掉 [-10, 17, 22] 的泥土
在 [-9, 19, 22] 放了石頭
挖了 3 格、放了 1 格，改過的區塊 1 塊
```

想多練一次：把你自己第 18 天題 3 的 `main` 也這樣拆開。

### 題 3（挑戰）：拆開之後才測得到

寫 `dig_then_place`、`cannot_place_inside_me`、`edge_redraws_neighbor` 三個測試的內容。這一題用的是你在題 2 的 `src/bin/q2/dig.rs`。參考解答的輸出：

```text
running 4 tests
test tests::cannot_place_inside_me ... ok
test tests::dig_then_place ... ok
test tests::edge_redraws_neighbor ... ok
test tests::nothing_in_the_sky ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## 小結

- 前 28 天的東西各自是一個模組或 Plugin，接起來就是一個完整的遊戲；改世界要記得「改、重畫、記下來存檔」三件事。
- 一件事一個檔、每個檔一個 Plugin，`main.rs` 只負責接起來；拆檔只是搬家，輸出要一模一樣。
- 拆開之後，不碰視窗的部分可以單獨測試。

## 延伸閱讀

- [The Rust Programming Language：Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)（英文）
- [Bevy 的 `Plugin`](https://docs.rs/bevy/0.20.1/bevy/app/trait.Plugin.html)（英文）
