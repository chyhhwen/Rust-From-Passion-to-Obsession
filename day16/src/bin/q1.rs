//! Day 16 題 1：f32 有多準
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day16::physics::PW;
use std::hint::black_box;

/// x 和下一個 f32 差多少：f32 在 x 附近能分辨的最小距離
fn gap(x: f32) -> f32 {
    todo!("用 next_up 找下一個 f32，相減")
}

/// 往 +x 撞到第 c 格，照第 15 天的寫法推到 c - PW，身體右邊還會不會碰到牆
fn still_touching_right(c: i32) -> bool {
    todo!("照第 15 天推到 c - PW，再加回 PW 看有沒有超過 c")
}

/// 往 -x 撞到第 c 格，推到 c + 1 + PW，身體左邊還會不會碰到牆
fn still_touching_left(c: i32) -> bool {
    todo!("推到 c + 1 + PW，再減掉 PW 看有沒有小於 c + 1")
}

fn main() {
    // black_box：不讓編譯器先算好，照實際執行時的算法
    let (a, b, c) = (black_box(0.1f32), black_box(0.2f32), black_box(0.3f32));
    println!(
        "f32：0.1 + 0.2 == 0.3 是 {}，0.1 + 0.2 = {:.10}",
        a + b == c,
        a + b
    );
    let (a, b, c) = (black_box(0.1f64), black_box(0.2f64), black_box(0.3f64));
    println!(
        "f64：0.1 + 0.2 == 0.3 是 {}，0.1 + 0.2 = {:.20}",
        a + b == c,
        a + b
    );
    for x in [0.5f32, 8.5, 56.5, 70.5, 1000.5, 1_000_000.5] {
        println!("{x} 附近，相鄰兩個 f32 差 {:e}", gap(x));
    }
    let right: Vec<i32> = (-32..48).filter(|&c| still_touching_right(c)).collect();
    let left: Vec<i32> = (-32..48).filter(|&c| still_touching_left(c)).collect();
    println!("-32..48 的牆：往右撞推完還碰到牆的 {right:?}");
    println!("-32..48 的牆：往左撞推完還碰到牆的 {left:?}");
}
