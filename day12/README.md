# Day 12｜自訂材質和著色器

[← Day 11](../day11/README.md)｜[課程總覽](../README.md)｜[Day 13 →](../day13/README.md)

> 第二週：方塊世界　·　預計 1.5 小時

## 今天的目標

- 寫一個自己的材質：`AsBindGroup` 把 Rust 的欄位送上顯示卡，`Material` 告訴 Bevy 用哪一支著色器。
- 看懂一支最小的片段著色器（WESL）：從 Bevy 拿到法線和顏色，算出每個像素的顏色。
- 把四張 16 × 16 的小圖疊成一份「材質陣列」，讓每一面用不同的圖，一個區塊還是一次畫完。

## 生活小故事：印章店的抽屜

阿姨開了一家刻印章的小店。客人要印草地，她拿綠色的章；要印泥土，換一個棕色的章。章越刻越多，桌上擺不下，每換一個章都要去倉庫翻一次，一張卡片印半天。

後來她買了一個有編號的抽屜櫃：每一格放一個章，大小都一樣，一號草地頂、二號草地側面、三號泥土、四號石頭。客人的訂單上只要寫「這裡印 2 號」，她手一伸就拿到，不用離開座位。

訂單上那個「2」，她還規定要寫在固定的位置，不然她看不懂。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 阿姨照訂單印出來 | 著色器照網格算出每個像素的顏色 |
| 一個章一張小圖 | 一層 16 × 16 的材質 |
| 有編號、每格一樣大的抽屜櫃 | 材質陣列（`texture_2d_array`），每層一樣大 |
| 訂單上寫「印 2 號」 | 頂點帶著層號（借第二組 UV 放） |
| 訂單的格式要固定 | Rust 的 `#[texture(0)]` 要對上著色器的 `@binding(0)` |
| 每換一個章跑一次倉庫 | 每種方塊一份材質，一個區塊要分好幾次畫 |

## 原理

### 1. 材質是什麼

第 11 天用的是 Bevy 內建的 `StandardMaterial`，它照真實世界的光線算顏色，參數很多。方塊世界要的東西很特別：草的顏色跟著季節變、水會晃、遠處要起霧。這些內建的材質都沒有，所以 voxel-Bevy 自己寫了一個。

一個自己的材質是兩半：

- **Rust 這半**：一個 struct，`#[derive(AsBindGroup)]` 會把它的欄位送上顯示卡。每個欄位標上 binding 的編號。
- **著色器這半**：顯示卡上跑的小程式，用同樣的編號把欄位拿出來，算出每個像素的顏色。

```rust
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct TintMaterial {
    #[uniform(0)]
    tint: LinearRgba,
}

impl Material for TintMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/q1.wesl".into() // 從 assets/ 算起
    }
}
```

然後要加 `MaterialPlugin::<TintMaterial>::default()`，Bevy 才知道要替這種材質準備管線。用的時候跟 `StandardMaterial` 一樣：`materials.add(...)` 拿到 handle，放進 `MeshMaterial3d`。

### 2. 最小的著色器

著色器是 `assets/shaders/q1.wesl`。WESL 是 WGSL（WebGPU 的著色器語言）加上 `import`，Bevy 0.20 不用開任何 feature 就認得：

```wgsl
struct In {
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(5) color: vec4<f32>,
};

@group(3) @binding(0) var<uniform> tint: vec4<f32>;

@fragment
fn fragment(in: In) -> @location(0) vec4<f32> {
    let sun = normalize(vec3<f32>(0.4, 1.0, 0.25));
    let lit = 0.45 + 0.55 * max(dot(normalize(in.world_normal), sun), 0.0);
    return vec4<f32>(in.color.rgb * tint.rgb * lit, 1.0);
}
```

- 我們只寫**片段著色器**：每個像素跑一次，回傳它的顏色。頂點著色器（把頂點搬到畫面上）用 Bevy 本來的。
- `In` 是 Bevy 的頂點著色器交出來的東西。`location` 的編號是 Bevy 定好的：0 位置、1 法線、2 第一組 UV、3 第二組 UV、5 顏色。只拿要用的就好，編號不能錯。
- 材質放在第 3 組（`@group(3)`），`@binding(0)` 對上 Rust 的 `#[uniform(0)]`。
- 打光自己算：法線和太陽方向的內積，面向太陽的最亮，背對的剩 45%。

題 1 用這支著色器畫第 11 天的地形，色調是傍晚的暖色：

![題 1 的截圖](screenshots/q1.png)

草地的側面也是綠的：頂點顏色是一個方塊一種，分不出哪一面。這就是要材質陣列的原因。

### 3. 材質陣列

方塊世界每一種方塊、每一面都可能是不同的圖。最直覺的做法是每張圖一份材質，可是一份材質要分開畫一次，一個區塊裡有草、土、石頭，就要拆成三個網格、畫三次。

材質陣列是把好幾張**一樣大**的圖疊在一起，當成一張圖送上顯示卡。網格的每個頂點說「我用第幾層」，著色器照層號去拿：

