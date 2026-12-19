//! Day 19 題 1 參考解答
//!
//! 執行：cargo run --example q1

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
    let mut g = [cell(o[0]), cell(o[1]), cell(o[2])];
    let st = d.map(|v| if v > 0.0 { 1 } else { -1 });
    // 每一軸走過一整格，要沿著視線走多遠
    let td = [(1.0 / d[0]).abs(), (1.0 / d[1]).abs(), (1.0 / d[2]).abs()];
    // 每一軸走到下一條格線，要沿著視線走多遠
    let mut tm = [0f32; 3];
    for i in 0..3 {
        tm[i] = if d[i] != 0.0 {
            (g[i] as f32 + if d[i] > 0.0 { 1.0 } else { 0.0 } - o[i]) / d[i]
        } else {
            f32::INFINITY
        };
    }
    // t：沿著視線走到現在這一格的入口有多遠
    let (mut prev, mut n, mut t) = (g, [0; 3], 0.0);
    while t <= REACH {
        if w.get(g[0], g[1], g[2]) != AIR {
            return Some(Hit { block: g, prev, n });
        }
        prev = g;
        // 哪一軸的格線最近，就跨過那一軸
        let i = if tm[0] < tm[1] {
            if tm[0] < tm[2] { 0 } else { 2 }
        } else if tm[1] < tm[2] {
            1
        } else {
            2
        };
        t = tm[i];
        tm[i] += td[i];
        g[i] += st[i];
        n = [0; 3];
        n[i] = -st[i];
    }
    None
}

/// 對照組：沿著視線每 step 格取一個點，看那個點在哪一格
fn target_sampled(w: &World, o: [f32; 3], d: [f32; 3], step: f32) -> Option<[i32; 3]> {
    let mut t = 0.0;
    while t <= REACH {
        let p = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
        let g = [cell(p[0]), cell(p[1]), cell(p[2])];
        if w.get(g[0], g[1], g[2]) != AIR {
            return Some(g);
        }
        t += step;
    }
    None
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
