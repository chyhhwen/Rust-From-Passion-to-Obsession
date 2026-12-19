//! Day 9 題 1：同樣的座標和種子，永遠得到同樣的數字
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

/// 把 (x, z) 和種子打散成 0..1 之間的一個數字。同樣的輸入永遠得到同樣的數字（跟 voxel-Bevy 的 Noise::h 一樣）
///
/// 乘上很大的奇數、再跟右移後的自己 XOR，讓相鄰的座標得到差很多的數字。
/// 乘法一定會溢位，所以用 wrapping_mul：溢位就繞回來，不要 panic。
fn hash(x: i32, z: i32, seed: i32) -> f32 {
    todo!("題 1：照 README 的寫法用 wrapping_mul 和 XOR 打散，最後換成 0..1 的 f32")
}

fn main() {
    for seed in [1, 1, 2] {
        let row: Vec<String> = (0..6).map(|x| format!("{:.3}", hash(x, 0, seed))).collect();
        println!("種子 {seed}：{}", row.join(" "));
    }
}
