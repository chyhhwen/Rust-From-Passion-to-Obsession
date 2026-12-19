//! 玩家物理（第 15 天題 2，加上第 16 天的兩個修正）：盒子撞方塊、一軸一軸走、重力和跳。
//! 跟 voxel-Bevy 一樣是純函式，只吃 &World，不碰 ECS。

use crate::block::solid;
use crate::world::World;
use bevy::prelude::Component;

/// 半個身體寬
pub const PW: f32 = 0.3;
/// 身體高
pub const PH: f32 = 1.6;
/// 重力：每秒往下加速幾格
pub const GRAV: f32 = 18.0;
/// 最快往下掉多快
pub const FALL_MAX: f32 = 40.0;
/// 起跳的速度
pub const JUMP_V: f32 = 8.0;

/// 一個盒子：(x0, x1, y0, y1, z0, z1)
pub type Aabb = (f32, f32, f32, f32, f32, f32);

/// 腳底中心在 pos 的身體
pub fn body(pos: [f32; 3]) -> Aabb {
    let [x, y, z] = pos;
    (x - PW, x + PW, y, y + PH, z - PW, z + PW)
}

/// 盒子碰到的每一格實心方塊都呼叫 f(x, y, z)。剛好貼著邊不算碰到
pub fn for_overlaps(w: &World, b: Aabb, mut f: impl FnMut(i32, i32, i32)) {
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

pub fn box_free(w: &World, b: Aabb) -> bool {
    let mut free = true;
    for_overlaps(w, b, |_, _, _| free = false);
    free
}

/// 玩家：腳底中心、水平速度、垂直速度
#[derive(Component, Clone, Debug)]
pub struct Player {
    pub pos: [f32; 3],
    pub vx: f32,
    pub vz: f32,
    pub g: f32,
    pub on_ground: bool,
    pub landed: bool,
}

impl Player {
    pub fn new(pos: [f32; 3]) -> Self {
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

/// 往 v 的方向撞到第 c 格：身體中心要退到哪。推完還碰到牆就再多退一個 f32（第 16 天題 3）
pub fn beside(c: i32, v: f32) -> f32 {
    if v > 0.0 {
        let (wall, at) = (c as f32, c as f32 - PW);
        if at + PW > wall { at.next_down() } else { at }
    } else {
        let (wall, at) = (c as f32 + 1.0, c as f32 + 1.0 + PW);
        if at - PW < wall { at.next_up() } else { at }
    }
}

/// 這一軸（0 x、1 y、2 z）撞到東西就推出去，往哪邊推看速度 v 的方向
pub fn collide(w: &World, p: &mut Player, axis: usize, v: f32) {
    let mut pos = p.pos;
    let mut hit = false;
    for_overlaps(w, body(p.pos), |x, y, z| {
        hit = true;
        match axis {
            // 往上撞到天花板：頭頂退到那一格下面；往下踩到地：腳退到那一格上面
            1 if v > 0.0 => pos[1] = pos[1].min(y as f32 - PH),
            1 => pos[1] = pos[1].max(y as f32 + 1.0),
            // 往右撞：身體右邊退到牆的左邊；往左撞：身體左邊退到牆的右邊
            0 => pos[0] = beside(x, v),
            _ => pos[2] = beside(z, v),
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
pub fn step(w: &World, p: &mut Player, h: f32, yaw: f32, mu: f32, mv: f32, speed: f32) {
    let (cx, sx) = (yaw.cos(), yaw.sin());
    p.g = (p.g - GRAV * h).max(-FALL_MAX);
    // 速度往想要的速度靠：地上很快，空中很慢（跳起來保留助跑）
    let (tx, tz) = ((mu * cx + mv * sx) * speed, (-mu * sx + mv * cx) * speed);
    let k = (h * if p.on_ground { 14.0 } else { 3.0 }).min(1.0);
    p.vx += (tx - p.vx) * k;
    p.vz += (tz - p.vz) * k;
    // 一軸一軸走：先 x，撞到就推出去；再 z；最後上下
    // 被推開才算撞到牆：直接比推之前、推之後（第 16 天題 2）
    let (vx, vz) = (p.vx * h, p.vz * h);
    p.pos[0] += vx;
    let x = p.pos[0];
    collide(w, p, 0, vx);
    if p.pos[0] != x {
        p.vx = 0.0;
    }
    p.pos[2] += vz;
    let z = p.pos[2];
    collide(w, p, 2, vz);
    if p.pos[2] != z {
        p.vz = 0.0;
    }
    p.landed = false;
    p.pos[1] += p.g * h;
    collide(w, p, 1, p.g);
    p.on_ground = p.landed;
}

pub fn jump(p: &mut Player) {
    if p.on_ground {
        p.g = JUMP_V;
    }
}