```wgsl
@group(3) @binding(0) var tex: texture_2d_array<f32>;
@group(3) @binding(1) var samp: sampler;

let layer = i32(in.uv_b.x + 0.5);
let c = textureSample(tex, samp, in.uv, layer);
```

資料的排法很簡單：第 0 層的 16 × 16 個像素，接著第 1 層，一層接一層。題 2 做了四層：

```text
圖片 16 × 16，4 層，資料 4096 bytes
```

16 × 16 × 4 層 × 4 bytes（紅綠藍和透明度）= 4,096 bytes。建圖的時候要告訴它兩件事：

```rust
// 這是陣列，不是一張普通的圖
img.texture_view_descriptor = Some(TextureViewDescriptor {
    dimension: Some(TextureViewDimension::D2Array),
    ..default()
});
// 放大時取最近的像素：方塊要像素風，不要糊成一片
img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
    mag_filter: ImageFilterMode::Nearest,
    min_filter: ImageFilterMode::Nearest,
    ..default()
});
```

### 4. 頂點多帶兩樣東西

每個頂點要多帶：

- **UV**（`ATTRIBUTE_UV_0`）：這個頂點在圖上的位置，0 到 1。一面的四個角是 (0,1)、(0,0)、(1,0)、(1,1)，跟第 11 天 `box_face` 的頂點順序對齊，圖的上緣對著方塊的上緣。
- **層號**：Bevy 沒有「層號」這種頂點屬性，所以借第二組 UV（`ATTRIBUTE_UV_1`）的 x 來放。著色器裡就是 `uv_b`。

層號是整數，送到顯示卡變成浮點數，三角形中間的像素拿到的是三個頂點內插出來的值。同一面四個頂點的層號都一樣，內插完還是同一個數，但浮點數可能是 2.9999，所以著色器加 0.5 再取整。

題 3 的地形：

![題 3 的截圖](screenshots/q3.png)

草地的側面終於是上綠下棕了。每個頂點多帶 4 個浮點數，25 塊多了 39,708 × 16 bytes，大約 620 KB。

### 5. 先看它壞掉：只有一層的陣列

題 3 如果把設 `D2Array` 那幾行拿掉，**還是畫得出來**（實測）。顯示卡看到一張圖有 4 層，自己猜它是陣列。

可是陣列只有 1 層的時候（比如剛開始只做了一張草地的圖），它會猜成普通的圖，程式一開就停：

```text
ERROR bevy_render::error_handler: Caught rendering error: Validation Error

Caused by:
  In Device::create_bind_group, label = 'ArrayMaterial'
    Texture binding 0 expects dimension = D2Array, but given a view with dimension = D2

ERROR bevy_render::error_handler: Quitting the application due to Validation RenderError
```

所以不管幾層都明白寫出 `D2Array`，不要靠它猜。

## 對照 voxel-Bevy

以下行號都是 voxel-Bevy commit `f45f476`。

`src/main.rs` 第 124–148 行是它的材質：

```rust
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct VoxelMaterial {
    #[storage(0, read_only)]
    u: Handle<ShaderBuffer>,
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    tex: Handle<Image>,
    /// 半透明(水、玻璃)的那一份
    blend: bool,
}
```

跟題 3 一樣是材質陣列加取樣方式，只是往後挪了一號：第 0 號是一大塊參數（天空顏色、太陽方向、霧、季節的草色……，`VoxelUniform` 第 82–103 行，11 個 `vec4`），用的是 storage buffer 不是 uniform，原因第 28 天講。`blend` 沒有標編號，不會送上顯示卡，只在 Rust 這邊決定 `alpha_mode`：一份不透明、一份半透明，第 647–648 行做了兩份。

`assets/shaders/voxel.wesl` 第 35–37 行、第 39–46 行跟題 3 的著色器幾乎一樣：

```wgsl
@group(3) @binding(0) var<storage, read> u: Voxel;
@group(3) @binding(1) var tex: texture_2d_array<f32>;
@group(3) @binding(2) var samp: sampler;

struct In {
    @builtin(position) frag: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
};
```

第 192–193 行取材質，也是加 0.5 再取整：

```wgsl
let lay = i32(in.uv_b.x + 0.5);
let s = textureSample(tex, samp, in.uv, lay);
```

它的頂點顏色不放顏色：第 194 行把 `color.w` 當成旗標（草、樹葉、會發光、水、天空……），著色器看旗標決定要不要染季節色、要不要晃。

`src/main.rs` 第 515–572 行的 `texture_array` 是題 2 的大版本：264 層，每層 16 × 16，還多做了 8、4、2、1 像素的縮小版（`mip_level_count = 5`），遠處的方塊才不會一閃一閃。

`src/art/textures.rs` 第 58–79 行的 `layer` 是題 2 的 `layer_of`：大部分方塊佔三層（0 上、1 側、2 下），`base(b) + f`。

## 常見錯誤

### 忘了加 MaterialPlugin

```text
thread 'Render thread' panicked at …/bevy_ecs-0.20.1/src/error/handler.rs:128:1:
Encountered an error in system `q3::setup`: Parameter `ResMut<Assets<ArrayMaterial>>` failed validation: Resource does not exist
```

