//! Day 8 題 1：世界座標換成區塊座標
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

/// 區塊寬（x、z 方向各幾格），跟 voxel-Bevy 一樣
const CW: i32 = 16;

/// 區塊的座標：第幾塊（x 方向、z 方向）
type ChunkPos = (i32, i32);

/// 世界座標 → (哪一個區塊, 區塊裡的 x, 區塊裡的 z)
///
/// 不能用 / 和 %：Rust 的 / 往 0 捨去，-1 / 16 是 0、-1 % 16 是 -1。
/// div_euclid 往負無限大捨去，rem_euclid 一定在 0..16 之間。
fn split(wx: i32, wz: i32) -> (ChunkPos, i32, i32) {
    todo!("題 1：用 div_euclid 算出第幾塊、rem_euclid 算出區塊裡的座標")
}

fn main() {
    for (x, z) in [
        (0, 0),
        (15, 0),
        (16, 0),
        (-1, 0),
        (-16, 0),
        (-17, 0),
        (100, -100),
    ] {
        let (cp, lx, lz) = split(x, z);
        println!("({x:>4}, {z:>4}) → 區塊 {cp:?}，區塊裡 ({lx:>2}, {lz:>2})");
    }
}
