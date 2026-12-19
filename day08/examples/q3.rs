//! Day 8 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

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
        if y < 0 {
            return OUTSIDE;
        }
        if y >= CH {
            return AIR;
        }
        let (cp, lx, lz) = split(x, z);
        match self.chunks.get(&cp) {
            Some(c) => c.blocks[Chunk::idx(lx, y, lz)],
            None => OUTSIDE,
        }
    }

    /// 放一個方塊，放成功回傳 true。y 超出 0..CH、或那一塊還沒載入，就不放、回傳 false
    fn set(&mut self, x: i32, y: i32, z: i32, id: u8) -> bool {
        if !(0..CH).contains(&y) {
            return false;
        }
        let (cp, lx, lz) = split(x, z);
        let Some(c) = self.chunks.get_mut(&cp) else {
            return false;
        };
        c.blocks[Chunk::idx(lx, y, lz)] = id;
        true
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
