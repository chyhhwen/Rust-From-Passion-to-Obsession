# Day 8｜區塊：把沒有邊界的世界切成 16×64×16

[← Day 7](../day07/README.md)｜[課程總覽](../README.md)｜[Day 9 →](../day09/README.md)

> 第二週：方塊世界　·　預計 1 小時

## 今天的目標

- 用一條 `Vec<u8>` 存一個 16 × 64 × 16 的區塊，算出 (x, y, z) 是第幾格。
- 把世界座標換成「哪一塊、塊裡的哪一格」，而且負座標也要對：`div_euclid`、`rem_euclid`。
- 用 `HashMap<(i32, i32), Chunk>` 做出沒有邊界的世界，沒載入的地方要回傳什麼。

## 生活小故事：大樓的信箱

小明住的社區有很多棟大樓，每棟有 64 層，每層 16 × 16 = 256 戶。管理員要找一戶人家，先看是哪一棟，再看幾樓、幾號。

社區往兩邊一直蓋，西邊蓋到了負的編號。有一次新來的管理員算錯了：社區規定「往西第 1 戶屬於第 -1 棟的最東邊那一戶」，他卻用一般的除法算成「第 0 棟、第 -1 號」。信箱沒有 -1 號，信就被塞進隔壁的信箱。

社區還沒蓋的地方，管理員一律當成「實心的牆」：別人問那裡有沒有人住，他回答「有牆」，不會讓人走進一片還沒蓋的空地裡掉下去。

| 故事裡 | 方塊世界裡 |
| --- | --- |
| 一棟大樓 | 一個區塊（16 × 64 × 16） |
| 第幾棟 | 區塊座標 `(cx, cz)` |
| 幾樓、幾號 | 區塊裡的 `(x, y, z)` |
| 每戶在名冊上的第幾行 | `Vec<u8>` 的第幾格：`y * 256 + z * 16 + x` |
| 往西第 1 戶是第 -1 棟的 15 號 | `(-1).div_euclid(16) == -1`、`(-1).rem_euclid(16) == 15` |
| 一般的除法算成第 0 棟、-1 號 | `-1 / 16 == 0`、`-1 % 16 == -1` |
| 還沒蓋的地方當成牆 | 沒載入的區塊回傳 `OUTSIDE`（石頭） |

## 原理

### 1. 為什麼要切成區塊

一個方塊世界如果是一個大陣列，就得先決定它有多大，而且一開始就要整個生出來。切成一塊一塊，就可以「走到哪、載到哪」：用到哪一塊才生那一塊，世界就沒有邊界。

voxel-Bevy 的區塊是 16 × 64 × 16：x、z 方向 16 格，y 方向 64 格（整個世界的高度，跟它的網頁版一樣）。y 不切，因為世界只有 64 格高。

### 2. 一個區塊：一條 `Vec<u8>`

```rust
const CW: i32 = 16; // 區塊寬（x、z）
const CH: i32 = 64; // 世界高（y）
const CHUNK_LEN: usize = (CW * CH * CW) as usize;

struct Chunk {
    blocks: Vec<u8>,
}

impl Chunk {
    fn idx(x: i32, y: i32, z: i32) -> usize {
        (y * CW * CW + z * CW + x) as usize
    }
}
```

每格一個 `u8` 方塊編號（0 是空氣、7 是石頭，第 10 天會細講），一個區塊 16,384 格，剛好 16 KB。

三維的格子排成一條：同一層（同一個 y）的 16 × 16 格連在一起，一層一層往上疊。用 `Vec<Vec<Vec<u8>>>` 也可以，但那是 1 + 64 + 1,024 個各自配置的 `Vec`，散在記憶體各處；一條 `Vec` 只配置一次，讀一整層時也是連續的。

### 3. 先看它壞掉：負座標

世界座標換成區塊，直覺的寫法是除法和餘數：

```rust
let cx = x / 16;
let lx = x % 16;
```

正數沒問題，負數就錯了。我把幾個數字印出來：

```text
  17: / % 給 ( 1,   1)   div_euclid rem_euclid 給 ( 1,  1)
  16: / % 給 ( 1,   0)   div_euclid rem_euclid 給 ( 1,  0)
  15: / % 給 ( 0,  15)   div_euclid rem_euclid 給 ( 0, 15)
   0: / % 給 ( 0,   0)   div_euclid rem_euclid 給 ( 0,  0)
  -1: / % 給 ( 0,  -1)   div_euclid rem_euclid 給 (-1, 15)
 -15: / % 給 ( 0, -15)   div_euclid rem_euclid 給 (-1,  1)
 -16: / % 給 (-1,   0)   div_euclid rem_euclid 給 (-1,  0)
 -17: / % 給 (-1,  -1)   div_euclid rem_euclid 給 (-2, 15)
```

