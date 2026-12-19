# Day 30｜替 voxel-Bevy 加一個功能，和接下來

[← Day 29](../day29/README.md)｜[課程總覽](../README.md)

> 結業　·　預計 3 小時

## 今天的目標

- 改一個不是自己寫的專案：先讀它的規矩，照它的習慣改，不要用自己的。
- 替 voxel-Bevy 加一個功能：按 F3 顯示座標的小數、所在區塊，和那裡 f32 能分辨的最小距離。
- 改好寫成 patch 檔，交給專案的主人決定要不要收；最後說說這 30 天沒教到的部分怎麼自己讀下去。

今天沒有 `examples/` 和 `src/bin/`：要改的是 voxel-Bevy 本身。`day30` 不在這個 workspace 裡（根目錄 `Cargo.toml` 的 `exclude`）。

## 生活小故事：去朋友家幫忙煮飯

小婷去朋友家幫忙煮晚餐。她在自己家都把鹽放在爐子左邊、鍋子掛牆上；朋友家鹽在抽屜裡，鍋子收在烤箱下面，冰箱門上還貼了一張紙：「蔥洗完要擦乾再放回去」「瓦斯用完關總開關」。

她沒有把朋友的廚房改成自己的擺法。她先看那張紙，照著做；煮完把東西放回原位，再跟朋友說：「我順手把醬油補滿了，另外排油煙機的燈好像壞了，要不要換你決定。」

| 故事裡 | 改 voxel-Bevy |
| --- | --- |
| 冰箱門上的紙 | README 的「開發：改之前要知道的」 |
| 照朋友的擺法 | 照它的寫法：註解、測試放哪、更新紀錄 |
| 東西放回原位 | 改完 `cargo test` 全部要過，數字要對 |
| 「要不要換你決定」 | 寫成 patch，主人決定收不收 |

## 原理

### 1. 先讀規矩

voxel-Bevy 的 README 有一段「🛠️ 開發：改之前要知道的」，是寫給要改這個專案的人看的。跟今天有關的幾條：

- 「`src/` 一個資料夾一類……加新檔要改兩個地方：那個資料夾的 `mod.rs` 加 `pub mod`，`main.rs` 的 `use` 加名字。」
- 「規則檔不碰畫面……`cargo test` 不用開視窗」：測試寫在 `src/dev/tests.rs`。
- 「**中文字型是子集**：畫面要加不常用的字，要重做 `assets/fonts/voxel-tc.otf` 的子集，不然會顯示空白。」
- 更新紀錄：「每一次改動一行，新的在上面。」
- 同一段開頭還寫著「`src/` 73 個檔、37,879 行，`cargo test` 116 個測試」：改完這兩個數字也要跟著變。

字型那一條最容易忽略：你在畫面上加的字，如果字型裡沒有，玩家看到的是空白，而且**不會有任何錯誤訊息**。加字之前先查。我用 Python 的 fontTools 讀那個字型的字元表：

```python
from fontTools.ttLib import TTFont
cm = TTFont("assets/fonts/voxel-tc.otf").getBestCmap()
for s in ["f32 間距", "區塊", "座標", "最小", "距離"]:
    print(s, [c for c in s if ord(c) not in cm])
```

```text
f32 間距 []
區塊 []
座標 []
最小 []
距離 []
```

每一組都是空的清單：沒有缺字（這個子集一共 6009 個字元）。

### 2. 找要改的地方

畫面左上角已經有「座標: X: 0  Y: 29  Z: 0」，用 `grep` 找這幾個字：

```bash
grep -rn '座標: X' src
```

在 `src/gui/hud.rs` 的 `hud` 系統。它已經有 9 個參數（好幾個是用 tuple 包起來的，因為 Bevy 的系統參數有個數上限）；要多拿鍵盤和一個開關，就照它的寫法再包一個 tuple：

```rust
(keys, mut f3): (Res<ButtonInput<KeyCode>>, Local<bool>),
```

`Local<bool>` 是這個系統自己的變數（第 4 天）：按一下 F3 變 `true`，再按一下變回 `false`。開關只有 `hud` 自己要看，不用另外開一個資源。

### 3. f32 間距

第 16 天說過：f32 只有 24 位有效數字，數字越大，相鄰兩個 f32 差得越多。Rust 1.86 起有 `f32::next_up`，直接拿「下一個比它大的 f32」：

```rust
/// v 旁邊下一個 f32 跟它差多少:f32 只有 24 位有效數字,數字越大,能分辨的最小距離越大
pub(crate) fn f32_gap(v: f32) -> f32 {
    let a = v.abs();
    a.next_up() - a
}
```

間距都是 2 的次方，寫成分數比 `0.00006103515` 好讀：

