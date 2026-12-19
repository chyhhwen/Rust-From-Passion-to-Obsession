//! 地形：只看座標和種子，同一個種子永遠生出同一塊地（第 9 天）。

use crate::world::{CH, CW, Chunk, ChunkPos, STONE};

pub const GRASS: u8 = 11;
pub const DIRT: u8 = 2;

pub fn hash(x: i32, z: i32, seed: i32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393) ^ z.wrapping_mul(668_265_263) ^ seed;
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((n ^ ((n as u32) >> 16) as i32) as u32) as f32 / 4_294_967_296.0
}

pub fn noise(x: f32, z: f32, seed: i32) -> f32 {
    let (xi, zi) = (x.floor(), z.floor());
    let (mut u, mut v) = (x - xi, z - zi);
    u = u * u * (3.0 - 2.0 * u);
    v = v * v * (3.0 - 2.0 * v);
    let (xi, zi) = (xi as i32, zi as i32);
    let a = hash(xi, zi, seed);
    let b = hash(xi + 1, zi, seed);
    let c = hash(xi, zi + 1, seed);
    let d = hash(xi + 1, zi + 1, seed);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

pub fn fbm(mut x: f32, mut z: f32, seed: i32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for _ in 0..octaves {
        sum += noise(x, z, seed) * amp;
        total += amp;
        amp *= 0.5;
        x *= 2.0;
        z *= 2.0;
    }
    sum / total
}

/// 世界座標 (x, z) 那一欄的地面高度：10 到 40 之間
pub fn height(x: i32, z: i32, seed: i32) -> i32 {
    let n = fbm(x as f32 / 32.0, z as f32 / 32.0, seed, 4);
    10 + (n * 30.0).round() as i32
}

/// 照種子生出一個區塊：最上面一格草，下面三格泥土，再下面都是石頭
pub fn generate(cp: ChunkPos, seed: i32) -> Chunk {
    let mut c = Chunk::empty();
    for lz in 0..CW {
        for lx in 0..CW {
            let h = height(cp.0 * CW + lx, cp.1 * CW + lz, seed).min(CH - 1);
            for y in 0..=h {
                let b = match h - y {
                    0 => GRASS,
                    1..=3 => DIRT,
                    _ => STONE,
                };
                c.set(lx, y, lz, b);
            }
        }
    }
    c
}
