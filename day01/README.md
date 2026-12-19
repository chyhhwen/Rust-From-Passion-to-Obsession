# Day 1｜課程地圖：從熱情到執著

[課程總覽](../README.md)｜[Day 2 →](../day02/README.md)

> 第一週：Bevy 的地基（ECS）　·　預計 1 小時

## 今天的目標

- 知道這 30 天要做出什麼，還有它跟 voxel-Bevy 的關係。
- 裝好 Bevy 需要的工具，開出第一個視窗。
- 看懂 `Cargo.toml` 裡的 `[profile]`：為什麼第一次編譯要等十幾分鐘，之後改一行只要幾秒。

## 生活小故事：小明的模型城鎮

小明決定自己做一座模型城鎮。第一個週末，他到建材行把木板、膠水、油漆、小燈泡一次買齊，光是挑材料就花了一整個下午。

老闆看他買了一大堆，說：「木頭我先幫你裁好、磨好，你回家只要組就好。」小明一開始覺得多此一舉：自己磨也可以啊。後來才發現，如果每次要用一塊木頭都先自己磨，一個晚上只做得完一面牆。

回到家，他沒有急著蓋房子。先把底板擺好，塗上一層天空藍，再在底板旁邊裝一個開關，按一下就關燈收工。

第二個週末，他不用再去建材行了。材料都在架子上，每天晚上只花幾分鐘，加一棟小屋、改一扇窗。

| 故事裡 | Bevy 裡 |
| --- | --- |
| 一次買齊的材料 | `Cargo.lock` 裡的五百多個套件，第一次編譯全部編一遍 |
| 老闆先把木頭裁好、磨好 | `[profile.dev.package."*"] opt-level = 3`：別人的套件用最佳化編譯一次 |
| 自己每天組小屋 | 自己的程式用 `opt-level = 1`，改完很快就編好 |
| 第二個週末不用再去建材行 | 套件編過就留在 `target/`，第二次編譯只編你的程式 |
| 底板和天空藍 | 視窗和 `ClearColor` |
| 旁邊的開關 | 按 Esc 送出 `AppExit` |

## 原理

### 1. 我們要做出什麼