```rust
pub(crate) fn gap_text(g: f32) -> String {
    if g < 1.0 { format!("1/{}", (1.0 / g).round() as u64) } else { format!("{g}") }
}
```

註解用 `:`、`,`（半形）、不換行把參數排成一長串：這些都是照 voxel-Bevy 原本的寫法，不是照這個教材的。

### 4. 測試和更新紀錄

測試加在 `src/dev/tests.rs` 最後：

```rust
/// F3 的 f32 間距:離原點越遠越大,負的一樣;小於 1 格寫成 2 的次方分之一
#[test]
fn f32_gap_grows_far_away() {
    use crate::hud::{f32_gap, gap_text};
    assert_eq!(gap_text(f32_gap(0.5)), "1/16777216");
    assert_eq!(gap_text(f32_gap(1000.5)), "1/16384");
    assert_eq!(gap_text(f32_gap(-1000.5)), "1/16384");
    assert_eq!(gap_text(f32_gap(1_000_000.0)), "1/16");
    assert_eq!(gap_text(f32_gap(16_777_216.0)), "2");
}
```

README 改三個地方：操作表多一行 `F3`、開發那段的「37,916 行、117 個測試」、更新紀錄最上面一行：

> 按 F3 顯示座標的小數、所在區塊，和那裡 f32 能分辨的最小距離（離原點越遠越大：一千格外是 1/16384 格，一百萬格外是 1/16 格）。

行數不是用猜的：`cat $(find src -name '*.rs') | wc -l`，改之前跑一次是 37,879，跟 README 寫的一樣，改之後是 37,916。

全部測試：

```text
test dev::tests::f32_gap_grows_far_away ... ok
test result: ok. 113 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 2.70s
```

113 個加 4 個 `--ignored` 的，正好 117 個。

`cargo clippy` 在原本的 voxel-Bevy 上就有一些警告（例如 `hud` 本來就有 9 個參數、超過 clippy 建議的 7 個）。我只確認我改的那幾行沒有**新的**警告種類，沒有順手去修別的：那不是這次要改的事，混在一起主人很難看。

### 5. 真的跑起來

`VOXEL_SHOT` 是 voxel-Bevy 的截圖測試（README 的開發那段有寫）。在 Xvfb 裡跑起來，等世界出來，用 xdotool 按 F3，讓它自己截圖：

![按了 F3：座標有小數，第二行是區塊和 f32 間距](screenshots/f3.png)

原點旁邊是 1/16777216 格。走到一千格外變 1/16384，一百萬格外只剩 1/16 格：第 16 天的「走路一頓一頓」就是在這種地方發生的。voxel-Bevy 的更新紀錄裡也有一條：「離原點一千格以外的怪物和召喚的動物不再在平地上亂跳：……f32 的誤差會被當成撞牆」。下次有人回報「遠的地方怪怪的」，按 F3 就知道那裡的 f32 有多粗。

### 6. 寫成 patch

改的是別人的專案，不要自己決定把它合進去。把改動寫成 patch 檔，交給主人：

```bash
git diff > f3-gap.patch          # 改了什麼，存成一個檔
```

主人那邊：

```bash
git apply --check f3-gap.patch   # 先試試看套不套得上，不會真的改
git apply f3-gap.patch           # 套上去，看過、跑過，自己決定要不要 commit
```

`day30/voxel-patch/` 有兩個 patch，都是對 voxel-Bevy commit `f45f476` 做的。我在一份新 clone 上照順序 `git apply --check` 再 `git apply`，兩個都套得上，套完跟我改的那一份一模一樣：

