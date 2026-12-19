//! Day 19 題 2 參考解答
//!
//! 執行：cargo run --example q2

use day19::block::{AIR, STONE, TALL, TORCH, WATER, name, solid};
use day19::physics::{PH, PW, Player};
use day19::world::{CH, CW, Chunk, ChunkPos, World, split};
use std::collections::BTreeSet;

/// 改世界的時候順便記下哪些區塊要重畫
struct Edit<'a> {
    w: &'a mut World,
    remesh: BTreeSet<ChunkPos>,
}

/// 這一格從 old 換成 new，光會不會變：透不透光、會不會發光
fn light_changes(old: u8, new: u8) -> bool {
    solid(old) != solid(new) || (old == TORCH) != (new == TORCH)
}

impl Edit<'_> {
    /// 改一格，記下要重畫的區塊：光會變的話，光最遠走 13 格，旁邊八塊都可能要重畫；
    /// 不然只有這一塊，和這一格貼著的那幾塊（在區塊邊上時，旁邊那塊的那一面可能要畫或不畫）
    fn set(&mut self, x: i32, y: i32, z: i32, id: u8) -> bool {
        let old = self.w.get(x, y, z);
        if !self.w.set(x, y, z, id) {
            return false;
        }
        let (cp, lx, lz) = split(x, z);
        let light = light_changes(old, id);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let near_x = dx == 0 || (dx < 0 && lx == 0) || (dx > 0 && lx == CW - 1);
                let near_z = dz == 0 || (dz < 0 && lz == 0) || (dz > 0 && lz == CW - 1);
                if light || (near_x && near_z) {
                    self.remesh.insert((cp.0 + dx, cp.1 + dz));
                }
            }
        }
        true
    }

    /// 挖掉一格，回傳挖到什麼；最底層挖不掉（不然會掉出世界）
    fn break_block(&mut self, [x, y, z]: [i32; 3]) -> u8 {
        let b = self.w.get(x, y, z);
        if b == AIR || !(1..CH).contains(&y) {
            return AIR;
        }
        self.set(x, y, z, AIR);
        b
    }

    /// 放一格：只能放進空氣、水、雜草（會被擠掉），實心的不能卡到玩家
    fn put_block(&mut self, p: &Player, [x, y, z]: [i32; 3], b: u8) -> bool {
        let cur = self.w.get(x, y, z);
        if cur != AIR && cur != WATER && cur != TALL {
            return false;
        }
        if solid(b) && touches(p, x, y, z) {
            return false;
        }
        self.set(x, y, z, b)
    }
}

/// 玩家的身體跟 (x, y, z) 這一格重疊嗎
fn touches(p: &Player, x: i32, y: i32, z: i32) -> bool {
    let [px, py, pz] = p.pos;
    let (xf, yf, zf) = (x as f32, y as f32, z as f32);
    px + PW > xf
        && px - PW < xf + 1.0
        && py + PH > yf
        && py < yf + 1.0
        && pz + PW > zf
        && pz - PW < zf + 1.0
}

/// 3 × 3 塊的平地，y = 0..=5 是石頭
fn flat() -> World {
    let mut w = World::default();
    for cz in -1..=1 {
        for cx in -1..=1 {
            let mut ch = Chunk::empty();
            for y in 0..=5 {
                for z in 0..CW {
                    for x in 0..CW {
                        ch.set(x, y, z, STONE);
                    }
                }
            }
            w.chunks.insert((cx, cz), ch);
        }
    }
    w
}

fn main() {
    let mut w = flat();
    let me = Player::new([8.5, 6.0, 8.5]);
    let mut e = Edit {
        w: &mut w,
        remesh: BTreeSet::new(),
    };
    let try_it = |e: &mut Edit, what: &str, f: &dyn Fn(&mut Edit) -> String| {
        e.remesh.clear();
        let r = f(e);
        println!("{what}：{r}，重畫 {:?}", e.remesh);
    };
    try_it(&mut e, "挖 (4, 5, 4)", &|e| {
        format!("挖到{}", name(e.break_block([4, 5, 4])))
    });
    try_it(&mut e, "在 (4, 6, 4) 放水", &|e| {
        format!("{}", e.put_block(&me, [4, 6, 4], WATER))
    });
    try_it(&mut e, "在 (15, 6, 4) 放水", &|e| {
        format!("{}", e.put_block(&me, [15, 6, 4], WATER))
    });
    try_it(&mut e, "在 (0, 6, 0) 放水", &|e| {
        format!("{}", e.put_block(&me, [0, 6, 0], WATER))
    });
    try_it(&mut e, "挖最底層 (3, 0, 3)", &|e| {
        format!("挖到{}", name(e.break_block([3, 0, 3])))
    });
    try_it(&mut e, "在你站的地方 (8, 7, 8) 放石頭", &|e| {
        format!("{}", e.put_block(&me, [8, 7, 8], STONE))
    });
    try_it(&mut e, "在你旁邊 (9, 6, 8) 放石頭", &|e| {
        format!("{}", e.put_block(&me, [9, 6, 8], STONE))
    });
    try_it(&mut e, "在石頭上 (9, 6, 8) 再放一次", &|e| {
        format!("{}", e.put_block(&me, [9, 6, 8], STONE))
    });
}
