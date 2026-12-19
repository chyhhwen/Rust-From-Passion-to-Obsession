//! Day 8 題 3（挑戰）：整個世界：載入了哪幾塊就有哪幾塊
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use std::collections::HashMap;

const CW: i32 = 16;
const CH: i32 = 64;
const CHUNK_LEN: usize = (CW * CH * CW) as usize;

const AIR: u8 = 0;
const STONE: u8 = 7;
/// 沒載入的地方和世界底下回傳這個：當成實心的，物理和網格才不會「掉出去」（跟 voxel-Bevy 一樣）
const OUTSIDE: u8 = STONE;

type ChunkPos = (i32, i32);

fn split(wx: i32, wz: i32) -> (ChunkPos, i32, i32) {
    (
        (wx.div_euclid(CW), wz.div_euclid(CW)),
        wx.rem_euclid(CW),
        wz.rem_euclid(CW),
    )
}

#[derive(Clone)]
struct Chunk {
    blocks: Vec<u8>,
}

impl Chunk {
    fn empty() -> Self {
        Chunk {
            blocks: vec![AIR; CHUNK_LEN],
        }
    }
    fn idx(x: i32, y: i32, z: i32) -> usize {
        (y * CW * CW + z * CW + x) as usize
    }
}

/// 整個世界：載入了哪幾塊就有哪幾塊，所以沒有邊界
#[derive(Default)]
struct World {
    chunks: HashMap<ChunkPos, Chunk>,
}

impl World {
    /// 世界座標的方塊。世界底下、還沒載入的地方回傳 OUTSIDE；世界頂上是空氣（跟 voxel-Bevy 一樣）
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        todo!(
            "題 3：y < 0 回傳 OUTSIDE、y >= CH 回傳 AIR；用 split 找到區塊，有就讀那一格，沒有就回傳 OUTSIDE"
        )
    }

    /// 放一個方塊，放成功回傳 true。y 超出 0..CH、或那一塊還沒載入，就不放、回傳 false
    fn set(&mut self, x: i32, y: i32, z: i32, id: u8) -> bool {
        todo!(
            "題 3：y 超出 0..CH 回傳 false；用 split 和 self.chunks.get_mut 找到區塊，沒有就回傳 false，有就寫進去、回傳 true"
        )
    }
}

fn main() {
    let mut w = World::default();
    // 先「載入」兩塊：區塊 (-1, 0) 和 (0, 0)。第 14 天會改成走到哪載到哪
    w.chunks.insert((-1, 0), Chunk::empty());
    w.chunks.insert((0, 0), Chunk::empty());

    // 從 x = -3 到 x = 2 放一排石頭：會跨過兩塊的交界
    let ok = (-3..=2).filter(|&x| w.set(x, 10, 0, STONE)).count();
    println!("放了 {ok} 格");
    println!(
        "放在 (500, 10, 0)：{}（那一塊還沒載入）",
        w.set(500, 10, 0, STONE)
    );

    for x in [-4, -3, -1, 0, 2, 3] {
        println!("({x:>2}, 10, 0) 是 {}", w.get(x, 10, 0));
    }
    println!("(0, 64, 0) 是 {}（世界頂上）", w.get(0, 64, 0));
    println!("(0, -1, 0) 是 {}（世界底下）", w.get(0, -1, 0));
    println!("(500, 10, 0) 是 {}（還沒載入的區塊）", w.get(500, 10, 0));
}
