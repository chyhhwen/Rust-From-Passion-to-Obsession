//! Day 16 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

use day16::block::STONE;
use day16::physics::{FALL_MAX, GRAV, PW, Player, body, collide, for_overlaps};
use day16::world::{Chunk, World};

/// 平地：5 × 5 塊，y = 0..=5 是石頭；x = bx 有一道兩格高的牆
fn wall_world(bx: i32) -> World {
    let mut w = World::default();
    for cz in -2..=2 {
        for cx in -2..=2 {
            let mut ch = Chunk::empty();
            for y in 0..=5 {
                for z in 0..16 {
                    for x in 0..16 {
                        ch.set(x, y, z, STONE);
                    }
                }
            }
            w.chunks.insert((cx, cz), ch);
        }
    }
    for z in -32..48 {
        for y in 6..8 {
            w.set(bx, y, z, STONE);
        }
    }
    w
}

/// 往 v 的方向撞到第 c 格：身體中心要退到哪。
/// f32 捨入後可能還碰到牆一點點（c - 0.3 + 0.3 > c），那就再多退一個 f32
fn beside(c: i32, v: f32) -> f32 {
    if v > 0.0 {
        let (wall, at) = (c as f32, c as f32 - PW);
        if at + PW > wall { at.next_down() } else { at }
    } else {
        let (wall, at) = (c as f32 + 1.0, c as f32 + 1.0 + PW);
        if at - PW < wall { at.next_up() } else { at }
    }
}

/// 第 15 天的 collide，左右推的時候改用 beside
fn collide_careful(w: &World, p: &mut Player, axis: usize, v: f32) {
    if axis == 1 {
        collide(w, p, 1, v);
        return;
    }
    let mut pos = p.pos;
    for_overlaps(w, body(p.pos), |x, _, z| {
        if axis == 0 {
            pos[0] = beside(x, v);
        } else {
            pos[2] = beside(z, v);
        }
    });
    p.pos = pos;
}

/// 題 2 改好的 step，careful 決定左右用哪一個 collide
fn step(w: &World, p: &mut Player, h: f32, yaw: f32, careful: bool) {
    let push = if careful { collide_careful } else { collide };
    p.g = (p.g - GRAV * h).max(-FALL_MAX);
    let (tx, tz) = (yaw.sin() * 5.0, yaw.cos() * 5.0);
    let k = (h * if p.on_ground { 14.0 } else { 3.0 }).min(1.0);
    p.vx += (tx - p.vx) * k;
    p.vz += (tz - p.vz) * k;
    let (vx, vz) = (p.vx * h, p.vz * h);
    p.pos[0] += vx;
    let x = p.pos[0];
    push(w, p, 0, vx);
    if p.pos[0] != x {
        p.vx = 0.0;
    }
    p.pos[2] += vz;
    let z = p.pos[2];
    push(w, p, 2, vz);
    if p.pos[2] != z {
        p.vz = 0.0;
    }
    p.landed = false;
    p.pos[1] += p.g * h;
    collide(w, p, 1, p.g);
    p.on_ground = p.landed;
}

/// 貼著 x = bx 的牆斜斜地走 2 秒（side 是人在牆的哪一邊）。回傳最高 y、最後的 z
fn slide(bx: i32, side: f32, careful: bool) -> (f32, f32) {
    let w = wall_world(bx);
    let mut p = Player::new([bx as f32 + 0.5 + side, 6.0, 0.5]);
    p.on_ground = true;
    // 往牆那邊斜 45 度、往 +z 走
    let yaw = (-side).atan2(1.0);
    let mut top = p.pos[1];
    for _ in 0..200 {
        step(&w, &mut p, 0.01, yaw, careful);
        top = top.max(p.pos[1]);
    }
    (top, p.pos[2])
}

fn main() {
    for careful in [false, true] {
        println!(
            "{}",
            if careful {
                "用 beside 推："
            } else {
                "第 15 天的推法："
            }
        );
        for bx in [-17, -16, -1, 0, 3, 15] {
            let r = slide(bx, 1.0, careful);
            let l = slide(bx, -1.0, careful);
            println!(
                "  牆在 x = {bx:>3}：從右邊貼著走 最高 y {:.2}、走到 z {:.2}；從左邊 最高 y {:.2}、走到 z {:.2}",
                r.0, r.1, l.0, l.1
            );
        }
    }
}
