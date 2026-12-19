//! Day 15 題 2 參考解答
//!
//! 執行：cargo run --example q2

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
    let mut pos = p.pos;
    let mut hit = false;
    for_overlaps(w, body(p.pos), |x, y, z| {
        hit = true;
        match axis {
            // 往上撞到天花板：頭頂退到那一格下面；往下踩到地：腳退到那一格上面
            1 if v > 0.0 => pos[1] = pos[1].min(y as f32 - PH),
            1 => pos[1] = pos[1].max(y as f32 + 1.0),
            // 往右撞：身體右邊退到牆的左邊；往左撞：身體左邊退到牆的右邊
            0 => {
                pos[0] = if v > 0.0 {
                    x as f32 - PW
                } else {
                    x as f32 + 1.0 + PW
                }
            }
            _ => {
                pos[2] = if v > 0.0 {
                    z as f32 - PW
                } else {
                    z as f32 + 1.0 + PW
                }
            }
        }
    });
    if hit && axis == 1 {
        p.g = 0.0;
        if v <= 0.0 {
            p.landed = true;
        }
    }
    p.pos = pos;
}

/// 一個物理小步（h 秒）。yaw：面向角度；mu、mv：左右、前後的輸入（-1..1）
fn step(w: &World, p: &mut Player, h: f32, yaw: f32, mu: f32, mv: f32, speed: f32) {
    let (cx, sx) = (yaw.cos(), yaw.sin());
    p.g = (p.g - GRAV * h).max(-FALL_MAX);
    // 速度往想要的速度靠：地上很快，空中很慢（跳起來保留助跑）
    let (tx, tz) = ((mu * cx + mv * sx) * speed, (-mu * sx + mv * cx) * speed);
    let k = (h * if p.on_ground { 14.0 } else { 3.0 }).min(1.0);
    p.vx += (tx - p.vx) * k;
    p.vz += (tz - p.vz) * k;
    // 一軸一軸走：先 x，撞到就推出去；再 z；最後上下
    let (vx, vz, x0, z0) = (p.vx * h, p.vz * h, p.pos[0], p.pos[2]);
    p.pos[0] += vx;
    collide(w, p, 0, vx);
    // 實際走的跟該走的不一樣，就是撞到牆了
    if (p.pos[0] - x0 - vx).abs() > 1e-6 {
        p.vx = 0.0;
    }
    p.pos[2] += vz;
    collide(w, p, 2, vz);
    if (p.pos[2] - z0 - vz).abs() > 1e-6 {
        p.vz = 0.0;
    }
    p.landed = false;
    p.pos[1] += p.g * h;
    collide(w, p, 1, p.g);
    p.on_ground = p.landed;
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