Rust 的 `/` 往 0 捨去，所以 -1 / 16 是 0；`%` 的正負跟著被除數，所以 -1 % 16 是 -1。-1 到 -15 這 15 格都被算進了第 0 塊，而且塊裡的座標是負的。

拿負的座標去算 `idx`，有兩種結果，兩種都很糟：

```text
x=-1,y=10,z=3 → index 2607（其實是 x=15,y=10,z=2 那格）, block 0
x=-1,y=0,z=0 → index 18446744073709551615

thread 'main' (26243) panicked at day08/examples/zz.rs:12:32:
index out of bounds: the len is 16384 but the index is 18446744073709551615
```

第一行沒有任何錯誤，只是讀到了隔壁那一格。這種 bug 最難抓：世界的負半邊方塊會錯位、挖這格卻掉了那格。第二行算出負數再轉成 `usize`，變成一個超大的數字，直接 panic。

### 4. `div_euclid` 和 `rem_euclid`

```rust
fn split(wx: i32, wz: i32) -> ((i32, i32), i32, i32) {
    ((wx.div_euclid(CW), wz.div_euclid(CW)), wx.rem_euclid(CW), wz.rem_euclid(CW))
}
```

- `div_euclid` 往負無限大捨去：-1 到 -16 都是第 -1 塊。
- `rem_euclid` 一定在 0 到 15 之間：-1 是第 -1 塊的第 15 格（最東邊那格）。

兩個一起用，`cx * 16 + lx` 一定等於原本的 `x`，正數負數都一樣。只要座標可能是負的，就不要用 `/` 和 `%`。

### 5. 整個世界：`HashMap`

```rust
struct World {
    chunks: HashMap<(i32, i32), Chunk>,
}
```

key 是區塊座標，value 是那一塊。載入了哪幾塊，`HashMap` 裡就有哪幾塊，沒有大小限制。

讀一格時要決定：那一塊還沒載入怎麼辦？voxel-Bevy 的答案是回傳 `OUTSIDE`（石頭），當成實心的。物理系統看到石頭就不會讓人掉進還沒載入的地方；畫網格時，區塊邊上碰到石頭就不會多畫一圈面（第 11 天）。世界頂上則是空氣，可以跳、可以飛。

## 對照 voxel-Bevy

`voxel/world.rs` 開頭的說明就是今天的內容：

```rust
//! 方塊世界：切成 16 × 64 × 16 的區塊，走到哪載到哪，所以地圖沒有邊界。
```

第 10–62 行是 `Chunk` 和 `split`：

```rust
pub const CW: i32 = 16; // 區塊寬（x、z）
pub const CH: i32 = 64; // 世界高（y），跟網頁版一樣
pub const CHUNK_LEN: usize = (CW * CH * CW) as usize;

pub type ChunkPos = (i32, i32);

pub struct Chunk {
    pub blocks: Vec<u8>,
    /// 流動中的液體離源頭幾格（0 = 源頭或不是液體），網頁版的 flow
    pub flow: Vec<u8>,
    /// 改過、還沒存檔。沒改過的區塊不存，下次直接重新生成。
    pub dirty: bool,
    // ……箱子、種田
}

impl Chunk {
    #[inline]
    pub fn idx(x: i32, y: i32, z: i32) -> usize {
        (y * CW * CW + z * CW + x) as usize
    }
    // ……
}

/// 世界座標 → (區塊座標, 區塊內座標)
#[inline]
pub fn split(wx: i32, wz: i32) -> (ChunkPos, i32, i32) {
    ((wx.div_euclid(CW), wz.div_euclid(CW)), wx.rem_euclid(CW), wz.rem_euclid(CW))
}
```

`blocks` 旁邊還有一條一樣長的 `flow`（第 19 天的水流會用到），`dirty` 是「改過、還沒存檔」（第 20 天）。`#[inline]` 是建議編譯器把這個小函式直接展開，`idx` 每一幀會被呼叫上百萬次。

`World::get`（第 93–105 行）跟題 3 一樣：

```rust
pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
    if y < 0 {
        return OUTSIDE;
    }
    if y >= CH {
        return AIR;
    }
    let (cp, lx, lz) = split(x, z);
    match self.chunks.get(&cp) {
        Some(c) => c.get(lx, y, lz),
        None => OUTSIDE,
    }
}
```

`World::set`（第 125 行起）也是那一塊沒載入就回傳 `false`、什麼都不做。它還多做了很多事：記下祠的變動、清掉液體的流向、標成 `dirty`、通知要重算光和網格。改一個方塊會牽動這麼多東西，所以世界裡的方塊**只能用 `set` 改**，不要直接動 `blocks`。

## 常見錯誤

### 負座標用了 `/` 和 `%`

