# Day 5｜SystemParam：把一串資源綁成一包

[← Day 4](../day04/README.md)｜[課程總覽](../README.md)｜[Day 6 →](../day06/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 用 `#[derive(SystemParam)]` 把常常一起用的資源和 `Query` 綁成一包，替它寫方法。
- 看懂 SystemParam 上的 `'w`、`'s` 和 `Query` 裡的 `&'static`。
- 看懂 B0002：包裡已經借了一份資源，系統又拿一次。

## 生活小故事：搬家公司的工具箱

小明搬家，請了兩組搬家師傅。第一組每次出門前，要自己去倉庫一樣一樣拿：膠帶、紙箱、推車、毯子，常常漏拿一樣又跑回去。

第二組有一個工具箱，打開就是這次搬家要的全部東西。工具箱的蓋子上還貼著說明：「先鋪毯子再推推車」。師傅不用記要拿什麼，只要說「我要搬家的工具箱」。

有一次，一個新來的師傅拿了工具箱，又自己去倉庫多拿了一捲膠帶，結果倉庫的帳上同一捲膠帶被領了兩次，管倉庫的人不肯發。

公司後來又做了第二種箱子：只給估價的人用，裡面只有捲尺和紙筆，什麼都不會改到，好幾個人可以同時拿。

| 故事裡 | Bevy 裡 |
| --- | --- |
| 一樣一樣去倉庫拿 | 系統的參數列一個一個寫 `Res`、`ResMut`、`Query` |
| 打開就齊全的工具箱 | `#[derive(SystemParam)]` 的一包 |
| 蓋子上的說明 | 替那一包寫的方法 |
| 拿了工具箱又多拿一捲膠帶 | 包裡有 `ResMut<Clock>`，又拿一個 `Res<Clock>`：B0002 |
| 只給估價的人用的箱子 | 全部只讀的一包，好幾個系統可以同時拿 |

## 原理

### 1. 綁成一包

```rust
use bevy::ecs::system::SystemParam;

#[derive(SystemParam)]
struct Env<'w> {
    clock: Res<'w, Clock>,
    weather: Res<'w, Weather>,
}

fn report(env: Env) {
    println!("第 {} 天", env.clock.day);
}
```

`#[derive(SystemParam)]` 讓一個 struct 可以直接當系統的參數。Bevy 看到 `report` 要 `Env`，就去準備 `Env` 裡的每一個欄位，跟你把 `clock: Res<Clock>, weather: Res<Weather>` 寫在參數列上一樣。

所以 SystemParam 不會讓系統拿到更少，昨天說的「拿太多就不能一起跑」照樣成立。它的用處是：

- 常常一起用的東西，寫一次就好。
- 可以替這一包寫方法，把規則放在一起。

### 2. 替這一包寫方法

```rust
impl Env<'_> {
    fn describe(&self) -> String {
        let hour = (self.clock.tod * 24.0) as u32;
        let sky = if self.weather.rain { "下雨" } else { "晴天" };
        format!("第 {} 天 {hour:02}:00，{sky}", self.clock.day)
    }
}
```

`impl Env<'_>` 的 `'_` 是「這裡有一個生命週期，但我不用叫它的名字」（「從入門到放棄」第 19 天）。方法寫在包上，用的系統就只要一行 `env.describe()`。

### 3. `'w`、`'s` 和 `&'static`

SystemParam 的欄位都要帶生命週期，因為它們是借來的：

- `'w`（world）：從 Bevy 的世界借來的資料，`Res`、`ResMut`、`Query`、`Commands` 都要。
- `'s`（state）：這個系統自己的狀態，例如 `Query` 記住「上次找到哪些實體」的快取。有 `Query` 或 `Commands` 才需要。

```rust
#[derive(SystemParam)]
struct MobsRef<'w, 's> {
    kills: Res<'w, Kills>,
    q: Query<'w, 's, &'static Hp>,
}
```

最容易寫錯的是 `Query` 裡的 `&'static Hp`。直接寫在系統參數列時，`Query<&Hp>` 可以省略生命週期；放進 struct 就一定要寫，而且要寫 `'static`。這裡的 `&'static Hp` 不是「活到程式結束的參照」，只是告訴 `Query`「我要讀 `Hp`」的寫法。

編譯器的建議在這裡會帶錯路，見「常見錯誤」。

### 4. 先看它壞掉：包裡有了，又拿一次

```rust
#[derive(SystemParam)]
struct Game<'w> {
    clock: ResMut<'w, Clock>,
}

fn tick(mut g: Game, clock: Res<Clock>) {
    g.pass();
    println!("第 {} 天", clock.day);
}
```

編譯會過，跑起來：

```text
thread 'main' (21682) panicked at /root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_ecs-0.20.1/src/system/system_param.rs:701:13:
error[B0002]: Res<q2::Clock> in system q2::tick conflicts with a previous system parameter. Consider removing the duplicate access using `Without<IsResource>` to create disjoint Queries or merging conflicting Queries into a `ParamSet`. See: https://bevy.org/learn/errors/b0002
```

跟第 3 天的 B0001 是同一件事，只是換成資源：`Game` 裡已經借了 `&mut Clock`，又借一個 `&Clock`。包越大，越容易忘記裡面已經有什麼。

訊息後半段建議的 `Without<IsResource>`、`ParamSet` 是給別的情況用的，這裡最簡單的修法是**從包裡讀**：`g.clock.day`。

### 5. 一包改的、一包只看的

```rust
/// 要改怪物的系統拿這個
#[derive(SystemParam)]
struct MobsMut<'w, 's> {
    kills: ResMut<'w, Kills>,
    q: Query<'w, 's, (Entity, &'static mut Hp)>,
    commands: Commands<'w, 's>,
}

/// 只看怪物的系統拿這個
#[derive(SystemParam)]
struct MobsRef<'w, 's> {
    kills: Res<'w, Kills>,
    q: Query<'w, 's, &'static Hp>,
}
```

同一份資料做兩種包：要改的拿 `MobsMut`，只看的拿 `MobsRef`。只看的系統不會因為拿了 `MobsMut` 就跟別人排隊（第 4 天），讀程式的人看到 `MobsRef` 也知道它不會改到怪物。

## 對照 voxel-Bevy

### `Game`：串起整個遊戲的一大包

`main.rs` 第 317–350 行，上面那行註解說得很直接：

```rust
/// 大部分系統用不到這麼多；只有串起整個遊戲的那幾個（移動、互動、連線、存檔）一次拿全部
#[derive(bevy::ecs::system::SystemParam)]
pub struct Game<'w, 's> {
    pub world: ResMut<'w, World>,
    pub terrain: Res<'w, Terrain>,
    pub chunks: ResMut<'w, Chunks>,
    pub saves: ResMut<'w, Saves>,
    pub clock: ResMut<'w, Clock>,
    // ……一共 21 份資源
    /// 怪物和箭是實體；要一次改全部時用 herd() 借成一排
    pub mob_q: Query<'w, 's, &'static mut mobs::Mob>,
    pub arrow_q: Query<'w, 's, &'static mut mobs::Arrow>,
    // ……
}
```

第 4 天說 voxel-Bevy 把一個大 `Game` 拆成 21 份資源，`Game` 卻還在：它現在是一個 SystemParam，把那些資源和怪物、箭的 `Query` 綁回一包。資料分開放，大部分系統只拿自己要的；少數真的要全部的系統（`movement`、`interact`、`mp::system`）拿這一包，寫起來跟拆開之前一樣方便。

包上也有方法（第 352–370 行）：

```rust
impl Game<'_, '_> {
    /// 全部的怪物和箭（借來改；打倒的、新生的 sync 時才變）
    fn herd(&mut self) -> mobs::Herd<'_> {
        mobs::herd(&mut self.mobs, &mut self.mob_q, &mut self.arrow_q, &mut self.ally_q)
    }
    fn season(&self) -> usize {
        self.clock.season()
    }
    // ……
}
```

`herd()` 第 18 天會細講。

### `PetsMut` 和 `PetsRef`：一包改的、一包只看的

`mob/pets.rs` 第 705–740 行就是原理第 5 節的做法：

```rust
/// 系統要改動物時拿這個：規則的狀態加上每隻動物的實體；pen() 借成一排
#[derive(bevy::ecs::system::SystemParam)]
pub struct PetsMut<'w, 's> {
    pub st: bevy::prelude::ResMut<'w, Pets>,
    pub q: bevy::prelude::Query<'w, 's, &'static mut Pet>,
}

/// 只看不改的系統拿這個
#[derive(bevy::ecs::system::SystemParam)]
pub struct PetsRef<'w, 's> {
    pub st: bevy::prelude::Res<'w, Pets>,
    pub q: bevy::prelude::Query<'w, 's, &'static Pet>,
}
```

README 在「開發」那段特別提醒：

> 動物要拿 `pets::PetsMut` 或 `PetsRef`，不要只拿 `Res<Pets>`：那裡面已經沒有動物了。

動物從資源搬到實體之後（ECS 第 4 段），`Pets` 資源裡只剩規則的狀態，每隻動物在 `Query` 裡。只拿 `Res<Pets>` 不會編譯失敗，只是看不到任何動物。包成 `PetsRef` 之後，「要看動物就要兩個一起拿」這件事就不會忘。

## 常見錯誤

### `Query` 裡少了 `'static`

```rust
#[derive(SystemParam)]
struct MobsRef<'w, 's> {
    q: Query<'w, 's, &Hp>,
}
```

```text
error[E0106]: missing lifetime specifier
 --> day05/examples/zz1.rs:4:66
  |
4 | #[derive(SystemParam)] struct MobsRef<'w, 's> { q: Query<'w, 's, &Hp> }
  |                                                                  ^ expected named lifetime parameter
  |
note: these named lifetimes are available to use
 --> day05/examples/zz1.rs:4:39
  |
4 | #[derive(SystemParam)] struct MobsRef<'w, 's> { q: Query<'w, 's, &Hp> }
  |                                       ^^  ^^
help: consider using one of the available lifetimes here
```

編譯器建議你從 `'w`、`'s` 裡挑一個，**不要照做**，要寫的是 `&'static Hp`。這是少數 `help:` 帶錯路的情況：編譯器不知道 `Query` 的這個位置有特別的規矩。

### 包上少了生命週期

```text
error[E0106]: missing lifetime specifier
 --> day04/examples/zz2.rs:4:47
  |
4 | #[derive(SystemParam)] struct Env { clock: Res<Clock> }
  |                                               ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
4 | #[derive(SystemParam)] struct Env<'a> { clock: Res<'a, Clock> }
  |                                  ++++              +++
```

這次照 `help:` 做就對了，只是習慣上叫 `'w`。

### B0002：包裡有了，又拿一次

見原理第 4 節。看到 `Res<...> in system ... conflicts with a previous system parameter`，就去看系統的其他參數（包括包裡的欄位）是不是已經拿過同一份資源。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：把時間和天氣綁成一包

定義 `Env<'w>`，裡面是 `Res<'w, Clock>` 和 `Res<'w, Weather>`；替它寫 `describe(&self) -> String`；`report` 只收一個參數 `env: Env`。

`main` 會先跑一幀，再用 `app.world_mut().resource_mut::<Weather>()` 把天氣改成下雨，再跑一幀。參考解答的輸出：

```text
第 1 天 06:00，晴天
第 1 天 06:00，下雨
```

`app.world_mut()` 讓 `main` 直接碰到 Bevy 的世界，不用寫系統。第 26 天寫測試時會常用它。

### 題 2：包裡已經有了，就不要再拿一次

直接跑會停在 B0002。改 `tick`，讓它從 `g` 裡讀時間，函式外面的程式不用改。參考解答的輸出：

```text
第 1 天 12:00
第 1 天 18:00
第 2 天 00:00
```

### 題 3（挑戰）：一個要改的包、一個只看的包

`MobsMut` 已經定義好了，你要寫三件事：

- `MobsMut::hit_all`：每隻扣 `n` 點血，扣到 0 以下就用 `self.commands` 拿掉、`self.kills.0` 加一。
- `MobsRef<'w, 's>`：`Res<'w, Kills>` 加 `Query<'w, 's, &'static Hp>`，再寫 `summary(&self) -> String`。
- `report`：只收一個參數 `mobs: MobsRef`。

參考解答的輸出：

```text
還有 2 隻，剩下的血 3，打倒 1 隻
還有 1 隻，剩下的血 1，打倒 2 隻
還有 0 隻，剩下的血 0，打倒 3 隻
```

想一想：`report` 如果也拿 `MobsMut`，輸出會變嗎？哪裡變差了？

## 小結

- `#[derive(SystemParam)]` 把資源、`Query`、`Commands` 綁成一包，系統收這一包就等於收了裡面的每一個；可以替它寫方法。
- 欄位要帶 `'w`（有 `Query`、`Commands` 再加 `'s`），`Query` 裡的元件寫 `&'static T`、`&'static mut T`。
- 包不會讓系統拿到更少：包裡借過的資源不能再拿一次（B0002）。一包改的、一包只看的，讓只看的系統能跟別人一起跑。

## 延伸閱讀

- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `SystemParam`，derive 的說明裡有更多例子
- [Bevy 錯誤 B0002 的說明](https://bevy.org/learn/errors/b0002)
- 「從入門到放棄」[Day 19：生命週期](https://github.com/chyhhwen/Rust-From-Getting-Started-to-Giving-Up/blob/main/day19/README.md)
