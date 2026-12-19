//! Day 9 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

use day09::world::{CH, CW, Chunk, ChunkPos, STONE};

const GRASS: u8 = 11;
const DIRT: u8 = 2;

fn hash(x: i32, z: i32, seed: i32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393) ^ z.wrapping_mul(668_265_263) ^ seed;
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((n ^ ((n as u32) >> 16) as i32) as u32) as f32 / 4_294_967_296.0
}

fn noise(x: f32, z: f32, seed: i32) -> f32 {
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

fn fbm(mut x: f32, mut z: f32, seed: i32, octaves: u32) -> f32 {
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
fn height(x: i32, z: i32, seed: i32) -> i32 {
    let n = fbm(x as f32 / 32.0, z as f32 / 32.0, seed, 4);
    10 + (n * 30.0).round() as i32
}

/// 照種子生出一個區塊：最上面一格草，下面三格泥土，再下面都是石頭
fn generate(cp: ChunkPos, seed: i32) -> Chunk {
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

/// 把一個區塊的所有方塊雜湊成一個數字（FNV-1a）。兩個區塊一樣，數字就一樣
fn fingerprint(c: &Chunk) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in &c.blocks {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    h
}

fn main() {
    // 從上面看區塊 (0, 0)：越高的格子用越密的字
    const RAMP: &[u8] = b" .:-=+*#%@";
    let c = generate((0, 0), 1);
    println!("區塊 (0, 0) 從上面看（越密越高）：");
    for lz in 0..CW {
        let row: String = (0..CW)
            .map(|lx| RAMP[((height(lx, lz, 1) - 10) / 3).clamp(0, 9) as usize] as char)
            .collect();
        println!("  |{row}|");
    }
    println!(
        "種子 1 生兩次：{:08x} {:08x}",
        fingerprint(&c),
        fingerprint(&generate((0, 0), 1))
    );
    println!("種子 2：      {:08x}", fingerprint(&generate((0, 0), 2)));
    // 相鄰兩塊的交界：(15, z) 和 (16, z) 的高度差不多，地形接得起來
    let gaps: Vec<i32> = (0..4)
        .map(|z| (height(15, z, 1) - height(16, z, 1)).abs())
        .collect();
    println!("x = 15 和 x = 16 的高度差：{gaps:?}");
}
