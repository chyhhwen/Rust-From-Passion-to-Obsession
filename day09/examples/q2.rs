//! Day 9 題 2 參考解答
//!
//! 執行：cargo run --example q2

fn hash(x: i32, z: i32, seed: i32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393) ^ z.wrapping_mul(668_265_263) ^ seed;
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((n ^ ((n as u32) >> 16) as i32) as u32) as f32 / 4_294_967_296.0
}

/// 平滑的雜訊：只在整數格點上取 hash，中間用平滑的曲線混合四個角（value noise）
fn noise(x: f32, z: f32, seed: i32) -> f32 {
    let (xi, zi) = (x.floor(), z.floor());
    let (mut u, mut v) = (x - xi, z - zi);
    // 3u² − 2u³：在 0 和 1 兩端斜率是 0，格點兩邊接起來才不會有折角
    u = u * u * (3.0 - 2.0 * u);
    v = v * v * (3.0 - 2.0 * v);
    let (xi, zi) = (xi as i32, zi as i32);
    let a = hash(xi, zi, seed);
    let b = hash(xi + 1, zi, seed);
    let c = hash(xi, zi + 1, seed);
    let d = hash(xi + 1, zi + 1, seed);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

/// 把幾層雜訊疊起來（fbm）：每一層頻率加倍、份量減半，大的起伏上面有小的起伏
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

/// 一欄的高度畫成一排 #
fn bar(h: f32) -> String {
    "#".repeat((h * 30.0) as usize)
}

fn main() {
    println!("每一格直接用 hash：");
    for x in 0..8 {
        println!("{x:>2} {}", bar(hash(x, 0, 1)));
    }
    println!("用 noise，每 8 格一個格點：");
    for x in 0..8 {
        println!("{x:>2} {}", bar(noise(x as f32 / 8.0, 0.0, 1)));
    }
    println!("用 fbm，疊 4 層：");
    for x in 0..8 {
        println!("{x:>2} {}", bar(fbm(x as f32 / 8.0, 0.0, 1, 4)));
    }
}
