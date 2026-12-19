//! 方塊世界：切成 16 × 64 × 16 的區塊，載入了哪幾塊就有哪幾塊（第 8 天）。
//! 這個檔案不依賴 Bevy，邏輯都能直接測。

use std::collections::HashMap;

pub const CW: i32 = 16; // 區塊寬（x、z）
pub const CH: i32 = 64; // 世界高（y）
pub const CHUNK_LEN: usize = (CW * CH * CW) as usize;

pub const AIR: u8 = 0;
pub const STONE: u8 = 7;
/// 沒載入的地方和世界底下回傳這個：當成實心的
pub const OUTSIDE: u8 = STONE;

pub type ChunkPos = (i32, i32);

/// 世界座標 → (區塊座標, 區塊裡的 x, 區塊裡的 z)
pub fn split(wx: i32, wz: i32) -> (ChunkPos, i32, i32) {
    (
        (wx.div_euclid(CW), wz.div_euclid(CW)),
        wx.rem_euclid(CW),
        wz.rem_euclid(CW),
    )
}

/// 一個區塊：16,384 格，每格一個 u8 方塊編號
#[derive(Clone)]
pub struct Chunk {
    pub blocks: Vec<u8>,
}

impl Chunk {
    pub fn empty() -> Self {
        Chunk {
            blocks: vec![AIR; CHUNK_LEN],
        }
    }
    pub fn idx(x: i32, y: i32, z: i32) -> usize {
        (y * CW * CW + z * CW + x) as usize
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        self.blocks[Self::idx(x, y, z)]
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, id: u8) {
        self.blocks[Self::idx(x, y, z)] = id;
    }
}

/// 整個世界
#[derive(Default)]
pub struct World {
    pub chunks: HashMap<ChunkPos, Chunk>,
}

impl World {
    /// 世界底下、還沒載入的地方回傳 OUTSIDE；世界頂上是空氣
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

    /// 放一個方塊，放成功回傳 true
    pub fn set(&mut self, x: i32, y: i32, z: i32, id: u8) -> bool {
        if !(0..CH).contains(&y) {
            return false;
        }
        let (cp, lx, lz) = split(x, z);
        let Some(c) = self.chunks.get_mut(&cp) else {
            return false;
        };
        c.set(lx, y, lz, id);
        true
    }
}
