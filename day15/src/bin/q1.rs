//! Day 15 題 1：身體碰到哪幾格
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day15::block::{STONE, solid};
use day15::world::{Chunk, World};

/// 半個身體寬
const PW: f32 = 0.3;
/// 身體高
const PH: f32 = 1.6;

/// 一個盒子：(x0, x1, y0, y1, z0, z1)
type Aabb = (f32, f32, f32, f32, f32, f32);

/// 腳底中心在 pos 的身體
fn body(pos: [f32; 3]) -> Aabb {
    let [x, y, z] = pos;
    (x - PW, x + PW, y, y + PH, z - PW, z + PW)
}

/// 盒子碰到的每一格實心方塊都呼叫 f(x, y, z)。剛好貼著邊不算碰到
fn for_overlaps(w: &World, b: Aabb, mut f: impl FnMut(i32, i32, i32)) {
    todo!("把盒子蓋到的格子都走一遍，實心而且三個方向都重疊才呼叫 f")
}

fn box_free(w: &World, b: Aabb) -> bool {
    todo!("用 for_overlaps 看有沒有碰到任何一格")
}

/// 測試用的小世界：y = 0 是一整片石頭地板，x = 2 有一道兩格高的牆
fn test_world() -> World {
    let mut w = World::default();
    for cz in -1..=1 {
        for cx in -1..=1 {
            w.chunks.insert((cx, cz), Chunk::empty());
        }
    }
    for z in -8..8 {
        for x in -8..8 {
            w.set(x, 0, z, STONE);
        }
        w.set(2, 1, z, STONE);
        w.set(2, 2, z, STONE);
    }
    w
}

fn main() {
    let w = test_world();
    for (what, pos) in [
        ("站在地上", [0.5, 1.0, 0.5]),
        ("陷進地板 0.1 格", [0.5, 0.9, 0.5]),
        ("右手剛好貼著牆", [1.7, 1.0, 0.5]),
        ("右手伸進牆 0.05 格", [1.75, 1.0, 0.5]),
        ("站在兩格中間", [1.0, 0.95, 1.0]),
    ] {
        let mut hit = Vec::new();
        for_overlaps(&w, body(pos), |x, y, z| hit.push((x, y, z)));
        println!(
            "{what} {pos:?}：{}，碰到 {hit:?}",
            if box_free(&w, body(pos)) {
                "空的"
            } else {
                "卡住"
            }
        );
    }
}
