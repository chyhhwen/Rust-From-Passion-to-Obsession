# Day 6｜主畫面、載入、在玩

[← Day 5](../day05/README.md)｜[課程總覽](../README.md)｜[Day 7 →](../day07/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 用一個 enum 資源加上 `run_if`，做出「主畫面 → 載入 → 在玩」三個階段。
- 用 Bevy 的 `States` 寫同一件事：`NextState`、`in_state`、`OnEnter`，以及「下一幀才換過去」。
- 知道什麼時候一個資源就夠，什麼時候值得用 `States`。

## 生活小故事：電影院的一場電影

電影院的一場電影分三段：進場、播預告、正片。每一段要做的事不一樣：進場時燈亮著、帶位員在走道上；播預告時燈暗一半；正片開始，燈全關、手機要關靜音。

最簡單的做法，是在放映室門口掛一塊牌子，寫著現在是哪一段。帶位員每次經過看一眼牌子，是「進場」才帶位。這一場電影只會往後走，不會從正片倒回進場。

大一點的影城，換段的時候要做的事更多：燈光、音響、清潔都要在「進入正片的那一刻」做一次。所以它們有一張流程表，翻到下一段之前，先把「離開這一段」「進入下一段」要做的事做完。牌子不是一翻就換，要等這一輪流程跑完，下一輪才是新的一段。

| 故事裡 | Bevy 裡 |
| --- | --- |
| 門口掛的牌子 | 一個 enum 資源：`Res<Stage>` |
| 帶位員看一眼牌子才做事 | `.run_if(playing)` |
| 一場只會往後走 | Title → Loading → Play，不會回頭 |
| 大影城的流程表 | Bevy 的 `States` |
| 「進入正片的那一刻」做一次 | `OnEnter(Stage::Play)` |
| 等這一輪跑完才換牌子 | `NextState::set` 下一幀才生效 |
| 離開進場時把走道的指示牌收掉 | `DespawnOnExit(Stage::Title)` |

## 原理

### 1. 一個 enum 資源就夠

```rust
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Title,
    Loading,
    Play,
}

fn playing(stage: Res<Stage>) -> bool {
    *stage == Stage::Play
}

app.insert_resource(Stage::Title)
    .add_systems(Update, (title.run_if(not(playing)), play.run_if(playing)).chain());
```

`playing` 是一個普通的系統，只是它回傳 `bool`，可以放進 `run_if`（第 2 天）。`not(playing)` 把它反過來。

要換階段，就是改資源：

```rust
fn title(mut stage: ResMut<Stage>, /* …… */) {
    // ……
    *stage = Stage::Loading;
}
```

改了就生效。題 1 的 `title` 和 `play` 有 `.chain()`，同一幀裡 `title` 把階段改成 `Play`，排在後面的 `play` 馬上就會跑：

```text
第 3 幀：載入 50%
第 4 幀：載入 100%
第 4 幀：在玩
```

### 2. Bevy 的 `States`

Bevy 有一套專門做這件事的工具：

```rust
use bevy::state::app::StatesPlugin;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stage {
    #[default]
    Title,
    Loading,
    Play,
}

app.add_plugins((MinimalPlugins, StatesPlugin))
    .init_state::<Stage>()
    .add_systems(OnEnter(Stage::Play), spawn_world)
    .add_systems(Update, play.run_if(in_state(Stage::Play)));
```

- `in_state(Stage::Play)`：Bevy 準備好的 `run_if` 條件，等於我們自己寫的 `playing`。
- `OnEnter(Stage::Play)`、`OnExit(Stage::Title)`：換階段的那一刻跑一次的排程。
- 換階段不是改 `State<Stage>`，而是寫 `ResMut<NextState<Stage>>` 的 `.set(Stage::Play)`。
- `MinimalPlugins` 沒有 `StatesPlugin`，要自己加；`DefaultPlugins` 已經有了。

### 3. 下一幀才換過去

題 2 用 `States` 寫一樣的事，輸出差了一幀：

```text
第 3 幀：載入 50%
第 4 幀：載入 100%
第 5 幀：進入 Play，生出世界
第 5 幀：在玩
```

第 4 幀 `loading` 呼叫了 `next.set(Stage::Play)`，但那一幀還是 `Loading`。Bevy 在每一幀開頭（`PreUpdate` 之後）有一個 `StateTransition` 排程，它看 `NextState` 有沒有東西：有的話先跑 `OnExit`、換階段、再跑 `OnEnter`。所以第 5 幀才進到 `Play`。

這一幀的延遲是故意的：整個遊戲在同一幀裡看到的階段都一樣，不會有一半的系統以為在載入、另一半以為在玩。

### 4. 離開時自己收乾淨

```rust
commands.spawn((Button("進入遊戲"), DespawnOnExit(Stage::Title)));
```

`DespawnOnExit(Stage::Title)` 是一個元件：掛著它的實體，在離開 `Title` 時會被 Bevy 自己拿掉。主畫面的按鈕、載入畫面的進度條都適合這樣做，不用自己寫一個系統去找出來拿掉。

### 5. 該用哪一個

| | 一個 enum 資源 | Bevy 的 `States` |
| --- | --- | --- |
| 換階段 | 改了馬上生效 | 下一幀開頭才生效 |
| 換階段時做一次的事 | 自己寫、自己判斷 | `OnEnter`、`OnExit` |
| 離開時收拾實體 | 自己找出來拿掉 | `DespawnOnExit` |
| 要多加的東西 | 沒有 | `StatesPlugin`、`#[derive(States)]` |

階段只會往前走、換的時候沒什麼要收拾，一個資源就夠了。階段會來回切換（例如暫停選單、商店畫面），而且每次進出都要做事，`States` 比較省事。

## 對照 voxel-Bevy

voxel-Bevy 選的是第 1 節的做法。`gui/title.rs` 第 7–34 行：

```rust
/// 現在在哪。只會往後走，進去了就不會回來（離開遊戲再開一次才會）
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Title,
    /// 按了「進入遊戲」，等載入
    Loading,
    Play,
}

/// 給 run_if 用：進遊戲了才跑的系統
pub fn playing(stage: Res<Stage>) -> bool {
    *stage == Stage::Play
}
```

註解「只會往後走」就是它不用 `States` 的理由：三個階段只會走一次，沒有要在進出時收拾的東西。主畫面的介面是一直在的，載入好了才把底色收起來。

第 2 天看過的系統清單裡，`title::tick.run_if(not(playing))` 和一整排 `.run_if(playing)` 都是用這個函式。README 也特別提醒：

> `main()` 裡的系統要玩的時候才跑的，都加了 `run_if(playing)`，新加的也要；主畫面時只有天空、區塊、村民和蓋東西的在動。

第一個階段是什麼，由 `Stage::first()`（第 16–29 行）決定：

```rust
pub fn first() -> Stage {
    let has = |k: &str| std::env::var_os(k).is_some();
    match std::env::var("VOXEL_DEMO").as_deref() {
        Ok("title") => Stage::Title,
        Ok("loading") => Stage::Loading,
        _ if has("VOXEL_SHOT") || has("VOXEL_NET_TEST") => Stage::Play,
        _ if has("VOXEL_NET_MSG") || has("VOXEL_IMPORTED") => Stage::Loading,
        _ => Stage::Title,
    }
}
```

截圖和連線測試不想按「進入遊戲」，就直接從 `Play` 開始；要拍主畫面的截圖，就用 `VOXEL_DEMO=title`。這也是用資源的好處：一開始放進什麼值，遊戲就從哪裡開始，不用等一幀。

`place/sites.rs` 第 319 行，「走近才蓋村子」的系統也看 `Stage`：

```rust
// 還沒進遊戲：一個接一個蓋完，不用隔半秒
if *stage != crate::Stage::Play {
    sites.wait = 0.0;
}
```

主畫面時世界已經在背景載入，村子也照樣蓋；進遊戲之後每隔半秒才找下一座要蓋的，還沒進遊戲就一座接一座蓋完。這種「一直都跑，只是做法看階段」的系統，就不是 `run_if` 能表達的，要在系統裡自己判斷。

## 常見錯誤

### 用了 `States` 卻沒加 `StatesPlugin`

```text
thread 'main' (23710) panicked at /root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_state-0.20.1/src/app.rs:102:67:
The `StateTransition` schedule is missing. Did you forget to add StatesPlugin or DefaultPlugins before calling init_state?
```

用 `MinimalPlugins` 時才會遇到。訊息說得很清楚，`add_plugins((MinimalPlugins, StatesPlugin))` 就好，而且要在 `init_state` 之前。

### `States` 少了 derive

```text
error[E0277]: the trait bound `Stage: Hash` is not satisfied
  --> day06/examples/zz2.rs:2:62
   |
 2 | #[derive(States, Default, Clone, PartialEq, Eq, Debug)] enum Stage { #[default] Title, Play }
   |                                                              ^^^^^ the trait `Hash` is not implemented for `Stage`
   |
note: required by a bound in `bevy::bevy_state::state::States`
```

`States` 要的 derive 比較多：`Default`、`Clone`、`PartialEq`、`Eq`、`Hash`、`Debug`。`note:` 那行列出了全部要求。

### 以為 `next.set` 馬上生效

在同一個系統裡 `next.set(Stage::Play)`，接著讀 `State<Stage>`，讀到的還是舊的階段。要等下一幀，見原理第 3 節。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：主畫面 → 載入 → 在玩（用一個 Resource）

寫兩個函式：

- `playing`：`Stage` 是 `Play` 時回傳 `true`。
- `title`：`Title` 的時候，第 2 幀印「按下進入遊戲」並換成 `Loading`，其他幀印「主畫面」；`Loading` 的時候，進度加 0.5、印出百分比，到 1 就換成 `Play`。

參考解答的輸出：

```text
第 0 幀：主畫面
第 1 幀：主畫面
第 2 幀：按下進入遊戲
第 3 幀：載入 50%
第 4 幀：載入 100%
第 4 幀：在玩
第 5 幀：在玩
第 6 幀：在玩
```

### 題 2：同一件事，用 Bevy 的 States

`main` 已經用 `init_state`、`in_state`、`OnEnter` 接好了，寫 `title` 和 `loading`，用 `next.set(...)` 換階段。參考解答的輸出：

```text
第 0 幀：主畫面
第 1 幀：主畫面
第 2 幀：按下進入遊戲
第 3 幀：載入 50%
第 4 幀：載入 100%
第 5 幀：進入 Play，生出世界
第 5 幀：在玩
第 6 幀：在玩
第 7 幀：在玩
```

跟題 1 比一比，「在玩」晚了一幀。用原理第 3 節解釋為什麼。

### 題 3（挑戰）：離開主畫面時，按鈕自己消失

寫 `spawn_title`：生出「進入遊戲」「離開」兩個 `Button`，每個都掛上 `DespawnOnExit(Stage::Title)`。參考解答的輸出：

```text
第 0 幀 Title：按鈕 ["進入遊戲", "離開"]，怪物 0 隻
第 1 幀 Title：按鈕 ["進入遊戲", "離開"]，怪物 0 隻
第 2 幀 Play：按鈕 []，怪物 3 隻
第 3 幀 Play：按鈕 []，怪物 3 隻
```

`report` 自己用 `Local<u32>` 數第幾幀，沒有用 `FrameCount`。我第一次寫的時候用了 `FrameCount`，印出來是從「第 1 幀」開始：`FrameCount` 也在 `Last` 加一，`report` 又放在 `Last`，兩個誰先跑不一定（第 2 天）。

想一想：拿掉 `DespawnOnExit`，改成在 `OnExit(Stage::Title)` 放一個系統自己拿掉按鈕，要怎麼寫？

## 小結

- 階段只會往前走時，一個 enum 資源加上 `run_if` 就夠了，改了馬上生效。
- Bevy 的 `States` 用 `NextState::set` 換階段，下一幀開頭的 `StateTransition` 才換過去，換的時候跑 `OnExit`、`OnEnter`。
- `DespawnOnExit` 讓實體在離開某個階段時自己消失。

## 延伸閱讀

- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `States`、`NextState`、`DespawnOnExit`