這門課的對照教材是 [voxel-Bevy](https://github.com/chyhhwen/voxel-Bevy)：用 Rust 和 Bevy 寫的方塊世界遊戲，日本風，可以種田、養寵物、打妖怪、戴翅膀飛，最多 8 個人連線。它的 `src/` 有 73 個檔、37,879 行，一次讀完不太可能。

所以我們不讀完它，而是自己從零做一個**迷你方塊世界**，每天加一點，一邊做一邊去看 voxel-Bevy 是怎麼寫同一件事的：

| 週 | 做出什麼 |
| --- | --- |
| 第一週 | 一個視窗、一台能飛的相機、幾隻會動的方塊怪：學會 Bevy 的 ECS |
| 第二週 | 一個沒有邊界的方塊世界：區塊、地形、網格、光，在背景載入 |
| 第三週 | 讓東西動起來：走路撞牆、怪物找路、挖和放方塊、存檔 |
| 第四週 | 兩台電腦一起玩，然後把卡頓找出來修掉 |
| 結業 | 完整的迷你方塊世界，再替真正的 voxel-Bevy 加一個功能 |

種田、寵物、職業技能、天氣、聲音這些玩法沒有放進來。它們用到的觀念前四週都會教到，Day 30 會說怎麼自己讀下去。

### 2. Bevy 是什麼

Bevy 是用 Rust 寫的遊戲引擎。它幫你開視窗、讀鍵盤滑鼠、把三角形畫到螢幕上、播聲音；遊戲的規則由你來寫。

Bevy 的程式用一種叫 **ECS** 的方式組織：

- **Entity（實體）**：遊戲裡的一個「東西」，例如一隻怪物、一支箭、一台相機。它本身只是一個編號。
- **Component（元件）**：掛在實體上的資料，例如「位置」「血量」「這是怪物」。
- **System（系統）**：一個普通的 Rust 函式，Bevy 每一幀都會呼叫它，它去找有某些元件的實體來處理。
- **Resource（資源）**：整個遊戲只有一份的資料，例如「現在幾點」「背景顏色」。

這四個名詞第 2～5 天會一個一個講。今天只要知道：等一下寫的 `quit_on_esc` 就是一個系統，`ClearColor` 就是一個資源。

> 課程鎖在 Bevy **0.20.1**，也就是 voxel-Bevy 用的版本。Bevy 還在 0.x，每一版的 API 都可能改名或改用法，網路上的範例常常是舊版的。看到跟課程不一樣的寫法，先看它是哪一版。

### 3. 安裝工具

**Rust**：Bevy 0.20.1 要 Rust 1.97.1 以上，voxel-Bevy 是用 1.100.1 測的。

```text
rustup update
rustc --version
```

**系統套件**：

- Windows：跟「從入門到放棄」一樣，裝好 Visual Studio C++ Build Tools 就可以。
- macOS：裝好 Xcode Command Line Tools（`xcode-select --install`）。
- Linux（Ubuntu、Debian）：Bevy 要用到聲音、手把和視窗的系統函式庫：

  ```text
  sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
  ```

  執行時另外要 `libxkbcommon-x11-0`。這幾個套件名稱跟 voxel-Bevy 的 README 寫的一樣。

裝好之後，在這個 repo 的根目錄跑一次：

```text
cargo check --workspace --all-targets
```

這一步會下載並編譯 Bevy，要等一陣子，下一節說為什麼。

### 4. 第一次編譯為什麼這麼久

Bevy 本身拆成 70 個小套件，再加上它用到的別人的套件，這個 repo 的 `Cargo.lock` 裡一共有 573 個。第一次編譯要把它們全部編一遍。

我在一台 4 核心的 Linux 雲端主機上量的結果：

| 動作 | 花的時間 |
| --- | --- |
| 第一次 `cargo build`（Bevy 和所有套件） | 11 分 17 秒 |
| 改了 `examples/q1.rs`，再編一次 | 2.77 秒 |

第二次只要幾秒，是因為編好的套件留在 `target/` 裡，Cargo 只重新編你改過的那個檔。你的電腦核心數不同，時間也會不同，但「第一次很久、之後很快」這件事不會變。

**為什麼要改 `[profile]`。** `cargo run` 預設用「除錯模式」編譯：不做最佳化，編得快、跑得慢。一般的命令列程式跑得慢一點沒關係，但遊戲每秒要算 60 次畫面，Bevy 不做最佳化會慢很多。所以根目錄的 `Cargo.toml` 這樣設：

```toml
# 開發時讓相依套件用最佳化編譯，自己的程式維持快速編譯
[profile.dev.package."*"]
opt-level = 3
# 依賴套件不帶除錯資訊：沒人會進 bevy 裡面單步，帶著只會讓連結變慢、執行檔變大
debug = false

[profile.dev]
opt-level = 1
# 自己的程式只留行號：panic 的 backtrace 還看得到檔名和行號，但不帶變數資訊
debug = "line-tables-only"
```

- `package."*"`：`*` 是「所有的相依套件」，也就是 Bevy 和它用到的東西。它們開到最高的 `opt-level = 3`。反正只編一次，編久一點換來跑得快。
- `[profile.dev]`：你自己的程式。`opt-level = 1` 做一點最佳化，但還是編得快，因為你每天會改它幾十次。

這段設定直接抄自 voxel-Bevy，連註解都是。`[profile]` 只能寫在 workspace 根目錄的 `Cargo.toml`，寫在 `day01/Cargo.toml` 裡 Cargo 會忽略，所以 30 天共用同一份。

### 5. 開一個視窗

最短的 Bevy 程式只有三行：

```rust
use bevy::prelude::*;

fn main() {
    App::new().add_plugins(DefaultPlugins).run();
}
```

- `App` 是整個遊戲。`App::new()` 做一個空的，`.run()` 讓它開始跑，直到視窗關掉。
- `DefaultPlugins` 是 Bevy 準備好的一整包外掛：視窗、鍵盤滑鼠、時間、繪圖、聲音……少了它，`App` 什麼都不會做。
- `use bevy::prelude::*;` 把最常用的型別一次帶進來。幾乎每個 Bevy 檔案的第一行都是它。

要改視窗的標題和大小，用 `.set(...)` 換掉 `DefaultPlugins` 裡 `WindowPlugin` 的設定，其他外掛照預設：

```rust
App::new()
    .add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "迷你方塊世界".into(),
            resolution: (960, 540).into(),
            ..default()
        }),
        ..default()
    }))
    .run();
```

`..default()` 的意思是「其他欄位用預設值」。`Window` 有 40 個欄位，我們只想改兩個。

**背景顏色**是一個資源，用 `insert_resource` 放進去。但只放資源還不夠：畫面要有一台**相機**，Bevy 才會畫東西，背景色才會出現。相機是一個實體，在遊戲開始時（`Startup`）放一次就好：

```rust
fn camera(mut commands: Commands) {
    commands.spawn(Camera3d::default());
}
```

## 對照 voxel-Bevy

`Cargo.toml` 第 15–25 行就是上面那段 `[profile]`。它多了一段只給自己的設定：

```toml
# 自己的程式也開到 2：地形、光、網格在 opt-level 1 下慢好幾倍，走路會看到區塊一塊一塊冒出來
[profile.dev.package.voxel-desktop]
opt-level = 2
```

`voxel-desktop` 是它的套件名稱。地形、網格這些每一幀都要大量計算的程式碼是它自己寫的，所以它把自己的程式也調高一級。我們的迷你方塊世界到第二週才會有這種計算，到時候再看要不要跟著調。

`main.rs` 第 434–443 行是 voxel-Bevy 開視窗的地方：

```rust
App::new()
    .add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: "VOXEL 櫻與妖怪".into(), ..default() }),
            ..default()
        }),
        MaterialPlugin::<VoxelMaterial>::default(),
        MaterialPlugin::<mobview::CharMaterial>::default(),
    ))
    .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
```

跟我們今天寫的幾乎一樣，只是 `add_plugins` 收的是一個 tuple，一次加三個外掛（另外兩個是方塊和角色的材質，第 12 天會講）。天空藍 `srgb(0.55, 0.7, 0.9)` 就是題 2 要用的顏色。

voxel-Bevy 還有很多「看環境變數決定要做什麼」的開關。例如 `VOXEL_SHOT=shot.png cargo run` 會擺好場景、截一張圖、自己關掉（`main.rs` 第 493 行和 `dev/demo.rs` 的 `screenshot_and_quit`）。它讀秒數的寫法是：

```rust
let at: f32 = std::env::var("VOXEL_SHOT_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(8.0);
```

這就是題 3 的做法：用環境變數讓遊戲跑一段時間自己關掉，才能放在腳本裡自動測。

## 常見錯誤

### Rust 版本太舊

```text
error: rustc 1.97.0 is not supported by the following packages:
  bevy@0.20.1 requires rustc 1.97.1
  wesl@0.6.0 requires rustc 1.97.1
  wesl-core@0.1.0 requires rustc 1.97.1
  ...
Either upgrade rustc or select compatible dependency versions with
`cargo update <name>@<current-ver> --precise <compatible-ver>`
```

跑一次 `rustup update` 就好。訊息後半段教你降低套件版本，不要照做：課程鎖在 Bevy 0.20.1。

### Linux 少了系統套件

```text
error: failed to run custom build command for `alsa-sys v0.4.0`
...
  pkg-config output:
    Package alsa was not found in the pkg-config search path.
    Perhaps you should add the directory containing `alsa.pc'
    to the PKG_CONFIG_PATH environment variable
    Package 'alsa', required by 'virtual:world', not found

  The system library `alsa` required by crate `alsa-sys` was not found.
```

`alsa` 是 Linux 的聲音函式庫。看到 `The system library ... was not found`，就是第 3 節那行 `apt install` 少裝了東西，裝好再編一次。

### 在根目錄 `cargo build`

每一天都有叫 `q1` 的執行檔，在根目錄一次編全部，它們會互相覆蓋。要先 `cd day01` 再 `cargo run --bin q1`。

### 主控台印了一堆 `WARN`

```text
WARN bevy_audio::audio_output: No audio device found.
INFO bevy_render::renderer: AdapterInfo { name: "llvmpipe (LLVM 20.1.2, 256 bits)", ... backend: Vulkan, ... }
WARN bevy_render::renderer: The selected adapter is using a driver that only supports software rendering. This is likely to be very slow.
```

Bevy 開起來會印它找到了什麼。`AdapterInfo` 那行是用哪張顯示卡、哪種繪圖介面。上面這三行是在沒有喇叭、也沒有顯示卡的雲端主機上跑的：沒有聲音裝置只是警告，遊戲照樣跑；`software rendering` 表示在用 CPU 畫圖，會很慢。你自己的電腦應該會看到顯示卡的名字。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `MINI_FRAMES=120 cargo run --bin q3` | `MINI_FRAMES=120 cargo run --example q3` |

### 題 1：開一個「迷你方塊世界」的視窗

用 `App::new()`、`DefaultPlugins` 和 `WindowPlugin`，開一個 960×540、標題是「迷你方塊世界」的視窗。沒有相機，所以視窗裡什麼都沒有，這是正常的。按視窗右上角的叉叉關掉。

寫完之後，把 `resolution` 那行拿掉再跑一次，看看預設的視窗有多大。

### 題 2：天空藍的背景，按 Esc 關視窗

練習檔裡已經放好相機和 `main`，你要寫兩個函式：

- `sky()`：回傳 `ClearColor(Color::srgb(0.55, 0.7, 0.9))`。
- `quit_on_esc`：這一幀剛按下 Esc 時，送出 `AppExit::Success`。

提示：`keys.just_pressed(KeyCode::Escape)`、`exit.write(AppExit::Success)`。`just_pressed` 只有按下去的那一幀是 `true`，按著不放的話後面幾幀都是 `false`；`pressed` 則是按著就一直是 `true`。

寫好之後，開起來是一片天空藍，按 Esc 視窗就關掉，終端機回到提示字元。

### 題 3（挑戰）：跑幾幀就自己關掉

讀環境變數 `MINI_FRAMES`：有設就跑那麼多幀後自己關掉，並印出跑了幾幀、花了幾秒；沒設就一直跑。

Windows 的 PowerShell 要先打 `$env:MINI_FRAMES=120`，再 `cargo run --bin q3`。

提示：

- `frame_limit()`：`std::env::var("MINI_FRAMES")` 回傳 `Result`，`.ok()?` 把它變成 `Option` 並在失敗時提早回傳 `None`，再 `.parse().ok()`。
- 每一幀的系統可以是一個閉包，用 `move` 把 `limit` 搬進去。
- `Res<FrameCount>` 是從開始到現在第幾幀，`Res<Time<Real>>` 的 `elapsed_secs()` 是開始到現在幾秒。

參考解答在雲端主機上（用 CPU 畫圖）的輸出：

```text
跑了 120 幀，花了 2.74 秒
```

你的電腦有顯示卡，秒數應該會更少。想一想：為什麼不用 `MINI_SECONDS` 跑幾秒就關？（提示：同一段程式在快的電腦和慢的電腦上，跑同樣幾秒會跑不同的幀數。）

## 小結

- `App::new().add_plugins(DefaultPlugins).run()` 是最短的 Bevy 程式；`.set(WindowPlugin { ... })` 改視窗的設定。
- 背景色是資源，要有相機才畫得出來；按鍵結束程式是一個每幀跑的系統。
- 第一次編譯要把五百多個套件編一遍，之後只編你改的程式。`[profile.dev.package."*"] opt-level = 3` 讓 Bevy 跑得動，`[profile.dev] opt-level = 1` 讓你自己的程式編得快。

## 延伸閱讀

- [Bevy 官方 Quick Start](https://bevy.org/learn/quick-start/introduction/)
- 《The Cargo Book》[Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)
