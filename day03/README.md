# Day 3｜Entity 和 Component：怪物是一個實體

[← Day 2](../day02/README.md)｜[課程總覽](../README.md)｜[Day 4 →](../day04/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 用 `#[derive(Component)]` 定義元件，用 `commands.spawn` 生出一個有好幾個元件的實體。
- 用 `Query` 找出「有某些元件」的實體，用 `With`、`Without` 篩選。
- 看懂 B0001 錯誤：兩個參數可能改到同一個元件時，Bevy 為什麼不讓你跑。

## 生活小故事：運動會的號碼布

學校開運動會，每個參賽的人領一張號碼布，上面只有一個數字。號碼布本身不說你是誰、參加什麼。

報名不同項目的人，號碼布旁邊再別上不同顏色的貼紙：紅色是跑步、藍色是跳遠、黃色是拔河。小明報了跑步和拔河，所以他別了紅色和黃色兩張。

廣播喊：「別紅色貼紙的，到跑道集合！」跑步的人就都過去了，不用一個一個點名。

有一年，跑步的裁判和跳遠的裁判同時拿著成績單在改。有個同學兩項都報了，兩位裁判同時改他那一頁，最後寫上去的蓋掉了先寫的。後來大會規定：同一頁成績單同時只能有一個人改，除非兩位裁判能保證手上的名單沒有重複的人。

| 故事裡 | Bevy 裡 |
| --- | --- |
| 號碼布上的數字 | 實體（`Entity`）：只是一個編號 |
| 別在旁邊的貼紙 | 元件（`Component`）：掛在實體上的資料 |
| 去領號碼布、別上貼紙 | `commands.spawn((A, B, C))` |
| 「別紅色貼紙的到跑道集合」 | `Query<&Transform, With<Mob>>` |
| 兩位裁判改同一頁成績單 | 兩個參數都要改同一個元件：B0001 錯誤 |
| 保證兩邊的名單沒有重複 | `Without<T>`：這邊的實體一定沒有 `T` |

## 原理

### 1. 元件就是一個 struct

```rust
#[derive(Component)]
struct Mob;

#[derive(Component)]
struct Speed(f32);
```

任何 struct、enum 加上 `#[derive(Component)]` 就能掛在實體上。`Mob` 沒有欄位，只用來說「這個實體是怪物」，這種元件叫**標記**（marker）。

Bevy 自己也準備了很多元件，今天會用到兩個：

- `Transform`：位置、旋轉、縮放。`translation` 是位置，型別是 `Vec3`。
- `Name`：一個名字，印出來比較好認。

### 2. 生出實體：`commands.spawn`

```rust
fn spawn_mobs(mut commands: Commands) {
    commands.spawn((Mob, Name::new("赤鬼"), Speed(1.0), Transform::from_xyz(0.0, 0.0, 0.0)));
}
```

`spawn` 收一個 tuple，tuple 裡的元件全部掛在同一個新實體上。實體本身沒有「種類」：一個實體是不是怪物，只看它身上有沒有 `Mob`。

`Commands` 不會馬上生出實體，它先把「要生一個實體」記下來，等這個系統跑完、到了下一個同步點才真的做。題 3 會看到這件事的影響。

### 3. 找出實體：`Query`

```rust
fn walk(mut mobs: Query<(&mut Transform, &Speed), With<Mob>>) {
    for (mut t, speed) in &mut mobs {
        t.translation.z += speed.0;
    }
}
```

`Query` 的角括號裡有兩個位置：

- 第一個是**要拿的元件**：`&T` 只讀，`&mut T` 要改。拿兩個以上就寫成 tuple。
- 第二個是**篩選**，可以不寫：`With<Mob>` 是「身上要有 `Mob`，但我不需要讀它」，`Without<Player>` 是「身上不能有 `Player`」。兩個以上也寫成 tuple，例如 `(With<Player>, Without<Mob>)`。

一個實體要同時有 `Transform`、`Speed`、`Mob`，才會被這個 `Query` 找到。少了任何一個，迴圈就不會經過它。

`for ... in &mut mobs` 走過每一個找到的實體。只讀的時候寫 `for ... in &mobs`。

### 4. 先看它壞掉：兩個參數都碰到 `Transform`

題 2 想讓怪物往玩家走，所以要讀玩家的位置、改怪物的位置：

```rust
fn chase(player: Query<&Transform, With<Player>>, mut mobs: Query<&mut Transform, With<Mob>>) {
    // ……
}
```

編譯會過，一跑就停下來：

```text
thread 'main' (19095) panicked at /root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_ecs-0.20.1/src/query/state.rs:216:13:
error[B0001]: Query<&mut Transform, With<Mob>> in system q2::chase accesses component(s) Transform in a way that conflicts with a previous system parameter. Consider using `Without<T>` to create disjoint Queries or merging conflicting Queries into a `ParamSet`. See: https://bevy.org/learn/errors/b0001
```

我們知道玩家不是怪物，但 Bevy 不知道：在它看來，可能有一個實體同時有 `Player` 和 `Mob`。那個實體的 `Transform` 就會被一個參數讀、另一個參數改，等於同一時間有一個 `&` 和一個 `&mut` 指向同一筆資料。這正是 Rust 借用規則不允許的事（「從入門到放棄」第 8 天）。

Rust 編譯器看不到 Query 裡面會找到哪些實體，所以這個檢查是 Bevy 在**第一次跑這個系統時**做的，這也是為什麼編譯會過。

修法是跟 Bevy 保證兩邊不會重疊：

```rust
fn chase(player: Single<&Transform, (With<Player>, Without<Mob>)>, mut mobs: Query<&mut Transform, With<Mob>>) {
    let p = player.translation;
    // ……
}
```

`Without<Mob>` 說「玩家這邊的實體一定沒有 `Mob`」，兩邊就不可能碰到同一個 `Transform`。

### 5. 只有一個的時候：`Single`

玩家只有一個，用 `Query` 還要 `.single()` 再處理錯誤。`Single<&Transform, With<Player>>` 直接拿到那一個，可以像 `&Transform` 一樣用。

要小心的是：`Single` 找不到、或找到兩個以上時，Bevy 會**靜靜地跳過整個系統**，不會報錯（見「常見錯誤」）。

## 對照 voxel-Bevy

voxel-Bevy 一開始不是用實體做怪物的。它的 README 改動紀錄裡，ECS 改了五段才改完，第 2 段（commit `50e274c`）是「怪物和箭變成實體，模型和血條掛在怪物身上，打倒就跟著拿掉」。

現在 `mob/mobs.rs` 第 336–337 行的怪物就是一個元件：

```rust
#[derive(Clone, Debug, bevy::prelude::Component)]
pub struct Mob {
```

只要讀怪物的系統，就像我們一樣拿 `Query<&Mob>`。`gui/bossbar.rs` 第 118–130 行是畫面最上面的 Boss 血條：

```rust
pub fn update(
    time: Res<Time>,
    mut seen: ResMut<Seen>,
    me: Single<&GlobalTransform, With<Me>>,
    mob_q: Query<&Mob>,
    mut bar: Single<&mut Visibility, With<BossBar>>,
    mut name: Single<&mut Text, (With<BossName>, Without<BossNum>)>,
    mut num: Single<&mut Text, (With<BossNum>, Without<BossName>)>,
    mut fill: Single<(&mut Node, &mut BackgroundColor), (With<BossFill>, Without<BossFrame>)>,
    mut frame: Single<&mut BorderColor, With<BossFrame>>,
    mut toast: Single<&mut Node, (With<crate::ui::ToastRow>, Without<BossFill>)>,
) {
```

這就是第 4 節的修法，一次用了好幾組：Boss 的名字和血量數字都是一段 `Text`，兩個都要改，所以名字那邊寫 `Without<BossNum>`、數字那邊寫 `Without<BossName>`，讓 Bevy 知道它們不會是同一段字。少寫任何一個 `Without`，這個系統就會停在 B0001。

`me: Single<&GlobalTransform, With<Me>>` 是自己：只有一個，用 `Single`。

## 常見錯誤

### 忘了 `#[derive(Component)]`

```text
error[E0277]: `Speed` is not a `Bundle`
   --> day03/examples/zz1.rs:3:37
    |
  3 | fn setup(mut c: Commands) { c.spawn(Speed(1.0)); }
    |                               ----- ^^^^^^^^^^ invalid `Bundle`
    |                               |
    |                               required by a bound introduced by this call
    |
help: the trait `bevy::bevy_ecs::component::Component` is not implemented for `Speed`
   --> day03/examples/zz1.rs:2:1
    |
  2 | struct Speed(f32);
    | ^^^^^^^^^^^^
    = note: consider annotating `Speed` with `#[derive(Component)]` or `#[derive(Bundle)]`
```

`note:` 那行就是解法。後面還會列一長串「其他實作了 `Component` 的型別」，不用看。

### B0001：兩個參數可能碰到同一個元件

見原理第 4 節。看到 `in a way that conflicts with a previous system parameter`，就找出訊息裡說的那個元件，替其中一邊加上 `Without<T>`。

### `Single` 找不到，系統靜靜地不跑

```rust
fn follow(p: Single<&Transform, With<Player>>) {
    println!("玩家在 {}", p.translation);
}
```

世界裡還沒有 `Player` 時，跑兩幀的結果是：

```text
跑完兩幀
```

`follow` 一次都沒跑，也沒有任何錯誤或警告。玩家還沒生出來、或不小心生了兩個，都會這樣。如果「找不到」是錯誤，就改用 `Query` 加 `.single()`，自己處理 `Err`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：生出三隻方塊怪，讓牠們每一幀往前走

寫兩個系統：

- `spawn_mobs`：生出赤鬼（x = 0、速度 1）、天狗（x = 2、速度 2）、雪女（x = 4、速度 3），每隻都有 `Mob`、`Name`、`Speed`、`Transform`。
- `walk`：每一幀讓每隻怪物的 z 加上牠的速度。

參考解答的輸出：

```text
--- 第 0 幀
赤鬼：x = 0, z = 1
天狗：x = 2, z = 2
雪女：x = 4, z = 3
--- 第 1 幀
赤鬼：x = 0, z = 2
天狗：x = 2, z = 4
雪女：x = 4, z = 6
--- 第 2 幀
赤鬼：x = 0, z = 3
天狗：x = 2, z = 6
雪女：x = 4, z = 9
```

想一想：`Startup` 生出來的怪物，為什麼第 0 幀的 `walk` 就找得到？（提示：`Startup` 跑完到 `Update` 之前，Bevy 會把 `Commands` 記下來的事做完。）

真的遊戲裡，速度要乘上 `time.delta_secs()`，不然電腦越快怪物走越快。今天先不乘，讓每次跑的輸出都一樣。

### 題 2：怪物往玩家靠近

練習檔已經寫好了，直接跑會停在 B0001。讀錯誤訊息，改 `chase` 的參數讓它跑得起來，函式裡面的程式不用改。參考解答的輸出：

```text
赤鬼：離玩家 4 格
赤鬼：離玩家 3 格
赤鬼：離玩家 2 格
```

做完之後，把玩家那邊改成用 `Single`，再拿掉 `Without<Mob>` 跑一次，看看錯誤訊息有沒有變。

### 題 3（挑戰）：打倒的怪物要拿掉

三隻怪物的血是 1、2、3，`damage` 每一幀讓每隻扣 1 點血。寫 `reap`：血量小於等於 0 的怪物，印出「○○ 倒下了」，再用 `commands.entity(e).despawn()` 把整個實體拿掉。

要拿到實體的編號，在 `Query` 裡多拿一個 `Entity`：`Query<(Entity, &Name, &Hp), With<Mob>>`。

參考解答的輸出：

```text
--- 第 0 幀
赤鬼 倒下了
還剩 2 隻
--- 第 1 幀
天狗 倒下了
還剩 1 隻
--- 第 2 幀
雪女 倒下了
還剩 0 隻
--- 第 3 幀
還剩 0 隻
```

做完之後，在 `reap` 的最後也印一次 `mobs.iter().count()`。第 0 幀它會印 3，`report` 卻印 2，因為 `despawn` 是 `Commands`，要等 `reap` 跑完才真的拿掉。想一想：如果把 `.chain()` 拿掉，`report` 還保證印 2 嗎？

## 小結

- 實體只是一個編號；元件是掛在上面的資料，用 `#[derive(Component)]` 定義、`commands.spawn((...))` 掛上去。
- `Query<要拿的, 篩選>` 找出有某些元件的實體；`&T` 只讀、`&mut T` 要改，`With`、`Without` 只篩選不拿。
- 兩個參數可能碰到同一個元件、而且有一邊要改，就是 B0001，用 `Without` 讓兩邊不重疊；`Single` 找不到時整個系統會被跳過。

## 延伸閱讀

- [Bevy 官方 Quick Start：ECS](https://bevy.org/learn/quick-start/getting-started/ecs/)
- [Bevy 錯誤 B0001 的說明](https://bevy.org/learn/errors/b0001)
- 《Rust 程式設計語言》[4.2 參考與借用](https://rust-lang.tw/book-tw/ch04-02-references-and-borrowing.html)
