//! Day 9 題 2：平滑的雜訊
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

fn hash(x: i32, z: i32, seed: i32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393) ^ z.wrapping_mul(668_265_263) ^ seed;
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((n ^ ((n as u32) >> 16) as i32) as u32) as f32 / 4_294_967_296.0
}

/// 平滑的雜訊：只在整數格點上取 hash，中間用平滑的曲線混合四個角（value noise）
fn noise(x: f32, z: f32, seed: i32) -> f32 {
    todo!("題 2：取四個格點的 hash，用 3u² − 2u³ 平滑後混合")
}

/// 把幾層雜訊疊起來（fbm）：每一層頻率加倍、份量減半，大的起伏上面有小的起伏
fn fbm(mut x: f32, mut z: f32, seed: i32, octaves: u32) -> f32 {
    todo!("題 2：疊 octaves 層 noise，每層頻率乘 2、份量乘 0.5，最後除以份量總和")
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
