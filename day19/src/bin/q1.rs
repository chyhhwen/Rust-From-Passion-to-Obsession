//! Day 19 題 1：看到哪一格
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day19::block::{AIR, STONE};
use day19::world::{Chunk, World};

/// 視線最遠看多遠（格）
const REACH: f32 = 7.0;

/// 看到的那一格（block）和它前面那一格（prev，放方塊放在這裡），n 是碰到的那一面朝哪
#[derive(Debug, PartialEq)]
struct Hit {
    block: [i32; 3],
    prev: [i32; 3],
    n: [i32; 3],
}

fn cell(v: f32) -> i32 {
    v.floor() as i32
}

/// 從眼睛 o 往 d（單位向量）看過去，一格一格走（DDA），碰到第一個不是空氣的就停
fn target(w: &World, o: [f32; 3], d: [f32; 3]) -> Option<Hit> {
    todo!("DDA：算出每一軸到下一條格線多遠，每次跨過最近的那一軸，碰到不是空氣的就停")
}

/// 對照組：沿著視線每 step 格取一個點，看那個點在哪一格
fn target_sampled(w: &World, o: [f32; 3], d: [f32; 3], step: f32) -> Option<[i32; 3]> {
    todo!("沿著視線每 step 格取一個點，看在哪一格")
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / l)
}

/// 地板 y = 0；x = 3 一道兩格高的牆；(1, 1, 3) 一顆石頭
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
        w.set(3, 1, z, STONE);
        w.set(3, 2, z, STONE);
    }
    w.set(1, 1, 3, STONE);
    w
}

fn main() {
    let w = test_world();
    let eye = [0.5, 2.5, 0.5];
    for (what, d) in [
        ("往 +x 看", [1.0, 0.0, 0.0]),
        ("往下看", [0.0, -1.0, 0.0]),
        ("往右下看", [1.0, -1.0, 0.0]),
        ("往 +z 斜下看", [0.0, -0.5, 1.0]),
        ("往天上看", [0.0, 1.0, 0.0]),
    ] {
        println!("{what}：{:?}", target(&w, eye, norm(d)));
    }
    // 隨機 10000 條視線，比較兩種寫法
    let mut seed = 1u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0 * 2.0 - 1.0
    };
    let mut miss = [0; 2];
    for _ in 0..10_000 {
        let d = norm([rnd(), rnd() * 0.5 - 0.5, rnd()]);
        let want = target(&w, eye, d).map(|h| h.block);
        for (k, step) in [0.1f32, 0.01].into_iter().enumerate() {
            if target_sampled(&w, eye, d, step) != want {
                miss[k] += 1;
            }
        }
    }
    println!(
        "隨機 10000 條視線：每 0.1 格取一點，有 {} 條看到的不一樣；每 0.01 格，{} 條",
        miss[0], miss[1]
    );
}
