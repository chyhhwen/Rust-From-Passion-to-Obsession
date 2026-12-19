# Day 28｜材質不要每幀改

[← Day 27](../day27/README.md)｜[課程總覽](../README.md)｜[Day 29 →](../day29/README.md)

> 第四週：連線和效能　·　預計 2 小時

## 今天的目標

- 知道 `Assets::get_mut` 寫進去之後，Bevy 會把那份材質當成「改過」，所有用它的實體都要重新準備。
- 把每幀會變的參數（天空的亮度、霧的顏色、眼睛的位置）放進共用的 storage buffer，材質一次都不碰。
- 量「改之前、改之後」：什麼情況差很多、什麼情況其實差不多。

## 生活小故事：換菜單

一家餐廳每張桌上都有一本菜單。今天的湯換了，老闆有兩種做法：

- 把每一本菜單都收回來、重新印、再發回去。三十張桌子就印三十本，客人還要等。
- 牆上掛一塊小黑板寫「今日例湯」，菜單上只寫「例湯：請看黑板」。湯換了，擦黑板就好，菜單不用動。

老闆後來發現，如果全店共用一本大菜單，收回來重印一次其實也還好；最累的是**每桌各一本**，又**每天都要改**。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 菜單 | 材質（`Material`） |
| 收回來重印 | `get_mut` 寫進去：材質算改過，用它的實體都要重新準備 |
| 牆上的小黑板 | 共用的 storage buffer（`ShaderBuffer`） |
| 菜單上寫「請看黑板」 | 材質裡只放 buffer 的 handle |
| 每桌各一本 | 每隻角色各一份材質 |

## 原理

### 1. 先看它壞掉：寫一樣的值也算改過

題 1：方塊世界讀好、畫好之後，分三段、每段 30 幀，每一幀數 Bevy 記下「要重新準備」的實體有幾個（`EntitiesNeedingSpecialization`，Bevy 用它決定哪些實體要重新挑繪圖管線）：

```text
世界畫好了：畫面上有 29 塊區塊
不碰材質：30 幀一共 0 個實體要重新準備（每幀 0 個）
get_mut 只拿來看：30 幀一共 0 個實體要重新準備（每幀 0 個）
get_mut 寫一樣的值：30 幀一共 870 個實體要重新準備（每幀 29 個）
```

第三段只寫了 `m.tex = m.tex.clone()`：值根本沒變，畫面上 29 塊區塊每一幀都要重新準備。

為什麼？`get_mut` 回傳的是 `AssetMut`，不是普通的 `&mut`。它在你**寫**（用到 `DerefMut`）的時候記下「改過了」，放掉時送出 `AssetEvent::Modified`。Bevy 只看有沒有寫，不會比較值有沒有變（比較要花時間，而且不是每種資料都能比）。

收到 `Modified` 之後，Bevy 的 `bevy_pbr` 會：

1. 把每一個用這份材質的實體的 `Mesh3d` 標成改過；
2. 把它們放進 `EntitiesNeedingSpecialization`，重新挑繪圖管線；
3. 重新準備這份材質放在 GPU 上的資料。

還有一個陷阱：`Assets::iter_mut()` 走過每一份就送一個 `Modified`，不管你有沒有改。

### 2. 每幀會變的參數放進 storage buffer

天色要每幀變。題 2 把天空的參數放在一塊 `ShaderBuffer`，材質裡只放它的 handle：

```rust
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct SkyMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    tex: Handle<Image>,
    #[storage(2, read_only)]
    sky: Handle<ShaderBuffer>,
}
```

著色器那邊：

```wgsl
struct Sky {
    light: vec4<f32>, // x 天空的亮度 0..1
    fog: vec4<f32>,   // rgb 霧（天空）的顏色，w 霧從幾格開始
    eye: vec4<f32>,   // xyz 眼睛在哪，w 1 / 霧的厚度
};
@group(3) @binding(2) var<storage, read> sky: Sky;
```

每幀改的是 buffer：

```rust
fn upload(&self, buffers: &mut Assets<ShaderBuffer>) {
    if let Some(mut b) = buffers.get_mut(&self.buf) {
        b.clear();
        b.extend_from_slice(&self.u.words());
    }
}
```

這也是 `get_mut`，buffer 也會被當成改過。差別在 Bevy 怎麼處理改過的 buffer：我讀了 `bevy_render` 的 `storage.rs`，大小、用途都沒變的話，它**沿用原本的 GPU buffer**，只把新的資料寫進去，用這塊 buffer 的材質不用重新準備。所以一定要寫一樣的大小：`clear()` 再寫三個 `vec4`，不要有時多、有時少。

```text
世界畫好了：畫面上有 29 塊區塊
60 幀：材質被當成改過 0 次、buffer 60 次
60 幀：一共 0 個實體要重新準備
截圖時一天走到 0.74（黃昏）
```

