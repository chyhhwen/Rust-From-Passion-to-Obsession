//! Day 22 題 2 參考解答
//!
//! 執行：cargo run --example q2

use day22::block::{DIRT, GRASS, STONE};
use day22::world::{CW, Chunk, ChunkPos, World};
use std::collections::HashMap;

/// 一片平地：y = 0..=4 石頭、y = 5 泥土，中間一格草
fn field() -> World {
    let mut w = World::default();
    let mut ch = Chunk::empty();
    for z in 0..CW {
        for x in 0..CW {
            for y in 0..5 {
                ch.set(x, y, z, STONE);
            }
            ch.set(x, 5, z, DIRT);
        }
    }
    ch.set(8, 5, 8, GRASS);
    w.chunks.insert((0, 0), ch);
    w
}

/// 一台電腦上的草：自己的亂數（同一個種子），自己的幀數
struct Grass {
    w: World,
    rng: u32,
}

impl Grass {
    fn rnd(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng >> 8) as f32 / 16_777_216.0
    }
    /// 一幀：每秒看 240 次（跟 voxel-Bevy 一樣），隨便挑一格泥土，旁邊有草就變成草
    fn tick(&mut self, dt: f32) {
        let n = (dt * 240.0).round() as usize;
        for _ in 0..n {
            let x = (self.rnd() * CW as f32) as i32;
            let z = (self.rnd() * CW as f32) as i32;
            if self.w.get(x, 5, z) != DIRT {
                continue;
            }
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dz)| self.w.get(x + dx, 5, z + dz) == GRASS);
            if near {
                self.w.set(x, 5, z, GRASS);
            }
        }
    }
    fn grass(&self) -> usize {
        self.w.chunks[&(0, 0)]
            .blocks
            .iter()
            .filter(|&&b| b == GRASS)
            .count()
    }
}

fn differ(a: &World, b: &World) -> usize {
    a.chunks[&(0, 0)]
        .blocks
        .iter()
        .zip(&b.chunks[&(0, 0)].blocks)
        .filter(|(x, y)| x != y)
        .count()
}

/// 房主記著「客人手上的那一塊長什麼樣子」，跟自己的比，不一樣的就是要送的
fn scan(w: &World, shadow: &mut HashMap<ChunkPos, Vec<u8>>) -> Vec<[i32; 4]> {
    let mut out = Vec::new();
    for (cp, sh) in shadow.iter_mut() {
        let c = &w.chunks[cp];
        for (i, (a, b)) in c.blocks.iter().zip(sh.iter_mut()).enumerate() {
            if a != b {
                *b = *a;
                let i = i as i32;
                let (x, y, z) = (i % CW, i / (CW * CW), (i / CW) % CW);
                out.push([cp.0 * CW + x, y, cp.1 * CW + z, *a as i32]);
            }
        }
    }
    out
}

fn main() {
    // 寫法一：兩台電腦各自算草，同一個種子，房主每秒 60 幀、客人每秒 50 幀
    let mut host = Grass { w: field(), rng: 7 };
    let mut guest = Grass { w: field(), rng: 7 };
    for sec in 1..=4 {
        for _ in 0..60 {
            host.tick(1.0 / 60.0);
        }
        for _ in 0..50 {
            guest.tick(1.0 / 50.0);
        }
        println!(
            "各自算，第 {sec} 秒：房主 {} 格草、客人 {} 格草，{} 格不一樣",
            host.grass(),
            guest.grass(),
            differ(&host.w, &guest.w)
        );
    }

    // 寫法二：只有房主算；每 0.1 秒把改過的格子送給客人
    let mut host = Grass { w: field(), rng: 7 };
    let mut guest_w = field();
    let mut shadow = HashMap::from([((0, 0), guest_w.chunks[&(0, 0)].blocks.clone())]);
    let mut sent = 0;
    for sec in 1..=4 {
        for f in 0..60 {
            host.tick(1.0 / 60.0);
            if f % 6 == 5 {
                let e = scan(&host.w, &mut shadow);
                sent += e.len();
                for [x, y, z, b] in e {
                    guest_w.set(x, y, z, b as u8);
                }
            }
        }
        println!(
            "房主算、客人照抄，第 {sec} 秒：房主 {} 格草，{} 格不一樣，送了 {sent} 格",
            host.grass(),
            differ(&host.w, &guest_w)
        );
    }
}
