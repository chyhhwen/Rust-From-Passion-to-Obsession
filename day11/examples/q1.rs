//! Day 11 題 1 參考解答
//!
//! 執行：cargo run --example q1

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
    let (mut all, mut seen) = (0, 0);
    for y in 0..CH {
        for z in 0..CW {
            for x in 0..CW {
                let (wx, wz) = (cp.0 * CW + x, cp.1 * CW + z);
                if !solid(w.get(wx, y, wz)) {
                    continue;
                }
                for s in STEP {
                    all += 1;
                    // 旁邊那格是實心的，這一面被擋住了，看不到
                    if !solid(w.get(wx + s[0], y + s[1], wz + s[2])) {
                        seen += 1;
                    }
                }
            }
        }
    }
    (all, seen)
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
