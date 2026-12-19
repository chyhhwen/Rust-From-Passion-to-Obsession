//! Day 15 題 2：一軸一軸走
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day15::block::{STONE, solid};
use day15::world::{Chunk, World};
use std::f32::consts::FRAC_PI_4;

/// 半個身體寬
const PW: f32 = 0.3;
/// 身體高
const PH: f32 = 1.6;
/// 重力：每秒往下加速幾格
const GRAV: f32 = 18.0;
/// 最快往下掉多快
const FALL_MAX: f32 = 40.0;
/// 起跳的速度
const JUMP_V: f32 = 8.0;

/// 一個盒子：(x0, x1, y0, y1, z0, z1)
type Aabb = (f32, f32, f32, f32, f32, f32);

/// 腳底中心在 pos 的身體
fn body(pos: [f32; 3]) -> Aabb {
    let [x, y, z] = pos;
    (x - PW, x + PW, y, y + PH, z - PW, z + PW)
}

/// 盒子碰到的每一格實心方塊都呼叫 f(x, y, z)。剛好貼著邊不算碰到
fn for_overlaps(w: &World, b: Aabb, mut f: impl FnMut(i32, i32, i32)) {
    let (x0, x1, y0, y1, z0, z1) = b;
    for y in y0.floor() as i32..=y1.floor() as i32 {
        for z in z0.floor() as i32..=z1.floor() as i32 {
            for x in x0.floor() as i32..=x1.floor() as i32 {
                if !solid(w.get(x, y, z)) {
                    continue;
                }
                let (xf, yf, zf) = (x as f32, y as f32, z as f32);
                // 兩個盒子重疊：三個方向都要「我的右邊 > 你的左邊，而且我的左邊 < 你的右邊」
                if x1 > xf && x0 < xf + 1.0 && y1 > yf && y0 < yf + 1.0 && z1 > zf && z0 < zf + 1.0
                {
                    f(x, y, z);
                }
            }
        }
    }
}

fn box_free(w: &World, b: Aabb) -> bool {
    let mut free = true;
    for_overlaps(w, b, |_, _, _| free = false);
    free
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

/// 玩家：腳底中心、水平速度、垂直速度
#[derive(Clone, Debug)]
struct Player {
    pos: [f32; 3],
    vx: f32,
    vz: f32,
    g: f32,
    on_ground: bool,
    landed: bool,
}

impl Player {
    fn new(pos: [f32; 3]) -> Self {
        Player {
            pos,
            vx: 0.0,
            vz: 0.0,
            g: 0.0,
            on_ground: false,
            landed: false,
        }
    }
}

/// 這一軸（0 x、1 y、2 z）撞到東西就推出去，往哪邊推看速度 v 的方向
fn collide(w: &World, p: &mut Player, axis: usize, v: f32) {
    todo!("這一軸碰到的格子，照速度方向把身體推到格子外面；上下撞到要把 g 歸零，往下撞到是落地")
}

/// 一個物理小步（h 秒）。yaw：面向角度；mu、mv：左右、前後的輸入（-1..1）
fn step(w: &World, p: &mut Player, h: f32, yaw: f32, mu: f32, mv: f32, speed: f32) {
    todo!("重力、速度往目標靠、先 x 再 z 再 y，每一軸走完就 collide")
}

fn jump(p: &mut Player) {
    if p.on_ground {
        p.g = JUMP_V;
    }
}

/// 對照組：x、z 一起走，卡住就整步退回去
fn step_together(w: &World, p: &mut Player, h: f32, yaw: f32, mv: f32, speed: f32) {
    let (vx, vz) = (yaw.sin() * mv * speed * h, yaw.cos() * mv * speed * h);
    let old = p.pos;
    p.pos[0] += vx;
    p.pos[2] += vz;
    if !box_free(w, body(p.pos)) {
        p.pos = old;
    }
}

fn main() {
    let w = test_world();
    let h = 1.0 / 60.0;

    let mut p = Player::new([0.5, 5.0, 0.5]);
    let mut frames = 0;
    while !p.on_ground {
        step(&w, &mut p, h, 0.0, 0.0, 0.0, 5.0);
        frames += 1;
    }
    println!("從 y = 5 掉下來：第 {frames} 幀落地，y = {}", p.pos[1]);

    let mut top = 0.0f32;
    jump(&mut p);
    for _ in 0..60 {
        step(&w, &mut p, h, 0.0, 0.0, 0.0, 5.0);
        top = top.max(p.pos[1]);
    }
    println!(
        "原地跳：最高 y = {top:.2}（算出來是 1 + 8² / (2 × 18) = {:.2}）",
        1.0 + JUMP_V * JUMP_V / (2.0 * GRAV)
    );

    // 面向右前方（+x、+z 中間）走 1 秒，右邊 x = 2 有牆
    let mut p = Player::new([0.5, 1.0, 0.5]);
    p.on_ground = true;
    for _ in 0..60 {
        step(&w, &mut p, h, FRAC_PI_4, 0.0, 1.0, 5.0);
    }
    println!(
        "一軸一軸走，斜斜撞牆 1 秒：到了 ({:.2}, {:.2})，vx = {}，在地上 {}",
        p.pos[0], p.pos[2], p.vx, p.on_ground
    );
    let mut p = Player::new([0.5, 1.0, 0.5]);
    for _ in 0..60 {
        step_together(&w, &mut p, h, FRAC_PI_4, 1.0, 5.0);
    }
    println!(
        "兩軸一起走，卡住就退回去：到了 ({:.2}, {:.2})",
        p.pos[0], p.pos[2]
    );
}