見原理第 3 節。它不一定 panic，更常見的是靜靜地讀錯格子。世界的正半邊都正常、負半邊怪怪的，第一個就懷疑這裡。

### 數字沒寫型別

```rust
for x in [17, 16, 15, 1, 0, -1, -15, -16, -17] {
    println!("{}", x.rem_euclid(16));
}
```

```text
error[E0689]: can't call method `rem_euclid` on ambiguous numeric type `{integer}`
  |
2 |     for x in [17, 16, 15, 1, 0, -1, -15, -16, -17] {
  |         - you must specify a type for this binding, like `i32`
```

跟昨天的 `{float}` 一樣：整數也要先知道是哪一種才能呼叫方法。寫成 `[17i32, 16, ...]` 就好。

### y 沒檢查範圍

`Chunk::idx` 不檢查 y。`y = 64` 會算到下一層之外：16,384 格的 `Vec` 剛好讀到第 16,384 格就超出範圍 panic，`y = 63`、`z = 16` 這種則會讀到下一層的格子。從世界座標讀寫，一律經過 `World::get`、`World::set`，讓它們先擋掉 0..64 以外的 y。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

今天的題目都不用 Bevy，是純 Rust 的規則。`src/cam.rs` 是第 7 天題 3 的飛行相機，搬進來給第 11 天畫方塊時用。

### 題 1：世界座標換成區塊座標

寫 `split`。參考解答的輸出：

```text
(   0,    0) → 區塊 (0, 0)，區塊裡 ( 0,  0)
(  15,    0) → 區塊 (0, 0)，區塊裡 (15,  0)
(  16,    0) → 區塊 (1, 0)，區塊裡 ( 0,  0)
(  -1,    0) → 區塊 (-1, 0)，區塊裡 (15,  0)
( -16,    0) → 區塊 (-1, 0)，區塊裡 ( 0,  0)
( -17,    0) → 區塊 (-2, 0)，區塊裡 (15,  0)
( 100, -100) → 區塊 (6, -7)，區塊裡 ( 4, 12)
```

做完之後，先故意改成 `/` 和 `%` 跑一次，看看哪幾行變了。

### 題 2：一個 16 × 64 × 16 的區塊

寫 `Chunk` 的 `idx`、`get`、`set`。`main` 會鋪一整層石頭，再蓋一根 10 格高的柱子。參考解答的輸出：

```text
一個區塊有 16384 格，佔 16 KB
實心的格子：266
(3, 10, 5) 是 7，(3, 11, 5) 是 0
(3, 10, 5) 在 Vec 的第 2643 格
```

想一想：266 是怎麼來的？2643 呢？

### 題 3（挑戰）：整個世界：載入了哪幾塊就有哪幾塊

寫 `World::get` 和 `World::set`：

- `get`：y < 0 回傳 `OUTSIDE`、y >= 64 回傳 `AIR`；那一塊有就讀，沒有就回傳 `OUTSIDE`。
- `set`：y 超出範圍、或那一塊沒載入，就不放、回傳 `false`；放好回傳 `true`。

`main` 會先放進兩塊（區塊 (-1, 0) 和 (0, 0)），再放一排跨過兩塊交界的石頭。參考解答的輸出：

```text
放了 6 格
放在 (500, 10, 0)：false（那一塊還沒載入）
(-4, 10, 0) 是 0
(-3, 10, 0) 是 7
(-1, 10, 0) 是 7
( 0, 10, 0) 是 7
( 2, 10, 0) 是 7
( 3, 10, 0) 是 0
(0, 64, 0) 是 0（世界頂上）
(0, -1, 0) 是 7（世界底下）
(500, 10, 0) 是 7（還沒載入的區塊）
```

想一想：`set` 碰到沒載入的區塊，為什麼不乾脆生一塊空的？（提示：那一塊之後從存檔或地形載入時會怎樣？）

## 小結

- 一個區塊是 16 × 64 × 16 = 16,384 格，用一條 `Vec<u8>` 存，`idx = y * 256 + z * 16 + x`。
- 座標可能是負的，就用 `div_euclid`、`rem_euclid`，不要用 `/` 和 `%`：錯的時候常常不會 panic，只是靜靜地讀錯格子。
- 世界是 `HashMap<(i32, i32), Chunk>`，載入了哪幾塊就有哪幾塊；沒載入的地方當成實心的石頭，世界頂上是空氣。

## 延伸閱讀

- [Rust 標準函式庫：`i32::rem_euclid`](https://doc.rust-lang.org/std/primitive.i32.html#method.rem_euclid)
- 「從入門到放棄」[Day 14：集合](https://github.com/chyhhwen/Rust-From-Getting-Started-to-Giving-Up/blob/main/day14/README.md)：`HashMap` 的 `entry`、`get_mut`
