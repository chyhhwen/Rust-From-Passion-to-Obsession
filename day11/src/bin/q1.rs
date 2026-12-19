//! Day 11 題 1：數一數要畫幾個面
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day11::block::solid;
use day11::terrain::generate;
use day11::world::{CH, CW, ChunkPos, World};

/// 往六個方向走一格：+x、−x、+y、−y、+z、−z（跟 voxel-Bevy 的 STEP 一樣）
const STEP: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

/// 區塊 cp 裡每一個實心方塊的六個面，數兩種：全部畫的話有幾個面、只畫看得到的有幾個面
fn count_faces(w: &World, cp: ChunkPos) -> (usize, usize) {
    todo!("題 1：走過區塊裡每一個實心方塊的六個方向；all 每面加一，旁邊那格不是實心的 seen 才加一")
}

fn main() {
    // 只載入一塊：旁邊沒載入的地方，World::get 回傳 OUTSIDE（石頭）
    let mut w = World::default();
    w.chunks.insert((0, 0), generate((0, 0), 1));
    let (all, seen) = count_faces(&w, (0, 0));
    println!(
        "只有區塊 (0, 0)：全部 {all} 面，看得到 {seen} 面（{:.1}%）",
        seen as f32 * 100.0 / all as f32
    );

    // 載入周圍 3 × 3 塊
    for cz in -1..=1 {
        for cx in -1..=1 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    let (all, seen) = count_faces(&w, (0, 0));
    println!(
        "周圍也載入了：全部 {all} 面，看得到 {seen} 面（{:.1}%）",
        seen as f32 * 100.0 / all as f32
    );
}
