//! Day 16 題 1 參考解答
//!
//! 執行：cargo run --example q1

use day16::physics::PW;
use std::hint::black_box;

/// x 和下一個 f32 差多少：f32 在 x 附近能分辨的最小距離
fn gap(x: f32) -> f32 {
    x.next_up() - x
}

/// 往 +x 撞到第 c 格，照第 15 天的寫法推到 c - PW，身體右邊還會不會碰到牆
fn still_touching_right(c: i32) -> bool {
    let at = c as f32 - PW;
    at + PW > c as f32
}

/// 往 -x 撞到第 c 格，推到 c + 1 + PW，身體左邊還會不會碰到牆
fn still_touching_left(c: i32) -> bool {
    let at = c as f32 + 1.0 + PW;
    at - PW < c as f32 + 1.0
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
