//! Day 25 題 2：滑過去、轉近的那邊
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 房主 0.1 秒送一次位置，客人一秒畫 60 幀：中間那 5 幀怎麼辦？
//! 比較「收到就跳過去」和「每幀往目標滑一段」，再看面向角度怎麼轉才不會繞一大圈。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use std::f32::consts::PI;

/// 每一幀往目標滑一段：還差多少，就走 dt × 12 那麼多（最多走完）
fn slide(now: f32, to: f32, dt: f32) -> f32 {
    todo!("k = dt × 12（最多 1），往目標走還差的 k 倍")
}

/// 角度也滑，但要走近的那一邊：3.0 弧度轉到 -3.0 弧度，只差 0.28，不是 6
fn ang(a: f32, b: f32, k: f32) -> f32 {
    todo!("先把 b - a 換成 -π 到 π 之間，再走它的 k 倍")
}

/// 怪物以每秒 4 格往前走，房主每 0.1 秒送一次位置；客人用 fps 畫 2 秒。
/// 回傳（最大的一步、沒動的幀數比例、平均落後幾格）
fn run(fps: u32, smooth: bool) -> (f32, f32, f32) {
    let dt = 1.0 / fps as f32;
    let (mut target, mut shown) = (0.0f32, 0.0f32);
    let (mut biggest, mut still, mut lag) = (0.0f32, 0, 0.0);
    let frames = fps * 2;
    let mut next_msg = 0.0;
    for f in 0..frames {
        let t = f as f32 * dt;
        if t + 1e-4 >= next_msg {
            target = 4.0 * t;
            next_msg += 0.1;
        }
        let before = shown;
        shown = if smooth {
            slide(shown, target, dt)
        } else {
            target
        };
        let step = shown - before;
        biggest = biggest.max(step);
        if step.abs() < 1e-4 {
            still += 1;
        }
        lag += 4.0 * t - shown;
    }
    (biggest, still as f32 / frames as f32, lag / frames as f32)
}

fn main() {
    for (smooth, name) in [(false, "收到就跳過去"), (true, "每幀滑一段")] {
        let (big, still, lag) = run(60, smooth);
        println!(
            "{name}：最大一步 {big:.2} 格，{:.0}% 的幀沒動，平均落後 {lag:.2} 格",
            still * 100.0
        );
    }
    for fps in [30, 60, 144] {
        let (big, _, lag) = run(fps, true);
        println!("每幀滑一段，{fps:>3} fps：最大一步 {big:.2} 格，平均落後 {lag:.2} 格");
    }

    // 面向：從 3.0 轉到 -3.0（兩個都在背後，只差一點點）
    let (from, to) = (3.0f32, -3.0f32);
    let mut naive = from;
    let mut short = from;
    let mut naive_far = 0.0f32;
    let mut short_far = 0.0f32;
    for _ in 0..30 {
        naive += (to - naive) * 0.2;
        short = ang(short, to, 0.2);
        naive_far = naive_far.max((naive - from).abs());
        short_far = short_far.max((short - from).abs());
    }
    println!(
        "直接相減：最多轉了 {naive_far:.2} 弧度（{:.0} 度）",
        naive_far.to_degrees()
    );
    println!(
        "走近的那邊：最多轉了 {short_far:.2} 弧度（{:.0} 度）",
        short_far.to_degrees()
    );
    println!(
        "滑完停在 {short:.2}：跟 -3.0 差 {:.2}，正好一圈（2π）",
        short - to
    );
}
