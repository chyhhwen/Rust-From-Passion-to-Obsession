//! Day 9 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// 把 (x, z) 和種子打散成 0..1 之間的一個數字。同樣的輸入永遠得到同樣的數字（跟 voxel-Bevy 的 Noise::h 一樣）
///
/// 乘上很大的奇數、再跟右移後的自己 XOR，讓相鄰的座標得到差很多的數字。
/// 乘法一定會溢位，所以用 wrapping_mul：溢位就繞回來，不要 panic。
fn hash(x: i32, z: i32, seed: i32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393) ^ z.wrapping_mul(668_265_263) ^ seed;
    n = (n ^ ((n as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    ((n ^ ((n as u32) >> 16) as i32) as u32) as f32 / 4_294_967_296.0
}

fn main() {
    for seed in [1, 1, 2] {
        let row: Vec<String> = (0..6).map(|x| format!("{:.3}", hash(x, 0, seed))).collect();
        println!("種子 {seed}：{}", row.join(" "));
    }
}