`Assets<ArrayMaterial>` 是 `MaterialPlugin` 建的。第 2 天看過一樣的錯誤：資源不存在。

### 著色器寫錯了

少一個分號：

```text
ERROR bevy_render::render_resource::pipeline_cache: failed to process shader error:
error: chars 702..705: unexpected token `let`, expected `"&", "&&", "/", "[", "==", "!=", ">", ">=", ">>", "<", "<=", "<<", "%", "-", "--", ".", "+", "|", "||", ";", "*", "^"`
  --> shaders/q3.wesl:20:5
   |
20 |     let c = textureSample(tex, samp, in.uv, layer);
   |     ^^^ chars 702..705: unexpected token `let`, expected …
```

著色器在**執行時**才編譯，`cargo build` 不會發現。程式照跑，只是用到這個材質的東西都不見了（實測截圖只剩天空），要看終端機有沒有紅色的 ERROR。錯誤指的行是下一行，分號其實少在上一行的結尾。

### 著色器要的頂點屬性，網格沒有

著色器拿了 `@location(3) uv_b`，網格忘了放 `ATTRIBUTE_UV_1`：

```text
ERROR bevy_render::error_handler: Caught rendering error: Validation Error

Caused by:
  In Device::create_render_pipeline, label = 'opaque_mesh_pipeline'
    Error matching ShaderStages(FRAGMENT) shader requirements against the pipeline
      Location[3] Float32x2 interpolated as Some(Perspective) with sampling Some(Center) is not provided by the previous stage outputs
        Input is not provided by the earlier stage in the pipeline
```

Bevy 的頂點著色器只交出網格有的東西，片段著色器要的 location 3 沒人給。

### 陣列只有一層，沒寫 D2Array

見原理第 5 節。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

`src/mesh.rs` 是昨天題 3 的 `MeshData`、`build`、`to_mesh`。著色器在 `assets/shaders/`，已經寫好了，題目是 Rust 這一半。題 1、題 3 會開視窗，`MINI_SHOT=shot.png` 會在第 60 幀截一張圖再結束。

### 題 1：自己的材質

寫 `tint` 和 `fragment_shader`：`tint` 回傳色調 (1.0, 0.85, 0.7) 的 `TintMaterial`，`fragment_shader` 回傳 `"shaders/q1.wesl"`。參考解答的輸出：

```text
25 塊一共 9927 面，材質 1 份（色調 1.00, 0.85, 0.70）
```

試試看：把色調改成 (0.6, 0.7, 1.0)，看起來像什麼時候？

### 題 2：材質陣列

寫 `pixel`、`texture_array`、`layer_of`。`pixel` 決定第幾層的哪個像素是什麼顏色：第 0 層草、第 1 層上面 2 到 4 排是草（每一行長度用 `hash` 決定）下面是土、第 2 層土、第 3 層石頭，每個像素再乘 0.85 到 1.15 倍的亮度。參考解答的輸出：

```text
圖片 16 × 16，4 層，資料 4096 bytes
檢視方式 Some(D2Array)
草地六面用的層：[1, 1, 0, 2, 1, 1]
石頭六面用的層：[3, 3, 3, 3, 3, 3]
第 1 層的上面 6 排：
GGGGGGGGGGGGGGGG
GGGGGGGGGGGGGGGG
GdGdGGdGGdGGGddG
GdGdGdddddddGddd
dddddddddddddddd
dddddddddddddddd
```

這題不用開視窗：`Image` 只是一塊記憶體，送上顯示卡是之後的事。

### 題 3（挑戰）：貼上材質的地形

`ArrayMaterial`、`texture_array`（從題 2 抄過來）、`setup` 都寫好了。你要寫 `build` 和 `to_mesh`：每一面除了位置和法線，還要放 `FACE_UV` 和 `[層號, 0.0]`，再放進 `ATTRIBUTE_UV_0`、`ATTRIBUTE_UV_1`。參考解答的輸出：

```text
25 塊一共 9927 面，39708 個頂點，每個頂點多帶 uv 和層號
```

截圖就是原理第 4 節那張。

想一想：`FACE_UV` 的 v 如果寫反了（上下顛倒），哪一種方塊看得出來？

## 小結

- 自己的材質是兩半：Rust 的 struct（`AsBindGroup`，每個欄位標 binding 編號）和著色器（同樣的編號拿出來），加上 `MaterialPlugin`。
- 著色器在執行時才編譯，寫錯不會擋住 `cargo build`，要看終端機的 ERROR。
- 材質陣列把一樣大的圖疊成一份，頂點用第二組 UV 帶層號，一個區塊不管幾種方塊都一次畫完；記得明白寫 `D2Array`。

## 延伸閱讀

- [bevy 0.20.1 的 API 文件](https://docs.rs/bevy/0.20.1/bevy/)：搜尋 `Material`、`AsBindGroup`、`TextureViewDimension`
- [Bevy 範例：array_texture](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/shader/array_texture.rs)：Bevy 官方的材質陣列範例
- [WGSL 規格](https://www.w3.org/TR/WGSL/)（英文）
- [WESL](https://wesl-lang.dev/)：WGSL 加上 import（英文）