![題 2 的截圖：黃昏，天空和遠處的霧是橘紅色，方塊暗了一點](screenshots/q2.png)

`SkyU` 照著色器裡 `struct Sky` 的順序排成 `[Vec4; 3]`：storage buffer 裡就是一串 bytes，Rust 和著色器要對得上。都用 `vec4` 最省事：不用煩惱對齊（`vec3` 在 GPU 上佔 16 bytes，跟 Rust 的 12 bytes 對不上）。

### 3. 改之前、改之後：差多少

題 3 把同一個會變天色的世界跑三次，每次 120 幀。畫面上只有 29 塊區塊，另外藏 1000 份在地底下（看不到、不用畫），模擬 voxel-Bevy 三百多塊區塊加上怪物和動物。這台電腦跑出來：

```text
世界畫好了：畫面上有 29 塊區塊，地底下另外藏 1000 份
共用一份材質，每幀改它：材質 1 份，平均每幀 47.4 ms（主世界 3.4 ms），每幀 1029 個實體要重新準備
每個一份材質，每幀全部改：材質 1030 份，平均每幀 112.2 ms（主世界 6.9 ms），每幀 1029 個實體要重新準備
參數在共用的 buffer：材質 1 份，平均每幀 47.9 ms（主世界 3.4 ms），每幀 0 個實體要重新準備
```

量出來的結果跟我原本以為的不一樣：

- **共用一份材質、每幀改它**：1029 個實體每幀都要重新準備，可是在這台電腦上，幀時間跟放 buffer 的時候差不多（47.4 和 47.9 毫秒，跑兩次會互有高低）。
- **每個一份材質、每幀全部改**：每幀從 48 毫秒變成 112 毫秒。要重新準備的實體一樣是 1029 個，多的是 1030 份材質每一份都被當成改過：差別在被改的材質有幾份，不在用它的實體有幾個。

這台電腦沒有顯示卡，畫圖是 CPU 做的（Xvfb 加軟體繪圖），每幀 47 毫秒大部分花在畫圖。你的電腦數字會不一樣，但兩個結論的方向應該一樣：**每份材質、每幀都改**最傷；共用一份材質改了，影響小很多。

所以規則是：

- 每幀會變、大家都一樣的（天色、太陽、霧、時間）：放共用的 buffer。
- 每一隻不一樣、偶爾才變的（受傷變紅、火把照到）：可以放在那隻自己的材質，但**有變才寫**。

### 4. 有變才寫

voxel-Bevy 的角色材質就是這樣：

```rust
/// 有變才寫:`get_mut` 就算值一樣也會讓材質算改過
pub fn set_char(mats: &mut Assets<CharMaterial>, h: &Handle<CharMaterial>, u: CharUniform) {
    if mats.get(h).is_some_and(|m| m.u != u)
        && let Some(mut m) = mats.get_mut(h)
    {
        m.u = u;
    }
}
```

先用 `get`（只讀，不會算改過）比較，真的不一樣才 `get_mut` 寫進去。`CharUniform` 要 `derive(PartialEq)` 才能比。（照題 1 量到的，精確地說是「寫進去才算改過」，只拿 `get_mut` 不寫不會。）

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。

這是兩個 commit 改的：`e44795b`（方塊材質）和 `a6af039`（角色材質）。更新紀錄寫著：

> 方塊材質不再每幀被當成改過：天空、太陽、霧、挖的裂痕改放在兩份材質共用的 storage buffer（`VoxelParams`），三百多個區塊網格不用每幀重新準備。

> 角色和掉落物的材質不再每幀被當成改過：太陽和天光改放所有角色共用的 storage buffer（`CHAR_SKY`），材質只在火把亮度、受傷、發怒變紅時才改；畫出來的顏色跟原本一樣。

依題 3 量到的，前一個（兩份材質，大家共用）在這台電腦上影響不大，後一個（每隻角色一份）影響大得多。

`src/main.rs` 第 83–97 行 `VoxelUniform`：11 個 `Vec4`（太陽、天頂、地平線、霧、草和樹葉的季節色、眼睛、雲、天氣、正在挖的那格）。第 106–122 行：

```rust
/// 方塊著色器的參數:天空、太陽、霧每幀由 `daynight::clock` 算,正在挖的那格由 `hud` 寫。
/// 放在兩份材質共用的 storage buffer,不放進材質:改材質會讓所有區塊網格每幀重新準備一次
#[derive(Resource)]
pub struct VoxelParams {
    pub u: VoxelUniform,
    pub buf: Handle<ShaderBuffer>,
}

impl VoxelParams {
    /// 寫進 GPU(大小不變,Bevy 沿用同一個 buffer,材質不算改過)
    pub fn upload(&self, buffers: &mut Assets<ShaderBuffer>) {
```

第 124–133 行 `VoxelMaterial`：`#[storage(0, read_only)] u: Handle<ShaderBuffer>`，實心的和半透明的兩份材質共用同一塊。`src/sky/daynight.rs` 第 149–150 行每幀寫：

