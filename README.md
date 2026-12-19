# Rust 從熱情到執著：30 天用 Bevy 做出迷你方塊世界

「[Rust 從入門到放棄](https://github.com/chyhhwen/Rust-From-Getting-Started-to-Giving-Up)」「[Rust 從放棄到熱情](https://github.com/chyhhwen/Rust-From-Giving-Up-to-Passion)」的第三部。每天約 1 小時、共 30 天，用 [Bevy](https://bevy.org) 從零做出一個迷你方塊世界：沒有邊界的地形、走路撞牆、會找路的怪物、挖和放方塊、存檔、開兩個視窗連線一起玩。對照教材是 [voxel-Bevy](https://github.com/chyhhwen/voxel-Bevy)，最後一天替它加一個功能。

## 事前準備

這門課假設你上過前兩部，會 trait、`Result`、迭代器、執行緒、async 和測試。不需要會 Bevy，也不需要會 3D 繪圖。

1. Rust 1.97.1 以上：`rustup update`，再 `rustc --version` 確認。voxel-Bevy 是用 1.100.1 測的。
2. Linux 要另外裝系統套件，Windows、macOS 要裝的編譯工具，方法在 [Day 1](day01/README.md)。
3. 下載這個 repo，在根目錄跑一次 `cargo check --workspace --all-targets`，看到 `Finished` 就可以從 [Day 1](day01/README.md) 開始讀。第一次要編譯 Bevy，會等十幾分鐘。

> 課程鎖在 Bevy **0.20.1**，也就是 voxel-Bevy 用的版本。Bevy 還在 0.x，每一版的 API 都可能改，請不要自己升級。

## 怎麼使用

整個 repo 是一個 Cargo workspace，每一天都是一個獨立的套件：

```text
day16/
├─ README.md       ← 當天的課程內容
├─ Cargo.toml
├─ src/            ← 「到昨天為止」的迷你方塊世界
├─ src/bin/q1.rs   ← 你的練習檔：把 todo!() 換成你的程式碼
└─ examples/q1.rs  ← 參考解答
```

先進到某一天的資料夾再執行：

```text
cd day16
cargo run --bin q1        # 跑你自己寫的練習
cargo run --example q1    # 跑參考解答
```

每天有三題，題 3 是挑戰。每天的 `src/` 都比前一天多一點：昨天的參考解答，今天就搬進 `src/`。

> 請不要在根目錄用 `cargo build` 一次編譯全部：每一天都有叫 `q1` 的執行檔，會互相覆蓋。

例外：

- 第 8 天以後，區塊、物理、找路、存檔、連線訊息這些規則不碰畫面，很多題目不開視窗，直接在終端機印結果。**Day 26** 的三題和 **Day 29 題 3** 是測試，用 `cargo test` 跑。開視窗的題目設 `MINI_SHOT=shot.png` 會自己跑完、截圖、結束。當天的 README 會寫怎麼跑。
- **Day 22、23、25** 的連線題用兩個 channel 模擬網路，在同一個程式裡跑房主和客人；**Day 24** 才真的開兩個視窗連線。
- **Day 29** 題 1 是完整的迷你方塊世界（一個檔）；題 2、題 3 是資料夾（`examples/q2/`、`src/bin/q2/`），練習把它拆成好幾個檔。
- **Day 30** 的修改要在 voxel-Bevy 裡完成，參考解答是 `day30/voxel-patch/` 裡的 patch 檔；`day30` 不是這個 workspace 的套件。

## 課程大綱

### 第一週：Bevy 的地基（ECS）

| 天 | 主題 |
| --- | --- |
| [Day 1](day01/README.md) | 課程地圖：從熱情到執著 |
| [Day 2](day02/README.md) | App、系統和排程 |
| [Day 3](day03/README.md) | Entity 和 Component：怪物是一個實體 |
| [Day 4](day04/README.md) | Resource：遊戲狀態放哪裡 |
| [Day 5](day05/README.md) | SystemParam：把一串資源綁成一包 |
| [Day 6](day06/README.md) | 主畫面、載入、在玩 |
| [Day 7](day07/README.md) | 鍵盤、滑鼠和相機 |

### 第二週：方塊世界

| 天 | 主題 |
| --- | --- |
| [Day 8](day08/README.md) | 區塊：把沒有邊界的世界切成 16×64×16 |
| [Day 9](day09/README.md) | 地形：雜訊和種子 |
| [Day 10](day10/README.md) | 方塊編號：只能往後加 |
| [Day 11](day11/README.md) | 網格：只畫看得到的面 |
| [Day 12](day12/README.md) | 自訂材質和著色器 |
| [Day 13](day13/README.md) | 光：火把一格少一級 |
| [Day 14](day14/README.md) | 在背景讀區塊、畫區塊 |

### 第三週：讓東西動起來

| 天 | 主題 |
| --- | --- |
| [Day 15](day15/README.md) | 物理（上）：一軸一軸撞牆 |
| [Day 16](day16/README.md) | 物理（下）：f32 讓平地變成牆 |
| [Day 17](day17/README.md) | 怪物找路：格子上的 A* |
| [Day 18](day18/README.md) | 一次改一整批實體 |
| [Day 19](day19/README.md) | 挖、放和會流的水 |
| [Day 20](day20/README.md) | 存檔：自己的二進位格式 |
| [Day 21](day21/README.md) | 在背景寫檔 |

### 第四週：連線和效能

| 天 | 主題 |
| --- | --- |
| [Day 22](day22/README.md) | 連線的規則：房主說了算 |
| [Day 23](day23/README.md) | 訊息和版本號 |
| [Day 24](day24/README.md) | 傳輸層：不用伺服器的 WebRTC |
| [Day 25](day25/README.md) | 同步：只送看得到的、別漏送 |
| [Day 26](day26/README.md) | 測試 ECS |
| [Day 27](day27/README.md) | 量卡頓 |
| [Day 28](day28/README.md) | 材質不要每幀改 |

### 結業

| 天 | 主題 |
| --- | --- |
| [Day 29](day29/README.md) | 專案日：完整的迷你方塊世界 |
| [Day 30](day30/README.md) | 替 voxel-Bevy 加一個功能，和接下來 |

種田、寵物、職業技能、天氣、聲音、背包介面和上架 Microsoft Store 沒有放進這 30 天，Day 30 會說怎麼自己讀下去。

## 學習建議

- 先自己寫，卡住超過 15 分鐘再看解答；看完把解答關掉，自己重寫一次。
- 還沒寫的練習檔執行時會停在 `todo!()` 並印出 `not yet implemented`，這是正常的。
- 遇到編譯錯誤，從第一個錯誤開始讀，`help:` 那段通常就是解法。
- 每天 README 的「對照 voxel-Bevy」引用的是 voxel-Bevy 的 `f45f476`。

## 授權

本專案以 [Apache License 2.0](LICENSE) 授權。README 和註解裡引用的 voxel-Bevy 程式碼、`day30/voxel-patch/` 裡改 voxel-Bevy 的 patch，不在這個授權裡，照 voxel-Bevy 自己的授權（[PolyForm Noncommercial 1.0.0](https://github.com/chyhhwen/voxel-Bevy/blob/main/LICENSE)）。
