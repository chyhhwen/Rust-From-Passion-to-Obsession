//! Day 17 題 2：會爬會掉的 A*
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day17::block::{STONE, WATER, solid};
use day17::world::{Chunk, World};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// 一次最多看幾格（太遠或繞太大圈就放棄，先走到看過最近的那格）
const NODES: usize = 1200;

type Cell = [i32; 3];

/// 身體可以在這格：不是實心的
fn free(w: &World, x: i32, y: i32, z: i32) -> bool {
    !solid(w.get(x, y, z))
}

/// 站得住：腳下實心、身體兩格空
fn stand(w: &World, x: i32, y: i32, z: i32) -> bool {
    todo!("腳下實心、身體兩格空")
}

/// 從 (x, y, z) 往旁邊走一格到 (nx, nz)，會站在哪一層：
/// 同一層、往上爬 1 格（頭上要有空間）、往下掉 1 到 3 格
fn next_y(w: &World, x: i32, y: i32, z: i32, nx: i32, nz: i32) -> Option<i32> {
    todo!("同一層、爬 1 格（頭上要空）、掉 1 到 3 格")
}

fn h(a: Cell, b: Cell) -> f32 {
    let (dx, dz) = ((a[0] - b[0]).abs() as f32, (a[2] - b[2]).abs() as f32);
    dx.max(dz) + 0.414 * dx.min(dz)
}

/// A*：從 a 走到 b 的路（不含 a）。走不到就走到看過離 b 最近的那格。None：a 站不住
fn find(w: &World, a: Cell, b: Cell) -> Option<Vec<Cell>> {
    todo!("題 1 的 A* 搬到 3D：直走用 next_y，斜走只走同一層；記住看過離終點最近的那格")
}

/// 測試的小世界：地板 y = 0；x = 3..=6 墊高一格（台階）；
/// x = 5 有一道兩格高的牆，只在 z = 4 留了一個缺口；(10, 1..=3, 2) 是一根三格高的柱子
fn test_world() -> World {
    let mut w = World::default();
    for cz in -1..=1 {
        for cx in -1..=1 {
            w.chunks.insert((cx, cz), Chunk::empty());
        }
    }
    for z in -2..8 {
        for x in -2..14 {
            w.set(x, 0, z, STONE);
        }
        for x in 3..=6 {
            w.set(x, 1, z, STONE);
        }
        if z != 4 {
            w.set(5, 2, z, STONE);
            w.set(5, 3, z, STONE);
        }
    }
    for y in 1..=3 {
        w.set(10, y, 2, STONE);
    }
    w
}

fn main() {
    let w = test_world();
    let a = [0, 1, 2];
    println!(
        "站得住嗎：(0, 1, 2) {}、(0, 0, 2) {}、(4, 2, 2) {}",
        stand(&w, 0, 1, 2),
        stand(&w, 0, 0, 2),
        stand(&w, 4, 2, 2)
    );
    for b in [[12, 1, 2], [10, 4, 2]] {
        let path = find(&w, a, b).unwrap();
        let end = *path.last().unwrap();
        println!(
            "從 {a:?} 到 {b:?}：{} 步，最後在 {end:?}{}",
            path.len(),
            if end == b {
                ""
            } else {
                "（走不到，停在最近的地方）"
            }
        );
        println!("  {path:?}");
    }
    println!("從空中出發：{:?}", find(&w, [0, 5, 2], [12, 1, 2]));
}