| 檔案 | 改什麼 |
| --- | --- |
| `f3-gap.patch` | 今天的 F3（`src/gui/hud.rs`、`src/dev/tests.rs`、`README.md`） |
| `bye-flush.patch` | 題 3：第 24 天發現的「關房間的 bye 送不出去」（`src/net/rtc.rs`、`README.md`），要先套 `f3-gap.patch` |

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`（套 patch 之前）。

`README.md` 第 149–200 行是「開發：改之前要知道的」，第 152 行是行數和測試數，第 190 行是字型子集，第 202 行起是更新紀錄。`src/gui/hud.rs` 第 5 行是 `hud` 系統，第 38–48 行是原本的座標。`src/dev/tests.rs` 共 3,587 行、109 個測試，新的測試加在最後。

`bye-flush.patch` 改的是 `src/net/rtc.rs` 第 366–369 行：收到 `Close`（或 channel 斷了）時，先把 `'r'`、`'u'` 佇列裡的訊息寫進 str0m、把 str0m 要送的封包送完，才 `rtc.disconnect()`。第 24 天的測法（把 `rtc.rs` 原封不動拿出來，送 bye、馬上丟掉 `Peer`）：

```text
改之前：21.6s 斷了 網路斷了
改之後：0.0s 收到 {"t":"bye","why":"bye"}
```

改之後跑了三次，三次都是 0.0 秒收到。

## 常見錯誤

### 照自己的習慣改

這個教材的註解用全形標點，voxel-Bevy 用半形；這個教材每天的測試放在 `examples/`，voxel-Bevy 放在 `src/dev/tests.rs`。改別人的專案，照別人的。

### 順手修別的

看到 clippy 警告、看到可以更短的寫法，就一起改了：patch 變大，主人要看的變多，出了問題也分不清是哪一個改動造成的。一個 patch 做一件事；看到的別的問題，另外寫下來告訴主人。

### 數字沒跟著改

README 寫「116 個測試」，你加了一個，就要改成 117。這種數字放著不改，下一個讀的人就不知道哪些數字可以信。

### 新的字沒查字型

只用 ASCII 測試，看起來都正常；中文字缺了只會顯示空白，沒有錯誤訊息。

## 題目

這一天的題目都在你自己 clone 的 voxel-Bevy 上做：

```bash
git clone https://github.com/chyhhwen/voxel-Bevy
cd voxel-Bevy
git checkout f45f476
```

### 題 1：套上 F3

```bash
git apply --check ../Rust-From-Passion-to-Obsession/day30/voxel-patch/f3-gap.patch
git apply ../Rust-From-Passion-to-Obsession/day30/voxel-patch/f3-gap.patch
cargo test f32_gap
```

要看到：

```text
running 1 test
test dev::tests::f32_gap_grows_far_away ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 116 filtered out; finished in 0.00s
```

再 `cargo run`，進遊戲按 F3，走遠一點看間距怎麼變。

### 題 2：再加一行

照同樣的方法，讓 F3 多顯示一樣你想看的東西，例如面向（`Me` 的 `yaw`，換成東西南北）、腳下是什麼方塊、這一格的天光和火把亮度。記得：查字型、加測試、改 README 的三個地方。這一題沒有參考解答。

### 題 3（挑戰）：修好關房間的 bye

第 24 天發現：房主關房間時送了 bye，可是連線馬上就關了，客人要等 20 秒才看到「網路斷了」。改 `src/net/rtc.rs` 的 `run`，讓 `Close` 之前排著的訊息送得出去。用第 24 天的方法量改之前、改之後。參考解答是 `day30/voxel-patch/bye-flush.patch`。

## 接下來：自己讀下去

這 30 天沒有教到 voxel-Bevy 的這些部分。每一個都可以照今天的方法讀：先看 README 開發那段有沒有寫，再看 `src/dev/tests.rs` 有沒有它的測試（測試就是最短的使用說明），最後才讀程式。

| 想學的 | 從哪裡開始 | 大小 |
| --- | --- | --- |
| 種田、料理 | `src/play/farm.rs`、`src/gui/farmui.rs` | farm.rs 742 行 |
| 寵物、野生動物 | `src/mob/pets.rs`（README：「動物要拿 `pets::PetsMut` 或 `PetsRef`」） | 1,915 行 |
| 職業技能 | `src/play/jobs.rs`、`src/play/rpg.rs` | jobs.rs 730 行 |
| 天氣 | `src/sky/weather.rs` | 474 行 |
| 聲音 | `src/audio/sound.rs`（譜）、`src/audio/sfx.rs`（播） | 共 743 行 |
| 背包介面 | `src/gui/ui.rs` | 1,628 行 |
| 上架 Microsoft Store | `msix/`（`build.ps1`、`AppxManifest.xml`、`README.md`、`RULES.md`） | |

讀的時候：

- 用 `grep` 找畫面上看得到的字，是找程式碼最快的方法（今天找「座標: X」就是這樣）。
- `git log --oneline -- 檔名` 看這個檔是怎麼長大的；每一個 commit 訊息都很短，更新紀錄裡有比較完整的說明。
- 想改什麼，就照今天的流程：讀規矩、找地方、改、查字型、測試、改 README、寫成 patch。

## 小結

- 改別人的專案，先讀它的規矩，照它的寫法；README 裡的數字也要跟著改。
- 加中文字之前先查字型；改完 `cargo test` 全部要過，再實際跑一次看畫面。
- 改動寫成 patch，一個 patch 做一件事，交給主人決定。

## 延伸閱讀

- [git apply 的文件](https://git-scm.com/docs/git-apply)（英文）：`--check`、`--stat`
- [Rust 的 `f32::next_up`](https://doc.rust-lang.org/std/primitive.f32.html#method.next_up)（英文）
- [fontTools](https://fonttools.readthedocs.io/)（英文）：用 Python 讀字型
