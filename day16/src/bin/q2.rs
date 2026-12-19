//! Day 16 題 2：平地變成牆
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day16::block::STONE;
use day16::physics::{FALL_MAX, GRAV, Player, collide, step};
use day16::world::{Chunk, World, split};

/// 平地：世界座標 (at, at) 那一塊和旁邊一圈，y = 0..=5 是石頭（地面在 y = 6）
fn flat_world_at(at: i32) -> World {
    let c = split(at, at).0;
    let mut w = World::default();
    for dz in -1..=1 {
        for dx in -1..=1 {
            let mut ch = Chunk::empty();
            for y in 0..=5 {
                for z in 0..16 {
                    for x in 0..16 {
                        ch.set(x, y, z, STONE);
                    }
                }
            }
            w.chunks.insert((c.0 + dx, c.1 + dz), ch);
        }
    }
    w
}

/// 第 15 天的 step，只改了「撞到牆了嗎」：推之前、推之後的位置不一樣，才是被牆推開了
fn step_fixed(w: &World, p: &mut Player, h: f32, yaw: f32, mu: f32, mv: f32, speed: f32) {
    todo!("抄第 15 天的 step，撞牆的判斷改成：collide 前後的位置不一樣才算")
}

/// 在 (at, at) 的平地上加速 0.5 秒，再量 1 秒走了幾格
fn walk(at: f32, fps: f32, fixed: bool) -> f32 {
    let w = flat_world_at(at.floor() as i32);
    let mut p = Player::new([at, 6.0, at]);
    p.on_ground = true;
    let run = |p: &mut Player, secs: f32| {
        for _ in 0..(secs * fps) as i32 {
            if fixed {
                step_fixed(&w, p, 1.0 / fps, 0.9, 0.0, 1.0, 5.0);
            } else {
                step(&w, p, 1.0 / fps, 0.9, 0.0, 1.0, 5.0);
            }
        }
    };
    run(&mut p, 0.5);
    let from = p.pos;
    run(&mut p, 1.0);
    (p.pos[0] - from[0]).hypot(p.pos[2] - from[2])
}

fn main() {
    for fixed in [false, true] {
        println!(
            "{}",
            if fixed {
                "改過：被推開才算撞牆"
            } else {
                "第 15 天：走的跟該走的差超過 1e-6 就算撞牆"
            }
        );
        println!("  起點      60 fps  180 fps  360 fps");
        for at in [8.5f32, 56.5, 70.5, -70.5, 1000.5] {
            let d: Vec<String> = [60.0, 180.0, 360.0]
                .iter()
                .map(|&fps| format!("{:7.2}", walk(at, fps, fixed)))
                .collect();
            println!("  {at:<7} {}", d.join("  "));
        }
    }
}