```rust
params.u = VoxelUniform { mine: params.u.mine, ..u };
params.upload(&mut buffers);
```

`src/mob/mobview.rs` 第 29–46 行：角色材質只放 `CharUniform`（顏色和火把），天光、太陽放在 `CHAR_SKY`。`CHAR_SKY` 是用 `uuid_handle!` 寫死的 handle：所有角色材質都直接拿這個常數，不用把 handle 傳來傳去。第 104–125 行 `sun_light` 每幀寫它。第 54–61 行 `set_char`，就是上面「有變才寫」的那段。

`assets/shaders/voxel.wesl` 第 35 行：

```wgsl
@group(3) @binding(0) var<storage, read> u: Voxel;
```

`e44795b` 只把這行的 `var<uniform>` 改成 `var<storage, read>`，著色器其他地方都沒動。

## 常見錯誤

### 每幀都寫一次「保險」

「反正值一樣，寫一下也沒差」：寫了就算改過。要嘛有變才寫，要嘛放 buffer。

### 用 `iter_mut` 找一份材質

`for (id, m) in materials.iter_mut()` 走過的每一份都算改過，就算你只改其中一份、甚至一份都沒改。用 `iter()` 找，找到再 `get_mut`。

### buffer 的大小變來變去

`clear()` 之後寫的數量不一樣，buffer 的大小就變了，Bevy 會開一塊新的 GPU buffer，用它的材質全部要重新準備，等於白做。固定寫一樣多。

### Rust 和著色器的欄位順序不一樣

storage buffer 只是一串 bytes，Rust 那邊照 `[light, fog, eye]` 寫，著色器的 struct 也要照這個順序。順序錯了不會有錯誤訊息，只是畫面怪怪的（霧的顏色變成亮度）。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `MINI_SHOT=shot.png cargo run --bin q1` | `MINI_SHOT=shot.png cargo run --example q1` |
| 題 2 | `MINI_SHOT=shot.png cargo run --bin q2` | `MINI_SHOT=shot.png cargo run --example q2` |
| 題 3（挑戰） | `MINI_SHOT=shot.png cargo run --bin q3` | `MINI_SHOT=shot.png cargo run --example q3` |

三題都會開視窗。沒設 `MINI_SHOT` 也會照樣量、照樣印，只是不截圖、不結束（按視窗的關閉鈕結束）。`assets/shaders/` 多了 `sky.wesl`（storage buffer）和 `sky_u.wesl`（uniform，題 3 的「改之前」）。

### 題 1：get_mut 會讓幾個區塊重新準備

寫 `poke`。參考解答的輸出：

```text
世界畫好了：畫面上有 29 塊區塊
不碰材質：30 幀一共 0 個實體要重新準備（每幀 0 個）
get_mut 只拿來看：30 幀一共 0 個實體要重新準備（每幀 0 個）
get_mut 寫一樣的值：30 幀一共 870 個實體要重新準備（每幀 29 個）
```

### 題 2：天空的參數放進 storage buffer

寫 `upload` 和 `day_night`。參考解答的輸出：

```text
世界畫好了：畫面上有 29 塊區塊
60 幀：材質被當成改過 0 次、buffer 60 次
60 幀：一共 0 個實體要重新準備
截圖時一天走到 0.74（黃昏）
```

### 題 3（挑戰）：改之前、改之後

寫 `day_night`：第 1、3 段把天色寫進每一份 `InMaterial`，第 5 段寫進 buffer。毫秒數每次、每台電腦都不一樣。參考解答的輸出：

```text
世界畫好了：畫面上有 29 塊區塊，地底下另外藏 1000 份
共用一份材質，每幀改它：材質 1 份，平均每幀 47.4 ms（主世界 3.4 ms），每幀 1029 個實體要重新準備
每個一份材質，每幀全部改：材質 1030 份，平均每幀 112.2 ms（主世界 6.9 ms），每幀 1029 個實體要重新準備
參數在共用的 buffer：材質 1 份，平均每幀 47.9 ms（主世界 3.4 ms），每幀 0 個實體要重新準備
```

## 小結

- `get_mut` 寫進去，材質就算改過：用它的實體都要重新準備，值一樣也算；`iter_mut` 走過的全部算。
- 每幀會變、大家共用的參數放 storage buffer，大小固定；材質裡只放 handle。
- 量了才知道哪裡貴：這台電腦上，「每隻各一份材質、每幀都改」最傷，共用一份改了影響小很多。

## 延伸閱讀

- [Bevy 的 `ShaderBuffer`](https://docs.rs/bevy/0.20.1/bevy/render/storage/struct.ShaderBuffer.html)（英文）
- [Bevy 的 `AssetMut`](https://docs.rs/bevy/0.20.1/bevy/asset/struct.AssetMut.html)（英文）：寫進去才算改過
