//! Day 8 題 2 參考解答
//!
//! 執行：cargo run --example q2

const CW: i32 = 16; // 區塊寬（x、z）
const CH: i32 = 64; // 世界高（y）
const CHUNK_LEN: usize = (CW * CH * CW) as usize;

const AIR: u8 = 0;
const STONE: u8 = 7;

/// 一個區塊：16 × 64 × 16 = 16,384 格，每格一個 u8 方塊編號，排成一條 Vec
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

    /// (x, y, z) 是第幾格：同一層（同一個 y）的 16 × 16 格連在一起，一層一層往上疊
    fn idx(x: i32, y: i32, z: i32) -> usize {
        (y * CW * CW + z * CW + x) as usize
    }

    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        self.blocks[Self::idx(x, y, z)]
    }

    fn set(&mut self, x: i32, y: i32, z: i32, id: u8) {
        self.blocks[Self::idx(x, y, z)] = id;
    }
}

fn main() {
    let mut c = Chunk::empty();
    println!(
        "一個區塊有 {} 格，佔 {} KB",
        c.blocks.len(),
        c.blocks.len() / 1024
    );

    // 最底下鋪一整層石頭，再在 (3, ?, 5) 蓋一根 10 格高的柱子
    for x in 0..CW {
        for z in 0..CW {
            c.set(x, 0, z, STONE);
        }
    }
    for y in 1..=10 {
        c.set(3, y, 5, STONE);
    }

    let solid = c.blocks.iter().filter(|&&b| b != AIR).count();
    println!("實心的格子：{solid}");
    println!(
        "(3, 10, 5) 是 {}，(3, 11, 5) 是 {}",
        c.get(3, 10, 5),
        c.get(3, 11, 5)
    );
    println!("(3, 10, 5) 在 Vec 的第 {} 格", Chunk::idx(3, 10, 5));
}
